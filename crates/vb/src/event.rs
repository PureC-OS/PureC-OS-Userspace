use crate::raw::RawEvent;
use alloc::string::String;
use alloc::vec::Vec;

pub type WinId = usize;

#[derive(Clone, Debug)]
pub enum Event {
    Key { window: WinId, key: i32, pressed: bool, repeat: bool, mods: u8 },
    Pointer { window: WinId, x: i32, y: i32, buttons: u32, changed: u32, wheel: i32 },
    Enter { window: WinId, x: i32, y: i32 },
    Leave { window: WinId },
    Focus { window: WinId, focused: bool },
    Close { window: WinId },
    Disconnect,
    WorkArea,
    Task { id: u32, flags: u32, title: String },
    TaskGone { id: u32 },
    PopupDone { window: WinId },
    Configure { window: WinId, x: i32, y: i32, width: i32, height: i32, state: i32 },
    Screen { width: i32, height: i32, scale: i32 },
    ModeFailed,
    ClipboardChanged { own: bool },
    DndEnter { window: WinId, x: i32, y: i32, mime: String },
    DndMotion { window: WinId, x: i32, y: i32 },
    DndLeave { window: WinId },
    DndDrop { window: WinId, x: i32, y: i32, mime: String, data: Vec<u8> },
    DndFinished { accepted: bool, cancelled: bool },
    Other(i32),
}

fn text(raw: &[u8]) -> String {
    let n = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..n]).into_owned()
}

pub fn convert(e: &RawEvent) -> Event {
    let window = e.window as usize;
    match e.kind {
        1 => Event::Key { window, key: e.key, pressed: e.pressed, repeat: e.repeat, mods: e.mods },
        2 => Event::Pointer { window, x: e.x, y: e.y, buttons: e.buttons, changed: e.changed, wheel: e.wheel },
        3 => Event::Enter { window, x: e.x, y: e.y },
        4 => Event::Leave { window },
        5 => Event::Focus { window, focused: e.focused },
        6 => Event::Close { window },
        7 => Event::Disconnect,
        8 => Event::WorkArea,
        9 => Event::Task { id: e.task_id, flags: e.task_flags, title: text(&e.title) },
        10 => Event::TaskGone { id: e.task_id },
        11 => Event::PopupDone { window },
        12 => Event::Configure { window, x: e.x, y: e.y, width: e.width, height: e.height, state: e.state },
        13 => Event::Screen { width: e.width, height: e.height, scale: if e.scale > 0 { e.scale } else { 100 } },
        14 => Event::ModeFailed,
        15 => Event::ClipboardChanged { own: e.own },
        16 => Event::DndEnter { window, x: e.x, y: e.y, mime: text(&e.mime) },
        17 => Event::DndMotion { window, x: e.x, y: e.y },
        18 => Event::DndLeave { window },
        19 => Event::DndDrop {
            window,
            x: e.x,
            y: e.y,
            mime: text(&e.mime),
            data: crate::bytes_to_vec(e.data as *const u8, e.size),
        },
        20 => Event::DndFinished { accepted: e.accepted, cancelled: e.cancelled },
        k => Event::Other(k),
    }
}
