use vb::{MOD_ALT, MOD_CTRL, MOD_GUI, MOD_SHIFT};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Special {
    None,
    Enter,
    Escape,
    Backspace,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Delete,
    PageUp,
    PageDown,
}

#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub ch: Option<char>,
    pub special: Special,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub gui: bool,
    pub repeat: bool,
}

impl Key {
    pub fn from_vb(key: i32, mods: u8, repeat: bool) -> Key {
        let (ch, sp) = vb::translate_key(key, mods);
        let special = match (ch, sp) {
            (b'\n', _) => Special::Enter,
            (0x1b, _) => Special::Escape,
            (0x08, _) => Special::Backspace,
            (b'\t', _) => Special::Tab,
            (_, vb::KEY_LEFT) => Special::Left,
            (_, vb::KEY_RIGHT) => Special::Right,
            (_, vb::KEY_UP) => Special::Up,
            (_, vb::KEY_DOWN) => Special::Down,
            (_, vb::KEY_HOME) => Special::Home,
            (_, vb::KEY_END) => Special::End,
            (_, vb::KEY_DELETE) => Special::Delete,
            (_, vb::KEY_PAGE_UP) => Special::PageUp,
            (_, vb::KEY_PAGE_DOWN) => Special::PageDown,
            _ => Special::None,
        };
        let printable = special == Special::None && (0x20..0x7f).contains(&ch);
        Key {
            ch: if printable { Some(ch as char) } else { None },
            special,
            ctrl: mods & MOD_CTRL != 0,
            shift: mods & MOD_SHIFT != 0,
            alt: mods & MOD_ALT != 0,
            gui: mods & MOD_GUI != 0,
            repeat,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub x: i32,
    pub y: i32,
    pub buttons: u32,
    pub changed: u32,
    pub wheel: i32,
}

impl Pointer {
    pub fn left_down(&self) -> bool {
        self.buttons & vb::BUTTON_LEFT != 0
    }

    pub fn pressed(&self) -> bool {
        self.changed & self.buttons & vb::BUTTON_LEFT != 0
    }

    pub fn released(&self) -> bool {
        self.changed & vb::BUTTON_LEFT != 0 && self.buttons & vb::BUTTON_LEFT == 0
    }

    pub fn right_pressed(&self) -> bool {
        self.changed & self.buttons & vb::BUTTON_RIGHT != 0
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Input {
    Pointer(Pointer),
    Key(Key),
    Leave,
}
