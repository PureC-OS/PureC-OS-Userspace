use crate::entries::{self, Entry};
use crate::env::Env;
use crate::grid::{Cell, Grid, Layout};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use config::IconPlacement;
use gfx::{argb, mix, with_alpha, Image, Rect, WallpaperMode};
use ui::{Align, Input, Key, Pointer, Special, Win};

const DOUBLE_CLICK_MS: u64 = 450;
const DRAG_THRESHOLD: i32 = 6;

pub enum DeskAction {
    None,
    Launch(usize),
}

struct Drag {
    index: usize,
    sx: i32,
    sy: i32,
    cx: i32,
    cy: i32,
    active: bool,
}

pub struct Desk {
    pub win: Win,
    pub entries: Vec<Entry>,
    layout: Layout,
    saved: Vec<IconPlacement>,
    selected: Vec<usize>,
    focus: Option<usize>,
    drag: Option<Drag>,
    band: Option<(i32, i32, i32, i32)>,
    last_click: Option<(usize, u64)>,
    wallpaper: Option<Image>,
    area: Rect,
}

fn luminance(c: u32) -> u32 {
    (((c >> 16) & 255) * 299 + ((c >> 8) & 255) * 587 + (c & 255) * 114) / 1000
}

impl Desk {
    pub fn new(env: &mut Env, win: Win, area: Rect) -> Desk {
        let saved = config::load_icons().icon;
        let grid = Grid::new(area, 1, 1);
        let mut desk = Desk {
            win,
            entries: Vec::new(),
            layout: Layout { grid, cells: Vec::new() },
            saved,
            selected: Vec::new(),
            focus: None,
            drag: None,
            band: None,
            last_click: None,
            wallpaper: None,
            area,
        };
        desk.reload_entries(env);
        desk.reload_wallpaper(env);
        desk
    }

    fn grid(&self, env: &Env) -> Grid {
        let ic = &env.cfg.icons;
        let m = env.ui.px(ic.margin);
        let area = self.area.inset_xy(m, m);
        Grid::new(area, env.ui.px(ic.cell_width + ic.spacing), env.ui.px(ic.cell_height + ic.spacing))
    }

    fn wanted(&self) -> Vec<Option<Cell>> {
        self.entries
            .iter()
            .map(|e| self.saved.iter().find(|s| s.id == e.id).map(|s| Cell { col: s.col, row: s.row }))
            .collect()
    }

    pub fn reload_entries(&mut self, env: &Env) {
        self.entries = entries::scan();
        self.selected.clear();
        self.focus = None;
        self.relayout(env);
    }

    pub fn set_area(&mut self, env: &Env, area: Rect) {
        self.area = area;
        self.relayout(env);
    }

    pub fn relayout(&mut self, env: &Env) {
        let grid = self.grid(env);
        let wanted = self.wanted();
        self.layout = Layout::place(grid, &wanted);
        self.drag = None;
        self.band = None;
        self.win.invalidate_all();
    }

    pub fn reload_wallpaper(&mut self, env: &Env) {
        let (w, h) = self.win.size();
        let mode = WallpaperMode::parse(&env.cfg.wallpaper_mode);
        self.wallpaper = purec::fs::read_file(&env.wallpaper)
            .and_then(|data| Image::from_png(&data))
            .map(|img| img.for_screen(w as usize, h as usize, mode, env.ui.pal.background));
        if self.wallpaper.is_none() {
            purec::write("desktop: wallpaper not loaded\n");
        }
        self.win.invalidate_all();
    }

    fn persist(&mut self) {
        for (e, c) in self.entries.iter().zip(self.layout.cells.iter()) {
            let Some(c) = c else {
                continue;
            };
            match self.saved.iter_mut().find(|s| s.id == e.id) {
                Some(s) => {
                    s.col = c.col;
                    s.row = c.row;
                }
                None => self.saved.push(IconPlacement { id: e.id.clone(), col: c.col, row: c.row }),
            }
        }
        config::save_icons(&config::IconsFile { icon: self.saved.clone() });
    }

    fn icon_at(&self, x: i32, y: i32) -> Option<usize> {
        self.layout.cells.iter().enumerate().find_map(|(i, c)| {
            let c = (*c)?;
            if self.layout.grid.rect(c).contains(x, y) {
                Some(i)
            } else {
                None
            }
        })
    }

    fn cell_rect(&self, i: usize) -> Option<Rect> {
        self.layout.cells[i].map(|c| self.layout.grid.rect(c))
    }

    fn inv_icon(&mut self, i: usize) {
        if let Some(r) = self.cell_rect(i) {
            self.win.invalidate(r.inset(-2));
        }
    }

    fn select_only(&mut self, i: Option<usize>) {
        let old = core::mem::take(&mut self.selected);
        for o in old {
            self.inv_icon(o);
        }
        if let Some(i) = i {
            self.selected.push(i);
            self.inv_icon(i);
        }
        self.focus = i;
    }

    fn ghost_rect(&self, d: &Drag) -> Option<Rect> {
        self.cell_rect(d.index).map(|r| r.offset(d.cx - d.sx, d.cy - d.sy))
    }

    fn target_rect(&self, d: &Drag) -> Option<Rect> {
        let from = self.cell_rect(d.index)?;
        let target = self.layout.grid.nearest(from.center_x() + d.cx - d.sx, from.center_y() + d.cy - d.sy);
        Some(self.layout.grid.rect(target))
    }

    fn band_rect(b: (i32, i32, i32, i32)) -> Rect {
        Rect::new(b.0.min(b.2), b.1.min(b.3), (b.0 - b.2).abs() + 1, (b.1 - b.3).abs() + 1)
    }

    pub fn handle(&mut self, env: &Env, input: &Input) -> DeskAction {
        match input {
            Input::Pointer(p) => self.pointer(env, p),
            Input::Key(k) => self.key(k),
            Input::Leave => DeskAction::None,
        }
    }

    fn key(&mut self, k: &Key) -> DeskAction {
        let (dc, dr) = match k.special {
            Special::Left => (-1, 0),
            Special::Right => (1, 0),
            Special::Up => (0, -1),
            Special::Down => (0, 1),
            Special::Enter => {
                return match self.focus {
                    Some(i) => DeskAction::Launch(i),
                    None => DeskAction::None,
                };
            }
            Special::Escape => {
                self.select_only(None);
                return DeskAction::None;
            }
            _ => return DeskAction::None,
        };
        let next = match self.focus.and_then(|i| self.layout.cells[i]) {
            Some(c) => self.layout.neighbor(c, dc, dr),
            None => self.layout.cells.iter().position(|c| c.is_some()),
        };
        if let Some(n) = next {
            self.select_only(Some(n));
        }
        DeskAction::None
    }

    fn pointer(&mut self, env: &Env, p: &Pointer) -> DeskAction {
        let now = env.ui.now_ms;
        if p.pressed() {
            match self.icon_at(p.x, p.y) {
                Some(i) => {
                    self.select_only(Some(i));
                    self.drag = Some(Drag { index: i, sx: p.x, sy: p.y, cx: p.x, cy: p.y, active: false });
                }
                None => {
                    self.select_only(None);
                    self.band = Some((p.x, p.y, p.x, p.y));
                }
            }
        }
        if p.left_down() {
            if let Some(d) = self.drag.as_mut() {
                let (old_active, old) = (d.active, d.index);
                if !d.active && ((p.x - d.sx).abs() > DRAG_THRESHOLD || (p.y - d.sy).abs() > DRAG_THRESHOLD) {
                    d.active = true;
                }
                if d.active {
                    let before = Drag { index: old, sx: d.sx, sy: d.sy, cx: d.cx, cy: d.cy, active: old_active };
                    d.cx = p.x;
                    d.cy = p.y;
                    let after = Drag { index: d.index, sx: d.sx, sy: d.sy, cx: d.cx, cy: d.cy, active: true };
                    for r in [self.ghost_rect(&before), self.ghost_rect(&after), self.target_rect(&before), self.target_rect(&after)].into_iter().flatten() {
                        self.win.invalidate(r.inset(-3));
                    }
                }
            }
            if let Some(b) = self.band.as_mut() {
                let old = Self::band_rect(*b);
                b.2 = p.x;
                b.3 = p.y;
                let new = Self::band_rect(*b);
                self.win.invalidate(old.inset(-2));
                self.win.invalidate(new.inset(-2));
                let hits: Vec<usize> = (0..self.entries.len())
                    .filter(|&i| self.cell_rect(i).is_some_and(|r| r.inset(env.ui.px(8)).intersects(&new)))
                    .collect();
                if hits != self.selected {
                    let prev = core::mem::replace(&mut self.selected, hits);
                    for i in prev.into_iter().chain(self.selected.clone()) {
                        self.inv_icon(i);
                    }
                    self.focus = self.selected.last().copied();
                }
            }
        }
        if p.released() {
            if let Some(b) = self.band.take() {
                self.win.invalidate(Self::band_rect(b).inset(-2));
            }
            if let Some(d) = self.drag.take() {
                for r in [self.ghost_rect(&d), self.target_rect(&d)].into_iter().flatten() {
                    self.win.invalidate(r.inset(-3));
                }
                if d.active {
                    return self.finish_drag(&d);
                }
                if let Some((li, t)) = self.last_click {
                    if li == d.index && now.wrapping_sub(t) < DOUBLE_CLICK_MS {
                        self.last_click = None;
                        return DeskAction::Launch(d.index);
                    }
                }
                self.last_click = Some((d.index, now));
            }
        }
        DeskAction::None
    }

    fn finish_drag(&mut self, d: &Drag) -> DeskAction {
        let Some(from) = self.cell_rect(d.index) else {
            return DeskAction::None;
        };
        let cx = from.center_x() + d.cx - d.sx;
        let cy = from.center_y() + d.cy - d.sy;
        let target = self.layout.grid.nearest(cx, cy);
        let before: Vec<Option<Cell>> = self.layout.cells.clone();
        if self.layout.move_icon(d.index, target) {
            for i in 0..self.entries.len() {
                if before[i] != self.layout.cells[i] {
                    if let Some(c) = before[i] {
                        self.win.invalidate(self.layout.grid.rect(c).inset(-2));
                    }
                    self.inv_icon(i);
                }
            }
            self.persist();
        }
        DeskAction::None
    }

    pub fn add_shortcuts(&mut self, env: &Env, uris: &str, x: i32, y: i32) -> bool {
        let Some(dir) = entries::shortcuts_dir() else {
            return false;
        };
        let mut created = false;
        let mut at = self.layout.grid.nearest(x, y);
        for line in uris.lines() {
            let line = line.trim();
            let Some(path) = line.strip_prefix("file://") else {
                continue;
            };
            let path = path.trim_end_matches('/');
            let base = path.rsplit('/').next().unwrap_or(path);
            if base.is_empty() {
                continue;
            }
            let id: String = format!("link-{}", base.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>());
            let body = format!("[Desktop Entry]\nName={}\nExec={}\nIcon=files\nIconText={}\nType=Application\n", base, path, base.chars().take(2).collect::<String>());
            if purec::fs::write_file(&format!("{}/{}.desktop", dir, id), body.as_bytes()) {
                created = true;
                purec::write(&format!("desktop: shortcut for {}\n", path));
                if !self.saved.iter().any(|s| s.id == id) {
                    while self.layout.occupant(at).is_some() {
                        let i = self.layout.grid.index(at) + 1;
                        if i >= self.layout.grid.capacity() {
                            break;
                        }
                        at = self.layout.grid.cell_at_index(i);
                    }
                    self.saved.push(IconPlacement { id: id.clone(), col: at.col, row: at.row });
                }
            }
        }
        if created {
            self.entries = entries::scan();
            self.relayout(env);
            self.persist();
        }
        created
    }

    fn draw_label(&self, env: &mut Env, cv: &mut ui::Canvas, cell: Rect, name: &str, selected: bool) {
        let ui = &mut env.ui;
        let size = env.cfg.fonts.icon_label_size * ui.scale;
        let pad = ui.px(4);
        let max_w = cell.w - 2 * pad;
        let mut line1 = String::new();
        let mut rest = String::new();
        for word in name.split_whitespace() {
            let probe = if line1.is_empty() { word.into() } else { format!("{} {}", line1, word) };
            if rest.is_empty() && ui.text_width(&probe, size, false) <= max_w {
                line1 = probe;
            } else if rest.is_empty() && line1.is_empty() {
                line1 = word.into();
                rest = String::new();
            } else {
                rest = if rest.is_empty() { word.into() } else { format!("{} {}", rest, word) };
            }
        }
        let lh = ui.fonts.line_height(size, false);
        let top = cell.y + ui.px(6) + ui.px(env.cfg.icons.size + 16) + ui.px(6);
        let lines = [line1, rest];
        for (n, text) in lines.iter().enumerate() {
            if text.is_empty() {
                continue;
            }
            let r = Rect::new(cell.x + pad, top + n as i32 * lh, max_w, lh);
            let shown = ui.fonts.ellipsize(text, size, false, max_w);
            let w = ui.text_width(&shown, size, false);
            let x = r.x + (r.w - w) / 2;
            if selected {
                cv.fill_rrect(Rect::new(x - 3, r.y, w + 6, lh), 4, with_alpha(ui.pal.accent, 150));
            } else {
                ui.text(cv, x + 1, r.y + 1, &shown, size, false, argb(190, 0x000000));
            }
            ui.text(cv, x, r.y, &shown, size, false, 0xFFFFFFFF);
        }
        let _ = Align::Center;
    }

    fn draw_icon(&self, env: &mut Env, cv: &mut ui::Canvas, i: usize, cell: Rect, ghost: bool) {
        let selected = self.selected.contains(&i);
        let e = &self.entries[i];
        let radius = env.ui.px(12);
        let isz = env.ui.px(env.cfg.icons.size);
        let tile = isz + env.ui.px(16);
        if selected && !ghost {
            cv.fill_rrect(cell, env.ui.pal.radius + 2, with_alpha(env.ui.pal.accent, 70));
            cv.stroke_rrect(cell, env.ui.pal.radius + 2, 1, with_alpha(env.ui.pal.accent, 200));
        }
        let tr = Rect::new(cell.x + (cell.w - tile) / 2, cell.y + env.ui.px(6), tile, tile);
        let alpha = if ghost { 170 } else { 255 };
        let base = e.color;
        cv.fill_rrect(tr, radius, with_alpha(base, alpha));
        cv.fill_rrect(Rect::new(tr.x, tr.y, tr.w, tr.h / 2), radius, with_alpha(mix(base, 0xFFFFFFFF, 30), alpha / 3));
        let glyph = if luminance(base) > 150 { 0xFF11111B } else { 0xFFFFFFFF };
        let ir = Rect::new(tr.x + (tile - isz) / 2, tr.y + (tile - isz) / 2, isz, isz);
        if !env.ui.icon(cv, &e.icon, ir, with_alpha(glyph, alpha)) {
            let size = env.ui.sizes.title;
            env.ui.label(cv, tr, &e.symbol, size, true, glyph, Align::Center);
        }
        if !ghost {
            let name = e.name.clone();
            self.draw_label(env, cv, cell, &name, selected);
        }
    }

    pub fn paint(&mut self, env: &mut Env) {
        if !self.win.is_dirty() {
            return;
        }
        let d = self.win.begin();
        let mut cv = core::mem::replace(&mut self.win.cv, ui::Canvas::new(1, 1));
        cv.set_clip(d);
        match &self.wallpaper {
            Some(img) => cv.draw_image(img, 0, 0),
            None => cv.fill_rect(d, env.ui.pal.background),
        }
        let dragged = self.drag.as_ref().filter(|d| d.active).map(|d| d.index);
        for i in 0..self.entries.len() {
            if Some(i) == dragged {
                continue;
            }
            if let Some(cell) = self.cell_rect(i) {
                if cell.inset(-3).intersects(&d) {
                    self.draw_icon(env, &mut cv, i, cell, false);
                }
            }
        }
        if let Some(b) = self.band {
            let r = Self::band_rect(b);
            cv.fill_rect(r, with_alpha(env.ui.pal.selection, 60));
            cv.stroke_rrect(r, 0, 1, with_alpha(env.ui.pal.selection, 220));
        }
        if let Some(dr) = self.drag.as_ref().filter(|d| d.active) {
            let from = self.cell_rect(dr.index).unwrap_or_default();
            let cx = from.center_x() + dr.cx - dr.sx;
            let cy = from.center_y() + dr.cy - dr.sy;
            let target = self.layout.grid.nearest(cx, cy);
            let tr = self.layout.grid.rect(target);
            cv.fill_rrect(tr, env.ui.pal.radius + 2, with_alpha(env.ui.pal.accent, 50));
            cv.stroke_rrect(tr, env.ui.pal.radius + 2, 2, with_alpha(env.ui.pal.accent, 200));
            let ghost = from.offset(dr.cx - dr.sx, dr.cy - dr.sy);
            self.draw_icon(env, &mut cv, dr.index, ghost, true);
        }
        self.win.cv = cv;
        self.win.present();
    }
}
