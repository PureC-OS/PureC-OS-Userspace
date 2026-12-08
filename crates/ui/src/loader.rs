use crate::icons::IconCache;
use crate::ui::{Sizes, Ui};
use alloc::string::String;
use alloc::vec::Vec;
use config::{DesktopConfig, Palette};

pub const ICON_DIR: &str = "/usr/share/icons/purec";
const FONT_FALLBACKS: [&str; 4] = [
    "/usr/share/fonts/purec/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
];

fn load_font(primary: &str, fallbacks: &[&str]) -> Option<Vec<u8>> {
    for path in core::iter::once(primary).chain(fallbacks.iter().copied()) {
        if let Some(data) = purec::fs::read_file(path) {
            if !data.is_empty() {
                return Some(data);
            }
        }
    }
    None
}

pub fn sizes_for(cfg: &DesktopConfig, scale: f32) -> Sizes {
    Sizes { small: cfg.fonts.small_size * scale, normal: cfg.fonts.ui_size * scale, title: cfg.fonts.title_size * scale }
}

pub fn pick_theme(cfg: &DesktopConfig) -> (String, Palette) {
    let (legacy_theme, _) = config::legacy_appearance();
    let name = legacy_theme.unwrap_or_else(|| cfg.theme.clone());
    let palette = config::load_theme(&name).palette();
    (name, palette)
}

pub fn build(cfg: &DesktopConfig, pal: Palette, scale_pct: i32) -> Ui {
    let regular = load_font(&cfg.fonts.regular, &FONT_FALLBACKS);
    let bold = load_font(&cfg.fonts.bold, &[]);
    if regular.is_none() {
        purec::write("desktop: no usable TrueType font found\n");
    }
    let scale = scale_pct as f32 / 100.0;
    Ui {
        pal,
        fonts: gfx::Fonts::new(regular, bold),
        sizes: sizes_for(cfg, scale),
        icons: IconCache::new(ICON_DIR),
        scale,
        now_ms: purec::time::uptime_ms(),
    }
}
