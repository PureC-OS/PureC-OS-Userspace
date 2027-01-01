use core::ffi::{c_char, c_int, c_void};

#[repr(C)]
pub struct RawWindow {
    _private: [u8; 0],
}

#[repr(C)]
pub struct RawEvent {
    pub kind: c_int,
    pub window: *mut RawWindow,
    pub x: c_int,
    pub y: c_int,
    pub buttons: u32,
    pub changed: u32,
    pub wheel: c_int,
    pub key: c_int,
    pub pressed: bool,
    pub repeat: bool,
    pub mods: u8,
    pub focused: bool,
    pub task_id: u32,
    pub task_flags: u32,
    pub title: [u8; 64],
    pub width: c_int,
    pub height: c_int,
    pub state: c_int,
    pub scale: c_int,
    pub accepted: bool,
    pub cancelled: bool,
    pub own: bool,
    pub mime: [u8; 64],
    pub data: *mut c_void,
    pub size: usize,
    pub tail: [u8; 256],
}

impl RawEvent {
    pub fn empty() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

unsafe extern "C" {
    pub fn free(ptr: *mut c_void);
    pub fn vb_connect() -> c_int;
    pub fn vb_disconnect();
    pub fn vb_caps_lock() -> bool;
    pub fn vb_screen_size(width: *mut c_int, height: *mut c_int);
    pub fn vb_work_area(x: *mut c_int, y: *mut c_int, w: *mut c_int, h: *mut c_int);
    pub fn vb_window_create_role(x: c_int, y: c_int, w: c_int, h: c_int, title: *const c_char, role: c_int) -> *mut RawWindow;
    pub fn vb_window_destroy(window: *mut RawWindow);
    pub fn vb_window_pixels(window: *mut RawWindow) -> *mut u32;
    pub fn vb_window_width(window: *const RawWindow) -> c_int;
    pub fn vb_window_height(window: *const RawWindow) -> c_int;
    pub fn vb_window_position(window: *const RawWindow, x: *mut c_int, y: *mut c_int);
    pub fn vb_window_damage(window: *mut RawWindow, x: c_int, y: c_int, w: c_int, h: c_int);
    pub fn vb_window_title(window: *mut RawWindow, title: *const c_char);
    pub fn vb_window_move(window: *mut RawWindow);
    pub fn vb_window_raise(window: *mut RawWindow);
    pub fn vb_window_set_state(window: *mut RawWindow, state: c_int);
    pub fn vb_window_resize(window: *mut RawWindow, w: c_int, h: c_int) -> c_int;
    pub fn vb_window_move_to(window: *mut RawWindow, x: c_int, y: c_int) -> c_int;
    pub fn vb_tasks_subscribe();
    pub fn vb_task_activate(id: u32);
    pub fn vb_task_minimize(id: u32);
    pub fn vb_server_version() -> c_int;
    pub fn vb_set_mode_scale(w: c_int, h: c_int, scale: c_int) -> c_int;
    pub fn vb_screen_scale() -> c_int;
    pub fn vb_clipboard_set(mime: *const c_char, data: *const c_void, size: usize) -> c_int;
    pub fn vb_clipboard_clear() -> c_int;
    pub fn vb_clipboard_request_text() -> *mut c_char;
    pub fn vb_dnd_start(source: *mut RawWindow, mime: *const c_char, data: *const c_void, size: usize) -> c_int;
    pub fn vb_dnd_reply(target: *mut RawWindow, accept: bool);
    pub fn vb_event_release(event: *mut RawEvent);
    pub fn vb_next_event_ex(event: *mut RawEvent, timeout_ms: c_int) -> c_int;
}
