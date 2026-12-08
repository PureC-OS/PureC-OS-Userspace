use crate::canvas::Canvas;
use crate::color::Color;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use fontdue::{Font, FontSettings};

struct Glyph {
    xmin: i32,
    ymin: i32,
    w: i32,
    h: i32,
    advance: f32,
    cov: Vec<u8>,
}

pub struct Fonts {
    regular: Option<Font>,
    bold: Option<Font>,
    cache: BTreeMap<(char, u32, bool), Glyph>,
    lut: [u8; 256],
}

fn size_key(size: f32) -> u32 {
    (size * 4.0 + 0.5) as u32
}

impl Fonts {
    pub fn new(regular: Option<Vec<u8>>, bold: Option<Vec<u8>>) -> Fonts {
        let load = |data: Vec<u8>| Font::from_bytes(data, FontSettings::default()).ok();
        let regular = regular.and_then(load);
        let bold = bold.and_then(load);
        let mut lut = [0u8; 256];
        for (i, v) in lut.iter_mut().enumerate() {
            let c = i as f32 / 255.0;
            *v = (libm::powf(c, 0.8) * 255.0 + 0.5) as u8;
        }
        Fonts { regular, bold, cache: BTreeMap::new(), lut }
    }

    pub fn is_loaded(&self) -> bool {
        self.regular.is_some()
    }

    fn font(&self, bold: bool) -> Option<&Font> {
        if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        }
    }

    fn glyph(&mut self, ch: char, size: f32, bold: bool) -> Option<&Glyph> {
        let key = (ch, size_key(size), bold);
        if !self.cache.contains_key(&key) {
            let font = self.font(bold)?;
            let (m, cov) = font.rasterize(ch, size);
            let g = Glyph {
                xmin: m.xmin,
                ymin: m.ymin,
                w: m.width as i32,
                h: m.height as i32,
                advance: m.advance_width,
                cov,
            };
            if self.cache.len() > 4096 {
                self.cache.clear();
            }
            self.cache.insert(key, g);
        }
        self.cache.get(&key)
    }

    pub fn ascent(&self, size: f32, bold: bool) -> i32 {
        self.font(bold)
            .and_then(|f| f.horizontal_line_metrics(size))
            .map_or((size * 0.8) as i32, |m| libm::roundf(m.ascent) as i32)
    }

    pub fn line_height(&self, size: f32, bold: bool) -> i32 {
        self.font(bold)
            .and_then(|f| f.horizontal_line_metrics(size))
            .map_or((size * 1.25) as i32, |m| libm::ceilf(m.ascent - m.descent + m.line_gap) as i32)
    }

    fn advance_of(&mut self, prev: Option<char>, ch: char, size: f32, bold: bool) -> f32 {
        let kern = match (prev, self.font(bold)) {
            (Some(p), Some(f)) => f.horizontal_kern(p, ch, size).unwrap_or(0.0),
            _ => 0.0,
        };
        self.glyph(ch, size, bold).map_or(size * 0.5, |g| g.advance) + kern
    }

    pub fn measure(&mut self, text: &str, size: f32, bold: bool) -> i32 {
        let mut x = 0.0f32;
        let mut prev = None;
        for ch in text.chars() {
            x += self.advance_of(prev, ch, size, bold);
            prev = Some(ch);
        }
        libm::ceilf(x) as i32
    }

    pub fn prefix_widths(&mut self, text: &str, size: f32, bold: bool) -> Vec<i32> {
        let mut out = Vec::with_capacity(text.chars().count() + 1);
        let mut x = 0.0f32;
        let mut prev = None;
        out.push(0);
        for ch in text.chars() {
            x += self.advance_of(prev, ch, size, bold);
            prev = Some(ch);
            out.push(libm::roundf(x) as i32);
        }
        out
    }

    pub fn draw(&mut self, canvas: &mut Canvas, x: i32, y: i32, text: &str, size: f32, bold: bool, color: Color) {
        let base = y + self.ascent(size, bold);
        let mut pen = x as f32;
        let mut prev = None;
        let lut = self.lut;
        for ch in text.chars() {
            let adv = self.advance_of(prev, ch, size, bold);
            prev = Some(ch);
            let px = libm::roundf(pen) as i32;
            if let Some(g) = self.glyph(ch, size, bold) {
                if g.w > 0 && g.h > 0 {
                    let gx = px + g.xmin;
                    let gy = base - g.ymin - g.h;
                    canvas.glyph(gx, gy, g.w, g.h, &g.cov, &lut, color);
                }
            }
            pen += adv;
        }
    }

    pub fn ellipsize(&mut self, text: &str, size: f32, bold: bool, max_w: i32) -> String {
        if self.measure(text, size, bold) <= max_w {
            return text.into();
        }
        let dots = self.measure("...", size, bold);
        let widths = self.prefix_widths(text, size, bold);
        let mut keep = 0;
        for (i, w) in widths.iter().enumerate() {
            if *w + dots <= max_w {
                keep = i;
            } else {
                break;
            }
        }
        let mut out: String = text.chars().take(keep).collect();
        out.push_str("...");
        out
    }
}
