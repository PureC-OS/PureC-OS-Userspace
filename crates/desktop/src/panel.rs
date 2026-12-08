use crate::env::Env;
use crate::glyphs;
use crate::netstate::LinkKind;
use crate::tray::{self, Tray};
use alloc::string::String;
use alloc::vec::Vec;
use gfx::{mix, with_alpha, Rect};
use ui::{Align, Input, Win};
use vb::{TASK_FOCUSED, TASK_MINIMIZED};

pub struct Task {
    pub id: u32,
    pub flags: u32,
    pub title: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Start,
    Task(u32),
    Network,
    Volume,
    Battery,
    Clock,
}

pub enum PanelAction {
    None,
    Start,
    Network,
    Volume,
    Clock,
    Activate(u32),
    Minimize(u32),
}

pub struct Panel {
    pub win: Win,
    pub tasks: Vec<Task>,
    hover: Option<Slot>,
    rects: Vec<(Slot, Rect)>,
    pub height: i32,
    pub at_top: bool,
}

impl Panel {
    pub fn new(win: Win, height: i32, at_top: bool) -> Panel {
        Panel { win, tasks: Vec::new(), hover: None, rects: Vec::new(), height, at_top }
    }

    pub fn task_update(&mut self, id: u32, flags: u32, title: &str) {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(t) => {
                t.flags = flags;
                t.title = title.into();
            }
            None => self.tasks.push(Task { id, flags, title: title.into() }),
        }
        self.win.invalidate_all();
    }

    pub fn task_gone(&mut self, id: u32) {
        self.tasks.retain(|t| t.id != id);
        self.win.invalidate_all();
    }

    pub fn invalidate(&mut self) {
        self.win.invalidate_all();
    }

    pub fn slot_rect(&self, slot: Slot) -> Option<Rect> {
        self.rects.iter().find(|(s, _)| *s == slot).map(|(_, r)| *r)
    }

    fn battery_width(env: &mut Env, present: bool) -> i32 {
        if !present {
            return 0;
        }
        let size = env.ui.sizes.small;
        env.ui.px(26) + env.ui.px(6) + env.ui.text_width("100%", size, false) + env.ui.px(12)
    }

    fn layout(&mut self, env: &mut Env, tray: &Tray) {
        let ph = self.height;
        let (w, _) = self.win.size();
        let m = env.ui.px(5);
        let slot_h = ph - 2 * m;
        self.rects.clear();
        self.rects.push((Slot::Start, Rect::new(m, m, slot_h + env.ui.px(8), slot_h)));
        let mut x = w - m;
        let size = env.cfg.fonts.clock_size * env.ui.scale;
        let time_text = tray::format_time(&tray.now, env.cfg.clock.format == "12h", env.cfg.clock.seconds);
        let clock_w = env.ui.text_width(&time_text, size, true).max(env.ui.text_width("00:00", size, true)) + env.ui.px(24);
        x -= clock_w;
        self.rects.push((Slot::Clock, Rect::new(x, m, clock_w, slot_h)));
        let bw = Self::battery_width(env, tray.battery.is_some());
        if bw > 0 {
            x -= bw;
            self.rects.push((Slot::Battery, Rect::new(x, m, bw, slot_h)));
        }
        let sw = slot_h + env.ui.px(4);
        x -= sw;
        self.rects.push((Slot::Volume, Rect::new(x, m, sw, slot_h)));
        x -= sw;
        self.rects.push((Slot::Network, Rect::new(x, m, sw, slot_h)));
        let left = self.rects[0].1.right() + env.ui.px(10);
        let avail = (x - env.ui.px(10) - left).max(0);
        let n = self.tasks.len() as i32;
        if n > 0 {
            let gap = env.ui.px(4);
            let each = ((avail - gap * (n - 1)) / n).clamp(slot_h, env.ui.px(190));
            let mut tx = left;
            for t in &self.tasks {
                self.rects.push((Slot::Task(t.id), Rect::new(tx, m, each, slot_h)));
                tx += each + gap;
            }
        }
    }

    fn slot_at(&self, x: i32, y: i32) -> Option<Slot> {
        self.rects.iter().find(|(_, r)| r.contains(x, y)).map(|(s, _)| *s)
    }

    pub fn handle(&mut self, input: &Input) -> PanelAction {
        match input {
            Input::Leave => {
                if self.hover.take().is_some() {
                    self.win.invalidate_all();
                }
                PanelAction::None
            }
            Input::Pointer(p) => {
                let slot = self.slot_at(p.x, p.y);
                if slot != self.hover {
                    self.hover = slot;
                    self.win.invalidate_all();
                }
                if !p.pressed() {
                    return PanelAction::None;
                }
                match slot {
                    Some(Slot::Start) => PanelAction::Start,
                    Some(Slot::Network) => PanelAction::Network,
                    Some(Slot::Volume) => PanelAction::Volume,
                    Some(Slot::Clock) => PanelAction::Clock,
                    Some(Slot::Task(id)) => match self.tasks.iter().find(|t| t.id == id) {
                        Some(t) if t.flags & TASK_FOCUSED != 0 && t.flags & TASK_MINIMIZED == 0 => PanelAction::Minimize(id),
                        Some(_) => PanelAction::Activate(id),
                        None => PanelAction::None,
                    },
                    _ => PanelAction::None,
                }
            }
            _ => PanelAction::None,
        }
    }

    pub fn paint(&mut self, env: &mut Env, tray: &Tray, active_start: bool, active_net: bool, active_vol: bool) {
        if !self.win.is_dirty() {
            return;
        }
        self.layout(env, tray);
        self.win.invalidate_all();
        self.win.begin();
        let mut cv = core::mem::replace(&mut self.win.cv, ui::Canvas::new(1, 1));
        let pal = env.ui.pal;
        let (w, h) = (cv.w, cv.h);
        cv.fill_rect(Rect::new(0, 0, w, h), pal.panel);
        let edge = if self.at_top { h - 1 } else { 0 };
        cv.hline(0, edge, w, pal.border);
        let rects = self.rects.clone();
        for (slot, r) in rects {
            let hot = self.hover == Some(slot);
            match slot {
                Slot::Start => {
                    let bg = if active_start || hot { mix(pal.accent, 0xFFFFFFFF, 40) } else { pal.accent };
                    cv.fill_rrect(r, pal.radius, bg);
                    let isz = (r.h - env.ui.px(10)).max(8);
                    let ir = Rect::new(r.center_x() - isz / 2, r.center_y() - isz / 2, isz, isz);
                    env.ui.icon(&mut cv, "start", ir, pal.accent_text);
                }
                Slot::Task(id) => {
                    let Some(t) = self.tasks.iter().find(|t| t.id == id) else {
                        continue;
                    };
                    let focused = t.flags & TASK_FOCUSED != 0;
                    let minimized = t.flags & TASK_MINIMIZED != 0;
                    let bg = if focused { with_alpha(pal.accent, 70) } else if hot { pal.surface_hover } else { with_alpha(pal.surface_hover, 120) };
                    cv.fill_rrect(r, pal.radius, bg);
                    let color = if minimized { pal.text2 } else { pal.text };
                    let size = env.ui.sizes.normal;
                    let tr = r.inset_xy(env.ui.px(10), 0);
                    env.ui.label(&mut cv, tr, &t.title, size, false, color, Align::Left);
                    if focused {
                        let bar_w = r.w / 3;
                        cv.fill_rrect(Rect::new(r.center_x() - bar_w / 2, r.bottom() - env.ui.px(4), bar_w, env.ui.px(3)), 2, pal.accent);
                    } else if !minimized {
                        cv.fill_rrect(Rect::new(r.center_x() - env.ui.px(4), r.bottom() - env.ui.px(4), env.ui.px(8), env.ui.px(3)), 2, pal.text2);
                    }
                }
                Slot::Network | Slot::Volume => {
                    let active = if slot == Slot::Network { active_net } else { active_vol };
                    if hot || active {
                        cv.fill_rrect(r, pal.radius, pal.surface_hover);
                    }
                    let isz = env.ui.px(22);
                    let ir = Rect::new(r.center_x() - isz / 2, r.center_y() - isz / 2, isz, isz);
                    if slot == Slot::Network {
                        let kind: LinkKind = tray.net.kind();
                        let color = if kind == LinkKind::None || kind == LinkKind::WifiOff { pal.text2 } else { pal.text };
                        if !env.ui.icon(&mut cv, kind.icon(), ir, color) {
                            cv.fill_rrect(ir.inset(isz / 4), 2, color);
                        }
                    } else {
                        glyphs::speaker(&mut cv, r.center_x(), r.center_y(), isz, tray.volume, tray.muted, if tray.muted { pal.text2 } else { pal.text });
                    }
                }
                Slot::Battery => {
                    let Some(b) = tray.battery else {
                        continue;
                    };
                    let bw = env.ui.px(22);
                    let bh = env.ui.px(11);
                    let fill = if b.charging { pal.success } else if b.percent <= 15 { pal.error } else if b.percent <= 30 { pal.warning } else { pal.text };
                    let bx = r.x + env.ui.px(6);
                    glyphs::battery(&mut cv, bx, r.center_y(), bw, bh, b.percent, fill, pal.text2);
                    let tr = Rect::new(bx + bw + env.ui.px(8), r.y, r.right() - bx - bw - env.ui.px(8), r.h);
                    let size = env.ui.sizes.small;
                    env.ui.label(&mut cv, tr, &alloc::format!("{}%", b.percent), size, false, pal.text, Align::Left);
                }
                Slot::Clock => {
                    if hot {
                        cv.fill_rrect(r, pal.radius, pal.surface_hover);
                    }
                    let size = env.cfg.fonts.clock_size * env.ui.scale;
                    let small = env.ui.sizes.small;
                    let time_text = tray::format_time(&tray.now, env.cfg.clock.format == "12h", env.cfg.clock.seconds);
                    let date = tray::format_date(&tray.now);
                    if env.cfg.clock.show_date && !date.is_empty() {
                        let l1 = env.ui.fonts.line_height(size, true);
                        let l2 = env.ui.fonts.line_height(small, false);
                        let top = r.y + (r.h - l1 - l2) / 2;
                        env.ui.label(&mut cv, Rect::new(r.x, top, r.w, l1), &time_text, size, true, pal.text, Align::Center);
                        env.ui.label(&mut cv, Rect::new(r.x, top + l1, r.w, l2), &date, small, false, pal.text2, Align::Center);
                    } else {
                        env.ui.label(&mut cv, r, &time_text, size, true, pal.text, Align::Center);
                    }
                }
            }
        }
        self.win.cv = cv;
        self.win.present();
    }
}
