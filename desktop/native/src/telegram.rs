//! Existing XBoard Telegram notification binding. Only a bound boolean
//! and verified bot username cross IPC; the subscription credential does not.
use crate::panel::{Panel, classify_panel_auth_error, https};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct TelegramAccount {
    // Rust-Xboard's /user/info DTO always emits this nullable numeric field.
    telegram_id: serde_json::Value,
}
#[derive(Deserialize)]
struct BotInfo {
    username: String,
}
#[derive(Deserialize)]
struct Subscription {
    subscribe_url: String,
}
#[derive(Debug, Serialize)]
pub struct TelegramStatus {
    pub bound: bool,
    pub bot_username: Option<String>,
    pub bot_error: Option<String>,
}

fn username(raw: &str) -> Result<String, String> {
    // Telegram usernames are ASCII letters/digits/underscore, not URLs,
    // path segments containing slashes, query strings or arbitrary domains.
    if !(5..=32).contains(&raw.len())
        || !raw.as_bytes()[0].is_ascii_alphabetic()
        || !raw.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("机器人用户名格式无效".into());
    }
    Ok(raw.to_owned())
}
impl Panel {
    pub fn telegram_bound(&self) -> Result<bool, String> {
        let account: TelegramAccount = self.authenticated_get("/user/info")?;
        if account.telegram_id.is_null() {
            return Ok(false);
        }
        if account.telegram_id.as_i64().is_some_and(|v| v > 0) {
            return Ok(true);
        }
        Err("Telegram 绑定状态格式无效".into())
    }

    pub fn telegram_bot_username(&self) -> Result<String, String> {
        let bot: BotInfo = self.authenticated_get("/user/telegram/getBotInfo")?;
        username(&bot.username)
    }

    pub fn telegram_status(&self) -> Result<TelegramStatus, String> {
        let bound = self.telegram_bound()?;
        let (bot_username, bot_error) = match self.telegram_bot_username() {
            Ok(name) => (Some(name), None),
            Err(error) if classify_panel_auth_error(&error).is_some() => return Err(error),
            Err(error) => (None, Some(error)),
        };
        Ok(TelegramStatus {
            bound,
            bot_username,
            bot_error,
        })
    }

    pub fn telegram_bind_command(&self) -> Result<String, String> {
        if self.telegram_bound()? {
            return Err("Telegram 已绑定，请先刷新状态".into());
        }
        // Do not put a live credential on the clipboard while bot lookup
        // has failed or a bot has not been configured.
        self.telegram_bot_username()?;
        let sub: Subscription = self.authenticated_get("/user/getSubscribe")?;
        Ok(format!("/bind {}", https(&sub.subscribe_url)?))
    }
}

#[cfg(windows)]
pub fn copy_bind_command(owner: usize, command: &str) -> Result<(), String> {
    use windows_sys::Win32::{
        Foundation::{GlobalFree, HWND},
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
            Ole::CF_UNICODETEXT,
        },
    };
    if owner == 0 || command.contains('\0') {
        return Err("无法写入剪贴板".into());
    }
    let text: Vec<u16> = command.encode_utf16().chain([0]).collect();
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, text.len() * size_of::<u16>());
        if memory.is_null() {
            return Err("剪贴板内存分配失败".into());
        }
        let dest = GlobalLock(memory).cast::<u16>();
        if dest.is_null() {
            GlobalFree(memory);
            return Err("剪贴板内存不可用".into());
        }
        std::ptr::copy_nonoverlapping(text.as_ptr(), dest, text.len());
        GlobalUnlock(memory);
        let hwnd = owner as HWND;
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(hwnd) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        if !opened {
            GlobalFree(memory);
            return Err("剪贴板正忙，请重试".into());
        }
        let result = if EmptyClipboard() == 0 {
            GlobalFree(memory);
            Err("无法清空剪贴板".into())
        } else if SetClipboardData(CF_UNICODETEXT as u32, memory).is_null() {
            GlobalFree(memory);
            Err("无法复制绑定命令".into())
        } else {
            Ok(())
        };
        CloseClipboard();
        result
    }
}

#[cfg(target_os = "macos")]
pub fn copy_bind_command(_owner:usize, command:&str)->Result<(),String>{
    use std::io::Write;
    use std::process::{Command,Stdio};
    if command.contains('\0') { return Err("无法写入剪贴板".into());}
    let mut process=Command::new("/usr/bin/pbcopy").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|_|"无法启动剪贴板")?;
    let result=process.stdin.take().ok_or("无法取得剪贴板输入")?.write_all(command.as_bytes());
    let status=process.wait().map_err(|_|"剪贴板结果未确认")?;
    if result.is_err() || !status.success(){return Err("无法复制绑定命令".into())}
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    #[ignore = "uses clipboard on disposable Windows CI only"]
    fn actual_windows_clipboard_roundtrip() {
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        use windows_sys::Win32::{
            System::{
                DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard},
                Memory::{GlobalLock, GlobalSize, GlobalUnlock},
                Ole::CF_UNICODETEXT,
            },
            UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE},
        };
        let class: Vec<u16> = "STATIC".encode_utf16().chain([0]).collect();
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            assert!(!hwnd.is_null(), "clipboard QA owner window");
            let message = "/bind https://example.invalid/api/v1/client/subscribe?token=synthetic";
            copy_bind_command(hwnd as usize, message).unwrap();
            assert_ne!(OpenClipboard(hwnd), 0);
            let handle = GetClipboardData(CF_UNICODETEXT as u32);
            assert!(!handle.is_null());
            let data = GlobalLock(handle).cast::<u16>();
            assert!(!data.is_null());
            let expected: Vec<u16> = message.encode_utf16().chain([0]).collect();
            let equal = GlobalSize(handle) >= expected.len() * size_of::<u16>()
                && std::slice::from_raw_parts(data, expected.len()) == expected.as_slice();
            GlobalUnlock(handle);
            EmptyClipboard();
            CloseClipboard();
            DestroyWindow(hwnd);
            assert!(equal);
        }
    }

    #[test]
    fn username_never_accepts_a_url_or_path() {
        assert_eq!(username("Litchi_QA_bot").unwrap(), "Litchi_QA_bot");
        for s in [
            "",
            "https://example.org",
            "foo/bar",
            "foo?bar",
            "foo#bar",
            "abc",
            "@Litchi_bot",
        ] {
            assert!(username(s).is_err(), "{s}");
        }
    }
}
