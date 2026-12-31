use crate::profile::{self, Node};
use base64::{
    Engine,
    engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD},
};
use ed25519_dalek::{Signature, VerifyingKey};
use reqwest::{
    Url,
    blocking::{Client, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io::Read, time::Duration};

const MAX_BODY: u64 = 4 * 1024 * 1024;
fn decode(raw: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(raw.trim())
        .or_else(|_| URL_SAFE.decode(raw.trim()))
        .map_err(|_| "签名编码错误".into())
}
pub fn verify_config(body: &[u8], trusted_keys: &[&str]) -> Result<Value, String> {
    let env: Value = serde_json::from_slice(body).map_err(|_| "配置格式错误")?;
    let payload = decode(env["payload_b64"].as_str().ok_or("配置缺少签名载荷")?)?;
    let sig = Signature::from_slice(&decode(env["signature"].as_str().ok_or("配置缺少签名")?)?)
        .map_err(|_| "签名长度无效")?;
    let valid = trusted_keys.iter().any(|key| {
        let Ok(raw) = decode(key) else {
            return false;
        };
        let Ok(bytes) = <[u8; 32]>::try_from(raw.as_slice()) else {
            return false;
        };
        VerifyingKey::from_bytes(&bytes).is_ok_and(|key| key.verify_strict(&payload, &sig).is_ok())
    });
    if !valid {
        return Err("远程配置签名验证失败".into());
    }
    serde_json::from_slice::<Value>(&payload)
        .map_err(|_| "签名配置内容无效".into())
        .and_then(|v| {
            if v.is_object() {
                Ok(v)
            } else {
                Err("配置不是对象".into())
            }
        })
}
pub(crate) fn https(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|_| "地址无效")?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("只允许可信 HTTPS 地址".into());
    }
    Ok(url)
}
fn client() -> Result<Client, String> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(format!("Litchi/{} ({})", env!("CARGO_PKG_VERSION"), if cfg!(target_os="macos") {"macOS"} else if cfg!(target_os="android") {"Android"} else {"Windows"}))
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "网络客户端初始化失败".into())
}
pub(crate) fn limited_body(r: Response) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    r.take(MAX_BODY + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "读取响应失败")?;
    if bytes.len() as u64 > MAX_BODY {
        return Err("响应数据过大".into());
    }
    Ok(bytes)
}
fn read_body(r: Response) -> Result<Vec<u8>, String> {
    if !r.status().is_success() {
        return Err(format!("请求失败（HTTP {}）", r.status().as_u16()));
    }
    limited_body(r)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelAuthFailure {
    Expired,
    Banned,
}

impl PanelAuthFailure {
    pub fn message(self) -> &'static str {
        match self {
            Self::Expired => "登录会话已失效，请重新登录",
            Self::Banned => "账号已被封禁，请联系管理员",
        }
    }
}

// Existing native commands return Result<_, String>. Reserve these exact
// messages for verified auth failures; ordinary HTTP errors carry the HTTP
// suffix below, so an unrelated forbidden response cannot trigger logout.
pub fn classify_panel_auth_error(error: &str) -> Option<PanelAuthFailure> {
    if error == PanelAuthFailure::Expired.message() {
        Some(PanelAuthFailure::Expired)
    } else if error == PanelAuthFailure::Banned.message() {
        Some(PanelAuthFailure::Banned)
    } else {
        None
    }
}

fn auth_failure_response(status: reqwest::StatusCode, body: &[u8]) -> Option<PanelAuthFailure> {
    if status != reqwest::StatusCode::FORBIDDEN {
        return None;
    }
    let value: Value = serde_json::from_slice(body).ok()?;
    if value["status"] != "fail"
        || value.get("data") != Some(&Value::Null)
        || value.get("error") != Some(&Value::Null)
    {
        return None;
    }
    match value["message"].as_str()? {
        "未登录或登陆已过期" => Some(PanelAuthFailure::Expired),
        "账号已被封禁" => Some(PanelAuthFailure::Banned),
        _ => None,
    }
}

pub(crate) fn panel_response<T: serde::de::DeserializeOwned>(r: Response) -> Result<T, String> {
    let status = r.status();
    let body = limited_body(r)?;
    if !status.is_success() {
        if let Some(failure) = auth_failure_response(status, &body) {
            return Err(failure.message().into());
        }
        // Only the trusted backend's bounded user-facing JSON message. Never
        // expose URLs, HTTP headers, raw HTML, credentials or full responses.
        if let Ok(v) = serde_json::from_slice::<Value>(&body) {
            if v["status"] == "fail" {
                if let Some(msg) = v["message"].as_str().filter(|s| !s.trim().is_empty()) {
                    return Err(format!(
                        "{}（HTTP {}）",
                        msg.chars().take(180).collect::<String>(),
                        status.as_u16()
                    ));
                }
            }
        }
        return Err(format!("请求失败（HTTP {}）", status.as_u16()));
    }
    data(&body)
}
/// Rust-Xboard main 2a2535f: crates/api/src/response.rs and
/// crates/core/src/services/{passport,guest,user}.rs. No legacy token aliases.
#[derive(Deserialize)]
struct Envelope<T> {
    status: String,
    data: Option<T>,
}
fn data<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, String> {
    let envelope: Envelope<T> =
        serde_json::from_slice(body).map_err(|_| "后端响应格式不符合契约")?;
    if envelope.status != "success" {
        return Err("后端明确返回失败".into());
    }
    envelope.data.ok_or("后端未返回业务数据".into())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmailWhitelist {
    Disabled(u8),
    Enabled(Vec<String>),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct GuestConfig {
    pub is_captcha: u8,
    pub is_email_verify: u8,
    pub is_invite_force: u8,
    pub email_whitelist_suffix: EmailWhitelist,
    pub captcha_type: String,
    pub app_url: Option<String>,
    pub tos_url: Option<String>,
}
impl GuestConfig {
    fn validate(&self) -> Result<(), String> {
        if self.is_captcha > 1
            || self.is_email_verify > 1
            || self.is_invite_force > 1
            || matches!(self.email_whitelist_suffix,EmailWhitelist::Disabled(n) if n!=0)
        {
            return Err("后端认证配置不符合契约".into());
        }
        Ok(())
    }
    fn require_no_captcha(&self) -> Result<(), String> {
        if self.is_captcha != 0 {
            return Err("后端已开启人机验证；本预览尚不能在桌面完成该验证".into());
        }
        Ok(())
    }
    pub fn official_page(&self, page: &str) -> Result<String, String> {
        if !matches!(page, "login" | "register" | "forgot-password" | "terms") {
            return Err("未知认证页面".into());
        }
        if page == "terms" {
            return Ok(https(self.tos_url.as_deref().ok_or("未配置服务条款")?)?.to_string());
        }
        let raw = self.app_url.as_deref().ok_or("后端未配置官网地址")?;
        let base = https(raw)?;
        if base.query().is_some() || base.fragment().is_some() {
            return Err("官网地址格式无效".into());
        }
        let entry = base.path().trim_matches('/');
        let suffix = if entry.is_empty() {
            format!("/{page}")
        } else {
            format!("/#/{page}")
        };
        Ok(format!("{}{suffix}", base.as_str().trim_end_matches('/')))
    }
}
#[derive(Deserialize)]
struct LoginResponse {
    requires_two_factor: bool,
    two_factor_token: Option<String>,
    auth_data: String,
}
#[derive(Deserialize)]
struct AuthData {
    auth_data: String,
}
#[derive(Deserialize)]
struct SubscribeResponse {
    subscribe_url: String,
}
#[derive(Deserialize)]
struct AccountInfo {
    email: String,
    balance: i64,
    banned: bool,
    discount: Option<i32>,
}
#[derive(Deserialize)]
struct AccountSubscription {
    plan_id: Option<i64>,
    expired_at: Option<i64>,
    u: i64,
    d: i64,
    transfer_enable: i64,
    device_limit: Option<i32>,
    speed_limit: Option<i32>,
    next_reset_at: Option<i64>,
    plan: Option<CatalogPlan>,
}
/// Only display data crosses IPC; tokens, UUIDs, links and node credentials
/// stay in the native process. Monetary values are integer cents.
#[derive(Debug, Deserialize, Serialize)]
pub struct Currency {
    pub currency: String,
    pub currency_symbol: String,
}
#[derive(Debug, Serialize)]
pub struct Catalog {
    pub currency: Currency,
    pub plans: Vec<CatalogPlan>,
}
#[derive(Debug, Serialize)]
pub struct AccountSummary {
    pub email: String,
    pub balance_cents: i64,
    pub currency: Currency,
    pub banned: bool,
    pub plan_name: Option<String>,
    pub plan_id: Option<i64>,
    pub discount_percent: Option<i32>,
    pub expired_at: Option<i64>,
    pub uploaded_bytes: i64,
    pub downloaded_bytes: i64,
    pub quota_bytes: i64,
    pub device_limit: Option<i32>,
    pub speed_limit: Option<i32>,
    pub next_reset_at: Option<i64>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct CatalogPlan {
    pub id: i64,
    pub name: String,
    pub transfer_enable: i64, // Display GB, not subscription bytes.
    pub device_limit: Option<i32>,
    pub speed_limit: Option<i32>,
    pub month_price: Option<i64>,
    pub quarter_price: Option<i64>,
    pub half_year_price: Option<i64>,
    pub year_price: Option<i64>,
    pub two_year_price: Option<i64>,
    pub three_year_price: Option<i64>,
    pub onetime_price: Option<i64>,
    pub reset_price: Option<i64>,
    pub content: Option<String>,
    pub renew: bool,
}
impl CatalogPlan {
    fn clear_purchase_prices(&mut self) {
        self.month_price = None;
        self.quarter_price = None;
        self.half_year_price = None;
        self.year_price = None;
        self.two_year_price = None;
        self.three_year_price = None;
        self.onetime_price = None;
    }
}
fn purchase_catalog(
    mut plans: Vec<CatalogPlan>,
    sub: AccountSubscription,
    banned: bool,
    now: i64,
) -> Result<Vec<CatalogPlan>, String> {
    let holds_slot = !banned && sub.transfer_enable > 0
        && sub.expired_at.is_none_or(|exp| exp > now);
    for plan in &mut plans {
        if Some(plan.id) != sub.plan_id || !holds_slot {
            plan.reset_price = None;
        }
        if Some(plan.id) == sub.plan_id && !plan.renew {
            plan.clear_purchase_prices();
        }
    }
    if let Some(mut current) = sub.plan {
        if Some(current.id) != sub.plan_id {
            return Err("当前套餐数据不符合后端契约".into());
        }
        if holds_slot && !plans.iter().any(|p| p.id == current.id) {
            // Holds the current slot even when used traffic is exhausted.
            // The current backend validates again atomically on order save.
            if !current.renew {
                current.clear_purchase_prices();
            }
            if current.renew || current.reset_price.is_some() {
                plans.push(current);
            }
        }
    } else if sub.plan_id.is_some() {
        return Err("当前套餐数据不符合后端契约".into());
    }
    Ok(plans)
}

#[cfg(test)]
#[test]
fn current_plan_catalog_preserves_renewal_and_depleted_reset() {
    fn plan(id: i64, renew: bool) -> CatalogPlan {
        CatalogPlan {
            id, name: "fixture".into(), transfer_enable: 1, device_limit: None,
            speed_limit: None, month_price: Some(0), quarter_price: None,
            half_year_price: None, year_price: Some(123), two_year_price: None,
            three_year_price: None, onetime_price: None, reset_price: Some(0),
            content: Some("Actual terms".into()), renew,
        }
    }
    fn sub(renew: bool, expires: Option<i64>) -> AccountSubscription {
        AccountSubscription {
            plan_id: Some(1), expired_at: expires, u: 1024, d: 0,
            transfer_enable: 1024, device_limit: None, speed_limit: None,
            next_reset_at: None, plan: Some(plan(1, renew)),
        }
    }
    let result = purchase_catalog(vec![plan(2, true)], sub(true, None), false, 100).unwrap();
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].reset_price, None);
    assert_eq!(result[1].month_price, Some(0));
    assert_eq!(result[1].reset_price, Some(0));
    assert_eq!(result[1].content.as_deref(), Some("Actual terms"));
    let result = purchase_catalog(vec![], sub(false, Some(101)), false, 100).unwrap();
    assert_eq!(result[0].month_price, None);
    assert_eq!(result[0].year_price, None);
    assert_eq!(result[0].reset_price, Some(0));
    assert!(purchase_catalog(vec![], sub(true, Some(100)), false, 100).unwrap().is_empty());
    assert!(purchase_catalog(vec![], sub(true, None), true, 100).unwrap().is_empty());
    let result = purchase_catalog(vec![plan(1, false)], sub(false, None), false, 100).unwrap();
    assert_eq!(result[0].month_price, None);
    assert_eq!(result[0].reset_price, Some(0));
}

fn valid_email_code(s: &str) -> bool {
    s.len() == 6 && s.bytes().all(|b| b.is_ascii_digit())
}
pub(crate) fn validate_new_password(s: &str) -> Result<(), String> {
    if s.chars().count() < 8 || s.len() > 128 {
        return Err("密码至少8个字符且UTF-8长度不超过128字节".into());
    }
    Ok(())
}
fn bearer(value: String) -> Result<String, String> {
    if value
        .strip_prefix("Bearer ")
        .is_some_and(|v| !v.is_empty() && !v.contains(char::is_whitespace))
    {
        Ok(value)
    } else {
        Err("登录未返回有效 Bearer 会话".into())
    }
}
/// Serialized only to the current-user DPAPI file; never returned over IPC.
#[derive(Serialize, Deserialize)]
pub struct SavedSession {
    base: String,
    authorization: String,
}
#[derive(Deserialize)]
struct LoginCheck {
    is_login: bool,
}
#[derive(Deserialize)]
struct ActiveSession {
    id: i64,
    is_current: bool,
}
/// Signed product switches can hide existing features but cannot invent
/// unsupported backend capabilities. Keep already-published config defaults.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub struct PanelFeatures {
    pub shop: bool,
    pub invite: bool,
    pub wallet: bool,
    pub orders: bool,
    pub traffic: bool,
    pub tickets: bool,
    pub gift_card: bool,
    pub online_devices: bool,
    pub telegram: bool,
}

impl Default for PanelFeatures {
    fn default() -> Self {
        Self {
            shop: true,
            invite: true,
            wallet: true,
            orders: true,
            traffic: true,
            tickets: true,
            gift_card: true,
            online_devices: false,
            telegram: true,
        }
    }
}

impl PanelFeatures {
    fn from_signed_config(config: &Value) -> Self {
        let switches = &config["panel_features"];
        let enabled = |key: &str| switches.get(key).and_then(Value::as_bool).unwrap_or(true);
        Self {
            shop: enabled("shop"),
            invite: enabled("invite"),
            wallet: enabled("wallet"),
            orders: enabled("orders"),
            traffic: enabled("traffic"),
            tickets: enabled("tickets"),
            gift_card: enabled("gift_card"),
            // Current Rust-Xboard account contract exposes a device limit,
            // not a live proxy device count. Do not enable an invented API.
            online_devices: false,
            telegram: enabled("telegram"),
        }
    }
}

#[derive(Clone)]
pub struct Panel {
    client: Client,
    bases: Vec<String>,
    active: usize,
    auth: Option<String>,
    challenge: Option<String>,
    features: PanelFeatures,
    pub(crate) invite_url_base: Option<String>,
}
impl Panel {
    pub fn fetch_signed(config_url: &str, trusted_keys: &[&str]) -> Result<Self, String> {
        let client = client()?;
        let config = Self::fetch_signed_with(&client, config_url, trusted_keys)?;
        Self::from_config(client, &config)
    }
    pub fn fetch_signed_payload(config_url: &str, trusted_keys: &[&str]) -> Result<Value, String> {
        Self::fetch_signed_with(&client()?, config_url, trusted_keys)
    }
    fn fetch_signed_with(
        client: &Client,
        config_url: &str,
        trusted_keys: &[&str],
    ) -> Result<Value, String> {
        let response = client
            .get(https(config_url)?)
            .send()
            .map_err(|_| "远程配置请求失败")?;
        verify_config(&read_body(response)?, trusted_keys)
    }
    fn from_config(client: Client, config: &Value) -> Result<Self, String> {
        if config.get("panel_type").and_then(Value::as_str) != Some("xboard") {
            return Err("签名配置未指定 XBoard 后端".into());
        }
        let bases = config["api_base_list"]
            .as_array()
            .ok_or("签名配置缺少 API 地址")?
            .iter()
            .map(|v| {
                https(v.as_str().ok_or("API 地址格式错误")?).and_then(|u| {
                    if u.query().is_some() || u.fragment().is_some() {
                        return Err("API 地址不能包含查询参数或片段".into());
                    }
                    Ok(u.to_string().trim_end_matches('/').to_owned())
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if bases.is_empty() {
            return Err("签名配置没有 API 地址".into());
        }
        // Current Rust-Xboard user/guest contract is v1. Do not speculate on
        // v2 aliases; fail explicitly if the signed configuration diverges.
        if config["api_prefix"].as_str().map(|s| s.trim_matches('/')) != Some("api/v1") {
            return Err("签名配置 API 前缀与当前 Rust-Xboard 契约不一致".into());
        }
        Ok(Self {
            client,
            bases,
            active: 0,
            auth: None,
            challenge: None,
            features: PanelFeatures::from_signed_config(config),
            invite_url_base: ["invite_url_base", "invite_base_url", "invite_url", "frontend_url", "site_url"]
                .iter()
                .filter_map(|key| config.get(key).and_then(Value::as_str))
                .find_map(|value| https(value).ok().map(|url| url.to_string())),
        })
    }
    pub fn features(&self) -> PanelFeatures {
        self.features
    }

    /// Do not invalidate a newer login after an older request finishes.
    pub fn same_session(&self, other: &Self) -> bool {
        self.auth.is_some()
            && self.auth == other.auth
            && self.bases[self.active] == other.bases[other.active]
    }

    pub fn check_session(&self) -> Result<(), String> {
        let check: LoginCheck = self.authenticated_get("/user/checkLogin")?;
        if !check.is_login {
            return Err(PanelAuthFailure::Expired.message().into());
        }
        Ok(())
    }
    fn url(&self, path: &str) -> String {
        format!("{}/api/v1{path}", self.bases[self.active])
    }
    /// Current signed API origin only; do not select another origin once authenticated.
    pub(crate) fn current_guest_config(&self) -> Result<GuestConfig, String> {
        let response = self
            .client
            .get(self.url("/guest/comm/config"))
            .send()
            .map_err(|_| "官网配置读取失败")?;
        let config: GuestConfig = panel_response(response)?;
        config.validate()?;
        Ok(config)
    }
    pub fn guest_config(&mut self) -> Result<GuestConfig, String> {
        // Select a signed reachable base only before any auth mutation.
        for i in 0..self.bases.len() {
            self.active = i;
            if let Ok(response) = self.client.get(self.url("/guest/comm/config")).send() {
                let guest: GuestConfig = panel_response(response)?;
                guest.validate()?;
                return Ok(guest);
            }
        }
        Err("所有已签名的 API 地址均无法连接".into())
    }
    fn current_guest(&self) -> Result<GuestConfig, String> {
        let response = self
            .client
            .get(self.url("/guest/comm/config"))
            .send()
            .map_err(|_| "无法读取认证配置")?;
        let guest: GuestConfig = panel_response(response)?;
        guest.validate()?;
        Ok(guest)
    }
    fn guest_post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        body: Value,
    ) -> Result<T, String> {
        let response = self
            .client
            .post(self.url(path))
            .json(&body)
            .send()
            .map_err(|_| "认证请求结果未确认，请核对后再操作")?;
        panel_response(response)
    }
    pub fn send_email_code(&self, email: &str) -> Result<(), String> {
        self.current_guest()?.require_no_captcha()?;
        let sent: bool = self.guest_post(
            "/passport/comm/sendEmailVerify",
            json!({"email":email.trim()}),
        )?;
        if !sent {
            return Err("后端未确认验证码发送".into());
        }
        Ok(())
    }
    pub fn register(
        &mut self,
        email: &str,
        password: &str,
        email_code: Option<&str>,
        invite_code: Option<&str>,
    ) -> Result<(), String> {
        let guest = self.current_guest()?;
        if guest.is_email_verify == 0 {
            guest.require_no_captcha()?;
        }
        let code = email_code.map(str::trim).filter(|v| !v.is_empty());
        let invite = invite_code.map(str::trim).filter(|v| !v.is_empty());
        if guest.is_email_verify == 1 && !code.is_some_and(valid_email_code) {
            return Err("请输入6位邮箱验证码".into());
        }
        if guest.is_invite_force == 1 && invite.is_none() {
            return Err("请输入邀请码".into());
        }
        validate_new_password(password)?;
        let result:AuthData=self.guest_post("/passport/auth/register",json!({
            "email":email.trim(),"password":password,"email_code":if guest.is_email_verify==1 {code}else{None},"invite_code":invite
        }))?;
        self.auth = Some(bearer(result.auth_data)?);
        self.challenge = None;
        Ok(())
    }
    pub fn reset_password(
        &self,
        email: &str,
        password: &str,
        email_code: &str,
    ) -> Result<(), String> {
        if !valid_email_code(email_code.trim()) {
            return Err("请输入6位邮箱验证码".into());
        }
        validate_new_password(password)?;
        let ok: bool = self.guest_post(
            "/passport/auth/forget",
            json!({"email":email.trim(),"password":password,"email_code":email_code.trim()}),
        )?;
        if !ok {
            return Err("后端未确认密码重置".into());
        }
        Ok(())
    }
    pub fn login(&mut self, email: &str, password: &str) -> Result<bool, String> {
        self.auth = None;
        self.challenge = None;
        self.guest_config()?.require_no_captcha()?;
        let res = self
            .client
            .post(self.url("/passport/auth/login"))
            .json(&json!({"email":email,"password":password}))
            .send()
            .map_err(|_| "登录请求失败")?;
        let response: LoginResponse = panel_response(res)?;
        if response.requires_two_factor {
            self.challenge = Some(
                response
                    .two_factor_token
                    .filter(|v| !v.is_empty())
                    .ok_or("后端未返回二次验证凭据")?,
            );
            return Ok(true);
        }
        self.auth = Some(bearer(response.auth_data)?);
        Ok(false)
    }
    pub fn login_two_factor(&mut self, code: &str) -> Result<(), String> {
        let challenge = self
            .challenge
            .as_ref()
            .ok_or("二次验证会话不存在，请重新登录")?;
        let res = self
            .client
            .post(self.url("/passport/auth/loginTwoFactor"))
            .json(&json!({"two_factor_token":challenge,"code":code}))
            .send()
            .map_err(|_| "二次验证请求失败")?;
        let result: AuthData = panel_response(res)?;
        self.auth = Some(bearer(result.auth_data)?);
        self.challenge = None;
        Ok(())
    }
    pub fn saved_session(&self) -> Result<SavedSession, String> {
        Ok(SavedSession {
            base: self.bases[self.active].clone(),
            authorization: self.auth.clone().ok_or("请先登录")?,
        })
    }
    /// Reuse the saved bearer only on a still-trusted exact signed endpoint.
    /// Explicit unauthorized response expires the stored session; network
    /// failure does not silently log the user out or replay the password.
    pub fn restore_session(&mut self, saved: SavedSession) -> Result<bool, String> {
        self.auth = None;
        self.challenge = None;
        let Some(active) = self.bases.iter().position(|base| base == &saved.base) else {
            return Ok(false);
        };
        let auth = bearer(saved.authorization)?;
        self.active = active;
        let response = self
            .client
            .get(self.url("/user/checkLogin"))
            .header("Authorization", &auth)
            .send()
            .map_err(|_| "恢复会话时无法连接后端，请重试")?;
        // The pinned Rust-Xboard verifier rejects expired/revoked JWTs with
        // a 403 JSON envelope. Do not confuse a CDN's generic 403 with expiry.
        if response.status() == reqwest::StatusCode::FORBIDDEN {
            let body = limited_body(response)?;
            match auth_failure_response(reqwest::StatusCode::FORBIDDEN, &body) {
                Some(PanelAuthFailure::Expired) => return Ok(false),
                Some(failure) => return Err(failure.message().into()),
                None => (),
            }
            return Err("恢复会话请求被拒绝（HTTP 403）".into());
        }
        let check: LoginCheck = panel_response(response)?;
        if check.is_login {
            self.auth = Some(auth);
        }
        Ok(check.is_login)
    }
    pub fn revoke_current(&self) -> Result<(), String> {
        if self.auth.is_none() {
            return Ok(());
        }
        let sessions: Vec<ActiveSession> = self.authenticated_get("/user/getActiveSession")?;
        let mut current = sessions.iter().filter(|s| s.is_current);
        let id = current.next().ok_or("后端未确认当前登录会话")?.id;
        if current.next().is_some() {
            return Err("后端返回多个当前会话".into());
        }
        let response = self
            .client
            .post(self.url("/user/removeActiveSession"))
            .header("Authorization", self.auth.as_ref().unwrap())
            .json(&json!({"session_id":id}))
            .send()
            .map_err(|_| "无法确认服务端会话退出")?;
        if !panel_response::<bool>(response)? {
            return Err("服务端未确认会话退出".into());
        }
        Ok(())
    }
    pub fn logout(&mut self) {
        self.auth = None;
        self.challenge = None;
    }
    pub(crate) fn public_at_api_origin(&self, path: &str) -> Result<Response, String> {
        let base = https(&self.bases[self.active])?;
        let url = base.join(path).map_err(|_| "图片地址无效")?;
        if url.origin() != base.origin() {
            return Err("图片地址不属于当前后端".into());
        }
        // Uploaded ticket images are public on the API origin. Never send the bearer.
        self.client
            .get(url)
            .send()
            .map_err(|_| "图片请求失败".into())
    }
    pub(crate) fn authenticated_request(
        &self,
        method: reqwest::Method,
        path: &str,
    ) -> Result<reqwest::blocking::RequestBuilder, String> {
        let auth = self.auth.as_ref().ok_or("请先登录")?;
        Ok(self
            .client
            .request(method, self.url(path))
            .header("Authorization", auth))
    }
    pub(crate) fn authenticated_get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<T, String> {
        let res = self
            .authenticated_request(reqwest::Method::GET, path)?
            .send()
            .map_err(|_| "业务数据请求失败")?;
        panel_response(res)
    }
    pub fn account(&self) -> Result<AccountSummary, String> {
        let info: AccountInfo = self.authenticated_get("/user/info")?;
        let sub: AccountSubscription = self.authenticated_get("/user/getSubscribe")?;
        if sub.plan_id.is_some() != sub.plan.is_some()
            || sub.u < 0
            || sub.d < 0
            || sub.transfer_enable < 0
        {
            return Err("套餐或流量数据不符合后端契约".into());
        }
        let currency = self.authenticated_get("/user/comm/config")?;
        Ok(AccountSummary {
            currency,
            email: info.email,
            balance_cents: info.balance,
            banned: info.banned,
            plan_name: sub.plan.map(|p| p.name),
            plan_id: sub.plan_id,
            discount_percent: info.discount,
            expired_at: sub.expired_at,
            uploaded_bytes: sub.u,
            downloaded_bytes: sub.d,
            quota_bytes: sub.transfer_enable,
            device_limit: sub.device_limit,
            speed_limit: sub.speed_limit,
            next_reset_at: sub.next_reset_at,
        })
    }
    pub fn catalog(&self) -> Result<Catalog, String> {
        let plans: Vec<CatalogPlan> = self.authenticated_get("/user/plan/fetch")?;
        let sub: AccountSubscription = self.authenticated_get("/user/getSubscribe")?;
        let info: AccountInfo = self.authenticated_get("/user/info")?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "系统时间无效")?.as_secs() as i64;
        Ok(Catalog {
            currency: self.authenticated_get("/user/comm/config")?,
            plans: purchase_catalog(plans, sub, info.banned, now)?,
        })
    }
    pub fn nodes(&self) -> Result<Vec<Node>, String> {
        let auth = self.auth.as_ref().ok_or("请先登录")?;
        let res = self
            .client
            .get(self.url("/user/getSubscribe"))
            .header("Authorization", auth)
            .send()
            .map_err(|_| "订阅信息请求失败")?;
        let response: SubscribeResponse = panel_response(res)?;
        let url = https(&response.subscribe_url)?;
        // No panel Authorization header and no redirects on subscription requests.
        let profile = self
            .client
            .get(url)
            .header("User-Agent", "sing-box 1.13.13")
            .header("Accept", "application/json, text/plain;q=0.9, */*;q=0.8")
            .send()
            .map_err(|_| "订阅下载失败")?;
        let mut nodes = profile::parse(&read_body(profile)?)?;
        match self.node_metadata() {
            Ok(metadata) => profile::apply_metadata(&mut nodes, &metadata),
            Err(_) => eprintln!("Node metadata unavailable; subscription remains usable"),
        }
        Ok(nodes)
    }
    fn node_metadata(&self) -> Result<Vec<profile::NodeMetadata>, String> {
        // Actual Rust-Xboard endpoint: bare {data:[...]}, not status envelope.
        #[derive(Deserialize)]
        struct MetadataResponse {
            data: Vec<profile::NodeMetadata>,
        }
        let response = self.authenticated_request(reqwest::Method::GET, "/user/server/fetch")?
            .timeout(Duration::from_secs(5))
            .send().map_err(|_| "节点标签请求失败")?;
        let result: MetadataResponse = serde_json::from_slice(&read_body(response)?)
            .map_err(|_| "节点标签响应格式错误")?;
        Ok(result.data)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    #[test]
    fn auth_failure_requires_exact_backend_forbidden_envelope() {
        let forbidden = reqwest::StatusCode::FORBIDDEN;
        let expired = json!({"status":"fail","message":"未登录或登陆已过期","data":null,"error":null});
        let banned = json!({"status":"fail","message":"账号已被封禁","data":null,"error":null});
        for (body, expected) in [(expired.clone(), PanelAuthFailure::Expired), (banned, PanelAuthFailure::Banned)] {
            assert_eq!(auth_failure_response(forbidden, &serde_json::to_vec(&body).unwrap()), Some(expected));
            assert_eq!(classify_panel_auth_error(expected.message()), Some(expected));
            assert_eq!(auth_failure_response(reqwest::StatusCode::BAD_REQUEST, &serde_json::to_vec(&body).unwrap()), None);
            assert_eq!(classify_panel_auth_error(&format!("{}（HTTP 403）", expected.message())), None);
        }
        assert_eq!(auth_failure_response(forbidden,b"<html>Forbidden</html>"),None);
        for changed in [json!({"status":"fail","message":"未登录或登陆已过期"}),json!({"status":"success","message":"未登录或登陆已过期","data":null,"error":null}),json!({"status":"fail","message":"账号已被封禁，请重试","data":null,"error":null}),json!({"status":"fail","message":"未登录或登陆已过期","data":{},"error":null})] {
            assert_eq!(auth_failure_response(forbidden, &serde_json::to_vec(&changed).unwrap()), None);
        }
    }

    #[test]
    fn signed_features_keep_existing_defaults_and_never_invent_online_devices() {
        assert_eq!(PanelFeatures::from_signed_config(&json!({})), PanelFeatures::default());
        let selected = PanelFeatures::from_signed_config(&json!({"panel_features":{
            "shop":false,"wallet":false,"orders":false,"invite":false,"gift_card":false,"traffic":false,"tickets":false,"telegram":false,"online_devices":true
        }}));
        assert_eq!(selected, PanelFeatures{shop:false,wallet:false,orders:false,invite:false,gift_card:false,traffic:false,tickets:false,telegram:false,online_devices:false});
        assert!(PanelFeatures::from_signed_config(&json!({"panel_features":{"traffic":"false"}})).traffic);
    }

    #[test]
    fn actual_xboard_envelope_no_token_fallback() {
        let success=br#"{"status":"success","message":"ok","data":{"auth_data":"Bearer fixture","token":"other","requires_two_factor":false,"is_admin":false},"error":null}"#;
        let parsed: LoginResponse = data(success).unwrap();
        assert_eq!(bearer(parsed.auth_data).unwrap(), "Bearer fixture");
        let fail=br#"{"status":"fail","message":"failed","data":{"auth_data":"Bearer fake","requires_two_factor":false},"error":null}"#;
        assert!(data::<LoginResponse>(fail).is_err());
        let legacy = br#"{"data":{"token":"fixture"}}"#;
        assert!(data::<LoginResponse>(legacy).is_err());
        assert!(bearer("fixture".into()).is_err());
        let guest: GuestConfig = data(br#"{"status":"success","data":{"is_captcha":1,"is_email_verify":1,"is_invite_force":0,"email_whitelist_suffix":0,"captcha_type":"turnstile"}}"#).unwrap();
        assert_eq!(guest.is_captcha, 1);
    }
    #[test]
    fn wire_contract_through_https_login_challenge_subscription() {
        use rustls::{
            ServerConfig, ServerConnection, StreamOwned,
            pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer},
        };
        use std::{
            io::{BufRead, BufReader, Write},
            net::TcpListener,
            sync::Arc,
            thread,
        };
        let _ = rustls::crypto::ring::default_provider().install_default();
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let ca = cert.der().clone();
        let private = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der()));
        let tls = Arc::new(
            ServerConfig::builder()
                .with_no_client_auth()
                .with_single_cert(vec![ca.clone()], private)
                .unwrap(),
        );
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!(
            "https://localhost:{}",
            listener.local_addr().unwrap().port()
        );
        let origin = base.clone();
        let server = thread::spawn(move || {
            for step in 0..6 {
                let (socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut stream =
                    StreamOwned::new(ServerConnection::new(tls.clone()).unwrap(), socket);
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let first = line.clone();
                let mut headers = std::collections::HashMap::new();
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    let (key, value) = line.split_once(':').unwrap();
                    headers.insert(key.to_ascii_lowercase(), value.trim().to_owned());
                }
                let len = headers
                    .get("content-length")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0);
                let mut body = vec![0; len];
                reader.read_exact(&mut body).unwrap();
                let response=match step {
                    0=>{
                        assert_eq!(first,"GET /api/v1/guest/comm/config HTTP/1.1\r\n");
                        assert!(!headers.contains_key("authorization"));
                        json!({"status":"success","data":{"is_captcha":0,"is_email_verify":0,"is_invite_force":0,"email_whitelist_suffix":0,"captcha_type":"turnstile"}})
                    },
                    1=>{
                        assert_eq!(first,"POST /api/v1/passport/auth/login HTTP/1.1\r\n");
                        assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(),json!({"email":"fixture@example.org","password":"synthetic-password"}));
                        json!({"status":"success","data":{"requires_two_factor":true,"two_factor_token":"fixture-2fa","auth_data":"","token":"","is_admin":true}})
                    },
                    2=>{
                        assert_eq!(first,"POST /api/v1/passport/auth/loginTwoFactor HTTP/1.1\r\n");
                        assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(),json!({"two_factor_token":"fixture-2fa","code":"123456"}));
                        json!({"status":"success","data":{"auth_data":"Bearer fixture-session","token":"fixture-token","is_admin":true}})
                    },
                    3=>{
                        assert_eq!(first,"GET /api/v1/user/getSubscribe HTTP/1.1\r\n");
                        assert_eq!(headers["authorization"],"Bearer fixture-session");
                        json!({"status":"success","data":{"subscribe_url":format!("{origin}/subscribe/fixture-secret")}})
                    },
                    4=>{
                        assert_eq!(first,"GET /subscribe/fixture-secret HTTP/1.1\r\n");
                        assert_eq!(headers["user-agent"],"sing-box 1.13.13");
                        assert!(!headers.contains_key("authorization"));
                        json!({"outbounds":[{"type":"socks","tag":"Fixture","server":"example.org","server_port":1080}]})
                    },
                    _=>{
                        assert_eq!(first,"GET /api/v1/user/server/fetch HTTP/1.1\r\n");
                        assert_eq!(headers["authorization"],"Bearer fixture-session");
                        json!({"data":[{"id":99,"type":"socks","name":"Fixture","tags":["QA tag","QA tag"," "]}]})
                    }
                }.to_string();
                drop(reader);
                write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",response.len(),response).unwrap();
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
        let mut panel = Panel::from_config(
            client,
            &json!({"panel_type":"xboard","api_prefix":"/api/v1","api_base_list":[base]}),
        )
        .unwrap();
        assert!(
            panel
                .login("fixture@example.org", "synthetic-password")
                .unwrap()
        );
        assert!(panel.nodes().is_err()); // challenge has not authenticated yet
        panel.login_two_factor("123456").unwrap();
        let nodes = panel.nodes().unwrap();
        assert_eq!(nodes[0].name, "Fixture");
        assert_eq!(nodes[0].id, 1);
        assert_eq!(nodes[0].tags.as_deref(), Some(&["QA tag".to_owned()][..]));
        assert!(panel.login_two_factor("123456").is_err()); // challenge locally consumed
        server.join().unwrap();
    }

    #[test]
    #[ignore = "requires disposable pinned Rust-Xboard + PostgreSQL + TLS reverse proxy"]
    fn real_rust_xboard_account_catalog() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let base = std::env::var("LITCHI_XB_TEST_BASE").unwrap();
        assert_eq!(https(&base).unwrap().host_str(), Some("localhost"));
        let ca = std::fs::read(std::env::var("LITCHI_XB_TEST_CA").unwrap()).unwrap();
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .add_root_certificate(reqwest::Certificate::from_pem(&ca).unwrap())
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        // Assert transport first so a TLS failure cannot count as rejected credentials.
        let guest: GuestConfig = panel_response(
            client
                .get(format!("{base}/api/v1/guest/comm/config"))
                .send()
                .expect(
                    "Rustls must validate the QA leaf certificate and reach the actual backend",
                ),
        )
        .expect("actual guest configuration");
        assert_eq!(guest.is_captcha, 0);
        let mut panel = Panel::from_config(
            client,
            &json!({
                "panel_type":"xboard", "api_prefix":"api/v1", "api_base_list":[base]
            }),
        )
        .unwrap();
        assert!(panel.account().is_err());
        assert!(panel.catalog().is_err());
        let denied = panel
            .login("litchi-qa@example.org", "wrong-password")
            .unwrap_err();
        assert!(
            denied.contains("HTTP"),
            "expected actual HTTP authentication denial: {denied}"
        );
        assert!(panel.account().is_err());
        assert!(
            !panel
                .login("litchi-qa@example.org", "QA-only-9password")
                .unwrap()
        );
        let account = panel.account().unwrap();
        assert_eq!(account.email, "litchi-qa@example.org");
        assert_eq!(account.balance_cents, 12345);
        assert_eq!(account.currency.currency, "USD");
        assert_eq!(account.currency.currency_symbol, "$");
        assert_eq!(account.plan_name.as_deref(), Some("Litchi QA"));
        assert_eq!(
            (
                account.uploaded_bytes,
                account.downloaded_bytes,
                account.quota_bytes
            ),
            (123, 456, 10737418240)
        );
        assert_eq!(account.device_limit, Some(3));
        let catalog = panel.catalog().unwrap();
        assert_eq!(catalog.currency.currency, "USD");
        let plan = catalog
            .plans
            .iter()
            .find(|p| p.name == "Litchi QA")
            .expect("actual available plan");
        assert_eq!(plan.transfer_enable, 10);
        assert_eq!(plan.month_price, Some(1299));
        let nodes = panel.nodes().unwrap();
        assert!(
            nodes
                .iter()
                .any(|n| n.name.contains("Litchi QA node") && n.protocol == "shadowsocks" && n.tags.as_deref() == Some(&["QA display tag".to_owned()][..]))
        );
        // Real PostgreSQL orders and balance, never a production account or
        // gateway payment. A redirect is inspected, not followed.
        let plan_id = plan.id;
        let coupon = panel.coupon("LITCHI-QA", plan_id, "month_price").unwrap();
        assert_eq!((coupon.coupon_type, coupon.value), (1, 199));
        assert!(
            panel
                .coupon("NOT-A-COUPON", plan_id, "month_price")
                .is_err()
        );
        assert!(
            panel
                .create_order(plan_id, "month_price", None, 1298)
                .is_err()
        );
        let cancelled = panel
            .create_order(plan_id, "month_price", Some("LITCHI-QA"), 1299)
            .unwrap();
        let detail = panel.order_detail(&cancelled).unwrap();
        assert_eq!(
            (
                detail.status,
                detail.total_amount,
                detail.balance_amount,
                detail.discount_amount
            ),
            (0, 0, Some(1100), Some(199))
        );
        assert_eq!(panel.account().unwrap().balance_cents, 11245);
        assert!(
            panel
                .create_order(plan_id, "month_price", None, 1299)
                .is_err()
        );
        panel.cancel_order(&cancelled).unwrap();
        assert_eq!(panel.order_status(&cancelled).unwrap(), 2);
        assert_eq!(panel.account().unwrap().balance_cents, 12345);
        assert!(panel.cancel_order(&cancelled).is_err());
        let paid = panel
            .create_order(plan_id, "month_price", None, 1299)
            .unwrap();
        assert!(
            panel.checkout(&paid, None, 1).is_err(),
            "wrong payable must not settle"
        );
        assert_eq!(panel.order_status(&paid).unwrap(), 0);
        assert_eq!(
            panel.checkout(&paid, None, 0).unwrap(),
            crate::commerce::Checkout::Paid
        );
        assert_eq!(panel.order_status(&paid).unwrap(), 3);
        assert_eq!(panel.account().unwrap().balance_cents, 11046);
        assert!(panel.topup(99).is_err());
        let topup = panel.topup(888).unwrap();
        let method = panel
            .payment_methods()
            .unwrap()
            .into_iter()
            .find(|m| m.name == "Litchi QA gateway")
            .unwrap();
        assert_eq!(crate::commerce::quote(888, Some(&method)).unwrap(), 925);
        assert!(panel.checkout(&topup, Some(method.id), 924).is_err());
        let result = panel.checkout(&topup, Some(method.id), 925).unwrap();
        let crate::commerce::Checkout::Redirect { url } = result else {
            panic!("expected actual EPay redirect")
        };
        let gateway = https(&url).unwrap();
        assert_eq!(gateway.host_str(), Some("example.com"));
        assert_eq!(gateway.path(), "/submit.php");
        assert!(
            gateway
                .query_pairs()
                .any(|(k, v)| k == "out_trade_no" && v == topup)
        );
        assert!(
            gateway
                .query_pairs()
                .any(|(k, v)| k == "money" && v == "9.25")
        );
        assert_eq!(
            panel.order_status(&topup).unwrap(),
            0,
            "redirect is not payment"
        );
        assert_eq!(
            panel.order_detail(&topup).unwrap().handling_amount,
            Some(37)
        );
        panel.cancel_order(&topup).unwrap();
        assert_eq!(panel.order_status(&topup).unwrap(), 2);
        assert_eq!(panel.account().unwrap().balance_cents, 11046);
        let orders = panel.orders().unwrap();
        assert!(orders.iter().any(|o| o.trade_no == paid && o.status == 3));
        assert!(
            orders
                .iter()
                .any(|o| o.trade_no == topup && o.period == "topup" && o.status == 2)
        );
        // Actual content pagination, visible-only knowledge and real stored
        // image upload/download + support thread state transitions.
        let page1 = panel.notices(1).unwrap();
        assert_eq!((page1.total, page1.data.len()), (6, 5));
        let page2 = panel.notices(2).unwrap();
        assert_eq!((page2.total, page2.data.len()), (6, 1));
        assert_eq!(page1.data[0].title, "QA notice 1");
        assert_eq!(panel.popup_notice().unwrap().unwrap().title, "QA notice 1");
        let grouped = panel.knowledge("", "zh-CN").unwrap();
        assert_eq!(grouped["QA help"].len(), 1);
        assert!(grouped["QA help"][0].body.is_none());
        let article = panel.knowledge_detail(grouped["QA help"][0].id).unwrap();
        assert_eq!(article.title, "QA unique article");
        assert!(article.body.unwrap().contains("Actual QA help content"));
        assert!(panel.knowledge("NO_MATCH_QA", "zh-CN").unwrap().is_empty());
        let english = panel.knowledge("", "en-US").unwrap();
        assert_eq!(english["QA help"].len(), 1);
        assert_eq!(english["QA help"][0].title, "QA English article");
        assert!(panel.knowledge("", "zh-TW").unwrap().is_empty());
        assert!(panel.knowledge("", "invalid-language").is_err());

        assert!(panel.ticket_image_enabled().unwrap());
        assert!(panel.upload_ticket_image(vec![1, 2, 3]).is_err());
        let image = std::fs::read(std::env::var("LITCHI_XB_QA_TICKET_IMAGE").unwrap()).unwrap();
        let uploaded = panel
            .upload_ticket_image_encoded(&base64::engine::general_purpose::STANDARD.encode(image))
            .unwrap();
        assert!(crate::support::ticket_path(&uploaded.url));
        assert!(
            panel
                .ticket_image(&uploaded.url)
                .unwrap()
                .starts_with("data:image/jpeg;base64,")
        );
        assert!(panel.tickets().unwrap().is_empty());
        let images = vec![uploaded.url.clone()];
        panel
            .create_ticket("QA ticket", 1, "QA original message", &images)
            .unwrap();
        assert!(
            panel
                .create_ticket("QA duplicate", 1, "duplicate", &[])
                .is_err()
        );
        let tickets = panel.tickets().unwrap();
        assert_eq!(tickets.len(), 1);
        let tid = tickets[0].id;
        let detail = panel.ticket(tid).unwrap();
        assert_eq!((detail.status, detail.reply_status), (0, 0));
        let messages = detail.message.unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].images, images);
        assert!(messages[0].is_me);
        panel.reply_ticket(tid, "QA reply", &[]).unwrap();
        assert_eq!(panel.ticket(tid).unwrap().message.unwrap().len(), 2);
        panel.close_ticket(tid).unwrap();
        assert_eq!(panel.ticket(tid).unwrap().status, 1);
        assert!(panel.reply_ticket(tid, "closed reply", &[]).is_err());
        let mut new_account = Panel::from_config(
            panel.client.clone(),
            &json!({
                "panel_type":"xboard","api_prefix":"api/v1","api_base_list":[panel.bases[0]]
            }),
        )
        .unwrap();
        let cfg = new_account.guest_config().unwrap();
        assert_eq!((cfg.is_email_verify, cfg.is_invite_force), (0, 0));
        new_account
            .register("litchi-nocode@example.org", "QA-only-9password", None, None)
            .unwrap();
        assert_eq!(
            new_account.account().unwrap().email,
            "litchi-nocode@example.org"
        );
        assert!(
            new_account.ticket(tid).is_err(),
            "must not expose another user ticket"
        );
        // P2 actual gift / referral mutations against the disposable DB.
        let before = panel.account().unwrap();
        let preview = panel.gift_check("QA-GIFT-2026").unwrap();
        assert!(preview.can_redeem);
        assert_eq!(preview.reward_preview["balance"], 345);
        assert_eq!(preview.reward_preview["transfer_enable"], 2.5);
        assert!(panel.gift_check("NO-SUCH-GIFT").is_err());
        let receipt = panel.gift_redeem("QA-GIFT-2026").unwrap();
        assert_eq!(receipt.rewards["balance"], 345);
        assert_eq!(receipt.rewards["transfer_enable"], 2684354560i64);
        assert_eq!(
            panel.account().unwrap().balance_cents,
            before.balance_cents + 345
        );
        assert_eq!(
            panel.account().unwrap().quota_bytes,
            before.quota_bytes + 2684354560
        );
        assert!(panel.gift_redeem("QA-GIFT-2026").is_err());
        assert!(new_account.gift_redeem("QA-GIFT-2026").is_err());
        let invites = panel.invite_info().unwrap();
        assert_eq!(invites.stat[4], 2500);
        assert!(invites.codes.is_empty());
        panel.invite_create().unwrap();
        let created = panel.invite_info().unwrap();
        assert_eq!(created.codes.len(), 1);
        assert_eq!(created.codes[0].code.len(), 8);
        assert_eq!(
            panel.invite_link(&created.codes[0].code).unwrap(),
            format!(
                "https://example.com/register?code={}",
                created.codes[0].code
            )
        );
        assert!(panel.invite_link("unknown").is_err());
        assert!(panel.invite_create().is_err());
        assert_eq!(created.stat[0], 1);
        assert_eq!(created.stat[1], 1166);
        let details = panel.commission_details(1).unwrap();
        assert_eq!((details.total, details.data.len()), (11, 10));
        assert_eq!(
            (details.data[0].order_amount, details.data[0].get_amount),
            (1001, 101)
        );
        let details2 = panel.commission_details(2).unwrap();
        assert_eq!((details2.total, details2.data.len()), (11, 1));
        assert_eq!(details2.data[0].trade_no, "QA-COMMISSION-11");
        assert!(new_account.commission_details(1).unwrap().data.is_empty());
        let before = panel.account().unwrap().balance_cents;
        assert!(panel.transfer_commission(2501).is_err());
        panel.transfer_commission(500).unwrap();
        assert_eq!(panel.invite_info().unwrap().stat[4], 2000);
        assert_eq!(panel.account().unwrap().balance_cents, before + 500);
        assert!(
            panel
                .request_withdrawal("wrong method", "QA account")
                .is_err()
        );
        panel
            .request_withdrawal("QA transfer", "QA account")
            .unwrap();
        assert_eq!(panel.invite_info().unwrap().stat[4], 2000); // request ticket, not payment
        let withdrawal = panel
            .tickets()
            .unwrap()
            .into_iter()
            .find(|t| t.subject.contains("Commission Withdrawal Request"))
            .unwrap();
        assert!(
            panel.ticket(withdrawal.id).unwrap().message.unwrap()[0]
                .message
                .contains("QA account")
        );
        assert!(new_account.ticket(withdrawal.id).is_err());
        panel.close_ticket(withdrawal.id).unwrap();
        // Actual preferences, session ownership, authentication and credential rotation.
        let initial = panel.reminders().unwrap();
        panel
            .update_reminder("remind_expire", !initial.remind_expire)
            .unwrap();
        let updated = panel.reminders().unwrap();
        assert_eq!(updated.remind_expire, !initial.remind_expire);
        assert_eq!(updated.remind_traffic, initial.remind_traffic);
        panel
            .update_reminder("remind_traffic", !initial.remind_traffic)
            .unwrap();
        let updated2 = panel.reminders().unwrap();
        assert_eq!(updated2.remind_traffic, !initial.remind_traffic);
        assert_eq!(updated2.remind_expire, !initial.remind_expire);
        let history = panel.traffic_records().unwrap();
        assert_eq!(history.len(), 2);
        assert!(
            history
                .iter()
                .any(|r| (r.u, r.d, r.server_rate) == (1000, 2000, 1.25))
        );
        assert!(
            history
                .iter()
                .any(|r| (r.u, r.d, r.server_rate) == (0, 0, 0.0))
        );
        assert!(new_account.traffic_records().unwrap().is_empty());
        let other_id = new_account
            .sessions()
            .unwrap()
            .into_iter()
            .find(|s| s.is_current)
            .unwrap()
            .id;
        assert!(panel.revoke_other_session(&other_id).is_err());
        assert!(new_account.account().is_ok());
        let config =
            json!({"panel_type":"xboard","api_prefix":"api/v1","api_base_list":[panel.bases[0]]});
        let baseline = panel.sessions().unwrap();
        let mut second = Panel::from_config(panel.client.clone(), &config).unwrap();
        assert!(
            !second
                .login("litchi-qa@example.org", "QA-only-9password")
                .unwrap()
        );
        let sessions = panel.sessions().unwrap();
        // The fixture's initial registration may itself have created an
        // active session. Revoke the actual second login, not an arbitrary one.
        assert_eq!(sessions.len(), baseline.len() + 1);
        let current = sessions.iter().find(|s| s.is_current).unwrap();
        let revoke = second
            .sessions()
            .unwrap()
            .into_iter()
            .find(|s| s.is_current)
            .unwrap();
        assert!(sessions.iter().any(|s| s.id == revoke.id && !s.is_current));
        assert!(panel.revoke_other_session(&current.id).is_err());
        assert!(panel.check_session().is_ok());
        assert!(second.check_session().is_ok());
        assert!(!panel.same_session(&second));
        assert!(second.same_session(&second.clone()));
        panel.revoke_other_session(&revoke.id).unwrap();
        assert!(second.account().is_err());
        assert_eq!(classify_panel_auth_error(&second.check_session().unwrap_err()),Some(PanelAuthFailure::Expired));
        assert!(panel.check_session().is_ok());
        let remaining = panel.sessions().unwrap();
        assert_eq!(remaining.len(), baseline.len());
        assert!(
            baseline
                .iter()
                .all(|b| remaining.iter().any(|r| r.id == b.id))
        );
        let mut second = Panel::from_config(panel.client.clone(), &config).unwrap();
        assert!(
            !second
                .login("litchi-qa@example.org", "QA-only-9password")
                .unwrap()
        );
        assert!(
            panel
                .change_password("bad-password", "QA-only-revised8")
                .is_err()
        );
        assert!(second.account().is_ok());
        panel
            .change_password("QA-only-9password", "QA-only-revised8")
            .unwrap();
        assert!(panel.account().is_ok());
        assert!(second.account().is_err());
        let remaining = panel.sessions().unwrap();
        assert_eq!(remaining.len(), 1);
        assert!(remaining[0].is_current);
        let mut again = Panel::from_config(panel.client.clone(), &config).unwrap();
        assert!(
            again
                .login("litchi-qa@example.org", "QA-only-9password")
                .is_err()
        );
        assert!(
            !again
                .login("litchi-qa@example.org", "QA-only-revised8")
                .unwrap()
        );
        again.revoke_current().unwrap();
        panel
            .change_password("QA-only-revised8", "QA-only-9password")
            .unwrap();
        // Real XBoard endpoint resolves its configured bot using only the
        // local synthetic Bot API. The bind command uses the current account
        // subscription and is never serialized across renderer IPC.
        let tg = panel.telegram_status().unwrap();
        assert!(!tg.bound);
        assert_eq!(tg.bot_username.as_deref(), Some("Litchi_QA_bot"));
        assert!(tg.bot_error.is_none());
        let old: Value = panel.authenticated_get("/user/getSubscribe").unwrap();
        assert!(
            panel.telegram_bind_command().unwrap()
                == format!("/bind {}", old["subscribe_url"].as_str().unwrap())
        );
        let prior_node = panel
            .nodes()
            .unwrap()
            .into_iter()
            .find(|n| n.name.contains("Litchi QA node"))
            .unwrap();
        panel.reset_subscription().unwrap();
        let changed: Value = panel.authenticated_get("/user/getSubscribe").unwrap();
        assert_ne!(old["token"], changed["token"]);
        assert_ne!(old["uuid"], changed["uuid"]);
        assert_ne!(old["subscribe_url"], changed["subscribe_url"]);
        assert!(
            panel.telegram_bind_command().unwrap()
                == format!("/bind {}", changed["subscribe_url"].as_str().unwrap())
        );
        let old_response = panel
            .client
            .get(old["subscribe_url"].as_str().unwrap())
            .header("User-Agent", "sing-box 1.13.13")
            .send()
            .unwrap();
        assert!(!old_response.status().is_success());
        let fresh_node = panel
            .nodes()
            .unwrap()
            .into_iter()
            .find(|n| n.name.contains("Litchi QA node"))
            .unwrap();
        assert!(prior_node.outbound["password"].is_string());
        assert!(fresh_node.outbound["password"].is_string());
        assert!(
            prior_node.outbound["password"] != fresh_node.outbound["password"],
            "subscription reset must rotate actual node credentials"
        );
        new_account.revoke_current().unwrap();
        let saved = panel.saved_session().unwrap();
        let config =
            json!({"panel_type":"xboard","api_prefix":"api/v1","api_base_list":[panel.bases[0]]});
        let mut restored = Panel::from_config(panel.client.clone(), &config).unwrap();
        assert!(restored.restore_session(saved).unwrap());
        assert_eq!(restored.account().unwrap().email, "litchi-qa@example.org");
        let saved = restored.saved_session().unwrap();
        restored.revoke_current().unwrap();
        restored.logout();
        // Server-side revocation, not just clearing local state.
        assert!(!restored.restore_session(saved).unwrap());
        assert!(
            panel.account().is_err(),
            "earlier bearer must be invalidated"
        );
        panel.logout();
        assert!(panel.account().is_err());
        assert!(panel.catalog().is_err());
        assert!(panel.nodes().is_err());
    }

    #[test]
    #[ignore = "requires disposable pinned Rust-Xboard seeded bound status, and local Bot API"]
    fn real_telegram_bound_fixture() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let base = std::env::var("LITCHI_XB_TEST_BASE").unwrap();
        assert_eq!(https(&base).unwrap().host_str(), Some("localhost"));
        let ca = std::fs::read(std::env::var("LITCHI_XB_TEST_CA").unwrap()).unwrap();
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .add_root_certificate(reqwest::Certificate::from_pem(&ca).unwrap())
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        let mut panel = Panel::from_config(
            client,
            &json!({"panel_type":"xboard","api_prefix":"api/v1","api_base_list":[base]}),
        )
        .unwrap();
        assert!(
            !panel
                .login("litchi-qa@example.org", "QA-only-9password")
                .unwrap()
        );
        let tg = panel.telegram_status().unwrap();
        assert!(tg.bound);
        assert_eq!(tg.bot_username.as_deref(), Some("Litchi_QA_bot"));
        assert!(tg.bot_error.is_none());
        assert!(panel.telegram_bind_command().is_err());
        panel.revoke_current().unwrap();
    }

    #[test]
    #[ignore = "requires disposable pinned Rust-Xboard + real local SMTP sink"]
    fn real_guest_auth_mail_flows() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let base = std::env::var("LITCHI_XB_TEST_BASE").unwrap();
        assert_eq!(https(&base).unwrap().host_str(), Some("localhost"));
        let ca = std::fs::read(std::env::var("LITCHI_XB_TEST_CA").unwrap()).unwrap();
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .add_root_certificate(reqwest::Certificate::from_pem(&ca).unwrap())
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        let config = json!({"panel_type":"xboard","api_prefix":"api/v1","api_base_list":[base]});
        let mut signup = Panel::from_config(client.clone(), &config).unwrap();
        let cfg = signup.guest_config().unwrap();
        assert_eq!(
            (cfg.is_email_verify, cfg.is_invite_force, cfg.is_captcha),
            (1, 1, 0)
        );
        let maildir = std::path::PathBuf::from(std::env::var("LITCHI_XB_QA_MAIL_DIR").unwrap());
        let verify =
            |email: &str| std::fs::read_to_string(maildir.join(format!("{email}.code"))).unwrap();
        let incorrect = |correct: &str| {
            if correct == "000000" {
                "111111"
            } else {
                "000000"
            }
        };
        let email = "litchi-register@example.org";
        signup.send_email_code(email).unwrap();
        assert!(
            signup.send_email_code(email).is_err(),
            "actual SMTP cooldown"
        );
        let code = verify(email);
        assert!(valid_email_code(&code));
        assert!(
            signup
                .register(email, "QA-only-9password", Some(&code), None)
                .is_err()
        );
        assert!(
            signup
                .register(
                    email,
                    "QA-only-9password",
                    Some(incorrect(&code)),
                    Some("QA-INVITE")
                )
                .is_err()
        );
        signup
            .register(email, "QA-only-9password", Some(&code), Some("QA-INVITE"))
            .unwrap();
        assert_eq!(signup.account().unwrap().email, email);
        assert!(signup.account().unwrap().plan_name.is_none());
        assert!(signup.popup_notice().unwrap().is_none());
        assert!(!signup.ticket_image_enabled().unwrap());
        signup.revoke_current().unwrap();
        signup.logout();
        // New email recipient avoids manipulating the actual 60-second cooldown.
        let original = "litchi-qa@example.org";
        let mut logged = Panel::from_config(client.clone(), &config).unwrap();
        assert!(!logged.login(original, "QA-only-9password").unwrap());
        let old = logged.saved_session().unwrap();
        let mut reset = Panel::from_config(client, &config).unwrap();
        reset.guest_config().unwrap();
        reset.send_email_code(original).unwrap();
        let code = verify(original);
        assert!(
            reset
                .reset_password(original, "QA-only-new-9password", incorrect(&code))
                .is_err()
        );
        reset
            .reset_password(original, "QA-only-new-9password", &code)
            .unwrap();
        assert!(
            !logged.restore_session(old).unwrap(),
            "password reset must revoke earlier bearer"
        );
        assert!(reset.login(original, "QA-only-9password").is_err());
        assert!(!reset.login(original, "QA-only-new-9password").unwrap());
        assert_eq!(reset.account().unwrap().email, original);
        assert!(
            reset
                .reset_password(original, "QA-other-9password", &code)
                .is_err(),
            "code must be single use"
        );
        reset.revoke_current().unwrap();
    }
    #[test]
    #[ignore = "requires disposable pinned backend with CAPTCHA intentionally enabled"]
    fn real_captcha_enabled_fails_closed() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        let base = std::env::var("LITCHI_XB_TEST_BASE").unwrap();
        assert_eq!(https(&base).unwrap().host_str(), Some("localhost"));
        let ca = std::fs::read(std::env::var("LITCHI_XB_TEST_CA").unwrap()).unwrap();
        let client = Client::builder()
            .add_root_certificate(reqwest::Certificate::from_pem(&ca).unwrap())
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        let mut panel = Panel::from_config(
            client,
            &json!({"panel_type":"xboard","api_prefix":"api/v1","api_base_list":[base]}),
        )
        .unwrap();
        assert_eq!(panel.guest_config().unwrap().is_captcha, 1);
        assert!(
            panel
                .login("litchi-qa@example.org", "QA-only-new-9password")
                .is_err()
        );
        assert!(panel.send_email_code("litchi-qa@example.org").is_err());
        // Verify the actual backend itself rejects missing challenge, not just the client's guard.
        let actual: Result<AuthData, String> = panel.guest_post(
            "/passport/auth/login",
            json!({"email":"litchi-qa@example.org","password":"QA-only-new-9password"}),
        );
        assert!(
            actual
                .err()
                .is_some_and(|message| message.contains("Invalid code is incorrect")
                    && message.contains("HTTP 400"))
        );
        assert!(panel.auth.is_none());
    }

    #[test]
    fn guest_config_keeps_required_fields_and_official_links() {
        let cfg:GuestConfig=serde_json::from_value(json!({
            "is_captcha":1,"is_email_verify":1,"is_invite_force":1,"email_whitelist_suffix":["example.org"],
            "captcha_type":"turnstile","app_url":"https://example.org/entry","tos_url":"https://example.org/terms"
        })).unwrap();
        cfg.validate().unwrap();
        assert!(cfg.require_no_captcha().is_err());
        assert_eq!(
            cfg.official_page("register").unwrap(),
            "https://example.org/entry/#/register"
        );
        assert_eq!(
            cfg.official_page("terms").unwrap(),
            "https://example.org/terms"
        );
        assert!(cfg.official_page("https://elsewhere.org").is_err());
        assert!(serde_json::from_value::<GuestConfig>(json!({"is_captcha":0})).is_err());
        assert!(validate_new_password("short").is_err());
        assert!(valid_email_code("123456"));
        assert!(!valid_email_code("１２３４５６"));
    }
    #[test]
    fn removed_signed_endpoint_never_receives_saved_bearer() {
        let mut panel=Panel::from_config(client().unwrap(), &json!({
            "panel_type":"xboard","api_prefix":"api/v1","api_base_list":["https://current.example.org"]
        })).unwrap();
        let old = SavedSession {
            base: "https://removed.example.org".into(),
            authorization: "Bearer synthetic".into(),
        };
        assert!(!panel.restore_session(old).unwrap());
        assert!(panel.auth.is_none());
    }

    #[test]
    fn valid_signature_and_rotation_tamper_rejection() {
        let key = SigningKey::from_bytes(&[41; 32]);
        let trusted = URL_SAFE_NO_PAD.encode(key.verifying_key().as_bytes());
        let payload = br#"{"api_base_list":["https://example.org"],"panel_type":"xboard"}"#;
        let envelope = json!({"payload_b64":URL_SAFE_NO_PAD.encode(payload),"signature":URL_SAFE_NO_PAD.encode(key.sign(payload).to_bytes())});
        let data = verify_config(
            &serde_json::to_vec(&envelope).unwrap(),
            &["invalid", &trusted],
        )
        .unwrap();
        assert_eq!(data["api_base_list"][0], "https://example.org");
        assert!(verify_config(&serde_json::to_vec(&envelope).unwrap(), &["invalid"]).is_err());
        let mut bad = envelope;
        bad["payload_b64"] = json!(URL_SAFE_NO_PAD.encode(b"{}"));
        assert!(verify_config(&serde_json::to_vec(&bad).unwrap(), &[&trusted]).is_err());
        assert!(https("http://example.org").is_err());
        assert!(https("https://name:password@example.org").is_err());
    }
}
