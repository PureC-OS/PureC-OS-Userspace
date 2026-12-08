use crate::image::Image;
use alloc::vec;
use alloc::vec::Vec;

fn be32(p: &[u8]) -> u32 {
    u32::from_be_bytes([p[0], p[1], p[2], p[3]])
}

fn paeth(a: i32, b: i32, c: i32) -> i32 {
    let p = a + b - c;
    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

pub fn decode(data: &[u8]) -> Option<Image> {
    if data.len() < 33 || &data[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let mut pos = 8;
    let (mut w, mut h, mut depth, mut color, mut interlace) = (0usize, 0usize, 0u8, 0u8, 0u8);
    let mut idat: Vec<u8> = Vec::new();
    let mut palette: Vec<u8> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    while pos + 8 <= data.len() {
        let len = be32(&data[pos..]) as usize;
        let kind = &data[pos + 4..pos + 8];
        let body_start = pos + 8;
        if body_start + len > data.len() {
            return None;
        }
        let body = &data[body_start..body_start + len];
        match kind {
            b"IHDR" if len >= 13 => {
                w = be32(body) as usize;
                h = be32(&body[4..]) as usize;
                depth = body[8];
                color = body[9];
                interlace = body[12];
            }
            b"PLTE" => palette = body.to_vec(),
            b"tRNS" => trns = body.to_vec(),
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        pos = body_start + len + 4;
    }
    if w == 0 || h == 0 || interlace != 0 || w > 16384 || h > 16384 {
        return None;
    }
    let channels = match color {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    if !matches!(depth, 1 | 2 | 4 | 8 | 16) {
        return None;
    }
    let bits = channels * depth as usize;
    let stride = (w * bits).div_ceil(8);
    let bpp = bits.div_ceil(8).max(1);
    let mut raw = miniz_oxide::inflate::decompress_to_vec_zlib(&idat).ok()?;
    drop(idat);
    if raw.len() < (stride + 1) * h {
        return None;
    }
    let mut prev = vec![0u8; stride];
    let mut cur = vec![0u8; stride];
    let mut pixels = vec![0u32; w * h];
    for y in 0..h {
        let line = &mut raw[y * (stride + 1)..(y + 1) * (stride + 1)];
        let filter = line[0];
        cur.copy_from_slice(&line[1..]);
        for i in 0..stride {
            let a = if i >= bpp { cur[i - bpp] as i32 } else { 0 };
            let b = prev[i] as i32;
            let c = if i >= bpp { prev[i - bpp] as i32 } else { 0 };
            let add = match filter {
                0 => 0,
                1 => a,
                2 => b,
                3 => (a + b) / 2,
                4 => paeth(a, b, c),
                _ => return None,
            };
            cur[i] = (cur[i] as i32 + add) as u8;
        }
        for x in 0..w {
            let sample = |idx: usize| -> u32 {
                match depth {
                    8 => cur[idx] as u32,
                    16 => cur[idx * 2] as u32,
                    d => {
                        let per = 8 / d as usize;
                        let byte = cur[idx / per];
                        let shift = 8 - d as usize * (idx % per + 1);
                        let v = ((byte >> shift) & ((1u8 << d) - 1)) as u32;
                        if color == 3 {
                            v
                        } else {
                            v * 255 / ((1u32 << d) - 1)
                        }
                    }
                }
            };
            let (r, g, b, a) = match color {
                0 => {
                    let v = sample(x);
                    (v, v, v, 255)
                }
                2 => (sample(x * 3), sample(x * 3 + 1), sample(x * 3 + 2), 255),
                3 => {
                    let i = sample(x) as usize;
                    let p = palette.get(i * 3..i * 3 + 3)?;
                    (p[0] as u32, p[1] as u32, p[2] as u32, trns.get(i).copied().unwrap_or(255) as u32)
                }
                4 => {
                    let v = sample(x * 2);
                    (v, v, v, sample(x * 2 + 1))
                }
                _ => (sample(x * 4), sample(x * 4 + 1), sample(x * 4 + 2), sample(x * 4 + 3)),
            };
            pixels[y * w + x] = (a << 24) | (r << 16) | (g << 8) | b;
        }
        core::mem::swap(&mut prev, &mut cur);
    }
    Some(Image { w, h, pixels })
}
