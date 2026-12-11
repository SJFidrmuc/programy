#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Matrix – efekt padajícího zeleného kódu v okně (Rust + egui).
//!
//! Znaky nejsou z písma: jsou to vlastní „katakanu podobné“ glyfy, které se
//! jednou vykreslí do textury (atlas) a pak se kreslí jako obarvené čtverce.
//! Díky tomu efekt vypadá stejně na každém systému a je velmi rychlý.

use eframe::egui;
use egui::{Color32, ColorImage, Key, Pos2, Rect, TextureHandle, TextureOptions, Vec2};

// ---------------------------------------------------------------------------
// Náhodná čísla (xorshift64*, bez závislostí)
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Číslo v rozsahu 0.0 .. 1.0
    fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
}

// ---------------------------------------------------------------------------
// Atlas glyfů
// ---------------------------------------------------------------------------

const GLYPHS: usize = 64;
const ATLAS_COLS: usize = 8;
const CELL_W: usize = 32;
const CELL_H: usize = 48;
const STROKE: f32 = 3.0;

type Segment = ((f32, f32), (f32, f32));

/// Vygeneruje deterministickou sadu glyfů ze segmentů na mřížce 3 × 5 bodů.
fn make_glyph_segments() -> Vec<Vec<Segment>> {
    let mut rng = Rng::new(0x9E37_79B9_7F4A_7C15);
    let gx = [7.0_f32, 16.0, 25.0];
    let gy = [7.0_f32, 16.0, 25.0, 34.0, 43.0 - 2.0];
    let point = |ix: usize, iy: usize| (gx[ix], gy[iy]);

    let mut glyphs = Vec::with_capacity(GLYPHS);
    for _ in 0..GLYPHS {
        let mut segs: Vec<Segment> = Vec::new();
        let count = 3 + rng.below(3);
        let mut cur = (rng.below(3), rng.below(5));
        while segs.len() < count {
            // další bod v blízkosti (jako tahy štětcem v katakaně)
            let nx = (cur.0 as i32 + rng.below(5) as i32 - 2).clamp(0, 2) as usize;
            let ny = (cur.1 as i32 + rng.below(5) as i32 - 2).clamp(0, 4) as usize;
            if (nx, ny) == cur {
                continue;
            }
            segs.push((point(cur.0, cur.1), point(nx, ny)));
            // buď pokračuje v tahu, nebo začne nový
            cur = if rng.f32() < 0.55 {
                (nx, ny)
            } else {
                (rng.below(3), rng.below(5))
            };
        }
        // občas tečka
        if rng.f32() < 0.3 {
            let p = point(rng.below(3), rng.below(5));
            segs.push((p, (p.0 + 0.6, p.1 + 0.6)));
        }
        glyphs.push(segs);
    }
    glyphs
}

fn dist_to_segment(p: (f32, f32), s: Segment) -> f32 {
    let (a, b) = s;
    let (abx, aby) = (b.0 - a.0, b.1 - a.1);
    let len2 = abx * abx + aby * aby;
    let t = if len2 <= f32::EPSILON {
        0.0
    } else {
        (((p.0 - a.0) * abx + (p.1 - a.1) * aby) / len2).clamp(0.0, 1.0)
    };
    let (cx, cy) = (a.0 + t * abx, a.1 + t * aby);
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()
}

/// Bílé glyfy s průhledností (antialiasing) v jedné textuře.
fn make_atlas_image() -> ColorImage {
    let glyphs = make_glyph_segments();
    let rows = GLYPHS.div_ceil(ATLAS_COLS);
    let (w, h) = (ATLAS_COLS * CELL_W, rows * CELL_H);
    let mut rgba = vec![0u8; w * h * 4];

    for (gi, segs) in glyphs.iter().enumerate() {
        let (ox, oy) = ((gi % ATLAS_COLS) * CELL_W, (gi / ATLAS_COLS) * CELL_H);
        for y in 0..CELL_H {
            for x in 0..CELL_W {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                let d = segs
                    .iter()
                    .map(|&s| dist_to_segment(p, s))
                    .fold(f32::MAX, f32::min);
                let a = (STROKE / 2.0 + 0.5 - d).clamp(0.0, 1.0);
                let i = ((oy + y) * w + ox + x) * 4;
                let v = (a * 255.0).round() as u8;
                rgba[i..i + 4].copy_from_slice(&[255, 255, 255, v]);
            }
        }
    }
    ColorImage::from_rgba_unmultiplied([w, h], &rgba)
}

/// UV obdélník glyfu v atlasu.
fn glyph_uv(g: u8) -> Rect {
    let rows = GLYPHS.div_ceil(ATLAS_COLS) as f32;
    let (cx, cy) = ((g as usize % ATLAS_COLS) as f32, (g as usize / ATLAS_COLS) as f32);
    let (u0, v0) = (cx / ATLAS_COLS as f32, cy / rows);
    Rect::from_min_max(
        Pos2::new(u0, v0),
        Pos2::new(u0 + 1.0 / ATLAS_COLS as f32, v0 + 1.0 / rows),
    )
}

// ---------------------------------------------------------------------------
// Simulace deště
// ---------------------------------------------------------------------------

struct Column {
    /// Poloha hlavy (v řádcích, může být záporná = ještě nezačal)
    head: f32,
    /// Rychlost v řádcích za sekundu
    speed: f32,
    /// Délka stopy v řádcích
    trail: f32,
    /// Glyfy v jednotlivých řádcích
    cells: Vec<u8>,
}

struct Params {
    speed: f32,
    trail: f32,
    density: f32,
}

struct Rain {
    cols: Vec<Column>,
    rows: usize,
    rng: Rng,
}

impl Rain {
    fn new(seed: u64) -> Self {
        Rain { cols: Vec::new(), rows: 0, rng: Rng::new(seed) }
    }

    fn random_glyph(rng: &mut Rng) -> u8 {
        rng.below(GLYPHS) as u8
    }

    fn new_column(rng: &mut Rng, rows: usize, initial: bool) -> Column {
        let cells = (0..rows).map(|_| Self::random_glyph(rng)).collect();
        let r = rows as f32;
        Column {
            head: if initial { rng.range(-r, r) } else { -rng.range(0.0, r) },
            speed: rng.range(7.0, 24.0),
            trail: rng.range(8.0, 30.0),
            cells,
        }
    }

    /// Změní počet sloupců a řádků, existující sloupce zachová.
    fn resize(&mut self, ncols: usize, nrows: usize) {
        let nrows = nrows.max(1);
        if nrows != self.rows {
            for c in &mut self.cols {
                c.cells.resize_with(nrows, || 0);
                for g in &mut c.cells {
                    *g = Self::random_glyph(&mut self.rng);
                }
            }
            self.rows = nrows;
        }
        if ncols < self.cols.len() {
            self.cols.truncate(ncols);
        }
        while self.cols.len() < ncols {
            let c = Self::new_column(&mut self.rng, nrows, true);
            self.cols.push(c);
        }
    }

    fn update(&mut self, dt: f32, p: &Params) {
        let rows = self.rows;
        if rows == 0 {
            return;
        }
        let rows_f = rows as f32;
        for c in &mut self.cols {
            let old = c.head.floor() as i64;
            c.head += c.speed * p.speed * dt;
            let new = c.head.floor() as i64;

            // nový řádek pod hlavou dostane nový náhodný znak
            let from = (old + 1).max(0);
            let to = new.min(rows as i64 - 1);
            if to - from < rows as i64 {
                for r in from..=to {
                    c.cells[r as usize] = Self::random_glyph(&mut self.rng);
                }
            }

            // průběžné blikání znaků ve stopě
            let trail = (c.trail * p.trail).max(1.0);
            let expected = 18.0 * dt;
            let mut n = expected.floor() as usize;
            if self.rng.f32() < expected.fract() {
                n += 1;
            }
            for _ in 0..n {
                let r = (c.head - self.rng.f32() * trail).floor();
                if r >= 0.0 && (r as usize) < rows {
                    c.cells[r as usize] = Self::random_glyph(&mut self.rng);
                }
            }

            // stopa vyšla z okna → nový průchod s novými parametry
            if c.head - trail > rows_f {
                c.speed = self.rng.range(7.0, 24.0);
                c.trail = self.rng.range(8.0, 30.0);
                let pause = self.rng.range(0.0, rows_f * 1.2 / p.density.max(0.05));
                c.head = -pause;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Barvy
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Palette {
    Green,
    Cyan,
    Red,
    Amber,
    White,
}

impl Palette {
    const ALL: [Palette; 5] = [Palette::Green, Palette::Cyan, Palette::Red, Palette::Amber, Palette::White];

    fn name(self) -> &'static str {
        match self {
            Palette::Green => "Zelená (klasika)",
            Palette::Cyan => "Azurová",
            Palette::Red => "Červená",
            Palette::Amber => "Jantarová",
            Palette::White => "Bílá",
        }
    }

    /// Základní odstín stopy (0..255 na kanál).
    fn base(self) -> [f32; 3] {
        match self {
            Palette::Green => [0.0, 255.0, 70.0],
            Palette::Cyan => [0.0, 220.0, 255.0],
            Palette::Red => [255.0, 30.0, 40.0],
            Palette::Amber => [255.0, 170.0, 0.0],
            Palette::White => [230.0, 230.0, 230.0],
        }
    }

    /// Barva znaku podle jasnosti `b` (1.0 = hlava, 0.0 = konec stopy).
    fn color(self, b: f32, head: bool) -> Color32 {
        let base = self.base();
        if head {
            return Color32::from_rgb(235, 255, 240);
        }
        let k = b.clamp(0.0, 1.0).powf(1.7);
        // blízko hlavy se barva stáčí do bílé
        let w = ((b - 0.8) / 0.2).clamp(0.0, 1.0) * 0.55;
        let ch = |v: f32| ((v * k) * (1.0 - w) + 235.0 * w * k).clamp(0.0, 255.0) as u8;
        Color32::from_rgb(ch(base[0]), ch(base[1]), ch(base[2]))
    }
}

// ---------------------------------------------------------------------------
// Aplikace
// ---------------------------------------------------------------------------

struct App {
    atlas: Option<TextureHandle>,
    rain: Rain,
    size: f32,
    params: Params,
    palette: Palette,
    paused: bool,
    show_panel: bool,
    fullscreen: bool,
}

impl App {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345);
        App {
            atlas: None,
            rain: Rain::new(seed),
            size: 20.0,
            params: Params { speed: 1.0, trail: 1.0, density: 0.8 },
            palette: Palette::Green,
            paused: false,
            show_panel: true,
            fullscreen: false,
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (space, h, f11, esc) = ctx.input(|i| {
            (
                i.key_pressed(Key::Space),
                i.key_pressed(Key::H),
                i.key_pressed(Key::F11),
                i.key_pressed(Key::Escape),
            )
        });
        if space {
            self.paused = !self.paused;
        }
        if h {
            self.show_panel = !self.show_panel;
        }
        if f11 || (esc && self.fullscreen) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
    }

    fn panel(&mut self, ctx: &egui::Context) {
        let mut fullscreen_req = false;
        egui::Window::new("Matrix")
            .anchor(egui::Align2::RIGHT_TOP, [-12.0, 12.0])
            .resizable(false)
            .collapsible(true)
            .show(ctx, |ui| {
                ui.add(egui::Slider::new(&mut self.size, 8.0..=64.0).text("Velikost znaků"));
                ui.add(egui::Slider::new(&mut self.params.speed, 0.1..=4.0).text("Rychlost"));
                ui.add(egui::Slider::new(&mut self.params.trail, 0.3..=3.0).text("Délka stopy"));
                ui.add(egui::Slider::new(&mut self.params.density, 0.05..=1.0).text("Hustota"));
                egui::ComboBox::from_label("Barva")
                    .selected_text(self.palette.name())
                    .show_ui(ui, |ui| {
                        for p in Palette::ALL {
                            ui.selectable_value(&mut self.palette, p, p.name());
                        }
                    });
                ui.horizontal(|ui| {
                    if ui.button(if self.paused { "Pokračovat" } else { "Pozastavit" }).clicked() {
                        self.paused = !self.paused;
                    }
                    if ui.button("Celá obrazovka").clicked() {
                        fullscreen_req = true;
                    }
                });
                ui.separator();
                ui.small("Mezerník – pauza   •   F11 – celá obrazovka   •   H – skrýt panel");
            });
        if fullscreen_req {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keys(&ctx);

        if self.atlas.is_none() {
            self.atlas = Some(ctx.load_texture("matrix-glyphs", make_atlas_image(), TextureOptions::LINEAR));
        }
        let tex_id = self.atlas.as_ref().map(|t| t.id()).expect("atlas je vytvořen");

        let dt = ctx.input(|i| i.stable_dt).min(0.05);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(ui, |ui| {
                let (_, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
                let area = painter.clip_rect();

                let cell_h = self.size;
                let cell_w = (self.size * 0.7).max(4.0);
                let ncols = (area.width() / cell_w).ceil() as usize;
                let nrows = (area.height() / cell_h).ceil() as usize;
                self.rain.resize(ncols, nrows);
                if !self.paused {
                    self.rain.update(dt, &self.params);
                }

                let mut mesh = egui::Mesh::with_texture(tex_id);
                let rows = self.rain.rows;
                for (ci, col) in self.rain.cols.iter().enumerate() {
                    let trail = (col.trail * self.params.trail).max(1.0);
                    let first = (col.head - trail).ceil().max(0.0) as usize;
                    if col.head < 0.0 {
                        continue;
                    }
                    let last = (col.head.floor() as usize).min(rows.saturating_sub(1));
                    let x = area.left() + ci as f32 * cell_w;
                    for r in first..=last {
                        let d = col.head - r as f32;
                        let b = 1.0 - d / trail;
                        if b <= 0.0 {
                            continue;
                        }
                        let is_head = d < 1.0;
                        let rect = Rect::from_min_size(
                            Pos2::new(x, area.top() + r as f32 * cell_h),
                            Vec2::new(cell_w, cell_h),
                        );
                        if is_head {
                            // jemná záře kolem hlavy
                            let glow = self.palette.color(0.5, false);
                            mesh.add_rect_with_uv(rect.expand(cell_w * 0.35), glyph_uv(col.cells[r]), glow);
                        }
                        mesh.add_rect_with_uv(rect, glyph_uv(col.cells[r]), self.palette.color(b, is_head));
                    }
                }
                painter.add(egui::Shape::mesh(mesh));
            });

        if self.show_panel {
            self.panel(&ctx);
        } else {
            ctx.set_cursor_icon(egui::CursorIcon::None);
        }

        ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native("Matrix", options, Box::new(|_cc| Ok(Box::new(App::new()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_has_ink_in_every_cell() {
        let img = make_atlas_image();
        let w = img.width();
        for g in 0..GLYPHS {
            let (ox, oy) = ((g % ATLAS_COLS) * CELL_W, (g / ATLAS_COLS) * CELL_H);
            let ink: usize = (0..CELL_H)
                .flat_map(|y| (0..CELL_W).map(move |x| (x, y)))
                .filter(|&(x, y)| img.pixels()[(oy + y) * w + ox + x].a() > 128)
                .count();
            assert!(ink > 30, "glyf {g} je prázdný");
        }
    }

    #[test]
    fn glyph_uv_stays_inside_texture() {
        for g in 0..GLYPHS as u8 {
            let r = glyph_uv(g);
            assert!(r.min.x >= 0.0 && r.min.y >= 0.0 && r.max.x <= 1.0 && r.max.y <= 1.0);
        }
    }

    #[test]
    fn rain_survives_resizing_and_long_frames() {
        let p = Params { speed: 4.0, trail: 3.0, density: 0.05 };
        let mut rain = Rain::new(42);
        for (cols, rows, dt) in [(10, 20, 0.016), (200, 80, 0.05), (3, 2, 0.05), (50, 1, 0.5), (80, 60, 0.016)] {
            rain.resize(cols, rows);
            assert_eq!(rain.cols.len(), cols);
            for _ in 0..200 {
                rain.update(dt, &p);
            }
            assert!(rain.cols.iter().all(|c| c.cells.len() == rows));
            assert!(rain.cols.iter().all(|c| c.cells.iter().all(|&g| (g as usize) < GLYPHS)));
        }
    }

    #[test]
    fn trail_fades_towards_the_end() {
        let near = Palette::Green.color(0.9, false);
        let far = Palette::Green.color(0.2, false);
        assert!(near.g() > far.g());
    }
}
