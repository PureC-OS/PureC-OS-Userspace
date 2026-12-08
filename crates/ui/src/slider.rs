use crate::input::{Input, Pointer};
use crate::ui::Ui;
use gfx::{Canvas, Rect};

pub struct Slider {
    pub rect: Rect,
    pub value: u32,
    dragging: bool,
}

impl Slider {
    pub fn new() -> Slider {
        Slider { rect: Rect::default(), value: 0, dragging: false }
    }

    fn value_at(&self, x: i32) -> u32 {
        let track = self.rect.inset_xy(self.rect.h / 2, 0);
        ((x - track.x).clamp(0, track.w.max(1)) * 100 / track.w.max(1)) as u32
    }

    pub fn handle(&mut self, input: &Input) -> Option<u32> {
        let Input::Pointer(p) = input else {
            return None;
        };
        self.pointer(p)
    }

    fn pointer(&mut self, p: &Pointer) -> Option<u32> {
        if p.pressed() && self.rect.contains(p.x, p.y) {
            self.dragging = true;
        }
        if p.released() {
            self.dragging = false;
        }
        if self.dragging && p.left_down() {
            let v = self.value_at(p.x);
            if v != self.value {
                self.value = v;
                return Some(v);
            }
        }
        if p.wheel != 0 && self.rect.contains(p.x, p.y) {
            let v = (self.value as i32 + p.wheel.signum() * -5).clamp(0, 100) as u32;
            if v != self.value {
                self.value = v;
                return Some(v);
            }
        }
        None
    }

    pub fn draw(&self, cv: &mut Canvas, ui: &mut Ui, enabled: bool) {
        let pal = ui.pal;
        let track_h = ui.px(6);
        let track = Rect::new(self.rect.x + self.rect.h / 2, self.rect.center_y() - track_h / 2, self.rect.w - self.rect.h, track_h);
        cv.fill_rrect(track, track_h / 2, pal.surface_hover);
        let fill_w = track.w * self.value as i32 / 100;
        let color = if enabled { pal.accent } else { pal.text2 };
        cv.fill_rrect(Rect::new(track.x, track.y, fill_w.max(track_h), track_h), track_h / 2, color);
        let knob = self.rect.h / 2 - 1;
        cv.fill_circle(track.x + fill_w, self.rect.center_y(), knob, pal.text);
    }
}

impl Default for Slider {
    fn default() -> Self {
        Slider::new()
    }
}
