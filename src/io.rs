//! Pictures and PDFs coming in, PDFs and printouts going out, recordings and text recognition.

use crate::app::App;
use crate::macos;
use crate::model::*;
use eframe::egui;
use std::collections::HashMap;
use std::path::Path;

/// Largest picture the app opens: a few bytes of PNG can claim 60 000 × 60 000 pixels.
pub const MAX_DECODE_PIXELS: u64 = 100_000_000;

/// Like `image::load_from_memory`, but checks the size from the header first and sets memory limits,
/// so a decompression bomb gives an error instead of filling the memory.
pub fn decode_image(bytes: &[u8]) -> image::ImageResult<image::DynamicImage> {
    use image::ImageReader;
    let mut reader = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(1 << 30);
    reader.limits(limits);
    let (w, h) = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?.into_dimensions()?;
    if w as u64 * h as u64 > MAX_DECODE_PIXELS {
        return Err(image::ImageError::Limits(image::error::LimitError::from_kind(image::error::LimitErrorKind::DimensionError)));
    }
    reader.decode()
}

pub const AUDIO: [&str; 4] = ["m4a", "mp3", "wav", "aac"];

impl App {
    /// Saves a picture among the app's images and puts it on the page.
    fn add_image(&mut self, png: &[u8], w: f32, y: f32, text: String) -> Option<f32> {
        let smaller = if self.lib.settings.shrink_images { shrink(png) } else { None };
        let png = smaller.as_deref().unwrap_or(png);
        let (iw, ih) = crate::io::decode_image(png).map(|i| (i.width(), i.height())).ok()?;
        let cid = self.lib.new_id();
        let dir = self.data_dir.join("bilder");
        // Never over an existing picture: a name that is taken gets a number.
        let file = crate::store::write_new(&dir, &format!("bild-{cid}"), "png", png).ok()?;
        let h = w * ih as f32 / iw.max(1) as f32;
        let needs_ocr = text.trim().is_empty();
        let page = self.cur_page_mut()?;
        page.items.push(Container { id: cid, x: 48.0, y, w, body: Body::Image { file: file.clone(), h, text, caption: String::new() } });
        let pid = page.id;
        if needs_ocr {
            self.recognize(pid, cid, png.to_vec());
        }
        Some(h)
    }

    /// A QR code of the text on the clipboard (or, without one, of the paragraph with the cursor) as a picture.
    pub fn insert_qr(&mut self) {
        let from_clip = crate::macos::clipboard_string().map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s.chars().count() <= 800);
        let text = from_clip.or_else(|| {
            let (cid, para) = self.focus.or(self.last_focus)?;
            let page = self.cur_page()?;
            match &page.items.iter().find(|c| c.id == cid)?.body {
                Body::Text { paras } => paras.get(para).map(|p| p.text.trim().to_string()).filter(|t| !t.is_empty()),
                _ => None,
            }
        });
        let Some(text) = text else {
            self.status = "Kopiere zuerst einen Link oder Text, oder setze den Cursor in eine Zeile damit".into();
            return;
        };
        let Some(png) = qr_png(&text) else {
            self.status = "Daraus lässt sich kein QR-Code machen (zu lang?)".into();
            return;
        };
        self.push_page_undo();
        let y = self.below_all();
        if self.add_image(&png, 180.0, y, text).is_some() {
            self.status = "QR-Code eingefügt".into();
        }
    }

    /// Crops or flips a picture into a new file (the old one stays for undo); the width stays, the height follows.
    pub fn edit_image(&mut self, cid: u64, op: &str) {
        self.push_page_undo();
        let Some(file) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).and_then(|c| match &c.body {
            Body::Image { file, .. } => Some(file.clone()),
            _ => None,
        }) else {
            return;
        };
        let Some(img) = crate::store::read_file(&self.data_dir.join("bilder").join(&file), self.keys.values()).and_then(|d| crate::io::decode_image(&d).ok()) else {
            self.status = "Das Bild lässt sich nicht lesen".into();
            return;
        };
        let (w, h) = (img.width(), img.height());
        let ratio_crop = |rw: u32, rh: u32| {
            // Largest centred part with the ratio rw : rh.
            let (cw, ch) = if w * rh > h * rw { (h * rw / rh, h) } else { (w, w * rh / rw) };
            img.crop_imm((w - cw) / 2, (h - ch) / 2, cw.max(1), ch.max(1))
        };
        let out = match op {
            "square" => ratio_crop(1, 1),
            "wide" => ratio_crop(16, 9),
            "photo" => ratio_crop(4, 3),
            "edge" => img.crop_imm(w / 20, h / 20, (w - w / 10).max(1), (h - h / 10).max(1)),
            "flip_h" => img.fliph(),
            "flip_v" => img.flipv(),
            _ => return,
        };
        let Some(png) = encode_png(&out) else { return };
        let mut new = format!("bild-{}.png", self.lib.new_id());
        if !self.no_save {
            let stem = new.trim_end_matches(".png").to_string();
            match crate::store::write_new(&self.data_dir.join("bilder"), &stem, "png", &png) {
                Ok(n) => new = n,
                Err(_) => {
                    self.status = "Das Bild ließ sich nicht speichern".into();
                    return;
                }
            }
        }
        let ratio = out.height() as f32 / out.width().max(1) as f32;
        if let Some(c) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)) {
            let width = c.w;
            if let Body::Image { file, h, text, .. } = &mut c.body {
                *file = new;
                *h = width * ratio;
                text.clear();
            }
        }
    }

    /// Makes a picture bigger or smaller, keeping its proportions.
    pub fn scale_image(&mut self, cid: u64, f: f32) {
        self.push_page_undo();
        if let Some(c) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)) {
            let w = (c.w * f).clamp(40.0, 4000.0);
            let f = w / c.w.max(1.0);
            c.w = w;
            if let Body::Image { h, .. } = &mut c.body {
                *h *= f;
            }
        }
    }

    pub fn scale_image_to(&mut self, cid: u64, w: f32) {
        if let Some(cur) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).map(|c| c.w) {
            self.scale_image(cid, w / cur.max(1.0));
        }
    }

    /// Dreht ein Bild um 90° nach rechts. Die alte Datei bleibt liegen, damit Rückgängig geht.
    pub fn rotate_image(&mut self, cid: u64) {
        self.push_page_undo();
        let Some((file, w, h)) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).and_then(|c| match &c.body {
            Body::Image { file, h, .. } => Some((file.clone(), c.w, *h)),
            _ => None,
        }) else {
            return;
        };
        let turned = crate::store::read_file(&self.data_dir.join("bilder").join(&file), self.keys.values())
            .and_then(|d| crate::io::decode_image(&d).ok())
            .and_then(|i| encode_png(&i.rotate90()));
        let Some(png) = turned else {
            self.status = "Das Bild lässt sich nicht lesen".into();
            return;
        };
        let mut new = format!("bild-{}.png", self.lib.new_id());
        if !self.no_save {
            let stem = new.trim_end_matches(".png").to_string();
            match crate::store::write_new(&self.data_dir.join("bilder"), &stem, "png", &png) {
                Ok(n) => new = n,
                Err(_) => {
                    self.status = "Das gedrehte Bild ließ sich nicht speichern".into();
                    return;
                }
            }
        }
        if let Some(c) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)) {
            c.w = h;
            if let Body::Image { file, h, .. } = &mut c.body {
                (*file, *h) = (new, w);
            }
        }
    }

    /// Reads the words of a picture in the background.
    pub fn recognize(&mut self, page: u64, cid: u64, picture: Vec<u8>) {
        if !self.lib.settings.ocr || self.no_save {
            return;
        }
        let tx = self.ocr_tx.clone();
        crate::safety::spawn_guarded(move || {
            let text = macos::ocr(&picture);
            if !text.is_empty() {
                let _ = tx.send((page, cid, text));
            }
        });
    }

    /// Files and links that other programs handed over: `notizbuch://seite/<Nummer>` or `notizbuch://<Seitentitel>` opens a page,
    /// a file is put on the shown page.
    pub fn handle_opened(&mut self) {
        for s in macos::take_opened() {
            if let Some(rest) = s.strip_prefix("notizbuch://") {
                let rest = rest.trim_matches('/');
                let rest = rest.strip_prefix("seite/").unwrap_or(rest);
                let id = rest.parse::<u64>().ok().filter(|id| self.lib.find_page(*id).is_some());
                let id = id.or_else(|| {
                    let want = percent_decode(rest).to_lowercase();
                    self.lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).find(|p| p.title.to_lowercase() == want).map(|p| p.id)
                });
                match id {
                    Some(id) => self.go_page_id(id),
                    None => self.status = "Diese Seite gibt es nicht".into(),
                }
            } else if crate::book::is_book(std::path::Path::new(&s)) {
                self.import_book_path(std::path::Path::new(&s));
            } else if !self.read_only && !self.no_save {
                self.insert_file(std::path::Path::new(&s));
            }
        }
    }

    /// Reads the handwriting of the shown page (the lassoed strokes, else all pen strokes) and turns it into a text note.
    pub fn ink_to_text(&mut self) {
        let sel = self.sel_strokes.clone();
        let Some(page) = self.cur_page() else { return };
        let pick: Vec<usize> = if sel.is_empty() { (0..page.strokes.len()).collect() } else { sel };
        let pick: Vec<usize> = pick.into_iter().filter(|i| page.strokes.get(*i).is_some_and(|s| s.kind != InkKind::Highlighter && s.fill.is_none())).collect();
        let strokes: Vec<&Stroke> = pick.iter().map(|i| &page.strokes[*i]).collect();
        let Some((png, b)) = crate::render::strokes_png(&strokes) else {
            self.status = "Keine Handschrift zum Umwandeln".into();
            return;
        };
        let text = macos::ocr(&png);
        let text = text.trim().to_string();
        if text.is_empty() {
            self.status = "Es wurde keine Schrift erkannt".into();
            return;
        }
        self.push_page_undo();
        let cid = self.lib.new_id();
        if let Some(page) = self.cur_page_mut() {
            let mut keep = 0;
            page.strokes.retain(|_| {
                keep += 1;
                !pick.contains(&(keep - 1))
            });
            let paras: Vec<Paragraph> = text.lines().map(Paragraph::new).collect();
            page.items.push(Container { id: cid, x: b[0].max(0.0), y: b[1].max(0.0), w: (b[2] - b[0]).max(240.0), body: Body::Text { paras } });
        }
        self.sel_strokes.clear();
        self.status = "Handschrift in Text umgewandelt (⌘Z holt sie zurück)".into();
    }

    /// Keeps the words of the handwriting of the shown page up to date for the search: a while after the last stroke the page is read in the background.
    pub fn index_ink(&mut self, now: f64) {
        if !self.lib.settings.ocr || self.no_save || self.read_only {
            return;
        }
        let Some(page) = self.cur_page() else { return };
        let key = (page.id, page.strokes.len() as u64 * 1_000_003 + page.strokes.iter().map(|s| s.pts.len() as u64).sum::<u64>());
        if self.ink_seen.0 != key {
            self.ink_seen = (key, now, false);
            return;
        }
        if self.ink_seen.2 || now - self.ink_seen.1 < 4.0 {
            return;
        }
        let strokes: Vec<Stroke> = page.strokes.iter().filter(|s| s.kind != InkKind::Highlighter && s.fill.is_none()).cloned().collect();
        let (pid, had_text) = (page.id, !page.ink_text.is_empty());
        self.ink_seen.2 = true;
        if strokes.is_empty() {
            if had_text {
                let _ = self.ocr_tx.send((pid, u64::MAX, String::new()));
            }
            return;
        }
        let tx = self.ocr_tx.clone();
        crate::safety::spawn_guarded(move || {
            let refs: Vec<&Stroke> = strokes.iter().collect();
            if let Some((png, _)) = crate::render::strokes_png(&refs) {
                let _ = tx.send((pid, u64::MAX, macos::ocr(&png).trim().to_string()));
            }
        });
    }

    pub fn take_recognized(&mut self) {
        while let Ok((page, cid, found)) = self.ocr_rx.try_recv() {
            let Some((n, s, p)) = self.lib.find_page(page) else { continue };
            if cid == u64::MAX {
                self.lib.notebooks[n].sections[s].pages[p].ink_text = found;
                continue;
            }
            let items = &mut self.lib.notebooks[n].sections[s].pages[p].items;
            if let Some(Container { body: Body::Image { text, .. }, .. }) = items.iter_mut().find(|c| c.id == cid) {
                *text = found;
            }
        }
    }

    pub fn paste_image(&mut self, _ctx: &egui::Context, png: &[u8]) {
        if self.cur_page().is_none() {
            return;
        }
        let Ok(iw) = crate::io::decode_image(png).map(|i| i.width()) else {
            self.status = "Das Bild in der Zwischenablage lässt sich nicht lesen".into();
            return;
        };
        // Screenshots of a Retina display have two pixels per point.
        let w = (iw as f32 / 2.0).max(iw.min(200) as f32).min(640.0);
        let y = self.below_all();
        if self.add_image(png, w, y, String::new()).is_some() {
            self.status = "Bild eingesetzt".into();
        }
    }

    pub fn import_pdf(&mut self) {
        if let Some(path) = crate::fd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() {
            self.insert_pdf(&path);
        }
    }

    /// Puts every page of a PDF on the note page as a picture to write on.
    pub fn insert_pdf(&mut self, path: &Path) {
        if self.cur_page().is_none() {
            return;
        }
        const MAX: usize = 150;
        let pages = macos::pdf_pages(path, 2.0, MAX);
        if pages.is_empty() {
            self.status = "Das PDF lässt sich nicht öffnen (beschädigt oder geschützt?)".into();
            return;
        }
        let texts = macos::pdf_text(path);
        let count = pages.len();
        let mut y = self.below_all();
        for (i, (img, w_pt, _)) in pages.into_iter().enumerate() {
            let mut png = vec![];
            if img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).is_err() {
                continue;
            }
            let w = (w_pt * 1.333).min(760.0);
            let text = texts.get(i).cloned().unwrap_or_default();
            if let Some(h) = self.add_image(&png, w, y, text) {
                y += h + 16.0;
            }
        }
        self.status = if count == MAX { format!("Die ersten {MAX} Seiten eingefügt") } else { if count == 1 { "1 PDF-Seite eingefügt".into() } else { format!("{count} PDF-Seiten eingefügt") } };
    }

    pub fn save_image(&mut self, id: u64) {
        let file = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id)).and_then(|c| match &c.body {
            Body::Image { file, .. } => Some(file.clone()),
            _ => None,
        });
        let Some(file) = file else { return };
        let ext = Path::new(&file).extension().and_then(|e| e.to_str()).unwrap_or("png").to_string();
        if let Some(to) = crate::fd::FileDialog::new().set_file_name(format!("Bild.{ext}")).save_file() {
            let data = crate::store::read_file(&self.data_dir.join("bilder").join(&file), self.keys.values());
            self.status = match data.ok_or_else(|| std::io::Error::other("Bild nicht lesbar")).and_then(|d| crate::store::write_atomic(&to, &d)) {
                Ok(_) => format!("Gesichert: {}", to.display()),
                Err(e) => format!("Sichern fehlgeschlagen: {e}"),
            };
        }
    }

    pub fn insert_graph(&mut self) {
        let cid = self.lib.new_id();
        let y = self.below_all();
        if let Some(page) = self.cur_page_mut() {
            page.items.push(Container { id: cid, x: 48.0, y, w: 420.0, body: Body::Graph { expr: "f(x)=x^2".into(), h: 260.0, range: 10.0, center: [0.0, 0.0] } });
        }
    }

    pub fn toggle_recording(&mut self) {
        match self.recording.take() {
            Some((path, page)) => {
                macos::record_stop();
                self.rec_start = None;
                let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let cid = self.lib.new_id();
                if let Some((n, s, p)) = self.lib.find_page(page) {
                    let items = &mut self.lib.notebooks[n].sections[s].pages[p].items;
                    let y = items.iter().map(|c| c.y + self.heights.get(&c.id).copied().unwrap_or(30.0)).fold(140.0f32, f32::max) + 20.0;
                    items.push(Container { id: cid, x: 48.0, y, w: 300.0, body: Body::File { name: file.clone(), file, size } });
                    self.status = "Aufnahme auf der Seite abgelegt".into();
                }
            }
            None => {
                let Some(page) = self.cur_page().map(|p| p.id) else { return };
                let dir = self.data_dir.join("dateien");
                let _ = std::fs::create_dir_all(&dir);
                let path = dir.join(format!("Aufnahme {}.m4a", chrono::Local::now().format("%Y-%m-%d %H-%M-%S")));
                if !self.no_save && macos::record_start(&path) {
                    self.recording = Some((path, page));
                    self.rec_start = Some(std::time::Instant::now());
                    self.status = "Aufnahme läuft – nochmals wählen, um sie zu beenden".into();
                } else {
                    self.status = "Aufnahme nicht möglich. Mikrofonzugriff in den Systemeinstellungen erlauben.".into();
                }
            }
        }
    }

    // ------------------------------------------------------------ PDF out

    /// The current page as a PDF document with A4 sheets.
    fn page_pdf(&mut self) -> Option<Vec<u8>> {
        let (img, bg) = crate::render::page(self)?;
        let s = &self.lib.settings;
        let opts = crate::render::PdfOpts {
            landscape: s.print_landscape,
            margin: s.print_margin as f32,
            numbers: s.print_numbers,
            header: s.print_header.then(|| self.cur_page().map(crate::app::page_title).unwrap_or_default()),
            hidden: self.cur_page().map(|p| hidden_text(p, &self.heights)).unwrap_or_default(),
        };
        Some(crate::render::pdf_pages_with(&[(&img, bg)], &opts))
    }

    pub fn export_pdf(&mut self) {
        let Some(title) = self.cur_page().map(crate::app::page_title) else { return };
        let name: String = crate::safety::portable_name(title.chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).collect());
        if let Some(path) = crate::fd::FileDialog::new().set_file_name(format!("{name}.pdf")).add_filter("PDF", &["pdf"]).save_file() {
            let done = self.page_pdf().map(|data| crate::store::write_atomic(&path, &data));
            self.status = match done {
                Some(Ok(_)) => format!("Exportiert: {}", path.display()),
                _ => "PDF konnte nicht erstellt werden".into(),
            };
        }
    }

    pub fn print_page(&mut self) {
        // Inside the folder that is emptied on quitting: the page may be a protected one.
        let dir = self.data_dir.join(".offen");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("druck.pdf");
        match self.page_pdf() {
            Some(data) if crate::store::write_atomic(&path, &data).is_ok() => macos::print_pdf(&path),
            _ => self.status = "Die Seite konnte nicht zum Drucken vorbereitet werden".into(),
        }
    }

    /// Spelling mistakes of a paragraph, remembered so each text is checked once.
    pub fn misspelled(&mut self, text: &str) -> Vec<(usize, usize)> {
        if let Some(v) = self.spell_cache.get(text) {
            return v.clone();
        }
        if self.spell_cache.len() > 2000 {
            self.spell_cache = HashMap::new();
        }
        let found = macos::spell(text);
        self.spell_cache.insert(text.to_string(), found.clone());
        found
    }
}

/// `%20` and friends in a link back to the characters.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The words of a page with their place, as lines one below the other starting where each note starts.
fn hidden_text(page: &Page, heights: &HashMap<u64, f32>) -> Vec<(f32, f32, String)> {
    let mut out = vec![];
    let title = page.title.trim();
    if !title.is_empty() {
        out.push((48.0, 20.0, title.to_string()));
    }
    for it in &page.items {
        let text = it.plain_text(&page.maths);
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let step = heights.get(&it.id).copied().unwrap_or(18.0 * lines.len() as f32) / lines.len().max(1) as f32;
        for (i, l) in lines.iter().enumerate() {
            out.push((it.x, it.y + step * i as f32, l.to_string()));
        }
    }
    out
}

#[cfg(test)]
mod link_tests {
    #[test]
    fn links_decode() {
        assert_eq!(super::percent_decode("Mein%20Tag%C3%A4"), "Mein Tagä");
        assert_eq!(super::percent_decode("100%"), "100%");
    }
}

fn encode_png(img: &image::DynamicImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Größte Kantenlänge eingesetzter Bilder in Pixeln; reicht für die volle Seitenbreite in Retina.
const MAX_PIXELS: u32 = 2400;

/// Die verkleinerte Fassung eines zu großen Bildes; `None`, wenn nichts zu tun ist.
fn shrink(data: &[u8]) -> Option<Vec<u8>> {
    let img = crate::io::decode_image(data).ok()?;
    if img.width().max(img.height()) <= MAX_PIXELS {
        return None;
    }
    let small = encode_png(&img.resize(MAX_PIXELS, MAX_PIXELS, image::imageops::FilterType::Lanczos3))?;
    // Ein Foto wird als PNG manchmal größer als das Original; dann bleibt das Original.
    (small.len() < data.len()).then_some(small)
}

/// A QR code as a PNG: black modules on white, with the quiet zone around it.
pub fn qr_png(text: &str) -> Option<Vec<u8>> {
    use qrcode::{Color, QrCode};
    let code = QrCode::new(text.as_bytes()).ok()?;
    let n = code.width();
    let (scale, quiet) = (8usize, 4usize);
    let side = (n + 2 * quiet) * scale;
    let mut img = image::RgbaImage::from_pixel(side as u32, side as u32, image::Rgba([255, 255, 255, 255]));
    for (i, c) in code.to_colors().into_iter().enumerate() {
        if c == Color::Dark {
            let (mx, my) = ((i % n + quiet) * scale, (i / n + quiet) * scale);
            for y in my..my + scale {
                for x in mx..mx + scale {
                    img.put_pixel(x as u32, y as u32, image::Rgba([0, 0, 0, 255]));
                }
            }
        }
    }
    let mut out = std::io::Cursor::new(vec![]);
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[cfg(test)]
mod qr_tests {
    #[test]
    fn makes_a_png() {
        let png = super::qr_png("https://example.org/seite").unwrap();
        let img = crate::io::decode_image(&png).unwrap();
        assert!(img.width() > 100 && img.width() == img.height());
    }
}
