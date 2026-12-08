use crate::input::{Input, Pointer};
use crate::ui::{Align, Ui};
use alloc::string::String;
use gfx::{mix, Canvas, Rect};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Normal,
    Accent,
    Flat,
    Danger,
}

pub struct Button {
    pub rect: Rect,
    pub text: String,
    pub icon: Option<String>,
    pub style: ButtonStyle,
    pub enabled: bool,
    pub active: bool,
    hover: bool,
    pressed: bool,
}

impl Button {
    pub fn new(text: &str, style: ButtonStyle) -> Button {
        Button { rect: Rect::default(), text: text.into(), icon: None, style, enabled: true, active: false, hover: false, pressed: false }
    }

    pub fn icon(icon: &str, style: ButtonStyle) -> Button {
        let mut b = Button::new("", style);
        b.icon = Some(icon.into());
        b
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        self.rect.contains(x, y)
    }

    pub fn handle(&mut self, input: &Input) -> bool {
        match input {
            Input::Leave => {
                let changed = self.hover || self.pressed;
                self.hover = false;
                self.pressed = false;
                let _ = changed;
                false
            }
            Input::Pointer(p) => self.pointer(p),
            _ => false,
        }
    }

    fn pointer(&mut self, p: &Pointer) -> bool {
        self.hover = self.rect.contains(p.x, p.y);
        if !self.enabled {
            return false;
        }
        if p.pressed() && self.hover {
            self.pressed = true;
        }
        if p.released() {
            let fire = self.pressed && self.hover;
            self.pressed = false;
            return fire;
        }
        false
    }

    pub fn hovered(&self) -> bool {
        self.hover
    }

    pub fn draw(&self, cv: &mut Canvas, ui: &mut Ui) {
        let pal = ui.pal;
        let (bg, fg) = match self.style {
            ButtonStyle::Normal => (pal.surface_hover, pal.text),
            ButtonStyle::Accent => (pal.accent, pal.accent_text),
            ButtonStyle::Danger => (pal.error, pal.accent_text),
            ButtonStyle::Flat => (0, pal.text),
        };
        let mut bg = if self.style == ButtonStyle::Flat {
            if self.hover || self.active {
                pal.surface_hover
            } else {
                0
            }
        } else if self.hover && self.enabled {
            mix(bg, 0xFFFFFFFF, 28)
        } else {
            bg
        };
        if self.pressed && self.enabled && bg != 0 {
            bg = mix(bg, 0xFF000000, 40);
        }
        let fg = if self.enabled { fg } else { pal.text2 };
        if bg != 0 {
            cv.fill_rrect(self.rect, pal.radius, bg);
        }
        let size = ui.sizes.normal;
        let icon_size = ui.px(20).min(self.rect.h - 6).max(8);
        let has_icon = self.icon.as_ref().is_some_and(|n| ui.icons.has(n));
        let text_w = if self.text.is_empty() { 0 } else { ui.text_width(&self.text, size, false) };
        let gap = if has_icon && text_w > 0 { ui.px(6) } else { 0 };
        let total = (if has_icon { icon_size } else { 0 }) + gap + text_w;
        let mut x = self.rect.x + (self.rect.w - total) / 2;
        if has_icon {
            let name = self.icon.clone().unwrap_or_default();
            let ir = Rect::new(x, self.rect.y + (self.rect.h - icon_size) / 2, icon_size, icon_size);
            ui.icon(cv, &name, ir, fg);
            x += icon_size + gap;
        }
        if text_w > 0 {
            let tr = Rect::new(x, self.rect.y, (self.rect.right() - x).max(0), self.rect.h);
            ui.label(cv, tr, &self.text, size, false, fg, Align::Left);
        }
    }
}
