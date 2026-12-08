use crate::netstate::NetSnapshot;
use alloc::string::String;
use purec::time::{self, Battery, DateTime};

pub struct Tray {
    pub net: NetSnapshot,
    pub volume: u32,
    pub muted: bool,
    pub battery: Option<Battery>,
    pub now: Option<DateTime>,
    net_at: u64,
    vol_at: u64,
    bat_at: u64,
    pub has_battery_probe: bool,
}

impl Tray {
    pub fn new() -> Tray {
        let mut t = Tray {
            net: NetSnapshot::read(),
            volume: purec::audio::volume(),
            muted: purec::audio::muted(),
            battery: time::battery(),
            now: time::local_now(),
            net_at: 0,
            vol_at: 0,
            bat_at: 0,
            has_battery_probe: true,
        };
        let n = time::uptime_ms();
        t.net_at = n;
        t.vol_at = n;
        t.bat_at = n;
        t
    }

    pub fn poll(&mut self, now_ms: u64, fast_net: bool) -> bool {
        let mut changed = false;
        let net_every = if fast_net { 1000 } else { 3000 };
        if now_ms.wrapping_sub(self.net_at) >= net_every {
            self.net_at = now_ms;
            let snap = NetSnapshot::read();
            if !snap.same(&self.net) {
                self.net = snap;
                changed = true;
            }
        }
        if now_ms.wrapping_sub(self.vol_at) >= 1000 {
            self.vol_at = now_ms;
            let (v, m) = (purec::audio::volume(), purec::audio::muted());
            if v != self.volume || m != self.muted {
                self.volume = v;
                self.muted = m;
                changed = true;
            }
        }
        if now_ms.wrapping_sub(self.bat_at) >= 10000 {
            self.bat_at = now_ms;
            let b = time::battery();
            if b != self.battery {
                self.battery = b;
                changed = true;
            }
        }
        let t = time::local_now();
        if t != self.now {
            self.now = t;
            changed = true;
        }
        changed
    }

    pub fn force_net(&mut self) {
        self.net = NetSnapshot::read();
    }
}

pub const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub fn format_time(t: &Option<DateTime>, twelve: bool, seconds: bool) -> String {
    let Some(t) = t else {
        return "--:--".into();
    };
    let (h, suffix) = if twelve {
        (if t.hour % 12 == 0 { 12 } else { t.hour % 12 }, if t.hour >= 12 { " PM" } else { " AM" })
    } else {
        (t.hour, "")
    };
    if seconds {
        alloc::format!("{:02}:{:02}:{:02}{}", h, t.minute, t.second, suffix)
    } else {
        alloc::format!("{:02}:{:02}{}", h, t.minute, suffix)
    }
}

pub fn format_date(t: &Option<DateTime>) -> String {
    match t {
        Some(t) => alloc::format!("{} {} {}", WEEKDAYS[t.weekday as usize % 7], t.day, MONTHS[(t.month as usize + 11) % 12]),
        None => String::new(),
    }
}
