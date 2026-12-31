//! Android system bridge. This plugin is callable from native Rust only;
//! no WebView capability permits raw configuration or credential operations.
use serde::{Deserialize, Serialize};
use tauri::{Manager, Runtime, plugin::{Builder, TauriPlugin}};

#[cfg(target_os = "android")]
pub struct AndroidBridge<R: Runtime>(tauri::plugin::PluginHandle<R>);

#[derive(Debug, Deserialize, Serialize)]
pub struct VpnStatus {
    pub state: String,
    pub error: Option<String>,
    pub version: Option<String>,
    #[serde(default)]
    pub network_revision: u64,
    #[serde(default)]
    pub notifications_enabled: bool,
}
#[cfg(target_os = "android")]
impl<R: Runtime> AndroidBridge<R> {
    pub fn prepare(&self) -> Result<bool, String> {
        #[derive(Deserialize)] struct Response { granted: bool }
        self.0.run_mobile_plugin::<Response>("prepare", ())
            .map(|v| v.granted).map_err(|_| "VPN 授权请求失败".into())
    }
    pub fn start(&self, config: &str) -> Result<VpnStatus, String> {
        self.0.run_mobile_plugin("start", serde_json::json!({ "config": config }))
            .map_err(|_| "VPN 启动未获确认，请检查连接状态".into())
    }
    pub fn start_probe(&self, config: &str) -> Result<VpnStatus, String> {
        self.0.run_mobile_plugin("startProbe", serde_json::json!({"config":config}))
            .map_err(|_| "无法启动测速核心".into())
    }
    pub fn stop_probe(&self) -> Result<VpnStatus, String> {
        self.0.run_mobile_plugin("stopProbe", ())
            .map_err(|_| "测速核心未确认关闭".into())
    }
    pub fn stop(&self) -> Result<VpnStatus, String> {
        self.0.run_mobile_plugin("stop", ())
            .map_err(|_| "VPN 断开未获确认，请检查连接状态".into())
    }
    pub fn status(&self) -> Result<VpnStatus, String> {
        self.0.run_mobile_plugin("status", ())
            .map_err(|_| "无法读取 VPN 状态".into())
    }
    pub fn save_session(&self, saved: &litchi_native::panel::SavedSession) -> Result<(), String> {
        let session = serde_json::to_string(saved).map_err(|_| "会话编码失败")?;
        self.0.run_mobile_plugin::<()>("saveSession", serde_json::json!({"session": session}))
            .map_err(|_| "无法安全保存登录会话".into())
    }
    pub fn load_session(&self) -> Result<Option<litchi_native::panel::SavedSession>, String> {
        #[derive(Deserialize)] struct Response { session: Option<String> }
        let r: Response = self.0.run_mobile_plugin("loadSession", ())
            .map_err(|_| "无法读取保存的会话，请重新登录")?;
        r.session.map(|v| serde_json::from_str(&v).map_err(|_| "保存的会话格式无效".into())).transpose()
    }
    pub fn clear_session(&self) -> Result<(), String> {
        self.0.run_mobile_plugin::<()>("clearSession", ())
            .map_err(|_| "无法清理保存的会话".into())
    }
    pub fn open_https(&self, url: &str) -> Result<(), String> {
        self.0.run_mobile_plugin::<()>("openHttps", serde_json::json!({"url": url}))
            .map_err(|_| "无法打开网页".into())
    }
    pub fn copy_text(&self, value: &str) -> Result<(), String> {
        self.0.run_mobile_plugin::<()>("copyText", serde_json::json!({"text": value}))
            .map_err(|_| "无法复制文本".into())
    }
}
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("litchi-android-bridge")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            {
                let handle = api.register_android_plugin("com.litchi.bridge", "VpnPlugin")?;
                app.manage(AndroidBridge(handle));
            }
            Ok(())
        }).build()
}
pub mod profile;
