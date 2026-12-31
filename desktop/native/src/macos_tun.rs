//! The Mac TUN helper owns only the local packet bridge, never panel/node
//! credentials. It requires an explicitly installed, root-owned service.
use serde::{Deserialize,Serialize};
use std::{
    fs,
    io::{BufRead,BufReader,Read,Write},
    net::Ipv4Addr,
    os::unix::{fs::{FileTypeExt,MetadataExt},net::UnixStream},
    path::{Path,PathBuf},
    process::{Command,Stdio},
    sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},
    thread::{self,JoinHandle},
    time::{Duration,Instant},
};
const CORE:&str="/Library/Application Support/Litchi Preview.app/Contents/Resources/litchi-core";
const APP:&str="/Library/Application Support/Litchi Preview.app/Contents/MacOS/litchi-desktop-preview";
const SOCKET:&str="/private/var/run/litchi-preview-tun.sock";
const UNAVAILABLE:&str="macOS TUN 需要已授权、受信任的原生网络服务";
#[derive(Serialize)]
struct Request<'a> {action:&'a str,#[serde(skip_serializing_if="Option::is_none")]main_proxy_port:Option<u16>}
#[derive(Deserialize)]
struct Status {state:String,#[serde(default)]interface:String}

fn trusted_path(path:&Path)->bool{
    if !path.is_absolute() {return false;}
    for (i,part) in path.ancestors().enumerate(){
        let Ok(metadata)=fs::symlink_metadata(part) else{return false;};
        if metadata.uid()!=0 || metadata.mode() & 0o022!=0 || metadata.file_type().is_symlink(){return false;}
        if i==0 && (!metadata.is_file() || metadata.mode() & 0o111==0){return false;}
        if i>0&&!metadata.is_dir(){return false;}
    }
    true
}
fn trusted_socket()->bool {
    let Ok(meta)=fs::symlink_metadata(SOCKET) else{return false;};
    meta.uid()==0 && meta.file_type().is_socket()
}
fn server_is_root(socket:&UnixStream)->bool{
    // Kernel credential, never an application-supplied handshake string.
    use std::{ffi::c_int,os::fd::AsRawFd};
    unsafe extern "C" {fn getpeereid(fd:c_int,euid:*mut u32,egid:*mut u32)->c_int;}
    let mut uid=u32::MAX;let mut gid=u32::MAX;
    unsafe{getpeereid(socket.as_raw_fd(),&mut uid,&mut gid)==0&&uid==0}
}
pub fn available_for_preview(exe:&Path)->bool{
    exe==Path::new(CORE)
        && std::env::current_exe().is_ok_and(|p|p==Path::new(APP))
        && trusted_path(exe)&&trusted_path(Path::new(APP))&&trusted_socket()
        && UnixStream::connect(SOCKET).is_ok_and(|socket|server_is_root(&socket))
}
fn dynamic_store(key:&str)->Result<String,String>{
    let mut child=Command::new("/usr/sbin/scutil")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()
        .map_err(|_|"无法读取 macOS 物理网络配置")?;
    child.stdin.take().ok_or("无法读取 macOS 物理网络配置")?
        .write_all(format!("show {key}\n").as_bytes()).map_err(|_|"无法读取 macOS 物理网络配置")?;
    let out=child.wait_with_output().map_err(|_|"无法读取 macOS 物理网络配置")?;
    if !out.status.success(){return Err("无法读取 macOS 物理网络配置".into())}
    String::from_utf8(out.stdout).map_err(|_|"macOS 网络配置格式错误".into())
}
fn property<'a>(text:&'a str,key:&str)->Option<&'a str>{
    text.lines().filter_map(|line|line.trim().split_once(':'))
        .find_map(|(k,v)|(k.trim()==key).then(||v.trim()))
}
fn primary_service(text:&str)->Option<&str>{
    let interface=property(text,"PrimaryInterface")?;
    if interface.starts_with("utun")||interface.starts_with("tun")||interface=="lo0" {return None}
    let id=property(text,"PrimaryService")?;
    if id.len()!=36||!id.bytes().all(|v|v.is_ascii_hexdigit()||v==b'-'){return None}
    Some(id)
}
fn physical_dns_address(text:&str)->Option<Ipv4Addr>{
    let mut in_servers=false;
    for line in text.lines(){
        let line=line.trim();
        if line.starts_with("ServerAddresses : <array>"){in_servers=true;continue}
        if in_servers&&line=="}"{break}
        if in_servers {
            if let Some((key,value))=line.split_once(':'){
                if key.trim().parse::<usize>().is_ok(){
                    if let Ok(ip)=value.trim().parse::<Ipv4Addr>(){
                        if !ip.is_loopback()&&!ip.is_unspecified()&&ip.octets()[0]!=0&&ip!=Ipv4Addr::new(172,19,0,1)&&!(ip.octets()[0]==198&&(ip.octets()[1]==18||ip.octets()[1]==19)){return Some(ip)}
                    }
                }
            }
        }
    }
    None
}
pub fn physical_dns()->Result<Ipv4Addr,String>{
    // Resolve the actual active primary physical service, never the first
    // resolver in scutil --dns (which could be a VPN or split-domain DNS).
    let global=dynamic_store("State:/Network/Global/IPv4")?;
    let service=primary_service(&global).ok_or("无法确认 macOS 物理网络主服务")?;
    let dns=dynamic_store(&format!("State:/Network/Service/{service}/DNS"))?;
    physical_dns_address(&dns).ok_or("无法确认 macOS 主网络 IPv4 DNS".into())
}
struct Connection{reader:BufReader<UnixStream>}
impl Connection{
    fn open()->Result<Self,String>{
        if !trusted_socket(){return Err(UNAVAILABLE.into())}
        let stream=UnixStream::connect(SOCKET).map_err(|_|UNAVAILABLE)?;
        if !server_is_root(&stream){return Err("macOS TUN 服务身份未确认".into())}
        stream.set_read_timeout(Some(Duration::from_secs(16))).map_err(|_|UNAVAILABLE)?;
        stream.set_write_timeout(Some(Duration::from_secs(2))).map_err(|_|UNAVAILABLE)?;
        Ok(Self{reader:BufReader::new(stream)})
    }
    fn request(&mut self,action:&str,port:Option<u16>)->Result<Status,String>{
        let mut data=serde_json::to_vec(&Request{action,main_proxy_port:port}).map_err(|_|UNAVAILABLE)?;
        data.push(b'\n');
        self.reader.get_mut().write_all(&data).map_err(|_|"macOS TUN 服务连接失败")?;
        let mut line=Vec::new();
        (&mut self.reader).take(1024).read_until(b'\n',&mut line).map_err(|_|"macOS TUN 服务回复未确认")?;
        if !line.ends_with(b"\n"){return Err("macOS TUN 服务回复未确认".into())}
        serde_json::from_slice(&line).map_err(|_|"macOS TUN 服务回复无效".into())
    }
}
pub struct TunManager{
    exe:PathBuf,
    state:Mutex<Option<Active>>,
}
struct Active{
    connection:Arc<Mutex<Connection>>,
    running:Arc<AtomicBool>,
    last_confirmed:Arc<Mutex<Instant>>,
    stopped:Arc<AtomicBool>,
    heartbeat:Mutex<Option<JoinHandle<()>>>,
    interface:String,
}
impl Active{
    fn stop(&self)->Result<(),String>{
        self.stopped.store(true,Ordering::Release);
        if let Ok(mut h)=self.heartbeat.lock(){if let Some(handle)=h.take(){let _=handle.join();}}
        let mut connection=self.connection.lock().map_err(|_|"macOS TUN 控制状态丢失")?;
        let result=connection.request("stop",None);
        self.running.store(false,Ordering::Release);
        if result.is_ok_and(|s|s.state=="stopped"){return Ok(())}
        // Never claim stop from a transport error alone. Independently verify
        // this exact interface has disappeared (helper EOF teardown path).
        let _=connection.reader.get_ref().shutdown(std::net::Shutdown::Both);
        for _ in 0..30{
            let command=Command::new("/sbin/ifconfig").arg(&self.interface).output();
            if let Ok(result)=command{
                let stderr=String::from_utf8_lossy(&result.stderr);
                if !result.status.success()&&stderr.contains("does not exist"){return Ok(())}
            }
            thread::sleep(Duration::from_millis(200));
        }
        Err("macOS TUN 停止状态未确认".into())
    }
}
impl TunManager {
    pub fn new(exe:PathBuf,_:&Path)->Result<Self,String>{
        if !available_for_preview(&exe){return Err(UNAVAILABLE.into())}
        Ok(Self{exe,state:Mutex::new(None)})
    }
    pub fn prepare(&mut self)->Result<(),String>{
        if !available_for_preview(&self.exe){return Err(UNAVAILABLE.into())}
        Ok(())
    }
    pub fn start_prepared(&mut self,port:u16)->Result<(),String>{
        self.prepare()?;
        let state=self.state.get_mut().map_err(|_|"macOS TUN 控制状态丢失")?;
        if state.is_some(){return Err("已有 macOS TUN 会话".into())}
        let mut connection=Connection::open()?;
        let response=connection.request("start",Some(port))?;
        let name=response.interface;
        if response.state!="running"||!name.strip_prefix("utun").is_some_and(|n|!n.is_empty()&&n.bytes().all(|c|c.is_ascii_digit())){
            return Err("macOS TUN 未确认就绪".into())
        }
        let connection=Arc::new(Mutex::new(connection));
        let running=Arc::new(AtomicBool::new(true));
        let stopped=Arc::new(AtomicBool::new(false));
        let last_confirmed=Arc::new(Mutex::new(Instant::now()));
        let (conn,healthy,stop,expected,last)=(connection.clone(),running.clone(),stopped.clone(),name.clone(),last_confirmed.clone());
        let heartbeat=thread::spawn(move||{
            while !stop.load(Ordering::Acquire){
                thread::sleep(Duration::from_secs(1));
                if stop.load(Ordering::Acquire){break;}
                let success=conn.lock().ok().and_then(|mut c|c.request("status",None).ok())
                    .is_some_and(|s|s.state=="running"&&s.interface==expected);
                healthy.store(success,Ordering::Release);
                if success {if let Ok(mut value)=last.lock(){*value=Instant::now();}}
                if !success{if let Ok(c)=conn.lock(){let _=c.reader.get_ref().shutdown(std::net::Shutdown::Both);}break;}
            }
        });
        *state=Some(Active{connection,running,last_confirmed,stopped,heartbeat:Mutex::new(Some(heartbeat)),interface:name});
        Ok(())
    }
    pub fn set_protection(&self,enabled:bool)->Result<(),String>{
        if enabled{Err("macOS 全设备断网保护尚未验收".into())}else{Ok(())}
    }
    pub fn protection_healthy(&self)->bool{false}
    pub fn ready(&self)->bool{self.ready_with_protection(false)}
    pub fn ready_with_protection(&self,require:bool)->bool{
        !require&&self.state.lock().ok().and_then(|s|s.as_ref().map(|v|v.running.load(Ordering::Acquire)&&v.last_confirmed.lock().is_ok_and(|t|t.elapsed()<Duration::from_secs(4)))).unwrap_or(false)
    }
    pub fn stop(&self)->Result<(),String>{
        let mut state=self.state.lock().map_err(|_|"macOS TUN 控制状态丢失")?;
        if let Some(active)=state.as_ref(){active.stop()?;*state=None;}
        Ok(())
    }
}
impl Drop for TunManager{fn drop(&mut self){let _=self.stop();}}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn physical_dns_selects_primary_service_and_dns_array_only(){
        let id="01020304-0506-0708-090a-0b0c0d0e0f10";
        assert_eq!(primary_service(&format!("PrimaryInterface : en0\nPrimaryService : {id}")),Some(id));
        assert_eq!(primary_service(&format!("PrimaryInterface : utun4\nPrimaryService : {id}")),None);
        assert_eq!(primary_service("PrimaryInterface : en0\nPrimaryService : invalid"),None);
        assert_eq!(physical_dns_address("Other : 8.8.8.8\nServerAddresses : <array> {\n 0 : 127.0.0.1\n 1 : 192.0.2.53\n}"),Some(Ipv4Addr::new(192,0,2,53)));
        assert_eq!(physical_dns_address("Other : 8.8.8.8"),None);
    }
    #[test]
    fn portable_preview_cannot_claim_tun_or_register_service(){
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("litchi-core");
        fs::write(&path,b"not installed").unwrap();
        assert!(!available_for_preview(&path));
        assert!(TunManager::new(path,dir.path()).is_err());
    }
}
