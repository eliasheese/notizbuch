//! Unified toolbar with search, floating sidebar (notebooks and sections), page list, inspector panes
//! (search, tags, recycle bin), status bar and alerts – laid out and animated like a modern Mac app.

use crate::app::{date_text, time_text, page_title, search_hits, short_date, tag_hits, App, FocusReq, RenameTarget, RibbonTab, RightPanel, Scope};
use crate::canvas::paint_tag;
use crate::mac::{self, ButtonKind, Icon};
use crate::model::*;
use crate::style::{c, BASE_COLORS, COLOR_NAMES, NAV_COLORS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Id, Margin, Rect, RichText, Sense, Shape};

/// Height of the unified toolbar (the traffic lights sit in it).
pub const TOOLBAR_H: f32 = 52.0;
/// Room the traffic lights need when the sidebar is hidden.
const TRAFFIC_W: f32 = 84.0;

#[cfg(not(target_os = "macos"))]
pub fn menu_items(ui: &mut egui::Ui, items: &[crate::macos::MItem], out: &mut Option<crate::commands::Cmd>) {
    for it in items {
        match it {
            crate::macos::MItem::Sep => {
                ui.separator();
            }
            crate::macos::MItem::Label(t) => {
                ui.add_enabled(false, egui::Label::new(t.as_str()));
            }
            crate::macos::MItem::Sub(t, sub) => {
                ui.menu_button(t.as_str(), |ui| menu_items(ui, sub, out));
            }
            crate::macos::MItem::Item { title, cmd, key, mods, checked } => {
                let mut b = egui::Button::new(if *checked { format!("✓ {title}") } else { title.clone() });
                if !key.is_empty() {
                    let mut k = String::from("Strg+");
                    if mods & crate::macos::SHIFT != 0 { k.push_str("Umschalt+"); }
                    if mods & crate::macos::CTRL != 0 { k.push_str("Meta+"); }
                    if mods & crate::macos::ALT != 0 { k.push_str("Alt+"); }
                    k.push_str(&key.to_uppercase());
                    b = b.shortcut_text(k);
                }
                if ui.add(b).clicked() {
                    *out = Some(cmd.clone());
                    ui.close_menu();
                }
            }
        }
    }
}

/// Without a system menu bar (Linux, Windows) the same menus are drawn at the top of the window.
#[cfg(not(target_os = "macos"))]
pub fn menu_bar(app: &mut App, ctx: &egui::Context) {
    use crate::macos::MItem;
    let _ = std::marker::PhantomData::<MItem>;
    let p = mac::pal();
    let mut menus = app.menus();
    let mut picked = None;
    egui::TopBottomPanel::top("linux_menu")
        .exact_height(26.0)
        .show_separator_line(true)
        .frame(egui::Frame::none().fill(p.window).inner_margin(Margin::symmetric(8.0, 2.0)))
        .show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                for (name, items) in menus.drain(..) {
                    let name = if name.is_empty() { "Notizbuch" } else { name };
                    ui.menu_button(name, |ui| menu_items(ui, &items, &mut picked));
                }
            });
        });
    if let Some(c) = picked {
        app.pending_cmd = Some(c);
    }
}

pub fn top_bar(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    let nav_open = !app.full_page && !app.nav_hidden;
    let side_t = mac::anim(ctx, Id::new("tb_nav"), nav_open, 0.32);
    egui::TopBottomPanel::top("titlebar")
        .exact_height(TOOLBAR_H)
        .show_separator_line(false)
        .frame(egui::Frame::none().fill(p.window).inner_margin(Margin { left: 8.0, right: 10.0, top: 0.0, bottom: 0.0 }))
        .show(ctx, |ui| {
            // The toolbar doubles as title bar: drag moves the window, double-click zooms it.
            let row = ui.max_rect();
            let drag = ui.interact(row, Id::new("toolbar_drag"), Sense::click_and_drag());
            if drag.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
            }
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(TRAFFIC_W * (1.0 - side_t));
                if mac::hint(mac::icon_button(ui, Icon::Sidebar, false), "Seitenleiste ein-/ausblenden (⌃⌘S)").clicked() {
                    if app.full_page {
                        app.full_page = false;
                        app.nav_hidden = false;
                    } else {
                        app.nav_hidden = !app.nav_hidden;
                    }
                }
                ui.add_space(4.0);
                for (back, icon, tip) in [(true, Icon::Back, "Zurück (⌘[)"), (false, Icon::Forward, "Vor (⌘])")] {
                    let can = app.history.can(back, |id| app.lib.find_page(id).is_some());
                    ui.add_enabled_ui(can, |ui| {
                        if mac::hint(mac::icon_button(ui, icon, false), tip).clicked() {
                            app.navigate(back);
                        }
                    });
                }
                ui.add_space(8.0);
                let mut tabs = vec![RibbonTab::File, RibbonTab::Home, RibbonTab::Insert, RibbonTab::Draw, RibbonTab::View];
                let mut labels = vec!["Datei", "Start", "Einfügen", "Zeichnen", "Ansicht"];
                if app.math.is_some() || app.tab == RibbonTab::Math {
                    tabs.push(RibbonTab::Math);
                    labels.push("Formel");
                }
                {
                    // Tabs the user hid in the settings (Start always stays).
                    let hidden = app.lib.settings.hidden_tabs.clone();
                    let mut k = 0;
                    let keep: Vec<bool> = tabs.iter().map(|_| { k += 1; k - 1 == 1 || !hidden.contains(&((k - 1) as u8)) }).collect();
                    let mut i = 0;
                    tabs.retain(|_| { i += 1; keep[i - 1] });
                    let mut i = 0;
                    labels.retain(|_| { i += 1; keep[i - 1] });
                    if !tabs.contains(&app.tab) && !matches!(app.tab, RibbonTab::Math | RibbonTab::Table | RibbonTab::Picture) {
                        app.tab = RibbonTab::Home;
                    }
                }
                let context = app.context_tab();
                let context = context.filter(|t| !app.lib.settings.hidden_tabs.contains(&if *t == RibbonTab::Table { 6 } else { 7 }));
                if let Some(t) = context {
                    tabs.push(t);
                    labels.push(if t == RibbonTab::Table { "Tabelle" } else { "Bild" });
                } else if matches!(app.tab, RibbonTab::Table | RibbonTab::Picture) {
                    app.tab = RibbonTab::Home;
                }
                let cur = tabs.iter().position(|t| *t == app.tab).or_else(|| tabs.iter().position(|t| *t == RibbonTab::Home)).unwrap_or(0);
                if let Some(i) = mac::segmented(ui, Id::new("ribbon_tabs"), &labels, if app.lib.settings.ribbon_folded { usize::MAX } else { cur }, 28.0) {
                    app.tab_dir = if i > cur { 1.0 } else { -1.0 };
                    app.tab = tabs[i];
                    app.tab_switched = ctx.input(|i| i.time);
                    app.full_page = false;
                    app.lib.settings.ribbon_folded = false;
                } else if mac::clicked_again(ui, Id::new("ribbon_tabs")) {
                    // Like a toggle: the shown tab clicked once more folds the ribbon away (and brings it back).
                    app.lib.settings.ribbon_folded = !app.lib.settings.ribbon_folded;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let icon = if app.full_page { Icon::Collapse } else { Icon::Expand };
                    if mac::hint(mac::icon_button(ui, icon, app.full_page), "Ganzseitenansicht (⌃⌘F)").clicked() {
                        app.full_page = !app.full_page;
                    }
                    ui.add_space(4.0);
                    let w = (ui.available_width() - 80.0).clamp(110.0, 230.0);
                    let sid = Id::new("toolbar_search");
                    if app.focus_search {
                        ui.memory_mut(|m| m.request_focus(sid));
                        app.focus_search = false;
                    }
                    let resp = mac::search_field(ui, &mut app.search, &crate::lang::tr("Suchen"), w, sid);
                    if resp.changed() && !app.search.is_empty() {
                        app.right = RightPanel::Search;
                    }
                    ui.add_space(6.0);
                    ui.add_enabled_ui(!app.redo.is_empty(), |ui| {
                        if mac::hint(mac::icon_button(ui, Icon::Redo, false), "Wiederholen (⇧⌘Z)").clicked() {
                            app.redo();
                        }
                    });
                    ui.add_enabled_ui(app.can_undo(), |ui| {
                        if mac::hint(mac::icon_button(ui, Icon::Undo, false), "Widerrufen (⌘Z)").clicked() {
                            app.undo();
                        }
                    });
                });
            });
        });
}

pub fn status_bar(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    let now = ctx.input(|i| i.time);
    if app.status != app.status_since.0 {
        app.status_since = (app.status.clone(), now);
    }
    egui::TopBottomPanel::bottom("status")
        .exact_height(28.0)
        .frame(egui::Frame::none().fill(p.window).inner_margin(Margin::symmetric(14.0, 0.0)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let small = mac::font(11.0);
                if let Some(sec) = app.cur_section() {
                    let nb = &app.lib.notebooks[app.nb].name;
                    ui.label(RichText::new(format!("{nb}  ›  {}", sec.name)).font(small.clone()).color(p.secondary));
                }
                // Status messages fade out after a few seconds instead of sticking around.
                let age = (now - app.status_since.1) as f32;
                let alpha = if mac::reduce_motion() { (age < 5.0) as i32 as f32 } else { 1.0 - ((age - 4.0) / 0.8).clamp(0.0, 1.0) };
                if !app.status.is_empty() && alpha > 0.0 {
                    let fade_in = mac::ease_out(age / 0.25);
                    ui.add_space(10.0);
                    ui.label(RichText::new(&app.status).font(small.clone()).color(p.label.gamma_multiply(alpha * fade_in)));
                    ctx.request_repaint_after(std::time::Duration::from_millis(if age > 3.9 || age < 0.3 { 16 } else { 500 }));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if let Some(v) = app.updater.available().map(|r| r.version.clone()) {
                        let fade = mac::anim(ctx, Id::new("update_chip"), true, 0.3);
                        let label = format!("{} {v}", crate::lang::tr("Update"));
                        if mac::tool_button(ui, RichText::new(label).font(small.clone()).color(p.accent.gamma_multiply(fade)), false).on_hover_text("Neue Version verfügbar").clicked() {
                            app.updater.dialog = true;
                        }
                        ui.add_space(10.0);
                    }
                    if mac::tool_button(ui, RichText::new("+").font(mac::font(13.0)), false).on_hover_text("Vergrößern (⌘ + Mausrad)").clicked() {
                        app.zoom = (app.zoom + 0.1).min(4.0);
                    }
                    if mac::tool_button(ui, RichText::new(format!("{:.0} %", app.zoom * 100.0)).font(small.clone()).color(p.secondary), false)
                        .on_hover_text("Originalgröße")
                        .clicked()
                    {
                        app.zoom = 1.0;
                    }
                    if mac::tool_button(ui, RichText::new("−").font(mac::font(13.0)), false).on_hover_text("Verkleinern").clicked() {
                        app.zoom = (app.zoom - 0.1).max(0.25);
                    }
                    ui.add_space(10.0);
                    if app.save_failed {
                        ui.label(RichText::new("Nicht gespeichert").font(small.clone()).color(egui::Color32::from_rgb(0xD1, 0x24, 0x2F)))
                            .on_hover_text(format!("Speichern fehlgeschlagen seit {}. Die App versucht es weiter; ab dem dritten Mal liegt eine Kopie im Ordner Notizbuch-Rettung des Systems.", app.save_failed_since.clone().unwrap_or_default()));
                        ui.add_space(14.0);
                    } else if !app.read_only {
                        let pending = app.last_change > app.last_save;
                        ui.label(RichText::new(crate::lang::tr(if pending { "Speichert …" } else { "Gespeichert" })).font(small.clone()).color(p.tertiary));
                        ui.add_space(14.0);
                    }
                    if let Some(sum) = app.cur_page().and_then(|pg| {
                        let (cid, r0, c0, r1, c1) = app.cell_sel?;
                        match &pg.items.iter().find(|c| c.id == cid)?.body {
                            Body::Table { cells, .. } => crate::sheet::selection_summary(cells, r0, c0, r1, c1),
                            _ => None,
                        }
                    }) {
                        ui.label(RichText::new(sum).font(small.clone()).color(p.secondary));
                        ui.add_space(14.0);
                    }
                    if let Some(pg) = app.cur_page() {
                        ui.label(RichText::new(format!("{} {}", crate::lang::tr("Geändert"), short_date(pg.modified.max(pg.created)))).font(small.clone()).color(p.tertiary));
                        let n = crate::typing::count(pg);
                        // Bei schmalem Fenster hat die Meldung links Vorrang.
                        if n.words > 0 && ui.available_width() > 260.0 {
                            ui.add_space(14.0);
                            let words = if n.words == 1 { "1 Wort".to_string() } else { format!("{} Wörter", n.words) };
                            ui.label(RichText::new(words).font(small).color(p.tertiary))
                                .on_hover_text(format!("{} Zeichen, {} ohne Leerzeichen\nLesezeit etwa {} Min.", n.chars, n.chars_without_space, n.minutes()));
                        }
                    }
                });
            });
        });
}

/// Inline rename field placed over a row.
fn rename_field_at(app: &mut App, ui: &mut egui::Ui, rect: Rect) -> Option<bool> {
    let r = ui.put(rect, egui::TextEdit::singleline(&mut app.rename_buf).margin(Margin::symmetric(6.0, 3.0)).desired_width(rect.width()));
    if !r.has_focus() && !r.lost_focus() {
        r.request_focus();
    }
    if r.lost_focus() {
        return Some(!ui.input(|i| i.key_pressed(egui::Key::Escape)));
    }
    None
}

fn color_items(current: usize, cmd: impl Fn(usize) -> crate::commands::Cmd) -> crate::macos::MItem {
    use crate::macos::MItem;
    let entries = COLOR_NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| MItem::Item { title: n.to_string(), cmd: cmd(i), key: "", mods: 0, checked: i == current })
        .collect();
    MItem::Sub("Farbe".into(), entries)
}

/// „Vorlage für neue Seiten“ im Menü eines Abschnitts.
fn template_items(lib: &Library, sid: u64) -> crate::macos::MItem {
    use crate::commands::Cmd;
    use crate::macos::MItem;
    let current = lib.secmeta.get(&sid).and_then(|m| m.template.clone());
    let entry = |title: &str, key: Option<String>| MItem::Item { title: title.into(), checked: key == current, cmd: Cmd::SectionTemplate(sid, key), key: "", mods: 0 };
    let mut m = vec![entry("Keine", None)];
    m.extend(lib.templates.iter().map(|p| entry(&p.title, Some(format!("o:{}", p.title)))));
    m.push(MItem::Sep);
    let mut groups: Vec<(&str, Vec<MItem>)> = vec![];
    for t in crate::extras::TEMPLATES {
        if groups.last().map(|g| g.0) != Some(t.group) {
            groups.push((t.group, vec![]));
        }
        groups.last_mut().unwrap().1.push(entry(t.name, Some(format!("b:{}", t.name))));
    }
    m.extend(groups.into_iter().map(|(g, items)| MItem::Sub(g.into(), items)));
    MItem::Sub("Vorlage für neue Seiten".into(), m)
}

const ROW_H: f32 = 28.0;

pub fn notebook_panel(app: &mut App, ctx: &egui::Context) {
    let open = !app.full_page && !app.nav_hidden;
    let frame = mac::glass_frame(Margin { left: 8.0, right: 0.0, top: 8.0, bottom: 8.0 }, Margin { left: 10.0, right: 10.0, top: 0.0, bottom: 10.0 });
    mac::side_panel(ctx, true, "notebooks", open, 250.0, (200.0, 380.0), frame, false, |ui| {
        let p = mac::pal();
        // Room for the traffic lights, like the sidebar of Notes or Finder.
        ui.add_space(TOOLBAR_H - 10.0);
        let mut nav: Option<(usize, usize)> = None;
        // Rows of this frame, to find what a dragged notebook or section is dropped on.
        let mut nb_rows: Vec<(u64, usize, Rect)> = vec![];
        let mut sec_rows: Vec<(u64, usize, usize, Rect)> = vec![];
        let mut dropped: Option<(bool, u64, egui::Pos2)> = None;
        let mut cmd: Option<(&'static str, usize, usize)> = None;
        let set_color: Option<(usize, Option<usize>, usize)> = None;

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            // Pinned rows at the bottom of the sidebar.
            ui.spacing_mut().item_spacing.y = 1.0;
            let trash_label = if app.lib.trash.is_empty() { "Papierkorb".to_string() } else { format!("{}  ·  {}", crate::lang::tr("Papierkorb"), app.lib.trash.len()) };
            let pinned = [(RightPanel::Trash, Icon::Trash, trash_label), (RightPanel::Tags, Icon::Tag, "Tags".to_string()), (RightPanel::Tasks, Icon::Check, "Aufgaben".to_string()), (RightPanel::Recent, Icon::Clock, "Zuletzt bearbeitet".to_string()), (RightPanel::Favorites, Icon::Star, "Favoriten".to_string())];
            // The rows grow upwards; their widgets are made from the top one down, so Tab walks forwards.
            let w = ui.available_width();
            let spots: Vec<Rect> = pinned.iter().map(|_| ui.allocate_space(vec2(w, ROW_H)).1).collect();
            for (k, (pane, icon, label)) in pinned.into_iter().enumerate().rev() {
                let r = spots[k];
                let resp = ui.interact(r, Id::new(("pinned_row", k)), Sense::click());
                let on = app.right == pane;
                let sel = mac::anim(ui.ctx(), resp.id.with("sel"), on, 0.2);
                mac::row_hover(ui, &resp, r, on);
                if sel > 0.0 {
                    ui.painter().rect_filled(r, 7.0, p.selection.gamma_multiply(sel));
                }
                mac::paint_icon(ui.painter(), pos2(r.left() + 16.0, r.center().y), icon, mac::mix_col(p.secondary, p.accent, sel));
                mac::text_in(ui.painter(), r, 34.0, &crate::lang::tr(&label), mac::font(13.0), p.label);
                if resp.clicked() {
                    app.right = if on { RightPanel::None } else { pane };
                }
            }
            ui.add_space(4.0);
            let y = ui.cursor().bottom();
            ui.painter().hline(ui.max_rect().x_range(), y, egui::Stroke::new(1.0_f32, p.separator));
            ui.add_space(8.0);

            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    mac::section_header(ui, "Notizbücher");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mac::hint(mac::icon_button(ui, Icon::Plus, false), "Neues Notizbuch").clicked() {
                            app.add_notebook();
                        }
                    });
                });
                egui::ScrollArea::vertical().id_salt("nbtree").auto_shrink([false, false]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let origin = ui.min_rect().min;
                    let pill = ui.painter().add(Shape::Noop);
                    let mut sel_rect: Option<Rect> = None;
                    for ni in 0..app.lib.notebooks.len() {
                        let (id, name, color, expanded) = {
                            let n = &app.lib.notebooks[ni];
                            (n.id, n.name.clone(), n.color, n.expanded)
                        };
                        let archived = app.lib.notebooks[ni].archived;
                        // Archivierte erscheinen nur auf Wunsch, oder solange eine ihrer Seiten offen ist.
                        if archived && !app.show_archived && ni != app.nb {
                            continue;
                        }
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H + 2.0), Sense::click_and_drag());
                        nb_rows.push((id, ni, r));
                        if resp.dragged() && resp.drag_delta().length() > 0.0 || resp.drag_started() {
                            app.list_drag = Some((false, id));
                        }
                        if resp.drag_stopped() {
                            if let Some(pp) = ui.ctx().pointer_latest_pos() {
                                dropped = Some((false, id, pp));
                            }
                        }
                        mac::row_hover(ui, &resp, r, false);
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
                        let openness = mac::anim(ui.ctx(), Id::new(("nbopen", id)), expanded, 0.22);
                        let chev_hit = Rect::from_min_size(r.min, vec2(22.0, r.height()));
                        mac::chevron(ui.painter(), pos2(r.left() + 11.0, r.center().y), openness, p.secondary);
                        // Notebook icon: a small coloured book.
                        let book = Rect::from_center_size(pos2(r.left() + 30.0, r.center().y), vec2(13.0, 16.0));
                        ui.painter().rect_filled(book, 3.0, c(NAV_COLORS[color % 16]));
                        ui.painter().rect_filled(
                            Rect::from_min_size(book.min + vec2(2.5, 0.0), vec2(1.5, book.height())),
                            0.0,
                            Color32::from_white_alpha(90),
                        );
                        let text_rect = Rect::from_min_max(pos2(r.left() + 42.0, r.top()), r.max);
                        if app.renaming == Some(RenameTarget::Notebook(id)) {
                            if let Some(ok) = rename_field_at(app, ui, text_rect.shrink2(vec2(0.0, 2.0))) {
                                if ok && !app.rename_buf.trim().is_empty() {
                                    app.lib.notebooks[ni].name = app.rename_buf.trim().to_string();
                                }
                                app.renaming = None;
                            }
                        } else {
                            mac::text_in(ui.painter(), text_rect, 0.0, &name, mac::semibold(13.0), if archived { p.tertiary } else { p.label });
                        }
                        if resp.clicked() {
                            let on_chevron = resp.interact_pointer_pos().map(|pp| chev_hit.contains(pp)).unwrap_or(false);
                            if on_chevron {
                                app.lib.notebooks[ni].expanded = !expanded;
                            } else {
                                app.lib.notebooks[ni].expanded = true;
                                nav = Some((ni, 0));
                            }
                        }
                        if resp.double_clicked() {
                            app.renaming = Some(RenameTarget::Notebook(id));
                            app.rename_buf = name.clone();
                        }
                        if resp.secondary_clicked() {
                            use crate::commands::Cmd;
                            use crate::macos::{item, MItem};
                            crate::macos::popup(vec![
                                item("Neuer Abschnitt", Cmd::NewSectionIn(id)),
                                MItem::Sep,
                                item("Umbenennen", Cmd::RenameNotebook(id)),
                                color_items(color, |c| Cmd::NotebookColor(id, c)),
                                item("Duplizieren", Cmd::DuplicateNotebook(id)),
                                MItem::Sep,
                                MItem::Sub("Anordnen".into(), vec![item("Nach oben", Cmd::NotebookMove(id, -1)), item("Nach unten", Cmd::NotebookMove(id, 1))]),
                                if app.lib.notebooks[ni].archived { item("Aus dem Archiv holen", Cmd::Archive(id, false)) } else { item("Archivieren", Cmd::Archive(id, true)) },
                                MItem::Sep,
                                item("Notizbuch löschen …", Cmd::DeleteNotebook(id)),
                            ]);
                        }

                        // Sections fold in and out with an animated height.
                        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), Id::new(("nbbody", id)), expanded);
                        state.set_open(expanded);
                        state.show_body_unindented(ui, |ui| {
                            for si in 0..app.lib.notebooks[ni].sections.len() {
                                let (sid, sname, scol) = {
                                    let s = &app.lib.notebooks[ni].sections[si];
                                    (s.id, s.name.clone(), s.color)
                                };
                                let grp = app.lib.secmeta.get(&sid).map(|m| m.group.clone()).unwrap_or_default();
                                let prev_grp = if si > 0 {
                                    app.lib.secmeta.get(&app.lib.notebooks[ni].sections[si - 1].id).map(|m| m.group.clone()).unwrap_or_default()
                                } else {
                                    String::new()
                                };
                                if !grp.is_empty() && grp != prev_grp {
                                    let (gr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
                                    mac::text_in(ui.painter(), gr, 26.0, &grp, mac::semibold(11.0), p.secondary);
                                }
                                let locked_mark = app.protected(sid);
                                let indent = if grp.is_empty() { 24.0 } else { 34.0 };
                                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click_and_drag());
                                sec_rows.push((sid, ni, si, r));
                                if resp.dragged() && resp.drag_delta().length() > 0.0 || resp.drag_started() {
                                    app.list_drag = Some((true, sid));
                                }
                                if resp.drag_stopped() {
                                    if let Some(pp) = ui.ctx().pointer_latest_pos() {
                                        dropped = Some((true, sid, pp));
                                    }
                                }
                                let on = ni == app.nb && si == app.sec;
                                let spoken = if locked_mark && app.lib.settings.hide_locked_names && app.is_locked(sid) { "Geschützter Abschnitt".to_string() } else { sname.clone() };
                                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, spoken.clone()));
                                if on {
                                    sel_rect = Some(r);
                                }
                                mac::row_hover(ui, &resp, r, on);
                                ui.painter().circle_filled(pos2(r.left() + indent + 6.0, r.center().y), 4.5, c(BASE_COLORS[scol % 16]));
                                let text_rect = Rect::from_min_max(pos2(r.left() + indent + 18.0, r.top()), r.max);
                                if app.renaming == Some(RenameTarget::Section(sid)) {
                                    if let Some(ok) = rename_field_at(app, ui, text_rect.shrink2(vec2(0.0, 2.0))) {
                                        if ok && !app.rename_buf.trim().is_empty() {
                                            app.lib.notebooks[ni].sections[si].name = app.rename_buf.trim().to_string();
                                        }
                                        app.renaming = None;
                                    }
                                } else {
                                    let shown = if locked_mark && app.lib.settings.hide_locked_names && app.is_locked(sid) { "Geschützter Abschnitt".to_string() } else { sname.clone() };
                                    let tr = mac::text_in(ui.painter(), text_rect, 0.0, &shown, mac::font(13.0), p.label);
                                    if locked_mark {
                                        let locked_now = app.is_locked(sid);
                                        ui.painter().text(
                                            pos2(tr.right() + 6.0, r.center().y),
                                            Align2::LEFT_CENTER,
                                            if locked_now { "🔒" } else { "🔓" },
                                            mac::font(10.0),
                                            p.secondary,
                                        );
                                    }
                                }
                                if resp.clicked() || resp.secondary_clicked() {
                                    app.list_focus = crate::structure::ListFocus::Section;
                                }
                                if resp.clicked() {
                                    nav = Some((ni, si));
                                }
                                if resp.double_clicked() {
                                    app.renaming = Some(RenameTarget::Section(sid));
                                    app.rename_buf = sname.clone();
                                }
                                if resp.secondary_clicked() {
                                    use crate::commands::Cmd;
                                    use crate::macos::{item, MItem};
                                    let mut m = vec![
                                        item("Umbenennen", Cmd::RenameSection(sid)),
                                        item("Duplizieren", Cmd::DuplicateSection(sid)),
                                        MItem::Sep,
                                        item("Ausschneiden", Cmd::SectionClip(sid, true)),
                                        item("Kopieren", Cmd::SectionClip(sid, false)),
                                        item("Einsetzen", Cmd::ListPaste),
                                        item("Link zum Abschnitt kopieren", Cmd::SectionCopyLink(sid)),
                                        MItem::Sep,
                                        color_items(scol, |c| Cmd::SectionColor(sid, c)),
                                        item("Abschnittsgruppe festlegen …", Cmd::SectionGroup(sid)),
                                        template_items(&app.lib, sid),
                                        MItem::Sep,
                                        item("Kennwort festlegen / ändern / entfernen …", Cmd::SectionPassword(sid)),
                                    ];
                                    if locked_mark && app.unlocked.contains(&sid) {
                                        m.push(item("Jetzt sperren", Cmd::SectionLock(sid)));
                                    }
                                    let mut arrange = vec![item("Nach oben", Cmd::SectionMove(sid, -1)), item("Nach unten", Cmd::SectionMove(sid, 1))];
                                    let others: Vec<MItem> = app.lib.notebooks.iter().enumerate().filter(|(i, _)| *i != ni).map(|(_, n)| item(n.name.clone(), Cmd::SectionTo(sid, n.id))).collect();
                                    if !others.is_empty() {
                                        arrange.push(MItem::Sub("Verschieben nach".into(), others));
                                    }
                                    m.extend([MItem::Sep, MItem::Sub("Anordnen".into(), arrange), MItem::Sep, item("Abschnitt löschen", Cmd::DeleteSection(sid))]);
                                    crate::macos::popup(m);
                                }
                            }
                            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                            mac::row_hover(ui, &resp, r, false);
                            let hv = mac::anim(ui.ctx(), resp.id.with("hv2"), resp.hovered(), 0.14);
                            let col = mac::mix_col(p.tertiary, p.secondary, hv);
                            let pc = pos2(r.left() + 30.0, r.center().y);
                            ui.painter().line_segment([pc - vec2(4.0, 0.0), pc + vec2(4.0, 0.0)], egui::Stroke::new(1.3_f32, col));
                            ui.painter().line_segment([pc - vec2(0.0, 4.0), pc + vec2(0.0, 4.0)], egui::Stroke::new(1.3_f32, col));
                            mac::text_in(ui.painter(), r, 42.0, &crate::lang::tr("Abschnitt hinzufügen"), mac::font(12.0), col);
                            if resp.clicked() {
                                cmd = Some(("new_section", ni, 0));
                            }
                        });
                        ui.add_space(4.0);
                    }
                    let count = app.lib.notebooks.iter().filter(|n| n.archived).count();
                    if count > 0 {
                        let label = if app.show_archived { "Archiv ausblenden".to_string() } else { format!("Archiv ({count})") };
                        if mac::tool_button(ui, RichText::new(label).font(mac::font(12.0)).color(p.secondary), false).clicked() {
                            app.show_archived = !app.show_archived;
                        }
                    }
                    mac::sliding_pill(ui, pill, Id::new("nb_pill"), origin, sel_rect, p.selection);
                });
            });
        });

        // Drop indicator while dragging, and the move itself on release.
        if let (Some((is_sec, _)), Some(pp)) = (app.list_drag, ctx.pointer_latest_pos()) {
            let target = if is_sec {
                sec_rows.iter().find(|x| x.3.y_range().contains(pp.y) && x.3.x_range().contains(pp.x)).map(|x| x.3).or_else(|| nb_rows.iter().find(|x| x.2.y_range().contains(pp.y) && x.2.x_range().contains(pp.x)).map(|x| x.2))
            } else {
                nb_rows.iter().find(|x| x.2.y_range().contains(pp.y) && x.2.x_range().contains(pp.x)).map(|x| x.2)
            };
            if let Some(t) = target {
                let line = egui::Stroke::new(2.0_f32, mac::pal().accent);
                ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("list_drop"))).line_segment([pos2(t.left() + 8.0, t.top()), pos2(t.right() - 8.0, t.top())], line);
            }
            ctx.request_repaint();
        }
        if let Some((is_sec, id, pp)) = dropped {
            app.list_drag = None;
            if is_sec {
                if let Some(x) = sec_rows.iter().find(|x| x.3.y_range().contains(pp.y) && x.3.x_range().contains(pp.x)) {
                    if let Some(nb) = app.lib.notebooks.get(x.1).map(|n| n.id) {
                        app.pending_cmd = Some(crate::commands::Cmd::SectionDrop(id, nb, x.2));
                    }
                } else if let Some(x) = nb_rows.iter().find(|x| x.2.y_range().contains(pp.y) && x.2.x_range().contains(pp.x)) {
                    let at = app.lib.notebooks.get(x.1).map_or(0, |n| n.sections.len());
                    app.pending_cmd = Some(crate::commands::Cmd::SectionDrop(id, x.0, at));
                }
            } else if let Some(x) = nb_rows.iter().find(|x| x.2.y_range().contains(pp.y) && x.2.x_range().contains(pp.x)) {
                app.pending_cmd = Some(crate::commands::Cmd::NotebookDrop(id, x.1));
            }
        } else if !ctx.input(|i| i.pointer.any_down()) {
            app.list_drag = None;
        }
        if let Some((ni, si)) = nav {
            let page = if ni == app.nb && si == app.sec { app.page } else { 0 };
            app.go(ni, si, page);
        }
        if let Some((ni, si, col)) = set_color {
            match si {
                Some(si) => app.lib.notebooks[ni].sections[si].color = col,
                None => app.lib.notebooks[ni].color = col,
            }
        }
        if let Some((what, ni, si)) = cmd {
            match what {
                "new_section" => {
                    app.go(ni, 0, 0);
                    app.add_section();
                }
                "nb_up" if ni > 0 => {
                    app.lib.notebooks.swap(ni, ni - 1);
                    app.go(ni - 1, 0, 0);
                }
                "nb_down" if ni + 1 < app.lib.notebooks.len() => {
                    app.lib.notebooks.swap(ni, ni + 1);
                    app.go(ni + 1, 0, 0);
                }
                "sec_up" if si > 0 => {
                    app.lib.notebooks[ni].sections.swap(si, si - 1);
                    app.go(ni, si - 1, 0);
                }
                "sec_down" if si + 1 < app.lib.notebooks[ni].sections.len() => {
                    app.lib.notebooks[ni].sections.swap(si, si + 1);
                    app.go(ni, si + 1, 0);
                }
                "sec_move" => {
                    let (s, to) = (si / 1000, si % 1000);
                    let sec = app.lib.notebooks[ni].sections.remove(s);
                    app.lib.notebooks[to].sections.push(sec);
                    let last = app.lib.notebooks[to].sections.len() - 1;
                    app.go(to, last, 0);
                }
                "sec_del" => app.delete_section(ni, si),
                _ => {}
            }
        }
    });
}

/// Which pages are visible (collapsed subpages are hidden) in display order.
fn visible_pages(sec: &Section, sort: PageSort) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..sec.pages.len()).collect();
    match sort {
        PageSort::Manual => {
            let mut out = vec![];
            let mut hide_above: Option<u8> = None;
            for i in idx {
                let p = &sec.pages[i];
                if let Some(l) = hide_above {
                    if p.level > l {
                        continue;
                    }
                    hide_above = None;
                }
                out.push(i);
                if p.collapsed {
                    hide_above = Some(p.level);
                }
            }
            out
        }
        PageSort::Title => {
            idx.sort_by_key(|&i| page_title(&sec.pages[i]).to_lowercase());
            idx
        }
        PageSort::Created => {
            idx.sort_by_key(|&i| std::cmp::Reverse(sec.pages[i].created));
            idx
        }
        PageSort::Modified => {
            idx.sort_by_key(|&i| std::cmp::Reverse(sec.pages[i].modified.max(sec.pages[i].created)));
            idx
        }
    }
}

/// Strip of open pages under the ribbon; only there from two tabs on.
pub fn tab_strip(app: &mut App, ctx: &egui::Context) {
    let show = app.tabs.len() >= 2 && !app.full_page;
    if !show {
        return;
    }
    let p = mac::pal();
    let titles: Vec<String> = app.tabs.iter().map(|id| app.lib.find_page(*id).and_then(|(n, s, i)| app.lib.notebooks.get(n)?.sections.get(s)?.pages.get(i).map(crate::app::page_title)).unwrap_or_else(|| app.cur_page().filter(|c| c.id == *id).map(crate::app::page_title).unwrap_or_default())).collect();
    let mut go = None;
    let mut close = None;
    egui::TopBottomPanel::top("tab_strip").exact_height(30.0).show_separator_line(true).frame(egui::Frame::none().fill(p.window).inner_margin(Margin::symmetric(10.0, 1.0))).show(ctx, |ui| {
        egui::ScrollArea::horizontal().id_salt("tab_strip_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, t) in titles.iter().enumerate() {
                    let name: String = if t.chars().count() > 22 { format!("{}…", t.chars().take(21).collect::<String>()) } else { t.clone() };
                    let name = if name.is_empty() { "Ohne Titel".to_string() } else { name };
                    if mac::tool_button(ui, RichText::new(name).color(if i == app.tab_idx { p.label } else { p.secondary }), i == app.tab_idx).clicked() {
                        go = Some(i);
                    }
                    if mac::tool_button(ui, RichText::new("×").color(p.secondary), false).on_hover_text("Tab schließen").clicked() {
                        close = Some(i);
                    }
                    ui.add_space(6.0);
                }
            });
        });
    });
    if let Some(i) = close {
        app.close_tab(i);
    } else if let Some(i) = go {
        app.tab_idx = i;
        let id = app.tabs[i];
        app.go_page_id(id);
    }
}

pub fn page_panel(app: &mut App, ctx: &egui::Context) {
    let open = !app.full_page && !app.nav_hidden;
    let p0 = mac::pal();
    let frame = egui::Frame::none().fill(p0.window).inner_margin(Margin { left: 8.0, right: 8.0, top: 6.0, bottom: 6.0 });
    let left = app.lib.settings.pages_left;
    let id = if left { "pages" } else { "pages_r" };
    mac::side_panel(ctx, left, id, open, 240.0, (180.0, 400.0), frame, true, |ui| {
        let p = mac::pal();
        // Die Kurzfassung des Abschnitts wird nur bei Änderungen neu gebaut, nicht in jedem Bild.
        let Some(sid) = app.cur_section().map(|s| s.id) else {
            ui.label(RichText::new("Kein Abschnitt").color(p.secondary));
            return;
        };
        let (key, now) = (app.scan_key(&format!("stub{sid}{}", app.lib.settings.page_sort as u8), Scope::All), ui.input(|i| i.time));
        let mut cache = std::mem::take(&mut app.stub_cache);
        let sec = cache.get(key, now, app.scan_quiet(), || app.cur_section().map(|s| s.stub()).unwrap_or_else(|| Section { id: sid, name: String::new(), color: 0, pages: vec![], sealed: vec![] }));
        app.stub_cache = cache;
        let sec: &Section = &sec;
        if app.is_locked(sec.id) {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("🔒").size(28.0).color(p.tertiary));
                ui.label(RichText::new("Gesperrt").font(mac::semibold(13.0)).color(p.secondary));
            });
            return;
        }
        // Header: section name, page count, sort and new page.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new(&sec.name).font(mac::semibold(15.0)).color(p.label));
                let n = sec.pages.len();
                ui.label(RichText::new(if n == 1 { "1 Seite".to_string() } else { format!("{n} Seiten") }).font(mac::font(11.0)).color(p.secondary));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let plus = mac::hint(mac::icon_button(ui, Icon::Plus, false), "Neue Seite (⌘N), Rechtsklick für Vorlagen");
                if plus.clicked() {
                    app.add_page(0, "");
                }
                if plus.secondary_clicked() {
                let own: Vec<String> = app.lib.templates.iter().map(|t| t.title.clone()).collect();
                crate::macos::popup(crate::ribbon::template_items(&own));
            }
                let resp = mac::hint(mac::icon_button(ui, Icon::Sort, false), "Seiten sortieren");
                let pop = ui.make_persistent_id("sort_popup");
                if resp.clicked() {
                    ui.memory_mut(|m| m.toggle_popup(pop));
                }
                egui::popup::popup_below_widget(ui, pop, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                    ui.set_min_width(190.0);
                    ui.label(RichText::new("Sortieren nach").font(mac::semibold(11.0)).color(p.secondary));
                    for (s, name) in [
                        (PageSort::Manual, "Eigene Reihenfolge"),
                        (PageSort::Title, "Titel"),
                        (PageSort::Created, "Erstellungsdatum"),
                        (PageSort::Modified, "Änderungsdatum"),
                    ] {
                        if ui.selectable_label(app.lib.settings.page_sort == s, name).clicked() {
                            app.lib.settings.page_sort = s;
                            ui.memory_mut(|m| m.close_popup());
                        }
                    }
                });
            });
        });
        ui.add_space(6.0);
        let order = visible_pages(&sec, app.lib.settings.page_sort);
        let mut act: Option<(&'static str, usize)> = None;
        let move_to: Option<(usize, usize, usize)> = None;
        let targets: Vec<(usize, usize, String)> = app
            .lib
            .notebooks
            .iter()
            .enumerate()
            .flat_map(|(n, nb)| nb.sections.iter().enumerate().map(move |(s, sc)| (n, s, format!("{} › {}", nb.name, sc.name))))
            .collect();
        egui::ScrollArea::vertical().id_salt("pagelist").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let origin = ui.min_rect().min;
            let pill = ui.painter().add(Shape::Noop);
            let mut sel_rect = None;
            let mut row_rects: Vec<(usize, Rect)> = vec![];
            let mut dragged: Option<(usize, bool)> = None;
            for &pi in &order {
                let pg = &sec.pages[pi];
                let on = pi == app.page;
                let level = if app.lib.settings.page_sort == PageSort::Manual { pg.level } else { 0 };
                let has_children = sec.pages.get(pi + 1).map(|n| n.level > pg.level).unwrap_or(false) && app.lib.settings.page_sort == PageSort::Manual;
                let h = if app.lib.settings.show_dates { 50.0 } else { 30.0 };
                let manual = app.lib.settings.page_sort == PageSort::Manual;
                // A fixed id per page, so that the keyboard focus stays on a row when others come and go.
                let (_, r) = ui.allocate_space(vec2(ui.available_width(), h));
                let resp = ui.interact(r, Id::new(("pagerow", pg.id)), if manual { Sense::click_and_drag() } else { Sense::click() });
                row_rects.push((pi, r));
                // Tab moves from page to page and shows each one.
                if resp.gained_focus() && !on && ui.ctx().data(|d| d.get_temp::<bool>(Id::new("kbd_nav"))).unwrap_or(false) {
                    act = Some(("open", pi));
                }
                if manual && resp.dragged() {
                    dragged = Some((pi, false));
                } else if manual && resp.drag_stopped() {
                    dragged = Some((pi, true));
                }
                if on {
                    sel_rect = Some(r);
                }
                // Zeilen außerhalb des sichtbaren Bereichs behalten nur ihre Fläche (für Tab und Ziehen), gemalt werden sie nicht.
                if !on && !ui.is_rect_visible(r) {
                    continue;
                }
                mac::row_hover(ui, &resp, r, on);
                if app.page_sel.contains(&pg.id) {
                    ui.painter().rect_filled(r, 8.0, p.accent.gamma_multiply(0.22));
                }
                let sel = mac::anim(ui.ctx(), Id::new(("pgsel", pg.id)), on, 0.22);
                let indent = 10.0 + level as f32 * 14.0;
                let title_col = mac::mix_col(p.label, p.on_accent, sel);
                let sub_col = mac::mix_col(p.secondary, p.on_accent.gamma_multiply(0.85), sel);
                if has_children {
                    let cr = Rect::from_min_size(pos2(r.left() + indent - 6.0, r.top()), vec2(18.0, if app.lib.settings.show_dates { 28.0 } else { h }));
                    let open_t = mac::anim(ui.ctx(), Id::new(("pgopen", pg.id)), !pg.collapsed, 0.2);
                    mac::chevron(ui.painter(), cr.center(), open_t, sub_col);
                    let cresp = ui.interact(cr, Id::new(("pgchev", pg.id)), Sense::click()).on_hover_text("Unterseiten ein-/ausblenden");
                    if cresp.clicked() {
                        act = Some(("toggle", pi));
                    }
                }
                let tx = indent + if has_children { 14.0 } else { 0.0 };
                let title = crate::app::page_label(pg);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, on, title.clone()));
                let font = if level == 0 { mac::semibold(13.0) } else { mac::font(13.0) };
                let tcol = if pg.title.trim().is_empty() { mac::mix_col(p.secondary, p.on_accent, sel) } else { title_col };
                let clip = ui.painter().with_clip_rect(r.shrink2(vec2(4.0, 0.0)));
                if app.lib.settings.show_dates {
                    clip.text(pos2(r.left() + tx, r.top() + 8.0), Align2::LEFT_TOP, title, font, tcol);
                    let date = short_date(pg.created);
                    let d = clip.text(pos2(r.left() + tx, r.top() + 28.0), Align2::LEFT_TOP, &date, mac::font(11.5), title_col.gamma_multiply(0.9));
                    clip.text(pos2(d.right() + 8.0, r.top() + 28.0), Align2::LEFT_TOP, pg.preview(), mac::font(11.5), sub_col);
                } else {
                    clip.text(pos2(r.left() + tx, r.center().y), Align2::LEFT_CENTER, title, font, tcol);
                }
                if pg.mark > 0 {
                    // A thin bar in the page's colour at the left edge.
                    if let Some((_, c)) = crate::model::PAGE_COLORS.get(pg.mark as usize - 1) {
                        ui.painter().rect_filled(Rect::from_min_size(pos2(r.left() + 2.0, r.top() + 6.0), vec2(3.0, r.height() - 12.0)), 1.5, Color32::from_rgb(c[0], c[1], c[2]));
                    }
                }
                if pg.favorite {
                    ui.painter().text(pos2(r.right() - 8.0, r.top() + 8.0), Align2::RIGHT_TOP, "★", mac::font(12.0), mac::mix_col(p.secondary, p.on_accent, sel));
                }
                if resp.clicked() || resp.secondary_clicked() {
                    app.list_focus = crate::structure::ListFocus::Page;
                }
                let mods = ui.input(|i| i.modifiers);
                if resp.clicked() && (mods.command || mods.shift) {
                    // ⌘ adds or removes a page, ⇧ takes everything between the shown page and this one.
                    let id = sec.pages[pi].id;
                    if mods.shift {
                        let (a, b) = (app.page.min(pi), app.page.max(pi));
                        app.page_sel = sec.pages[a..=b].iter().map(|x| x.id).collect();
                    } else {
                        if app.page_sel.is_empty() {
                            app.page_sel.push(sec.pages[app.page.min(sec.pages.len() - 1)].id);
                        }
                        if let Some(k) = app.page_sel.iter().position(|x| *x == id) {
                            app.page_sel.remove(k);
                        } else {
                            app.page_sel.push(id);
                        }
                    }
                } else if resp.clicked() && act.is_none() {
                    app.page_sel.clear();
                    act = Some(("open", pi));
                }
                if resp.secondary_clicked() && app.page_sel.len() > 1 && app.page_sel.contains(&sec.pages[pi].id) {
                    use crate::commands::Cmd;
                    use crate::macos::{item, MItem};
                    let ids = app.page_sel.clone();
                    let n = ids.len();
                    let moves = targets.iter().map(|(tn, ts, name)| item(name.clone(), Cmd::PagesMoveTo(ids.clone(), app.lib.notebooks[*tn].sections[*ts].id))).collect();
                    crate::macos::popup(vec![
                        MItem::Label(format!("{n} Seiten ausgewählt")),
                        MItem::Sub("Verschieben nach".into(), moves),
                        item("Favoriten ein/aus", Cmd::PagesFavorite(ids.clone())),
                        MItem::Sep,
                        item(format!("{n} Seiten löschen"), Cmd::PagesDelete(ids)),
                    ]);
                } else if resp.secondary_clicked() {
                    use crate::commands::Cmd;
                    use crate::macos::{item, MItem};
                    let id = sec.pages[pi].id;
                    let moves = targets.iter().map(|(n, s, name)| item(name.clone(), Cmd::PageMoveTo(id, app.lib.notebooks[*n].sections[*s].id))).collect();
                    let col = MItem::Sub("Farbe".into(), {
                        let mut v: Vec<MItem> = crate::model::PAGE_COLORS.iter().enumerate().map(|(i, (n, _))| item(*n, Cmd::PageMark(id, i as u8 + 1))).collect();
                        v.push(MItem::Sep);
                        v.push(item("Keine Farbe", Cmd::PageMark(id, 0)));
                        v
                    });
                    let sym = MItem::Sub("Symbol".into(), {
                        let mut v: Vec<MItem> = ["📌", "⭐", "💡", "📖", "✅", "📅", "🔬", "🧮", "🎯", "❤️", "🔒", "🏠"].iter().map(|e| item(&format!("{e}"), Cmd::PageIcon(id, e.to_string()))).collect();
                        v.push(MItem::Sep);
                        v.push(item("Kein Symbol", Cmd::PageIcon(id, String::new())));
                        v
                    });
                    crate::macos::popup(vec![
                        item("Neue Unterseite darunter", Cmd::PageNewSub(id)),
                        item("Seite duplizieren", Cmd::PageDuplicate(id)),
                        MItem::Sep,
                        item("Ausschneiden", Cmd::PageClip(id, true)),
                        item("Kopieren", Cmd::PageClip(id, false)),
                        item("Einsetzen", Cmd::ListPaste),
                        MItem::Sep,
                        MItem::Sub("Öffnen".into(), vec![item("Daneben öffnen (geteilte Ansicht)", Cmd::Split(id)), item("In neuem Tab öffnen", Cmd::PageTab(id)), item("In neuem Fenster öffnen", Cmd::PageWindow(id))]),
                        MItem::Sub(
                            "Anordnen".into(),
                            vec![
                                item("Unterseite erstellen (tiefer stufen)", Cmd::PageDemote(id)),
                                item("Höher stufen", Cmd::PageLevel(id, -1)),
                                item("Nach oben", Cmd::PageMove(id, -1)),
                                item("Nach unten", Cmd::PageMove(id, 1)),
                                MItem::Sub("Verschieben nach".into(), moves),
                            ],
                        ),
                        MItem::Sub(
                            "Teilen und Verknüpfen".into(),
                            vec![
                                item("Als PDF exportieren …", Cmd::PageExportPdf(id)),
                                MItem::Sep,
                                item("Link zur Seite kopieren", Cmd::PageCopyLink(id)),
                                item("Link für andere Programme kopieren (notizbuch://)", Cmd::PageCopyUrl(id)),
                                item("In der geöffneten Seite einbetten", Cmd::EmbedPage(id)),
                            ],
                        ),
                        MItem::Sub("Aussehen".into(), vec![col, sym]),
                        MItem::Sep,
                        item(if sec.pages[pi].favorite { "Aus Favoriten entfernen" } else { "Zu Favoriten hinzufügen" }, Cmd::PageFavorite(id)),
                        item(if app.lib.settings.start_page == Some(id) { "Nicht mehr als Startseite" } else { "Als Startseite festlegen" }, Cmd::StartPage(id)),
                        item("Eigenschaften der geöffneten Seite …", Cmd::PageProps),
                        MItem::Sep,
                        item("Seite löschen", Cmd::PageDelete(id)),
                    ]);
                }
            }
            // Drag to sort: a line shows where the page lands, letting go moves it there.
            if let Some((from, done)) = dragged {
                if let Some(pt) = ui.input(|i| i.pointer.interact_pos()) {
                    if let Some(&(to, rr)) = row_rects.iter().find(|(_, rr)| pt.y >= rr.top() - 1.0 && pt.y <= rr.bottom() + 1.0) {
                        let below = pt.y > rr.center().y;
                        let y = if below { rr.bottom() + 1.0 } else { rr.top() - 1.0 };
                        ui.painter().line_segment([pos2(rr.left() + 8.0, y), pos2(rr.right() - 8.0, y)], egui::Stroke::new(2.0_f32, p.accent));
                        if done && to != from {
                            let target = if below { to + 1 } else { to };
                            act = Some(("reorder", from * 10000 + target));
                        }
                    }
                }
            }
            mac::sliding_pill(ui, pill, Id::new(("pg_pill", sec.id)), origin, sel_rect, p.accent);
        });
        let (n, s) = (app.nb, app.sec);
        if let Some((what, pi)) = act {
            if what == "reorder" {
                app.remember("Seite verschoben");
            }
            let pages = &mut app.lib.notebooks[n].sections[s].pages;
            match what {
                "open" => app.go(n, s, pi),
                "reorder" => {
                    let (from, target) = (pi / 10000, pi % 10000);
                    if from < pages.len() && target <= pages.len() {
                        let pg = pages.remove(from);
                        let at = if target > from { target - 1 } else { target }.min(pages.len());
                        pages.insert(at, pg);
                        app.go(n, s, at);
                    }
                }
                "toggle" => pages[pi].collapsed = !pages[pi].collapsed,
                "sub" => {
                    // At most two levels below a page, and only below a page of the level above.
                    let max = if pi > 0 { pages[pi - 1].level + 1 } else { 0 };
                    pages[pi].level = (pages[pi].level + 1).min(max).min(2);
                }
                "promote" => pages[pi].level = pages[pi].level.saturating_sub(1),
                "up" if pi > 0 => {
                    pages.swap(pi, pi - 1);
                    app.go(n, s, pi - 1);
                }
                "down" if pi + 1 < pages.len() => {
                    pages.swap(pi, pi + 1);
                    app.go(n, s, pi + 1);
                }
                "newsub" => {
                    let lvl = (pages[pi].level + 1).min(2);
                    app.go(n, s, pi);
                    app.add_page(lvl, "");
                }
                "dup" => {
                    let mut copy = pages[pi].clone();
                    copy.id = app.lib.new_id();
                    for it in copy.items.iter_mut() {
                        it.id = app.lib.new_id();
                    }
                    copy.title = format!("{} (Kopie)", copy.title);
                    copy.created = now_secs();
                    app.lib.notebooks[n].sections[s].pages.insert(pi + 1, copy);
                    app.go(n, s, pi + 1);
                }
                "link" => {
                    let t = page_title(&pages[pi]);
                    ui.ctx().copy_text(format!("[[{t}]]"));
                    app.status = "Link kopiert – in einen Text einfügen, ⌘-Klick öffnet ihn".into();
                }
                "del" => app.delete_page(n, s, pi),
                _ => {}
            }
        }
        if let Some((pi, tn, ts)) = move_to {
            if (tn, ts) != (n, s) {
                let id = app.lib.notebooks[n].sections[s].pages[pi].id;
                app.remember("Seite verschoben");
                if !app.move_page((n, s, pi), (tn, ts)) {
                    app.moves.pop();
                } else {
                    app.go_page_id(id);
                }
            }
        }
    });
}

fn scope_combo(ui: &mut egui::Ui, id: &str, scope: &mut Scope) {
    egui::ComboBox::from_id_salt(id).icon(crate::mac::combo_icon).width(ui.available_width() - 4.0).selected_text(scope.label()).show_ui(ui, |ui| {
        for s in [Scope::All, Scope::Notebook, Scope::Section, Scope::Page] {
            ui.selectable_value(scope, s, s.label());
        }
    });
}

pub fn right_panel(app: &mut App, ctx: &egui::Context) {
    let open = app.right != RightPanel::None;
    let shown = app.right_shown;
    let frame = mac::glass_frame(Margin { left: 0.0, right: 8.0, top: 8.0, bottom: 8.0 }, Margin { left: 14.0, right: 14.0, top: 12.0, bottom: 12.0 });
    mac::side_panel(ctx, false, "rightpane", open, 300.0, (240.0, 460.0), frame, false, |ui| {
        let p = mac::pal();
        ui.horizontal(|ui| {
            let title = match shown {
                RightPanel::Search => "Suche",
                RightPanel::Tags => "Tags",
                RightPanel::Trash => "Papierkorb",
                RightPanel::Recent => "Zuletzt bearbeitet",
                RightPanel::Versions => "Seitenversionen",
                RightPanel::Favorites => "Favoriten",
                RightPanel::Tasks => "Aufgaben",
                RightPanel::Outline => "Gliederung",
                RightPanel::Calendar => "Kalender",
                RightPanel::Links => "Verknüpfungen",
                RightPanel::None => "",
            };
            let title = &crate::lang::tr(title);
            ui.label(RichText::new(title).font(mac::semibold(17.0)).color(p.label));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if mac::hint(mac::icon_button(ui, Icon::Close, false), "Schließen").clicked() {
                    if app.right == RightPanel::Search {
                        app.search.clear();
                    }
                    app.right = RightPanel::None;
                }
            });
        });
        ui.add_space(8.0);
        match shown {
            RightPanel::Search => search_pane(app, ui),
            RightPanel::Tags => tags_pane(app, ui),
            RightPanel::Trash => trash_pane(app, ui),
            RightPanel::Recent => recent_pane(app, ui),
            RightPanel::Versions => versions_pane(app, ui),
            RightPanel::Favorites => favorites_pane(app, ui),
            RightPanel::Tasks => crate::tasks::tasks_pane(app, ui),
            RightPanel::Outline => crate::tasks::outline_pane(app, ui),
            RightPanel::Calendar => crate::overview::calendar_pane(app, ui),
            RightPanel::Links => crate::overview::links_pane(app, ui),
            RightPanel::None => {}
        }
    });
}

/// A clickable card row in the inspector with a fading hover background.
fn card(ui: &mut egui::Ui, id: Id, add: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    card_sense(ui, id, Sense::click(), add)
}

/// Like `card`, but with a chosen sense: a card holding its own buttons must only hover,
/// or the card's interaction (added last) swallows their clicks.
fn card_sense(ui: &mut egui::Ui, id: Id, sense: Sense, add: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let p = mac::pal();
    let slot = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::none().inner_margin(Margin::symmetric(10.0, 7.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    let resp = ui.interact(inner.response.rect, id, sense);
    let hv = mac::anim(ui.ctx(), id.with("hv"), resp.hovered(), 0.14);
    ui.painter().set(slot, Shape::rect_filled(inner.response.rect, 9.0, mac::mix_col(p.group, p.hover, hv)));
    if hv > 0.0 {
        ui.painter().rect_stroke(inner.response.rect, 9.0, egui::Stroke::new(1.0_f32, p.accent.gamma_multiply(0.35 * hv)));
    }
    resp
}

fn search_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let w = ui.available_width();
    mac::search_field(ui, &mut app.search, "Suchbegriff oder Filter", w, Id::new("pane_search"));
    ui.label(RichText::new("Filter: hat:bild · hat:datei · hat:tabelle · hat:formel · hat:aufgabe · tag:Wichtig · seit:2026-12-01 · bis:… · eig:status=offen · notizbuch:Name").font(mac::font(10.5)).color(p.secondary));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.selectable_label(app.search_case, "Aa").on_hover_text("Groß- und Kleinschreibung beachten").clicked() {
            app.search_case = !app.search_case;
        }
        if ui.selectable_label(app.search_regex, ".*").on_hover_text("Als regulären Ausdruck lesen; beim Ersetzen stehen $1, $2 … für Gruppen").clicked() {
            app.search_regex = !app.search_regex;
        }
        if !crate::richtext::pattern_ok(&app.search_text()) {
            ui.label(egui::RichText::new("Ungültiger Ausdruck").color(p.secondary).size(11.5));
        }
    });
    ui.add_space(4.0);
    if !app.search.trim().is_empty() {
        let term = app.search.trim().to_string();
        let saved = app.lib.settings.saved_searches.contains(&term);
        if mac::push_button(ui, if saved { "Suche vergessen" } else { "Suche merken" }, ButtonKind::Normal).clicked() {
            if saved {
                app.lib.settings.saved_searches.retain(|s| *s != term);
            } else {
                app.lib.settings.saved_searches.push(term);
            }
        }
        ui.add_space(4.0);
    }
    let mut scope = app.search_scope;
    scope_combo(ui, "search_scope", &mut scope);
    app.search_scope = scope;
    ui.add_space(4.0);
    ui.add(egui::TextEdit::singleline(&mut app.replacement).hint_text("Ersetzen durch").margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
    ui.add_space(4.0);
    ui.add_enabled_ui(!app.search.is_empty(), |ui| {
        ui.horizontal(|ui| {
            let ctx = ui.ctx().clone();
            if mac::push_button(ui, "‹", ButtonKind::Normal).on_hover_text("Voriger Treffer auf der Seite (⇧⌘G)").clicked() {
                app.step_hit(&ctx, true);
            }
            if mac::push_button(ui, "›", ButtonKind::Normal).on_hover_text("Nächster Treffer auf der Seite (⌘G)").clicked() {
                app.step_hit(&ctx, false);
            }
            if mac::push_button(ui, "Ersetzen", ButtonKind::Normal).clicked() {
                app.replace_current(&ctx);
            }
            if mac::push_button(ui, "Alle …", ButtonKind::Normal).on_hover_text("Alle Treffer im gewählten Bereich ersetzen").clicked() {
                let (hits, pages) = app.count_matches();
                if hits > 0 {
                    app.confirm_replace = Some((hits, pages));
                } else {
                    app.status = "Nichts zu ersetzen".into();
                }
            }
        });
    });
    ui.add_space(6.0);
    if app.search.trim().is_empty() {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Gib einen Suchbegriff ein.").color(p.secondary));
        });
        if !app.lib.settings.saved_searches.is_empty() {
            ui.add_space(16.0);
            ui.label(RichText::new("Gemerkte Suchen").font(mac::font(11.0)).color(p.secondary));
            ui.horizontal_wrapped(|ui| {
                for term in app.lib.settings.saved_searches.clone() {
                    if mac::push_button(ui, &term, ButtonKind::Normal).clicked() {
                        app.search = term;
                    }
                }
            });
        }
        let (key, now) = (app.scan_key("", app.search_scope), ui.input(|i| i.time));
        let mut cache = std::mem::take(&mut app.hashtag_cache);
        let tags = (*cache.get(key, now, app.scan_quiet(), || app.all_hashtags())).clone();
        app.hashtag_cache = cache;
        if !tags.is_empty() {
            ui.add_space(16.0);
            ui.label(RichText::new("Schlagwörter").font(mac::font(11.0)).color(p.secondary));
            ui.horizontal_wrapped(|ui| {
                for (t, n) in tags.into_iter().take(60) {
                    if mac::push_button(ui, &format!("{t} ({n})"), ButtonKind::Normal).clicked() {
                        app.search = t;
                    }
                }
            });
        }
        return;
    }
    let (key, now) = (app.scan_key(&app.search, app.search_scope), ui.input(|i| i.time));
    let mut cache = std::mem::take(&mut app.search_cache);
    let hits = cache.get(key, now, app.scan_quiet(), || search_hits(app, &app.search, app.search_scope));
    app.search_cache = cache;
    ui.label(RichText::new(if hits.len() == 1 { "1 Treffer".to_string() } else { format!("{} Treffer", hits.len()) }).font(mac::font(11.0)).color(p.secondary));
    ui.add_space(2.0);
    let mut go = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (id, title, path, snippet) in hits.iter() {
            let r = card(ui, Id::new(("hit", *id)), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).font(mac::semibold(13.0)).color(p.label));
                ui.label(RichText::new(path).font(mac::font(11.0)).color(p.secondary));
                ui.add(egui::Label::new(RichText::new(snippet).font(mac::font(12.0)).color(p.label)).wrap());
            });
            if r.clicked() {
                go = Some(*id);
            }
        }
    });
    if let Some(id) = go {
        app.go_page_id(id);
    }
}

fn tags_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let mut scope = app.tag_scope;
    scope_combo(ui, "tag_scope", &mut scope);
    app.tag_scope = scope;
    ui.add_space(2.0);
    mac::switch(ui, &mut app.hide_done, "Erledigte Aufgaben ausblenden");
    ui.add_space(6.0);
    let (key, now) = (app.scan_key("", app.tag_scope), ui.input(|i| i.time));
    let mut cache = std::mem::take(&mut app.tag_cache);
    let hits = cache.get(key, now, app.scan_quiet(), || tag_hits(app, app.tag_scope));
    app.tag_cache = cache;
    if hits.is_empty() {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Keine Tags gefunden.").font(mac::semibold(13.0)).color(p.secondary));
            ui.label(RichText::new("Tags setzt du mit ⌘1 … ⌘9.").font(mac::font(12.0)).color(p.tertiary));
        });
        return;
    }
    let mut toggle: Option<(u64, u64, usize, usize)> = None;
    let mut go: Option<(u64, u64, usize)> = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for (kind, def) in crate::style::tag_list().into_iter().enumerate() {
            let items: Vec<_> = hits.iter().filter(|h| h.kind == kind && !(app.hide_done && h.done)).collect();
            if items.is_empty() {
                continue;
            }
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                if let Some(h) = def.highlight {
                    ui.painter().rect_filled(r.shrink(2.0), 3.0, c(h));
                }
                paint_tag(ui.painter(), r, def, false, 1.0);
                ui.label(RichText::new(def.name).font(mac::semibold(12.0)).color(p.label));
                ui.label(RichText::new(format!("{}", items.len())).font(mac::font(11.0)).color(p.secondary));
            });
            for h in items {
                let r = card(ui, Id::new(("taghit", h.page, h.cid, h.para, h.tag)), |ui| {
                    ui.horizontal(|ui| {
                        let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                        paint_tag(ui.painter(), r, def, h.done, 1.0);
                        if resp.clicked() {
                            toggle = Some((h.page, h.cid, h.para, h.tag));
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let text = if h.text.trim().is_empty() { "(leer)".to_string() } else { h.text.clone() };
                            let col = if h.done { p.secondary } else { p.label };
                            let mut rt = RichText::new(text).font(mac::font(12.5)).color(col);
                            if h.done {
                                rt = rt.strikethrough();
                            }
                            ui.add(egui::Label::new(rt).wrap());
                            ui.label(RichText::new(&h.page_title).font(mac::font(11.0)).color(p.secondary));
                        });
                    });
                });
                if r.clicked() && toggle.is_none() {
                    go = Some((h.page, h.cid, h.para));
                }
            }
            ui.add_space(8.0);
        }
    });
    if let Some((pid, cid, para, tag)) = toggle {
        if let Some((n, s, p)) = app.lib.find_page(pid) {
            if let Some(Body::Text { paras }) = app.lib.notebooks[n].sections[s].pages[p].items.iter_mut().find(|c| c.id == cid).map(|c| &mut c.body) {
                if let Some(t) = paras.get_mut(para).and_then(|q| q.tags.get_mut(tag)) {
                    t.done = !t.done;
                }
            }
        }
    }
    if let Some((pid, cid, para)) = go {
        app.go_page_id(pid);
        app.want_focus = Some(FocusReq { cid, para, cursor: Some(0) });
    }
}

/// Die als Favorit gemerkten Seiten aller Notizbücher.
fn favorites_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let mut pages: Vec<(u64, String, String)> = vec![];
    for nb in &app.lib.notebooks {
        for s in nb.sections.iter().filter(|s| !app.is_locked(s.id)) {
            pages.extend(s.pages.iter().filter(|pg| pg.favorite).map(|pg| (pg.id, page_title(pg), format!("{} › {}", nb.name, s.name))));
        }
    }
    let here = app.cur_page().map(|pg| (pg.id, pg.favorite));
    let (mut go, mut toggle) = (None, None);
    if let Some((id, on)) = here {
        let label = if on { "Diese Seite entfernen" } else { "Diese Seite merken" };
        if mac::push_button(ui, label, mac::ButtonKind::Normal).clicked() {
            toggle = Some(id);
        }
        ui.add_space(8.0);
    }
    if pages.is_empty() {
        ui.label(RichText::new("Noch keine Favoriten.").font(mac::font(12.0)).color(p.secondary));
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (id, title, path) in &pages {
            let r = card(ui, Id::new(("favorite", *id)), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).font(mac::semibold(13.0)).color(if here.map(|h| h.0) == Some(*id) { p.accent } else { p.label }));
                ui.add(egui::Label::new(RichText::new(path).font(mac::font(11.0)).color(p.secondary)).truncate());
            });
            if r.clicked() {
                go = Some(*id);
            }
        }
    });
    if let Some(id) = toggle {
        app.toggle_favorite(id);
    }
    if let Some(id) = go {
        app.go_page_id(id);
    }
}

/// The pages changed last, across all notebooks.
fn recent_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let mut pages: Vec<(i64, u64, String, String, String)> = vec![];
    for nb in &app.lib.notebooks {
        for s in nb.sections.iter().filter(|s| !app.is_locked(s.id)) {
            for pg in &s.pages {
                pages.push((pg.modified.max(pg.created), pg.id, page_title(pg), format!("{} › {}", nb.name, s.name), pg.preview()));
            }
        }
    }
    pages.sort_by(|a, b| b.0.cmp(&a.0));
    let here = app.cur_page().map(|p| p.id);
    let mut go = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        let mut day = String::new();
        for (t, id, title, path, preview) in pages.iter().take(40) {
            let d = date_text(*t);
            if d != day {
                ui.add_space(2.0);
                ui.label(RichText::new(&d).font(mac::semibold(11.0)).color(p.secondary));
                day = d;
            }
            let r = card(ui, Id::new(("recent", *id)), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).font(mac::semibold(13.0)).color(if here == Some(*id) { p.accent } else { p.label }));
                if !preview.is_empty() {
                    ui.add(egui::Label::new(RichText::new(preview).font(mac::font(12.0)).color(p.label)).truncate());
                }
                ui.add(egui::Label::new(RichText::new(format!("{path} · {}", time_text(*t))).font(mac::font(11.0)).color(p.secondary)).truncate());
            });
            if r.clicked() {
                go = Some(*id);
            }
        }
    });
    if let Some(id) = go {
        app.go_page_id(id);
    }
}

/// Earlier states of the open page.
fn versions_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    ui.label(RichText::new("Während du schreibst, wird etwa alle zehn Minuten eine Version der Seite aufgehoben, höchstens 20.").font(mac::font(12.0)).color(p.secondary));
    ui.add_space(8.0);
    let now_text = app.cur_page().map(|p| p.all_text()).unwrap_or_default();
    let page_id = app.cur_page().map(|p| p.id).unwrap_or(0);
    let list: Vec<(usize, i64, String)> = app
        .cur_page()
        .filter(|_| !app.cur_section().is_some_and(|s| app.is_locked(s.id)))
        .and_then(|pg| app.versions.get(&pg.id))
        .map(|l| l.iter().enumerate().rev().map(|(i, v)| (i, v.at, v.page.all_text())).collect())
        .unwrap_or_default();
    if list.is_empty() {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Noch keine früheren Versionen.").color(p.secondary));
        });
        return;
    }
    let mut act = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (i, at, text) in &list {
            card_sense(ui, Id::new(("version", *i, *at)), Sense::hover(), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(format!("{}, {}", date_text(*at), time_text(*at))).font(mac::semibold(12.0)).color(p.label));
                let short: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect();
                ui.add(egui::Label::new(RichText::new(short).font(mac::font(11.5)).color(p.secondary)).wrap());
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if mac::tool_button(ui, RichText::new("Wiederherstellen").color(p.accent), false).clicked() {
                        act = Some((*i, false));
                    }
                    if mac::tool_button(ui, RichText::new("Als neue Seite").color(p.accent), false).clicked() {
                        act = Some((*i, true));
                    }
                    let open = app.diff_version == Some((page_id, *i));
                    if mac::tool_button(ui, RichText::new(if open { "Unterschiede ausblenden" } else { "Unterschiede" }).color(p.accent), false).clicked() {
                        app.diff_version = if open { None } else { Some((page_id, *i)) };
                    }
                });
                if app.diff_version == Some((page_id, *i)) {
                    ui.add_space(4.0);
                    // Rot steht nur in dieser Version, grün nur in der heutigen Seite.
                    let changes: Vec<_> = crate::diff::lines(text, &now_text).into_iter().filter(|(c, _)| *c != crate::diff::Change::Same).take(60).collect();
                    if changes.is_empty() {
                        ui.label(RichText::new("Gleicher Text wie jetzt.").font(mac::font(11.0)).color(p.secondary));
                    }
                    for (c, line) in changes {
                        let (sign, col) = if c == crate::diff::Change::Removed { ("− ", p.destructive) } else { ("+ ", egui::Color32::from_rgb(0x2F, 0x9E, 0x44)) };
                        ui.add(egui::Label::new(RichText::new(format!("{sign}{line}")).font(mac::font(11.0)).color(col)).wrap());
                    }
                }
            });
        }
    });
    if let Some((i, as_new)) = act {
        app.restore_version(i, as_new);
    }
}

fn trash_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    ui.label(RichText::new("Gelöschte Seiten und Abschnitte bleiben 60 Tage hier.").font(mac::font(12.0)).color(p.secondary));
    ui.add_space(6.0);
    if !app.lib.trash.is_empty() && mac::push_button(ui, "Papierkorb leeren …", ButtonKind::Normal).clicked() {
        app.confirm_empty_trash = true;
    }
    ui.add_space(8.0);
    let mut restore = None;
    let mut remove = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        for (i, t) in app.lib.trash.iter().enumerate().rev() {
            let (kind, name) = match &t.what {
                Trashed::Page { page, section_name, .. } => ("Seite", format!("{} (aus {})", page_title(page), section_name)),
                Trashed::Section { section, .. } => ("Abschnitt", section.name.clone()),
                Trashed::SealedPage { section_name, .. } => ("Seite", format!("Geschützte Seite (aus {section_name})")),
            };
            card_sense(ui, Id::new(("trash", i, t.deleted)), Sense::hover(), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(name).font(mac::semibold(13.0)).color(p.label));
                ui.label(RichText::new(format!("{kind} · gelöscht am {}", short_date(t.deleted))).font(mac::font(11.0)).color(p.secondary));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if mac::tool_button(ui, RichText::new("Wiederherstellen").color(p.accent), false).clicked() {
                        restore = Some(i);
                    }
                    if mac::tool_button(ui, RichText::new("Endgültig löschen").color(p.destructive), false).clicked() {
                        remove = Some(i);
                    }
                });
            });
        }
        if app.lib.trash.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Der Papierkorb ist leer.").color(p.secondary));
            });
        }
    });
    if let Some(i) = restore {
        app.restore(i);
    } else if let Some(i) = remove {
        app.lib.trash.remove(i);
    }
}

// ------------------------------------------------------------------ alerts

/// A macOS-style alert: no title bar, bold centred title, short message, buttons at the bottom right.
fn alert<R>(ctx: &egui::Context, id: &str, title: &str, message: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    let p = mac::pal();
    // Dim the window behind the alert, fading in.
    let t = mac::anim(ctx, Id::new(("alert_dim", id)), true, 0.2);
    ctx.layer_painter(egui::LayerId::new(egui::Order::PanelResizeLine, Id::new("alert_dim")))
        .rect_filled(ctx.screen_rect(), 0.0, Color32::from_black_alpha((if p.dark { 90.0 } else { 40.0 } * t) as u8));
    egui::Window::new(title)
        .id(Id::new(id))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .fade_in(true)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, -60.0))
        .show(ctx, |ui| {
            ui.set_width(300.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(title).font(mac::semibold(14.0)).color(p.label));
                if !message.is_empty() {
                    ui.add_space(2.0);
                    ui.label(RichText::new(message).font(mac::font(12.0)).color(p.secondary));
                }
            });
            ui.add_space(10.0);
            add(ui)
        })
        .and_then(|r| r.inner)
}

/// Cancel / confirm buttons; Return confirms, Escape cancels (HIG).
fn alert_buttons(ui: &mut egui::Ui, ok: &str, kind: ButtonKind) -> Option<bool> {
    let mut out = None;
    ui.add_space(4.0);
    // Only one row high: otherwise the buttons claim all the room below the text.
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if mac::push_button(ui, ok, kind).clicked() {
            out = Some(true);
        }
        if mac::push_button(ui, "Abbrechen", ButtonKind::Normal).clicked() {
            out = Some(false);
        }
    });
    if out.is_none() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                out = Some(false);
            } else if i.key_pressed(egui::Key::Enter) {
                out = Some(true);
            }
        });
    }
    out
}

/// Hinweis auf eine neue Version: „Aktualisieren“ (macOS und Windows, wenn das Ersetzen geht) oder Link zur Release-Seite.
fn update_dialog(app: &mut App, ctx: &egui::Context) {
    use crate::updater::State;
    if !app.updater.dialog {
        return;
    }
    let p = mac::pal();
    let buttons = |ui: &mut egui::Ui, primary: &str, extra: Option<&str>, later: &str| -> Option<u8> {
        let mut out = None;
        ui.add_space(4.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if mac::push_button(ui, primary, ButtonKind::Primary).clicked() {
                out = Some(0);
            }
            if let Some(e) = extra {
                if mac::push_button(ui, e, ButtonKind::Normal).clicked() {
                    out = Some(1);
                }
            }
            if mac::push_button(ui, later, ButtonKind::Normal).clicked() {
                out = Some(2);
            }
        });
        out
    };
    match &app.updater.state {
        State::Available(rel) => {
            let rel = rel.clone();
            let can_replace = crate::updater::can_replace_os() && rel.asset.is_some() && rel.sum.is_some() && crate::updater::running_bundle().is_ok();
            let why = if crate::updater::can_replace_os() { crate::updater::running_bundle().err().unwrap_or("") } else { "" };
            let msg = format!("Du hast Version {}, neu ist {}.{}", crate::updater::CURRENT, rel.version, if why.is_empty() { String::new() } else { format!("\n{why}") });
            let title = format!("Notizbuch {} ist verfügbar", rel.version);
            let primary = if can_replace { "Aktualisieren" } else { "Release-Seite öffnen" };
            let pick = alert(ctx, "update", &title, &msg, |ui| buttons(ui, &crate::lang::tr(primary), Some("Neuigkeiten"), &crate::lang::tr("Später")));
            match pick.flatten() {
                Some(0) if can_replace => {
                    app.updater.install(ctx);
                }
                Some(0) => {
                    crate::updater::open_page(&rel.page);
                    app.updater.dialog = false;
                }
                Some(1) => crate::updater::open_page(&rel.page),
                Some(2) => {
                    app.updater.dialog = false;
                    app.updater.later = true;
                }
                _ => {}
            }
        }
        State::Installing(step) => {
            let step = step.clone();
            alert(ctx, "update", &crate::lang::tr("Update wird installiert …"), &step, |ui| {
                ui.vertical_centered(|ui| ui.label(RichText::new("Notizbuch startet danach neu.").font(mac::font(11.0)).color(p.tertiary)));
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        State::Failed(e) => {
            let e = e.clone();
            let done = alert(ctx, "update", &crate::lang::tr("Update nicht möglich"), &e, |ui| buttons(ui, &crate::lang::tr("Release-Seite öffnen"), None, "OK"));
            match done.flatten() {
                Some(0) => {
                    crate::updater::open_page(&format!("https://github.com/{}/releases/latest", crate::updater::REPO));
                    app.updater.dialog = false;
                    app.updater.state = crate::updater::State::Idle;
                }
                Some(2) => {
                    app.updater.dialog = false;
                    app.updater.state = crate::updater::State::Idle;
                }
                _ => {}
            }
        }
        _ => app.updater.dialog = false,
    }
}

pub fn dialogs(app: &mut App, ctx: &egui::Context) {
    update_dialog(app, ctx);
    lib_dialog(app, ctx);
    if let Some(text) = app.report.clone() {
        let done = alert(ctx, "report", "Bibliothek geprüft", &text, |ui| mac::push_button(ui, "OK", ButtonKind::Primary).clicked().then_some(()));
        if done.flatten().is_some() {
            app.report = None;
        }
    }
    if let Some((hits, pages)) = app.confirm_replace {
        let title = format!("{hits} Treffer auf {pages} Seite(n) ersetzen?");
        let msg = format!("„{}“ wird durch „{}“ ersetzt. Titel und Formeln bleiben unverändert. Frühere Fassungen stehen in den Seitenversionen.", app.search, app.replacement);
        match alert(ctx, "replace_all", &title, &msg, |ui| alert_buttons(ui, "Ersetzen", ButtonKind::Primary)).flatten() {
            Some(true) => {
                app.confirm_replace = None;
                app.replace_everywhere();
            }
            Some(false) => app.confirm_replace = None,
            None => {}
        }
    }
    if let Some(mut list) = app.props_dlg.clone() {
        let done = alert(ctx, "props_dlg", "Seiteneigenschaften", "Zum Beispiel Status, Person oder Datum. Sie stehen unter dem Titel und lassen sich suchen: eig:status=offen.", |ui| {
            let mut gone = None;
            for (i, (k, v)) in list.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(k).hint_text("Name").desired_width(100.0).margin(Margin::symmetric(6.0, 4.0)));
                    ui.add(egui::TextEdit::singleline(v).hint_text("Wert").desired_width(130.0).margin(Margin::symmetric(6.0, 4.0)));
                    if ui.small_button("−").clicked() {
                        gone = Some(i);
                    }
                });
            }
            if let Some(i) = gone {
                list.remove(i);
            }
            if ui.small_button("＋ Eigenschaft").clicked() {
                list.push((String::new(), String::new()));
            }
            ui.add_space(8.0);
            alert_buttons(ui, "OK", ButtonKind::Primary)
        })
        .flatten();
        match done {
            Some(true) => {
                list.retain(|(k, _)| !k.trim().is_empty());
                if let Some(p) = app.cur_page_mut() {
                    p.props = list.into_iter().map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect();
                }
                app.props_dlg = None;
            }
            Some(false) => app.props_dlg = None,
            None => app.props_dlg = Some(list),
        }
    }
    if let Some(mut d) = app.link_dlg.clone() {
        let done = alert(ctx, "link_dlg", "Link", "Text und Adresse. Mit ⌘-Klick öffnet sich der Link. Eine Adresse wie page:Seitenname führt zu einer Seite.", |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut d.text).hint_text("Angezeigter Text").margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            let u = ui.add(egui::TextEdit::singleline(&mut d.url).hint_text("Adresse, z. B. https://…").margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
            if !r.has_focus() && !u.has_focus() && !r.lost_focus() && !u.lost_focus() {
                if d.text.is_empty() { r.request_focus() } else { u.request_focus() }
            }
            ui.add_space(8.0);
            let mut out = alert_buttons(ui, "OK", ButtonKind::Primary);
            if d.existing && out.is_none() {
                ui.add_space(2.0);
                if ui.link("Link entfernen").clicked() {
                    d.url.clear();
                    out = Some(true);
                }
            }
            out
        })
        .flatten();
        match done {
            Some(true) => {
                app.link_dlg = None;
                app.apply_link(ctx, d);
            }
            Some(false) => app.link_dlg = None,
            None => app.link_dlg = Some(d),
        }
    }
    if let Some((sid, mut text)) = app.group_edit.clone() {
        let done = alert(
            ctx,
            "group_edit",
            "Abschnittsgruppe",
            "Abschnitte mit gleichem Gruppennamen direkt untereinander bilden eine Gruppe. Leer = keine Gruppe.",
            |ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut text).hint_text("Name der Gruppe").margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
                if !r.has_focus() && !r.lost_focus() {
                    r.request_focus();
                }
                ui.add_space(8.0);
                alert_buttons(ui, "OK", ButtonKind::Primary)
            },
        )
        .flatten();
        match done {
            Some(true) => {
                app.lib.secmeta.entry(sid).or_default().group = text.trim().to_string();
                app.group_edit = None;
            }
            Some(false) => app.group_edit = None,
            None => app.group_edit = Some((sid, text)),
        }
    }
    if let Some((other, mut picks)) = app.restore_plan.take() {
        let done = alert(ctx, "restore_pick", "Sicherung hinzufügen", "Welche Notizbücher und Abschnitte aus der Sicherung sollen zurückkommen? Sie werden zusätzlich angelegt, nichts wird überschrieben.", |ui| {
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                for (i, nb) in other.notebooks.iter().enumerate() {
                    let pages: usize = nb.sections.iter().map(|s| s.pages.len() + s.sealed.len()).sum();
                    let mut all = picks[i].iter().all(|b| *b);
                    if ui.checkbox(&mut all, RichText::new(format!("{} – {} Abschnitte, {} Seiten", nb.name, nb.sections.len(), pages)).font(mac::semibold(13.0))).changed() {
                        picks[i].iter_mut().for_each(|b| *b = all);
                    }
                    for (k, s) in nb.sections.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add_space(22.0);
                            let titles: Vec<String> = s.pages.iter().take(8).map(|p| crate::app::page_title(p)).collect();
                            let n = s.pages.len() + s.sealed.len();
                            let lock = if s.sealed.is_empty() { "" } else { " 🔒" };
                            let r = ui.checkbox(&mut picks[i][k], format!("{} – {} Seiten{}", s.name, n, lock));
                            if !titles.is_empty() {
                                r.on_hover_text(titles.join("\n"));
                            }
                        });
                    }
                }
            });
            ui.add_space(8.0);
            alert_buttons(ui, "Hinzufügen", ButtonKind::Primary)
        })
        .flatten();
        match done {
            Some(true) => crate::export::add_from_backup(app, other, &picks),
            Some(false) => {}
            None => app.restore_plan = Some((other, picks)),
        }
    }
    if let Some((sid, _, _)) = app.pw_dialog.clone() {
        let has = app.protected(sid);
        let msg = if has {
            "Neues Kennwort zweimal eingeben, oder beide Felder leer lassen, um den Schutz zu entfernen."
        } else {
            "Der Abschnitt wird verschlüsselt. Ohne das Kennwort kann niemand ihn wiederherstellen, auch nicht diese App. Ältere Sicherungen enthalten den Inhalt weiterhin unverschlüsselt."
        };
        let mismatch = !app.pw_repeat.is_empty() && app.pw_entry != app.pw_repeat;
        let done = alert(ctx, "pw_dialog", "Kennwort für Abschnitt", msg, |ui| {
            let field = |ui: &mut egui::Ui, text: &mut String, hint: &str| ui.add(egui::TextEdit::singleline(text).password(true).hint_text(hint).margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
            let first = field(ui, &mut app.pw_entry, "Kennwort");
            if app.pw_entry.is_empty() && app.pw_repeat.is_empty() && ui.memory(|m| m.focused().is_none()) {
                first.request_focus();
            }
            field(ui, &mut app.pw_repeat, "Kennwort wiederholen");
            if let Some(d) = app.pw_dialog.as_mut() {
                ui.add(egui::TextEdit::singleline(&mut d.1).hint_text("Hinweis (optional, ohne Kennwort lesbar)").margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
            }
            if mismatch {
                ui.colored_label(mac::pal().destructive, "Die Eingaben stimmen nicht überein");
            }
            ui.add_space(8.0);
            alert_buttons(ui, "OK", ButtonKind::Primary)
        })
        .flatten();
        let ok = done == Some(true) && app.pw_entry == app.pw_repeat && (has || !app.pw_entry.is_empty());
        if ok {
            let entry = app.pw_entry.clone();
            let hint = app.pw_dialog.as_ref().map(|d| d.1.trim().to_string()).unwrap_or_default();
            if entry.is_empty() {
                app.remove_password(sid);
                app.lib.secmeta.entry(sid).or_default().hint.clear();
            } else {
                app.set_password(sid, &entry);
                app.lib.secmeta.entry(sid).or_default().hint = hint;
            }
        }
        if ok || done == Some(false) {
            app.pw_dialog = None;
            app.pw_entry.clear();
            app.pw_repeat.clear();
        }
    }
    if let Some(id) = app.confirm_delete_nb {
        let name = app.lib.notebooks.iter().find(|n| n.id == id).map(|n| n.name.clone()).unwrap_or_default();
        let done = alert(ctx, "del_nb", &format!("„{name}“ löschen?"), "Seine Abschnitte kommen in den Papierkorb.", |ui| {
            alert_buttons(ui, "Löschen", ButtonKind::Destructive)
        })
        .flatten();
        if let Some(ok) = done {
            if ok {
                if let Some(ni) = app.lib.notebooks.iter().position(|n| n.id == id).filter(|_| app.crypto_ok()) {
                    app.remember("Notizbuch gelöscht");
                    let nb = app.lib.notebooks.remove(ni);
                    for s in nb.sections {
                        let mut s = s;
                        app.seal_for_trash(&mut s);
                        app.lib.trash.push(TrashItem { deleted: now_secs(), what: Trashed::Section { section: s, notebook: nb.id } });
                    }
                    app.go(0, 0, 0);
                }
            }
            app.confirm_delete_nb = None;
        }
    }
    if app.confirm_empty_trash {
        let n = app.lib.trash.len();
        let done = alert(
            ctx,
            "empty_trash",
            "Papierkorb leeren?",
            &format!("{n} Element(e) werden endgültig gelöscht. Das kann nicht widerrufen werden."),
            |ui| alert_buttons(ui, "Leeren", ButtonKind::Destructive),
        )
        .flatten();
        if let Some(ok) = done {
            if ok {
                app.lib.trash.clear();
            }
            app.confirm_empty_trash = false;
        }
    }
}

/// The screen of a locked library: nothing else is drawn until the password is right.
pub fn lib_gate(app: &mut App, ctx: &egui::Context) {
    let p = mac::pal();
    if app.gate_work {
        app.gate_work = false;
        let pw = app.gate_pw.clone();
        if !app.gate_unlock(&pw) {
            app.gate_err = true;
            app.gate_pw.clear();
        }
        ctx.request_repaint();
        return;
    }
    egui::CentralPanel::default().frame(egui::Frame::none().fill(p.window)).show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.28).max(40.0));
            ui.label(RichText::new("🔒").size(40.0).color(p.tertiary));
            ui.add_space(6.0);
            ui.label(RichText::new(crate::lang::tr("Notizbuch ist gesperrt")).font(mac::semibold(18.0)).color(p.label));
            ui.add_space(10.0);
            let field = ui.add(egui::TextEdit::singleline(&mut app.gate_pw).password(true).hint_text(crate::lang::tr("Kennwort")).margin(Margin::symmetric(8.0, 6.0)).desired_width(240.0));
            if !field.has_focus() {
                field.request_focus();
            }
            let enter = field.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(8.0);
            if app.gate_err {
                ui.colored_label(p.destructive, crate::lang::tr("Das Kennwort stimmt nicht"));
                ui.add_space(4.0);
            }
            let busy = app.gate_work;
            if (mac::push_button(ui, "Entsperren", ButtonKind::Primary).clicked() || enter) && !app.gate_pw.is_empty() && !busy {
                app.gate_work = true;
                app.gate_err = false;
            }
            ui.add_space(10.0);
            ui.label(RichText::new(crate::lang::tr("Das Kennwort lässt sich nicht zurücksetzen.")).font(mac::font(11.0)).color(p.tertiary));
            if app.gate_work {
                ui.label(RichText::new(crate::lang::tr("Entsperre …")).font(mac::font(11.0)).color(p.secondary));
            }
        });
    });
    if app.gate_work {
        ctx.request_repaint();
    }
}

/// The dialog that protects the whole library or lifts that protection.
pub fn lib_dialog(app: &mut App, ctx: &egui::Context) {
    let Some((disable, mut pw1, mut pw2, mut agree)) = app.lib_dlg.clone() else { return };
    let (title, msg) = if disable {
        ("Schutz der Bibliothek aufheben", "Zur Bestätigung das Kennwort der Bibliothek eingeben. Danach sind die Abschnitte wieder ohne Kennwort lesbar.")
    } else {
        ("Ganze Bibliothek schützen", "Alle Abschnitte werden mit einem gemeinsamen Kennwort verschlüsselt und die App fragt beim Start danach. Das Kennwort lässt sich NICHT zurücksetzen: Wer es vergisst, verliert alle Notizen für immer. Ältere Sicherungen enthalten die Notizen weiterhin unverschlüsselt.")
    };
    let mismatch = !disable && !pw2.is_empty() && pw1 != pw2;
    let wrong = app.gate_err;
    let done = alert(ctx, "lib_dlg", title, msg, |ui| {
        let field = |ui: &mut egui::Ui, text: &mut String, hint: &str| ui.add(egui::TextEdit::singleline(text).password(true).hint_text(hint).margin(Margin::symmetric(8.0, 5.0)).desired_width(f32::INFINITY));
        let first = field(ui, &mut pw1, "Kennwort");
        if pw1.is_empty() && ui.memory(|m| m.focused().is_none()) {
            first.request_focus();
        }
        if !disable {
            field(ui, &mut pw2, "Kennwort wiederholen");
            ui.checkbox(&mut agree, "Ich habe verstanden: ohne das Kennwort ist alles verloren");
        }
        if mismatch {
            ui.colored_label(mac::pal().destructive, "Die Eingaben stimmen nicht überein");
        }
        if wrong {
            ui.colored_label(mac::pal().destructive, "Das Kennwort stimmt nicht");
        }
        ui.add_space(8.0);
        alert_buttons(ui, "OK", ButtonKind::Primary)
    })
    .flatten();
    match done {
        Some(true) => {
            if disable {
                if app.disable_lib_lock(&pw1) {
                    app.lib_dlg = None;
                    app.gate_err = false;
                } else {
                    app.gate_err = true;
                    app.lib_dlg = Some((disable, String::new(), pw2, agree));
                }
            } else if !pw1.is_empty() && pw1 == pw2 && agree {
                app.lib_dlg = None;
                app.enable_lib_lock(&pw1);
            } else {
                app.lib_dlg = Some((disable, pw1, pw2, agree));
            }
        }
        Some(false) => {
            app.lib_dlg = None;
            app.gate_err = false;
        }
        None => app.lib_dlg = Some((disable, pw1, pw2, agree)),
    }
}
