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
    let expected = include_str!("../../../tool/core_versions.env")
        .lines()
        .find_map(|l| l.strip_prefix("SING_BOX_VERSION="))
        .unwrap()
        .trim()
        .trim_start_matches('v');
    assert_eq!(
        litchi_native::core::executable_version(&core).unwrap(),
        expected
    );
    // The disposable CI owns the preferred port; the actual core must use
    // a different port rather than taking ownership of this listener.
    let preferred = TcpListener::bind(("127.0.0.1", litchi_native::core::PREFERRED_PROXY_PORT))
        .expect("isolated preferred port");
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
    let mut process = RunningCore::start(
        &core,
        work.path(),
        &nodes,
        1,
        profile::ProxyMode::Rule,
        profile::DnsMode::System,
    )
    .expect("actual core ready");
    let mixed = process.mixed_port();
    assert_ne!(mixed, preferred.local_addr().unwrap().port());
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

#[test]
#[ignore = "requires real retained core in LITCHI_TEST_CORE"]
fn actual_selector_and_delay_through_outbound() {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
    use rustls::{ServerConfig, ServerConnection, StreamOwned};
    use std::io::{Read, Write};
    use std::sync::atomic::AtomicUsize;
    // Each synthetic SOCKS outbound returns a distinct HTTP body and records
    // actual tunneled request delivery; third accepts TCP but refuses SOCKS.
    struct Lab {
        port: u16,
        hits: Arc<AtomicUsize>,
        done: Arc<AtomicBool>,
        thread: Option<thread::JoinHandle<()>>,
    }
    impl Lab {
        fn start(body: &'static str, good: bool, tls: Arc<ServerConfig>) -> Self {
            let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            server.set_nonblocking(true).unwrap();
            let port = server.local_addr().unwrap().port();
            let hits = Arc::new(AtomicUsize::new(0));
            let done = Arc::new(AtomicBool::new(false));
            let (h, d) = (hits.clone(), done.clone());
            let thread = thread::spawn(move || {
                while !d.load(Ordering::SeqCst) {
                    match server.accept() {
                        Ok((mut c, _)) => {
                            let h = h.clone();
                            let tls = tls.clone();
                            thread::spawn(move || {
                                let _ = (|| -> std::io::Result<()> {
                                    c.set_nonblocking(false)?;
                                    c.set_read_timeout(Some(Duration::from_secs(5)))?;
                                    c.set_write_timeout(Some(Duration::from_secs(5)))?;
                                    let mut hello = [0; 2];
                                    c.read_exact(&mut hello)?;
                                    if hello[0] != 5 {
                                        return Ok(());
                                    }
                                    let mut methods = vec![0; hello[1] as usize];
                                    c.read_exact(&mut methods)?;
                                    if !good {
                                        c.write_all(&[5, 255])?;
                                        return Ok(());
                                    }
                                    c.write_all(&[5, 0])?;
                                    let mut hdr = [0; 4];
                                    c.read_exact(&mut hdr)?;
                                    let host = match hdr[3] {
                                        1 => 4,
                                        4 => 16,
                                        3 => {
                                            let mut n = [0];
                                            c.read_exact(&mut n)?;
                                            n[0] as usize
                                        }
                                        _ => return Ok(()),
                                    };
                                    let mut addr = vec![0; host + 2];
                                    c.read_exact(&mut addr)?;
                                    // Absolutely no real upstream access; all responses served locally.
                                    let https = addr[host..] == [1, 187];
                                    if !(addr[..host] == [203, 0, 113, 44]
                                        || &addr[..host] == b"203.0.113.44")
                                        || (!https && addr[host..] != [0, 80])
                                    {
                                        return Ok(());
                                    }
                                    c.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0])?;
                                    trait Io: Read + Write {}
                                    impl<T: Read + Write> Io for T {}
                                    let mut c: Box<dyn Io> = if https {
                                        Box::new(StreamOwned::new(
                                            ServerConnection::new(tls)
                                                .map_err(std::io::Error::other)?,
                                            c,
                                        ))
                                    } else {
                                        Box::new(c)
                                    };
                                    let mut request = vec![];
                                    while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
                                        let mut b = [0];
                                        c.read_exact(&mut b)?;
                                        request.push(b[0])
                                    }
                                    if !request.starts_with(b"GET /litchi-native-smoke ")
                                        && !request.starts_with(b"HEAD /litchi-native-smoke ")
                                    {
                                        return Ok(());
                                    }
                                    h.fetch_add(1, Ordering::SeqCst);
                                    thread::sleep(Duration::from_millis(30));
                                    let headers = format!(
                                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                        body.len()
                                    );
                                    c.write_all(headers.as_bytes())?;
                                    if request.starts_with(b"GET ") {
                                        c.write_all(body.as_bytes())?
                                    }
                                    Ok(())
                                })();
                            });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(10))
                        }
                        Err(e) => panic!("{e}"),
                    }
                }
            });
            Self {
                port,
                hits,
                done,
                thread: Some(thread),
            }
        }
    }
    impl Drop for Lab {
        fn drop(&mut self) {
            self.done.store(true, Ordering::SeqCst);
            self.thread.take().unwrap().join().unwrap()
        }
    }
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cert = CertificateDer::from_pem_file(
        std::env::var("LITCHI_TEST_TLS_CERT").expect("isolated delay TLS leaf"),
    )
    .unwrap();
    let key = PrivateKeyDer::from_pem_file(
        std::env::var("LITCHI_TEST_TLS_KEY").expect("isolated delay TLS key"),
    )
    .unwrap();
    let tls = Arc::new(
        ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .unwrap(),
    );
    let a = Lab::start("outbound-a", true, tls.clone());
    let b = Lab::start("outbound-b", true, tls.clone());
    let bad = Lab::start("not reachable", false, tls);
    let nodes=profile::parse(&serde_json::to_vec(&json!({"outbounds":[
        {"type":"socks","tag":"A","server":"127.0.0.1","server_port":a.port,"version":"5"},
        {"type":"socks","tag":"B","server":"127.0.0.1","server_port":b.port,"version":"5"},
        {"type":"socks","tag":"Broken","server":"127.0.0.1","server_port":bad.port,"version":"5"}]})).unwrap()).unwrap();
    let exe = PathBuf::from(std::env::var("LITCHI_TEST_CORE").unwrap());
    let work = tempfile::tempdir().unwrap();
    let mut core = RunningCore::start(
        &exe,
        work.path(),
        &nodes,
        1,
        profile::ProxyMode::Rule,
        profile::DnsMode::System,
    )
    .unwrap();
    let identity = (core.pid(), core.mixed_port());
    let url = "http://203.0.113.44/litchi-native-smoke";
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .proxy(reqwest::Proxy::all(format!("http://127.0.0.1:{}", identity.1)).unwrap())
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();
    assert_eq!(
        client
            .get(url)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .text()
            .unwrap(),
        "outbound-a"
    );
    core.select_node(&nodes, 2).unwrap();
    assert_eq!(core.current_selection().unwrap(), 2);
    assert_eq!((core.pid(), core.mixed_port()), identity);
    assert_eq!(
        client
            .get(url)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .text()
            .unwrap(),
        "outbound-b"
    );
    assert!(core.select_node(&nodes, 99).is_err());
    assert_eq!(core.current_selection().unwrap(), 2);
    let before = (a.hits.load(Ordering::SeqCst), b.hits.load(Ordering::SeqCst));
    // Pinned core rejects cleartext test URLs and substitutes its public
    // default. Use trusted isolated TLS with a documentation-range IP.
    let delay_url = "https://203.0.113.44/litchi-native-smoke";
    let results = core.probe_handle().delays_at(&[1, 2, 3], delay_url);
    assert!(results[0].delay_ms.unwrap() >= 20);
    assert!(results[1].delay_ms.unwrap() >= 20);
    assert!(results[2].delay_ms.is_none() && results[2].error.is_some());
    assert!(a.hits.load(Ordering::SeqCst) > before.0 && b.hits.load(Ordering::SeqCst) > before.1);
    assert_eq!(core.current_selection().unwrap(), 2);
    // Existing open connections must actually close on explicit switch cleanup,
    // rather than merely accepting a DELETE /connections request.
    let mut held = TcpStream::connect(("127.0.0.1", identity.1)).unwrap();
    held.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    held.write_all(b"CONNECT 203.0.113.44:80 HTTP/1.1\r\nHost: 203.0.113.44:80\r\n\r\n")
        .unwrap();
    let mut response = Vec::new();
    while !response.ends_with(b"\r\n\r\n") && response.len() < 8192 {
        let mut byte = [0];
        held.read_exact(&mut byte).unwrap();
        response.push(byte[0]);
    }
    assert!(response.starts_with(b"HTTP/1.1 200") || response.starts_with(b"HTTP/1.0 200"));
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        let counters = core.counters().unwrap();
        assert!(counters.upload_total > 0 && counters.download_total > 0);
        if counters.connections > 0 {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "open proxy stream missing from actual connection table"
        );
        thread::sleep(Duration::from_millis(20));
    }
    core.close_connections().unwrap();
    let mut byte = [0];
    match held.read(&mut byte) {
        Ok(0) => {}
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::BrokenPipe
            ) => {}
        other => panic!("old proxied stream did not close: {other:?}"),
    }
    // Global mode uses the selected outbound even for a loopback target.
    // Direct mode reaches the local HTTP server instead. Check real data
    // rather than trusting Clash PATCH's 204 response.
    let direct = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let direct_url = format!(
        "http://127.0.0.1:{}/direct",
        direct.local_addr().unwrap().port()
    );
    direct.set_nonblocking(true).unwrap();
    let received = Arc::new(AtomicBool::new(false));
    let receipt = received.clone();
    let direct_worker = thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(15);
        while std::time::Instant::now() < deadline {
            if let Ok((mut stream, _)) = direct.accept() {
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
                    let mut buf = [0];
                    stream.read_exact(&mut buf).unwrap();
                    request.push(buf[0]);
                }
                assert!(request.starts_with(b"GET /direct "));
                stream
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\ndirect",
                    )
                    .unwrap();
                receipt.store(true, Ordering::SeqCst);
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    });
    core.set_mode(profile::ProxyMode::Global).unwrap();
    assert_eq!(core.current_mode().unwrap(), profile::ProxyMode::Global);
    assert!(
        client
            .get(&direct_url)
            .send()
            .and_then(|r| r.error_for_status())
            .is_err()
    );
    assert!(!received.load(Ordering::SeqCst));
    core.set_mode(profile::ProxyMode::Direct).unwrap();
    assert_eq!(
        client
            .get(&direct_url)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .text()
            .unwrap(),
        "direct"
    );
    direct_worker.join().unwrap();
    assert!(received.load(Ordering::SeqCst));
    core.set_mode(profile::ProxyMode::Global).unwrap();
    core.reload_dns(&nodes, profile::DnsMode::System, None)
        .unwrap();
    assert_eq!(core.current_selection().unwrap(), 2);
    assert_eq!(core.current_mode().unwrap(), profile::ProxyMode::Global);
    assert_eq!((core.pid(), core.mixed_port()), identity);
    assert_eq!(
        client
            .get(url)
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .text()
            .unwrap(),
        "outbound-b"
    );
    core.select_node(&nodes, 0).unwrap();
    assert_eq!(core.current_selection().unwrap(), 0);
    core.stop().unwrap();
    // Disconnected explicit probe: no selector-cache changes, no auto probes.
    let mut temporary = RunningCore::start_probe(&exe, work.path(), &nodes).unwrap();
    let port = temporary.mixed_port();
    assert!(
        temporary
            .probe_handle()
            .delay_at(2, delay_url)
            .delay_ms
            .is_some()
    );
    temporary.stop().unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    let mut restarted = RunningCore::start(
        &exe,
        work.path(),
        &nodes,
        1,
        profile::ProxyMode::Direct,
        profile::DnsMode::System,
    )
    .unwrap();
    assert_eq!(restarted.current_selection().unwrap(), 1);
    assert_eq!(
        restarted.current_mode().unwrap(),
        profile::ProxyMode::Direct
    );
    restarted.stop().unwrap();
}
