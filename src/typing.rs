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
