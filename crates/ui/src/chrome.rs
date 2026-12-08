use crate::ui::{Align, Ui};
use alloc::string::String;
use gfx::{Canvas, Rect};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChromeHit {
    Close,
    Minimize,
    Drag,
    Body,
}

pub struct Chrome {
    pub title: String,
    pub focused: bool,
    pub title_h: i32,
    hover: Option<ChromeHit>,
}

impl Chrome {
    pub fn new(title: &str, title_h: i32) -> Chrome {
        Chrome { title: title.into(), focused: true, title_h, hover: None }
    }

    fn button_rect(&self, w: i32, index: i32) -> Rect {
        let s = self.title_h - 14;
        Rect::new(w - (index + 1) * (s + 8) - 4, 7, s, s)
    }

    pub fn hit(&self, w: i32, x: i32, y: i32) -> ChromeHit {
        if y >= self.title_h {
            return ChromeHit::Body;
        }
        if self.button_rect(w, 0).inset(-3).contains(x, y) {
            return ChromeHit::Close;
        }
        if self.button_rect(w, 1).inset(-3).contains(x, y) {
            return ChromeHit::Minimize;
        }
        ChromeHit::Drag
    }

    pub fn set_hover(&mut self, w: i32, x: i32, y: i32) -> bool {
        let h = match self.hit(w, x, y) {
            ChromeHit::Close => Some(ChromeHit::Close),
            ChromeHit::Minimize => Some(ChromeHit::Minimize),
            _ => None,
        };
        let changed = h != self.hover;
        self.hover = h;
        changed
    }

    pub fn body(&self, w: i32, h: i32) -> Rect {
        Rect::new(1, self.title_h, w - 2, h - self.title_h - 1)
    }

    pub fn draw(&self, cv: &mut Canvas, ui: &mut Ui) {
        let pal = ui.pal;
        let (w, h) = (cv.w, cv.h);
        cv.fill_rect(Rect::new(0, 0, w, h), pal.border);
        cv.fill_rect(Rect::new(1, 1, w - 2, h - 2), pal.surface);
        let bar = Rect::new(1, 1, w - 2, self.title_h - 1);
        cv.fill_rect(bar, if self.focused { pal.surface_hover } else { pal.panel });
        let tr = Rect::new(14, 1, w - 28 - 2 * (self.title_h + 8), self.title_h - 1);
        let color = if self.focused { pal.text } else { pal.text2 };
        let size = ui.sizes.normal;
        ui.label(cv, tr, &self.title, size, true, color, Align::Left);
        let close = self.button_rect(w, 0);
        let min = self.button_rect(w, 1);
        if self.hover == Some(ChromeHit::Close) {
            cv.fill_circle(close.center_x(), close.center_y(), close.w / 2, pal.error);
        }
        if self.hover == Some(ChromeHit::Minimize) {
            cv.fill_circle(min.center_x(), min.center_y(), min.w / 2, pal.border);
        }
        let d = close.w / 5;
        let (cx, cy) = (close.center_x(), close.center_y());
        let xc = if self.hover == Some(ChromeHit::Close) { pal.accent_text } else { color };
        cv.line(cx - d, cy - d, cx + d, cy + d, 2, xc);
        cv.line(cx - d, cy + d, cx + d, cy - d, 2, xc);
        cv.fill_rect(Rect::new(min.center_x() - d - 1, min.center_y() + d, 2 * d + 3, 2), color);
    }
}
