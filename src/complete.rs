//! Vorschläge beim Tippen: „[[“ bietet Seiten an, „/“ die Dinge zum Einfügen.

use eframe::egui::{self, pos2, vec2, Id, Rect, Sense};

use crate::app::App;
use crate::commands::Cmd;
use crate::model::{char_to_byte, ListKind, ParaStyle, Paragraph, Tag};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Page,
    Slash,
}

/// Was an der Schreibmarke gerade getippt wird: Anfang (Zeichen), Suchwort, Art.
pub fn trigger(text: &str, cursor: usize) -> Option<(usize, String, Kind)> {
    let head: Vec<char> = text.chars().take(cursor).collect();
    if let Some(a) = (0..head.len().saturating_sub(1)).rev().find(|&i| head[i] == '[' && head[i + 1] == '[') {
        let query: String = head[a + 2..].iter().collect();
        if !query.contains([']', '[']) && query.chars().count() <= 60 {
            return Some((a, query, Kind::Page));
        }
    }
    // Ein „/“ am Anfang oder nach einem Leerzeichen; „und/oder“ bleibt Text.
    let a = head.iter().rposition(|c| *c == '/')?;
    let query: String = head[a + 1..].iter().collect();
    let free = a == 0 || head[a - 1] == ' ';
    (free && !query.starts_with(' ') && query.chars().count() <= 20).then_some((a, query, Kind::Slash))
}

#[derive(Clone)]
pub enum Pick {
    Page(String),
    Style(ParaStyle),
    List(ListKind),
    Task,
    Run(Cmd),
}

fn slash_items() -> Vec<(&'static str, &'static str, Pick)> {
    vec![
        ("Überschrift 1", "h1 titel", Pick::Style(ParaStyle::H1)),
        ("Überschrift 2", "h2", Pick::Style(ParaStyle::H2)),
        ("Überschrift 3", "h3", Pick::Style(ParaStyle::H3)),
        ("Zitat", "quote", Pick::Style(ParaStyle::Quote)),
        ("Code", "codeblock", Pick::Style(ParaStyle::Code)),
        ("Hinweis: Info", "box callout", Pick::Style(ParaStyle::Info)),
        ("Hinweis: Warnung", "box callout achtung", Pick::Style(ParaStyle::Warning)),
        ("Hinweis: Merke", "box callout wichtig", Pick::Style(ParaStyle::Note)),
        ("Aufzählung", "liste punkte", Pick::List(ListKind::Bullet)),
        ("Nummerierte Liste", "zahlen", Pick::List(ListKind::Number)),
        ("Aufgabe", "todo kästchen", Pick::Task),
        ("Tabelle", "table", Pick::Run(Cmd::InsertTable)),
        ("Bild …", "foto", Pick::Run(Cmd::InsertImage)),
        ("Bildschirmfoto aufnehmen …", "screenshot", Pick::Run(Cmd::Screenshot)),
        ("Formel", "mathe gleichung", Pick::Run(Cmd::InsertFormula)),
        ("Funktionsgraph", "graph plot", Pick::Run(Cmd::InsertGraph)),
        ("Trennlinie", "linie", Pick::Run(Cmd::InsertRule)),
        ("Link …", "url adresse", Pick::Run(Cmd::Link)),
        ("QR-Code", "qr code link", Pick::Run(Cmd::InsertQr)),
        ("Website einbetten", "web seite url embed", Pick::Run(Cmd::InsertWeb)),
        ("Datum", "heute", Pick::Run(Cmd::Date)),
        ("Datum: morgen", "datum", Pick::Run(Cmd::DateForm(3))),
        ("Datum: gestern", "datum", Pick::Run(Cmd::DateForm(4))),
        ("Datum: nächster Montag", "datum", Pick::Run(Cmd::DateForm(5))),
        ("Datum: Kalenderwoche", "datum kw woche", Pick::Run(Cmd::DateForm(6))),
        ("Datum: kurz", "datum", Pick::Run(Cmd::DateForm(1))),
        ("Datum: international", "datum iso", Pick::Run(Cmd::DateForm(2))),
        ("Uhrzeit", "zeit", Pick::Run(Cmd::Time)),
    ]
}

/// Angezeigter Name, Zusatz und was die Wahl bewirkt.
pub fn items(app: &App, kind: Kind, query: &str) -> Vec<(String, String, Pick)> {
    match kind {
        Kind::Page => {
            let mut out: Vec<(String, String, Pick)> =
                app.page_titles(query).into_iter().take(6).map(|(title, place)| (title.clone(), place, Pick::Page(title))).collect();
            // Verweise auf Abschnitte: „[[Abschnitt: Name]]“.
            let q = query.trim().to_lowercase();
            let q = q.strip_prefix("abschnitt:").unwrap_or(&q).trim().to_string();
            let sections = app
                .lib
                .notebooks
                .iter()
                .flat_map(|nb| nb.sections.iter().map(move |s| (nb, s)))
                .filter(|(_, s)| s.name.to_lowercase().contains(&q))
                .take(3)
                .map(|(nb, s)| (format!("Abschnitt: {}", s.name), nb.name.clone(), Pick::Page(format!("Abschnitt: {}", s.name))));
            out.extend(sections);
            out
        }
        Kind::Slash => {
            let q = query.to_lowercase();
            slash_items()
                .into_iter()
                .filter(|(name, more, _)| name.to_lowercase().starts_with(&q) || more.split(' ').any(|w| w.starts_with(&q)))
                .map(|(name, _, pick)| (name.to_string(), String::new(), pick))
                .collect()
        }
    }
}

/// Ersetzt das Getippte (`start..cursor`). Gibt die neue Schreibmarke und einen auszuführenden Befehl zurück.
pub fn apply(para: &mut Paragraph, start: usize, cursor: usize, pick: &Pick) -> (usize, Option<Cmd>) {
    para.normalize();
    let (a, b) = (char_to_byte(&para.text, start), char_to_byte(&para.text, cursor));
    para.text.replace_range(a..b, "");
    para.fmt.drain(start..cursor.min(para.fmt.len()));
    match pick {
        Pick::Page(title) => {
            let link = format!("[[{title}]]");
            para.insert_text(start, &link);
            return (start + link.chars().count(), None);
        }
        Pick::Style(s) => para.style = *s,
        Pick::List(l) => para.list = *l,
        Pick::Task => {
            para.list = ListKind::None;
            if para.tags.is_empty() {
                para.tags.push(Tag { kind: 0, done: false, due: None });
            }
        }
        Pick::Run(c) => return (start, Some(c.clone())),
    }
    (start, None)
}

/// Die offene Vorschlagsliste.
pub struct Open {
    pub key: (u64, usize),
    pub start: usize,
    pub cursor: usize,
    pub kind: Kind,
    pub query: String,
    pub pick: usize,
    /// Mit Return oder Tab gewählt; wird beim Absatz selbst ausgeführt.
    pub accept: bool,
    /// Mit Esc geschlossen: an dieser Stelle nicht wieder öffnen.
    pub dismissed: bool,
    /// Die Maus stand zuletzt über der Liste (ein Klick nimmt dem Text den Fokus).
    pub hovered: bool,
}

/// Zeichnet die Liste unter der Schreibmarke; gibt den angeklickten Eintrag zurück.
pub fn popup(ctx: &egui::Context, open: &mut Open, at: egui::Pos2, list: &[(String, String, Pick)]) -> Option<usize> {
    let p = crate::mac::pal();
    let mut clicked = None;
    let below = at.y + 30.0 * list.len() as f32 + 16.0 < ctx.screen_rect().bottom();
    let pivot = if below { egui::Align2::LEFT_TOP } else { egui::Align2::LEFT_BOTTOM };
    let pos = if below { at } else { pos2(at.x, at.y - 22.0) };
    let area = egui::Area::new(Id::new("suggest")).order(egui::Order::Foreground).pivot(pivot).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(260.0);
            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
            for (i, (name, more, _)) in list.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(vec2(260.0, 26.0), Sense::click());
                if resp.hovered() {
                    open.pick = i;
                }
                let on = i == open.pick;
                if on {
                    ui.painter().rect_filled(rect, 6.0, p.accent);
                }
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, rect.max));
                let used = clip.text(rect.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, name, crate::mac::font(13.0), if on { p.on_accent } else { p.label });
                if !more.is_empty() {
                    clip.text(pos2(used.right() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, more, crate::mac::font(10.5), if on { p.on_accent } else { p.secondary });
                }
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
        });
    });
    open.hovered = area.response.contains_pointer();
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_being_typed() {
        assert_eq!(trigger("Siehe [[Pro", 11), Some((6, "Pro".into(), Kind::Page)));
        assert_eq!(trigger("[[Fertig]] und", 14), None);
        assert_eq!(trigger("/tab", 4), Some((0, "tab".into(), Kind::Slash)));
        assert_eq!(trigger("Text /", 6), Some((5, String::new(), Kind::Slash)));
        assert_eq!(trigger("und/oder", 8), None);
        assert_eq!(trigger("a / b", 5), None);
    }

    #[test]
    fn choosing_replaces_the_typed_part() {
        let mut p = Paragraph::new("Siehe [[Pro bitte");
        let (cursor, cmd) = apply(&mut p, 6, 11, &Pick::Page("Projekt".into()));
        assert_eq!((p.text.as_str(), cursor, cmd.is_some()), ("Siehe [[Projekt]] bitte", 17, false));
        let mut p = Paragraph::new("/h1");
        apply(&mut p, 0, 3, &Pick::Style(ParaStyle::H1));
        assert_eq!((p.text.as_str(), p.style, p.fmt.len()), ("", ParaStyle::H1, 0));
    }
}
