//! Treffer auf der Seite anspringen und Suchen und Ersetzen.

use crate::app::{App, FocusReq, Scope};
use crate::model::*;
use crate::richtext::find_ranges;
use eframe::egui::{self, text::CCursor, text::CCursorRange, Id};

/// Wo in einem Notizfeld ein Treffer steht.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Para(usize),
    Cell(usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spot {
    pub cid: u64,
    pub place: Place,
    /// Zeichenbereich im Absatz oder in der Zelle.
    pub a: usize,
    pub b: usize,
}

/// Alle Treffer in Text und Tabellen der Seite, von oben nach unten. Titel und Formeln bleiben außen vor.
pub fn spots(page: &Page, needle: &str) -> Vec<Spot> {
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut out = vec![];
    for c in items {
        let mut add = |place, text: &str| out.extend(find_ranges(text, needle).into_iter().map(|(a, b)| Spot { cid: c.id, place, a, b }));
        match &c.body {
            Body::Text { paras } => paras.iter().enumerate().for_each(|(i, p)| add(Place::Para(i), &p.text)),
            Body::Table { cells, .. } => {
                for (r, row) in cells.iter().enumerate() {
                    row.iter().enumerate().for_each(|(k, t)| add(Place::Cell(r, k), t));
                }
            }
            _ => {}
        }
    }
    out
}

/// Ersetzt einen Treffer; die Formatierung des ersten Zeichens gilt für den Ersatz.
pub fn replace_at(page: &mut Page, s: Spot, with: &str, pattern: &str) {
    let Some(c) = page.items.iter_mut().find(|c| c.id == s.cid) else { return };
    match (&mut c.body, s.place) {
        (Body::Text { paras }, Place::Para(i)) => {
            if let Some(p) = paras.get_mut(i).filter(|p| s.a < s.b && s.b <= p.char_len()) {
                p.normalize();
                let fmt = p.fmt[s.a];
                let with = &crate::richtext::expand_replacement(&p.text[char_to_byte(&p.text, s.a)..char_to_byte(&p.text, s.b)], pattern, with);
                p.text.replace_range(char_to_byte(&p.text, s.a)..char_to_byte(&p.text, s.b), with);
                p.fmt.splice(s.a..s.b, std::iter::repeat(fmt).take(with.chars().count()));
            }
        }
        (Body::Table { cells, .. }, Place::Cell(r, k)) => {
            if let Some(t) = cells.get_mut(r).and_then(|row| row.get_mut(k)) {
                if s.b <= t.chars().count() {
                    let with = &crate::richtext::expand_replacement(&t[char_to_byte(t, s.a)..char_to_byte(t, s.b)], pattern, with);
                    t.replace_range(char_to_byte(t, s.a)..char_to_byte(t, s.b), with);
                }
            }
        }
        _ => {}
    }
}

pub fn replace_all(page: &mut Page, needle: &str, with: &str) -> usize {
    let all = spots(page, needle);
    // Von hinten, damit die vorderen Positionen gültig bleiben.
    for s in all.iter().rev() {
        replace_at(page, *s, with, needle);
    }
    all.len()
}

impl App {
    /// Die Seiten des Suchbereichs; gesperrte Abschnitte gehören nie dazu.
    pub fn pages_in(&self, scope: Scope) -> Vec<(usize, usize, usize)> {
        let mut out = vec![];
        for (n, nb) in self.lib.notebooks.iter().enumerate() {
            if scope != Scope::All && n != self.nb {
                continue;
            }
            for (s, sec) in nb.sections.iter().enumerate() {
                if (matches!(scope, Scope::Section | Scope::Page) && s != self.sec) || self.is_locked(sec.id) {
                    continue;
                }
                out.extend((0..sec.pages.len()).filter(|p| scope != Scope::Page || *p == self.page).map(|p| (n, s, p)));
            }
        }
        out
    }

    /// Treffer und Seiten, die „Alle ersetzen“ betrifft.
    pub fn count_matches(&self) -> (usize, usize) {
        self.pages_in(self.search_scope).iter().fold((0, 0), |(hits, pages), &(n, s, p)| {
            let k = spots(&self.lib.notebooks[n].sections[s].pages[p], &self.search).len();
            (hits + k, pages + (k > 0) as usize)
        })
    }

    pub fn replace_everywhere(&mut self) {
        let (needle, with) = (self.search.clone(), self.replacement.clone());
        let here = self.cur_page().map(|p| p.id);
        let mut total = 0;
        for (n, s, p) in self.pages_in(self.search_scope) {
            if spots(&self.lib.notebooks[n].sections[s].pages[p], &needle).is_empty() {
                continue;
            }
            let before = self.lib.notebooks[n].sections[s].pages[p].clone();
            // So lässt sich jede geänderte Seite über die Seitenversionen zurückholen.
            self.keep_version(&before, true);
            let page = &mut self.lib.notebooks[n].sections[s].pages[p];
            total += replace_all(page, &needle, &with);
            if Some(page.id) != here {
                page.modified = now_secs();
            }
        }
        self.status = format!("{total} Treffer ersetzt");
    }

    /// Markiert den nächsten (oder vorigen) Treffer auf der Seite und rollt dorthin.
    pub fn step_hit(&mut self, ctx: &egui::Context, back: bool) {
        let Some(page) = self.cur_page() else { return };
        let all = spots(page, &self.search);
        let at = self.spot.filter(|(p, _)| *p == page.id).and_then(|(_, s)| all.iter().position(|x| *x == s));
        let n = all.len().max(1);
        let i = match at {
            Some(i) if back => (i + n - 1) % n,
            Some(i) => (i + 1) % n,
            None if back => n - 1,
            None => 0,
        };
        self.show_hit(ctx, i);
    }

    fn show_hit(&mut self, ctx: &egui::Context, i: usize) {
        let Some(page) = self.cur_page() else { return };
        let all = spots(page, &self.search);
        if all.is_empty() {
            self.spot = None;
            self.status = "Kein Treffer auf dieser Seite".into();
            return;
        }
        let (pid, n) = (page.id, all.len());
        let s = all[i % n];
        self.spot = Some((pid, s));
        self.status = format!("Treffer {} von {n}", i % n + 1);
        let id = match s.place {
            Place::Para(k) => Id::new(("para", s.cid, k)),
            Place::Cell(r, k) => Id::new(("cell", s.cid, r, k)),
        };
        let mut st = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(s.a), CCursor::new(s.b))));
        st.store(ctx, id);
        match s.place {
            Place::Para(k) => self.want_focus = Some(FocusReq { cid: s.cid, para: k, cursor: None }),
            Place::Cell(r, k) => self.want_cell = Some((s.cid, r, k)),
        }
        self.scroll_to_focus = true;
        ctx.request_repaint();
    }

    /// Ersetzt den gerade markierten Treffer und geht zum nächsten.
    pub fn replace_current(&mut self, ctx: &egui::Context) {
        let (current, needle, with) = (self.spot, self.search.clone(), self.replacement.clone());
        let Some(page) = self.cur_page_mut() else { return };
        let at = current.filter(|(p, _)| *p == page.id).and_then(|(_, s)| spots(page, &needle).iter().position(|x| *x == s).map(|i| (i, s)));
        match at {
            Some((i, s)) => {
                replace_at(page, s, &with, &needle);
                self.spot = None;
                // Steckt der Suchbegriff im Ersatz, wird er nicht gleich wieder ausgewählt.
                self.show_hit(ctx, i + find_ranges(&with, &needle).len());
            }
            None => self.step_hit(ctx, false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Page {
        let mut p = Page::new(1, "Haus");
        p.items.push(Container { id: 2, x: 0.0, y: 50.0, w: 10.0, body: Body::Table { cells: vec![vec!["Haus".into(), "x".into()]], widths: vec![1.0, 1.0], borders: true, style: Default::default() } });
        let mut para = Paragraph::new("Das Haus, das haus");
        para.format_range(4, 8, |f| f.bold = true);
        p.items.push(Container { id: 3, x: 0.0, y: 10.0, w: 10.0, body: Body::Text { paras: vec![para] } });
        p
    }

    #[test]
    fn finds_in_reading_order() {
        let s = spots(&page(), "haus");
        assert_eq!(s.iter().map(|s| (s.cid, s.a)).collect::<Vec<_>>(), [(3, 4), (3, 14), (2, 0)]);
    }

    #[test]
    fn replaces_and_keeps_format() {
        let mut p = page();
        assert_eq!(replace_all(&mut p, "haus", "Gebäude"), 3);
        let Body::Text { paras } = &p.items[1].body else { panic!() };
        assert_eq!(paras[0].text, "Das Gebäude, das Gebäude");
        assert_eq!(paras[0].fmt.len(), paras[0].char_len());
        assert!(paras[0].fmt[4..11].iter().all(|f| f.bold) && !paras[0].fmt[11].bold);
        let Body::Table { cells, .. } = &p.items[0].body else { panic!() };
        assert_eq!(cells[0][0], "Gebäude");
        assert_eq!(p.title, "Haus");
    }

    #[test]
    fn case_and_regex() {
        use crate::richtext::set_search_mode;
        // Die Schalter gelten für den ganzen Prozess; Tests laufen parallel, darum alles in einem Test.
        set_search_mode(true, false);
        assert_eq!(spots(&page(), "haus").len(), 1);
        set_search_mode(false, true);
        assert_eq!(spots(&page(), "h.us\\b").len(), 3);
        assert!(crate::richtext::pattern_ok("a+") && !crate::richtext::pattern_ok("(a"));
        assert!(spots(&page(), "(a").is_empty());
        let mut p = page();
        assert_eq!(replace_all(&mut p, "(h)aus", "$1ütte"), 3);
        let Body::Text { paras } = &p.items[1].body else { panic!() };
        assert_eq!(paras[0].text, "Das Hütte, das hütte");
        set_search_mode(false, false);
    }
}
