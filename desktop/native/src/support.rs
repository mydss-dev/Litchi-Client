//! Actual Rust-Xboard support and content APIs. Keep server HTML inert in the renderer.
use crate::panel::{Panel, limited_body, panel_response};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{Method, blocking::multipart};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, io::Read};

const MAX_IMAGE: usize = 5 * 1024 * 1024;
// Re-encoded 1600×1600 RGBA16 PNG can be larger than the 5 MiB input.
const MAX_STORED_IMAGE: usize = 24 * 1024 * 1024;
#[derive(Debug, Serialize, Deserialize)]
pub struct TicketMessage {
    pub id: i64,
    pub is_me: bool,
    pub message: String,
    pub images: Vec<String>,
    pub linked_images: Vec<String>,
    pub created_at: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Ticket {
    pub id: i64,
    pub subject: String,
    pub level: i16,
    pub status: i16,
    pub reply_status: i16,
    pub message: Option<Vec<TicketMessage>>,
    pub updated_at: i64,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct TicketUpload {
    pub url: String,
    pub size: usize,
}
#[derive(Deserialize)]
struct SupportConfig {
    ticket_image_upload_enable: bool,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Notice {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub img_url: Option<String>,
    pub created_at: i64,
    pub tags: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct NoticePage {
    pub data: Vec<Notice>,
    pub total: i64,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Knowledge {
    pub id: i64,
    pub category: String,
    pub title: String,
    pub body: Option<String>,
    pub updated_at: i64,
}
fn image_type(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("png", "image/png"))
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some(("jpg", "image/jpeg"))
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(("gif", "image/gif"))
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(("webp", "image/webp"))
    } else {
        None
    }
}
pub fn ticket_path(path: &str) -> bool {
    let Some(name) = path.strip_prefix("/uploads/ticket/") else {
        return false;
    };
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    stem.len() == 32
        && stem.bytes().all(|b| b.is_ascii_hexdigit())
        && matches!(
            ext.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp"
        )
}
fn parse_popup(value: Value) -> Result<Option<Notice>, String> {
    if value["status"] != "success" {
        return Err("登录公告请求失败".into());
    }
    let data = value.get("data").ok_or("登录公告响应缺少数据")?;
    if data.is_null() {
        return Ok(None);
    }
    serde_json::from_value(data.clone())
        .map(Some)
        .map_err(|_| "登录公告响应格式错误".into())
}
impl Panel {
    pub fn tickets(&self) -> Result<Vec<Ticket>, String> {
        self.authenticated_get("/user/ticket/fetch")
    }
    pub fn ticket(&self, id: i64) -> Result<Ticket, String> {
        let res = self
            .authenticated_request(Method::GET, "/user/ticket/fetch")?
            .query(&[("id", id)])
            .send()
            .map_err(|_| "工单详情请求失败")?;
        let ticket: Ticket = panel_response(res)?;
        if ticket.id != id || ticket.message.is_none() {
            return Err("工单详情不完整".into());
        }
        Ok(ticket)
    }
    pub fn ticket_image_enabled(&self) -> Result<bool, String> {
        let config: SupportConfig = self.authenticated_get("/user/comm/config")?;
        Ok(config.ticket_image_upload_enable)
    }
    pub fn upload_ticket_image_encoded(&self, encoded: &str) -> Result<TicketUpload, String> {
        if encoded.len() > MAX_IMAGE.div_ceil(3) * 4 {
            return Err("图片大小不能超过5 MB".into());
        }
        let bytes = STANDARD.decode(encoded).map_err(|_| "图片编码无效")?;
        self.upload_ticket_image(bytes)
    }
    pub fn upload_ticket_image(&self, bytes: Vec<u8>) -> Result<TicketUpload, String> {
        if bytes.is_empty() || bytes.len() > MAX_IMAGE {
            return Err("图片大小不能超过5 MB且不能为空".into());
        }
        let (ext, mime) = image_type(&bytes).ok_or("仅支持 PNG、JPEG、GIF、WebP")?;
        if !self.ticket_image_enabled()? {
            return Err("后台已关闭工单图片上传".into());
        }
        let part = multipart::Part::bytes(bytes)
            .file_name(format!("image.{ext}"))
            .mime_str(mime)
            .map_err(|_| "图片格式无效")?;
        let response = self
            .authenticated_request(Method::POST, "/user/ticket/upload")?
            .multipart(multipart::Form::new().part("file", part))
            .send()
            .map_err(|_| "图片上传结果未确认，请核对后重试")?;
        let result: TicketUpload = panel_response(response)?;
        if !ticket_path(&result.url) || result.size == 0 || result.size > MAX_STORED_IMAGE {
            return Err("图片上传响应异常".into());
        }
        Ok(result)
    }
    pub fn ticket_image(&self, path: &str) -> Result<String, String> {
        if !ticket_path(path) {
            return Err("工单图片地址无效".into());
        }
        let response = self.public_at_api_origin(path)?;
        if !response.status().is_success() {
            return Err(format!(
                "图片读取失败（HTTP {}）",
                response.status().as_u16()
            ));
        }
        let mut bytes = vec![];
        response
            .take((MAX_STORED_IMAGE + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| "图片读取失败")?;
        if bytes.len() > MAX_STORED_IMAGE {
            return Err("图片尺寸超出限制".into());
        }
        let (_, mime) = image_type(&bytes).ok_or("图片响应内容格式无效")?;
        Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
    }
    fn check_images(&self, images: &[String]) -> Result<(), String> {
        if images.len() > 5 || !images.iter().all(|i| ticket_path(i)) {
            return Err("工单图片无效，最多5张".into());
        }
        if !images.is_empty() && !self.ticket_image_enabled()? {
            return Err("后台已关闭工单图片上传".into());
        }
        Ok(())
    }
    fn support_post(&self, path: &str, body: Value) -> Result<(), String> {
        let response = self
            .authenticated_request(Method::POST, path)?
            .json(&body)
            .send()
            .map_err(|_| "工单操作结果未确认，请先刷新核对")?;
        if !panel_response::<bool>(response)? {
            return Err("后端未确认工单操作".into());
        }
        Ok(())
    }
    pub fn create_ticket(
        &self,
        subject: &str,
        level: i16,
        message: &str,
        images: &[String],
    ) -> Result<(), String> {
        if subject.trim().is_empty()
            || subject.chars().count() > 255
            || message.trim().is_empty()
            || !(0..=2).contains(&level)
        {
            return Err("请填写有效标题、优先级和内容".into());
        }
        self.check_images(images)?;
        self.support_post("/user/ticket/save",json!({"subject":subject.trim(),"level":level,"message":message.trim(),"images":images}))
    }
    pub fn reply_ticket(&self, id: i64, message: &str, images: &[String]) -> Result<(), String> {
        if id <= 0 || message.trim().is_empty() {
            return Err("请输入回复内容".into());
        }
        self.check_images(images)?;
        self.support_post(
            "/user/ticket/reply",
            json!({"id":id,"message":message.trim(),"images":images}),
        )
    }
    pub fn close_ticket(&self, id: i64) -> Result<(), String> {
        self.support_post("/user/ticket/close", json!({"id":id}))
    }
    pub fn notices(&self, page: i64) -> Result<NoticePage, String> {
        if page < 1 {
            return Err("公告页码无效".into());
        }
        let res = self
            .authenticated_request(Method::GET, "/user/notice/fetch")?
            .query(&[("current", page)])
            .send()
            .map_err(|_| "公告请求失败")?;
        if !res.status().is_success() {
            return panel_response::<Value>(res).and_then(|_| Err("公告请求失败".into()));
        }
        let result: NoticePage =
            serde_json::from_slice(&limited_body(res)?).map_err(|_| "公告分页响应格式错误")?;
        if result.total < 0 || result.data.len() > 5 || result.data.iter().any(|n| n.id <= 0) {
            return Err("公告分页响应异常".into());
        }
        Ok(result)
    }
    pub fn popup_notice(&self) -> Result<Option<Notice>, String> {
        let res = self
            .authenticated_request(Method::GET, "/user/notice/popup")?
            .send()
            .map_err(|_| "登录公告请求失败")?;
        if !res.status().is_success() {
            return panel_response::<Value>(res).and_then(|_| Err("登录公告请求失败".into()));
        }
        parse_popup(
            serde_json::from_slice(&limited_body(res)?).map_err(|_| "登录公告响应格式错误")?,
        )
    }
    pub fn knowledge(
        &self,
        keyword: &str,
        language: &str,
    ) -> Result<BTreeMap<String, Vec<Knowledge>>, String> {
        if !matches!(language, "zh-CN" | "zh-TW" | "en-US") {
            return Err("知识库语言无效".into());
        }
        let res = self
            .authenticated_request(Method::GET, "/user/knowledge/fetch")?
            .query(&[("language", language), ("keyword", keyword.trim())])
            .send()
            .map_err(|_| "知识库请求失败")?;
        let mut data: BTreeMap<String, Vec<Knowledge>> = panel_response(res)?;
        // The list may contain personalized subscription instructions. Return titles only until explicitly opened.
        for item in data.values_mut().flatten() {
            item.body = None;
        }
        Ok(data)
    }
    pub fn knowledge_detail(&self, id: i64) -> Result<Knowledge, String> {
        let res = self
            .authenticated_request(Method::GET, "/user/knowledge/fetch")?
            .query(&[("id", &id.to_string())])
            .send()
            .map_err(|_| "文档请求失败")?;
        let item: Knowledge = panel_response(res)?;
        if item.id != id || item.body.is_none() {
            return Err("文档内容不完整".into());
        }
        Ok(item)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ticket_paths_and_null_popup_are_strict() {
        assert!(ticket_path(
            "/uploads/ticket/0123456789abcdef0123456789abcdef.jpg"
        ));
        assert!(!ticket_path("/uploads/ticket/../private.jpg"));
        assert!(!ticket_path(
            "https://evil.example/uploads/ticket/0123456789abcdef0123456789abcdef.jpg"
        ));
        assert!(!ticket_path(
            "/uploads/ticket/0123456789abcdef0123456789abcdef.svg"
        ));
        assert!(
            parse_popup(json!({"status":"success","data":null}))
                .unwrap()
                .is_none()
        );
        assert!(parse_popup(json!({"status":"fail","data":null})).is_err());
        assert!(parse_popup(json!({"status":"success"})).is_err());
    }
}
