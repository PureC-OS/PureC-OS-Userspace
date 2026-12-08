use crate::entries::{contains_ci, Entry};
use crate::env::Env;
use crate::popup::{frame, PopupAction, PopupView, PowerOp};
use crate::tray::Tray;
use alloc::vec::Vec;
use gfx::{mix, with_alpha, Rect};
use ui::{Align, Button, ButtonStyle, Canvas, Entry as TextEntry, EntryEvent, Input, ListState, RectExt, Special};

pub struct StartMenu {
    entries: Vec<Entry>,
    filtered: Vec<usize>,
    search: TextEntry,
    list: ListState,
    logout: Button,
    restart: Button,
    power: Button,
    blink: u64,
}

impl StartMenu {
    pub fn new(env: &Env, entries: Vec<Entry>) -> StartMenu {
        let mut search = TextEntry::new("Search applications");
        search.focused = true;
        let mut m = StartMenu {
            filtered: (0..entries.len()).collect(),
            entries,
            search,
            list: ListState::new(env.ui.px(42)),
            logout: Button::new("Log out", ButtonStyle::Normal),
            restart: Button::new("Restart", ButtonStyle::Normal),
            power: Button::new("Power off", ButtonStyle::Danger),
            blink: 0,
        };
        m.logout.icon = Some("logout".into());
        m.restart.icon = Some("restart".into());
        m.power.icon = Some("power".into());
        m.list.set_count(m.filtered.len());
        m
    }

    fn refilter(&mut self) {
        let q = self.search.text.clone();
        self.filtered = (0..self.entries.len()).filter(|&i| contains_ci(&self.entries[i].name, &q)).collect();
        self.list.scroll = 0;
        self.list.set_count(self.filtered.len());
        self.list.selected = if self.filtered.is_empty() || q.is_empty() { None } else { Some(0) };
    }

    fn layout(&mut self, env: &Env, area: Rect) {
        let pad = env.ui.px(12);
        let mut r = area.inset(pad);
        self.search.rect = r.take_top(env.ui.px(36));
        r.take_top(pad);
        let mut bar = r.take_bottom(env.ui.px(40));
        r.take_bottom(pad);
        self.list.rect = r;
        let bw = (bar.w - 2 * env.ui.px(8)) / 3;
        self.logout.rect = bar.take_left(bw);
        bar.take_left(env.ui.px(8));
        self.restart.rect = bar.take_left(bw);
        bar.take_left(env.ui.px(8));
        self.power.rect = bar;
    }
}

impl PopupView for StartMenu {
    fn size(&self, env: &Env) -> (i32, i32) {
        let (sw, sh) = env.screen;
        (env.ui.px(360).min(sw - 8), env.ui.px(540).min(sh - env.panel_height() - 12))
    }

    fn wants_keys(&self) -> bool {
        true
    }

    fn paint(&mut self, env: &mut Env, cv: &mut Canvas, _tray: &Tray) {
        let area = frame(env, cv);
        self.layout(env, area);
        let pal = env.ui.pal;
        self.search.draw(cv, &mut env.ui);
        let list_rect = self.list.rect;
        let saved = cv.clip();
        cv.set_clip(list_rect.intersect(&saved));
        let isz = env.ui.px(34);
        for row in self.list.visible() {
            let r = self.list.row_rect(row);
            let e = &self.entries[self.filtered[row]];
            if self.list.hover == Some(row) {
                cv.fill_rrect(r.inset_xy(0, 1), pal.radius, pal.surface_hover);
            } else if self.list.selected == Some(row) {
                cv.fill_rrect(r.inset_xy(0, 1), pal.radius, with_alpha(pal.accent, 70));
            }
            let tile = Rect::new(r.x + env.ui.px(6), r.center_y() - isz / 2, isz, isz);
            cv.fill_rrect(tile, env.ui.px(8), e.color);
            let glyph = if (((e.color >> 16) & 255) * 3 + ((e.color >> 8) & 255) * 6 + (e.color & 255)) / 10 > 150 { 0xFF11111B } else { 0xFFFFFFFF };
            let inner = tile.inset(env.ui.px(6));
            if !env.ui.icon(cv, &e.icon, inner, glyph) {
                let size = env.ui.sizes.small;
                env.ui.label(cv, tile, &e.symbol, size, true, glyph, Align::Center);
            }
            let tr = Rect::new(tile.right() + env.ui.px(12), r.y, r.right() - tile.right() - env.ui.px(18), r.h);
            let size = env.ui.sizes.normal;
            env.ui.label(cv, tr, &e.name, size, false, pal.text, Align::Left);
        }
        if self.filtered.is_empty() {
            let size = env.ui.sizes.normal;
            env.ui.label(cv, list_rect, "No matching applications", size, false, pal.text2, Align::Center);
        }
        self.list.draw_scrollbar(cv, &env.ui);
        cv.set_clip(saved);
        cv.hline(list_rect.x, list_rect.bottom() + env.ui.px(6), list_rect.w, mix(pal.border, pal.surface, 80));
        self.logout.draw(cv, &mut env.ui);
        self.restart.draw(cv, &mut env.ui);
        self.power.draw(cv, &mut env.ui);
    }

    fn handle(&mut self, env: &mut Env, input: &Input) -> PopupAction {
        match input {
            Input::Key(k) => {
                match k.special {
                    Special::Escape => return PopupAction::Close,
                    Special::Up => {
                        self.list.move_selection(-1);
                        return PopupAction::Repaint;
                    }
                    Special::Down => {
                        self.list.move_selection(1);
                        return PopupAction::Repaint;
                    }
                    Special::Enter => {
                        let pick = self.list.selected.or(if self.filtered.is_empty() { None } else { Some(0) });
                        return match pick {
                            Some(i) => PopupAction::Launch(self.entries[self.filtered[i]].clone()),
                            None => PopupAction::None,
                        };
                    }
                    _ => {}
                }
                match self.search.handle_key(k, env.ui.now_ms) {
                    EntryEvent::Changed => {
                        self.refilter();
                        PopupAction::Repaint
                    }
                    _ => PopupAction::Repaint,
                }
            }
            Input::Pointer(p) => {
                let before = (self.list.hover, self.logout.hovered(), self.restart.hovered(), self.power.hovered());
                let mut act = PopupAction::None;
                if self.logout.handle(input) {
                    act = PopupAction::Power(PowerOp::Logout);
                }
                if self.restart.handle(input) {
                    act = PopupAction::Power(PowerOp::Restart);
                }
                if self.power.handle(input) {
                    act = PopupAction::Power(PowerOp::Shutdown);
                }
                if let Some(i) = self.list.handle(input) {
                    return PopupAction::Launch(self.entries[self.filtered[i]].clone());
                }
                if self.search.handle_pointer(&mut env.ui, p) {
                    return PopupAction::Repaint;
                }
                let after = (self.list.hover, self.logout.hovered(), self.restart.hovered(), self.power.hovered());
                if before != after && matches!(act, PopupAction::None) {
                    return PopupAction::Repaint;
                }
                act
            }
            Input::Leave => {
                self.list.hover = None;
                self.logout.handle(input);
                self.restart.handle(input);
                self.power.handle(input);
                PopupAction::Repaint
            }
        }
    }

    fn tick(&mut self, env: &mut Env, _tray: &Tray) -> bool {
        let phase = env.ui.now_ms.wrapping_sub(0) / 530;
        let changed = phase != self.blink;
        self.blink = phase;
        changed
    }
}
