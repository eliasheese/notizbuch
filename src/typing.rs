//! Kleine Helfer beim Schreiben: Kürzel für Aufgaben, typografische Zeichen, Wortzähler.

use crate::model::*;

/// `[ ] `, `[] ` oder `[x] ` am Zeilenanfang, direkt nach dem Leerzeichen: Länge und „erledigt“.
pub fn todo_marker(text: &str, cursor: usize) -> Option<(usize, bool)> {
    [("[ ] ", false), ("[] ", false), ("[x] ", true)].into_iter().find(|(m, _)| text.starts_with(m) && cursor == m.len()).map(|(m, done)| (m.len(), done))
}

/// Was aus dem gerade getippten Zeichen vor `cursor` wird: Bereich (in Zeichen) und Ersatz.
pub fn replacement(text: &str, cursor: usize) -> Option<(usize, usize, &'static str)> {
    let c: Vec<char> = text.chars().take(cursor).collect();
    if c.len() != cursor || cursor == 0 {
        return None;
    }
    let at = |back: usize| cursor.checked_sub(back).map(|i| c[i]);
    let prev = at(2);
    let opening = prev.map_or(true, |p| p.is_whitespace() || "([{–—/„‚".contains(p));
    let one = |s| Some((cursor - 1, cursor, s));
    let two = |s| Some((cursor - 2, cursor, s));
    match c[cursor - 1] {
        '"' => one(if opening { "„" } else { "“" }),
        '\'' => {
            let open = c.iter().filter(|x| **x == '‚').count() > c.iter().filter(|x| **x == '‘').count();
            one(if opening { "‚" } else if open { "‘" } else { "’" })
        }
        '>' => match prev {
            Some('←') => two("↔"),
            Some('-') if at(3) != Some('-') => two("→"),
            Some('=') if !matches!(at(3), Some('<' | '>' | '=' | '!')) => two("⇒"),
            _ => None,
        },
        '-' if prev == Some('<') && at(3) != Some('<') => two("←"),
        // „Wort - Wort“: ein Bindestrich zwischen Leerzeichen ist ein Gedankenstrich.
        ' ' if prev == Some('-') && at(3) == Some(' ') && c[..cursor - 3].iter().any(|x| !x.is_whitespace()) => Some((cursor - 2, cursor - 1, "–")),
        _ => None,
    }
}

/// Ein eigenes Kürzel, das gerade mit Leerzeichen oder Satzzeichen abgeschlossen wurde.
/// Groß begonnen getippt, wird auch der Ersatz groß begonnen.
pub fn shortcut(text: &str, cursor: usize, list: &[(String, String)]) -> Option<(usize, usize, String)> {
    let c: Vec<char> = text.chars().take(cursor).collect();
    if c.len() != cursor || cursor < 2 || !(c[cursor - 1] == ' ' || ".,;:!?)".contains(c[cursor - 1])) {
        return None;
    }
    let end = cursor - 1;
    let start = c[..end].iter().rposition(|x| x.is_whitespace() || "([{„‚".contains(*x)).map_or(0, |i| i + 1);
    let word: String = c[start..end].iter().collect();
    let upper = |s: &str| {
        let mut it = s.chars();
        it.next().map_or(String::new(), |f| f.to_uppercase().chain(it).collect())
    };
    list.iter()
        .find_map(|(from, to)| {
            if *from == word {
                Some(to.clone())
            } else {
                (upper(from) == word).then(|| upper(to))
            }
        })
        .map(|to| (start, end, to))
}

/// Die Werte für `{{datum}}` und Co. in einer Vorlage.
pub fn placeholders(now: chrono::NaiveDateTime, title: &str) -> Vec<(&'static str, String)> {
    use chrono::Datelike;
    let mut v = vec![
        ("{{datum}}", now.format("%d.%m.%Y").to_string()),
        ("{{uhrzeit}}", now.format("%H:%M").to_string()),
        ("{{wochentag}}", crate::app::WEEKDAYS[now.weekday().num_days_from_monday() as usize].to_string()),
        ("{{kw}}", now.iso_week().week().to_string()),
        ("{{jahr}}", now.year().to_string()),
    ];
    // Eine neue leere Seite hat noch keinen Titel; dann bleibt der Platzhalter stehen.
    if !title.is_empty() {
        v.push(("{{titel}}", title.to_string()));
    }
    v
}

/// Setzt die Werte in Text und Tabellen der Seite ein; die Formatierung bleibt.
pub fn fill_placeholders(page: &mut Page, values: &[(&str, String)]) {
    for c in &mut page.items {
        match &mut c.body {
            Body::Text { paras } => {
                for p in paras {
                    for (name, value) in values {
                        while let Some(at) = p.text.find(name) {
                            let start = p.text[..at].chars().count();
                            let end = start + name.chars().count();
                            replace(p, end, (start, end, value));
                        }
                    }
                }
            }
            Body::Table { cells, .. } => {
                for cell in cells.iter_mut().flatten() {
                    for (name, value) in values {
                        *cell = cell.replace(name, value);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Ersetzt im Absatz und gibt die neue Schreibmarke zurück.
pub fn replace(p: &mut Paragraph, cursor: usize, (start, end, with): (usize, usize, &str)) -> usize {
    p.normalize();
    let fmt = p.fmt[start];
    let n = with.chars().count();
    p.text.replace_range(char_to_byte(&p.text, start)..char_to_byte(&p.text, end), with);
    p.fmt.splice(start..end, std::iter::repeat(fmt).take(n));
    cursor - (end - start) + n
}

#[derive(Default, PartialEq, Debug)]
pub struct Counts {
    pub words: usize,
    pub chars: usize,
    pub chars_without_space: usize,
}

impl Counts {
    /// Bei 200 Wörtern je Minute, aufgerundet.
    pub fn minutes(&self) -> usize {
        (self.words + 199) / 200
    }
}

/// Zählt den geschriebenen Text der Seite (Notizfelder und Tabellen).
pub fn count(page: &Page) -> Counts {
    let mut n = Counts::default();
    for c in page.items.iter().filter(|c| matches!(c.body, Body::Text { .. } | Body::Table { .. })) {
        let t = c.plain_text(&page.maths);
        n.words += t.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count();
        n.chars += t.chars().filter(|c| !matches!(c, '\n' | '\t')).count();
        n.chars_without_space += t.chars().filter(|c| !c.is_whitespace()).count();
    }
    n
}

/// Eine Umwandlung beim Tippen („# “ zur Überschrift usw.): Rücktaste direkt danach stellt den Text wieder her.
#[derive(Clone, Debug)]
pub struct Conv {
    pub cid: u64,
    pub para: usize,
    pub before: Paragraph,
    pub after: Paragraph,
    pub at_before: usize,
    pub at_after: usize,
}

/// „# “, „## “, „> “ und „``` “ am Zeilenanfang: Länge des Zeichens und Vorlage.
pub fn heading_marker(text: &str, cursor: usize) -> Option<(usize, ParaStyle)> {
    [("# ", ParaStyle::H1), ("## ", ParaStyle::H2), ("### ", ParaStyle::H3), ("> ", ParaStyle::Quote), ("``` ", ParaStyle::Code)]
        .into_iter()
        .find(|(m, _)| text.starts_with(m) && cursor == m.chars().count())
        .map(|(m, s)| (m.chars().count(), s))
}

/// Ein gerade geschlossenes `**fett**`, `*kursiv*`, `~~durch~~` oder `` `Code` ``.
#[derive(PartialEq, Debug)]
pub struct Inline {
    pub start: usize,
    /// Ende des schließenden Zeichens = Schreibmarke.
    pub end: usize,
    pub marker: &'static str,
}

pub fn inline_marker(text: &str, cursor: usize) -> Option<Inline> {
    let head: Vec<char> = text.chars().take(cursor).collect();
    for marker in ["**", "~~", "`", "*"] {
        let m: Vec<char> = marker.chars().collect();
        let n = m.len();
        if head.len() < 2 * n + 1 || head[head.len() - n..] != m[..] {
            continue;
        }
        let close = head.len() - n;
        // Inhalt darf nicht mit Leerzeichen enden.
        if head[close - 1] == ' ' || head[close - 1] == m[0] {
            continue;
        }
        let Some(start) = (0..close - n).rev().find(|&i| head[i..i + n] == m[..]) else { continue };
        let inner = start + n;
        // Vor dem Anfang steht nichts oder ein Leerzeichen bzw. eine Klammer: „2*3*4“ bleibt Rechnung.
        let free = start == 0 || " („\"".contains(head[start - 1]);
        if free && head[inner] != ' ' && head[inner] != m[0] {
            return Some(Inline { start, end: cursor, marker });
        }
    }
    None
}

impl Inline {
    /// Entfernt die Zeichen und formatiert dazwischen; gibt die neue Schreibmarke zurück.
    pub fn apply(&self, para: &mut Paragraph) -> usize {
        let n = self.marker.len();
        let (from, to) = (self.start, self.end - 2 * n);
        for at in [self.end - n, self.start] {
            let (a, b) = (char_to_byte(&para.text, at), char_to_byte(&para.text, at + n));
            para.text.replace_range(a..b, "");
            para.fmt.drain(at..at + n);
        }
        para.format_range(from, to, |f| match self.marker {
            "**" => f.bold = true,
            "~~" => f.strike = true,
            "`" => f.mono = true,
            _ => f.italic = true,
        });
        to
    }
}

/// Eine Zeile nur aus drei Strichen, auch wenn die Typografie zwei davon schon zusammengezogen hat.
pub fn is_rule(text: &str) -> bool {
    matches!(text, "---" | "–-" | "-–" | "—-" | "—")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tippt `s` Zeichen für Zeichen.
    fn typed(s: &str) -> String {
        let mut p = Paragraph::new("");
        let mut cur = 0;
        for ch in s.chars() {
            p.insert_text(cur, &ch.to_string());
            cur += 1;
            if let Some(r) = replacement(&p.text, cur) {
                cur = replace(&mut p, cur, r);
            }
            assert_eq!(p.fmt.len(), p.char_len());
        }
        assert_eq!(cur, p.char_len());
        p.text
    }

    #[test]
    fn typography() {
        assert_eq!(typed("\"Hallo\" sagte er"), "„Hallo“ sagte er");
        assert_eq!(typed("(\"a\")"), "(„a“)");
        assert_eq!(typed("'a' geht's"), "‚a‘ geht’s");
        assert_eq!(typed("a -> b <- c <-> d => e"), "a → b ← c ↔ d ⇒ e");
        assert_eq!(typed("eins - zwei"), "eins – zwei");
        // Nichts anfassen, was Code oder eine Liste sein kann.
        assert_eq!(typed("<= >= --> !=> x-1 "), "<= >= --> !=> x-1 ");
        assert_eq!(typed("- Punkt"), "- Punkt");
    }

    #[test]
    fn three_dashes_make_a_rule() {
        assert!(is_rule(&typed("---")));
        assert!(!is_rule(&typed("--")) && !is_rule("a---"));
    }

    #[test]
    fn markdown_while_typing() {
        assert_eq!(heading_marker("## ", 3), Some((3, ParaStyle::H2)));
        assert_eq!(heading_marker("# Text", 6), None);
        let mut p = Paragraph::new("ein **fettes** Wort");
        let m = inline_marker(&p.text, 14).unwrap();
        assert_eq!(m.apply(&mut p), 10);
        assert_eq!(p.text, "ein fettes Wort");
        assert!(p.fmt[4].bold && p.fmt[9].bold && !p.fmt[3].bold && !p.fmt[10].bold);
        for plain in ["2*3*", "**fett*", "a * b *", "* Punkt*"] {
            assert_eq!(inline_marker(plain, plain.chars().count()), None, "{plain}");
        }
        assert_eq!(inline_marker("`x`", 3).map(|m| m.marker), Some("`"));
    }

    #[test]
    fn todo_shortcut() {
        assert_eq!(todo_marker("[ ] ", 4), Some((4, false)));
        assert_eq!(todo_marker("[] Milch", 3), Some((3, false)));
        assert_eq!(todo_marker("[x] ", 4), Some((4, true)));
        assert_eq!(todo_marker("[ ] Milch", 9), None);
        assert_eq!(todo_marker("a [] ", 5), None);
    }

    #[test]
    fn counting() {
        let mut page = Page::new(1, "Titel zählt nicht");
        page.items.push(Container { id: 2, x: 0.0, y: 0.0, w: 10.0, body: Body::Text { paras: vec![Paragraph::new("Ein Satz – kurz."), Paragraph::new("Noch eins")] } });
        assert_eq!(count(&page), Counts { words: 5, chars: 25, chars_without_space: 21 });
        assert_eq!(count(&page).minutes(), 1);
        assert_eq!(Counts::default().minutes(), 0);
    }
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;

    #[test]
    fn own_abbreviations_expand_after_a_separator() {
        let list = vec![("mfg".to_string(), "Mit freundlichen Grüßen".to_string()), ("zb".to_string(), "zum Beispiel".to_string())];
        assert_eq!(shortcut("mfg ", 4, &list), Some((0, 3, "Mit freundlichen Grüßen".into())));
        assert_eq!(shortcut("Zb,", 3, &list), Some((0, 2, "Zum Beispiel".into())));
        assert_eq!(shortcut("(zb)", 4, &list), Some((1, 3, "zum Beispiel".into())));
        assert_eq!(shortcut("azb ", 4, &list), None);
        assert_eq!(shortcut("zb", 2, &list), None);
    }
}

#[cfg(test)]
mod placeholder_tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_in() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 18).unwrap().and_hms_opt(9, 5, 0).unwrap();
        let mut page = Page::new(1, "");
        page.items.push(Container { id: 2, x: 0.0, y: 0.0, w: 10.0, body: Body::Text { paras: vec![Paragraph::new("{{wochentag}}, {{datum}} um {{uhrzeit}} (KW {{kw}}) {{titel}} ä{{jahr}}")] } });
        fill_placeholders(&mut page, &placeholders(now, ""));
        let Body::Text { paras } = &page.items[0].body else { panic!() };
        assert_eq!(paras[0].text, "Freitag, 18.12.2026 um 09:05 (KW 51) {{titel}} ä2026");
        assert!(paras[0].fmt.len() <= paras[0].char_len());
    }
}
