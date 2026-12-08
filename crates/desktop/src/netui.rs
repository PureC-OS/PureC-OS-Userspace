use crate::env::Env;
use crate::glyphs;
use crate::netstate::{signal_icon, LinkKind, NetSnapshot};
use crate::popup::{frame, PopupAction, PopupView};
use crate::tray::Tray;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use gfx::{with_alpha, Rect};
use purec::net::{self, WifiNet};
use ui::{Align, Button, ButtonStyle, Canvas, Entry, EntryEvent, Input, ListState, RectExt, Special};

const POLL_MS: u64 = 1000;
const SCAN_MS: u64 = 12000;
const CONNECT_TIMEOUT_MS: u64 = 25000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    List,
    Password,
    Connecting,
}

pub struct NetPopup {
    snap: NetSnapshot,
    nets: Vec<WifiNet>,
    mode: Mode,
    list: ListState,
    refresh: Button,
    disconnect: Button,
    pw: Entry,
    reveal: Button,
    connect: Button,
    cancel: Button,
    target: Option<WifiNet>,
    message: Option<(String, bool)>,
    pending: Option<(String, String)>,
    deadline: u64,
    spin: u32,
    last_poll: u64,
    last_scan: u64,
    scanning: bool,
    blink: u64,
}

impl NetPopup {
    pub fn new(env: &Env) -> NetPopup {
        let mut pw = Entry::new("Password");
        pw.masked = true;
        pw.max_chars = Some(63);
        let mut refresh = Button::icon("refresh", ButtonStyle::Flat);
        refresh.text = String::new();
        let mut p = NetPopup {
            snap: NetSnapshot::read(),
            nets: Vec::new(),
            mode: Mode::List,
            list: ListState::new(env.ui.px(44)),
            refresh,
            disconnect: Button::new("Disconnect", ButtonStyle::Normal),
            pw,
            reveal: Button::new("Show", ButtonStyle::Normal),
            connect: Button::new("Connect", ButtonStyle::Accent),
            cancel: Button::new("Cancel", ButtonStyle::Normal),
            target: None,
            message: None,
            pending: None,
            deadline: 0,
            spin: 0,
            last_poll: env.ui.now_ms,
            last_scan: 0,
            scanning: true,
            blink: 0,
        };
        p.nets = net::wifi_list();
        p.list.set_count(p.nets.len());
        p
    }

    fn start_connect(&mut self, env: &Env, net: &WifiNet, password: String) {
        self.target = Some(net.clone());
        self.mode = Mode::Connecting;
        self.message = None;
        self.pending = Some((net.ssid.clone(), password));
        self.deadline = env.ui.now_ms + CONNECT_TIMEOUT_MS;
    }

    fn fail(&mut self, text: String) {
        let secured = self.target.as_ref().is_some_and(|t| !t.is_open());
        self.message = Some((text, true));
        self.mode = if secured { Mode::Password } else { Mode::List };
        if secured {
            self.pw.focused = true;
        }
    }

    fn succeed(&mut self) {
        let ssid = self.target.as_ref().map(|t| t.ssid.clone()).unwrap_or_default();
        self.message = Some((format!("Connected to {}", ssid), false));
        self.mode = Mode::List;
        self.pw.clear();
        self.target = None;
    }

    fn check_connection(&mut self, env: &Env) {
        let st = net::wifi_status();
        let want = self.target.as_ref().map(|t| t.ssid.clone()).unwrap_or_default();
        if st.connected && st.ssid == want {
            self.snap = NetSnapshot::read();
            self.succeed();
        } else if st.state == net::STATE_FAILED {
            self.fail(String::from("Connection failed: wrong password or network unreachable"));
        } else if env.ui.now_ms > self.deadline {
            self.fail(String::from("Connection timed out"));
        }
    }

    fn run_pending(&mut self, env: &Env) {
        let Some((ssid, mut password)) = self.pending.take() else {
            return;
        };
        let rc = net::wifi_connect(&ssid, &password);
        unsafe {
            for b in password.as_bytes_mut() {
                core::ptr::write_volatile(b, 0);
            }
        }
        password.clear();
        if rc < 0 {
            self.fail(format!("Could not connect (error {})", rc));
        } else {
            self.check_connection(env);
        }
    }

    fn refresh_data(&mut self, env: &Env) -> bool {
        let snap = NetSnapshot::read();
        let nets = net::wifi_list();
        let changed = !snap.same(&self.snap) || nets != self.nets;
        self.snap = snap;
        if changed {
            self.nets = nets;
            self.list.set_count(self.nets.len());
        }
        let _ = env;
        changed
    }

    fn layout(&mut self, env: &Env, area: Rect) {
        let pad = env.ui.px(12);
        let mut r = area.inset(pad);
        let mut header = r.take_top(env.ui.px(32));
        self.refresh.rect = header.take_right(env.ui.px(32));
        r.take_top(env.ui.px(8));
        let mut card = r.take_top(env.ui.px(64));
        card.take_left(env.ui.px(12));
        let right = card.take_right(env.ui.px(104));
        self.disconnect.rect = right.inset_xy(0, env.ui.px(16));
        r.take_top(env.ui.px(10));
        match self.mode {
            Mode::List => {
                r.take_top(env.ui.px(22));
                r.take_bottom(env.ui.px(28));
                self.list.rect = r;
            }
            Mode::Password | Mode::Connecting => {
                let mut area = r;
                area.take_top(env.ui.px(28));
                let mut row = area.take_top(env.ui.px(38));
                self.reveal.rect = row.take_right(env.ui.px(64));
                row.take_right(env.ui.px(8));
                self.pw.rect = row;
                let mut bar = area.take_bottom(env.ui.px(38));
                let bw = (bar.w - env.ui.px(8)) / 2;
                self.cancel.rect = bar.take_left(bw);
                bar.take_left(env.ui.px(8));
                self.connect.rect = bar;
            }
        }
    }

    fn draw_card(&mut self, env: &mut Env, cv: &mut Canvas, area: Rect) {
        let pal = env.ui.pal;
        let pad = env.ui.px(12);
        let r = Rect::new(area.x + pad, area.y + pad + env.ui.px(40), area.w - 2 * pad, env.ui.px(64));
        cv.fill_rrect(r, pal.radius, pal.surface_hover);
        let kind = self.snap.kind();
        let isz = env.ui.px(28);
        let ir = Rect::new(r.x + env.ui.px(12), r.center_y() - isz / 2, isz, isz);
        let color = if matches!(kind, LinkKind::None | LinkKind::WifiOff) { pal.text2 } else { pal.accent };
        env.ui.icon(cv, kind.icon(), ir, color);
        let (l1, l2) = match kind {
            LinkKind::Wifi(_) => (self.snap.wifi.ssid.clone(), format!("Wi-Fi, {}", net::format_ip(self.snap.wifi.ip))),
            LinkKind::Ethernet => ("Ethernet".into(), self.snap.wired.map_or(String::new(), |w| if w.ip != 0 { net::format_ip(w.ip) } else { "Connected".into() })),
            LinkKind::Connecting => ("Connecting...".into(), self.target.as_ref().map(|t| t.ssid.clone()).unwrap_or_default()),
            LinkKind::WifiOff => ("Not connected".into(), "Choose a Wi-Fi network below".into()),
            LinkKind::None => ("Not connected".into(), "No network adapter found".into()),
        };
        let tx = ir.right() + env.ui.px(12);
        let right_pad = if self.snap.wifi.connected { env.ui.px(116) } else { env.ui.px(12) };
        let tw = r.right() - tx - right_pad;
        let (s1, s2) = (env.ui.sizes.normal, env.ui.sizes.small);
        let lh1 = env.ui.fonts.line_height(s1, true);
        let lh2 = env.ui.fonts.line_height(s2, false);
        let top = r.y + (r.h - lh1 - lh2) / 2;
        env.ui.label(cv, Rect::new(tx, top, tw, lh1), &l1, s1, true, pal.text, Align::Left);
        env.ui.label(cv, Rect::new(tx, top + lh1, tw, lh2), &l2, s2, false, pal.text2, Align::Left);
        self.disconnect.enabled = self.snap.wifi.connected;
        if self.snap.wifi.connected {
            self.disconnect.draw(cv, &mut env.ui);
        }
    }

    fn draw_list(&mut self, env: &mut Env, cv: &mut Canvas) {
        let pal = env.ui.pal;
        let lr = self.list.rect;
        let small = env.ui.sizes.small;
        let label = if self.snap.wifi.device { if self.scanning { "Wi-Fi networks (scanning...)" } else { "Wi-Fi networks" } } else { "Wi-Fi" };
        env.ui.label(cv, Rect::new(lr.x, lr.y - env.ui.px(22), lr.w, env.ui.px(20)), label, small, true, pal.text2, Align::Left);
        if !self.snap.wifi.device {
            let size = env.ui.sizes.normal;
            env.ui.label(cv, lr, "No Wi-Fi adapter", size, false, pal.text2, Align::Center);
            return;
        }
        if self.nets.is_empty() {
            let size = env.ui.sizes.normal;
            env.ui.label(cv, lr, if self.scanning { "Searching for networks..." } else { "No networks found" }, size, false, pal.text2, Align::Center);
            return;
        }
        let saved = cv.clip();
        cv.set_clip(lr.intersect(&saved));
        for row in self.list.visible() {
            let n = self.nets[row].clone();
            let r = self.list.row_rect(row);
            let current = self.snap.wifi.connected && self.snap.wifi.ssid == n.ssid;
            if self.list.hover == Some(row) {
                cv.fill_rrect(r.inset_xy(0, 1), pal.radius, pal.surface_hover);
            } else if current {
                cv.fill_rrect(r.inset_xy(0, 1), pal.radius, with_alpha(pal.accent, 45));
            }
            let isz = env.ui.px(22);
            let ir = Rect::new(r.x + env.ui.px(8), r.center_y() - isz / 2, isz, isz);
            env.ui.icon(cv, signal_icon(n.rssi), ir, if current { pal.accent } else { pal.text });
            let mut tr = Rect::new(ir.right() + env.ui.px(10), r.y, r.right() - ir.right() - env.ui.px(18), r.h);
            if !n.is_open() {
                let lk = env.ui.px(16);
                let lr2 = tr.take_right(lk);
                env.ui.icon(cv, "wifi-lock", Rect::new(lr2.x, r.center_y() - lk / 2, lk, lk), pal.text2);
                tr.take_right(env.ui.px(8));
            }
            if current {
                let w = env.ui.text_width("Connected", small, false) + env.ui.px(8);
                let cr = tr.take_right(w);
                env.ui.label(cv, cr, "Connected", small, false, pal.success, Align::Right);
            }
            let size = env.ui.sizes.normal;
            env.ui.label(cv, tr, &n.ssid, size, current, pal.text, Align::Left);
        }
        self.list.draw_scrollbar(cv, &env.ui);
        cv.set_clip(saved);
    }

    fn draw_form(&mut self, env: &mut Env, cv: &mut Canvas) {
        let pal = env.ui.pal;
        let ssid = self.target.as_ref().map(|t| t.ssid.clone()).unwrap_or_default();
        let size = env.ui.sizes.normal;
        let small = env.ui.sizes.small;
        let top = Rect::new(self.pw.rect.x, self.pw.rect.y - env.ui.px(28), self.pw.rect.w + env.ui.px(72), env.ui.px(24));
        if self.mode == Mode::Connecting {
            let area = Rect::new(top.x, top.y, top.w, self.cancel.rect.y - top.y);
            glyphs::spinner(cv, area.center_x(), area.y + area.h / 2 - env.ui.px(14), env.ui.px(16), self.spin, pal.accent);
            let tr = Rect::new(area.x, area.y + area.h / 2 + env.ui.px(10), area.w, env.ui.px(24));
            env.ui.label(cv, tr, &format!("Connecting to {}...", ssid), size, false, pal.text, Align::Center);
            self.cancel.draw(cv, &mut env.ui);
            return;
        }
        env.ui.label(cv, top, &format!("Password for {}", ssid), size, true, pal.text, Align::Left);
        self.pw.focused = true;
        self.pw.draw(cv, &mut env.ui);
        self.reveal.text = if self.pw.masked { "Show".into() } else { "Hide".into() };
        self.reveal.draw(cv, &mut env.ui);
        if let Some((text, err)) = &self.message {
            let r = Rect::new(self.pw.rect.x, self.pw.rect.bottom() + env.ui.px(8), self.pw.rect.w + env.ui.px(72), env.ui.px(40));
            env.ui.label(cv, r, text, small, false, if *err { pal.error } else { pal.success }, Align::Left);
        }
        self.connect.enabled = !self.pw.text.is_empty();
        self.cancel.draw(cv, &mut env.ui);
        self.connect.draw(cv, &mut env.ui);
    }

    fn submit_password(&mut self, env: &Env) -> PopupAction {
        if self.pw.text.is_empty() {
            return PopupAction::None;
        }
        let Some(target) = self.target.clone() else {
            return PopupAction::None;
        };
        let pass = self.pw.text.clone();
        self.pw.clear();
        self.start_connect(env, &target, pass);
        PopupAction::Repaint
    }
}

impl PopupView for NetPopup {
    fn size(&self, env: &Env) -> (i32, i32) {
        (env.ui.px(340).min(env.screen.0 - 8), env.ui.px(440).min(env.screen.1 - env.panel_height() - 12))
    }

    fn wants_keys(&self) -> bool {
        true
    }

    fn paint(&mut self, env: &mut Env, cv: &mut Canvas, _tray: &Tray) {
        let area = frame(env, cv);
        self.layout(env, area);
        let pal = env.ui.pal;
        let pad = env.ui.px(12);
        let title = Rect::new(area.x + pad, area.y + pad, area.w - 2 * pad - env.ui.px(40), env.ui.px(32));
        let ts = env.ui.sizes.title;
        env.ui.label(cv, title, "Network", ts, true, pal.text, Align::Left);
        self.refresh.draw(cv, &mut env.ui);
        self.draw_card(env, cv, area);
        match self.mode {
            Mode::List => {
                self.draw_list(env, cv);
                if let Some((text, err)) = &self.message {
                    let lr = self.list.rect;
                    let r = Rect::new(lr.x, lr.bottom() + env.ui.px(4), lr.w, env.ui.px(24));
                    let small = env.ui.sizes.small;
                    env.ui.label(cv, r, text, small, false, if *err { pal.error } else { pal.success }, Align::Left);
                }
            }
            _ => self.draw_form(env, cv),
        }
    }

    fn handle(&mut self, env: &mut Env, input: &Input) -> PopupAction {
        match self.mode {
            Mode::Connecting => {
                if self.cancel.handle(input) {
                    net::wifi_disconnect();
                    self.pending = None;
                    self.mode = Mode::List;
                    self.target = None;
                    return PopupAction::Repaint;
                }
                if let Input::Key(k) = input {
                    if k.special == Special::Escape {
                        self.pending = None;
                        self.mode = Mode::List;
                        return PopupAction::Repaint;
                    }
                }
                PopupAction::Repaint
            }
            Mode::Password => {
                let mut act = PopupAction::Repaint;
                if let Input::Key(k) = input {
                    match self.pw.handle_key(k, env.ui.now_ms) {
                        EntryEvent::Submit => return self.submit_password(env),
                        EntryEvent::Cancel => {
                            self.pw.clear();
                            self.mode = Mode::List;
                            self.message = None;
                            return PopupAction::Repaint;
                        }
                        _ => {}
                    }
                    return act;
                }
                if let Input::Pointer(p) = input {
                    self.pw.handle_pointer(&mut env.ui, p);
                }
                if self.reveal.handle(input) {
                    self.pw.masked = !self.pw.masked;
                }
                if self.cancel.handle(input) {
                    self.pw.clear();
                    self.mode = Mode::List;
                    self.message = None;
                }
                if self.connect.handle(input) {
                    act = self.submit_password(env);
                }
                act
            }
            Mode::List => {
                if let Input::Key(k) = input {
                    if k.special == Special::Escape {
                        return PopupAction::Close;
                    }
                    return PopupAction::None;
                }
                if self.refresh.handle(input) {
                    self.scanning = true;
                    self.last_scan = 0;
                    return PopupAction::Repaint;
                }
                if self.disconnect.enabled && self.disconnect.handle(input) {
                    net::wifi_disconnect();
                    self.snap = NetSnapshot::read();
                    self.message = Some((String::from("Disconnected"), false));
                    return PopupAction::Repaint;
                }
                if let Some(i) = self.list.handle(input) {
                    let n = self.nets[i].clone();
                    let current = self.snap.wifi.connected && self.snap.wifi.ssid == n.ssid;
                    if current {
                        return PopupAction::Repaint;
                    }
                    if n.is_open() {
                        self.start_connect(env, &n, String::new());
                    } else {
                        self.target = Some(n);
                        self.mode = Mode::Password;
                        self.message = None;
                        self.pw.clear();
                        self.pw.masked = true;
                        self.pw.focus(env.ui.now_ms);
                    }
                    return PopupAction::Repaint;
                }
                PopupAction::Repaint
            }
        }
    }

    fn tick(&mut self, env: &mut Env, _tray: &Tray) -> bool {
        let now = env.ui.now_ms;
        if self.pending.is_some() {
            self.run_pending(env);
            return true;
        }
        match self.mode {
            Mode::Connecting => {
                self.spin = self.spin.wrapping_add(1);
                self.check_connection(env);
                true
            }
            Mode::Password => {
                let phase = now / 530;
                let changed = phase != self.blink;
                self.blink = phase;
                changed
            }
            Mode::List => {
                let mut changed = false;
                if self.snap.wifi.device && now.wrapping_sub(self.last_scan) >= SCAN_MS {
                    self.last_scan = now;
                    self.scanning = true;
                    net::wifi_scan();
                    self.scanning = false;
                    changed = true;
                }
                if now.wrapping_sub(self.last_poll) >= POLL_MS {
                    self.last_poll = now;
                    changed |= self.refresh_data(env);
                }
                changed
            }
        }
    }
}
