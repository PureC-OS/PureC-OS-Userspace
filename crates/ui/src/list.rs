use crate::input::{Input, Pointer};
use crate::ui::Ui;
use core::ops::Range;
use gfx::{Canvas, Rect};

pub struct ListState {
    pub rect: Rect,
    pub row_h: i32,
    pub count: usize,
    pub scroll: i32,
    pub hover: Option<usize>,
    pub selected: Option<usize>,
}

impl ListState {
    pub fn new(row_h: i32) -> ListState {
        ListState { rect: Rect::default(), row_h, count: 0, scroll: 0, hover: None, selected: None }
    }

    pub fn content_height(&self) -> i32 {
        self.count as i32 * self.row_h
    }

    fn max_scroll(&self) -> i32 {
        (self.content_height() - self.rect.h).max(0)
    }

    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        self.scroll = self.scroll.clamp(0, self.max_scroll());
        if self.selected.is_some_and(|s| s >= count) {
            self.selected = None;
        }
        if self.hover.is_some_and(|s| s >= count) {
            self.hover = None;
        }
    }

    pub fn visible(&self) -> Range<usize> {
        if self.row_h <= 0 {
            return 0..0;
        }
        let first = (self.scroll / self.row_h) as usize;
        let last = ((self.scroll + self.rect.h + self.row_h - 1) / self.row_h) as usize;
        first.min(self.count)..last.min(self.count)
    }

    pub fn row_rect(&self, index: usize) -> Rect {
        Rect::new(self.rect.x, self.rect.y + index as i32 * self.row_h - self.scroll, self.rect.w, self.row_h)
    }

    pub fn ensure_visible(&mut self, index: usize) {
        let top = index as i32 * self.row_h;
        if top < self.scroll {
            self.scroll = top;
        } else if top + self.row_h > self.scroll + self.rect.h {
            self.scroll = top + self.row_h - self.rect.h;
        }
        self.scroll = self.scroll.clamp(0, self.max_scroll());
    }

    pub fn move_selection(&mut self, delta: i32) {
        if self.count == 0 {
            return;
        }
        let cur = self.selected.map_or(if delta > 0 { -1 } else { self.count as i32 }, |s| s as i32);
        let next = (cur + delta).clamp(0, self.count as i32 - 1) as usize;
        self.selected = Some(next);
        self.ensure_visible(next);
    }

    fn index_at(&self, p: &Pointer) -> Option<usize> {
        if !self.rect.contains(p.x, p.y) {
            return None;
        }
        let i = ((p.y - self.rect.y + self.scroll) / self.row_h) as usize;
        if i < self.count {
            Some(i)
        } else {
            None
        }
    }

    pub fn handle(&mut self, input: &Input) -> Option<usize> {
        match input {
            Input::Leave => {
                self.hover = None;
                None
            }
            Input::Pointer(p) => {
                self.hover = self.index_at(p);
                if p.wheel != 0 && self.rect.contains(p.x, p.y) {
                    self.scroll = (self.scroll + p.wheel.signum() * self.row_h).clamp(0, self.max_scroll());
                    self.hover = self.index_at(p);
                }
                if p.pressed() {
                    if let Some(i) = self.hover {
                        self.selected = Some(i);
                        return Some(i);
                    }
                }
                None
            }
            _ => None,
        }
    }

    pub fn draw_scrollbar(&self, cv: &mut Canvas, ui: &Ui) {
        let max = self.max_scroll();
        if max <= 0 {
            return;
        }
        let w = ui.px(4);
        let track = Rect::new(self.rect.right() - w - 2, self.rect.y + 2, w, self.rect.h - 4);
        let thumb_h = (track.h * self.rect.h / self.content_height()).max(ui.px(20));
        let thumb_y = track.y + (track.h - thumb_h) * self.scroll / max;
        cv.fill_rrect(Rect::new(track.x, thumb_y, w, thumb_h), w / 2, ui.pal.text2);
    }
}
