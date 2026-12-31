use crate::profile::{self, DnsMode, Node, ProxyMode};
use rand::Rng;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    io::Read,
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct RunningCore {
    child: Child,
    config: PathBuf,
    token: String,
    secret: String,
    control: u16,
    clash: u16,
    mixed: u16,
    probe_only: bool,
    client: Client,
}
#[derive(Deserialize)]
struct Status {
    state: String,
    pid: u32,
}
#[derive(Clone)]
pub struct ProbeHandle {
    client: Client,
    secret: String,
    clash: u16,
}
#[derive(Debug, Clone, Serialize)]
pub struct DelayResult {
    pub id: usize,
    pub delay_ms: Option<u64>,
    pub error: Option<String>,
}
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeCounters {
    pub download_total: u64,
    pub upload_total: u64,
    #[serde(deserialize_with = "connection_count")]
    pub connections: usize,
}
fn connection_count<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<usize, D::Error> {
    let connections = Option::<Vec<serde::de::IgnoredAny>>::deserialize(deserializer)?;
    Ok(connections.map_or(0, |v| v.len()))
}
#[derive(Deserialize)]
struct SelectorState {
    now: String,
}
impl ProbeHandle {
    /// Per-outbound actual HTTP delay through sing-box, not a TCP port probe.
    /// The Tauri entrypoint always supplies the existing official test URL.
    pub fn delay_at(&self, id: usize, test_url: &str) -> DelayResult {
        let result = (|| {
            let res = self
                .client
                .get(format!(
                    "http://127.0.0.1:{}/proxies/node-{id}/delay",
                    self.clash
                ))
                .bearer_auth(&self.secret)
                .query(&[("url", test_url), ("timeout", "5000")])
                .timeout(Duration::from_secs(8))
                .send()
                .map_err(|_| "测速请求超时或核心已停止")?;
            if !res.status().is_success() {
                return Err("节点端到端测速失败");
            }
            #[derive(Deserialize)]
            struct Delay {
                delay: u64,
            }
            let result: Delay = res.json().map_err(|_| "测速返回格式错误")?;
            if result.delay == 0 {
                return Err("测速返回无效延迟");
            }
            Ok(result.delay)
        })();
        match result {
            Ok(delay) => DelayResult {
                id,
                delay_ms: Some(delay),
                error: None,
            },
            Err(e) => DelayResult {
                id,
                delay_ms: None,
                error: Some(e.into()),
            },
        }
    }
    pub fn delays_at(&self, ids: &[usize], url: &str) -> Vec<DelayResult> {
        std::thread::scope(|scope| {
            let handles: Vec<_> = ids
                .iter()
                .copied()
                .map(|id| scope.spawn(move || self.delay_at(id, url)))
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("probe thread"))
                .collect()
        })
    }
}
fn selection_tag(id: usize) -> String {
    if id == 0 {
        "auto".into()
    } else {
        format!("node-{id}")
    }
}
fn decode_selection(raw: &str) -> Result<usize, String> {
    if raw == "auto" {
        return Ok(0);
    }
    raw.strip_prefix("node-")
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|v| *v > 0)
        .ok_or("核心节点状态无效".into())
}
pub const PREFERRED_PROXY_PORT: u16 = 7890;
pub fn free_ports() -> io::Result<[u16; 3]> {
    allocate_ports(0)
}
fn allocate_ports(preferred: u16) -> io::Result<[u16; 3]> {
    // Match the legacy client: prefer 7890 without displacing another owner.
    // The active port is displayed in diagnostics, including any alternative.
    let a = TcpListener::bind(("127.0.0.1", preferred))
        .or_else(|_| TcpListener::bind(("127.0.0.1", 0)))?;
    let b = TcpListener::bind(("127.0.0.1", 0))?;
    let c = TcpListener::bind(("127.0.0.1", 0))?;
    Ok([
        a.local_addr()?.port(),
        b.local_addr()?.port(),
        c.local_addr()?.port(),
    ])
}
fn token() -> String {
    let mut rng = rand::rng();
    (0..48)
        .map(|_| char::from(b'A' + rng.random_range(0..26)))
        .collect()
}
/// Caller must hold the instance lease; never delete another active client's config.
pub fn cleanup_stale_configs(dir: &Path) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|_| "无法读取核心数据目录")? {
        let entry = entry.map_err(|_| "无法读取核心临时文件")?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name
            .strip_prefix("litchi_singbox_")
            .and_then(|s| s.strip_suffix(".json"))
            .is_some_and(|s| s.len() == 48 && s.bytes().all(|b| b.is_ascii_uppercase()))
        {
            if entry
                .file_type()
                .map_err(|_| "无法检查核心临时文件")?
                .is_file()
            {
                fs::remove_file(entry.path()).map_err(|_| "无法清理上次运行的核心临时配置")?;
            }
        }
    }
    Ok(())
}
fn provision(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir.join("rule_sets")).map_err(|_| "无法创建核心数据目录")?;
    for (name, content) in [
        (
            "geosite-cn.srs",
            include_bytes!("../../../assets/rule_sets/geosite-cn.srs").as_slice(),
        ),
        (
            "geoip-cn.srs",
            include_bytes!("../../../assets/rule_sets/geoip-cn.srs").as_slice(),
        ),
    ] {
        fs::write(dir.join("rule_sets").join(name), content).map_err(|_| "规则文件写入失败")?;
    }
    Ok(())
}
/// Read the executable's actual version without starting its network service.
pub fn executable_version(exe: &Path) -> Result<String, String> {
    if !exe.is_absolute() || !exe.is_file() {
        return Err("缺少本地核心文件".into());
    }
    let mut cmd = Command::new(exe);
    cmd.arg("version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd.spawn().map_err(|_| "无法读取核心版本")?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("核心版本读取超时或失败".into());
            }
        }
    };
    if !status.success() {
        return Err("核心版本读取失败".into());
    }
    let mut raw = Vec::new();
    child
        .stdout
        .take()
        .ok_or("核心版本输出缺失")?
        .take(256)
        .read_to_end(&mut raw)
        .map_err(|_| "核心版本读取失败")?;
    let v = String::from_utf8(raw).map_err(|_| "核心版本输出无效")?;
    let v = v.trim();
    if v.is_empty()
        || v.len() > 128
        || !v
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
    {
        return Err("核心版本输出无效".into());
    }
    Ok(v.to_owned())
}

impl RunningCore {
    pub fn start(
        exe: &Path,
        dir: &Path,
        nodes: &[Node],
        id: usize,
        proxy: ProxyMode,
        dns: DnsMode,
    ) -> Result<Self, String> {
        Self::start_inner(exe, dir, nodes, id, proxy, dns, false)
    }
    pub fn start_probe(exe: &Path, dir: &Path, nodes: &[Node]) -> Result<Self, String> {
        let id = nodes.first().ok_or("没有待测速节点")?.id;
        Self::start_inner(exe, dir, nodes, id, ProxyMode::Rule, DnsMode::System, true)
    }
    fn start_inner(
        exe: &Path,
        dir: &Path,
        nodes: &[Node],
        id: usize,
        proxy: ProxyMode,
        dns: DnsMode,
        probe_only: bool,
    ) -> Result<Self, String> {
        if !exe.is_absolute() || !exe.is_file() {
            return Err("缺少受信任的本地核心文件".into());
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_millis(700))
            .build()
            .map_err(|_| "本地控制客户端初始化失败")?;
        provision(dir)?;
        let [mixed, clash, control] = if probe_only {
            free_ports()
        } else {
            allocate_ports(PREFERRED_PROXY_PORT)
        }
        .map_err(|_| "无法分配本地端口")?;
        let token = token();
        let secret = token.clone() + &crate::core::token();
        let mut data = profile::build(nodes, id, mixed, clash, &secret, proxy, dns, None, false)?;
        if probe_only {
            // Temporary core shares neither persistent selector cache nor auto probes;
            // only the explicit per-node delay requests run.
            data["experimental"]["cache_file"]["enabled"] = serde_json::json!(false);
            let outbounds = data["outbounds"].as_array_mut().ok_or("核心配置无效")?;
            outbounds.retain(|v| v["tag"] != "auto");
            for v in outbounds.iter_mut().filter(|v| v["tag"] == "proxy") {
                v["outbounds"]
                    .as_array_mut()
                    .ok_or("核心选择器无效")?
                    .retain(|tag| tag != "auto");
            }
        }
        let config = dir.join(format!("litchi_singbox_{}.json", crate::core::token()));
        let bytes = serde_json::to_vec(&data).map_err(|_| "配置编码失败")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            use std::io::Write;
            let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o600)
                .open(&config).map_err(|_| "无法创建核心配置")?;
            if file.write_all(&bytes).is_err() {
                drop(file);
                let _ = fs::remove_file(&config);
                return Err("无法写入核心配置".into());
            }
        }
        #[cfg(not(unix))]
        fs::write(&config, bytes).map_err(|_| "无法写入核心配置")?;
        let mut cmd = Command::new(exe);
        cmd.arg("run")
            .arg("--config")
            .arg(&config)
            .arg("--working-directory")
            .arg(dir)
            .arg("--control-port")
            .arg(control.to_string())
            .arg("--token")
            .arg(&token)
            .arg("--parent-pid")
            .arg(std::process::id().to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let child = match cmd.spawn() {
            Ok(c) => c,
            Err(_) => {
                let _ = fs::remove_file(&config);
                return Err("Windows 主核心启动失败".into());
            }
        };
        let mut running = Self {
            child,
            config,
            token,
            secret,
            control,
            clash,
            mixed,
            probe_only,
            client,
        };
        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline {
            if running
                .child
                .try_wait()
                .map_err(|_| "无法查询核心进程")?
                .is_some()
            {
                return Err("Windows 主核心提前退出".into());
            }
            if let Ok(state) = running.status() {
                if state.state == "error" {
                    return Err("Windows 主核心拒绝配置".into());
                }
                if state.state == "running" && running.ready() {
                    // Cache can carry a previous selector. Explicitly verify the
                    // requested choice, including after restart.
                    running.select_node(nodes, id)?;
                    running.set_mode(proxy)?;
                    return Ok(running);
                }
            }
            thread::sleep(Duration::from_millis(120));
        }
        Err("Windows 主核心启动超时或本地端口未就绪".into())
    }
    fn status(&self) -> Result<Status, String> {
        let response = self
            .client
            .get(format!("http://127.0.0.1:{}/status", self.control))
            .header("X-Litchi-Token", &self.token)
            .send()
            .map_err(|_| "核心控制接口不可用")?;
        let status: Status = response
            .error_for_status()
            .map_err(|_| "核心状态请求失败")?
            .json()
            .map_err(|_| "核心状态格式错误")?;
        if status.pid != self.child.id() {
            return Err("核心进程身份不匹配".into());
        }
        Ok(status)
    }
    pub fn ready(&self) -> bool {
        self.status().is_ok_and(|s| s.state == "running")
            && TcpStream::connect_timeout(
                &std::net::SocketAddr::from(([127, 0, 0, 1], self.mixed)),
                Duration::from_millis(300),
            )
            .is_ok()
            && self
                .client
                .get(format!("http://127.0.0.1:{}/version", self.clash))
                .bearer_auth(&self.secret)
                .send()
                .is_ok_and(|r| r.status().is_success())
    }
    pub fn probe_handle(&self) -> ProbeHandle {
        ProbeHandle {
            client: self.client.clone(),
            secret: self.secret.clone(),
            clash: self.clash,
        }
    }
    pub fn current_selection(&self) -> Result<usize, String> {
        self.group_selection("proxy")
    }
    pub fn auto_selection(&self) -> Result<usize, String> {
        self.group_selection("auto")
    }
    fn group_selection(&self, group: &str) -> Result<usize, String> {
        let res = self
            .client
            .get(format!("http://127.0.0.1:{}/proxies/{group}", self.clash))
            .bearer_auth(&self.secret)
            .send()
            .map_err(|_| "读取当前节点失败")?;
        let state: SelectorState = res
            .error_for_status()
            .map_err(|_| "读取当前节点失败")?
            .json()
            .map_err(|_| "当前节点响应无效")?;
        decode_selection(&state.now)
    }
    pub fn select_node(&self, nodes: &[Node], id: usize) -> Result<(), String> {
        if (id == 0 && self.probe_only) || (id != 0 && !nodes.iter().any(|n| n.id == id)) {
            return Err("所选节点不存在".into());
        }
        let response = self
            .client
            .put(format!("http://127.0.0.1:{}/proxies/proxy", self.clash))
            .bearer_auth(&self.secret)
            .json(&serde_json::json!({"name":selection_tag(id)}))
            .timeout(Duration::from_secs(3))
            .send();
        // Read actual selection even on ambiguous transport reply. Later
        // status and DNS reloads query the selector itself, not cached UI state.
        let observed = self.current_selection()?;
        if observed != id || !response.is_ok_and(|r| r.status() == reqwest::StatusCode::NO_CONTENT)
        {
            return Err("节点切换未获确认，请核对当前节点后重试".into());
        }
        Ok(())
    }
    pub fn current_mode(&self) -> Result<ProxyMode, String> {
        #[derive(Deserialize)]
        struct Config {
            mode: String,
        }
        let config: Config = self
            .client
            .get(format!("http://127.0.0.1:{}/configs", self.clash))
            .bearer_auth(&self.secret)
            .send()
            .map_err(|_| "读取核心代理模式失败")?
            .error_for_status()
            .map_err(|_| "读取核心代理模式失败")?
            .json()
            .map_err(|_| "核心代理模式响应无效")?;
        ProxyMode::from_core(&config.mode)
    }
    pub fn set_mode(&self, mode: ProxyMode) -> Result<(), String> {
        let response = self
            .client
            .patch(format!("http://127.0.0.1:{}/configs", self.clash))
            .bearer_auth(&self.secret)
            .json(&serde_json::json!({"mode":mode.as_str()}))
            .timeout(Duration::from_secs(3))
            .send();
        if !response.is_ok_and(|r| r.status() == reqwest::StatusCode::NO_CONTENT)
            || self.current_mode()? != mode
        {
            return Err("代理模式切换未获确认".into());
        }
        Ok(())
    }
    /// Read only the actual aggregate counters. No destination or connection
    /// metadata leaves native code.
    pub fn counters(&self) -> Result<RuntimeCounters, String> {
        self.client
            .get(format!("http://127.0.0.1:{}/connections", self.clash))
            .bearer_auth(&self.secret)
            .send()
            .map_err(|_| "读取实时流量失败")?
            .error_for_status()
            .map_err(|_| "读取实时流量失败")?
            .json()
            .map_err(|_| "实时流量响应无效".into())
    }
    pub fn close_connections(&self) -> Result<(), String> {
        let result = self
            .client
            .delete(format!("http://127.0.0.1:{}/connections", self.clash))
            .bearer_auth(&self.secret)
            .timeout(Duration::from_secs(3))
            .send();
        if !result.is_ok_and(|r| r.status() == reqwest::StatusCode::NO_CONTENT) {
            return Err("旧连接关闭未获确认，请重连".into());
        }
        Ok(())
    }
    /// Rebuild the actual box instance in the existing CLI process. The
    /// pinned upstream PUT /configs acknowledges without applying a config;
    /// use our authenticated CLI endpoint instead.
    pub fn reload_dns(
        &self,
        nodes: &[Node],
        dns: DnsMode,
        local_dns: Option<&str>,
    ) -> Result<(), String> {
        let observed = self.current_selection()?;
        let mode = self.current_mode()?;
        let config = profile::build(
            nodes,
            observed,
            self.mixed,
            self.clash,
            &self.secret,
            mode,
            dns,
            local_dns,
            false,
        )?;
        let payload = serde_json::to_vec(&config).map_err(|_| "DNS 配置编码失败")?;
        let response = self
            .client
            .post(format!("http://127.0.0.1:{}/reload", self.control))
            .header("X-Litchi-Token", &self.token)
            .header("Content-Type", "application/json")
            .timeout(Duration::from_secs(22))
            .body(payload)
            .send()
            .map_err(|_| "核心 DNS 重载失败")?;
        if response.status() != reqwest::StatusCode::NO_CONTENT {
            return Err("核心 DNS 重载失败".into());
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while !self.ready() {
            if Instant::now() >= deadline {
                return Err("核心 DNS 重载结果未确认".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
        // A retained cache may revive a previous selector or mode. Both
        // commands query the live core after applying the requested values.
        self.select_node(nodes, observed)?;
        self.set_mode(mode)?;
        Ok(())
    }
    pub fn pid(&self) -> u32 {
        self.child.id()
    }
    pub fn mixed_port(&self) -> u16 {
        self.mixed
    }
    pub fn stop(&mut self) -> Result<(), String> {
        if self
            .child
            .try_wait()
            .map_err(|_| "核心进程查询失败")?
            .is_none()
        {
            let _ = self
                .client
                .post(format!("http://127.0.0.1:{}/stop", self.control))
                .header("X-Litchi-Token", &self.token)
                .send();
            let deadline = Instant::now() + Duration::from_secs(4);
            while Instant::now() < deadline {
                if self
                    .child
                    .try_wait()
                    .map_err(|_| "核心进程查询失败")?
                    .is_some()
                {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
            if self
                .child
                .try_wait()
                .map_err(|_| "核心进程查询失败")?
                .is_none()
            {
                self.child.kill().map_err(|_| "核心停止失败")?;
                self.child.wait().map_err(|_| "核心停止状态无法确认")?;
            }
        }
        match fs::remove_file(&self.config) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err("核心已退出，但无法删除临时配置".into()),
        }
    }
}
impl Drop for RunningCore {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
#[test]
fn preferred_proxy_port_preserves_an_existing_listener() {
    let owner = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let chosen = owner.local_addr().unwrap().port();
    let ports = allocate_ports(chosen).unwrap();
    assert_ne!(ports[0], chosen);
    assert_ne!(ports[0], ports[1]);
    assert_ne!(ports[0], ports[2]);
    assert!(TcpStream::connect(("127.0.0.1", chosen)).is_ok());
    let available = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let preferred = available.local_addr().unwrap().port();
    drop(available);
    assert_eq!(allocate_ports(preferred).unwrap()[0], preferred);
}
