//! Title bar with search, notebook tree, page list, side panes (search, tags, recycle bin) and dialogs.

use crate::app::{page_title, search_hits, short_date, tag_hits, App, FocusReq, RenameTarget, RightPanel, Scope};
use crate::canvas::paint_tag;
use crate::model::*;
use crate::style::{self, c, BASE_COLORS, COLOR_NAMES, NAV_COLORS, TAGS};
use eframe::egui::{self, vec2, Color32, RichText, Sense};

pub fn top_bar(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::top("titlebar")
        .exact_height(38.0)
        .frame(egui::Frame::none().fill(style::ACCENT).inner_margin(egui::Margin::symmetric(10.0, 5.0)))
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(0x8E, 0x3A, 0xBE);
                ui.label(RichText::new("Notizbuch").strong().size(15.0));
                ui.add_space(12.0);
                if ui.add(egui::Button::new(RichText::new("↶").size(16.0)).frame(false)).on_hover_text("Rückgängig (Strg+Z)").clicked() {
                    app.undo();
                }
                if ui.add(egui::Button::new(RichText::new("↷").size(16.0)).frame(false)).on_hover_text("Wiederholen (Strg+Y)").clicked() {
                    app.redo();
                }
                ui.add_space(12.0);
                if let Some(p) = app.cur_page() {
                    ui.label(RichText::new(page_title(p)).size(13.0));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(if app.full_page { "⤡" } else { "⛶" }).frame(false)).on_hover_text("Ganzseitenansicht (F11)").clicked() {
                        app.full_page = !app.full_page;
                    }
                    ui.visuals_mut().override_text_color = Some(Color32::BLACK);
                    ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0xF4, 0xEE, 0xF8);
                    let resp = ui.add(egui::TextEdit::singleline(&mut app.search).hint_text("🔍 Suchen (Strg+E)").desired_width(260.0));
                    if app.focus_search {
                        resp.request_focus();
                        app.focus_search = false;
                    }
                    if resp.changed() && !app.search.is_empty() {
                        app.right = RightPanel::Search;
                    }
                });
            });
        });
}

pub fn status_bar(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("status").exact_height(22.0).show(ctx, |ui| {
        ui.horizontal_centered(|ui| {
            let count: usize = app.lib.notebooks.iter().map(|n| n.sections.iter().map(|s| s.pages.len()).sum::<usize>()).sum();
            ui.label(RichText::new(format!("{} Notizbücher · {} Seiten", app.lib.notebooks.len(), count)).size(11.0).weak());
            if !app.status.is_empty() {
                ui.separator();
                ui.label(RichText::new(&app.status).size(11.0));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("Zoom {:.0} %", app.zoom * 100.0)).size(11.0).weak());
                if let Some(p) = app.cur_page() {
                    ui.label(RichText::new(format!("Geändert {}", short_date(p.modified.max(p.created)))).size(11.0).weak());
                }
            });
        });
    });
}

fn rename_field(app: &mut App, ui: &mut egui::Ui) -> Option<bool> {
    let r = ui.add(egui::TextEdit::singleline(&mut app.rename_buf).desired_width(150.0));
    if !r.has_focus() && !r.lost_focus() {
        r.request_focus();
    }
    if r.lost_focus() {
        return Some(!ui.input(|i| i.key_pressed(egui::Key::Escape)));
    }
    None
}

fn color_menu(ui: &mut egui::Ui, current: usize) -> Option<usize> {
    let mut pick = None;
    ui.menu_button("Farbe", |ui| {
        for (i, name) in COLOR_NAMES.iter().enumerate() {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                ui.painter().rect_filled(r, 2.0, c(BASE_COLORS[i]));
                if ui.selectable_label(i == current, *name).clicked() {
                    pick = Some(i);
                    ui.close_menu();
                }
            });
        }
    });
    pick
}

pub fn notebook_panel(app: &mut App, ctx: &egui::Context) {
    let dark = app.lib.settings.dark;
    let fill = if dark { Color32::from_gray(32) } else { Color32::from_rgb(0xF7, 0xF5, 0xF9) };
    egui::SidePanel::left("notebooks")
        .resizable(true)
        .default_width(230.0)
        .frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::same(6.0)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Notizbücher").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("+").on_hover_text("Neues Notizbuch").clicked() {
                        app.add_notebook();
                    }
                });
            });
            ui.separator();
            let mut nav: Option<(usize, usize)> = None;
            let mut cmd: Option<(&'static str, usize, usize)> = None;
            let mut set_color: Option<(usize, Option<usize>, usize)> = None;
            egui::ScrollArea::vertical().id_source("nbtree").show(ui, |ui| {
                for ni in 0..app.lib.notebooks.len() {
                    let (id, name, color, expanded) = {
                        let n = &app.lib.notebooks[ni];
                        (n.id, n.name.clone(), n.color, n.expanded)
                    };
                    ui.horizontal(|ui| {
                        let arrow = if expanded { "⏷" } else { "⏵" };
                        if ui.add(egui::Label::new(arrow).sense(Sense::click())).clicked() {
                            app.lib.notebooks[ni].expanded = !expanded;
                        }
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover());
                        ui.painter().rect_filled(r, 2.0, c(NAV_COLORS[color % 16]));
                        if app.renaming == Some(RenameTarget::Notebook(id)) {
                            if let Some(ok) = rename_field(app, ui) {
                                if ok && !app.rename_buf.trim().is_empty() {
                                    app.lib.notebooks[ni].name = app.rename_buf.trim().to_string();
                                }
                                app.renaming = None;
                            }
                        } else {
                            let resp = ui.selectable_label(ni == app.nb, RichText::new(&name).strong());
                            if resp.clicked() {
                                app.lib.notebooks[ni].expanded = true;
                                nav = Some((ni, 0));
                            }
                            if resp.double_clicked() {
                                app.renaming = Some(RenameTarget::Notebook(id));
                                app.rename_buf = name.clone();
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Umbenennen").clicked() {
                                    app.renaming = Some(RenameTarget::Notebook(id));
                                    app.rename_buf = name.clone();
                                    ui.close_menu();
                                }
                                if let Some(col) = color_menu(ui, color) {
                                    set_color = Some((ni, None, col));
                                }
                                if ui.button("Neuer Abschnitt").clicked() {
                                    cmd = Some(("new_section", ni, 0));
                                    ui.close_menu();
                                }
                                if ui.button("Nach oben").clicked() {
                                    cmd = Some(("nb_up", ni, 0));
                                    ui.close_menu();
                                }
                                if ui.button("Nach unten").clicked() {
                                    cmd = Some(("nb_down", ni, 0));
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button("Notizbuch löschen …").clicked() {
                                    app.confirm_delete_nb = Some(id);
                                    ui.close_menu();
                                }
                            });
                        }
                    });
                    if !expanded {
                        continue;
                    }
                    for si in 0..app.lib.notebooks[ni].sections.len() {
                        let (sid, sname, scol) = {
                            let s = &app.lib.notebooks[ni].sections[si];
                            (s.id, s.name.clone(), s.color)
                        };
                        let grp = app.lib.secmeta.get(&sid).map(|m| m.group.clone()).unwrap_or_default();
                        let prev_grp = if si > 0 { app.lib.secmeta.get(&app.lib.notebooks[ni].sections[si - 1].id).map(|m| m.group.clone()).unwrap_or_default() } else { String::new() };
                        if !grp.is_empty() && grp != prev_grp {
                            ui.horizontal(|ui| {
                                ui.add_space(18.0);
                                ui.label(RichText::new(format!("📁 {grp}")).strong().size(12.0).color(style::ACCENT));
                            });
                        }
                        let locked_mark = app.lib.secmeta.get(&sid).map(|m| m.pw.is_some()).unwrap_or(false);
                        let sname = if locked_mark { format!("🔒 {sname}") } else { sname };
                        ui.horizontal(|ui| {
                            ui.add_space(if grp.is_empty() { 22.0 } else { 34.0 });
                            let (r, _) = ui.allocate_exact_size(vec2(5.0, 18.0), Sense::hover());
                            ui.painter().rect_filled(r, 1.0, c(BASE_COLORS[scol % 16]));
                            if app.renaming == Some(RenameTarget::Section(sid)) {
                                if let Some(ok) = rename_field(app, ui) {
                                    if ok && !app.rename_buf.trim().is_empty() {
                                        app.lib.notebooks[ni].sections[si].name = app.rename_buf.trim().to_string();
                                    }
                                    app.renaming = None;
                                }
                            } else {
                                let on = ni == app.nb && si == app.sec;
                                let resp = ui.selectable_label(on, &sname);
                                if resp.clicked() {
                                    nav = Some((ni, si));
                                }
                                if resp.double_clicked() {
                                    app.renaming = Some(RenameTarget::Section(sid));
                                    app.rename_buf = sname.clone();
                                }
                                resp.context_menu(|ui| {
                                    if ui.button("Umbenennen").clicked() {
                                        app.renaming = Some(RenameTarget::Section(sid));
                                        app.rename_buf = sname.clone();
                                        ui.close_menu();
                                    }
                                    if let Some(col) = color_menu(ui, scol) {
                                        set_color = Some((ni, Some(si), col));
                                    }
                                    if ui.button("Abschnittsgruppe festlegen …").clicked() {
                                        app.group_edit = Some((sid, grp.clone()));
                                        ui.close_menu();
                                    }
                                    if ui.button("Kennwort festlegen / ändern / entfernen …").clicked() {
                                        app.pw_dialog = Some((sid, String::new(), false));
                                        app.pw_entry.clear();
                                        app.pw_error = false;
                                        ui.close_menu();
                                    }
                                    if locked_mark && app.unlocked.contains(&sid) && ui.button("Jetzt sperren").clicked() {
                                        app.unlocked.remove(&sid);
                                        ui.close_menu();
                                    }
                                    if ui.button("Nach oben").clicked() {
                                        cmd = Some(("sec_up", ni, si));
                                        ui.close_menu();
                                    }
                                    if ui.button("Nach unten").clicked() {
                                        cmd = Some(("sec_down", ni, si));
                                        ui.close_menu();
                                    }
                                    let others: Vec<(usize, String)> = app
                                        .lib
                                        .notebooks
                                        .iter()
                                        .enumerate()
                                        .filter(|(i, _)| *i != ni)
                                        .map(|(i, n)| (i, n.name.clone()))
                                        .collect();
                                    if !others.is_empty() {
                                        ui.menu_button("Verschieben nach", |ui| {
                                            for (i, n) in others {
                                                if ui.button(n).clicked() {
                                                    cmd = Some(("sec_move", ni, si * 1000 + i));
                                                    ui.close_menu();
                                                }
                                            }
                                        });
                                    }
                                    ui.separator();
                                    if ui.button("Abschnitt löschen").clicked() {
                                        cmd = Some(("sec_del", ni, si));
                                        ui.close_menu();
                                    }
                                });
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        if ui.add(egui::Label::new(RichText::new("+ Abschnitt hinzufügen").weak()).sense(Sense::click())).clicked() {
                            cmd = Some(("new_section", ni, 0));
                        }
                    });
                    ui.add_space(4.0);
                }
            });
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

pub fn page_panel(app: &mut App, ctx: &egui::Context) {
    let dark = app.lib.settings.dark;
    let fill = if dark { Color32::from_gray(38) } else { Color32::from_rgb(0xFB, 0xFA, 0xFC) };
    let panel = if app.lib.settings.pages_left { egui::SidePanel::left("pages") } else { egui::SidePanel::right("pages") };
    panel.resizable(true).default_width(220.0).frame(egui::Frame::none().fill(fill).inner_margin(egui::Margin::same(6.0))).show(ctx, |ui| {
        let Some(sec) = app.cur_section().cloned() else {
            ui.label("Kein Abschnitt");
            return;
        };
        if app.is_locked(sec.id) {
            ui.label(RichText::new("🔒 Gesperrt").strong());
            return;
        }
        let accent = c(BASE_COLORS[sec.color % 16]);
        ui.horizontal(|ui| {
            if ui.button("+ Seite hinzufügen").on_hover_text("Strg+N").clicked() {
                app.add_page(0, "");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("⇅", |ui| {
                    ui.label("Seiten sortieren");
                    for (s, name) in [
                        (PageSort::Manual, "Eigene Reihenfolge"),
                        (PageSort::Title, "Alphabetisch"),
                        (PageSort::Created, "Erstellungsdatum"),
                        (PageSort::Modified, "Änderungsdatum"),
                    ] {
                        if ui.selectable_label(app.lib.settings.page_sort == s, name).clicked() {
                            app.lib.settings.page_sort = s;
                            ui.close_menu();
                        }
                    }
                });
            });
        });
        ui.separator();
        let order = visible_pages(&sec, app.lib.settings.page_sort);
        let mut act: Option<(&'static str, usize)> = None;
        let mut move_to: Option<(usize, usize, usize)> = None;
        let targets: Vec<(usize, usize, String)> = app
            .lib
            .notebooks
            .iter()
            .enumerate()
            .flat_map(|(n, nb)| nb.sections.iter().enumerate().map(move |(s, sc)| (n, s, format!("{} › {}", nb.name, sc.name))))
            .collect();
        egui::ScrollArea::vertical().id_source("pagelist").show(ui, |ui| {
            for &pi in &order {
                let p = &sec.pages[pi];
                let on = pi == app.page;
                let level = if app.lib.settings.page_sort == PageSort::Manual { p.level } else { 0 };
                let has_children = sec.pages.get(pi + 1).map(|n| n.level > p.level).unwrap_or(false);
                let resp = ui
                    .horizontal(|ui| {
                        ui.add_space(level as f32 * 16.0);
                        if has_children && app.lib.settings.page_sort == PageSort::Manual {
                            if ui.add(egui::Label::new(if p.collapsed { "⏵" } else { "⏷" }).sense(Sense::click())).on_hover_text("Unterseiten ein-/ausblenden").clicked() {
                                act = Some(("toggle", pi));
                            }
                        }
                        let w = ui.available_width();
                        let h = if app.lib.settings.show_dates { 38.0 } else { 24.0 };
                        let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                        if on {
                            ui.painter().rect_filled(r, 3.0, accent.gamma_multiply(0.35));
                            ui.painter().rect_filled(egui::Rect::from_min_size(r.min, vec2(3.0, r.height())), 0.0, accent);
                        } else {
                            let hv = ui.ctx().animate_bool_with_time(resp.id.with("hv"), resp.hovered(), 0.12);
                            if hv > 0.0 {
                                ui.painter().rect_filled(r, 3.0, ui.visuals().widgets.hovered.weak_bg_fill.gamma_multiply(hv));
                            }
                        }
                        let tc = ui.visuals().text_color();
                        let title = page_title(p);
                        let font = egui::FontId::proportional(if level == 0 { 13.5 } else { 13.0 });
                        let col = if p.title.trim().is_empty() { tc.gamma_multiply(0.6) } else { tc };
                        ui.painter().with_clip_rect(r).text(r.left_top() + vec2(8.0, 4.0), egui::Align2::LEFT_TOP, title, font, col);
                        if app.lib.settings.show_dates {
                            let sub = format!("{}  {}", short_date(p.created), p.preview());
                            ui.painter().with_clip_rect(r).text(
                                r.left_top() + vec2(8.0, 21.0),
                                egui::Align2::LEFT_TOP,
                                sub,
                                egui::FontId::proportional(11.0),
                                tc.gamma_multiply(0.6),
                            );
                        }
                        resp
                    })
                    .inner;
                if resp.clicked() {
                    act = Some(("open", pi));
                }
                resp.context_menu(|ui| {
                    for (k, label) in [
                        ("sub", "Unterseite erstellen (tiefer stufen)"),
                        ("promote", "Höher stufen"),
                        ("up", "Nach oben"),
                        ("down", "Nach unten"),
                        ("newsub", "Neue Unterseite darunter"),
                        ("dup", "Seite kopieren"),
                        ("link", "Link zur Seite kopieren"),
                    ] {
                        if ui.button(label).clicked() {
                            act = Some((k, pi));
                            ui.close_menu();
                        }
                    }
                    ui.menu_button("Verschieben nach", |ui| {
                        for (n, s, name) in &targets {
                            if ui.button(name).clicked() {
                                move_to = Some((pi, *n, *s));
                                ui.close_menu();
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Seite löschen").clicked() {
                        act = Some(("del", pi));
                        ui.close_menu();
                    }
                });
            }
        });
        let (n, s) = (app.nb, app.sec);
        if let Some((what, pi)) = act {
            let pages = &mut app.lib.notebooks[n].sections[s].pages;
            match what {
                "open" => app.go(n, s, pi),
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
                    ctx.copy_text(format!("[[{t}]]"));
                    app.status = "Link kopiert – in einen Text einfügen, Strg+Klick öffnet ihn".into();
                }
                "del" => app.delete_page(n, s, pi),
                _ => {}
            }
        }
        if let Some((pi, tn, ts)) = move_to {
            if (tn, ts) != (n, s) {
                let mut page = app.lib.notebooks[n].sections[s].pages.remove(pi);
                page.level = 0;
                let id = page.id;
                app.lib.notebooks[tn].sections[ts].pages.push(page);
                app.go_page_id(id);
            }
        }
    });
}

fn scope_combo(ui: &mut egui::Ui, id: &str, scope: &mut Scope) {
    egui::ComboBox::from_id_source(id).selected_text(scope.label()).show_ui(ui, |ui| {
        for s in [Scope::All, Scope::Notebook, Scope::Section, Scope::Page] {
            ui.selectable_value(scope, s, s.label());
        }
    });
}

pub fn right_panel(app: &mut App, ctx: &egui::Context) {
    if app.right == RightPanel::None {
        return;
    }
    egui::SidePanel::right("rightpane").resizable(true).default_width(290.0).show(ctx, |ui| {
        ui.horizontal(|ui| {
            let title = match app.right {
                RightPanel::Search => "Suchergebnisse",
                RightPanel::Tags => "Tags-Zusammenfassung",
                RightPanel::Trash => "Papierkorb",
                RightPanel::None => "",
            };
            ui.label(RichText::new(title).strong().size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✕").clicked() {
                    if app.right == RightPanel::Search {
                        app.search.clear();
                    }
                    app.right = RightPanel::None;
                }
            });
        });
        ui.separator();
        match app.right {
            RightPanel::Search => search_pane(app, ui),
            RightPanel::Tags => tags_pane(app, ui),
            RightPanel::Trash => trash_pane(app, ui),
            RightPanel::None => {}
        }
    });
}

fn search_pane(app: &mut App, ui: &mut egui::Ui) {
    ui.add(egui::TextEdit::singleline(&mut app.search).hint_text("Suchbegriff").desired_width(f32::INFINITY));
    let mut scope = app.search_scope;
    scope_combo(ui, "search_scope", &mut scope);
    app.search_scope = scope;
    ui.separator();
    let hits = search_hits(app, &app.search, app.search_scope);
    if app.search.trim().is_empty() {
        ui.label(RichText::new("Gib einen Suchbegriff ein.").weak());
        return;
    }
    ui.label(RichText::new(format!("{} Seite(n) gefunden", hits.len())).weak());
    let mut go = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (id, title, path, snippet) in &hits {
            let r = ui.vertical(|ui| {
                let t = ui.add(egui::Label::new(RichText::new(title).strong()).sense(Sense::click()));
                ui.label(RichText::new(path).size(11.0).weak());
                ui.label(RichText::new(snippet).size(12.0));
                t
            });
            if r.inner.clicked() || r.response.interact(Sense::click()).clicked() {
                go = Some(*id);
            }
            ui.separator();
        }
    });
    if let Some(id) = go {
        app.go_page_id(id);
    }
}

fn tags_pane(app: &mut App, ui: &mut egui::Ui) {
    let mut scope = app.tag_scope;
    scope_combo(ui, "tag_scope", &mut scope);
    app.tag_scope = scope;
    ui.checkbox(&mut app.hide_done, "Erledigte Aufgaben ausblenden");
    ui.separator();
    let hits = tag_hits(app, app.tag_scope);
    if hits.is_empty() {
        ui.label(RichText::new("Keine Tags gefunden. Tags setzt du mit Strg+1 … Strg+9.").weak());
        return;
    }
    let mut toggle: Option<(u64, u64, usize, usize)> = None;
    let mut go: Option<(u64, u64, usize)> = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (kind, def) in TAGS.iter().enumerate() {
            let items: Vec<_> = hits.iter().filter(|h| h.kind == kind && !(app.hide_done && h.done)).collect();
            if items.is_empty() {
                continue;
            }
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                if let Some(h) = def.highlight {
                    ui.painter().rect_filled(r.shrink(2.0), 2.0, c(h));
                }
                paint_tag(ui.painter(), r, def, false, 1.0);
                ui.label(RichText::new(format!("{} ({})", def.name, items.len())).strong());
            });
            for h in items {
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                    paint_tag(ui.painter(), r, def, h.done, 1.0);
                    if resp.clicked() {
                        toggle = Some((h.page, h.cid, h.para, h.tag));
                    }
                    ui.vertical(|ui| {
                        let text = if h.text.trim().is_empty() { "(leer)".to_string() } else { h.text.clone() };
                        if ui.add(egui::Label::new(text).sense(Sense::click()).wrap()).clicked() {
                            go = Some((h.page, h.cid, h.para));
                        }
                        ui.label(RichText::new(&h.page_title).size(11.0).weak());
                    });
                });
            }
            ui.add_space(6.0);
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

fn trash_pane(app: &mut App, ui: &mut egui::Ui) {
    ui.label(RichText::new("Gelöschte Seiten und Abschnitte bleiben 60 Tage hier.").weak().size(12.0));
    if !app.lib.trash.is_empty() && ui.button("Papierkorb leeren").clicked() {
        app.lib.trash.clear();
    }
    ui.separator();
    let mut restore = None;
    let mut remove = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (i, t) in app.lib.trash.iter().enumerate().rev() {
            let (kind, name) = match &t.what {
                Trashed::Page { page, section_name, .. } => ("Seite", format!("{} (aus {})", page_title(page), section_name)),
                Trashed::Section { section, .. } => ("Abschnitt", section.name.clone()),
            };
            ui.label(RichText::new(name).strong());
            ui.label(RichText::new(format!("{kind} · gelöscht am {}", short_date(t.deleted))).size(11.0).weak());
            ui.horizontal(|ui| {
                if ui.small_button("Wiederherstellen").clicked() {
                    restore = Some(i);
                }
                if ui.small_button("Endgültig löschen").clicked() {
                    remove = Some(i);
                }
            });
            ui.separator();
        }
        if app.lib.trash.is_empty() {
            ui.label(RichText::new("Der Papierkorb ist leer.").weak());
        }
    });
    if let Some(i) = restore {
        app.restore(i);
    } else if let Some(i) = remove {
        app.lib.trash.remove(i);
    }
}

pub fn dialogs(app: &mut App, ctx: &egui::Context) {
    if let Some((sid, mut text)) = app.group_edit.clone() {
        let mut done = None;
        egui::Window::new("Abschnittsgruppe").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
            ui.label("Name der Gruppe (leer = keine Gruppe). Abschnitte mit gleichem Namen direkt untereinander bilden eine Gruppe.");
            ui.text_edit_singleline(&mut text);
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    done = Some(true);
                }
                if ui.button("Abbrechen").clicked() {
                    done = Some(false);
                }
            });
        });
        match done {
            Some(true) => {
                app.lib.secmeta.entry(sid).or_default().group = text.trim().to_string();
                app.group_edit = None;
            }
            Some(false) => app.group_edit = None,
            None => app.group_edit = Some((sid, text)),
        }
    }
    if let Some((sid, _, _)) = app.pw_dialog.clone() {
        let has = app.lib.secmeta.get(&sid).map(|m| m.pw.is_some()).unwrap_or(false);
        let mut close = false;
        egui::Window::new("Kennwort für Abschnitt").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
            if has {
                ui.label("Dieser Abschnitt hat ein Kennwort. Neues Kennwort eingeben oder leer lassen zum Entfernen.");
            } else {
                ui.label("Neues Kennwort (der Abschnitt wird beim Öffnen gesperrt).");
            }
            ui.add(egui::TextEdit::singleline(&mut app.pw_entry).password(true));
            ui.label(RichText::new("Hinweis: Das ist eine Sperre gegen Mitlesen, keine Verschlüsselung der Datei.").size(11.0).weak());
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    let e = app.lib.secmeta.entry(sid).or_default();
                    if app.pw_entry.is_empty() {
                        e.pw = None;
                    } else {
                        e.pw = Some(pw_hash(&app.pw_entry));
                        app.unlocked.insert(sid);
                    }
                    close = true;
                }
                if ui.button("Abbrechen").clicked() {
                    close = true;
                }
            });
        });
        if close {
            app.pw_dialog = None;
            app.pw_entry.clear();
        }
    }
    if let Some(id) = app.confirm_delete_nb {
        let name = app.lib.notebooks.iter().find(|n| n.id == id).map(|n| n.name.clone()).unwrap_or_default();
        let mut close = false;
        egui::Window::new("Notizbuch löschen").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
            ui.label(format!("„{name}“ löschen? Seine Abschnitte kommen in den Papierkorb."));
            ui.horizontal(|ui| {
                if ui.button("Löschen").clicked() {
                    if let Some(ni) = app.lib.notebooks.iter().position(|n| n.id == id) {
                        let nb = app.lib.notebooks.remove(ni);
                        for s in nb.sections {
                            app.lib.trash.push(TrashItem { deleted: now_secs(), what: Trashed::Section { section: s, notebook: nb.id } });
                        }
                        app.go(0, 0, 0);
                    }
                    close = true;
                }
                if ui.button("Abbrechen").clicked() {
                    close = true;
                }
            });
        });
        if close {
            app.confirm_delete_nb = None;
        }
    }
}
