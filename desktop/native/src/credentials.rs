//! Windows current-user DPAPI; no raw passwords or bearer tokens on disk.
use crate::panel::SavedSession;
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};
const MAX_SESSION: u64 = 16 * 1024;
pub(crate) fn dpapi(data: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len().try_into().map_err(|_| "凭据数据过大")?,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    let ok = unsafe {
        if encrypt {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    if ok == 0 {
        return Err("Windows DPAPI 凭据保护失败".into());
    }
    if output.pbData.is_null() {
        return Err("Windows DPAPI 返回空数据".into());
    }
    let result = unsafe {
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        // The OS owns this allocation.
        LocalFree(output.pbData.cast());
        bytes
    };
    Ok(result)
}

pub fn save_session(dir: &Path, session: &SavedSession) -> Result<(), String> {
    let data = serde_json::to_vec(session).map_err(|_| "无法编码登录会话")?;
    let encrypted = dpapi(&data, true)?;
    if encrypted.len() as u64 > MAX_SESSION {
        return Err("会话数据过大".into());
    }
    let target = dir.join("session.dpapi");
    let pending = dir.join("session.dpapi.pending");
    let result = (|| -> io::Result<()> {
        let mut f = fs::File::create(&pending)?;
        f.write_all(&encrypted)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&pending, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&pending);
        return Err("无法安全保存登录会话".into());
    }
    Ok(())
}
pub fn load_session(dir: &Path) -> Result<Option<SavedSession>, String> {
    let f = match fs::File::open(dir.join("session.dpapi")) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("无法读取已保存的会话".into()),
    };
    let mut encrypted = vec![];
    f.take(MAX_SESSION + 1)
        .read_to_end(&mut encrypted)
        .map_err(|_| "无法读取已保存的会话")?;
    if encrypted.len() as u64 > MAX_SESSION {
        return Err("保存的会话数据过大".into());
    }
    let plaintext = dpapi(&encrypted, false)?;
    serde_json::from_slice(&plaintext)
        .map(Some)
        .map_err(|_| "保存的会话格式错误，请重新登录".into())
}
pub fn clear_session(dir: &Path) -> Result<(), String> {
    for name in ["session.dpapi.pending", "session.dpapi"] {
        match fs::remove_file(dir.join(name)) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err("无法清除本机登录会话".into()),
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encrypted_session_round_trip_replacement_and_clear() {
        let dir = tempfile::tempdir().unwrap();
        let s: SavedSession=serde_json::from_value(serde_json::json!({"base":"https://example.org","authorization":"Bearer synthetic-session-marker"})).unwrap();
        assert!(load_session(dir.path()).unwrap().is_none());
        save_session(dir.path(), &s).unwrap();
        let encrypted = fs::read(dir.path().join("session.dpapi")).unwrap();
        assert!(
            !encrypted
                .windows(b"synthetic-session-marker".len())
                .any(|w| w == b"synthetic-session-marker")
        );
        assert_eq!(
            serde_json::to_value(load_session(dir.path()).unwrap()).unwrap(),
            serde_json::to_value(&s).unwrap()
        );
        let changed: SavedSession = serde_json::from_value(
            serde_json::json!({"base":"https://example.org","authorization":"Bearer next-session"}),
        )
        .unwrap();
        save_session(dir.path(), &changed).unwrap();
        assert_eq!(
            serde_json::to_value(load_session(dir.path()).unwrap()).unwrap(),
            serde_json::to_value(&changed).unwrap()
        );
        clear_session(dir.path()).unwrap();
        clear_session(dir.path()).unwrap();
        assert!(load_session(dir.path()).unwrap().is_none());
    }
}
