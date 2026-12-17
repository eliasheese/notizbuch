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

const COLORS: [Rgb; 6] = [[0, 0, 0], [0xD1, 0x24, 0x2F], [0xF0, 0x8C, 0x00], [0x2F, 0x9E, 0x44], [0x1C, 0x6E, 0xD6], [0x7B, 0x3F, 0xC4]];

fn thicker(mm: f32, factor: f32) -> f32 {
    (mm * factor).clamp(0.1, 20.0)
}

/// Kleine Leiste über der Lasso-Auswahl: Farbe und Strichstärke der ausgewählten Striche.
pub fn selection_bar(ctx: &egui::Context, around: Rect, page: &mut Page, sel: &[usize]) {
    let pos = pos2(around.left(), (around.top() - 40.0).max(ctx.screen_rect().top() + 8.0));
    egui::Area::new(Id::new("lasso_bar")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                for rgb in COLORS {
                    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                    ui.painter().circle_filled(r.center(), if resp.hovered() { 9.0 } else { 8.0 }, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                    ui.painter().circle_stroke(r.center(), 9.0, egui::Stroke::new(0.5, Color32::GRAY));
                    if resp.clicked() {
                        for &i in sel {
                            if let Some(s) = page.strokes.get_mut(i) {
                                s.color = rgb;
                            }
                        }
                    }
                }
                ui.separator();
                for (label, factor) in [("Dünner", 0.75), ("Dicker", 4.0 / 3.0)] {
                    if ui.button(label).clicked() {
                        for &i in sel {
                            if let Some(s) = page.strokes.get_mut(i) {
                                s.mm = thicker(s.mm, factor);
                            }
                        }
                    }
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
    fn a_click_finds_the_stroke() {
        let s = Stroke { kind: crate::model::InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts: vec![[0.0, 0.0], [100.0, 0.0]] };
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
