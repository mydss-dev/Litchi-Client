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
    #[serde(default)]
    pending_owner: Option<String>,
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
        if (current.as_deref() == Some(&s.owner)
            || (s.pending_owner.is_some() && current == s.pending_owner))
            && (enabled == Some(1) || enabled == s.enable)
        {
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
        } else if current == s.server && enabled == s.enable {
            // A crash may have happened after restoring values but before broadcasting them.
            notify()?;
        }
        fs::remove_file(&self.marker).map_err(|_| "无法清理代理恢复记录".into())
    }
    fn persist(&self, s: &Snapshot) -> Result<(), String> {
        let bytes = serde_json::to_vec(s).map_err(|_| "代理恢复记录编码失败")?;
        // Persist complete bytes atomically before touching the registry. A
        // crash during staging leaves no active recovery marker, and no change.
        let pending = self.marker.with_extension("pending");
        let mut f = fs::File::create(&pending).map_err(|_| "无法暂存代理恢复记录")?;
        f.write_all(&bytes)
            .and_then(|_| f.sync_all())
            .map_err(|_| "无法写入代理恢复记录")?;
        drop(f);
        fs::rename(&pending, &self.marker).map_err(|_| "无法激活代理恢复记录")?;
        Ok(())
    }
    /// Repoint only our existing proxy to a listener controlled by the caller.
    /// The original snapshot is retained; crash recovery recognizes both endpoints.
    pub fn hold(&self, previous: u16, blocked: u16) -> Result<(), String> {
        if blocked == 0 || blocked == previous {
            return Err("断网保护端口无效".into());
        }
        if !self.is_owned(previous)? {
            return Err("系统代理已被其他程序修改，无法接管断网保护".into());
        }
        let raw = fs::read(&self.marker).map_err(|_| "缺少原代理恢复记录")?;
        let mut s: Snapshot = serde_json::from_slice(&raw).map_err(|_| "代理恢复记录无效")?;
        if s.owner != format!("127.0.0.1:{previous}") || s.pending_owner.is_some() {
            return Err("代理归属无法确认".into());
        }
        let target = format!("127.0.0.1:{blocked}");
        s.pending_owner = Some(target.clone());
        self.persist(&s)?;
        if !self.is_owned(previous)? {
            return Err("系统代理在切换期间已改变".into());
        }
        let k = key()?;
        k.set_value("ProxyServer", &target)
            .map_err(|_| "断网保护地址设置失败")?;
        if !self.is_owned(blocked)? {
            return Err("断网保护状态无法确认".into());
        }
        notify()?;
        s.owner = target;
        s.pending_owner = None;
        self.persist(&s)
    }
    pub fn enable(&self, port: u16) -> Result<(), String> {
        if port == 0 {
            return Err("核心代理端口无效".into());
        }
        self.recover()?;
        let k = key()?;
        let s = Snapshot {
            owner: format!("127.0.0.1:{port}"),
            pending_owner: None,
            server: optional(k.get_value("ProxyServer"))?,
            enable: optional(k.get_value("ProxyEnable"))?,
        };
        self.persist(&s)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    struct Original {
        server: Option<String>,
        enable: Option<u32>,
    }
    impl Drop for Original {
        fn drop(&mut self) {
            if let Ok(k) = key() {
                match &self.server {
                    Some(v) => {
                        let _ = k.set_value("ProxyServer", v);
                    }
                    None => {
                        let _ = remove_value(&k, "ProxyServer");
                    }
                }
                match self.enable {
                    Some(v) => {
                        let _ = k.set_value("ProxyEnable", &v);
                    }
                    None => {
                        let _ = remove_value(&k, "ProxyEnable");
                    }
                }
                let _ = notify();
            }
        }
    }
    #[test]
    #[ignore = "mutates actual Windows HKCU proxy only in disposable GitHub runner"]
    fn actual_registry_snapshot_restore_and_external_choice() {
        assert_eq!(
            std::env::var("GITHUB_ACTIONS").as_deref(),
            Ok("true"),
            "disposable runner required"
        );
        let k = key().unwrap();
        let original = Original {
            server: optional(k.get_value("ProxyServer")).unwrap(),
            enable: optional(k.get_value("ProxyEnable")).unwrap(),
        };
        let dir = tempfile::tempdir().unwrap();
        let proxy = SystemProxy::new(dir.path());
        proxy.enable(45671).unwrap();
        assert!(proxy.is_owned(45671).unwrap());
        proxy.recover().unwrap();
        assert_eq!(
            optional::<String>(k.get_value("ProxyServer")).unwrap(),
            original.server
        );
        assert_eq!(
            optional::<u32>(k.get_value("ProxyEnable")).unwrap(),
            original.enable
        );
        proxy.enable(45671).unwrap();
        proxy.hold(45671, 45674).unwrap();
        assert!(proxy.is_owned(45674).unwrap());
        proxy.recover().unwrap();
        assert_eq!(
            optional::<String>(k.get_value("ProxyServer")).unwrap(),
            original.server
        );
        assert_eq!(
            optional::<u32>(k.get_value("ProxyEnable")).unwrap(),
            original.enable
        );
        proxy.enable(45672).unwrap();
        k.set_value("ProxyServer", &"127.0.0.1:45673").unwrap();
        proxy.recover().unwrap();
        assert_eq!(
            k.get_value::<String, _>("ProxyServer").unwrap(),
            "127.0.0.1:45673"
        );
        assert!(!dir.path().join("proxy_snapshot.json").exists());
    }
}
