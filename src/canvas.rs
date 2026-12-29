//! The page canvas: title, date, free-floating note containers, paragraphs, tables, pictures and ink.

use crate::app::{date_text, time_text, App, FocusReq, Tool};
use crate::math;
use crate::mathview::{self, math_body, Layout, Leave};
use crate::model::*;
use crate::richtext::{self, JobCtx};
use crate::typing;
use crate::style::{self, c, family_for, Fam, TagIcon, MM_TO_PX, PT_TO_PX, TAGS};
use eframe::egui::{
    self, pos2, text::CCursor, text::CCursorRange, vec2, Color32, CursorIcon, FontId, Id, Key, Margin, Modifiers, Rect,
    Sense, Shape, Stroke as EStroke, TextEdit, Ui, UiBuilder, Vec2,
};

/// Indent step per level, in pixels at 100 % (estimated).
const INDENT_PX: f32 = 22.0;
/// Width of a new note container, in pixels at 100 % (estimated).
const NEW_CONTAINER_W: f32 = 480.0;

enum ParaAct {
    Split(usize, usize),
    MergeUp(usize),
    MergeDown(usize),
    Swap(usize, usize),
}

/// The page area, or two pages side by side when a second page is open next to the shown one.
pub fn panes(app: &mut App, ui: &mut Ui) {
    let second = app.split.and_then(|id| app.lib.find_page(id).map(|loc| (id, loc)));
    let Some((id2, (n2, s2, p2))) = second.filter(|(id, _)| app.cur_page().map_or(true, |c| c.id != *id)) else {
        if app.split.is_some() && second.is_none() {
            app.split = None;
        }
        page_area(app, ui);
        return;
    };
    let full = ui.max_rect();
    let half = (full.width() / 2.0).floor();
    let left = Rect::from_min_size(full.min, vec2(half - 1.0, full.height()));
    let right = Rect::from_min_size(full.min + vec2(half + 1.0, 0.0), vec2(full.width() - half - 1.0, full.height()));
    ui.allocate_new_ui(UiBuilder::new().max_rect(left).id_salt("pane_left"), |ui| {
        ui.set_clip_rect(left.intersect(ui.clip_rect()));
        page_area(app, ui);
    });
    let saved = (app.nb, app.sec, app.page);
    (app.nb, app.sec, app.page) = (n2, s2, p2);
    ui.allocate_new_ui(UiBuilder::new().max_rect(right).id_salt("pane_right"), |ui| {
        ui.set_clip_rect(right.intersect(ui.clip_rect()));
        page_area(app, ui);
    });
    (app.nb, app.sec, app.page) = saved;
    let pal = crate::mac::pal();
    ui.painter().rect_filled(Rect::from_min_size(pos2(full.left() + half - 1.0, full.top()), vec2(2.0, full.height())), 0.0, pal.separator);
    // Clicking the right page makes it the page that the ribbon and the menus work on.
    let pressed = ui.input(|i| i.pointer.primary_pressed().then(|| i.pointer.interact_pos()).flatten());
    if pressed.is_some_and(|p| right.contains(p)) {
        if let Some(cur) = app.cur_page().map(|p| p.id) {
            app.split = Some(cur);
            app.go_later = Some(id2);
        }
    }
    let close = Rect::from_min_size(pos2(right.right() - 30.0, right.top() + 6.0), vec2(24.0, 24.0));
    if crate::mac::tool_button_at(ui, close, "×", "Geteilte Ansicht beenden") {
        app.split = None;
    }
}

pub fn page_area(app: &mut App, ui: &mut Ui) {
    let pal = crate::mac::pal();
    ui.painter().rect_filled(ui.max_rect(), 0.0, pal.page);
    // A locked section holds no readable pages, so this comes before looking for one.
    if let Some(sid) = app.cur_section().map(|s| s.id).filter(|s| app.is_locked(*s)) {
        ui.vertical_centered(|ui| {
            ui.add_space(120.0);
            ui.label(egui::RichText::new("🔒").size(40.0).color(pal.tertiary));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Dieser Abschnitt ist geschützt").font(crate::mac::semibold(17.0)).color(pal.label));
            ui.label(egui::RichText::new("Gib das Kennwort ein, um ihn zu öffnen.").color(pal.secondary));
            if let Some(h) = app.lib.secmeta.get(&sid).map(|m| m.hint.clone()).filter(|h| !h.is_empty()) {
                ui.label(egui::RichText::new(format!("Hinweis: {h}")).color(pal.secondary));
            }
            ui.add_space(10.0);
            let r = ui.add(TextEdit::singleline(&mut app.pw_entry).password(true).hint_text("Kennwort").desired_width(220.0));
            // Asked before focus is handed back below, which would hide that Enter was pressed.
            let entered = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            // Ready for typing right away, unless something else has the keyboard.
            if app.pw_dialog.is_none() && ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            ui.add_space(6.0);
            let go = crate::mac::push_button(ui, "Entsperren", crate::mac::ButtonKind::Primary).clicked() || entered;
            if go {
                let entry = app.pw_entry.clone();
                app.pw_error = !app.unlock(sid, &entry);
                app.pw_entry.clear();
            }
            if app.pw_error {
                ui.colored_label(Color32::from_rgb(0xD0, 0x30, 0x30), "Falsches Kennwort");
            }
        });
        return;
    }
    let Some((n, s, p)) = app.cur() else {
        ui.centered_and_justified(|ui| {
            ui.label(egui::RichText::new("Dieser Abschnitt hat noch keine Seiten.\n⌘N erstellt eine neue Seite.").size(15.0).color(pal.secondary));
        });
        return;
    };
    // Switching pages cross-fades the new page in instead of cutting hard.
    let pid = app.lib.notebooks[n].sections[s].pages[p].id;
    // A page whose file could not be read: read only, with a way to get at the raw text.
    if app.store.is_broken(pid) {
        let file = app.data_dir.join("bibliothek").join("seiten").join(format!("{pid}.json"));
        let mut rescue = false;
        ui.vertical_centered(|ui| {
            ui.add_space(120.0);
            ui.label(egui::RichText::new("Diese Seite lässt sich nicht lesen").font(crate::mac::semibold(17.0)).color(pal.label));
            ui.label(egui::RichText::new("Die Datei bleibt unverändert; Änderungen werden hier nicht gespeichert.").color(pal.secondary));
            ui.label(egui::RichText::new(file.display().to_string()).size(12.0).color(pal.tertiary));
            ui.add_space(10.0);
            rescue = crate::mac::push_button(ui, "Rohtext als neue Seite öffnen", crate::mac::ButtonKind::Primary).clicked();
        });
        if rescue {
            let raw: String = std::fs::read(&file).map(|d| String::from_utf8_lossy(&d).chars().take(200_000).collect()).unwrap_or_default();
            app.add_page(0, "Gerettete Seite (Rohtext)");
            app.new_container_with(Paragraph::new(&raw));
        }
        return;
    }
    let now = ui.input(|i| i.time);
    let key = Id::new(("page_fade", ui.id()));
    let (last, since) = ui.ctx().data(|d| d.get_temp::<(u64, f64)>(key)).unwrap_or((pid, -10.0));
    let since = if last != pid { now } else { since };
    ui.ctx().data_mut(|d| d.insert_temp(key, (pid, since)));
    let t = ((now - since) as f32 / crate::mac::dur(0.22).max(0.001)).clamp(0.0, 1.0);
    if t < 1.0 {
        ui.ctx().request_repaint();
        ui.multiply_opacity(crate::mac::ease_out(t));
    }

    let mut page = std::mem::replace(&mut app.lib.notebooks[n].sections[s].pages[p], Page::new(0, ""));
    draw_page(app, ui, &mut page);
    app.lib.notebooks[n].sections[s].pages[p] = page;
}

/// The page alone, as it is printed.
pub fn render_page(app: &mut App, ui: &mut Ui) {
    let Some(mut page) = app.cur_page().cloned() else { return };
    draw_page(app, ui, &mut page);
}

/// Steht `title` als eigenes Wort (oder eigene Wortfolge) im Text?
fn mentions(text: &str, title: &str) -> bool {
    text.match_indices(title).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + title.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// Titles of the pages that link to this one, and of those that only name it.
fn backlinks(app: &App, page: &Page) -> (Vec<(u64, String)>, Vec<(u64, String)>) {
    let (mut out, mut named) = (vec![], vec![]);
    if page.title.trim().is_empty() {
        return (out, named);
    }
    let title = page.title.trim().to_lowercase();
    let needle = format!("[[{title}]]");
    for nb in &app.lib.notebooks {
        for s in &nb.sections {
            if app.is_locked(s.id) {
                continue;
            }
            for p in &s.pages {
                if p.id == page.id {
                    continue;
                }
                let mut mentioned = false;
                let linked = p.items.iter().any(|c| {
                    matches!(&c.body, Body::Text { paras } if paras.iter().any(|q| {
                        let text = q.text.to_lowercase();
                        // Sehr kurze Titel („A“, „To“) kämen überall vor.
                        mentioned |= title.chars().count() >= 4 && mentions(&text, &title);
                        text.contains(&needle)
                    }))
                });
                if linked {
                    out.push((p.id, crate::app::page_title(p)));
                } else if mentioned {
                    named.push((p.id, crate::app::page_title(p)));
                }
            }
        }
    }
    (out, named)
}

fn luminance(col: Color32) -> f32 {
    0.299 * col.r() as f32 + 0.587 * col.g() as f32 + 0.114 * col.b() as f32
}

fn draw_page(app: &mut App, ui: &mut Ui, page: &mut Page) {
    app.maths = std::mem::take(&mut page.maths);
    let z = app.zoom;
    let _ctx = ui.ctx().clone();

    // Empty note containers disappear once they lose focus.
    let keep = app.prev_focus.map(|f| f.0);
    let want = app.want_focus.as_ref().map(|w| w.cid);
    let sel = app.selected;
    let mathc = app.math.as_ref().map(|m| m.0);
    let wantm = app.want_math;
    page.items.retain(|it| {
        !it.is_empty_text() || Some(it.id) == keep || Some(it.id) == want || Some(it.id) == sel || Some(it.id) == mathc || Some(it.id) == wantm
    });

    // The others of a selected group follow the one that was dragged (one frame behind).
    if let Some((from, d)) = app.group_move.take() {
        if app.group.contains(&from) {
            for it in page.items.iter_mut().filter(|it| it.id != from && app.group.contains(&it.id)) {
                it.x = (it.x + d.x).max(0.0);
                it.y = (it.y + d.y).max(0.0);
            }
        }
    }
    let dark = app.lib.settings.dark;
    let _ = dark;
    let pal = crate::mac::pal();
    // Without a page colour the page follows the (animated) appearance, so light/dark cross-fades.
    let (bg, text_color) = match page.color {
        Some(col) => {
            let bg = c(col);
            (bg, if luminance(bg) < 110.0 { Color32::WHITE } else { Color32::BLACK })
        }
        None => (pal.page, pal.page_text),
    };

    egui::Frame::none().fill(bg).show(ui, |ui| {
        ui.visuals_mut().text_cursor.stroke = EStroke::new(2.0_f32, pal.accent);
        ui.visuals_mut().override_text_color = Some(text_color);
        let mut area = egui::ScrollArea::both().id_salt(("page", page.id)).auto_shrink([false, false]);
        if let Some((ratio, mouse)) = app.zoom_anchor.take() {
            let sid = ui.make_persistent_id(Id::new(("page", page.id)));
            if let Some(st) = egui::scroll_area::State::load(ui.ctx(), sid) {
                let m = mouse - ui.available_rect_before_wrap().min;
                area = area.scroll_offset(((st.offset + m) * ratio - m).max(vec2(0.0, 0.0)));
            }
        }
        area.show(ui, |ui| {
                let mut numbered: Vec<(f32, f32, u64)> = page.items.iter().filter(|c| matches!(c.body, Body::Math { .. }) && page.looks.get(&c.id).is_some_and(|l| l.numbered)).map(|c| (c.y, c.x, c.id)).collect();
                numbered.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                app.eq_nums = numbered.iter().enumerate().map(|(i, (_, _, id))| (*id, i + 1)).collect();
                let mut ext = vec2(900.0, 700.0);
                for it in &page.items {
                    let h = app.heights.get(&it.id).copied().unwrap_or(40.0);
                    ext.x = ext.x.max(it.x + it.w + 200.0);
                    ext.y = ext.y.max(it.y + h + 300.0);
                }
                for s in &page.strokes {
                    for p in &s.pts {
                        ext.x = ext.x.max(p[0] + 150.0);
                        ext.y = ext.y.max(p[1] + 150.0);
                    }
                }
                let avail = ui.available_size();
                // The scroll area limits the offset to the content of the last frame. A little room beyond the page
                // lets zooming move the view (about the pointer) from the very first step on.
                let size = vec2((ext.x * z).max(avail.x * z.max(1.0)) + avail.x * 0.12, (ext.y * z).max(avail.y * z.max(1.0)) + avail.y * 0.12);
                let (rect, bg_resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
                let origin = rect.min;
                let vc = ui.clip_rect().center();
                app.view_center = [(vc.x - origin.x) / z, (vc.y - origin.y) / z];
                app.view_w = ui.clip_rect().width();
                let painter = ui.painter().clone();

                draw_lines(&painter, ui.clip_rect(), origin, z, page);
                draw_sheet(&painter, ui.clip_rect(), origin, z, page);
                draw_title(app, ui, origin, z, page, text_color);
                if bg_resp.secondary_clicked() {
                    use crate::commands::Cmd;
                    use crate::macos::{item, MItem};
                    crate::macos::popup(vec![
                        item("Einsetzen", Cmd::Paste),
                        MItem::Sep,
                        item("Neues Notizfeld", Cmd::InsertNote),
                        item("Tabelle", Cmd::InsertTable),
                        item("Bild …", Cmd::InsertImage),
                        item("PDF als Ausdruck …", Cmd::ImportPdf),
                        item("Formel", Cmd::InsertFormula),
                        item("Funktionsgraph", Cmd::InsertGraph),
                        MItem::Sep,
                        item("Seite als PDF exportieren …", Cmd::ExportPdf),
                        item("Drucken …", Cmd::Print),
                    ]);
                }

                // Jeder Klick auf die Seite hebt die Auswahl auf; das getroffene Element wählt sich beim
                // Loslassen selbst. Klicks in Menüs und Leisten darüber zählen nicht.
                let pressed = ui.input(|i| i.pointer.primary_pressed().then(|| i.pointer.interact_pos()).flatten());
                if pressed.is_some_and(|p| ui.clip_rect().contains(p) && ui.ctx().layer_id_at(p).map_or(true, |l| l == ui.layer_id())) {
                    let p = pressed.unwrap();
                    let shift = ui.input(|i| i.modifiers.shift);
                    if shift {
                        if let Some(s) = app.selected.filter(|s| !app.group.contains(s)) {
                            app.group.push(s);
                        }
                    } else {
                        let on_member = page.items.iter().any(|c| {
                            app.group.contains(&c.id) && Rect::from_min_size(origin + vec2(c.x, c.y) * z, vec2(c.w, app.heights.get(&c.id).copied().unwrap_or(30.0)) * z).expand(12.0).contains(p)
                        });
                        if !on_member {
                            app.group.clear();
                        }
                    }
                    // Handles of a selected picture stick out of it: pressing them keeps the selection.
                    let on_picture = app.selected.is_some_and(|s| {
                        page.items.iter().any(|c| {
                            c.id == s && matches!(c.body, Body::Image { h, .. } if Rect::from_min_size(origin + vec2(c.x, c.y) * z, vec2(c.w, h) * z).expand(34.0).contains(p))
                        })
                    });
                    if !on_picture {
                        app.selected = None;
                    }
                    if app.tool == Tool::Type {
                        app.sel_strokes.clear();
                    }
                }

                // Dragging a frame over empty paper selects the note containers it touches.
                if app.tool == Tool::Type && !app.printing {
                    if let (true, Some(a), Some(b)) = (bg_resp.dragged(), ui.input(|i| i.pointer.press_origin()), ui.input(|i| i.pointer.interact_pos())) {
                        let band = Rect::from_two_pos(a, b);
                        ui.painter().rect_filled(band, 2.0, style::accent().gamma_multiply(0.12));
                        ui.painter().rect_stroke(band, 2.0, EStroke::new(1.0_f32, style::accent()));
                        let hit: Vec<u64> = page
                            .items
                            .iter()
                            .filter(|c| Rect::from_min_size(origin + vec2(c.x, c.y) * z, vec2(c.w, app.heights.get(&c.id).copied().unwrap_or(30.0)) * z).intersects(band))
                            .map(|c| c.id)
                            .collect();
                        app.selected = hit.first().copied();
                        app.group = hit;
                    }
                }

                // Click on empty paper: new note container there.
                if app.tool == Tool::Type && bg_resp.clicked() {
                    app.selected = None;
                    app.math = None;
                    if let Some(pp) = bg_resp.interact_pointer_pos() {
                        let pp = (pp - origin) / z;
                        let cid = app.lib.new_id();
                        page.items.push(Container {
                            id: cid,
                            x: (pp.x - 4.0).max(0.0),
                            y: (pp.y - 10.0).max(100.0),
                            w: NEW_CONTAINER_W,
                            body: Body::Text { paras: vec![Paragraph::new("")] },
                        });
                        app.want_focus = Some(FocusReq { cid, para: 0, cursor: Some(0) });
                    }
                }

                app.chart_tables = page.items.iter().filter_map(|c| match &c.body { Body::Table { cells, style, .. } => Some((c.id, (cells.clone(), style.header))), _ => None }).collect();
                app.snap_rects = page.items.iter().map(|c| (c.id, c.x, c.y, c.w, app.heights.get(&c.id).copied().unwrap_or(30.0))).collect();
                draw_connectors(app, &painter, origin, z, page);
                for idx in 0..page.items.len() {
                    container(app, ui, &painter, origin, z, text_color, &mut page.items[idx], &mut page.looks);
                }
                draw_ink(app, &painter, origin, z, page);
                ink_input(app, ui, rect, origin, z, page);
                if app.tool == Tool::Type {
                    pick_stroke(app, ui, origin, z, page);
                }
                group_clipboard(app, ui, page);
                delete_selection(app, ui, page);
            });
    });
    page.maths = std::mem::take(&mut app.maths);
    // Only now: a formula pasted in this frame has its placeholder in the text since the text was drawn.
    page.tidy_maths();
}

/// Edge and page breaks of a fixed sheet size, dashed and quiet.
fn draw_sheet(painter: &egui::Painter, clip: Rect, origin: egui::Pos2, z: f32, page: &Page) {
    let Some(&(_, w, h)) = crate::model::SHEETS.get(page.size as usize).filter(|s| s.1 > 0.0) else { return };
    let col = crate::mac::pal().secondary.gamma_multiply(0.55);
    let stroke = EStroke::new(1.0_f32, col);
    let dashed = |a: egui::Pos2, b: egui::Pos2| {
        painter.extend(egui::Shape::dashed_line(&[a, b], stroke, 6.0, 4.0));
    };
    let x = origin.x + w * z;
    if x > clip.left() && x < clip.right() {
        dashed(pos2(x, clip.top().max(origin.y)), pos2(x, clip.bottom()));
    }
    let mut k = ((clip.top() - origin.y) / (h * z)).ceil().max(1.0) as i32;
    loop {
        let y = origin.y + k as f32 * h * z;
        if y > clip.bottom() {
            break;
        }
        dashed(pos2(clip.left().max(origin.x), y), pos2(x.min(clip.right()).max(origin.x), y));
        painter.text(pos2(x.min(clip.right()) - 6.0, y - 3.0), egui::Align2::RIGHT_BOTTOM, format!("Seite {}", k + 1), FontId::proportional(10.5), col);
        k += 1;
    }
}

fn draw_lines(painter: &egui::Painter, clip: Rect, origin: egui::Pos2, z: f32, page: &Page) {
    if page.lines == Lines::None {
        return;
    }
    let sp = page.lines.spacing() * z;
    // Rule line colour (estimated light blue); grid lines a little lighter.
    // Dezent: Die Linien sollen beim Schreiben helfen, ohne sich vor den Text zu drängen.
    let col = page.line_color.map(c).unwrap_or(Color32::from_rgb(0x9E, 0xC3, 0xE6)).gamma_multiply(0.5);
    // Erster Rasterpunkt im sichtbaren Bereich.
    let first = |from: f32, start: f32, step: f32| start + ((from - start) / step).ceil().max(0.0) * step;
    match page.lines {
        Lines::DotsSmall | Lines::Dots | Lines::DotsLarge => {
            // Stark verkleinert würde daraus eine graue Fläche.
            if sp < 6.0 {
                return;
            }
            let mut y = first(clip.top(), origin.y, sp);
            while y < clip.bottom() {
                let mut x = first(clip.left(), origin.x, sp);
                while x < clip.right() {
                    painter.circle_filled(pos2(x, y), (1.2 * z).clamp(0.8, 2.0), col);
                    x += sp;
                }
                y += sp;
            }
            return;
        }
        Lines::Millimeter => {
            // Jede 1-, 5- und 10-mm-Linie; die feinen nur, wenn sie noch zu sehen sind.
            let step = if sp < 3.0 { 5 } else { 1 };
            let weight = |i: i64| if i % 10 == 0 { 1.0 } else if i % 5 == 0 { 0.65 } else { 0.3 };
            for (from, to, start, upright) in [(clip.top(), clip.bottom(), origin.y, false), (clip.left(), clip.right(), origin.x, true)] {
                let mut i = ((from - start) / sp).ceil().max(0.0) as i64;
                i += (step - i % step) % step;
                while start + i as f32 * sp < to {
                    let v = start + i as f32 * sp;
                    let line = if upright { [pos2(v, clip.top()), pos2(v, clip.bottom())] } else { [pos2(clip.left(), v), pos2(clip.right(), v)] };
                    painter.line_segment(line, EStroke::new(1.0_f32, col.gamma_multiply(weight(i))));
                    i += step;
                }
            }
            return;
        }
        Lines::Music => {
            let gap = 8.0 * z;
            let start = origin.y + 120.0 * z;
            let mut y = start + ((clip.top() - start) / sp).floor().max(0.0) * sp;
            while y < clip.bottom() {
                for k in 0..5 {
                    let v = y + k as f32 * gap;
                    painter.line_segment([pos2(clip.left(), v), pos2(clip.right(), v)], EStroke::new(1.0_f32, col));
                }
                y += sp;
            }
            return;
        }
        _ => {}
    }
    let stroke = EStroke::new(1.0_f32, if page.lines.is_grid() { col.gamma_multiply(0.7) } else { col });
    let start_y = if page.lines.is_grid() { origin.y } else { origin.y + 120.0 * z };
    let mut y = start_y + ((clip.top() - start_y) / sp).ceil().max(0.0) * sp;
    while y < clip.bottom() {
        painter.line_segment([pos2(clip.left(), y), pos2(clip.right(), y)], stroke);
        y += sp;
    }
    if page.lines.is_grid() {
        let mut x = origin.x + ((clip.left() - origin.x) / sp).ceil().max(0.0) * sp;
        while x < clip.right() {
            painter.line_segment([pos2(x, clip.top()), pos2(x, clip.bottom())], stroke);
            x += sp;
        }
    } else {
        // Margin line of ruled paper.
        let x = origin.x + 36.0 * z;
        painter.line_segment([pos2(x, clip.top()), pos2(x, clip.bottom())], EStroke::new(1.0_f32, Color32::from_rgb(0xF0, 0x9A, 0x9A)));
    }
}

fn draw_title(app: &mut App, ui: &mut Ui, origin: egui::Pos2, z: f32, page: &mut Page, text_color: Color32) {
    let classic = crate::skin::classic();
    let font = FontId::new((if classic { 18.2 } else { 20.0 }) * PT_TO_PX * z, family_for(Fam::Light, false, false).0);
    let tw = ui.fonts(|f| f.layout_no_wrap(page.title.clone(), font.clone(), text_color).size().x);
    let w = (tw + 30.0 * z).max((if classic { 252.6 } else { 380.0 }) * z);
    let r = Rect::from_min_size(origin + (if classic { vec2(44.65, 19.7) } else { vec2(48.0, 36.0) }) * z, vec2(w, 20.0 * PT_TO_PX * z * 1.35));
    let id = Id::new(("title", page.id));
    if app.focus_title {
        app.focus_title = false;
        ctx_focus(ui, id);
    }
    ui.allocate_new_ui(UiBuilder::new().max_rect(r), |ui| {
        let out = TextEdit::singleline(&mut page.title)
            .interactive(crate::app::text_selection_allowed(app.tool))
            .id(id)
            .frame(false)
            .font(font)
            .text_color(text_color)
            .hint_text("Seitentitel")
            .margin(Margin::ZERO)
            .desired_width(w)
            .show(ui);
        if out.response.lost_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            line_under_title(app, page);
        }
    });
    let painter = ui.painter();
    let pal = crate::mac::pal();
    let line_x = if classic { r.left() - 11.35 * z } else { r.left() };
    painter.line_segment([pos2(line_x, r.bottom() + 3.0 * z), pos2(r.right(), r.bottom() + 3.0 * z)], EStroke::new(1.0_f32, if classic { pal.secondary.gamma_multiply(0.8) } else { pal.separator }));
    let small = FontId::new((if classic { 9.08 } else { 10.0 }) * PT_TO_PX * z, if classic { family_for(Fam::Body, false, false).0 } else { egui::FontFamily::Proportional });
    let meta = pal.secondary;
    let d = painter.text(pos2(r.left(), r.bottom() + 9.0 * z), egui::Align2::LEFT_TOP, date_text(page.created), small.clone(), meta);
    let t = painter.text(pos2(d.right() + (if classic { 28.8 } else { 24.0 }) * z, d.top()), egui::Align2::LEFT_TOP, time_text(page.created), small.clone(), meta);
    if !page.props.is_empty() {
        let mut px = r.left();
        for (name, value) in &page.props {
            let label = if value.is_empty() { name.clone() } else { format!("{name}: {value}") };
            let galley = painter.layout_no_wrap(label.clone(), small.clone(), pal.label);
            let chip = Rect::from_min_size(pos2(px, d.bottom() + 5.0 * z), galley.size() + vec2(12.0, 4.0) * z);
            let resp = ui.interact(chip, Id::new(("prop", page.id, name.as_str())), Sense::click());
            painter.rect_filled(chip, 8.0 * z, if resp.hovered() { pal.hover } else { pal.group });
            painter.galley(chip.min + vec2(6.0, 2.0) * z, galley, pal.label);
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.pending_cmd = Some(crate::commands::Cmd::PageProps);
            }
            px = chip.right() + 6.0 * z;
        }
    }
    let (links, named) = if app.printing {
        Default::default()
    } else {
        // Looking through every page for links is not needed in every frame: it is redone when something was edited, or after a second.
        let pages: usize = app.lib.notebooks.iter().flat_map(|n| n.sections.iter()).map(|s| s.pages.len()).sum();
        let stamp = app.last_change.to_bits();
        let now = ui.input(|i| i.time);
        match &app.backlink_cache {
            Some((id, st, n, at, l, m)) if *id == page.id && *st == stamp && *n == pages && now - *at < 1.0 => (l.clone(), m.clone()),
            _ => {
                let (l, m) = backlinks(app, page);
                app.backlink_cache = Some((page.id, stamp, pages, now, l.clone(), m.clone()));
                (l, m)
            }
        }
    };
    let mut x = t.right() + 24.0 * z;
    for (label, list, color) in [("Verlinkt von:", links, pal.accent), ("Erwähnt in:", named, meta)] {
        if list.is_empty() {
            continue;
        }
        x = painter.text(pos2(x, d.top()), egui::Align2::LEFT_TOP, label, small.clone(), meta).right() + 6.0 * z;
        for (id, title) in list.into_iter().take(6) {
            let r = painter.text(pos2(x, d.top()), egui::Align2::LEFT_TOP, &title, small.clone(), color);
            let resp = ui.interact(r, Id::new(("backlink", page.id, id)), Sense::click());
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.go_later = Some(id);
            }
            x = r.right() + 12.0 * z;
        }
        x += 12.0 * z;
    }
}

/// Return in the title: a new note right below it, or a new first line in the one already there.
fn line_under_title(app: &mut App, page: &mut Page) {
    const TOP: f32 = 118.0;
    let there = page.items.iter_mut().find(|c| c.y < TOP + 34.0 && c.x < 48.0 + NEW_CONTAINER_W && c.x + c.w > 48.0);
    match there {
        Some(Container { id, body: Body::Text { paras }, .. }) => {
            if paras.first().is_some_and(|p| !p.text.is_empty()) {
                paras.insert(0, Paragraph::new(""));
            }
            app.want_focus = Some(FocusReq { cid: *id, para: 0, cursor: Some(0) });
        }
        other => {
            // A table or picture sits there: everything moves down one line to make room.
            if other.is_some() {
                page.items.iter_mut().for_each(|c| c.y += 40.0);
            }
            let cid = app.lib.new_id();
            page.items.push(Container { id: cid, x: 48.0, y: TOP, w: NEW_CONTAINER_W, body: Body::Text { paras: vec![Paragraph::new("")] } });
            app.want_focus = Some(FocusReq { cid, para: 0, cursor: Some(0) });
        }
    }
}

fn ctx_focus(ui: &Ui, id: Id) {
    ui.memory_mut(|m| m.request_focus(id));
}

#[allow(clippy::too_many_arguments)]
/// Standard guides of the page: left edge of the writing position (under the title) and top margins.
const STD_GUIDE_X: f32 = 48.0;
const STD_GUIDES_Y: [f32; 2] = [24.0, 104.0];

fn container(
    app: &mut App,
    ui: &mut Ui,
    painter: &egui::Painter,
    origin: egui::Pos2,
    z: f32,
    text_color: Color32,
    cont: &mut Container,
    page_looks: &mut std::collections::BTreeMap<u64, crate::model::CardLook>,
) {
    let fill_slot = painter.add(Shape::Noop);
    let pos = origin + vec2(cont.x, cont.y) * z;
    let is_math = matches!(cont.body, Body::Math { .. });
    let w = if is_math { 2000.0 * z } else { cont.w * z };
    let prev_h = app.heights.get(&cont.id).copied().unwrap_or(24.0) * z;
    let hover_zone = Rect::from_min_size(pos, vec2(w, prev_h)).expand(12.0);
    let hovered = ui.rect_contains_pointer(hover_zone);
    let active = app.prev_focus.map(|f| f.0) == Some(cont.id)
        || app.last_cell.map(|f| f.0) == Some(cont.id)
        || app.selected == Some(cont.id);

    let max = Rect::from_min_size(pos, vec2(w, 100_000.0));
    let mut moved = Vec2::ZERO;
    let resp = ui
        .allocate_new_ui(UiBuilder::new().max_rect(max).id_salt(("cont", cont.id)), |ui| {
            ui.set_max_width(w);
            let cid = cont.id;
            match &mut cont.body {
                Body::Math { row } => math_body(app, ui, cid, row, z, text_color),
                Body::Text { paras } => {
                    ui.set_min_width(w);
                    text_body(app, ui, cid, paras, z, text_color);
                }
                Body::Table { cells, widths, borders, style } => {
                    let before: f32 = widths.iter().sum();
                    table_body(app, ui, cid, cells, widths, *borders, style, z, text_color);
                    // Das Feld wächst und schrumpft mit den Spalten.
                    cont.w += widths.iter().sum::<f32>() - before;
                }
                Body::File { file, name, size } => file_body(app, ui, cid, file, name, *size, w, z),
                Body::Image { file, h, caption, .. } => moved = image_body(app, ui, cid, file, w, *h * z, caption, z, page_looks.get(&cid).copied().unwrap_or_default()),
                Body::Embed { page, h } => embed_body(app, ui, cid, *page, w, *h * z, z, text_color),
                Body::Web { url, h } => web_body(app, ui, cid, url, w, *h * z, z, page_looks.get(&cid).map_or(0, |l| l.web_nav)),
                Body::Chart { source, kind, h } => chart_body(app, ui, cid, *source, *kind, w, *h * z, z, text_color),
                Body::Graph { expr, h, range, center } => graph_body(app, ui, cid, expr, range, center, w, *h * z, z, text_color),
            }
        })
        .response;
    if moved != Vec2::ZERO {
        cont.x = (cont.x + moved.x / z).max(0.0);
        cont.y = (cont.y + moved.y / z).max(0.0);
    }
    let real_h = resp.rect.height().max(12.0 * z);
    app.heights.insert(cont.id, real_h / z);

    let fw = if is_math { resp.rect.width() } else { w.max(resp.rect.width()) };
    let frame = Rect::from_min_size(pos, vec2(fw, real_h)).expand2(vec2(5.0, 3.0));
    let dk = luminance(text_color) > 128.0;
    let bar = Rect::from_min_max(pos2(frame.left(), frame.top() - 10.0), pos2(frame.right(), frame.top()));
    let bar_resp = ui.interact(bar, Id::new(("cbar", cont.id)), Sense::click_and_drag());
    let edge = Rect::from_min_max(pos2(frame.right() - 2.0, frame.top()), pos2(frame.right() + 6.0, frame.bottom()));
    let edge_resp = ui.interact(edge, Id::new(("cedge", cont.id)), Sense::drag());

    let show = !app.printing && (hovered || active || app.lib.settings.always_show_containers || bar_resp.dragged() || edge_resp.dragged());
    // Note frames fade in on hover instead of popping; a rounded handle with a grip sits on top.
    let vis = crate::mac::anim(ui.ctx(), Id::new(("cvis", cont.id)), show && app.tool == Tool::Type, 0.16);
    if vis > 0.0 {
        let line = if dk { Color32::from_gray(0x55) } else { Color32::from_rgb(0xD6, 0xD6, 0xDB) };
        let handle = if dk { Color32::from_gray(0x3C) } else { Color32::from_rgb(0xEC, 0xEC, 0xF0) };
        let hb = bar_resp.hovered() || bar_resp.dragged();
        let handle = if hb { crate::mac::mix_col(handle, style::accent(), 0.25) } else { handle };
        painter.rect_stroke(frame, 6.0, EStroke::new(1.0_f32, line.gamma_multiply(vis)));
        painter.rect_filled(bar, egui::Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 }, handle.gamma_multiply(vis));
        let grip = if dk { Color32::from_gray(0x8A) } else { Color32::from_gray(0x9A) };
        for i in -1..=1 {
            painter.circle_filled(bar.center() + vec2(i as f32 * 5.0, 0.0), 1.2, grip.gamma_multiply(vis));
        }
    }
    if let Some(look) = page_looks.get(&cont.id) {
        if let Some(f) = look.fill {
            // On a dark page the light colours are dimmed so that the text stays readable.
            let col = if dk { Color32::from_rgb((f[0] as f32 * 0.32) as u8, (f[1] as f32 * 0.32) as u8, (f[2] as f32 * 0.32) as u8) } else { c(f) };
            painter.set(fill_slot, Shape::rect_filled(frame, 6.0, col));
        }
        if look.border {
            painter.rect_stroke(frame, 6.0, EStroke::new(1.2_f32, if dk { Color32::from_gray(0x77) } else { Color32::from_gray(0x9A) }));
        }
    }
    if app.reveal == Some(cont.id) {
        app.reveal = None;
        ui.scroll_to_rect(frame, Some(egui::Align::Center));
    }
    if let Some(n) = app.eq_nums.get(&cont.id) {
        painter.text(pos2(frame.right() + 12.0 * z, frame.center().y), egui::Align2::LEFT_CENTER, format!("({n})"), FontId::proportional(14.0 * z), text_color);
    }
    if app.selected == Some(cont.id) || app.group.contains(&cont.id) {
        let rot = page_looks.get(&cont.id).map_or(0.0, |l| l.rot);
        if rot != 0.0 && app.selected == Some(cont.id) && matches!(cont.body, Body::Image { .. }) {
            if let Body::Image { h, .. } = &cont.body {
                // The frame turns with the picture.
                let img = Rect::from_min_size(pos, vec2(w, *h * z)).expand(1.0);
                let (sn, cs) = rot.sin_cos();
                let m = img.center();
                let tr = |p: egui::Pos2| { let d = p - m; pos2(m.x + d.x * cs - d.y * sn, m.y + d.x * sn + d.y * cs) };
                let pts = vec![tr(img.left_top()), tr(img.right_top()), tr(img.right_bottom()), tr(img.left_bottom())];
                painter.add(Shape::closed_line(pts, EStroke::new(2.0_f32, style::accent())));
            }
        } else {
            painter.rect_stroke(frame.expand(1.0), 7.0, EStroke::new(2.0_f32, style::accent()));
        }
    }
    if bar_resp.hovered() || bar_resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Move);
    }
    if edge_resp.hovered() || edge_resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if bar_resp.dragged() {
        let d = bar_resp.drag_delta() / z;
        // The pointer's own position is kept apart, so snapping does not make the container stick.
        let raw_id = Id::new(("snap_raw", cont.id));
        let raw: egui::Pos2 = ui.data(|x| x.get_temp(raw_id)).unwrap_or(pos2(cont.x, cont.y));
        let raw = pos2((raw.x + d.x).max(0.0), (raw.y + d.y).max(0.0));
        ui.data_mut(|x| x.insert_temp(raw_id, raw));
        let (before_x, before_y) = (cont.x, cont.y);
        let me_w = cont.w;
        let me_h = app.heights.get(&cont.id).copied().unwrap_or(30.0);
        let near = 7.0 / z;
        // (position of the container, line it snapped to, distance)
        let mut best_x: Option<(f32, f32, f32)> = None;
        let mut best_y: Option<(f32, f32, f32)> = None;
        let mut try_x = |mine: f32, off: f32, line: f32| {
            let dist = (mine - line).abs();
            if dist < near && best_x.map_or(true, |b| dist < b.2) {
                best_x = Some((line - off, line, dist));
            }
        };
        let mut try_y_list: Vec<(f32, f32, f32)> = vec![];
        // Standard guides: where text starts under the title, and the top margin.
        try_x(raw.x, 0.0, STD_GUIDE_X);
        for line in STD_GUIDES_Y {
            try_y_list.push((raw.y, 0.0, line));
        }
        if !ui.input(|i| i.modifiers.alt) {
            for &(id, ox, oy, ow, oh) in &app.snap_rects {
                if id == cont.id || app.group.contains(&id) {
                    continue;
                }
                // Left, middle and right edges of mine against those of the other.
                for (mine, off) in [(raw.x, 0.0), (raw.x + me_w / 2.0, me_w / 2.0), (raw.x + me_w, me_w)] {
                    for line in [ox, ox + ow / 2.0, ox + ow] {
                        try_x(mine, off, line);
                    }
                }
                for (mine, off) in [(raw.y, 0.0), (raw.y + me_h / 2.0, me_h / 2.0), (raw.y + me_h, me_h)] {
                    for line in [oy, oy + oh / 2.0, oy + oh] {
                        try_y_list.push((mine, off, line));
                    }
                }
            }
        } else {
            best_x = None;
            try_y_list.clear();
        }
        for (mine, off, line) in try_y_list {
            let dist = (mine - line).abs();
            if dist < near && best_y.map_or(true, |b| dist < b.2) {
                best_y = Some((line - off, line, dist));
            }
        }
        cont.x = best_x.map_or(raw.x, |b| b.0).max(0.0);
        cont.y = best_y.map_or(raw.y, |b| b.0).max(0.0);
        // A tap on the trackpad when a new line is caught.
        let snap_id = Id::new(("snap_last", cont.id));
        let now_snap = (best_x.map(|b| b.1.round() as i32), best_y.map(|b| b.1.round() as i32));
        let last: (Option<i32>, Option<i32>) = ui.data(|x| x.get_temp(snap_id)).unwrap_or((None, None));
        if now_snap != last && (now_snap.0.is_some() && now_snap.0 != last.0 || now_snap.1.is_some() && now_snap.1 != last.1) {
            crate::macos::haptic_align();
        }
        ui.data_mut(|x| x.insert_temp(snap_id, now_snap));
        // Guides: the standard ones stay faintly visible while dragging, caught ones are drawn firmly.
        let guide = |vertical: bool, line: f32, strong: bool| {
            let col = style::accent().gamma_multiply(if strong { 0.9 } else { 0.28 });
            let (a, b) = if vertical { (origin + vec2(line, 0.0) * z, origin + vec2(line, 6000.0) * z) } else { (origin + vec2(0.0, line) * z, origin + vec2(6000.0, line) * z) };
            painter.extend(Shape::dashed_line(&[a, b], EStroke::new(if strong { 1.5 } else { 1.0_f32 }, col), 5.0, 4.0));
        };
        guide(true, STD_GUIDE_X, best_x.is_some_and(|b| b.1 == STD_GUIDE_X));
        for line in STD_GUIDES_Y {
            guide(false, line, best_y.is_some_and(|b| b.1 == line));
        }
        for (v, vertical) in [(best_x, true), (best_y, false)] {
            if let Some((_, line, _)) = v {
                guide(vertical, line, true);
            }
        }
        let d = vec2(cont.x - before_x, cont.y - before_y);
        let d = if app.group.contains(&cont.id) { d } else { d };
        if app.group.contains(&cont.id) {
            let (f, old) = app.group_move.take().filter(|m| m.0 == cont.id).unwrap_or((cont.id, Vec2::ZERO));
            app.group_move = Some((f, old + d));
        }
    }
    if !bar_resp.dragged() {
        ui.data_mut(|x| x.remove::<egui::Pos2>(Id::new(("snap_raw", cont.id))));
    }
    if bar_resp.clicked() || bar_resp.drag_started() {
        if ui.input(|i| i.modifiers.shift) {
            // ⇧ adds the container to the group, or takes it out again.
            if let Some(i) = app.group.iter().position(|g| *g == cont.id) {
                app.group.remove(i);
            } else {
                app.group.push(cont.id);
            }
        }
        select(app, ui, cont.id);
    }
    if edge_resp.dragged() {
        let new_w = (cont.w + edge_resp.drag_delta().x / z).max(60.0);
        let ratio = new_w / cont.w.max(1.0);
        match &mut cont.body {
            Body::Table { widths, .. } => widths.iter_mut().for_each(|x| *x *= ratio),
            Body::Image { h, .. } | Body::Graph { h, .. } | Body::Chart { h, .. } => *h *= ratio,
            _ => {}
        }
        cont.w = new_w;
    }
    // Right click on the handle, or anywhere on a picture, file or plot: the macOS menu.
    let body_menu = matches!(cont.body, Body::Image { .. } | Body::File { .. } | Body::Graph { .. } | Body::Chart { .. })
        && ui.input(|i| i.pointer.secondary_clicked())
        && ui.rect_contains_pointer(frame);
    // A selected picture: handles at corners and sides scale it, the one above turns it.
    if app.selected == Some(cont.id) && app.tool == Tool::Type && !app.printing {
        // A file with a picture (video, document): a handle at the right edge sets the width.
        if let Body::File { .. } = &cont.body {
            let at = pos2(frame.right(), frame.center().y);
            let r = ui.interact(Rect::from_center_size(at, vec2(14.0, 14.0)), Id::new(("fileh", cont.id)), Sense::drag());
            painter.rect_filled(Rect::from_center_size(at, vec2(8.0, 8.0)), 2.0, Color32::WHITE);
            painter.rect_stroke(Rect::from_center_size(at, vec2(8.0, 8.0)), 2.0, EStroke::new(1.5_f32, style::accent()));
            if r.hovered() || r.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
            if r.dragged() {
                cont.w = (cont.w + r.drag_delta().x / z).clamp(160.0, 1400.0);
            }
        }
        // A web page: the corner at the bottom right sets width and height.
        if let Body::Web { h, .. } = &mut cont.body {
            let at = pos2(frame.right(), pos.y + *h * z);
            let r = ui.interact(Rect::from_center_size(at, vec2(16.0, 16.0)), Id::new(("webh", cont.id)), Sense::drag());
            painter.rect_filled(Rect::from_center_size(at, vec2(9.0, 9.0)), 2.0, Color32::WHITE);
            painter.rect_stroke(Rect::from_center_size(at, vec2(9.0, 9.0)), 2.0, EStroke::new(1.5_f32, style::accent()));
            if r.hovered() || r.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe);
            }
            if r.dragged() {
                cont.w = (cont.w + r.drag_delta().x / z).clamp(200.0, 1400.0);
                *h = (*h + r.drag_delta().y / z).clamp(120.0, 1400.0);
            }
        }
        if let Body::Image { h, .. } = &mut cont.body {
            let img = Rect::from_min_size(pos, vec2(w, *h * z));
            let acc = style::accent();
            let rot = page_looks.get(&cont.id).map_or(0.0, |l| l.rot);
            let (sn, cs) = rot.sin_cos();
            let ctr = img.center();
            let turn = |p: egui::Pos2| { let d = p - ctr; pos2(ctr.x + d.x * cs - d.y * sn, ctr.y + d.x * sn + d.y * cs) };
            let mut grow = 0.0f32;
            let mut anchor = (0.0f32, 0.0f32);
            for (k, (fx, fy)) in [(0.0f32, 0.0f32), (0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (1.0, 1.0), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)].into_iter().enumerate() {
                let at = turn(pos2(img.left() + img.width() * fx, img.top() + img.height() * fy));
                let hit = Rect::from_center_size(at, vec2(12.0, 12.0));
                let r = ui.interact(hit, Id::new(("imgh", cont.id, k)), Sense::drag());
                painter.rect_filled(Rect::from_center_size(at, vec2(8.0, 8.0)), 2.0, Color32::WHITE);
                painter.rect_stroke(Rect::from_center_size(at, vec2(8.0, 8.0)), 2.0, EStroke::new(1.5_f32, acc));
                if r.hovered() || r.dragged() {
                    ui.ctx().set_cursor_icon(match k {
                        0 | 4 => CursorIcon::ResizeNwSe,
                        2 | 6 => CursorIcon::ResizeNeSw,
                        1 | 5 => CursorIcon::ResizeVertical,
                        _ => CursorIcon::ResizeHorizontal,
                    });
                }
                if r.dragged() {
                    let d0 = r.drag_delta();
                    // Undo the picture's turn so that the drag follows its own axes.
                    let d = vec2(d0.x * cs + d0.y * sn, -d0.x * sn + d0.y * cs);
                    // Outwards is bigger: the sign follows the side the handle sits on.
                    let (sx, sy) = ((fx - 0.5) * 2.0, (fy - 0.5) * 2.0);
                    let along = if sx != 0.0 && sy != 0.0 { (d.x * sx + d.y * sy * (w / (*h * z).max(1.0))) / 2.0 } else if sx != 0.0 { d.x * sx } else { d.y * sy * (w / (*h * z).max(1.0)) };
                    grow = along / z;
                    anchor = (fx, fy);
                }
            }
            if grow != 0.0 {
                let new_w = (cont.w + grow).max(40.0);
                let ratio = new_w / cont.w.max(1.0);
                let new_h = *h * ratio;
                // The side opposite the handle stays where it is.
                if anchor.0 < 0.5 {
                    cont.x -= new_w - cont.w;
                } else if anchor.0 == 0.5 {
                    cont.x -= (new_w - cont.w) / 2.0;
                }
                if anchor.1 < 0.5 {
                    cont.y -= new_h - *h;
                }
                cont.w = new_w;
                *h = new_h;
            }
            // Rotation handle above the top edge.
            let knob = turn(pos2(img.center().x, img.top() - 26.0));
            painter.line_segment([turn(pos2(img.center().x, img.top())), knob], EStroke::new(1.0_f32, acc));
            painter.circle_filled(knob, 5.0, Color32::WHITE);
            painter.circle_stroke(knob, 5.0, EStroke::new(1.5_f32, acc));
            let rr = ui.interact(Rect::from_center_size(knob, vec2(16.0, 16.0)), Id::new(("imgrot", cont.id)), Sense::drag());
            if rr.hovered() || rr.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            if rr.dragged() {
                if let Some(pp) = ui.input(|i| i.pointer.interact_pos()) {
                    let v = pp - img.center();
                    let mut a = v.y.atan2(v.x) + std::f32::consts::FRAC_PI_2;
                    // ⇧ snaps to 15°.
                    if ui.input(|i| i.modifiers.shift) {
                        let step = std::f32::consts::PI / 12.0;
                        a = (a / step).round() * step;
                    }
                    let l = page_looks.entry(cont.id).or_default();
                    l.rot = if a.abs() < 0.02 { 0.0 } else { a };
                }
            }
        }
    }
    if bar_resp.secondary_clicked() || body_menu {
        app.selected = Some(cont.id);
        let id = cont.id;
        let menu = app.card_menu_for(id, &cont.body);
        crate::macos::popup(menu);
    }
}

/// Wählt ein Notizfeld aus und nimmt dem Text den Fokus, damit die Rücktaste das Feld löscht.
fn select(app: &mut App, ui: &Ui, cid: u64) {
    app.selected = Some(cid);
    app.math = None;
    ui.memory_mut(|m| {
        if let Some(f) = m.focused() {
            m.surrender_focus(f);
        }
    });
}

fn stroke_bounds(page: &Page, sel: &[usize], origin: egui::Pos2, z: f32) -> Option<Rect> {
    let mut r: Option<Rect> = None;
    for &i in sel {
        for p in page.strokes.get(i).map(|s| s.pts.as_slice()).unwrap_or(&[]) {
            let pt = origin + vec2(p[0], p[1]) * z;
            let one = Rect::from_min_max(pt, pt);
            r = Some(r.map(|x| x.union(one)).unwrap_or(one));
        }
    }
    r.map(|x| x.expand(8.0))
}

/// Im Schreibmodus wählt ein einfacher Klick auf einen Strich diesen aus.
fn pick_stroke(app: &mut App, ui: &mut Ui, origin: egui::Pos2, z: f32, page: &mut Page) {
    let over = ui.input(|i| i.pointer.interact_pos()).filter(|p| ui.clip_rect().contains(*p));
    if let Some(p) = over {
        let at = (p - origin) / z;
        // Der oberste Strich zuerst.
        let hit = page.strokes.iter().rposition(|s| crate::ink::hits(s, [at.x, at.y], 5.0 / z));
        let dragging = ui.data(|d| d.get_temp::<bool>(Id::new("stroke_dragging"))).unwrap_or(false);
        // Während des Ziehens bleibt das Feld unter dem Zeiger, auch wenn der Strich ihm hinterherhinkt.
        let hit = hit.or_else(|| dragging.then(|| app.sel_strokes.first().copied()).flatten());
        if let Some(hit) = hit {
            // Zuletzt angelegt und damit oben: Notizfelder und Papier darunter bekommen den Klick nicht.
            let r = ui.interact(Rect::from_center_size(p, vec2(6.0, 6.0)), Id::new("stroke_pick"), Sense::click_and_drag());
            if r.drag_started() && !app.sel_strokes.contains(&hit) {
                app.selected = None;
                app.math = None;
                app.sel_strokes = vec![hit];
            }
            if r.dragged() {
                ui.data_mut(|d| d.insert_temp(Id::new("stroke_dragging"), true));
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                let d = r.drag_delta() / z;
                for &i in &app.sel_strokes {
                    if let Some(s) = page.strokes.get_mut(i) {
                        s.pts.iter_mut().for_each(|q| {
                            q[0] += d.x;
                            q[1] += d.y;
                        });
                    }
                }
            } else if dragging {
                ui.data_mut(|d| d.insert_temp(Id::new("stroke_dragging"), false));
            }
            if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.selected = None;
                app.math = None;
                app.sel_strokes = vec![hit];
                ui.memory_mut(|m| {
                    if let Some(f) = m.focused() {
                        m.surrender_focus(f);
                    }
                });
            }
        }
    }
    if let Some(b) = stroke_bounds(page, &app.sel_strokes, origin, z) {
        ui.painter().rect_stroke(b, 6.0, EStroke::new(1.5_f32, style::accent()));
        crate::ink::selection_bar(ui.ctx(), b, page, &mut app.sel_strokes);
    }
}

/// Notes picked together (frame over the paper, ⌘A a third time): copy and cut take all their text.
fn group_clipboard(app: &mut App, ui: &Ui, page: &mut Page) {
    if std::mem::take(&mut app.select_all_page) {
        app.group = page.items.iter().map(|c| c.id).collect();
        app.selected = app.group.first().copied();
        app.para_sel = None;
        if let Some(f) = ui.memory(|m| m.focused()) {
            ui.memory_mut(|m| m.surrender_focus(f));
        }
    }
    if app.group.len() < 2 || ui.memory(|m| m.focused().is_some()) || app.math.is_some() {
        return;
    }
    let (copy, cut) = ui.input(|i| (i.events.iter().any(|e| matches!(e, egui::Event::Copy)), i.events.iter().any(|e| matches!(e, egui::Event::Cut))));
    if !copy && !cut {
        return;
    }
    let mut picked: Vec<&Container> = page.items.iter().filter(|c| app.group.contains(&c.id)).collect();
    picked.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap_or(std::cmp::Ordering::Equal));
    let text = picked.iter().map(|c| c.plain_text(&page.maths)).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n\n");
    ui.ctx().copy_text(text);
    if cut {
        let ids = std::mem::take(&mut app.group);
        page.items.retain(|c| !ids.contains(&c.id));
        app.selected = None;
    }
}

/// Rücktaste und Entf löschen die Auswahl, solange kein Text bearbeitet wird.
/// Hier und nicht bei den Kurzbefehlen, damit sich das Löschen rückgängig machen lässt.
fn delete_selection(app: &mut App, ui: &Ui, page: &mut Page) {
    let typing = ui.memory(|m| m.focused().is_some());
    if typing || app.math.is_some() || !ui.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)) {
        return;
    }
    if !app.sel_strokes.is_empty() {
        let sel = std::mem::take(&mut app.sel_strokes);
        let mut idx = 0;
        page.strokes.retain(|_| {
            let keep = !sel.contains(&idx);
            idx += 1;
            keep
        });
    } else if let Some(id) = app.selected.take() {
        let group = std::mem::take(&mut app.group);
        page.items.retain(|c| c.id != id && !group.contains(&c.id));
    }
}

/// Vorschläge zum gerade Getippten anzeigen und die Wahl einsetzen.
fn suggest(app: &mut App, ctx: &egui::Context, key: (u64, usize), para: &mut Paragraph, out: &egui::text_edit::TextEditOutput) {
    let mine = app.completion.as_ref().is_some_and(|o| o.key == key);
    if out.response.has_focus() {
        let cursor = out.cursor_range.filter(|r| r.primary.ccursor.index == r.secondary.ccursor.index).map(|r| r.primary.ccursor.index);
        let found = cursor.and_then(|c| crate::complete::trigger(&para.text, c).map(|t| (t, c)));
        match found {
            Some(((start, query, kind), cursor)) if !app.printing && para.style != ParaStyle::Code => {
                let same = app.completion.as_ref().filter(|o| mine && o.start == start && o.kind == kind);
                let pick = same.filter(|o| o.query == query).map_or(0, |o| o.pick);
                let (accept, dismissed, hovered) = same.map_or((false, false, false), |o| (o.accept, o.dismissed, o.hovered));
                app.completion = Some(crate::complete::Open { key, start, cursor, kind, query, pick, accept, dismissed, hovered });
            }
            _ if mine => app.completion = None,
            _ => {}
        }
    } else if mine && !app.completion.as_ref().is_some_and(|o| o.hovered || o.dismissed) {
        app.completion = None;
    }
    let Some(mut open) = app.completion.take() else { return };
    if open.key != key || open.dismissed {
        app.completion = Some(open);
        return;
    }
    let list = crate::complete::items(app, open.kind, &open.query);
    if list.is_empty() {
        open.accept = false;
        app.completion = Some(open);
        return;
    }
    open.pick = open.pick.min(list.len() - 1);
    let at = out.cursor_range.map(|r| out.galley.pos_from_cursor(&r.primary).left_bottom()).unwrap_or_else(|| out.galley.rect.left_bottom());
    let clicked = crate::complete::popup(ctx, &mut open, out.galley_pos + at.to_vec2() + vec2(0.0, 4.0), &list);
    let chosen = clicked.or_else(|| std::mem::take(&mut open.accept).then_some(open.pick));
    match chosen {
        Some(n) => {
            let (cursor, cmd) = crate::complete::apply(para, open.start, open.cursor, &list[n].2);
            app.want_focus = Some(FocusReq { cid: key.0, para: key.1, cursor: Some(cursor) });
            app.pending_cmd = cmd;
            ctx.request_repaint();
        }
        None => app.completion = Some(open),
    }
}

/// The set formulas of one piece of text.
#[derive(Default)]
struct Inline {
    set: std::collections::HashMap<char, (Layout, f32)>,
    objs: richtext::Objs,
}

/// Sets the formulas in `text`, taking this frame's typing into the one being edited. Returns where
/// the text caret goes (and whether the formula is empty) if typing leaves it.
fn inline_begin(app: &mut App, ctx: &egui::Context, text: &str, font: FontId, size_of: impl Fn(usize) -> f32) -> (Inline, Option<(usize, bool)>) {
    let mut inl = Inline::default();
    let mut back = None;
    let alone = text.trim().chars().count() == 1;
    for (i, ch) in text.chars().enumerate() {
        let Some(k) = obj_key(ch) else { continue };
        let mut row = app.maths.remove(&k).unwrap_or_default();
        let key = mathview::INLINE | k as u64;
        if let Some((_, mut cur)) = app.math.clone().filter(|m| m.0 == key) {
            match mathview::input(app, ctx, &mut row, &mut cur) {
                Leave::Stay => app.math = Some((key, cur)),
                l => {
                    app.leave_math(ctx, key);
                    back = Some((if l == Leave::Before || row.is_empty() { i } else { i + 1 }, row.is_empty()));
                }
            }
        }
        let size = size_of(i) * 1.08;
        let lay = mathview::layout(ctx, &row, size, alone);
        let w = (lay.w.max(0.5 * size) + 0.16 * size).ceil();
        inl.objs.sizes.insert(ch, (w, lay.asc.max(0.75 * size) + 1.0, lay.desc.max(0.25 * size) + 1.0));
        inl.set.insert(ch, (lay, size));
        app.maths.insert(k, row);
    }
    if !inl.set.is_empty() {
        inl.objs.mid = richtext::baseline_offset(ctx, font);
    }
    (inl, back)
}

/// Draws the formulas into the room the text left for them and handles the mouse in them.
/// Returns whether one of them is being edited.
fn inline_paint(app: &mut App, ui: &mut Ui, inl: &Inline, galley: &egui::Galley, at: egui::Pos2, color: impl Fn(u32) -> Color32) -> bool {
    let ctx = ui.ctx().clone();
    let pal = crate::mac::pal();
    let mut editing = false;
    if inl.set.is_empty() {
        return false;
    }
    for r in &galley.rows {
        for g in &r.glyphs {
            let (Some(k), Some((lay, size)), Some((w, asc, desc))) = (obj_key(g.chr), inl.set.get(&g.chr), inl.objs.sizes.get(&g.chr)) else { continue };
            let key = mathview::INLINE | k as u64;
            let base = at + vec2(g.pos.x, r.rect.center().y + inl.objs.mid);
            let frame = Rect::from_min_max(base - vec2(0.0, *asc), base + vec2(*w, *desc));
            let pen = base + vec2((w - lay.w) / 2.0, 0.0);
            let mut row = app.maths.remove(&k).unwrap_or_default();
            let mut cur = app.math.as_ref().filter(|m| m.0 == key).map(|m| m.1.clone());
            if app.tool == Tool::Type {
                let resp = ui.interact(frame, mathview::math_id(key), Sense::click_and_drag());
                if let Some(mut c) = mathview::pointer(ui, &resp, lay, pen, &row, cur.as_ref()) {
                    math::click(&mut row, cur.as_mut(), &mut c);
                    if cur.is_none() {
                        app.edit_inline(&ctx, g.chr, c.clone());
                    }
                    cur = Some(c);
                }
            }
            if cur.is_some() || row.is_empty() {
                let f = frame.expand2(vec2(2.0, 1.0));
                ui.painter().rect_filled(f, 4.0, pal.accent.gamma_multiply(0.08));
                ui.painter().rect_stroke(f, 4.0, EStroke::new(1.0_f32, pal.accent.gamma_multiply(0.45)));
            }
            lay.paint(ui.painter(), pen, color(g.section_index));
            if let Some(mut c) = cur {
                if mathview::clicked_away(app, &ctx, frame.expand(3.0)) {
                    math::finish(&mut row, &mut c);
                    app.leave_math(&ctx, key);
                } else {
                    mathview::edit_overlay(app, ui, key, &mut row, &mut c, lay, pen, frame, *size);
                    app.math = Some((key, c));
                    editing = true;
                }
            }
            app.maths.insert(k, row);
        }
    }
    editing
}

/// Bullet or number shown in front of each list paragraph.
fn list_markers(paras: &[Paragraph]) -> Vec<String> {
    let mut counters = [0usize; 10];
    // Welches Format gerade je Ebene gilt (0 = nach Ebene).
    let mut fmt_at = [0u8; 10];
    let mut out = Vec::with_capacity(paras.len());
    for p in paras {
        let lvl = (p.indent as usize).min(9);
        for c in counters.iter_mut().skip(lvl + 1) {
            *c = 0;
        }
        match p.list {
            ListKind::Bullet => {
                counters[lvl] = 0;
                out.push(["•", "◦", "▪"][lvl % 3].to_string());
            }
            ListKind::Number => {
                if counters[lvl] == 0 && p.list_start > 1 {
                    counters[lvl] = p.list_start as usize - 1;
                }
                counters[lvl] += 1;
                let n = counters[lvl];
                if p.list_fmt != 0 {
                    fmt_at[lvl] = p.list_fmt;
                } else if counters[lvl] == 1 || (p.list_start > 1 && counters[lvl] == p.list_start as usize) {
                    fmt_at[lvl] = 0;
                }
                out.push(number_marker(n, if fmt_at[lvl] != 0 { fmt_at[lvl] } else { [1, 2, 5][lvl % 3] }));
            }
            ListKind::None => {
                counters[lvl] = 0;
                out.push(String::new());
            }
        }
    }
    out
}

/// „1.“, „a.“, „A.“, „i.“, „I.“ oder „1)“.
pub fn number_marker(n: usize, fmt: u8) -> String {
    let letter = |base: u8| (base + ((n.max(1) - 1) % 26) as u8) as char;
    match fmt {
        2 => format!("{}.", letter(b'a')),
        3 => format!("{}.", letter(b'A')),
        4 => format!("{}.", roman(n)),
        5 => format!("{}.", roman(n).to_uppercase()),
        6 => format!("{n})"),
        _ => format!("{n}."),
    }
}

fn roman(mut n: usize) -> String {
    let table = [(10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];
    let mut s = String::new();
    for (v, r) in table {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

fn sel_of(ctx: &egui::Context, id: Id, len: usize) -> (usize, usize) {
    egui::text_edit::TextEditState::load(ctx, id)
        .and_then(|s| s.cursor.char_range())
        .map(|r| {
            let a = r.primary.index.min(r.secondary.index).min(len);
            let b = r.primary.index.max(r.secondary.index).min(len);
            (a, b)
        })
        .unwrap_or((len, len))
}

pub fn paint_tag(painter: &egui::Painter, r: Rect, def: &style::TagDef, done: bool, z: f32) {
    let col = c(def.color);
    match def.icon {
        TagIcon::Check => {
            let s = (11.0 * z).max(8.0);
            let b = Rect::from_center_size(r.center(), vec2(s, s));
            painter.rect_filled(b, 1.0, Color32::WHITE);
            painter.rect_stroke(b, 1.0, EStroke::new(1.2_f32, col));
            if done {
                let p1 = b.left_center() + vec2(s * 0.18, 0.0);
                let p2 = b.center_bottom() + vec2(-s * 0.08, -s * 0.22);
                let p3 = b.right_top() + vec2(-s * 0.15, s * 0.2);
                painter.add(Shape::line(vec![p1, p2, p3], EStroke::new(1.8_f32, Color32::from_rgb(0x10, 0x7C, 0x10))));
            }
        }
        TagIcon::Glyph(g) => {
            painter.text(r.center(), egui::Align2::CENTER_CENTER, g, FontId::new(13.0 * z, style::fam_body()), col);
        }
        TagIcon::Highlight => {}
    }
}

/// Which paragraphs a folded heading above them hides.
fn folded_away(paras: &[Paragraph]) -> Vec<bool> {
    let mut out = vec![false; paras.len()];
    let mut fold: Option<u8> = None;
    for (i, p) in paras.iter().enumerate() {
        if let (Some(f), Some(l)) = (fold, p.style.outline_level()) {
            if l <= f {
                fold = None;
            }
        }
        if fold.is_some() {
            out[i] = true;
        } else if p.folded {
            fold = p.style.outline_level();
        }
    }
    out
}

/// References to numbered formulas ("(2)" with a link `eq:<note>`) follow the numbers of the formulas.
fn refresh_eq_refs(paras: &mut [Paragraph], nums: &std::collections::BTreeMap<u64, usize>) {
    for p in paras.iter_mut() {
        if p.fmt.iter().all(|f| f.link.is_none()) {
            continue;
        }
        p.normalize();
        let mut i = 0;
        while i < p.fmt.len() {
            let Some(l) = p.fmt[i].link else {
                i += 1;
                continue;
            };
            let mut j = i;
            while j < p.fmt.len() && p.fmt[j].link == Some(l) {
                j += 1;
            }
            let id = crate::model::link_url(l).and_then(|u| u.strip_prefix("eq:").and_then(|n| n.parse::<u64>().ok()));
            let Some(id) = id else {
                i = j;
                continue;
            };
            let want = match nums.get(&id) {
                Some(n) => format!("({n})"),
                None => "(?)".to_string(),
            };
            let have: String = p.text.chars().skip(i).take(j - i).collect();
            if have != want {
                let mut chars: Vec<char> = p.text.chars().collect();
                let f = p.fmt[i];
                let new: Vec<char> = want.chars().collect();
                let n = new.len();
                chars.splice(i..j, new);
                p.fmt.splice(i..j, std::iter::repeat(f).take(n));
                p.text = chars.into_iter().collect();
                j = i + n;
            }
            i = j;
        }
    }
}

fn text_body(app: &mut App, ui: &mut Ui, cid: u64, paras: &mut Vec<Paragraph>, z: f32, text_color: Color32) {
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing = vec2(0.0, 1.0 * z);
    refresh_eq_refs(paras, &app.eq_nums);
    let markers = list_markers(paras);
    let n = paras.len();
    // Jumping into folded text (search, arrow keys) unfolds it first.
    if let Some(req) = app.want_focus.as_ref().filter(|r| r.cid == cid && r.para < n) {
        let at = req.para;
        if folded_away(paras)[at] {
            paras.iter_mut().for_each(|p| p.folded = false);
        }
    }
    let hidden = folded_away(paras);
    let mut act: Option<ParaAct> = None;
    let mut rects: Vec<(usize, Rect)> = vec![];
    let search = if app.right == crate::app::RightPanel::Search { app.search_text() } else { String::new() };

    for i in 0..n {
        if hidden[i] {
            continue;
        }
        let id = Id::new(("para", cid, i));
        let mut scroll = false;
        if let Some(req) = &app.want_focus {
            if req.cid == cid && req.para == i {
                if let Some(cur) = req.cursor {
                    let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                    st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(cur))));
                    st.store(&ctx, id);
                }
                ctx.memory_mut(|m| m.request_focus(id));
                app.want_focus = None;
                scroll = std::mem::take(&mut app.scroll_to_focus);
            }
        }
        let focused = ctx.memory(|m| m.has_focus(id));
        let first_in_block = i == 0 || paras[i - 1].style != ParaStyle::Code;

        // Formulas standing in this paragraph.
        let base_pt = paras[i].style.props().size_pt;
        let jc0 = JobCtx { zoom: z, text_color, search: "", para_highlight: None, strike_all: false, objs: None };
        let para_font = richtext::char_format(paras[i].style, &CharFmt::default(), &jc0).font_id;
        let (inl, back) = {
            let p = &paras[i];
            inline_begin(app, &ctx, &p.text, para_font.clone(), |k| p.fmt.get(k).and_then(|f| f.size).unwrap_or(base_pt) * PT_TO_PX * z)
        };
        if let Some((at, empty)) = back {
            if empty {
                let mut tail = paras[i].split_off(at);
                let tail = tail.split_off(1);
                paras[i].text.push_str(&tail.text);
                paras[i].fmt.extend(tail.fmt);
            }
            app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(at) });
            ctx.request_repaint();
        }

        // Offene Vorschläge nehmen Pfeile, Return, Tab und Esc.
        if let Some(open) = app.completion.as_mut().filter(|o| o.key == (cid, i) && !o.dismissed) {
            if ctx.input(|inp| inp.key_pressed(Key::Escape)) {
                open.dismissed = true;
                let cursor = open.cursor;
                app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(cursor) });
                ctx.request_repaint();
            } else if focused {
                let take = |k: Key| ctx.input_mut(|inp| inp.consume_key(Modifiers::NONE, k));
                if take(Key::ArrowDown) {
                    open.pick += 1;
                }
                if take(Key::ArrowUp) {
                    open.pick = open.pick.saturating_sub(1);
                }
                if take(Key::Enter) || take(Key::Tab) {
                    open.accept = true;
                }
            }
        }

        // Keys that work across paragraphs.
        if focused && act.is_none() {
            let len = paras[i].char_len();
            let (a, b) = sel_of(&ctx, id, len);
            let take = |m: Modifiers, k: Key| ctx.input_mut(|inp| inp.consume_key(m, k));
            let chars: Vec<char> = paras[i].text.chars().collect();
            let obj_at = |k: Option<usize>| k.and_then(|k| chars.get(k)).copied().filter(|c| obj_key(*c).is_some());
            // Directly after "# " turned into a heading (or a list, task, **bold** …), backspace undoes just that.
            if let Some(cv) = app.conv.clone().filter(|cv| cv.cid == cid && cv.para == i && a == b && a == cv.at_after && paras[i] == cv.after) {
                if take(Modifiers::NONE, Key::Backspace) {
                    paras[i] = cv.before.clone();
                    app.conv = None;
                    app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(cv.at_before) });
                    ctx.request_repaint();
                }
            }
            if a == b {
                // The arrow keys walk into a formula, backspace selects it first.
                if let Some(ch) = obj_at(Some(a)) {
                    if take(Modifiers::NONE, Key::ArrowRight) {
                        app.edit_inline(&ctx, ch, math::Cursor::default());
                    }
                }
                if let Some(ch) = obj_at(a.checked_sub(1)) {
                    if take(Modifiers::NONE, Key::ArrowLeft) {
                        let end = obj_key(ch).and_then(|k| app.maths.get(&k)).map(|r| math::Cursor::end(r)).unwrap_or_default();
                        app.edit_inline(&ctx, ch, end);
                    } else if take(Modifiers::NONE, Key::Backspace) {
                        let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a - 1), CCursor::new(a))));
                        st.store(&ctx, id);
                    }
                }
                // `12*3=` and then space or return: the result is filled in.
                let go = ctx.input(|inp| {
                    inp.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t == " ") || matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, modifiers, .. } if modifiers.is_none()))
                });
                if go && app.lib.settings.auto_calc && a > 0 && (chars[a - 1] == '⇒' || chars[a - 1] == '>') {
                    let head: String = chars[..a].iter().collect();
                    if let Some(v) = crate::solve::equation(&head) {
                        let v = format!(" {v}");
                        paras[i].insert_text(a, &v);
                        let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(a + v.chars().count()))));
                        st.store(&ctx, id);
                    }
                }
                if go && app.lib.settings.auto_calc && a > 0 && chars[a - 1] == '=' {
                    let head: String = chars[..a].iter().collect();
                    let above: Vec<&str> = paras[..i].iter().map(|p| p.text.as_str()).collect();
                    if let Some(v) = crate::calc::result(&above, &head) {
                        paras[i].insert_text(a, &v);
                        let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(a + v.chars().count()))));
                        st.store(&ctx, id);
                    }
                }
            }
            if take(Modifiers::SHIFT, Key::Tab) {
                paras[i].indent = paras[i].indent.saturating_sub(1);
            } else if take(Modifiers::NONE, Key::Tab) {
                paras[i].indent = (paras[i].indent + 1).min(8);
            }
            if take(Modifiers::ALT | Modifiers::SHIFT, Key::ArrowUp) {
                if i > 0 {
                    act = Some(ParaAct::Swap(i, i - 1));
                }
            } else if take(Modifiers::ALT | Modifiers::SHIFT, Key::ArrowDown) {
                if i + 1 < n {
                    act = Some(ParaAct::Swap(i, i + 1));
                }
            }
            // ⌘A: first the paragraph (the text field's own), pressed again all of the note.
            if a == 0 && b == len && take(Modifiers::COMMAND, Key::A) {
                if n == 1 || app.para_sel == Some((cid, 0, n - 1)) {
                    app.select_all_page = true;
                } else {
                    app.para_sel = Some((cid, 0, n - 1));
                    app.para_ends = None;
                }
            }
            if a == 0 && b == 0 && take(Modifiers::NONE, Key::Backspace) {
                let p = &mut paras[i];
                if p.list != ListKind::None {
                    p.list = ListKind::None;
                } else if !p.tags.is_empty() {
                    p.tags.clear();
                } else if p.indent > 0 {
                    p.indent -= 1;
                } else if p.rule {
                    p.rule = false;
                } else if i > 0 {
                    act = Some(ParaAct::MergeUp(i));
                }
            }
            if a == len && b == len && i + 1 < n && take(Modifiers::NONE, Key::Delete) {
                act = Some(ParaAct::MergeDown(i));
            }
            let single = app.single_row.get(&(cid, i)).copied().unwrap_or(true);
            if i > 0 && (a == 0 || single) && take(Modifiers::NONE, Key::ArrowUp) {
                let prev = paras[i - 1].char_len();
                app.want_focus = Some(FocusReq { cid, para: i - 1, cursor: Some(if a == 0 { prev } else { a.min(prev) }) });
            }
            if i + 1 < n && (b == len || single) && take(Modifiers::NONE, Key::ArrowDown) {
                let next = paras[i + 1].char_len();
                app.want_focus = Some(FocusReq { cid, para: i + 1, cursor: Some(if b == len { 0 } else { a.min(next) }) });
            }
        }

        let para = &mut paras[i];
        let props = para.style.props();
        if i > 0 && props.space_before > 0.0 {
            ui.add_space(props.space_before * z);
        }
        let tag_hl = para.tags.iter().find_map(|t| crate::style::tag_def(t.kind).and_then(|d| d.highlight));
        let line_h = props.size_pt * PT_TO_PX * z * 1.22;
        let marker = markers[i].clone();
        let pending = if focused { app.pending_fmt } else { None };
        let align = para.align;

        if para.rule {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 11.0 * z), Sense::hover());
            ui.painter().line_segment([pos2(r.left(), r.center().y), pos2(r.right(), r.center().y)], EStroke::new(1.0_f32, text_color.gamma_multiply(0.35)));
        }

        let callout = para.style.callout();
        let bg_slot = ui.painter().add(Shape::Noop);
        let row = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.add_space(para.indent as f32 * INDENT_PX * z);
            if callout.is_some() {
                ui.add_space(26.0 * z);
            }
            for t in para.tags.iter_mut() {
                let def = crate::style::tag_def(t.kind).unwrap_or(&TAGS[0]);
                if def.icon == TagIcon::Highlight {
                    continue;
                }
                let (r, resp) = ui.allocate_exact_size(vec2(18.0 * z, line_h), Sense::click());
                paint_tag(ui.painter(), r, def, t.done, z);
                if resp.clicked() && def.icon == TagIcon::Check {
                    t.done = !t.done;
                }
                resp.on_hover_text(def.name);
                ui.add_space(3.0 * z);
                if let Some(date) = t.due.and_then(crate::tasks::date_of) {
                    let today = crate::tasks::today();
                    let pal = crate::mac::pal();
                    let col = if date < today && !t.done { pal.destructive } else { pal.secondary };
                    ui.add(egui::Label::new(egui::RichText::new(crate::tasks::due_label(date, today)).font(crate::mac::font(10.0 * z)).color(col)).selectable(false)).on_hover_text("Fällig");
                    ui.add_space(4.0 * z);
                }
            }
            if para.list != ListKind::None {
                let (r, _) = ui.allocate_exact_size(vec2(24.0 * z, line_h), Sense::hover());
                let f0 = para.fmt.first().copied().unwrap_or_default();
                let jc = JobCtx { zoom: z, text_color, search: "", para_highlight: None, strike_all: false, objs: None };
                let tf = richtext::char_format(para.style, &CharFmt { underline: false, strike: false, highlight: None, ..f0 }, &jc);
                ui.painter().text(pos2(r.right() - 6.0 * z, r.top()), egui::Align2::RIGHT_TOP, &marker, tf.font_id, tf.color);
            }

            let old_text = para.text.clone();
            let old_fmt = para.fmt.clone();
            let style = para.style;
            let lang = para.lang;
            let jc = JobCtx { zoom: z, text_color, search: &search, para_highlight: tag_hl, strike_all: false, objs: Some(&inl.objs) };
            let mut layouter = |ui: &Ui, s: &str, wrap: f32| {
                let f = richtext::edit_fmt(&old_text, s, &old_fmt, pending);
                let job = richtext::build_job(s, &f, style, &jc, wrap, lang);
                ui.fonts(|fo| fo.layout_job(job))
            };
            let w = ui.available_width().max(30.0);
            let smooth = app.lib.settings.smooth_caret && !app.printing && !crate::mac::reduce_motion();
            let native_caret = ui.visuals().text_cursor.stroke;
            if smooth {
                ui.visuals_mut().text_cursor.stroke = EStroke::NONE;
            }
            let out = TextEdit::multiline(&mut para.text)
                .id(id)
                .interactive(crate::app::text_selection_allowed(app.tool))
                .frame(false)
                .margin(Margin::ZERO)
                .desired_width(w)
                .desired_rows(1)
                .lock_focus(true)
                .horizontal_align(match align {
                    Align::Left => egui::Align::LEFT,
                    Align::Center => egui::Align::Center,
                    Align::Right => egui::Align::RIGHT,
                })
                .layouter(&mut layouter)
                .show(ui);

            // Ein Klick ins Ribbon oder in ein Menü lässt den Cursor (und die Markierung) stehen.
            if app.keep_focus_click && out.response.lost_focus() && app.last_focus == Some((cid, i)) {
                out.response.request_focus();
            }
            if smooth {
                ui.visuals_mut().text_cursor.stroke = native_caret;
                crate::mac::smooth_caret(ui, id, &out, native_caret);
            }
            if scroll {
                ui.scroll_to_rect(out.response.rect, Some(egui::Align::Center));
            }
            if app.para_galleys.len() > 4000 {
                app.para_galleys.clear();
            }
            app.para_galleys.insert((cid, i), (out.galley_pos, out.galley.clone()));
            let job = out.galley.job.clone();
            let ink = |s: u32| job.sections.get(s as usize).map(|s| s.format.color).unwrap_or(text_color);
            if app.lib.settings.spellcheck && !app.printing && style != ParaStyle::Code {
                let typing = out.response.has_focus().then(|| out.cursor_range.map(|r| r.primary.ccursor.index)).flatten();
                for (a, b) in app.misspelled(&para.text) {
                    // The word still being typed is left alone.
                    if typing != Some(b) {
                        squiggle(ui.painter(), &out.galley, out.galley_pos, a, b);
                    }
                }
            }
            if style == ParaStyle::Code && !app.printing && first_in_block {
                let r = out.response.rect;
                let hot = Rect::from_min_size(pos2(r.right() - 150.0 * z, r.top()), vec2(150.0 * z, r.height().max(20.0 * z)));
                let pop_id = Id::new(("codelang_pop", cid, i));
                let show = ui.rect_contains_pointer(hot.union(r)) || ui.memory(|m| m.is_popup_open(pop_id));
                let t = crate::mac::anim(ui.ctx(), Id::new(("codecopy", cid, i)), show, 0.15);
                if t > 0.01 {
                    let pal = crate::mac::pal();
                    let br = Rect::from_min_size(pos2(r.right() - 64.0, r.top() - 2.0), vec2(62.0, 18.0));
                    ui.painter().rect_filled(br, 6.0, pal.group.gamma_multiply(t));
                    ui.painter().text(br.center(), egui::Align2::CENTER_CENTER, "Kopieren", crate::mac::font(10.5), pal.secondary.gamma_multiply(t));
                    if ui.interact(br, Id::new(("codecopy_btn", cid, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        app.pending_cmd = Some(crate::commands::Cmd::CodeCopy(cid, i));
                    }
                    // Language: a popup of our own, next to the copy button.
                    let name = crate::syntax::LANGS.get(para.lang as usize).copied().unwrap_or("Sprache");
                    let name = if para.lang == 0 { "Sprache" } else { name };
                    let lr = Rect::from_min_size(pos2(br.left() - 128.0, br.top()), vec2(124.0, 18.0));
                    ui.painter().rect_filled(lr, 6.0, pal.group.gamma_multiply(t));
                    ui.painter().text(lr.center(), egui::Align2::CENTER_CENTER, format!("{name} ▾"), crate::mac::font(10.5), pal.secondary.gamma_multiply(t));
                    let lresp = ui.interact(lr, Id::new(("codelang_btn", cid, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    if lresp.clicked() {
                        ui.memory_mut(|m| m.toggle_popup(pop_id));
                    }
                    let cur_lang = para.lang;
                    egui::popup::popup_below_widget(ui, pop_id, &lresp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                        ui.set_min_width(150.0);
                        for (k, n) in crate::syntax::LANGS.iter().enumerate() {
                            if ui.selectable_label(cur_lang as usize == k, *n).clicked() {
                                app.pending_cmd = Some(crate::commands::Cmd::CodeLang(cid, i, k as u8));
                            }
                        }
                    });
                }
            }
            if out.response.secondary_clicked() {
                if let Some(p) = out.response.interact_pointer_pos() {
                    let at = out.galley.cursor_from_pos(p - out.galley_pos).ccursor.index;
                    app.focus = Some((cid, i));
                    app.last_focus = Some((cid, i));
                    out.response.request_focus();
                    app.menu_rec = para.rec.clone();
                    crate::macos::popup(app.text_menu(cid, i, &para.text, at, style == ParaStyle::Code, para.list == ListKind::Number));
                }
            }
            if inline_paint(app, ui, &inl, &out.galley, out.galley_pos, ink) {
                app.focus = Some((cid, i));
                app.last_focus = Some((cid, i));
            }
            if out.response.has_focus() {
                if let Some((key, _)) = app.math {
                    app.leave_math(ui.ctx(), key);
                }
                if app.last_focus != Some((cid, i)) {
                    app.pending_fmt = None;
                }
                app.focus = Some((cid, i));
                app.last_focus = Some((cid, i));
                app.cell_fmt_target = None;
                app.single_row.insert((cid, i), out.galley.rows.len() <= 1);
            }
            if out.response.changed() {
                para.fmt = richtext::edit_fmt(&old_text, &para.text, &old_fmt, pending);
                app.conv = None;
                let conv_before = para.clone();
                let conv_cur = out.cursor_range.map(|r| r.primary.ccursor.index).unwrap_or(0);
                let mut conv_at: Option<usize> = None;
                if app.lib.settings.auto_lists && style == ParaStyle::Normal && para.list == ListKind::None && typing::is_rule(&para.text) {
                    para.text.clear();
                    para.fmt.clear();
                    para.rule = true;
                    app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(0) });
                    ui.ctx().request_repaint();
                }
                if app.lib.settings.auto_lists {
                    let cur = out.cursor_range.map(|r| r.primary.ccursor.index).unwrap_or(0);
                    if let Some((len, kind)) = typing::heading_marker(&para.text, cur).filter(|_| style == ParaStyle::Normal && para.list == ListKind::None) {
                        para.text.drain(..len);
                        para.fmt.drain(..len.min(para.fmt.len()));
                        para.style = kind;
                        conv_at = Some(0);
                        app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(0) });
                        ui.ctx().request_repaint();
                    } else if let Some(m) = typing::inline_marker(&para.text, cur).filter(|_| style != ParaStyle::Code) {
                        para.normalize();
                        let cursor = m.apply(para);
                        conv_at = Some(cursor);
                        app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(cursor) });
                        ui.ctx().request_repaint();
                    }
                }
                // "* ", "- ", "+ " and "1. " at the start of a line begin a list.
                if app.lib.settings.auto_lists && para.list == ListKind::None && style == ParaStyle::Normal {
                    let cur = out.cursor_range.map(|r| r.primary.ccursor.index);
                    let start = [("* ", ListKind::Bullet), ("- ", ListKind::Bullet), ("+ ", ListKind::Bullet), ("1. ", ListKind::Number)]
                        .into_iter()
                        .find(|(m, _)| para.text.starts_with(m) && cur == Some(m.len()));
                    if let Some((m, kind)) = start {
                        para.text.drain(..m.len());
                        para.fmt.drain(..m.len().min(para.fmt.len()));
                        para.list = kind;
                        conv_at = Some(0);
                        app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(0) });
                        ui.ctx().request_repaint();
                    }
                }
                let cur = out.cursor_range.map(|r| r.primary.ccursor.index);
                // "[ ] " am Zeilenanfang wird zum Aufgabenkästchen, auch nach "- ".
                if app.lib.settings.auto_lists && style == ParaStyle::Normal && para.tags.is_empty() {
                    if let Some((len, done)) = cur.and_then(|c| typing::todo_marker(&para.text, c)) {
                        para.text.drain(..len);
                        para.fmt.drain(..len.min(para.fmt.len()));
                        para.list = ListKind::None;
                        para.tags.push(Tag { kind: 0, done, due: None });
                        conv_at = Some(0);
                        app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(0) });
                        ui.ctx().request_repaint();
                    }
                }
                if let Some(at_after) = conv_at {
                    app.conv = Some(typing::Conv { cid, para: i, before: conv_before, after: para.clone(), at_before: conv_cur, at_after });
                }
                // "@morgen " in einer Aufgabe setzt ihr Datum.
                if let Some(c) = cur.filter(|_| para.tags.iter().any(|t| crate::tasks::is_task(t.kind))) {
                    let typed = ui.input(|inp| inp.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t == " ")));
                    if let Some((a, b, date)) = crate::tasks::typed_due(&para.text, c, crate::tasks::today()).filter(|_| typed) {
                        use chrono::Datelike;
                        para.normalize();
                        para.text.replace_range(char_to_byte(&para.text, a)..char_to_byte(&para.text, b), "");
                        para.fmt.drain(a..b);
                        para.tags.iter_mut().filter(|t| crate::tasks::is_task(t.kind)).for_each(|t| t.due = Some(date.num_days_from_ce()));
                        app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(a) });
                        ui.ctx().request_repaint();
                    }
                }
                if !app.lib.settings.replacements.is_empty() && style != ParaStyle::Code {
                    if let Some(c) = cur.filter(|c| *c > 0) {
                        let last = para.text.chars().nth(c - 1);
                        let just_typed = ui.input(|inp| inp.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t.chars().count() == 1 && t.chars().next() == last)));
                        if let Some((a, b, with)) = typing::shortcut(&para.text, c, &app.lib.settings.replacements).filter(|_| just_typed) {
                            let at = typing::replace(para, c, (a, b, &with));
                            let mut st = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                            st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                            st.store(ui.ctx(), id);
                            ui.ctx().request_repaint();
                        }
                    }
                }
                // Nur selbst Getipptes wird ersetzt, nichts Eingefügtes.
                if app.lib.settings.auto_typography && style != ParaStyle::Code {
                    if let Some(c) = cur.filter(|c| *c > 0) {
                        let last = para.text.chars().nth(c - 1);
                        let just_typed = ui.input(|inp| inp.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t.chars().count() == 1 && t.chars().next() == last)));
                        if let Some(r) = typing::replacement(&para.text, c).filter(|_| just_typed) {
                            let at = typing::replace(para, c, r);
                            let mut st = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                            st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                            st.store(ui.ctx(), id);
                            ui.ctx().request_repaint();
                        }
                    }
                }
                if para.text.contains('\n') && act.is_none() {
                    let cur = out.cursor_range.map(|r| r.primary.ccursor.index).unwrap_or_else(|| para.char_len());
                    act = Some(ParaAct::Split(i, cur));
                }
            }
            suggest(app, ui.ctx(), (cid, i), para, &out);
            if out.response.clicked() && ui.input(|inp| inp.modifiers.command) {
                if let Some(r) = out.cursor_range {
                    let ci = r.primary.ccursor.index;
                    for (a, b, target) in richtext::link_ranges_fmt(&para.text, &para.fmt) {
                        if ci >= a && ci <= b {
                            app.open_link = Some(target);
                        }
                    }
                }
            }
        });
        rects.push((i, row.response.rect));
        if para.style.outline_level().is_some() && !app.printing && i + 1 < n {
            let r = row.response.rect;
            let hit = Rect::from_min_size(pos2(r.left() - 18.0 * z, r.top()), vec2(16.0 * z, 20.0 * z));
            let hover = ui.rect_contains_pointer(hit.union(r)) || para.folded;
            let t = crate::mac::anim(ui.ctx(), Id::new(("fold", cid, i)), hover, 0.15);
            if t > 0.01 {
                let open = crate::mac::anim(ui.ctx(), Id::new(("foldopen", cid, i)), !para.folded, 0.18);
                crate::mac::chevron(ui.painter(), hit.center(), open, crate::mac::pal().secondary.gamma_multiply(t));
            }
            if ui.interact(hit, Id::new(("foldbtn", cid, i)), Sense::click()).on_hover_text("Abschnitt unter der Überschrift ein- oder ausklappen").clicked() {
                para.folded = !para.folded;
            }
        }
        if let Some((rgb, symbol)) = callout {
            let r = row.response.rect.expand2(vec2(6.0 * z, 2.0 * z));
            let col = c(rgb);
            let left = r.left() + para.indent as f32 * INDENT_PX * z;
            let box_r = Rect::from_min_max(pos2(left, r.top()), pos2(r.right(), r.bottom()));
            let badge = Rect::from_center_size(pos2(box_r.left() + 14.0 * z, box_r.top() + 12.0 * z), vec2(16.0 * z, 16.0 * z));
            ui.painter().set(bg_slot, Shape::Vec(vec![
                Shape::rect_filled(box_r, 6.0, col.gamma_multiply(0.13)),
                Shape::rect_filled(Rect::from_min_max(box_r.left_top(), pos2(box_r.left() + 3.0 * z, box_r.bottom())), 2.0, col),
                Shape::circle_filled(badge.center(), 8.0 * z, col),
            ]));
            ui.painter().text(badge.center(), egui::Align2::CENTER_CENTER, symbol, FontId::proportional(10.5 * z), Color32::WHITE);
        }
    }

    if !app.printing {
        select_across(app, ui, cid, paras, &rects, &mut act.is_some());
    }

    match act {
        Some(ParaAct::Split(i, cursor)) => {
            let p = paras.remove(i);
            let (pieces, k, off) = split_lines(p, cursor);
            let count = pieces.len();
            for (j, piece) in pieces.into_iter().enumerate() {
                paras.insert(i + j, piece);
            }
            let k = k.min(count - 1);
            app.want_focus = Some(FocusReq { cid, para: i + k, cursor: Some(off) });
        }
        Some(ParaAct::MergeUp(i)) => {
            let cur = paras.remove(i);
            let len = paras[i - 1].char_len();
            paras[i - 1].append(cur);
            app.want_focus = Some(FocusReq { cid, para: i - 1, cursor: Some(len) });
        }
        Some(ParaAct::MergeDown(i)) => {
            let next = paras.remove(i + 1);
            let len = paras[i].char_len();
            paras[i].append(next);
            app.want_focus = Some(FocusReq { cid, para: i, cursor: Some(len) });
        }
        Some(ParaAct::Swap(i, j)) => {
            paras.swap(i, j);
            app.want_focus = Some(FocusReq { cid, para: j, cursor: None });
        }
        None => {}
    }
}

/// A range of cells: drag from one cell into another. Copy gives tab-separated text (for spreadsheets too),
/// cut and delete empty the cells, paste of such text fills them from the first cell of the range.
fn select_cells(app: &mut App, ui: &mut Ui, cid: u64, cells: &mut Vec<Vec<String>>, rects: &[Vec<Rect>], style: &TableStyle) {
    let ctx = ui.ctx().clone();
    let (pos, down, pressed) = ctx.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down(), i.pointer.primary_pressed()));
    let rows = cells.len();
    let cols = rects.first().map_or(0, |r| r.len());
    let at = |p: egui::Pos2| {
        for (r, row) in rects.iter().enumerate() {
            for (c, rc) in row.iter().enumerate() {
                if rc.width() > 0.0 && style.covered_by(r, c).is_none() && rc.contains(p) {
                    return Some((r, c));
                }
            }
        }
        None
    };
    if pressed {
        match pos.and_then(at) {
            Some((r, c)) => app.press_cell = Some((cid, r, c)),
            None if app.press_cell.is_some_and(|p| p.0 == cid) => app.press_cell = None,
            None => {}
        }
        if app.cell_sel.is_some_and(|s| s.0 == cid) {
            app.cell_sel = None;
        }
    }
    if !down {
        if !pressed && app.press_cell.is_some_and(|p| p.0 == cid) {
            app.press_cell = None;
        }
    } else if let (Some((pc, r0, c0)), Some(p)) = (app.press_cell, pos) {
        if pc == cid {
            if let Some((r1, c1)) = at(p) {
                if (r1, c1) != (r0, c0) {
                    app.cell_sel = Some((cid, r0.min(r1), c0.min(c1), r0.max(r1), c0.max(c1)));
                    for r in 0..rows {
                        for c in 0..cols {
                            ctx.memory_mut(|m| m.surrender_focus(Id::new(("cell", cid, r, c))));
                        }
                    }
                } else if app.cell_sel.is_some_and(|s| s.0 == cid) {
                    app.cell_sel = None;
                }
            }
        }
    }
    let Some((sc, r0, c0, r1, c1)) = app.cell_sel else { return };
    if sc != cid {
        return;
    }
    if r1 >= rows || c1 >= cols {
        app.cell_sel = None;
        return;
    }
    let acc = crate::mac::pal().accent;
    for r in r0..=r1 {
        for c in c0..=c1 {
            if style.covered_by(r, c).is_none() && rects[r][c].width() > 0.0 {
                ui.painter().rect_filled(rects[r][c], 0.0, acc.gamma_multiply(0.22));
            }
        }
    }
    if ctx.memory(|m| m.focused().is_some()) {
        return;
    }
    let events = ctx.input(|i| i.events.clone());
    let (mut copy, mut cut, mut del, mut esc) = (false, false, false, false);
    let mut pasted: Option<String> = None;
    for e in &events {
        match e {
            egui::Event::Copy => copy = true,
            egui::Event::Cut => cut = true,
            egui::Event::Key { key: Key::Backspace | Key::Delete, pressed: true, modifiers, .. } if !modifiers.command => del = true,
            egui::Event::Key { key: Key::Escape, pressed: true, .. } => esc = true,
            egui::Event::Paste(t) => pasted = Some(t.clone()),
            _ => {}
        }
    }
    if copy || cut {
        let text = (r0..=r1).map(|r| (c0..=c1).map(|c| crate::sheet::display(cells, r, c)).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n");
        ctx.copy_text(text);
    }
    if cut || del {
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Cut | egui::Event::Key { key: Key::Backspace | Key::Delete, .. })));
        for r in r0..=r1 {
            for c in c0..=c1 {
                cells[r][c].clear();
            }
        }
    }
    if let Some(t) = pasted {
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Paste(_))));
        for (dr, line) in t.trim_end_matches('\n').lines().enumerate() {
            for (dc, text) in line.split('\t').enumerate() {
                if let Some(cell) = cells.get_mut(r0 + dr).and_then(|row| row.get_mut(c0 + dc)) {
                    *cell = text.to_string();
                }
            }
        }
    }
    if esc {
        app.cell_sel = None;
    }
}

/// Another page inside this one: title and the start of its text, a click opens it.
#[allow(clippy::too_many_arguments)]
fn embed_body(app: &mut App, ui: &mut Ui, cid: u64, page: u64, w: f32, h: f32, z: f32, text_color: Color32) {
    let pal = crate::mac::pal();
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let hv = crate::mac::anim(ui.ctx(), resp.id.with("hv"), resp.hovered(), 0.14);
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    p.rect_filled(r, 8.0 * z, crate::mac::mix_col(pal.group, pal.hover, hv * 0.6));
    p.rect_stroke(r, 8.0 * z, EStroke::new(1.0_f32, pal.separator));
    p.rect_filled(Rect::from_min_max(r.left_top(), pos2(r.left() + 3.0 * z, r.bottom())), 2.0, pal.accent);
    let found = app.lib.find_page(page).map(|(n, s, i)| {
        let pg = &app.lib.notebooks[n].sections[s].pages[i];
        let mut items: Vec<&crate::model::Container> = pg.items.iter().collect();
        items.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap_or(std::cmp::Ordering::Equal));
        let text = items.iter().map(|c| c.plain_text(&pg.maths)).filter(|t| !t.trim().is_empty()).collect::<Vec<_>>().join("\n");
        (crate::app::page_title(pg), text)
    });
    let (title, text) = match found {
        Some(f) => f,
        None => ("Eingebettete Seite".into(), if app.cur_page().is_some_and(|c| c.id == page) { "Diese Seite zeigt sich nicht selbst.".to_string() } else { "Die Seite gibt es nicht oder sie ist geschützt.".to_string() }),
    };
    p.text(r.left_top() + vec2(12.0, 8.0) * z, egui::Align2::LEFT_TOP, &title, crate::mac::semibold(13.5 * z), pal.label);
    let galley = ui.painter().layout(text, FontId::proportional(12.5 * z), text_color.gamma_multiply(0.85), (w - 24.0 * z).max(40.0));
    p.galley(r.left_top() + vec2(12.0, 30.0) * z, galley, text_color);
    if resp.on_hover_text("Klick öffnet die Seite").clicked() {
        select(app, ui, cid);
        app.go_page_id(page);
    }
}

/// Where the line from the middle of `r` towards `to` leaves the rectangle.
fn edge_point(r: Rect, to: egui::Pos2) -> egui::Pos2 {
    let c = r.center();
    let d = to - c;
    if d.x.abs() < 0.001 && d.y.abs() < 0.001 {
        return c;
    }
    let tx = if d.x.abs() > 0.001 { (r.width() / 2.0) / d.x.abs() } else { f32::MAX };
    let ty = if d.y.abs() > 0.001 { (r.height() / 2.0) / d.y.abs() } else { f32::MAX };
    c + d * tx.min(ty)
}

/// Arrows between notes, under the notes; they follow when a note is moved.
fn draw_connectors(app: &App, painter: &egui::Painter, origin: egui::Pos2, z: f32, page: &Page) {
    if page.connectors.is_empty() {
        return;
    }
    let pal = crate::mac::pal();
    let rect_of = |id: u64| page.items.iter().find(|c| c.id == id).map(|c| Rect::from_min_size(origin + vec2(c.x, c.y) * z, vec2(c.w, app.heights.get(&c.id).copied().unwrap_or(30.0)) * z).expand(4.0 * z));
    for k in &page.connectors {
        let (Some(a), Some(b)) = (rect_of(k.from), rect_of(k.to)) else { continue };
        let (p0, p1) = (edge_point(a, b.center()), edge_point(b, a.center()));
        let col = pal.secondary;
        painter.line_segment([p0, p1], EStroke::new(1.6 * z.max(0.6), col));
        let dir = (p1 - p0).normalized();
        if dir.x.is_finite() {
            let side = vec2(-dir.y, dir.x);
            let tip = p1;
            let base = tip - dir * 10.0 * z;
            painter.add(Shape::convex_polygon(vec![tip, base + side * 4.5 * z, base - side * 4.5 * z], col, EStroke::NONE));
        }
        if !k.label.is_empty() {
            let mid = p0 + (p1 - p0) * 0.5;
            let g = painter.layout_no_wrap(k.label.clone(), FontId::proportional(11.5 * z), pal.label);
            let r = Rect::from_center_size(mid, g.size() + vec2(8.0, 4.0) * z);
            painter.rect_filled(r, 4.0, pal.page);
            painter.galley(r.min + vec2(4.0, 2.0) * z, g, pal.label);
        }
    }
}

/// Selecting over several paragraphs of one note: drag from one paragraph into another, or ⇧-click in another one.
/// The paragraphs in between are highlighted as a whole; copy, cut, delete, typing and formatting work on all of them.
fn select_across(app: &mut App, ui: &mut Ui, cid: u64, paras: &mut Vec<Paragraph>, rects: &[(usize, Rect)], busy: &mut bool) {
    let ctx = ui.ctx().clone();
    // Beim Zeichnen, Radieren, Lasso usw. wird kein Text markiert.
    if !crate::app::text_selection_allowed(app.tool) {
        app.para_sel = None;
        app.press_para = None;
        return;
    }
    let (pos, down, pressed, shift) = ctx.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down(), i.pointer.primary_pressed(), i.modifiers.shift));
    let at = |p: egui::Pos2| rects.iter().find(|(_, r)| p.y >= r.top() && p.y <= r.bottom() && p.x >= r.left() - 30.0 && p.x <= r.right() + 30.0).map(|(i, _)| *i);
    let n = paras.len();
    // The character of paragraph `j` under a point.
    let char_at = |app: &App, j: usize, p: egui::Pos2| -> Option<usize> {
        let (gp, g) = app.para_galleys.get(&(cid, j))?;
        Some(g.cursor_from_pos(p - *gp).ccursor.index)
    };
    if pressed {
        let hit = pos.and_then(at);
        if let (Some(k), Some(p)) = (hit, pos) {
            app.press_char = char_at(app, k, p).unwrap_or(0);
        }
        let shifted = shift && hit.is_some();
        if let (true, Some(j)) = (shifted, hit) {
            // ⇧-click: from the paragraph that has the caret to this one.
            let from = app.focus.or(app.last_focus).filter(|f| f.0 == cid).map(|f| f.1).or(app.para_sel.filter(|s| s.0 == cid).map(|s| s.1));
            if let Some(k) = from.filter(|k| *k != j) {
                let caret = egui::TextEdit::load_state(&ctx, Id::new(("para", cid, k))).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index);
                let click = pos.and_then(|p| char_at(app, j, p));
                app.para_ends = match (caret, click) {
                    (Some(c), Some(h)) => Some(if k < j { (c, h) } else { (h, c) }),
                    _ => None,
                };
                app.para_sel = Some((cid, k.min(j), k.max(j)));
                ctx.memory_mut(|m| m.surrender_focus(Id::new(("para", cid, j))));
            }
        } else if app.para_sel.is_some_and(|s| s.0 == cid) {
            app.para_sel = None;
        }
        match hit {
            Some(k) => app.press_para = Some((cid, k)),
            None if app.press_para.is_some_and(|p| p.0 == cid) => app.press_para = None,
            None => {}
        }
    }
    if !down {
        if app.press_para.is_some_and(|p| p.0 == cid) && !pressed {
            app.press_para = None;
        }
    } else if let (Some((pc, k)), Some(p)) = (app.press_para, pos) {
        if pc == cid {
            if let Some(j) = at(p) {
                if j != k {
                    let cur = char_at(app, j, p);
                    app.para_ends = cur.map(|c| if k < j { (app.press_char, c) } else { (c, app.press_char) });
                    app.para_sel = Some((cid, k.min(j), k.max(j)));
                    for q in 0..n {
                        ctx.memory_mut(|m| m.surrender_focus(Id::new(("para", cid, q))));
                    }
                } else if app.para_sel.is_some_and(|s| s.0 == cid) {
                    app.para_sel = None;
                }
            }
        }
    }
    let Some((sc, a, b)) = app.para_sel else { return };
    if sc != cid {
        return;
    }
    if b >= n {
        app.para_sel = None;
        return;
    }
    let acc = crate::mac::pal().accent;
    let (es, ee) = app.para_ends.unwrap_or((0, usize::MAX));
    for (i, r) in rects {
        if *i >= a && *i <= b {
            let part = (*i == a && es > 0) || (*i == b && ee != usize::MAX);
            match app.para_galleys.get(&(cid, *i)).filter(|_| part) {
                Some((gp, g)) => {
                    // Only the chosen characters of the first and the last paragraph.
                    let (from, to) = (if *i == a { es } else { 0 }, if *i == b { ee } else { usize::MAX });
                    let mut start = 0usize;
                    for row in &g.rows {
                        let cnt = row.char_count_including_newline();
                        let (s, e) = (from.max(start), to.min(start + cnt));
                        if s < e || (cnt == 0 && from <= start && start < to) {
                            let x0 = row.x_offset(s.saturating_sub(start));
                            let x1 = if e >= start + cnt { row.rect.right().max(x0 + 4.0) } else { row.x_offset(e - start) };
                            let rr = Rect::from_min_max(*gp + vec2(x0, row.rect.top()), *gp + vec2(x1, row.rect.bottom()));
                            ui.painter().rect_filled(rr, 2.0, acc.gamma_multiply(0.30));
                        }
                        start += cnt;
                    }
                }
                None => {
                    ui.painter().rect_filled(r.expand2(vec2(4.0, 0.0)), 3.0, acc.gamma_multiply(0.22));
                }
            }
        }
    }
    // Keys: only while no text field has the keyboard.
    if ctx.memory(|m| m.focused().is_some()) || *busy {
        return;
    }
    let ends = app.para_ends;
    let plain = |paras: &[Paragraph]| {
        paras[a..=b]
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let from = if k == 0 { ends.map_or(0, |e| e.0) } else { 0 };
                let to = if a + k == b { ends.map_or(usize::MAX, |e| e.1) } else { usize::MAX };
                let part: String = p.text.chars().skip(from).take(to.saturating_sub(from)).collect();
                resolve(&part, &app.maths, |r| math::to_text(r))
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let events = ctx.input(|i| i.events.clone());
    let mut copy = false;
    let mut cut = false;
    let mut del = false;
    let mut typed = String::new();
    let mut esc = false;
    for e in &events {
        match e {
            egui::Event::Copy => copy = true,
            egui::Event::Cut => cut = true,
            egui::Event::Key { key: Key::Backspace | Key::Delete, pressed: true, modifiers, .. } if !modifiers.command => del = true,
            egui::Event::Key { key: Key::Escape, pressed: true, .. } => esc = true,
            egui::Event::Text(t) if !t.chars().all(char::is_control) => typed.push_str(t),
            _ => {}
        }
    }
    if copy || cut {
        let text = plain(paras);
        app.copied_tex = String::new();
        ctx.copy_text(text);
    }
    if esc {
        app.para_sel = None;
    }
    if cut || del || !typed.is_empty() {
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Cut | egui::Event::Text(_) | egui::Event::Key { key: Key::Backspace | Key::Delete, .. })));
        let mut at_i = a;
        let mut cursor = if typed.is_empty() { 0 } else { typed.chars().count() };
        if let Some((s, e)) = ends {
            // Partly chosen ends: the rest of the first paragraph and the rest of the last grow together.
            let s = s.min(paras[a].char_len());
            let e = e.min(paras[b].char_len());
            let tail = paras[b].split_off(e);
            paras.drain(a + 1..=b);
            let _gone = paras[a].split_off(s);
            paras[a].append(tail);
            if !typed.is_empty() {
                paras[a].insert_text(s, &typed);
            }
            cursor = s + typed.chars().count();
        } else {
            paras.drain(a..=b);
            if !typed.is_empty() {
                paras.insert(a, Paragraph::new(&typed));
            } else if paras.is_empty() {
                paras.push(Paragraph::new(""));
                at_i = 0;
            }
        }
        let at_i = at_i.min(paras.len() - 1);
        app.want_focus = Some(FocusReq { cid, para: at_i, cursor: Some(cursor) });
        app.para_sel = None;
        *busy = true;
    }
}

/// The red dotted line under a misspelled word.
fn squiggle(painter: &egui::Painter, galley: &egui::Galley, at: egui::Pos2, a: usize, b: usize) {
    use egui::text::CCursor;
    let from = galley.pos_from_ccursor(CCursor::new(a));
    let to = galley.pos_from_ccursor(CCursor { index: b, prefer_next_row: false });
    let right = if (to.top() - from.top()).abs() < 1.0 { to.left() } else { galley.rect.right() };
    let mut x = at.x + from.left();
    while x < at.x + right {
        painter.circle_filled(pos2(x + 1.0, at.y + from.bottom() - 0.5), 1.0, Color32::from_rgb(0xFF, 0x3B, 0x30));
        x += 3.5;
    }
}

/// Splits a paragraph at its line breaks. Returns the pieces and where the cursor lands.
fn split_lines(mut p: Paragraph, cursor: usize) -> (Vec<Paragraph>, usize, usize) {
    p.normalize();
    let chars: Vec<char> = p.text.chars().collect();
    // Enter on an empty list item or tagged line ends the list instead.
    if chars.iter().all(|c| *c == '\n') && chars.len() == 1 && (p.list != ListKind::None || !p.tags.is_empty() || p.indent > 0) {
        p.text.clear();
        p.fmt.clear();
        if p.list != ListKind::None {
            p.list = ListKind::None;
        } else if !p.tags.is_empty() {
            p.tags.clear();
        } else {
            p.indent = p.indent.saturating_sub(1);
        }
        return (vec![p], 0, 0);
    }
    let mut pieces = vec![];
    let mut cur_text = String::new();
    let mut cur_fmt = vec![];
    let (mut k, mut off) = (0, 0);
    let mut found = false;
    for (idx, ch) in chars.iter().enumerate() {
        if idx == cursor && !found {
            k = pieces.len();
            off = cur_text.chars().count();
            found = true;
        }
        if *ch == '\n' {
            pieces.push((std::mem::take(&mut cur_text), std::mem::take(&mut cur_fmt)));
        } else {
            cur_text.push(*ch);
            cur_fmt.push(p.fmt[idx]);
        }
    }
    if !found {
        k = pieces.len();
        off = cur_text.chars().count();
    }
    pieces.push((cur_text, cur_fmt));
    let out = pieces
        .into_iter()
        .enumerate()
        .map(|(j, (text, fmt))| {
            let mut q = Paragraph {
                text,
                fmt,
                style: p.style,
                indent: p.indent,
                list: p.list,
                tags: p.tags.clone(),
                align: p.align,
                rule: p.rule && j == 0,
                lang: p.lang,
                list_fmt: p.list_fmt,
                list_start: if j == 0 { p.list_start } else { 0 },
                folded: false,
                rec: if j == 0 { p.rec.clone() } else { None },
            };
            if j > 0 {
                if p.style.is_heading() {
                    q.style = ParaStyle::Normal;
                }
                q.tags.iter_mut().for_each(|t| (t.done, t.due) = (false, None));
            }
            q.normalize();
            q
        })
        .collect();
    (out, k, off)
}

fn table_body(app: &mut App, ui: &mut Ui, cid: u64, cells: &mut Vec<Vec<String>>, widths: &mut [f32], borders: bool, style: &mut TableStyle, z: f32, text_color: Color32) {
    let ctx = ui.ctx().clone();
    let font = FontId::new(11.0 * PT_TO_PX * z, style::fam_body());
    let rows = cells.len();
    let cols = widths.len();
    for row in cells.iter_mut() {
        row.resize(cols, String::new());
    }
    style.reanchor(cells);
    let mut rects: Vec<Vec<Rect>> = vec![vec![Rect::NOTHING; cols]; rows];
    let mut spans_w: Vec<Vec<f32>> = vec![vec![0.0; cols]; rows];
    let mut add_row = false;
    let shade_slot = ui.painter().add(Shape::Noop);
    // Ergebnisse vorab: beim Zeichnen wird jede Zelle einzeln zum Ändern ausgeliehen.
    let shown: Vec<Vec<Option<String>>> = (0..rows).map(|r| (0..cols).map(|c| crate::sheet::is_formula(&cells[r][c]).then(|| crate::sheet::format_as(&crate::sheet::display(cells, r, c), style.cell(r, c).numfmt))).collect()).collect();
    let (line_col, head_col) = if luminance(text_color) > 128.0 { (Color32::from_gray(0x5A), Color32::from_gray(0x33)) } else { (Color32::from_gray(0xB4), Color32::from_rgb(0xEE, 0xEF, 0xF3)) };
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    ui.vertical(|ui| {
        for (r, row) in cells.iter_mut().enumerate() {
          ui.horizontal_top(|ui| {
            for (col, cell) in row.iter_mut().enumerate() {
                if style.covered_by(r, col).is_some() {
                    // Covered by the merged cell to its left.
                    rects[r][col] = Rect::from_min_size(ui.cursor().min, vec2(0.0, 0.0));
                    continue;
                }
                let span = style.span(r, col).unwrap_or(1).min(cols - col);
                let id = Id::new(("cell", cid, r, col));
                if app.want_cell == Some((cid, r, col)) {
                    ctx.memory_mut(|m| m.request_focus(id));
                    app.want_cell = None;
                    if std::mem::take(&mut app.scroll_to_focus) {
                        ui.scroll_to_rect(ui.cursor(), Some(egui::Align::Center));
                    }
                }
                if ctx.memory(|m| m.has_focus(id)) {
                    let next = if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab)) {
                        Some(if col > 0 { (r, style.covered_by(r, col - 1).unwrap_or(col - 1)) } else if r > 0 { (r - 1, cols - 1) } else { (r, col) })
                    } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                        if col + span < cols {
                            Some((r, col + span))
                        } else if r + 1 < rows {
                            Some((r + 1, 0))
                        } else {
                            add_row = true;
                            Some((r + 1, 0))
                        }
                    } else {
                        // Pfeiltasten wechseln die Zelle, sobald der Cursor am Rand des Zelltextes steht.
                        let pos: Option<(usize, usize, usize, usize, bool)> = ctx.data(|d| d.get_temp(Id::new(("cellpos", cid, r, col))));
                        match pos {
                            Some((at, row, nrows, len, plain)) if plain => {
                                let ctx2 = ctx.clone();
                                let go = |k: Key| ctx2.input_mut(|i| i.consume_key(Modifiers::NONE, k));
                                let end_of = |rr: usize, cc: usize| -> usize { ctx2.data(|d| d.get_temp::<(usize, usize, usize, usize, bool)>(Id::new(("cellpos", cid, rr, cc)))).map_or(0, |p| p.3) };
                                if at == 0 && go(Key::ArrowLeft) {
                                    if col > 0 {
                                        let nc = style.covered_by(r, col - 1).unwrap_or(col - 1);
                                        Some((r, nc, Some(end_of(r, nc))))
                                    } else if r > 0 {
                                        Some((r - 1, cols - 1, Some(end_of(r - 1, cols - 1))))
                                    } else {
                                        None
                                    }
                                } else if at == len && go(Key::ArrowRight) {
                                    if col + span < cols {
                                        Some((r, col + span, Some(0)))
                                    } else if r + 1 < rows {
                                        Some((r + 1, 0, Some(0)))
                                    } else {
                                        None
                                    }
                                } else if row == 0 && go(Key::ArrowUp) {
                                    (r > 0).then(|| (r - 1, col, None))
                                } else if row + 1 >= nrows && go(Key::ArrowDown) {
                                    (r + 1 < rows).then(|| (r + 1, col, None))
                                } else {
                                    None
                                }
                                .map(|(nr, nc, at)| {
                                    if let Some(at) = at {
                                        let tid = Id::new(("cell", cid, nr, nc));
                                        let mut st = egui::text_edit::TextEditState::load(&ctx, tid).unwrap_or_default();
                                        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                                        st.store(&ctx, tid);
                                    }
                                    (nr, nc)
                                })
                            }
                            _ => None,
                        }
                    };
                    if let Some((nr, nc)) = next {
                        app.want_cell = Some((cid, nr, nc));
                    }
                }
                let w = widths[col..col + span].iter().sum::<f32>() * z;
                let look = style.cell(r, col);
                let head = style.header && r == 0;
                let ink = match look.shade {
                    Some(s) if luminance(c(s)) > 120.0 => Color32::BLACK,
                    Some(_) => Color32::WHITE,
                    None => text_color,
                };
                let cell_fmt = [CharFmt { bold: head, ..Default::default() }];
                let old_text = cell.clone();
                let old_fmt: Vec<CharFmt> = style.rich_fmt(r, col, &old_text).map(|f| f.to_vec()).unwrap_or_default();
                let pending = if ctx.memory(|m| m.has_focus(id)) { app.pending_fmt } else { None };
                let (inl, back) = inline_begin(app, &ctx, cell, font.clone(), |_| font.size);
                if let Some((at, empty)) = back {
                    if empty {
                        *cell = cell.chars().enumerate().filter(|(k, _)| *k != at).map(|x| x.1).collect();
                    }
                    let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                    st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                    st.store(&ctx, id);
                    app.want_cell = Some((cid, r, col));
                    ctx.request_repaint();
                }
                let search = app.search_text();
                // Klassischer Skin: eine Zelle nur mit ✓ erscheint als Aufgabenhäkchen (lila Kreis).
                let tick = crate::skin::classic() && cell.trim() == "✓" && !ctx.memory(|m| m.has_focus(id));
                let jc = JobCtx { zoom: z, text_color: if tick { Color32::TRANSPARENT } else { ink }, search: &search, para_highlight: None, strike_all: false, objs: Some(&inl.objs) };
                let mut layouter = |ui: &Ui, s: &str, wrap: f32| {
                    // Solange die Zelle nicht bearbeitet wird, steht dort das Ergebnis der Formel.
                    let job = match shown[r][col].as_ref().filter(|_| !ui.memory(|m| m.has_focus(id))) {
                        Some(result) => richtext::build_job(result, &cell_fmt, ParaStyle::Normal, &jc, wrap, 0),
                        None if old_fmt.is_empty() && pending.is_none() => richtext::build_job(s, &cell_fmt, ParaStyle::Normal, &jc, wrap, 0),
                        None => {
                            let mut f = richtext::edit_fmt(&old_text, s, &old_fmt, pending);
                            f.iter_mut().for_each(|x| x.bold |= head);
                            richtext::build_job(s, &f, ParaStyle::Normal, &jc, wrap, 0)
                        }
                    };
                    ui.fonts(|f| f.layout_job(job))
                };
                let out = ui
                    .allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(w);
                        TextEdit::multiline(cell)
                            .id(id)
                            .interactive(crate::app::text_selection_allowed(app.tool))
                            .frame(false)
                            .font(font.clone())
                            .desired_width(w - 10.0 * z)
                            .desired_rows(1)
                            .lock_focus(true)
                            .margin(Margin::symmetric(5.0 * z, 3.0 * z))
                            .horizontal_align(match look.align {
                                Align::Left => egui::Align::LEFT,
                                Align::Center => egui::Align::Center,
                                Align::Right => egui::Align::RIGHT,
                            })
                            .layouter(&mut layouter)
                            .show(ui)
                    })
                    .inner;
                if tick {
                    let c = out.galley_pos + out.galley.size() / 2.0;
                    let rad = 9.0 * z;
                    let pal = crate::mac::pal();
                    ui.painter().circle_filled(c, rad, pal.action_fill());
                    let st = EStroke::new((1.6 * z).max(1.0), Color32::WHITE);
                    ui.painter().add(Shape::line(vec![c + vec2(-4.0 * z, 0.0), c + vec2(-1.2 * z, 3.0 * z), c + vec2(4.2 * z, -3.2 * z)], st));
                }
                let resp = out.response;
                if resp.changed() {
                    let f = richtext::edit_fmt(&old_text, cell, &old_fmt, pending);
                    style.set_rich(r, col, cell, f);
                }
                if inline_paint(app, ui, &inl, &out.galley, out.galley_pos, |_| ink) {
                    app.last_cell = Some((cid, r, col));
                }
                if resp.has_focus() {
                    if let Some((key, _)) = app.math {
                        app.leave_math(&ctx, key);
                    }
                    // Names of functions while a formula is typed: click (or Tab) takes the first.
                    let caret = out.cursor_range.map(|c| c.primary.ccursor.index).unwrap_or(0);
                    if let Some((start, found)) = crate::sheet::hints(cell, caret) {
                        let pal = crate::mac::pal();
                        let mut take: Option<&str> = if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab)) { Some(found[0].0) } else { None };
                        egui::Area::new(Id::new(("fhint", cid, r, col))).order(egui::Order::Foreground).fixed_pos(resp.rect.left_bottom() + vec2(0.0, 4.0)).show(&ctx, |ui| {
                            egui::Frame::popup(ui.style()).rounding(8.0).show(ui, |ui| {
                                for (name, syntax, what) in &found {
                                    let row = ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(*syntax).font(crate::mac::semibold(12.0)).color(pal.label));
                                        ui.label(egui::RichText::new(*what).font(crate::mac::font(11.5)).color(pal.secondary));
                                    });
                                    if ui.interact(row.response.rect, Id::new(("fhint_row", *name)), Sense::click()).clicked() {
                                        take = Some(name);
                                    }
                                }
                                ui.label(egui::RichText::new("Tab übernimmt den ersten Vorschlag").font(crate::mac::font(10.5)).color(pal.tertiary));
                            });
                        });
                        if let Some(name) = take {
                            let b0 = crate::model::char_to_byte(cell, start);
                            let b1 = crate::model::char_to_byte(cell, caret);
                            cell.replace_range(b0..b1, &format!("{name}("));
                            let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(start + name.chars().count() + 1))));
                            st.store(&ctx, id);
                            resp.request_focus();
                        }
                    }
                    if let Some(cr) = out.cursor_range {
                        let row = out.galley.from_ccursor(cr.primary.ccursor).rcursor.row;
                        let len = cell.chars().count();
                        ctx.data_mut(|d| d.insert_temp(Id::new(("cellpos", cid, r, col)), (cr.primary.ccursor.index, row, out.galley.rows.len(), len, cr.primary == cr.secondary)));
                    }
                    app.focused_cell = Some((cid, r, col));
                    app.last_cell = Some((cid, r, col));
                    if app.cell_fmt_target != Some((cid, r, col)) {
                        app.pending_fmt = None;
                    }
                    app.cell_fmt_target = Some((cid, r, col));
                }
                // The response covers only the text, not the margin around it.
                rects[r][col] = resp.rect.expand2(vec2(5.0, 3.0) * z);
                spans_w[r][col] = w;
            }
          });
        }
    });
    if add_row {
        cells.push(vec![String::new(); cols]);
    }
    if !app.printing && rows > 0 && cols > 0 {
        select_cells(app, ui, cid, cells, &rects, style);
    }
    if rows > 0 && cols > 0 {
        // Shading lies behind the text and fills the cell down to the end of its row.
        let mut fills = vec![];
        let cond = if style.cond.is_empty() { vec![] } else { style.cond_colors(cells) };
        for (r, row) in rects.iter().enumerate() {
            let bottom = row.iter().map(|x| x.bottom()).fold(f32::NEG_INFINITY, f32::max);
            for (col, cell) in row.iter().enumerate() {
                if style.covered_by(r, col).is_some() {
                    continue;
                }
                let fill = style.cell(r, col).shade.map(c).or((style.header && r == 0).then_some(head_col));
                let rule = cond.get(r).and_then(|x| x.get(col)).copied().flatten();
                if let (Some(rgba), None) = (rule, style.cell(r, col).shade) {
                    let area = Rect::from_min_max(cell.min, pos2(cell.left() + spans_w[r][col], bottom));
                    fills.push(Shape::rect_filled(area, 0.0, Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3])));
                } else if let Some(f) = fill {
                    let area = Rect::from_min_max(cell.min, pos2(cell.left() + spans_w[r][col], bottom));
                    fills.push(Shape::rect_filled(area, 0.0, f));
                }
            }
        }
        ui.painter().set(shade_slot, Shape::Vec(fills));
    }
    // The header row stays at the top of the view while the table scrolls under it.
    if style.header && rows > 1 && cols > 0 && !app.printing {
        let clip = ui.clip_rect();
        let top = rects[0].iter().map(|r| r.top()).fold(f32::INFINITY, f32::min);
        let head_h = rects[0].iter().map(|r| r.height()).fold(0.0f32, f32::max);
        let bottom = rects[rows - 1].iter().map(|r| r.bottom()).fold(f32::NEG_INFINITY, f32::max);
        if head_h > 0.0 && top < clip.top() - 1.0 && clip.top() < bottom - head_h {
            let y = clip.top().min(bottom - head_h);
            let left = rects[0][0].left();
            let right = left + widths.iter().sum::<f32>() * z;
            let painter = ui.painter().with_clip_rect(clip);
            painter.rect_filled(Rect::from_min_max(pos2(left, y), pos2(right, y + head_h)), 0.0, head_col);
            painter.line_segment([pos2(left, y + head_h), pos2(right, y + head_h)], EStroke::new(1.0_f32, line_col));
            for (col, text) in cells[0].iter().enumerate() {
                if style.covered_by(0, col).is_some() || rects[0][col].width() <= 0.0 {
                    continue;
                }
                let first = text.lines().next().unwrap_or("");
                painter.text(pos2(rects[0][col].left() + 6.0 * z, y + head_h / 2.0), egui::Align2::LEFT_CENTER, first, FontId::proportional(14.0 * z), text_color);
            }
        }
    }
    if rows > 0 && cols > 0 && app.tool == Tool::Type && !app.printing {
        let top = rects[0].iter().map(|r| r.top()).fold(f32::INFINITY, f32::min);
        let bottom = rects[rows - 1].iter().map(|r| r.bottom()).fold(f32::NEG_INFINITY, f32::max);
        for col in 0..cols {
            let x = rects[0][0].left() + widths[..=col].iter().sum::<f32>() * z;
            let grip = Rect::from_min_max(pos2(x - 3.0, top), pos2(x + 3.0, bottom));
            let resp = ui.interact(grip, Id::new(("colw", cid, col)), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeColumn);
                ui.painter().line_segment([pos2(x, top), pos2(x, bottom)], EStroke::new(2.0_f32, style::accent()));
            }
            if resp.dragged() {
                widths[col] = (widths[col] + resp.drag_delta().x / z).max(30.0);
            }
        }
    }
    // Grips at the left and top edge: drag a row or a column to another place.
    if rows > 0 && cols > 0 && app.tool == Tool::Type && !app.printing {
        let all = rects.iter().flatten().filter(|r| r.width() > 0.0).fold(Rect::NOTHING, |a, r| a.union(*r));
        let mine = app.table_drag.is_some_and(|d| d.0 == cid);
        if mine || ui.rect_contains_pointer(all.expand2(vec2(20.0, 16.0) * z)) {
            let pal = crate::mac::pal();
            let x0 = rects[0][0].left();
            let xs: Vec<f32> = std::iter::once(0.0).chain(widths.iter().scan(0.0, |a, w| { *a += w * z; Some(*a) })).map(|d| x0 + d).collect();
            let row_top = |r: usize| rects[r].iter().filter(|x| x.width() > 0.0).map(|x| x.top()).fold(f32::INFINITY, f32::min);
            let row_bottom = |r: usize| rects[r].iter().map(|x| x.bottom()).fold(f32::NEG_INFINITY, f32::max);
            for r in 0..rows {
                let grip = Rect::from_min_max(pos2(x0 - 15.0 * z, row_top(r)), pos2(x0 - 3.0 * z, row_bottom(r)));
                let resp = ui.interact(grip, Id::new(("rowgrip", cid, r)), Sense::drag());
                let active = resp.hovered() || resp.dragged();
                ui.painter().rect_filled(Rect::from_center_size(grip.center(), vec2(4.0, 14.0) * z), 2.0, if active { pal.accent } else { pal.tertiary.gamma_multiply(0.6) });
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
                }
                if resp.dragged() {
                    if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                        let target = (0..rows).find(|k| p.y < (row_top(*k) + row_bottom(*k)) / 2.0).unwrap_or(rows);
                        let y = if target < rows { row_top(target) } else { row_bottom(rows - 1) };
                        ui.painter().line_segment([pos2(xs[0], y), pos2(*xs.last().unwrap(), y)], EStroke::new(2.5_f32, pal.accent));
                        app.table_drag = Some((cid, true, r, target));
                    }
                }
                if resp.drag_stopped() {
                    app.table_move = app.table_drag.take().filter(|d| d.0 == cid && d.1);
                }
            }
            let top = row_top(0);
            for k in 0..cols {
                let grip = Rect::from_min_max(pos2(xs[k], top - 14.0 * z), pos2(xs[k + 1], top - 3.0 * z));
                let resp = ui.interact(grip, Id::new(("colgrip", cid, k)), Sense::drag());
                let active = resp.hovered() || resp.dragged();
                ui.painter().rect_filled(Rect::from_center_size(grip.center(), vec2(14.0, 4.0) * z), 2.0, if active { pal.accent } else { pal.tertiary.gamma_multiply(0.6) });
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
                }
                if resp.dragged() {
                    if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                        let target = (0..cols).find(|j| p.x < (xs[*j] + xs[*j + 1]) / 2.0).unwrap_or(cols);
                        ui.painter().line_segment([pos2(xs[target], top), pos2(xs[target], row_bottom(rows - 1))], EStroke::new(2.5_f32, pal.accent));
                        app.table_drag = Some((cid, false, k, target));
                    }
                }
                if resp.drag_stopped() {
                    app.table_move = app.table_drag.take().filter(|d| d.0 == cid && !d.1);
                }
            }
        }
    }
    if borders && rows > 0 && cols > 0 {
        let painter = ui.painter();
        let stroke = EStroke::new(1.0_f32, line_col);
        let mut ys = vec![];
        for row in &rects {
            ys.push(row.iter().map(|r| r.top()).fold(f32::INFINITY, f32::min));
        }
        let bottom = rects.last().unwrap().iter().map(|r| r.bottom()).fold(f32::NEG_INFINITY, f32::max);
        ys.push(bottom);
        let x0 = rects[0][0].left();
        let xs: Vec<f32> = std::iter::once(0.0).chain(widths.iter().scan(0.0, |a, w| { *a += w * z; Some(*a) })).map(|d| x0 + d).collect();
        let (l, rgt) = (xs[0], *xs.last().unwrap());
        for y in &ys {
            painter.line_segment([pos2(l, *y), pos2(rgt, *y)], stroke);
        }
        // Vertical lines row by row: a merged cell has none inside.
        for r in 0..rows {
            for (k, x) in xs.iter().enumerate() {
                if k > 0 && k < cols && style.covered_by(r, k).is_some() {
                    continue;
                }
                painter.line_segment([pos2(*x, ys[r]), pos2(*x, ys[r + 1])], stroke);
            }
        }
    }
}

/// An attached file: its name and size next to a small sheet; a double click opens it.
#[allow(clippy::too_many_arguments)]
/// A chart of a table on the same page.
fn chart_body(app: &mut App, ui: &mut Ui, cid: u64, source: u64, kind: u8, w: f32, h: f32, z: f32, text_color: Color32) {
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
    if resp.clicked() || resp.drag_started() {
        select(app, ui, cid);
    }
    let p = ui.painter().clone();
    let pal = crate::mac::pal();
    let Some((cells, header)) = app.chart_tables.get(&source) else {
        p.text(r.center(), egui::Align2::CENTER_CENTER, "Die Tabelle zum Diagramm fehlt", FontId::proportional(12.0 * z), pal.secondary);
        return;
    };
    let data = crate::chart::read(cells, *header);
    if data.series.is_empty() || data.labels.is_empty() {
        p.text(r.center(), egui::Align2::CENTER_CENTER, "Keine Zahlen in der Tabelle", FontId::proportional(12.0 * z), pal.secondary);
        return;
    }
    let font = FontId::proportional(10.5 * z);
    let color = |i: usize| c(style::BASE_COLORS[[4usize, 9, 2, 12, 6, 10][i % 6]]);
    let legend_h = 18.0 * z;
    let plot = Rect::from_min_max(r.min + vec2(46.0 * z, 8.0 * z), r.max - vec2(8.0 * z, 26.0 * z + legend_h));
    // Legend at the foot.
    let mut lx = r.left() + 46.0 * z;
    for (i, name) in data.names.iter().enumerate() {
        p.rect_filled(Rect::from_min_size(pos2(lx, r.bottom() - legend_h + 4.0 * z), vec2(9.0 * z, 9.0 * z)), 2.0, color(i));
        let g = p.text(pos2(lx + 13.0 * z, r.bottom() - legend_h + 3.0 * z), egui::Align2::LEFT_TOP, name, font.clone(), text_color);
        lx = g.right() + 12.0 * z;
    }
    if kind == 2 {
        // Pie of the first series.
        let vals: Vec<f64> = data.series[0].iter().map(|v| v.max(0.0)).collect();
        let sum: f64 = vals.iter().sum();
        if sum <= 0.0 {
            return;
        }
        let center = plot.center();
        let rad = plot.width().min(plot.height()) / 2.0 - 4.0 * z;
        let mut a0 = -std::f32::consts::FRAC_PI_2;
        for (i, v) in vals.iter().enumerate() {
            let sweep = (*v / sum) as f32 * std::f32::consts::TAU;
            let steps = ((sweep / 0.1).ceil() as usize).max(1);
            let mut pts = vec![center];
            for s in 0..=steps {
                let a = a0 + sweep * s as f32 / steps as f32;
                pts.push(center + vec2(a.cos(), a.sin()) * rad);
            }
            p.add(Shape::convex_polygon(pts, color(i), EStroke::new(1.0_f32, pal.window)));
            let mid = a0 + sweep / 2.0;
            if sweep > 0.25 {
                let at = center + vec2(mid.cos(), mid.sin()) * rad * 0.65;
                p.text(at, egui::Align2::CENTER_CENTER, data.labels.get(i).cloned().unwrap_or_default(), font.clone(), Color32::WHITE);
            }
            a0 += sweep;
        }
        return;
    }
    let max = data.series.iter().flatten().cloned().fold(0.0f64, f64::max).max(1e-9);
    let min = data.series.iter().flatten().cloned().fold(0.0f64, f64::min);
    let step = crate::chart::nice_step(max - min, 5.0);
    let top = (max / step).ceil() * step;
    let bottom = (min / step).floor() * step;
    let y_of = |v: f64| plot.bottom() - ((v - bottom) / (top - bottom).max(1e-9)) as f32 * plot.height();
    let mut g = bottom;
    while g <= top + step * 0.01 {
        let y = y_of(g);
        p.line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], EStroke::new(1.0_f32, pal.separator));
        p.text(pos2(plot.left() - 4.0 * z, y), egui::Align2::RIGHT_CENTER, format!("{g}"), font.clone(), pal.secondary);
        g += step;
    }
    let n = data.labels.len();
    let slot = plot.width() / n as f32;
    for (i, label) in data.labels.iter().enumerate() {
        let x = plot.left() + slot * (i as f32 + 0.5);
        let shown: String = if label.chars().count() > 10 { format!("{}…", label.chars().take(9).collect::<String>()) } else { label.clone() };
        p.text(pos2(x, plot.bottom() + 4.0 * z), egui::Align2::CENTER_TOP, shown, font.clone(), text_color);
    }
    let k = data.series.len();
    if kind == 1 {
        for (si, s) in data.series.iter().enumerate() {
            let pts: Vec<egui::Pos2> = s.iter().enumerate().map(|(i, v)| pos2(plot.left() + slot * (i as f32 + 0.5), y_of(*v))).collect();
            p.add(Shape::line(pts.clone(), EStroke::new(2.0 * z, color(si))));
            for pt in pts {
                p.circle_filled(pt, 3.0 * z, color(si));
            }
        }
    } else {
        let bar_w = slot * 0.7 / k as f32;
        for (si, s) in data.series.iter().enumerate() {
            for (i, v) in s.iter().enumerate() {
                let x0 = plot.left() + slot * (i as f32 + 0.15) + bar_w * si as f32;
                let (y0, y1) = (y_of(0.0f64.max(bottom)), y_of(*v));
                p.rect_filled(Rect::from_min_max(pos2(x0, y0.min(y1)), pos2(x0 + bar_w - 1.0, y0.max(y1))), 2.0, color(si));
            }
        }
    }
}

fn graph_body(app: &mut App, ui: &mut Ui, cid: u64, expr: &mut String, range: &mut f32, center: &mut [f32; 2], w: f32, h: f32, z: f32, text_color: Color32) {
    let pal = crate::mac::pal();
    ui.spacing_mut().item_spacing = vec2(6.0 * z, 4.0 * z);
    ui.horizontal(|ui| {
        TextEdit::singleline(expr)
            .id(Id::new(("graph", cid)))
            .hint_text("f(x)=sin(x); g(x)=x/2")
            .font(FontId::proportional(13.0 * z))
            .text_color(text_color)
            .desired_width((w - 90.0 * z).max(80.0))
            .show(ui);
        if !app.printing {
            if ui.button("−").on_hover_text("Größerer Ausschnitt").clicked() {
                *range = (*range * 1.5).min(1000.0);
            }
            if ui.button("+").on_hover_text("Kleinerer Ausschnitt").clicked() {
                *range = (*range / 1.5).max(0.5);
            }
        }
    });
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
    let resp = resp.on_hover_cursor(CursorIcon::Grab);
    if resp.clicked() {
        select(app, ui, cid);
    }
    // Ziehen verschiebt, Doppelklick führt zurück, Zoomgesten (oder ⌘ + Mausrad) zoomen um den Zeiger.
    let unit = |range: f32| w / 2.0 / range.max(0.1);
    if resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let d = resp.drag_delta() / unit(*range);
        *center = [center[0] - d.x, center[1] + d.y];
    }
    if resp.double_clicked() {
        *center = [0.0, 0.0];
        *range = 10.0;
    }
    if let Some(mouse) = resp.hover_pos() {
        app.over_graph = true;
        let factor = ui.input(|i| i.zoom_delta());
        if factor != 1.0 {
            let off = (mouse - r.center()) / unit(*range);
            (*center, *range) = crate::graph::zoom_view(*center, *range, [off.x, -off.y], factor);
        }
    }
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let rx = range.max(0.1);
    let ry = rx * h / w.max(1.0);
    let [cx, cy] = *center;
    let at = |x: f32, y: f32| pos2(r.center().x + (x - cx) / rx * w / 2.0, r.center().y - (y - cy) / ry * h / 2.0);
    let (left, right, bottom, top) = (cx - rx, cx + rx, cy - ry, cy + ry);
    // Grid lines at 1, 2 or 5 times a power of ten.
    let mut step = 10f32.powf((rx / 4.0).log10().floor());
    for f in [5.0, 2.0] {
        if step * f <= rx / 3.0 {
            step *= f;
            break;
        }
    }
    let small = FontId::proportional(9.5 * z);
    let label = |v: f32| format!("{}", (v * 1000.0).round() / 1000.0);
    // Liegt eine Achse außerhalb, bleiben ihre Zahlen am Rand stehen.
    let (axis_x, axis_y) = (crate::model::clampf(0.0, left + rx * 0.12, right), crate::model::clampf(0.0, bottom, top - ry * 0.14));
    for i in (left / step).floor() as i64..=(right / step).ceil() as i64 {
        let v = i as f32 * step;
        p.line_segment([at(v, bottom), at(v, top)], EStroke::new(1.0_f32, pal.separator));
        if i != 0 {
            p.text(at(v, axis_y) + vec2(0.0, 3.0), egui::Align2::CENTER_TOP, label(v), small.clone(), pal.secondary);
        }
    }
    for i in (bottom / step).floor() as i64..=(top / step).ceil() as i64 {
        let v = i as f32 * step;
        p.line_segment([at(left, v), at(right, v)], EStroke::new(1.0_f32, pal.separator));
        if i != 0 {
            p.text(at(axis_x, v) + vec2(-4.0, 0.0), egui::Align2::RIGHT_CENTER, label(v), small.clone(), pal.secondary);
        }
    }
    p.line_segment([at(left, 0.0), at(right, 0.0)], EStroke::new(1.3_f32, pal.secondary));
    p.line_segment([at(0.0, bottom), at(0.0, top)], EStroke::new(1.3_f32, pal.secondary));
    let colors = [style::accent(), Color32::from_rgb(0xE5, 0x48, 0x4D), Color32::from_rgb(0x2F, 0x9E, 0x44), Color32::from_rgb(0xF0, 0x8C, 0x00)];
    for (k, f) in crate::graph::functions(expr).iter().enumerate() {
        let col = colors[k % colors.len()];
        let samples = (w as usize).clamp(100, 1200);
        let mut run: Vec<egui::Pos2> = vec![];
        for i in 0..=samples {
            let x = left + 2.0 * rx * i as f32 / samples as f32;
            let y = crate::graph::eval(f, x as f64).map(|y| y as f32).filter(|y| y.is_finite() && (y - cy).abs() < ry * 3.0);
            match y {
                // A jump across the whole window is a pole, not a line.
                Some(y) if run.last().map_or(true, |l| (at(x, y).y - l.y).abs() < h) => run.push(at(x, y)),
                _ => {
                    if run.len() > 1 {
                        p.add(Shape::line(std::mem::take(&mut run), EStroke::new(1.8 * z, col)));
                    }
                    run.clear();
                    if let Some(y) = y {
                        run.push(at(x, y));
                    }
                }
            }
        }
        if run.len() > 1 {
            p.add(Shape::line(run, EStroke::new(1.8 * z, col)));
        }
    }
    let names = crate::graph::functions(expr);
    if names.len() > 1 {
        let font = FontId::proportional(11.0 * z);
        let lines: Vec<_> = names.iter().enumerate().map(|(k, f)| p.layout_no_wrap(format!("y = {f}"), font.clone(), colors[k % colors.len()])).collect();
        let w = lines.iter().map(|g| g.size().x).fold(0.0, f32::max);
        let h: f32 = lines.iter().map(|g| g.size().y).sum();
        let back = Rect::from_min_size(r.left_top() + vec2(6.0, 6.0) * z, vec2(w + 12.0 * z, h + 6.0 * z));
        p.rect_filled(back, 4.0, pal.group);
        let mut y = back.top() + 3.0 * z;
        for (k, g) in lines.into_iter().enumerate() {
            let height = g.size().y;
            p.galley(pos2(back.left() + 6.0 * z, y), g, colors[k % colors.len()]);
            y += height;
        }
    }
    let points = crate::solve::special_points(&names, left as f64, right as f64);
    let mut near = None;
    for (kind, x, y) in &points {
        let q = at(*x as f32, *y as f32);
        if !r.contains(q) {
            continue;
        }
        p.circle(q, 3.0 * z, pal.group, EStroke::new(1.2_f32, pal.secondary));
        if resp.hover_pos().is_some_and(|m| m.distance(q) < 8.0) {
            near = Some((q, format!("{} ({} | {})", kind.label(), label(*x as f32), label(*y as f32))));
        }
    }
    // Werte unter dem Zeiger.
    if let Some(mouse) = resp.hover_pos().filter(|_| !resp.dragged() && !app.printing) {
        let x = cx + (mouse.x - r.center().x) / unit(rx);
        p.line_segment([pos2(mouse.x, r.top()), pos2(mouse.x, r.bottom())], EStroke::new(1.0_f32, pal.secondary.gamma_multiply(0.6)));
        let mut text = vec![format!("x = {}", label(x))];
        for (k, f) in names.iter().enumerate() {
            if let Some(y) = crate::graph::eval(f, x as f64).map(|y| y as f32).filter(|y| y.is_finite()) {
                p.circle_filled(at(x, y), 3.5 * z, colors[k % colors.len()]);
                text.push(format!("{f} = {}", label(y)));
            }
        }
        let galley = p.layout_no_wrap(text.join("\n"), FontId::proportional(11.0 * z), pal.label);
        let size = galley.size() + vec2(10.0, 6.0);
        let back = Rect::from_min_size(pos2(r.right() - size.x - 4.0, r.bottom() - size.y - 4.0), size);
        p.rect_filled(back, 4.0, pal.group);
        p.galley(back.min + vec2(5.0, 3.0), galley, pal.label);
    }
    if let Some((q, text)) = near {
        let galley = p.layout_no_wrap(text, FontId::proportional(11.0 * z), pal.label);
        let size = galley.size() + vec2(10.0, 6.0);
        let min = pos2((q.x + 8.0).min(r.right() - size.x - 2.0), (q.y - size.y - 6.0).max(r.top() + 2.0));
        p.rect_filled(Rect::from_min_size(min, size), 4.0, pal.group);
        p.galley(min + vec2(5.0, 3.0), galley, pal.label);
    }
    p.rect_stroke(r, 6.0, EStroke::new(1.0_f32, pal.separator));
}

#[allow(clippy::too_many_arguments)]
fn file_body(app: &mut App, ui: &mut Ui, cid: u64, file: &str, name: &str, size: u64, w: f32, z: f32) {
    let pal = crate::mac::pal();
    let (r, _) = ui.allocate_exact_size(vec2(w, 46.0 * z), Sense::hover());
    let ext_low = std::path::Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let audio = crate::io::AUDIO.contains(&ext_low.as_str());
    let path = if audio { app.plain_path("dateien", file) } else { app.data_dir.join("dateien").join(file) };
    let playing = audio && crate::macos::playing(&path);
    let resp = ui.interact(r, Id::new(("file", cid)), Sense::click()).on_hover_text(if audio { "Klicken spielt die Aufnahme ab" } else { "Doppelklick öffnet die Datei" });
    let hv = crate::mac::anim(ui.ctx(), resp.id.with("hv"), resp.hovered(), 0.14);
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    p.rect_filled(r, 9.0 * z, crate::mac::mix_col(pal.group, pal.hover, hv));
    let sheet = Rect::from_min_size(r.left_top() + vec2(10.0, 7.0) * z, vec2(26.0, 32.0) * z);
    p.rect_filled(sheet, 4.0 * z, pal.accent);
    let ext: String = std::path::Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_uppercase().chars().take(4).collect();
    p.text(sheet.center(), egui::Align2::CENTER_CENTER, if playing { "■".into() } else if audio { "▶".into() } else { ext }, FontId::new(8.5 * z, crate::mac::ui_semibold()), pal.on_accent);
    p.text(r.left_top() + vec2(46.0, 8.0) * z, egui::Align2::LEFT_TOP, name, FontId::proportional(13.0 * z), pal.label);
    p.text(r.left_top() + vec2(46.0, 25.0) * z, egui::Align2::LEFT_TOP, crate::extras::size_text(size), FontId::proportional(11.0 * z), pal.secondary);
    // Pictures and PDFs can show themselves below the bar: the arrow at the right opens and closes that.
    let previewable = ["png", "jpg", "jpeg", "pdf"].contains(&ext_low.as_str());
    let open = app.preview_open.contains(&cid);
    let mut toggled = false;
    if previewable && !app.printing {
        let arrow = Rect::from_center_size(pos2(r.right() - 20.0 * z, r.center().y), vec2(26.0, 26.0) * z);
        let ar = ui.interact(arrow, Id::new(("filepreview", cid)), Sense::click()).on_hover_text("Vorschau ein- oder ausblenden");
        let t = crate::mac::anim(ui.ctx(), ar.id.with("open"), open, 0.18);
        crate::mac::chevron(&p, arrow.center(), t, pal.secondary);
        if ar.clicked() {
            toggled = true;
            if open {
                app.preview_open.remove(&cid);
            } else {
                app.preview_open.insert(cid);
            }
        }
    }
    // A video or an Office document shows its first picture; a click opens it in the system's preview.
    let is_video = ["mov", "mp4", "m4v"].contains(&ext_low.as_str());
    let inline_video = is_video && app.video_open.contains(&cid) && !app.printing;
    if inline_video {
        let x = Rect::from_center_size(pos2(r.right() - 20.0 * z, r.center().y), vec2(26.0, 26.0) * z);
        let xr = ui.interact(x, Id::new(("videoclose", cid)), Sense::click()).on_hover_text("Video schließen");
        ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "✕", FontId::proportional(13.0 * z), if xr.hovered() { pal.label } else { pal.secondary });
        if xr.clicked() {
            app.video_open.remove(&cid);
        }
    }
    if (is_video || ["docx", "doc", "xlsx", "xls", "pptx", "ppt", "pages", "numbers", "key", "odt", "ods", "odp", "rtf"].contains(&ext_low.as_str())) && !app.printing {
        let key = format!("poster:{file}");
        if !app.textures.contains_key(&key) && !app.failed_posters.contains(&key) {
            let plain = app.plain_path("dateien", file);
            let dir = app.data_dir.join(".offen");
            let _ = std::fs::create_dir_all(&dir);
            let shot = std::process::Command::new("qlmanage").arg("-t").arg("-s").arg("720").arg("-o").arg(&dir).arg(&plain).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
            let png = dir.join(format!("{}.png", plain.file_name().and_then(|n| n.to_str()).unwrap_or("")));
            let loaded = shot.ok().and_then(|_| std::fs::read(&png).ok()).and_then(|d| crate::io::decode_image(&d).ok()).map(|i| i.to_rgba8());
            let _ = std::fs::remove_file(&png);
            match loaded {
                Some(img) => {
                    let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
                    let tex = ui.ctx().load_texture(&key, ci, egui::TextureOptions::LINEAR);
                    app.textures.insert(key.clone(), tex);
                }
                None => {
                    app.failed_posters.insert(key.clone());
                }
            }
        }
        if let Some(tex) = app.textures.get(&key) {
            let size = tex.size_vec2();
            let ph = ((w - 8.0 * z) * size.y / size.x.max(1.0)).min(1200.0 * z);
            let pw = ph * size.x / size.y.max(1.0);
            let (pr, presp) = ui.allocate_exact_size(vec2(w, ph + 6.0 * z), if inline_video { Sense::hover() } else { Sense::click() });
            let img = Rect::from_min_size(pr.left_top() + vec2(4.0, 3.0) * z, vec2(pw, ph));
            if inline_video {
                // The player takes the place of the picture, so the note does not grow.
                ui.painter().rect_filled(img, 6.0 * z, Color32::BLACK);
                let shown = img.intersect(ui.clip_rect());
                if ui.is_rect_visible(img) && ui.clip_rect().contains(img.center()) && shown.width() > 20.0 && shown.height() > 20.0 {
                    let plain = app.plain_path("dateien", file);
                    let url = format!("file://{}", plain.to_string_lossy().bytes().map(|b| if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>());
                    crate::macos::web_view(cid, &url, [shown.left(), shown.top(), shown.width(), shown.height()], 0);
                }
            } else {
            ui.painter().image(tex.id(), img, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            let hv = crate::mac::anim(ui.ctx(), presp.id.with("hv"), presp.hovered(), 0.14);
            if is_video {
                ui.painter().circle_filled(img.center(), (22.0 + 3.0 * hv) * z, Color32::from_black_alpha(150));
                let c = img.center();
                ui.painter().add(Shape::convex_polygon(vec![c + vec2(-6.0, -10.0) * z, c + vec2(-6.0, 10.0) * z, c + vec2(11.0, 0.0) * z], Color32::WHITE, EStroke::NONE));
            } else {
                ui.painter().rect_stroke(img, 2.0, EStroke::new(1.0_f32, pal.separator));
            }
            let presp = presp.on_hover_text(if is_video { "Klick spielt das Video hier ab, Doppelklick öffnet es im Player" } else { "Klicken zeigt das ganze Dokument" });
            if is_video && presp.double_clicked() {
                select(app, ui, cid);
                app.video_open.remove(&cid);
                app.quick_look(file);
            } else if is_video && presp.clicked() {
                select(app, ui, cid);
                app.video_open.insert(cid);
            } else if !is_video && presp.clicked() {
                select(app, ui, cid);
                app.quick_look(file);
            }
            }
        }
    }
    // While a recording plays: a bar to jump around in it and the speed.
    if audio {
        if let Some((t, d)) = crate::macos::play_pos(&path) {
            ui.ctx().request_repaint();
            let (br, _) = ui.allocate_exact_size(vec2(w, 22.0 * z), Sense::hover());
            let speed = Rect::from_min_size(pos2(br.right() - 44.0 * z, br.top() + 2.0 * z), vec2(42.0, 18.0) * z);
            let bar = Rect::from_min_max(pos2(br.left() + 46.0 * z, br.center().y - 3.0 * z), pos2(speed.left() - 52.0 * z, br.center().y + 3.0 * z));
            let sr = ui.interact(bar.expand2(vec2(0.0, 8.0)), Id::new(("seek", cid)), Sense::click_and_drag()).on_hover_text("Klicken oder ziehen springt zur Stelle");
            let frac = (t / d.max(0.01)) as f32;
            let pp = ui.painter();
            pp.rect_filled(bar, 3.0, pal.separator);
            pp.rect_filled(Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * frac, bar.bottom())), 3.0, pal.accent);
            pp.circle_filled(pos2(bar.left() + bar.width() * frac, bar.center().y), 5.0 * z, pal.accent);
            let fmt = |s: f64| format!("{}:{:02}", s as u64 / 60, s as u64 % 60);
            pp.text(pos2(bar.right() + 6.0 * z, br.center().y), egui::Align2::LEFT_CENTER, format!("{} / {}", fmt(t), fmt(d)), FontId::proportional(10.5 * z), pal.secondary);
            if sr.clicked() || sr.dragged() {
                if let Some(pt) = sr.interact_pointer_pos() {
                    crate::macos::play_seek(((pt.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0) as f64 * d);
                }
            }
            let rate = crate::macos::rate();
            let rr = ui.interact(speed, Id::new(("rate", cid)), Sense::click()).on_hover_text("Geschwindigkeit ändern");
            ui.painter().rect_filled(speed, 9.0 * z, crate::mac::mix_col(pal.group, pal.hover, if rr.hovered() { 1.0 } else { 0.0 }));
            ui.painter().text(speed.center(), egui::Align2::CENTER_CENTER, format!("{rate}×"), FontId::proportional(11.0 * z), pal.label);
            if rr.clicked() {
                let next = [0.75f32, 1.0, 1.25, 1.5, 2.0].iter().copied().find(|v| *v > rate + 0.01).unwrap_or(0.75);
                crate::macos::play_rate(next);
            }
        }
    }
    if open && previewable {
        let key = format!("preview:{file}");
        let miss = format!("{key}#{}", app.unlocked.len());
        if !app.textures.contains_key(&key) && !app.failed_posters.contains(&miss) {
            let loaded: Option<image::RgbaImage> = if ext_low == "pdf" {
                let plain = app.plain_path("dateien", file);
                crate::macos::pdf_pages(&plain, 1.5, 1).into_iter().next().map(|x| x.0)
            } else {
                crate::store::read_file(&app.data_dir.join("dateien").join(file), app.keys.values()).and_then(|d| crate::io::decode_image(&d).ok()).map(|i| i.to_rgba8())
            };
            match loaded {
                Some(img) => {
                    let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
                    let tex = ui.ctx().load_texture(&key, ci, egui::TextureOptions::LINEAR);
                    app.textures.insert(key.clone(), tex);
                }
                None => {
                    app.failed_posters.insert(miss);
                }
            }
        }
        if let Some(tex) = app.textures.get(&key) {
            let size = tex.size_vec2();
            let pw = w - 8.0 * z;
            let ph = (pw * size.y / size.x.max(1.0)).min(900.0 * z);
            let (pr, _) = ui.allocate_exact_size(vec2(w, ph + 6.0 * z), Sense::hover());
            let img = Rect::from_min_size(pr.left_top() + vec2(4.0, 3.0) * z, vec2(ph * size.x / size.y.max(1.0), ph).min(vec2(pw, ph)));
            ui.painter().image(tex.id(), img, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            ui.painter().rect_stroke(img, 2.0, EStroke::new(1.0_f32, pal.separator));
        }
    }
    if resp.clicked() && !toggled {
        select(app, ui, cid);
    }
    if audio && resp.clicked() {
        crate::macos::play_toggle(&path);
    } else if !audio && resp.double_clicked() {
        app.open_file(file);
    }
}

/// Returns how far the picture was dragged: pictures and printouts move by plain click and drag.
fn image_body(app: &mut App, ui: &mut Ui, cid: u64, file: &str, w: f32, h: f32, caption: &mut String, z: f32, look: CardLook) -> Vec2 {
    let rot = look.rot;
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
    if resp.clicked() || resp.drag_started() {
        select(app, ui, cid);
    }
    let mut moved = Vec2::ZERO;
    if resp.dragged() && app.tool == Tool::Type {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        moved = resp.drag_delta();
    }
    if resp.on_hover_text("Klick wählt aus, ziehen verschiebt, Doppelklick zeigt das Bild groß").double_clicked() {
        app.viewer = Some(file.to_string());
    }
    // A corrected picture has a texture of its own, so the original stays untouched.
    let key = if look.corrected() { format!("{file}|{}|{}|{}", look.gray, look.bright, look.contrast) } else { file.to_string() };
    // Ein Bild, das sich nicht lesen ließ, wird nicht in jedem Bild neu von der Platte geholt (nach dem Entsperren erneut versucht).
    let miss = format!("bild:{key}#{}", app.unlocked.len());
    if !app.textures.contains_key(&key) && !app.failed_posters.contains(&miss) {
        let path = app.data_dir.join("bilder").join(file);
        let data = crate::store::read_file(&path, app.keys.values());
        let decoded = data.map(|d| crate::io::decode_image(&d));
        if !matches!(decoded, Some(Ok(_))) {
            app.failed_posters.insert(miss);
        }
        if let Some(Ok(img)) = decoded {
            let mut rgba = img.to_rgba8();
            if look.corrected() {
                look.correct(&mut rgba);
            }
            let ci = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
            let tex = ui.ctx().load_texture(&key, ci, egui::TextureOptions::LINEAR);
            app.textures.insert(key.clone(), tex);
        }
    }
    match app.textures.get(&key) {
        Some(tex) => {
            if rot.abs() < 0.001 {
                ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            } else {
                // Turned about its middle: a textured quad.
                let (sin, cos) = rot.sin_cos();
                let turn = |p: egui::Vec2| r.center() + vec2(p.x * cos - p.y * sin, p.x * sin + p.y * cos);
                let (hw, hh) = (r.width() / 2.0, r.height() / 2.0);
                let mut mesh = egui::Mesh::with_texture(tex.id());
                for (p, uv) in [(vec2(-hw, -hh), pos2(0.0, 0.0)), (vec2(hw, -hh), pos2(1.0, 0.0)), (vec2(hw, hh), pos2(1.0, 1.0)), (vec2(-hw, hh), pos2(0.0, 1.0))] {
                    mesh.vertices.push(egui::epaint::Vertex { pos: turn(p), uv, color: Color32::WHITE });
                }
                mesh.indices.extend([0, 1, 2, 0, 2, 3]);
                ui.painter().add(Shape::mesh(mesh));
            }
        }
        None => {
            ui.painter().rect_filled(r, 2.0, Color32::from_rgb(0xEE, 0xEE, 0xEE));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "Bild nicht gefunden", FontId::proportional(13.0), Color32::GRAY);
        }
    }
    // Caption: always shown when there is one, otherwise only while the picture is selected.
    if !caption.is_empty() || app.selected == Some(cid) {
        ui.add(
            TextEdit::singleline(caption)
                .id(Id::new(("caption", cid)))
                .frame(false)
                .hint_text("Bildunterschrift")
                .font(crate::mac::font(11.0 * z))
                .text_color(crate::mac::pal().secondary)
                .horizontal_align(egui::Align::Center)
                .desired_width(w),
        );
    }
    moved
}

fn stroke_shape(s: &Stroke, origin: egui::Pos2, z: f32, invert: bool) -> Shape {
    // On a dark page black ink is shown white (and the other way round).
    let rgb = if invert && s.color == [0, 0, 0] { [0xFF, 0xFF, 0xFF] } else { s.color };
    let col = style::ink_color(s.kind, rgb);
    let width = (s.mm * MM_TO_PX * z).max(1.0);
    let mut pts: Vec<egui::Pos2> = s.pts.iter().map(|p| origin + vec2(p[0], p[1]) * z).collect();
    pts.dedup();
    let fill = s.fill.filter(|_| crate::ink::can_fill(&s.pts)).map(|rgb| c(rgb).gamma_multiply(0.3));
    if s.dashed && pts.len() > 1 {
        let mut parts = Shape::dashed_line(&pts, EStroke::new(width, col), width * 3.0 + 4.0, width * 2.0 + 3.0);
        if let Some(f) = fill {
            parts.insert(0, Shape::convex_polygon(pts[1..].to_vec(), f, EStroke::NONE));
        }
        return Shape::Vec(parts);
    }
    if let Some(f) = fill {
        let outline = Shape::line(pts.clone(), EStroke::new(width, col));
        return Shape::Vec(vec![Shape::convex_polygon(pts[1..].to_vec(), f, EStroke::NONE), outline]);
    }
    if pts.len() == 1 {
        Shape::circle_filled(pts[0], width / 2.0, col)
    } else {
        // A line that doubles back on itself (arrow heads, zigzags) is drawn in parts: one path would be
        // bent out of shape at such a point.
        let turns = |i: &usize| {
            let (a, b) = (pts[*i] - pts[*i - 1], pts[*i + 1] - pts[*i]);
            a.dot(b) < -0.6 * a.length() * b.length()
        };
        let cuts: Vec<usize> = (1..pts.len() - 1).filter(turns).collect();
        if cuts.is_empty() {
            return Shape::line(pts, EStroke::new(width, col));
        }
        let mut parts = vec![];
        let mut from = 0;
        for &to in cuts.iter().chain(std::iter::once(&(pts.len() - 1))) {
            parts.push(Shape::line(pts[from..=to].to_vec(), EStroke::new(width, col)));
            if s.kind != InkKind::Highlighter && to + 1 < pts.len() {
                parts.push(Shape::circle_filled(pts[to], width / 2.0, col));
            }
            from = to;
        }
        Shape::Vec(parts)
    }
}

fn draw_ink(app: &mut App, painter: &egui::Painter, origin: egui::Pos2, z: f32, page: &Page) {
    let inv = app.lib.settings.dark && page.color.is_none();
    // Replay: the strokes appear point by point in the order they were drawn.
    let total: usize = page.strokes.iter().map(|s| s.pts.len() + 6).sum();
    let mut left = usize::MAX;
    if let Some(t0) = app.replay {
        let speed = (total as f64 / 12.0).max(90.0);
        left = ((painter.ctx().input(|i| i.time) - t0) * speed) as usize;
        if left >= total {
            app.replay = None;
        }
        painter.ctx().request_repaint();
    }
    let mut shown = vec![];
    // Was außerhalb des sichtbaren Bereichs liegt, wird nicht in Formen umgerechnet (lange Handschriftseiten).
    let view = painter.clip_rect().expand(40.0);
    for s in &page.strokes {
        if left == 0 {
            break;
        }
        let pad = s.mm * MM_TO_PX * z;
        let seen = s.pts.iter().fold(None::<Rect>, |r, p| {
            let q = origin + vec2(p[0], p[1]) * z;
            Some(r.map_or(Rect::from_min_max(q, q), |r| r.union(Rect::from_min_max(q, q))))
        });
        if seen.is_some_and(|r| !r.expand(pad).intersects(view)) {
            left = left.saturating_sub(s.pts.len() + 6);
            continue;
        }
        if s.pts.len() <= left {
            shown.push((s.kind, stroke_shape(s, origin, z, inv)));
        } else {
            let part = Stroke { pts: s.pts[..left].to_vec(), ..s.clone() };
            shown.push((s.kind, stroke_shape(&part, origin, z, inv)));
        }
        left = left.saturating_sub(s.pts.len() + 6);
    }
    let (under, over): (Vec<_>, Vec<_>) = shown.into_iter().partition(|s| s.0 == InkKind::Highlighter);
    painter.extend(under.into_iter().chain(over).map(|s| s.1));
    if let Some(s) = &app.drawing {
        painter.add(stroke_shape(s, origin, z, inv));
    }
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let (qx, qy) = (a[0] + t * dx, a[1] + t * dy);
    ((p[0] - qx).powi(2) + (p[1] - qy).powi(2)).sqrt()
}

pub const RULER_LEN: f32 = 567.0;
pub const RULER_W: f32 = 54.0;

/// The ruler's corner and axis vectors: (centre, along, across).
fn ruler_axes(_c: [f32; 2], angle: f32) -> ([f32; 2], [f32; 2]) {
    let (s, k) = angle.sin_cos();
    ([k, s], [-s, k])
}

/// The point on the infinite line a-b that is closest to p.
fn project(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = (dx * dx + dy * dy).max(0.0001);
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2;
    [a[0] + t * dx, a[1] + t * dy]
}

/// Draws the ruler (with millimetres) and handles taking it; returns true while it is being moved or turned.
fn ruler_ui(app: &mut App, ui: &mut Ui, ov: &egui::Response, origin: egui::Pos2, z: f32) -> bool {
    let Some((c, angle)) = app.ruler else { return false };
    let pal = crate::mac::pal();
    let (u, v) = ruler_axes(c, angle);
    let pt = |a: f32, b: f32| origin + vec2(c[0] + u[0] * a + v[0] * b, c[1] + u[1] * a + v[1] * b) * z;
    let (hl, hw) = (RULER_LEN / 2.0, RULER_W / 2.0);
    let painter = ui.painter().clone();
    let proto = app.protractor;
    let pr = hl * 0.72;
    if !proto {
        let body = vec![pt(-hl, -hw), pt(hl, -hw), pt(hl, hw), pt(-hl, hw)];
        painter.add(Shape::convex_polygon(body, pal.accent.gamma_multiply(0.16), EStroke::new(1.2_f32, pal.accent.gamma_multiply(0.7))));
    }
    // Millimetres along the upper edge, centimetres numbered.
    let mm = 3.7795f32;
    let n = if proto { -1 } else { (RULER_LEN / mm) as i32 };
    for i in 0..=n {
        let a = -hl + i as f32 * mm;
        let len = if i % 10 == 0 { 12.0 } else if i % 5 == 0 { 8.0 } else { 4.5 };
        painter.line_segment([pt(a, -hw), pt(a, -hw + len)], EStroke::new(1.0_f32, pal.label.gamma_multiply(0.8)));
        if i % 10 == 0 && i > 0 {
            painter.text(pt(a, -hw + 22.0), egui::Align2::CENTER_CENTER, format!("{}", i / 10), FontId::proportional(10.0 * z.min(1.5)), pal.label.gamma_multiply(0.8));
        }
    }
    if app.protractor {
        // Half disc under the lower edge; 0° lies along the edge, the scale runs both ways.
        let r = pr;
        let on = |t: f32, rad: f32| pt(r * 0.0 + rad * t.cos(), hw + rad * t.sin());
        let rim: Vec<egui::Pos2> = (0..=90).map(|i| on(std::f32::consts::PI * i as f32 / 90.0, r)).collect();
        painter.add(Shape::convex_polygon(rim.clone(), pal.accent.gamma_multiply(0.10), EStroke::new(1.2_f32, pal.accent.gamma_multiply(0.7))));
        for d in 0..=180 {
            let t = (d as f32).to_radians();
            let len = if d % 10 == 0 { 11.0 } else if d % 5 == 0 { 7.0 } else { 4.0 };
            painter.line_segment([on(t, r), on(t, r - len)], EStroke::new(1.0_f32, pal.label.gamma_multiply(0.8)));
            if d % 10 == 0 {
                let fs = FontId::proportional(9.0 * z.min(1.5));
                painter.text(on(t, r - 22.0), egui::Align2::CENTER_CENTER, format!("{}", d), fs.clone(), pal.label.gamma_multiply(0.8));
                painter.text(on(t, r - 38.0), egui::Align2::CENTER_CENTER, format!("{}", 180 - d), fs, pal.label.gamma_multiply(0.55));
            }
        }
        painter.circle_filled(on(0.0, 0.0), 3.0, pal.accent);
        painter.line_segment([pt(-r, hw), pt(r, hw)], EStroke::new(1.4_f32, pal.accent.gamma_multiply(0.8)));
    }
    // The knob for turning, at the right end (of the baseline for the protractor).
    let kl = if proto { [pr - 14.0, hw] } else { [hl - 14.0, 0.0] };
    let knob = pt(kl[0], kl[1]);
    painter.circle_filled(knob, 7.0, pal.accent);
    painter.circle_stroke(knob, 7.0, EStroke::new(1.5_f32, Color32::WHITE));
    let deg = (angle.to_degrees() % 180.0 + 180.0) % 180.0;
    if app.ruler_grab.is_some() {
        painter.text(pt(0.0, 0.0), egui::Align2::CENTER_CENTER, format!("{:.0}°", if deg > 90.0 { deg - 180.0 } else { deg }), FontId::proportional(13.0), pal.label);
    }
    let local = |p: egui::Pos2| {
        let q = (p - origin) / z;
        let (dx, dy) = (q.x - c[0], q.y - c[1]);
        [dx * u[0] + dy * u[1], dx * v[0] + dy * v[1]]
    };
    if ov.drag_started() {
        if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
            let l = local(p);
            if (l[0] - kl[0]).hypot(l[1] - kl[1]) < 14.0 {
                app.ruler_grab = Some(crate::app::RulerGrab::Turn);
            } else if (!proto && l[0].abs() <= hl && l[1].abs() <= hw - 14.0) || (proto && l[1] > hw + 4.0 && l[0].hypot(l[1] - hw) <= pr) {
                // Only the middle band takes the ruler; the long edges stay free for drawing along them.
                app.ruler_grab = Some(crate::app::RulerGrab::Move(l));
            }
        }
    }
    if ov.dragged() {
        if let (Some(g), Some(p)) = (app.ruler_grab, ov.interact_pointer_pos()) {
            let q = (p - origin) / z;
            match g {
                crate::app::RulerGrab::Move(off) => {
                    // The same spot of the ruler stays under the pointer.
                    app.ruler = Some(([q.x - (u[0] * off[0] + v[0] * off[1]), q.y - (u[1] * off[0] + v[1] * off[1])], angle));
                }
                crate::app::RulerGrab::Turn => {
                    let mut a = (q.y - c[1]).atan2(q.x - c[0]);
                    let snap = if ui.input(|i| i.modifiers.shift) { std::f32::consts::PI / 12.0 } else { 0.0 };
                    if snap > 0.0 {
                        a = (a / snap).round() * snap;
                    } else {
                        // Gently locks at the right angles (0°, 45°, 90° …).
                        let step = std::f32::consts::FRAC_PI_4;
                        let near = (a / step).round() * step;
                        if (a - near).abs() < 0.035 {
                            a = near;
                        }
                    }
                    app.ruler = Some((c, a));
                }
            }
        }
    }
    let busy = app.ruler_grab.is_some();
    if ov.drag_stopped() || (!ov.dragged() && !ov.drag_started()) {
        app.ruler_grab = None;
    }
    busy
}

fn ink_input(app: &mut App, ui: &mut Ui, rect: Rect, origin: egui::Pos2, z: f32, page: &mut Page) {
    if app.tool == Tool::Type {
        // The ruler stays where it is when changing the mode; it only takes the pointer over itself.
        if app.ruler.is_some() {
            let ov = ui.interact(Rect::NOTHING, Id::new(("ink", page.id)), Sense::hover());
            ruler_ui(app, ui, &ov, origin, z);
        }
        return;
    }
    let ov = ui.interact(rect, Id::new(("ink", page.id)), Sense::click_and_drag());
    if ruler_ui(app, ui, &ov, origin, z) {
        return;
    }
    if ov.hovered() {
        ui.ctx().set_cursor_icon(match app.tool { Tool::Eraser => CursorIcon::Cell, Tool::Laser => CursorIcon::None, Tool::Lasso => CursorIcon::Default, Tool::Space => CursorIcon::ResizeVertical, _ => CursorIcon::Crosshair });
    }
    let to_page = |p: egui::Pos2| {
        let v = (p - origin) / z;
        [v.x, v.y]
    };
    match app.tool {
        Tool::Ink(kind) => {
            let (color, mm) = match kind {
                InkKind::Pen => app.pen,
                InkKind::Pencil => app.pencil,
                InkKind::Highlighter => app.highlighter,
            };
            if ov.drag_started() {
                let start = ui.input(|i| i.pointer.press_origin()).map(to_page);
                // Starting close to a long edge of the ruler: the stroke runs along it as a straight line.
                app.ruler_edge = app.ruler.and_then(|(c, ang)| {
                    let s = start?;
                    let (u, v) = ruler_axes(c, ang);
                    let (dx, dy) = (s[0] - c[0], s[1] - c[1]);
                    let (a, b) = (dx * u[0] + dy * u[1], dx * v[0] + dy * v[1]);
                    let side = if (b + RULER_W / 2.0).abs() < 12.0 && !app.protractor { -1.0 } else if (b - RULER_W / 2.0).abs() < 12.0 { 1.0 } else { return None };
                    (a.abs() < if app.protractor { RULER_LEN * 0.36 + 12.0 } else { RULER_LEN / 2.0 + 12.0 }).then(|| {
                        let o = [c[0] + v[0] * side * RULER_W / 2.0, c[1] + v[1] * side * RULER_W / 2.0];
                        (o, [o[0] + u[0], o[1] + u[1]])
                    })
                });
                let start = match (start, app.ruler_edge) {
                    (Some(s), Some((a, b))) => Some(project(s, a, b)),
                    (s, _) => s,
                };
                app.drawing = Some(Stroke { kind, color, mm, pts: start.into_iter().collect(), fill: None, dashed: false });
            }
            if ov.dragged() {
                if let (Some(s), Some(p)) = (&mut app.drawing, ov.interact_pointer_pos()) {
                    let q = to_page(p);
                    if let Some((a, b)) = app.ruler_edge {
                        // A straight line: first and current point only.
                        let q = project(q, a, b);
                        let first = s.pts.first().copied().unwrap_or(q);
                        s.pts = vec![first, q];
                        return;
                    }
                    let far = s.pts.last().map(|l| ((l[0] - q[0]).powi(2) + (l[1] - q[1]).powi(2)).sqrt() > 0.8 / z).unwrap_or(true);
                    if far {
                        s.pts.push(q);
                    }
                }
            }
            if ov.drag_stopped() {
                let straight = app.ruler_edge.take().is_some();
                if let Some(mut s) = app.drawing.take() {
                    let mut shaped = straight;
                    if !straight && app.shape_assist && kind != InkKind::Highlighter {
                        if let Some(neat) = crate::extras::recognize(&s.pts) {
                            s.pts = neat;
                            shaped = true;
                        }
                    }
                    if !shaped && !straight && app.lib.settings.smooth_ink {
                        s.pts = crate::ink::smooth(&s.pts);
                    }
                    if !s.pts.is_empty() {
                        page.strokes.push(s);
                    }
                }
            }
            if ov.clicked() {
                if let Some(p) = ov.interact_pointer_pos() {
                    page.strokes.push(Stroke { kind, color, mm, pts: vec![to_page(p)], fill: None, dashed: false });
                }
            }
        }
        Tool::Shape(kind) => {
            let (color, mm) = app.pen;
            if ov.drag_started() {
                let start = ui.input(|i| i.pointer.press_origin()).map(to_page);
                app.drawing = Some(Stroke { kind: InkKind::Pen, color, mm, pts: start.into_iter().collect(), fill: None, dashed: false });
            }
            if let (Some(s), Some(p)) = (app.drawing.as_mut(), ov.interact_pointer_pos().filter(|_| ov.dragged())) {
                let even = ui.input(|i| i.modifiers.shift);
                // The first point stays the corner the drag began at.
                let a = app.shape_from.unwrap_or(s.pts[0]);
                app.shape_from = Some(a);
                s.pts = kind.points(a, to_page(p), even);
            }
            if ov.drag_stopped() {
                app.shape_from = None;
                page.strokes.extend(app.drawing.take().filter(|s| s.pts.len() > 1));
            }
        }
        Tool::Space => {
            if let Some(p) = ov.hover_pos().or(ov.interact_pointer_pos()) {
                let col = style::accent();
                let x = ui.clip_rect().x_range();
                let y = app.space.as_ref().map(|s| origin.y + s.0 * z);
                if let Some(y) = y {
                    ui.painter().rect_filled(Rect::from_x_y_ranges(x, y.min(p.y)..=y.max(p.y)), 0.0, col.gamma_multiply(0.1));
                    ui.painter().hline(x, y, EStroke::new(1.0_f32, col.gamma_multiply(0.6)));
                }
                ui.painter().hline(x, p.y, EStroke::new(1.5_f32, col));
            }
            if ov.drag_started() {
                if let Some(y) = ui.input(|i| i.pointer.press_origin()).map(|p| to_page(p)[1]) {
                    let items = page.items.iter().filter(|c| c.y + 12.0 >= y).map(|c| c.id).collect();
                    let ink = (0..page.strokes.len()).filter(|i| page.strokes[*i].pts.iter().all(|p| p[1] >= y)).collect();
                    app.space = Some((y, 0.0, items, ink));
                }
            }
            if let (Some((y, done, items, ink)), Some(p)) = (app.space.as_mut(), ov.interact_pointer_pos().filter(|_| ov.dragged())) {
                // Upwards there is only as much room as lies over the topmost thing.
                let top = page.items.iter().filter(|c| items.contains(&c.id)).map(|c| c.y - *done).fold(f32::MAX, f32::min);
                let want = (to_page(p)[1] - *y).max((110.0 - top).min(0.0));
                let d = want - *done;
                *done = want;
                page.items.iter_mut().filter(|c| items.contains(&c.id)).for_each(|c| c.y += d);
                for i in ink.iter() {
                    page.strokes[*i].pts.iter_mut().for_each(|p| p[1] += d);
                }
            }
            if ov.drag_stopped() {
                app.space = None;
            }
        }
        Tool::Eraser => {
            if ov.dragged() || ov.clicked() {
                if let Some(p) = ov.interact_pointer_pos() {
                    let q = to_page(p);
                    let r = app.eraser_mm * MM_TO_PX / 2.0;
                    let partial = app.eraser_partial;
                    if partial {
                        page.strokes = std::mem::take(&mut page.strokes)
                            .into_iter()
                            .flat_map(|s| crate::ink::erase_part(&s, q, r + s.mm * MM_TO_PX / 2.0).unwrap_or_else(|| vec![s]))
                            .collect();
                    }
                    page.strokes.retain(|s| {
                        if partial {
                            return true;
                        }
                        let reach = r + s.mm * MM_TO_PX / 2.0;
                        if s.pts.len() == 1 {
                            return seg_dist(q, s.pts[0], s.pts[0]) > reach;
                        }
                        !s.pts.windows(2).any(|w| seg_dist(q, w[0], w[1]) <= reach)
                    });
                }
            }
            if let Some(p) = ov.hover_pos() {
                let r = app.eraser_mm * MM_TO_PX / 2.0 * z;
                ui.painter().circle_stroke(p, r, EStroke::new(1.0_f32, Color32::GRAY));
            }
        }
        Tool::Laser => {
            let now = ui.input(|i| i.time);
            if let Some(p) = ov.hover_pos().or(ov.interact_pointer_pos()) {
                app.laser_trail.push((p, now));
            }
            app.laser_trail.retain(|(_, t)| now - *t < 0.6);
            let n = app.laser_trail.len();
            for (i, (p, t)) in app.laser_trail.iter().enumerate() {
                let a = (1.0 - (now - *t) / 0.6).clamp(0.0, 1.0) as f32;
                let r = if i + 1 == n { 7.0 } else { 4.0 * a + 1.0 };
                ui.painter().circle_filled(*p, r, Color32::from_rgba_unmultiplied(0xE3, 0x12, 0x24, (a * 200.0) as u8 + 30));
            }
            ui.ctx().request_repaint();
        }
        Tool::Lasso => {
            if ov.drag_started() {
                let start = ui.input(|i| i.pointer.press_origin());
                let inside = start.zip(stroke_bounds(page, &app.sel_strokes, origin, z)).map(|(p, b)| b.contains(p)).unwrap_or(false);
                app.lasso_move = inside;
                if !inside {
                    app.sel_strokes.clear();
                    app.lasso_rect = start.map(|p| vec![to_page(p)]);
                }
            }
            if ov.dragged() {
                if app.lasso_move {
                    let d = ov.drag_delta() / z;
                    for &i in &app.sel_strokes {
                        if let Some(s) = page.strokes.get_mut(i) {
                            s.pts.iter_mut().for_each(|p| {
                                p[0] += d.x;
                                p[1] += d.y;
                            });
                        }
                    }
                } else if let (Some(r), Some(p)) = (&mut app.lasso_rect, ov.interact_pointer_pos()) {
                    r.push(to_page(p));
                }
            }
            if ov.drag_stopped() {
                if let Some(loop_) = app.lasso_rect.take() {
                    // Strokes with a point inside the drawn loop.
                    let inside = |p: &[f32; 2]| {
                        let mut odd = false;
                        for k in 0..loop_.len() {
                            let (a, b) = (loop_[k], loop_[(k + 1) % loop_.len()]);
                            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                                odd = !odd;
                            }
                        }
                        odd
                    };
                    app.sel_strokes = page.strokes.iter().enumerate().filter(|(_, s)| s.pts.iter().any(inside)).map(|(i, _)| i).collect();
                }
                app.lasso_move = false;
            }
            if let Some(pts) = &app.lasso_rect {
                let mut line: Vec<egui::Pos2> = pts.iter().map(|p| origin + vec2(p[0], p[1]) * z).collect();
                line.extend(line.first().copied());
                ui.painter().extend(Shape::dashed_line(&line, EStroke::new(1.2_f32, style::accent()), 5.0, 4.0));
            }
            if let Some(b) = stroke_bounds(page, &app.sel_strokes, origin, z) {
                ui.painter().rect_stroke(b, 6.0, EStroke::new(1.5_f32, style::accent()));
                crate::ink::selection_bar(ui.ctx(), b, page, &mut app.sel_strokes);
            }
        }
        Tool::Type => {}
    }
}

#[cfg(test)]
mod mention_tests {
    #[test]
    fn only_whole_words_count_as_mentions() {
        assert!(super::mentions("siehe plan.", "plan"));
        assert!(!super::mentions("planung", "plan"));
        assert!(!super::mentions("der bauplan", "plan"));
        assert!(super::mentions("planung und plan", "plan"));
    }
}

#[cfg(test)]
mod list_tests {
    use super::*;

    fn numbered(n: usize) -> Vec<Paragraph> {
        (0..n).map(|i| Paragraph::new(&format!("p{i}")).with_list(ListKind::Number, 0)).collect()
    }

    #[test]
    fn number_formats_and_start() {
        assert_eq!(number_marker(3, 2), "c.");
        assert_eq!(number_marker(4, 5), "IV.");
        assert_eq!(number_marker(2, 6), "2)");
        let mut p = numbered(3);
        assert_eq!(list_markers(&p), ["1.", "2.", "3."]);
        p[0].list_fmt = 2;
        assert_eq!(list_markers(&p), ["a.", "b.", "c."]);
        p[0].list_fmt = 0;
        p[0].list_start = 5;
        assert_eq!(list_markers(&p), ["5.", "6.", "7."]);
    }
}

#[cfg(test)]
mod fold_tests {
    use super::*;

    #[test]
    fn folding_hides_until_the_next_heading() {
        let mut p = vec![
            Paragraph::styled("A", ParaStyle::H1),
            Paragraph::new("a1"),
            Paragraph::styled("B", ParaStyle::H2),
            Paragraph::new("b1"),
            Paragraph::styled("C", ParaStyle::H1),
            Paragraph::new("c1"),
        ];
        p[0].folded = true;
        assert_eq!(folded_away(&p), [false, true, true, true, false, false]);
        p[0].folded = false;
        p[2].folded = true;
        assert_eq!(folded_away(&p), [false, false, false, true, false, false]);
    }
}

/// A web page on the page: a native web view lies over the space; here only its place and a placeholder.
fn web_body(app: &mut App, ui: &mut Ui, cid: u64, url: &str, w: f32, h: f32, z: f32, nav: u8) {
    let pal = crate::mac::pal();
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    ui.painter().rect_filled(r, 8.0 * z, pal.group);
    // A strip above the page: address and the menu of this website (back, reload, what links may do).
    let bar = Rect::from_min_size(r.min, vec2(w, (24.0 * z).min(h)));
    let dots = Rect::from_min_size(pos2(bar.right() - 28.0 * z, bar.top()), vec2(28.0 * z, bar.height()));
    let more = ui.interact(dots, Id::new(("webmenu", cid)), Sense::click());
    ui.painter().text(dots.center(), egui::Align2::CENTER_CENTER, "⋯", FontId::proportional(15.0 * z), if more.hovered() { pal.label } else { pal.secondary });
    let label = match nav {
        1 => format!("🌐 {url}  ·  nur diese Website"),
        2 => format!("🌐 {url}  ·  Links gesperrt"),
        _ => format!("🌐 {url}"),
    };
    ui.painter().with_clip_rect(Rect::from_min_max(bar.min, pos2(dots.left(), bar.bottom()))).text(pos2(bar.left() + 8.0 * z, bar.center().y), egui::Align2::LEFT_CENTER, label, FontId::proportional(11.0 * z), pal.secondary);
    if more.clicked() || resp.secondary_clicked() {
        crate::macos::popup(app.web_menu(cid, url, nav));
    }
    if !app.printing && ui.is_rect_visible(r) && ui.clip_rect().contains(r.center()) {
        // Only what is really on screen gets a view; a note picked up for dragging or a pop-up hides it.
        let view = Rect::from_min_max(pos2(r.left(), r.top() + bar.height()), r.max);
        let shown = view.intersect(ui.clip_rect());
        if shown.width() > 20.0 && shown.height() > 20.0 {
            crate::macos::web_view(cid, url, [shown.left(), shown.top(), shown.width(), shown.height()], nav);
        }
    }
}

#[cfg(test)]
mod eq_ref_tests {
    use super::*;

    #[test]
    fn references_follow_the_numbers() {
        let link = crate::model::link_id("eq:77");
        let mut p = Paragraph::new("siehe (1) oben");
        p.format_range(6, 9, |f| f.link = Some(link));
        let mut nums = std::collections::BTreeMap::new();
        nums.insert(77u64, 12usize);
        refresh_eq_refs(std::slice::from_mut(&mut p), &nums);
        assert_eq!(p.text, "siehe (12) oben");
        assert_eq!(p.fmt.len(), p.text.chars().count());
        assert!(p.fmt[6..10].iter().all(|f| f.link == Some(link)) && p.fmt[10].link.is_none());
        nums.clear();
        refresh_eq_refs(std::slice::from_mut(&mut p), &nums);
        assert_eq!(p.text, "siehe (?) oben");
    }
}
