use alloc::string::String;
use alloc::vec::Vec;
use config::{DesktopConfig, MonitorConfig, Palette};
use ui::{IconCache, Sizes, Ui};

pub const ICON_DIR: &str = "/usr/share/icons/purec";
const FONT_FALLBACKS: [&str; 4] = [
    "/usr/share/fonts/purec/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
];

pub struct Env {
    pub cfg: DesktopConfig,
    pub monitor: MonitorConfig,
    pub ui: Ui,
    pub screen: (i32, i32),
    pub scale_pct: i32,
    pub theme_name: String,
    pub wallpaper: String,
}

fn load_font(primary: &str, fallbacks: &[&str]) -> Option<Vec<u8>> {
    if let Some(data) = purec::fs::read_file(primary) {
        if !data.is_empty() {
            return Some(data);
        }
    }
    for path in fallbacks {
        if let Some(data) = purec::fs::read_file(path) {
            if !data.is_empty() {
                return Some(data);
            }
        }
    }
    None
}

pub fn sizes_for(cfg: &DesktopConfig, scale: f32) -> Sizes {
    Sizes {
        small: cfg.fonts.small_size * scale,
        normal: cfg.fonts.ui_size * scale,
        title: cfg.fonts.title_size * scale,
    }
}

fn pick_theme(cfg: &DesktopConfig) -> (String, Palette) {
    let (legacy_theme, _) = config::legacy_appearance();
    let name = legacy_theme.unwrap_or_else(|| cfg.theme.clone());
    let theme = config::load_theme(&name);
    (name, theme.palette())
}

fn pick_wallpaper(cfg: &DesktopConfig) -> String {
    let (_, legacy) = config::legacy_appearance();
    legacy.unwrap_or_else(|| cfg.wallpaper.clone())
}

impl Env {
    pub fn load(screen: (i32, i32), scale_pct: i32) -> Env {
        let cfg = config::load_desktop();
        let monitor = config::load_monitor();
        let (theme_name, pal) = pick_theme(&cfg);
        let regular = load_font(&cfg.fonts.regular, &FONT_FALLBACKS);
        let bold = load_font(&cfg.fonts.bold, &[]);
        if regular.is_none() {
            purec::write("desktop: no usable TrueType font found\n");
        }
        let scale = scale_pct as f32 / 100.0;
        let ui = Ui {
            pal,
            fonts: gfx::Fonts::new(regular, bold),
            sizes: sizes_for(&cfg, scale),
            icons: IconCache::new(ICON_DIR),
            scale,
            now_ms: purec::time::uptime_ms(),
        };
        let wallpaper = pick_wallpaper(&cfg);
        Env { cfg, monitor, ui, screen, scale_pct, theme_name, wallpaper }
    }

    pub fn set_scale(&mut self, pct: i32) {
        self.scale_pct = pct.max(50);
        self.ui.scale = self.scale_pct as f32 / 100.0;
        self.ui.sizes = sizes_for(&self.cfg, self.ui.scale);
    }

    pub fn panel_height(&self) -> i32 {
        self.ui.px(self.cfg.panel.height.max(28))
    }

    pub fn refresh_appearance(&mut self) -> (bool, bool) {
        let (name, pal) = pick_theme(&self.cfg);
        let theme_changed = name != self.theme_name;
        if theme_changed {
            self.theme_name = name;
            self.ui.pal = pal;
        }
        let wp = pick_wallpaper(&self.cfg);
        let wp_changed = wp != self.wallpaper;
        if wp_changed {
            self.wallpaper = wp;
        }
        (theme_changed, wp_changed)
    }
}
