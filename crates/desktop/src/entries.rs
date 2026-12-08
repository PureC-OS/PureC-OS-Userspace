use alloc::string::String;
use alloc::vec::Vec;
use purec::fs;

pub const APPLICATIONS_DIR: &str = "/usr/share/applications";
pub const INSTALL_MARKER: &str = "/purec/install.cfg";
pub const SHORTCUTS_REL: &str = "desktop/shortcuts";

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub builtin: String,
    pub icon: String,
    pub color: u32,
    pub symbol: String,
}

fn parse_color(text: &str) -> Option<u32> {
    let t = text.trim();
    let t = t.strip_prefix('#').or_else(|| t.strip_prefix("0x")).or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    u32::from_str_radix(t, 16).ok().map(|v| 0xFF00_0000 | (v & 0xFF_FFFF))
}

pub fn parse(id: &str, text: &str) -> Option<Entry> {
    let mut in_section = false;
    let mut seen = false;
    let mut e = Entry {
        id: id.into(),
        name: String::new(),
        exec: String::new(),
        builtin: String::new(),
        icon: String::new(),
        color: 0xFF89B4FA,
        symbol: String::new(),
    };
    let mut hidden = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            in_section = line.eq_ignore_ascii_case("[Desktop Entry]");
            seen |= in_section;
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        match k.to_ascii_lowercase().as_str() {
            "name" => e.name = v.into(),
            "exec" => e.exec = v.split_whitespace().next().unwrap_or("").into(),
            "builtin" => e.builtin = v.into(),
            "icon" => {
                let base = v.rsplit('/').next().unwrap_or(v);
                e.icon = base.strip_suffix(".icn").unwrap_or(base).into();
            }
            "iconcolor" | "color" => {
                if let Some(c) = parse_color(v) {
                    e.color = c;
                }
            }
            "icontext" | "symbol" => e.symbol = v.into(),
            "nodisplay" | "hidden" => hidden = v.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }
    if !seen || hidden || e.name.is_empty() || (e.exec.is_empty() && e.builtin.is_empty()) {
        return None;
    }
    if e.icon.is_empty() {
        e.icon = id.into();
    }
    if e.symbol.is_empty() {
        e.symbol = e.name.chars().take(2).collect();
    }
    Some(e)
}

fn scan_dir(dir: &str, out: &mut Vec<Entry>) {
    let mut items = fs::list_dir(dir);
    items.sort_by(|a, b| a.name.cmp(&b.name));
    for item in items {
        let Some(stem) = item.name.strip_suffix(".desktop") else {
            continue;
        };
        let path = alloc::format!("{}/{}", dir, item.name);
        let Some(text) = fs::read_text(&path) else {
            continue;
        };
        if let Some(entry) = parse(stem, &text) {
            if entry.exec.ends_with("desktop-rs") || out.iter().any(|o| o.id == entry.id) {
                continue;
            }
            out.push(entry);
        }
    }
}

pub fn shortcuts_dir() -> Option<String> {
    let cp = fs::config_path(SHORTCUTS_REL, true)?;
    Some(cp.path)
}

pub fn scan() -> Vec<Entry> {
    let mut out = Vec::new();
    scan_dir(APPLICATIONS_DIR, &mut out);
    if let Some(dir) = shortcuts_dir() {
        scan_dir(&dir, &mut out);
    }
    if fs::exists(INSTALL_MARKER) {
        out.retain(|e| e.exec != "/bin/installer");
    }
    out
}

pub fn contains_ci(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let h = hay.to_lowercase();
    let n = needle.to_lowercase();
    h.contains(n.as_str())
}
