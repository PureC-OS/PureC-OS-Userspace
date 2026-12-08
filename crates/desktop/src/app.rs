use crate::desk::{Desk, DeskAction};
use crate::dnd;
use crate::env::Env;
use crate::launch::{self, Launcher};
use crate::menu::StartMenu;
use crate::netui::NetPopup;
use crate::panel::{Panel, PanelAction, Slot};
use crate::popup::{Popup, PopupAction, PopupKind, PowerOp, PopupView};
use crate::tray::Tray;
use crate::volume::VolumePopup;
use alloc::boxed::Box;
use alloc::string::String;
use gfx::Rect;
use ui::{Input, Key, Pointer, Special, Win};
use vb::Event;

const TOGGLE_GUARD_MS: u64 = 300;
const APPEARANCE_MS: u64 = 1000;
const TICK_MS: u64 = 100;

pub struct App {
    env: Env,
    desk: Desk,
    panel: Panel,
    popup: Option<Popup>,
    tray: Tray,
    launcher: Launcher,
    closed: Option<(PopupKind, u64)>,
    last_tick: u64,
    last_appearance: u64,
}

fn make_windows(env: &Env) -> Option<(Win, Win)> {
    let (w, h) = env.screen;
    let ph = env.panel_height();
    let py = if env.cfg.panel_at_top() { 0 } else { h - ph };
    let bg = Win::new(0, 0, w, h, "Desktop", vb::ROLE_BACKGROUND)?;
    let panel = Win::new(0, py, w, ph, "Panel", vb::ROLE_PANEL)?;
    Some((bg, panel))
}

fn work_area(env: &Env) -> Rect {
    let (w, h) = env.screen;
    let ph = env.panel_height();
    if env.cfg.panel_at_top() {
        Rect::new(0, ph, w, h - ph)
    } else {
        Rect::new(0, 0, w, h - ph)
    }
}

impl App {
    pub fn new(mut env: Env) -> Option<App> {
        let (bg, pw) = make_windows(&env)?;
        let area = work_area(&env);
        let desk = Desk::new(&mut env, bg, area);
        let panel = Panel::new(pw, env.panel_height(), env.cfg.panel_at_top());
        let tray = Tray::new();
        let now = purec::time::uptime_ms();
        Some(App { env, desk, panel, popup: None, tray, launcher: Launcher::new(), closed: None, last_tick: now, last_appearance: now })
    }

    pub fn first_paint(&mut self) {
        self.paint();
    }

    fn open_popup(&mut self, kind: PopupKind) {
        let now = self.env.ui.now_ms;
        if let Some((k, t)) = self.closed {
            if k == kind && now.wrapping_sub(t) < TOGGLE_GUARD_MS {
                self.closed = None;
                return;
            }
        }
        let had = self.popup.take();
        if had.as_ref().is_some_and(|p| p.kind == kind) {
            return;
        }
        drop(had);
        let view: Box<dyn PopupView> = match kind {
            PopupKind::Start => Box::new(StartMenu::new(&self.env, self.desk.entries.clone())),
            PopupKind::Network => Box::new(NetPopup::new(&self.env)),
            PopupKind::Volume => Box::new(VolumePopup::new()),
        };
        let (w, h) = view.size(&self.env);
        let (sw, sh) = self.env.screen;
        let slot = match kind {
            PopupKind::Start => Slot::Start,
            PopupKind::Network => Slot::Network,
            PopupKind::Volume => Slot::Volume,
        };
        let anchor = self.panel.slot_rect(slot).unwrap_or(Rect::new(0, 0, 0, 0));
        let x = if kind == PopupKind::Start { anchor.x } else { anchor.center_x() - w / 2 }.clamp(4, (sw - w - 4).max(4));
        let ph = self.env.panel_height();
        let y = if self.env.cfg.panel_at_top() { ph + 4 } else { sh - ph - h - 4 };
        let Some(win) = Win::new(x, y.max(0), w, h, "popup", vb::ROLE_POPUP) else {
            return;
        };
        if view.wants_keys() {
            self.desk.win.window.raise();
        }
        let mut popup = Popup { kind, win, view };
        popup.paint(&mut self.env, &self.tray);
        self.popup = Some(popup);
        self.panel.invalidate();
    }

    fn close_popup(&mut self) {
        if let Some(p) = self.popup.take() {
            self.closed = Some((p.kind, self.env.ui.now_ms));
            self.panel.invalidate();
        }
    }

    fn popup_action(&mut self, action: PopupAction) {
        match action {
            PopupAction::None => {}
            PopupAction::Repaint => {
                if let Some(p) = self.popup.as_mut() {
                    p.win.invalidate_all();
                }
            }
            PopupAction::Close => self.close_popup(),
            PopupAction::Launch(entry) => {
                self.close_popup();
                self.launcher.launch(&entry, self.env.ui.now_ms);
            }
            PopupAction::Power(op) => {
                self.close_popup();
                match op {
                    PowerOp::Logout => {
                        vb::disconnect();
                        purec::exit(0);
                    }
                    PowerOp::Restart => launch::power(true),
                    PowerOp::Shutdown => launch::power(false),
                }
            }
        }
    }

    fn to_input(event: &Event) -> Option<Input> {
        match *event {
            Event::Pointer { x, y, buttons, changed, wheel, .. } => Some(Input::Pointer(Pointer { x, y, buttons, changed, wheel })),
            Event::Enter { x, y, .. } => Some(Input::Pointer(Pointer { x, y, buttons: 0, changed: 0, wheel: 0 })),
            Event::Leave { .. } => Some(Input::Leave),
            Event::Key { key, mods, repeat, pressed: true, .. } => Some(Input::Key(Key::from_vb(key, mods, repeat))),
            _ => None,
        }
    }

    fn volume_key(&mut self, key: i32) -> bool {
        let (_, special) = vb::translate_key(key, 0);
        match special {
            vb::KEY_F1 => purec::audio::set_muted(!purec::audio::muted()),
            vb::KEY_F2 => purec::audio::set_volume(purec::audio::volume().saturating_sub(5)),
            vb::KEY_F3 => purec::audio::set_volume(purec::audio::volume() + 5),
            _ => return false,
        }
        self.tray.poll(self.env.ui.now_ms.wrapping_add(10_000), false);
        self.panel.invalidate();
        true
    }

    pub fn on_event(&mut self, event: Event) {
        let input = Self::to_input(&event);
        match &event {
            Event::Pointer { window, .. } | Event::Enter { window, .. } | Event::Leave { window } => {
                let Some(input) = input else { return };
                self.route_pointer(*window, input);
            }
            Event::Key { key, pressed, .. } => {
                if !*pressed || self.volume_key(*key) {
                    return;
                }
                let Some(input) = input else { return };
                if self.popup.as_ref().is_some_and(|p| p.view.wants_keys()) {
                    let action = {
                        let p = self.popup.as_mut().unwrap();
                        p.view.handle(&mut self.env, &input)
                    };
                    self.popup_action(action);
                } else if let Input::Key(k) = &input {
                    if k.special == Special::Escape {
                        self.close_popup();
                    }
                    if let DeskAction::Launch(i) = self.desk.handle(&self.env, &input) {
                        self.launch_index(i);
                    }
                }
            }
            Event::Task { id, flags, title } => self.panel.task_update(*id, *flags, title),
            Event::TaskGone { id } => self.panel.task_gone(*id),
            Event::PopupDone { window } => {
                if self.popup.as_ref().is_some_and(|p| p.win.id() == *window) {
                    self.close_popup();
                }
            }
            Event::Screen { width, height, scale } => self.on_screen(*width, *height, *scale),
            Event::ModeFailed => purec::write("desktop: display mode change was refused\n"),
            Event::ClipboardChanged { own } => self.on_clipboard_changed(*own),
            Event::DndEnter { mime, .. } => {
                if dnd::accepts(mime) {
                    vb::dnd_reply(&self.desk.win.window, true);
                }
            }
            Event::DndMotion { .. } => vb::dnd_reply(&self.desk.win.window, true),
            Event::DndDrop { x, y, mime, data, .. } => {
                if dnd::accepts(mime) {
                    let text = dnd::drop_text(data);
                    self.desk.add_shortcuts(&self.env, &text, *x, *y);
                }
            }
            Event::Disconnect => purec::exit(1),
            _ => {}
        }
    }

    fn on_clipboard_changed(&mut self, _own: bool) {}

    fn launch_index(&mut self, i: usize) {
        if let Some(e) = self.desk.entries.get(i).cloned() {
            self.launcher.launch(&e, self.env.ui.now_ms);
        }
    }

    fn route_pointer(&mut self, window: vb::WinId, input: Input) {
        if self.popup.as_ref().is_some_and(|p| p.win.id() == window) {
            let action = {
                let p = self.popup.as_mut().unwrap();
                p.view.handle(&mut self.env, &input)
            };
            self.popup_action(action);
        } else if window == self.panel.win.id() {
            let pressed = matches!(&input, Input::Pointer(p) if p.pressed());
            match self.panel.handle(&input) {
                PanelAction::None => {}
                PanelAction::Start => self.open_popup(PopupKind::Start),
                PanelAction::Network => self.open_popup(PopupKind::Network),
                PanelAction::Volume => self.open_popup(PopupKind::Volume),
                PanelAction::Clock => {
                    if pressed {
                        let entry = crate::entries::Entry {
                            id: "calendar".into(),
                            name: "Calendar".into(),
                            exec: String::new(),
                            builtin: "calendar".into(),
                            icon: "calendar".into(),
                            color: 0,
                            symbol: String::new(),
                        };
                        self.launcher.launch(&entry, self.env.ui.now_ms);
                    }
                }
                PanelAction::Activate(id) => vb::task_activate(id),
                PanelAction::Minimize(id) => vb::task_minimize(id),
            }
        } else if window == self.desk.win.id() {
            if let DeskAction::Launch(i) = self.desk.handle(&self.env, &input) {
                self.launch_index(i);
            }
        }
    }

    fn on_screen(&mut self, w: i32, h: i32, scale: i32) {
        self.popup = None;
        self.env.screen = (w, h);
        self.env.set_scale(scale);
        let ph = self.env.panel_height();
        let py = if self.env.cfg.panel_at_top() { 0 } else { h - ph };
        let ok = self.desk.win.resize_to(w, h) && self.panel.win.resize_to(w, ph) && self.panel.win.window.move_to(0, py);
        if !ok {
            let Some((bg, pw)) = make_windows(&self.env) else {
                purec::write("desktop: cannot rebuild the windows after a mode change\n");
                purec::exit(1);
            };
            self.desk.win = bg;
            self.panel.win = pw;
        }
        self.panel.height = ph;
        let area = work_area(&self.env);
        self.desk.set_area(&self.env, area);
        self.desk.reload_wallpaper(&self.env);
        self.panel.invalidate();
    }

    pub fn tick(&mut self) {
        let now = purec::time::uptime_ms();
        if now.wrapping_sub(self.last_tick) < TICK_MS {
            return;
        }
        self.last_tick = now;
        self.env.ui.now_ms = now;
        if self.launcher.reap() {
            self.desk.reload_entries(&self.env);
        }
        let fast = self.popup.as_ref().is_some_and(|p| p.kind == PopupKind::Network);
        if self.tray.poll(now, fast) {
            self.panel.invalidate();
        }
        if let Some(p) = self.popup.as_mut() {
            if p.view.tick(&mut self.env, &self.tray) {
                p.win.invalidate_all();
            }
        }
        if now.wrapping_sub(self.last_appearance) >= APPEARANCE_MS {
            self.last_appearance = now;
            let (theme, wallpaper) = self.env.refresh_appearance();
            if theme {
                self.desk.win.invalidate_all();
                self.panel.invalidate();
                if let Some(p) = self.popup.as_mut() {
                    p.win.invalidate_all();
                }
            }
            if wallpaper {
                self.desk.reload_wallpaper(&self.env);
            }
        }
    }

    pub fn paint(&mut self) {
        self.desk.paint(&mut self.env);
        let kind = self.popup.as_ref().map(|p| p.kind);
        self.panel.paint(
            &mut self.env,
            &self.tray,
            kind == Some(PopupKind::Start),
            kind == Some(PopupKind::Network),
            kind == Some(PopupKind::Volume),
        );
        if let Some(p) = self.popup.as_mut() {
            p.paint(&mut self.env, &self.tray);
        }
    }
}
