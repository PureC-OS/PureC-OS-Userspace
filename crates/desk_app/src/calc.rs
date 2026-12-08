use crate::view::AppView;
use alloc::string::String;
use gfx::Rect;
use ui::{Align, Button, ButtonStyle, Canvas, Input, Special, Ui};

const KEYS: [[&str; 4]; 5] = [
    ["C", "<", "%", "/"],
    ["7", "8", "9", "*"],
    ["4", "5", "6", "-"],
    ["1", "2", "3", "+"],
    ["+/-", "0", ".", "="],
];

pub struct CalcView {
    buttons: alloc::vec::Vec<Button>,
    entry: String,
    acc: Option<f64>,
    op: Option<char>,
    fresh: bool,
    error: bool,
}

fn format_number(v: f64) -> String {
    let r = libm::round(v * 1e10) / 1e10;
    let mut s = alloc::format!("{}", r);
    if s == "-0" {
        s = "0".into();
    }
    s
}

impl CalcView {
    pub fn new() -> CalcView {
        let mut buttons = alloc::vec::Vec::new();
        for row in KEYS {
            for k in row {
                let style = match k {
                    "=" => ButtonStyle::Accent,
                    "/" | "*" | "-" | "+" => ButtonStyle::Normal,
                    "C" => ButtonStyle::Danger,
                    _ => ButtonStyle::Normal,
                };
                let label = if k == "/" { "\u{f7}" } else if k == "*" { "\u{d7}" } else if k == "-" { "\u{2212}" } else if k == "<" { "\u{232b}" } else { k };
                buttons.push(Button::new(label, style));
            }
        }
        CalcView { buttons, entry: String::from("0"), acc: None, op: None, fresh: true, error: false }
    }

    fn value(&self) -> f64 {
        self.entry.parse().unwrap_or(0.0)
    }

    fn compute(&mut self) {
        if let (Some(a), Some(op)) = (self.acc, self.op) {
            let b = self.value();
            let r = match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => {
                    if b == 0.0 {
                        self.error = true;
                        0.0
                    } else {
                        a / b
                    }
                }
                _ => b,
            };
            if self.error {
                self.entry = String::from("Cannot divide by zero");
                self.acc = None;
            } else {
                self.entry = format_number(r);
                self.acc = Some(r);
            }
        }
        self.op = None;
        self.fresh = true;
    }

    fn press(&mut self, key: &str) {
        if self.error && key != "C" {
            self.error = false;
            self.entry = "0".into();
            self.acc = None;
        }
        match key {
            "C" => {
                *self = CalcView { buttons: core::mem::take(&mut self.buttons), ..CalcView::new_state() };
            }
            "<" => {
                if !self.fresh {
                    self.entry.pop();
                    if self.entry.is_empty() || self.entry == "-" {
                        self.entry = "0".into();
                        self.fresh = true;
                    }
                }
            }
            "+/-" => {
                if self.entry != "0" {
                    if let Some(rest) = self.entry.strip_prefix('-') {
                        self.entry = rest.into();
                    } else {
                        self.entry.insert(0, '-');
                    }
                }
            }
            "%" => {
                let v = self.value() / 100.0;
                self.entry = format_number(v);
                self.fresh = true;
            }
            "." => {
                if self.fresh {
                    self.entry = "0.".into();
                    self.fresh = false;
                } else if !self.entry.contains('.') {
                    self.entry.push('.');
                }
            }
            "=" => self.compute(),
            "+" | "-" | "*" | "/" => {
                if self.op.is_some() && !self.fresh {
                    self.compute();
                }
                self.acc = Some(self.value());
                self.op = key.chars().next();
                self.fresh = true;
            }
            d => {
                if self.fresh {
                    self.entry = d.into();
                    self.fresh = d == "0";
                } else if self.entry.len() < 16 {
                    self.entry.push_str(d);
                }
            }
        }
    }

    fn new_state() -> CalcView {
        CalcView { buttons: alloc::vec::Vec::new(), entry: String::from("0"), acc: None, op: None, fresh: true, error: false }
    }
}

impl AppView for CalcView {
    fn title(&self) -> &str {
        "Calculator"
    }

    fn size(&self, ui: &Ui) -> (i32, i32) {
        (ui.px(300), ui.px(440))
    }

    fn paint(&mut self, ui: &mut Ui, cv: &mut Canvas, body: Rect) {
        let pal = ui.pal;
        let pad = ui.px(12);
        let disp = Rect::new(body.x + pad, body.y + pad, body.w - 2 * pad, ui.px(76));
        cv.fill_rrect(disp, pal.radius, pal.background);
        if let (Some(a), Some(op)) = (self.acc, self.op) {
            let small = ui.sizes.small;
            let s = alloc::format!("{} {}", format_number(a), op);
            ui.label(cv, Rect::new(disp.x + 10, disp.y + 6, disp.w - 20, ui.px(20)), &s, small, false, pal.text2, Align::Right);
        }
        let big = if self.error { ui.sizes.normal } else { ui.sizes.title * 1.7 };
        ui.label(cv, Rect::new(disp.x + 10, disp.y + ui.px(24), disp.w - 20, disp.h - ui.px(28)), &self.entry, big, false, if self.error { pal.error } else { pal.text }, Align::Right);
        let top = disp.bottom() + pad;
        let gap = ui.px(8);
        let bw = (body.w - 2 * pad - 3 * gap) / 4;
        let bh = (body.bottom() - pad - top - 4 * gap) / 5;
        for (i, b) in self.buttons.iter_mut().enumerate() {
            let (col, row) = (i as i32 % 4, i as i32 / 4);
            b.rect = Rect::new(body.x + pad + col * (bw + gap), top + row * (bh + gap), bw, bh);
            b.draw(cv, ui);
        }
    }

    fn handle(&mut self, _ui: &mut Ui, input: &Input, _body: Rect) -> bool {
        match input {
            Input::Pointer(_) | Input::Leave => {
                let mut fired = None;
                for (i, b) in self.buttons.iter_mut().enumerate() {
                    if b.handle(input) {
                        fired = Some(KEYS[i / 4][i % 4]);
                    }
                }
                if let Some(k) = fired {
                    self.press(k);
                }
                true
            }
            Input::Key(k) => {
                let key = match (k.special, k.ch) {
                    (Special::Enter, _) => "=",
                    (Special::Escape, _) => "C",
                    (Special::Backspace, _) => "<",
                    (_, Some(c)) => match c {
                        '0'..='9' => &DIGITS[(c as u8 - b'0') as usize],
                        '+' => "+",
                        '-' => "-",
                        '*' => "*",
                        '/' => "/",
                        '.' | ',' => ".",
                        '=' => "=",
                        '%' => "%",
                        'c' | 'C' => "C",
                        _ => return false,
                    },
                    _ => return false,
                };
                self.press(key);
                true
            }
        }
    }

    fn tick(&mut self, _ui: &mut Ui) -> bool {
        false
    }
}

const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
