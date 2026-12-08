use crate::clipboard::{copy_text, paste_text};
use crate::input::{Input, Key, Pointer, Special};
use crate::ui::Ui;
use alloc::string::String;
use alloc::vec::Vec;
use gfx::{with_alpha, Canvas, Rect};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryEvent {
    None,
    Changed,
    Submit,
    Cancel,
}

pub struct Entry {
    pub rect: Rect,
    pub text: String,
    pub placeholder: String,
    pub masked: bool,
    pub focused: bool,
    pub max_chars: Option<usize>,
    cursor: usize,
    anchor: Option<usize>,
    scroll: i32,
    dragging: bool,
    blink_epoch: u64,
}

fn byte_index(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(i, _)| i)
}

impl Entry {
    pub fn new(placeholder: &str) -> Entry {
        Entry {
            rect: Rect::default(),
            text: String::new(),
            placeholder: placeholder.into(),
            masked: false,
            focused: false,
            max_chars: None,
            cursor: 0,
            anchor: None,
            scroll: 0,
            dragging: false,
            blink_epoch: 0,
        }
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.anchor = None;
        self.scroll = 0;
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.into();
        self.cursor = text.chars().count();
        self.anchor = None;
    }

    pub fn focus(&mut self, ui_now: u64) {
        self.focused = true;
        self.blink_epoch = ui_now;
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn selection(&self) -> Option<(usize, usize)> {
        let a = self.anchor?;
        if a == self.cursor {
            None
        } else {
            Some((a.min(self.cursor), a.max(self.cursor)))
        }
    }

    fn delete_selection(&mut self) -> bool {
        let Some((s, e)) = self.selection() else {
            return false;
        };
        let (bs, be) = (byte_index(&self.text, s), byte_index(&self.text, e));
        self.text.replace_range(bs..be, "");
        self.cursor = s;
        self.anchor = None;
        true
    }

    fn insert(&mut self, s: &str) -> bool {
        self.delete_selection();
        let mut filtered: String = s.chars().filter(|c| !c.is_control()).collect();
        if let Some(max) = self.max_chars {
            let room = max.saturating_sub(self.len());
            filtered = filtered.chars().take(room).collect();
        }
        if filtered.is_empty() {
            return false;
        }
        let at = byte_index(&self.text, self.cursor);
        self.text.insert_str(at, &filtered);
        self.cursor += filtered.chars().count();
        true
    }

    fn selected_text(&self) -> Option<String> {
        let (s, e) = self.selection()?;
        let (bs, be) = (byte_index(&self.text, s), byte_index(&self.text, e));
        Some(self.text[bs..be].into())
    }

    fn move_to(&mut self, pos: usize, extend: bool) {
        if extend {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = pos.min(self.len());
    }

    pub fn handle_key(&mut self, key: &Key, now: u64) -> EntryEvent {
        self.blink_epoch = now;
        if key.ctrl {
            match key.ch {
                Some('a') => {
                    self.anchor = Some(0);
                    self.cursor = self.len();
                }
                Some('c') if !self.masked => {
                    if let Some(t) = self.selected_text() {
                        copy_text(&t);
                    }
                }
                Some('x') if !self.masked => {
                    if let Some(t) = self.selected_text() {
                        copy_text(&t);
                        self.delete_selection();
                        return EntryEvent::Changed;
                    }
                }
                Some('v') => {
                    if let Some(t) = paste_text() {
                        if self.insert(&t) {
                            return EntryEvent::Changed;
                        }
                    }
                }
                _ => {}
            }
            return EntryEvent::None;
        }
        match key.special {
            Special::Enter => return EntryEvent::Submit,
            Special::Escape => return EntryEvent::Cancel,
            Special::Left => {
                let p = match (self.selection(), key.shift) {
                    (Some((s, _)), false) => s,
                    _ => self.cursor.saturating_sub(1),
                };
                self.move_to(p, key.shift);
            }
            Special::Right => {
                let p = match (self.selection(), key.shift) {
                    (Some((_, e)), false) => e,
                    _ => self.cursor + 1,
                };
                self.move_to(p, key.shift);
            }
            Special::Home => self.move_to(0, key.shift),
            Special::End => self.move_to(self.len(), key.shift),
            Special::Backspace => {
                if self.delete_selection() {
                    return EntryEvent::Changed;
                }
                if self.cursor > 0 {
                    let (bs, be) = (byte_index(&self.text, self.cursor - 1), byte_index(&self.text, self.cursor));
                    self.text.replace_range(bs..be, "");
                    self.cursor -= 1;
                    return EntryEvent::Changed;
                }
            }
            Special::Delete => {
                if self.delete_selection() {
                    return EntryEvent::Changed;
                }
                if self.cursor < self.len() {
                    let (bs, be) = (byte_index(&self.text, self.cursor), byte_index(&self.text, self.cursor + 1));
                    self.text.replace_range(bs..be, "");
                    return EntryEvent::Changed;
                }
            }
            Special::None => {
                if let Some(c) = key.ch {
                    let mut buf = [0u8; 4];
                    if self.insert(c.encode_utf8(&mut buf)) {
                        return EntryEvent::Changed;
                    }
                }
            }
            _ => {}
        }
        EntryEvent::None
    }

    fn shown(&self) -> String {
        if self.masked {
            self.text.chars().map(|_| '\u{2022}').collect()
        } else {
            self.text.clone()
        }
    }

    fn widths(&self, ui: &mut Ui) -> Vec<i32> {
        let shown = self.shown();
        ui.fonts.prefix_widths(&shown, ui.sizes.normal, false)
    }

    pub fn handle_pointer(&mut self, ui: &mut Ui, p: &Pointer) -> bool {
        let inside = self.rect.contains(p.x, p.y);
        if p.pressed() && inside {
            let widths = self.widths(ui);
            let pad = ui.px(8);
            let rel = p.x - self.rect.x - pad + self.scroll;
            let mut pos = 0;
            for (i, w) in widths.iter().enumerate() {
                if *w <= rel + 3 {
                    pos = i;
                }
            }
            self.focused = true;
            self.blink_epoch = ui.now_ms;
            self.move_to(pos, false);
            self.anchor = Some(pos);
            self.dragging = true;
            return true;
        }
        if self.dragging && p.left_down() {
            let widths = self.widths(ui);
            let pad = ui.px(8);
            let rel = p.x - self.rect.x - pad + self.scroll;
            let mut pos = 0;
            for (i, w) in widths.iter().enumerate() {
                if *w <= rel + 3 {
                    pos = i;
                }
            }
            self.cursor = pos;
            return true;
        }
        if p.released() {
            self.dragging = false;
        }
        false
    }

    pub fn handle(&mut self, ui: &mut Ui, input: &Input) -> EntryEvent {
        match input {
            Input::Key(k) if self.focused => self.handle_key(k, ui.now_ms),
            Input::Pointer(p) => {
                if self.handle_pointer(ui, p) {
                    EntryEvent::Changed
                } else {
                    EntryEvent::None
                }
            }
            _ => EntryEvent::None,
        }
    }

    pub fn draw(&mut self, cv: &mut Canvas, ui: &mut Ui) {
        let pal = ui.pal;
        let r = self.rect;
        cv.fill_rrect(r, pal.radius, if self.focused { pal.accent } else { pal.border });
        cv.fill_rrect(r.inset(1), (pal.radius - 1).max(0), pal.background);
        let pad = ui.px(8);
        let inner = Rect::new(r.x + pad, r.y + 2, r.w - 2 * pad, r.h - 4);
        let size = ui.sizes.normal;
        let lh = ui.fonts.line_height(size, false);
        let ty = r.y + (r.h - lh) / 2;
        let saved = cv.clip();
        cv.set_clip(inner.intersect(&saved));
        if self.text.is_empty() {
            let ph = self.placeholder.clone();
            ui.text(cv, inner.x, ty, &ph, size, false, pal.text2);
        } else {
            let shown = self.shown();
            let widths = ui.fonts.prefix_widths(&shown, size, false);
            let cx = widths[self.cursor.min(widths.len() - 1)];
            if cx - self.scroll > inner.w - 2 {
                self.scroll = cx - inner.w + 2;
            }
            if cx - self.scroll < 0 {
                self.scroll = cx;
            }
            if let Some((s, e)) = self.selection() {
                let sr = Rect::new(inner.x + widths[s] - self.scroll, ty, widths[e] - widths[s], lh);
                cv.fill_rect(sr, with_alpha(pal.selection, 110));
            }
            ui.text(cv, inner.x - self.scroll, ty, &shown, size, false, pal.text);
            if self.focused {
                let phase = ui.now_ms.wrapping_sub(self.blink_epoch) / 530;
                if phase % 2 == 0 {
                    cv.fill_rect(Rect::new(inner.x + cx - self.scroll, ty, 1, lh), pal.text);
                }
            }
        }
        if self.text.is_empty() && self.focused {
            cv.fill_rect(Rect::new(inner.x, ty, 1, lh), pal.text);
        }
        cv.set_clip(saved);
    }
}
