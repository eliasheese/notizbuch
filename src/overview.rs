//! Zwei Übersichten im rechten Fenster: der Kalender (Tagesnotizen und angelegte Seiten) und die
//! Verknüpfungen der Seite (wohin sie verweist, wer auf sie verweist).

use crate::app::{page_title, App};
use crate::mac;
use chrono::{Datelike, NaiveDate, TimeZone};
use eframe::egui::{self, vec2, Color32, Id, RichText, Sense};
use std::collections::HashMap;

const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/// Number of days in a month.
pub fn days_in(year: i32, month: u32) -> u32 {
    let next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) };
    next.and_then(|n| n.pred_opt()).map_or(30, |d| d.day())
}

/// Pages by day of the given month: pages created that day and day notes titled „dd.mm.yyyy“.
fn pages_by_day(app: &App, year: i32, month: u32) -> HashMap<u32, Vec<(u64, String)>> {
    let mut out: HashMap<u32, Vec<(u64, String)>> = HashMap::new();
    for nb in &app.lib.notebooks {
        for sec in nb.sections.iter().filter(|s| !app.is_locked(s.id)) {
            for page in &sec.pages {
                let by_title = NaiveDate::parse_from_str(page.title.trim(), "%d.%m.%Y").ok();
                let by_creation = chrono::Local.timestamp_opt(page.created, 0).single().map(|d| d.date_naive());
                for day in [by_title, by_creation].into_iter().flatten() {
                    if day.year() == year && day.month() == month {
                        let list = out.entry(day.day()).or_default();
                        if !list.iter().any(|(id, _)| *id == page.id) {
                            list.push((page.id, page_title(page)));
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn calendar_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let today = crate::tasks::today();
    let (mut year, mut month) = app.cal_month.unwrap_or((today.year(), today.month()));
    ui.horizontal(|ui| {
        if mac::tool_button(ui, "‹", false).on_hover_text("Voriger Monat").clicked() {
            (year, month) = if month == 1 { (year - 1, 12) } else { (year, month - 1) };
        }
        ui.label(RichText::new(format!("{} {year}", MONTHS[month as usize - 1])).font(mac::semibold(14.0)).color(p.label));
        if mac::tool_button(ui, "›", false).on_hover_text("Nächster Monat").clicked() {
            (year, month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
        }
        if mac::tool_button(ui, "Heute", false).clicked() {
            (year, month) = (today.year(), today.month());
        }
    });
    app.cal_month = Some((year, month));
    ui.add_space(6.0);
    let by_day = pages_by_day(app, year, month);
    let first = NaiveDate::from_ymd_opt(year, month, 1).map_or(0, |d| d.weekday().num_days_from_monday());
    let cell = ((ui.available_width() - 4.0) / 7.0).floor().min(40.0);
    let mut open_day: Option<u32> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for d in ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"] {
            let (r, _) = ui.allocate_exact_size(vec2(cell, 16.0), Sense::hover());
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, d, mac::font(10.5), p.secondary);
        }
    });
    let n = days_in(year, month);
    let rows = (first + n + 6) / 7;
    ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
    for r in 0..rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for c in 0..7 {
                let day = r * 7 + c + 1;
                let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell * 0.85), Sense::click());
                if day <= first || day > first + n {
                    continue;
                }
                let d = day - first;
                let is_today = today.year() == year && today.month() == month && today.day() == d;
                let has = by_day.contains_key(&d);
                if is_today {
                    ui.painter().circle_filled(rect.center(), cell * 0.36, p.accent);
                } else if resp.hovered() {
                    ui.painter().circle_filled(rect.center(), cell * 0.36, p.hover);
                }
                let col = if is_today { p.on_accent } else { p.label };
                ui.painter().text(rect.center() - vec2(0.0, 1.0), egui::Align2::CENTER_CENTER, d.to_string(), mac::font(12.5), col);
                if has {
                    ui.painter().circle_filled(rect.center() + vec2(0.0, cell * 0.28), 2.0, if is_today { Color32::WHITE } else { p.accent });
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    open_day = Some(d);
                }
            }
        });
    }
    ui.add_space(8.0);
    let picked = open_day.or(app.cal_day.filter(|d| *d <= n));
    if let Some(d) = open_day {
        app.cal_day = Some(d);
    }
    let mut go = None;
    if let Some(d) = picked {
        ui.label(RichText::new(format!("{d}. {} {year}", MONTHS[month as usize - 1])).font(mac::semibold(12.5)).color(p.secondary));
        ui.add_space(2.0);
        for (id, title) in by_day.get(&d).cloned().unwrap_or_default() {
            let r = ui.add(egui::Label::new(RichText::new(title).font(mac::font(13.0)).color(p.accent)).truncate().sense(Sense::click()));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                go = Some(id);
            }
        }
        if mac::push_button(ui, "Tagesnotiz öffnen oder anlegen", mac::ButtonKind::Normal).clicked() {
            app.open_day_note(year, month, d);
        }
    }
    if let Some(id) = go {
        app.go_page_id(id);
    }
}

/// Titles that a text points at with [[page links]].
pub fn link_targets(text: &str) -> Vec<String> {
    crate::richtext::link_ranges(text).into_iter().filter_map(|(_, _, t)| t.strip_prefix("page:").map(|s| s.trim().to_string())).collect()
}

pub fn links_pane(app: &mut App, ui: &mut egui::Ui) {
    let p = mac::pal();
    let Some(cur) = app.cur_page() else { return };
    let (cur_id, cur_title) = (cur.id, page_title(cur));
    let outgoing: Vec<String> = {
        let mut v = link_targets(&cur.all_text());
        v.dedup();
        v
    };
    // Where a title lives: (page, title) for every open page.
    let mut titles: HashMap<String, u64> = HashMap::new();
    let mut backlinks: Vec<(u64, String)> = vec![];
    let mut counts: Vec<(u64, String, usize)> = vec![];
    for nb in &app.lib.notebooks {
        for sec in nb.sections.iter().filter(|s| !app.is_locked(s.id)) {
            for page in &sec.pages {
                titles.insert(page.title.to_lowercase(), page.id);
                let targets = link_targets(&page.all_text());
                if page.id != cur_id && targets.iter().any(|t| t.eq_ignore_ascii_case(&cur_title)) {
                    backlinks.push((page.id, page_title(page)));
                }
                counts.push((page.id, page_title(page), targets.len()));
            }
        }
    }
    let mut go = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.label(RichText::new("Verweist auf").font(mac::semibold(12.5)).color(p.secondary));
        if outgoing.is_empty() {
            ui.label(RichText::new("Keine [[Seitenlinks]] auf dieser Seite.").font(mac::font(12.0)).color(p.tertiary));
        }
        for t in &outgoing {
            let found = titles.get(&t.to_lowercase()).copied();
            let col = if found.is_some() { p.accent } else { p.destructive };
            let r = ui.add(egui::Label::new(RichText::new(if found.is_some() { t.clone() } else { format!("{t} (gibt es nicht)") }).font(mac::font(13.0)).color(col)).truncate().sense(Sense::click()));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                go = found;
            }
        }
        ui.add_space(12.0);
        ui.label(RichText::new("Verlinkt von").font(mac::semibold(12.5)).color(p.secondary));
        if backlinks.is_empty() {
            ui.label(RichText::new("Keine andere Seite verweist hierher.").font(mac::font(12.0)).color(p.tertiary));
        }
        for (id, t) in &backlinks {
            let r = ui.add(egui::Label::new(RichText::new(t).font(mac::font(13.0)).color(p.accent)).truncate().sense(Sense::click()));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                go = Some(*id);
            }
        }
        counts.sort_by(|a, b| b.2.cmp(&a.2));
        if counts.iter().any(|c| c.2 > 0) {
            ui.add_space(12.0);
            ui.label(RichText::new("Seiten mit den meisten Links").font(mac::semibold(12.5)).color(p.secondary));
        }
        for (id, t, n) in counts.iter().filter(|c| c.2 > 0).take(8) {
            let r = ui.add(egui::Label::new(RichText::new(format!("{t}  ·  {n}")).font(mac::font(13.0)).color(p.label)).truncate().sense(Sense::click()));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                go = Some(*id);
            }
        }
        let _ = Id::new("links_pane");
    });
    if let Some(id) = go {
        app.go_page_id(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn month_lengths_and_links() {
        assert_eq!(days_in(2026, 2), 28);
        assert_eq!(days_in(2028, 2), 29);
        assert_eq!(days_in(2026, 12), 31);
        assert_eq!(link_targets("siehe [[Plan A]] und [[Plan B]], https://x.de"), vec!["Plan A", "Plan B"]);
    }
}
