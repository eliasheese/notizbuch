//! The ribbon: File, Home, Insert, Draw and View tabs.

use crate::app::{date_text, time_text, App, CharOp, RibbonTab, RightPanel, Tool};
use crate::canvas::paint_tag;
use crate::extras::ShapeKind;
use crate::model::*;
use crate::mac;
use crate::commands::Cmd;
use crate::macos::{self, item, MItem};
use crate::style::{self, c, ERASER_MM, FONT_SIZES, HIGHLIGHTER_MM, PEN_MM};
use eframe::egui::{self, vec2, Color32, RichText, Sense, Ui};

/// Gives a control its spoken name (VoiceOver reads the tooltip text, without the shortcut).
fn named(r: egui::Response, tip: &str) -> egui::Response {
    let label = crate::lang::tr(tip);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone()));
    r.on_hover_text(label)
}

fn btn(ui: &mut Ui, label: impl Into<egui::WidgetText>, tip: &str) -> bool {
    named(mac::tool_button(ui, label, false), tip).clicked()
}

fn toggle(ui: &mut Ui, on: bool, label: impl Into<egui::WidgetText>, tip: &str) -> bool {
    named(mac::tool_button(ui, label, on), tip).clicked()
}

fn sym(ui: &mut Ui, on: bool, name: &str, tip: &str) -> bool {
    named(mac::sym_button(ui, name, on, None), tip).clicked()
}

thread_local! {
    /// Bezeichnungen (Knopf oder „g:Gruppe“), die das Menüband gerade nicht zeigt: im klassischen
    /// „Mehr“ erscheint nur, was das klassische Band selbst nicht schon hat.
    static HIDE: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn hid(s: &str) -> bool {
    HIDE.with(|h| h.borrow().iter().any(|x| *x == s))
}

/// Führt `f` aus, wobei die genannten Knöpfe und Gruppen ausgeblendet sind.
pub(crate) fn with_hidden<R>(items: &[&'static str], f: impl FnOnce() -> R) -> R {
    let old = HIDE.with(|h| std::mem::replace(&mut *h.borrow_mut(), items.to_vec()));
    let r = f();
    HIDE.with(|h| *h.borrow_mut() = old);
    r
}

fn big(app: &App, ui: &mut Ui, on: bool, name: &str, label: &str, tip: &str) -> egui::Response {
    if hid(label) {
        return ui.allocate_response(vec2(0.0, 0.0), Sense::hover());
    }
    named(mac::big_button(ui, name, label, on, app.lib.settings.ribbon_labels), tip)
}

/// A large button that opens a native macOS pop-up menu.
fn big_menu(app: &App, ui: &mut Ui, name: &str, label: &str, tip: &str, items: impl FnOnce() -> Vec<MItem>) {
    if big(app, ui, false, name, &format!("{label} ▾"), tip).clicked() {
        macos::popup(items());
    }
}

/// A ribbon group: a softly tinted, rounded tray with a small caption underneath.
fn group(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    group_w(ui, title, 420.0, add)
}

/// Like `group`, but with room for `max_w` before the buttons wrap (on narrow windows they still wrap).
fn group_w(ui: &mut Ui, title: &str, max_w: f32, add: impl FnOnce(&mut Ui)) {
    if hid(&format!("g:{title}")) {
        return;
    }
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
                ui.set_max_width(max_w.min(ui.available_width().max(420.0)));
                add(ui)
            });
        });
        let w = resp.response.rect.width();
        ui.allocate_ui_with_layout(vec2(w, 14.0), egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.label(RichText::new(crate::lang::tr(title)).font(mac::font(10.5)).color(p.secondary));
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
        w.inactive.bg_stroke = egui::Stroke::new(0.5_f32, p.control_border);
        w.hovered.weak_bg_fill = mac::mix_col(p.control, p.label, 0.05);
        w.hovered.bg_stroke = egui::Stroke::new(0.5_f32, p.control_border);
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
        ui.painter().circle_stroke(r.center(), 10.0, egui::Stroke::new(2.0_f32, p.accent.gamma_multiply(sel)));
    }
    ui.painter().circle_filled(r.center(), rad, c(rgb));
    ui.painter().circle_stroke(r.center(), rad, egui::Stroke::new(0.5_f32, p.control_border));
    resp.on_hover_text(crate::lang::tr(tip)).clicked()
}

/// Der Inhalt des gewählten Reiters (auch im klassischen Aufbau).
pub fn content(app: &mut App, ui: &mut Ui) {
    match app.tab {
        RibbonTab::File => file_tab(app, ui),
        RibbonTab::Home => home_tab(app, ui),
        RibbonTab::Insert => insert_tab(app, ui),
        RibbonTab::Draw => draw_tab(app, ui),
        RibbonTab::View => view_tab(app, ui),
        RibbonTab::Math => math_tab(app, ui),
        RibbonTab::Table => table_tab(app, ui),
        RibbonTab::Picture => picture_tab(app, ui),
    }
}

pub fn ribbon(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    let show = !app.full_page && !app.lib.settings.ribbon_folded;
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
            egui::ScrollArea::horizontal().id_salt("ribbon_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(((1.0 - e) * 18.0 * app.tab_dir).max(0.0));
                    match app.tab {
                        RibbonTab::File => file_tab(app, ui),
                        RibbonTab::Home => home_tab(app, ui),
                        RibbonTab::Insert => insert_tab(app, ui),
                        RibbonTab::Draw => draw_tab(app, ui),
                        RibbonTab::View => view_tab(app, ui),
                        RibbonTab::Math => math_tab(app, ui),
                        RibbonTab::Table => table_tab(app, ui),
                        RibbonTab::Picture => picture_tab(app, ui),
                    }
                });
            });
        });
    if let Some(out) = out {
        app.ribbon_rect = out.response.rect;
    }
    // Folded ribbon: the slim bar with the most used tools, if wanted.
    let slim = !app.full_page && app.lib.settings.ribbon_folded && app.lib.settings.compact_bar;
    let out = egui::TopBottomPanel::top("ribbon_compact")
        .show_separator_line(true)
        .frame(egui::Frame::none().fill(p.window).inner_margin(egui::Margin { left: 12.0, right: 8.0, top: 2.0, bottom: 4.0 }))
        .show_animated(ctx, slim, |ui| compact_bar(app, ui));
    if let Some(out) = out {
        app.ribbon_rect = app.ribbon_rect.union(out.response.rect);
    }
}

/// The few tools that are used all the time, in one slim row.
fn compact_bar(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let (cur_fmt, _) = current_state(app, &ctx);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if sym(ui, cur_fmt.bold, "bold", "Fett (⌘B)") {
            app.apply_char(&ctx, CharOp::Bold);
        }
        if sym(ui, cur_fmt.italic, "italic", "Kursiv (⌘I)") {
            app.apply_char(&ctx, CharOp::Italic);
        }
        if sym(ui, cur_fmt.underline, "underline", "Unterstrichen (⌘U)") {
            app.apply_char(&ctx, CharOp::Underline);
        }
        ui.add_space(8.0);
        if sym(ui, false, "list.bullet", "Aufzählungszeichen (⌘.)") {
            app.pending_cmd = Some(Cmd::Bullets);
        }
        if sym(ui, false, "list.number", "Nummerierung (⌘/)") {
            app.pending_cmd = Some(Cmd::Numbers);
        }
        ui.add_space(8.0);
        if sym(ui, false, "checkmark.square", "Als Aufgabe markieren (⌘1)") {
            app.pending_cmd = Some(Cmd::TagToggle(0));
        }
        if sym(ui, false, "photo", "Bild aus einer Datei") {
            app.pending_cmd = Some(Cmd::InsertFile);
        }
        if sym(ui, false, "tablecells", "Tabelle einfügen") {
            app.pending_cmd = Some(Cmd::InsertTable);
        }
        if sym(ui, false, "pencil.tip", "Stift") {
            app.tool = crate::app::Tool::Ink(InkKind::Pen);
        }
    });
}

fn file_tab(app: &mut App, ui: &mut Ui) {
    group(ui, "Neu", |ui| {
        if btn(ui, crate::lang::tr("Notizbuch"), "Neues Notizbuch") {
            app.add_notebook();
        }
        if btn(ui, crate::lang::tr("Abschnitt"), "Neuer Abschnitt (⌘T)") {
            app.add_section();
        }
        ui.end_row();
        if btn(ui, crate::lang::tr("Seite"), "Neue Seite (⌘N)") {
            app.add_page(0, "");
        }
        if btn(ui, crate::lang::tr("Schnelle Notiz"), "Neue Seite in „Schnelle Notizen“") {
            app.quick_note();
        }
    });
    group(ui, "Exportieren", |ui| {
        if btn(ui, crate::lang::tr("Seite als Markdown"), "Aktuelle Seite als .md-Datei speichern") {
            crate::export::export_page(app, "md");
        }
        if btn(ui, crate::lang::tr("Seite als HTML"), "Aktuelle Seite als Webseite speichern") {
            crate::export::export_page(app, "html");
        }
        ui.end_row();
        if btn(ui, crate::lang::tr("Seite als Text"), "Aktuelle Seite als reinen Text speichern") {
            crate::export::export_page(app, "txt");
        }
        if btn(ui, crate::lang::tr("Seite als PDF"), "Aktuelle Seite als PDF speichern (⇧⌘E)") {
            app.export_pdf();
        }
        if btn(ui, crate::lang::tr("Seite als Word"), "Aktuelle Seite als Word-Datei (.docx) speichern") {
            crate::export::export_page(app, "docx");
        }
    });
    group(ui, "Sicherung", |ui| {
        if btn(ui, crate::lang::tr("Alles sichern …"), "Alle Notizbücher in eine Datei sichern") {
            crate::export::backup(app);
        }
        if btn(ui, crate::lang::tr("Sicherung öffnen …"), "Notizbücher aus einer Sicherung hinzufügen") {
            crate::export::restore_backup(app);
        }
        ui.end_row();
        if btn(ui, crate::lang::tr("Tagessicherungen"), "Ordner mit den automatischen Sicherungen der letzten 14 Tage") {
            app.open_backups();
        }
    });
    group(ui, "Verlauf", |ui| {
        if toggle(ui, app.right == RightPanel::Versions, crate::lang::tr("Seitenversionen"), "Frühere Versionen dieser Seite ansehen und wiederherstellen") {
            app.toggle_pane(RightPanel::Versions);
        }
        ui.end_row();
        if toggle(ui, app.right == RightPanel::Outline, crate::lang::tr("Gliederung"), "Die Überschriften dieser Seite") {
            app.toggle_pane(RightPanel::Outline);
        }
        ui.end_row();
        if toggle(ui, app.right == RightPanel::Recent, crate::lang::tr("Zuletzt bearbeitet"), "Die zuletzt geänderten Seiten") {
            app.toggle_pane(RightPanel::Recent);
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
            let shown = cur_fmt.font.and_then(style::font_name).unwrap_or_else(|| crate::lang::tr("Standard"));
            egui::ComboBox::from_id_salt("fontname").icon(crate::mac::combo_icon).width(128.0).selected_text(shown).show_ui(ui, |ui| {
                if let Some(c) = crate::sysfonts::picker(ui, &app.sys_fonts, &mut app.font_search, &mut app.lib.settings.extra_fonts, cur_fmt.font, true) {
                    app.apply_char(&ctx, CharOp::Font(c));
                    ui.close_menu();
                }
            });
        });
        popup_combo(ui, |ui| {
            egui::ComboBox::from_id_salt("fontsize").icon(crate::mac::combo_icon).width(56.0).selected_text(format!("{size}")).show_ui(ui, |ui| {
                for s in FONT_SIZES {
                    if ui.selectable_label((s - size).abs() < 0.01, format!("{s}")).clicked() {
                        app.apply_char(&ctx, CharOp::Size(s));
                    }
                }
            });
        });
        if sym(ui, false, "textformat.size.larger", "Schrift vergrößern") {
            app.apply_char(&ctx, CharOp::Grow(true));
        }
        if sym(ui, false, "textformat.size.smaller", "Schrift verkleinern") {
            app.apply_char(&ctx, CharOp::Grow(false));
        }
        if sym(ui, app.painter.is_some(), "paintbrush", "Format übertragen: Format hier aufnehmen, dann anderen Text mit der Maus markieren") {
            app.painter = if app.painter.is_some() { None } else { cur_para.as_ref().map(|p| (cur_fmt, p.style)) };
            if app.painter.is_some() {
                app.status = "Markiere den Text, der das Format bekommen soll".into();
            }
        }
        ui.end_row();
        if sym(ui, cur_fmt.bold, "bold", "Fett (⌘B)") {
            app.apply_char(&ctx, CharOp::Bold);
        }
        if sym(ui, cur_fmt.italic, "italic", "Kursiv (⌘I)") {
            app.apply_char(&ctx, CharOp::Italic);
        }
        if sym(ui, cur_fmt.underline, "underline", "Unterstrichen (⌘U)") {
            app.apply_char(&ctx, CharOp::Underline);
        }
        if sym(ui, cur_fmt.strike, "strikethrough", "Durchgestrichen (⌘-)") {
            app.apply_char(&ctx, CharOp::Strike);
        }
        if sym(ui, cur_fmt.sub, "textformat.subscript", "Tiefgestellt (⌘=)") {
            app.apply_char(&ctx, CharOp::Sub);
        }
        if sym(ui, cur_fmt.sup, "textformat.superscript", "Hochgestellt (⌘+)") {
            app.apply_char(&ctx, CharOp::Sup);
        }
        let hl = app.last_highlight;
        if mac::sym_button(ui, "highlighter", false, Some(c(hl))).on_hover_text("Texthervorhebungsfarbe (⌥⌘H)").clicked() {
            app.apply_char(&ctx, CharOp::Highlight(Some(hl)));
        }
        ui.menu_button(crate::lang::tr("▾"), |ui| {
            ui.label("Hervorhebung");
            ui.horizontal(|ui| {
                for h in style::HIGHLIGHTS.into_iter().chain(app.lib.settings.own_highlights.clone()) {
                    if swatch(ui, h, h == app.last_highlight, "Hervorheben") {
                        app.last_highlight = h;
                        app.apply_char(&ctx, CharOp::Highlight(Some(h)));
                        ui.close_menu();
                    }
                }
            });
            if ui.button(crate::lang::tr("Keine Farbe")).clicked() {
                app.apply_char(&ctx, CharOp::Highlight(None));
                ui.close_menu();
            }
        });
        let fc = app.last_font_color;
        if mac::sym_button(ui, "character", false, Some(c(fc))).on_hover_text("Schriftfarbe").clicked() {
            app.apply_char(&ctx, CharOp::Color(Some(fc)));
        }
        ui.menu_button(crate::lang::tr("▾ "), |ui| {
            ui.label("Schriftfarbe");
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(200.0);
                for col in style::font_colors().into_iter().chain(app.lib.settings.own_colors.clone()) {
                    if swatch(ui, col, col == app.last_font_color, "Schriftfarbe") {
                        app.last_font_color = col;
                        app.apply_char(&ctx, CharOp::Color(Some(col)));
                        ui.close_menu();
                    }
                }
            });
            if ui.button(crate::lang::tr("Automatisch")).clicked() {
                app.apply_char(&ctx, CharOp::Color(None));
                ui.close_menu();
            }
        });
        if sym(ui, false, "eraser", "Formatierung löschen (⇧⌘N)") {
            app.apply_char(&ctx, CharOp::Clear);
        }
    });

    group(ui, "Absatz", |ui| {
        let list = cur_para.as_ref().map(|p| p.list).unwrap_or_default();
        if sym(ui, list == ListKind::Bullet, "list.bullet", "Aufzählungszeichen (⌘.)") {
            app.set_list(ListKind::Bullet);
        }
        if sym(ui, list == ListKind::Number, "list.number", "Nummerierung (⌘/)") {
            app.set_list(ListKind::Number);
        }
        if sym(ui, false, "decrease.indent", "Einzug verkleinern (⇧⇥)") {
            app.apply_para(|p| p.indent = p.indent.saturating_sub(1));
        }
        if sym(ui, false, "increase.indent", "Einzug vergrößern (⇥)") {
            app.apply_para(|p| p.indent = (p.indent + 1).min(8));
        }
        ui.menu_button(crate::lang::tr("Zeilenabstand ▾"), |ui| {
            for v in [0.9_f32, 1.0, 1.15, 1.5, 2.0] {
                let name = if (v - 1.0).abs() < 0.01 { "Einfach".to_string() } else { format!("{v}").replace('.', ",") + "-fach" };
                if ui.selectable_label((app.lib.settings.line_spacing - v).abs() < 0.01, name).clicked() {
                    app.lib.settings.line_spacing = v;
                    ui.close_menu();
                }
            }
        });
        ui.end_row();
        let al = cur_para.as_ref().map(|p| p.align).unwrap_or_default();
        if sym(ui, al == Align::Left, "text.alignleft", "Linksbündig (⌘L)") {
            app.apply_para(|p| p.align = Align::Left);
        }
        if sym(ui, al == Align::Center, "text.aligncenter", "Zentriert") {
            app.apply_para(|p| p.align = Align::Center);
        }
        if sym(ui, al == Align::Right, "text.alignright", "Rechtsbündig (⌘R)") {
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
        ui.end_row();
        ui.menu_button(crate::lang::tr("Eigene ▾"), |ui| {
            let ctx = ui.ctx().clone();
            for (i, s) in app.lib.settings.styles.clone().iter().enumerate() {
                let b = ui.button(&s.name).on_hover_text(format!("⌃⌘{} · Rechtsklick zum Löschen", i + 1));
                if b.clicked() {
                    app.apply_style(&ctx, i);
                    ui.close_menu();
                }
                if b.secondary_clicked() {
                    crate::macos::popup(vec![crate::macos::item("Formatvorlage löschen", crate::commands::Cmd::StyleDelete(i as u8))]);
                    ui.close_menu();
                }
            }
            if ui.button(crate::lang::tr("Aus der Auswahl sichern")).clicked() {
                app.save_style(&ctx);
                ui.close_menu();
            }
        });
    });

    group(ui, "Tags", |ui| {
        let tags_now: Vec<usize> = cur_para.as_ref().map(|p| p.tags.iter().map(|t| t.kind).collect()).unwrap_or_default();
        if big(app, ui, tags_now.contains(&0), "checkmark.square", "Aufgabe", "Als Aufgabe markieren (⌘1)").clicked() {
            app.toggle_tag(0);
        }
        let id = ui.make_persistent_id("tags_menu");
        let b = mac::big_button(ui, "tag.fill", "Tags ▾", false, app.lib.settings.ribbon_labels).on_hover_text(crate::lang::tr("Tag für den Absatz wählen"));
        if b.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup_below_widget(ui, id, &b, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                for (i, def) in style::tag_list().into_iter().enumerate() {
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
                        ui.memory_mut(|m| m.close_popup());
                    }
                }
                ui.separator();
                if ui.button(crate::lang::tr("Alle Tags entfernen   ⌘0")).clicked() {
                    app.apply_para(|p| p.tags.clear());
                    ui.memory_mut(|m| m.close_popup());
                }
            });
        });
        if big(app, ui, app.right == RightPanel::Tags, "tag", "Übersicht", "Tags-Zusammenfassung").clicked() {
            app.right = if app.right == RightPanel::Tags { RightPanel::None } else { RightPanel::Tags };
        }
    });
}

pub(crate) fn current_state(app: &App, ctx: &egui::Context) -> (CharFmt, Option<Paragraph>) {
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

/// Runs the LaTeX of a button at the cursor of the formula being edited.
fn put_tex(app: &mut App, ctx: &egui::Context, tex: &str) {
    app.math_edit(ctx, |r, c| crate::math::insert_tex(r, c, tex));
}

fn math_group(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    group(ui, "Formeln", |ui| {
        if big(app, ui, false, "function", "Formel", "Formel an der Einfügemarke oder auf der Seite (⌥= oder ⌥⌘M)").clicked() {
            app.insert_formula(&ctx);
        }
        let labels = app.lib.settings.ribbon_labels;
        let id = ui.make_persistent_id("formula_gallery");
        let b = mac::big_button(ui, "x.squareroot", "Vorlagen ▾", false, labels).on_hover_text("Fertige Formeln");
        if b.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup_below_widget(ui, id, &b, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| gallery_menu(app, ui));
        if big(app, ui, false, "minus", "Trennlinie", "Trennlinie einfügen (oder --- tippen)").clicked() {
            app.insert_rule();
        }
        if big(app, ui, false, "chart.xyaxis.line", "Graph", "Funktionsgraph auf der Seite").clicked() {
            app.insert_graph();
        }
    });
}

fn gallery_menu(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    ui.set_width(380.0);
    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
        ui.label(RichText::new("Meine Formeln").font(mac::font(11.0)).color(mac::pal().secondary));
        if app.math.is_some() {
            if ui.button(crate::lang::tr("Aktuelle Formel sichern")).clicked() {
                let mut tex = String::new();
                app.math_edit(&ctx, |r, _| tex = crate::mathtex::to_tex(r));
                if !tex.is_empty() && !app.lib.settings.fav_formulas.contains(&tex) {
                    app.lib.settings.fav_formulas.push(tex);
                }
            }
        } else if app.lib.settings.fav_formulas.is_empty() {
            ui.label(RichText::new("Formel bearbeiten, dann hier sichern").font(mac::font(11.0)).color(mac::pal().tertiary));
        }
        let mut gone = None;
        for (i, tex) in app.lib.settings.fav_formulas.clone().iter().enumerate() {
            ui.horizontal(|ui| {
                if crate::mathview::formula_button(ui, tex, 15.0, vec2(262.0, 30.0), "").clicked() {
                    put_tex(app, &ctx, tex);
                    ui.close_menu();
                }
                // Own short name: `\name` and a space types this formula in the editor.
                let mut name = app.lib.settings.formula_keys.iter().find(|(_, t)| t == tex).map(|(n, _)| n.clone()).unwrap_or_default();
                let before = name.clone();
                let field = ui.add(egui::TextEdit::singleline(&mut name).desired_width(56.0).hint_text("\\name"));
                if field.has_focus() {
                    // The formula editor must not take the focus back from this field.
                    let n = ui.ctx().cumulative_pass_nr();
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("fkey_focus"), n));
                }
                field.on_hover_text("Eigenes Kürzel: im Formeleditor \\name und Leertaste tippen (nur Buchstaben)");
                if name != before {
                    name.retain(|c| c.is_ascii_alphabetic());
                    let keys = &mut app.lib.settings.formula_keys;
                    keys.retain(|(_, t)| t != tex);
                    if !name.is_empty() {
                        keys.retain(|(n, _)| *n != name);
                        keys.push((name, tex.clone()));
                    }
                }
                if ui.small_button("−").on_hover_text("Aus Favoriten entfernen").clicked() {
                    gone = Some(i);
                }
            });
        }
        if let Some(i) = gone {
            let t = app.lib.settings.fav_formulas.remove(i);
            app.lib.settings.formula_keys.retain(|(_, k)| *k != t);
        }
        ui.separator();
        for (name, tex) in crate::mathtex::GALLERY {
            ui.label(RichText::new(*name).font(mac::font(11.0)).color(mac::pal().secondary));
            if crate::mathview::formula_button(ui, tex, 15.0, vec2(364.0, 30.0), "").clicked() {
                put_tex(app, &ctx, tex);
                ui.close_menu();
            }
        }
    });
}

/// Everything for formulas; this tab only shows while one is being edited.
fn math_tab(app: &mut App, ui: &mut Ui) {
    use crate::{math, mathtex, mathview};
    let ctx = ui.ctx().clone();
    group(ui, "Strukturen", |ui| {
        ui.set_max_width(760.0);
        for (name, items) in mathtex::STRUCTURES {
            let face = match *name {
                "Bruch" => "\\frac{x}{y}",
                "Skript" => "e^{x}",
                "Wurzel" => "\\sqrt[n]{x}",
                "Integral" => "\\int_{a}^{b}",
                "Summe" => "\\sum_{i=0}^{n}",
                "Klammer" => "\\left\\{x\\right\\}",
                "Funktion" => "\\lim_{n\\to\\infty}",
                "Akzent" => "\\vec{a}",
                _ => "\\begin{bmatrix}1&0\\\\0&1\\end{bmatrix}",
            };
            structure_menu(ui, name, face, |ui| {
                let cols = 4;
                egui::Grid::new(("struct", *name)).spacing(vec2(4.0, 4.0)).show(ui, |ui| {
                    for (i, (label, tex)) in items.iter().enumerate() {
                        if mathview::formula_button(ui, tex, 17.0, vec2(74.0, 52.0), label).clicked() {
                            put_tex(app, &ctx, tex);
                            ui.close_menu();
                        }
                        if i % cols == cols - 1 {
                            ui.end_row();
                        }
                    }
                });
            });
        }
    });
    group(ui, "Symbole", |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.vertical(|ui| {
            for line in ["±·×÷≠≈≤≥∞∂", "παβλμσφωΔ∈"] {
                ui.horizontal(|ui| {
                    for ch in line.chars() {
                        symbol_button(app, ui, ch, "", 22.0);
                    }
                });
            }
        });
        ui.menu_button(crate::lang::tr("Mehr ▾"), |ui| {
            ui.set_width(400.0);
            ui.label(RichText::new("Auch per Tastatur: \\ und der Name, z. B. \\alpha").font(mac::font(11.0)).color(mac::pal().secondary));
            egui::ScrollArea::vertical().max_height(430.0).show(ui, |ui| {
                for (name, items) in mathtex::SYMBOLS.iter().chain(&[("Weitere", crate::mathsyms::MORE)]) {
                    ui.add_space(4.0);
                    ui.label(RichText::new(*name).font(mac::semibold(12.0)));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        ui.set_max_width(384.0);
                        for (cmd, ch) in *items {
                            symbol_button(app, ui, *ch, cmd, 29.0);
                        }
                    });
                }
            });
        });
    });
    let in_matrix = app.math.clone().and_then(|(k, c)| app.cur_page_mut().and_then(|p| p.math_row(k)).and_then(|r| math::matrix_at(r, &c))).is_some();
    if in_matrix {
        group(ui, "Matrix", |ui| {
            ui.set_max_width(250.0);
            for (label, op) in [("+ Zeile", "row_below"), ("+ Spalte", "col_right"), ("− Zeile", "del_row"), ("− Spalte", "del_col")] {
                if btn(ui, label, if op == "row_below" { "Neue Zeile darunter (↩)" } else { "" }) {
                    app.math_edit(&ctx, |r, c| math::matrix_op(r, c, op));
                }
            }
        });
    }
    group(ui, "Formel", |ui| {
        ui.set_max_width(225.0);
        ui.menu_button(crate::lang::tr("Vorlagen ▾"), |ui| gallery_menu(app, ui));
        if btn(ui, crate::lang::tr("Ausrechnen"), "Wert einsetzen – oder = tippen und ⇥ drücken") {
            let mut ok = false;
            app.math_edit(&ctx, |r, c| ok = math::append_result(r, c));
            if !ok {
                app.status = "Diese Formel lässt sich nicht ausrechnen".into();
            }
        }
        if btn(ui, crate::lang::tr("LaTeX kopieren"), "Formel als LaTeX in die Zwischenablage") {
            if let Some(t) = formula_text(app, |r| mathtex::to_tex(r)) {
                ctx.copy_text(t);
                app.status = "Formel als LaTeX kopiert".into();
            }
        }
        if btn(ui, crate::lang::tr("Fertig"), "Formel beenden (esc)") {
            if let Some((k, _)) = app.math.clone() {
                app.leave_math(&ctx, k);
            }
        }
    });
    group(ui, "LaTeX", |ui| {
        ui.set_max_width(182.0);
        tex_line(app, ui);
    });
}

fn formula_text(app: &mut App, f: impl Fn(&crate::math::Row) -> String) -> Option<String> {
    let key = app.math.as_ref().map(|m| m.0)?;
    app.cur_page_mut().and_then(|p| p.math_row(key)).map(|r| f(r))
}

fn symbol_button(app: &mut App, ui: &mut Ui, ch: char, name: &str, side: f32) {
    let tex = ch.to_string();
    let tip = if name.is_empty() { String::new() } else { format!("\\{name}") };
    let l = crate::mathview::formula_button(ui, &tex, side * 0.58, vec2(side, side), &tip);
    if l.clicked() {
        let ctx = ui.ctx().clone();
        app.math_edit(&ctx, |r, c| crate::math::insert_row(r, c, vec![crate::math::MNode::Ch(ch)]));
    }
}

/// A tall ribbon button with a set formula as its face, opening a menu.
fn structure_menu(ui: &mut Ui, name: &str, face: &str, menu: impl FnOnce(&mut Ui)) {
    let p = mac::pal();
    let resp = egui::menu::menu_custom_button(ui, egui::Button::new("").min_size(vec2(50.0, 58.0)).rounding(7.0), menu).response;
    let l = crate::mathview::layout(ui.ctx(), &crate::mathtex::parse(face), 14.0, true);
    let r = resp.rect;
    let k = ui.painter().with_clip_rect(r);
    l.paint(&k, egui::pos2(r.center().x - l.w / 2.0, r.top() + 22.0 + (l.asc - l.desc) / 2.0), p.label);
    k.text(egui::pos2(r.center().x, r.bottom() - 3.0), egui::Align2::CENTER_BOTTOM, name, mac::font(10.5), p.secondary);
}

/// The formula as LaTeX, editable; both sides follow each other.
fn tex_line(app: &mut App, ui: &mut Ui) {
    let Some((key, _)) = app.math.clone() else { return };
    let id = egui::Id::new("tex_line");
    let now = formula_text(app, |r| crate::mathtex::to_tex(r)).unwrap_or_default();
    let mut buf = app.tex_buf.clone().unwrap_or(now);
    let resp = ui.add(
        egui::TextEdit::multiline(&mut buf)
            .id(id)
            .desired_width(162.0)
            .desired_rows(2)
            .font(egui::FontId::monospace(12.0))
            .hint_text("LaTeX, z. B. \\frac{a}{b}")
            .margin(egui::Margin::symmetric(8.0, 6.0)),
    );
    if resp.changed() {
        let row = crate::mathtex::parse(&buf);
        if let Some(r) = app.cur_page_mut().and_then(|p| p.math_row(key)) {
            *r = row;
            app.math = Some((key, crate::math::Cursor::end(r)));
        }
    }
    app.tex_buf = resp.has_focus().then_some(buf);
}

fn insert_tab(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    math_group(app, ui);
    group(ui, "Einfügen", |ui| {
        if big(app, ui, false, "character.textbox", "Notizfeld", "Neues Notizfeld auf der Seite").clicked() {
            app.new_container_with(Paragraph::new(""));
        }
        let labels = app.lib.settings.ribbon_labels;
        let id = ui.make_persistent_id("table_popup");
        let b = mac::big_button(ui, "tablecells", "Tabelle ▾", false, labels).on_hover_text("Tabelle einfügen");
        if b.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup_below_widget(ui, id, &b, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            let p = mac::pal();
            let (n, side) = (8usize, 20.0f32);
            let (head, _) = ui.allocate_exact_size(vec2(n as f32 * side, 16.0), Sense::hover());
            ui.add_space(4.0);
            let (grid, resp) = ui.allocate_exact_size(vec2(n as f32 * side, n as f32 * side), Sense::click());
            let hover = resp.hover_pos().map(|q| (((q.y - grid.top()) / side) as usize + 1, ((q.x - grid.left()) / side) as usize + 1)).filter(|&(r, c)| r <= n && c <= n);
            let title = crate::lang::tr("Zeilen × Spalten");
            let text = match hover { Some((r, c)) => format!("{title}: {r}×{c}"), None => title };
            ui.painter().text(head.left_center(), egui::Align2::LEFT_CENTER, text, mac::font(12.0), p.label);
            let line = egui::Stroke::new(1.0, p.separator);
            for r in 1..=n {
                for c in 1..=n {
                    let cell = egui::Rect::from_min_size(grid.min + vec2((c - 1) as f32, (r - 1) as f32) * side, vec2(side, side));
                    let on = hover.is_some_and(|(hr, hc)| r <= hr && c <= hc);
                    ui.painter().rect_filled(cell, 0.0, if on { p.accent.gamma_multiply(0.35) } else { p.field });
                    ui.painter().rect_stroke(cell, 0.0, if on { egui::Stroke::new(1.0, p.accent) } else { line });
                }
            }
            if hover.is_some() {
                ui.ctx().request_repaint();
            }
            if resp.clicked() {
                if let Some((r, c)) = hover {
                    app.insert_table(r, c);
                    ui.memory_mut(|m| m.close_popup());
                }
            }
        });
    });
    group(ui, "Dateien", |ui| {
        if big(app, ui, false, "photo", "Bild", "Bild aus einer Datei (⌘V setzt Screenshots ein)").clicked() {
            app.insert_image();
        }
        if big(app, ui, false, "tablecells", "CSV", "CSV-Datei als Tabelle einfügen").clicked() {
            app.choose_csv();
        }
        if big(app, ui, false, "doc.richtext", "PDF-Ausdruck", "PDF-Seiten auf die Seite legen und darauf schreiben").clicked() {
            app.import_pdf();
        }
        if big(app, ui, false, "paperclip", "Datei", "Datei anhängen – oder einfach auf die Seite ziehen").clicked() {
            app.attach_file();
        }
        let rec = app.recording.is_some();
        let (symbol, label) = if rec { ("stop.circle.fill", "Beenden") } else { ("mic", "Aufnahme") };
        if big(app, ui, rec, symbol, label, "Ton aufnehmen").clicked() {
            app.toggle_recording();
        }
    });
    group(ui, "Seite", |ui| {
        let own: Vec<String> = app.lib.templates.iter().map(|t| t.title.clone()).collect();
        big_menu(app, ui, "doc.on.doc", "Vorlagen", "Neue Seite aus einer Vorlage", || template_items(&own));
        if big(app, ui, false, "square.and.arrow.down", "Als Vorlage", "Diese Seite als Vorlage für neue Seiten aufheben").clicked() {
            app.save_as_template();
        }
    });
    group(ui, "Zeitstempel", |ui| {
        let t = now_secs();
        if big(app, ui, false, "calendar", "Datum ▾", "Datum einfügen (⌥⇧D): heute, morgen, Kalenderwoche …").clicked() {
            macos::popup(crate::app::DATE_FORMS.iter().enumerate().map(|(i, n)| item(*n, Cmd::DateForm(i as u8))).collect());
        }
        if big(app, ui, false, "clock", "Uhrzeit", "Uhrzeit einfügen (⌥⇧T)").clicked() {
            app.insert_text(&ctx, &time_text(t));
        }
        if big(app, ui, false, "calendar.badge.clock", "Beides", "Datum und Uhrzeit einfügen (⌥⇧F)").clicked() {
            app.insert_text(&ctx, &format!("{} {}", date_text(t), time_text(t)));
        }
    });
    group(ui, "Links", |ui| {
        let pages: Vec<(u64, String)> = app
            .lib
            .notebooks
            .iter()
            .flat_map(|n| n.sections.iter().flat_map(|s| s.pages.iter().map(|p| (p.id, p.title.clone()))))
            .filter(|(_, t)| !t.trim().is_empty())
            .take(60)
            .collect();
        big_menu(app, ui, "link", "Seitenlink", "Link zu einer Seite (⌘-Klick öffnet ihn)", || pages.into_iter().map(|(id, t)| item(t, Cmd::InsertLink(id))).collect());
    });
}

/// The page templates as entries of a native menu.
pub fn template_items(own: &[String]) -> Vec<MItem> {
    let mut m = vec![];
    let mut last = "";
    for (i, t) in crate::extras::TEMPLATES.iter().enumerate() {
        if t.group != last {
            m.push(MItem::Label(t.group.into()));
            last = t.group;
        }
        m.push(item(t.name, Cmd::Template(i)));
    }
    if !own.is_empty() {
        m.push(MItem::Label("Eigene Vorlagen".into()));
        m.extend(own.iter().enumerate().map(|(i, t)| item(t.clone(), Cmd::OwnTemplate(i))));
        let remove = own.iter().enumerate().map(|(i, t)| item(t.clone(), Cmd::RemoveTemplate(i))).collect();
        m.push(MItem::Sub("Eigene Vorlage entfernen".into(), remove));
    }
    m
}

/// The tab that shows with a table: everything for rows, columns and cells.
fn table_tab(app: &mut App, ui: &mut Ui) {
    table_group(app, ui);
}

/// The tab that shows with a selected picture.
fn picture_tab(app: &mut App, ui: &mut Ui) {
    let Some(id) = app.selected else { return };
    let ctx = ui.ctx().clone();
    group(ui, "Bild", |ui| {
        ui.horizontal(|ui| {
            if big(app, ui, false, "rotate.right", "Drehen", "Nach rechts drehen").clicked() {
                app.run(&ctx, crate::commands::Cmd::RotateImage(id));
            }
            if big(app, ui, false, "text.viewfinder", "Text kopieren", "Erkannten Text aus dem Bild kopieren").clicked() {
                app.run(&ctx, crate::commands::Cmd::CopyImageText(id));
            }
            if big(app, ui, false, "square.and.arrow.down", "Sichern", "Bild sichern unter …").clicked() {
                app.run(&ctx, crate::commands::Cmd::SaveImage(id));
            }
        });
    });
    group(ui, "Zuschneiden", |ui| {
        ui.horizontal(|ui| {
            for (label, op, tip) in [("Quadrat", "square", "Mittig quadratisch zuschneiden"), ("16:9", "wide", "Mittig auf 16:9 zuschneiden"), ("4:3", "photo", "Mittig auf 4:3 zuschneiden"), ("Rand", "edge", "Rundum 5 % abschneiden")] {
                if btn(ui, label, tip) {
                    app.edit_image(id, op);
                }
            }
        });
        ui.horizontal(|ui| {
            if btn(ui, crate::lang::tr("Spiegeln ↔"), "Waagerecht spiegeln") {
                app.edit_image(id, "flip_h");
            }
            if btn(ui, crate::lang::tr("Spiegeln ↕"), "Senkrecht spiegeln") {
                app.edit_image(id, "flip_v");
            }
        });
    });
    group(ui, "Größe", |ui| {
        ui.horizontal(|ui| {
            for (label, f, tip) in [("Kleiner", 0.8, "20 % kleiner"), ("Größer", 1.25, "25 % größer")] {
                if btn(ui, label, tip) {
                    app.scale_image(id, f);
                }
            }
            if btn(ui, crate::lang::tr("Seitenbreite"), "Auf die Breite der Seite") {
                app.scale_image_to(id, 640.0);
            }
        });
    });
    group(ui, "Anordnen", |ui| {
        ui.horizontal(|ui| {
            if btn(ui, crate::lang::tr("Nach vorn"), "In den Vordergrund") {
                app.run(&ctx, crate::commands::Cmd::CardFront(id));
            }
            if btn(ui, crate::lang::tr("Nach hinten"), "In den Hintergrund") {
                app.run(&ctx, crate::commands::Cmd::CardBack(id));
            }
            if btn(ui, crate::lang::tr("Löschen"), "Bild löschen") {
                app.run(&ctx, crate::commands::Cmd::CardDelete(id));
            }
        });
    });
}

/// Tools for the table the cursor is in.
fn table_group(app: &mut App, ui: &mut Ui) {
    group(ui, "Tabelle", |ui| {
        ui.menu_button(crate::lang::tr("Einfügen/Löschen ▾"), |ui| {
            for (label, op) in [
                ("Zeile oberhalb", "row_above"), ("Zeile unterhalb", "row_below"), ("Spalte links", "col_left"), ("Spalte rechts", "col_right"), ("", ""),
                ("Zeile löschen", "del_row"), ("Spalte löschen", "del_col"), ("", ""), ("Zeile nach oben", "row_up"), ("Zeile nach unten", "row_down"),
                ("Spalte nach links", "move_left"), ("Spalte nach rechts", "move_right"), ("Summenzeile anhängen", "sum_row"),
                ("", ""), ("Zelle mit rechter verbinden", "merge"), ("Verbundene Zelle teilen", "split"),
            ] {
                if op.is_empty() {
                    ui.separator();
                } else if ui.button(crate::lang::tr(label)).clicked() {
                    app.table_op(op);
                    ui.close_menu();
                }
            }
        });
        ui.menu_button(crate::lang::tr("Farben nach Wert ▾"), |ui| {
            ui.label("Für die Spalte der Einfügemarke");
            for (label, k) in [("Farbskala (hell bis kräftig)", 1), ("Negative Zahlen rot", 2), ("Höchster grün, niedrigster rot", 3), ("Aus", 0)] {
                if ui.button(crate::lang::tr(label)).clicked() {
                    app.table_op(&format!("cond_{k}"));
                    ui.close_menu();
                }
            }
        });
        ui.menu_button(crate::lang::tr("Aufräumen ▾"), |ui| {
            for (label, op) in [("Leerzeichen in Zellen bereinigen", "clean"), ("Doppelte Zeilen entfernen", "dedupe"), ("Leere Zeilen entfernen", "drop_empty"), ("Spalten gleich breit", "equal_cols"), ("Zeilen und Spalten tauschen", "transpose")] {
                if ui.button(crate::lang::tr(label)).clicked() {
                    app.table_op(op);
                    ui.close_menu();
                }
            }
        });
        ui.menu_button(crate::lang::tr("Ausfüllen ▾"), |ui| {
            for (label, op) in [("Nach unten ausfüllen", "fill_down"), ("Nach rechts ausfüllen", "fill_right")] {
                if ui.button(crate::lang::tr(label)).clicked() {
                    app.table_op(op);
                    ui.close_menu();
                }
            }
            ui.separator();
            ui.label("Zahlenformat der Formeln");
            for (i, name) in crate::sheet::NUMBER_FORMATS.iter().enumerate() {
                if ui.button(*name).clicked() {
                    app.table_op(&format!("numfmt_{i}"));
                    ui.close_menu();
                }
            }
        });
        ui.menu_button(crate::lang::tr("Sortieren ▾"), |ui| {
            for (label, op) in [("Aufsteigend nach dieser Spalte", "sort_up"), ("Absteigend nach dieser Spalte", "sort_down")] {
                if ui.button(crate::lang::tr(label)).clicked() {
                    app.table_op(op);
                    ui.close_menu();
                }
            }
        });
        for (al, op, tip) in [(Align::Left, "left", "Zelle linksbündig"), (Align::Center, "center", "Zelle zentriert"), (Align::Right, "right", "Zelle rechtsbündig")] {
            if sym(ui, false, match al { Align::Left => "text.alignleft", Align::Center => "text.aligncenter", Align::Right => "text.alignright" }, tip) {
                app.table_op(op);
            }
        }
        ui.end_row();
        if btn(ui, crate::lang::tr("In Text"), "Tabelle in Text umwandeln") {
            app.table_to_text();
        }
        if btn(ui, crate::lang::tr("Kopfzeile"), "Erste Zeile hervorheben ein/aus") {
            app.table_op("header");
        }
        if btn(ui, crate::lang::tr("Rahmen"), "Rahmenlinien ein/aus") {
            app.table_op("borders");
        }
        ui.menu_button(crate::lang::tr("Schattierung ▾"), |ui| {
            for row in [false, true] {
                ui.label(if row { "Ganze Zeile" } else { "Zelle" });
                ui.horizontal_wrapped(|ui| {
                    ui.set_max_width(210.0);
                    for (i, col) in style::BASE_COLORS.iter().enumerate() {
                        let light = col.map(|v| ((v as u16 + 2 * 255) / 3) as u8);
                        if swatch(ui, light, false, style::COLOR_NAMES[i]) {
                            app.table_shade(Some(light), row);
                            ui.close_menu();
                        }
                    }
                });
                if ui.button(crate::lang::tr("Keine")).clicked() {
                    app.table_shade(None, row);
                    ui.close_menu();
                }
            }
        });
        ui.menu_button(crate::lang::tr("Diagramm ▾"), |ui| {
            for (label, k) in [("Balken", 0u8), ("Linien", 1), ("Kreis (erste Reihe)", 2)] {
                if ui.button(crate::lang::tr(label)).clicked() {
                    let ctx = ui.ctx().clone();
                    app.run(&ctx, crate::commands::Cmd::InsertChart(k));
                    ui.close_menu();
                }
            }
        });
        ui.menu_button(crate::lang::tr("CSV ▾"), |ui| {
            if ui.button(crate::lang::tr("Als CSV kopieren")).clicked() {
                if let Some(t) = app.table_csv() {
                    ui.ctx().copy_text(t);
                    app.status = "Tabelle als CSV kopiert".into();
                }
                ui.close_menu();
            }
            if ui.button(crate::lang::tr("Als CSV sichern …")).clicked() {
                ui.close_menu();
                if let (Some(t), Some(path)) = (app.table_csv(), crate::fd::FileDialog::new().set_file_name("Tabelle.csv").add_filter("CSV", &["csv"]).save_file()) {
                    // The mark at the start tells Excel that umlauts are UTF-8.
                    app.status = match crate::store::write_atomic(&path, format!("\u{feff}{t}").as_bytes()) {
                        Ok(_) => format!("Exportiert: {}", path.display()),
                        Err(e) => format!("Export fehlgeschlagen: {e}"),
                    };
                }
            }
        });
    });
}

fn shape_button(ui: &mut Ui, kind: ShapeKind, on: bool, tip: &str) -> bool {
    let p = mac::pal();
    let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    mac::row_hover(ui, &resp, r, on);
    if on {
        ui.painter().rect_filled(r, 6.0, style::accent_light());
    }
    let (a, b) = (r.center() - vec2(8.0, 6.5), r.center() + vec2(8.0, 6.5));
    let (a, b) = if matches!(kind, ShapeKind::Line | ShapeKind::Arrow) { (egui::pos2(a.x, b.y), egui::pos2(b.x, a.y)) } else { (a, b) };
    let pts = kind.points([a.x, a.y], [b.x, b.y], false).iter().map(|q| egui::pos2(q[0], q[1])).collect();
    ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(1.4_f32, if on { p.accent } else { p.label })));
    resp.on_hover_text(format!("{tip} (⇧ für gleichmäßig)")).clicked()
}

fn current_pen(app: &App, kind: InkKind) -> (Rgb, f32) {
    match kind {
        InkKind::Pen => app.pen,
        InkKind::Pencil => app.pencil,
        InkKind::Highlighter => app.highlighter,
    }
}

fn my_pens(app: &mut App, ui: &mut Ui) {
    // Without a saved pen and without a pen in hand there is nothing to show.
    if !app.lib.settings.pens.is_empty() || matches!(app.tool, Tool::Ink(_)) {
    group(ui, "Meine Stifte", |ui| {
        ui.set_min_width(72.0);
        ui.set_max_width(160.0);
        for pen in app.lib.settings.pens.clone() {
            let kind = match pen.kind {
                InkKind::Pen => "Stift",
                InkKind::Pencil => "Bleistift",
                InkKind::Highlighter => "Marker",
            };
            let on = app.tool == Tool::Ink(pen.kind) && current_pen(app, pen.kind) == (pen.color, pen.mm);
            if swatch(ui, pen.color, on, &format!("{kind}, {} mm", pen.mm)) {
                app.tool = Tool::Ink(pen.kind);
                match pen.kind {
                    InkKind::Pen => app.pen = (pen.color, pen.mm),
                    InkKind::Pencil => app.pencil = (pen.color, pen.mm),
                    InkKind::Highlighter => app.highlighter = (pen.color, pen.mm),
                }
            }
        }
        if let Tool::Ink(kind) = app.tool {
            let (color, mm) = current_pen(app, kind);
            let pen = crate::model::SavedPen { kind, color, mm };
            let saved = app.lib.settings.pens.contains(&pen);
            if toggle(ui, false, if saved { "−" } else { "+" }, if saved { "Diesen Stift vergessen" } else { "Diesen Stift merken" }) {
                if saved {
                    app.lib.settings.pens.retain(|p| *p != pen);
                } else if app.lib.settings.pens.len() < 12 {
                    app.lib.settings.pens.push(pen);
                }
            }
        }
    });
    }
}

fn draw_tab(app: &mut App, ui: &mut Ui) {
    group_w(ui, "Werkzeuge", 900.0, |ui| {
        if big(app, ui, app.tool == Tool::Type, "cursorarrow", "Eingabe", "Text eingeben und auswählen (Esc)").clicked() {
            app.tool = Tool::Type;
        }
        if big(app, ui, app.tool == Tool::Eraser, "eraser", "Radierer", "Striche löschen").clicked() {
            app.tool = Tool::Eraser;
        }
        if big(app, ui, app.tool == Tool::Ink(InkKind::Pen), "pencil.tip", "Stift", "Mit dem Stift zeichnen").clicked() {
            app.tool = Tool::Ink(InkKind::Pen);
        }
        if big(app, ui, app.tool == Tool::Ink(InkKind::Pencil), "pencil", "Bleistift", "Mit dem Bleistift zeichnen").clicked() {
            app.tool = Tool::Ink(InkKind::Pencil);
        }
        if big(app, ui, app.tool == Tool::Ink(InkKind::Highlighter), "highlighter", "Marker", "Mit dem Textmarker markieren").clicked() {
            app.tool = Tool::Ink(InkKind::Highlighter);
        }
        if big(app, ui, app.tool == Tool::Lasso, "lasso", "Lasso", "Striche umfahren, verschieben, mit Entf löschen").clicked() {
            app.tool = Tool::Lasso;
        }
        if big(app, ui, app.ruler.is_some() && !app.protractor, "ruler", "Lineal", "Lineal einblenden: in der Mitte verschieben, am runden Punkt drehen (⇧ rastet auf 15°); Striche am Rand entlang werden gerade").clicked() {
            app.pending_cmd = Some(crate::commands::Cmd::Ruler);
        }
        if big(app, ui, app.ruler.is_some() && app.protractor, "angle", "Geodreieck", "Lineal mit Winkelmesser an der unteren Kante: verschieben, am runden Punkt drehen; Striche an der Kante entlang werden gerade").clicked() {
            app.pending_cmd = Some(crate::commands::Cmd::Protractor);
        }
        if big(app, ui, false, "textformat", "In Text", "Handschrift (Auswahl oder alles) in getippten Text umwandeln").clicked() {
            app.pending_cmd = Some(crate::commands::Cmd::InkToText);
        }
        if big(app, ui, app.tool == Tool::Space, "arrow.up.and.down", "Platz", "Alles unterhalb nach unten oder oben schieben").clicked() {
            app.tool = Tool::Space;
        }
        if big(app, ui, app.tool == Tool::Laser, "smallcircle.filled.circle", "Laser", "Roter Zeigepunkt, hinterlässt nichts auf der Seite").clicked() {
            app.tool = Tool::Laser;
        }
    });
    my_pens(app, ui);
    group(ui, "Formen", |ui| {
        ui.set_max_width(320.0);
        for (k, name) in ShapeKind::ALL {
            if shape_button(ui, k, app.tool == Tool::Shape(k), name) {
                app.tool = Tool::Shape(k);
            }
        }
        ui.end_row();
        if toggle(ui, app.shape_assist, crate::lang::tr("Formen erkennen"), "Grob gezeichnete Kreise, Rechtecke, Dreiecke und Linien werden sauber nachgezogen") {
            app.shape_assist = !app.shape_assist;
            if app.shape_assist && !matches!(app.tool, Tool::Ink(InkKind::Pen | InkKind::Pencil)) {
                app.tool = Tool::Ink(InkKind::Pen);
            }
        }
    });
    let kind = match app.tool {
        Tool::Ink(k) => Some(k),
        Tool::Shape(_) => Some(InkKind::Pen),
        _ => None,
    };
    match app.tool {
        Tool::Ink(_) | Tool::Shape(_) => {
            let kind = kind.unwrap_or(InkKind::Pen);
            let (mut colors, sizes): (Vec<Rgb>, &[f32]) = match kind {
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
            colors.extend(if kind == InkKind::Highlighter { &app.lib.settings.own_highlights } else { &app.lib.settings.own_colors });
            let slot = match kind {
                InkKind::Pen => &mut app.pen,
                InkKind::Pencil => &mut app.pencil,
                InkKind::Highlighter => &mut app.highlighter,
            };
            group(ui, "Farbe", |ui| {
                for (i, col) in colors.into_iter().enumerate() {
                    if i > 0 && i % 9 == 0 {
                        ui.end_row();
                    }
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
                ui.end_row();
                if toggle(ui, app.eraser_partial, crate::lang::tr("Nur Berührtes"), "Wie ein Radiergummi: trennt Striche, statt sie ganz zu löschen") {
                    app.eraser_partial = !app.eraser_partial;
                }
            });
        }
        Tool::Type | Tool::Lasso | Tool::Laser | Tool::Space => {}
    }
    group(ui, "Bearbeiten", |ui| {
        if big(app, ui, false, "play.circle", "Wiedergeben", "Die Zeichnungen der Seite noch einmal entstehen lassen").clicked() {
            app.replay = Some(ui.input(|i| i.time));
        }
        if big(app, ui, false, "trash", "Alle löschen", "Entfernt alle Zeichnungen auf dieser Seite").clicked() {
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
            if toggle(ui, app.full_page, crate::lang::tr("Ganzseitenansicht"), "Navigation und Menüband ausblenden (⌃⌘F)") {
                app.full_page = !app.full_page;
            }
        });
    });
    group(ui, "Seite einrichten", |ui| {
        let page_color = app.cur_page().and_then(|p| p.color);
        if !hid("Seitenfarbe") { ui.menu_button(crate::lang::tr("Seitenfarbe ▾"), |ui| {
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
        }); }
        if ui.button(crate::lang::tr("Eigenschaften …")).on_hover_text("Eigene Felder der Seite (Status, Projekt …)").clicked() {
            app.pending_cmd = Some(crate::commands::Cmd::PageProps);
        }
        let size = app.cur_page().map(|p| p.size).unwrap_or(0);
        ui.menu_button(crate::lang::tr("Seitengröße ▾"), |ui| {
            for (i, (name, w, h)) in crate::model::SHEETS.iter().enumerate() {
                let label = if *w > 0.0 { format!("{name} mit Seitenumbrüchen") } else { "Frei (unendlich)".to_string() };
                let _ = h;
                if ui.selectable_label(size as usize == i, label).clicked() {
                    if let Some(p) = app.cur_page_mut() {
                        p.size = i as u8;
                    }
                    ui.close_menu();
                }
            }
        });
        let lines = app.cur_page().map(|p| p.lines).unwrap_or_default();
        if !hid("Linien") { ui.menu_button(crate::lang::tr("Linien ▾"), |ui| {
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
        }); }
    });
    group(ui, "Zoom", |ui| {
        if btn(ui, crate::lang::tr("−"), "Verkleinern") {
            app.zoom = (app.zoom - 0.1).max(0.25);
        }
        ui.label(format!("{:.0} %", app.zoom * 100.0));
        if btn(ui, crate::lang::tr("+"), "Vergrößern") {
            app.zoom = (app.zoom + 0.1).min(4.0);
        }
        if btn(ui, crate::lang::tr("100 %"), "Originalgröße") {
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
