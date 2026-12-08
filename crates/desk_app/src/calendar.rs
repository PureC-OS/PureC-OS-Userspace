use crate::view::AppView;
use alloc::format;
use alloc::vec::Vec;
use gfx::{with_alpha, Rect};
use purec::time::{self, days_in_month, weekday_of};
use ui::{Align, Button, ButtonStyle, Canvas, Input, Special, Ui};

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

pub struct CalendarView {
    year: i32,
    month: u32,
    today: Option<(i32, u32, u32)>,
    prev: Button,
    next: Button,
    today_btn: Button,
    cells: Vec<(Rect, u32)>,
    hover: Option<u32>,
}

impl CalendarView {
    pub fn new() -> CalendarView {
        let now = time::local_now();
        let (y, m) = now.map_or((2026, 1), |t| (t.year, t.month));
        CalendarView {
            year: y,
            month: m,
            today: now.map(|t| (t.year, t.month, t.day)),
            prev: Button::icon("refresh", ButtonStyle::Flat),
            next: Button::new(">", ButtonStyle::Flat),
            today_btn: Button::new("Today", ButtonStyle::Normal),
            cells: Vec::new(),
            hover: None,
        }
    }

    fn shift(&mut self, months: i32) {
        let total = self.year * 12 + self.month as i32 - 1 + months;
        self.year = total.div_euclid(12);
        self.month = (total.rem_euclid(12) + 1) as u32;
    }
}

impl AppView for CalendarView {
    fn title(&self) -> &str {
        "Calendar"
    }

    fn size(&self, ui: &Ui) -> (i32, i32) {
        (ui.px(364), ui.px(400))
    }

    fn paint(&mut self, ui: &mut Ui, cv: &mut Canvas, body: Rect) {
        let pal = ui.pal;
        let pad = ui.px(14);
        let mut head = Rect::new(body.x + pad, body.y + pad, body.w - 2 * pad, ui.px(36));
        self.prev.text = "<".into();
        self.prev.icon = None;
        self.prev.rect = Rect::new(head.x, head.y, ui.px(36), head.h);
        self.next.rect = Rect::new(head.right() - ui.px(36), head.y, ui.px(36), head.h);
        head.x += ui.px(40);
        head.w -= ui.px(80);
        let ts = ui.sizes.title;
        ui.label(cv, head, &format!("{} {}", MONTHS[(self.month as usize + 11) % 12], self.year), ts, true, pal.text, Align::Center);
        self.prev.draw(cv, ui);
        self.next.draw(cv, ui);
        let grid_top = head.bottom() + ui.px(12);
        let cw = (body.w - 2 * pad) / 7;
        let ch = ui.px(38);
        let small = ui.sizes.small;
        for (i, d) in DAYS.iter().enumerate() {
            ui.label(cv, Rect::new(body.x + pad + i as i32 * cw, grid_top, cw, ui.px(22)), d, small, true, if i >= 5 { pal.error } else { pal.text2 }, Align::Center);
        }
        let first = (weekday_of(self.year, self.month, 1) + 6) % 7;
        let n = days_in_month(self.year, self.month);
        self.cells.clear();
        let normal = ui.sizes.normal;
        for day in 1..=n {
            let idx = first + day - 1;
            let (col, row) = (idx % 7, idx / 7);
            let r = Rect::new(body.x + pad + col as i32 * cw, grid_top + ui.px(26) + row as i32 * ch, cw, ch).inset(2);
            self.cells.push((r, day));
            let is_today = self.today == Some((self.year, self.month, day));
            if is_today {
                cv.fill_rrect(r, pal.radius, pal.accent);
            } else if self.hover == Some(day) {
                cv.fill_rrect(r, pal.radius, pal.surface_hover);
            }
            let color = if is_today { pal.accent_text } else if col >= 5 { with_alpha(pal.error, 230) } else { pal.text };
            ui.label(cv, r, &format!("{}", day), normal, is_today, color, Align::Center);
        }
        self.today_btn.rect = Rect::new(body.center_x() - ui.px(50), body.bottom() - pad - ui.px(34), ui.px(100), ui.px(34));
        self.today_btn.draw(cv, ui);
    }

    fn handle(&mut self, _ui: &mut Ui, input: &Input, _body: Rect) -> bool {
        match input {
            Input::Key(k) => {
                match k.special {
                    Special::Left | Special::Up => self.shift(-1),
                    Special::Right | Special::Down => self.shift(1),
                    Special::PageUp => self.shift(-12),
                    Special::PageDown => self.shift(12),
                    _ => return false,
                }
                true
            }
            Input::Pointer(p) => {
                let hover = self.cells.iter().find(|(r, _)| r.contains(p.x, p.y)).map(|(_, d)| *d);
                let mut changed = hover != self.hover;
                self.hover = hover;
                if self.prev.handle(input) {
                    self.shift(-1);
                    changed = true;
                }
                if self.next.handle(input) {
                    self.shift(1);
                    changed = true;
                }
                if self.today_btn.handle(input) {
                    if let Some((y, m, _)) = self.today {
                        self.year = y;
                        self.month = m;
                    }
                    changed = true;
                }
                changed || p.wheel != 0 && {
                    self.shift(p.wheel.signum());
                    true
                }
            }
            Input::Leave => {
                self.hover = None;
                true
            }
        }
    }

    fn tick(&mut self, _ui: &mut Ui) -> bool {
        let now = time::local_now().map(|t| (t.year, t.month, t.day));
        if now != self.today {
            self.today = now;
            return true;
        }
        false
    }
}
