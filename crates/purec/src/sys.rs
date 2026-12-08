use core::ffi::c_char;

unsafe extern "C" {
    fn pc_write(text: *const c_char);
    fn pc_write_u64(value: u64);
    fn pc_sleep(milliseconds: u32);
    fn pc_exit(status: i32) -> !;
    fn pc_reboot();
    fn pc_shutdown();
    fn pc_syscall(number: u64, arg1: u64, arg2: u64, arg3: u64) -> i64;
}

pub fn write(text: &str) {
    let mut chunk = [0 as c_char; 121];
    for part in text.as_bytes().chunks(120) {
        for (i, &b) in part.iter().enumerate() {
            chunk[i] = b as c_char;
        }
        chunk[part.len()] = 0;
        unsafe { pc_write(chunk.as_ptr()) };
    }
}

pub fn write_u64(value: u64) {
    unsafe { pc_write_u64(value) }
}

pub fn sleep_ms(ms: u32) {
    unsafe { pc_sleep(ms) }
}

pub fn exit(status: i32) -> ! {
    unsafe { pc_exit(status) }
}

pub fn reboot() -> ! {
    unsafe {
        pc_reboot();
        pc_exit(0)
    }
}

pub fn shutdown() -> ! {
    unsafe {
        pc_shutdown();
        pc_exit(0)
    }
}

pub unsafe fn syscall(number: u64, a: u64, b: u64, c: u64) -> i64 {
    unsafe { pc_syscall(number, a, b, c) }
}
