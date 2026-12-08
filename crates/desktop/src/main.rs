#![no_std]
#![no_main]
extern crate alloc;

mod app;
mod desk;
mod dnd;
mod entries;
mod env;
mod glyphs;
mod grid;
mod launch;
mod menu;
mod netstate;
mod netui;
mod panel;
mod popup;
mod tray;
mod volume;

use app::App;
use env::Env;

fn apply_monitor(env: &Env) {
    let m = &env.monitor;
    if !m.apply || m.width <= 0 || m.height <= 0 {
        return;
    }
    if (m.width, m.height) != env.screen || m.scale != env.scale_pct {
        if !vb::set_mode(m.width, m.height, m.scale) {
            purec::write("desktop: monitor.toml mode was not applied\n");
        }
    }
}

#[no_mangle]
#[link_section = ".text.start"]
pub extern "C" fn _start() -> ! {
    purec::write("desktop: starting\n");
    let mut tries = 0;
    while !vb::connect() {
        tries += 1;
        if tries > 50 {
            purec::write("desktop: videod is not running\n");
            purec::exit(1);
        }
        purec::sleep_ms(100);
    }
    let screen = vb::screen_size();
    let env = Env::load(screen, vb::screen_scale());
    apply_monitor(&env);
    let Some(mut app) = App::new(env) else {
        purec::write("desktop: cannot create the windows\n");
        purec::exit(1);
    };
    vb::tasks_subscribe();
    app.first_paint();
    loop {
        if let Some(ev) = vb::next_event(100) {
            app.on_event(ev);
            while let Some(ev) = vb::next_event(0) {
                app.on_event(ev);
            }
        }
        app.tick();
        app.paint();
    }
}
