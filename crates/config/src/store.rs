use crate::{DesktopConfig, IconsFile, MonitorConfig, Theme};
use alloc::format;
use alloc::string::{String, ToString};
use purec::fs;
use serde::de::DeserializeOwned;
use serde::Serialize;

pub const USER_DIR: &str = "desktop";
const SYSTEM_DIRS: [&str; 2] = ["/config/desktop", "/usr/share/purec/desktop"];

fn find(rel: &str) -> Option<String> {
    if let Some(cp) = fs::config_path(&format!("{}/{}", USER_DIR, rel), false) {
        if cp.user && fs::exists(&cp.path) {
            return Some(cp.path);
        }
    }
    for dir in SYSTEM_DIRS {
        let path = format!("{}/{}", dir, rel);
        if fs::exists(&path) {
            return Some(path);
        }
    }
    None
}

fn load<T: DeserializeOwned + Default>(rel: &str) -> T {
    let Some(path) = find(rel) else {
        return T::default();
    };
    let Some(text) = fs::read_text(&path) else {
        return T::default();
    };
    match toml::from_str::<T>(&text) {
        Ok(v) => v,
        Err(e) => {
            purec::write(&format!("desktop: {}: {}\n", path, e.message()));
            T::default()
        }
    }
}

fn save<T: Serialize>(rel: &str, value: &T) -> bool {
    let Some(cp) = fs::config_path(&format!("{}/{}", USER_DIR, rel), true) else {
        return false;
    };
    fs::make_dirs(fs::parent(&cp.path));
    match toml::to_string(value) {
        Ok(text) => fs::write_file(&cp.path, text.as_bytes()),
        Err(_) => false,
    }
}

pub fn load_desktop() -> DesktopConfig {
    load("desktop.toml")
}

pub fn save_desktop(cfg: &DesktopConfig) -> bool {
    save("desktop.toml", cfg)
}

pub fn load_monitor() -> MonitorConfig {
    load("monitor.toml")
}

pub fn save_monitor(cfg: &MonitorConfig) -> bool {
    save("monitor.toml", cfg)
}

pub fn load_icons() -> IconsFile {
    load("icons.toml")
}

pub fn save_icons(file: &IconsFile) -> bool {
    save("icons.toml", file)
}

pub fn load_theme(name: &str) -> Theme {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    if safe.is_empty() {
        return Theme::default();
    }
    match find(&format!("themes/{}.toml", safe)) {
        Some(path) => match fs::read_text(&path).map(|t| toml::from_str::<Theme>(&t)) {
            Some(Ok(mut t)) => {
                if t.name.is_empty() {
                    t.name = safe;
                }
                t
            }
            _ => Theme::default(),
        },
        None => Theme::default(),
    }
}

pub fn legacy_appearance() -> (Option<String>, Option<String>) {
    let Some(cp) = fs::config_path("appear.ini", false) else {
        return (None, None);
    };
    let Some(text) = fs::read_text(&cp.path) else {
        return (None, None);
    };
    let (mut theme, mut wallpaper) = (None, None);
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("theme=") {
            if !v.is_empty() {
                theme = Some(v.to_string());
            }
        } else if let Some(v) = line.strip_prefix("wallpaper=") {
            if !v.is_empty() {
                wallpaper = Some(v.to_string());
            }
        }
    }
    (theme, wallpaper)
}
