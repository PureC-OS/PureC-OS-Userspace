use alloc::string::String;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub name: String,
    pub background: String,
    pub surface: String,
    pub surface_hover: String,
    pub panel: String,
    pub text: String,
    pub text2: String,
    pub accent: String,
    pub accent_text: String,
    pub success: String,
    pub warning: String,
    pub error: String,
    pub selection: String,
    pub border: String,
    pub corner_radius: i32,
    pub shadow: String,
    pub shadow_size: i32,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            name: "catppuccin-dark".into(),
            background: "#181825".into(),
            surface: "#1E1E2E".into(),
            surface_hover: "#313244".into(),
            panel: "#11111B".into(),
            text: "#CDD6F4".into(),
            text2: "#9399B2".into(),
            accent: "#89B4FA".into(),
            accent_text: "#11111B".into(),
            success: "#A6E3A1".into(),
            warning: "#F9E2AF".into(),
            error: "#F38BA8".into(),
            selection: "#89B4FA".into(),
            border: "#45475A".into(),
            corner_radius: 8,
            shadow: "#000000".into(),
            shadow_size: 10,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub background: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub panel: u32,
    pub text: u32,
    pub text2: u32,
    pub accent: u32,
    pub accent_text: u32,
    pub success: u32,
    pub warning: u32,
    pub error: u32,
    pub selection: u32,
    pub border: u32,
    pub shadow: u32,
    pub radius: i32,
    pub shadow_size: i32,
}

fn parse_hex(text: &str, fallback: u32) -> u32 {
    let t = text.trim().trim_start_matches('#');
    let t = t.strip_prefix("0x").unwrap_or(t);
    let Ok(v) = u32::from_str_radix(t, 16) else {
        return fallback;
    };
    match t.len() {
        6 => 0xFF00_0000 | v,
        8 => ((v & 0xFF) << 24) | (v >> 8),
        _ => fallback,
    }
}

impl Theme {
    pub fn palette(&self) -> Palette {
        let d = Theme::default();
        let p = |v: &str, f: &str| parse_hex(v, parse_hex(f, 0xFF00_0000));
        Palette {
            background: p(&self.background, &d.background),
            surface: p(&self.surface, &d.surface),
            surface_hover: p(&self.surface_hover, &d.surface_hover),
            panel: p(&self.panel, &d.panel),
            text: p(&self.text, &d.text),
            text2: p(&self.text2, &d.text2),
            accent: p(&self.accent, &d.accent),
            accent_text: p(&self.accent_text, &d.accent_text),
            success: p(&self.success, &d.success),
            warning: p(&self.warning, &d.warning),
            error: p(&self.error, &d.error),
            selection: p(&self.selection, &d.selection),
            border: p(&self.border, &d.border),
            shadow: {
                let c = p(&self.shadow, &d.shadow);
                if c >> 24 == 255 {
                    (150 << 24) | (c & 0xFFFFFF)
                } else {
                    c
                }
            },
            radius: self.corner_radius.clamp(0, 24),
            shadow_size: self.shadow_size.clamp(0, 32),
        }
    }
}
