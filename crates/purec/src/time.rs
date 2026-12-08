use crate::sys::syscall;

const SYS_TIME_GET: u64 = 210;
const SYS_BATTERY_INFO: u64 = 218;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct TimeInfo {
    unix_seconds: i64,
    millis: u32,
    tz_minutes: i32,
    uptime_ms: u64,
    source: u32,
    reserved: u32,
}

#[repr(C)]
struct BatteryInfo {
    present: u32,
    percent: u32,
    charging: u32,
    remaining_minutes: u32,
    voltage_mv: u32,
    current_ma: u32,
    name: [u8; 32],
    status_text: [u8; 32],
}

fn read() -> Option<TimeInfo> {
    let mut info = TimeInfo::default();
    let rc = unsafe { syscall(SYS_TIME_GET, &mut info as *mut TimeInfo as u64, 0, 0) };
    if rc < 0 {
        None
    } else {
        Some(info)
    }
}

pub fn uptime_ms() -> u64 {
    read().map_or(0, |i| i.uptime_ms)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DateTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub weekday: u32,
}

pub fn local_now() -> Option<DateTime> {
    let info = read()?;
    if info.source == 0 || info.unix_seconds <= 0 {
        return None;
    }
    Some(from_epoch(info.unix_seconds + info.tz_minutes as i64 * 60))
}

pub fn from_epoch(seconds: i64) -> DateTime {
    let days = seconds.div_euclid(86400);
    let rem = seconds.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    DateTime {
        year: year as i32,
        month: month as u32,
        day: day as u32,
        hour: (rem / 3600) as u32,
        minute: (rem / 60 % 60) as u32,
        second: (rem % 60) as u32,
        weekday: (days + 4).rem_euclid(7) as u32,
    }
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

pub fn weekday_of(year: i32, month: u32, day: u32) -> u32 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let m = month as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    (days + 4).rem_euclid(7) as u32
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    pub percent: u32,
    pub charging: bool,
}

pub fn battery() -> Option<Battery> {
    let mut info = BatteryInfo {
        present: 0,
        percent: 0,
        charging: 0,
        remaining_minutes: 0,
        voltage_mv: 0,
        current_ma: 0,
        name: [0; 32],
        status_text: [0; 32],
    };
    let rc = unsafe { syscall(SYS_BATTERY_INFO, &mut info as *mut BatteryInfo as u64, 0, 0) };
    if rc < 0 || info.present == 0 || info.percent > 100 {
        return None;
    }
    Some(Battery { percent: info.percent, charging: info.charging != 0 })
}

pub fn to_epoch(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146097 + doe - 719468) * 86400 + hour as i64 * 3600 + minute as i64 * 60 + second as i64
}

unsafe extern "C" {
    fn pc_time_set(unix_seconds: i64, tz_minutes: i32) -> i32;
}

pub fn set_local(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> bool {
    let tz = read().map_or(0, |i| i.tz_minutes);
    let unix = to_epoch(year, month, day, hour, minute, second) - tz as i64 * 60;
    unsafe { pc_time_set(unix, tz) >= 0 }
}
