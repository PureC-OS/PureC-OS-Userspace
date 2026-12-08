use gfx::{Canvas, Color, Rect};

pub fn speaker(cv: &mut Canvas, cx: i32, cy: i32, size: i32, level: u32, muted: bool, color: Color) {
    let u = (size / 12).max(1);
    let left = cx - 5 * u;
    cv.fill_rect(Rect::new(left, cy - 2 * u, 3 * u, 4 * u), color);
    for i in 0..5 * u {
        let half = 2 * u + i * 3 * u / (5 * u).max(1);
        cv.fill_rect(Rect::new(left + 3 * u + i, cy - half, 1, 2 * half), color);
    }
    if muted {
        let x0 = cx + 3 * u;
        cv.line(x0, cy - 3 * u, x0 + 5 * u, cy + 3 * u, (u + 1).max(2), color);
        cv.line(x0, cy + 3 * u, x0 + 5 * u, cy - 3 * u, (u + 1).max(2), color);
        return;
    }
    let waves = if level == 0 { 0 } else if level < 34 { 1 } else if level < 67 { 2 } else { 3 };
    for w in 1..=waves {
        let r = (3 * w + 1) * u / 1;
        let x = cx + 2 * u + (w - 1) * 2 * u;
        cv.line(x, cy - r / 2, x + u, cy - r / 4, u.max(1), color);
        cv.line(x + u, cy - r / 4, x + u, cy + r / 4, u.max(1), color);
        cv.line(x + u, cy + r / 4, x, cy + r / 2, u.max(1), color);
    }
}

pub fn battery(cv: &mut Canvas, x: i32, cy: i32, w: i32, h: i32, percent: u32, fill: Color, outline: Color) {
    let body = Rect::new(x, cy - h / 2, w, h);
    cv.stroke_rrect(body, 2, 1, outline);
    cv.fill_rect(Rect::new(x + w, cy - h / 4, 2, h / 2), outline);
    let inner = body.inset(2);
    let fw = inner.w * percent.min(100) as i32 / 100;
    if fw > 0 {
        cv.fill_rect(Rect::new(inner.x, inner.y, fw, inner.h), fill);
    }
}

pub fn spinner(cv: &mut Canvas, cx: i32, cy: i32, radius: i32, phase: u32, color: Color) {
    const DX: [i32; 8] = [0, 7, 10, 7, 0, -7, -10, -7];
    const DY: [i32; 8] = [-10, -7, 0, 7, 10, 7, 0, -7];
    for i in 0..8usize {
        let age = (phase as usize + 8 - i) % 8;
        let a = (255 - age as u32 * 30) as u8;
        let x = cx + DX[i] * radius / 10;
        let y = cy + DY[i] * radius / 10;
        cv.fill_circle(x, y, (radius / 6).max(1), gfx::with_alpha(color, a));
    }
}
