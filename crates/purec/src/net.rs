use crate::cstr;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::c_char;

const SSID_CAP: usize = 33;
const IF_MAX: usize = 8;
const SCAN_MAX: usize = 32;

pub const SECURITY_OPEN: u8 = 0;
pub const STATE_DISCONNECTED: u32 = 0;
pub const STATE_SCANNING: u32 = 1;
pub const STATE_CONNECTING: u32 = 2;
pub const STATE_CONNECTED: u32 = 3;
pub const STATE_FAILED: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct NetIfInfo {
    name: [u8; 16],
    mac: [u8; 6],
    mtu: u16,
    link_up: u32,
    has_ip: u32,
    ip_address: u32,
    netmask: u32,
    gateway: u32,
    dns_server: u32,
    dhcp_bound: u32,
    rx_packets: u64,
    tx_packets: u64,
    rx_bytes: u64,
    tx_bytes: u64,
    rx_dropped: u64,
    tx_dropped: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WifiNetworkInfo {
    ssid: [u8; SSID_CAP],
    bssid: [u8; 6],
    rssi: i8,
    channel: u8,
    security: u8,
    reserved: u8,
}

#[repr(C)]
struct WifiStatusInfo {
    state: u32,
    connected: u32,
    ssid: [u8; SSID_CAP],
    bssid: [u8; 6],
    rssi: i8,
    channel: u8,
    security: u8,
    reserved: u8,
    last_error: i32,
    ip_address: u32,
    mac: [u8; 6],
    interface_name: [u8; 16],
    scan_count: u32,
    last_scan_ms: u64,
    has_device: u32,
}

unsafe extern "C" {
    fn pc_wifi_scan() -> i32;
    fn pc_wifi_list(networks: *mut WifiNetworkInfo, capacity: u32) -> i32;
    fn pc_wifi_connect(ssid: *const c_char, password: *const c_char) -> i32;
    fn pc_wifi_disconnect() -> i32;
    fn pc_wifi_status(status: *mut WifiStatusInfo) -> bool;
    fn pc_net_if_list(infos: *mut NetIfInfo, capacity: u32) -> i32;
}

#[derive(Clone, PartialEq, Eq, Default)]
pub struct WifiStatus {
    pub device: bool,
    pub connected: bool,
    pub state: u32,
    pub ssid: String,
    pub rssi: i8,
    pub security: u8,
    pub last_error: i32,
    pub ip: u32,
}

#[derive(Clone, PartialEq, Eq)]
pub struct WifiNet {
    pub ssid: String,
    pub rssi: i8,
    pub channel: u8,
    pub security: u8,
}

impl WifiNet {
    pub fn is_open(&self) -> bool {
        self.security == SECURITY_OPEN
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Wired {
    pub link: bool,
    pub ip: u32,
}

fn text_of(raw: &[u8]) -> String {
    let n = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..n]).into_owned()
}

pub fn wifi_status() -> WifiStatus {
    let mut info: WifiStatusInfo = unsafe { core::mem::zeroed() };
    let ok = unsafe { pc_wifi_status(&mut info) };
    if !ok || info.has_device == 0 {
        return WifiStatus::default();
    }
    WifiStatus {
        device: true,
        connected: info.connected != 0,
        state: info.state,
        ssid: text_of(&info.ssid),
        rssi: info.rssi,
        security: info.security,
        last_error: info.last_error,
        ip: info.ip_address,
    }
}

pub fn wifi_scan() -> i32 {
    unsafe { pc_wifi_scan() }
}

pub fn wifi_list() -> Vec<WifiNet> {
    let mut raw: Vec<WifiNetworkInfo> = alloc::vec![unsafe { core::mem::zeroed() }; SCAN_MAX];
    let n = unsafe { pc_wifi_list(raw.as_mut_ptr(), SCAN_MAX as u32) };
    if n <= 0 {
        return Vec::new();
    }
    let mut out: Vec<WifiNet> = Vec::new();
    for info in raw.iter().take((n as usize).min(SCAN_MAX)) {
        let ssid = text_of(&info.ssid);
        if ssid.is_empty() {
            continue;
        }
        let net = WifiNet { ssid, rssi: info.rssi, channel: info.channel, security: info.security };
        match out.iter_mut().find(|e| e.ssid == net.ssid) {
            Some(existing) => {
                if net.rssi > existing.rssi {
                    *existing = net;
                }
            }
            None => out.push(net),
        }
    }
    out.sort_by(|a, b| b.rssi.cmp(&a.rssi));
    out
}

pub fn wifi_connect(ssid: &str, password: &str) -> i32 {
    let s = cstr(ssid);
    let p = cstr(password);
    unsafe { pc_wifi_connect(s.as_ptr() as *const c_char, p.as_ptr() as *const c_char) }
}

pub fn wifi_disconnect() -> i32 {
    unsafe { pc_wifi_disconnect() }
}

pub fn wired() -> Option<Wired> {
    let mut list: Vec<NetIfInfo> = alloc::vec![unsafe { core::mem::zeroed() }; IF_MAX];
    let n = unsafe { pc_net_if_list(list.as_mut_ptr(), IF_MAX as u32) };
    if n <= 0 {
        return None;
    }
    let mut best: Option<Wired> = None;
    for info in list.iter().take((n as usize).min(IF_MAX)) {
        let name = &info.name;
        if name.starts_with(b"wl") || name.starts_with(b"lo\0") || name[0] == 0 {
            continue;
        }
        let candidate = Wired { link: info.link_up != 0, ip: if info.has_ip != 0 { info.ip_address } else { 0 } };
        best = match best {
            Some(prev) if prev.ip != 0 || (prev.link && !candidate.link) => Some(prev),
            _ => Some(candidate),
        };
    }
    best
}

pub fn format_ip(ip: u32) -> String {
    alloc::format!("{}.{}.{}.{}", ip & 255, (ip >> 8) & 255, (ip >> 16) & 255, (ip >> 24) & 255)
}
