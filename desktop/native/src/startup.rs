//! Preview-only per-user launch-at-login registry value. An externally modified
//! or legacy entry is not ours and is never overwritten or removed.
use serde::Serialize;
use std::{io, path::Path};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE},
};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "LitchiPreview";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StartupState {
    pub enabled: bool,
    pub silent: bool,
}
fn command(exe: &Path, silent: bool) -> Result<String, String> {
    let exe = exe
        .to_str()
        .filter(|p| !p.contains('"'))
        .ok_or("启动程序路径无效")?;
    Ok(format!(
        "\"{exe}\"{}",
        if silent { " --silent" } else { "" }
    ))
}
fn value(name: &str) -> Result<Option<String>, String> {
    let run = match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_READ) {
        Ok(key) => key,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("无法读取 Windows 启动项".into()),
    };
    match run.get_value(name) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("无法读取 Windows 启动项".into()),
    }
}
fn read_named(name: &str, exe: &Path) -> Result<StartupState, String> {
    match value(name)? {
        None => Ok(StartupState {
            enabled: false,
            silent: false,
        }),
        Some(v) if v == command(exe, false)? => Ok(StartupState {
            enabled: true,
            silent: false,
        }),
        Some(v) if v == command(exe, true)? => Ok(StartupState {
            enabled: true,
            silent: true,
        }),
        Some(_) => Err("启动项已指向其他程序或安装路径，未修改".into()),
    }
}
fn apply_named(
    name: &str,
    exe: &Path,
    enabled: bool,
    silent: bool,
) -> Result<StartupState, String> {
    if !exe.is_absolute() || !exe.is_file() {
        return Err("启动程序路径无效".into());
    }
    let former = read_named(name, exe)?;
    if former.enabled == enabled && (!enabled || former.silent == silent) {
        return Ok(former);
    }
    let run = if enabled {
        RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(RUN)
            .map_err(|_| "无法创建 Windows 启动项")?
            .0
    } else {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(RUN, KEY_READ | KEY_WRITE)
            .map_err(|_| "无法访问 Windows 启动项")?
    };
    // Refuse a concurrent change before mutation.
    if read_named(name, exe)? != former {
        return Err("启动项已被其他程序修改".into());
    }
    if enabled {
        run.set_value(name, &command(exe, silent)?)
            .map_err(|_| "无法设置 Windows 启动项")?;
    } else {
        run.delete_value(name)
            .map_err(|_| "无法移除 Windows 启动项")?;
    }
    let observed = read_named(name, exe)?;
    if observed.enabled != enabled || (enabled && observed.silent != silent) {
        return Err("Windows 启动项未生效".into());
    }
    Ok(observed)
}
pub fn read(exe: &Path) -> Result<StartupState, String> {
    read_named(NAME, exe)
}
pub fn apply(exe: &Path, enabled: bool, silent: bool) -> Result<StartupState, String> {
    apply_named(NAME, exe, enabled, silent)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "disposable Windows CI actual registry entry"]
    fn actual_startup_entry_readback_preserves_foreign_value() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        // Unique disposable value, never the production or legacy value.
        let name = format!("LitchiPreviewQA-{:016x}", rand::random::<u64>());
        let exe = std::env::current_exe().unwrap();
        assert!(value(&name).unwrap().is_none());
        struct Cleanup(String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER)
                    .open_subkey_with_flags(RUN, KEY_READ | KEY_WRITE)
                {
                    let _ = k.delete_value(&self.0);
                }
            }
        }
        let _cleanup = Cleanup(name.clone());
        assert_eq!(
            apply_named(&name, &exe, true, false).unwrap(),
            StartupState {
                enabled: true,
                silent: false
            }
        );
        assert_eq!(
            apply_named(&name, &exe, true, true).unwrap(),
            StartupState {
                enabled: true,
                silent: true
            }
        );
        assert_eq!(
            apply_named(&name, &exe, false, false).unwrap(),
            StartupState {
                enabled: false,
                silent: false
            }
        );
        let key = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(RUN)
            .unwrap()
            .0;
        key.set_value(&name, &"foreign fixture").unwrap();
        assert!(apply_named(&name, &exe, true, false).is_err());
        assert!(apply_named(&name, &exe, false, false).is_err());
        assert_eq!(value(&name).unwrap().as_deref(), Some("foreign fixture"));
    }
}
