//! Account security and traffic: the current Rust-Xboard v1 contracts.
use crate::panel::{Panel, panel_response, validate_new_password};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Serialize, Deserialize)]
pub struct Reminders {
    pub remind_expire: bool,
    pub remind_traffic: bool,
}
#[derive(Debug, Deserialize)]
struct SessionWire {
    id: i64,
    is_current: bool,
    device: String,
    ip: String,
    last_used_at: Option<i64>,
    expires_at: Option<i64>,
    created_at: i64,
}
#[derive(Debug, Serialize)]
pub struct AccountSession {
    pub id: String,
    pub is_current: bool,
    pub device: String,
    pub ip: String,
    pub last_used_at: Option<i64>,
    pub expires_at: Option<i64>,
    pub created_at: i64,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct TrafficRecord {
    pub u: i64,
    pub d: i64,
    pub record_at: i64,
    pub server_rate: f64,
}
impl Panel {
    fn security_post(&self, path: &str, body: Value) -> Result<(), String> {
        let response = self
            .authenticated_request(Method::POST, path)?
            .json(&body)
            .send()
            .map_err(|_| "操作结果未确认，请刷新核对后再试")?;
        if !panel_response::<bool>(response)? {
            return Err("后端未确认操作".into());
        }
        Ok(())
    }
    pub fn reminders(&self) -> Result<Reminders, String> {
        self.authenticated_get("/user/info")
    }
    pub fn update_reminder(&self, field: &str, enabled: bool) -> Result<(), String> {
        if !matches!(field, "remind_expire" | "remind_traffic") {
            return Err("未知提醒设置".into());
        }
        self.security_post("/user/update", json!({(field):enabled}))
    }
    pub fn change_password(&self, old: &str, new: &str) -> Result<(), String> {
        if old.is_empty() || old.len() > 128 {
            return Err("请输入原密码".into());
        }
        validate_new_password(new)?;
        self.security_post(
            "/user/changePassword",
            json!({"old_password":old,"new_password":new}),
        )
    }
    pub fn sessions(&self) -> Result<Vec<AccountSession>, String> {
        let values: Vec<SessionWire> = self.authenticated_get("/user/getActiveSession")?;
        if values.iter().filter(|v| v.is_current).count() != 1 || values.iter().any(|v| v.id <= 0) {
            return Err("后端未正确标识当前登录会话".into());
        }
        Ok(values
            .into_iter()
            .map(|v| AccountSession {
                id: v.id.to_string(),
                is_current: v.is_current,
                device: v.device,
                ip: v.ip,
                last_used_at: v.last_used_at,
                expires_at: v.expires_at,
                created_at: v.created_at,
            })
            .collect())
    }
    /// Current session exits through logout only (network cleanup and DPAPI).
    pub fn revoke_other_session(&self, id: &str) -> Result<(), String> {
        let list = self.sessions()?;
        let target = list
            .iter()
            .find(|s| s.id == id)
            .ok_or("登录会话已不存在，请刷新")?;
        if target.is_current {
            return Err("当前会话请通过退出登录关闭".into());
        }
        self.security_post("/user/removeActiveSession", json!({"session_id":id}))
    }
    /// Never export the newly rotated subscription URL to the renderer.
    pub fn reset_subscription(&self) -> Result<(), String> {
        let response = self
            .authenticated_request(Method::GET, "/user/resetSecurity")?
            .send()
            .map_err(|_| "重置结果未确认，请勿重复提交；先刷新节点")?;
        let url: String = panel_response(response)?;
        if url.trim().is_empty() {
            return Err("重置结果未确认：后端未返回订阅地址".into());
        }
        Ok(())
    }
    pub fn traffic_records(&self) -> Result<Vec<TrafficRecord>, String> {
        let records: Vec<TrafficRecord> = self.authenticated_get("/user/stat/getTrafficLog")?;
        if records.iter().any(|r| {
            r.u < 0
                || r.d < 0
                || r.record_at <= 0
                || !r.server_rate.is_finite()
                || r.server_rate < 0.0
        }) {
            return Err("流量记录不符合后端契约".into());
        }
        Ok(records)
    }
}
