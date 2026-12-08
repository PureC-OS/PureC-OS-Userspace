#![no_std]
extern crate alloc;

mod desktop;
mod icons;
mod monitor;
mod store;
mod theme;

pub use desktop::{ClockConfig, DesktopConfig, FontConfig, IconConfig, PanelConfig};
pub use icons::{IconPlacement, IconsFile};
pub use monitor::MonitorConfig;
pub use store::{legacy_appearance, load_desktop, load_icons, load_monitor, load_theme, save_desktop, save_icons, save_monitor, USER_DIR};
pub use theme::{Palette, Theme};
