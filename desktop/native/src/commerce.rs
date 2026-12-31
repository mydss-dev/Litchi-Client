//! Actual Rust-Xboard commerce contract. All amounts are integer minor units.
use crate::panel::{Panel, classify_panel_auth_error, https, limited_body, panel_response};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderPlan {
    pub name: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Order {
    pub trade_no: String,
    pub plan_id: i64,
    pub plan: Option<OrderPlan>,
    pub period: String,
    pub status: i16,
    pub total_amount: i64,
    pub handling_amount: Option<i64>,
    pub balance_amount: Option<i64>,
    pub discount_amount: Option<i64>,
    pub surplus_amount: Option<i64>,
    pub surplus_credit: Option<i64>,
    pub created_at: i64,
    pub paid_at: Option<i64>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PaymentMethod {
    pub id: i64,
    pub name: String,
    pub handling_fee_fixed: Option<i64>,
    pub handling_fee_percent: Option<f64>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Coupon {
    pub name: String,
    #[serde(rename = "type")]
    pub coupon_type: i16,
    pub value: i64,
}
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Checkout {
    Paid,
    Qr { value: String },
    Redirect { url: String },
}
fn trade(value: String) -> Result<String, String> {
    if value.trim().is_empty() {
        Err("请求结果未确认，请先核对订单后再操作".into())
    } else {
        Ok(value)
    }
}
fn period_allowed(period: &str) -> bool {
    matches!(
        period,
        "month_price"
            | "quarter_price"
            | "half_year_price"
            | "year_price"
            | "two_year_price"
            | "three_year_price"
            | "onetime_price"
            | "reset_price"
    )
}
pub fn quote(total: i64, method: Option<&PaymentMethod>) -> Result<i64, String> {
    if total < 0 {
        return Err("订单金额无效".into());
    }
    if total == 0 {
        return Ok(0);
    }
    let method = method.ok_or("请选择支付方式")?;
    let fixed = method.handling_fee_fixed.unwrap_or(0);
    let percent = method.handling_fee_percent.unwrap_or(0.0);
    let bps = (percent * 100.0).round();
    if fixed < 0
        || !percent.is_finite()
        || !(0.0..=100.0).contains(&percent)
        || (percent * 100.0 - bps).abs() > 1e-8
    {
        return Err("支付手续费配置无效".into());
    }
    let result =
        i128::from(total) + i128::from(fixed) + (i128::from(total) * (bps as i128) + 5000) / 10000;
    i64::try_from(result).map_err(|_| "支付金额超出范围".into())
}
fn parse_checkout(value: Value) -> Result<Checkout, String> {
    match (value["type"].as_i64(), &value["data"]) {
        (Some(-1), Value::Bool(true)) => Ok(Checkout::Paid),
        (Some(0), Value::String(value)) if !value.trim().is_empty() && value.len() <= 4096 => {
            Ok(Checkout::Qr {
                value: value.clone(),
            })
        }
        (Some(1), Value::String(value)) => Ok(Checkout::Redirect {
            url: https(value)?.to_string(),
        }),
        _ => Err("支付结果异常，请先刷新订单核对状态".into()),
    }
}
impl Panel {
    pub fn orders(&self) -> Result<Vec<Order>, String> {
        self.authenticated_get("/user/order/fetch")
    }
    pub fn order_detail(&self, trade_no: &str) -> Result<Order, String> {
        let res = self
            .authenticated_request(Method::GET, "/user/order/detail")?
            .query(&[("trade_no", trade_no)])
            .send()
            .map_err(|_| "读取订单详情失败")?;
        panel_response(res)
    }
    pub fn order_status(&self, trade_no: &str) -> Result<i16, String> {
        let res = self
            .authenticated_request(Method::GET, "/user/order/check")?
            .query(&[("trade_no", trade_no)])
            .send()
            .map_err(|_| "读取订单状态失败")?;
        panel_response(res)
    }
    pub fn payment_methods(&self) -> Result<Vec<PaymentMethod>, String> {
        self.authenticated_get("/user/order/getPaymentMethod")
    }
    fn commerce_post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        body: Value,
    ) -> Result<T, String> {
        let response = self
            .authenticated_request(Method::POST, path)?
            .json(&body)
            .send()
            .map_err(|_| "请求结果未确认，请先核对订单后再操作")?;
        let status = response.status();
        // A timeout, server error or unreadable/malformed successful response
        // cannot establish that a mutating request did not commit.
        panel_response(response).map_err(|error| {
            if matches!(path, "/user/order/save" | "/user/order/topup")
                && classify_panel_auth_error(&error).is_none()
                && (!status.is_client_error() || status.as_u16() == 408 || status.as_u16() == 429
                    || matches!(error.as_str(), "读取响应失败" | "响应数据过大"))
            {
                "请求结果未确认，请先核对订单后再操作".into()
            } else { error }
        })
    }
    pub fn coupon(&self, code: &str, plan_id: i64, period: &str) -> Result<Coupon, String> {
        if code.trim().is_empty() || !period_allowed(period) {
            return Err("优惠券或购买周期无效".into());
        }
        let coupon: Coupon = self.commerce_post(
            "/user/coupon/check",
            json!({"code":code.trim(),"plan_id":plan_id,"period":period}),
        )?;
        if !matches!(coupon.coupon_type, 1 | 2)
            || coupon.value < 0
            || coupon.value > 9_007_199_254_740_991
        {
            return Err("优惠券金额无效".into());
        }
        Ok(coupon)
    }
    pub fn create_order(
        &self,
        plan_id: i64,
        period: &str,
        coupon_code: Option<&str>,
        expected_price: i64,
    ) -> Result<String, String> {
        let catalog = self.catalog()?;
        let plan = catalog
            .plans
            .iter()
            .find(|p| p.id == plan_id)
            .ok_or("套餐已不可购买，请刷新")?;
        let price = match period {
            "month_price" => plan.month_price,
            "quarter_price" => plan.quarter_price,
            "half_year_price" => plan.half_year_price,
            "year_price" => plan.year_price,
            "two_year_price" => plan.two_year_price,
            "three_year_price" => plan.three_year_price,
            "onetime_price" => plan.onetime_price,
            "reset_price" => plan.reset_price,
            _ => None,
        };
        if price != Some(expected_price) || expected_price < 0 {
            return Err("套餐价格或周期已变更，请刷新核对".into());
        }
        trade(self.commerce_post(
            "/user/order/save",
            json!({"plan_id":plan_id,"period":period,"coupon_code":coupon_code}),
        )?)
    }
    pub fn topup(&self, amount_cents: i64) -> Result<String, String> {
        if !(100..=1_000_000).contains(&amount_cents) {
            return Err("单次充值金额为 1 至 10,000".into());
        }
        trade(self.commerce_post("/user/order/topup", json!({"amount_cents":amount_cents}))?)
    }
    pub fn cancel_order(&self, trade_no: &str) -> Result<(), String> {
        let done: bool = self.commerce_post("/user/order/cancel", json!({"trade_no":trade_no}))?;
        if !done {
            return Err("后端未确认取消订单，请刷新".into());
        }
        Ok(())
    }
    pub fn checkout(
        &self,
        trade_no: &str,
        method: Option<i64>,
        expected_payable: i64,
    ) -> Result<Checkout, String> {
        let detail = self.order_detail(trade_no)?;
        if detail.status != 0 {
            return Err("订单状态已变更，请刷新".into());
        }
        let methods = if detail.total_amount > 0 {
            self.payment_methods()?
        } else {
            vec![]
        };
        let selected = method.and_then(|id| methods.iter().find(|m| m.id == id));
        if detail.total_amount == 0 && method.is_some() {
            return Err("余额结算不需要支付渠道".into());
        }
        if quote(detail.total_amount, selected)? != expected_payable {
            return Err("支付金额已变更，请重新核对".into());
        }
        let res = self
            .authenticated_request(Method::POST, "/user/order/checkout")?
            .json(&json!({"trade_no":trade_no,"method":method}))
            .send()
            .map_err(|_| "支付请求结果未确认，请先刷新订单")?;
        if !res.status().is_success() {
            return panel_response::<Value>(res).and_then(|_| Err("未确认支付结果".into()));
        }
        let body = limited_body(res)?;
        let result = serde_json::from_slice(&body).map_err(|_| "支付结果格式错误，请先刷新订单")?;
        parse_checkout(result)
    }
}
#[cfg(windows)]
pub fn open_https_url(url: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::{SHELLEXECUTEINFOW, ShellExecuteExW};
    let url = https(url)?.to_string();
    let verb: Vec<u16> = "open".encode_utf16().chain([0]).collect();
    let address: Vec<u16> = url.encode_utf16().chain([0]).collect();
    let mut exec = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        lpVerb: verb.as_ptr(),
        lpFile: address.as_ptr(),
        nShow: 1,
        ..Default::default()
    };
    if unsafe { ShellExecuteExW(&mut exec) } == 0 {
        return Err("无法打开系统浏览器".into());
    }
    Ok(())
}
#[cfg(target_os = "macos")]
pub fn open_https_url(url: &str) -> Result<(), String> {
    let address = https(url)?.to_string();
    let status = std::process::Command::new("/usr/bin/open").arg(address).status()
        .map_err(|_| "无法打开系统浏览器")?;
    if !status.success() { return Err("无法打开系统浏览器".into()); }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn payment_result_and_exact_fee_are_fail_closed() {
        let method = PaymentMethod {
            id: 1,
            name: "fixture".into(),
            handling_fee_fixed: Some(15),
            handling_fee_percent: Some(2.5),
        };
        assert_eq!(quote(888, Some(&method)).unwrap(), 925);
        assert_eq!(quote(0, Some(&method)).unwrap(), 0);
        assert!(quote(100, None).is_err());
        assert_eq!(
            parse_checkout(json!({"type":-1,"data":true})).unwrap(),
            Checkout::Paid
        );
        assert!(parse_checkout(json!({"type":-1,"data":false})).is_err());
        assert!(parse_checkout(json!({"type":1,"data":"http://example.com"})).is_err());
        assert!(parse_checkout(json!({"type":1,"data":"https://name:pass@example.com"})).is_err());
        assert_eq!(
            parse_checkout(json!({"type":0,"data":"fixture-qr"})).unwrap(),
            Checkout::Qr {
                value: "fixture-qr".into()
            }
        );
        assert!(parse_checkout(json!({"status":"success","data":true})).is_err());
    }
}
