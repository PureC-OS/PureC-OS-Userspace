#![no_std]
#![no_main]
extern crate alloc;

mod calc;
mod calendar;
mod clock;
mod view;

use alloc::boxed::Box;
use gfx::Rect;
use ui::{Chrome, ChromeHit, Input, Key, Pointer, Ui, Win};
use vb::Event;
use view::AppView;

const TICK_MS: i32 = 250;

fn make_view(name: &str) -> Option<Box<dyn AppView>> {
    match name {
        "clock" => Some(Box::new(clock::ClockView::new())),
        "calc" | "calculator" => Some(Box::new(calc::CalcView::new())),
        "calendar" => Some(Box::new(calendar::CalendarView::new())),
        _ => None,
    }
}

fn quit() -> ! {
    vb::disconnect();
    purec::exit(0);
}

fn paint(win: &mut Win, ui: &mut Ui, chrome: &Chrome, view: &mut dyn AppView) {
    win.invalidate_all();
    win.begin();
    let (w, h) = win.size();
    chrome.draw(&mut win.cv, ui);
    let body = chrome.body(w, h);
    view.paint(ui, &mut win.cv, body);
    win.present();
}

#[no_mangle]
#[link_section = ".text.start"]
pub extern "C" fn _start() -> ! {
    let arg = purec::proc::last_argument();
    let Some(mut view) = make_view(&arg) else {
        purec::write("usage: desk-app clock|calc|calendar\n");
        purec::exit(2);
    };
    if !vb::connect() {
        purec::write("desk-app: videod is not running\n");
        purec::exit(1);
    }
    let cfg = config::load_desktop();
    let (_, pal) = ui::pick_theme(&cfg);
    let mut ui = ui::build_ui(&cfg, pal, vb::screen_scale());
    let title_h = ui.px(36);
    let (bw, bh) = view.size(&ui);
    let (w, h) = (bw + 2, bh + title_h + 1);
    let Some(mut win) = Win::new(-1, -1, w, h, view.title(), vb::ROLE_NORMAL) else {
        purec::write("desk-app: cannot create the window\n");
        purec::exit(1);
    };
    let mut chrome = Chrome::new(view.title(), title_h);
    paint(&mut win, &mut ui, &chrome, view.as_mut());
    loop {
        let event = vb::next_event(TICK_MS);
        ui.now_ms = purec::time::uptime_ms();
        let mut redraw = false;
        match event {
            None => redraw = view.tick(&mut ui),
            Some(Event::Close { .. }) | Some(Event::Disconnect) => quit(),
            Some(Event::Focus { focused, .. }) => {
                chrome.focused = focused;
                redraw = true;
            }
            Some(Event::Screen { scale, .. }) => {
                ui.scale = scale as f32 / 100.0;
                ui.sizes = ui::sizes_for(&cfg, ui.scale);
                redraw = true;
            }
            Some(Event::Pointer { x, y, buttons, changed, wheel, .. }) => {
                let p = Pointer { x, y, buttons, changed, wheel };
                if p.pressed() {
                    match chrome.hit(w, x, y) {
                        ChromeHit::Close => quit(),
                        ChromeHit::Minimize => win.window.set_state(vb::STATE_MINIMIZED),
                        ChromeHit::Drag => win.window.start_move(),
                        ChromeHit::Body => {}
                    }
                }
                redraw |= chrome.set_hover(w, x, y);
                let body = chrome.body(w, h);
                redraw |= view.handle(&mut ui, &Input::Pointer(p), body);
            }
            Some(Event::Leave { .. }) => {
                redraw |= chrome.set_hover(w, -1, -1);
                redraw |= view.handle(&mut ui, &Input::Leave, Rect::default());
            }
            Some(Event::Key { key, mods, repeat, pressed: true, .. }) => {
                let k = Key::from_vb(key, mods, repeat);
                let body = chrome.body(w, h);
                redraw |= view.handle(&mut ui, &Input::Key(k), body);
            }
            Some(_) => {}
        }
        redraw |= view.tick(&mut ui);
        if redraw {
            paint(&mut win, &mut ui, &chrome, view.as_mut());
        }
    }
}
