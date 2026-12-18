//! Striche glätten, ausgewählte Striche ändern und Bilder groß ansehen.

use eframe::egui::{self, pos2, vec2, Color32, Id, Key, Modifiers, Rect, Sense};

use crate::app::App;
use crate::model::{Page, Rgb, Stroke};

/// Nimmt das Zittern aus einem Freihandstrich; Anfang und Ende bleiben, wo sie sind.
pub fn smooth(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = pts.to_vec();
    for _ in 0..2 {
        let prev = out.clone();
        for i in 1..prev.len().saturating_sub(1) {
            let (a, b, c) = (prev[i - 1], prev[i], prev[i + 1]);
            // Ecken (Richtungswechsel um mehr als 60°) bleiben spitz.
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            let len = (u[0].hypot(u[1])) * (v[0].hypot(v[1]));
            if len > 0.0 && (u[0] * v[0] + u[1] * v[1]) / len < 0.5 {
                continue;
            }
            out[i] = [(a[0] + 2.0 * b[0] + c[0]) / 4.0, (a[1] + 2.0 * b[1] + c[1]) / 4.0];
        }
    }
    out
}

/// Liegt der Punkt (Seitenkoordinaten) auf dem Strich? `slack` ist die Zugabe zur halben Breite.
pub fn hits(s: &Stroke, at: [f32; 2], slack: f32) -> bool {
    let reach = s.mm * crate::style::MM_TO_PX / 2.0 + slack;
    let near = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx * dx + dy * dy;
        let t = if len > 0.0 { (((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
        (at[0] - a[0] - t * dx).hypot(at[1] - a[1] - t * dy) <= reach
    };
    match s.pts.as_slice() {
        [one] => near(*one, *one),
        pts => pts.windows(2).any(|w| near(w[0], w[1])),
    }
}

/// Füllen lässt sich nur eine geschlossene Form ohne Einbuchtungen (Rechteck, Ellipse, Dreieck, Raute).
pub fn can_fill(pts: &[[f32; 2]]) -> bool {
    if pts.len() < 4 {
        return false;
    }
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    if (first[0] - last[0]).hypot(first[1] - last[1]) > 1.0 {
        return false;
    }
    let ring = &pts[..pts.len() - 1];
    let n = ring.len();
    let (mut turn, mut total) = (0.0f32, 0.0f32);
    for i in 0..n {
        let (a, b, c) = (ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let cross = u[0] * v[1] - u[1] * v[0];
        if cross.abs() > 1e-3 {
            if turn * cross < 0.0 {
                return false;
            }
            turn = cross;
        }
        total += cross.atan2(u[0] * v[0] + u[1] * v[1]);
    }
    // Genau eine Umdrehung: sonst überschneidet sich der Umriss.
    (total.abs() - std::f32::consts::TAU).abs() < 0.1
}

/// Nimmt aus einem Strich nur das heraus, was im Kreis um `q` liegt. `None`: nicht berührt.
pub fn erase_part(s: &Stroke, q: [f32; 2], reach: f32) -> Option<Vec<Stroke>> {
    let inside = |p: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) <= reach;
    let mut parts: Vec<Vec<[f32; 2]>> = vec![vec![]];
    let mut hit = false;
    let at = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    if let Some(&first) = s.pts.first() {
        if inside(first) {
            hit = true;
        } else {
            parts[0].push(first);
        }
    }
    for w in s.pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (d, f) = ([b[0] - a[0], b[1] - a[1]], [a[0] - q[0], a[1] - q[1]]);
        let (aa, bb, cc) = (d[0] * d[0] + d[1] * d[1], 2.0 * (f[0] * d[0] + f[1] * d[1]), f[0] * f[0] + f[1] * f[1] - reach * reach);
        let disc = bb * bb - 4.0 * aa * cc;
        if aa > 0.0 && disc > 0.0 {
            // Eintritt und Austritt entlang der Strecke (0 = a, 1 = b).
            let (t0, t1) = ((-bb - disc.sqrt()) / (2.0 * aa), (-bb + disc.sqrt()) / (2.0 * aa));
            if t0 < 1.0 && t1 > 0.0 {
                hit = true;
                if t0 > 0.0 {
                    parts.last_mut().unwrap().push(at(a, b, t0));
                }
                parts.push(vec![]);
                if t1 < 1.0 {
                    parts.last_mut().unwrap().extend([at(a, b, t1), b]);
                }
                continue;
            }
        }
        if !inside(b) {
            parts.last_mut().unwrap().push(b);
        }
    }
    hit.then(|| parts.into_iter().filter(|p| p.len() > 1).map(|pts| Stroke { pts, fill: None, ..s.clone() }).collect())
}

const COLORS: [Rgb; 6] = [[0, 0, 0], [0xD1, 0x24, 0x2F], [0xF0, 0x8C, 0x00], [0x2F, 0x9E, 0x44], [0x1C, 0x6E, 0xD6], [0x7B, 0x3F, 0xC4]];

fn thicker(mm: f32, factor: f32) -> f32 {
    (mm * factor).clamp(0.1, 20.0)
}

/// Kleine Leiste über der Lasso-Auswahl: Farbe und Strichstärke der ausgewählten Striche.
/// Vergrößert (`factor`) oder dreht (um 90° im Uhrzeigersinn) die Striche um ihre gemeinsame Mitte.
pub fn transform(strokes: &mut [Stroke], sel: &[usize], factor: f32, turn: bool) {
    let points = || sel.iter().filter_map(|&i| strokes.get(i)).flat_map(|s| s.pts.iter().copied());
    let Some(first) = points().next() else { return };
    let (min, max) = points().fold((first, first), |(a, b), p| ([a[0].min(p[0]), a[1].min(p[1])], [b[0].max(p[0]), b[1].max(p[1])]));
    let c = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
    for &i in sel {
        if let Some(s) = strokes.get_mut(i) {
            for p in &mut s.pts {
                let (mut x, mut y) = ((p[0] - c[0]) * factor, (p[1] - c[1]) * factor);
                if turn {
                    (x, y) = (-y, x);
                }
                *p = [c[0] + x, c[1] + y];
            }
        }
    }
}

/// Hängt Kopien der Striche leicht versetzt an und gibt ihre Nummern zurück.
pub fn duplicate(strokes: &mut Vec<Stroke>, sel: &[usize]) -> Vec<usize> {
    let mut copies: Vec<Stroke> = sel.iter().filter_map(|&i| strokes.get(i).cloned()).collect();
    copies.iter_mut().flat_map(|s| s.pts.iter_mut()).for_each(|p| *p = [p[0] + 16.0, p[1] + 16.0]);
    let start = strokes.len();
    strokes.extend(copies);
    (start..strokes.len()).collect()
}

pub fn selection_bar(ctx: &egui::Context, around: Rect, page: &mut Page, sel: &mut Vec<usize>) {
    let pos = pos2(around.left(), (around.top() - 40.0).max(ctx.screen_rect().top() + 8.0));
    egui::Area::new(Id::new("lasso_bar")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                for rgb in COLORS {
                    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                    ui.painter().circle_filled(r.center(), if resp.hovered() { 9.0 } else { 8.0 }, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                    ui.painter().circle_stroke(r.center(), 9.0, egui::Stroke::new(0.5_f32, Color32::GRAY));
                    if resp.clicked() {
                        for &i in sel.iter() {
                            if let Some(s) = page.strokes.get_mut(i) {
                                s.color = rgb;
                            }
                        }
                    }
                }
                ui.separator();
                let picked = || sel.iter().filter_map(|&i| page.strokes.get(i));
                let fillable = picked().any(|s| can_fill(&s.pts));
                let filled = picked().any(|s| s.fill.is_some());
                let dashed = picked().any(|s| s.dashed);
                if ui.selectable_label(dashed, "Gestrichelt").clicked() {
                    for &i in sel.iter() {
                        if let Some(s) = page.strokes.get_mut(i) {
                            s.dashed = !dashed;
                        }
                    }
                }
                if fillable && ui.selectable_label(filled, "Füllen").clicked() {
                    for &i in sel.iter() {
                        if let Some(s) = page.strokes.get_mut(i).filter(|s| can_fill(&s.pts)) {
                            s.fill = (!filled).then_some(s.color);
                        }
                    }
                }
                for (label, factor) in [("Dünner", 0.75), ("Dicker", 4.0 / 3.0)] {
                    if ui.button(label).clicked() {
                        for &i in sel.iter() {
                            if let Some(s) = page.strokes.get_mut(i) {
                                s.mm = thicker(s.mm, factor);
                            }
                        }
                    }
                }
                ui.separator();
                if ui.button("Größer").clicked() {
                    transform(&mut page.strokes, sel, 1.25, false);
                }
                if ui.button("Kleiner").clicked() {
                    transform(&mut page.strokes, sel, 0.8, false);
                }
                if ui.button("Drehen").on_hover_text("Um 90° nach rechts").clicked() {
                    transform(&mut page.strokes, sel, 1.0, true);
                }
                if ui.button("Duplizieren").clicked() {
                    *sel = duplicate(&mut page.strokes, sel);
                }
            });
        });
    });
}

/// Das angeklickte Bild über dem ganzen Fenster; Klick oder Esc schließt.
pub fn viewer(app: &mut App, ctx: &egui::Context) {
    let Some(file) = app.viewer.clone() else { return };
    let Some(tex) = app.textures.get(&file) else {
        app.viewer = None;
        return;
    };
    let (id, size) = (tex.id(), tex.size_vec2());
    let screen = ctx.screen_rect();
    let mut close = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    egui::Area::new(Id::new("image_viewer")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let (all, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(all, 0.0, Color32::from_black_alpha(220));
        // Kleine Bilder werden nicht aufgeblasen.
        let room = all.shrink(40.0).size();
        let scale = (room.x / size.x).min(room.y / size.y).min(1.0);
        let target = Rect::from_center_size(all.center(), size * scale);
        ui.painter().image(id, target, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        close |= resp.clicked();
    });
    if close {
        app.viewer = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_simple_closed_shapes_can_be_filled() {
        let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]];
        assert!(can_fill(&square));
        assert!(can_fill(&crate::extras::ShapeKind::Ellipse.points([0.0, 0.0], [40.0, 20.0], false)));
        assert!(!can_fill(&square[..4]));
        assert!(!can_fill(&[[0.0, 0.0], [10.0, 0.0], [5.0, 3.0], [5.0, 10.0], [0.0, 0.0]]));
    }

    #[test]
    fn selection_scales_turns_and_duplicates() {
        let s = Stroke { kind: crate::model::InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts: vec![[0.0, 0.0], [10.0, 0.0]], fill: None, dashed: false };
        let mut all = vec![s];
        transform(&mut all, &[0], 2.0, false);
        assert_eq!(all[0].pts, [[-5.0, 0.0], [15.0, 0.0]]);
        transform(&mut all, &[0], 1.0, true);
        assert_eq!(all[0].pts, [[5.0, -10.0], [5.0, 10.0]]);
        assert_eq!(duplicate(&mut all, &[0]), [1]);
        assert_eq!(all[1].pts[0], [21.0, 6.0]);
    }

    #[test]
    fn the_partial_eraser_cuts_a_gap() {
        let s = Stroke { kind: crate::model::InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts: vec![[0.0, 0.0], [100.0, 0.0]], fill: None, dashed: false };
        let parts = erase_part(&s, [50.0, 0.0], 10.0).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].pts, [[0.0, 0.0], [40.0, 0.0]]);
        assert!((parts[1].pts[0][0] - 60.0).abs() < 0.01 && parts[1].pts[1] == [100.0, 0.0]);
        assert!(erase_part(&s, [50.0, 20.0], 10.0).is_none());
        assert_eq!(erase_part(&s, [0.0, 0.0], 200.0).unwrap().len(), 0);
    }

    #[test]
    fn a_click_finds_the_stroke() {
        let s = Stroke { kind: crate::model::InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts: vec![[0.0, 0.0], [100.0, 0.0]], fill: None, dashed: false };
        assert!(hits(&s, [50.0, 4.0], 5.0));
        assert!(!hits(&s, [50.0, 20.0], 5.0));
        assert!(!hits(&s, [120.0, 0.0], 5.0));
    }

    #[test]
    fn smoothing_keeps_ends_and_corners() {
        let shaky = [[0.0, 0.0], [10.0, 1.0], [20.0, -1.0], [30.0, 1.0], [40.0, 0.0]];
        let s = smooth(&shaky);
        assert_eq!((s.len(), s[0], s[4]), (5, shaky[0], shaky[4]));
        assert!(s[2][1].abs() < 0.5);
        let corner = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        assert_eq!(smooth(&corner), corner);
        assert_eq!(smooth(&[[1.0, 1.0]]), [[1.0, 1.0]]);
    }
}
