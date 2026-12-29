//! Einstellungen › Skins: wählen, eigene anlegen und bearbeiten, importieren, exportieren.

use crate::app::App;
use crate::mac;
use crate::skin::{self, Layout, Skin};
use eframe::egui::{self, vec2, Color32, RichText, Ui};

const GROUPS: [(&str, &[(&str, &str)]); 4] = [
    ("Flächen", &[("window", "Fenster"), ("page", "Seite"), ("sidebar", "Seitenleiste"), ("popover", "Menüs und Dialoge"), ("titlebar", "Titelzeile (klassisch)"), ("ribbon", "Menüband (klassisch)"), ("rail", "Symbolleiste links (klassisch)"), ("sections", "Abschnitte (klassisch)"), ("pages", "Seitenliste (klassisch)")]),
    ("Text", &[("label", "Text"), ("page_text", "Text auf der Seite"), ("secondary", "Zweitrangiger Text"), ("tertiary", "Schwacher Text"), ("action", "Aktionstext (klassisch)")]),
    ("Akzent und Auswahl", &[("accent", "Akzent"), ("on_accent", "Text auf Akzent"), ("selection", "Auswahl"), ("sections_sel", "Gewählter Abschnitt (klassisch)"), ("pages_sel", "Gewählte Seite (klassisch)"), ("hover", "Mauszeiger darüber")]),
    ("Linien und Knöpfe", &[("separator", "Trennlinien"), ("glass_border", "Rahmen"), ("control", "Knopf"), ("control_border", "Knopfrand"), ("field", "Eingabefeld")]),
];

fn swatches(ui: &mut Ui, s: &Skin, dark: bool) {
    let p = skin_pal(s, dark);
    for c in [p.0, p.1, p.2, p.3] {
        let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
        ui.painter().rect_filled(r, 7.0, c);
        ui.painter().circle_stroke(r.center(), 7.0, egui::Stroke::new(0.5_f32, mac::pal().control_border));
    }
}

/// Vier Farben zur Vorschau: Fenster, Seite, Seitenleiste, Akzent.
fn skin_pal(s: &Skin, dark: bool) -> (Color32, Color32, Color32, Color32) {
    let std = |d: bool, n: &str| match (d, n) {
        (false, "window") => "#ffffff",
        (false, "page") => "#ffffff",
        (false, "sidebar") => "#f2f2f5",
        (false, _) => "#007aff",
        (true, "window") => "#1e1e20",
        (true, "page") => "#1e1e20",
        (true, "sidebar") => "#2a2a2d",
        (true, _) => "#0a84ff",
    };
    let g = |n: &str| skin::parse_hex(s.colors(dark).get(n).map(|x| x.as_str()).unwrap_or(std(dark, n))).unwrap_or(Color32::GRAY);
    (g("window"), g("page"), g("sidebar"), g("accent"))
}

fn file_name(s: &Skin) -> String {
    format!("{}.nbskin", s.id)
}

pub fn tab(app: &mut App, ui: &mut Ui) {
    let p = mac::pal();
    let mut pick: Option<String> = None;
    let mut dup = false;
    let mut import = false;
    let mut export = false;
    let mut delete = false;
    let dark_now = p.dark;
    let cur = app.lib.settings.skin.clone();
    let all = skin::all(&app.lib.settings.custom_skins);
    ui.label(RichText::new(crate::lang::tr("Ein Skin ändert Farben, Rundungen, Linien, Abstände und den Aufbau der Oberfläche. Hell und Dunkel bleibt davon unabhängig.")).font(mac::font(11.0)).color(p.secondary));
    ui.add_space(8.0);
    for s in &all {
        let on = s.id == cur;
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if on {
            ui.painter().rect_filled(r, 8.0, p.selection);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, 8.0, p.hover);
        }
        ui.painter().circle_stroke(egui::pos2(r.left() + 16.0, r.center().y), 6.5, egui::Stroke::new(1.2_f32, if on { p.accent } else { p.tertiary }));
        if on {
            ui.painter().circle_filled(egui::pos2(r.left() + 16.0, r.center().y), 3.5, p.accent);
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(egui::pos2(r.left() + 32.0, r.top()), egui::pos2(r.right() - 8.0, r.bottom()))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let tag = if skin::is_builtin(&s.id) { "" } else { "  ·  eigener" };
        child.add(egui::Label::new(RichText::new(format!("{}{}", crate::lang::tr(&s.name), crate::lang::tr(tag))).font(mac::font(13.0)).color(p.label)).selectable(false));
        child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            swatches(ui, s, dark_now);
            if s.layout == Layout::Klassisch {
                ui.label(RichText::new(crate::lang::tr("Aufbau klassisch")).font(mac::font(11.0)).color(p.secondary));
            }
        });
        if resp.clicked() {
            pick = Some(s.id.clone());
        }
    }
    ui.add_space(10.0);
    let editable = !skin::is_builtin(&cur);
    ui.horizontal(|ui| {
        if mac::push_button(ui, if editable { "Duplizieren" } else { "Zum Bearbeiten duplizieren" }, mac::ButtonKind::Normal).clicked() {
            dup = true;
        }
        if mac::push_button(ui, "Importieren …", mac::ButtonKind::Normal).clicked() {
            import = true;
        }
        if mac::push_button(ui, "Exportieren …", mac::ButtonKind::Normal).clicked() {
            export = true;
        }
        if editable && mac::push_button(ui, "Löschen", mac::ButtonKind::Destructive).clicked() {
            delete = true;
        }
    });
    if let Some(m) = app.skin_msg.as_ref() {
        ui.add_space(4.0);
        ui.label(RichText::new(m).font(mac::font(11.0)).color(p.secondary));
    }

    let custom = &mut app.lib.settings.custom_skins;
    if editable {
        if let Some(sk) = custom.iter_mut().find(|c| c.id == cur) {
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new(crate::lang::tr("Eigenen Skin bearbeiten")).font(mac::semibold(13.0)));
            ui.add_space(6.0);
            egui::Grid::new("skin_edit").num_columns(2).spacing(vec2(18.0, 8.0)).min_col_width(170.0).show(ui, |ui| {
                ui.label(crate::lang::tr("Name"));
                ui.add(egui::TextEdit::singleline(&mut sk.name).desired_width(240.0));
                ui.end_row();
                ui.label(crate::lang::tr("Aufbau"));
                let i = (sk.layout == Layout::Klassisch) as usize;
                if let Some(n) = mac::segmented(ui, egui::Id::new("skin_layout"), &["Standard", "Klassisch"], i, 24.0) {
                    sk.layout = if n == 1 { Layout::Klassisch } else { Layout::Standard };
                }
                ui.end_row();
                let m = &mut sk.metrics;
                for (label, v, lo, hi) in [
                    ("Rundung von Knöpfen", &mut m.radius_control, 0.0, 20.0),
                    ("Rundung von Fenstern", &mut m.radius_window, 0.0, 28.0),
                    ("Rundung von Flächen", &mut m.radius_panel, 0.0, 28.0),
                    ("Linienstärke", &mut m.hairline, 0.5, 3.0),
                    ("Abstände (Faktor)", &mut m.spacing, 0.6, 1.6),
                    ("Schriftgröße (Faktor)", &mut m.font_scale, 0.8, 1.4),
                    ("Zeilenhöhe", &mut m.row_height, 20.0, 44.0),
                ] {
                    ui.label(crate::lang::tr(label));
                    ui.add(egui::Slider::new(v, lo..=hi).max_decimals(1));
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            let edit_dark = ui.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("skin_edit_dark"), dark_now));
            let mut ed = edit_dark;
            if let Some(i) = mac::segmented(ui, egui::Id::new("skin_edit_mode"), &["Farben für Hell", "Farben für Dunkel"], ed as usize, 24.0) {
                ed = i == 1;
                ui.data_mut(|d| d.insert_temp(egui::Id::new("skin_edit_dark"), ed));
            }
            ui.add_space(6.0);
            let base = if ed { skin::builtin()[0].dark.clone() } else { skin::builtin()[0].light.clone() };
            let _ = base;
            for (group, items) in GROUPS {
                ui.label(RichText::new(crate::lang::tr(group)).font(mac::font(11.0)).color(p.secondary));
                for (key, label) in items {
                    ui.horizontal(|ui| {
                        ui.add_sized(vec2(230.0, 20.0), egui::Label::new(crate::lang::tr(label)));
                        let set = sk.colors(ed).get(*key).cloned();
                        let mut c = set.as_deref().and_then(skin::parse_hex).unwrap_or_else(|| default_color(key, ed));
                        if ui.color_edit_button_srgba(&mut c).changed() {
                            sk.colors_mut(ed).insert(key.to_string(), skin::to_hex(c));
                        }
                        let mut hex = set.clone().unwrap_or_else(|| "(von Standard)".to_string());
                        if set.is_some() && ui.add(egui::TextEdit::singleline(&mut hex).desired_width(90.0)).lost_focus() && skin::parse_hex(&hex).is_some() {
                            sk.colors_mut(ed).insert(key.to_string(), hex);
                        } else if set.is_none() {
                            ui.label(RichText::new(crate::lang::tr("vom Standard-Skin")).font(mac::font(11.0)).color(p.tertiary));
                        }
                        if set.is_some() && mac::hint(mac::push_button(ui, "Zurücksetzen", mac::ButtonKind::Normal), "Wert des Standard-Skins nehmen").clicked() {
                            sk.colors_mut(ed).remove(*key);
                        }
                    });
                }
                ui.add_space(4.0);
            }
        }
    }

    // Aktionen nach dem Zeichnen, damit nichts gleichzeitig geliehen ist.
    if let Some(id) = pick {
        app.lib.settings.skin = id;
        app.skin_msg = None;
    }
    if dup {
        let base = skin::find(&app.lib.settings.skin, &app.lib.settings.custom_skins);
        let mut n = base.clone();
        n.name = format!("{} (Kopie)", base.name);
        n.id = skin::unique_id(&n.name, &app.lib.settings.custom_skins);
        app.lib.settings.skin = n.id.clone();
        app.lib.settings.custom_skins.push(n);
        app.skin_msg = None;
    }
    if delete {
        let id = app.lib.settings.skin.clone();
        app.lib.settings.custom_skins.retain(|c| c.id != id);
        app.lib.settings.skin = "standard".into();
    }
    if export {
        let s = skin::find(&app.lib.settings.skin, &app.lib.settings.custom_skins);
        if let Some(path) = rfd::FileDialog::new().set_file_name(file_name(&s)).add_filter("Notizbuch-Skin", &["nbskin", "json"]).save_file() {
            app.skin_msg = Some(match std::fs::write(&path, s.to_json()) {
                Ok(()) => format!("Exportiert nach {}", path.display()),
                Err(e) => format!("Export fehlgeschlagen: {e}"),
            });
        }
    }
    if import {
        if let Some(path) = rfd::FileDialog::new().add_filter("Notizbuch-Skin", &["nbskin", "json"]).pick_file() {
            app.skin_msg = Some(match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Skin::from_json(&t)) {
                Ok(mut s) => {
                    s.id = skin::unique_id(&s.id, &app.lib.settings.custom_skins);
                    let name = s.name.clone();
                    app.lib.settings.skin = s.id.clone();
                    app.lib.settings.custom_skins.push(s);
                    format!("„{name}“ importiert")
                }
                Err(e) => e,
            });
        }
    }
}

/// Wert, den ein nicht überschriebener Eintrag im Standard-Skin hat (nur zur Anzeige im Farbwähler).
fn default_color(key: &str, dark: bool) -> Color32 {
    let h = match (dark, key) {
        (false, "window" | "page" | "titlebar" | "ribbon" | "pages") => "#ffffff",
        (false, "sidebar" | "rail" | "sections") => "#f2f2f5",
        (false, "popover") => "#fafafc",
        (false, "label" | "page_text") => "#1d1d1f",
        (false, "secondary") => "#6e6e73",
        (false, "tertiary") => "#a1a1a6",
        (false, "separator") => "#e3e3e8",
        (false, "accent" | "action") => "#007aff",
        (true, "window" | "page" | "titlebar" | "ribbon" | "pages") => "#1e1e20",
        (true, "sidebar" | "rail" | "sections") => "#2a2a2d",
        (true, "popover") => "#303033",
        (true, "label") => "#f2f2f7",
        (true, "page_text") => "#ececee",
        (true, "secondary") => "#98989f",
        (true, "tertiary") => "#636368",
        (true, "separator") => "#38383b",
        (true, "accent" | "action") => "#0a84ff",
        (true, "control") => "#48484c",
        (false, "control") => "#ffffff",
        (false, "on_accent") | (true, "on_accent") => "#ffffff",
        (false, _) => "#e8e8ec",
        (true, _) => "#3a3a3d",
    };
    skin::parse_hex(h).unwrap()
}
