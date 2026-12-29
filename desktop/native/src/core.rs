use crate::profile::{self, DnsMode, Node, ProxyMode};
use rand::Rng;
use reqwest::blocking::Client;
use serde::Deserialize;
use std::{
    fs, io,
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
    selected_id: usize,
    client: Client,
}
#[derive(Deserialize)]
struct Status {
    state: String,
    pid: u32,
}
pub fn free_ports() -> io::Result<[u16; 3]> {
    let a = TcpListener::bind(("127.0.0.1", 0))?;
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
impl RunningCore {
    pub fn start(exe: &Path, dir: &Path, nodes: &[Node], id: usize) -> Result<Self, String> {
        if !exe.is_absolute() || !exe.is_file() {
            return Err("缺少受信任的 Windows 核心文件".into());
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_millis(700))
            .build()
            .map_err(|_| "本地控制客户端初始化失败")?;
        provision(dir)?;
        let [mixed, clash, control] = free_ports().map_err(|_| "无法分配本地端口")?;
        let token = token();
        let secret = token.clone() + &crate::core::token();
        let data = profile::build(
            nodes,
            id,
            mixed,
            clash,
            &secret,
            ProxyMode::Rule,
            DnsMode::System,
            None,
            false,
        )?;
        let config = dir.join(format!("litchi_singbox_{}.json", crate::core::token()));
        fs::write(
            &config,
            serde_json::to_vec(&data).map_err(|_| "配置编码失败")?,
        )
        .map_err(|_| "无法写入核心配置")?;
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
            selected_id: id,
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
    /// Keep the user-owned process and ports stable when changing Windows network layers.
    pub fn reload_dns(&self, nodes: &[Node], local_dns: Option<&str>) -> Result<(), String> {
        let config = profile::build(
            nodes,
            self.selected_id,
            self.mixed,
            self.clash,
            &self.secret,
            ProxyMode::Rule,
            DnsMode::System,
            local_dns,
            false,
        )?;
        let payload = serde_json::to_string(&config).map_err(|_| "DNS 配置编码失败")?;
        let response = self
            .client
            .put(format!("http://127.0.0.1:{}/configs", self.clash))
            .bearer_auth(&self.secret)
            .timeout(Duration::from_secs(12))
            .json(&serde_json::json!({"path":"","payload":payload}))
            .send()
            .map_err(|_| "核心 DNS 重载失败")?;
        if response.status() != reqwest::StatusCode::NO_CONTENT || !self.ready() {
            return Err("核心 DNS 重载结果未确认".into());
        }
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
