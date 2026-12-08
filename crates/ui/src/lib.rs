#![no_std]
extern crate alloc;

mod button;
mod chrome;
mod clipboard;
mod entry;
mod icons;
mod input;
mod list;
mod loader;
mod slider;
mod ui;
mod win;

pub use button::{Button, ButtonStyle};
pub use chrome::{Chrome, ChromeHit};
pub use clipboard::{copy_text, paste_text};
pub use entry::{Entry, EntryEvent};
pub use icons::IconCache;
pub use input::{Input, Key, Pointer, Special};
pub use list::ListState;
pub use loader::{build as build_ui, pick_theme, sizes_for, ICON_DIR};
pub use slider::Slider;
pub use ui::{Align, Sizes, Ui};
pub use win::Win;

pub use gfx::{Canvas, Rect};

pub trait RectExt {
    fn take_top(&mut self, h: i32) -> Rect;
    fn take_bottom(&mut self, h: i32) -> Rect;
    fn take_left(&mut self, w: i32) -> Rect;
    fn take_right(&mut self, w: i32) -> Rect;
}

impl RectExt for Rect {
    fn take_top(&mut self, h: i32) -> Rect {
        let h = h.min(self.h).max(0);
        let out = Rect::new(self.x, self.y, self.w, h);
        self.y += h;
        self.h -= h;
        out
    }

    fn take_bottom(&mut self, h: i32) -> Rect {
        let h = h.min(self.h).max(0);
        self.h -= h;
        Rect::new(self.x, self.y + self.h, self.w, h)
    }

    fn take_left(&mut self, w: i32) -> Rect {
        let w = w.min(self.w).max(0);
        let out = Rect::new(self.x, self.y, w, self.h);
        self.x += w;
        self.w -= w;
        out
    }

    fn take_right(&mut self, w: i32) -> Rect {
        let w = w.min(self.w).max(0);
        self.w -= w;
        Rect::new(self.x + self.w, self.y, w, self.h)
    }
}
