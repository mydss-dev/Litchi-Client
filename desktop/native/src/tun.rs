//! The existing LocalSystem bridge is controlled through authenticated loopback.
//! The preview never replaces an installed service belonging to the old client.
use crate::credentials::dpapi;
use rand::Rng;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    net::{Ipv4Addr, TcpListener},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_BUFFER_OVERFLOW, ERROR_CANCELLED, WAIT_OBJECT_0, WAIT_TIMEOUT},
    NetworkManagement::IpHelper::{
        GetAdaptersAddresses, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL, IP_ADAPTER_ADDRESSES_LH,
    },
    Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN, SOCKET_ADDRESS},
    System::Threading::{GetExitCodeProcess, WaitForSingleObject},
    UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
};
use winreg::{
    RegKey,
    enums::{HKEY_LOCAL_MACHINE, KEY_READ},
};

const TUN_ALIAS: &str = "Litchi";
const SERVICE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\LitchiTunService";

#[derive(Clone, Serialize, Deserialize)]
struct Credentials {
    token: String,
    port: u16,
}
#[derive(Deserialize)]
struct Status {
    state: String,
    #[serde(default)]
    protection_confirmed: bool,
    #[serde(default)]
    protection_owned: bool,
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn service_image() -> Result<Option<PathBuf>, String> {
    let key = match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(SERVICE_KEY, KEY_READ)
    {
        Ok(k) => k,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("无法检查现有 TUN 服务".into()),
    };
    let image: String = key
        .get_value("ImagePath")
        .map_err(|_| "现有 TUN 服务路径不可读")?;
    // The Go SCM manager quotes its executable. Only the exact expected
    // command is accepted, not another path with a common substring.
    let Some(image) = image.strip_suffix(" tun-service run") else {
        return Err("无法确认现有 TUN 服务归属".into());
    };
    let unquoted = image
        .strip_prefix('"')
        .and_then(|p| p.strip_suffix('"'))
        .unwrap_or(image);
    Ok(Some(PathBuf::from(unquoted)))
}
fn canonical(path: &Path) -> Result<String, String> {
    Ok(path
        .canonicalize()
        .map_err(|_| "无法确认 TUN 程序路径")?
        .to_string_lossy()
        .to_ascii_lowercase())
}
fn verify_safe_install(exe: &Path) -> Result<(), String> {
    let candidate = canonical(exe)?;
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(root) = std::env::var_os(var) {
            if let Ok(root) = canonical(Path::new(&root)) {
                if candidate.starts_with(&format!("{}\\", root.trim_end_matches('\\'))) {
                    return Ok(());
                }
            }
        }
    }
    Err("TUN 服务必须从 Program Files 安全安装目录安装".into())
}
fn elevate_install(exe: &Path, c: &Credentials) -> Result<(), String> {
    verify_safe_install(exe)?;
    if service_image()?.is_some() {
        return Err("检测到现有 TUN 服务，预览不会覆盖".into());
    }
    let verb: Vec<u16> = "runas".encode_utf16().chain([0]).collect();
    let file: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let args: Vec<u16> = format!(
        "tun-service install --auth-hash {} --port {}",
        hex(&Sha256::digest(c.token.as_bytes())),
        c.port
    )
    .encode_utf16()
    .chain([0])
    .collect();
    let mut exec = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: args.as_ptr(),
        nShow: 0,
        ..Default::default()
    };
    if unsafe { ShellExecuteExW(&mut exec) } == 0 {
        if io::Error::last_os_error().raw_os_error() == Some(ERROR_CANCELLED as i32) {
            return Err("已取消 TUN 管理员授权".into());
        }
        return Err("无法启动 TUN 服务安装程序".into());
    }
    if exec.hProcess.is_null() {
        return Err("无法等待 TUN 安装程序".into());
    }
    // Do not terminate a privileged installer mid-SCM operation. On timeout
    // report unknown completion and retain the same credential marker.
    let waited = unsafe { WaitForSingleObject(exec.hProcess, 60_000) };
    let mut code = 0;
    let exited = unsafe { GetExitCodeProcess(exec.hProcess, &mut code) };
    unsafe { CloseHandle(exec.hProcess) };
    if waited == WAIT_TIMEOUT {
        return Err("TUN 服务安装超时，无法确认安装结果；请稍后重新检查".into());
    }
    if waited != WAIT_OBJECT_0 || exited == 0 || code != 0 {
        return Err(format!("TUN 服务安装失败（{code}）"));
    }
    Ok(())
}
#[derive(Debug)]
struct Adapter {
    name: String,
    iftype: u32,
    metric: u32,
    addresses: Vec<Ipv4Addr>,
    dns: Vec<Ipv4Addr>,
    has_addresses: bool,
}
fn ipv4(s: SOCKET_ADDRESS) -> Option<Ipv4Addr> {
    if s.lpSockaddr.is_null() || s.iSockaddrLength < std::mem::size_of::<SOCKADDR_IN>() as i32 {
        return None;
    }
    let family = unsafe { (*s.lpSockaddr).sa_family };
    if family != AF_INET {
        return None;
    }
    let address = unsafe { (*(s.lpSockaddr.cast::<SOCKADDR_IN>())).sin_addr.S_un.S_addr };
    Some(Ipv4Addr::from(address.to_ne_bytes()))
}
fn adapters() -> Result<Vec<Adapter>, String> {
    let mut size = 0u32;
    let result =
        unsafe { GetAdaptersAddresses(AF_UNSPEC as u32, 0, null(), null_mut(), &mut size) };
    if result != ERROR_BUFFER_OVERFLOW || size == 0 || size > 4 * 1024 * 1024 {
        return Err("无法读取 Windows 网络适配器".into());
    }
    // Alignment of IP_ADAPTER_ADDRESSES requires at least eight bytes.
    for _ in 0..3 {
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let ptr = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        let result = unsafe { GetAdaptersAddresses(AF_UNSPEC as u32, 0, null(), ptr, &mut size) };
        if result == ERROR_BUFFER_OVERFLOW && size < 4 * 1024 * 1024 {
            continue;
        }
        if result != 0 {
            return Err("Windows 网络适配器读取失败".into());
        }
        let mut items = vec![];
        let mut cur = ptr;
        while !cur.is_null() {
            let item = unsafe { &*cur };
            if item.OperStatus == 1
                && item.IfType != IF_TYPE_SOFTWARE_LOOPBACK
                && !item.FriendlyName.is_null()
            {
                let mut len = 0;
                unsafe {
                    while *item.FriendlyName.add(len) != 0 {
                        len += 1;
                    }
                }
                let name = unsafe {
                    String::from_utf16_lossy(std::slice::from_raw_parts(item.FriendlyName, len))
                };
                let mut record = Adapter {
                    name,
                    iftype: item.IfType,
                    metric: item.Ipv4Metric,
                    addresses: vec![],
                    dns: vec![],
                    has_addresses: !item.FirstUnicastAddress.is_null(),
                };
                let mut addr = item.FirstUnicastAddress;
                while !addr.is_null() {
                    let a = unsafe { &*addr };
                    if let Some(ip) = ipv4(a.Address) {
                        record.addresses.push(ip);
                    }
                    addr = a.Next;
                }
                let mut dns = item.FirstDnsServerAddress;
                while !dns.is_null() {
                    let a = unsafe { &*dns };
                    if let Some(ip) = ipv4(a.Address) {
                        record.dns.push(ip);
                    }
                    dns = a.Next;
                }
                items.push(record);
            }
            cur = item.Next;
        }
        return Ok(items);
    }
    Err("Windows 网络适配器持续变化".into())
}
fn fake_ip(addr: Ipv4Addr) -> bool {
    let a = addr.octets();
    a[0] == 198 && (a[1] == 18 || a[1] == 19)
}
fn check_conflict(adapters: &[Adapter]) -> Result<(), String> {
    let names = [
        "clash", "mihomo", "meta", "sing-box", "singbox", "hiddify", "nekobox", "v2rayn",
    ];
    for a in adapters {
        let n = a.name.to_ascii_lowercase();
        if n == TUN_ALIAS.to_ascii_lowercase() || !a.has_addresses {
            continue;
        }
        if names.iter().any(|hint| n.contains(hint))
            || n == "tun"
            || n.starts_with("tun-")
            || n.starts_with("tun ")
            || a.addresses.iter().copied().any(fake_ip)
        {
            return Err(format!(
                "检测到其他 TUN/VPN 正在运行（{}），请先关闭",
                a.name
            ));
        }
    }
    Ok(())
}
pub fn physical_dns() -> Result<Ipv4Addr, String> {
    let mut list = adapters()?;
    list.sort_by_key(|a| a.metric);
    list.into_iter()
        .filter(|a| a.iftype != IF_TYPE_TUNNEL && !a.name.eq_ignore_ascii_case(TUN_ALIAS))
        .flat_map(|a| a.dns)
        .find(|ip| {
            !ip.is_unspecified()
                && !ip.is_loopback()
                && !fake_ip(*ip)
                && *ip != Ipv4Addr::new(172, 19, 0, 2)
        })
        .ok_or("无法确认 TUN 启用前的物理 DNS".into())
}
fn interface_ready() -> Result<bool, String> {
    Ok(adapters()?
        .iter()
        .any(|a| a.name.eq_ignore_ascii_case(TUN_ALIAS) && a.has_addresses))
}
fn wait_interface(expected: bool) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(ready) = interface_ready() {
            if ready == expected {
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(200));
    }
    Err(if expected {
        "TUN 虚拟网卡未就绪"
    } else {
        "TUN 网卡仍存在，停止未确认"
    }
    .into())
}
/// Preview availability is factual: a portable executable cannot install a
/// privileged bridge, and an older client's service must not be replaced.
pub fn available_for_preview(exe: &Path) -> bool {
    if verify_safe_install(exe).is_err() {
        return false;
    }
    match service_image() {
        Ok(None) => true,
        Ok(Some(image)) => canonical(&image)
            .ok()
            .zip(canonical(exe).ok())
            .is_some_and(|(a, b)| a == b),
        Err(_) => false,
    }
}
pub struct TunManager {
    exe: PathBuf,
    marker: PathBuf,
    credentials: Option<Credentials>,
    pending_install: Option<Receiver<Result<(), String>>>,
    client: Client,
}
impl TunManager {
    pub fn new(exe: PathBuf, dir: &Path) -> Result<Self, String> {
        let marker = dir.join("tun_service.dpapi");
        let credentials = match fs::read(&marker) {
            Ok(bytes) => Some(
                serde_json::from_slice::<Credentials>(&dpapi(&bytes, false)?)
                    .map_err(|_| "TUN 凭据格式错误")?,
            ),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(_) => return Err("TUN 凭据读取失败".into()),
        };
        if credentials
            .as_ref()
            .is_some_and(|c| c.port <= 1024 || c.token.len() < 32)
        {
            return Err("TUN 凭据无效".into());
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(1))
            .timeout(Duration::from_secs(12))
            .build()
            .map_err(|_| "TUN 本地控制客户端初始化失败")?;
        Ok(Self {
            exe,
            marker,
            credentials,
            pending_install: None,
            client,
        })
    }
    fn request(&self, path: &str, body: Option<Value>) -> Result<Status, String> {
        let c = self.credentials.as_ref().ok_or("TUN 服务凭据不存在")?;
        let url = format!("http://127.0.0.1:{}{path}", c.port);
        let req = match body {
            Some(body) => self.client.post(url).json(&body),
            None => self.client.get(url),
        };
        let r = req
            .header("X-Litchi-Tun-Token", &c.token)
            .send()
            .map_err(|_| "TUN 控制接口无响应")?;
        if !r.status().is_success() {
            return Err(format!("TUN 控制请求失败（HTTP {}）", r.status().as_u16()));
        }
        r.json().map_err(|_| "TUN 状态格式错误".into())
    }
    fn owned_service(&self) -> Result<bool, String> {
        let Some(image) = service_image()? else {
            return Ok(false);
        };
        if canonical(&image)? != canonical(&self.exe)? {
            return Err("检测到旧版 TUN 服务；预览不会修改它".into());
        }
        if self.credentials.is_none() {
            return Err("TUN 服务已存在但缺少本机凭据，不能覆盖".into());
        }
        Ok(true)
    }
    pub fn ensure_installed(&mut self) -> Result<(), String> {
        if self.owned_service()? {
            self.request("/status", None)?;
            self.pending_install = None;
            return Ok(());
        }
        verify_safe_install(&self.exe)?;
        // Reuse saved credentials after an uncertain install outcome; a late
        // installer must not leave a service authenticated with an obsolete key.
        if self.credentials.is_none() {
            let token: String = (0..64)
                .map(|_| char::from(b'A' + rand::rng().random_range(0..26)))
                .collect();
            let port = TcpListener::bind(("127.0.0.1", 0))
                .map_err(|_| "TUN 本地端口分配失败")?
                .local_addr()
                .map_err(|_| "读取 TUN 本地端口失败")?
                .port();
            let c = Credentials { token, port };
            let encrypted = dpapi(
                &serde_json::to_vec(&c).map_err(|_| "TUN 凭据编码失败")?,
                true,
            )?;
            let pending = self.marker.with_extension("pending");
            fs::write(&pending, encrypted).map_err(|_| "无法暂存 TUN 凭据")?;
            fs::rename(&pending, &self.marker).map_err(|_| "无法保存 TUN 凭据")?;
            self.credentials = Some(c);
        }
        if self.pending_install.is_none() {
            let exe = self.exe.clone();
            let credentials = self.credentials.as_ref().unwrap().clone();
            let (sender, receiver) = mpsc::channel();
            thread::Builder::new().name("tun-install-consent".into()).spawn(move || {
                let _ = sender.send(elevate_install(&exe, &credentials));
            }).map_err(|_| "无法启动 TUN 安装任务")?;
            self.pending_install = Some(receiver);
        }
        // Also bound the ShellExecute/UAC consent itself. A retry observes the
        // existing worker instead of creating a duplicate elevation prompt.
        let result = self.pending_install.as_ref().unwrap().recv_timeout(Duration::from_secs(90));
        match result {
            Ok(result) => { self.pending_install = None; result?; }
            Err(RecvTimeoutError::Timeout) => return Err("等待 TUN 安装或管理员授权超时；未启动连接，请完成或取消系统授权后重试".into()),
            Err(RecvTimeoutError::Disconnected) => {
                self.pending_install = None;
                return Err("TUN 安装任务意外结束".into());
            }
        }
        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline {
            if self.owned_service()? && self.request("/status", None).is_ok() {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(200));
        }
        Err("TUN 服务安装后未就绪".into())
    }
    pub fn prepare(&mut self) -> Result<(), String> {
        check_conflict(&adapters()?)?;
        self.ensure_installed()
    }
    pub fn start(&mut self, main_proxy_port: u16) -> Result<(), String> {
        self.prepare()?;
        self.start_prepared(main_proxy_port)
    }
    // Never open a UAC prompt here: production holds the session mutex when
    // starting the already-prepared service. A removed service is an error.
    pub fn start_prepared(&mut self, main_proxy_port: u16) -> Result<(), String> {
        check_conflict(&adapters()?)?;
        if !self.owned_service()? { return Err("TUN 服务已不存在，请重新安装".into()); }
        let result=self.request("/start",Some(json!({"main_proxy_port":main_proxy_port,"mtu":1500,"strict_route":false,"stack":"system"})));
        if result.is_ok_and(|s| s.state == "running") && wait_interface(true).is_ok() {
            return Ok(());
        }
        let stopped = self.stop();
        Err(match stopped {
            Ok(()) => "TUN 启动未完成，已停止".into(),
            Err(e) => format!("TUN 启动失败且停止无法确认：{e}"),
        })
    }
    pub fn set_protection(&self, enabled: bool) -> Result<(), String> {
        if !self.owned_service()? { return Err("TUN 服务归属未确认".into()); }
        let status = self.request("/protection", Some(json!({"enabled":enabled,"owner_pid":std::process::id()})))?;
        if status.protection_owned != enabled || (enabled && !status.protection_confirmed) {
            return Err("Windows 防泄漏保护状态未确认".into());
        }
        Ok(())
    }
    pub fn protection_healthy(&self) -> bool {
        self.owned_service().is_ok_and(|v| v) && self.request("/status", None)
            .is_ok_and(|s| s.protection_owned && s.protection_confirmed)
    }
    pub fn ready(&self) -> bool { self.ready_with_protection(false) }
    pub fn ready_with_protection(&self, require_protection: bool) -> bool {
        self.owned_service().is_ok_and(|v| v)
            && self
                .request("/status", None)
                .is_ok_and(|s| s.state == "running" && (!require_protection || s.protection_owned && s.protection_confirmed))
            && interface_ready().is_ok_and(|v| v)
    }
    pub fn stop(&self) -> Result<(), String> {
        if !self.owned_service()? {
            return if interface_ready()? {
                Err("TUN 仍存在，无法确认归属及停止状态".into())
            } else {
                Ok(())
            };
        }
        if self
            .request("/stop", Some(json!({})))
            .is_ok_and(|s| s.state == "idle")
        {
            return wait_interface(false);
        }
        // A missing control endpoint is not proof of teardown.
        if !interface_ready()? {
            Ok(())
        } else {
            Err("TUN 停止未确认，保留原保护状态".into())
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dpapi_round_trip_and_conflict() {
        let sample = b"synthetic-tun-secret";
        let protected = dpapi(sample, true).unwrap();
        assert_ne!(protected, sample);
        assert_eq!(dpapi(&protected, false).unwrap(), sample);
        let other = Adapter {
            name: "Clash".into(),
            iftype: IF_TYPE_TUNNEL,
            metric: 10,
            addresses: vec![Ipv4Addr::new(198, 18, 0, 1)],
            dns: vec![],
            has_addresses: true,
        };
        assert!(check_conflict(&[other]).is_err());
        assert!(verify_safe_install(&std::env::current_exe().unwrap()).is_err());
    }
    #[test]
    #[ignore = "requires isolated elevated Windows runner and staged signed-path core"]
    fn real_tun_and_wfp_traffic() {
        use crate::{core::RunningCore, profile, test_fixture::fixture};
        use std::{
            net::{TcpStream, ToSocketAddrs},
            process::Command,
            sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
            },
        };
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let exe =
            PathBuf::from(std::env::var("LITCHI_TEST_TUN_CORE").expect("staged Windows core"));
        verify_safe_install(&exe).unwrap();
        let work = tempfile::tempdir().unwrap();
        let c = if let Ok(port) = std::env::var("LITCHI_STANDARD_TUN_PORT") {
            let c = Credentials { token: std::env::var("LITCHI_STANDARD_TUN_TOKEN").unwrap(), port: port.parse().unwrap() };
            assert!(service_image().unwrap().is_some(), "fixture must use preinstalled service");
            c
        } else {
            assert!(service_image().unwrap().is_none(), "do not replace existing service");
            Credentials {
                token: "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz0123456789fixture".into(),
                port: TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port(),
            }
        };
        let marker = work.path().join("tun_service.dpapi");
        fs::write(&marker, dpapi(&serde_json::to_vec(&c).unwrap(), true).unwrap()).unwrap();
        let mut manager = TunManager::new(exe.clone(), work.path()).unwrap();
        let standard = std::env::var("LITCHI_STANDARD_TUN_PORT").is_ok();
        if !standard {
            assert!(Command::new(&exe).args(["tun-service","install","--auth-hash",&hex(&Sha256::digest(c.token.as_bytes())),"--port",&c.port.to_string()]).status().unwrap().success());
        }
        struct ServiceCleanup(Option<PathBuf>);
        impl Drop for ServiceCleanup {
            fn drop(&mut self) {
                if let Some(exe) = &self.0 { let _ = Command::new(exe).args(["tun-service","uninstall"]).status(); }
            }
        }
        let _cleanup = ServiceCleanup(if standard { None } else { Some(exe.clone()) });
        manager.credentials = Some(c);
        let sock = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = sock.local_addr().unwrap().port();
        sock.set_nonblocking(true).unwrap();
        let delivered = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));
        let proxy_fixture = {
            let delivered = delivered.clone();
            let done = done.clone();
            thread::spawn(move || {
                while !done.load(Ordering::SeqCst) {
                    match sock.accept() {
                        Ok((s, _)) => {
                            let delivered = delivered.clone();
                            thread::spawn(move || fixture(s, delivered));
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(20))
                        }
                        Err(e) => panic!("{e}"),
                    }
                }
            })
        };
        let nodes=profile::parse(&serde_json::to_vec(&json!({"outbounds":[{"type":"socks","tag":"fixture","server":"127.0.0.1","server_port":port,"version":"5"}]})).unwrap()).unwrap();
        let mut core = RunningCore::start(
            &exe,
            work.path(),
            &nodes,
            1,
            crate::profile::ProxyMode::Rule,
            crate::profile::DnsMode::System,
        )
        .unwrap();
        // Real egress control: prove the disposable runner can establish a
        // physical TCP connection before WFP, then test that the same endpoint
        // is denied while TUN is down but the dynamic filters are retained.
        // No application data is sent. GitHub connectivity is required by CI.
        let physical_peer = ("github.com", 443).to_socket_addrs().unwrap()
            .filter(|a| a.is_ipv4())
            .find(|a| TcpStream::connect_timeout(a, Duration::from_secs(5)).is_ok())
            .expect("real IPv4 baseline connectivity required");
        let ipv6_peer = ("www.cloudflare.com", 443).to_socket_addrs().ok()
            .into_iter().flatten().filter(|a| a.is_ipv6())
            .find(|a| TcpStream::connect_timeout(a, Duration::from_secs(2)).is_ok());
        if ipv6_peer.is_none() { eprintln!("IPv6 physical baseline unavailable; IPv6 egress not verified"); }
        let dns = physical_dns().unwrap().to_string();
        core.reload_dns(&nodes, crate::profile::DnsMode::System, Some(&dns))
            .unwrap();
        manager.start(core.mixed_port()).unwrap();
        assert!(manager.ready());
        manager.set_protection(true).unwrap();
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();
        let reply = client
            .get("http://203.0.113.44/litchi-native-smoke")
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .text()
            .unwrap();
        assert_eq!(reply, "litchi-real-core-ok!");
        assert!(delivered.load(Ordering::SeqCst));
        // A spawned fixture exercises owner-process death without running its
        // Rust destructors. Its parent verifies service cleanup on real Windows.
        if let Ok(marker) = std::env::var("LITCHI_TEST_OWNER_CRASH_MARKER") {
            fs::write(marker, b"protected").unwrap();
            loop { thread::sleep(Duration::from_secs(1)); }
        }
        manager.stop().unwrap();
        assert!(manager.protection_healthy());
        let blocked = TcpStream::connect_timeout(&physical_peer, Duration::from_secs(5))
            .expect_err("WFP must block physical egress after TUN teardown");
        assert_eq!(blocked.raw_os_error(), Some(10013), "expected WSAEACCES from WFP, not an unrelated timeout: {blocked}");
        if let Some(peer) = ipv6_peer {
            let blocked_v6 = TcpStream::connect_timeout(&peer, Duration::from_secs(5))
                .expect_err("WFP must block physical IPv6 egress");
            assert_eq!(blocked_v6.raw_os_error(), Some(10013));
        }
        manager.set_protection(false).unwrap();
        assert!(!manager.protection_healthy());
        TcpStream::connect_timeout(&physical_peer, Duration::from_secs(5))
            .expect("physical egress restored after WFP release");
        if let Some(peer) = ipv6_peer {
            TcpStream::connect_timeout(&peer, Duration::from_secs(5)).expect("IPv6 restored after release");
            eprintln!("IPv6 physical baseline, WFP denial and restore verified");
        }
        core.reload_dns(&nodes, crate::profile::DnsMode::System, None).unwrap();
        // Stop the main core unexpectedly while the owner remains alive.
        core.reload_dns(&nodes, crate::profile::DnsMode::System, Some(&dns)).unwrap();
        manager.start(core.mixed_port()).unwrap();
        manager.set_protection(true).unwrap();
        core.stop().unwrap();
        let deadline = Instant::now() + Duration::from_secs(15);
        while interface_ready().unwrap() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(200));
        }
        assert!(!interface_ready().unwrap(), "core disappearance must stop TUN");
        assert!(manager.protection_healthy(), "owner remains alive: retain WFP");
        let denied = TcpStream::connect_timeout(&physical_peer, Duration::from_secs(5)).unwrap_err();
        assert_eq!(denied.raw_os_error(), Some(10013));
        manager.set_protection(false).unwrap();
        TcpStream::connect_timeout(&physical_peer, Duration::from_secs(5)).expect("egress after explicit release");
        eprintln!("Main core loss retains protection until explicit release");
        core.stop().unwrap();
        assert!(!interface_ready().unwrap());
        done.store(true, Ordering::SeqCst);
        proxy_fixture.join().unwrap();
        let marker = work.path().join("owner-crash-ready");
        // Reuse the installed service and same test executable in a child.
        let c = manager.credentials.as_ref().unwrap();
        let mut owner = Command::new(std::env::current_exe().unwrap())
            .args(["real_tun_and_wfp_traffic", "--ignored", "--nocapture", "--test-threads=1"])
            .env("LITCHI_STANDARD_TUN_PORT", c.port.to_string())
            .env("LITCHI_STANDARD_TUN_TOKEN", &c.token)
            .env("LITCHI_TEST_OWNER_CRASH_MARKER", &marker)
            .spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(45);
        while !marker.is_file() && Instant::now() < deadline {
            if owner.try_wait().unwrap().is_some() { panic!("owner fixture exited before protection"); }
            thread::sleep(Duration::from_millis(200));
        }
        if !marker.is_file() {
            let _ = owner.kill();
            let _ = owner.wait();
            panic!("owner fixture did not confirm protection");
        }
        owner.kill().unwrap();
        owner.wait().unwrap();
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let status = manager.request("/status", None).unwrap();
            if !status.protection_owned && !interface_ready().unwrap() { break; }
            assert!(Instant::now() < deadline, "owner death must release WFP and stop TUN");
            thread::sleep(Duration::from_millis(200));
        }
        TcpStream::connect_timeout(&physical_peer, Duration::from_secs(5)).expect("egress after owner crash");
        eprintln!("Owner process killed: TUN stopped, WFP released, physical egress restored");

    }
}
