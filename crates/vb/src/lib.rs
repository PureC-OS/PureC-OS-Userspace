#![no_std]
extern crate alloc;

mod event;
mod raw;

pub use event::{Event, WinId};

use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_int;

pub const ROLE_NORMAL: c_int = 0;
pub const ROLE_BACKGROUND: c_int = 1;
pub const ROLE_PANEL: c_int = 2;
pub const ROLE_POPUP: c_int = 3;

pub const BUTTON_LEFT: u32 = 1;
pub const BUTTON_RIGHT: u32 = 2;
pub const TASK_FOCUSED: u32 = 1;
pub const TASK_MINIMIZED: u32 = 2;

pub const STATE_NORMAL: i32 = 0;
pub const STATE_MAXIMIZED: i32 = 1;
pub const STATE_FULLSCREEN: i32 = 2;
pub const STATE_MINIMIZED: i32 = 3;

pub const MIME_TEXT: &str = "text/plain;charset=utf-8";
pub const MIME_URI_LIST: &str = "text/uri-list";

pub fn connect() -> bool {
    unsafe { raw::vb_connect() == 0 }
}

pub fn disconnect() {
    unsafe { raw::vb_disconnect() }
}

pub fn server_version() -> i32 {
    unsafe { raw::vb_server_version() }
}

pub fn screen_size() -> (i32, i32) {
    let (mut w, mut h) = (0, 0);
    unsafe { raw::vb_screen_size(&mut w, &mut h) };
    (w, h)
}

pub fn screen_scale() -> i32 {
    let s = unsafe { raw::vb_screen_scale() };
    if s <= 0 {
        100
    } else {
        s
    }
}

pub fn work_area() -> (i32, i32, i32, i32) {
    let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
    unsafe { raw::vb_work_area(&mut x, &mut y, &mut w, &mut h) };
    (x, y, w, h)
}

pub fn set_mode(width: i32, height: i32, scale_percent: i32) -> bool {
    unsafe { raw::vb_set_mode_scale(width, height, scale_percent) >= 0 }
}

pub fn tasks_subscribe() {
    unsafe { raw::vb_tasks_subscribe() }
}

pub fn task_activate(id: u32) {
    unsafe { raw::vb_task_activate(id) }
}

pub fn task_minimize(id: u32) {
    unsafe { raw::vb_task_minimize(id) }
}

pub fn clipboard_set_text(text: &str) -> bool {
    clipboard_set(MIME_TEXT, text.as_bytes())
}

pub fn clipboard_set(mime: &str, data: &[u8]) -> bool {
    let m = purec::cstr(mime);
    unsafe { raw::vb_clipboard_set(m.as_ptr() as *const _, data.as_ptr() as *const _, data.len()) >= 0 }
}

pub fn clipboard_clear() {
    unsafe { raw::vb_clipboard_clear() };
}

pub fn clipboard_text() -> Option<String> {
    let ptr = unsafe { raw::vb_clipboard_request_text() };
    if ptr.is_null() {
        return None;
    }
    let mut len = 0;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let bytes = core::slice::from_raw_parts(ptr as *const u8, len);
        let text = String::from_utf8_lossy(bytes).into_owned();
        raw::free(ptr as *mut _);
        Some(text)
    }
}

pub fn dnd_start(source: &Window, mime: &str, data: &[u8]) -> bool {
    let m = purec::cstr(mime);
    unsafe { raw::vb_dnd_start(source.ptr, m.as_ptr() as *const _, data.as_ptr() as *const _, data.len()) >= 0 }
}

pub fn dnd_reply(target: &Window, accept: bool) {
    unsafe { raw::vb_dnd_reply(target.ptr, accept) }
}

pub fn next_event(timeout_ms: i32) -> Option<Event> {
    let mut e = raw::RawEvent::empty();
    let rc = unsafe { raw::vb_next_event_ex(&mut e, timeout_ms) };
    if rc < 0 {
        return Some(Event::Disconnect);
    }
    if rc == 0 {
        return None;
    }
    let ev = event::convert(&e);
    unsafe { raw::vb_event_release(&mut e) };
    Some(ev)
}

pub struct Window {
    ptr: *mut raw::RawWindow,
}

impl Window {
    pub fn create(x: i32, y: i32, w: i32, h: i32, title: &str, role: c_int) -> Option<Window> {
        let t = purec::cstr(title);
        let ptr = unsafe { raw::vb_window_create_role(x, y, w, h, t.as_ptr() as *const _, role) };
        if ptr.is_null() {
            None
        } else {
            Some(Window { ptr })
        }
    }

    pub fn id(&self) -> WinId {
        self.ptr as usize
    }

    pub fn size(&self) -> (i32, i32) {
        unsafe { (raw::vb_window_width(self.ptr), raw::vb_window_height(self.ptr)) }
    }

    pub fn position(&self) -> (i32, i32) {
        let (mut x, mut y) = (0, 0);
        unsafe { raw::vb_window_position(self.ptr, &mut x, &mut y) };
        (x, y)
    }

    pub fn pixels(&self) -> *mut u32 {
        unsafe { raw::vb_window_pixels(self.ptr) }
    }

    pub fn damage(&self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { raw::vb_window_damage(self.ptr, x, y, w, h) }
    }

    pub fn set_title(&self, title: &str) {
        let t = purec::cstr(title);
        unsafe { raw::vb_window_title(self.ptr, t.as_ptr() as *const _) }
    }

    pub fn start_move(&self) {
        unsafe { raw::vb_window_move(self.ptr) }
    }

    pub fn move_to(&self, x: i32, y: i32) -> bool {
        unsafe { raw::vb_window_move_to(self.ptr, x, y) >= 0 }
    }

    pub fn raise(&self) {
        unsafe { raw::vb_window_raise(self.ptr) }
    }

    pub fn set_state(&self, state: i32) {
        unsafe { raw::vb_window_set_state(self.ptr, state) }
    }

    pub fn resize(&self, w: i32, h: i32) -> bool {
        unsafe { raw::vb_window_resize(self.ptr, w, h) >= 0 }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { raw::vb_window_destroy(self.ptr) }
    }
}

pub const KEY_F1: u8 = 1;
pub const KEY_F2: u8 = 2;
pub const KEY_F3: u8 = 3;
pub const KEY_HOME: u8 = 4;
pub const KEY_END: u8 = 5;
pub const KEY_PAGE_UP: u8 = 6;
pub const KEY_PAGE_DOWN: u8 = 7;
pub const KEY_LEFT: u8 = 8;
pub const KEY_RIGHT: u8 = 9;
pub const KEY_UP: u8 = 10;
pub const KEY_DOWN: u8 = 11;
pub const KEY_DELETE: u8 = 12;

pub const MOD_SHIFT: u8 = 0x11;
pub const MOD_CTRL: u8 = 0x22;
pub const MOD_ALT: u8 = 0x44;
pub const MOD_GUI: u8 = 0x88;

pub fn translate_key(key: i32, mods: u8) -> (u8, u8) {
    const LOWER: &[u8; 53] = b"abcdefghijklmnopqrstuvwxyz1234567890\n\x1b\x08\t -=[]\\#;'`,./";
    const UPPER: &[u8; 53] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ!@#$%^&*()\n\x1b\x08\t _+{}|~:\"~<>?";
    match key {
        0x04..=0x38 => {
            // Caps Lock flips Shift, but only for letters.
            let caps = key <= 0x1D && unsafe { raw::vb_caps_lock() };
            let table = if (mods & MOD_SHIFT != 0) != caps { UPPER } else { LOWER };
            (table[(key - 0x04) as usize], 0)
        }
        0x3A => (0, KEY_F1),
        0x3B => (0, KEY_F2),
        0x3C => (0, KEY_F3),
        0x4A => (0, KEY_HOME),
        0x4B => (0, KEY_PAGE_UP),
        0x4C => (0, KEY_DELETE),
        0x4D => (0, KEY_END),
        0x4E => (0, KEY_PAGE_DOWN),
        0x4F => (0, KEY_RIGHT),
        0x50 => (0, KEY_LEFT),
        0x51 => (0, KEY_DOWN),
        0x52 => (0, KEY_UP),
        0x54 => (b'/', 0),
        0x55 => (b'*', 0),
        0x56 => (b'-', 0),
        0x57 => (b'+', 0),
        0x58 => (b'\n', 0),
        0x59..=0x61 => (b'1' + (key - 0x59) as u8, 0),
        0x62 => (b'0', 0),
        0x63 => (b'.', 0),
        _ => (0, 0),
    }
}

pub fn bytes_to_vec(ptr: *const u8, len: usize) -> Vec<u8> {
    if ptr.is_null() || len == 0 {
        return Vec::new();
    }
    unsafe { core::slice::from_raw_parts(ptr, len) }.to_vec()
}
