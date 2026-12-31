//! Actual production Rust TunManager entry point used only by disposable Mac CI.
//! No fallback path, mock IPC, or user credentials.
#[cfg(target_os="macos")]
fn main(){
    use litchi_native::{core::RunningCore,profile::{self,DnsMode,ProxyMode},tun::{self,TunManager}};
    use std::{path::PathBuf,net::TcpListener,thread,time::Duration};
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(),Ok("true"));
    let exe=PathBuf::from("/Library/Application Support/Litchi Preview.app/Contents/Resources/litchi-core");
    assert!(tun::available_for_preview(&exe),"actual installed helper eligibility");
    let dir=tempfile::tempdir().unwrap();
    let local=TcpListener::bind(("127.0.0.1",0)).unwrap();
    let port=local.local_addr().unwrap().port();
    let nodes=profile::parse(&serde_json::to_vec(&serde_json::json!({"outbounds":[{"type":"socks","tag":"fixture","server":"127.0.0.1","server_port":port,"version":"5"}]})).unwrap()).unwrap();
    let mut core=RunningCore::start(&exe,dir.path(),&nodes,1,ProxyMode::Rule,DnsMode::System).unwrap();
    let mut manager=TunManager::new(exe,dir.path()).unwrap();
    manager.prepare().unwrap();
    manager.start_prepared(core.mixed_port()).unwrap();
    assert!(!manager.protection_healthy());
    assert!(manager.set_protection(true).is_err(),"unverified firewall must remain disabled");
    thread::sleep(Duration::from_secs(5));
    assert!(manager.ready(),"kernel-authenticated heartbeat keeps tunnel alive");
    manager.stop().unwrap();
    assert!(!manager.ready());
    core.stop().unwrap();
    // Re-use same manager after a fully confirmed stop.
    let executable=PathBuf::from("/Library/Application Support/Litchi Preview.app/Contents/Resources/litchi-core");
    let mut core=RunningCore::start(&executable,dir.path(),&nodes,1,ProxyMode::Rule,DnsMode::System).unwrap();
    manager.start_prepared(core.mixed_port()).unwrap();
    assert!(manager.ready());
    manager.stop().unwrap();
    core.stop().unwrap();
}
#[cfg(not(target_os="macos"))]
fn main(){panic!("macOS only")}
