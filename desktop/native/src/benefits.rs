//! Real Rust-Xboard gift and referral contracts. All mutations are explicit.
use crate::panel::{Panel, limited_body, panel_response};
use reqwest::Method;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

#[derive(Debug, Serialize, Deserialize)]
pub struct GiftTemplate {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub card_type: i16,
    pub type_name: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GiftCode {
    pub template: GiftTemplate,
    pub expires_at: Option<i64>,
    pub plan_info: Option<GiftPlan>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GiftPlan {
    pub id: i64,
    pub name: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GiftPreview {
    pub code_info: GiftCode,
    pub reward_preview: Value,
    pub can_redeem: bool,
    pub reason: Option<String>,
    pub conditions: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GiftReceipt {
    pub message: String,
    pub rewards: Value,
    pub invite_rewards: Option<Value>,
    pub template_name: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct InviteCode {
    pub code: String,
    pub pv: i32,
    pub created_at: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct InviteInfo {
    pub codes: Vec<InviteCode>,
    pub stat: [i64; 5],
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CommissionLog {
    pub id: i64,
    pub order_amount: i64,
    pub trade_no: String,
    pub get_amount: i64,
    pub created_at: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CommissionPage {
    pub data: Vec<CommissionLog>,
    pub total: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct InviteConfig {
    pub withdraw_methods: Vec<String>,
    pub withdraw_close: u8,
    pub currency: String,
    pub currency_symbol: String,
    pub invite_url_base: Option<String>,
}
fn configured_invite_link(base: &str, code: &str) -> Result<String, String> {
    let encoded: String = code.bytes().map(|byte| {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            char::from(byte).to_string()
        } else {
            format!("%{byte:02X}")
        }
    }).collect();
    let base = base.trim_end_matches('/');
    let value = if base.contains("{code}") || base.contains("%7Bcode%7D") {
        base.replace("{code}", &encoded).replace("%7Bcode%7D", &encoded)
    } else if base.ends_with("/register") || base.ends_with("/#/register") {
        format!("{base}?code={encoded}")
    } else {
        format!("{base}/#/register?code={encoded}")
    };
    Ok(crate::panel::https(&value)?.to_string())
}
fn code(raw: &str) -> Result<&str, String> {
    let trimmed = raw.trim();
    if !(8..=32).contains(&trimmed.chars().count()) {
        return Err("请输入8至32位兑换码".into());
    }
    Ok(trimmed)
}
impl Panel {
    fn benefits_post<T: DeserializeOwned>(&self, path: &str, body: Value) -> Result<T, String> {
        let response = self
            .authenticated_request(Method::POST, path)?
            .json(&body)
            .send()
            .map_err(|_| "操作结果未确认，请先核对账户状态")?;
        let status = response.status();
        if status.is_server_error() {
            return Err("操作结果未确认，请先核对账户状态".into());
        }
        if status.is_success() {
            // A committed mutation may still lose its response body. Do not
            // label that as a definitive rejection that encourages retries.
            return panel_response(response)
                .map_err(|_| "操作结果未确认，请先核对账户状态".into());
        }
        panel_response(response)
    }
    pub fn gift_check(&self, raw: &str) -> Result<GiftPreview, String> {
        self.benefits_post("/user/gift-card/check", json!({"code":code(raw)?}))
    }
    pub fn gift_redeem(&self, raw: &str) -> Result<GiftReceipt, String> {
        self.benefits_post("/user/gift-card/redeem", json!({"code":code(raw)?}))
    }
    pub fn invite_info(&self) -> Result<InviteInfo, String> {
        self.authenticated_get("/user/invite/fetch")
    }
    pub fn invite_config(&self) -> Result<InviteConfig, String> {
        self.authenticated_get("/user/comm/config")
    }
    pub fn invite_link(&self, code: &str) -> Result<String, String> {
        if !self.invite_info()?.codes.iter().any(|c| c.code == code) {
            return Err("邀请码不存在或已失效".into());
        }
        let config = self.invite_config()?;
        if let Some(base) = config.invite_url_base.as_deref().filter(|v| !v.trim().is_empty())
            .or(self.invite_url_base.as_deref())
        {
            return configured_invite_link(base, code);
        }
        let config = self.current_guest_config()?;
        let mut url = crate::panel::https(config.app_url.as_deref().ok_or("后台未配置官网")?)?;
        // Current Rust-Xboard user app uses its origin plus /register?code=.
        url.set_path("/register");
        url.set_query(None);
        url.set_fragment(None);
        url.query_pairs_mut().append_pair("code", code);
        Ok(url.to_string())
    }
    pub fn invite_create(&self) -> Result<(), String> {
        let response = self
            .authenticated_request(Method::GET, "/user/invite/save")?
            .send()
            .map_err(|_| "生成结果未确认，请先刷新邀请码")?;
        if !panel_response::<bool>(response)? {
            return Err("后端未确认生成邀请码".into());
        }
        Ok(())
    }
    pub fn commission_details(&self, page: i64) -> Result<CommissionPage, String> {
        if page < 1 {
            return Err("页码无效".into());
        }
        let response = self
            .authenticated_request(Method::GET, "/user/invite/details")?
            .query(&[("current", page), ("page_size", 10)])
            .send()
            .map_err(|_| "返佣明细读取失败")?;
        if !response.status().is_success() {
            return panel_response::<Value>(response).and_then(|_| Err("返佣明细响应异常".into()));
        }
        serde_json::from_slice(&limited_body(response)?).map_err(|_| "返佣明细响应异常".into())
    }
    pub fn transfer_commission(&self, amount: i64) -> Result<(), String> {
        if amount <= 0 {
            return Err("划转金额必须大于0".into());
        }
        if !self.benefits_post::<bool>("/user/transfer", json!({"transfer_amount":amount}))? {
            return Err("后端未确认划转".into());
        }
        Ok(())
    }
    pub fn request_withdrawal(&self, method: &str, account: &str) -> Result<(), String> {
        let config = self.invite_config()?;
        if config.withdraw_close != 0 || !config.withdraw_methods.iter().any(|m| m == method) {
            return Err("该提现方式不可用".into());
        }
        if account.trim().is_empty() {
            return Err("请输入提现账户".into());
        }
        if !self.benefits_post::<bool>(
            "/user/ticket/withdraw",
            json!({"withdraw_method":method,"withdraw_account":account.trim()}),
        )? {
            return Err("后端未确认提现申请".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_invite_base_preserves_configured_route_and_encodes_code() {
        assert_eq!(configured_invite_link("https://invite.example/", "Ab12").unwrap(),
            "https://invite.example/#/register?code=Ab12");
        assert_eq!(configured_invite_link("https://invite.example/register", "A&B").unwrap(),
            "https://invite.example/register?code=A%26B");
        assert_eq!(configured_invite_link("https://invite.example/join/{code}", "A/B").unwrap(),
            "https://invite.example/join/A%2FB");
        assert!(configured_invite_link("http://invite.example/", "Ab12").is_err());
        assert!(configured_invite_link("https://a:b@invite.example/", "Ab12").is_err());
    }
    #[test]
    fn gift_contract_retains_plan_and_inviter_rewards() {
        let preview: GiftPreview = serde_json::from_value(json!({
            "code_info": {"template": {"name":"fixture","description":null,"type":1,
                "type_name":"fixture"}, "expires_at":null,"plan_info":{"id":5,"name":"Plan"}},
            "reward_preview":{"plan_id":5,"reset_package":true}, "can_redeem":true,
            "reason":null,"conditions":[]
        })).unwrap();
        assert_eq!(preview.code_info.plan_info.unwrap().name, "Plan");
        assert_eq!(preview.reward_preview["reset_package"], true);
        let receipt: GiftReceipt = serde_json::from_value(json!({
            "message":"ok","template_name":"fixture","rewards":{"reset_package":true},
            "invite_rewards":{"balance":125}
        })).unwrap();
        assert_eq!(receipt.invite_rewards.unwrap()["balance"], 125);
    }
}
