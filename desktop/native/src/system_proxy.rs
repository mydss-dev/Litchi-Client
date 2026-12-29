//! Restore only settings this preview owns. The marker is persisted before
//! registry mutation, and an unrelated newer proxy choice is never overwritten.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE},
};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
#[derive(Serialize, Deserialize)]
struct Snapshot {
    owner: String,
    server: Option<String>,
    enable: Option<u32>,
}
pub struct SystemProxy {
    marker: PathBuf,
}

#[link(name = "wininet")]
unsafe extern "system" {
    fn InternetSetOptionW(handle: usize, option: u32, buf: usize, len: u32) -> i32;
}
fn notify() -> Result<(), String> {
    let result = unsafe {
        (
            InternetSetOptionW(0, 39, 0, 0),
            InternetSetOptionW(0, 37, 0, 0),
        )
    };
    if result.0 == 0 || result.1 == 0 {
        return Err("系统代理通知失败".into());
    }
    Ok(())
}
fn key() -> Result<RegKey, String> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(KEY, KEY_READ | KEY_WRITE)
        .map_err(|_| "无法访问 Windows 代理设置".into())
}
fn optional<T>(r: io::Result<T>) -> Result<Option<T>, String> {
    match r {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("读取 Windows 代理设置失败".into()),
    }
}
fn remove_value(k: &RegKey, name: &str) -> Result<(), String> {
    match k.delete_value(name) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("清理旧代理设置失败".into()),
    }
}
impl SystemProxy {
    pub fn new(dir: &Path) -> Self {
        Self {
            marker: dir.join("proxy_snapshot.json"),
        }
    }
    pub fn is_owned(&self, port: u16) -> Result<bool, String> {
        let k = key()?;
        let server: Option<String> = optional(k.get_value("ProxyServer"))?;
        let enabled: Option<u32> = optional(k.get_value("ProxyEnable"))?;
        Ok(server == Some(format!("127.0.0.1:{port}")) && enabled == Some(1))
    }
    pub fn recover(&self) -> Result<(), String> {
        let data = match fs::read(&self.marker) {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err("无法读取代理恢复记录".into()),
        };
        let s: Snapshot =
            serde_json::from_slice(&data).map_err(|_| "代理恢复记录无效，请检查系统代理")?;
        let k = key()?;
        let current: Option<String> = optional(k.get_value("ProxyServer"))?;
        let enabled: Option<u32> = optional(k.get_value("ProxyEnable"))?;
        if current.as_deref() == Some(&s.owner) && (enabled == Some(1) || enabled == s.enable) {
            match s.enable {
                Some(v) => k
                    .set_value("ProxyEnable", &v)
                    .map_err(|_| "恢复代理开关失败")?,
                None => remove_value(&k, "ProxyEnable")?,
            };
            match &s.server {
                Some(v) => k
                    .set_value("ProxyServer", v)
                    .map_err(|_| "恢复代理地址失败")?,
                None => remove_value(&k, "ProxyServer")?,
            };
            notify()?;
        }
        fs::remove_file(&self.marker).map_err(|_| "无法清理代理恢复记录".into())
    }
    pub fn enable(&self, port: u16) -> Result<(), String> {
        if port == 0 {
            return Err("核心代理端口无效".into());
        }
        self.recover()?;
        let k = key()?;
        let s = Snapshot {
            owner: format!("127.0.0.1:{port}"),
            server: optional(k.get_value("ProxyServer"))?,
            enable: optional(k.get_value("ProxyEnable"))?,
        };
        let bytes = serde_json::to_vec(&s).map_err(|_| "代理恢复记录编码失败")?;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.marker)
            .map_err(|_| "无法保存代理恢复记录")?;
        f.write_all(&bytes)
            .and_then(|_| f.sync_all())
            .map_err(|_| "无法写入代理恢复记录")?;
        drop(f);
        let result = (|| {
            k.set_value("ProxyServer", &s.owner)
                .map_err(|_| "设置代理地址失败")?;
            k.set_value("ProxyEnable", &1u32)
                .map_err(|_| "启用系统代理失败")?;
            let read_server: Option<String> = optional(k.get_value("ProxyServer"))?;
            let read_enable: Option<u32> = optional(k.get_value("ProxyEnable"))?;
            if read_server.as_ref() != Some(&s.owner) || read_enable != Some(1) {
                return Err("系统代理设置未生效".into());
            }
            notify()
        })();
        if let Err(error) = result {
            if let Err(restore) = self.recover() {
                return Err(format!("{error}；{restore}"));
            }
            return Err(error);
        }
        Ok(())
    }
}
