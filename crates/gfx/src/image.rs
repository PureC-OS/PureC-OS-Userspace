use crate::color::Color;
use alloc::vec;
use alloc::vec::Vec;

pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

impl Mask {
    pub fn from_icn(bytes: &[u8]) -> Option<Mask> {
        if bytes.len() < 8 || &bytes[..4] != b"PCIC" {
            return None;
        }
        let w = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let h = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
        if w == 0 || h == 0 || bytes.len() < 8 + w * h {
            return None;
        }
        Some(Mask { w, h, data: bytes[8..8 + w * h].to_vec() })
    }

    pub fn coverage(&self, dw: usize, dh: usize, dx: usize, dy: usize) -> u32 {
        let x0 = dx * self.w / dw;
        let x1 = (((dx + 1) * self.w).div_ceil(dw)).max(x0 + 1).min(self.w);
        let y0 = dy * self.h / dh;
        let y1 = (((dy + 1) * self.h).div_ceil(dh)).max(y0 + 1).min(self.h);
        let mut sum = 0u32;
        for y in y0..y1 {
            for x in x0..x1 {
                sum += self.data[y * self.w + x] as u32;
            }
        }
        sum / ((x1 - x0) * (y1 - y0)) as u32
    }
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<Color>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WallpaperMode {
    Cover,
    Fit,
    Stretch,
    Center,
}

impl WallpaperMode {
    pub fn parse(text: &str) -> WallpaperMode {
        match text {
            "fit" => WallpaperMode::Fit,
            "stretch" => WallpaperMode::Stretch,
            "center" => WallpaperMode::Center,
            _ => WallpaperMode::Cover,
        }
    }
}

impl Image {
    pub fn from_png(data: &[u8]) -> Option<Image> {
        crate::png::decode(data)
    }

    pub fn resized(&self, nw: usize, nh: usize) -> Image {
        let mut out = vec![0u32; nw * nh];
        if self.w == 0 || self.h == 0 || nw == 0 || nh == 0 {
            return Image { w: nw, h: nh, pixels: out };
        }
        let down_x = self.w > nw * 2;
        let down_y = self.h > nh * 2;
        for y in 0..nh {
            let fy = ((y * 2 + 1) * self.h * 64 / nh) as i64 - 64;
            let sy0 = (fy.max(0) >> 7) as usize;
            let wy = (fy.max(0) & 127) as u32;
            let sy1 = (sy0 + 1).min(self.h - 1);
            let sy0 = sy0.min(self.h - 1);
            for x in 0..nw {
                let fx = ((x * 2 + 1) * self.w * 64 / nw) as i64 - 64;
                let sx0 = (fx.max(0) >> 7) as usize;
                let wx = (fx.max(0) & 127) as u32;
                let sx1 = (sx0 + 1).min(self.w - 1);
                let sx0 = sx0.min(self.w - 1);
                out[y * nw + x] = if down_x || down_y {
                    self.box_sample(x, y, nw, nh)
                } else {
                    let p00 = self.pixels[sy0 * self.w + sx0];
                    let p10 = self.pixels[sy0 * self.w + sx1];
                    let p01 = self.pixels[sy1 * self.w + sx0];
                    let p11 = self.pixels[sy1 * self.w + sx1];
                    let mut res = 0u32;
                    for shift in [0u32, 8, 16] {
                        let c = |p: u32| (p >> shift) & 255;
                        let top = c(p00) * (128 - wx) + c(p10) * wx;
                        let bot = c(p01) * (128 - wx) + c(p11) * wx;
                        let v = (top * (128 - wy) + bot * wy) >> 14;
                        res |= v.min(255) << shift;
                    }
                    res | 0xFF00_0000
                };
            }
        }
        Image { w: nw, h: nh, pixels: out }
    }

    fn box_sample(&self, dx: usize, dy: usize, dw: usize, dh: usize) -> u32 {
        let x0 = dx * self.w / dw;
        let x1 = ((dx + 1) * self.w / dw).max(x0 + 1).min(self.w);
        let y0 = dy * self.h / dh;
        let y1 = ((dy + 1) * self.h / dh).max(y0 + 1).min(self.h);
        let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = self.pixels[y * self.w + x];
                r += (p >> 16) & 255;
                g += (p >> 8) & 255;
                b += p & 255;
            }
        }
        let n = ((x1 - x0) * (y1 - y0)) as u32;
        0xFF00_0000 | ((r / n) << 16) | ((g / n) << 8) | (b / n)
    }

    pub fn for_screen(&self, sw: usize, sh: usize, mode: WallpaperMode, fill: Color) -> Image {
        let mut out = Image { w: sw, h: sh, pixels: vec![fill | 0xFF00_0000; sw * sh] };
        if self.w == 0 || self.h == 0 || sw == 0 || sh == 0 {
            return out;
        }
        let (tw, th) = match mode {
            WallpaperMode::Stretch => (sw, sh),
            WallpaperMode::Center => (self.w, self.h),
            WallpaperMode::Cover => {
                if self.w * sh > self.h * sw {
                    ((self.w * sh).div_ceil(self.h), sh)
                } else {
                    (sw, (self.h * sw).div_ceil(self.w))
                }
            }
            WallpaperMode::Fit => {
                if self.w * sh > self.h * sw {
                    (sw, (self.h * sw / self.w).max(1))
                } else {
                    ((self.w * sh / self.h).max(1), sh)
                }
            }
        };
        let scaled;
        let src: &Image = if tw == self.w && th == self.h {
            self
        } else {
            scaled = self.resized(tw, th);
            &scaled
        };
        let ox = (sw as i64 - tw as i64) / 2;
        let oy = (sh as i64 - th as i64) / 2;
        for y in 0..sh {
            let sy = y as i64 - oy;
            if sy < 0 || sy >= th as i64 {
                continue;
            }
            for x in 0..sw {
                let sx = x as i64 - ox;
                if sx < 0 || sx >= tw as i64 {
                    continue;
                }
                out.pixels[y * sw + x] = src.pixels[sy as usize * tw + sx as usize] | 0xFF00_0000;
            }
        }
        out
    }
}
