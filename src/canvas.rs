//! The page canvas: title, date, free-floating note containers, paragraphs, tables, pictures and ink.

use crate::app::{date_text, time_text, App, FocusReq, Tool};
use crate::math::math_body;
use crate::model::*;
use crate::richtext::{self, JobCtx};
use crate::style::{self, c, family_for, Fam, TagIcon, MM_TO_PX, PT_TO_PX, TAGS};
use eframe::egui::{
    self, pos2, text::CCursor, text::CCursorRange, vec2, Color32, CursorIcon, FontId, Id, Key, Margin, Modifiers, Rect,
    Sense, Shape, Stroke as EStroke, TextEdit, Ui, UiBuilder,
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

enum ContAct {
    Delete(u64),
    Front(u64),
}

pub fn page_area(app: &mut App, ui: &mut Ui) {
    let pal = crate::mac::pal();
    ui.painter().rect_filled(ui.max_rect(), 0.0, pal.page);
    let Some((n, s, p)) = app.cur() else {
        ui.centered_and_justified(|ui| {
            ui.label(egui::RichText::new("Dieser Abschnitt hat noch keine Seiten.\n⌘N erstellt eine neue Seite.").size(15.0).color(pal.secondary));
        });
        return;
    };
    // Switching pages cross-fades the new page in instead of cutting hard.
    let pid = app.lib.notebooks[n].sections[s].pages[p].id;
    let now = ui.input(|i| i.time);
    let key = Id::new("page_fade");
    let (last, since) = ui.ctx().data(|d| d.get_temp::<(u64, f64)>(key)).unwrap_or((pid, -10.0));
    let since = if last != pid { now } else { since };
    ui.ctx().data_mut(|d| d.insert_temp(key, (pid, since)));
    let t = ((now - since) as f32 / crate::mac::dur(0.22).max(0.001)).clamp(0.0, 1.0);
    if t < 1.0 {
        ui.ctx().request_repaint();
        ui.multiply_opacity(crate::mac::ease_out(t));
    }

    let sid = app.lib.notebooks[n].sections[s].id;
    if app.is_locked(sid) {
        ui.vertical_centered(|ui| {
            ui.add_space(120.0);
            ui.label(egui::RichText::new("🔒").size(40.0).color(pal.tertiary));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Dieser Abschnitt ist geschützt").font(crate::mac::semibold(17.0)).color(pal.label));
            ui.label(egui::RichText::new("Gib das Kennwort ein, um ihn zu öffnen.").color(pal.secondary));
            ui.add_space(10.0);
            let r = ui.add(TextEdit::singleline(&mut app.pw_entry).password(true).hint_text("Kennwort").desired_width(220.0));
            ui.add_space(6.0);
            let go = crate::mac::push_button(ui, "Entsperren", crate::mac::ButtonKind::Primary).clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)));
            if go {
                if app.lib.secmeta.get(&sid).and_then(|m| m.pw) == Some(pw_hash(&app.pw_entry)) {
                    app.unlocked.insert(sid);
                    app.pw_error = false;
                } else {
                    app.pw_error = true;
                }
                app.pw_entry.clear();
            }
            if app.pw_error {
                ui.colored_label(Color32::from_rgb(0xD0, 0x30, 0x30), "Falsches Kennwort");
            }
        });
        return;
    }
    let mut page = std::mem::replace(&mut app.lib.notebooks[n].sections[s].pages[p], Page::new(0, ""));
    draw_page(app, ui, &mut page);
    app.lib.notebooks[n].sections[s].pages[p] = page;
}

fn luminance(col: Color32) -> f32 {
    0.299 * col.r() as f32 + 0.587 * col.g() as f32 + 0.114 * col.b() as f32
}

fn draw_page(app: &mut App, ui: &mut Ui, page: &mut Page) {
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
        ui.visuals_mut().text_cursor.stroke = EStroke::new(2.0, pal.accent);
        ui.visuals_mut().override_text_color = Some(text_color);
        egui::ScrollArea::both()
            .id_source(("page", page.id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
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
                let size = vec2((ext.x * z).max(avail.x), (ext.y * z).max(avail.y));
                let (rect, bg_resp) = ui.allocate_exact_size(size, Sense::click());
                let origin = rect.min;
                let painter = ui.painter().clone();

                draw_lines(&painter, ui.clip_rect(), origin, z, page);
                draw_title(app, ui, origin, z, page, text_color);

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

                let mut acts = vec![];
                for idx in 0..page.items.len() {
                    container(app, ui, &painter, origin, z, text_color, &mut page.items[idx], &mut acts);
                }
                for a in acts {
                    match a {
                        ContAct::Delete(id) => page.items.retain(|c| c.id != id),
                        ContAct::Front(id) => {
                            if let Some(i) = page.items.iter().position(|c| c.id == id) {
                                let it = page.items.remove(i);
                                page.items.push(it);
                            }
                        }
                    }
                }

                draw_ink(app, &painter, origin, z, page);
                ink_input(app, ui, rect, origin, z, page);
            });
    });
}

fn draw_lines(painter: &egui::Painter, clip: Rect, origin: egui::Pos2, z: f32, page: &Page) {
    if page.lines == Lines::None {
        return;
    }
    let sp = page.lines.spacing() * z;
    // Rule line colour (estimated light blue); grid lines a little lighter.
    let col = page.line_color.map(c).unwrap_or(Color32::from_rgb(0x9E, 0xC3, 0xE6));
    let stroke = EStroke::new(1.0, if page.lines.is_grid() { col.gamma_multiply(0.7) } else { col });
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
        painter.line_segment([pos2(x, clip.top()), pos2(x, clip.bottom())], EStroke::new(1.0, Color32::from_rgb(0xF0, 0x9A, 0x9A)));
    }
}

fn draw_title(app: &mut App, ui: &mut Ui, origin: egui::Pos2, z: f32, page: &mut Page, text_color: Color32) {
    let font = FontId::new(20.0 * PT_TO_PX * z, family_for(Fam::Light, false, false).0);
    let tw = ui.fonts(|f| f.layout_no_wrap(page.title.clone(), font.clone(), text_color).size().x);
    let w = (tw + 30.0 * z).max(380.0 * z);
    let r = Rect::from_min_size(origin + vec2(48.0, 36.0) * z, vec2(w, 20.0 * PT_TO_PX * z * 1.35));
    let id = Id::new(("title", page.id));
    if app.focus_title {
        app.focus_title = false;
        ctx_focus(ui, id);
    }
    ui.allocate_new_ui(UiBuilder::new().max_rect(r), |ui| {
        let out = TextEdit::singleline(&mut page.title)
            .id(id)
            .frame(false)
            .font(font)
            .text_color(text_color)
            .hint_text("Seitentitel")
            .margin(Margin::ZERO)
            .desired_width(w)
            .show(ui);
        if out.response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            if let Some(first) = page.items.iter().find(|c| matches!(c.body, Body::Text { .. })) {
                app.want_focus = Some(FocusReq { cid: first.id, para: 0, cursor: Some(0) });
            }
        }
    });
    let painter = ui.painter();
    let pal = crate::mac::pal();
    painter.line_segment([pos2(r.left(), r.bottom() + 3.0 * z), pos2(r.right(), r.bottom() + 3.0 * z)], EStroke::new(1.0, pal.separator));
    let small = FontId::new(10.0 * PT_TO_PX * z, egui::FontFamily::Proportional);
    let meta = pal.secondary;
    let d = painter.text(pos2(r.left(), r.bottom() + 9.0 * z), egui::Align2::LEFT_TOP, date_text(page.created), small.clone(), meta);
    painter.text(pos2(d.right() + 24.0 * z, d.top()), egui::Align2::LEFT_TOP, time_text(page.created), small, meta);
}

fn ctx_focus(ui: &Ui, id: Id) {
    ui.memory_mut(|m| m.request_focus(id));
}

#[allow(clippy::too_many_arguments)]
fn container(
    app: &mut App,
    ui: &mut Ui,
    painter: &egui::Painter,
    origin: egui::Pos2,
    z: f32,
    text_color: Color32,
    cont: &mut Container,
    acts: &mut Vec<ContAct>,
) {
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
                Body::Table { cells, widths, borders } => table_body(app, ui, cid, cells, widths, *borders, z),
                Body::Image { file, h } => image_body(app, ui, file, w, *h * z),
            }
        })
        .response;
    let real_h = resp.rect.height().max(12.0 * z);
    app.heights.insert(cont.id, real_h / z);

    let fw = if is_math { resp.rect.width() } else { w.max(resp.rect.width()) };
    let frame = Rect::from_min_size(pos, vec2(fw, real_h)).expand2(vec2(5.0, 3.0));
    let dk = luminance(text_color) > 128.0;
    let bar = Rect::from_min_max(pos2(frame.left(), frame.top() - 10.0), pos2(frame.right(), frame.top()));
    let bar_resp = ui.interact(bar, Id::new(("cbar", cont.id)), Sense::click_and_drag());
    let edge = Rect::from_min_max(pos2(frame.right() - 2.0, frame.top()), pos2(frame.right() + 6.0, frame.bottom()));
    let edge_resp = ui.interact(edge, Id::new(("cedge", cont.id)), Sense::drag());

    let show = hovered || active || app.lib.settings.always_show_containers || bar_resp.dragged() || edge_resp.dragged();
    // Note frames fade in on hover instead of popping; a rounded handle with a grip sits on top.
    let vis = crate::mac::anim(ui.ctx(), Id::new(("cvis", cont.id)), show && app.tool == Tool::Type, 0.16);
    if vis > 0.0 {
        let line = if dk { Color32::from_gray(0x55) } else { Color32::from_rgb(0xD6, 0xD6, 0xDB) };
        let handle = if dk { Color32::from_gray(0x3C) } else { Color32::from_rgb(0xEC, 0xEC, 0xF0) };
        let hb = bar_resp.hovered() || bar_resp.dragged();
        let handle = if hb { crate::mac::mix_col(handle, style::accent(), 0.25) } else { handle };
        painter.rect_stroke(frame, 6.0, EStroke::new(1.0, line.gamma_multiply(vis)));
        painter.rect_filled(bar, egui::Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 }, handle.gamma_multiply(vis));
        let grip = if dk { Color32::from_gray(0x8A) } else { Color32::from_gray(0x9A) };
        for i in -1..=1 {
            painter.circle_filled(bar.center() + vec2(i as f32 * 5.0, 0.0), 1.2, grip.gamma_multiply(vis));
        }
    }
    if app.selected == Some(cont.id) {
        painter.rect_stroke(frame.expand(1.0), 7.0, EStroke::new(2.0, style::accent()));
    }
    if bar_resp.hovered() || bar_resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Move);
    }
    if edge_resp.hovered() || edge_resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if bar_resp.dragged() {
        let d = bar_resp.drag_delta() / z;
        cont.x = (cont.x + d.x).max(0.0);
        cont.y = (cont.y + d.y).max(0.0);
    }
    if bar_resp.clicked() || bar_resp.drag_started() {
        app.selected = Some(cont.id);
        ui.memory_mut(|m| m.request_focus(Id::new(("cbar", cont.id))));
    }
    if edge_resp.dragged() {
        let new_w = (cont.w + edge_resp.drag_delta().x / z).max(60.0);
        let ratio = new_w / cont.w.max(1.0);
        match &mut cont.body {
            Body::Table { widths, .. } => widths.iter_mut().for_each(|x| *x *= ratio),
            Body::Image { h, .. } => *h *= ratio,
            _ => {}
        }
        cont.w = new_w;
    }
    let id = cont.id;
    let text = cont.plain_text();
    bar_resp.context_menu(|ui| {
        if ui.button("Notizfeld löschen").clicked() {
            acts.push(ContAct::Delete(id));
            ui.close_menu();
        }
        if ui.button("Text kopieren").clicked() {
            ui.ctx().copy_text(text.clone());
            ui.close_menu();
        }
        if ui.button("In den Vordergrund").clicked() {
            acts.push(ContAct::Front(id));
            ui.close_menu();
        }
    });
}

/// Bullet or number shown in front of each list paragraph.
fn list_markers(paras: &[Paragraph]) -> Vec<String> {
    let mut counters = [0usize; 10];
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
                counters[lvl] += 1;
                let n = counters[lvl];
                out.push(match lvl % 3 {
                    0 => format!("{n}."),
                    1 => format!("{}.", (b'a' + ((n - 1) % 26) as u8) as char),
                    _ => format!("{}.", roman(n)),
                });
            }
            ListKind::None => {
                counters[lvl] = 0;
                out.push(String::new());
            }
        }
    }
    out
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
            painter.rect_stroke(b, 1.0, EStroke::new(1.2, col));
            if done {
                let p1 = b.left_center() + vec2(s * 0.18, 0.0);
                let p2 = b.center_bottom() + vec2(-s * 0.08, -s * 0.22);
                let p3 = b.right_top() + vec2(-s * 0.15, s * 0.2);
                painter.add(Shape::line(vec![p1, p2, p3], EStroke::new(1.8, Color32::from_rgb(0x10, 0x7C, 0x10))));
            }
        }
        TagIcon::Glyph(g) => {
            painter.text(r.center(), egui::Align2::CENTER_CENTER, g, FontId::new(13.0 * z, style::fam_body()), col);
        }
        TagIcon::Highlight => {}
    }
}

fn text_body(app: &mut App, ui: &mut Ui, cid: u64, paras: &mut Vec<Paragraph>, z: f32, text_color: Color32) {
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing = vec2(0.0, 1.0 * z);
    let markers = list_markers(paras);
    let n = paras.len();
    let mut act: Option<ParaAct> = None;
    let search = if app.right == crate::app::RightPanel::Search { app.search.clone() } else { String::new() };

    for i in 0..n {
        let id = Id::new(("para", cid, i));
        if let Some(req) = &app.want_focus {
            if req.cid == cid && req.para == i {
                if let Some(cur) = req.cursor {
                    let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
                    st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(cur))));
                    st.store(&ctx, id);
                }
                ctx.memory_mut(|m| m.request_focus(id));
                app.want_focus = None;
            }
        }
        let focused = ctx.memory(|m| m.has_focus(id));

        // Keys that work across paragraphs.
        if focused && act.is_none() {
            let len = paras[i].char_len();
            let (a, b) = sel_of(&ctx, id, len);
            let take = |m: Modifiers, k: Key| ctx.input_mut(|inp| inp.consume_key(m, k));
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
            if a == 0 && b == 0 && take(Modifiers::NONE, Key::Backspace) {
                let p = &mut paras[i];
                if p.list != ListKind::None {
                    p.list = ListKind::None;
                } else if !p.tags.is_empty() {
                    p.tags.clear();
                } else if p.indent > 0 {
                    p.indent -= 1;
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
        let tag_hl = para.tags.iter().find_map(|t| TAGS.get(t.kind).and_then(|d| d.highlight));
        let line_h = props.size_pt * PT_TO_PX * z * 1.22;
        let marker = markers[i].clone();
        let pending = if focused { app.pending_fmt } else { None };
        let align = para.align;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.add_space(para.indent as f32 * INDENT_PX * z);
            for t in para.tags.iter_mut() {
                let def = &TAGS[t.kind.min(TAGS.len() - 1)];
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
            }
            if para.list != ListKind::None {
                let (r, _) = ui.allocate_exact_size(vec2(24.0 * z, line_h), Sense::hover());
                let f0 = para.fmt.first().copied().unwrap_or_default();
                let jc = JobCtx { zoom: z, text_color, search: "", para_highlight: None, strike_all: false };
                let tf = richtext::char_format(para.style, &CharFmt { underline: false, strike: false, highlight: None, ..f0 }, &jc);
                ui.painter().text(pos2(r.right() - 6.0 * z, r.top()), egui::Align2::RIGHT_TOP, &marker, tf.font_id, tf.color);
            }

            let old_text = para.text.clone();
            let old_fmt = para.fmt.clone();
            let style = para.style;
            let jc = JobCtx { zoom: z, text_color, search: &search, para_highlight: tag_hl, strike_all: false };
            let mut layouter = |ui: &Ui, s: &str, wrap: f32| {
                let f = richtext::edit_fmt(&old_text, s, &old_fmt, pending);
                let job = richtext::build_job(s, &f, style, &jc, wrap);
                ui.fonts(|fo| fo.layout_job(job))
            };
            let w = ui.available_width().max(30.0);
            let out = TextEdit::multiline(&mut para.text)
                .id(id)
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

            if out.response.has_focus() {
                app.math = None;
                if app.last_focus != Some((cid, i)) {
                    app.pending_fmt = None;
                }
                app.focus = Some((cid, i));
                app.last_focus = Some((cid, i));
                app.single_row.insert((cid, i), out.galley.rows.len() <= 1);
            }
            if out.response.changed() {
                para.fmt = richtext::edit_fmt(&old_text, &para.text, &old_fmt, pending);
                if para.text.contains('\n') && act.is_none() {
                    let cur = out.cursor_range.map(|r| r.primary.ccursor.index).unwrap_or_else(|| para.char_len());
                    act = Some(ParaAct::Split(i, cur));
                }
            }
            if out.response.clicked() && ui.input(|inp| inp.modifiers.command) {
                if let Some(r) = out.cursor_range {
                    let ci = r.primary.ccursor.index;
                    for (a, b, target) in richtext::link_ranges(&para.text) {
                        if ci >= a && ci <= b {
                            app.open_link = Some(target);
                        }
                    }
                }
            }
        });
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
            };
            if j > 0 {
                if p.style.is_heading() {
                    q.style = ParaStyle::Normal;
                }
                q.tags.iter_mut().for_each(|t| t.done = false);
            }
            q.normalize();
            q
        })
        .collect();
    (out, k, off)
}

fn table_body(app: &mut App, ui: &mut Ui, cid: u64, cells: &mut Vec<Vec<String>>, widths: &mut [f32], borders: bool, z: f32) {
    let ctx = ui.ctx().clone();
    let font = FontId::new(11.0 * PT_TO_PX * z, style::fam_body());
    let rows = cells.len();
    let cols = widths.len();
    for row in cells.iter_mut() {
        row.resize(cols, String::new());
    }
    let mut rects: Vec<Vec<Rect>> = vec![vec![Rect::NOTHING; cols]; rows];
    let mut add_row = false;
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    ui.vertical(|ui| {
        for (r, row) in cells.iter_mut().enumerate() {
          ui.horizontal_top(|ui| {
            for (col, cell) in row.iter_mut().enumerate() {
                let id = Id::new(("cell", cid, r, col));
                if app.want_cell == Some((cid, r, col)) {
                    ctx.memory_mut(|m| m.request_focus(id));
                    app.want_cell = None;
                }
                if ctx.memory(|m| m.has_focus(id)) {
                    let next = if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab)) {
                        Some(if col > 0 { (r, col - 1) } else if r > 0 { (r - 1, cols - 1) } else { (r, col) })
                    } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                        if col + 1 < cols {
                            Some((r, col + 1))
                        } else if r + 1 < rows {
                            Some((r + 1, 0))
                        } else {
                            add_row = true;
                            Some((r + 1, 0))
                        }
                    } else {
                        None
                    };
                    if let Some((nr, nc)) = next {
                        app.want_cell = Some((cid, nr, nc));
                    }
                }
                let w = widths[col] * z;
                let resp = ui
                    .allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(w);
                        ui.add(
                            TextEdit::multiline(cell)
                                .id(id)
                                .frame(false)
                                .font(font.clone())
                                .desired_width(w - 10.0 * z)
                                .desired_rows(1)
                                .lock_focus(true)
                                .margin(Margin::symmetric(5.0 * z, 3.0 * z)),
                        )
                    })
                    .inner;
                if resp.has_focus() {
                    app.focused_cell = Some((cid, r, col));
                    app.last_cell = Some((cid, r, col));
                }
                rects[r][col] = resp.rect;
            }
          });
        }
    });
    if add_row {
        cells.push(vec![String::new(); cols]);
    }
    if borders && rows > 0 && cols > 0 {
        let painter = ui.painter();
        let stroke = EStroke::new(1.0, Color32::from_rgb(0xA6, 0xA6, 0xA6));
        let mut ys = vec![];
        for row in &rects {
            ys.push(row.iter().map(|r| r.top()).fold(f32::INFINITY, f32::min));
        }
        let bottom = rects.last().unwrap().iter().map(|r| r.bottom()).fold(f32::NEG_INFINITY, f32::max);
        ys.push(bottom);
        let mut xs: Vec<f32> = rects[0].iter().map(|r| r.left()).collect();
        xs.push(rects[0][cols - 1].left() + widths[cols - 1] * z);
        let (l, rgt) = (xs[0], *xs.last().unwrap());
        for y in &ys {
            painter.line_segment([pos2(l, *y), pos2(rgt, *y)], stroke);
        }
        for x in &xs {
            painter.line_segment([pos2(*x, ys[0]), pos2(*x, bottom)], stroke);
        }
    }
}

/// A formula: drawn as typeset maths and edited in place.
fn image_body(app: &mut App, ui: &mut Ui, file: &str, w: f32, h: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    if !app.textures.contains_key(file) {
        let path = app.data_dir.join("bilder").join(file);
        if let Ok(img) = image::open(&path) {
            let rgba = img.to_rgba8();
            let ci = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
            let tex = ui.ctx().load_texture(file, ci, egui::TextureOptions::LINEAR);
            app.textures.insert(file.to_string(), tex);
        }
    }
    match app.textures.get(file) {
        Some(tex) => {
            ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            ui.painter().rect_filled(r, 2.0, Color32::from_rgb(0xEE, 0xEE, 0xEE));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "Bild nicht gefunden", FontId::proportional(13.0), Color32::GRAY);
        }
    }
}

fn stroke_shape(s: &Stroke, origin: egui::Pos2, z: f32, invert: bool) -> Shape {
    // On a dark page black ink is shown white (and the other way round).
    let rgb = if invert && s.color == [0, 0, 0] { [0xFF, 0xFF, 0xFF] } else { s.color };
    let col = style::ink_color(s.kind, rgb);
    let width = (s.mm * MM_TO_PX * z).max(1.0);
    let pts: Vec<egui::Pos2> = s.pts.iter().map(|p| origin + vec2(p[0], p[1]) * z).collect();
    if pts.len() == 1 {
        Shape::circle_filled(pts[0], width / 2.0, col)
    } else {
        Shape::line(pts, EStroke::new(width, col))
    }
}

fn draw_ink(app: &App, painter: &egui::Painter, origin: egui::Pos2, z: f32, page: &Page) {
    let inv = app.lib.settings.dark && page.color.is_none();
    for s in page.strokes.iter().filter(|s| s.kind == InkKind::Highlighter) {
        painter.add(stroke_shape(s, origin, z, inv));
    }
    for s in page.strokes.iter().filter(|s| s.kind != InkKind::Highlighter) {
        painter.add(stroke_shape(s, origin, z, inv));
    }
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

fn ink_input(app: &mut App, ui: &mut Ui, rect: Rect, origin: egui::Pos2, z: f32, page: &mut Page) {
    if app.tool == Tool::Type {
        return;
    }
    let ov = ui.interact(rect, Id::new(("ink", page.id)), Sense::click_and_drag());
    if ov.hovered() {
        ui.ctx().set_cursor_icon(match app.tool { Tool::Eraser => CursorIcon::Cell, Tool::Laser => CursorIcon::None, Tool::Lasso => CursorIcon::Default, _ => CursorIcon::Crosshair });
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
                app.drawing = Some(Stroke { kind, color, mm, pts: start.into_iter().collect() });
            }
            if ov.dragged() {
                if let (Some(s), Some(p)) = (&mut app.drawing, ov.interact_pointer_pos()) {
                    let q = to_page(p);
                    let far = s.pts.last().map(|l| ((l[0] - q[0]).powi(2) + (l[1] - q[1]).powi(2)).sqrt() > 0.8 / z).unwrap_or(true);
                    if far {
                        s.pts.push(q);
                    }
                }
            }
            if ov.drag_stopped() {
                if let Some(s) = app.drawing.take() {
                    if !s.pts.is_empty() {
                        page.strokes.push(s);
                    }
                }
            }
            if ov.clicked() {
                if let Some(p) = ov.interact_pointer_pos() {
                    page.strokes.push(Stroke { kind, color, mm, pts: vec![to_page(p)] });
                }
            }
        }
        Tool::Eraser => {
            if ov.dragged() || ov.clicked() {
                if let Some(p) = ov.interact_pointer_pos() {
                    let q = to_page(p);
                    let r = app.eraser_mm * MM_TO_PX / 2.0;
                    page.strokes.retain(|s| {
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
                ui.painter().circle_stroke(p, r, EStroke::new(1.0, Color32::GRAY));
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
            let bbox = |page: &Page, sel: &[usize]| -> Option<Rect> {
                let mut r: Option<Rect> = None;
                for &i in sel {
                    for p in page.strokes.get(i).map(|s| s.pts.as_slice()).unwrap_or(&[]) {
                        let pt = origin + vec2(p[0], p[1]) * z;
                        let one = Rect::from_min_max(pt, pt);
                        r = Some(r.map(|x| x.union(one)).unwrap_or(one));
                    }
                }
                r.map(|x| x.expand(8.0))
            };
            if ov.drag_started() {
                let start = ui.input(|i| i.pointer.press_origin());
                let inside = start.zip(bbox(page, &app.sel_strokes)).map(|(p, b)| b.contains(p)).unwrap_or(false);
                app.lasso_move = inside;
                if !inside {
                    app.sel_strokes.clear();
                    app.lasso_rect = start.map(|p| (to_page(p), to_page(p)));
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
                    r.1 = to_page(p);
                }
            }
            if ov.drag_stopped() {
                if let Some((a, b)) = app.lasso_rect.take() {
                    let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
                    app.sel_strokes = page
                        .strokes
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| s.pts.iter().any(|p| p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1))
                        .map(|(i, _)| i)
                        .collect();
                }
                app.lasso_move = false;
            }
            if let Some((a, b)) = app.lasso_rect {
                let r = Rect::from_two_pos(origin + vec2(a[0], a[1]) * z, origin + vec2(b[0], b[1]) * z);
                ui.painter().rect_filled(r, 4.0, style::accent().gamma_multiply(0.08));
                ui.painter().rect_stroke(r, 4.0, EStroke::new(1.0, style::accent()));
            }
            if let Some(b) = bbox(page, &app.sel_strokes) {
                ui.painter().rect_stroke(b, 6.0, EStroke::new(1.5, style::accent()));
                if ui.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)) {
                    let sel = std::mem::take(&mut app.sel_strokes);
                    let mut idx = 0;
                    page.strokes.retain(|_| {
                        let keep = !sel.contains(&idx);
                        idx += 1;
                        keep
                    });
                }
            }
        }
        Tool::Type => {}
    }
}
