//! Keychain-backed session storage. No shell, plaintext files or command-line secrets.
use crate::panel::SavedSession;
use std::{ffi::c_void, path::Path, ptr::{null,null_mut}};
type Item=*mut c_void;
const SERVICE:&[u8]=b"com.litchi.client.preview.session";
const ACCOUNT:&[u8]=b"current-user";
const MAX_SESSION:usize=16*1024;
const NOT_FOUND:i32=-25300;
const DUPLICATE:i32=-25299;
#[link(name="Security",kind="framework")]
unsafe extern "C" {
    fn SecKeychainFindGenericPassword(keychain:*const c_void, service_len:u32, service:*const u8, account_len:u32, account:*const u8, length:*mut u32, data:*mut *mut c_void, item:*mut Item)->i32;
    fn SecKeychainAddGenericPassword(keychain:*const c_void, service_len:u32, service:*const u8, account_len:u32, account:*const u8, length:u32, data:*const c_void,item:*mut Item)->i32;
    fn SecKeychainItemModifyAttributesAndData(item:Item, attributes:*const c_void,length:u32,data:*const c_void)->i32;
    fn SecKeychainItemFreeContent(attributes:*mut c_void,data:*mut c_void)->i32;
    fn SecKeychainItemDelete(item:Item)->i32;
}
#[link(name="CoreFoundation",kind="framework")]
unsafe extern "C" {fn CFRelease(value:*const c_void);}
struct KeychainItem(Item);
impl Drop for KeychainItem {fn drop(&mut self){if !self.0.is_null(){unsafe{CFRelease(self.0)}}}}
fn find(length:*mut u32,data:*mut *mut c_void,item:*mut Item)->i32{
    unsafe{SecKeychainFindGenericPassword(null(),SERVICE.len() as u32,SERVICE.as_ptr(),ACCOUNT.len() as u32,ACCOUNT.as_ptr(),length,data,item)}
}
fn get_item()->Result<Option<KeychainItem>,String>{
    let mut item=KeychainItem(null_mut());
    match find(null_mut(),null_mut(),&mut item.0){
        0 if !item.0.is_null()=>Ok(Some(item)),
        NOT_FOUND=>Ok(None),
        _=>Err("无法读取 macOS 钥匙串，请检查授权".into())
    }
}
pub fn save_session(_dir:&Path,session:&SavedSession)->Result<(),String>{
    let data=serde_json::to_vec(session).map_err(|_|"无法编码登录会话")?;
    if data.len()>MAX_SESSION{return Err("会话数据过大".into())}
    let mut item=KeychainItem(null_mut());
    let result=unsafe{SecKeychainAddGenericPassword(null(),SERVICE.len() as u32,SERVICE.as_ptr(),ACCOUNT.len() as u32,ACCOUNT.as_ptr(),data.len() as u32,data.as_ptr().cast(),&mut item.0)};
    if result==0{return Ok(())}
    if result==DUPLICATE{
        let item=get_item()?.ok_or("钥匙串会话已改变，请重试")?;
        if unsafe{SecKeychainItemModifyAttributesAndData(item.0,null(),data.len() as u32,data.as_ptr().cast())}==0 { return Ok(()); }
    }
    Err("无法安全保存 macOS 钥匙串会话".into())
}
pub fn load_session(_dir:&Path)->Result<Option<SavedSession>,String>{
    let mut bytes=null_mut();
    let mut length=0u32;
    let status=find(&mut length,&mut bytes,null_mut());
    struct Content(*mut c_void);
    impl Drop for Content { fn drop(&mut self){if !self.0.is_null(){unsafe{SecKeychainItemFreeContent(null_mut(),self.0);}}}}
    let content=Content(bytes);
    if status==NOT_FOUND{return Ok(None)}
    if status!=0 || content.0.is_null() || length==0 || length as usize>MAX_SESSION{
        return Err("无法读取 macOS 钥匙串会话".into())
    }
    let raw=unsafe{std::slice::from_raw_parts(content.0.cast::<u8>(),length as usize)};
    serde_json::from_slice(raw).map(Some).map_err(|_|"保存的会话格式错误，请重新登录".into())
}
pub fn clear_session(_dir:&Path)->Result<(),String>{
    if let Some(item)=get_item()?{
        let result=unsafe{SecKeychainItemDelete(item.0)};
        if result!=0 && result!=NOT_FOUND{return Err("无法清除 macOS 钥匙串会话".into())}
    }
    Ok(())
}
