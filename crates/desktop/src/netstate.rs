use purec::net::{self, WifiNet, WifiStatus, Wired};

pub struct NetSnapshot {
    pub wifi: WifiStatus,
    pub wired: Option<Wired>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    Wifi(i8),
    Ethernet,
    Connecting,
    WifiOff,
    None,
}

impl NetSnapshot {
    pub fn read() -> NetSnapshot {
        NetSnapshot { wifi: net::wifi_status(), wired: net::wired() }
    }

    pub fn kind(&self) -> LinkKind {
        if self.wifi.connected {
            return LinkKind::Wifi(self.wifi.rssi);
        }
        if self.wired.is_some_and(|w| w.link) {
            return LinkKind::Ethernet;
        }
        if self.wifi.device && self.wifi.state == net::STATE_CONNECTING {
            return LinkKind::Connecting;
        }
        if self.wifi.device {
            LinkKind::WifiOff
        } else {
            LinkKind::None
        }
    }

    pub fn same(&self, o: &NetSnapshot) -> bool {
        self.wifi == o.wifi && self.wired == o.wired
    }
}

pub fn signal_icon(rssi: i8) -> &'static str {
    if rssi >= -55 {
        "wifi-4"
    } else if rssi >= -67 {
        "wifi-3"
    } else if rssi >= -78 {
        "wifi-2"
    } else {
        "wifi-1"
    }
}

impl LinkKind {
    pub fn icon(self) -> &'static str {
        match self {
            LinkKind::Wifi(rssi) => signal_icon(rssi),
            LinkKind::Ethernet => "ethernet",
            LinkKind::Connecting => "wifi-none",
            LinkKind::WifiOff => "wifi-off",
            LinkKind::None => "net-off",
        }
    }
}

pub fn same_nets(a: &[WifiNet], b: &[WifiNet]) -> bool {
    a == b
}
