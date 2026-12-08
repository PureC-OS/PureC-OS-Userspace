use alloc::string::String;

static mut LOCAL: Option<String> = None;

pub fn copy_text(text: &str) {
    unsafe {
        *core::ptr::addr_of_mut!(LOCAL) = Some(text.into());
    }
    vb::clipboard_set_text(text);
}

pub fn paste_text() -> Option<String> {
    if let Some(t) = vb::clipboard_text() {
        return Some(t);
    }
    unsafe { (*core::ptr::addr_of!(LOCAL)).clone() }
}
