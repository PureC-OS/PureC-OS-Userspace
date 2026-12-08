use crate::entries::Entry;
use alloc::vec::Vec;
use purec::proc;

pub const DESK_APP: &str = "/usr/bin/desk-app";
const COOLDOWN_MS: u64 = 500;

pub struct Launcher {
    children: Vec<i32>,
    last: u64,
}

impl Launcher {
    pub fn new() -> Launcher {
        Launcher { children: Vec::new(), last: 0 }
    }

    pub fn launch(&mut self, entry: &Entry, now: u64) {
        if now.wrapping_sub(self.last) < COOLDOWN_MS {
            return;
        }
        self.last = now;
        let pid = if !entry.exec.is_empty() {
            proc::exec(&entry.exec)
        } else if matches!(entry.builtin.as_str(), "clock" | "calc" | "calendar") {
            proc::exec_with_args(DESK_APP, &entry.builtin)
        } else {
            -1
        };
        if pid > 0 {
            self.children.push(pid);
        }
    }

    pub fn reap(&mut self) -> bool {
        let before = self.children.len();
        self.children.retain(|&pid| proc::wait(pid, true).is_none());
        self.children.len() != before
    }
}

pub fn power(restart: bool) -> ! {
    let verb = if restart { "reboot" } else { "poweroff" };
    let pid = proc::exec_with_args("/bin/systemctl", verb);
    if pid > 0 {
        proc::wait(pid, false);
        purec::sleep_ms(3000);
    }
    if restart {
        purec::reboot();
    }
    purec::shutdown();
}
