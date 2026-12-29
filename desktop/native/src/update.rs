//! Independently signed Windows preview updates. Never consult the legacy
//! Flutter manifest or accept a renderer-provided download URL/hash.
use crate::panel::{https, limited_body, verify_config};
use reqwest::blocking::Client;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const CHANNEL: &str = "windows-tauri-preview";
const MAX_INSTALLER: u64 = 512 * 1024 * 1024;
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub version: String,
    pub changelog: String,
}
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum UpdateCheck {
    Unconfigured,
    Disabled,
    Current,
    Available { update: UpdateInfo },
}
struct Candidate {
    info: UpdateInfo,
    url: reqwest::Url,
    hash: [u8; 32],
}
fn version(raw: &str) -> Result<[u64; 3], String> {
    let parts: Vec<_> = raw.split('.').collect();
    if parts.len() != 3 {
        return Err("更新版本格式无效".into());
    }
    let mut v = [0; 3];
    for (i, s) in parts.iter().enumerate() {
        if s.is_empty()
            || !s.bytes().all(|b| b.is_ascii_digit())
            || (s.len() > 1 && s.starts_with('0'))
        {
            return Err("更新版本格式无效".into());
        }
        v[i] = s.parse().map_err(|_| "更新版本格式无效")?;
    }
    Ok(v)
}
fn win_value<'a>(v: &'a Value) -> Option<&'a str> {
    v.as_str()
        .or_else(|| v.get("windows").and_then(Value::as_str))
}
fn parse(payload: &Value, current: &str) -> Result<Option<Candidate>, String> {
    if payload["channel"].as_str() != Some(CHANNEL) {
        return Err("更新渠道不匹配，已拒绝".into());
    }
    let latest = payload["update_version"].as_str().ok_or("缺少更新版本")?;
    let latest_v = version(latest)?;
    let current_v = version(current)?;
    if latest_v < current_v {
        return Err("更新版本低于当前版本，已拒绝".into());
    }
    if latest_v == current_v {
        return Ok(None);
    }
    let url = https(win_value(&payload["update_download_url"]).ok_or("缺少 Windows 安装包地址")?)?;
    if url.fragment().is_some() {
        return Err("Windows 安装包地址无效".into());
    }
    let raw = win_value(&payload["update_sha256"]).ok_or("缺少 Windows 安装包校验值")?;
    if raw.len() != 64 || !raw.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Windows 安装包校验值无效".into());
    }
    let mut hash = [0; 32];
    for i in 0..32 {
        hash[i] = u8::from_str_radix(&raw[i * 2..i * 2 + 2], 16)
            .map_err(|_| "Windows 安装包校验值无效")?;
    }
    let changelog = payload["update_changelog"]
        .as_str()
        .unwrap_or("")
        .chars()
        .take(4000)
        .collect();
    Ok(Some(Candidate {
        info: UpdateInfo {
            version: latest.into(),
            changelog,
        },
        url,
        hash,
    }))
}

pub struct UpdateSource {
    client: Client,
    manifest: reqwest::Url,
    keys: Vec<String>,
}
impl UpdateSource {
    pub fn configured(
        url: &str,
        current_key: &str,
        previous_key: &str,
    ) -> Result<Option<Self>, String> {
        if url.is_empty() {
            return Ok(None);
        }
        if current_key.is_empty() {
            return Err("更新签名密钥未配置".into());
        }
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(180))
            .build()
            .map_err(|_| "更新客户端初始化失败")?;
        Ok(Some(Self {
            client,
            manifest: https(url)?,
            keys: vec![current_key.into(), previous_key.into()],
        }))
    }
    fn candidate(&self, current: &str) -> Result<Option<Candidate>, String> {
        let r = self
            .client
            .get(self.manifest.clone())
            .header("Cache-Control", "no-cache")
            .timeout(Duration::from_secs(15))
            .send()
            .map_err(|_| "更新检查失败")?;
        if !r.status().is_success() {
            return Err(format!("更新检查失败（HTTP {}）", r.status().as_u16()));
        }
        let keys: Vec<&str> = self.keys.iter().map(String::as_str).collect();
        parse(&verify_config(&limited_body(r)?, &keys)?, current)
    }
    pub fn check(&self, current: &str) -> Result<UpdateCheck, String> {
        Ok(match self.candidate(current)? {
            Some(c) => UpdateCheck::Available { update: c.info },
            None => UpdateCheck::Current,
        })
    }
    pub fn download(
        &self,
        current: &str,
        expected_version: &str,
        dir: &Path,
    ) -> Result<VerifiedInstaller, String> {
        let c = self.candidate(current)?.ok_or("已是最新版本")?;
        if c.info.version != expected_version {
            return Err("更新版本已变化，请重新检查".into());
        }
        let mut r = self
            .client
            .get(c.url)
            .send()
            .map_err(|_| "下载安装包失败")?;
        if !r.status().is_success() {
            return Err(format!("下载安装包失败（HTTP {}）", r.status().as_u16()));
        }
        if r.content_length()
            .is_some_and(|n| n == 0 || n > MAX_INSTALLER)
        {
            return Err("安装包大小无效".into());
        }
        let path = dir.join(format!(
            "litchi-preview-update-{:016x}.exe",
            rand::random::<u64>()
        ));
        let f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| "无法创建安装包临时文件")?;
        let mut guard = VerifiedInstaller {
            path,
            locked: None,
            launched: false,
        };
        let mut f = f;
        let mut buf = [0; 64 * 1024];
        let mut digest = Sha256::new();
        let mut count = 0u64;
        loop {
            let n = r.read(&mut buf).map_err(|_| "下载安装包中断")?;
            if n == 0 {
                break;
            }
            count += n as u64;
            if count > MAX_INSTALLER {
                return Err("安装包超过大小限制".into());
            }
            digest.update(&buf[..n]);
            f.write_all(&buf[..n]).map_err(|_| "安装包写入失败")?;
        }
        f.sync_all().map_err(|_| "安装包保存失败")?;
        drop(f);
        if count == 0 || <[u8; 32]>::from(digest.finalize()) != c.hash {
            return Err("安装包 SHA-256 校验失败".into());
        }
        // Reopen under a Windows deny-write/delete share mode and hash the
        // held file again. Keep it open until the installer is started.
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opts.share_mode(1); // FILE_SHARE_READ only
        }
        let mut f = opts.open(&guard.path).map_err(|_| "无法锁定已验证安装包")?;
        let mut second = Sha256::new();
        let mut verified_count = 0u64;
        loop {
            let n = f.read(&mut buf).map_err(|_| "安装包复验失败")?;
            if n == 0 {
                break;
            }
            verified_count += n as u64;
            if verified_count > count {
                return Err("安装包已被修改".into());
            }
            second.update(&buf[..n]);
        }
        if verified_count != count || <[u8; 32]>::from(second.finalize()) != c.hash {
            return Err("安装包已被修改".into());
        }
        guard.locked = Some(f);
        Ok(guard)
    }
}
pub struct VerifiedInstaller {
    path: PathBuf,
    locked: Option<File>,
    launched: bool,
}
impl VerifiedInstaller {
    pub fn path(&self) -> &Path {
        &self.path
    }
    #[cfg(windows)]
    pub fn launch(&mut self) -> Result<(), String> {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::{
            Foundation::CloseHandle,
            UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
        };
        if self.locked.is_none() {
            return Err("安装包未锁定验证".into());
        }
        let verb: Vec<u16> = "runas".encode_utf16().chain([0]).collect();
        let file: Vec<u16> = self.path.as_os_str().encode_wide().chain([0]).collect();
        // Tauri's NSIS template distinguishes an update from uninstall:
        // /UPDATE preserves app data, startup entries and shortcuts.
        // It still displays the installation progress and Windows UAC.
        let parameters: Vec<u16> = "/UPDATE".encode_utf16().chain([0]).collect();
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: verb.as_ptr(),
            lpFile: file.as_ptr(),
            lpParameters: parameters.as_ptr(),
            nShow: 1,
            ..Default::default()
        };
        if unsafe { ShellExecuteExW(&mut info) } == 0 {
            return Err("安装程序未启动或授权已取消".into());
        }
        if !info.hProcess.is_null() {
            unsafe { CloseHandle(info.hProcess) };
        }
        self.launched = true;
        Ok(())
    }
}
impl Drop for VerifiedInstaller {
    fn drop(&mut self) {
        self.locked.take();
        if !self.launched {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn rejects_legacy_downgrades_and_invalid_packages() {
        let valid = json!({"channel":CHANNEL,"update_version":"0.2.0","update_download_url":{"windows":"https://localhost/install.exe"},"update_sha256":"ab".repeat(32)});
        assert!(parse(&valid, "0.1.0").unwrap().is_some());
        assert!(parse(&valid, "0.2.0").unwrap().is_none());
        assert!(parse(&valid, "0.3.0").is_err());
        for (key, value) in [
            ("channel", json!("flutter")),
            ("update_version", json!("1.2")),
            (
                "update_download_url",
                json!("http://localhost/insecure.exe"),
            ),
            ("update_sha256", json!("xyz")),
        ] {
            let mut bad = valid.clone();
            bad[key] = value;
            assert!(parse(&bad, "0.1.0").is_err());
        }
        let mut bad = valid.clone();
        bad.as_object_mut().unwrap().remove("channel");
        assert!(parse(&bad, "0.1.0").is_err());
        assert!(UpdateSource::configured("", "", "").unwrap().is_none());
        assert!(UpdateSource::configured("https://localhost", "", "").is_err());
    }
    #[test]
    fn actual_https_signed_manifest_and_streamed_hash() {
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
        use ed25519_dalek::{Signer, SigningKey};
        use rustls::{
            ServerConfig, ServerConnection, StreamOwned,
            pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer},
        };
        use std::{
            io::{BufRead, BufReader},
            net::TcpListener,
            sync::Arc,
            thread,
        };
        let _ = rustls::crypto::ring::default_provider().install_default();
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let ca = cert.der().clone();
        let tls = Arc::new(
            ServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(
                    vec![ca.clone()],
                    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der())),
                )
                .unwrap(),
        );
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!(
            "https://localhost:{}",
            listener.local_addr().unwrap().port()
        );
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = URL_SAFE_NO_PAD.encode(key.verifying_key().to_bytes());
        let package = b"synthetic installer bytes; never execute";
        let hash = format!("{:x}", Sha256::digest(package));
        let payload=serde_json::to_vec(&json!({"channel":CHANNEL,"update_version":"0.2.0","update_download_url":format!("{base}/setup.exe"),"update_sha256":hash,"update_changelog":"QA"})).unwrap();
        let envelope=serde_json::to_vec(&json!({"payload_b64":URL_SAFE_NO_PAD.encode(&payload),"signature":URL_SAFE_NO_PAD.encode(key.sign(&payload).to_bytes())})).unwrap();
        let forged=serde_json::to_vec(&json!({"payload_b64":URL_SAFE_NO_PAD.encode(&payload),"signature":URL_SAFE_NO_PAD.encode([0u8;64])})).unwrap();
        let server = thread::spawn(move || {
            for (path, body) in [
                ("/manifest", envelope.clone()),
                ("/manifest", envelope.clone()),
                ("/setup.exe", package.to_vec()),
                ("/manifest", envelope.clone()),
                ("/setup.exe", b"tampered".to_vec()),
                ("/manifest", forged),
            ] {
                let (socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut stream =
                    StreamOwned::new(ServerConnection::new(tls.clone()).unwrap(), socket);
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert_eq!(line, format!("GET {path} HTTP/1.1\r\n"));
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    assert!(!line.to_ascii_lowercase().starts_with("authorization:"));
                }
                drop(reader);
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .unwrap();
                stream.write_all(&body).unwrap();
                stream.flush().unwrap();
            }
        });
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .add_root_certificate(reqwest::Certificate::from_der(ca.as_ref()).unwrap())
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let source = UpdateSource {
            client,
            manifest: https(&format!("{base}/manifest")).unwrap(),
            keys: vec![public],
        };
        let dir = tempfile::tempdir().unwrap();
        assert!(
            matches!(source.check("0.1.0").unwrap(),UpdateCheck::Available {update} if update.version=="0.2.0")
        );
        let file = source.download("0.1.0", "0.2.0", dir.path()).unwrap();
        assert_eq!(fs::read(file.path()).unwrap(), package);
        #[cfg(windows)]
        assert!(OpenOptions::new().write(true).open(file.path()).is_err());
        drop(file);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(source.download("0.1.0", "0.2.0", dir.path()).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(source.check("0.1.0").is_err());
        server.join().unwrap();
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "requires actual second-version NSIS installer in disposable Windows CI"]
    fn actual_signed_nsis_upgrade() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
        use ed25519_dalek::{Signer, SigningKey};
        use rustls::{
            ServerConfig, ServerConnection, StreamOwned,
            pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer},
        };
        use std::{
            io::{BufRead, BufReader},
            net::TcpListener,
            sync::Arc,
            thread,
        };
        let package_path = PathBuf::from(std::env::var("LITCHI_QA_UPGRADE_INSTALLER").unwrap());
        let package = fs::read(&package_path).unwrap();
        assert!(package.starts_with(b"MZ") && package.len() > 1024 * 1024);
        let _ = rustls::crypto::ring::default_provider().install_default();
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let ca = cert.der().clone();
        let tls = Arc::new(
            ServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(
                    vec![ca.clone()],
                    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der())),
                )
                .unwrap(),
        );
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!(
            "https://localhost:{}",
            listener.local_addr().unwrap().port()
        );
        let key = SigningKey::from_bytes(&rand::random::<[u8; 32]>());
        let public = URL_SAFE_NO_PAD.encode(key.verifying_key().to_bytes());
        let payload=serde_json::to_vec(&json!({"channel": CHANNEL, "update_version":"0.1.1",
            "update_download_url":format!("{base}/setup.exe"), "update_sha256":format!("{:x}",Sha256::digest(&package)), "update_changelog":"Isolated upgrade fixture"})).unwrap();
        let envelope=serde_json::to_vec(&json!({"payload_b64":URL_SAFE_NO_PAD.encode(&payload),"signature":URL_SAFE_NO_PAD.encode(key.sign(&payload).to_bytes())})).unwrap();
        let server = thread::spawn(move || {
            for (path, body) in [
                ("/manifest", envelope.clone()),
                ("/manifest", envelope),
                ("/setup.exe", package),
            ] {
                let (socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                let mut stream =
                    StreamOwned::new(ServerConnection::new(tls.clone()).unwrap(), socket);
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert_eq!(line, format!("GET {path} HTTP/1.1\r\n"));
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    assert!(!line.to_ascii_lowercase().starts_with("authorization:"));
                }
                drop(reader);
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .unwrap();
                stream.write_all(&body).unwrap();
                stream.flush().unwrap();
            }
        });
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .add_root_certificate(reqwest::Certificate::from_der(ca.as_ref()).unwrap())
            .timeout(Duration::from_secs(90))
            .build()
            .unwrap();
        let source = UpdateSource {
            client,
            manifest: https(&format!("{base}/manifest")).unwrap(),
            keys: vec![public],
        };
        let stage = tempfile::tempdir().unwrap();
        assert!(
            matches!(source.check("0.1.0").unwrap(),UpdateCheck::Available {update} if update.version=="0.1.1")
        );
        let file = source.download("0.1.0", "0.1.1", stage.path()).unwrap();
        server.join().unwrap();
        assert!(OpenOptions::new().write(true).open(file.path()).is_err());
        // Elevated disposable runner only; apply actual verified NSIS package
        // silently using the same /UPDATE mode as interactive native launch.
        // No UAC bypass, no production endpoint; normal user consent is
        // exercised separately on the device with its owner.
        // NSIS can spawn a detached child. Wait for the entire process tree,
        // just like installer_fixture.ps1, while keeping the verified file locked.
        let result = std::process::Command::new("pwsh.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command",
                "$ErrorActionPreference='Stop'; $p=Start-Process -FilePath $env:LITCHI_VERIFIED_QA_PACKAGE -ArgumentList '/S','/UPDATE' -PassThru -Wait; exit $p.ExitCode"])
            .env("LITCHI_VERIFIED_QA_PACKAGE", file.path())
            .status()
            .unwrap();
        assert!(result.success(), "verified second-version installer failed");
        drop(file);
        assert_eq!(fs::read_dir(stage.path()).unwrap().count(), 0);
    }
}
