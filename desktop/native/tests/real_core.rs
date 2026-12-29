//! Isolated TCP traffic through the actual retained Go sing-box binary.
//! No system proxy, service install, panel account, or public endpoint changes.
use litchi_native::{core::RunningCore, profile};
use serde_json::json;
use std::{
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

mod support;
use support::fixture;
#[test]
#[ignore = "requires the real pinned core path in LITCHI_TEST_CORE"]
fn connect_traffic_and_disconnect() {
    let core = PathBuf::from(std::env::var("LITCHI_TEST_CORE").expect("real core required"));
    let sock = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    sock.set_nonblocking(true).unwrap();
    let port = sock.local_addr().unwrap().port();
    let delivered = Arc::new(AtomicBool::new(false));
    let done = Arc::new(AtomicBool::new(false));
    let thread_handle = {
        let delivered = delivered.clone();
        let done = done.clone();
        thread::spawn(move || {
            while !done.load(Ordering::SeqCst) {
                match sock.accept() {
                    Ok((stream, _)) => {
                        let delivered = delivered.clone();
                        thread::spawn(move || fixture(stream, delivered));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(20))
                    }
                    Err(e) => panic!("{e}"),
                }
            }
        })
    };
    let work = tempfile::tempdir().unwrap();
    let body = json!({"outbounds":[{"type":"socks","tag":"fixture","server":"127.0.0.1","server_port":port,"version":"5"}]});
    let nodes = profile::parse(&serde_json::to_vec(&body).unwrap()).unwrap();
    let mut process = RunningCore::start(&core, work.path(), &nodes, 1).expect("actual core ready");
    let mixed = process.mixed_port();
    let http = reqwest::blocking::Client::builder()
        .no_proxy()
        .proxy(reqwest::Proxy::all(format!("http://127.0.0.1:{mixed}")).unwrap())
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    assert_eq!(
        http.get("http://203.0.113.44/litchi-native-smoke")
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .text()
            .unwrap(),
        "litchi-real-core-ok!"
    );
    assert!(delivered.load(Ordering::SeqCst));
    process.stop().unwrap();
    assert!(!process.ready());
    assert!(TcpStream::connect(("127.0.0.1", mixed)).is_err());
    assert!(
        !std::fs::read_dir(work.path())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("litchi_singbox_"))
    );
    done.store(true, Ordering::SeqCst);
    thread_handle.join().unwrap();
}
