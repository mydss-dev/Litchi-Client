#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use litchi_native::{core::RunningCore, panel::Panel, profile::Node, system_proxy::SystemProxy};
use serde::Serialize;
use std::{
    net::TcpListener,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{Manager, State};

type Shared = Arc<Mutex<Session>>;
struct Session {
    _lease: TcpListener,
    dir: PathBuf,
    exe: PathBuf,
    panel: Option<Panel>,
    nodes: Vec<Node>,
    core: Option<RunningCore>,
    proxy: SystemProxy,
    issue: Option<String>,
    missed: u8,
}
#[derive(Serialize)]
struct LoginResult {
    requires_two_factor: bool,
    nodes: Vec<Node>,
    node_error: Option<String>,
}
#[derive(Serialize)]
struct Status {
    connected: bool,
    message: Option<String>,
}
impl Session {
    fn disconnect(&mut self) -> Result<(), String> {
        // Restore before removing the listener, so proxy-aware applications do not
        // remain pointed at a dead port. If restoration fails, keep ownership.
        self.proxy.recover()?;
        if let Some(core) = self.core.as_mut() {
            core.stop()?;
        }
        self.core = None;
        self.issue = None;
        self.missed = 0;
        Ok(())
    }
    fn check(&mut self) {
        let Some(core) = self.core.as_ref() else {
            return;
        };
        let healthy = core.ready() && self.proxy.is_owned(core.mixed_port()).unwrap_or(false);
        if healthy {
            self.missed = 0;
            return;
        }
        self.missed = self.missed.saturating_add(1);
        if self.missed < 3 {
            return;
        }
        self.issue = Some(match self.disconnect() {
            Ok(()) => "核心或系统代理状态异常，已结束连接".into(),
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
        action(&mut s)
    })
    .await
    .map_err(|_| "本地任务执行失败")?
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
        let url = option_env!("LITCHI_CONFIG_URL").unwrap_or("");
        let key = option_env!("LITCHI_SIGNING_PUBLIC_KEY").unwrap_or("");
        let previous = option_env!("LITCHI_PREVIOUS_SIGNING_PUBLIC_KEY").unwrap_or("");
        if url.is_empty() || key.is_empty() {
            return Err("此预览缺少已签名的面板配置".into());
        }
        let mut candidate = Panel::fetch_signed(url, &[key, previous])?;
        let requires_two_factor = candidate.login(&email, &password)?;
        let (nodes, node_error) = if requires_two_factor {
            (vec![], None)
        } else {
            match candidate.nodes() {
                Ok(nodes) => (nodes, None),
                Err(e) => (vec![], Some(e)),
            }
        };
        s.panel = Some(candidate);
        s.nodes = nodes.clone();
        Ok(LoginResult {
            requires_two_factor,
            nodes,
            node_error,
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
            Err(e) => (vec![], Some(e)),
        };
        s.nodes = nodes.clone();
        Ok(LoginResult {
            requires_two_factor: false,
            nodes,
            node_error,
        })
    })
    .await
}
#[tauri::command]
async fn refresh_nodes(state: State<'_, Shared>) -> Result<Vec<Node>, String> {
    blocking(state.inner().clone(), |s| {
        if s.core.is_some() {
            return Err("请先断开连接".into());
        }
        let panel = s.panel.as_ref().ok_or("请先登录")?;
        let nodes = panel.nodes()?;
        s.nodes = nodes.clone();
        Ok(nodes)
    })
    .await
}
#[tauri::command]
async fn connect(state: State<'_, Shared>, id: usize) -> Result<(), String> {
    blocking(state.inner().clone(), move |s| {
        if s.panel.is_none() {
            return Err("请先登录".into());
        }
        if s.core.is_some() {
            return Err("请先断开已有连接".into());
        }
        s.proxy.recover()?;
        let core = RunningCore::start(&s.exe, &s.dir, &s.nodes, id)?;
        if let Err(e) = s.proxy.enable(core.mixed_port()) {
            s.core = Some(core);
            if let Err(restore) = s.disconnect() {
                s.issue = Some(restore.clone());
                return Err(format!("{e}；{restore}"));
            }
            return Err(e);
        }
        s.core = Some(core);
        s.issue = None;
        Ok(())
    })
    .await
}
#[tauri::command]
async fn disconnect(state: State<'_, Shared>) -> Result<(), String> {
    blocking(state.inner().clone(), |s| s.disconnect()).await
}
#[tauri::command]
async fn logout(state: State<'_, Shared>) -> Result<(), String> {
    blocking(state.inner().clone(), |s| {
        s.disconnect()?;
        s.panel = None;
        s.nodes.clear();
        Ok(())
    })
    .await
}
#[tauri::command]
async fn status(state: State<'_, Shared>) -> Result<Status, String> {
    blocking(state.inner().clone(), |s| {
        Ok(Status {
            connected: s.core.is_some() && s.issue.is_none(),
            message: s.issue.clone(),
        })
    })
    .await
}
fn main() {
    let application = tauri::Builder::default()
        .setup(|app| {
            // Reserve the existing default-brand instance port: old and preview
            // must never manage the user's proxy at the same time.
            let lease = TcpListener::bind(("127.0.0.1", 54891))
                .map_err(|_| "请先退出旧版 Litchi 或检查本地实例端口")?;
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let exe = app.path().resource_dir()?.join("litchi-core.exe");
            let proxy = SystemProxy::new(&dir);
            proxy.recover().map_err(std::io::Error::other)?;
            litchi_native::core::cleanup_stale_configs(&dir).map_err(std::io::Error::other)?;
            let state = Arc::new(Mutex::new(Session {
                _lease: lease,
                dir,
                exe,
                panel: None,
                nodes: vec![],
                core: None,
                proxy,
                issue: None,
                missed: 0,
            }));
            app.manage(state.clone());
            // Observe the actual child independently of the renderer.
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    if let Ok(mut s) = state.try_lock() {
                        s.check();
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            login,
            login_two_factor,
            refresh_nodes,
            connect,
            disconnect,
            logout,
            status
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<Shared>();
                if let Ok(mut s) = state.lock() {
                    if let Err(e) = s.disconnect() {
                        s.issue = Some(e);
                        api.prevent_close();
                    }
                } else {
                    api.prevent_close();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Windows 预览启动失败");
    application.run(|_, _| {});
}
