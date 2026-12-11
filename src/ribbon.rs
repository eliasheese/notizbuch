//! The ribbon: File, Home, Insert, Draw and View tabs.

use crate::app::{date_text, time_text, App, CharOp, RibbonTab, RightPanel, Tool};
use crate::canvas::paint_tag;
use crate::model::*;
use crate::style::{self, c, ERASER_MM, FONT_SIZES, HIGHLIGHTER_MM, PEN_MM, TAGS};
use eframe::egui::{self, vec2, Color32, RichText, Sense, Ui};

fn btn(ui: &mut Ui, label: impl Into<egui::WidgetText>, tip: &str) -> bool {
    ui.add(egui::Button::new(label).min_size(vec2(26.0, 26.0))).on_hover_text(tip).clicked()
}

fn toggle(ui: &mut Ui, on: bool, label: impl Into<egui::WidgetText>, tip: &str) -> bool {
    ui.add(egui::Button::new(label).min_size(vec2(26.0, 26.0)).selected(on)).on_hover_text(tip).clicked()
}

fn group(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.set_min_height(74.0);
        ui.horizontal_wrapped(|ui| {
            ui.set_max_width(420.0);
            add(ui)
        });
        ui.add_space((74.0 - ui.min_rect().height()).max(0.0));
        ui.label(RichText::new(title).size(11.0).color(Color32::from_rgb(0x70, 0x70, 0x70)));
    });
    ui.separator();
}

fn swatch(ui: &mut Ui, rgb: Rgb, selected: bool, tip: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
    ui.painter().rect_filled(r.shrink(1.0), 2.0, c(rgb));
    let stroke = if selected { egui::Stroke::new(2.0, style::ACCENT) } else { egui::Stroke::new(1.0, Color32::from_gray(160)) };
    ui.painter().rect_stroke(r.shrink(1.0), 2.0, stroke);
    resp.on_hover_text(tip).clicked()
}

pub fn ribbon(app: &mut App, ctx: &egui::Context) {
    let dark = app.lib.settings.dark;
    let fill = if dark { Color32::from_gray(40) } else { Color32::WHITE };
    let out = egui::TopBottomPanel::top("ribbon").frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::symmetric(8.0, 4.0))).show(ctx, |ui| {
        ui.horizontal(|ui| {
            let mut target: Option<(f32, f32, f32)> = None;
            let mut bottom = 0.0;
            for (tab, name) in [
                (RibbonTab::File, "Datei"),
                (RibbonTab::Home, "Start"),
                (RibbonTab::Insert, "Einfügen"),
                (RibbonTab::Draw, "Zeichnen"),
                (RibbonTab::View, "Ansicht"),
            ] {
                let on = app.tab == tab;
                let galley = egui::WidgetText::from(RichText::new(name).size(14.0)).into_galley(ui, None, f32::INFINITY, egui::TextStyle::Body);
                let (rr, r) = ui.allocate_exact_size(galley.size() + vec2(20.0, 8.0), Sense::click());
                let hv = ctx.animate_bool_with_time(r.id.with("hv"), r.hovered(), 0.12);
                if hv > 0.0 {
                    let a = (hv * if dark { 40.0 } else { 28.0 }) as u8;
                    ui.painter().rect_filled(rr, 4.0, Color32::from_rgba_unmultiplied(0x77, 0x19, 0xAA, a));
                }
                let base = ui.visuals().text_color();
                let col = if on { style::ACCENT } else { base.lerp_to_gamma(style::ACCENT, hv * 0.6) };
                ui.painter().galley(rr.center() - galley.size() / 2.0, galley, col);
                if on {
                    target = Some((rr.left() + 8.0, rr.right() - 8.0, rr.bottom()));
                }
                if r.clicked() {
                    app.tab = tab;
                    app.tab_switched = ctx.input(|i| i.time);
                }
                bottom = rr.bottom();
            }
            if let Some((l, rt, b)) = target {
                let id = egui::Id::new("tab_underline");
                let l = ctx.animate_value_with_time(id.with("l"), l, 0.18);
                let rt = ctx.animate_value_with_time(id.with("r"), rt, 0.18);
                let _ = bottom;
                ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(l, b - 2.5), egui::pos2(rt, b)), 1.0, style::ACCENT);
            }
        });
        ui.add_space(4.0);
        let fade = ((ctx.input(|i| i.time) - app.tab_switched) / 0.18).clamp(0.0, 1.0) as f32;
        if fade < 1.0 {
            ctx.request_repaint();
        }
        ui.set_opacity(0.25 + 0.75 * fade);
        egui::ScrollArea::horizontal().id_source("ribbon_scroll").show(ui, |ui| {
            ui.horizontal(|ui| match app.tab {
                RibbonTab::File => file_tab(app, ui),
                RibbonTab::Home => home_tab(app, ui),
                RibbonTab::Insert => insert_tab(app, ui),
                RibbonTab::Draw => draw_tab(app, ui),
                RibbonTab::View => view_tab(app, ui),
            });
        });
    });
    app.ribbon_rect = out.response.rect;
}

fn file_tab(app: &mut App, ui: &mut Ui) {
    group(ui, "Neu", |ui| {
        if btn(ui, "📓 Notizbuch", "Neues Notizbuch") {
            app.add_notebook();
        }
        if btn(ui, "▤ Abschnitt", "Neuer Abschnitt (Strg+T)") {
            app.add_section();
        }
        if btn(ui, "📄 Seite", "Neue Seite (Strg+N)") {
            app.add_page(0, "");
        }
        if btn(ui, "✎ Schnelle Notiz", "Neue Seite in „Schnelle Notizen“") {
            app.quick_note();
        }
    });
    group(ui, "Exportieren", |ui| {
        if btn(ui, "Seite als Markdown", "Aktuelle Seite als .md-Datei speichern") {
            crate::export::export_page(app, "md");
        }
        if btn(ui, "Seite als HTML", "Aktuelle Seite als Webseite speichern") {
            crate::export::export_page(app, "html");
        }
        if btn(ui, "Seite als Text", "Aktuelle Seite als reinen Text speichern") {
            crate::export::export_page(app, "txt");
        }
    });
    group(ui, "Sicherung", |ui| {
        if btn(ui, "⤓ Alles sichern", "Alle Notizbücher in eine Datei sichern") {
            crate::export::backup(app);
        }
        if btn(ui, "⤒ Sicherung öffnen", "Notizbücher aus einer Sicherung hinzufügen") {
            crate::export::restore_backup(app);
        }
    });
    group(ui, "Papierkorb", |ui| {
        if toggle(ui, app.right == RightPanel::Trash, format!("🗑 Papierkorb ({})", app.lib.trash.len()), "Gelöschte Seiten und Abschnitte") {
            app.right = if app.right == RightPanel::Trash { RightPanel::None } else { RightPanel::Trash };
        }
    });
}

fn home_tab(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    // State of the paragraph under the cursor, to show toggles.
    let (cur_fmt, cur_para) = current_state(app, &ctx);

    group(ui, "Schriftart", |ui| {
        let size = cur_fmt.size.unwrap_or_else(|| cur_para.as_ref().map(|p| p.style.props().size_pt).unwrap_or(11.0));
        egui::ComboBox::from_id_source("fontsize").width(56.0).selected_text(format!("{size}")).show_ui(ui, |ui| {
            for s in FONT_SIZES {
                if ui.selectable_label((s - size).abs() < 0.01, format!("{s}")).clicked() {
                    app.apply_char(&ctx, CharOp::Size(s));
                }
            }
        });
        if btn(ui, "A⁺", "Schrift vergrößern") {
            app.apply_char(&ctx, CharOp::Grow(true));
        }
        if btn(ui, "A⁻", "Schrift verkleinern") {
            app.apply_char(&ctx, CharOp::Grow(false));
        }
        ui.end_row();
        if toggle(ui, cur_fmt.bold, RichText::new("F").strong(), "Fett (Strg+B)") {
            app.apply_char(&ctx, CharOp::Bold);
        }
        if toggle(ui, cur_fmt.italic, RichText::new("K").italics(), "Kursiv (Strg+I)") {
            app.apply_char(&ctx, CharOp::Italic);
        }
        if toggle(ui, cur_fmt.underline, RichText::new("U").underline(), "Unterstrichen (Strg+U)") {
            app.apply_char(&ctx, CharOp::Underline);
        }
        if toggle(ui, cur_fmt.strike, RichText::new("ab").strikethrough(), "Durchgestrichen (Strg+-)") {
            app.apply_char(&ctx, CharOp::Strike);
        }
        if toggle(ui, cur_fmt.sub, "x₂", "Tiefgestellt (Strg+=)") {
            app.apply_char(&ctx, CharOp::Sub);
        }
        if toggle(ui, cur_fmt.sup, "x²", "Hochgestellt (Strg+Umschalt+=)") {
            app.apply_char(&ctx, CharOp::Sup);
        }
        let hl = app.last_highlight;
        if ui.add(egui::Button::new(RichText::new("ab").background_color(c(hl)).color(Color32::BLACK)).min_size(vec2(26.0, 26.0))).on_hover_text("Texthervorhebungsfarbe (Strg+Alt+H)").clicked() {
            app.apply_char(&ctx, CharOp::Highlight(Some(hl)));
        }
        ui.menu_button("▾", |ui| {
            ui.label("Hervorhebung");
            ui.horizontal(|ui| {
                for h in style::HIGHLIGHTS {
                    if swatch(ui, h, h == app.last_highlight, "Hervorheben") {
                        app.last_highlight = h;
                        app.apply_char(&ctx, CharOp::Highlight(Some(h)));
                        ui.close_menu();
                    }
                }
            });
            if ui.button("Keine Farbe").clicked() {
                app.apply_char(&ctx, CharOp::Highlight(None));
                ui.close_menu();
            }
        });
        let fc = app.last_font_color;
        if ui.add(egui::Button::new(RichText::new("A").strong().color(c(fc))).min_size(vec2(26.0, 26.0))).on_hover_text("Schriftfarbe").clicked() {
            app.apply_char(&ctx, CharOp::Color(Some(fc)));
        }
        ui.menu_button("▾ ", |ui| {
            ui.label("Schriftfarbe");
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(200.0);
                for col in style::font_colors() {
                    if swatch(ui, col, col == app.last_font_color, "Schriftfarbe") {
                        app.last_font_color = col;
                        app.apply_char(&ctx, CharOp::Color(Some(col)));
                        ui.close_menu();
                    }
                }
            });
            if ui.button("Automatisch").clicked() {
                app.apply_char(&ctx, CharOp::Color(None));
                ui.close_menu();
            }
        });
        if btn(ui, "⌫A", "Formatierung löschen (Strg+Umschalt+N)") {
            app.apply_char(&ctx, CharOp::Clear);
        }
    });

    group(ui, "Absatz", |ui| {
        let list = cur_para.as_ref().map(|p| p.list).unwrap_or_default();
        if toggle(ui, list == ListKind::Bullet, "• ≡", "Aufzählungszeichen (Strg+.)") {
            app.set_list(ListKind::Bullet);
        }
        if toggle(ui, list == ListKind::Number, "1. ≡", "Nummerierung (Strg+/)") {
            app.set_list(ListKind::Number);
        }
        if btn(ui, "⇤", "Einzug verkleinern (Umschalt+Tab)") {
            app.apply_para(|p| p.indent = p.indent.saturating_sub(1));
        }
        if btn(ui, "⇥", "Einzug vergrößern (Tab)") {
            app.apply_para(|p| p.indent = (p.indent + 1).min(8));
        }
        ui.end_row();
        let al = cur_para.as_ref().map(|p| p.align).unwrap_or_default();
        if toggle(ui, al == Align::Left, "⯇≡", "Linksbündig (Strg+L)") {
            app.apply_para(|p| p.align = Align::Left);
        }
        if toggle(ui, al == Align::Center, "≡", "Zentriert") {
            app.apply_para(|p| p.align = Align::Center);
        }
        if toggle(ui, al == Align::Right, "≡⯈", "Rechtsbündig (Strg+R)") {
            app.apply_para(|p| p.align = Align::Right);
        }
    });

    group(ui, "Formatvorlagen", |ui| {
        let cur = cur_para.as_ref().map(|p| p.style).unwrap_or_default();
        egui::ComboBox::from_id_source("styles").width(140.0).selected_text(cur.label()).show_ui(ui, |ui| {
            for st in ParaStyle::ALL {
                let p = st.props();
                let mut t = RichText::new(st.label()).size((p.size_pt * 1.1).min(22.0));
                if let Some(col) = p.color {
                    t = t.color(c(col));
                }
                if p.italic {
                    t = t.italics();
                }
                if p.fam == style::Fam::Mono {
                    t = t.monospace();
                }
                if ui.selectable_label(cur == st, t).clicked() {
                    app.apply_para(move |para| para.style = st);
                }
            }
        });
    });

    group(ui, "Tags", |ui| {
        let tags_now: Vec<usize> = cur_para.as_ref().map(|p| p.tags.iter().map(|t| t.kind).collect()).unwrap_or_default();
        if toggle(ui, tags_now.contains(&0), "☑ Aufgabe", "Als Aufgabe markieren (Strg+1)") {
            app.toggle_tag(0);
        }
        ui.menu_button("Tags ▾", |ui| {
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                for (i, def) in TAGS.iter().enumerate() {
                    let resp = ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(20.0, 18.0), Sense::hover());
                        if let Some(h) = def.highlight {
                            ui.painter().rect_filled(r.shrink(2.0), 2.0, c(h));
                        }
                        paint_tag(ui.painter(), r, def, false, 1.0);
                        let label = if i < 9 { format!("{}   Strg+{}", def.name, i + 1) } else { def.name.to_string() };
                        ui.selectable_label(tags_now.contains(&i), label)
                    });
                    if resp.inner.clicked() {
                        app.toggle_tag(i);
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("Alle Tags entfernen   Strg+0").clicked() {
                    app.apply_para(|p| p.tags.clear());
                    ui.close_menu();
                }
            });
        });
        if toggle(ui, app.right == RightPanel::Tags, "🔎 Tags suchen", "Tags-Zusammenfassung") {
            app.right = if app.right == RightPanel::Tags { RightPanel::None } else { RightPanel::Tags };
        }
    });
}

fn current_state(app: &App, ctx: &egui::Context) -> (CharFmt, Option<Paragraph>) {
    let Some((cid, pi)) = app.target_para() else { return (CharFmt::default(), None) };
    let Some(page) = app.cur_page() else { return (CharFmt::default(), None) };
    let Some(Body::Text { paras }) = page.items.iter().find(|c| c.id == cid).map(|c| &c.body) else {
        return (CharFmt::default(), None);
    };
    let Some(p) = paras.get(pi) else { return (CharFmt::default(), None) };
    let id = egui::Id::new(("para", cid, pi));
    let len = p.char_len();
    let at = egui::text_edit::TextEditState::load(ctx, id)
        .and_then(|s| s.cursor.char_range())
        .map(|r| r.primary.index.min(r.secondary.index).min(len))
        .unwrap_or(0);
    let mut f = if p.fmt.is_empty() {
        CharFmt::default()
    } else if at > 0 {
        p.fmt[(at - 1).min(p.fmt.len() - 1)]
    } else {
        p.fmt[0]
    };
    if let Some(pend) = app.pending_fmt {
        f = pend;
    }
    (f, Some(p.clone()))
}

fn math_group(app: &mut App, ui: &mut Ui) {
    use crate::math;
    group(ui, "Formel (Alt+=)", |ui| {
        if btn(ui, "∑ Formel", "Neue Formel auf der Seite (Alt+=)") {
            app.new_math();
        }
        if btn(ui, "a⁄b", "Bruch – oder „/“ tippen") {
            app.math_edit(|r, c| math::insert_node(r, c, "frac"));
        }
        if btn(ui, "xⁿ", "Potenz – oder „^“ tippen") {
            app.math_edit(|r, c| math::insert_node(r, c, "sup"));
        }
        if btn(ui, "xₙ", "Index – oder „_“ tippen") {
            app.math_edit(|r, c| math::insert_node(r, c, "sub"));
        }
        if btn(ui, "√", "Wurzel – oder „sqrt“ tippen") {
            app.math_edit(|r, c| math::insert_node(r, c, "sqrt"));
        }
        if btn(ui, "( )", "Klammer – oder „(“ tippen") {
            app.math_edit(|r, c| math::insert_node(r, c, "paren"));
        }
        ui.menu_button("Symbole ▾", |ui| {
            let sets: [(&str, &str); 4] = [
                ("Zeichen", "±×÷·≤≥≠≈∞∑∏∫∂∇→←⇒∈∀∃°"),
                ("Griechisch klein", "αβγδεζηθκλμνξπρστφχψω"),
                ("Griechisch groß", "ΓΔΘΛΞΠΣΦΨΩ"),
                ("Hinweis", "Auch: \\alpha + Leertaste"),
            ];
            for (name, chars) in sets {
                ui.label(name);
                if name == "Hinweis" {
                    ui.label(chars);
                    continue;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.set_max_width(260.0);
                    for ch in chars.chars() {
                        if ui.add(egui::Button::new(ch.to_string()).min_size(vec2(24.0, 24.0))).clicked() {
                            app.math_edit(|r, c| {
                                math::fix(r, c);
                                math::insert_symbol(r, c, ch);
                            });
                            ui.close_menu();
                        }
                    }
                });
            }
        });
        if btn(ui, "Als Text kopieren", "Formel als Text in die Zwischenablage") {
            let sel = app.math.as_ref().map(|m| m.0).or(app.selected);
            let txt = sel.and_then(|id| app.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id)).map(|c| c.plain_text()));
            if let Some(t) = txt {
                ui.ctx().copy_text(t);
                app.status = "Formel kopiert".into();
            }
        }
    });
}

fn insert_tab(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    math_group(app, ui);
    group(ui, "Einfügen", |ui| {
        if btn(ui, "▭ Notizfeld", "Neues Notizfeld auf der Seite") {
            app.new_container_with(Paragraph::new(""));
        }
        ui.menu_button("▦ Tabelle", |ui| {
            ui.label("Zeilen × Spalten");
            egui::Grid::new("table_pick").spacing(vec2(2.0, 2.0)).show(ui, |ui| {
                for r in 1..=6 {
                    for col in 1..=6 {
                        if ui.add(egui::Button::new(" ").min_size(vec2(18.0, 18.0))).on_hover_text(format!("{r} × {col}")).clicked() {
                            app.insert_table(r, col);
                            ui.close_menu();
                        }
                    }
                    ui.end_row();
                }
            });
        });
        if btn(ui, "🖼 Bild", "Bild aus einer Datei einfügen") {
            app.insert_image();
        }
    });
    group(ui, "Tabelle", |ui| {
        let enabled = app.last_cell.is_some();
        ui.add_enabled_ui(enabled, |ui| {
            if btn(ui, "Zeile oberhalb", "Zeile oberhalb einfügen") {
                app.table_op("row_above");
            }
            if btn(ui, "Zeile unterhalb", "Zeile unterhalb einfügen") {
                app.table_op("row_below");
            }
            if btn(ui, "Spalte links", "Spalte links einfügen") {
                app.table_op("col_left");
            }
            if btn(ui, "Spalte rechts", "Spalte rechts einfügen") {
                app.table_op("col_right");
            }
            if btn(ui, "Zeile löschen", "Zeile löschen") {
                app.table_op("del_row");
            }
            if btn(ui, "Spalte löschen", "Spalte löschen") {
                app.table_op("del_col");
            }
            if btn(ui, "Rahmen", "Rahmenlinien ein/aus") {
                app.table_op("borders");
            }
        });
    });
    group(ui, "Zeitstempel", |ui| {
        let t = now_secs();
        if btn(ui, "📅 Datum", "Datum einfügen (Alt+Umschalt+D)") {
            app.insert_text(&ctx, &date_text(t));
        }
        if btn(ui, "🕓 Uhrzeit", "Uhrzeit einfügen (Alt+Umschalt+T)") {
            app.insert_text(&ctx, &time_text(t));
        }
        if btn(ui, "Datum & Uhrzeit", "Datum und Uhrzeit einfügen (Alt+Umschalt+F)") {
            app.insert_text(&ctx, &format!("{} {}", date_text(t), time_text(t)));
        }
    });
    group(ui, "Links", |ui| {
        ui.menu_button("🔗 Seitenlink", |ui| {
            ui.label("Link zu einer Seite (Strg+Klick öffnet ihn)");
            let titles: Vec<String> = app
                .lib
                .notebooks
                .iter()
                .flat_map(|n| n.sections.iter().flat_map(|s| s.pages.iter().map(|p| p.title.clone())))
                .filter(|t| !t.trim().is_empty())
                .collect();
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                for t in titles {
                    if ui.button(&t).clicked() {
                        app.insert_text(&ctx, &format!("[[{t}]]"));
                        ui.close_menu();
                    }
                }
            });
        });
    });
}

fn draw_tab(app: &mut App, ui: &mut Ui) {
    group(ui, "Werkzeuge", |ui| {
        if toggle(ui, app.tool == Tool::Type, "𝐈 Eingabe", "Text eingeben und auswählen (Esc)") {
            app.tool = Tool::Type;
        }
        if toggle(ui, app.tool == Tool::Eraser, "⌫ Radierer", "Striche löschen") {
            app.tool = Tool::Eraser;
        }
        if toggle(ui, app.tool == Tool::Ink(InkKind::Pen), "✒ Stift", "Mit dem Stift zeichnen") {
            app.tool = Tool::Ink(InkKind::Pen);
        }
        if toggle(ui, app.tool == Tool::Ink(InkKind::Pencil), "✏ Bleistift", "Mit dem Bleistift zeichnen") {
            app.tool = Tool::Ink(InkKind::Pencil);
        }
        if toggle(ui, app.tool == Tool::Ink(InkKind::Highlighter), "🖍 Textmarker", "Mit dem Textmarker markieren") {
            app.tool = Tool::Ink(InkKind::Highlighter);
        }
        if toggle(ui, app.tool == Tool::Lasso, "⬚ Auswahl", "Striche mit einem Rahmen auswählen, verschieben, mit Entf löschen") {
            app.tool = Tool::Lasso;
        }
        if toggle(ui, app.tool == Tool::Laser, "● Laserpointer", "Roter Zeigepunkt, hinterlässt nichts auf der Seite") {
            app.tool = Tool::Laser;
        }
    });
    match app.tool {
        Tool::Ink(kind) => {
            let (colors, sizes): (Vec<Rgb>, &[f32]) = match kind {
                InkKind::Highlighter => (
                    vec![style::DEFAULT_HIGHLIGHTER.0, [0x00, 0xFF, 0x00], [0x00, 0xFF, 0xFF], [0xFF, 0x00, 0xFF], [0xFF, 0x80, 0x00], [0x00, 0x80, 0xFF]],
                    &HIGHLIGHTER_MM,
                ),
                _ => {
                    let mut v = vec![[0, 0, 0], style::DEFAULT_PENCIL.0];
                    v.extend_from_slice(&style::NAV_COLORS);
                    (v, &PEN_MM)
                }
            };
            let slot = match kind {
                InkKind::Pen => &mut app.pen,
                InkKind::Pencil => &mut app.pencil,
                InkKind::Highlighter => &mut app.highlighter,
            };
            group(ui, "Farbe", |ui| {
                for col in colors {
                    if swatch(ui, col, slot.0 == col, "Farbe") {
                        slot.0 = col;
                    }
                }
            });
            group(ui, "Stärke", |ui| {
                for &mm in sizes {
                    let (r, resp) = ui.allocate_exact_size(vec2(30.0, 26.0), Sense::click());
                    if (slot.1 - mm).abs() < 0.01 {
                        ui.painter().rect_filled(r, 3.0, style::ACCENT_LIGHT);
                    }
                    let px = (mm * style::MM_TO_PX).clamp(1.0, 14.0);
                    ui.painter().circle_filled(r.center(), px / 2.0, style::ink_color(kind, slot.0));
                    if resp.on_hover_text(format!("{mm} mm")).clicked() {
                        slot.1 = mm;
                    }
                }
            });
        }
        Tool::Eraser => {
            group(ui, "Radierergröße", |ui| {
                for mm in ERASER_MM {
                    if toggle(ui, (app.eraser_mm - mm).abs() < 0.01, format!("{mm} mm"), "Größe des Radierers") {
                        app.eraser_mm = mm;
                    }
                }
            });
        }
        Tool::Type | Tool::Lasso | Tool::Laser => {}
    }
    group(ui, "Bearbeiten", |ui| {
        if btn(ui, "Alle Freihandstriche löschen", "Entfernt alle Zeichnungen auf dieser Seite") {
            if let Some(p) = app.cur_page_mut() {
                p.strokes.clear();
            }
        }
    });
}

fn view_tab(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    group(ui, "Ansichten", |ui| {
        if toggle(ui, app.full_page, "⛶ Ganzseitenansicht", "Navigation ausblenden (F11)") {
            app.full_page = !app.full_page;
        }
        if toggle(ui, app.lib.settings.dark, "◐ Dunkles Design", "Dunkle Oberfläche") {
            app.lib.settings.dark = !app.lib.settings.dark;
            app.apply_visuals(&ctx);
        }
    });
    group(ui, "Seite einrichten", |ui| {
        let page_color = app.cur_page().and_then(|p| p.color);
        ui.menu_button("🎨 Seitenfarbe", |ui| {
            if ui.selectable_label(page_color.is_none(), "Keine Farbe").clicked() {
                if let Some(p) = app.cur_page_mut() {
                    p.color = None;
                }
                ui.close_menu();
            }
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(170.0);
                for (i, col) in style::BASE_COLORS.iter().enumerate() {
                    // Page colours are the palette lightened two thirds toward white (estimated).
                    let light = col.map(|v| ((v as u16 + 2 * 255) / 3) as u8);
                    if swatch(ui, light, page_color == Some(light), style::COLOR_NAMES[i]) {
                        if let Some(p) = app.cur_page_mut() {
                            p.color = Some(light);
                        }
                        ui.close_menu();
                    }
                }
            });
        });
        let lines = app.cur_page().map(|p| p.lines).unwrap_or_default();
        ui.menu_button("☰ Linien", |ui| {
            for l in Lines::ALL {
                if ui.selectable_label(lines == l, l.label()).clicked() {
                    if let Some(p) = app.cur_page_mut() {
                        p.lines = l;
                    }
                    ui.close_menu();
                }
            }
            ui.separator();
            let mut def = app.lib.settings.new_page_lines == lines && lines != Lines::None;
            if ui.checkbox(&mut def, "Für neue Seiten verwenden").changed() {
                app.lib.settings.new_page_lines = if def { lines } else { Lines::None };
            }
        });
    });
    group(ui, "Zoom", |ui| {
        if btn(ui, "−", "Verkleinern") {
            app.zoom = (app.zoom - 0.1).max(0.25);
        }
        ui.label(format!("{:.0} %", app.zoom * 100.0));
        if btn(ui, "+", "Vergrößern") {
            app.zoom = (app.zoom + 0.1).min(4.0);
        }
        if btn(ui, "100 %", "Originalgröße") {
            app.zoom = 1.0;
        }
    });
    group(ui, "Navigation", |ui| {
        let left = app.lib.settings.pages_left;
        if toggle(ui, left, "Seitenliste links", "Seitenliste neben den Notizbüchern") {
            app.lib.settings.pages_left = true;
        }
        if toggle(ui, !left, "Seitenliste rechts", "Seitenliste am rechten Rand") {
            app.lib.settings.pages_left = false;
        }
        let mut sc = app.lib.settings.always_show_containers;
        if ui.checkbox(&mut sc, "Notizfelder immer anzeigen").changed() {
            app.lib.settings.always_show_containers = sc;
        }
        let mut sd = app.lib.settings.show_dates;
        if ui.checkbox(&mut sd, "Datum in Seitenliste").changed() {
            app.lib.settings.show_dates = sd;
        }
    });
}
