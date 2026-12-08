pub type Color = u32;

pub const fn rgb(value: u32) -> Color {
    0xFF00_0000 | (value & 0x00FF_FFFF)
}

pub const fn argb(a: u8, value: u32) -> Color {
    ((a as u32) << 24) | (value & 0x00FF_FFFF)
}

pub fn with_alpha(color: Color, a: u8) -> Color {
    let base = (color >> 24) as u32;
    let alpha = base * a as u32 / 255;
    (alpha << 24) | (color & 0x00FF_FFFF)
}

#[inline]
pub fn blend(dst: u32, src: Color, cov: u32) -> u32 {
    let a = ((src >> 24) * cov + 127) / 255;
    if a == 0 {
        return dst;
    }
    if a >= 255 {
        return src & 0x00FF_FFFF;
    }
    let ia = 255 - a;
    let r = (((src >> 16) & 255) * a + ((dst >> 16) & 255) * ia + 127) / 255;
    let g = (((src >> 8) & 255) * a + ((dst >> 8) & 255) * ia + 127) / 255;
    let b = ((src & 255) * a + (dst & 255) * ia + 127) / 255;
    (r << 16) | (g << 8) | b
}

pub fn mix(a: Color, b: Color, t: u32) -> Color {
    let t = t.min(255);
    let ch = |shift: u32| -> u32 {
        let x = (a >> shift) & 255;
        let y = (b >> shift) & 255;
        (x * (255 - t) + y * t + 127) / 255
    };
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
