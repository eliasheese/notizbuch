//! Die Anleitungen im Hilfe-Menü. Der Text steht in `assets/anleitungen.txt`.

use crate::app::App;
use crate::mac;
use eframe::egui::{self, vec2, Margin, RichText, Sense};

const TEXT: &str = include_str!("../assets/anleitungen.txt");

/// Kapitel als (Überschrift, Zeilen).
pub fn chapters() -> Vec<(&'static str, Vec<&'static str>)> {
    let mut out: Vec<(&str, Vec<&str>)> = vec![];
    for line in TEXT.lines().map(str::trim_end) {
        if let Some(title) = line.strip_prefix("# ") {
            out.push((title, vec![]));
        } else if let Some(c) = out.last_mut().filter(|_| !line.is_empty()) {
            c.1.push(line);
        }
    }
    out
}

pub fn window(app: &mut App, ctx: &egui::Context) {
    let Some(mut current) = app.guide else { return };
    let chapters = chapters();
    let mut open = true;
    egui::Window::new("Anleitungen").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
        let p = mac::pal();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(180.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for (i, (title, _)) in chapters.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(180.0, 28.0), Sense::click());
                    mac::row_hover(ui, &resp, r, current == i);
                    mac::text_in(ui.painter(), r, 10.0, title, mac::font(13.0), p.label);
                    if resp.clicked() {
                        current = i;
                    }
                }
            });
            ui.separator();
            egui::Frame::none().inner_margin(Margin::symmetric(10.0, 4.0)).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(440.0);
                    ui.set_height(360.0);
                    let Some((title, lines)) = chapters.get(current) else { return };
                    // Beim Kapitelwechsel weich einblenden.
                    let shown = mac::anim(ui.ctx(), egui::Id::new(("guide", current)), true, 0.22);
                    ui.multiply_opacity(0.2 + 0.8 * shown);
                    egui::ScrollArea::vertical().id_salt(("guide_text", current)).auto_shrink([false, false]).show(ui, |ui| {
                        ui.label(RichText::new(*title).font(mac::semibold(17.0)).color(p.label));
                        ui.add_space(8.0);
                        for line in lines {
                            match line.strip_prefix("- ") {
                                Some(item) => {
                                    ui.horizontal_top(|ui| {
                                        ui.label(RichText::new("•").color(p.secondary));
                                        ui.add(egui::Label::new(RichText::new(item).font(mac::font(13.0))).wrap());
                                    });
                                }
                                None => {
                                    ui.add(egui::Label::new(RichText::new(*line).font(mac::font(13.0))).wrap());
                                }
                            }
                            ui.add_space(5.0);
                        }
                    });
                });
            });
        });
    });
    // Wie jedes Hilfsfenster auf dem Mac schließt auch dieses mit Esc.
    open &= !ctx.input(|i| i.key_pressed(egui::Key::Escape));
    app.guide = open.then_some(current);
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_chapter_has_a_title_and_text() {
        let c = super::chapters();
        assert!(c.len() >= 8);
        assert!(c.iter().all(|(t, l)| !t.is_empty() && !l.is_empty()));
    }
}
