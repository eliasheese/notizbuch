//! The ribbon: File, Home, Insert, Draw and View tabs.

use crate::app::{date_text, time_text, App, CharOp, RibbonTab, RightPanel, Tool};
use crate::canvas::paint_tag;
use crate::model::*;
use crate::mac;
use crate::style::{self, c, ERASER_MM, FONT_SIZES, HIGHLIGHTER_MM, PEN_MM, TAGS};
use eframe::egui::{self, vec2, Color32, RichText, Sense, Ui};

fn btn(ui: &mut Ui, label: impl Into<egui::WidgetText>, tip: &str) -> bool {
    mac::tool_button(ui, label, false).on_hover_text(tip).clicked()
}

fn toggle(ui: &mut Ui, on: bool, label: impl Into<egui::WidgetText>, tip: &str) -> bool {
    mac::tool_button(ui, label, on).on_hover_text(tip).clicked()
}

/// A ribbon group: a softly tinted, rounded tray with a small caption underneath.
fn group(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let p = mac::pal();
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        let frame = egui::Frame::none().fill(p.group).rounding(10.0).inner_margin(egui::Margin::symmetric(5.0, 4.0));
        let resp = frame.show(ui, |ui| {
            ui.set_min_height(60.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 4.0);
                // egui's own buttons (menus, combo boxes) blend in like toolbar items.
                let w = &mut ui.visuals_mut().widgets;
                w.inactive.weak_bg_fill = Color32::TRANSPARENT;
                w.inactive.bg_stroke = egui::Stroke::NONE;
                w.hovered.weak_bg_fill = p.hover;
                w.hovered.bg_stroke = egui::Stroke::NONE;
                w.open.weak_bg_fill = p.press;
                w.open.bg_stroke = egui::Stroke::NONE;
                w.active.weak_bg_fill = p.press;
                w.active.bg_stroke = egui::Stroke::NONE;
                ui.spacing_mut().button_padding = vec2(8.0, 6.0);
                ui.set_max_width(420.0);
                add(ui)
            });
        });
        let w = resp.response.rect.width();
        ui.allocate_ui_with_layout(vec2(w, 14.0), egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.label(RichText::new(title).font(mac::font(10.5)).color(p.secondary));
        });
    });
    ui.add_space(4.0);
}

/// A pop-up button (combo box) that keeps a visible bezel inside the ribbon.
fn popup_combo(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let p = mac::pal();
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = p.control;
        w.inactive.bg_stroke = egui::Stroke::new(0.5, p.control_border);
        w.hovered.weak_bg_fill = mac::mix_col(p.control, p.label, 0.05);
        w.hovered.bg_stroke = egui::Stroke::new(0.5, p.control_border);
        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
        add(ui);
    });
}

fn swatch(ui: &mut Ui, rgb: Rgb, selected: bool, tip: &str) -> bool {
    let p = mac::pal();
    let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    let hv = mac::anim(ui.ctx(), resp.id.with("hv"), resp.hovered(), 0.12);
    let sel = mac::anim(ui.ctx(), resp.id.with("sel"), selected, 0.18);
    let rad = 7.5 + hv * 1.0;
    if sel > 0.0 {
        ui.painter().circle_stroke(r.center(), 10.0, egui::Stroke::new(2.0, p.accent.gamma_multiply(sel)));
    }
    ui.painter().circle_filled(r.center(), rad, c(rgb));
    ui.painter().circle_stroke(r.center(), rad, egui::Stroke::new(0.5, p.control_border));
    resp.on_hover_text(tip).clicked()
}

pub fn ribbon(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    let show = !app.full_page;
    let out = egui::TopBottomPanel::top("ribbon")
        .show_separator_line(true)
        .frame(egui::Frame::none().fill(p.window).inner_margin(egui::Margin { left: 8.0, right: 8.0, top: 2.0, bottom: 6.0 }))
        .show_animated(ctx, show, |ui| {
            // Tab change: the new content slides in from the side it came from and fades up.
            let t = ((ctx.input(|i| i.time) - app.tab_switched) as f32 / mac::dur(0.26).max(0.001)).clamp(0.0, 1.0);
            if t < 1.0 {
                ctx.request_repaint();
            }
            let e = mac::ease_out(t);
            ui.multiply_opacity(0.15 + 0.85 * e);
            egui::ScrollArea::horizontal().id_source("ribbon_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(((1.0 - e) * 18.0 * app.tab_dir).max(0.0));
                    match app.tab {
                        RibbonTab::File => file_tab(app, ui),
                        RibbonTab::Home => home_tab(app, ui),
                        RibbonTab::Insert => insert_tab(app, ui),
                        RibbonTab::Draw => draw_tab(app, ui),
                        RibbonTab::View => view_tab(app, ui),
                    }
                });
            });
        });
    if let Some(out) = out {
        app.ribbon_rect = out.response.rect;
    }
}

fn file_tab(app: &mut App, ui: &mut Ui) {
    group(ui, "Neu", |ui| {
        if btn(ui, "Notizbuch", "Neues Notizbuch") {
            app.add_notebook();
        }
        if btn(ui, "Abschnitt", "Neuer Abschnitt (⌘T)") {
            app.add_section();
        }
        if btn(ui, "Seite", "Neue Seite (⌘N)") {
            app.add_page(0, "");
        }
        if btn(ui, "Schnelle Notiz", "Neue Seite in „Schnelle Notizen“") {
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
        if btn(ui, "Alles sichern …", "Alle Notizbücher in eine Datei sichern") {
            crate::export::backup(app);
        }
        if btn(ui, "Sicherung öffnen …", "Notizbücher aus einer Sicherung hinzufügen") {
            crate::export::restore_backup(app);
        }
    });
    group(ui, "Papierkorb", |ui| {
        if toggle(ui, app.right == RightPanel::Trash, format!("Papierkorb ({})", app.lib.trash.len()), "Gelöschte Seiten und Abschnitte") {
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
        popup_combo(ui, |ui| {
            egui::ComboBox::from_id_salt("fontsize").icon(crate::mac::combo_icon).width(56.0).selected_text(format!("{size}")).show_ui(ui, |ui| {
                for s in FONT_SIZES {
                    if ui.selectable_label((s - size).abs() < 0.01, format!("{s}")).clicked() {
                        app.apply_char(&ctx, CharOp::Size(s));
                    }
                }
            });
        });
        if btn(ui, "A⁺", "Schrift vergrößern") {
            app.apply_char(&ctx, CharOp::Grow(true));
        }
        if btn(ui, "A⁻", "Schrift verkleinern") {
            app.apply_char(&ctx, CharOp::Grow(false));
        }
        ui.end_row();
        if toggle(ui, cur_fmt.bold, RichText::new("F").strong(), "Fett (⌘B)") {
            app.apply_char(&ctx, CharOp::Bold);
        }
        if toggle(ui, cur_fmt.italic, RichText::new("K").italics(), "Kursiv (⌘I)") {
            app.apply_char(&ctx, CharOp::Italic);
        }
        if toggle(ui, cur_fmt.underline, RichText::new("U").underline(), "Unterstrichen (⌘U)") {
            app.apply_char(&ctx, CharOp::Underline);
        }
        if toggle(ui, cur_fmt.strike, RichText::new("ab").strikethrough(), "Durchgestrichen (⌘-)") {
            app.apply_char(&ctx, CharOp::Strike);
        }
        if toggle(ui, cur_fmt.sub, "x₂", "Tiefgestellt (⌘=)") {
            app.apply_char(&ctx, CharOp::Sub);
        }
        if toggle(ui, cur_fmt.sup, "x²", "Hochgestellt (⇧⌘=)") {
            app.apply_char(&ctx, CharOp::Sup);
        }
        let hl = app.last_highlight;
        if ui.add(egui::Button::new(RichText::new("ab").background_color(c(hl)).color(Color32::BLACK)).min_size(vec2(26.0, 26.0))).on_hover_text("Texthervorhebungsfarbe (⌥⌘H)").clicked() {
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
        if btn(ui, "⌫A", "Formatierung löschen (⇧⌘N)") {
            app.apply_char(&ctx, CharOp::Clear);
        }
    });

    group(ui, "Absatz", |ui| {
        let list = cur_para.as_ref().map(|p| p.list).unwrap_or_default();
        if toggle(ui, list == ListKind::Bullet, "• ≡", "Aufzählungszeichen (⌘.)") {
            app.set_list(ListKind::Bullet);
        }
        if toggle(ui, list == ListKind::Number, "1. ≡", "Nummerierung (⌘/)") {
            app.set_list(ListKind::Number);
        }
        if btn(ui, "⇤", "Einzug verkleinern (⇧⇥)") {
            app.apply_para(|p| p.indent = p.indent.saturating_sub(1));
        }
        if btn(ui, "⇥", "Einzug vergrößern (⇥)") {
            app.apply_para(|p| p.indent = (p.indent + 1).min(8));
        }
        ui.end_row();
        let al = cur_para.as_ref().map(|p| p.align).unwrap_or_default();
        if toggle(ui, al == Align::Left, "⯇≡", "Linksbündig (⌘L)") {
            app.apply_para(|p| p.align = Align::Left);
        }
        if toggle(ui, al == Align::Center, "≡", "Zentriert") {
            app.apply_para(|p| p.align = Align::Center);
        }
        if toggle(ui, al == Align::Right, "≡⯈", "Rechtsbündig (⌘R)") {
            app.apply_para(|p| p.align = Align::Right);
        }
    });

    group(ui, "Formatvorlagen", |ui| {
        let cur = cur_para.as_ref().map(|p| p.style).unwrap_or_default();
        popup_combo(ui, |ui| {
            egui::ComboBox::from_id_salt("styles").icon(crate::mac::combo_icon).width(140.0).selected_text(cur.label()).show_ui(ui, |ui| {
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
    });

    group(ui, "Tags", |ui| {
        let tags_now: Vec<usize> = cur_para.as_ref().map(|p| p.tags.iter().map(|t| t.kind).collect()).unwrap_or_default();
        if toggle(ui, tags_now.contains(&0), "☑ Aufgabe", "Als Aufgabe markieren (⌘1)") {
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
                        let label = if i < 9 { format!("{}   ⌘{}", def.name, i + 1) } else { def.name.to_string() };
                        ui.selectable_label(tags_now.contains(&i), label)
                    });
                    if resp.inner.clicked() {
                        app.toggle_tag(i);
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("Alle Tags entfernen   ⌘0").clicked() {
                    app.apply_para(|p| p.tags.clear());
                    ui.close_menu();
                }
            });
        });
        if toggle(ui, app.right == RightPanel::Tags, "Tags-Übersicht", "Tags-Zusammenfassung") {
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
    group(ui, "Formel (⌥=)", |ui| {
        if btn(ui, "∑ Formel", "Neue Formel auf der Seite (⌥=)") {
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
        if btn(ui, "Notizfeld", "Neues Notizfeld auf der Seite") {
            app.new_container_with(Paragraph::new(""));
        }
        ui.menu_button("Tabelle ▾", |ui| {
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
        if btn(ui, "Bild …", "Bild aus einer Datei einfügen") {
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
        if btn(ui, "Datum", "Datum einfügen (⌥⇧D)") {
            app.insert_text(&ctx, &date_text(t));
        }
        if btn(ui, "Uhrzeit", "Uhrzeit einfügen (⌥⇧T)") {
            app.insert_text(&ctx, &time_text(t));
        }
        if btn(ui, "Datum & Uhrzeit", "Datum und Uhrzeit einfügen (⌥⇧F)") {
            app.insert_text(&ctx, &format!("{} {}", date_text(t), time_text(t)));
        }
    });
    group(ui, "Links", |ui| {
        ui.menu_button("Seitenlink ▾", |ui| {
            ui.label("Link zu einer Seite (⌘-Klick öffnet ihn)");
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
                        ui.painter().rect_filled(r, 3.0, style::accent_light());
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
    group(ui, "Darstellung", |ui| {
        // Like System Settings › Appearance: follow the system or pick one; the switch cross-fades.
        let cur = if app.lib.settings.follow_system { 0 } else if app.lib.settings.dark { 2 } else { 1 };
        ui.vertical(|ui| {
            ui.add_space(2.0);
            if let Some(i) = mac::segmented(ui, egui::Id::new("appearance"), &["Automatisch", "Hell", "Dunkel"], cur, 26.0) {
                app.lib.settings.follow_system = i == 0;
                if i > 0 {
                    app.lib.settings.dark = i == 2;
                }
            }
            ui.add_space(2.0);
            if toggle(ui, app.full_page, "Ganzseitenansicht", "Navigation und Menüband ausblenden (⌃⌘F)") {
                app.full_page = !app.full_page;
            }
        });
    });
    group(ui, "Seite einrichten", |ui| {
        let page_color = app.cur_page().and_then(|p| p.color);
        ui.menu_button("Seitenfarbe ▾", |ui| {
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
        ui.menu_button("Linien ▾", |ui| {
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
            if mac::switch(ui, &mut def, "Für neue Seiten verwenden") {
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
        ui.vertical(|ui| {
            ui.add_space(2.0);
            let cur = if left { 0 } else { 1 };
            if let Some(i) = mac::segmented(ui, egui::Id::new("pagelist_side"), &["Seitenliste links", "rechts"], cur, 26.0) {
                app.lib.settings.pages_left = i == 0;
            }
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            mac::switch(ui, &mut app.lib.settings.always_show_containers, "Notizfelder immer zeigen");
            mac::switch(ui, &mut app.lib.settings.show_dates, "Datum in Seitenliste");
        });
    });
}
