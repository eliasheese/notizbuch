//! Selbst gezeichnete Symbole für den klassischen Aufbau. Alles aus Linien, Kreisen und Rechtecken des
//! egui-Painters; keine Dateien, Schriften oder Symbole Dritter. Der Raum ist ±12 Einheiten groß und wird
//! auf `size` Punkte skaliert.

use eframe::egui::{self, pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};

const INK: Color32 = Color32::from_rgb(0xD6, 0xD6, 0xD6);
const ORANGE: Color32 = Color32::from_rgb(0xF2, 0xA1, 0x2E);
const BLUE: Color32 = Color32::from_rgb(0x4E, 0x9B, 0xF0);
const RED: Color32 = Color32::from_rgb(0xE5, 0x48, 0x3A);
const GREEN: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
const YELLOW: Color32 = Color32::from_rgb(0xF2, 0xDB, 0x3D);
const PURPLE: Color32 = Color32::from_rgb(0xA5, 0x6B, 0xDC);

struct P<'a> {
    p: &'a Painter,
    c: Pos2,
    k: f32,
    ink: Color32,
}

impl P<'_> {
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.c + vec2(x, y) * self.k
    }
    fn st(&self, col: Color32, w: f32) -> Stroke {
        Stroke::new((w * self.k).max(1.0), col)
    }
    fn line(&self, a: (f32, f32), b: (f32, f32), col: Color32, w: f32) {
        self.p.line_segment([self.pt(a.0, a.1), self.pt(b.0, b.1)], self.st(col, w));
    }
    fn poly(&self, pts: &[(f32, f32)], col: Color32, w: f32) {
        self.p.add(Shape::line(pts.iter().map(|q| self.pt(q.0, q.1)).collect(), self.st(col, w)));
    }
    fn closed(&self, pts: &[(f32, f32)], col: Color32, w: f32) {
        self.p.add(Shape::closed_line(pts.iter().map(|q| self.pt(q.0, q.1)).collect(), self.st(col, w)));
    }
    fn fill(&self, pts: &[(f32, f32)], col: Color32) {
        self.p.add(Shape::convex_polygon(pts.iter().map(|q| self.pt(q.0, q.1)).collect(), col, Stroke::NONE));
    }
    fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, col: Color32, w: f32) {
        self.p.rect_stroke(Rect::from_min_max(self.pt(x0, y0), self.pt(x1, y1)), r * self.k, self.st(col, w));
    }
    fn rectf(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, col: Color32) {
        self.p.rect_filled(Rect::from_min_max(self.pt(x0, y0), self.pt(x1, y1)), r * self.k, col);
    }
    fn circle(&self, x: f32, y: f32, r: f32, col: Color32, w: f32) {
        self.p.circle_stroke(self.pt(x, y), r * self.k, self.st(col, w));
    }
    fn circlef(&self, x: f32, y: f32, r: f32, col: Color32) {
        self.p.circle_filled(self.pt(x, y), r * self.k, col);
    }
    fn curve(&self, f: impl Fn(f32) -> (f32, f32), n: usize, col: Color32, w: f32) {
        let pts: Vec<(f32, f32)> = (0..=n).map(|i| f(i as f32 / n as f32)).collect();
        self.poly(&pts, col, w);
    }
}

/// Zeichnet das Symbol `name` mit Mittelpunkt `c` und Kantenlänge `size`. `dim` blendet es ab (nicht verfügbar).
pub fn paint(painter: &Painter, name: &str, c: Pos2, size: f32, dim: bool) {
    let ink = if dim { Color32::from_gray(0x6E) } else { INK };
    let q = P { p: painter, c, k: size / 24.0, ink };
    let a = |col: Color32| if dim { Color32::from_gray(0x70) } else { col };
    match name {
        // ---------------------------------------------------------------- Start
        "paste" => {
            q.rect(-9.0, -9.0, 5.0, 10.0, 2.0, a(ORANGE), 1.6);
            q.rectf(-6.0, -11.0, 0.0, -7.0, 1.5, a(ORANGE));
            q.rect(-2.0, -3.0, 10.0, 11.0, 1.5, ink, 1.4);
            q.rectf(-1.0, -2.0, 9.0, 10.0, 1.0, Color32::from_gray(0x2A));
        }
        "cut" => {
            q.line((-5.0, -9.0), (3.0, 3.0), ink, 1.2);
            q.line((5.0, -9.0), (-3.0, 3.0), ink, 1.2);
            q.circle(-4.0, 6.0, 3.0, a(BLUE), 1.2);
            q.circle(4.0, 6.0, 3.0, a(BLUE), 1.2);
        }
        "copy" => {
            q.closed(&[(-8.0, -9.0), (2.0, -9.0), (5.0, -6.0), (5.0, 5.0), (-8.0, 5.0)], ink, 1.3);
            q.closed(&[(-3.0, -4.0), (4.0, -4.0), (8.0, 0.0), (8.0, 10.0), (-3.0, 10.0)], ink, 1.3);
        }
        "brush" => {
            q.fill(&[(1.0, -10.0), (6.0, -6.0), (-1.0, 1.0), (-5.0, -3.0)], a(YELLOW));
            q.closed(&[(-1.0, 1.0), (-5.0, -3.0), (-10.0, 4.0), (-4.0, 9.0), (2.0, 6.0)], a(ORANGE), 1.3);
            q.line((-8.0, 5.0), (-4.0, 3.0), a(ORANGE), 1.0);
        }
        "bullets" => {
            for (i, y) in [-6.0f32, 0.0, 6.0].iter().enumerate() {
                q.rectf(-10.0, y - 1.8, -6.0, y + 1.8, 0.5, a(if i == 0 { BLUE } else { BLUE }));
                q.line((-2.0, *y), (10.0, *y), ink, 1.3);
            }
        }
        "numbers" => {
            for y in [-6.0f32, 0.0, 6.0] {
                q.line((-2.0, y), (10.0, y), ink, 1.3);
            }
            for (i, y) in [-6.0f32, 0.0, 6.0].iter().enumerate() {
                q.line((-9.0, y - 2.0), (-7.0, y - 2.0), a(BLUE), 1.0);
                q.line((-9.0, y + 2.0), (-7.0, y + 2.0), a(BLUE), 1.0);
                let _ = i;
            }
        }
        "outdent" | "indent" => {
            for y in [-8.0f32, -3.0, 2.0, 7.0] {
                q.line((-1.0, y), (10.0, y), ink, 1.2);
            }
            q.line((-10.0, 0.0), (-3.0, 0.0), a(BLUE), 1.2);
            if name == "outdent" {
                q.poly(&[(-6.0, -3.0), (-10.0, 0.0), (-6.0, 3.0)], a(BLUE), 1.2);
            } else {
                q.poly(&[(-7.0, -3.0), (-3.0, 0.0), (-7.0, 3.0)], a(BLUE), 1.2);
            }
        }
        "clearfmt" => {
            q.line((-9.0, 8.0), (-3.0, -8.0), ink, 1.5);
            q.line((-3.0, -8.0), (3.0, 8.0), ink, 1.5);
            q.line((-6.0, 2.0), (0.0, 2.0), ink, 1.2);
            q.fill(&[(3.0, 3.0), (7.0, -1.0), (11.0, 3.0), (7.0, 7.0)], a(Color32::from_rgb(0xC0, 0x86, 0xE8)));
        }
        "bold" => q.text("F", 1.0),
        "italic" => q.text("K", 1.0),
        "underline" => {
            q.text("U", 1.0);
            q.line((-6.0, 10.0), (6.0, 10.0), ink, 1.2);
        }
        "strike" => {
            q.text("ab", 0.9);
            q.line((-8.0, 0.0), (8.0, 0.0), ink, 1.2);
        }
        "sub" => {
            q.text("x", 0.9);
            q.p.text(q.pt(7.0, 6.0), egui::Align2::CENTER_CENTER, "2", egui::FontId::proportional(7.0 * q.k * 1.6), a(BLUE));
        }
        "highlighter" => {
            q.fill(&[(-2.0, -10.0), (8.0, -2.0), (3.0, 4.0), (-7.0, -4.0)], ink);
            q.rectf(-10.0, 7.0, 9.0, 11.0, 0.0, a(Color32::from_rgb(0x8A, 0x8A, 0x1E)));
        }
        "fontcolor" => {
            q.text("A", 1.0);
            q.rectf(-9.0, 8.0, 9.0, 11.0, 0.0, a(RED));
        }
        "align" => {
            q.line((-9.0, -6.0), (9.0, -6.0), ink, 1.3);
            q.line((-9.0, -1.0), (3.0, -1.0), ink, 1.3);
            q.line((-9.0, 4.0), (9.0, 4.0), ink, 1.3);
            q.line((-9.0, 9.0), (3.0, 9.0), ink, 1.3);
        }
        "xclear" => {
            q.line((-8.0, -8.0), (8.0, 8.0), a(Color32::from_rgb(0xB0, 0x50, 0x4A)), 1.6);
            q.line((-8.0, 8.0), (8.0, -8.0), a(Color32::from_rgb(0xB0, 0x50, 0x4A)), 1.6);
        }
        "task" => {
            q.circlef(0.0, 0.0, 9.0, a(Color32::from_rgb(0x88, 0x2F, 0xB7)));
            q.poly(&[(-4.0, 0.5), (-1.0, 3.5), (4.5, -3.0)], Color32::WHITE, 1.6);
        }
        "tag" => {
            q.closed(&[(-9.0, -3.0), (-9.0, -9.0), (-3.0, -9.0), (9.0, 3.0), (3.0, 9.0)], a(PURPLE), 1.6);
            q.circlef(-5.0, -5.0, 1.6, a(PURPLE));
        }
        "star" => {
            let mut pts = vec![];
            for i in 0..10 {
                let r = if i % 2 == 0 { 10.0 } else { 4.2 };
                let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                pts.push((r * ang.cos(), r * ang.sin()));
            }
            q.fill(&pts, a(ORANGE));
        }
        "mic" => {
            q.rectf(-4.0, -11.0, 4.0, 3.0, 4.0, a(BLUE));
            q.curve(|t| { let a = t * std::f32::consts::PI; (-8.0 * a.cos(), 1.0 + 7.0 * a.sin()) }, 16, ink, 1.4);
            q.line((0.0, 8.0), (0.0, 11.0), ink, 1.4);
            q.line((-4.0, 11.0), (4.0, 11.0), ink, 1.4);
        }
        // ---------------------------------------------------------------- Einfügen
        "table" => {
            q.rect(-10.0, -9.0, 10.0, 9.0, 1.5, ink, 1.3);
            q.line((-10.0, -3.0), (10.0, -3.0), ink, 1.1);
            q.line((-10.0, 3.0), (10.0, 3.0), ink, 1.1);
            q.line((-3.5, -9.0), (-3.5, 9.0), ink, 1.1);
            q.line((3.5, -9.0), (3.5, 9.0), ink, 1.1);
            q.rectf(-10.0, -9.0, 10.0, -3.0, 1.0, Color32::from_gray(0x55));
        }
        "clip" => {
            q.curve(|t| { let a = t * std::f32::consts::PI; (3.0 - 3.0 * a.cos(), -8.0 - 3.0 * a.sin()) }, 12, ink, 1.4);
            q.poly(&[(0.0, -8.0), (0.0, 7.0)], ink, 1.4);
            q.poly(&[(6.0, -8.0), (6.0, 8.0)], ink, 1.4);
            q.curve(|t| { let a = t * std::f32::consts::PI; (3.0 - 3.0 * a.cos(), 8.0 + 3.0 * a.sin()) }, 12, ink, 1.4);
            q.line((3.0, -5.0), (3.0, 6.0), ink, 1.4);
        }
        "print" => {
            q.rect(-7.0, -10.0, 7.0, 10.0, 1.5, a(BLUE), 1.4);
            q.rectf(-4.0, -6.0, 4.0, -2.0, 0.0, a(BLUE));
            for y in [1.0f32, 4.0, 7.0] {
                q.line((-4.0, y), (4.0, y), a(BLUE), 1.0);
            }
        }
        "picture" => {
            q.rect(-10.0, -8.0, 10.0, 8.0, 1.5, ink, 1.3);
            q.fill(&[(-10.0, 8.0), (-4.0, -1.0), (1.0, 5.0), (4.0, 1.0), (10.0, 8.0)], a(BLUE));
            q.circlef(5.0, -3.5, 2.0, a(YELLOW));
        }
        "screenshot" => {
            // Auswahlrahmen aus vier Ecken mit einem kleinen Bild darin
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                q.line((10.0 * sx, 7.0 * sy), (10.0 * sx, 10.0 * sy), ink, 1.4);
                q.line((10.0 * sx, 10.0 * sy), (7.0 * sx, 10.0 * sy), ink, 1.4);
            }
            q.rect(-5.0, -4.0, 5.0, 4.0, 1.0, ink, 1.1);
            q.circlef(-2.0, -1.0, 1.1, a(GREEN));
            q.poly(&[(-5.0, 4.0), (-1.0, 0.5), (1.5, 2.5), (3.0, 1.0), (5.0, 4.0)], ink, 1.0);
        }
        "link" => {
            q.rect(-11.0, -2.0, 2.0, 8.0, 5.0, ink, 1.4);
            q.rect(-2.0, -8.0, 11.0, 2.0, 5.0, ink, 1.4);
        }
        "pi" => {
            q.line((-8.0, -7.0), (8.0, -7.0), ink, 1.6);
            q.line((-4.0, -7.0), (-4.0, 8.0), ink, 1.6);
            q.poly(&[(3.0, -7.0), (3.0, 4.0), (4.0, 8.0), (7.0, 8.0)], ink, 1.6);
        }
        "date" => {
            q.rect(-9.0, -8.0, 9.0, 9.0, 1.5, ink, 1.2);
            q.line((-9.0, -4.0), (9.0, -4.0), ink, 1.2);
            q.line((-5.0, -10.0), (-5.0, -6.0), ink, 1.2);
            q.line((5.0, -10.0), (5.0, -6.0), ink, 1.2);
            q.text_at("7", 0.0, 2.5, 0.6);
        }
        "datetime" => {
            q.rect(-9.0, -8.0, 7.0, 8.0, 1.5, ink, 1.2);
            q.line((-9.0, -4.0), (7.0, -4.0), ink, 1.2);
            q.circlef(5.0, 6.0, 5.5, Color32::from_gray(0x29));
            q.circle(5.0, 6.0, 5.0, a(BLUE), 1.2);
            q.poly(&[(5.0, 3.0), (5.0, 6.0), (7.5, 6.0)], a(BLUE), 1.0);
        }
        "audio" => {
            q.rectf(-4.0, -11.0, 3.0, 2.0, 3.5, ink);
            q.curve(|t| { let a = t * std::f32::consts::PI; (-0.5 - 7.0 * a.cos(), 0.0 + 6.0 * a.sin()) }, 14, ink, 1.3);
            q.circlef(7.0, 7.0, 4.0, a(RED));
            q.circle(7.0, 7.0, 4.5, Color32::from_gray(0x29), 1.0);
        }
        "meeting" => {
            q.rect(-10.0, -9.0, 10.0, 10.0, 1.5, ink, 1.2);
            q.line((-10.0, -4.0), (10.0, -4.0), ink, 1.2);
            q.line((-5.0, -11.0), (-5.0, -7.0), ink, 1.2);
            q.line((5.0, -11.0), (5.0, -7.0), ink, 1.2);
            q.circlef(0.0, 3.0, 0.9, ink);
        }
        "sticker" => {
            q.circle(0.0, 0.0, 10.0, ink, 1.4);
            q.circlef(-3.5, -3.0, 1.2, ink);
            q.circlef(3.5, -3.0, 1.2, ink);
            q.curve(|t| { let a = t * std::f32::consts::PI; (-5.5 * a.cos(), 2.0 + 4.0 * a.sin()) }, 12, ink, 1.3);
        }
        // ---------------------------------------------------------------- Zeichnen
        "textmode" => {
            q.text_at("AI", -2.0, -5.0, 0.85);
            q.fill(&[(-9.0, -2.0), (-9.0, 9.0), (-6.0, 6.0), (-3.5, 11.0), (-1.5, 10.0), (-4.0, 5.0), (0.0, 5.0)], Color32::from_gray(0xE8));
        }
        "lasso" => {
            for i in 0..12 {
                let t0 = i as f32 / 12.0 * std::f32::consts::TAU;
                if i % 2 == 0 {
                    let (t1, r) = (t0 + 0.38, 9.0);
                    q.line((r * t0.cos(), 1.0 + r * 0.8 * t0.sin()), (r * t1.cos(), 1.0 + r * 0.8 * t1.sin()), ink, 1.2);
                }
            }
            q.line((7.0, 5.0), (7.0, 11.0), a(GREEN), 1.6);
            q.line((4.0, 8.0), (10.0, 8.0), a(GREEN), 1.6);
        }
        "spaceins" => {
            q.line((-10.0, -6.0), (10.0, -6.0), a(BLUE), 1.2);
            q.line((-10.0, 6.0), (10.0, 6.0), a(BLUE), 1.2);
            q.line((0.0, -4.0), (0.0, 4.0), ink, 1.2);
            q.poly(&[(-2.5, -1.5), (0.0, -4.0), (2.5, -1.5)], ink, 1.1);
            q.poly(&[(-2.5, 1.5), (0.0, 4.0), (2.5, 1.5)], ink, 1.1);
        }
        "eraser" => {
            q.fill(&[(-9.0, 0.0), (-2.0, -8.0), (8.0, 1.0), (1.0, 9.0)], a(Color32::from_rgb(0xE8, 0x9A, 0xB0)));
            q.fill(&[(-9.0, 0.0), (-4.0, -5.5), (3.0, 1.0), (-2.0, 7.0)], a(Color32::from_rgb(0xB0, 0xB0, 0xB0)));
            q.line((-10.0, 10.0), (10.0, 10.0), ink, 1.2);
        }
        "pen" => {
            q.closed(&[(-3.0, -11.0), (3.0, -11.0), (3.0, 1.0), (0.0, 10.0), (-3.0, 1.0)], ink, 1.3);
            q.line((-3.0, -3.0), (3.0, -3.0), ink, 1.0);
        }
        "marker" => {
            q.fill(&[(-3.5, -11.0), (3.5, -11.0), (3.5, 0.0), (0.0, 10.0), (-3.5, 0.0)], a(Color32::from_rgb(0x3E, 0x6B, 0xE8)));
            q.line((-3.5, -4.0), (3.5, -4.0), Color32::from_gray(0x20), 1.0);
        }
        "textmarker" => {
            q.fill(&[(-6.0, -3.0), (5.0, -11.0), (10.0, -4.0), (-1.0, 4.0)], a(YELLOW));
            q.closed(&[(-6.0, -3.0), (-1.0, 4.0), (-4.0, 8.0), (-9.0, 8.0), (-8.0, 2.0)], ink, 1.2);
            q.rectf(-10.0, 9.0, 4.0, 11.0, 0.0, a(YELLOW));
        }
        "inkcolor" => {
            q.fill(&[(0.0, -10.0), (8.0, -4.0), (3.0, 2.0), (-5.0, -4.0)], a(BLUE));
            q.line((-4.0, -4.0), (-8.0, 2.0), ink, 1.3);
            q.rectf(-10.0, 6.0, 10.0, 10.0, 0.0, Color32::WHITE);
        }
        // ---------------------------------------------------------------- Ansicht
        "newwindow" => {
            q.rect(-11.0, -6.0, 8.0, 10.0, 1.5, ink, 1.2);
            q.line((-11.0, -2.0), (8.0, -2.0), ink, 1.0);
            q.line((6.0, -11.0), (6.0, -3.0), a(GREEN), 1.5);
            q.line((2.0, -7.0), (10.0, -7.0), a(GREEN), 1.5);
        }
        "sun" => {
            q.circle(0.0, 0.0, 4.0, ink, 1.3);
            for i in 0..8 {
                let ang = i as f32 * std::f32::consts::FRAC_PI_4;
                q.line((6.5 * ang.cos(), 6.5 * ang.sin()), (10.0 * ang.cos(), 10.0 * ang.sin()), ink, 1.2);
            }
        }
        "reader" => {
            q.closed(&[(-11.0, -8.0), (-1.0, -8.0), (-1.0, 8.0), (-11.0, 8.0)], ink, 1.2);
            q.closed(&[(1.0, -8.0), (11.0, -8.0), (11.0, 8.0), (1.0, 8.0)], ink, 1.2);
            q.curve(|t| { let a = t * 2.4 - 1.2; (5.0 + 2.0 * a.cos(), 1.0 + 5.0 * a.sin()) }, 8, a(BLUE), 1.4);
        }
        "versions" => {
            q.closed(&[(-8.0, -10.0), (2.0, -10.0), (6.0, -6.0), (6.0, 10.0), (-8.0, 10.0)], a(ORANGE), 1.3);
            q.rectf(-4.0, -2.0, 10.0, 8.0, 1.0, a(ORANGE));
        }
        "trash" => {
            q.rect(-7.0, -5.0, 7.0, 10.0, 1.5, ink, 1.3);
            q.line((-9.0, -6.0), (9.0, -6.0), ink, 1.3);
            q.rect(-3.0, -10.0, 3.0, -6.0, 1.0, ink, 1.2);
            for x in [-3.0f32, 0.0, 3.0] {
                q.line((x, -2.0), (x, 7.0), ink, 1.0);
            }
        }
        "zoomout" | "zoomin" => {
            q.circle(-2.0, -2.0, 7.5, ink, 1.4);
            q.line((3.5, 3.5), (10.0, 10.0), ink, 1.6);
            q.line((-5.5, -2.0), (1.5, -2.0), ink, 1.3);
            if name == "zoomin" {
                q.line((-2.0, -5.5), (-2.0, 1.5), ink, 1.3);
            }
        }
        "lock" => {
            q.rect(-7.0, -1.0, 7.0, 10.0, 2.0, ink, 1.4);
            q.curve(|t| { let a = t * std::f32::consts::PI; (-4.5 * a.cos(), -1.0 - 6.0 * a.sin()) }, 14, ink, 1.4);
        }
        "paper" => {
            q.rect(-8.0, -10.0, 8.0, 10.0, 1.0, ink, 1.2);
            q.rectf(-4.0, -1.0, 11.0, 12.0, 1.0, a(ORANGE));
        }
        "ruled" => {
            q.rect(-10.0, -9.0, 10.0, 9.0, 1.0, a(BLUE), 1.3);
            for y in [-4.0f32, 0.0, 4.0] {
                q.line((-10.0, y), (10.0, y), a(RED), 1.0);
            }
            q.line((-4.0, -9.0), (-4.0, 9.0), a(BLUE), 1.0);
        }
        "hidetitle" => {
            q.closed(&[(-8.0, -10.0), (8.0, -10.0), (8.0, 10.0), (-8.0, 10.0)], ink, 1.2);
            q.line((-5.0, -6.0), (5.0, -6.0), ink, 1.4);
            q.line((6.0, -11.0), (-6.0, 11.0), a(RED), 1.4);
        }
        "authors" => {
            q.circle(-2.0, -4.0, 4.0, ink, 1.3);
            q.curve(|t| { let a = t * std::f32::consts::PI; (-2.0 - 8.0 * a.cos(), 10.0 - 7.0 * a.sin()) }, 14, ink, 1.3);
            q.circle(5.5, 5.5, 3.5, ink, 1.2);
            q.line((8.0, 8.0), (11.0, 11.0), ink, 1.3);
        }
        "translate" => {
            q.rectf(-11.0, -10.0, 1.0, 2.0, 1.0, a(BLUE));
            q.text_at("A", -5.0, -4.0, 0.7);
            q.p.text(q.pt(6.0, 5.0), egui::Align2::CENTER_CENTER, "あ", egui::FontId::proportional(9.0 * q.k * 1.6), a(GREEN));
        }
        "access" => {
            q.closed(&[(-8.0, -10.0), (3.0, -10.0), (7.0, -6.0), (7.0, 10.0), (-8.0, 10.0)], ink, 1.2);
            q.circlef(2.0, -0.5, 1.5, a(BLUE));
            q.line((-1.0, 3.0), (5.0, 3.0), a(BLUE), 1.3);
            q.line((2.0, 1.5), (2.0, 7.0), a(BLUE), 1.3);
        }
        "captions" => {
            q.rect(-11.0, -7.0, 11.0, 7.0, 3.0, ink, 1.4);
            q.text_at("CC", 0.0, 0.0, 0.62);
        }
        "fit" => {
            q.rect(-10.0, -6.0, 10.0, 6.0, 1.0, a(BLUE), 1.3);
            q.line((-7.0, 0.0), (7.0, 0.0), a(BLUE), 1.3);
        }
        "reset" => {
            q.rect(-9.0, -8.0, 9.0, 8.0, 1.0, a(BLUE), 1.3);
        }
        "chev" => {
            q.poly(&[(-6.0, -3.0), (0.0, 3.0), (6.0, -3.0)], ink, 1.8);
        }
        "bulb" => {
            q.circle(0.0, -3.0, 7.0, ink, 1.4);
            q.line((-3.0, 7.0), (3.0, 7.0), ink, 1.4);
            q.line((-2.0, 10.0), (2.0, 10.0), ink, 1.4);
        }
        _ => {}
    }
}

impl P<'_> {
    fn text(&self, s: &str, scale: f32) {
        self.text_at(s, 0.0, 0.0, scale);
    }
    fn text_at(&self, s: &str, x: f32, y: f32, scale: f32) {
        self.p.text(self.pt(x, y), egui::Align2::CENTER_CENTER, s, egui::FontId::proportional(20.0 * self.k * scale), self.ink);
    }
}
