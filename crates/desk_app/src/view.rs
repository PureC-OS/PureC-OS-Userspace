use gfx::Rect;
use ui::{Canvas, Input, Ui};

pub trait AppView {
    fn title(&self) -> &str;
    fn size(&self, ui: &Ui) -> (i32, i32);
    fn paint(&mut self, ui: &mut Ui, cv: &mut Canvas, body: Rect);
    fn handle(&mut self, ui: &mut Ui, input: &Input, body: Rect) -> bool;
    fn tick(&mut self, ui: &mut Ui) -> bool;
}
