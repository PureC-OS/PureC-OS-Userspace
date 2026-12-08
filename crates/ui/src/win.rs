use gfx::{Canvas, Rect};
use vb::Window;

pub struct Win {
    pub window: Window,
    pub cv: Canvas,
    dirty: Rect,
}

impl Win {
    pub fn new(x: i32, y: i32, w: i32, h: i32, title: &str, role: i32) -> Option<Win> {
        let window = Window::create(x, y, w, h, title, role)?;
        let (aw, ah) = window.size();
        let (aw, ah) = if aw > 0 && ah > 0 { (aw, ah) } else { (w, h) };
        let mut win = Win { window, cv: Canvas::new(aw, ah), dirty: Rect::default() };
        win.invalidate_all();
        Some(win)
    }

    pub fn id(&self) -> vb::WinId {
        self.window.id()
    }

    pub fn size(&self) -> (i32, i32) {
        (self.cv.w, self.cv.h)
    }

    pub fn bounds(&self) -> Rect {
        self.cv.bounds()
    }

    pub fn resize_to(&mut self, w: i32, h: i32) -> bool {
        if !self.window.resize(w, h) {
            return false;
        }
        let (aw, ah) = self.window.size();
        self.cv = Canvas::new(aw.max(1), ah.max(1));
        self.invalidate_all();
        true
    }

    pub fn invalidate(&mut self, r: Rect) {
        self.dirty = self.dirty.union(&r.intersect(&self.cv.bounds()));
    }

    pub fn invalidate_all(&mut self) {
        self.dirty = self.cv.bounds();
    }

    pub fn dirty(&self) -> Rect {
        self.dirty
    }

    pub fn is_dirty(&self) -> bool {
        !self.dirty.is_empty()
    }

    pub fn begin(&mut self) -> Rect {
        let d = self.dirty;
        self.cv.set_clip(d);
        d
    }

    pub fn present(&mut self) {
        if self.dirty.is_empty() {
            return;
        }
        let (w, h) = self.window.size();
        self.cv.copy_out(self.window.pixels(), w, h, self.dirty);
        let d = self.dirty;
        self.window.damage(d.x, d.y, d.w, d.h);
        self.dirty = Rect::default();
        self.cv.reset_clip();
    }
}
