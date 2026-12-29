//! The settings window (⌘,) and the help window.

use crate::app::App;
use crate::mac;
use crate::model::Lines;
use crate::style;
use eframe::egui::{self, vec2, RichText, Ui};

const PAGES: [&str; 7] = ["Allgemein", "Schrift", "Seiten", "Schreiben", "Sicherung", "Skins", "Webserver"];

fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.label(crate::lang::tr(label));
    ui.horizontal(add);
    ui.end_row();
}

/// Eigene Farben: ein Klick entfernt, rechts daneben kommt eine neue dazu.
fn colors(ui: &mut Ui, key: &str, list: &mut Vec<crate::model::Rgb>) {
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(300.0);
        let mut gone = None;
        for (i, c) in list.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), egui::Sense::click());
            ui.painter().circle_filled(r.center(), if resp.hovered() { 9.0 } else { 8.0 }, egui::Color32::from_rgb(c[0], c[1], c[2]));
            if resp.on_hover_text("Entfernen").clicked() {
                gone = Some(i);
            }
        }
        if let Some(i) = gone {
            list.remove(i);
        }
        let id = egui::Id::new(("new_color", key));
        let mut new: crate::model::Rgb = ui.data(|d| d.get_temp(id)).unwrap_or([0x8E, 0x44, 0xAD]);
        ui.color_edit_button_srgb(&mut new);
        if ui.button("+").on_hover_text("Farbe merken").clicked() && !list.contains(&new) && list.len() < 16 {
            list.push(new);
        }
        ui.data_mut(|d| d.insert_temp(id, new));
    });
}

/// Liste der Kürzel mit einer Zeile zum Hinzufügen.
fn shortcuts(ui: &mut Ui, list: &mut Vec<(String, String)>) {
    let mut gone = None;
    egui::ScrollArea::vertical().id_salt("shortcuts").max_height(66.0).show(ui, |ui| {
        for (i, (from, to)) in list.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.small_button("−").clicked() {
                    gone = Some(i);
                }
                ui.label(format!("{from} = {to}"));
            });
        }
    });
    if let Some(i) = gone {
        list.remove(i);
    }
    let key = egui::Id::new("new_shortcut");
    let (mut from, mut to): (String, String) = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut from).hint_text("Kürzel").desired_width(64.0));
        ui.add(egui::TextEdit::singleline(&mut to).hint_text("wird zu").desired_width(150.0));
        let ok = !from.trim().is_empty() && !from.contains(char::is_whitespace) && !to.is_empty();
        if ui.add_enabled(ok, egui::Button::new("+")).clicked() {
            list.retain(|(f, _)| *f != from);
            list.push((std::mem::take(&mut from), std::mem::take(&mut to)));
        }
    });
    ui.data_mut(|d| d.insert_temp(key, (from, to)));
}

fn note(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(mac::font(11.0)).color(mac::pal().secondary));
}

fn contents(app: &mut App, ui: &mut Ui) {
    // Beschriftungen sind keine Textfelder: kein Text-Cursor, kein versehentliches Markieren.
    ui.style_mut().interaction.selectable_labels = false;
    ui.vertical_centered(|ui| {
        if let Some(i) = mac::segmented(ui, egui::Id::new("prefs_tabs"), &PAGES, app.prefs_tab, 28.0) {
            app.prefs_tab = i;
        }
    });
    ui.add_space(14.0);
    if app.prefs_tab == 5 {
        crate::skinui::tab(app, ui);
        return;
    }
    if app.prefs_tab == 6 {
        crate::web::prefs_ui(app, ui);
        return;
    }
    let old = app.lib.settings.clone();
    let s = &mut app.lib.settings;
    let templates = &mut app.lib.templates;
    let mut edit_tpl: Option<usize> = None;
    let mut check_now = false;
    egui::Grid::new("prefs_grid").num_columns(2).spacing(vec2(18.0, 12.0)).min_col_width(170.0).show(ui, |ui| match app.prefs_tab {
        0 => {
            row(ui, "Erscheinungsbild", |ui| {
                let cur = if s.follow_system { 0 } else if s.dark { 2 } else { 1 };
                if let Some(i) = mac::segmented(ui, egui::Id::new("prefs_theme"), &["System", "Hell", "Dunkel"], cur, 24.0) {
                    s.follow_system = i == 0;
                    if i > 0 {
                        s.dark = i == 2;
                    }
                }
            });
            row(ui, "Geschützte Abschnitte", |ui| {
                let name = |m: u32| match m {
                    0 => "Nur im Ruhezustand sperren".to_string(),
                    1 => "Nach 1 Minute sperren".to_string(),
                    m => format!("Nach {m} Minuten sperren"),
                };
                egui::ComboBox::from_id_salt("prefs_lock").icon(mac::combo_icon).width(220.0).selected_text(name(s.lock_minutes)).show_ui(ui, |ui| {
                    for m in [1u32, 5, 10, 30, 60, 0] {
                        ui.selectable_value(&mut s.lock_minutes, m, name(m));
                    }
                });
            });
            row(ui, "Beim Start", |ui| {
                mac::switch(ui, &mut s.reopen_last, "Zuletzt geöffnete Seite zeigen");
            });
            row(ui, "Seitenliste", |ui| {
                mac::switch(ui, &mut s.pages_left, "Links neben der Seite");
            });
            row(ui, "Datum in der Seitenliste", |ui| {
                mac::switch(ui, &mut s.show_dates, "Anzeigen");
            });
            row(ui, "Rahmen der Notizfelder", |ui| {
                mac::switch(ui, &mut s.always_show_containers, "Immer anzeigen");
            });
            row(ui, "Gesperrte Abschnitte", |ui| {
                mac::switch(ui, &mut s.hide_locked_names, "Namen in der Liste verbergen");
            });
            row(ui, "Updates", |ui| {
                mac::switch(ui, &mut s.check_updates, "Beim Start nach neuer Version suchen");
                if mac::push_button(ui, "Jetzt suchen", mac::ButtonKind::Normal).clicked() {
                    check_now = true;
                }
            });
            row(ui, "Sprache", |ui| {
                let cur = s.english as usize;
                if let Some(i) = mac::segmented(ui, egui::Id::new("prefs_lang"), &["Deutsch", "English"], cur, 24.0) {
                    s.english = i == 1;
                }
            });
            row(ui, "Textcursor", |ui| {
                mac::switch(ui, &mut s.smooth_caret, "Gleitender Cursor beim Tippen");
            });
            row(ui, "Menüleiste", |ui| {
                mac::switch(ui, &mut s.menubar_icon, "Symbol für schnelle Notiz");
            });
            row(ui, "Menüband", |ui| {
                mac::switch(ui, &mut s.ribbon_labels, "Symbole beschriften");
            });
            row(ui, "Trackpad", |ui| {
                mac::switch(ui, &mut s.swipe_nav, "Mit zwei Fingern wischen: Zurück / Vor");
            });
            row(ui, "Eingeklapptes Menüband", |ui| {
                mac::switch(ui, &mut s.compact_bar, "Schmale Werkzeugleiste zeigen");
            });
            row(ui, "Register zeigen", |ui| {
                ui.horizontal_wrapped(|ui| {
                    // Start bleibt immer; Formel, Tabelle und Bild erscheinen nur, wenn sie gebraucht werden.
                    for (i, name) in [(0u8, "Datei"), (1, "Start"), (2, "Einfügen"), (3, "Zeichnen"), (4, "Ansicht"), (5, "Formel"), (6, "Tabelle"), (7, "Bild")] {
                        let mut on = i == 1 || !s.hidden_tabs.contains(&i);
                        if ui.add_enabled(i != 1, egui::Checkbox::new(&mut on, crate::lang::tr(name))).changed() {
                            s.hidden_tabs.retain(|x| *x != i);
                            if !on {
                                s.hidden_tabs.push(i);
                            }
                        }
                    }
                });
            });
        }
        1 => {
            let shown = s.default_font.and_then(style::font_name).unwrap_or_else(|| crate::lang::tr("Standard"));
            row(ui, "Standardschrift", |ui| {
                egui::ComboBox::from_id_salt("prefs_font").icon(mac::combo_icon).width(190.0).selected_text(shown).show_ui(ui, |ui| {
                    if let Some(c) = crate::sysfonts::picker(ui, &app.sys_fonts, &mut app.font_search, &mut s.extra_fonts, s.default_font, false) {
                        s.default_font = c;
                        ui.close_menu();
                    }
                });
            });
            if !s.styles.is_empty() {
                row(ui, "Eigene Formatvorlagen", |ui| {
                    ui.vertical(|ui| {
                        let mut gone = None;
                        for (i, st) in s.styles.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                if ui.small_button("−").on_hover_text("Löschen").clicked() {
                                    gone = Some(i);
                                }
                                ui.add(egui::TextEdit::singleline(&mut st.name).desired_width(150.0));
                                ui.label(format!("⌃⌘{}", i + 1));
                            });
                        }
                        if let Some(i) = gone {
                            s.styles.remove(i);
                        }
                    });
                });
            }
            row(ui, "Zeilenabstand", |ui| {
                let name = |v: f32| if (v - 1.0).abs() < 0.01 { "Einfach".to_string() } else { format!("{v:.2}").trim_end_matches('0').trim_end_matches('.').replace('.', ",") + "-fach" };
                egui::ComboBox::from_id_salt("prefs_spacing").icon(mac::combo_icon).width(100.0).selected_text(name(s.line_spacing)).show_ui(ui, |ui| {
                    for v in [0.9_f32, 1.0, 1.15, 1.5, 2.0] {
                        ui.selectable_value(&mut s.line_spacing, v, name(v));
                    }
                });
            });
            row(ui, "Eigene Farben", |ui| colors(ui, "color", &mut s.own_colors));
            row(ui, "Eigene Markerfarben", |ui| colors(ui, "highlight", &mut s.own_highlights));
            row(ui, "Standard-Schriftgröße", |ui| {
                egui::ComboBox::from_id_salt("prefs_size").icon(mac::combo_icon).width(80.0).selected_text(format!("{}", s.default_size)).show_ui(ui, |ui| {
                    for v in style::FONT_SIZES {
                        ui.selectable_value(&mut s.default_size, v, format!("{v}"));
                    }
                });
            });
            ui.label("");
            note(ui, "Gilt für Text ohne eigene Schriftart oder Größe.");
            ui.end_row();
        }
        2 => {
            row(ui, "Standard-Seitenzoom", |ui| {
                egui::ComboBox::from_id_salt("prefs_zoom").icon(mac::combo_icon).width(80.0).selected_text(format!("{:.0} %", s.default_zoom * 100.0)).show_ui(ui, |ui| {
                    for v in [0.5, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0] {
                        ui.selectable_value(&mut s.default_zoom, v, format!("{:.0} %", v * 100.0));
                    }
                });
            });
            row(ui, "Drucken und PDF", |ui| {
                mac::switch(ui, &mut s.print_landscape, "Querformat");
            });
            row(ui, "", |ui| {
                mac::switch(ui, &mut s.print_numbers, "Seitenzahlen unten");
            });
            row(ui, "", |ui| {
                mac::switch(ui, &mut s.print_header, "Seitentitel in der Kopfzeile");
            });
            row(ui, "Rand beim Drucken", |ui| {
                egui::ComboBox::from_id_salt("prefs_margin").icon(mac::combo_icon).width(150.0).selected_text(format!("{} pt", s.print_margin)).show_ui(ui, |ui| {
                    for v in [14u8, 28, 42, 56] {
                        ui.selectable_value(&mut s.print_margin, v, format!("{v} pt"));
                    }
                });
            });
            row(ui, "Linien neuer Seiten", |ui| {
                egui::ComboBox::from_id_salt("prefs_lines").icon(mac::combo_icon).width(190.0).selected_text(s.new_page_lines.label()).show_ui(ui, |ui| {
                    for l in Lines::ALL {
                        ui.selectable_value(&mut s.new_page_lines, l, l.label());
                    }
                });
            });
            {
                row(ui, "Eigene Vorlagen", |ui| {
                    ui.vertical(|ui| {
                        if templates.is_empty() {
                            note(ui, "Noch keine. Seite öffnen, dann Einfügen › Als Vorlage.");
                        }
                        let mut gone = None;
                        let mut swap = None;
                        let count = templates.len();
                        for (i, t) in templates.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                if ui.small_button("−").on_hover_text("Vorlage löschen").clicked() {
                                    gone = Some(i);
                                }
                                let preview = format!("{} Notizfelder · {}", t.items.len(), t.preview());
                                ui.add(egui::TextEdit::singleline(&mut t.title).desired_width(150.0)).on_hover_text(preview);
                                if ui.add_enabled(i > 0, egui::Button::new("↑").small()).on_hover_text("Nach oben").clicked() {
                                    swap = Some((i, i - 1));
                                }
                                if ui.add_enabled(i + 1 < count, egui::Button::new("↓").small()).on_hover_text("Nach unten").clicked() {
                                    swap = Some((i, i + 1));
                                }
                                if ui.small_button("Bearbeiten").on_hover_text("Öffnet eine Seite daraus. Danach „Als Vorlage speichern“ mit demselben Titel ersetzt die Vorlage.").clicked() {
                                    edit_tpl = Some(i);
                                }
                            });
                        }
                        if let Some((a, b)) = swap {
                            templates.swap(a, b);
                        }
                        if let Some(i) = gone {
                            templates.remove(i);
                        }
                    });
                });
            }
            row(ui, "Farbe neuer Seiten", |ui| {
                let mut on = s.new_page_color.is_some();
                if mac::switch(ui, &mut on, "Eigene Farbe") {
                    s.new_page_color = on.then_some([0xFF, 0xF9, 0xDB]);
                }
                if let Some(c) = &mut s.new_page_color {
                    ui.color_edit_button_srgb(c);
                }
            });
        }
        3 => {
            row(ui, "Eigene Tags", |ui| {
                ui.vertical(|ui| {
                    let mut gone = false;
                    let last = s.custom_tags.len().saturating_sub(1);
                    for (i, (name, glyph, col)) in s.custom_tags.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(glyph).desired_width(26.0));
                            ui.add(egui::TextEdit::singleline(name).desired_width(130.0).hint_text("Name"));
                            let shown = style::BASE_COLORS.iter().position(|b| b == col).map_or("Eigene Farbe", |k| style::COLOR_NAMES[k]);
                            egui::ComboBox::from_id_salt(("ctag_color", i)).icon(mac::combo_icon).width(90.0).selected_text(shown).show_ui(ui, |ui| {
                                for (k, b) in style::BASE_COLORS.iter().enumerate() {
                                    ui.selectable_value(col, *b, style::COLOR_NAMES[k]);
                                }
                            });
                            if i == last && ui.small_button("−").on_hover_text("Letzten Tag löschen (Markierungen verschwinden)").clicked() {
                                gone = true;
                            }
                        });
                    }
                    if gone {
                        s.custom_tags.pop();
                    }
                    if ui.small_button("＋ Neuer Tag").clicked() {
                        s.custom_tags.push((format!("Tag {}", s.custom_tags.len() + 1), "●".into(), style::BASE_COLORS[4]));
                    }
                    ui.label(egui::RichText::new("Neue Tags stehen im Ribbon unter Start › Tags, in der Menüleiste nach einem Neustart.").size(11.0));
                });
            });
            row(ui, "Rechtschreibung", |ui| {
                mac::switch(ui, &mut s.spellcheck, "Beim Schreiben prüfen");
            });
            row(ui, "Zeichnen", |ui| {
                mac::switch(ui, &mut s.smooth_ink, "Freihandstriche glätten");
            });
            row(ui, "Bilder", |ui| {
                mac::switch(ui, &mut s.shrink_images, "Sehr große beim Einsetzen verkleinern");
            });
            row(ui, "Automatische Listen", |ui| {
                mac::switch(ui, &mut s.auto_lists, "* - + und 1. mit Leertaste");
            });
            row(ui, "Typografie", |ui| {
                mac::switch(ui, &mut s.auto_typography, "„Anführung“, – und → beim Tippen");
            });
            row(ui, "Eigene Kürzel", |ui| {
                ui.vertical(|ui| shortcuts(ui, &mut s.replacements));
            });
            row(ui, "Rechnen", |ui| {
                mac::switch(ui, &mut s.auto_calc, "Ergebnis nach = einsetzen");
            });
            row(ui, "Formen", |ui| {
                mac::switch(ui, &mut s.shape_assist, "Gezeichnete Formen erkennen");
            });
            row(ui, "Bilder und PDFs", |ui| {
                mac::switch(ui, &mut s.ocr, "Text darin für die Suche erkennen");
            });
        }
        _ => {
            row(ui, "Tägliche Sicherungen", |ui| {
                egui::ComboBox::from_id_salt("prefs_days").icon(mac::combo_icon).width(100.0).selected_text(format!("{} Tage", s.backup_days)).show_ui(ui, |ui| {
                    for d in [7u32, 14, 30, 90, 365] {
                        ui.selectable_value(&mut s.backup_days, d, format!("{d} Tage"));
                    }
                });
            });
            row(ui, "Zweiter Ordner", |ui| {
                if mac::push_button(ui, "Wählen …", mac::ButtonKind::Normal).clicked() {
                    if let Some(d) = crate::fd::FileDialog::new().pick_folder() {
                        s.backup_dir = Some(d.display().to_string());
                    }
                }
                if s.backup_dir.is_some() && mac::push_button(ui, "Entfernen", mac::ButtonKind::Normal).clicked() {
                    s.backup_dir = None;
                }
            });
            ui.label("");
            note(ui, s.backup_dir.as_deref().unwrap_or("Die Tagessicherung kann zusätzlich woanders liegen."));
            ui.end_row();
            row(ui, "Über Notizbuch", |ui| {
                if mac::push_button(ui, "Lizenzen und Danksagungen …", mac::ButtonKind::Normal).clicked() {
                    app.show_licenses = true;
                }
            });
        }
    });
    if app.prefs_tab == 0 {
        ui.add_space(8.0);
        shortcuts_section(app, ui);
    }
    if app.prefs_tab == 4 {
        ui.add_space(8.0);
        note(ui, &format!("Deine Notizen liegen in {}", app.data_dir.display()));
        ui.horizontal(|ui| {
            if mac::push_button(ui, "Speicherort ändern …", mac::ButtonKind::Normal).on_hover_text("Kopiert deine Notizen in einen anderen Ordner (z. B. iCloud Drive). Die alten Dateien bleiben liegen.").clicked() {
                move_data(app);
            }
            if crate::app::data_dir() != crate::app::default_data_dir() && mac::push_button(ui, "Zurück zum Standardort", mac::ButtonKind::Normal).clicked() {
                let _ = std::fs::remove_file(crate::app::default_data_dir().join("ort.txt"));
                app.status = "Beim nächsten Start liegen die Notizen wieder im Standardordner".into();
            }
        });
        ui.horizontal(|ui| {
            if mac::push_button(ui, "Sicherungen zeigen", mac::ButtonKind::Normal).clicked() {
                app.open_backups();
            }
            if mac::push_button(ui, "Jetzt sichern …", mac::ButtonKind::Normal).clicked() {
                crate::export::backup(app);
            }
        });
        ui.horizontal(|ui| {
            if mac::push_button(ui, "Unverschlüsselte Altsicherungen entfernen …", mac::ButtonKind::Normal).on_hover_text("Tagessicherungen, die Seiten inzwischen geschützter Abschnitte noch lesbar enthalten").clicked() {
                app.remove_plaintext_backups();
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let on = app.lib.settings.lib_lock.is_some();
            if mac::push_button(ui, if on { "Schutz der ganzen Bibliothek aufheben …" } else { "Ganze Bibliothek mit Kennwort schützen …" }, mac::ButtonKind::Normal).on_hover_text("Verschlüsselt alle Abschnitte mit einem Kennwort; die App fragt beim Start danach. Ohne Zurücksetzen.").clicked() {
                app.lib_dlg = Some((on, String::new(), String::new(), false));
                app.gate_err = false;
            }
        });
        git_section(app, ui);
    }
    let s = &app.lib.settings;
    if check_now {
        app.updater.check(ui.ctx(), true);
    }
    if let Some(i) = edit_tpl {
        app.pending_cmd = Some(crate::commands::Cmd::OwnTemplate(i));
    }
    if s.styles != old.styles {
        app.menu_dirty = true;
    }
    if s.default_zoom != old.default_zoom {
        app.zoom = s.default_zoom;
    }
    if s.shape_assist != old.shape_assist {
        app.shape_assist = s.shape_assist;
    }
    if s.spellcheck != old.spellcheck || s.follow_system != old.follow_system || s.dark != old.dark {
        app.menu_dirty = true;
    }
}

/// Notizbücher als lokale Git-Repositories führen (Einstellungen › Sicherung).
fn git_section(app: &mut App, ui: &mut Ui) {
    ui.add_space(14.0);
    ui.label(egui::RichText::new("Versionsverwaltung mit Git").strong());
    note(ui, "Hält ein Notizbuch als Ordner mit Markdown-Dateien in einem lokalen Git-Repository fest. Geschützte Abschnitte kommen nur verschlüsselt (.nbp) hinein.");
    let books: Vec<(u64, String)> = app.lib.notebooks.iter().map(|n| (n.id, n.name.clone())).collect();
    let mut commit = None;
    for (id, name) in books {
        let mut on = app.lib.settings.git_notebooks.contains(&id);
        ui.horizontal(|ui| {
            if mac::switch(ui, &mut on, &name) {
                app.lib.settings.git_notebooks.retain(|i| *i != id);
                if on {
                    app.lib.settings.git_notebooks.push(id);
                    commit = Some(id);
                }
            }
            if on && mac::push_button(ui, "Jetzt festhalten", mac::ButtonKind::Normal).clicked() {
                commit = Some(id);
            }
        });
    }
    if let Some(id) = commit {
        app.git_commit(id);
    }
    if !app.lib.settings.git_notebooks.is_empty() && mac::push_button(ui, "Repositories zeigen", mac::ButtonKind::Normal).clicked() {
        let dir = app.data_dir.join("git");
        let _ = std::fs::create_dir_all(&dir);
        crate::extras::open_path(&dir);
    }
}

pub fn windows(app: &mut App, ctx: &egui::Context) {
    if app.show_prefs {
        let builder = egui::ViewportBuilder::default().with_title("Einstellungen").with_inner_size([600.0, 540.0]).with_min_inner_size([520.0, 320.0]).with_resizable(true);
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("prefs"), builder, |ctx, class| {
            if class == egui::ViewportClass::Embedded {
                // Screenshots and tests: an ordinary window inside the app.
                egui::Window::new("Einstellungen").collapsible(false).resizable(false).default_width(560.0).show(ctx, |ui| contents(app, ui));
            } else {
                let p = mac::pal();
                egui::CentralPanel::default().frame(egui::Frame::none().fill(p.window).inner_margin(20.0)).show(ctx, |ui| {
                    // Wächst der Inhalt (eigener Skin, Webserver), scrollt er, statt abgeschnitten zu werden.
                    egui::ScrollArea::vertical().id_salt("prefs_scroll").auto_shrink([false, false]).show(ui, |ui| contents(app, ui));
                });
            }
            let close = ctx.input_mut(|i| {
                i.viewport().close_requested() || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::W)
            });
            if close {
                app.show_prefs = false;
            }
        });
    }
    crate::guide::window(app, ctx);
    about_windows(app, ctx);
    if app.show_help {
        let mut open = true;
        let mut query = std::mem::take(&mut app.help_search);
        let rows = help_rows(app, &query);
        egui::Window::new("Kurzbefehle und Eingabehilfen").open(&mut open).collapsible(false).default_width(480.0).show(ctx, |ui| {
            ui.add(egui::TextEdit::singleline(&mut query).hint_text("Durchsuchen, z. B. „fett“, „pfeil“ oder „alpha“").desired_width(f32::INFINITY));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(460.0).auto_shrink([false, true]).show(ui, |ui| {
                egui::Grid::new("help").num_columns(2).spacing(vec2(20.0, 6.0)).show(ui, |ui| {
                    for (a, b) in &rows {
                        ui.label(RichText::new(a).font(mac::semibold(12.0)));
                        ui.label(b);
                        ui.end_row();
                    }
                });
                if rows.is_empty() {
                    ui.label("Nichts gefunden");
                }
            });
        });
        app.help_search = query;
        app.show_help = open;
    }
}

/// Eingabehilfen, alle Kurzbefehle der Menüs und (beim Suchen) die Formelzeichen.
fn help_rows(app: &App, query: &str) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = [
                        ("* - + dann Leertaste", "Aufzählung"),
                        ("1. dann Leertaste", "Nummerierung"),
                        ("[ ] dann Leertaste", "Aufgabe mit Kästchen"),
                        ("-> <- => und - zwischen Wörtern", "Pfeile und Gedankenstrich"),
                        ("Enter im Seitentitel", "Erste Zeile darunter"),
                        ("⌥= oder ⌥⌘M", "Formel"),
                        ("^  _  in der Formel", "Hoch- und tiefstellen"),
                        ("12*3= Leertaste", "Ergebnis einsetzen"),
                        ("[[Seitentitel]]", "Link, ⌘-Klick öffnet"),
                        ("[[Abschnitt: Name]]", "Link zu einem Abschnitt"),
                        ("⌘V", "Auch Bilder und Screenshots"),
                        ("⇥ / ⇧⇥", "Einzug"),
                        ("⌥⇧↑ / ⌥⇧↓", "Absatz verschieben"),
                        ("Rechtsklick", "Kontextmenü, Schreibvorschläge"),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    rows.extend(app.command_list().into_iter().filter(|c| !c.2.is_empty()).map(|c| (c.2, c.0)));
    let q = query.trim().to_lowercase();
    if !q.is_empty() {
        rows.retain(|(a, b)| a.to_lowercase().contains(&q) || b.to_lowercase().contains(&q));
        rows.extend(crate::mathtex::suggestions(q.trim_start_matches('\\')).into_iter().map(|(n, tex)| (format!("\\{n}"), format!("Formel: {tex}"))));
    }
    rows
}

/// Own shortcuts for the menu entries: click “Ändern”, press the new combination.
fn shortcuts_section(app: &mut App, ui: &mut Ui) {
    use crate::macos::{ALT, CMD, CTRL, SHIFT};
    egui::CollapsingHeader::new("Tastenkürzel der Menüs").default_open(false).show(ui, |ui| {
        note(ui, "„Ändern“ wählen und die neue Tastenkombination drücken. ⌫ entfernt das Kürzel, ⎋ bricht ab.");
        let all = crate::commands::menu_keys(app);
        let effective = |title: &str, key: &str, mods: u8, custom: &[(String, String, u8)]| -> (String, u8) {
            custom.iter().find(|(t, _, _)| t == title).map(|(_, k, m)| (k.clone(), *m)).unwrap_or((key.to_string(), mods))
        };
        // Record a key press for the entry being changed.
        if let Some(title) = app.key_capture.clone() {
            let ev = ui.input(|i| i.events.iter().find_map(|e| if let egui::Event::Key { key, pressed: true, modifiers, .. } = e { Some((*key, *modifiers)) } else { None }));
            if let Some((key, m)) = ev {
                app.key_capture = None;
                let mut mods = 0u8;
                if m.command { mods |= CMD; }
                if m.shift { mods |= SHIFT; }
                if m.alt { mods |= ALT; }
                if m.ctrl && !m.command { mods |= CTRL; }
                let name = key.name().to_lowercase();
                let s = &mut app.lib.settings;
                if key == egui::Key::Escape {
                } else if matches!(key, egui::Key::Backspace | egui::Key::Delete) {
                    s.custom_keys.retain(|(t, _, _)| *t != title);
                    s.custom_keys.push((title, String::new(), 0));
                    app.menu_dirty = true;
                } else if name.chars().count() == 1 && mods & (CMD | CTRL | ALT) != 0 {
                    s.custom_keys.retain(|(t, _, _)| *t != title);
                    s.custom_keys.push((title, name, mods));
                    app.menu_dirty = true;
                }
            }
        }
        egui::ScrollArea::vertical().max_height(260.0).id_salt("prefs_keys").show(ui, |ui| {
            let mut last = String::new();
            for (menu, title, key, mods) in &all {
                if *menu != last {
                    ui.add_space(4.0);
                    ui.label(RichText::new(menu).font(mac::semibold(12.0)));
                    last = menu.clone();
                }
                let custom = &app.lib.settings.custom_keys;
                let (k, m) = effective(title, key, *mods, custom);
                let clash = !k.is_empty() && all.iter().any(|(_, t2, k2, m2)| t2 != title && effective(t2, k2, *m2, custom) == (k.clone(), m));
                let changed = custom.iter().any(|(t, _, _)| t == title);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).font(mac::font(12.0)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if changed && ui.small_button("Zurücksetzen").clicked() {
                            app.lib.settings.custom_keys.retain(|(t, _, _)| t != title);
                            app.menu_dirty = true;
                        }
                        let capturing = app.key_capture.as_deref() == Some(title.as_str());
                        if ui.small_button(if capturing { "Taste drücken …" } else { "Ändern" }).clicked() {
                            app.key_capture = if capturing { None } else { Some(title.clone()) };
                        }
                        let text = crate::commands::key_label(&k, m);
                        let col = if clash { mac::pal().destructive } else { mac::pal().secondary };
                        ui.label(RichText::new(if text.is_empty() { "–".into() } else { text }).font(mac::font(12.0)).color(col)).on_hover_text(if clash { "Dieses Kürzel ist schon vergeben." } else { "" });
                    });
                });
            }
        });
    });
}

/// Copies all notes to a folder the user picks and makes the next start use it.
fn move_data(app: &mut App) {
    let Some(dir) = crate::fd::FileDialog::new().set_title("Neuer Speicherort für die Notizen").pick_folder() else { return };
    let target = dir.join("Notizbuch");
    let here = crate::app::data_dir();
    if target == here {
        return;
    }
    if target.exists() && std::fs::read_dir(&target).map_or(false, |mut d| d.next().is_some()) {
        app.status = "Der Ordner „Notizbuch“ dort ist nicht leer – es wurde nichts kopiert".into();
        return;
    }
    app.autosave(0.0, true);
    match crate::app::copy_data(&here, &target) {
        Ok(n) => {
            let _ = std::fs::create_dir_all(crate::app::default_data_dir());
            match crate::store::write_atomic(&crate::app::default_data_dir().join("ort.txt"), target.to_string_lossy().as_bytes()) {
                Ok(()) => app.status = format!("{n} Dateien kopiert. Beim nächsten Start liegen die Notizen in {}", target.display()),
                Err(e) => app.status = format!("Verweis nicht gespeichert: {e}"),
            }
        }
        Err(e) => app.status = format!("Kopieren fehlgeschlagen: {e}"),
    }
}

/// „Über Notizbuch“ (Windows und Linux; am Mac zeigt das System sein Fenster) und die Lizenzliste.
fn about_windows(app: &mut App, ctx: &egui::Context) {
    if app.show_about {
        let mut open = true;
        egui::Window::new(crate::lang::tr("Über Notizbuch")).open(&mut open).collapsible(false).resizable(false).default_width(380.0).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Notizbuch").font(mac::semibold(22.0)));
                ui.label(format!("{} {}", crate::lang::tr("Version"), env!("CARGO_PKG_VERSION")));
            });
            ui.add_space(8.0);
            ui.label(crate::lang::tr("Freie Software unter der GNU General Public License 3 oder später."));
            ui.add_space(4.0);
            ui.label(RichText::new(crate::lang::tr("Schrift Inter (SIL Open Font License 1.1, © The Inter Project Authors), Formelschriften KaTeX, Bibliotheken unter MIT, Apache-2.0 und weiteren freien Lizenzen. Alle genannten Marken gehören ihren Inhabern; keine Verbindung zu oder Billigung durch diese.")).font(mac::font(11.5)).color(mac::pal().secondary));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if mac::push_button(ui, "Lizenzen und Danksagungen …", mac::ButtonKind::Normal).clicked() {
                    app.show_licenses = true;
                }
                if mac::push_button(ui, "Quellcode auf GitHub", mac::ButtonKind::Normal).clicked() {
                    ctx.open_url(egui::OpenUrl::new_tab(format!("https://github.com/{}", crate::updater::REPO)));
                }
            });
        });
        app.show_about = open;
    }
    if app.show_licenses {
        let mut open = true;
        egui::Window::new(crate::lang::tr("Lizenzen und Danksagungen")).open(&mut open).collapsible(false).default_width(560.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(460.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.label(RichText::new(include_str!("../THIRD-PARTY-LICENSES.md")).font(egui::FontId::monospace(11.0)));
            });
        });
        app.show_licenses = open;
    }
}
