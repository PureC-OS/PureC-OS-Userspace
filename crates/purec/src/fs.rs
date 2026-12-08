use crate::cstr;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_void};

unsafe extern "C" {
    fn pc_file_open(path: *const c_char) -> i32;
    fn pc_file_read(fd: i32, buffer: *mut c_void, capacity: u32) -> i32;
    fn pc_file_close(fd: i32) -> i32;
    fn pc_file_write(path: *const c_char, buffer: *const c_void, size: u32) -> i32;
    fn pc_file_create(path: *const c_char) -> i32;
    fn pc_directory_create(path: *const c_char) -> i32;
    fn pc_file_delete(path: *const c_char) -> i32;
    fn pc_directory_list_long(path: *const c_char, entries: *mut RawEntry, capacity: u32) -> i32;
    fn pc_config_path(name: *const c_char, out: *mut c_char, capacity: u32, for_write: bool) -> i32;
}

const ENTRY_NAME: usize = 256;

#[repr(C)]
#[derive(Clone, Copy)]
struct RawEntry {
    name: [u8; ENTRY_NAME],
    size: u32,
    attributes: u8,
    reserved: [u8; 3],
}

pub struct DirItem {
    pub name: String,
    pub size: u32,
}

pub fn read_file(path: &str) -> Option<Vec<u8>> {
    let p = cstr(path);
    let fd = unsafe { pc_file_open(p.as_ptr() as *const c_char) };
    if fd < 0 {
        return None;
    }
    let mut data: Vec<u8> = Vec::new();
    let mut chunk = alloc::vec![0u8; 65536];
    loop {
        let n = unsafe { pc_file_read(fd, chunk.as_mut_ptr() as *mut c_void, chunk.len() as u32) };
        if n <= 0 {
            break;
        }
        data.extend_from_slice(&chunk[..n as usize]);
    }
    unsafe { pc_file_close(fd) };
    Some(data)
}

pub fn read_text(path: &str) -> Option<String> {
    String::from_utf8(read_file(path)?).ok()
}

pub fn exists(path: &str) -> bool {
    let p = cstr(path);
    let fd = unsafe { pc_file_open(p.as_ptr() as *const c_char) };
    if fd < 0 {
        return false;
    }
    unsafe { pc_file_close(fd) };
    true
}

pub fn write_file(path: &str, data: &[u8]) -> bool {
    let p = cstr(path);
    let ptr = p.as_ptr() as *const c_char;
    let write = || unsafe { pc_file_write(ptr, data.as_ptr() as *const c_void, data.len() as u32) };
    if write() >= 0 {
        return true;
    }
    unsafe { pc_file_create(ptr) };
    write() >= 0
}

pub fn make_dir(path: &str) -> bool {
    let p = cstr(path);
    unsafe { pc_directory_create(p.as_ptr() as *const c_char) >= 0 }
}

pub fn make_dirs(path: &str) {
    let mut end = 0;
    for (i, b) in path.bytes().enumerate() {
        if b == b'/' && i > 0 {
            make_dir(&path[..i]);
        }
        end = i + 1;
    }
    if end > 0 {
        make_dir(path);
    }
}

pub fn remove(path: &str) -> bool {
    let p = cstr(path);
    unsafe { pc_file_delete(p.as_ptr() as *const c_char) >= 0 }
}

pub fn list_dir(path: &str) -> Vec<DirItem> {
    let p = cstr(path);
    let mut capacity = 128usize;
    loop {
        let mut raw: Vec<RawEntry> =
            alloc::vec![RawEntry { name: [0; ENTRY_NAME], size: 0, attributes: 0, reserved: [0; 3] }; capacity];
        let n = unsafe { pc_directory_list_long(p.as_ptr() as *const c_char, raw.as_mut_ptr(), capacity as u32) };
        if n < 0 {
            return Vec::new();
        }
        let n = n as usize;
        if n >= capacity && capacity < 16384 {
            capacity *= 4;
            continue;
        }
        let mut out = Vec::new();
        for entry in raw.iter().take(n.min(capacity)) {
            let len = entry.name.iter().position(|&b| b == 0).unwrap_or(ENTRY_NAME);
            if let Ok(name) = core::str::from_utf8(&entry.name[..len]) {
                out.push(DirItem { name: name.into(), size: entry.size });
            }
        }
        return out;
    }
}

pub struct ConfigPath {
    pub path: String,
    pub user: bool,
}

pub fn config_path(name: &str, for_write: bool) -> Option<ConfigPath> {
    let n = cstr(name);
    let mut out = alloc::vec![0u8; 256];
    let rc = unsafe {
        pc_config_path(n.as_ptr() as *const c_char, out.as_mut_ptr() as *mut c_char, out.len() as u32, for_write)
    };
    if rc < 0 {
        return None;
    }
    let len = out.iter().position(|&b| b == 0).unwrap_or(out.len());
    let path = core::str::from_utf8(&out[..len]).ok()?;
    Some(ConfigPath { path: path.into(), user: rc == 0 })
}

pub fn parent(path: &str) -> &str {
    match path.rfind('/') {
        Some(0) | None => "/",
        Some(i) => &path[..i],
    }
}
