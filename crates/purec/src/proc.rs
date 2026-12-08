use crate::cstr;
use core::ffi::c_char;

unsafe extern "C" {
    fn pc_exec(path: *const c_char) -> i32;
    fn pc_exec_with_args(path: *const c_char, arguments: *const c_char) -> i32;
    fn pc_wait(pid: i32, status: *mut i32, nohang: bool) -> i32;
    fn pc_get_command_line(buffer: *mut c_char, capacity: u32) -> i32;
}

pub fn exec(path: &str) -> i32 {
    let p = cstr(path);
    unsafe { pc_exec(p.as_ptr() as *const c_char) }
}

pub fn exec_with_args(path: &str, args: &str) -> i32 {
    let p = cstr(path);
    let a = cstr(args);
    unsafe { pc_exec_with_args(p.as_ptr() as *const c_char, a.as_ptr() as *const c_char) }
}

pub fn wait(pid: i32, nohang: bool) -> Option<i32> {
    let mut status = 0i32;
    let rc = unsafe { pc_wait(pid, &mut status, nohang) };
    if rc > 0 {
        Some(status)
    } else {
        None
    }
}

pub fn last_argument() -> alloc::string::String {
    let mut buf = alloc::vec![0u8; 512];
    let n = unsafe { pc_get_command_line(buf.as_mut_ptr() as *mut c_char, buf.len() as u32) };
    if n <= 0 {
        return alloc::string::String::new();
    }
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let text = core::str::from_utf8(&buf[..len]).unwrap_or("").trim();
    match text.rfind(' ') {
        Some(i) => text[i + 1..].trim().into(),
        None => alloc::string::String::new(),
    }
}
