use crate::view::AppView;
use alloc::format;
use alloc::string::String;
use gfx::Rect;
use purec::time::{self, DateTime};
use ui::{Align, Button, ButtonStyle, Canvas, Entry, EntryEvent, Input, Ui};

const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub struct ClockView {
    now: Option<DateTime>,
    entry: Entry,
    set: Button,
    editing: bool,
    edit: Button,
    message: Option<(String, bool)>,
}

impl ClockView {
    pub fn new() -> ClockView {
        ClockView {
            now: time::local_now(),
            entry: Entry::new("YYYY-MM-DD HH:MM:SS"),
            set: Button::new("Set", ButtonStyle::Accent),
            editing: false,
            edit: Button::new("Set time", ButtonStyle::Normal),
            message: None,
        }
    }

    fn apply(&mut self) {
        let t = self.entry.text.trim();
        let parsed = parse(t);
        match parsed {
            Some((y, mo, d, h, mi, s)) => {
                if time::set_local(y, mo, d, h, mi, s) {
                    self.message = Some((String::from("Time updated"), false));
                    self.editing = false;
                    self.entry.focused = false;
                } else {
                    self.message = Some((String::from("The system refused to change the time"), true));
                }
            }
            None => self.message = Some((String::from("Use the format YYYY-MM-DD HH:MM:SS"), true)),
        }
    }
}

fn parse(t: &str) -> Option<(i32, u32, u32, u32, u32, u32)> {
    let (date, clock) = t.split_once(' ')?;
    let mut d = date.split('-');
    let (y, mo, da) = (d.next()?.parse().ok()?, d.next()?.parse().ok()?, d.next()?.parse().ok()?);
    let mut c = clock.split(':');
    let (h, mi, s) = (c.next()?.parse().ok()?, c.next()?.parse().ok()?, c.next().unwrap_or("0").parse().ok()?);
    if !(1..=12).contains(&mo) || da < 1 || da > time::days_in_month(y, mo) || h > 23 || mi > 59 || s > 59 {
        return None;
    }
    Some((y, mo, da, h, mi, s))
}

impl AppView for ClockView {
    fn title(&self) -> &str {
        "Clock"
    }

    fn size(&self, ui: &Ui) -> (i32, i32) {
        (ui.px(340), ui.px(430))
    }

    fn paint(&mut self, ui: &mut Ui, cv: &mut Canvas, body: Rect) {
        let pal = ui.pal;
        let pad = ui.px(16);
        let face_d = ui.px(220).min(body.w - 2 * pad);
        let cx = body.center_x();
        let cy = body.y + pad + face_d / 2;
        let r = face_d / 2;
        cv.fill_circle(cx, cy, r, pal.border);
        cv.fill_circle(cx, cy, r - 2, pal.background);
        for i in 0..60 {
            let a = i as f32 * core::f32::consts::PI / 30.0;
            let (s, c) = (libm::sinf(a), libm::cosf(a));
            let major = i % 5 == 0;
            let len = if major { ui.px(10) } else { ui.px(4) } as f32;
            let r1 = (r - 6) as f32;
            let r0 = r1 - len;
            let th = if major { 2 } else { 1 };
            cv.line(cx + (s * r0) as i32, cy - (c * r0) as i32, cx + (s * r1) as i32, cy - (c * r1) as i32, th, if major { pal.text } else { pal.text2 });
        }
        if let Some(t) = &self.now {
            let sec = t.second as f32;
            let min = t.minute as f32 + sec / 60.0;
            let hour = (t.hour % 12) as f32 + min / 60.0;
            let hand = |cv: &mut Canvas, turn: f32, len: f32, th: i32, color: u32| {
                let a = turn * 2.0 * core::f32::consts::PI;
                cv.line(cx, cy, cx + (libm::sinf(a) * len) as i32, cy - (libm::cosf(a) * len) as i32, th, color);
            };
            hand(cv, hour / 12.0, r as f32 * 0.5, 4, pal.text);
            hand(cv, min / 60.0, r as f32 * 0.75, 3, pal.text);
            hand(cv, sec / 60.0, r as f32 * 0.82, 1, pal.accent);
        }
        cv.fill_circle(cx, cy, 4, pal.accent);
        let mut y = cy + r + ui.px(14);
        let big = ui.sizes.title * 1.6;
        let lh = ui.fonts.line_height(big, true);
        let text = match &self.now {
            Some(t) => format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second),
            None => String::from("--:--:--"),
        };
        ui.label(cv, Rect::new(body.x, y, body.w, lh), &text, big, true, pal.text, Align::Center);
        y += lh;
        let normal = ui.sizes.normal;
        let date = match &self.now {
            Some(t) => format!("{}, {} {} {}", WEEKDAYS[t.weekday as usize % 7], t.day, MONTHS[(t.month as usize + 11) % 12], t.year),
            None => String::from("The clock is not set"),
        };
        let dh = ui.fonts.line_height(normal, false);
        ui.label(cv, Rect::new(body.x, y, body.w, dh), &date, normal, false, pal.text2, Align::Center);
        y += dh + ui.px(14);
        let row = Rect::new(body.x + pad, y, body.w - 2 * pad, ui.px(34));
        if self.editing {
            let mut r = row;
            let b = r.w.min(ui.px(64));
            self.set.rect = Rect::new(r.right() - b, r.y, b, r.h);
            r.w -= b + ui.px(8);
            self.entry.rect = r;
            self.entry.draw(cv, ui);
            self.set.draw(cv, ui);
        } else {
            self.edit.rect = Rect::new(row.center_x() - ui.px(60), row.y, ui.px(120), row.h);
            self.edit.draw(cv, ui);
        }
        if let Some((text, err)) = &self.message {
            let small = ui.sizes.small;
            ui.label(cv, Rect::new(body.x + pad, row.bottom() + ui.px(4), body.w - 2 * pad, ui.px(20)), text, small, false, if *err { pal.error } else { pal.success }, Align::Center);
        }
    }

    fn handle(&mut self, ui: &mut Ui, input: &Input, _body: Rect) -> bool {
        if self.editing {
            if let Input::Key(k) = input {
                return match self.entry.handle_key(k, ui.now_ms) {
                    EntryEvent::Submit => {
                        self.apply();
                        true
                    }
                    EntryEvent::Cancel => {
                        self.editing = false;
                        true
                    }
                    _ => true,
                };
            }
            if let Input::Pointer(p) = input {
                self.entry.handle_pointer(ui, p);
            }
            if self.set.handle(input) {
                self.apply();
                return true;
            }
            return matches!(input, Input::Pointer(_));
        }
        if self.edit.handle(input) {
            self.editing = true;
            self.message = None;
            if let Some(t) = &self.now {
                self.entry.set_text(&format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute, t.second));
            }
            self.entry.focus(ui.now_ms);
            return true;
        }
        matches!(input, Input::Pointer(_))
    }

    fn tick(&mut self, _ui: &mut Ui) -> bool {
        let t = time::local_now();
        if t != self.now {
            self.now = t;
            return true;
        }
        self.editing
    }
}
