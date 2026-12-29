//! Menüband des klassischen Aufbaus: gezeichnet mit dem Painter, Maße nach den Referenzaufnahmen
//! (siehe docs/SKINS.md). Die Aktionen sind dieselben wie im Standard-Menüband (`Cmd`, `CharOp`, Werkzeuge).

use crate::app::{App, CharOp, RibbonTab, RightPanel, Tool};
use crate::classic_icons::paint as icon;
use crate::commands::Cmd;
use crate::extras::ShapeKind;
use crate::mac;
use crate::model::InkKind;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, Response, Sense, Stroke, Ui};

/// Zeichenfläche des Menübands: alle Koordinaten relativ zur linken oberen Ecke.
struct Rb<'a> {
    ui: &'a mut Ui,
    o: Pos2,
    tab: &'static str,
}

impl Rb<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.o + vec2(x, y)
    }

    fn hit(&mut self, id: impl std::hash::Hash, r: Rect, enabled: bool) -> Response {
        let id = Id::new((self.tab, id));
        let resp = self.ui.interact(r, id, if enabled { Sense::click() } else { Sense::hover() });
        if enabled {
            let p = mac::pal();
            let down = resp.is_pointer_button_down_on();
            if down {
                self.ui.painter().rect_filled(r, 6.0, p.press);
            } else if resp.hovered() {
                self.ui.painter().rect_filled(r, 6.0, p.hover);
            }
        }
        resp
    }

    fn sep(&self, x: f32, y0: f32, y1: f32) {
        let p = mac::pal();
        self.ui.painter().vline(self.o.x + x, self.o.y + y0..=self.o.y + y1, Stroke::new(1.0_f32, p.separator));
    }

    fn label(&self, x: f32, y: f32, text: &str, size: f32, col: Color32, align: Align2) -> Rect {
        self.ui.painter().text(self.at(x, y), align, text, mac::font(size), col)
    }

    /// Großer Knopf: Symbol oben, Beschriftung darunter (zweizeilig mit `\n`), optional Pfeil rechts.
    fn big(&mut self, id: &str, cx: f32, name: &str, text: &str, chev: Option<f32>, enabled: bool, on: bool) -> bool {
        let p = mac::pal();
        let lines: Vec<&str> = text.split('\n').collect();
        let wmax = lines.iter().map(|l| self.ui.painter().layout_no_wrap(crate::lang::tr(l), mac::font(10.5), Color32::WHITE).size().x).fold(0.0f32, f32::max);
        let half = (wmax / 2.0 + 5.0).max(18.0);
        let right = chev.map_or(0.0, |c| (c - cx + 8.0).max(0.0));
        let r = Rect::from_min_max(self.at(cx - half, 4.0), self.at(cx + half.max(right), 70.0));
        if on {
            self.ui.painter().rect_filled(r, 6.0, p.press);
        }
        let resp = self.hit(id, r, enabled);
        icon(self.ui.painter(), name, self.at(cx, 22.0), 26.0, !enabled);
        if let Some(c) = chev {
            icon(self.ui.painter(), "chev", self.at(c, 22.0), 8.0, !enabled);
        }
        let col = if enabled { p.label } else { p.tertiary };
        for (i, l) in lines.iter().enumerate() {
            self.label(cx, 50.0 + i as f32 * 12.0, &crate::lang::tr(l), 10.5, col, Align2::CENTER_CENTER);
        }
        resp.clicked()
    }

    /// Kleiner Knopf mit Symbol und Text rechts davon.
    fn small(&mut self, id: &str, ix: f32, y: f32, name: &str, text: &str, w: f32, enabled: bool) -> bool {
        let p = mac::pal();
        let r = Rect::from_min_max(self.at(ix - 9.0, y - 9.0), self.at(ix - 9.0 + w, y + 9.0));
        let resp = self.hit(id, r, enabled);
        icon(self.ui.painter(), name, self.at(ix, y), 16.0, !enabled);
        self.label(ix + 13.0, y, &crate::lang::tr(text), 10.5, if enabled { p.label } else { p.tertiary }, Align2::LEFT_CENTER);
        resp.clicked()
    }

    /// Symbolknopf (optional mit kleinem Pfeil rechts).
    fn ibtn(&mut self, id: &str, cx: f32, cy: f32, name: &str, chev: bool, enabled: bool, on: bool) -> Response {
        let p = mac::pal();
        let w = if chev { 40.0 } else { 26.0 };
        let r = Rect::from_min_max(self.at(cx - 13.0, cy - 12.0), self.at(cx - 13.0 + w, cy + 12.0));
        if on {
            self.ui.painter().rect_filled(r, 5.0, p.press);
        }
        let resp = self.hit(id, r, enabled);
        icon(self.ui.painter(), name, self.at(cx, cy), 16.0, !enabled);
        if chev {
            icon(self.ui.painter(), "chev", self.at(cx + 18.0, cy), 7.0, !enabled);
        }
        resp
    }

    /// Auswahlfeld mit Pfeil.
    fn combo(&mut self, id: &str, x: f32, y: f32, w: f32, h: f32, text: &str) -> Response {
        let p = mac::pal();
        let r = Rect::from_min_size(self.at(x, y), vec2(w, h));
        let fill = mac::mix_col(p.ribbon, p.label, 0.08);
        self.ui.painter().rect_filled(r, 4.0, fill);
        let resp = self.hit(id, r, true);
        self.label(x + 6.0, y + h / 2.0, text, 11.0, p.label, Align2::LEFT_CENTER);
        icon(self.ui.painter(), "chev", self.at(x + w - 9.0, y + h / 2.0), 7.0, false);
        resp
    }
}

fn popup_id(app_tab: &str, k: &str) -> Id {
    Id::new(("c_rb_popup", app_tab.to_string(), k.to_string()))
}

/// Einträge als Liste in einem Popup unter dem Knopf; gibt die Nummer des gewählten zurück.
fn pick(ui: &mut Ui, id: Id, anchor: &Response, items: &[String], current: Option<usize>) -> Option<usize> {
    if anchor.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let mut out = None;
    egui::popup::popup_below_widget(ui, id, anchor, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(anchor.rect.width().max(120.0));
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for (i, t) in items.iter().enumerate() {
                if ui.selectable_label(current == Some(i), t).clicked() {
                    out = Some(i);
                }
            }
        });
    });
    out
}

/// Eine Zeile der Auswahlliste: Text, Schriftgröße, Farbe, optional farbiger Punkt davor.
struct GRow {
    text: String,
    size: f32,
    color: Color32,
    dot: Option<Color32>,
}

/// Auswahlliste im egui-Stil unter einer Fläche (Formatvorlagen, Tags). `open` schaltet sie um.
fn gallery(ui: &mut Ui, id: Id, anchor: Rect, open: bool, rows: &[GRow], width: f32) -> Option<usize> {
    let p = mac::pal();
    let ar = ui.interact(anchor, id.with("anchor"), Sense::hover());
    if open {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let mut out = None;
    egui::popup::popup_below_widget(ui, id, &ar, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(width);
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
            for (i, row) in rows.iter().enumerate() {
                let h = (row.size * 1.5 + 8.0).max(28.0);
                let (r, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(r, 4.0, p.hover);
                }
                let mut x = r.left() + 8.0;
                if let Some(d) = row.dot {
                    ui.painter().circle_filled(pos2(x + 6.0, r.center().y), 5.0, d);
                    x += 20.0;
                }
                ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, &row.text, mac::font(row.size), row.color);
                if resp.clicked() {
                    out = Some(i);
                }
            }
        });
    });
    out
}

/// Einfaches Menü aus Befehlen im egui-Stil unter einer Fläche.
fn cmd_menu(ui: &mut Ui, id: Id, anchor: Rect, open: bool, items: Vec<(String, Cmd)>) -> Option<Cmd> {
    let rows: Vec<GRow> = items.iter().map(|(t, _)| GRow { text: crate::lang::tr(t), size: 12.0, color: mac::pal().label, dot: None }).collect();
    let w = rows.iter().map(|r| ui.painter().layout_no_wrap(r.text.clone(), mac::font(12.0), Color32::WHITE).size().x).fold(120.0f32, f32::max) + 24.0;
    gallery(ui, id, anchor, open, &rows, w).map(|i| items[i].1.clone())
}

pub fn content(app: &mut App, ui: &mut Ui, rect: Rect) {
    let tab: &'static str = match app.tab {
        RibbonTab::Home => "start",
        RibbonTab::Insert => "insert",
        RibbonTab::Draw => "draw",
        RibbonTab::View => "view",
        RibbonTab::Table => "table",
        RibbonTab::Picture => "picture",
        _ => "other",
    };
    let mut rb = Rb { ui, o: rect.min, tab };
    match app.tab {
        RibbonTab::Home => start(app, &mut rb),
        RibbonTab::Insert => insert(app, &mut rb),
        RibbonTab::Draw => draw(app, &mut rb),
        RibbonTab::View => view(app, &mut rb),
        RibbonTab::Table => table(app, &mut rb),
        RibbonTab::Picture => picture(app, &mut rb),
        _ => {
            // Reiter ohne Vorlage (Tabelle, Bild, Formel, Datei): die bestehende Leiste in der Fläche.
            let mut inner = rb.ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(6.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            inner.set_clip_rect(rect);
            crate::ribbon::content(app, &mut inner);
        }
    }
}

fn cmd(app: &mut App, c: Cmd) {
    app.pending_cmd = Some(c);
}

// ------------------------------------------------------------------------------------------ Start

fn start(app: &mut App, rb: &mut Rb) {
    let ctx = rb.ui.ctx().clone();
    let p = mac::pal();
    let (fmt, para) = crate::ribbon::current_state(app, &ctx);
    // Einfügen
    if rb.big("paste", 34.0, "paste", "Einfügen", Some(52.0), true, false) {
        cmd(app, Cmd::Paste);
    }
    if rb.small("cut", 72.0, 14.0, "cut", "Ausschneiden", 100.0, true) {
        cmd(app, Cmd::Cut);
    }
    if rb.small("copy", 72.0, 33.0, "copy", "Kopieren", 100.0, true) {
        cmd(app, Cmd::Copy);
    }
    if app.painter.is_some() {
        rb.ui.painter().rect_filled(Rect::from_min_max(rb.at(63.0, 43.0), rb.at(163.0, 61.0)), 5.0, p.press);
    }
    if rb.small("fp", 72.0, 52.0, "brush", "Formatieren", 100.0, true) {
        app.painter = if app.painter.is_some() { None } else { para.as_ref().map(|q| (fmt, q.style)) };
        if app.painter.is_some() {
            app.status = "Markiere den Text, der das Format bekommen soll".into();
            // Das Loslassen dieses Klicks darf das Format nicht schon auf die alte Auswahl legen.
            crate::app::arm_format_painter(&ctx);
        }
    }
    rb.sep(173.0, 10.0, 64.0);
    // Schrift
    // Steht der Cursor im Seitentitel, gilt dessen Größe, nicht die des Notizfelds.
    let title_focus = app.cur_page().map_or(false, |pg| ctx.memory(|m| m.focused()) == Some(Id::new(("title", pg.id))));
    let size = if title_focus { 20.0 } else { fmt.size.unwrap_or_else(|| para.as_ref().map(|q| q.style.props().size_pt).unwrap_or(11.0)) };
    let font_name = fmt.font.and_then(crate::style::font_name).unwrap_or_else(|| "Calibri".to_string());
    let r = rb.combo("font", 183.0, 7.0, 98.0, 24.0, &font_name);
    let fid = popup_id("start", "font");
    if r.clicked() {
        rb.ui.memory_mut(|m| m.toggle_popup(fid));
    }
    egui::popup::popup_below_widget(rb.ui, fid, &r, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        ui.set_min_width(240.0);
        if let Some(c) = crate::sysfonts::picker(ui, &app.sys_fonts, &mut app.font_search, &mut app.lib.settings.extra_fonts, fmt.font, true) {
            app.apply_char(&ctx, CharOp::Font(c));
            ui.close_menu();
        }
    });
    let sizes: Vec<String> = crate::style::FONT_SIZES.iter().map(|s| format!("{s}")).collect();
    let r = rb.combo("size", 285.0, 7.0, 54.0, 24.0, &format!("{size}"));
    let cur = crate::style::FONT_SIZES.iter().position(|s| (*s - size).abs() < 0.01);
    if let Some(i) = pick(rb.ui, popup_id("start", "size"), &r, &sizes, cur) {
        app.apply_char(&ctx, CharOp::Size(crate::style::FONT_SIZES[i]));
    }
    if rb.ibtn("bul", 351.0, 19.0, "bullets", true, true, false).clicked() {
        cmd(app, Cmd::Bullets);
    }
    if rb.ibtn("num", 389.0, 19.0, "numbers", true, true, false).clicked() {
        cmd(app, Cmd::Numbers);
    }
    if rb.ibtn("outd", 443.0, 19.0, "outdent", false, true, false).clicked() {
        cmd(app, Cmd::Outdent);
    }
    if rb.ibtn("ind", 469.0, 19.0, "indent", false, true, false).clicked() {
        cmd(app, Cmd::Indent);
    }
    rb.sep(483.0, 10.0, 28.0);
    if rb.ibtn("clr", 509.0, 19.0, "clearfmt", false, true, false).clicked() {
        app.apply_char(&ctx, CharOp::Clear);
    }
    // zweite Zeile
    for (k, (id, name, on, op)) in [("b", "bold", fmt.bold, CharOp::Bold), ("i", "italic", fmt.italic, CharOp::Italic), ("u", "underline", fmt.underline, CharOp::Underline), ("s", "strike", fmt.strike, CharOp::Strike)].into_iter().enumerate() {
        if rb.ibtn(id, 195.0 + k as f32 * 26.0, 52.0, name, false, true, on).clicked() {
            app.apply_char(&ctx, op);
        }
    }
    let sub = rb.ibtn("sub", 299.0, 52.0, "sub", true, true, fmt.sub);
    let on_chev = sub.clicked() && sub.interact_pointer_pos().map_or(false, |q| q.x > rb.at(307.0, 0.0).x);
    if sub.clicked() && !on_chev {
        app.apply_char(&ctx, if fmt.sup { CharOp::Sup } else { CharOp::Sub });
    }
    let anchor = Rect::from_min_size(rb.at(286.0, 40.0), vec2(40.0, 24.0));
    {
        let id = popup_id("start", "sub");
        let ar = rb.ui.interact(anchor, id.with("a"), Sense::hover());
        if on_chev {
            rb.ui.memory_mut(|m| m.toggle_popup(id));
        }
        let mut op = None;
        egui::popup::popup_below_widget(rb.ui, id, &ar, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(130.0);
            for (t, o, on) in [("Tiefgestellt", CharOp::Sub, fmt.sub), ("Hochgestellt", CharOp::Sup, fmt.sup), ("Schrift größer", CharOp::Grow(true), false), ("Schrift kleiner", CharOp::Grow(false), false)] {
                if ui.selectable_label(on, crate::lang::tr(t)).clicked() {
                    op = Some(o);
                }
            }
        });
        if let Some(o) = op {
            app.apply_char(&ctx, o);
        }
    }
    rb.sep(331.0, 42.0, 62.0);
    let hl = app.last_highlight;
    if rb.ibtn("hl", 353.0, 52.0, "highlighter", true, true, false).clicked() {
        app.apply_char(&ctx, CharOp::Highlight(Some(hl)));
    }
    let hc = crate::style::c(hl);
    rb.ui.painter().rect_filled(Rect::from_center_size(rb.at(353.0, 61.5), vec2(15.0, 3.0)), 0.0, hc);
    if rb.ibtn("fc", 390.0, 52.0, "fontcolor", true, true, false).clicked() {
        app.apply_char(&ctx, CharOp::Color(None));
    }
    rb.sep(424.0, 42.0, 62.0);
    let al = rb.ibtn("al", 443.0, 52.0, "align", true, true, false);
    let anchor = Rect::from_min_size(rb.at(430.0, 40.0), vec2(40.0, 24.0));
    {
        let cmds = [Cmd::AlignLeft, Cmd::AlignCenter, Cmd::AlignRight];
        let mut rows: Vec<GRow> = ["Linksbündig", "Zentriert", "Rechtsbündig"].iter().map(|t| GRow { text: crate::lang::tr(t), size: 12.0, color: p.label, dot: None }).collect();
        let spacings = [0.9_f32, 1.0, 1.15, 1.5, 2.0];
        for v in spacings {
            let name = if (v - 1.0).abs() < 0.01 { "Einfach".to_string() } else { format!("{v}").replace('.', ",") + "-fach" };
            let on = (app.lib.settings.line_spacing - v).abs() < 0.01;
            rows.push(GRow { text: format!("{}: {}{}", crate::lang::tr("Zeilenabstand"), crate::lang::tr(&name), if on { "  ✓" } else { "" }), size: 12.0, color: p.label, dot: None });
        }
        if let Some(i) = gallery(rb.ui, popup_id("start", "align"), anchor, al.clicked(), &rows, 230.0) {
            if i < 3 {
                cmd(app, cmds[i].clone());
            } else {
                app.lib.settings.line_spacing = spacings[i - 3];
            }
        }
    }
    rb.sep(477.0, 42.0, 62.0);
    if rb.ibtn("xc", 496.0, 52.0, "xclear", false, true, false).clicked() {
        app.apply_char(&ctx, CharOp::Clear);
    }
    rb.sep(526.0, 10.0, 64.0);
    // Formatvorlagen
    let sb = Rect::from_min_size(rb.at(543.0, 7.0), vec2(163.0, 60.0));
    rb.ui.painter().rect_filled(sb, 4.0, mac::mix_col(p.ribbon, p.label, 0.06));
    let _ = &para;
    // Zwei Schnellzeilen (Überschrift 1 und 2) mit eigener Trefferfläche, daneben der Pfeil für die ganze Liste.
    let mut picked: Option<usize> = None;
    for (k, (label, col, style_i)) in [("Überschrift 1", p.label, 0usize), ("Überschrift 2", Color32::from_rgb(0x6F, 0xA8, 0xF0), 1usize)].into_iter().enumerate() {
        let r = Rect::from_min_size(rb.at(545.0, 9.0 + k as f32 * 29.0), vec2(139.0, 28.0));
        let resp = rb.ui.interact(r, Id::new(("c_style_row", k)), Sense::click());
        if resp.hovered() || resp.is_pointer_button_down_on() {
            rb.ui.painter().rect_filled(r, 4.0, mac::mix_col(p.ribbon, p.label, if resp.is_pointer_button_down_on() { 0.4 } else { 0.31 }));
            rb.ui.painter().rect_stroke(r, 4.0, Stroke::new(1.0_f32, Color32::from_gray(235)));
        }
        rb.label(552.0, 28.0 + k as f32 * 29.0, &crate::lang::tr(label), 11.0, col, Align2::LEFT_CENTER);
        if resp.clicked() {
            picked = Some(style_i);
        }
    }
    let rc = rb.hit("stylemore", Rect::from_min_size(rb.at(686.0, 7.0), vec2(20.0, 60.0)), true);
    icon(rb.ui.painter(), "chev", rb.at(696.0, 37.0), 7.0, false);
    let mut rows: Vec<GRow> = crate::model::ParaStyle::ALL
        .iter()
        .map(|st| {
            let pr = st.props();
            GRow { text: st.label().to_string(), size: (pr.size_pt * 0.8).clamp(11.0, 22.0), color: pr.color.map(crate::style::c).unwrap_or(p.label), dot: None }
        })
        .collect();
    let n_std = rows.len();
    let own = app.lib.settings.styles.clone();
    for s in &own {
        rows.push(GRow { text: s.name.clone(), size: 12.0, color: p.label, dot: Some(p.action) });
    }
    rows.push(GRow { text: crate::lang::tr("Aus der Auswahl sichern"), size: 12.0, color: p.action, dot: None });
    if let Some(i) = gallery(rb.ui, popup_id("start", "styles"), sb, rc.clicked(), &rows, 220.0) {
        if i < n_std {
            picked = Some(i);
        } else if i - n_std < own.len() {
            app.apply_style(&ctx, i - n_std);
        } else {
            app.save_style(&ctx);
        }
    }
    if let Some(i) = picked {
        cmd(app, Cmd::Style(i as u8));
    }
    rb.sep(716.0, 10.0, 64.0);
    // Aufgaben und Wichtig
    let tb = Rect::from_min_size(rb.at(727.0, 7.0), vec2(219.0, 60.0));
    rb.ui.painter().rect_filled(tb, 4.0, mac::mix_col(p.ribbon, p.label, 0.06));
    let r1 = Rect::from_min_size(rb.at(727.0, 7.0), vec2(200.0, 30.0));
    let r2 = Rect::from_min_size(rb.at(727.0, 37.0), vec2(200.0, 30.0));
    for (k, (r, id, name, text, tag)) in [(r1, "t1", "task", "Aufgaben", 0u8), (r2, "t2", "star", "Wichtig", 1u8)].into_iter().enumerate() {
        let resp = rb.hit(id, r, true);
        icon(rb.ui.painter(), name, rb.at(752.0, 25.0 + k as f32 * 28.0), 17.0, false);
        rb.label(767.0, 25.0 + k as f32 * 28.0, &crate::lang::tr(text), 11.5, p.label, Align2::LEFT_CENTER);
        if resp.clicked() {
            cmd(app, Cmd::TagToggle(tag));
        }
    }
    let rc = rb.hit("tagmore", Rect::from_min_size(rb.at(926.0, 7.0), vec2(20.0, 60.0)), true);
    icon(rb.ui.painter(), "chev", rb.at(937.0, 37.0), 7.0, false);
    let tags = crate::style::tag_list();
    let mut rows: Vec<GRow> = tags.iter().map(|t| GRow { text: crate::lang::tr(t.name), size: 12.0, color: p.label, dot: Some(crate::style::c(t.color)) }).collect();
    let n_tags = rows.len();
    rows.push(GRow { text: crate::lang::tr("Tags-Zusammenfassung"), size: 12.0, color: p.action, dot: None });
    if let Some(i) = gallery(rb.ui, popup_id("start", "tags"), tb, rc.clicked(), &rows, 219.0) {
        if i < n_tags {
            cmd(app, Cmd::TagToggle(i as u8));
        } else {
            app.right = if app.right == RightPanel::Tags { RightPanel::None } else { RightPanel::Tags };
        }
    }
    rb.sep(957.0, 10.0, 64.0);
    if rb.big("dict", 992.0, "mic", "Diktieren", None, true, app.recording.is_some()) {
        app.toggle_recording();
    }
}

// ------------------------------------------------------------------------------------------ Einfügen

fn insert(app: &mut App, rb: &mut Rb) {
    let p = mac::pal();
    let ctx = rb.ui.ctx().clone();
    // Tabelle mit Auswahlraster
    let open = rb.big("tab", 28.0, "table", "Tabelle", Some(52.0), true, false);
    let tid = popup_id("insert", "table");
    let anchor = Rect::from_min_size(rb.at(8.0, 4.0), vec2(56.0, 66.0));
    let anchor_resp = rb.ui.interact(anchor, Id::new("c_table_anchor"), Sense::hover());
    if open {
        rb.ui.memory_mut(|m| m.toggle_popup(tid));
    }
    egui::popup::popup_below_widget(rb.ui, tid, &anchor_resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        let (n, side) = (8usize, 20.0f32);
        let (head, _) = ui.allocate_exact_size(vec2(n as f32 * side, 16.0), Sense::hover());
        ui.add_space(4.0);
        let (grid, resp) = ui.allocate_exact_size(vec2(n as f32 * side, n as f32 * side), Sense::click());
        let hover = resp.hover_pos().map(|q| (((q.y - grid.top()) / side) as usize + 1, ((q.x - grid.left()) / side) as usize + 1)).filter(|&(r, c)| r <= n && c <= n);
        let title = crate::lang::tr("Zeilen × Spalten");
        let text = match hover {
            Some((r, c)) => format!("{title}: {r}×{c}"),
            None => title,
        };
        ui.painter().text(head.left_center(), Align2::LEFT_CENTER, text, mac::font(12.0), p.label);
        for r in 1..=n {
            for c in 1..=n {
                let cell = Rect::from_min_size(grid.min + vec2((c - 1) as f32, (r - 1) as f32) * side, vec2(side, side));
                let on = hover.is_some_and(|(hr, hc)| r <= hr && c <= hc);
                ui.painter().rect_filled(cell, 0.0, if on { p.accent.gamma_multiply(0.35) } else { p.field });
                ui.painter().rect_stroke(cell, 0.0, Stroke::new(1.0_f32, if on { p.accent } else { p.separator }));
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
    rb.sep(70.0, 10.0, 64.0);
    if rb.big("file", 96.0, "clip", "Datei", None, true, false) {
        app.attach_file();
    }
    if rb.big("print", 142.0, "print", "Ausdruck", None, true, false) {
        app.import_pdf();
    }
    if rb.big("pic", 188.0, "picture", "Bild", None, true, false) {
        app.insert_image();
    }
    if rb.big("shot", 239.0, "screenshot", "Screenshot", Some(256.0), true, false) {
        cmd(app, Cmd::Screenshot);
    }
    rb.sep(281.0, 10.0, 64.0);
    let pages: Vec<(u64, String)> = app.lib.notebooks.iter().flat_map(|n| n.sections.iter().flat_map(|s| s.pages.iter().map(|q| (q.id, q.title.clone())))).filter(|(_, t)| !t.trim().is_empty()).take(60).collect();
    let open = rb.big("link", 308.0, "link", "Link…", None, true, false);
    let anchor = Rect::from_min_size(rb.at(286.0, 4.0), vec2(44.0, 66.0));
    if let Some(c) = cmd_menu(rb.ui, popup_id("insert", "link"), anchor, open, pages.into_iter().map(|(id, t)| (t, Cmd::InsertLink(id))).collect()) {
        cmd(app, c);
    }
    rb.sep(340.0, 10.0, 64.0);
    if rb.big("eq", 375.0, "pi", "Gleichung", None, true, false) {
        cmd(app, Cmd::InsertFormula);
    }
    rb.sep(421.0, 10.0, 64.0);
    if rb.small("date", 435.0, 20.0, "date", "Datum", 100.0, true) {
        cmd(app, Cmd::Date);
    }
    if rb.small("dt", 435.0, 52.0, "datetime", "Datum & Uhrzeit", 110.0, true) {
        cmd(app, Cmd::DateTime);
    }
    rb.sep(549.0, 10.0, 64.0);
    // Formengalerie
    let gb = Rect::from_min_size(rb.at(561.0, 8.0), vec2(172.0, 58.0));
    rb.ui.painter().rect_filled(gb, 4.0, mac::mix_col(p.ribbon, p.label, 0.06));
    let shapes = [ShapeKind::Line, ShapeKind::Arrow, ShapeKind::Arrow, ShapeKind::Line, ShapeKind::Line, ShapeKind::Arrow, ShapeKind::Rect, ShapeKind::Ellipse, ShapeKind::Rounded, ShapeKind::Triangle, ShapeKind::Diamond, ShapeKind::Line, ShapeKind::Line, ShapeKind::Star];
    for (i, kind) in shapes.iter().enumerate() {
        let (col, row) = (i % 7, i / 7);
        let c = rb.at(574.0 + col as f32 * 23.5, 24.0 + row as f32 * 26.0);
        let r = Rect::from_center_size(c, vec2(22.0, 24.0));
        let resp = rb.hit(("shape", i), r, true);
        let (a, b) = (c - vec2(7.0, 6.0), c + vec2(7.0, 6.0));
        let (a, b) = if matches!(kind, ShapeKind::Line | ShapeKind::Arrow) { if i % 3 == 0 { (a, b) } else { (pos2(a.x, b.y), pos2(b.x, a.y)) } } else { (a, b) };
        let pts = kind.points([a.x, a.y], [b.x, b.y], false).iter().map(|q| pos2(q[0], q[1])).collect();
        rb.ui.painter().add(egui::Shape::line(pts, Stroke::new(1.3_f32, Color32::from_rgb(0x4E, 0x9B, 0xF0))));
        if resp.clicked() {
            app.tool = Tool::Shape(*kind);
        }
    }
    icon(rb.ui.painter(), "chev", rb.at(724.0, 38.0), 7.0, false);
    rb.sep(747.0, 10.0, 64.0);
    if rb.big("rec", 794.0, "audio", "Audioaufnahme", None, true, app.recording.is_some()) {
        app.toggle_recording();
    }
    rb.sep(846.0, 10.0, 64.0);
    if rb.big("meet", 910.0, "meeting", "Besprechungsdetails", None, true, false) {
        cmd(app, Cmd::Today);
    }
    if rb.big("stick", 994.0, "sticker", "Aufkleber", None, true, false) {
        cmd(app, Cmd::Emoji);
    }
    more(app, rb, 1060.0, &ctx);
}

/// „Mehr“: alle Befehle des Standard-Menübands dieses Reiters in einem Auswahlfeld im selben Stil,
/// damit keine Funktion verloren geht, die in der klassischen Vorlage keinen eigenen Platz hat.
fn more(app: &mut App, rb: &mut Rb, x: f32, _ctx: &egui::Context) {
    let open = rb.big("more", x, "chev", "Mehr", None, true, false);
    let id = popup_id(rb.tab, "more");
    let anchor = Rect::from_min_size(rb.at(x - 24.0, 4.0), vec2(48.0, 66.0));
    let ar = rb.ui.interact(anchor, id.with("anchor"), Sense::hover());
    if open {
        rb.ui.memory_mut(|m| m.toggle_popup(id));
    }
    let p = mac::pal();
    let screen = rb.ui.ctx().screen_rect().width();
    // Nur, was das klassische Band dieses Reiters nicht schon selbst zeigt.
    let hidden: &[&'static str] = match rb.tab {
        "start" => &["g:Schriftart", "g:Absatz", "g:Formatvorlagen", "g:Tags"],
        "insert" => &["Bild", "PDF-Ausdruck", "Datei", "Aufnahme", "Beenden", "Beides", "g:Links"],
        "draw" => &["Eingabe", "Radierer", "Stift", "Bleistift", "Marker", "Lasso", "Platz", "g:Farbe", "g:Stärke"],
        "view" => &["g:Zoom", "Seitenfarbe", "Linien"],
        _ => &[],
    };
    egui::popup::popup_below_widget(rb.ui, id, &ar, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        let w = (screen - 40.0).clamp(420.0, 1180.0);
        ui.set_min_width(w);
        ui.set_max_width(w);
        egui::ScrollArea::horizontal().id_salt("c_more_scroll").show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.visuals_mut().override_text_color = Some(p.label);
                crate::ribbon::with_hidden(hidden, || crate::ribbon::content(app, ui));
            });
        });
    });
}

// ------------------------------------------------------------------------------------------ Zeichnen

fn draw(app: &mut App, rb: &mut Rb) {
    let p = mac::pal();
    let ctx = rb.ui.ctx().clone();
    let _ = &ctx;
    if rb.big("txt", 39.0, "textmode", "Textmodus", None, true, app.tool == Tool::Type) {
        app.tool = Tool::Type;
    }
    if rb.big("lasso", 109.0, "lasso", "Lassoauswahl", None, true, app.tool == Tool::Lasso) {
        app.tool = Tool::Lasso;
    }
    if rb.big("space", 178.0, "spaceins", "Leerzeichen\neinfügen", None, true, app.tool == Tool::Space) {
        app.tool = Tool::Space;
    }
    rb.sep(221.0, 10.0, 64.0);
    if rb.big("eraser", 256.0, "eraser", "Radierer", Some(275.0), true, app.tool == Tool::Eraser) {
        app.tool = Tool::Eraser;
    }
    for (id, cx, name, label, kind) in [("pen", 301.0, "pen", "Stift", InkKind::Pen), ("marker", 341.0, "marker", "Marker", InkKind::Pencil), ("hl", 391.0, "textmarker", "Textmarker", InkKind::Highlighter)] {
        if rb.big(id, cx, name, label, None, true, app.tool == Tool::Ink(kind)) {
            app.tool = Tool::Ink(kind);
        }
    }
    rb.sep(432.0, 10.0, 64.0);
    // Farbkreise
    let kind = match app.tool {
        Tool::Ink(k) => k,
        _ => InkKind::Pen,
    };
    let colors: [[u8; 3]; 4] = [[0xF0, 0xF0, 0xF0], [0x2F, 0x6B, 0xF0], [0x3E, 0xAA, 0x4A], [0xE5, 0x48, 0x3A]];
    for (i, col) in colors.iter().enumerate() {
        let c = rb.at(460.0 + i as f32 * 34.0, 33.0);
        let resp = rb.hit(("col", i), Rect::from_center_size(c, vec2(30.0, 30.0)), true);
        let cur = match kind {
            InkKind::Pen => app.pen.0,
            InkKind::Pencil => app.pencil.0,
            InkKind::Highlighter => app.highlighter.0,
        };
        if cur == *col {
            rb.ui.painter().circle_stroke(c, 13.0, Stroke::new(1.5_f32, p.label));
        }
        rb.ui.painter().circle_filled(c, 10.0, Color32::from_rgb(col[0], col[1], col[2]));
        if resp.clicked() {
            if !matches!(app.tool, Tool::Ink(_)) {
                app.tool = Tool::Ink(kind);
            }
            match kind {
                InkKind::Pen => app.pen.0 = *col,
                InkKind::Pencil => app.pencil.0 = *col,
                InkKind::Highlighter => app.highlighter.0 = *col,
            }
        }
    }
    icon(rb.ui.painter(), "chev", rb.at(588.0, 38.0), 7.0, false);
    rb.sep(598.0, 10.0, 64.0);
    if rb.big("inkcolor", 630.0, "inkcolor", "Freihandfarbe", Some(654.0), true, false) {
        cmd(app, Cmd::Commands);
    }
    rb.sep(685.0, 10.0, 64.0);
    // Strichstärken
    let gb = Rect::from_min_size(rb.at(695.0, 7.0), vec2(318.0, 60.0));
    rb.ui.painter().rect_filled(gb, 4.0, mac::mix_col(p.ribbon, p.label, 0.06));
    let widths = [0.25f32, 0.35, 0.5, 0.7, 1.0];
    let cur_mm = match kind {
        InkKind::Pen => app.pen.1,
        InkKind::Pencil => app.pencil.1,
        InkKind::Highlighter => app.highlighter.1,
    };
    for (i, mm) in widths.iter().enumerate() {
        let cx = 723.0 + i as f32 * 60.5;
        let r = Rect::from_center_size(rb.at(cx, 37.0), vec2(56.0, 56.0));
        let on = (cur_mm - mm).abs() < 0.02;
        if on {
            rb.ui.painter().rect_filled(r, 5.0, p.press);
        }
        let resp = rb.hit(("w", i), r, true);
        let wpx = 1.0 + *mm * 2.4;
        let pts: Vec<Pos2> = (0..=16)
            .map(|k| {
                let t = k as f32 / 16.0;
                rb.at(cx - 17.0 + t * 34.0, 26.0 - (t * std::f32::consts::PI * 1.3).sin() * 9.0 * (1.0 - t * 0.5) + t * 6.0)
            })
            .collect();
        rb.ui.painter().add(egui::Shape::line(pts, Stroke::new(wpx, p.label)));
        rb.label(cx, 53.0, &format!("{} mm", format!("{mm}").replace('.', ",")).replace(",", "."), 9.5, p.secondary, Align2::CENTER_CENTER);
        if resp.clicked() {
            if !matches!(app.tool, Tool::Ink(_)) {
                app.tool = Tool::Ink(kind);
            }
            match kind {
                InkKind::Pen => app.pen.1 = *mm,
                InkKind::Pencil => app.pencil.1 = *mm,
                InkKind::Highlighter => app.highlighter.1 = *mm,
            }
        }
    }
    icon(rb.ui.painter(), "chev", rb.at(1003.0, 37.0), 7.0, false);
    more(app, rb, 1060.0, &ctx);
}

// ------------------------------------------------------------------------------------------ Ansicht

fn view(app: &mut App, rb: &mut Rb) {
    let p = mac::pal();
    let ctx = rb.ui.ctx().clone();
    let page_id = app.cur_page().map(|q| q.id).unwrap_or(0);
    if rb.big("nw", 30.0, "newwindow", "Neues\nFenster", None, true, false) {
        cmd(app, Cmd::PageWindow(page_id));
    }
    if rb.big("bg", 86.0, "sun", "Hintergrund\nwechseln", None, true, false) {
        app.lib.settings.dark = !app.lib.settings.dark;
        app.lib.settings.follow_system = false;
    }
    if rb.big("rd", 150.0, "reader", "Plastischer\nReader", None, true, false) {
        cmd(app, Cmd::ReadAloud);
    }
    rb.sep(193.0, 10.0, 64.0);
    if rb.big("ver", 235.0, "versions", "Seitenversionen", Some(261.0), true, app.right == RightPanel::Versions) {
        app.right = if app.right == RightPanel::Versions { RightPanel::None } else { RightPanel::Versions };
    }
    if rb.big("trash", 315.0, "trash", "Gelöschte\nNotizen", Some(333.0), true, app.right == RightPanel::Trash) {
        app.right = if app.right == RightPanel::Trash { RightPanel::None } else { RightPanel::Trash };
    }
    rb.sep(354.0, 10.0, 64.0);
    if rb.big("zo", 394.0, "zoomout", "Verkleinern", None, true, false) {
        cmd(app, Cmd::ZoomOut);
    }
    if rb.big("zi", 457.0, "zoomin", "Vergrößern", None, true, false) {
        cmd(app, Cmd::ZoomIn);
    }
    let r = rb.combo("zoom", 490.0, 6.0, 130.0, 20.0, &format!("{} %", (app.zoom * 100.0).round() as i32));
    let levels: Vec<String> = [50, 75, 100, 125, 150, 170, 200, 300].iter().map(|z| format!("{z} %")).collect();
    if let Some(i) = pick(rb.ui, popup_id("view", "zoom"), &r, &levels, None) {
        app.zoom = [50.0f32, 75.0, 100.0, 125.0, 150.0, 170.0, 200.0, 300.0][i] / 100.0;
    }
    if rb.small("zr", 497.0, 37.0, "reset", "Zoom zurücksetzen", 130.0, true) {
        cmd(app, Cmd::ZoomReset);
    }
    if rb.small("zf", 497.0, 56.0, "fit", "Seitenbreite", 130.0, true) {
        cmd(app, Cmd::ZoomFit);
    }
    rb.sep(632.0, 10.0, 64.0);
    if rb.big("pw", 678.0, "lock", "Kennwortschutz", Some(701.0), true, false) {
        if let Some(s) = app.cur_section().map(|s| s.id) {
            cmd(app, Cmd::SectionPassword(s));
        }
    }
    rb.sep(738.0, 10.0, 64.0);
    if rb.big("pc", 771.0, "paper", "Papierfarbe", Some(796.0), true, false) {
        cmd(app, Cmd::PageBackground(page_id));
    }
    let open = rb.big("pl", 865.0, "ruled", "Papierformatvorlage", Some(883.0), true, false);
    let anchor = Rect::from_min_size(rb.at(830.0, 4.0), vec2(70.0, 66.0));
    let items: Vec<(String, Cmd)> = (0..6).map(|i| (["Keine Linien", "Linien eng", "Linien weit", "Kariert klein", "Kariert groß", "Punkte"][i].to_string(), Cmd::PageLines(i as u8))).collect();
    if let Some(c) = cmd_menu(rb.ui, popup_id("view", "lines"), anchor, open, items) {
        cmd(app, c);
    }
    rb.sep(903.0, 10.0, 64.0);
    if rb.big("ht", 952.0, "hidetitle", "Seitentitel\nausblenden", None, true, false) {
        cmd(app, Cmd::PageProps);
    }
    if rb.big("au", 1016.0, "authors", "Autoren\nausblenden", None, true, false) {
        cmd(app, Cmd::PageProps);
    }
    rb.sep(1068.0, 10.0, 64.0);
    if rb.big("tr", 1100.0, "translate", "Übersetzen", Some(1117.0), true, false) {
        cmd(app, Cmd::LookUp(String::new()));
    }
    if rb.big("ac", 1172.0, "access", "Barrierefreiheit\nüberprüfen", None, true, false) {
        cmd(app, Cmd::CheckLibrary);
    }
    if rb.big("cc", 1250.0, "captions", "Liveuntertitel", None, true, false) {
        cmd(app, Cmd::ReadAloud);
    }
    let _ = (&p, &ctx);
    more(app, rb, 1330.0, &ctx);
}

// ------------------------------------------------------------------------------------------ Tabelle

/// Einträge einer Liste mit eigener Kennung (Tabellenvorgänge).
fn op_menu(ui: &mut Ui, id: Id, anchor: Rect, open: bool, items: &[(&str, &str)]) -> Option<String> {
    let p = mac::pal();
    let rows: Vec<GRow> = items.iter().map(|(t, _)| GRow { text: crate::lang::tr(t), size: 12.0, color: p.label, dot: None }).collect();
    let w = rows.iter().map(|r| ui.painter().layout_no_wrap(r.text.clone(), mac::font(12.0), Color32::WHITE).size().x).fold(150.0f32, f32::max) + 24.0;
    gallery(ui, id, anchor, open, &rows, w).map(|i| items[i].1.to_string())
}

fn table(app: &mut App, rb: &mut Rb) {
    let p = mac::pal();
    let big_menu = |rb: &mut Rb, app: &mut App, id: &str, x: f32, icon: &str, label: &str, items: &[(&str, &str)]| {
        let open = rb.big(id, x, icon, label, Some(x + 20.0), true, false);
        let anchor = Rect::from_min_size(rb.at(x - 28.0, 4.0), vec2(70.0, 66.0));
        if let Some(op) = op_menu(rb.ui, popup_id("table", id), anchor, open, items) {
            if let Some(k) = op.strip_prefix("chart_") {
                app.pending_cmd = Some(Cmd::InsertChart(k.parse().unwrap_or(0)));
            } else {
                app.table_op(&op);
            }
        }
    };
    big_menu(rb, app, "ins", 38.0, "table", "Zeilen und\nSpalten", &[
        ("Zeile oberhalb", "row_above"), ("Zeile unterhalb", "row_below"), ("Spalte links", "col_left"), ("Spalte rechts", "col_right"),
        ("Zeile löschen", "del_row"), ("Spalte löschen", "del_col"), ("Zeile nach oben", "row_up"), ("Zeile nach unten", "row_down"),
        ("Spalte nach links", "move_left"), ("Spalte nach rechts", "move_right"), ("Summenzeile anhängen", "sum_row"),
        ("Zelle mit rechter verbinden", "merge"), ("Verbundene Zelle teilen", "split"),
    ]);
    rb.sep(86.0, 10.0, 64.0);
    big_menu(rb, app, "sort", 126.0, "align", "Sortieren", &[("Aufsteigend nach dieser Spalte", "sort_up"), ("Absteigend nach dieser Spalte", "sort_down")]);
    big_menu(rb, app, "fill", 196.0, "spaceins", "Ausfüllen", &[("Nach unten ausfüllen", "fill_down"), ("Nach rechts ausfüllen", "fill_right")]);
    big_menu(rb, app, "tidy", 266.0, "eraser", "Aufräumen", &[("Leerzeichen in Zellen bereinigen", "clean"), ("Doppelte Zeilen entfernen", "dedupe"), ("Leere Zeilen entfernen", "drop_empty"), ("Spalten gleich breit", "equal_cols")]);
    big_menu(rb, app, "cond", 336.0, "highlighter", "Farben nach\nWert", &[("Farbskala (hell bis kräftig)", "cond_1"), ("Negative Zahlen rot", "cond_2"), ("Höchster grün, niedrigster rot", "cond_3"), ("Aus", "cond_0")]);
    rb.sep(392.0, 10.0, 64.0);
    for (k, (name, op)) in [("align", "left"), ("align", "center"), ("align", "right")].into_iter().enumerate() {
        if rb.ibtn(&format!("al{k}"), 425.0 + k as f32 * 30.0, 19.0, name, false, true, false).clicked() {
            app.table_op(op);
        }
    }
    if rb.small("hdr", 425.0, 52.0, "task", "Kopfzeile", 90.0, true) {
        app.table_op("header");
    }
    if rb.small("brd", 530.0, 52.0, "table", "Rahmen", 80.0, true) {
        app.table_op("borders");
    }
    if rb.small("totxt", 530.0, 19.0, "textmode", "In Text", 80.0, true) {
        app.table_to_text();
    }
    rb.sep(620.0, 10.0, 64.0);
    big_menu(rb, app, "chart", 660.0, "fit", "Diagramm", &[("Balken", "chart_0"), ("Linien", "chart_1"), ("Kreis (erste Reihe)", "chart_2")]);
    let _ = p;
    let c = rb.ui.ctx().clone();
    more(app, rb, 740.0, &c);
}

// ------------------------------------------------------------------------------------------ Bild

fn picture(app: &mut App, rb: &mut Rb) {
    let Some(id) = app.selected else {
        let c = rb.ui.ctx().clone();
        more(app, rb, 60.0, &c);
        return;
    };
    if rb.big("rot", 38.0, "reset", "Drehen", None, true, false) {
        cmd(app, Cmd::RotateImage(id));
    }
    if rb.big("ocr", 100.0, "textmode", "Text kopieren", None, true, false) {
        cmd(app, Cmd::CopyImageText(id));
    }
    if rb.big("save", 170.0, "paste", "Sichern", None, true, false) {
        cmd(app, Cmd::SaveImage(id));
    }
    rb.sep(212.0, 10.0, 64.0);
    for (k, (label, op)) in [("Quadrat", "square"), ("16:9", "wide"), ("4:3", "photo")].into_iter().enumerate() {
        if rb.small(&format!("crop{k}"), 235.0, 14.0 + k as f32 * 19.0, "fit", label, 100.0, true) {
            app.edit_image(id, op);
        }
    }
    if rb.small("fh", 345.0, 14.0, "reset", "Spiegeln ↔", 110.0, true) {
        app.edit_image(id, "flip_h");
    }
    if rb.small("fv", 345.0, 33.0, "reset", "Spiegeln ↕", 110.0, true) {
        app.edit_image(id, "flip_v");
    }
    rb.sep(470.0, 10.0, 64.0);
    if rb.small("sm", 490.0, 14.0, "zoomout", "Kleiner", 100.0, true) {
        app.scale_image(id, 0.8);
    }
    if rb.small("bg", 490.0, 33.0, "zoomin", "Größer", 100.0, true) {
        app.scale_image(id, 1.25);
    }
    if rb.small("pw", 490.0, 52.0, "fit", "Seitenbreite", 110.0, true) {
        app.scale_image_to(id, 640.0);
    }
    rb.sep(620.0, 10.0, 64.0);
    if rb.small("front", 640.0, 14.0, "spaceins", "Nach vorn", 110.0, true) {
        cmd(app, Cmd::CardFront(id));
    }
    if rb.small("back", 640.0, 33.0, "spaceins", "Nach hinten", 110.0, true) {
        cmd(app, Cmd::CardBack(id));
    }
    if rb.small("del", 640.0, 52.0, "trash", "Löschen", 110.0, true) {
        cmd(app, Cmd::CardDelete(id));
    }
    let c = rb.ui.ctx().clone();
    more(app, rb, 790.0, &c);
}
