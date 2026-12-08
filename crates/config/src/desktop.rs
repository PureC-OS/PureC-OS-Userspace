use alloc::string::String;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FontConfig {
    pub regular: String,
    pub bold: String,
    pub ui_size: f32,
    pub small_size: f32,
    pub title_size: f32,
    pub icon_label_size: f32,
    pub clock_size: f32,
}

impl Default for FontConfig {
    fn default() -> Self {
        FontConfig {
            regular: "/usr/share/fonts/purec/DejaVuSans.ttf".into(),
            bold: "/usr/share/fonts/purec/DejaVuSans-Bold.ttf".into(),
            ui_size: 14.0,
            small_size: 12.0,
            title_size: 16.0,
            icon_label_size: 12.0,
            clock_size: 14.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct IconConfig {
    pub cell_width: i32,
    pub cell_height: i32,
    pub spacing: i32,
    pub size: i32,
    pub margin: i32,
}

impl Default for IconConfig {
    fn default() -> Self {
        IconConfig { cell_width: 96, cell_height: 100, spacing: 6, size: 48, margin: 12 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelConfig {
    pub position: String,
    pub height: i32,
}

impl Default for PanelConfig {
    fn default() -> Self {
        PanelConfig { position: "bottom".into(), height: 44 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ClockConfig {
    pub format: String,
    pub seconds: bool,
    pub show_date: bool,
}

impl Default for ClockConfig {
    fn default() -> Self {
        ClockConfig { format: "24h".into(), seconds: false, show_date: true }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopConfig {
    pub theme: String,
    pub wallpaper: String,
    pub wallpaper_mode: String,
    pub fonts: FontConfig,
    pub icons: IconConfig,
    pub panel: PanelConfig,
    pub clock: ClockConfig,
}

impl Default for DesktopConfig {
    fn default() -> Self {
        DesktopConfig {
            theme: "catppuccin-dark".into(),
            wallpaper: "/usr/share/wallpapers/wp07.png".into(),
            wallpaper_mode: "cover".into(),
            fonts: FontConfig::default(),
            icons: IconConfig::default(),
            panel: PanelConfig::default(),
            clock: ClockConfig::default(),
        }
    }
}

impl DesktopConfig {
    pub fn panel_at_top(&self) -> bool {
        self.panel.position == "top"
    }
}
