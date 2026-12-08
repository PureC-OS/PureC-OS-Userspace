use crate::entries::Entry;
use crate::env::Env;
use crate::tray::Tray;
use alloc::boxed::Box;
use gfx::Rect;
use ui::{Input, Win};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PopupKind {
    Start,
    Network,
    Volume,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PowerOp {
    Logout,
    Restart,
    Shutdown,
}

pub enum PopupAction {
    None,
    Repaint,
    Close,
    Launch(Entry),
    Power(PowerOp),
}

pub trait PopupView {
    fn size(&self, env: &Env) -> (i32, i32);
    fn wants_keys(&self) -> bool;
    fn paint(&mut self, env: &mut Env, cv: &mut ui::Canvas, tray: &Tray);
    fn handle(&mut self, env: &mut Env, input: &Input) -> PopupAction;
    fn tick(&mut self, env: &mut Env, tray: &Tray) -> bool;
}

pub struct Popup {
    pub kind: PopupKind,
    pub win: Win,
    pub view: Box<dyn PopupView>,
}

impl Popup {
    pub fn paint(&mut self, env: &mut Env, tray: &Tray) {
        if !self.win.is_dirty() {
            return;
        }
        self.win.invalidate_all();
        self.win.begin();
        let mut cv = core::mem::replace(&mut self.win.cv, ui::Canvas::new(1, 1));
        self.view.paint(env, &mut cv, tray);
        self.win.cv = cv;
        self.win.present();
    }
}

pub fn frame(env: &Env, cv: &mut ui::Canvas) -> Rect {
    let (w, h) = (cv.w, cv.h);
    cv.fill_rect(Rect::new(0, 0, w, h), env.ui.pal.border);
    cv.fill_rect(Rect::new(1, 1, w - 2, h - 2), env.ui.pal.surface);
    Rect::new(1, 1, w - 2, h - 2)
}
