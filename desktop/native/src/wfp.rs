use std::{
    ffi::{CStr, c_char, c_void},
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::NonNull,
};
unsafe extern "C" {
    fn litchi_wfp_create() -> *mut c_void;
    fn litchi_wfp_engage(
        handle: *mut c_void,
        path: *const u16,
        alias: *const u16,
        error: *mut c_char,
        capacity: usize,
    ) -> i32;
    fn litchi_wfp_healthy(handle: *mut c_void) -> i32;
    fn litchi_wfp_disengage(handle: *mut c_void) -> i32;
    fn litchi_wfp_destroy(handle: *mut c_void);
}
pub struct WfpGuard(NonNull<c_void>);
// WFP handles are process-wide. All calls require &mut self and the owning
// Session serializes access under its mutex; no concurrent native calls.
unsafe impl Send for WfpGuard {}
impl WfpGuard {
    pub fn new() -> Result<Self, String> {
        NonNull::new(unsafe { litchi_wfp_create() })
            .map(Self)
            .ok_or("无法初始化 Windows 防泄漏保护".into())
    }
    pub fn engage(&mut self, core: &Path) -> Result<(), String> {
        if !core.is_absolute() || !core.is_file() {
            return Err("核心身份无法确认".into());
        }
        let path: Vec<_> = core.as_os_str().encode_wide().chain([0]).collect();
        let alias: Vec<_> = "Litchi".encode_utf16().chain([0]).collect();
        let mut error = [0 as c_char; 256];
        let ok = unsafe {
            litchi_wfp_engage(
                self.0.as_ptr(),
                path.as_ptr(),
                alias.as_ptr(),
                error.as_mut_ptr(),
                error.len(),
            )
        };
        if ok == 1 {
            Ok(())
        } else {
            let detail = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy();
            Err(format!("Windows 防泄漏保护未启用：{detail}"))
        }
    }
    pub fn healthy(&self) -> bool {
        unsafe { litchi_wfp_healthy(self.0.as_ptr()) == 1 }
    }
    pub fn release(&mut self) -> Result<(), String> {
        if unsafe { litchi_wfp_disengage(self.0.as_ptr()) } == 1 {
            Ok(())
        } else {
            Err("Windows 防泄漏保护解除未确认".into())
        }
    }
}
impl Drop for WfpGuard {
    fn drop(&mut self) {
        unsafe { litchi_wfp_destroy(self.0.as_ptr()) }
    }
}

/// Fixed private protocol for the already elevated TUN service. Only the
/// installed sibling core is eligible; no path or command comes over the pipe.
/// EOF (including service exit) drops the dynamic filter session.
pub fn run_service_helper() -> Result<(), String> {
    use std::io::{self, BufRead, Write};
    let exe = std::env::current_exe().map_err(|_| "WFP helper path unavailable")?;
    let core = exe.parent().ok_or("WFP helper directory unavailable")?.join("litchi-core.exe");
    let mut guard = WfpGuard::new()?;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|_| "WFP helper pipe closed")?;
        let result = match line.as_str() {
            "engage" => if guard.healthy() { Ok(()) } else { guard.engage(&core) },
            "health" => if guard.healthy() { Ok(()) } else { Err("WFP rules unavailable".into()) },
            "release" => guard.release(),
            _ => Err("Invalid WFP operation".into()),
        };
        let response = match result {
            Ok(()) => "OK".to_string(),
            Err(e) => format!("ERR {}", e.replace('\r', " ").replace('\n', " ")),
        };
        writeln!(out, "{response}").and_then(|_| out.flush()).map_err(|_| "WFP helper reply failed")?;
        if line == "release" && response == "OK" { return Ok(()); }
    }
    Ok(())
}
