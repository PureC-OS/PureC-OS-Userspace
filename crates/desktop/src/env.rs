use alloc::string::String;
use config::{DesktopConfig, MonitorConfig};
use ui::Ui;

pub struct Env {
    pub cfg: DesktopConfig,
    pub monitor: MonitorConfig,
    pub ui: Ui,
    pub screen: (i32, i32),
    pub scale_pct: i32,
    pub theme_name: String,
    pub wallpaper: String,
}

fn pick_wallpaper(cfg: &DesktopConfig) -> String {
    let (_, legacy) = config::legacy_appearance();
    legacy.unwrap_or_else(|| cfg.wallpaper.clone())
}

impl Env {
    pub fn load(screen: (i32, i32), scale_pct: i32) -> Env {
        let cfg = config::load_desktop();
        let monitor = config::load_monitor();
        let (theme_name, pal) = ui::pick_theme(&cfg);
        let ui = ui::build_ui(&cfg, pal, scale_pct);
        let wallpaper = pick_wallpaper(&cfg);
        Env { cfg, monitor, ui, screen, scale_pct, theme_name, wallpaper }
    }

    pub fn set_scale(&mut self, pct: i32) {
        self.scale_pct = pct.max(50);
        self.ui.scale = self.scale_pct as f32 / 100.0;
        self.ui.sizes = ui::sizes_for(&self.cfg, self.ui.scale);
    }

    pub fn panel_height(&self) -> i32 {
        self.ui.px(self.cfg.panel.height.max(28))
    }

    pub fn refresh_appearance(&mut self) -> (bool, bool) {
        let (name, pal) = ui::pick_theme(&self.cfg);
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
