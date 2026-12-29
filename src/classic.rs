//! Skin „Klassisch (OneNote-ähnlich)“: Farben, Maße und die Zeichenfunktionen des klassischen Aufbaus.
//!
//! Vorlage waren allein vom Nutzer gelieferte Bildschirmfotos (siehe docs/SKINS.md). Es sind keine
//! Programmdateien, Symbole oder Schriften fremder Hersteller verwendet; Symbole sind selbst gezeichnet,
//! die Schrift ist Inter (OFL).

use crate::skin::{Layout, Metrics, Skin};
use std::collections::BTreeMap;

fn map(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub fn skin() -> Skin {
    Skin {
        id: "klassisch".into(),
        name: "Klassisch (OneNote-ähnlich)".into(),
        layout: Layout::Klassisch,
        body_font: "carlito".into(),
        metrics: Metrics { radius_control: 4.0, radius_window: 10.0, radius_panel: 10.0, hairline: 1.0, spacing: 1.0, font_scale: 1.1, row_height: 36.0 },
        // Hell: aus dem Dunkel abgeleitet (nur Dunkel lag als Vorlage vor), sinngemäß.
        light: map(&[
            ("window", "#f3f3f3"),
            ("titlebar", "#f3f3f3"),
            ("ribbon", "#fbfbfb"),
            ("rail", "#e6e6e6"),
            ("sections", "#f0f0f0"),
            ("pages", "#f7f7f7"),
            ("sidebar", "#f0f0f0"),
            ("sections_sel", "#e1e1e1"),
            ("pages_sel", "#e1e1e1"),
            ("page", "#ffffff"),
            ("page_text", "#1b1a19"),
            ("label", "#1f1f1f"),
            ("separator", "#dcdcdc"),
            ("accent", "#7719aa"),
            ("action", "#7719aa"),
        ]),
        dark: map(&[
            ("window", "#1a1a1a"),
            ("titlebar", "#1a1a1a"),
            ("ribbon", "#292929"),
            ("rail", "#323232"),
            ("sections", "#242424"),
            ("pages", "#242424"),
            ("sidebar", "#242424"),
            ("sections_sel", "#3a3a3a"),
            ("pages_sel", "#3a3a3a"),
            ("page", "#201f1e"),
            ("page_text", "#ffffff"),
            ("label", "#ebebeb"),
            ("separator", "#3b3a39"),
            ("accent", "#882fb7"),
            ("action", "#c9a6ff"),
        ]),
    }
}

// ====================================================================== Aufbau (gezeichnet mit dem Painter)

use crate::app::{App, RibbonTab, RightPanel};
use crate::mac;
use crate::style::{c, NAV_COLORS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Id, Margin, Painter, Rect, Sense, Stroke, Ui};

pub const TITLE_H: f32 = 38.0;
pub const TABS_H: f32 = 28.0;
pub const RIBBON_H: f32 = 74.0;
pub const RAIL_W: f32 = 48.0;
pub const SECTIONS_W: f32 = 144.0;
pub const PAGES_W: f32 = 152.0;
pub const ROW: f32 = 36.0;
pub const BOTTOM_H: f32 = 44.0;
pub const HEAD_H: f32 = 45.0;

fn divider() -> Color32 {
    Color32::from_black_alpha(150)
}

/// Text, der in `max_w` passt; sonst gekürzt mit drei Punkten („Abschnitt hinz...“).
pub fn fit(painter: &Painter, text: &str, font: &FontId, max_w: f32) -> String {
    let w = |t: &str| painter.layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x;
    if w(text) <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (1..chars.len()).rev() {
        let t: String = chars[..n].iter().collect::<String>().trim_end().to_string() + "…";
        if w(&t) <= max_w {
            return t;
        }
    }
    "…".into()
}

/// Gesamter Rahmen des klassischen Aufbaus: Titelzeile, Reiter, Menüband.
pub fn chrome(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    // ---- Titelzeile
    egui::TopBottomPanel::top("c_title").exact_height(TITLE_H).show_separator_line(false).frame(egui::Frame::none().fill(p.titlebar)).show(ctx, |ui| {
        let row = ui.max_rect();
        let drag = ui.interact(row, Id::new("c_title_drag"), Sense::click_and_drag());
        if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        }
        let painter = ui.painter().clone();
        // Auf dem Mac liegen die echten Ampelpunkte tiefer als die gezeichneten der anderen Systeme.
        let y = row.top() + if cfg!(target_os = "macos") { 25.0 } else { 20.0 };
        #[cfg(not(target_os = "macos"))]
        for (i, col) in [[0xFF, 0x5F, 0x57], [0xFE, 0xBC, 0x2E], [0x28, 0xC8, 0x40]].iter().enumerate() {
            painter.circle_filled(pos2(row.left() + 18.0 + i as f32 * 23.5, y), 6.5, Color32::from_rgb(col[0], col[1], col[2]));
        }
        // Zurück, Vor und „…“
        let mut act: Option<u8> = None;
        for (k, x) in [107.0f32, 134.0, 163.0].into_iter().enumerate() {
            let r = Rect::from_center_size(pos2(row.left() + x, y), vec2(24.0, 24.0));
            let resp = ui.interact(r, Id::new(("c_title_btn", k)), Sense::click());
            let enabled = match k {
                0 => app.can_undo(),
                1 => !app.redo.is_empty(),
                _ => true,
            };
            let col = if !enabled { p.tertiary.gamma_multiply(0.7) } else if resp.hovered() { p.label } else { p.secondary };
            if resp.hovered() && enabled {
                painter.rect_filled(r, 5.0, p.hover);
            }
            glyph(&painter, r.center(), ["undo", "redo", "more"][k], 16.0, col);
            if resp.clicked() && enabled {
                act = Some(k as u8);
            }
        }
        for (k, x) in [190.0f32, 217.0].into_iter().enumerate() {
            let back = k == 0;
            let r = Rect::from_center_size(pos2(row.left() + x, y), vec2(24.0, 24.0));
            let can = app.history.can(back, |id| app.lib.find_page(id).is_some());
            let resp = ui.interact(r, Id::new(("c_title_nav", k)), Sense::click());
            let col = if !can { p.tertiary.gamma_multiply(0.7) } else if resp.hovered() { p.label } else { p.secondary };
            if resp.hovered() && can {
                painter.rect_filled(r, 5.0, p.hover);
            }
            glyph(&painter, r.center(), if back { "back" } else { "fwd" }, 16.0, col);
            let resp = resp.on_hover_text(crate::lang::tr(if back { "Zurück (⌘[)" } else { "Vor (⌘])" }));
            if resp.clicked() && can {
                app.navigate(back);
            }
        }
        match act {
            Some(0) => app.undo(),
            Some(1) => app.redo(),
            Some(2) => {
                app.tab = RibbonTab::Home;
                app.lib.settings.ribbon_folded = !app.lib.settings.ribbon_folded;
            }
            _ => {}
        }
        // Titel in der Mitte
        let title = app.cur_page().map(crate::app::page_title).filter(|t| !t.is_empty());
        let _ = title;
        painter.text(pos2(row.center().x, y), Align2::CENTER_CENTER, "Notizbuch", mac::semibold(12.0), p.label);
    });

    // ---- Reiter
    egui::TopBottomPanel::top("c_tabs").exact_height(TABS_H).show_separator_line(false).frame(egui::Frame::none().fill(p.titlebar)).show(ctx, |ui| {
        let row = ui.max_rect();
        let painter = ui.painter().clone();
        let mut tabs = vec![(RibbonTab::Home, "Start"), (RibbonTab::Insert, "Einfügen"), (RibbonTab::Draw, "Zeichnen"), (RibbonTab::View, "Ansicht")];
        if app.math.is_some() || app.tab == RibbonTab::Math {
            tabs.push((RibbonTab::Math, "Formel"));
        }
        match app.context_tab() {
            Some(t) if t == RibbonTab::Picture => tabs.push((t, "Bild")),
            _ => tabs.push((RibbonTab::Table, "Tabelle")),
        }
        tabs.insert(0, (RibbonTab::File, "Datei"));
        let mut x = row.left() + 19.0;
        let font = FontId::proportional(13.0);
        for (tab, label) in tabs {
            let label = crate::lang::tr(label);
            let active = app.tab == tab && !app.lib.settings.ribbon_folded;
            let f = if active { mac::semibold(13.0) } else { font.clone() };
            let g = painter.layout_no_wrap(label.clone(), f.clone(), Color32::WHITE);
            let r = Rect::from_min_size(pos2(x - 6.0, row.top()), vec2(g.size().x + 12.0, TABS_H));
            let resp = ui.interact(r, Id::new(("c_tab", label.clone())), Sense::click());
            let a = mac::anim(ctx, resp.id.with("act"), active, 0.18);
            let col = mac::mix_col(if resp.hovered() { p.label } else { p.secondary_tab() }, p.label, a);
            // Beim Überfahren blendet der Text weich zur fetten Schrift über.
            let hv = mac::anim(ctx, resp.id.with("hover"), resp.hovered() && !active, 0.12);
            if hv > 0.0 {
                painter.text(pos2(x, row.top() + 14.0), Align2::LEFT_CENTER, &label, f.clone(), col.gamma_multiply(1.0 - hv));
                painter.text(pos2(x, row.top() + 14.0), Align2::LEFT_CENTER, &label, mac::semibold(13.0), col.gamma_multiply(hv));
            } else {
                painter.text(pos2(x, row.top() + 14.0), Align2::LEFT_CENTER, &label, f.clone(), col);
            }
            if a > 0.0 {
                let w = g.size().x * a;
                painter.rect_filled(Rect::from_center_size(pos2(x + g.size().x / 2.0, row.top() + 23.5), vec2(w, 3.0)), 1.5, p.label.gamma_multiply(a));
            }
            if resp.clicked() {
                if app.tab == tab && !app.lib.settings.ribbon_folded {
                    app.lib.settings.ribbon_folded = true;
                } else {
                    app.tab = tab;
                    app.tab_switched = ctx.input(|i| i.time);
                    app.lib.settings.ribbon_folded = false;
                    app.full_page = false;
                }
            }
            x += g.size().x + 24.5;
        }
    });

    // ---- Menüband
    let show = !app.full_page && !app.lib.settings.ribbon_folded;
    egui::TopBottomPanel::top("c_ribbon")
        .show_separator_line(false)
        .frame(egui::Frame::none().fill(p.titlebar).inner_margin(Margin { left: 8.0, right: 8.0, top: 4.0, bottom: 3.0 }))
        .show_animated(ctx, show, |ui| {
            let t = ((ctx.input(|i| i.time) - app.tab_switched) as f32 / mac::dur(0.2).max(0.001)).clamp(0.0, 1.0);
            if t < 1.0 {
                ctx.request_repaint();
            }
            ui.multiply_opacity(0.2 + 0.8 * mac::ease_out(t));
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), RIBBON_H), Sense::hover());
            ui.painter().rect_filled(rect, 14.0, p.ribbon);
            let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
            inner.set_clip_rect(rect);
            crate::classic_ribbon::content(app, &mut inner, rect);
        });
    if !show && !app.full_page {
        // eingeklappt: nur ein dünner Abstand
        egui::TopBottomPanel::top("c_ribbon_gap").exact_height(3.0).show_separator_line(false).frame(egui::Frame::none().fill(p.titlebar)).show(ctx, |_| {});
    }
    // Ein Klick ins Band oder in die Kopfzeilen lässt Caret und Markierung stehen (Ausschneiden, Formatieren …).
    let scr = ctx.screen_rect();
    app.ribbon_rect = Rect::from_min_max(scr.min, pos2(scr.right(), ctx.available_rect().top()));
}

/// Navigation links: Symbolleiste, Abschnitte, Seiten.
pub fn nav(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    let open = !app.full_page;
    egui::SidePanel::left("c_rail").exact_width(RAIL_W).resizable(false).show_separator_line(false).frame(egui::Frame::none().fill(p.rail)).show_animated(ctx, open, |ui| rail(app, ui));
    let open_nav = open && !app.nav_hidden;
    let w0 = if app.lib.settings.classic_nav_w >= 200.0 { app.lib.settings.classic_nav_w } else { SECTIONS_W + PAGES_W };
    egui::SidePanel::left("c_nav")
        .exact_width(w0.clamp(220.0, 760.0))
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::none().fill(p.sections))
        .show_animated(ctx, open_nav, |ui| nav_body(app, ctx, ui));
}

fn rail(app: &mut App, ui: &mut Ui) {
    let p = mac::pal();
    let area = ui.max_rect();
    let painter = ui.painter().clone();
    let items = [("rail.toggle", "Navigation ein-/ausblenden"), ("search", "Suchen"), ("clock", "Zuletzt bearbeitet"), ("notebook", "Notizbücher")];
    for (i, (name, tip)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(area.left(), area.top() + 2.0 + i as f32 * 44.0), vec2(RAIL_W, 44.0));
        let resp = ui.interact(r, Id::new(("c_rail", i)), Sense::click());
        let on = match i {
            2 => app.right == RightPanel::Recent,
            3 => !app.nav_hidden,
            1 => app.right == RightPanel::Search,
            _ => false,
        };
        let a = mac::anim(ui.ctx(), resp.id.with("on"), on, 0.18);
        if resp.hovered() {
            painter.rect_filled(r.shrink2(vec2(4.0, 3.0)), 6.0, p.hover);
        }
        if a > 0.0 {
            painter.rect_filled(Rect::from_min_size(pos2(r.left(), r.top() + 4.0), vec2(3.0, r.height() - 8.0)), 1.5, p.action.gamma_multiply(a));
        }
        if *name == "notebook" {
            glyph_color(&painter, r.center(), name, 20.0, Color32::from_rgb(0xA5, 0x6B, 0xDC));
        } else {
            glyph(&painter, r.center(), name, 20.0, if on || resp.hovered() { p.label } else { p.secondary.gamma_multiply(1.15) });
        }
        if resp.on_hover_text(crate::lang::tr(tip)).clicked() {
            match i {
                0 => app.nav_hidden = !app.nav_hidden,
                1 => {
                    app.right = RightPanel::Search;
                    app.focus_search = true;
                }
                2 => app.right = if on { RightPanel::None } else { RightPanel::Recent },
                _ => app.nav_hidden = false,
            }
        }
    }
    // Weitere Fenster des Standard-Aufbaus (Aufgaben, Tags, Favoriten, Papierkorb), dezent unten.
    let extras = [("task", "Aufgaben", RightPanel::Tasks), ("tag", "Tags", RightPanel::Tags), ("star", "Favoriten", RightPanel::Favorites), ("trash", "Papierkorb", RightPanel::Trash)];
    let top = area.bottom() - 52.0 - extras.len() as f32 * 38.0;
    if top > area.top() + 4.0 * 44.0 + 20.0 {
        painter.hline((area.left() + 12.0)..=(area.right() - 12.0), top - 6.0, Stroke::new(1.0_f32, divider()));
        for (i, (name, tip, pane)) in extras.iter().enumerate() {
            let r = Rect::from_min_size(pos2(area.left(), top + i as f32 * 38.0), vec2(RAIL_W, 38.0));
            let resp = ui.interact(r, Id::new(("c_rail_x", i)), Sense::click());
            let on = app.right == *pane;
            if resp.hovered() {
                painter.rect_filled(r.shrink2(vec2(4.0, 2.0)), 6.0, p.hover);
            }
            if on {
                painter.rect_filled(Rect::from_min_size(pos2(r.left(), r.top() + 4.0), vec2(3.0, r.height() - 8.0)), 1.5, p.action);
            }
            crate::classic_icons::paint(&painter, name, r.center(), 17.0, !(on || resp.hovered()));
            let tip = if *pane == RightPanel::Trash && !app.lib.trash.is_empty() { format!("{} ({})", crate::lang::tr(tip), app.lib.trash.len()) } else { crate::lang::tr(tip) };
            if resp.on_hover_text(tip).clicked() {
                app.right = if on { RightPanel::None } else { *pane };
            }
        }
    }
    // Konto: Kreis mit Anfangsbuchstaben, öffnet die Einstellungen
    let c0 = pos2(area.left() + 25.0, area.bottom() - 22.0);
    let r = Rect::from_center_size(c0, vec2(35.0, 35.0));
    let resp = ui.interact(r, Id::new("c_avatar"), Sense::click());
    let hov = mac::anim(ui.ctx(), resp.id.with("hover"), resp.hovered(), 0.15);
    let down = mac::anim(ui.ctx(), resp.id.with("down"), resp.is_pointer_button_down_on(), 0.08);
    let base = Color32::from_rgb(0x97, 0x31, 0x31);
    let fill = mac::mix_col(mac::mix_col(base, Color32::WHITE, 0.16 * hov), Color32::BLACK, 0.2 * down);
    painter.circle_filled(c0, 17.5 - 1.0 * down, fill);
    if hov > 0.0 {
        painter.circle_stroke(c0, 17.5 - 1.0 * down, Stroke::new(1.5_f32, Color32::WHITE.gamma_multiply(0.35 * hov)));
    }
    glyph(&painter, c0, "gear", 20.0 - 1.5 * down, Color32::WHITE);
    if resp.on_hover_text(crate::lang::tr("Einstellungen")).clicked() {
        app.show_prefs = true;
    }
}

fn nav_body(app: &mut App, ctx: &egui::Context, ui: &mut Ui) {
    let p = mac::pal();
    let area = ui.max_rect();
    let painter = ui.painter().clone();
    let line = Stroke::new(1.0_f32, divider());
    let head = Rect::from_min_size(area.min, vec2(area.width(), HEAD_H));
    let bottom = Rect::from_min_max(pos2(area.left(), area.bottom() - BOTTOM_H), area.max);
    let body = Rect::from_min_max(pos2(area.left(), head.bottom()), pos2(area.right(), bottom.top()));
    let sec_w = {
        let w = app.lib.settings.classic_sections_w;
        (if w >= 80.0 { w } else { SECTIONS_W }).clamp(80.0, (area.width() - 100.0).max(80.0))
    };
    let split = area.left() + sec_w;
    {
        // rechter Rand: Breite der ganzen Navigation ziehen
        let grip = Rect::from_min_max(pos2(area.right() - 4.0, area.top()), pos2(area.right() + 3.0, area.bottom()));
        let gr = ui.interact(grip, Id::new("c_nav_grip"), Sense::click_and_drag());
        if gr.hovered() || gr.dragged() {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if gr.dragged() {
            if let Some(pt) = ctx.pointer_interact_pos() {
                app.lib.settings.classic_nav_w = (pt.x - area.left()).clamp(220.0, 760.0).round();
            }
        }
        if gr.double_clicked() {
            app.lib.settings.classic_nav_w = 0.0;
        }
    }
    painter.rect_filled(Rect::from_min_max(pos2(split, head.bottom()), area.max), 0.0, p.pages);
    painter.hline(area.x_range(), head.bottom() - 0.5, line);
    painter.hline(area.x_range(), bottom.top() - 0.5, line);
    painter.vline(split, body.y_range(), line);
    painter.vline(split, bottom.y_range(), line);
    {
        let grip = Rect::from_min_max(pos2(split - 3.0, head.bottom()), pos2(split + 3.0, area.bottom()));
        let gr = ui.interact(grip, Id::new("c_split"), Sense::click_and_drag());
        if gr.hovered() || gr.dragged() {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if gr.dragged() {
            if let Some(pt) = ctx.pointer_interact_pos() {
                app.lib.settings.classic_sections_w = (pt.x - area.left()).clamp(80.0, (area.width() - 100.0).max(80.0)).round();
            }
        }
        if gr.double_clicked() {
            app.lib.settings.classic_sections_w = 0.0;
        }
    }

    // ---- Kopf: Notizbuch, Navigation ausblenden, Sortieren
    let nb_name = app.lib.notebooks.get(app.nb).map(|n| n.name.clone()).unwrap_or_default();
    let ncol = app.lib.notebooks.get(app.nb).map(|n| n.color).unwrap_or(9);
    let hr = Rect::from_min_size(head.min, vec2((area.width() - 90.0).max(60.0), HEAD_H));
    let hresp = ui.interact(hr, Id::new("c_nbhead"), Sense::click());
    glyph_color(&painter, pos2(head.left() + 18.0, head.center().y - 0.5), "notebook", 18.0, mac::mix_col(c(NAV_COLORS[ncol % 16]), Color32::WHITE, 0.45));
    let cur_nb_id = app.lib.notebooks.get(app.nb).map(|n| n.id).unwrap_or(0);
    let renaming = app.renaming == Some(crate::app::RenameTarget::Notebook(cur_nb_id));
    if renaming {
        let tr = Rect::from_min_size(pos2(head.left() + 30.0, head.top() + 8.0), vec2((area.width() - 120.0).max(60.0), HEAD_H - 16.0));
        if let Some(ok) = crate::panels::rename_field_at(app, ui, tr) {
            if ok && !app.rename_buf.trim().is_empty() {
                if let Some(n) = app.lib.notebooks.get_mut(app.nb) {
                    n.name = app.rename_buf.trim().to_string();
                }
            }
            app.renaming = None;
        }
    } else {
        painter.text(pos2(head.left() + 33.0, head.center().y - 0.5), Align2::LEFT_CENTER, &nb_name, mac::semibold(13.0), p.label);
    }
    {
        let pop = Id::new("c_nb_popup");
        if hresp.clicked() && !renaming {
            ui.memory_mut(|m| m.toggle_popup(pop));
        }
        let list: Vec<(u64, String)> = app.lib.notebooks.iter().filter(|n| !n.archived || app.show_archived).map(|n| (n.id, n.name.clone())).collect();
        let cur = app.lib.notebooks.get(app.nb).map(|n| n.id);
        let mut pick = None;
        let mut new_nb = false;
        egui::popup::popup_below_widget(ui, pop, &hresp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(200.0);
            for (id, name) in &list {
                let resp = ui.selectable_label(Some(*id) == cur, name);
                if resp.clicked() {
                    pick = Some(*id);
                }
                if resp.secondary_clicked() {
                    if let Some(ni) = app.lib.notebooks.iter().position(|n| n.id == *id) {
                        ctx.data_mut(|d| d.insert_temp(Id::new("c_nb_ctx"), ni));
                    }
                }
            }
            ui.separator();
            if ui.button(crate::lang::tr("Neues Notizbuch")).clicked() {
                new_nb = true;
                ui.memory_mut(|m| m.close_popup());
            }
            let archived = app.lib.notebooks.iter().filter(|n| n.archived).count();
            if archived > 0 {
                let label = if app.show_archived { crate::lang::tr("Archiv ausblenden") } else { format!("{} ({archived})", crate::lang::tr("Archiv")) };
                if ui.button(label).clicked() {
                    app.show_archived = !app.show_archived;
                }
            }
            if let Some(n) = app.lib.notebooks.get(app.nb) {
                ui.label(egui::RichText::new(crate::lang::tr("Rechtsklick auf ein Notizbuch: weitere Befehle")).size(10.0).color(mac::pal().tertiary));
                let _ = n;
            }
        });
        if let Some(id) = pick {
            app.pending_cmd = Some(crate::commands::Cmd::OpenNotebook(id));
        }
        if new_nb {
            app.add_notebook();
        }
        if let Some(ni) = ctx.data_mut(|d| d.remove_temp::<usize>(Id::new("c_nb_ctx"))) {
            crate::panels::notebook_popup(app, ni);
        }
    }
    for (k, (name, tip, x)) in [("sort", "Seiten sortieren", -32.0f32)].iter().enumerate() {
        let r = Rect::from_center_size(pos2(head.right() + x, head.center().y - 0.5), vec2(30.0, 30.0));
        let resp = ui.interact(r, Id::new(("c_headbtn", k)), Sense::click());
        if resp.hovered() {
            painter.rect_filled(r, 5.0, p.hover);
        }
        glyph(&painter, r.center(), name, 20.0, if resp.hovered() { p.label } else { p.label.gamma_multiply(0.85) });
        let resp = resp.on_hover_text(crate::lang::tr(tip));
        if k == 0 {
            let pop = ui.make_persistent_id("c_sort_popup");
            if resp.clicked() {
                ui.memory_mut(|m| m.toggle_popup(pop));
            }
            egui::popup::popup_below_widget(ui, pop, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                ui.set_min_width(190.0);
                for (s, name) in [(crate::model::PageSort::Manual, "Eigene Reihenfolge"), (crate::model::PageSort::Title, "Titel"), (crate::model::PageSort::Created, "Erstellungsdatum"), (crate::model::PageSort::Modified, "Änderungsdatum")] {
                    if ui.selectable_label(app.lib.settings.page_sort == s, crate::lang::tr(name)).clicked() {
                        app.lib.settings.page_sort = s;
                        ui.memory_mut(|m| m.close_popup());
                    }
                }
            });
        }
    }

    // ---- Abschnittsspalte
    let sec_rect = Rect::from_min_max(body.min, pos2(split, body.bottom()));
    let mut sui = ui.new_child(egui::UiBuilder::new().max_rect(sec_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    sui.set_clip_rect(sec_rect);
    sections(app, ctx, &mut sui);
    notebook_tray(app, ctx, sec_rect);
    // ---- Seitenspalte
    let pg_rect = Rect::from_min_max(pos2(split + 1.0, body.top()), body.max);
    let mut pui = ui.new_child(egui::UiBuilder::new().max_rect(pg_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    pui.set_clip_rect(pg_rect);
    crate::panels::page_body(app, ctx, &mut pui);

    // ---- Fußzeile
    for (k, (label, rect)) in [("Abschnitt hinzufügen", Rect::from_min_max(bottom.min, pos2(split, bottom.max.y))), ("Seite hinzufügen", Rect::from_min_max(pos2(split, bottom.min.y), bottom.max))].into_iter().enumerate() {
        let resp = ui.interact(rect, Id::new(("c_add", k)), Sense::click());
        if resp.hovered() {
            painter.rect_filled(rect, 0.0, p.hover);
        }
        let font = mac::semibold(13.0);
        let label = crate::lang::tr(label);
        let shown = fit(&painter, &label, &font, rect.width() - 16.0);
        painter.text(pos2(rect.center().x, rect.center().y + 0.5), Align2::CENTER_CENTER, shown, font, p.action);
        if resp.clicked() {
            if k == 0 {
                app.add_section();
            } else {
                app.add_page(0, "");
            }
        }
    }
}

fn sections(app: &mut App, ctx: &egui::Context, ui: &mut Ui) {
    use crate::app::RenameTarget;
    let p = mac::pal();
    let ni = app.nb;
    if ni >= app.lib.notebooks.len() {
        return;
    }
    egui::ScrollArea::vertical().id_salt("c_sections").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let nb_id = app.lib.notebooks[ni].id;
        let mut nav: Option<usize> = None;
        let mut popup: Option<usize> = None;
        let mut rename: Option<(u64, String)> = None;
        let mut rows: Vec<(u64, usize, Rect)> = vec![];
        let mut dropped: Option<(u64, egui::Pos2)> = None;
        let count = app.lib.notebooks[ni].sections.len();
        let mut prev_grp = String::new();
        let mut hidden_grp = false;
        for si in 0..count {
            let (sid, name, col) = {
                let s = &app.lib.notebooks[ni].sections[si];
                (s.id, s.name.clone(), s.color)
            };
            let grp = app.lib.secmeta.get(&sid).map(|m| m.group.clone()).unwrap_or_default();
            if grp != prev_grp {
                hidden_grp = false;
                if !grp.is_empty() {
                    let gid = Id::new(("c_grp", nb_id, grp.clone()));
                    let open = ctx.data(|d| d.get_temp::<bool>(gid)).unwrap_or(true);
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 0.0, p.hover);
                    }
                    let a = mac::anim(ctx, gid.with("a"), open, 0.2);
                    mac::chevron(ui.painter(), pos2(r.left() + 16.0, r.center().y), a, p.secondary);
                    ui.painter().text(pos2(r.left() + 33.0, r.center().y), Align2::LEFT_CENTER, &grp, mac::font(13.0), p.label);
                    if resp.clicked() {
                        ctx.data_mut(|d| d.insert_temp(gid, !open));
                    }
                    hidden_grp = !open;
                }
                prev_grp = grp.clone();
            }
            if hidden_grp && !grp.is_empty() && !(ni == app.nb && si == app.sec) {
                continue;
            }
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
            rows.push((sid, si, r));
            if resp.drag_started() || (resp.dragged() && resp.drag_delta().length() > 0.0) {
                app.list_drag = Some((true, sid));
            }
            if resp.drag_stopped() {
                if let Some(pp) = ctx.pointer_latest_pos() {
                    dropped = Some((sid, pp));
                }
            }
            let on = ni == app.nb && si == app.sec;
            if on {
                ui.painter().rect_filled(r, 0.0, p.sections_sel);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, 0.0, p.hover);
            }
            let mx = r.left() + if grp.is_empty() { 12.0 } else { 24.0 };
            section_tab(ui.painter(), pos2(mx, r.center().y - 13.0), c(NAV_COLORS[col % 16]));
            let tx = r.left() + if grp.is_empty() { 33.0 } else { 45.0 };
            let locked = app.protected(sid);
            if app.renaming == Some(RenameTarget::Section(sid)) {
                let tr = Rect::from_min_max(pos2(tx - 4.0, r.top()), r.max);
                if let Some(ok) = crate::panels::rename_field_at(app, ui, tr.shrink2(vec2(0.0, 5.0))) {
                    if ok && !app.rename_buf.trim().is_empty() {
                        app.lib.notebooks[ni].sections[si].name = app.rename_buf.trim().to_string();
                    }
                    app.renaming = None;
                }
            } else {
                let shown = if locked && app.lib.settings.hide_locked_names && app.is_locked(sid) { crate::lang::tr("Geschützter Abschnitt") } else { name.clone() };
                let font = mac::font(13.0);
                let fitted = fit(ui.painter(), &shown, &font, r.right() - tx - 10.0);
                let rr = ui.painter().text(pos2(tx, r.center().y), Align2::LEFT_CENTER, fitted, font, p.label);
                if locked {
                    ui.painter().text(pos2(rr.right() + 6.0, r.center().y), Align2::LEFT_CENTER, if app.is_locked(sid) { "🔒" } else { "🔓" }, mac::font(10.0), p.secondary);
                }
            }
            if resp.clicked() {
                app.list_focus = crate::structure::ListFocus::Section;
                nav = Some(si);
            }
            if resp.double_clicked() {
                rename = Some((sid, name.clone()));
            }
            if resp.secondary_clicked() {
                popup = Some(si);
            }
        }
        // Ziehen: Einfügemarke an der Zielzeile; losgelassen verschiebt der Befehl den Abschnitt.
        if let (Some((true, drag_id)), Some(pp)) = (app.list_drag, ctx.pointer_latest_pos()) {
            if let Some(t) = rows.iter().find(|x| x.2.contains(pp) && x.0 != drag_id).map(|x| x.2) {
                ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("c_sec_drop"))).line_segment([pos2(t.left() + 6.0, t.top()), pos2(t.right() - 6.0, t.top())], Stroke::new(2.0_f32, p.action));
            }
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            ctx.request_repaint();
        }
        if let Some((id, pp)) = dropped {
            let others: Vec<(u64, Rect)> = ctx.data(|d| d.get_temp::<Vec<(u64, Rect)>>(Id::new("c_nb_tray"))).unwrap_or_default();
            if let Some(x) = others.iter().find(|x| x.1.contains(pp)) {
                let at = app.lib.notebooks.iter().find(|n| n.id == x.0).map_or(0, |n| n.sections.len());
                app.pending_cmd = Some(crate::commands::Cmd::SectionDrop(id, x.0, at));
            } else if let Some(x) = rows.iter().find(|x| x.2.contains(pp)) {
                app.pending_cmd = Some(crate::commands::Cmd::SectionDrop(id, nb_id, x.1));
            }
            app.list_drag = None;
        } else if !ctx.input(|i| i.pointer.any_down()) && matches!(app.list_drag, Some((true, _))) {
            app.list_drag = None;
        }
        if let Some(si) = nav {
            let page = if si == app.sec { app.page } else { 0 };
            app.go(ni, si, page);
        }
        if let Some((sid, name)) = rename {
            app.renaming = Some(RenameTarget::Section(sid));
            app.rename_buf = name;
        }
        if let Some(si) = popup {
            crate::panels::section_popup(app, ni, si);
        }
    });
}

/// Farbige Abschnittsmarke: links gerundet, rechts mit kleiner Einkerbung (8 × 26).
pub fn section_tab(painter: &Painter, top_left: egui::Pos2, col: Color32) {
    let r = Rect::from_min_size(top_left, vec2(8.0, 26.0));
    painter.rect_filled(r, egui::Rounding { nw: 4.0, sw: 4.0, ne: 1.0, se: 1.0 }, col);
    // Einkerbung rechts unten
    let bg = mac::pal().sections;
    painter.rect_filled(Rect::from_min_size(pos2(r.right() - 2.5, r.bottom() - 5.0), vec2(2.5, 3.0)), 0.0, bg);
}

// ====================================================================== Symbole (selbst gezeichnet)

pub fn glyph(painter: &Painter, c: egui::Pos2, name: &str, size: f32, color: Color32) {
    glyph_color(painter, c, name, size, color)
}

/// Einfarbige oder zweifarbige Linienzeichen; `size` ist die Kantenlänge in Punkten.
pub fn glyph_color(painter: &Painter, c: egui::Pos2, name: &str, size: f32, color: Color32) {
    let u = size / 20.0;
    let s = Stroke::new((1.25 * u).max(1.0), color);
    let l = |a: (f32, f32), b: (f32, f32)| painter.line_segment([c + vec2(a.0 * u, a.1 * u), c + vec2(b.0 * u, b.1 * u)], s);
    match name {
        "undo" | "redo" => {
            let k = if name == "undo" { 1.0 } else { -1.0 };
            let mut pts = vec![];
            for i in 0..=14 {
                let a = (-0.6 + i as f32 / 14.0 * 3.3) as f32;
                pts.push(c + vec2(k * (a.cos() * 6.0) * u, (-a.sin() * 5.0 + 1.0) * u));
            }
            painter.add(egui::Shape::line(pts, s));
            l((k * -6.0, -3.5), (k * -6.0, 0.5));
            l((k * -6.0, 0.5), (k * -2.0, 0.5));
        }
        "more" => {
            for dx in [-6.0f32, 0.0, 6.0] {
                painter.circle_filled(c + vec2(dx * u, 0.0), 1.4 * u.max(0.8), color);
            }
        }
        "chev" => {
            l((-4.0, -2.0), (0.0, 2.0));
            l((0.0, 2.0), (4.0, -2.0));
        }
        "share" => {
            painter.rect_stroke(Rect::from_center_size(c + vec2(0.0, 1.5 * u), vec2(11.0 * u, 10.0 * u)), 2.5 * u, s);
            l((0.0, -1.0), (5.0, -6.0));
            l((1.5, -6.0), (5.0, -6.0));
            l((5.0, -6.0), (5.0, -2.5));
        }
        "bulb" => {
            painter.circle_stroke(c + vec2(0.0, -1.5 * u), 5.0 * u, s);
            l((-2.5, 5.0), (2.5, 5.0));
            l((-1.5, 7.0), (1.5, 7.0));
            l((-2.5, 3.5), (-2.5, 5.0));
            l((2.5, 3.5), (2.5, 5.0));
        }
        "rail.toggle" => {
            let r = Rect::from_center_size(c, vec2(15.0 * u, 12.0 * u));
            painter.rect_stroke(r, 2.5 * u, s);
            painter.vline(r.left() + 10.0 * u, r.y_range(), s);
            l((-5.5, 0.0), (1.0, 0.0));
            l((-2.0, -3.0), (1.0, 0.0));
            l((-2.0, 3.0), (1.0, 0.0));
        }
        "panel.collapse" => {
            let r = Rect::from_center_size(c, vec2(15.0 * u, 12.0 * u));
            painter.rect_stroke(r, 2.5 * u, s);
            painter.vline(r.left() + 5.0 * u, r.y_range(), s);
            l((5.0, 0.0), (-1.0, 0.0));
            l((2.0, -3.0), (-1.0, 0.0));
            l((2.0, 3.0), (-1.0, 0.0));
        }
        "gear" => {
            painter.circle_stroke(c, 5.2 * u, s);
            painter.circle_stroke(c, 2.1 * u, s);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                painter.line_segment([c + d * 5.2 * u, c + d * 8.2 * u], Stroke::new((2.4 * u).max(1.5), color));
            }
        }
        "back" => {
            l((3.0, -6.0), (-3.0, 0.0));
            l((-3.0, 0.0), (3.0, 6.0));
        }
        "fwd" => {
            l((-3.0, -6.0), (3.0, 0.0));
            l((3.0, 0.0), (-3.0, 6.0));
        }
        "sort" => {
            l((-6.0, -6.0), (-6.0, 6.0));
            l((-6.0, 6.0), (-9.0 + 1.5, 3.0));
            l((-6.0, 6.0), (-3.0, 3.0));
            l((-1.0, -6.0), (8.0, -6.0));
            l((-1.0, -2.0), (6.0, -2.0));
            l((-1.0, 2.0), (4.0, 2.0));
            l((-1.0, 6.0), (2.0, 6.0));
        }
        "search" => {
            let col = Color32::from_rgb(0xE5, 0x5C, 0x8A);
            let st = Stroke::new(2.0 * u, col);
            painter.circle_stroke(c + vec2(-1.5 * u, -1.5 * u), 6.0 * u, st);
            painter.line_segment([c + vec2(2.8 * u, 2.8 * u), c + vec2(7.5 * u, 7.5 * u)], Stroke::new(2.0 * u, Color32::from_rgb(0xF0, 0x9A, 0x4A)));
        }
        "clock" => {
            painter.circle_stroke(c, 8.5 * u, s);
            l((0.0, -4.5), (0.0, 0.0));
            l((0.0, 0.0), (3.5, 0.0));
        }
        "notebook" => {
            let r = Rect::from_center_size(c, vec2(14.0 * u, 18.0 * u));
            painter.rect_filled(r, 3.0 * u, color);
            let dark = Color32::from_black_alpha(70);
            painter.rect_filled(Rect::from_min_size(r.min + vec2(2.5 * u, 3.0 * u), vec2(7.0 * u, 2.2 * u)), 1.0 * u, Color32::from_white_alpha(170));
            for i in 0..3 {
                painter.circle_filled(pos2(r.right() + 0.5 * u, r.top() + (4.0 + i as f32 * 5.0) * u), 1.1 * u, dark);
            }
        }
        _ => {}
    }
}

impl crate::mac::Pal {
    /// Füllung des Freigeben-Knopfs (Akzent).
    pub fn action_fill(&self) -> Color32 {
        self.accent
    }
    /// Farbe der nicht gewählten Reiter.
    pub fn secondary_tab(&self) -> Color32 {
        mac::mix_col(self.label, self.secondary, 0.35)
    }
}


/// Dezente Statusanzeige unten rechts auf der Seite (ersetzt die Statusleiste des Standard-Aufbaus):
/// Meldungen, Speicherfehler, Update, Tabellensumme; bei Mausnähe zusätzlich Wörter, Zoom und Speicherstand.
pub fn status_pill(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    let now = ctx.input(|i| i.time);
    if app.status != app.status_since.0 {
        app.status_since = (app.status.clone(), now);
    }
    let age = (now - app.status_since.1) as f32;
    let msg_alpha = if app.status.is_empty() { 0.0 } else if mac::reduce_motion() { (age < 5.0) as i32 as f32 } else { 1.0 - ((age - 4.0) / 0.8).clamp(0.0, 1.0) };
    let screen = ctx.screen_rect();
    let corner = Rect::from_min_max(pos2(screen.right() - 340.0, screen.bottom() - 56.0), screen.max);
    let near = ctx.input(|i| i.pointer.hover_pos().map_or(false, |q| corner.contains(q)));
    let hv = mac::anim(ctx, Id::new("c_pill_hover"), near, 0.15);
    let update = app.updater.available().map(|r| r.version.clone());
    let sel_sum = app.cur_page().and_then(|pg| {
        let (cid, r0, c0, r1, c1) = app.cell_sel?;
        match &pg.items.iter().find(|c| c.id == cid)?.body {
            crate::model::Body::Table { cells, .. } => crate::sheet::selection_summary(cells, r0, c0, r1, c1),
            _ => None,
        }
    });
    let pending = app.last_change > app.last_save;
    let always = msg_alpha > 0.0 || app.save_failed || update.is_some() || sel_sum.is_some();
    if !always && hv <= 0.0 {
        return;
    }
    if msg_alpha > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(if age > 3.9 || age < 0.3 { 16 } else { 500 }));
    }
    egui::Area::new(Id::new("c_status_pill")).order(egui::Order::Foreground).anchor(Align2::RIGHT_BOTTOM, vec2(-14.0, -12.0)).show(ctx, |ui| {
        egui::Frame::none().fill(p.ribbon.gamma_multiply(0.96)).rounding(14.0).stroke(Stroke::new(1.0_f32, p.separator)).inner_margin(egui::Margin::symmetric(12.0, 5.0)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let small = mac::font(11.5);
                if msg_alpha > 0.0 {
                    ui.label(egui::RichText::new(&app.status).font(small.clone()).color(p.label.gamma_multiply(msg_alpha)));
                }
                if app.save_failed {
                    ui.label(egui::RichText::new(crate::lang::tr("Nicht gespeichert")).font(small.clone()).color(Color32::from_rgb(0xE5, 0x48, 0x3A)));
                }
                if let Some(v) = &update {
                    if ui.add(egui::Label::new(egui::RichText::new(format!("{} {v}", crate::lang::tr("Update"))).font(small.clone()).color(p.action)).sense(Sense::click())).on_hover_text("Neue Version verfügbar").clicked() {
                        app.updater.dialog = true;
                    }
                }
                if let Some(s) = &sel_sum {
                    ui.label(egui::RichText::new(s).font(small.clone()).color(p.secondary));
                }
                if hv > 0.0 {
                    if let Some(pg) = app.cur_page() {
                        let n = crate::typing::count(pg);
                        if n.words > 0 {
                            ui.label(egui::RichText::new(if n.words == 1 { "1 Wort".to_string() } else { format!("{} Wörter", n.words) }).font(small.clone()).color(p.tertiary)).on_hover_text(format!("{} Zeichen, {} ohne Leerzeichen\nLesezeit etwa {} Min.", n.chars, n.chars_without_space, n.minutes()));
                        }
                    }
                    if !app.read_only && !app.save_failed {
                        ui.label(egui::RichText::new(crate::lang::tr(if pending { "Speichert …" } else { "Gespeichert" })).font(small.clone()).color(p.tertiary));
                    }
                    if ui.add(egui::Label::new(egui::RichText::new("−").font(mac::font(14.0)).color(p.secondary)).sense(Sense::click())).on_hover_text("Verkleinern").clicked() {
                        app.zoom = (app.zoom - 0.1).max(0.25);
                    }
                    if ui.add(egui::Label::new(egui::RichText::new(format!("{:.0} %", app.zoom * 100.0)).font(small.clone()).color(p.secondary)).sense(Sense::click())).on_hover_text("Originalgröße").clicked() {
                        app.zoom = 1.0;
                    }
                    if ui.add(egui::Label::new(egui::RichText::new("+").font(mac::font(14.0)).color(p.secondary)).sense(Sense::click())).on_hover_text("Vergrößern (⌘ + Mausrad)").clicked() {
                        app.zoom = (app.zoom + 0.1).min(4.0);
                    }
                }
            });
        });
    });
}


/// Beim Ziehen eines Abschnitts: die anderen Notizbücher als Ablageziele unten in der Abschnittsspalte.
fn notebook_tray(app: &mut App, ctx: &egui::Context, col: Rect) {
    let tray_id = Id::new("c_nb_tray");
    let Some((true, _)) = app.list_drag else {
        ctx.data_mut(|d| d.remove_temp::<Vec<(u64, Rect)>>(tray_id));
        return;
    };
    let p = mac::pal();
    let pp = ctx.pointer_latest_pos();
    let others: Vec<(u64, String, usize)> = app.lib.notebooks.iter().enumerate().filter(|(i, n)| *i != app.nb && !n.archived).map(|(i, n)| (n.id, n.name.clone(), n.color)).collect();
    let _ = others.len();
    let mut targets = vec![];
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("c_nb_tray_paint")));
    let rows = others.len().min(6);
    let h = 30.0;
    let top = col.bottom() - 8.0 - rows as f32 * h - 22.0;
    let panel = Rect::from_min_max(pos2(col.left() + 6.0, top), pos2(col.right() - 6.0, col.bottom() - 6.0));
    if rows == 0 {
        return;
    }
    painter.rect_filled(panel, 10.0, p.ribbon);
    painter.rect_stroke(panel, 10.0, Stroke::new(1.0_f32, p.separator));
    painter.text(pos2(panel.left() + 10.0, panel.top() + 12.0), Align2::LEFT_CENTER, crate::lang::tr("Verschieben nach"), mac::font(11.0), p.secondary);
    for (i, (id, name, col_i)) in others.into_iter().take(rows).enumerate() {
        let r = Rect::from_min_size(pos2(panel.left() + 4.0, panel.top() + 22.0 + i as f32 * h), vec2(panel.width() - 8.0, h));
        if pp.map_or(false, |q| r.contains(q)) {
            painter.rect_filled(r, 6.0, p.hover);
        }
        section_tab_at(&painter, pos2(r.left() + 8.0, r.center().y - 8.0), c(NAV_COLORS[col_i % 16]));
        let font = mac::font(13.0);
        let shown = fit(&painter, &name, &font, r.width() - 34.0);
        painter.text(pos2(r.left() + 26.0, r.center().y), Align2::LEFT_CENTER, shown, font, p.label);
        targets.push((id, r));
    }
    ctx.data_mut(|d| d.insert_temp(tray_id, targets));
}

fn section_tab_at(painter: &Painter, top_left: egui::Pos2, col: Color32) {
    painter.rect_filled(Rect::from_min_size(top_left, vec2(6.0, 16.0)), egui::Rounding { nw: 3.0, sw: 3.0, ne: 1.0, se: 1.0 }, col);
}
