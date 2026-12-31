use serde::Serialize;
use std::path::Path;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize)]
pub struct StartupState {pub enabled:bool,pub silent:bool}
pub fn read(_:&Path)->Result<StartupState,String>{Err("macOS 登录启动尚未完成系统授权验证".into())}
pub fn apply(_:&Path,_:bool,_:bool)->Result<StartupState,String>{read(Path::new(""))}
