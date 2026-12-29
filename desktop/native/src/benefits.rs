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
            return Err(format!(
                "返佣明细请求失败（HTTP {}）",
                response.status().as_u16()
            ));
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
