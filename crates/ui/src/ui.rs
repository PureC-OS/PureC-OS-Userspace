use crate::icons::IconCache;
use config::Palette;
use gfx::{Canvas, Color, Fonts, Rect};

#[derive(Clone, Copy)]
pub struct Sizes {
    pub small: f32,
    pub normal: f32,
    pub title: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Ui {
    pub pal: Palette,
    pub fonts: Fonts,
    pub sizes: Sizes,
    pub icons: IconCache,
    pub scale: f32,
    pub now_ms: u64,
}

impl Ui {
    pub fn px(&self, v: i32) -> i32 {
        libm_round(v as f32 * self.scale)
    }

    pub fn text_width(&mut self, text: &str, size: f32, bold: bool) -> i32 {
        self.fonts.measure(text, size, bold)
    }

    pub fn line_height(&self, size: f32) -> i32 {
        self.fonts.line_height(size, false)
    }

    pub fn text(&mut self, cv: &mut Canvas, x: i32, y: i32, text: &str, size: f32, bold: bool, color: Color) {
        self.fonts.draw(cv, x, y, text, size, bold, color);
    }

    pub fn label(&mut self, cv: &mut Canvas, r: Rect, text: &str, size: f32, bold: bool, color: Color, align: Align) {
        let shown = self.fonts.ellipsize(text, size, bold, r.w);
        let w = self.fonts.measure(&shown, size, bold);
        let h = self.fonts.line_height(size, bold);
        let x = match align {
            Align::Left => r.x,
            Align::Center => r.x + (r.w - w) / 2,
            Align::Right => r.right() - w,
        };
        let y = r.y + (r.h - h) / 2;
        let saved = cv.clip();
        cv.set_clip(r.intersect(&saved));
        self.fonts.draw(cv, x, y, &shown, size, bold, color);
        cv.set_clip(saved);
    }

    pub fn icon(&mut self, cv: &mut Canvas, name: &str, r: Rect, color: Color) -> bool {
        match self.icons.get(name) {
            Some(mask) => {
                cv.draw_mask(mask, r, color);
                true
            }
            None => false,
        }
    }
}

fn libm_round(v: f32) -> i32 {
    if v >= 0.0 {
        (v + 0.5) as i32
    } else {
        (v - 0.5) as i32
    }
}
