//! Aufgaben mit Fälligkeitsdatum, die Aufgabenübersicht, der Kalenderexport und die Gliederung.

use crate::app::{page_title, tag_hits, App, FocusReq, Scope, TagHit};
use crate::mac::{self, ButtonKind};
use crate::model::*;
use crate::style::{TagIcon, TAGS};
use chrono::{Datelike, NaiveDate};
use eframe::egui::{self, vec2, Id, RichText, Sense};

pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Gespeichert wird die Tagesnummer ab dem 1.1. des Jahres 1.
pub fn date_of(day: i32) -> Option<NaiveDate> {
    NaiveDate::from_num_days_from_ce_opt(day)
}

/// „heute“, „morgen“, „übermorgen“, ein Wochentag, „+3“, „24.12.“ oder „24.12.2027“.
pub fn parse_due(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    let w = word.to_lowercase();
    let plus = |n: u64| today.checked_add_days(chrono::Days::new(n));
    match w.as_str() {
        "heute" => return Some(today),
        "morgen" => return plus(1),
        "übermorgen" => return plus(2),
        _ => {}
    }
    const DAYS: [&str; 7] = ["montag", "dienstag", "mittwoch", "donnerstag", "freitag", "samstag", "sonntag"];
    if let Some(i) = DAYS.iter().position(|d| *d == w) {
        let ahead = (i as i64 - today.weekday().num_days_from_monday() as i64 + 7) % 7;
        return plus(if ahead == 0 { 7 } else { ahead as u64 });
    }
    if let Some(n) = w.strip_prefix('+').and_then(|n| n.parse::<u64>().ok()) {
        return plus(n.min(3660));
    }
    let mut parts = w.split('.');
    let (d, m) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    match parts.next()? {
        "" => {
            let this = NaiveDate::from_ymd_opt(today.year(), m, d)?;
            if this < today {
                NaiveDate::from_ymd_opt(today.year() + 1, m, d)
            } else {
                Some(this)
            }
        }
        y if y.len() == 4 => NaiveDate::from_ymd_opt(y.parse().ok()?, m, d),
        _ => None,
    }
}

/// `@wort` direkt vor dem gerade getippten Leerzeichen: Zeichenbereich (samt Leerzeichen) und Datum.
pub fn typed_due(text: &str, cursor: usize, today: NaiveDate) -> Option<(usize, usize, NaiveDate)> {
    let c: Vec<char> = text.chars().take(cursor).collect();
    if c.len() != cursor || c.last() != Some(&' ') {
        return None;
    }
    let at = (0..cursor - 1).rev().take_while(|i| !c[*i].is_whitespace()).find(|i| c[*i] == '@')?;
    if at > 0 && !c[at - 1].is_whitespace() {
        return None;
    }
    let word: String = c[at + 1..cursor - 1].iter().collect();
    Some((at, cursor, parse_due(&word, today)?))
}

pub fn due_label(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => "heute".into(),
        1 => "morgen".into(),
        -1 => "gestern".into(),
        _ => {
            let day = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"][date.weekday().num_days_from_monday() as usize];
            if date.year() == today.year() {
                format!("{day} {}.{}.", date.day(), date.month())
            } else {
                format!("{}.{}.{}", date.day(), date.month(), date.year())
            }
        }
    }
}

pub fn is_task(kind: usize) -> bool {
    crate::style::tag_def(kind).is_some_and(|d| d.icon == TagIcon::Check)
}

/// Überschriften der Überfälligen, Heutigen usw. und in welche Gruppe ein Datum gehört.
const GROUPS: [&str; 4] = ["Überfällig", "Heute", "Später", "Ohne Datum"];

fn group(due: Option<NaiveDate>, today: NaiveDate) -> usize {
    match due {
        Some(d) if d < today => 0,
        Some(d) if d == today => 1,
        Some(_) => 2,
        None => 3,
    }
}

/// Eine Zeile einer iCalendar-Datei, nach 75 Bytes umbrochen.
fn ics_line(out: &mut String, line: &str) {
    let mut n = 0;
    for ch in line.chars() {
        if n + ch.len_utf8() > 74 {
            out.push_str("\r\n ");
            n = 1;
        }
        out.push(ch);
        n += ch.len_utf8();
    }
    out.push_str("\r\n");
}

/// Offene Aufgaben mit Datum als ganztägige Termine: (Kennung, Text, Seite, Datum).
pub fn ics(tasks: &[(String, String, String, NaiveDate)]) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n");
    let mut out = String::new();
    for l in ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Notizbuch//Aufgaben//DE"] {
        ics_line(&mut out, l);
    }
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    for (uid, text, page, date) in tasks {
        let next = date.succ_opt().unwrap_or(*date);
        for l in [
            "BEGIN:VEVENT".to_string(),
            format!("UID:{uid}@notizbuch"),
            format!("DTSTAMP:{stamp}"),
            format!("DTSTART;VALUE=DATE:{}", date.format("%Y%m%d")),
            format!("DTEND;VALUE=DATE:{}", next.format("%Y%m%d")),
            format!("SUMMARY:{}", esc(text)),
            format!("DESCRIPTION:{}", esc(&format!("Aus der Seite „{page}“"))),
            "END:VEVENT".to_string(),
        ] {
            ics_line(&mut out, &l);
        }
    }
    ics_line(&mut out, "END:VCALENDAR");
    out
}

impl App {
    fn tag_mut(&mut self, h: (u64, u64, usize, usize)) -> Option<&mut Tag> {
        let (n, s, p) = self.lib.find_page(h.0)?;
        let c = self.lib.notebooks[n].sections[s].pages[p].items.iter_mut().find(|c| c.id == h.1)?;
        match &mut c.body {
            Body::Text { paras } => paras.get_mut(h.2)?.tags.get_mut(h.3),
            _ => None,
        }
    }

    /// Fälligkeit der Aufgabe im Absatz mit der Schreibmarke; `days` ab heute, `None` entfernt sie.
    pub fn set_due(&mut self, days: Option<u64>) {
        let due = days.and_then(|d| today().checked_add_days(chrono::Days::new(d))).map(|d| d.num_days_from_ce());
        let Some((cid, para)) = self.target_para() else {
            self.status = "Setze die Schreibmarke in eine Aufgabe".into();
            return;
        };
        let Some(Body::Text { paras }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)).map(|c| &mut c.body) else { return };
        let p = &mut paras[para];
        // Ohne Kästchen wird der Absatz zur Aufgabe.
        if !p.tags.iter().any(|t| is_task(t.kind)) {
            if due.is_none() {
                return;
            }
            p.tags.push(Tag { kind: 0, done: false, due: None });
        }
        p.tags.iter_mut().filter(|t| is_task(t.kind)).for_each(|t| t.due = due);
    }

    /// Offene Aufgaben aller Seiten samt Datum, die dringendsten zuerst.
    pub fn open_tasks(&self) -> Vec<(TagHit, Option<NaiveDate>)> {
        let mut out: Vec<_> = tag_hits(self, Scope::All).into_iter().filter(|h| is_task(h.kind) && !h.done).map(|h| {
            let due = h.due.and_then(date_of);
            (h, due)
        }).collect();
        out.sort_by_key(|(_, d)| (d.is_none(), *d));
        out
    }

    pub fn export_ics(&mut self) {
        let tasks: Vec<_> = self
            .open_tasks()
            .into_iter()
            // Aus geschützten Abschnitten verlässt nichts gesammelt die App.
            .filter(|(h, _)| self.lib.find_page(h.page).is_some_and(|(n, s, _)| !self.protected(self.lib.notebooks[n].sections[s].id)))
            .filter_map(|(h, d)| Some((format!("{}-{}-{}", h.page, h.cid, h.para), h.text, h.page_title, d?)))
            .collect();
        if tasks.is_empty() {
            self.status = "Keine offenen Aufgaben mit Datum".into();
            return;
        }
        if let Some(path) = crate::fd::FileDialog::new().set_file_name("aufgaben.ics").add_filter("Kalender", &["ics"]).save_file() {
            self.status = match std::fs::write(&path, ics(&tasks)) {
                Ok(()) => format!("{} Aufgaben exportiert", tasks.len()),
                Err(e) => format!("Export fehlgeschlagen: {e}"),
            };
        }
    }
}

pub fn tasks_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let now = today();
    let (key, now_t) = (app.scan_key("", crate::app::Scope::All), ui.input(|i| i.time));
    let mut cache = std::mem::take(&mut app.task_cache);
    let tasks = cache.get(key, now_t, app.scan_quiet(), || app.open_tasks());
    app.task_cache = cache;
    ui.label(RichText::new("In einer Aufgabe „@morgen“, „@freitag“ oder „@24.12.“ tippen setzt das Datum.").font(mac::font(12.0)).color(p.secondary));
    ui.add_space(4.0);
    if mac::push_button(ui, "Als Kalenderdatei …", ButtonKind::Normal).clicked() {
        app.export_ics();
    }
    ui.add_space(6.0);
    if tasks.is_empty() {
        ui.label(RichText::new("Keine offenen Aufgaben.").color(p.secondary));
        return;
    }
    let (mut done, mut go, mut set) = (None, None, None);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let mut last = usize::MAX;
        for (h, due) in tasks.iter() {
            let g = group(*due, now);
            if g != last {
                ui.add_space(4.0);
                ui.label(RichText::new(GROUPS[g]).font(mac::semibold(12.0)).color(if g == 0 { p.destructive } else { p.label }));
                last = g;
            }
            let key = (h.page, h.cid, h.para, h.tag);
            let resp = ui
                .vertical(|ui| {
                    ui.horizontal(|ui| {
                        let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                        crate::canvas::paint_tag(ui.painter(), r, crate::style::tag_def(h.kind).unwrap_or(&TAGS[0]), false, 1.0);
                        if resp.clicked() {
                            done = Some(key);
                        }
                        let text = if h.text.trim().is_empty() { "(leer)" } else { h.text.as_str() };
                        let r = ui.add(egui::Label::new(RichText::new(text).font(mac::font(12.5)).color(p.label)).wrap().sense(Sense::click()));
                        if r.clicked() {
                            go = Some((h.page, h.cid, h.para));
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        let when = due.map(|d| format!("{} · ", due_label(d, now))).unwrap_or_default();
                        ui.add(egui::Label::new(RichText::new(format!("{when}{}", h.page_title)).font(mac::font(11.0)).color(if g == 0 { p.destructive } else { p.secondary })).truncate());
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(18.0);
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (label, days) in [("Heute", Some(0)), ("Morgen", Some(1)), ("+1 Woche", Some(7)), ("Kein Datum", None)] {
                            if mac::tool_button(ui, RichText::new(label).font(mac::font(11.0)).color(p.accent), false).clicked() {
                                set = Some((key, days));
                            }
                        }
                    });
                })
                .response;
            ui.painter().hline(resp.rect.x_range(), resp.rect.bottom() + 3.0, egui::Stroke::new(1.0_f32, p.separator));
            ui.add_space(6.0);
        }
    });
    if let Some(key) = done {
        if let Some(t) = app.tag_mut(key) {
            t.done = true;
        }
    }
    if let Some((key, days)) = set {
        let due = days.and_then(|d| now.checked_add_days(chrono::Days::new(d))).map(|d| d.num_days_from_ce());
        if let Some(t) = app.tag_mut(key) {
            t.due = due;
        }
    }
    if let Some((page, cid, para)) = go {
        app.go_page_id(page);
        app.want_focus = Some(FocusReq { cid, para, cursor: Some(0) });
        app.scroll_to_focus = true;
    }
}

/// Die Überschriften der Seite von oben nach unten: (Notizfeld, Absatz, Ebene, Text).
pub fn headings(page: &Page) -> Vec<(u64, usize, usize, String)> {
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut out = vec![];
    for c in items {
        if let Body::Text { paras } = &c.body {
            for (i, p) in paras.iter().enumerate() {
                let level = [ParaStyle::H1, ParaStyle::H2, ParaStyle::H3, ParaStyle::H4, ParaStyle::H5, ParaStyle::H6].iter().position(|s| *s == p.style);
                if let Some(level) = level.filter(|_| !p.text.trim().is_empty()) {
                    out.push((c.id, i, level, resolve(&p.text, &page.maths, |r| crate::math::to_text(r))));
                }
            }
        }
    }
    out
}

pub fn outline_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let Some(page) = app.cur_page() else { return };
    let title = page_title(page);
    let list = headings(page);
    ui.label(RichText::new(title).font(mac::semibold(13.0)).color(p.secondary));
    ui.add_space(4.0);
    if list.is_empty() {
        ui.label(RichText::new("Diese Seite hat keine Überschriften. Tippe ⌥⌘1 … ⌥⌘6.").font(mac::font(12.0)).color(p.secondary));
        return;
    }
    let top = list.iter().map(|h| h.2).min().unwrap_or(0);
    let mut go = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for (cid, para, level, text) in &list {
            ui.horizontal(|ui| {
                ui.add_space((level - top) as f32 * 14.0);
                let r = ui.add(egui::Label::new(RichText::new(text).font(mac::font(13.0)).color(p.label)).truncate().sense(Sense::click()));
                if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    go = Some((*cid, *para));
                }
            });
        }
    });
    if let Some((cid, para)) = go {
        app.want_focus = Some(FocusReq { cid, para, cursor: Some(0) });
        app.scroll_to_focus = true;
        ui.ctx().memory_mut(|m| m.request_focus(Id::new(("para", cid, para))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn dates() {
        // Ein Donnerstag.
        let t = d(2026, 12, 17);
        assert_eq!(parse_due("Morgen", t), Some(d(2026, 12, 18)));
        assert_eq!(parse_due("freitag", t), Some(d(2026, 12, 18)));
        assert_eq!(parse_due("donnerstag", t), Some(d(2026, 12, 24)));
        assert_eq!(parse_due("+20", t), Some(d(2027, 1, 6)));
        assert_eq!(parse_due("24.12.", t), Some(d(2026, 12, 24)));
        assert_eq!(parse_due("1.2.", t), Some(d(2027, 2, 1)));
        assert_eq!(parse_due("31.2.", t), None);
        assert_eq!(parse_due("5.3.2028", t), Some(d(2028, 3, 5)));
        assert_eq!(parse_due("web.de", t), None);
        assert_eq!(due_label(d(2026, 12, 24), t), "Do 24.12.");
        assert_eq!(due_label(t, t), "heute");
    }

    #[test]
    fn typed() {
        let t = d(2026, 12, 17);
        assert_eq!(typed_due("Abgabe @morgen ", 15, t), Some((7, 15, d(2026, 12, 18))));
        assert_eq!(typed_due("mail@heute ", 11, t), None);
        assert_eq!(typed_due("@x ", 3, t), None);
        assert_eq!(typed_due(" ", 1, t), None);
    }

    #[test]
    fn calendar_file() {
        let out = ics(&[("1".into(), "A; B, C".repeat(20), "S".into(), d(2026, 12, 31))]);
        assert!(out.contains("DTSTART;VALUE=DATE:20261231\r\n") && out.contains("DTEND;VALUE=DATE:20270101\r\n"));
        assert!(out.contains("A\\; B\\, C"));
        assert!(out.lines().all(|l| l.len() <= 75));
    }
}
