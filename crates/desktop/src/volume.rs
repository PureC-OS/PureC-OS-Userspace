use crate::env::Env;
use crate::glyphs;
use crate::popup::{frame, PopupAction, PopupView};
use crate::tray::Tray;
use gfx::Rect;
use ui::{Align, Canvas, Input, RectExt, Slider, Special};

pub struct VolumePopup {
    slider: Slider,
    icon_rect: Rect,
    volume: u32,
    muted: bool,
    seen: (u32, u32),
}

impl VolumePopup {
    pub fn new() -> VolumePopup {
        let (volume, muted) = (purec::audio::volume(), purec::audio::muted());
        VolumePopup { slider: Slider::new(), icon_rect: Rect::default(), volume, muted, seen: (volume, muted as u32) }
    }
}

impl PopupView for VolumePopup {
    fn size(&self, env: &Env) -> (i32, i32) {
        (env.ui.px(280), env.ui.px(64))
    }

    fn wants_keys(&self) -> bool {
        false
    }

    fn paint(&mut self, env: &mut Env, cv: &mut Canvas, tray: &Tray) {
        let _ = tray;
        self.slider.value = self.volume;
        let area = frame(env, cv);
        let pal = env.ui.pal;
        let mut r = area.inset(env.ui.px(12));
        self.icon_rect = r.take_left(env.ui.px(36));
        let pct = r.take_right(env.ui.px(44));
        self.slider.rect = r.inset_xy(env.ui.px(8), env.ui.px(4));
        glyphs::speaker(cv, self.icon_rect.center_x(), self.icon_rect.center_y(), env.ui.px(24), self.volume, self.muted, if self.muted { pal.text2 } else { pal.text });
        self.slider.draw(cv, &mut env.ui, !self.muted);
        let size = env.ui.sizes.normal;
        env.ui.label(cv, pct, &alloc::format!("{}%", self.volume), size, false, pal.text, Align::Right);
    }

    fn handle(&mut self, _env: &mut Env, input: &Input) -> PopupAction {
        if let Input::Pointer(p) = input {
            if p.pressed() && self.icon_rect.contains(p.x, p.y) {
                self.muted = !self.muted;
                purec::audio::set_muted(self.muted);
                return PopupAction::Repaint;
            }
        }
        if let Input::Key(k) = input {
            if k.special == Special::Escape {
                return PopupAction::Close;
            }
        }
        if let Some(v) = self.slider.handle(input) {
            self.volume = v;
            purec::audio::set_volume(v);
            if self.muted && v > 0 {
                self.muted = false;
                purec::audio::set_muted(false);
            }
            return PopupAction::Repaint;
        }
        PopupAction::None
    }

    fn tick(&mut self, _env: &mut Env, tray: &Tray) -> bool {
        let now = (tray.volume, tray.muted as u32);
        if now != self.seen {
            self.seen = now;
            self.volume = tray.volume;
            self.muted = tray.muted;
            return true;
        }
        false
    }
}
