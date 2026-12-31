//! macOS SystemConfiguration adapter. The native transaction holds the
//! preferences lock while comparing and mutating the exact owned fields.
use std::{ffi::{CStr,CString,c_char,c_int}, path::{Path,PathBuf}, ptr::null_mut};

unsafe extern "C" {
    fn litchi_macos_proxy(path:*const c_char, operation:c_int, from:u16, to:u16, message:*mut *mut c_char) -> c_int;
    fn litchi_macos_proxy_free(message:*mut c_char);
}
pub struct SystemProxy { marker: PathBuf }
impl SystemProxy {
    pub fn new(dir:&Path)->Self { Self { marker:dir.join("proxy_snapshot.json") } }
    fn native(&self, operation:c_int, from:u16, to:u16)->Result<bool,String> {
        use std::os::unix::ffi::OsStrExt;
        let path=CString::new(self.marker.as_os_str().as_bytes()).map_err(|_|"代理恢复路径无效")?;
        let mut message=null_mut();
        let code=unsafe { litchi_macos_proxy(path.as_ptr(),operation,from,to,&mut message) };
        let error=if message.is_null(){None}else{
            let text=unsafe{CStr::from_ptr(message).to_string_lossy().into_owned()};
            unsafe{litchi_macos_proxy_free(message)};
            Some(text)
        };
        match code {
            1=>Ok(true),
            0=>Ok(false),
            _=>Err(error.unwrap_or_else(||"macOS 代理操作失败".into())),
        }
    }
    pub fn is_owned(&self, port:u16)->Result<bool,String>{
        if port==0 { return Ok(false); }
        self.native(0,port,0)
    }
    pub fn recover(&self)->Result<(),String>{
        if self.native(2,0,0)? {Ok(())} else {Err("代理恢复未确认".into())}
    }
    pub fn enable(&self, port:u16)->Result<(),String>{
        if port==0 {return Err("核心代理端口无效".into());}
        self.recover()?;
        match self.native(1,0,port).and_then(|ok| {
            if ok && self.is_owned(port)? {Ok(())} else{Err("macOS 系统代理所有权未确认".into())}
        }) {
            Ok(())=>Ok(()),
            Err(e)=>match self.recover(){Ok(())=>Err(e),Err(r)=>Err(format!("{e}；{r}"))}
        }
    }
    pub fn hold(&self,previous:u16,blocked:u16)->Result<(),String>{
        if blocked==0 || blocked==previous{return Err("断网保护端口无效".into())}
        if self.native(3,previous,blocked)? && self.is_owned(blocked)? {Ok(())}
        else {Err("系统代理已改变或断网保护未确认".into())}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_marker_fails_without_touching_network_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let proxy = SystemProxy::new(dir.path());
        std::fs::write(dir.path().join("proxy_snapshot.json"), b"invalid property list").unwrap();
        assert!(proxy.recover().is_err());
        // is_owned deliberately observes actual OS settings independently;
        // confirmed live-proxy ownership with a damaged marker is covered by
        // the original cross-platform actual session lifecycle regression.
        assert!(dir.path().join("proxy_snapshot.json").is_file());
        assert!(proxy.hold(7890,7891).is_err());
    }
}
