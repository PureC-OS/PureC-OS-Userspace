use crate::color::{blend, Color};
use crate::geom::Rect;
use crate::image::{Image, Mask};
use alloc::vec;
use alloc::vec::Vec;

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub pixels: Vec<u32>,
    clip: Rect,
}

fn coverage(px: i32, py: i32, r: Rect, radius: i32) -> u32 {
    if radius <= 0 || !r.contains(px, py) {
        return if r.contains(px, py) { 255 } else { 0 };
    }
    let dx = if px < r.x + radius {
        r.x + radius - px
    } else if px >= r.right() - radius {
        px - (r.right() - radius - 1)
    } else {
        0
    };
    let dy = if py < r.y + radius {
        r.y + radius - py
    } else if py >= r.bottom() - radius {
        py - (r.bottom() - radius - 1)
    } else {
        0
    };
    if dx == 0 || dy == 0 {
        return 255;
    }
    let fx = dx as f32 - 0.5;
    let fy = dy as f32 - 0.5;
    let d = libm::sqrtf(fx * fx + fy * fy);
    let c = radius as f32 - d + 0.5;
    if c >= 1.0 {
        255
    } else if c <= 0.0 {
        0
    } else {
        (c * 255.0) as u32
    }
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        let (w, h) = (w.max(1), h.max(1));
        Canvas { w, h, pixels: vec![0; (w * h) as usize], clip: Rect::new(0, 0, w, h) }
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.w, self.h)
    }

    pub fn clip(&self) -> Rect {
        self.clip
    }

    pub fn set_clip(&mut self, r: Rect) {
        self.clip = r.intersect(&self.bounds());
    }

    pub fn reset_clip(&mut self) {
        self.clip = self.bounds();
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, color: Color, cov: u32) {
        if !self.clip.contains(x, y) {
            return;
        }
        let i = (y * self.w + x) as usize;
        self.pixels[i] = blend(self.pixels[i], color, cov);
    }

    pub fn fill_rect(&mut self, r: Rect, color: Color) {
        let r = r.intersect(&self.clip);
        if r.is_empty() {
            return;
        }
        let opaque = color >> 24 == 255;
        for y in r.y..r.bottom() {
            let row = (y * self.w) as usize;
            let span = &mut self.pixels[row + r.x as usize..row + r.right() as usize];
            if opaque {
                span.fill(color & 0x00FF_FFFF);
            } else {
                for p in span {
                    *p = blend(*p, color, 255);
                }
            }
        }
    }

    pub fn fill_rrect(&mut self, r: Rect, radius: i32, color: Color) {
        let radius = radius.min(r.w / 2).min(r.h / 2).max(0);
        if radius == 0 {
            return self.fill_rect(r, color);
        }
        let vis = r.intersect(&self.clip);
        for y in vis.y..vis.bottom() {
            let corner_row = y < r.y + radius || y >= r.bottom() - radius;
            if !corner_row {
                self.fill_rect(Rect::new(vis.x, y, vis.w, 1), color);
                continue;
            }
            for x in vis.x..vis.right() {
                let c = coverage(x, y, r, radius);
                if c > 0 {
                    self.put(x, y, color, c);
                }
            }
        }
    }

    pub fn stroke_rrect(&mut self, r: Rect, radius: i32, thickness: i32, color: Color) {
        let radius = radius.min(r.w / 2).min(r.h / 2).max(0);
        let inner = r.inset(thickness);
        let inner_radius = (radius - thickness).max(0);
        let vis = r.intersect(&self.clip);
        for y in vis.y..vis.bottom() {
            let band = y < r.y + thickness + radius || y >= r.bottom() - thickness - radius;
            let mut x = vis.x;
            while x < vis.right() {
                if !band && x >= r.x + thickness + radius && x < r.right() - thickness - radius {
                    x = r.right() - thickness - radius;
                    continue;
                }
                let outer = coverage(x, y, r, radius);
                let inn = if inner.is_empty() { 0 } else { coverage(x, y, inner, inner_radius) };
                let c = outer.saturating_sub(inn);
                if c > 0 {
                    self.put(x, y, color, c);
                }
                x += 1;
            }
        }
    }

    pub fn shadow(&mut self, r: Rect, radius: i32, spread: i32, color: Color) {
        let base = color >> 24;
        for i in (1..=spread).rev() {
            let falloff = (spread - i + 1) as u32;
            let a = base * falloff * falloff / (spread * spread).max(1) as u32 / 3;
            let c = (a.min(255) << 24) | (color & 0x00FF_FFFF);
            let rr = Rect::new(r.x - i, r.y - i + spread / 3, r.w + 2 * i, r.h + 2 * i);
            self.fill_rrect(rr, radius + i, c);
        }
    }

    pub fn hline(&mut self, x: i32, y: i32, w: i32, color: Color) {
        self.fill_rect(Rect::new(x, y, w, 1), color);
    }

    pub fn vline(&mut self, x: i32, y: i32, h: i32, color: Color) {
        self.fill_rect(Rect::new(x, y, 1, h), color);
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Color) {
        self.fill_rrect(Rect::new(cx - radius, cy - radius, radius * 2, radius * 2), radius, color);
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thickness: i32, color: Color) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            let x = x0 + (x1 - x0) * i / steps;
            let y = y0 + (y1 - y0) * i / steps;
            self.fill_rect(Rect::new(x - thickness / 2, y - thickness / 2, thickness, thickness), color);
        }
    }

    pub fn draw_mask(&mut self, mask: &Mask, dst: Rect, color: Color) {
        if dst.w <= 0 || dst.h <= 0 {
            return;
        }
        let vis = dst.intersect(&self.clip);
        for y in vis.y..vis.bottom() {
            for x in vis.x..vis.right() {
                let cov = mask.coverage(dst.w as usize, dst.h as usize, (x - dst.x) as usize, (y - dst.y) as usize);
                if cov > 0 {
                    self.put(x, y, color, cov);
                }
            }
        }
    }

    pub fn draw_image(&mut self, img: &Image, x: i32, y: i32) {
        let dst = Rect::new(x, y, img.w as i32, img.h as i32);
        let vis = dst.intersect(&self.clip);
        for py in vis.y..vis.bottom() {
            for px in vis.x..vis.right() {
                let p = img.pixels[(py - y) as usize * img.w + (px - x) as usize];
                let i = (py * self.w + px) as usize;
                self.pixels[i] = blend(self.pixels[i], p, 255);
            }
        }
    }

    pub fn glyph(&mut self, x: i32, y: i32, w: i32, h: i32, cov: &[u8], lut: &[u8; 256], color: Color) {
        let dst = Rect::new(x, y, w, h);
        let vis = dst.intersect(&self.clip);
        for py in vis.y..vis.bottom() {
            for px in vis.x..vis.right() {
                let c = cov[(py - y) as usize * w as usize + (px - x) as usize];
                if c > 0 {
                    let i = (py * self.w + px) as usize;
                    self.pixels[i] = blend(self.pixels[i], color, lut[c as usize] as u32);
                }
            }
        }
    }

    pub fn copy_out(&self, dst: *mut u32, dst_w: i32, dst_h: i32, r: Rect) {
        let r = r.intersect(&self.bounds()).intersect(&Rect::new(0, 0, dst_w, dst_h));
        if r.is_empty() || dst.is_null() {
            return;
        }
        for y in r.y..r.bottom() {
            let src = &self.pixels[(y * self.w + r.x) as usize..(y * self.w + r.right()) as usize];
            unsafe {
                core::ptr::copy_nonoverlapping(src.as_ptr(), dst.add((y * dst_w + r.x) as usize), src.len());
            }
        }
    }
}
