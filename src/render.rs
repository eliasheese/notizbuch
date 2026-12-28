//! Draws a page off screen, so printouts and PDFs look exactly like the page itself:
//! a second egui context lays it out and a small software rasteriser paints the triangles.

use crate::app::App;
use eframe::egui::{self, pos2, vec2, Color32, Rect, TextureId};
use std::collections::HashMap;

const SCALE: f32 = 2.0;

struct Tex {
    w: usize,
    h: usize,
    px: Vec<Color32>,
}

impl Tex {
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = crate::model::clampf(u * self.w as f32 - 0.5, 0.0, self.w.saturating_sub(1) as f32);
        let y = crate::model::clampf(v * self.h as f32 - 0.5, 0.0, self.h.saturating_sub(1) as f32);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize| self.px[y * self.w + x].to_array();
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        std::array::from_fn(|i| {
            let top = a[i] as f32 + (b[i] as f32 - a[i] as f32) * fx;
            let bot = c[i] as f32 + (d[i] as f32 - c[i] as f32) * fx;
            top + (bot - top) * fy
        })
    }
}

fn apply(textures: &mut HashMap<TextureId, Tex>, delta: egui::TexturesDelta) {
    for (id, d) in delta.set {
        let (size, px): ([usize; 2], Vec<Color32>) = match &d.image {
            egui::ImageData::Color(c) => (c.size, c.pixels.clone()),
            egui::ImageData::Font(f) => (f.size, f.srgba_pixels(None).collect()),
        };
        match d.pos {
            None => {
                textures.insert(id, Tex { w: size[0], h: size[1], px });
            }
            Some([x, y]) => {
                if let Some(t) = textures.get_mut(&id) {
                    for row in 0..size[1] {
                        if y + row < t.h && x + size[0] <= t.w {
                            let at = (y + row) * t.w + x;
                            t.px[at..at + size[0]].copy_from_slice(&px[row * size[0]..(row + 1) * size[0]]);
                        }
                    }
                }
            }
        }
    }
}

fn raster(img: &mut image::RgbImage, mesh: &egui::Mesh, tex: &Tex, clip: Rect) {
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let buf: &mut [u8] = img;
    for tri in mesh.indices.chunks_exact(3) {
        let v = [mesh.vertices[tri[0] as usize], mesh.vertices[tri[1] as usize], mesh.vertices[tri[2] as usize]];
        let p = v.map(|v| pos2(v.pos.x * SCALE, v.pos.y * SCALE));
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
        if area.abs() < 1e-6 {
            continue;
        }
        let x0 = p[0].x.min(p[1].x).min(p[2].x).max(clip.left() * SCALE).max(0.0).floor() as usize;
        let x1 = p[0].x.max(p[1].x).max(p[2].x).min(clip.right() * SCALE).min(iw).ceil().max(0.0) as usize;
        let y0 = p[0].y.min(p[1].y).min(p[2].y).max(clip.top() * SCALE).max(0.0).floor() as usize;
        let y1 = p[0].y.max(p[1].y).max(p[2].y).min(clip.bottom() * SCALE).min(ih).ceil().max(0.0) as usize;
        let cols = v.map(|v| v.color.to_array());
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((p[1].x - px) * (p[2].y - py) - (p[2].x - px) * (p[1].y - py)) / area;
                let w1 = ((p[2].x - px) * (p[0].y - py) - (p[0].x - px) * (p[2].y - py)) / area;
                let w2 = 1.0 - w0 - w1;
                // Top-left rule approximated by a hair of tolerance on one side only.
                if w0 < -1e-5 || w1 < -1e-5 || w2 < -1e-5 {
                    continue;
                }
                let u = w0 * v[0].uv.x + w1 * v[1].uv.x + w2 * v[2].uv.x;
                let t = w0 * v[0].uv.y + w1 * v[1].uv.y + w2 * v[2].uv.y;
                let s = tex.sample(u, t);
                let src: [f32; 4] = std::array::from_fn(|i| (w0 * cols[0][i] as f32 + w1 * cols[1][i] as f32 + w2 * cols[2][i] as f32) * s[i] / 255.0);
                let keep = 1.0 - src[3] / 255.0;
                let at = (y * iw as usize + x) * 3;
                for i in 0..3 {
                    buf[at + i] = (src[i] + buf[at + i] as f32 * keep).round().min(255.0) as u8;
                }
            }
        }
    }
}

/// The current page in its light appearance, two pixels per page unit, and the paper colour.
pub fn page(app: &mut App) -> Option<(image::RgbImage, [u8; 3])> {
    page_themed(app, false)
}

/// Wie `page`; mit `as_shown` im Hell/Dunkel der App und mit dem Papier, wie es dort aussieht.
fn page_themed(app: &mut App, as_shown: bool) -> Option<(image::RgbImage, [u8; 3])> {
    let dark = as_shown && crate::mac::theme_mix() > 0.5;
    let page = app.cur_page()?.clone();
    let mut width = 700.0f32;
    let mut height = 200.0f32;
    for it in &page.items {
        let h = match &it.body {
            crate::model::Body::Image { h, .. } | crate::model::Body::Graph { h, .. } | crate::model::Body::Chart { h, .. } | crate::model::Body::Embed { h, .. } | crate::model::Body::Web { h, .. } => *h + 40.0,
            _ => app.heights.get(&it.id).copied().unwrap_or(60.0),
        };
        width = width.max(it.x + if matches!(it.body, crate::model::Body::Math { .. }) { 500.0 } else { it.w });
        height = height.max(it.y + h);
    }
    for s in &page.strokes {
        for p in &s.pts {
            width = width.max(p[0]);
            height = height.max(p[1]);
        }
    }
    let size = vec2((width + 48.0).min(2400.0), (height + 60.0).min(14000.0));

    let ctx = egui::Context::default();
    crate::style::setup_fonts(&ctx);
    let theme = crate::mac::theme_mix();
    crate::mac::set_theme_mix(if dark { 1.0 } else { 0.0 });
    crate::mac::apply_style(&ctx);
    let textures_on_screen = std::mem::take(&mut app.textures);
    let kept = (app.zoom, app.focus, app.prev_focus, app.selected, app.math.take(), app.right, app.tool, app.lib.settings.dark);
    app.zoom = 1.0;
    app.focus = None;
    app.prev_focus = None;
    app.selected = None;
    app.right = crate::app::RightPanel::None;
    app.tool = crate::app::Tool::Type;
    app.lib.settings.dark = dark;
    app.printing = true;

    let mut textures = HashMap::new();
    let mut shapes = vec![];
    // Three passes: fonts, then the heights of the notes settle.
    for _ in 0..3 {
        let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)), max_texture_side: Some(8192), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(SCALE);
        let out = ctx.run(input, |ctx| {
            egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| crate::canvas::render_page(app, ui));
        });
        apply(&mut textures, out.textures_delta);
        shapes = out.shapes;
    }
    let bg = page.color.unwrap_or_else(|| if as_shown { let c = crate::mac::pal().page; [c.r(), c.g(), c.b()] } else { [255, 255, 255] });
    let mut img = image::RgbImage::from_pixel((size.x * SCALE) as u32, (size.y * SCALE) as u32, image::Rgb(bg));
    for prim in ctx.tessellate(shapes, SCALE) {
        if let egui::epaint::Primitive::Mesh(mesh) = &prim.primitive {
            if let Some(t) = textures.get(&mesh.texture_id) {
                raster(&mut img, mesh, t, prim.clip_rect);
            }
        }
    }

    app.printing = false;
    app.textures = textures_on_screen;
    (app.zoom, app.focus, app.prev_focus, app.selected, app.math, app.right, app.tool, app.lib.settings.dark) = kept;
    crate::mac::set_theme_mix(theme);
    Some((img, bg))
}

/// Ein Notizfeld als Bild, so wie es in der App aussieht (Hell/Dunkel, Feldhintergrund), ohne Alphakanal.
pub fn card(app: &mut App, id: u64) -> Option<image::RgbImage> {
    let (x, y, w) = app.cur_page()?.items.iter().find(|c| c.id == id).map(|c| (c.x, c.y, c.w))?;
    let (img, _) = page_themed(app, true)?;
    let h = app.heights.get(&id).copied().unwrap_or(40.0);
    let (x0, y0) = (((x - 8.0).max(0.0) * SCALE) as u32, ((y - 8.0).max(0.0) * SCALE) as u32);
    let x1 = (((x + w + 8.0) * SCALE) as u32).min(img.width());
    let y1 = (((y + h + 8.0) * SCALE) as u32).min(img.height());
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(image::imageops::crop_imm(&img, x0, y0, x1 - x0, y1 - y0).to_image())
}

pub fn png_bytes(img: &image::RgbImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Cuts the picture into A4 sheets and wraps them in a PDF.
pub fn pdf(img: &image::RgbImage, bg: [u8; 3]) -> Vec<u8> {
    pdf_pages(&[(img, bg)])
}

/// How the sheets look: sideways, margin in points, page numbers at the foot, text in the header.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfOpts {
    pub landscape: bool,
    pub margin: f32,
    pub numbers: bool,
    pub header: Option<String>,
    /// Invisible text for searching and marking: (x, y in page units, line). Only for a single picture.
    pub hidden: Vec<(f32, f32, String)>,
}

impl Default for PdfOpts {
    fn default() -> Self {
        PdfOpts { landscape: false, margin: 28.0, numbers: false, header: None, hidden: vec![] }
    }
}

/// Text for a PDF string in the standard font: Latin-1 letters stay, the rest becomes „?“.
fn pdf_text(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            c if (c as u32) < 0x20 => out.push(' '),
            c if (c as u32) < 0x7f => out.push(c),
            c if (0xA0..=0xFF).contains(&(c as u32)) => out.push_str(&format!("\\{:03o}", c as u32)),
            _ => out.push('?'),
        }
    }
    out
}

/// Wie `pdf`, für mehrere Seiten hintereinander; jede beginnt auf einem neuen Blatt.
pub fn pdf_pages(pictures: &[(&image::RgbImage, [u8; 3])]) -> Vec<u8> {
    pdf_pages_with(pictures, &PdfOpts::default())
}

pub fn pdf_pages_with(pictures: &[(&image::RgbImage, [u8; 3])], opts: &PdfOpts) -> Vec<u8> {
    let a4: (f32, f32) = if opts.landscape { (842.0, 595.0) } else { (595.0, 842.0) };
    // Header and foot need room of their own.
    let margin_top = opts.margin + if opts.header.is_some() { 16.0 } else { 0.0 };
    let margin_bottom = opts.margin + if opts.numbers { 16.0 } else { 0.0 };
    let (margin_side, margin_sum) = (opts.margin, margin_top + margin_bottom);
    let (aw, ah) = a4;
    let scale_for = |w: u32| ((aw - 2.0 * margin_side) / w as f32).min(0.75 / SCALE);
    // Ein Blatt: Bild, Hintergrund, oberer und unterer Rand im Bild.
    let mut sheets: Vec<(&image::RgbImage, [u8; 3], u32, u32)> = vec![];
    for &(img, bg) in pictures {
        let (w, h) = (img.width(), img.height());
        // Points per pixel: the page fills the sheet's width, but is never enlarged.
        let k = scale_for(w);
        let sheet = ((ah - margin_sum) / k) as u32;
        let mut cuts = vec![0u32];
        while cuts[cuts.len() - 1] + sheet < h {
            let from = cuts[cuts.len() - 1];
            // Break where the fewest dark pixels are, near the end of the sheet.
            let dark = |y: u32| (0..w).step_by(2).filter(|&x| img.get_pixel(x, y).0.iter().map(|&c| c as u32).sum::<u32>() < 420).count();
            let cut = (from + sheet * 85 / 100..from + sheet).rev().min_by_key(|&y| dark(y)).unwrap_or(from + sheet);
            cuts.push(cut);
        }
        cuts.push(h);
        sheets.extend(cuts.windows(2).map(|c| (img, bg, c[0], c[1])));
    }

    let mut out: Vec<u8> = b"%PDF-1.4\n".to_vec();
    let mut offsets: Vec<usize> = vec![];
    let n = sheets.len();
    let object = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, head: String, stream: Option<&[u8]>| {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{head}\n", offsets.len()).bytes());
        if let Some(s) = stream {
            out.extend(b"stream\n");
            out.extend(s);
            out.extend(b"\nendstream\n");
        }
        out.extend(b"endobj\n");
    };
    object(&mut out, &mut offsets, "<< /Type /Catalog /Pages 2 0 R >>".into(), None);
    let font_obj = 3 + n * 3;
    let kids: String = (0..n).map(|i| format!("{} 0 R ", 3 + i * 3)).collect();
    object(&mut out, &mut offsets, format!("<< /Type /Pages /Count {n} /Kids [ {kids}] >>"), None);
    for (i, &(img, bg, top, end)) in sheets.iter().enumerate() {
        let (w, part) = (img.width(), end - top);
        let k = scale_for(w);
        let slice = image::imageops::crop_imm(img, 0, top, w, part).to_image();
        let mut jpg = vec![];
        let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 92).encode_image(&slice);
        let base = 3 + i * 3;
        object(&mut out, &mut offsets, format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /XObject << /I {} 0 R >> /Font << /F1 {font_obj} 0 R >> >> /Contents {} 0 R >>", aw, ah, base + 2, base + 1), None);
        let (dw, dh) = (w as f32 * k, part as f32 * k);
        let [r, g, b] = bg.map(|c| c as f32 / 255.0);
        let mut draw = format!("{r:.3} {g:.3} {b:.3} rg 0 0 {aw} {ah} re f q {dw:.2} 0 0 {dh:.2} {:.2} {:.2} cm /I Do Q", (aw - dw) / 2.0, ah - margin_top - dh);
        // Invisible text (render mode 3) where the notes stand, so the PDF can be searched and marked.
        if pictures.len() == 1 {
            for (x, y, line) in &opts.hidden {
                let y_px = y * SCALE;
                if y_px >= top as f32 && y_px < end as f32 {
                    let at_y = ah - margin_top - (y_px - top as f32) * k - 9.0;
                    draw.push_str(&format!(" BT 3 Tr /F1 9 Tf {:.1} {:.1} Td ({}) Tj ET", (aw - dw) / 2.0 + x * SCALE * k, at_y, pdf_text(line)));
                }
            }
        }
        // Text in grey, in the standard font.
        if let Some(h) = &opts.header {
            draw.push_str(&format!(" BT /F1 9 Tf 0.45 0.45 0.45 rg {margin_side:.1} {:.1} Td ({}) Tj ET", ah - opts.margin - 6.0, pdf_text(h)));
        }
        if opts.numbers {
            let label = format!("Seite {} von {n}", i + 1);
            draw.push_str(&format!(" BT /F1 9 Tf 0.45 0.45 0.45 rg {:.1} {:.1} Td ({}) Tj ET", aw / 2.0 - 28.0, opts.margin - 2.0, pdf_text(&label)));
        }
        object(&mut out, &mut offsets, format!("<< /Length {} >>", draw.len()), Some(draw.as_bytes()));
        object(&mut out, &mut offsets, format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {part} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>", jpg.len()), Some(&jpg));
    }
    object(&mut out, &mut offsets, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(), None);
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).bytes());
    for o in &offsets {
        out.extend(format!("{o:010} 00000 n \n").bytes());
    }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).bytes());
    out
}

/// Handwriting as a black-on-white picture for the text recognition: PNG bytes and the box of the strokes in page units.
pub fn strokes_png(strokes: &[&crate::model::Stroke]) -> Option<(Vec<u8>, [f32; 4])> {
    let pts = strokes.iter().flat_map(|s| s.pts.iter());
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    if x0 > x1 {
        return None;
    }
    let (k, pad) = (2.0f32, 24.0f32);
    let (w, h) = (((x1 - x0) * k + 2.0 * pad).ceil().min(4000.0) as u32, ((y1 - y0) * k + 2.0 * pad).ceil().min(4000.0) as u32);
    let mut img = image::GrayImage::from_pixel(w.max(8), h.max(8), image::Luma([255]));
    let mut stamp = |cx: f32, cy: f32, r: f32| {
        let (ix, iy) = (cx as i32, cy as i32);
        let ri = r.ceil() as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                if (dx * dx + dy * dy) as f32 <= r * r {
                    let (px, py) = (ix + dx, iy + dy);
                    if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                        img.put_pixel(px as u32, py as u32, image::Luma([0]));
                    }
                }
            }
        }
    };
    for s in strokes {
        let r = (s.mm * 3.78 * k / 2.0).clamp(1.5, 4.0);
        let map = |p: &[f32; 2]| ((p[0] - x0) * k + pad, (p[1] - y0) * k + pad);
        for pair in s.pts.windows(2) {
            let (a, b) = (map(&pair[0]), map(&pair[1]));
            let n = ((b.0 - a.0).hypot(b.1 - a.1) / (r * 0.6)).ceil().max(1.0) as i32;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                stamp(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r);
            }
        }
        if s.pts.len() == 1 {
            let a = map(&s.pts[0]);
            stamp(a.0, a.1, r);
        }
    }
    let mut png = vec![];
    image::DynamicImage::ImageLuma8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    Some((png, [x0, y0, x1, y1]))
}

#[cfg(test)]
mod ink_tests {
    use super::*;
    use crate::model::{InkKind, Stroke};
    #[test]
    fn strokes_become_a_picture() {
        let s = Stroke { kind: InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts: vec![[10.0, 10.0], [60.0, 40.0]], fill: None, dashed: false };
        let (png, b) = strokes_png(&[&s]).unwrap();
        assert_eq!(b, [10.0, 10.0, 60.0, 40.0]);
        let img = image::load_from_memory(&png).unwrap().to_luma8();
        assert!(img.pixels().any(|p| p.0[0] == 0) && img.pixels().any(|p| p.0[0] == 255));
        assert!(strokes_png(&[]).is_none());
    }
}

#[cfg(test)]
mod print_tests {
    use super::*;
    #[test]
    fn pdf_options() {
        let img = image::RgbImage::from_pixel(400, 300, image::Rgb([255, 255, 255]));
        let plain = pdf_pages_with(&[(&img, [255, 255, 255])], &PdfOpts::default());
        assert!(String::from_utf8_lossy(&plain).contains("/MediaBox [0 0 595 842]"));
        let o = PdfOpts { landscape: true, margin: 14.0, numbers: true, header: Some("Übung (1)".into()), hidden: vec![(10.0, 0.0, "Suchwort".into())] };
        let s = pdf_pages_with(&[(&img, [255, 255, 255])], &o);
        let t = String::from_utf8_lossy(&s);
        assert!(t.contains("/MediaBox [0 0 842 595]"));
        assert!(t.contains("Seite 1 von 1"));
        assert!(t.contains("(\\334bung \\(1\\))"));
        assert!(t.contains("/BaseFont /Helvetica"));
        assert!(t.contains("3 Tr /F1 9 Tf") && t.contains("(Suchwort)"));
    }
}
