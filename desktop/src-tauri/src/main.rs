#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use litchi_native::{
    commerce::{self, Checkout, Coupon, Order, PaymentMethod},
    core::{DelayResult, RunningCore},
    credentials,
    exit_info::{self, ExitInfo},
    panel::{AccountSummary, Catalog, GuestConfig, Panel, PanelFeatures, PanelAuthFailure, classify_panel_auth_error},
    profile::{DnsMode, Node, ProxyMode},
    settings::{LanguagePreference, NetworkMode, Preferences, ThemeMode},
    startup::{self, StartupState},
    support::{Knowledge, Notice, NoticePage, Ticket, TicketUpload},
    system_proxy::SystemProxy,
    telegram::{self, TelegramStatus},
    traffic::{TrafficMeter, TrafficView},
    tun::{self, TunManager},
    update::{UpdateCheck, UpdateSource},
};
use serde::{Deserialize, Serialize};
use std::{
    net::{Ipv4Addr, TcpListener},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};

type Shared = Arc<Mutex<Session>>;
struct QuitGuard(Arc<AtomicBool>);
struct UpdateInstallGuard(Arc<AtomicBool>);
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
enum TrayLocale {
    #[serde(rename = "zh-CN")]
    Simplified,
    #[serde(rename = "zh-TW")]
    Traditional,
    #[serde(rename = "en-US")]
    English,
}
impl TrayLocale {
    fn open(self) -> &'static str {
        match self {
            Self::Simplified => "打开 Litchi",
            Self::Traditional => "開啟 Litchi",
            Self::English => "Open Litchi",
        }
    }
    fn quit(self) -> &'static str {
        match self {
            Self::Simplified => "退出",
            Self::Traditional => "結束",
            Self::English => "Quit",
        }
    }
    fn status(self, s: &str) -> &'static str {
        match (self, s) {
            (Self::English, "已连接") => "Connected",
            (Self::English, "断网保护中") => "Kill switch active",
            (Self::English, "连接异常") => "Connection error",
            (Self::English, "出口检测中") => "Checking exit",
            (Self::English, "出口检测失败") => "Exit check failed",
            (Self::English, _) => "Disconnected",
            (Self::Traditional, "已连接") => "已連線",
            (Self::Traditional, "断网保护中") => "網路保護中",
            (Self::Traditional, "连接异常") => "連線異常",
            (Self::Traditional, "出口检测中") => "出口檢測中",
            (Self::Traditional, "出口检测失败") => "出口檢測失敗",
            (Self::Traditional, _) => "未連線",
            (Self::Simplified, "已连接") => "已连接",
            (Self::Simplified, "断网保护中") => "断网保护中",
            (Self::Simplified, "连接异常") => "连接异常",
            (Self::Simplified, "出口检测中") => "出口检测中",
            (Self::Simplified, "出口检测失败") => "出口检测失败",
            (Self::Simplified, _) => "未连接",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrayConnectionState {
    Disconnected,
    Connected,
    CheckingExit,
    ExitFailed,
    Holding,
    Error,
}
impl TrayConnectionState {
    fn from_flags(has_core: bool, has_mode: bool, holding: bool, error: bool) -> Self {
        if holding {
            Self::Holding
        } else if error {
            Self::Error
        } else if has_core && has_mode {
            Self::Connected
        } else {
            Self::Disconnected
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Disconnected => "未连接",
            Self::Connected => "已连接",
            Self::CheckingExit => "出口检测中",
            Self::ExitFailed => "出口检测失败",
            Self::Holding => "断网保护中",
            Self::Error => "连接异常",
        }
    }
    fn with_exit_result(self, verification: Option<bool>) -> Self {
        if self != Self::Connected {
            return self;
        }
        match verification {
            Some(true) => Self::Connected,
            Some(false) => Self::ExitFailed,
            None => Self::CheckingExit,
        }
    }
    fn connected(self) -> bool {
        self == Self::Connected
    }
}

/// Same mark and alpha as the app icon, independent tray colors.
/// Preserve a genuinely colored brand icon when connected. The current
/// monochrome mark gets an emerald tint so the two states remain distinct.
fn tray_state_icon(source: &Image<'_>, connected: bool) -> Image<'static> {
    let source_is_colored = source.rgba().chunks_exact(4).any(|p| {
        p[3] >= 128 && p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]) >= 12
    });
    let mut rgba = source.rgba().to_vec();
    if !connected || !source_is_colored {
        for p in rgba.chunks_exact_mut(4) {
            // Integer perceptual luminance. Preserve alpha and white logo.
            let gray = (54 * p[0] as u32 + 183 * p[1] as u32 + 19 * p[2] as u32) / 256;
            if connected {
                for (channel, base) in p[..3].iter_mut().zip([5_u32, 100, 64]) {
                    *channel = (base + (255 - base) * gray / 255) as u8;
                }
            } else {
                p[..3].fill(gray as u8);
            }
        }
    }
    Image::new_owned(rgba, source.width(), source.height())
}
struct TrayPresentation {
    locale: Mutex<TrayLocale>,
    open: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
    icon_connected: Image<'static>,
    icon_disconnected: Image<'static>,
}

struct Session {
    _lease: TcpListener,
    closing: bool,
    preparing_tun: bool,
    preparation_cancelled: bool,
    installing_update: bool,
    panel_ops: usize,
    dir: PathBuf,
    exe: PathBuf,
    panel: Option<Panel>,
    session_invalid: Option<String>,
    entitlement_available: Option<bool>,
    guest_panel: Option<Panel>,
    nodes: Vec<Node>,
    pending_selection: Option<usize>,
    preferences: Preferences,
    settings_warning: Option<String>,
    traffic: TrafficMeter,
    started_at: Option<Instant>,
    core: Option<RunningCore>,
    node_probe: Option<Arc<AtomicBool>>,
    proxy: SystemProxy,
    mode: Option<NetworkMode>,
    tun: Option<TunManager>,
    tun_may_be_active: bool,
    wfp: bool,
    blocked_listener: Option<TcpListener>,
    holding: bool,
    kill_switch: bool,
    dns: Option<Ipv4Addr>,
    dns_tick: u8,
    issue: Option<String>,
    missed: u8,
    protection_confirmed: bool,
    exit_revision: u64,
    exit_verification: Option<(ExitProbePath, Result<(), String>, Instant)>,
}
#[derive(Serialize)]
struct LoginResult {
    features: PanelFeatures,
    requires_two_factor: bool,
    nodes: Vec<Node>,
    node_error: Option<String>,
    session_error: Option<String>,
}
#[derive(Serialize)]
struct Status {
    platform: &'static str,
    session_invalid: Option<String>,
    connected: bool,
    preparing_tun: bool,
    installing_update: bool,
    protection_confirmed: bool,
    exit_verified: Option<bool>,
    exit_probe_error: Option<String>,
    exit_revision: u64,
    preparation_cancelled: bool,
    selection: Option<usize>,
    auto_node: Option<usize>,
    preferences: Preferences,
    routing_mode: Option<ProxyMode>,
    settings_warning: Option<String>,
    traffic: Option<TrafficView>,
    connected_seconds: Option<u64>,
    mode: Option<NetworkMode>,
    holding: bool,
    kill_switch: bool,
    tun_available: bool,
    tray_available: bool,
    mixed_port: Option<u16>,
    message: Option<String>,
}
#[derive(Serialize)]
struct NodeRefreshResult {
    nodes: Vec<Node>,
    node_error: Option<String>,
}
fn has_entitlement(account: &AccountSummary, now: i64) -> bool {
    !account.banned
        && account.plan_id.is_some()
        && account.quota_bytes > 0
        && account.uploaded_bytes.saturating_add(account.downloaded_bytes) < account.quota_bytes
        && account.expired_at.is_none_or(|at| at > now)
}
fn now_seconds() -> Result<i64, String> {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64)
        .map_err(|_| "设备时间无效".into())
}
impl Session {
    fn matches_panel(&self, panel: &Panel) -> bool {
        self.panel.as_ref().is_some_and(|current| current.same_session(panel))
    }
    fn invalidate_authenticated(&mut self, reason: PanelAuthFailure) {
        // Detach credentials before any cleanup so no concurrent request or
        // reconnection can reuse the invalidated account. Never hide cleanup
        // failures: the signed-out UI retains a safe explicit cleanup action.
        self.panel = None;
        self.guest_panel = None;
        self.entitlement_available = Some(false);
        self.session_invalid = Some(reason.message().into());
        let cleanup = self.disconnect();
        self.replace_nodes(vec![]);
        if let Err(error) = credentials::clear_session(&self.dir) {
            self.session_invalid = Some(format!("{}；{error}", reason.message()));
        }
        if let Err(error) = cleanup {
            self.issue = Some(format!("登录会话已结束，连接清理未完成：{error}"));
        }
    }
    fn begin_authenticated(&mut self) {
        self.session_invalid = None;
        self.entitlement_available = None;
    }
    fn connection_state(&self) -> TrayConnectionState {
        TrayConnectionState::from_flags(
            self.core.is_some(),
            self.mode.is_some(),
            self.holding && self.protection_confirmed,
            self.issue.is_some(),
        )
    }
    fn tray_connection_state(&self) -> TrayConnectionState {
        let local = self.connection_state();
        if !local.connected() {
            return local;
        }
        // Explicit path changes invalidate synchronously; status() also
        // discards results for automatic selection changes. Do not add
        // duplicate core IPC to the one-second native watchdog.
        let verification = self.exit_verification.as_ref()
            .filter(|(path, _, checked)| path.revision == self.exit_revision
                && checked.elapsed() <= Duration::from_secs(150))
            .map(|(_, result, _)| result.is_ok());
        local.with_exit_result(verification)
    }
    fn replace_nodes(&mut self, nodes: Vec<Node>) {
        self.pending_selection = self.preferences.selected_id(&nodes);
        self.nodes = nodes;
    }
    fn save_preferences(&mut self) -> Result<(), String> {
        match self.preferences.save(&self.dir) {
            Ok(()) => {
                self.settings_warning = None;
                Ok(())
            }
            Err(e) => {
                let warning = format!("{e}；当前会话已应用，重启后可能恢复原设置");
                self.settings_warning = Some(warning.clone());
                Err(warning)
            }
        }
    }
    fn settings_ready(&self) -> Result<(), String> {
        if self.panel.is_none() {
            return Err("请先登录".into());
        }
        if self.node_probe.is_some() {
            return Err("测速尚未结束，请先停止测速".into());
        }
        if self.holding || self.issue.is_some() {
            return Err("请先处理连接异常".into());
        }
        Ok(())
    }
    fn invalidate_exit(&mut self) {
        self.exit_revision = self.exit_revision.wrapping_add(1);
        self.exit_verification = None;
    }
    fn mutation_ready(&self) -> Result<(), String> {
        if self.closing { return Err("应用正在退出".into()); }
        if self.installing_update { return Err("正在安装更新，请稍候".into()); }
        if self.preparing_tun { return Err("正在等待 TUN 安装确认".into()); }
        Ok(())
    }
    fn stop_tun(&mut self) -> Result<(), String> {
        if self.tun_may_be_active {
            self.tun.as_ref().ok_or("TUN 控制状态丢失")?.stop()?;
            self.tun_may_be_active = false;
        }
        Ok(())
    }
    fn release_wfp(&mut self) -> Result<(), String> {
        if self.wfp {
            self.tun.as_ref().ok_or("TUN 控制状态丢失")?.set_protection(false)?;
        }
        self.wfp = false;
        Ok(())
    }
    fn set_wfp(&mut self, enabled: bool) -> Result<(), String> {
        if enabled {
            // Retain the attempted ownership on ambiguous failures, so rollback
            // explicitly requests release and never assumes protection is off.
            self.wfp = true;
            self.tun.as_ref().ok_or("TUN 控制状态丢失")?.set_protection(true)?;
        } else {
            self.release_wfp()?;
        }
        Ok(())
    }
    fn disconnect(&mut self) -> Result<(), String> {
        self.preparation_cancelled = true;
        self.invalidate_exit();
        let result = self.disconnect_inner();
        if let Err(ref error) = result {
            self.issue = Some(format!("断开连接未完成：{error}"));
            self.protection_confirmed = self.holding && self.holding_protected();
        }
        result
    }
    fn disconnect_inner(&mut self) -> Result<(), String> {
        if let Some(probe) = &self.node_probe {
            probe.store(true, Ordering::Relaxed);
        }
        // Keep protection until privileged TUN teardown and proxy restoration
        // are confirmed; do not close core or guard on an uncertain stop.
        self.stop_tun()?;
        self.proxy.recover()?;
        self.release_wfp()?;
        self.blocked_listener = None;
        if let Some(core) = self.core.as_mut() {
            core.stop()?;
        }
        self.core = None;
        self.mode = None;
        self.holding = false;
        self.protection_confirmed = false;
        self.issue = None;
        self.dns = None;
        self.dns_tick = 0;
        self.missed = 0;
        self.kill_switch = false;
        self.traffic = TrafficMeter::default();
        self.started_at = None;
        Ok(())
    }
    fn reconfigure_dns(&mut self, dns: DnsMode, physical: Option<&str>) -> Result<(), String> {
        self.invalidate_exit();
        let core = self.core.as_ref().ok_or("主核心未启动")?;
        let counters = core.counters().ok();
        self.traffic.unavailable();
        core.reload_dns(&self.nodes, dns, physical)?;
        self.traffic.new_epoch(counters);
        Ok(())
    }
    fn activate(&mut self, mode: NetworkMode, kill_switch: bool) -> Result<(), String> {
        if self.holding {
            return Err("请先解除当前断网保护".into());
        }
        let port = self.core.as_ref().ok_or("主核心未启动")?.mixed_port();
        if self.mode == Some(mode) {
            if mode == NetworkMode::Tun {
                self.set_wfp(kill_switch)?;
            }
            self.kill_switch = kill_switch;
            return Ok(());
        }
        self.invalidate_exit();
        match mode {
            NetworkMode::System => {
                if self.tun_may_be_active {
                    self.stop_tun()?;
                    self.reconfigure_dns(self.preferences.dns_mode, None)?;
                    self.dns = None;
                }
                self.proxy.enable(port)?;
                self.release_wfp()?;
            }
            NetworkMode::Tun => {
                if self.tun.is_none() {
                    self.tun = Some(TunManager::new(self.exe.clone(), &self.dir)?);
                }
                // Preflight/approval occur before modifying current DNS/proxy.
                // Production commands run prepare() without the session mutex;
                // tests exercise activate() directly with a preinstalled bridge.
                let dns = tun::physical_dns()?;
                self.reconfigure_dns(self.preferences.dns_mode, Some(&dns.to_string()))?;
                self.dns = Some(dns);
                self.tun_may_be_active = true;
                self.tun.as_mut().unwrap().start_prepared(port)?;
                self.set_wfp(kill_switch)?;
                self.proxy.recover()?;
            }
        }
        self.mode = Some(mode);
        if self.started_at.is_none() {
            self.started_at = Some(Instant::now());
        }
        self.kill_switch = kill_switch;
        self.protection_confirmed = false;
        self.issue = None;
        self.missed = 0;
        Ok(())
    }
    fn dns_failure(&mut self, error: String) -> String {
        if self.kill_switch && self.mode == Some(NetworkMode::Tun) && self.wfp {
            self.holding = true;
            self.protection_confirmed = self.holding_protected();
            let message = if self.protection_confirmed { format!("{error}；TUN 断网保护保持中") } else { format!("{error}；TUN 断网保护未确认") };
            self.issue = Some(message.clone());
            return message;
        }
        if self.kill_switch && self.mode == Some(NetworkMode::System) {
            if let Some(core) = self.core.as_ref() {
                let port = core.mixed_port();
                if self.proxy.is_owned(port).unwrap_or(false) {
                    if let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) {
                        if let Ok(addr) = listener.local_addr() {
                            if self.proxy.hold(port, addr.port()).is_ok() {
                                self.blocked_listener = Some(listener);
                                self.holding = true;
                                self.protection_confirmed = true;
                                let message = format!(
                                    "{error}；系统代理断网保护保持中（仅保护使用系统代理的应用）"
                                );
                                self.issue = Some(message.clone());
                                return message;
                            }
                        }
                    }
                }
            }
        }
        self.rollback(error)
    }
    fn rollback(&mut self, error: String) -> String {
        match self.disconnect() {
            Ok(()) => format!("{error}；连接已结束并恢复系统代理"),
            Err(restore) => {
                let text = format!("{error}；恢复未完成：{restore}");
                self.issue = Some(text.clone());
                text
            }
        }
    }
    fn holding_protected(&self) -> bool {
        match self.mode {
            Some(NetworkMode::System) => self.blocked_listener.as_ref()
                .and_then(|l| l.local_addr().ok())
                .is_some_and(|a| self.proxy.is_owned(a.port()).unwrap_or(false)),
            Some(NetworkMode::Tun) => self.wfp && self.tun.as_ref().is_some_and(TunManager::protection_healthy),
            None => false,
        }
    }
    fn check(&mut self) {
        if self.closing {
            return;
        }
        if self.holding {
            let protected = self.holding_protected();
            self.protection_confirmed = protected;
            if !protected {
                self.issue = Some("断网保护未确认；系统代理可能已被其他程序接管或防火墙规则已改变，请检查后断开连接".into());
            }
            return;
        }
        let Some(core) = self.core.as_ref() else {
            return;
        };
        let port = core.mixed_port();
        let core_healthy = core.ready();
        let layer_healthy = match self.mode {
            Some(NetworkMode::System) => self.proxy.is_owned(port).unwrap_or(false),
            Some(NetworkMode::Tun) => (!self.kill_switch || self.wfp) && self.tun.as_ref().is_some_and(|t| t.ready_with_protection(self.kill_switch)),
            None => false,
        };
        if core_healthy && layer_healthy {
            match core.counters() {
                Ok(c) => self.traffic.observe(Instant::now(), c),
                Err(_) => self.traffic.unavailable(),
            }
            self.missed = 0;
            if self.mode == Some(NetworkMode::Tun) {
                self.dns_tick = (self.dns_tick + 1) % 5;
                if self.dns_tick == 0 {
                    match tun::physical_dns() {
                        Ok(dns) => {
                        if cfg!(target_os="macos") && self.settings_warning.as_deref()==Some("macOS physical DNS temporarily unavailable") { self.settings_warning=None; }
                        if self.dns != Some(dns) {
                            if self
                                .reconfigure_dns(self.preferences.dns_mode, Some(&dns.to_string()))
                                .is_ok()
                            {
                                self.dns = Some(dns);
                            } else {
                                self.issue =
                                    Some(self.dns_failure("网络变化后的 DNS 更新失败".into()));
                            }
                        }
                        }
                        Err(_) if cfg!(target_os="macos") => {
                            self.invalidate_exit();
                            self.settings_warning=Some("macOS physical DNS temporarily unavailable".into());
                        }
                        Err(_) => {}
                    }
                }
            }
            return;
        }
        self.traffic.unavailable();
        self.missed = self.missed.saturating_add(1);
        if self.missed < 3 {
            return;
        }
        if self.kill_switch && self.mode == Some(NetworkMode::Tun) && self.wfp {
            // WFP remains owned until an explicit disconnect is confirmed.
            self.holding = true;
            self.protection_confirmed = self.holding_protected();
            self.issue = Some(if self.protection_confirmed { "连接异常，TUN 断网保护保持中".into() } else { "连接异常，TUN 断网保护未确认".into() });
            return;
        }
        if self.kill_switch
            && self.mode == Some(NetworkMode::System)
            && layer_healthy
            && !core_healthy
        {
            let holding =
                TcpListener::bind(("127.0.0.1", 0)).and_then(|l| Ok((l.local_addr()?.port(), l)));
            if let Ok((blocked, listener)) = holding {
                match self.proxy.hold(port, blocked) {
                    Ok(()) => {
                        self.blocked_listener = Some(listener);
                        self.holding = true;
                        self.protection_confirmed = true;
                        self.issue = Some(
                            "连接异常，系统代理断网保护保持中（仅保护使用系统代理的应用）".into(),
                        );
                        return;
                    }
                    Err(e) => {
                        self.issue = Some(format!("无法确认断网保护：{e}"));
                    }
                }
            }
        }
        self.issue = Some(match self.disconnect() {
            Ok(()) => "连接异常，已结束连接并恢复系统代理".into(),
            Err(e) => format!("连接异常，恢复未完成：{e}"),
        });
    }
}
async fn blocking<T: Send + 'static>(
    state: Shared,
    action: impl FnOnce(&mut Session) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
        s.mutation_ready()?;
        action(&mut s)
    })
    .await
    .map_err(|_| "本地任务执行失败")?
}
// UAC consent is interactive and ShellExecuteEx itself can wait on the prompt.
// Reserve network mutation under the mutex, then release it while preparing.
// Status/watchdog/disconnect remain responsive; a cancelled preparation can
// install an idle service, but can never activate TUN or change DNS/proxy.
async fn network_action<T: Send + 'static>(
    state: Shared,
    needs_prepare: impl FnOnce(&Session) -> bool + Send + 'static,
    action: impl FnOnce(&mut Session) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
        s.mutation_ready()?;
        s.settings_ready()?;
        if needs_prepare(&s) {
            if !tun::available_for_preview(&s.exe) {
                return Err(if cfg!(target_os="macos"){ "macOS TUN 尚未完成授权及网络保护验证" } else { "TUN 需要安全安装后才可用" }.into());
            }
            let mut manager = match s.tun.take() {
                Some(manager) => manager,
                None => TunManager::new(s.exe.clone(), &s.dir)?,
            };
            s.preparing_tun = true;
            s.preparation_cancelled = false;
            drop(s);
            let prepared = manager.prepare();
            s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
            s.tun = Some(manager);
            s.preparing_tun = false;
            if s.closing || s.preparation_cancelled {
                return Err("TUN 操作已取消".into());
            }
            prepared?;
            s.mutation_ready()?;
            s.settings_ready()?;
        }
        action(&mut s)
    }).await.map_err(|_| "本地任务执行失败")?
}
fn signed_panel() -> Result<Panel, String> {
    let url = option_env!("LITCHI_CONFIG_URL").unwrap_or("");
    let key = option_env!("LITCHI_SIGNING_PUBLIC_KEY").unwrap_or("");
    let previous = option_env!("LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY").unwrap_or("");
    if url.is_empty() || key.is_empty() {
        return Err("此预览缺少已签名的面板配置".into());
    }
    Panel::fetch_signed(url, &[key, previous])
}

#[tauri::command]
async fn restore_session(state: State<'_, Shared>) -> Result<Option<LoginResult>, String> {
    blocking(state.inner().clone(), |s| {
        if s.core.is_some() || s.panel.is_some() {
            return Err("当前已有会话".into());
        }
        let Some(saved) = credentials::load_session(&s.dir)? else {
            return Ok(None);
        };
        let mut candidate = signed_panel()?;
        match candidate.restore_session(saved) {
            Ok(true) => {},
            Ok(false) => {
                credentials::clear_session(&s.dir)?;
                return Err("保存的会话已失效，请重新登录".into());
            }
            Err(e) => {
                if let Some(reason) = classify_panel_auth_error(&e) {
                    s.invalidate_authenticated(reason);
                }
                return Err(e);
            }
        }
        let (nodes, node_error) = match candidate.nodes() {
            Ok(nodes) => (nodes, None),
            Err(e) => {
                if let Some(reason) = classify_panel_auth_error(&e) {
                    s.invalidate_authenticated(reason);
                    return Err(e);
                }
                (vec![], Some(e))
            },
        };
        let features = candidate.features();
        s.begin_authenticated();
        s.replace_nodes(nodes.clone());
        s.panel = Some(candidate);
        Ok(Some(LoginResult {
            features,
            requires_two_factor: false,
            nodes,
            node_error,
            session_error: None,
        }))
    })
    .await
}
#[tauri::command]
async fn auth_config(state: State<'_, Shared>) -> Result<GuestConfig, String> {
    blocking(state.inner().clone(), |s| {
        let mut panel = signed_panel()?;
        let guest = panel.guest_config()?;
        s.guest_panel = Some(panel);
        Ok(guest)
    })
    .await
}
#[tauri::command]
async fn send_email_code(state: State<'_, Shared>, email: String) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.guest_panel
            .as_ref()
            .ok_or("请先加载认证配置")?
            .send_email_code(&email)
    })
    .await
}
#[tauri::command]
async fn register_account(
    state: State<'_, Shared>,
    email: String,
    password: String,
    email_code: Option<String>,
    invite_code: Option<String>,
) -> Result<LoginResult, String> {
    blocking(state.inner().clone(), move |s| {
        if s.node_probe.is_some() {
            return Err("测速尚未结束，请先停止测速".into());
        }
        if s.core.is_some() {
            return Err("请先断开连接".into());
        }
        credentials::clear_session(&s.dir)?;
        let mut panel = s.guest_panel.as_ref().ok_or("请先加载认证配置")?.clone();
        panel.register(
            &email,
            &password,
            email_code.as_deref(),
            invite_code.as_deref(),
        )?;
        let (nodes, node_error) = match panel.nodes() {
            Ok(nodes) => (nodes, None),
            Err(err) => {
                if let Some(reason) = classify_panel_auth_error(&err) {
                    s.invalidate_authenticated(reason);
                    return Err(err);
                }
                (vec![], Some(err))
            },
        };
        let features = panel.features();
        let session_error = panel
            .saved_session()
            .and_then(|saved| credentials::save_session(&s.dir, &saved))
            .err();
        s.guest_panel = None;
        s.begin_authenticated();
        s.panel = Some(panel);
        s.replace_nodes(nodes.clone());
        Ok(LoginResult {
            features,
            requires_two_factor: false,
            nodes,
            node_error,
            session_error,
        })
    })
    .await
}
#[tauri::command]
async fn reset_password(
    state: State<'_, Shared>,
    email: String,
    password: String,
    email_code: String,
) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.guest_panel
            .as_ref()
            .ok_or("请先加载认证配置")?
            .reset_password(&email, &password, &email_code)
    })
    .await
}
#[tauri::command]
async fn open_auth_page(state: State<'_, Shared>, page: String) -> Result<(), String> {
    // Only backend-provided official site/terms; never an arbitrary renderer URL.
    blocking(state.inner().clone(), move |s| {
        let mut panel = s.guest_panel.as_ref().ok_or("请先加载认证配置")?.clone();
        let url = panel.guest_config()?.official_page(&page)?;
        commerce::open_https_url(&url)
    })
    .await
}
#[tauri::command]
async fn login(
    state: State<'_, Shared>,
    email: String,
    password: String,
) -> Result<LoginResult, String> {
    blocking(state.inner().clone(), move |s| {
        if s.core.is_some() {
            return Err("请先断开连接".into());
        }
        credentials::clear_session(&s.dir)?;
        let mut candidate = signed_panel()?;
        let requires_two_factor = candidate.login(&email, &password)?;
        let (nodes, node_error) = if requires_two_factor {
            (vec![], None)
        } else {
            match candidate.nodes() {
                Ok(nodes) => (nodes, None),
                Err(e) => {
                    if let Some(reason) = classify_panel_auth_error(&e) {
                        s.invalidate_authenticated(reason);
                        return Err(e);
                    }
                    (vec![], Some(e))
                },
            }
        };
        let session_error = if requires_two_factor {
            None
        } else {
            candidate
                .saved_session()
                .and_then(|saved| credentials::save_session(&s.dir, &saved))
                .err()
        };
        let features = candidate.features();
        if !requires_two_factor {
            s.begin_authenticated();
        }
        s.panel = Some(candidate);
        s.replace_nodes(nodes.clone());
        Ok(LoginResult {
            features,
            requires_two_factor,
            nodes,
            node_error,
            session_error,
        })
    })
    .await
}
#[tauri::command]
async fn login_two_factor(state: State<'_, Shared>, code: String) -> Result<LoginResult, String> {
    blocking(state.inner().clone(), move |s| {
        let panel = s.panel.as_mut().ok_or("请重新登录")?;
        panel.login_two_factor(&code)?;
        let (nodes, node_error) = match panel.nodes() {
            Ok(nodes) => (nodes, None),
            Err(e) => {
                if let Some(reason) = classify_panel_auth_error(&e) {
                    s.invalidate_authenticated(reason);
                    return Err(e);
                }
                (vec![], Some(e))
            },
        };
        let features = panel.features();
        let session_error = panel
            .saved_session()
            .and_then(|saved| credentials::save_session(&s.dir, &saved))
            .err();
        s.begin_authenticated();
        s.replace_nodes(nodes.clone());
        Ok(LoginResult {
            features,
            requires_two_factor: false,
            nodes,
            node_error,
            session_error,
        })
    })
    .await
}
#[tauri::command]
async fn refresh_nodes(state: State<'_, Shared>) -> Result<NodeRefreshResult, String> {
    let shared = state.inner().clone();
    // The old node IDs cannot be changed while a live core references them.
    {
        let s = shared.lock().map_err(|_| "应用状态损坏，请重启")?;
        s.mutation_ready()?;
        if s.node_probe.is_some() || s.core.is_some() || s.holding || s.issue.is_some() {
            return Err("请先断开连接并停止测速".into());
        }
    }
    let (identity, result, available) = read_panel(shared.clone(), |panel| {
        let account = panel.account()?;
        let available = has_entitlement(&account, now_seconds()?);
        let result = if !available {
            // Explicit verified entitlement absence, not a failed request.
            NodeRefreshResult { nodes: vec![], node_error: Some("当前订阅不可用，请检查套餐及剩余流量".into()) }
        } else {
            NodeRefreshResult { nodes: panel.nodes()?, node_error: None }
        };
        Ok((panel, result, available))
    }).await?;
    blocking(shared, move |s| {
        if !s.matches_panel(&identity) {
            return Err("会话已切换，请重新核对操作结果".into());
        }
        if s.node_probe.is_some() || s.core.is_some() || s.holding || s.issue.is_some() {
            return Err("请先断开连接并停止测速".into());
        }
        s.entitlement_available = Some(available);
        s.replace_nodes(result.nodes.clone());
        Ok(result)
    }).await
}
// Clone the authenticated panel handle outside the network lifecycle lock.
async fn read_panel<T: Send + 'static>(
    state: Shared,
    op: impl FnOnce(Panel) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let panel = {
            let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
            s.mutation_ready()?;
            let panel = s.panel.clone().ok_or("请先登录")?;
            s.panel_ops += 1;
            panel
        };
        struct Done(Shared);
        impl Drop for Done {
            fn drop(&mut self) {
                if let Ok(mut s) = self.0.lock() { s.panel_ops -= 1; }
            }
        }
        let _done = Done(state.clone());
        let result = op(panel.clone());
        let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
        if !s.matches_panel(&panel) {
            return Err("会话已切换，请重新核对操作结果".into());
        }
        if let Err(error) = &result {
            if let Some(reason) = classify_panel_auth_error(error) {
                s.invalidate_authenticated(reason);
            }
        }
        result
    })
    .await
    .map_err(|_| "本地任务执行失败")?
}
#[tauri::command]
async fn cancel_tun_preparation(state: State<'_, Shared>) -> Result<(), String> {
    let mut s=state.inner().lock().map_err(|_| "应用状态损坏，请重启")?;
    if s.preparing_tun { s.preparation_cancelled = true; }
    Ok(())
}
#[tauri::command]
async fn check_session(state: State<'_, Shared>) -> Result<(), String> {
    read_panel(state.inner().clone(), |panel| panel.check_session()).await
}
#[tauri::command]
async fn account(state: State<'_, Shared>) -> Result<AccountSummary, String> {
    let shared = state.inner().clone();
    let (identity, account) = read_panel(shared.clone(), |panel| {
        let account = panel.account()?;
        Ok((panel, account))
    }).await?;
    let mut s = shared.lock().map_err(|_| "应用状态损坏，请重启")?;
    if !s.matches_panel(&identity) {
        return Err("会话已切换，请重新核对操作结果".into());
    }
    s.entitlement_available = Some(has_entitlement(&account, now_seconds()?));
    Ok(account)
}
#[tauri::command]
async fn catalog(state: State<'_, Shared>) -> Result<Catalog, String> {
    read_panel(state.inner().clone(), |panel| panel.catalog()).await
}
#[tauri::command]
async fn orders(state: State<'_, Shared>) -> Result<Vec<Order>, String> {
    read_panel(state.inner().clone(), |p| p.orders()).await
}
#[tauri::command]
async fn order_detail(state: State<'_, Shared>, trade_no: String) -> Result<Order, String> {
    read_panel(state.inner().clone(), move |p| p.order_detail(&trade_no)).await
}
#[tauri::command]
async fn payment_methods(state: State<'_, Shared>) -> Result<Vec<PaymentMethod>, String> {
    read_panel(state.inner().clone(), |p| p.payment_methods()).await
}
#[tauri::command]
async fn check_coupon(
    state: State<'_, Shared>,
    code: String,
    plan_id: i64,
    period: String,
) -> Result<Coupon, String> {
    read_panel(state.inner().clone(), move |p| {
        p.coupon(&code, plan_id, &period)
    })
    .await
}
#[tauri::command]
async fn create_order(
    state: State<'_, Shared>,
    plan_id: i64,
    period: String,
    coupon_code: Option<String>,
    expected_price: i64,
) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| {
        p.create_order(plan_id, &period, coupon_code.as_deref(), expected_price)
    })
    .await
}
#[tauri::command]
async fn create_topup(state: State<'_, Shared>, amount_cents: i64) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| p.topup(amount_cents)).await
}
#[tauri::command]
async fn cancel_order(state: State<'_, Shared>, trade_no: String) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.cancel_order(&trade_no)).await
}
#[tauri::command]
async fn checkout_order(
    state: State<'_, Shared>,
    trade_no: String,
    method: Option<i64>,
    expected_payable: i64,
) -> Result<Checkout, String> {
    read_panel(state.inner().clone(), move |p| {
        let result = p.checkout(&trade_no, method, expected_payable)?;
        if let Checkout::Redirect { url } = &result {
            commerce::open_https_url(url)
                .map_err(|_| "支付链接已生成，但系统浏览器打开失败，请先核对订单")?;
        }
        Ok(result)
    })
    .await
}
#[derive(Serialize)]
struct SubscriptionResetResult {
    confirmed: bool,
    nodes: Vec<Node>,
    reset_error: Option<String>,
    node_error: Option<String>,
}
#[tauri::command]
async fn reset_subscription(state: State<'_, Shared>) -> Result<SubscriptionResetResult, String> {
    blocking(state.inner().clone(), |s| {
        if s.node_probe.is_some() {
            return Err("测速尚未结束，请先停止测速".into());
        }
        let panel = s.panel.clone().ok_or("请先登录")?;
        // Disconnect first; if cleanup fails, do not rotate credentials.
        s.disconnect()?;
        s.replace_nodes(vec![]);
        // Even a failed/ambiguous rotation may have changed server credentials.
        // Discard old cached outbounds and only accept a fresh actual profile.
        let result = panel.reset_subscription();
        if let Some(reason) = result.as_ref().err().and_then(|error| classify_panel_auth_error(error)) {
            s.invalidate_authenticated(reason);
            return Err(reason.message().into());
        }
        let confirmed = result.is_ok();
        let reset_error = result.err();
        let node_error = match panel.nodes() {
            Ok(nodes) => {
                s.replace_nodes(nodes);
                None
            }
            Err(error) => {
                if let Some(reason) = classify_panel_auth_error(&error) {
                    s.invalidate_authenticated(reason);
                    return Err(error);
                }
                Some(error)
            },
        };
        Ok(SubscriptionResetResult {
            confirmed,
            nodes: s.nodes.clone(),
            reset_error,
            node_error,
        })
    })
    .await
}
#[tauri::command]
async fn telegram_status(state: State<'_, Shared>) -> Result<TelegramStatus, String> {
    read_panel(state.inner().clone(), |p| p.telegram_status()).await
}
#[tauri::command]
async fn copy_telegram_bind(
    state: State<'_, Shared>,
    window: tauri::WebviewWindow,
) -> Result<(), String> {
    #[cfg(windows)]
    let owner = window.hwnd().map_err(|_| "无法取得窗口句柄")?.0 as usize;
    #[cfg(target_os = "macos")]
    let owner = { drop(window); 0 };
    let shared = state.inner().clone();
    let (identity, command) = read_panel(shared.clone(), |panel| {
        let command = panel.telegram_bind_command()?;
        Ok((panel, command))
    }).await?;
    blocking(shared, move |s| {
        if !s.matches_panel(&identity) {
            return Err("会话已切换，请重新核对操作结果".into());
        }
        telegram::copy_bind_command(owner, &command)
    }).await
}
#[tauri::command]
async fn open_telegram(state: State<'_, Shared>) -> Result<(), String> {
    read_panel(state.inner().clone(), |p| {
        let username = p.telegram_bot_username()?;
        commerce::open_https_url(&format!("https://t.me/{username}"))
    })
    .await
}
#[tauri::command]
async fn account_reminders(
    state: State<'_, Shared>,
) -> Result<litchi_native::security::Reminders, String> {
    read_panel(state.inner().clone(), |p| p.reminders()).await
}
#[tauri::command]
async fn update_reminder(
    state: State<'_, Shared>,
    field: String,
    enabled: bool,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.update_reminder(&field, enabled)
    })
    .await
}
#[tauri::command]
async fn account_sessions(
    state: State<'_, Shared>,
) -> Result<Vec<litchi_native::security::AccountSession>, String> {
    read_panel(state.inner().clone(), |p| p.sessions()).await
}
#[tauri::command]
async fn revoke_other_session(state: State<'_, Shared>, id: String) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.revoke_other_session(&id)).await
}
#[tauri::command]
async fn change_password(
    state: State<'_, Shared>,
    old: String,
    new_password: String,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.change_password(&old, &new_password)
    })
    .await
}
#[tauri::command]
async fn traffic_records(
    state: State<'_, Shared>,
) -> Result<Vec<litchi_native::security::TrafficRecord>, String> {
    read_panel(state.inner().clone(), |p| p.traffic_records()).await
}
#[tauri::command]
async fn gift_check(
    state: State<'_, Shared>,
    raw: String,
) -> Result<litchi_native::benefits::GiftPreview, String> {
    read_panel(state.inner().clone(), move |p| p.gift_check(&raw)).await
}
#[tauri::command]
async fn gift_redeem(
    state: State<'_, Shared>,
    raw: String,
) -> Result<litchi_native::benefits::GiftReceipt, String> {
    read_panel(state.inner().clone(), move |p| p.gift_redeem(&raw)).await
}
#[tauri::command]
async fn invite_info(
    state: State<'_, Shared>,
) -> Result<litchi_native::benefits::InviteInfo, String> {
    read_panel(state.inner().clone(), move |p| p.invite_info()).await
}
#[tauri::command]
async fn invite_config(
    state: State<'_, Shared>,
) -> Result<litchi_native::benefits::InviteConfig, String> {
    read_panel(state.inner().clone(), move |p| p.invite_config()).await
}
#[tauri::command]
async fn invite_link(state: State<'_, Shared>, code: String) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| p.invite_link(&code)).await
}
#[tauri::command]
async fn invite_create(state: State<'_, Shared>) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.invite_create()).await
}
#[tauri::command]
async fn commission_details(
    state: State<'_, Shared>,
    page: i64,
) -> Result<litchi_native::benefits::CommissionPage, String> {
    read_panel(state.inner().clone(), move |p| p.commission_details(page)).await
}
#[tauri::command]
async fn transfer_commission(state: State<'_, Shared>, amount: i64) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.transfer_commission(amount)
    })
    .await
}
#[tauri::command]
async fn request_withdrawal(
    state: State<'_, Shared>,
    method: String,
    account: String,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.request_withdrawal(&method, &account)
    })
    .await
}
#[tauri::command]
async fn tickets(state: State<'_, Shared>) -> Result<Vec<Ticket>, String> {
    read_panel(state.inner().clone(), |p| p.tickets()).await
}
#[tauri::command]
async fn ticket_detail(state: State<'_, Shared>, id: i64) -> Result<Ticket, String> {
    read_panel(state.inner().clone(), move |p| p.ticket(id)).await
}
#[tauri::command]
async fn ticket_image_enabled(state: State<'_, Shared>) -> Result<bool, String> {
    read_panel(state.inner().clone(), |p| p.ticket_image_enabled()).await
}
#[tauri::command]
async fn upload_ticket_image(
    state: State<'_, Shared>,
    encoded: String,
) -> Result<TicketUpload, String> {
    read_panel(state.inner().clone(), move |p| {
        p.upload_ticket_image_encoded(&encoded)
    })
    .await
}
#[tauri::command]
async fn ticket_image(state: State<'_, Shared>, path: String) -> Result<String, String> {
    read_panel(state.inner().clone(), move |p| p.ticket_image(&path)).await
}
#[tauri::command]
async fn create_ticket(
    state: State<'_, Shared>,
    subject: String,
    level: i16,
    message: String,
    images: Vec<String>,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.create_ticket(&subject, level, &message, &images)
    })
    .await
}
#[tauri::command]
async fn reply_ticket(
    state: State<'_, Shared>,
    id: i64,
    message: String,
    images: Vec<String>,
) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| {
        p.reply_ticket(id, &message, &images)
    })
    .await
}
#[tauri::command]
async fn close_ticket(state: State<'_, Shared>, id: i64) -> Result<(), String> {
    read_panel(state.inner().clone(), move |p| p.close_ticket(id)).await
}
#[tauri::command]
async fn notices(state: State<'_, Shared>, page: i64) -> Result<NoticePage, String> {
    read_panel(state.inner().clone(), move |p| p.notices(page)).await
}
#[tauri::command]
async fn popup_notice(state: State<'_, Shared>) -> Result<Option<Notice>, String> {
    read_panel(state.inner().clone(), |p| p.popup_notice()).await
}
#[tauri::command]
async fn knowledge(
    state: State<'_, Shared>,
    keyword: String,
    language: String,
) -> Result<std::collections::BTreeMap<String, Vec<Knowledge>>, String> {
    read_panel(state.inner().clone(), move |p| {
        p.knowledge(&keyword, &language)
    })
    .await
}
#[tauri::command]
async fn knowledge_detail(state: State<'_, Shared>, id: i64) -> Result<Knowledge, String> {
    read_panel(state.inner().clone(), move |p| p.knowledge_detail(id)).await
}
#[tauri::command]
fn open_support_link(url: String) -> Result<(), String> {
    commerce::open_https_url(&url)
}
#[tauri::command]
async fn select_node(state: State<'_, Shared>, id: usize) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.settings_ready()?;
        let mut next = s.preferences.clone();
        let unique = next.select(&s.nodes, id)?;
        let close_error = if let Some(core) = s.core.as_ref() {
            let previous = core.current_selection()?;
            core.select_node(&s.nodes, id)?;
            if previous != id {
                core.close_connections().err()
            } else {
                None
            }
        } else {
            None
        };
        s.invalidate_exit();
        s.pending_selection = Some(id);
        s.preferences = next;
        s.save_preferences()?;
        if !unique {
            s.settings_warning = Some("节点名称重复，本次选择有效，刷新或重启后自动选择".into());
        }
        if let Some(e) = close_error {
            return Err(format!("节点已切换；{e}"));
        }
        Ok(())
    })
    .await
}
#[tauri::command]
async fn cancel_node_probe(state: State<'_, Shared>) -> Result<(), String> {
    blocking(state.inner().clone(), |s| {
        if let Some(probe) = &s.node_probe {
            probe.store(true, Ordering::Relaxed)
        }
        Ok(())
    })
    .await
}
#[tauri::command]
async fn test_node_delays(
    state: State<'_, Shared>,
    app: tauri::AppHandle,
    ids: Vec<usize>,
) -> Result<bool, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (exe, dir, nodes, existing, cancel) = {
            let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
            s.mutation_ready()?;
            if s.panel.is_none() || s.holding || s.issue.is_some() {
                return Err("当前连接状态不可测速".into());
            }
            if s.node_probe.is_some() {
                return Err("测速已在进行".into());
            }
            if ids.is_empty() || ids.len() > s.nodes.len() {
                return Err("测速节点无效".into());
            }
            let mut seen = std::collections::HashSet::new();
            let nodes = ids
                .iter()
                .map(|id| {
                    if !seen.insert(*id) {
                        return Err("重复测速节点".to_owned());
                    }
                    s.nodes
                        .iter()
                        .find(|n| n.id == *id)
                        .cloned()
                        .ok_or("测速节点已不存在".to_owned())
                })
                .collect::<Result<Vec<_>, _>>()?;
            let cancel = Arc::new(AtomicBool::new(false));
            s.node_probe = Some(cancel.clone());
            (
                s.exe.clone(),
                s.dir.clone(),
                nodes,
                s.core.as_ref().map(|c| c.probe_handle()),
                cancel,
            )
        };
        struct Clear(Shared, Arc<AtomicBool>);
        impl Drop for Clear {
            fn drop(&mut self) {
                if let Ok(mut s) = self.0.lock() {
                    if s.node_probe
                        .as_ref()
                        .is_some_and(|c| Arc::ptr_eq(c, &self.1))
                    {
                        s.node_probe = None
                    }
                }
            }
        }
        let _clear = Clear(state, cancel.clone());
        let mut temporary = None;
        let probe = if let Some(handle) = existing {
            handle
        } else {
            let core = RunningCore::start_probe(&exe, &dir, &nodes)?;
            let handle = core.probe_handle();
            temporary = Some(core);
            handle
        };
        // Bounded batches, progressive actual results; no state mutex held
        // while the core does network I/O. User may disconnect or cancel.
        for batch in ids.chunks(5) {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let results = probe.delays_at(batch, "https://www.gstatic.com/generate_204");
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            app.emit("node-delays", results)
                .map_err(|_| "测速结果通知失败")?;
        }
        if let Some(mut core) = temporary {
            core.stop()?
        }
        Ok(!cancel.load(Ordering::Relaxed))
    })
    .await
    .map_err(|_| "测速任务执行失败")?
}
#[tauri::command]
async fn connect(state: State<'_, Shared>) -> Result<(), String> {
    network_action(state.inner().clone(), |s| s.core.is_none() && s.preferences.network_mode == NetworkMode::Tun, move |s| {
        s.settings_ready()?;
        if s.entitlement_available.is_none() { return Err("账户订阅权益尚未确认，请先刷新账户".into()); }
        if s.entitlement_available == Some(false) {
            return Err("当前订阅不可用，请检查套餐及剩余流量".into());
        }
        if s.core.is_some() {
            return Err("请先断开已有连接".into());
        }
        let id = s.pending_selection.ok_or("请先选择节点")?;
        let mode = s.preferences.network_mode;
        let kill_switch = s.preferences.kill_switch;
        #[cfg(target_os = "macos")]
        if kill_switch { return Err("macOS 尚未完成断网保护验证".into()); }
        if mode == NetworkMode::Tun && !tun::available_for_preview(&s.exe) {
            return Err(if cfg!(target_os="macos"){ "macOS TUN 尚未完成授权及网络保护验证" } else { "TUN 需要安全安装后才可用，请选择系统代理" }.into());
        }
        s.proxy.recover()?;
        s.core = Some(RunningCore::start(
            &s.exe,
            &s.dir,
            &s.nodes,
            id,
            s.preferences.proxy_mode,
            s.preferences.dns_mode,
        )?);
        if let Err(e) = s.activate(mode, kill_switch) {
            return Err(s.rollback(e));
        }
        Ok(())
    })
    .await
}
#[tauri::command]
async fn switch_network(
    state: State<'_, Shared>,
    mode: NetworkMode,
    kill_switch: bool,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    if kill_switch { return Err("macOS 尚未完成全设备断网保护验证".into()); }
    network_action(state.inner().clone(), move |s| s.core.is_some() && mode == NetworkMode::Tun && s.mode != Some(mode), move |s| {
        s.settings_ready()?;
        if mode == NetworkMode::Tun && !tun::available_for_preview(&s.exe) {
            return Err(if cfg!(target_os="macos"){ "macOS TUN 尚未完成授权及网络保护验证" } else { "TUN 需要安全安装后才可用" }.into());
        }
        if s.core.is_some() {
            if s.mode.is_none() {
                return Err("连接状态未确认".into());
            }
            if let Err(e) = s.activate(mode, kill_switch) {
                return Err(s.rollback(e));
            }
        }
        s.preferences.network_mode = mode;
        s.preferences.kill_switch = kill_switch;
        s.save_preferences()
    })
    .await
}
#[tauri::command]
async fn set_routing_mode(state: State<'_, Shared>, mode: ProxyMode) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.settings_ready()?;
        let close_error = if let Some(core) = s.core.as_ref() {
            let previous = core.current_mode()?;
            core.set_mode(mode)?;
            if previous != mode {
                core.close_connections().err()
            } else {
                None
            }
        } else {
            None
        };
        s.invalidate_exit();
        s.preferences.proxy_mode = mode;
        s.save_preferences()?;
        if let Some(e) = close_error {
            return Err(format!("代理模式已切换；{e}"));
        }
        Ok(())
    })
    .await
}
#[tauri::command]
async fn set_dns_mode(state: State<'_, Shared>, mode: DnsMode) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.settings_ready()?;
        if mode != s.preferences.dns_mode {
            if s.core.is_some() {
                let physical = s.dns.map(|ip| ip.to_string());
                if let Err(e) = s.reconfigure_dns(mode, physical.as_deref()) {
                    return Err(s.dns_failure(e));
                }
            }
            s.preferences.dns_mode = mode;
        }
        s.save_preferences()
    })
    .await
}
#[tauri::command]
async fn disconnect(state: State<'_, Shared>) -> Result<(), String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
        if s.closing || s.installing_update { return Err("应用正在退出或更新".into()); }
        s.disconnect()
    }).await.map_err(|_| "本地任务执行失败")?
}
#[tauri::command]
async fn logout(state: State<'_, Shared>) -> Result<Option<String>, String> {
    let panel = blocking(state.inner().clone(), |s| {
        if s.node_probe.is_some() {
            return Err("测速尚未结束，请先停止测速".into());
        }
        if s.panel_ops > 0 {
            return Err("账户请求尚未结束，请稍后退出".into());
        }
        s.disconnect()?;
        credentials::clear_session(&s.dir)?;
        let panel = s.panel.take();
        s.replace_nodes(vec![]);
        s.guest_panel = None;
        s.session_invalid = None;
        s.entitlement_available = None;
        Ok(panel)
    }).await?;
    tauri::async_runtime::spawn_blocking(move || {
        Ok(panel.and_then(|p| p.revoke_current().err())
            .filter(|error| classify_panel_auth_error(error).is_none())
            .map(|err| format!("已退出本机登录，但服务端会话撤销未确认：{err}")))
    }).await.map_err(|_| "退出会话确认任务失败".to_owned())?
}
#[derive(Serialize)]
struct About {
    updates_configured: bool,
    app_version: String,
    core_version: Option<String>,
    core_error: Option<String>,
}
#[tauri::command]
async fn about(state: State<'_, Shared>, app: AppHandle) -> Result<About, String> {
    let exe = {
        state
            .inner()
            .lock()
            .map_err(|_| "应用状态损坏，请重启")?
            .exe
            .clone()
    };
    let app_version = app.package_info().version.to_string();
    let result =
        tauri::async_runtime::spawn_blocking(move || litchi_native::core::executable_version(&exe))
            .await
            .map_err(|_| "核心版本读取失败")?;
    Ok(match result {
        Ok(version) => About {
            updates_configured: preview_manifest_url() != "",
            app_version,
            core_version: Some(version),
            core_error: None,
        },
        Err(error) => About {
            updates_configured: preview_manifest_url() != "",
            app_version,
            core_version: None,
            core_error: Some(error),
        },
    })
}
fn preview_manifest_url() -> &'static str {
    // Never derive from production's Flutter update.json.
    #[cfg(windows)]
    { option_env!("LITCHI_PREVIEW_UPDATE_URL").unwrap_or("") }
    #[cfg(target_os="macos")]
    { "" }
}
fn update_source() -> Result<Option<UpdateSource>, String> {
    UpdateSource::configured(
        preview_manifest_url(),
        option_env!("LITCHI_SIGNING_PUBLIC_KEY").unwrap_or(""),
        option_env!("LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY").unwrap_or(""),
    )
}
fn signed_updates_enabled() -> Result<bool, String> {
    let config = Panel::fetch_signed_payload(
        option_env!("LITCHI_CONFIG_URL").unwrap_or(""),
        &[
            option_env!("LITCHI_SIGNING_PUBLIC_KEY").unwrap_or(""),
            option_env!("LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY").unwrap_or(""),
        ],
    )?;
    match config.get("update_enabled") {
        None => Ok(true),
        Some(value) => value.as_bool().ok_or("更新开关配置无效".into()),
    }
}
#[tauri::command]
async fn check_updates(app: AppHandle) -> Result<UpdateCheck, String> {
    let version = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(source) = update_source()? else {
            return Ok(UpdateCheck::Unconfigured);
        };
        if !signed_updates_enabled()? {
            return Ok(UpdateCheck::Disabled);
        }
        source.check(&version)
    })
    .await
    .map_err(|_| "更新检查任务失败")?
}
#[tauri::command]
async fn set_auto_update(state: State<'_, Shared>, enabled: bool) -> Result<(), String> {
    #[cfg(target_os="macos")]
    if enabled { return Err("macOS 安全更新渠道尚未配置".into()); }
    blocking(state.inner().clone(), move |s| {
        s.preferences.auto_update = enabled;
        s.save_preferences()
    })
    .await
}
#[cfg(windows)]
#[tauri::command]
async fn install_update(
    state: State<'_, Shared>,
    app: AppHandle,
    expected_version: String,
) -> Result<(), String> {
    let shared = state.inner().clone();
    let install_guard = app.state::<UpdateInstallGuard>().inner().0.clone();
    let quit_guard = app.state::<QuitGuard>().inner().0.clone();
    if install_guard.swap(true, Ordering::AcqRel) {
        return Err("正在下载安装包".into());
    }
    let version = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        struct Reset(Arc<AtomicBool>, Shared, bool);
        impl Drop for Reset {
            fn drop(&mut self) {
                self.0.store(false, Ordering::Release);
                if self.2 {
                    if let Ok(mut s) = self.1.lock() { s.installing_update = false; }
                }
            }
        }
        let mut reset = Reset(install_guard, shared.clone(), false);
        let dir = {
            let mut s = shared.lock().map_err(|_| "应用状态损坏，请重启")?;
            s.mutation_ready()?;
            if s.panel_ops != 0 || s.node_probe.is_some() {
                return Err("当前有业务请求或测速进行中，请完成后更新".into());
            }
            s.installing_update = true;
            reset.2 = true;
            s.dir.clone()
        };
        let source = update_source()?.ok_or("预览更新渠道未配置")?;
        if !signed_updates_enabled()? {
            return Err("更新已关闭".into());
        }
        let mut installer = source.download(&version, &expected_version, &dir)?;
        if quit_guard.swap(true, Ordering::AcqRel) {
            return Err("应用正在退出".into());
        }
        let result: Result<(), String> = (|| {
            {
                let mut s = shared.lock().map_err(|_| "应用状态损坏，请重启")?;
                if s.closing {
                    return Err("应用正在退出".into());
                }
                s.closing = true;
                s.disconnect()?;
            }
            installer.launch()?;
            Ok(())
        })();
        match result {
            Ok(()) => {
                app.exit(0);
                Ok(())
            }
            Err(error) => {
                if let Ok(mut s) = shared.lock() {
                    s.closing = false;
                }
                quit_guard.store(false, Ordering::Release);
                Err(error)
            }
        }
    })
    .await
    .map_err(|_| "更新安装任务失败")?
}
#[cfg(target_os = "macos")]
#[tauri::command]
async fn install_update(state: State<'_, Shared>, app: AppHandle, expected_version: String) -> Result<(), String> {
    let _ = (state,app,expected_version);
    Err("macOS 安全更新渠道尚未配置".into())
}
#[tauri::command]
async fn get_startup() -> Result<StartupState, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let exe = std::env::current_exe().map_err(|_| "应用路径读取失败")?;
        startup::read(&exe)
    })
    .await
    .map_err(|_| "启动项读取失败")?
}
#[tauri::command]
async fn set_startup(
    state: State<'_, Shared>,
    app: AppHandle,
    enabled: bool,
    silent: bool,
) -> Result<StartupState, String> {
    if enabled && silent && app.tray_by_id("litchi-preview-tray").is_none() {
        return Err("托盘不可用，不能设置静默启动".into());
    }
    blocking(state.inner().clone(), move |s| {
        let exe = std::env::current_exe().map_err(|_| "应用路径读取失败")?;
        let observed = startup::apply(&exe, enabled, silent)?;
        s.preferences.silent_start = silent;
        s.save_preferences()?;
        Ok(observed)
    })
    .await
}
#[tauri::command]
async fn set_theme(state: State<'_, Shared>, theme: ThemeMode) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.preferences.theme = theme;
        s.save_preferences()
    })
    .await
}
#[tauri::command]
async fn set_language(
    state: State<'_, Shared>,
    language: LanguagePreference,
) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        s.preferences.language = language;
        s.save_preferences()
    })
    .await
}
#[tauri::command]
fn set_tray_locale(app: AppHandle, locale: TrayLocale) -> Result<(), String> {
    if let Some(tray) = app.try_state::<TrayPresentation>() {
        tray.open
            .set_text(locale.open())
            .map_err(|_| "托盘语言更新失败")?;
        tray.quit
            .set_text(locale.quit())
            .map_err(|_| "托盘语言更新失败")?;
        *tray.locale.lock().map_err(|_| "托盘语言状态损坏")? = locale;
    }
    Ok(())
}
#[tauri::command]
async fn repair_owned_proxy(state: State<'_, Shared>) -> Result<String, String> {
    blocking(state.inner().clone(), |s| {
        if s.holding {
            return Err("断网保护中，请先解除保护".into());
        }
        if let Some(core) = s.core.as_ref() {
            if !core.ready() {
                return Err("本地核心未确认就绪，请断开后重新连接".into());
            }
            match s.mode {
                Some(NetworkMode::System) if s.proxy.is_owned(core.mixed_port())? => {
                    return Ok("系统代理配置正常".into());
                }
                Some(NetworkMode::System) => {
                    return Err("系统代理已被其他程序修改，请断开后重新连接".into());
                }
                Some(NetworkMode::Tun) if s.tun.as_ref().is_some_and(|t| t.ready()) => {
                    return Ok("TUN 网络配置正常".into());
                }
                _ => return Err("网络层状态未确认，请断开后重新连接".into()),
            }
        }
        let had_record = s.dir.join("proxy_snapshot.json").is_file();
        s.proxy.recover()?;
        s.issue = None;
        Ok(if had_record {
            "本客户端遗留代理记录已处理"
        } else {
            "没有本客户端遗留代理设置"
        }
        .into())
    })
    .await
}
#[tauri::command]
async fn status(state: State<'_, Shared>, app: AppHandle) -> Result<Status, String> {
    let tray_available = app.tray_by_id("litchi-preview-tray").is_some();
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = state.lock().map_err(|_| "应用状态损坏，请重启")?;
        let selection = match &s.core {
            Some(c) => c.current_selection().ok(),
            None => s.pending_selection,
        };
        let auto_node = if selection == Some(0) {
            s.core
                .as_ref()
                .and_then(|c| c.auto_selection().ok())
                .filter(|id| *id > 0)
        } else {
            None
        };
        let connected = s.connection_state().connected();
        let routing_mode = s.core.as_ref().and_then(|c| c.current_mode().ok());
        let path = if connected {
            match (s.core.as_ref(), selection, s.mode, routing_mode) {
                (Some(core), Some(selected), Some(mode), Some(routing)) => Some(ExitProbePath {
                    pid: core.pid(), port: core.mixed_port(), selected, auto_node, mode,
                    routing, started: s.started_at, revision: s.exit_revision,
                }),
                _ => None,
            }
        } else { None };
        if s.exit_verification.as_ref().is_some_and(|(verified_path, _, checked)|
            Some(verified_path) != path.as_ref() || checked.elapsed() > Duration::from_secs(150)) {
            s.exit_verification = None;
        }
        let verification = s.exit_verification.as_ref();
        Ok(Status {
            platform: std::env::consts::OS,
            session_invalid: s.session_invalid.clone(),
            connected,
            preparing_tun: s.preparing_tun,
            preparation_cancelled: s.preparation_cancelled,
            exit_revision: s.exit_revision,
            installing_update: s.installing_update,
            protection_confirmed: s.protection_confirmed,
            exit_verified: verification.map(|(_, result, _)| result.is_ok()),
            exit_probe_error: verification.and_then(|(_, result, _)| result.as_ref().err().cloned()),
            selection,
            auto_node,
            preferences: s.preferences.clone(),
            routing_mode,
            settings_warning: s.settings_warning.clone(),
            traffic: if connected { s.traffic.latest() } else { None },
            connected_seconds: if connected {
                s.started_at.map(|t| t.elapsed().as_secs())
            } else {
                None
            },
            mode: s.mode,
            holding: s.holding,
            kill_switch: s.kill_switch,
            tun_available: if cfg!(target_os="macos") && s.mode == Some(NetworkMode::Tun) {s.tun.as_ref().is_some_and(|t|t.ready())} else {tun::available_for_preview(&s.exe)},
            tray_available,
            mixed_port: if connected {
                s.core.as_ref().map(|c| c.mixed_port())
            } else {
                None
            },
            message: s.issue.clone(),
        })
    })
    .await.map_err(|_| "本地任务执行失败")?
}
// Snapshot and re-check the actual network path. No session lock is kept
// during third-party HTTP requests; a switch/disconnect invalidates results.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ExitProbePath {
    pid: u32,
    port: u16,
    selected: usize,
    auto_node: Option<usize>,
    mode: NetworkMode,
    routing: ProxyMode,
    started: Option<Instant>,
    revision: u64,
}
fn exit_probe_path(s: &mut Session) -> Result<ExitProbePath, String> {
    if s.holding || s.issue.is_some() {
        return Err("当前连接状态异常".into());
    }
    let core = s.core.as_ref().ok_or("尚未连接")?;
    let mode = s.mode.ok_or("尚未连接")?;
    let selected = core.current_selection()?;
    let auto_node = if selected == 0 { Some(core.auto_selection()?) } else { None };
    Ok(ExitProbePath {
        pid: core.pid(), port: core.mixed_port(), selected, auto_node, mode,
        routing: core.current_mode()?, started: s.started_at, revision: s.exit_revision,
    })
}
#[tauri::command]
async fn exit_information(state: State<'_, Shared>) -> Result<ExitInfo, String> {
    let snapshot = blocking(state.inner().clone(), exit_probe_path).await?;
    let port = snapshot.port;
    let value = tauri::async_runtime::spawn_blocking(move || exit_info::query(port))
        .await.map_err(|_| "出口信息检测失败".to_string())?;
    blocking(state.inner().clone(), move |s| {
        if exit_probe_path(s)? != snapshot {
            return Err("连接已变化，请重新检测".into());
        }
        let verification = match &value {
            Ok(info) if info.ipv4.is_some() || info.ipv6.is_some() => Ok(()),
            Ok(_) => Err("未能验证 IPv4 或 IPv6 出口".into()),
            Err(e) => Err(e.clone()),
        };
        s.exit_verification = Some((snapshot, verification, Instant::now()));
        value
    }).await
}
fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}
fn install_tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "preview-open", "打开 Litchi", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "preview-quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::with_id("litchi-preview-tray")
        .menu(&menu)
        .tooltip("Litchi · 未连接")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "preview-open" => show_main(app),
            "preview-quit" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.close();
                }
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show_main(tray.app_handle());
            }
        });
    let icon = app
        .default_window_icon()
        .ok_or_else(|| tauri::Error::AssetNotFound("window icon".into()))?;
    let icon_connected = tray_state_icon(icon, true);
    let icon_disconnected = tray_state_icon(icon, false);
    tray = tray.icon(icon_disconnected.clone());
    tray.build(app)?;
    app.manage(TrayPresentation {
        locale: Mutex::new(TrayLocale::Simplified),
        open,
        quit,
        icon_connected,
        icon_disconnected,
    });
    Ok(())
}
fn main() {
    #[cfg(windows)]
    if std::env::args_os().nth(1).is_some_and(|arg| arg == "--wfp-service-helper") {
        std::process::exit(if litchi_native::wfp::run_service_helper().is_ok() { 0 } else { 1 });
    }
    let application = tauri::Builder::default()
        .setup(|app| {
            // Reserve the existing default-brand instance port: old and preview
            // must never manage the user's proxy at the same time.
            let lease = TcpListener::bind(("127.0.0.1", 54891))
                .map_err(|_| "请先退出旧版 Litchi 或检查本地实例端口")?;
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            #[cfg(target_os = "macos")]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
            }
            #[cfg(windows)]
            let exe = app.path().resource_dir()?.join("litchi-core.exe");
            #[cfg(target_os = "macos")]
            let exe = app.path().resource_dir()?.join("litchi-core");
            let proxy = SystemProxy::new(&dir);
            #[cfg(not(target_os="macos"))]
            proxy.recover().map_err(std::io::Error::other)?;
            #[cfg(target_os="macos")]
            let startup_proxy_issue = proxy.recover().err();
            litchi_native::core::cleanup_stale_configs(&dir).map_err(std::io::Error::other)?;
            let (preferences, settings_warning) = match Preferences::load(&dir) {
                Ok(value) => (value, None),
                Err(e) => (
                    Preferences::default(),
                    Some(format!("{e}；暂用默认网络设置，修改后重新保存")),
                ),
            };
            #[cfg(target_os="macos")]
            let preferences = {
                let mut preferences = preferences;
                if !tun::available_for_preview(&exe) {
                    // Existing unprivileged preview remains system-only.
                    preferences.network_mode = NetworkMode::System;
                }
                preferences.kill_switch = false;
                preferences.auto_update = false;
                preferences
            };
            let state = Arc::new(Mutex::new(Session {
                _lease: lease,
                closing: false,
                preparing_tun: false,
                preparation_cancelled: false,
                installing_update: false,
                panel_ops: 0,
                dir,
                exe,
                panel: None,
                session_invalid: None,
                entitlement_available: None,
                guest_panel: None,
                nodes: vec![],
                pending_selection: None,
                preferences,
                settings_warning,
                traffic: TrafficMeter::default(),
                started_at: None,
                core: None,
                node_probe: None,
                proxy,
                mode: None,
                tun: None,
                tun_may_be_active: false,
                wfp: false,
                blocked_listener: None,
                holding: false,
                kill_switch: false,
                dns: None,
                dns_tick: 0,
                #[cfg(not(target_os="macos"))]
                issue: None,
                #[cfg(target_os="macos")]
                issue: startup_proxy_issue,
                missed: 0,
                protection_confirmed: false,
                exit_revision: 0,
                exit_verification: None,
            }));
            app.manage(state.clone());
            app.manage(QuitGuard(Arc::new(AtomicBool::new(false))));
            app.manage(UpdateInstallGuard(Arc::new(AtomicBool::new(false))));
            let tray_ready = install_tray(app).is_ok();
            if !tray_ready {
                if let Ok(mut s) = state.lock() {
                    let message = "系统托盘不可用，主窗口保持显示";
                    s.settings_warning = Some(match s.settings_warning.take() {
                        Some(previous) => format!("{previous}；{message}"),
                        None => message.into(),
                    });
                }
            } else if std::env::args_os().skip(1).any(|arg| arg == "--silent") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            // Observe the actual child independently of the renderer. Never
            // hold the session lock while notifying the main-thread tray API.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut last_tooltip = String::new();
                // install_tray starts gray/offline. Update the icon only on
                // state transitions, but retry failed native updates.
                let mut last_connected = false;
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    let connection = if let Ok(mut s) = state.try_lock() {
                        if s.closing {
                            continue;
                        }
                        s.check();
                        s.tray_connection_state()
                    } else {
                        continue;
                    };
                    let Some(presentation) = handle.try_state::<TrayPresentation>() else {
                        continue;
                    };
                    let Some(tray) = handle.tray_by_id("litchi-preview-tray") else {
                        continue;
                    };
                    let state_label = connection.label();
                    let localized = presentation
                        .locale
                        .lock()
                        .ok()
                        .map(|l| l.status(state_label))
                        .unwrap_or(state_label);
                    let tooltip = format!("Litchi · {localized}");
                    if tooltip != last_tooltip && tray.set_tooltip(Some(&tooltip)).is_ok() {
                        last_tooltip = tooltip;
                    }
                    let connected = connection.connected();
                    if connected != last_connected {
                        let image = if connected {
                            &presentation.icon_connected
                        } else {
                            &presentation.icon_disconnected
                        };
                        if tray.set_icon(Some(image.clone())).is_ok() {
                            last_connected = connected;
                        }
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            restore_session,
            auth_config,
            send_email_code,
            register_account,
            reset_password,
            open_auth_page,
            login,
            login_two_factor,
            refresh_nodes,
            check_session,
            cancel_tun_preparation,
            account,
            catalog,
            orders,
            order_detail,
            payment_methods,
            check_coupon,
            create_order,
            create_topup,
            cancel_order,
            checkout_order,
            reset_subscription,
            telegram_status,
            copy_telegram_bind,
            open_telegram,
            account_reminders,
            update_reminder,
            account_sessions,
            revoke_other_session,
            change_password,
            traffic_records,
            gift_check,
            gift_redeem,
            invite_info,
            invite_config,
            invite_link,
            invite_create,
            commission_details,
            transfer_commission,
            request_withdrawal,
            tickets,
            ticket_detail,
            ticket_image_enabled,
            upload_ticket_image,
            ticket_image,
            create_ticket,
            reply_ticket,
            close_ticket,
            notices,
            popup_notice,
            knowledge,
            knowledge_detail,
            open_support_link,
            select_node,
            cancel_node_probe,
            test_node_delays,
            connect,
            switch_network,
            set_routing_mode,
            set_dns_mode,
            disconnect,
            logout,
            status,
            exit_information,
            about,
            check_updates,
            set_auto_update,
            install_update,
            get_startup,
            set_startup,
            set_theme,
            set_language,
            set_tray_locale,
            repair_owned_proxy
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let guard = window.state::<QuitGuard>().inner().0.clone();
                if guard.swap(true, Ordering::AcqRel) {
                    return;
                }
                let state = window.state::<Shared>().inner().clone();
                let app = window.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let success = match state.lock() {
                        Ok(mut s) => {
                            if s.installing_update || s.panel_ops != 0 {
                                guard.store(false, Ordering::Release);
                                return;
                            }
                            s.closing = true;
                            match s.disconnect() {
                                Ok(()) => true,
                                Err(e) => {
                                    s.issue = Some(e);
                                    s.closing = false;
                                    false
                                }
                            }
                        }
                        Err(_) => false,
                    };
                    if success {
                        app.exit(0);
                    } else {
                        guard.store(false, Ordering::Release);
                        show_main(&app);
                    }
                });
            }
        })
        .build(tauri::generate_context!())
        .expect("Litchi 预览启动失败");
    application.run(|app, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
            // Command-Q and native Quit must go through the same ownership
            // restore as the window close. app.exit(0) from confirmed cleanup
            // sets an explicit code and may proceed.
            if code.is_none() {
                api.prevent_exit();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.close();
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app,event);
    });
}

#[cfg(test)]
#[path = "../../native/tests/support/mod.rs"]
mod test_proxy_fixture;
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    #[test]
    fn entitlement_requires_actual_plan_remaining_bytes_and_expiry() {
        let now = 1_800_000_000;
        let mut a = AccountSummary {
            email: "qa@example.invalid".into(), balance_cents: 0,
            currency: litchi_native::panel::Currency { currency: "CNY".into(), currency_symbol: "¥".into() },
            banned: false, plan_name: Some("QA".into()), plan_id: Some(1), discount_percent: None,
            expired_at: Some(now+1), uploaded_bytes: 10, downloaded_bytes: 20, quota_bytes: 31,
            device_limit: None, speed_limit: None, next_reset_at: None,
        };
        assert!(has_entitlement(&a, now));
        a.expired_at = Some(now);
        assert!(!has_entitlement(&a, now));
        a.expired_at = None;
        assert!(has_entitlement(&a, now));
        a.quota_bytes = 30;
        assert!(!has_entitlement(&a, now));
        a.quota_bytes = 31;
        a.banned = true;
        assert!(!has_entitlement(&a, now));
        a.banned = false;
        a.plan_id = None;
        assert!(!has_entitlement(&a, now));
        a.plan_id = Some(1);
        a.uploaded_bytes = i64::MAX;
        a.downloaded_bytes = i64::MAX;
        assert!(!has_entitlement(&a, now));
    }
    #[test]
    fn tray_state_color_and_status_follow_native_session() {
        for (core, mode, holding, error, expected) in [
            (false, false, false, false, TrayConnectionState::Disconnected),
            (true, false, false, false, TrayConnectionState::Disconnected),
            (false, true, false, false, TrayConnectionState::Disconnected),
            (true, true, false, false, TrayConnectionState::Connected),
            (true, true, false, true, TrayConnectionState::Error),
            (true, true, true, true, TrayConnectionState::Holding),
            (false, false, false, true, TrayConnectionState::Error),
        ] {
            let state = TrayConnectionState::from_flags(core, mode, holding, error);
            assert_eq!(state, expected);
            assert_eq!(state.connected(), expected == TrayConnectionState::Connected);
        }
        assert_eq!(
            TrayLocale::English.status(TrayConnectionState::Holding.label()),
            "Kill switch active"
        );
        assert_eq!(
            TrayLocale::Traditional.status(TrayConnectionState::Error.label()),
            "連線異常"
        );
        assert_eq!(TrayConnectionState::Connected.with_exit_result(None), TrayConnectionState::CheckingExit);
        assert_eq!(TrayConnectionState::Connected.with_exit_result(Some(false)), TrayConnectionState::ExitFailed);
        assert_eq!(TrayConnectionState::Connected.with_exit_result(Some(true)), TrayConnectionState::Connected);
        assert_eq!(TrayConnectionState::Holding.with_exit_result(Some(true)), TrayConnectionState::Holding);
        assert_eq!(TrayConnectionState::Error.with_exit_result(Some(true)), TrayConnectionState::Error);
        assert!(!TrayConnectionState::CheckingExit.connected());
        assert!(!TrayConnectionState::ExitFailed.connected());
        assert_eq!(TrayLocale::English.status(TrayConnectionState::ExitFailed.label()), "Exit check failed");
        let source = Image::new_owned(vec![44, 44, 44, 255, 255, 255, 255, 120], 2, 1);
        let offline = tray_state_icon(&source, false);
        let online = tray_state_icon(&source, true);
        assert_eq!((offline.width(), offline.height()), (2, 1));
        assert_eq!(offline.rgba(), source.rgba());
        assert!(online.rgba()[1] > online.rgba()[0]);
        assert_ne!(online.rgba(), offline.rgba());
        assert_eq!(&online.rgba()[4..], &[255, 255, 255, 120]);
        assert_eq!(online.rgba()[3], 255);
        let colored = Image::new_owned(vec![120, 70, 10, 255], 1, 1);
        assert_eq!(tray_state_icon(&colored, true).rgba(), colored.rgba());
        let gray = tray_state_icon(&colored, false);
        assert_eq!(gray.rgba()[0], gray.rgba()[1]);
        assert_eq!(gray.rgba()[1], gray.rgba()[2]);
        assert_eq!(gray.rgba()[3], 255);
    }
    #[test]
    #[ignore = "actual Windows proxy lifecycle; disposable CI only"]
    fn system_connection_failure_holds_until_explicit_disconnect() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let exe = PathBuf::from(std::env::var("LITCHI_TEST_CORE").unwrap());
        let dir = tempfile::tempdir().unwrap();
        let socks = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        socks.set_nonblocking(true).unwrap();
        let p = socks.local_addr().unwrap().port();
        let done = Arc::new(AtomicBool::new(false));
        let d = done.clone();
        let fixture = thread::spawn(move || {
            while !d.load(Ordering::SeqCst) {
                match socks.accept() {
                    Ok((s, _)) => drop(s),
                    Err(_) => thread::sleep(Duration::from_millis(20)),
                }
            }
        });
        let body=serde_json::to_vec(&serde_json::json!({"outbounds":[{"type":"socks","tag":"fixture","server":"127.0.0.1","server_port":p}]})).unwrap();
        let nodes = litchi_native::profile::parse(&body).unwrap();
        let core = RunningCore::start(
            &exe,
            dir.path(),
            &nodes,
            1,
            ProxyMode::Rule,
            DnsMode::System,
        )
        .unwrap();
        let port = core.mixed_port();
        let proxy = SystemProxy::new(dir.path());
        let mut s = Session {
            _lease: TcpListener::bind(("127.0.0.1", 0)).unwrap(),
            closing: false,
            preparing_tun: false,
            preparation_cancelled: false,
            installing_update: false,
            panel_ops: 0,
            dir: dir.path().to_path_buf(),
            exe,
            panel: None,
            session_invalid: None,
            entitlement_available: None,
            guest_panel: None,
            nodes,
            pending_selection: Some(1),
            preferences: Preferences::default(),
            settings_warning: None,
            traffic: TrafficMeter::default(),
            started_at: None,
            core: Some(core),
            node_probe: None,
            proxy,
            mode: None,
            tun: None,
            tun_may_be_active: false,
            wfp: false,
            blocked_listener: None,
            holding: false,
            kill_switch: false,
            dns: None,
            dns_tick: 0,
            issue: None,
            missed: 0,
            protection_confirmed: false,
            exit_revision: 0,
            exit_verification: None,
        };
        // Always restore registry even during assertion panic.
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = SystemProxy::new(&self.0).recover();
            }
        }
        let _cleanup = Cleanup(dir.path().to_path_buf());
        s.activate(NetworkMode::System, true).unwrap();
        assert!(s.proxy.is_owned(port).unwrap());
        // A live core still owns the system proxy even if egress is absent.
        // Tray presentation must not claim success, or change ownership.
        assert_eq!(s.tray_connection_state(), TrayConnectionState::CheckingExit);
        let current_path = exit_probe_path(&mut s).unwrap();
        s.exit_verification = Some((current_path.clone(), Ok(()), Instant::now()));
        assert_eq!(s.tray_connection_state(), TrayConnectionState::Connected);
        s.exit_verification = Some((current_path.clone(), Err("fixture exit failed".into()), Instant::now()));
        assert_eq!(s.tray_connection_state(), TrayConnectionState::ExitFailed);
        assert!(s.connection_state().connected() && s.proxy.is_owned(port).unwrap());
        s.invalidate_exit();
        assert_eq!(s.tray_connection_state(), TrayConnectionState::CheckingExit);
        assert!(s.connection_state().connected());
        // Persistence must survive a new load and must not change current OS
        // proxy ownership, even while connected.
        s.preferences.proxy_mode = ProxyMode::Global;
        s.core
            .as_ref()
            .unwrap()
            .set_mode(ProxyMode::Global)
            .unwrap();
        s.save_preferences().unwrap();
        assert_eq!(
            Preferences::load(&s.dir).unwrap().proxy_mode,
            ProxyMode::Global
        );
        assert_eq!(
            s.core.as_ref().unwrap().current_mode().unwrap(),
            ProxyMode::Global
        );
        assert!(s.proxy.is_owned(port).unwrap());
        s.core.as_mut().unwrap().stop().unwrap();
        for _ in 0..3 {
            s.check();
        }
        assert!(s.holding);
        let blocked = s
            .blocked_listener
            .as_ref()
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        assert_ne!(port, blocked);
        assert!(s.proxy.is_owned(blocked).unwrap());
        assert!(s.protection_confirmed);
        // Inject a recovery-record failure into the real registry lifecycle.
        // The blocked listener must remain owned and failure visible immediately.
        let marker = s.dir.join("proxy_snapshot.json");
        let snapshot = std::fs::read(&marker).unwrap();
        std::fs::write(&marker, b"invalid snapshot").unwrap();
        let failed = s.disconnect();
        std::fs::write(&marker, snapshot).unwrap();
        assert!(failed.is_err() && s.issue.is_some());
        assert!(s.holding && s.protection_confirmed && s.proxy.is_owned(blocked).unwrap());
        // Independent recovery changes the actual registry; the holding
        // watchdog must neither claim protection nor reacquire ownership.
        SystemProxy::new(&s.dir).recover().unwrap();
        s.check();
        assert!(s.holding && !s.protection_confirmed);
        assert!(!s.proxy.is_owned(blocked).unwrap());
        assert_eq!(s.connection_state(), TrayConnectionState::Error);
        s.disconnect().unwrap();
        assert!(!s.holding && s.core.is_none() && s.mode.is_none());
        assert!(!dir.path().join("proxy_snapshot.json").exists());
        done.store(true, Ordering::SeqCst);
        fixture.join().unwrap();
    }
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "installed non-root macOS TUN session; disposable runner only"]
    fn actual_macos_installed_tun_session() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let exe = PathBuf::from("/Library/Application Support/Litchi Preview.app/Contents/Resources/litchi-core");
        assert!(tun::available_for_preview(&exe));
        let dir = tempfile::tempdir().unwrap();
        let socks = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let socks_port = socks.local_addr().unwrap().port();
        socks.set_nonblocking(true).unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let delivered = Arc::new(AtomicBool::new(false));
        let (d, sent) = (done.clone(), delivered.clone());
        let fixture = thread::spawn(move || {
            while !d.load(Ordering::SeqCst) {
                match socks.accept() {
                    Ok((stream, _)) => {
                        let sent = sent.clone();
                        thread::spawn(move || crate::test_proxy_fixture::fixture(stream, sent));
                    }
                    Err(_) => thread::sleep(Duration::from_millis(20)),
                }
            }
        });
        let body = serde_json::to_vec(&serde_json::json!({"outbounds":[
            {"type":"socks","tag":"fixture","server":"127.0.0.1","server_port":socks_port,"version":"5"},
            {"type":"socks","tag":"fixture-2","server":"127.0.0.1","server_port":socks_port,"version":"5"}
        ]})).unwrap();
        let nodes=litchi_native::profile::parse(&body).unwrap();
        let core=RunningCore::start(&exe,dir.path(),&nodes,1,ProxyMode::Rule,DnsMode::System).unwrap();
        let (pid,port)=(core.pid(),core.mixed_port());
        let mut s=Session {
            _lease: TcpListener::bind(("127.0.0.1",0)).unwrap(),
            closing:false, preparing_tun:false, preparation_cancelled:false, installing_update:false,
            panel_ops:0, dir:dir.path().to_path_buf(), exe, panel:None, session_invalid:None,
            entitlement_available:None, guest_panel:None, nodes, pending_selection:Some(1),
            preferences:Preferences::default(), settings_warning:None,
            traffic:TrafficMeter::default(), started_at:None, core:Some(core), node_probe:None,
            proxy:SystemProxy::new(dir.path()), mode:None, tun:None, tun_may_be_active:false,
            wfp:false, blocked_listener:None, holding:false, kill_switch:false,
            dns:None, dns_tick:0, issue:None, missed:0, protection_confirmed:false,
            exit_revision:0, exit_verification:None,
        };
        // Never bypass Apple consent: this test runs as the ordinary user
        // after package setup, and uses no system-proxy mutation to enter TUN.
        s.preferences.network_mode=NetworkMode::Tun;
        s.preferences.kill_switch=false;
        s.activate(NetworkMode::Tun,false).unwrap();
        assert!(s.tun.as_ref().unwrap().ready());
        assert!(s.connection_state().connected());
        assert!(!s.wfp&&!s.protection_confirmed);
        assert!(!dir.path().join("proxy_snapshot.json").exists());
        let client=reqwest::blocking::Client::builder()
            .no_proxy().timeout(Duration::from_secs(5)).build().unwrap();
        let result=client.get("http://203.0.113.44/litchi-native-smoke").send().unwrap();
        assert_eq!(result.text().unwrap(),"litchi-real-core-ok!");
        assert!(delivered.load(Ordering::SeqCst));
        s.core.as_ref().unwrap().select_node(&s.nodes,2).unwrap();
        assert_eq!(s.core.as_ref().unwrap().current_selection().unwrap(),2);
        assert_eq!(s.core.as_ref().unwrap().pid(),pid);
        assert_eq!(s.core.as_ref().unwrap().mixed_port(),port);
        // Let the production heartbeat and repeated Session checks execute;
        // this exercises live DNS verification without requiring external DNS.
        for _ in 0..6 {thread::sleep(Duration::from_secs(1));s.check();}
        assert!(s.connection_state().connected(),"{:?}",s.issue);
        s.disconnect().unwrap();
        assert!(s.core.is_none() && s.mode.is_none() && !s.tun_may_be_active);
        assert!(!s.tun.as_ref().unwrap().ready());
        assert!(std::net::TcpStream::connect(("127.0.0.1",port)).is_err());
        done.store(true,Ordering::SeqCst);
        fixture.join().unwrap();
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "actual TUN mode transitions; disposable elevated Windows runner only"]
    fn actual_session_switch_system_tun_system() {
        use std::process::Command;
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let exe = PathBuf::from(std::env::var("LITCHI_TEST_TUN_CORE").expect("installed QA core"));
        assert!(tun::available_for_preview(&exe));
        let dir = tempfile::tempdir().unwrap();
        let socks = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let socks_port = socks.local_addr().unwrap().port();
        socks.set_nonblocking(true).unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let delivered = Arc::new(AtomicBool::new(false));
        let (d, sent) = (done.clone(), delivered.clone());
        let fixture = thread::spawn(move || {
            while !d.load(Ordering::SeqCst) {
                match socks.accept() {
                    Ok((s, _)) => {
                        let sent = sent.clone();
                        thread::spawn(move || crate::test_proxy_fixture::fixture(s, sent));
                    }
                    Err(_) => thread::sleep(Duration::from_millis(20)),
                }
            }
        });
        let body=serde_json::to_vec(&serde_json::json!({"outbounds":[{"type":"socks","tag":"fixture","server":"127.0.0.1","server_port":socks_port,"version":"5"},{"type":"socks","tag":"fixture-2","server":"127.0.0.1","server_port":socks_port,"version":"5"}]})).unwrap();
        let nodes = litchi_native::profile::parse(&body).unwrap();
        let core = RunningCore::start(
            &exe,
            dir.path(),
            &nodes,
            1,
            ProxyMode::Rule,
            DnsMode::System,
        )
        .unwrap();
        let (pid, port) = (core.pid(), core.mixed_port());
        struct Cleanup(PathBuf, PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = SystemProxy::new(&self.0).recover();
                let _ = Command::new(&self.1)
                    .args(["tun-service", "uninstall"])
                    .status();
            }
        }
        let _cleanup = Cleanup(dir.path().to_path_buf(), exe.clone());
        let mut s = Session {
            _lease: TcpListener::bind(("127.0.0.1", 0)).unwrap(),
            closing: false,
            preparing_tun: false,
            preparation_cancelled: false,
            installing_update: false,
            panel_ops: 0,
            dir: dir.path().to_path_buf(),
            exe,
            panel: None,
            session_invalid: None,
            entitlement_available: None,
            guest_panel: None,
            nodes,
            pending_selection: Some(1),
            preferences: Preferences::default(),
            settings_warning: None,
            traffic: TrafficMeter::default(),
            started_at: None,
            core: Some(core),
            node_probe: None,
            proxy: SystemProxy::new(dir.path()),
            mode: None,
            tun: None,
            tun_may_be_active: false,
            wfp: false,
            blocked_listener: None,
            holding: false,
            kill_switch: false,
            dns: None,
            dns_tick: 0,
            issue: None,
            missed: 0,
            protection_confirmed: false,
            exit_revision: 0,
            exit_verification: None,
        };
        s.activate(NetworkMode::System, false).unwrap();
        assert!(s.proxy.is_owned(port).unwrap());
        let mut manager = TunManager::new(s.exe.clone(), &s.dir).unwrap();
        manager.prepare().unwrap();
        s.tun = Some(manager);
        s.activate(NetworkMode::Tun, true).unwrap();
        assert!(s.tun.as_ref().unwrap().ready() && s.wfp);
        assert!(!dir.path().join("proxy_snapshot.json").exists());
        s.core.as_ref().unwrap().select_node(&s.nodes, 2).unwrap();
        assert_eq!(s.core.as_ref().unwrap().current_selection().unwrap(), 2);
        let c = reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();
        assert_eq!(
            c.get("http://203.0.113.44/litchi-native-smoke")
                .send()
                .unwrap()
                .error_for_status()
                .unwrap()
                .text()
                .unwrap(),
            "litchi-real-core-ok!"
        );
        assert!(delivered.load(Ordering::SeqCst));
        s.check();
        let observed = s.traffic.latest().expect("real runtime counters");
        assert!(observed.session_bytes.unwrap() > 0);
        assert!(s.started_at.is_some());
        assert_eq!(
            (
                s.core.as_ref().unwrap().pid(),
                s.core.as_ref().unwrap().mixed_port()
            ),
            (pid, port)
        );
        s.activate(NetworkMode::System, false).unwrap();
        s.check();
        assert!(
            s.traffic.latest().unwrap().session_bytes.unwrap() >= observed.session_bytes.unwrap()
        );
        assert_eq!(s.core.as_ref().unwrap().current_selection().unwrap(), 2);
        assert!(s.proxy.is_owned(port).unwrap() && !s.wfp && !s.tun_may_be_active);
        assert_eq!(
            (
                s.core.as_ref().unwrap().pid(),
                s.core.as_ref().unwrap().mixed_port()
            ),
            (pid, port)
        );
        s.disconnect().unwrap();
        assert!(!dir.path().join("proxy_snapshot.json").exists() && s.core.is_none());
        done.store(true, Ordering::SeqCst);
        fixture.join().unwrap();
    }
}
