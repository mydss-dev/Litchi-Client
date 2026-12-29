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
use serde::Deserialize;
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
fn https(raw: &str) -> Result<Url, String> {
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
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "网络客户端初始化失败".into())
}
fn read_body(r: Response) -> Result<Vec<u8>, String> {
    if !r.status().is_success() {
        return Err(format!("请求失败（HTTP {}）", r.status().as_u16()));
    }
    let mut bytes = Vec::new();
    r.take(MAX_BODY + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "读取响应失败")?;
    if bytes.len() as u64 > MAX_BODY {
        return Err("响应数据过大".into());
    }
    Ok(bytes)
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
#[derive(Deserialize)]
struct GuestConfig {
    is_captcha: u8,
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
pub struct Panel {
    client: Client,
    bases: Vec<String>,
    active: usize,
    auth: Option<String>,
    challenge: Option<String>,
}
impl Panel {
    pub fn fetch_signed(config_url: &str, trusted_keys: &[&str]) -> Result<Self, String> {
        let client = client()?;
        let response = client
            .get(https(config_url)?)
            .send()
            .map_err(|_| "远程配置请求失败")?;
        let config = verify_config(&read_body(response)?, trusted_keys)?;
        Self::from_config(client, &config)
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
        })
    }
    fn url(&self, path: &str) -> String {
        format!("{}/api/v1{path}", self.bases[self.active])
    }
    pub fn login(&mut self, email: &str, password: &str) -> Result<bool, String> {
        self.auth = None;
        self.challenge = None;
        // Select a reachable signed API endpoint via read-only guest config.
        // Once credential submission starts, never replay it on timeout.
        let mut guest = None;
        for i in 0..self.bases.len() {
            self.active = i;
            if let Ok(response) = self.client.get(self.url("/guest/comm/config")).send() {
                guest = Some(data::<GuestConfig>(&read_body(response)?)?);
                break;
            }
        }
        let guest = guest.ok_or("所有已签名的 API 地址均无法连接")?;
        if guest.is_captcha != 0 {
            return Err("后端已启用人机验证，当前预览尚未实现验证组件".into());
        }
        let res = self
            .client
            .post(self.url("/passport/auth/login"))
            .json(&json!({"email":email,"password":password}))
            .send()
            .map_err(|_| "登录请求失败")?;
        let response: LoginResponse = data(&read_body(res)?)?;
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
        let result: AuthData = data(&read_body(res)?)?;
        self.auth = Some(bearer(result.auth_data)?);
        self.challenge = None;
        Ok(())
    }
    pub fn logout(&mut self) {
        self.auth = None;
        self.challenge = None;
    }
    pub fn nodes(&self) -> Result<Vec<Node>, String> {
        let auth = self.auth.as_ref().ok_or("请先登录")?;
        let res = self
            .client
            .get(self.url("/user/getSubscribe"))
            .header("Authorization", auth)
            .send()
            .map_err(|_| "订阅信息请求失败")?;
        let response: SubscribeResponse = data(&read_body(res)?)?;
        let url = https(&response.subscribe_url)?;
        // No panel Authorization header and no redirects on subscription requests.
        let profile = self
            .client
            .get(url)
            .header("User-Agent", "sing-box 1.13.13")
            .header("Accept", "application/json, text/plain;q=0.9, */*;q=0.8")
            .send()
            .map_err(|_| "订阅下载失败")?;
        profile::parse(&read_body(profile)?)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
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
        let guest: GuestConfig = data(br#"{"status":"success","data":{"is_captcha":1}}"#).unwrap();
        assert_eq!(guest.is_captcha, 1);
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
