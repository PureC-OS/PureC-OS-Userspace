#![no_std]
extern crate alloc;

mod alloc_impl;
pub mod audio;
pub mod fs;
pub mod net;
pub mod proc;
pub mod sys;
pub mod time;

use alloc::vec::Vec;

pub use sys::{exit, reboot, shutdown, sleep_ms, write, write_u64};

pub fn cstr(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + 1);
    out.extend_from_slice(text.as_bytes());
    out.push(0);
    out
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    write("purec panic");
    if let Some(loc) = info.location() {
        write(" at ");
        write(loc.file());
        write(":");
        write_u64(loc.line() as u64);
    }
    write("\n");
    exit(1);
}
