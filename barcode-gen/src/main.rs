#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use qrcode::{Color, EcLevel, QrCode};
use rxing::{
    BarcodeFormat, EncodeHintValue, EncodeHints, Writer,
    pdf417::{PDF417Writer, encoder::Dimensions},
};
use std::path::PathBuf;

const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;
const MAX_EXPORT_PX: usize = 20_000;

// ---------------------------------------------------------------------------
// Datový model
// ---------------------------------------------------------------------------

#[derive(PartialEq, Clone, Copy)]
enum Source {
    Text,
    File,
}

/// Obsah, který se má zakódovat.
enum Payload {
    Text(String),
    Bytes(Vec<u8>),
}

impl Payload {
    fn as_bytes(&self) -> &[u8] {
        match self {
            Payload::Text(s) => s.as_bytes(),
            Payload::Bytes(b) => b,
        }
    }
}

/// Vygenerovaná matice modulů (true = černý).
struct Code {
    w: usize,
    h: usize,
    px: Vec<bool>,
}

impl Code {
    fn get(&self, x: usize, y: usize) -> bool {
        self.px[y * self.w + x]
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Qr,
    Pdf417,
}

struct Output {
    kind: Kind,
    result: Result<Code, String>,
    texture: Option<TextureHandle>,
}

impl Output {
    fn new(kind: Kind) -> Self {
        Self { kind, result: Err("Zadejte data.".into()), texture: None }
    }
}

struct App {
    source: Source,
    text: String,
    file_path: Option<PathBuf>,
    file_data: Option<Vec<u8>>,
    file_error: Option<String>,
    force_binary: bool,

    qr_ec: usize, // 0=L 1=M 2=Q 3=H
    pdf_ec: u8,   // 0..=8
    pdf_cols: u8, // 0 = automaticky
    scale: u32,   // px na modul
    margin: u32,  // tichá zóna v modulech

    qr: Output,
    pdf: Output,
    dirty: bool,
    last_sig: (u32, u32),
    status: String,
}

impl App {
    fn new() -> Self {
        Self {
            source: Source::Text,
            text: "https://www.sjfidrmuc.cz".to_owned(),
            file_path: None,
            file_data: None,
            file_error: None,
            force_binary: false,
            qr_ec: 1,
            pdf_ec: 2,
            pdf_cols: 0,
            scale: 8,
            margin: 4,
            qr: Output::new(Kind::Qr),
            pdf: Output::new(Kind::Pdf417),
            dirty: true,
            last_sig: (0, 0),
            status: String::new(),
        }
    }

    fn load_file(&mut self, path: PathBuf) {
        self.file_error = None;
        self.file_data = None;
        match std::fs::metadata(&path) {
            Ok(m) if m.len() > MAX_FILE_BYTES => {
                self.file_error = Some("Soubor je příliš velký.".into());
            }
            Ok(_) => match std::fs::read(&path) {
                Ok(d) => self.file_data = Some(d),
                Err(e) => self.file_error = Some(format!("Soubor nelze přečíst: {e}")),
            },
            Err(e) => self.file_error = Some(format!("Soubor nelze otevřít: {e}")),
        }
        self.file_path = Some(path);
        self.source = Source::File;
        self.dirty = true;
    }

    fn payload(&self) -> Option<Payload> {
        match self.source {
            Source::Text => {
                if self.text.is_empty() {
                    None
                } else {
                    Some(Payload::Text(self.text.clone()))
                }
            }
            Source::File => {
                let data = self.file_data.as_ref()?;
                if data.is_empty() {
                    return None;
                }
                if !self.force_binary {
                    if let Ok(s) = std::str::from_utf8(data) {
                        return Some(Payload::Text(s.to_owned()));
                    }
                }
                Some(Payload::Bytes(data.clone()))
            }
        }
    }

    fn regenerate(&mut self) {
        let payload = self.payload();
        match payload {
            None => {
                let msg = match (self.source, &self.file_error) {
                    (Source::File, Some(e)) => e.clone(),
                    (Source::File, None) => "Vyberte soubor.".to_owned(),
                    _ => "Zadejte text.".to_owned(),
                };
                self.qr.result = Err(msg.clone());
                self.pdf.result = Err(msg);
            }
            Some(p) => {
                self.qr.result = make_qr(&p, self.qr_ec);
                self.pdf.result = make_pdf417(&p, self.pdf_ec, self.pdf_cols);
            }
        }
        self.qr.texture = None;
        self.pdf.texture = None;
        self.dirty = false;
    }
}

// ---------------------------------------------------------------------------
// Generování kódů
// ---------------------------------------------------------------------------

fn make_qr(p: &Payload, ec: usize) -> Result<Code, String> {
    let level = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H][ec.min(3)];
    let qr = QrCode::with_error_correction_level(p.as_bytes(), level)
        .map_err(|e| format!("QR kód nelze vytvořit: {e}. (Data jsou pro zvolenou úroveň opravy příliš velká.)"))?;
    let w = qr.width();
    let px = qr.to_colors().into_iter().map(|c| c == Color::Dark).collect();
    Ok(Code { w, h: w, px })
}

fn make_pdf417(p: &Payload, ec: u8, cols: u8) -> Result<Code, String> {
    let (contents, charset) = match p {
        Payload::Text(s) => (s.clone(), "UTF-8"),
        // Binární data: každý bajt jako jeden znak ISO-8859-1.
        Payload::Bytes(b) => (b.iter().map(|&x| x as char).collect::<String>(), "ISO-8859-1"),
    };
    let dims = if cols == 0 {
        Dimensions::new(2, 30, 3, 90)
    } else {
        Dimensions::new(cols as usize, cols as usize, 3, 90)
    };
    let mut hints = EncodeHints::default()
        .with(EncodeHintValue::CharacterSet(charset.into()))
        .with(EncodeHintValue::ErrorCorrection(ec.to_string()))
        .with(EncodeHintValue::Margin("0".into()))
        .with(EncodeHintValue::Pdf417Dimensions(dims));
    if matches!(p, Payload::Text(_)) {
        hints = hints.with(EncodeHintValue::Pdf417AutoEci("true".into()));
    }

    let m = PDF417Writer
        .encode_with_hints(&contents, &BarcodeFormat::PDF_417, 1000, 1, &hints)
        .map_err(|e| format!("PDF417 nelze vytvořit: {e}. (Data jsou příliš velká – limit je zhruba 1 100 B; u pevného počtu sloupců zkuste „auto“ nebo více sloupců.)"))?;

    let (mut w, mut h) = (m.getWidth() as usize, m.getHeight() as usize);
    let mut px = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            px[y * w + x] = m.get(x as u32, y as u32);
        }
    }

    // Knihovna může matici otočit o 90°; poznáme to podle startovacího vzoru řádku.
    const START: [bool; 17] = [
        true, true, true, true, true, true, true, true, false, true, false, true, false, true,
        false, false, false,
    ];
    let starts_ok = |px: &[bool], w: usize, h: usize| -> bool {
        w >= 17 && h > 0 && (0..17).all(|x| px[x] == START[x])
    };
    if !starts_ok(&px, w, h) {
        // Knihovna otočila vysoký kód o 90° – vrátíme ho do přirozené polohy.
        let (nw, nh) = (h, w);
        let mut np = vec![false; nw * nh];
        for y in 0..nh {
            for x in 0..nw {
                np[y * nw + x] = px[(h - 1 - x) * w + y];
            }
        }
        px = np;
        w = nw;
        h = nh;
    }
    Ok(Code { w, h, px })
}

// ---------------------------------------------------------------------------
// Vykreslení a export
// ---------------------------------------------------------------------------

/// Vykreslí kód do 8bitového šedotónového bufferu (0 = černá, 255 = bílá).
fn render_gray(code: &Code, scale: usize, margin: usize) -> (usize, usize, Vec<u8>) {
    let m = margin * scale;
    let w = code.w * scale + 2 * m;
    let h = code.h * scale + 2 * m;
    let mut buf = vec![255u8; w * h];
    for y in 0..code.h {
        for x in 0..code.w {
            if code.get(x, y) {
                for dy in 0..scale {
                    let row = (m + y * scale + dy) * w + m + x * scale;
                    buf[row..row + scale].fill(0);
                }
            }
        }
    }
    (w, h, buf)
}

fn render_svg(code: &Code, margin: usize) -> String {
    let w = code.w + 2 * margin;
    let h = code.h + 2 * margin;
    let mut d = String::new();
    for y in 0..code.h {
        let mut x = 0;
        while x < code.w {
            if code.get(x, y) {
                let start = x;
                while x < code.w && code.get(x, y) {
                    x += 1;
                }
                d.push_str(&format!("M{} {}h{}v1h-{}z", start + margin, y + margin, x - start, x - start));
            } else {
                x += 1;
            }
        }
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" shape-rendering=\"crispEdges\">\n<rect width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>\n<path d=\"{d}\" fill=\"#000\"/>\n</svg>\n"
    )
}

fn export(code: &Code, kind: Kind, scale: u32, margin: u32) -> Result<Option<PathBuf>, String> {
    let name = match kind {
        Kind::Qr => "qr-kod",
        Kind::Pdf417 => "pdf417-kod",
    };
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(format!("{name}.png"))
        .add_filter("PNG", &["png"])
        .add_filter("JPEG", &["jpg", "jpeg"])
        .add_filter("BMP", &["bmp"])
        .add_filter("SVG (vektorově)", &["svg"])
        .save_file()
    else {
        return Ok(None);
    };
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
    if ext == "svg" {
        std::fs::write(&path, render_svg(code, margin as usize)).map_err(|e| e.to_string())?;
    } else {
        let (w, h, buf) = render_gray(code, scale as usize, margin as usize);
        if w > MAX_EXPORT_PX || h > MAX_EXPORT_PX {
            return Err("Výsledný obrázek je příliš velký – snižte velikost modulu.".into());
        }
        let img = image::GrayImage::from_raw(w as u32, h as u32, buf).ok_or("Chyba při tvorbě obrázku")?;
        img.save(&path).map_err(|e| e.to_string())?;
    }
    Ok(Some(path))
}

// ---------------------------------------------------------------------------
// UI
// ---------------------------------------------------------------------------

impl App {
    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Vstup");
        ui.horizontal(|ui| {
            if ui.selectable_value(&mut self.source, Source::Text, "Text").changed() {
                self.dirty = true;
            }
            if ui.selectable_value(&mut self.source, Source::File, "Soubor").changed() {
                self.dirty = true;
            }
        });
        ui.separator();

        match self.source {
            Source::Text => {
                let r = egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.text)
                            .desired_width(f32::INFINITY)
                            .desired_rows(8)
                            .hint_text("Sem vložte nebo napište text…"),
                    )
                });
                if r.inner.changed() {
                    self.dirty = true;
                }
                ui.label(format!("{} znaků, {} B (UTF-8)", self.text.chars().count(), self.text.len()));
            }
            Source::File => {
                if ui.button("📂 Vybrat soubor…").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() {
                        self.load_file(p);
                    }
                }
                ui.weak("…nebo soubor přetáhněte do okna.");
                if let Some(p) = &self.file_path {
                    ui.label(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                }
                if let Some(d) = &self.file_data {
                    ui.label(format!("Velikost: {} B", d.len()));
                }
                if let Some(e) = &self.file_error {
                    ui.colored_label(Color32::LIGHT_RED, e);
                }
                if ui
                    .checkbox(&mut self.force_binary, "Brát jako binární data")
                    .on_hover_text("Jinak se soubor v platném UTF-8 zakóduje jako text.")
                    .changed()
                {
                    self.dirty = true;
                }
            }
        }

        ui.add_space(10.0);
        ui.heading("Nastavení");
        egui::Grid::new("nastaveni").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("QR – oprava chyb:");
            egui::ComboBox::from_id_salt("qr_ec")
                .selected_text(["L (≈7 %)", "M (≈15 %)", "Q (≈25 %)", "H (≈30 %)"][self.qr_ec])
                .show_ui(ui, |ui| {
                    for (i, n) in ["L (≈7 %)", "M (≈15 %)", "Q (≈25 %)", "H (≈30 %)"].iter().enumerate() {
                        if ui.selectable_value(&mut self.qr_ec, i, *n).changed() {
                            self.dirty = true;
                        }
                    }
                });
            ui.end_row();

            ui.label("PDF417 – oprava chyb:");
            if ui.add(egui::Slider::new(&mut self.pdf_ec, 0..=8)).changed() {
                self.dirty = true;
            }
            ui.end_row();

            ui.label("PDF417 – sloupce:");
            let mut c = self.pdf_cols as i32;
            if ui
                .add(egui::Slider::new(&mut c, 0..=30).custom_formatter(|v, _| {
                    if v == 0.0 { "auto".to_owned() } else { format!("{v}") }
                }))
                .changed()
            {
                self.pdf_cols = c.clamp(0, 30) as u8;
                if self.pdf_cols == 1 {
                    self.pdf_cols = 2;
                }
                self.dirty = true;
            }
            ui.end_row();

            ui.label("Velikost modulu (px):");
            ui.add(egui::Slider::new(&mut self.scale, 1..=40));
            ui.end_row();

            ui.label("Tichá zóna (moduly):");
            ui.add(egui::Slider::new(&mut self.margin, 0..=16));
            ui.end_row();
        });

        if !self.status.is_empty() {
            ui.add_space(8.0);
            ui.label(&self.status);
        }
    }

    fn show_output(
        ui: &mut egui::Ui,
        title: &str,
        out: &mut Output,
        scale: u32,
        margin: u32,
        status: &mut String,
    ) {
        ui.heading(title);
        match &out.result {
            Err(e) => {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
            Ok(code) => {
                // Náhled: celočíselné měřítko, aby textura nepřesáhla rozumnou velikost.
                if out.texture.is_none() {
                    let longest = code.w.max(code.h) + 2 * margin as usize;
                    let ps = (scale as usize).min((2000 / longest.max(1)).max(1)).max(1);
                    let (w, h, buf) = render_gray(code, ps, margin as usize);
                    let img = ColorImage::from_gray([w, h], &buf);
                    out.texture = Some(ui.ctx().load_texture(title, img, TextureOptions::NEAREST));
                }
                if let Some(tex) = &out.texture {
                    let avail = ui.available_width().min(520.0);
                    let sz = tex.resolution_vec2();
                    let k = (avail / sz.x).min(1.0e3);
                    let target = if sz.x > avail { sz * k } else { sz };
                    ui.add(egui::Image::new(tex).fit_to_exact_size(target));
                }
                let (w, h, _) = (
                    code.w * scale as usize + 2 * (margin * scale) as usize,
                    code.h * scale as usize + 2 * (margin * scale) as usize,
                    (),
                );
                ui.weak(format!("{}×{} modulů · export {}×{} px", code.w, code.h, w, h));

                ui.horizontal(|ui| {
                    if ui.button("💾 Exportovat obrázek…").clicked() {
                        *status = match export(code, out.kind, scale, margin) {
                            Ok(Some(p)) => format!("Uloženo: {}", p.display()),
                            Ok(None) => String::new(),
                            Err(e) => format!("Export se nezdařil: {e}"),
                        };
                    }
                    if ui.button("📋 Kopírovat").clicked() {
                        let ps = scale.min(8) as usize;
                        let (w, h, buf) = render_gray(code, ps, margin as usize);
                        ui.ctx().copy_image(ColorImage::from_gray([w, h], &buf));
                        *status = "Obrázek zkopírován do schránky.".into();
                    }
                });
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Přetažení souboru do okna
        let dropped = ui.ctx().input(|i| i.raw.dropped_files.clone());
        if let Some(path) = dropped.into_iter().map(|f| f.path().to_path_buf()).find(|p| !p.as_os_str().is_empty()) {
            self.load_file(path);
        }

        egui::Panel::left("vstup").default_size(340.0).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
        });

        if self.dirty {
            self.regenerate();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                let (scale, margin) = (self.scale, self.margin);
                // Měřítko / tichá zóna se změnily → obnovit náhled
                if self.last_sig != (scale, margin) {
                    self.qr.texture = None;
                    self.pdf.texture = None;
                    self.last_sig = (scale, margin);
                }
                Self::show_output(ui, "QR kód", &mut self.qr, scale, margin, &mut self.status);
                ui.add_space(16.0);
                ui.separator();
                Self::show_output(ui, "PDF417", &mut self.pdf, scale, margin, &mut self.status);
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 760.0])
            .with_min_inner_size([700.0, 500.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Generátor QR a PDF417",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(code: &Code, fmt: BarcodeFormat) -> String {
        let (w, h, buf) = render_gray(code, 4, 4);
        let r = rxing::helpers::detect_in_luma(buf, w as u32, h as u32, Some(fmt)).expect("dekódování selhalo");
        r.getText().to_owned()
    }

    #[test]
    fn text_roundtrip() {
        let t = "Příliš žluťoučký kůň úpěl ďábelské ódy 12345";
        let p = Payload::Text(t.into());
        assert_eq!(decode(&make_qr(&p, 1).unwrap(), BarcodeFormat::QR_CODE), t);
        assert_eq!(decode(&make_pdf417(&p, 2, 0).unwrap(), BarcodeFormat::PDF_417), t);
    }

    #[test]
    fn pdf417_columns_and_orientation() {
        let p = Payload::Text("x".repeat(600));
        for cols in [0u8, 5, 12] {
            let c = make_pdf417(&p, 2, cols).unwrap();
            assert!(c.w > 17 && (0..17).all(|x| c.get(x, 0) == (0b11111111010101000u32 >> (16 - x) & 1 == 1)), "cols {cols}");
            assert_eq!(decode(&c, BarcodeFormat::PDF_417), "x".repeat(600), "cols {cols}");
        }
    }

    #[test]
    fn pdf417_tall_two_columns() {
        let p = Payload::Text("abcdefgh".repeat(10));
        let c = make_pdf417(&p, 2, 2).unwrap();
        assert!(c.h > c.w, "očekáván vysoký kód");
        assert_eq!(decode(&c, BarcodeFormat::PDF_417), "abcdefgh".repeat(10));
    }

    #[test]
    fn binary_ok() {
        let b: Vec<u8> = (0..=255u8).collect();
        let p = Payload::Bytes(b);
        assert!(make_qr(&p, 0).is_ok());
        assert!(make_pdf417(&p, 2, 0).is_ok());
    }

    #[test]
    fn too_big_is_error() {
        let p = Payload::Bytes(vec![7u8; 5000]);
        assert!(make_qr(&p, 3).is_err());
        assert!(make_pdf417(&p, 2, 0).is_err());
    }
}
