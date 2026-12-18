//! Ordnen: Verschieben und Löschen rückgängig machen, duplizieren, archivieren.

use crate::app::App;
use crate::model::*;

/// Which list ⌘C/⌘X/⌘V act on.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ListFocus {
    #[default]
    None,
    Page,
    Section,
}

/// Cut things stay where they are until pasted.
#[derive(Clone, Debug)]
pub enum ListClip {
    CopyPage(Box<Page>),
    CutPage(u64),
    CopySection(Box<Section>),
    CutSection(u64),
}

/// Wo alles lag, bevor etwas verschoben oder gelöscht wurde. Enthält keine Inhalte, nur Nummern.
#[derive(Clone, PartialEq, Debug)]
pub struct Arrangement {
    notebooks: Vec<NotebookSpot>,
}

#[derive(Clone, PartialEq, Debug)]
struct NotebookSpot {
    id: u64,
    name: String,
    color: usize,
    sections: Vec<SectionSpot>,
}

#[derive(Clone, PartialEq, Debug)]
struct SectionSpot {
    id: u64,
    /// Nummer und Ebene der Seiten.
    pages: Vec<(u64, u8)>,
}

pub struct Undo {
    before: Arrangement,
    /// Stand der Textänderungen zu diesem Zeitpunkt.
    pub seq: u64,
    what: &'static str,
}

pub fn arrangement(lib: &Library) -> Arrangement {
    Arrangement {
        notebooks: lib
            .notebooks
            .iter()
            .map(|n| NotebookSpot {
                id: n.id,
                name: n.name.clone(),
                color: n.color,
                sections: n.sections.iter().map(|s| SectionSpot { id: s.id, pages: s.pages.iter().map(|p| (p.id, p.level)).collect() }).collect(),
            })
            .collect(),
    }
}

/// Bringt die Elemente mit den genannten Nummern in diese Reihenfolge; Neues bleibt dahinter.
fn reorder<T>(list: &mut [T], ids: &[u64], id: impl Fn(&T) -> u64) {
    list.sort_by_key(|x| ids.iter().position(|i| *i == id(x)).unwrap_or(ids.len()));
}

fn section_at(lib: &Library, id: u64) -> Option<(usize, usize)> {
    lib.notebooks.iter().enumerate().find_map(|(n, nb)| nb.sections.iter().position(|s| s.id == id).map(|s| (n, s)))
}

impl App {
    /// Vor jedem Verschieben oder Löschen aufrufen.
    /// Keeps the shown page as a step for ⌘Z; for changes that commands make outside the drawing.
    pub fn push_page_undo(&mut self) {
        if let Some(p) = self.cur_page().cloned() {
            self.undo.push(p);
            self.edits += 1;
            self.redo.clear();
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
    }

    pub fn remember(&mut self, what: &'static str) {
        self.moves.push(Undo { before: arrangement(&self.lib), seq: self.edits, what });
        if self.moves.len() > 50 {
            self.moves.remove(0);
        }
    }

    /// Macht das letzte Verschieben oder Löschen rückgängig.
    pub fn undo_move(&mut self) {
        let Some(u) = self.moves.pop() else { return };
        // Nichts darf in einen gesperrten Abschnitt geraten oder aus ihm fehlen.
        let blocked = u.before.notebooks.iter().flat_map(|n| &n.sections).any(|s| {
            section_at(&self.lib, s.id).is_some() && self.is_locked(s.id) && s.pages.iter().any(|(p, _)| self.lib.find_page(*p).is_some() || self.in_trash(*p))
        });
        if blocked {
            self.status = "Entsperre den Abschnitt zuerst, dann lässt sich das rückgängig machen".into();
            self.moves.push(u);
            return;
        }
        let here = self.cur_page().map(|p| p.id);
        self.apply_arrangement(&u.before);
        self.reset_focus();
        self.clamp_nav();
        if let Some(id) = here {
            self.go_page_id(id);
        }
        self.status = format!("Rückgängig: {}", u.what);
    }

    fn in_trash(&self, page: u64) -> bool {
        self.lib.trash.iter().any(|t| match &t.what {
            Trashed::Page { page: p, .. } => p.id == page,
            Trashed::SealedPage { page: p, .. } => p.id == page,
            Trashed::Section { .. } => false,
        })
    }

    fn apply_arrangement(&mut self, a: &Arrangement) {
        // 1. Notizbücher und Abschnitte zurück an ihren Platz.
        for nb in &a.notebooks {
            if !self.lib.notebooks.iter().any(|n| n.id == nb.id) {
                self.lib.notebooks.push(Notebook { id: nb.id, name: nb.name.clone(), color: nb.color, sections: vec![], expanded: true, archived: false });
            }
        }
        for nb in &a.notebooks {
            let Some(ni) = self.lib.notebooks.iter().position(|n| n.id == nb.id) else { continue };
            for s in &nb.sections {
                let section = match section_at(&self.lib, s.id) {
                    Some((n, _)) if n == ni => continue,
                    Some((n, i)) => Some(self.lib.notebooks[n].sections.remove(i)),
                    None => {
                        let i = self.lib.trash.iter().position(|t| matches!(&t.what, Trashed::Section { section, .. } if section.id == s.id));
                        i.and_then(|i| match self.lib.trash.remove(i).what {
                            Trashed::Section { section, .. } => Some(section),
                            _ => None,
                        })
                    }
                };
                if let Some(sec) = section {
                    self.lib.notebooks[ni].sections.push(sec);
                }
            }
        }
        // 2. Seiten aus dem Papierkorb oder aus anderen Abschnitten holen.
        for s in a.notebooks.iter().flat_map(|n| &n.sections) {
            let Some(to) = section_at(&self.lib, s.id) else { continue };
            if self.is_locked(s.id) {
                continue;
            }
            for &(pid, _) in &s.pages {
                match self.lib.find_page(pid) {
                    Some(from) if (from.0, from.1) != to => {
                        self.move_page(from, to);
                    }
                    Some(_) => {}
                    None => self.page_from_trash(pid, to),
                }
            }
        }
        // 3. Reihenfolge und Ebenen.
        reorder(&mut self.lib.notebooks, &a.notebooks.iter().map(|n| n.id).collect::<Vec<_>>(), |n| n.id);
        for nb in &a.notebooks {
            let Some(n) = self.lib.notebooks.iter_mut().find(|n| n.id == nb.id) else { continue };
            reorder(&mut n.sections, &nb.sections.iter().map(|s| s.id).collect::<Vec<_>>(), |s| s.id);
            for spot in &nb.sections {
                let Some(sec) = n.sections.iter_mut().find(|s| s.id == spot.id) else { continue };
                reorder(&mut sec.pages, &spot.pages.iter().map(|p| p.0).collect::<Vec<_>>(), |p| p.id);
                for p in &mut sec.pages {
                    if let Some((_, level)) = spot.pages.iter().find(|x| x.0 == p.id) {
                        p.level = *level;
                    }
                }
            }
        }
    }

    fn page_from_trash(&mut self, pid: u64, (n, s): (usize, usize)) {
        let sid = self.lib.notebooks[n].sections[s].id;
        let found = self.lib.trash.iter().position(|t| match &t.what {
            Trashed::Page { page, .. } => page.id == pid,
            Trashed::SealedPage { page, .. } => page.id == pid,
            Trashed::Section { .. } => false,
        });
        let Some(i) = found else { return };
        let page = match &self.lib.trash[i].what {
            Trashed::Page { page, .. } => Some(page.clone()),
            Trashed::SealedPage { page, .. } => self.keys.get(&sid).and_then(|k| crate::store::open_page(k, page)),
            Trashed::Section { .. } => None,
        };
        if let Some(page) = page {
            self.lib.trash.remove(i);
            self.lib.notebooks[n].sections[s].pages.push(page);
        }
    }

    // ------------------------------------------------------------ ausschneiden, kopieren, einfügen

    /// ⌘C, ⌘X and ⌘V belong to the page or section list when it was clicked last and no text is being edited.
    pub fn list_clip_active(&self, ctx: &eframe::egui::Context) -> bool {
        self.list_focus != ListFocus::None && ctx.memory(|m| m.focused().is_none())
    }

    pub fn list_copy(&mut self) {
        match self.list_focus {
            ListFocus::Page => {
                let Some(sid) = self.cur_section().map(|s| s.id) else { return };
                if self.protected(sid) {
                    self.status = "Seiten geschützter Abschnitte lassen sich nicht kopieren".into();
                    return;
                }
                if let Some(p) = self.cur_page().cloned() {
                    self.clip = Some(ListClip::CopyPage(Box::new(p)));
                    self.status = "Seite kopiert – ⌘V fügt sie ein".into();
                }
            }
            ListFocus::Section => {
                let Some(sec) = self.cur_section().cloned() else { return };
                if self.protected(sec.id) {
                    self.status = "Geschützte Abschnitte lassen sich nicht kopieren".into();
                    return;
                }
                self.clip = Some(ListClip::CopySection(Box::new(sec)));
                self.status = "Abschnitt kopiert – ⌘V fügt ihn ein".into();
            }
            ListFocus::None => {}
        }
    }

    /// Cutting only marks; the page or section moves when it is pasted, so nothing is lost on the way.
    pub fn list_cut(&mut self) {
        match self.list_focus {
            ListFocus::Page => {
                if let Some(id) = self.cur_page().map(|p| p.id) {
                    self.clip = Some(ListClip::CutPage(id));
                    self.status = "Seite ausgeschnitten – ⌘V fügt sie an anderer Stelle ein".into();
                }
            }
            ListFocus::Section => {
                if let Some(id) = self.cur_section().map(|s| s.id) {
                    self.clip = Some(ListClip::CutSection(id));
                    self.status = "Abschnitt ausgeschnitten – ⌘V fügt ihn an anderer Stelle ein".into();
                }
            }
            ListFocus::None => {}
        }
    }

    pub fn list_paste(&mut self) {
        let Some(clip) = self.clip.clone() else {
            self.status = "Nichts zum Einsetzen: erst eine Seite oder einen Abschnitt kopieren".into();
            return;
        };
        let (n, s) = (self.nb, self.sec);
        let Some(target) = self.lib.notebooks.get(n).and_then(|nb| nb.sections.get(s)).map(|x| x.id) else { return };
        match clip {
            ListClip::CopyPage(_) | ListClip::CutPage(_) if self.protected(target) || self.is_locked(target) => {
                self.status = "In geschützte Abschnitte lässt sich nichts einsetzen".into();
            }
            ListClip::CopyPage(page) => {
                let mut copy = *page;
                copy.id = self.lib.new_id();
                for c in copy.items.iter_mut() {
                    c.id = self.lib.new_id();
                }
                copy.level = 0;
                self.remember("Seite eingesetzt");
                let at = (self.page + 1).min(self.lib.notebooks[n].sections[s].pages.len());
                self.lib.notebooks[n].sections[s].pages.insert(at, copy);
                self.go(n, s, at);
                self.status = "Seite eingesetzt".into();
            }
            ListClip::CutPage(id) => {
                let Some((pn, ps, pp)) = self.lib.find_page(id) else {
                    self.clip = None;
                    return;
                };
                if self.protected(self.lib.notebooks[pn].sections[ps].id) {
                    self.status = "Seiten geschützter Abschnitte lassen sich nur über „Verschieben nach“ bewegen".into();
                    return;
                }
                if (pn, ps) == (n, s) {
                    self.status = "Die Seite liegt schon in diesem Abschnitt".into();
                    return;
                }
                self.remember("Seite verschoben");
                if self.move_page((pn, ps, pp), (n, s)) {
                    let last = self.lib.notebooks[n].sections[s].pages.len() - 1;
                    self.go(n, s, last);
                    self.clip = None;
                    self.status = "Seite eingesetzt".into();
                } else {
                    self.moves.pop();
                }
            }
            ListClip::CopySection(sec) => {
                let mut copy = self.copy_section(*sec);
                self.remember("Abschnitt eingesetzt");
                copy.name = format!("{} (Kopie)", copy.name);
                self.lib.notebooks[n].sections.insert(s + 1, copy);
                self.go(n, s + 1, 0);
                self.status = "Abschnitt eingesetzt".into();
            }
            ListClip::CutSection(id) => {
                let Some((pn, ps)) = section_at(&self.lib, id) else {
                    self.clip = None;
                    return;
                };
                if (pn, ps) == (n, s) || pn == n {
                    self.status = "Der Abschnitt liegt schon in diesem Notizbuch".into();
                    return;
                }
                self.remember("Abschnitt verschoben");
                let sec = self.lib.notebooks[pn].sections.remove(ps);
                let at = s + 1;
                self.lib.notebooks[n].sections.insert(at, sec);
                self.go(n, at, 0);
                self.clip = None;
                self.status = "Abschnitt eingesetzt".into();
            }
        }
    }

    // ------------------------------------------------------------ duplizieren

    fn copy_section(&mut self, mut s: Section) -> Section {
        s.id = self.lib.new_id();
        for p in &mut s.pages {
            p.id = self.lib.new_id();
            for c in &mut p.items {
                c.id = self.lib.new_id();
            }
        }
        s
    }

    pub fn duplicate_section(&mut self, sid: u64) {
        let Some((n, s)) = section_at(&self.lib, sid) else { return };
        if self.protected(sid) {
            self.status = "Geschützte Abschnitte lassen sich nicht duplizieren".into();
            return;
        }
        let mut copy = self.copy_section(self.lib.notebooks[n].sections[s].clone());
        copy.name = format!("{} (Kopie)", copy.name);
        if let Some(t) = self.lib.secmeta.get(&sid).and_then(|m| m.template.clone()) {
            self.lib.secmeta.entry(copy.id).or_default().template = Some(t);
        }
        if let Some(group) = self.lib.secmeta.get(&sid).map(|m| m.group.clone()).filter(|g| !g.is_empty()) {
            self.lib.secmeta.entry(copy.id).or_default().group = group;
        }
        self.lib.notebooks[n].sections.insert(s + 1, copy);
        self.go(n, s + 1, 0);
        self.status = "Abschnitt dupliziert".into();
    }

    /// Geschützte Abschnitte bleiben beim Kopieren eines Notizbuchs weg.
    pub fn duplicate_notebook(&mut self, id: u64) {
        let Some(n) = self.lib.notebooks.iter().position(|x| x.id == id) else { return };
        let mut copy = self.lib.notebooks[n].clone();
        copy.id = self.lib.new_id();
        copy.name = format!("{} (Kopie)", copy.name);
        let all = std::mem::take(&mut copy.sections);
        let mut skipped = 0;
        for s in all {
            if self.protected(s.id) {
                skipped += 1;
                continue;
            }
            let old = s.id;
            let s = self.copy_section(s);
            if let Some(t) = self.lib.secmeta.get(&old).and_then(|m| m.template.clone()) {
                self.lib.secmeta.entry(s.id).or_default().template = Some(t);
            }
            if let Some(group) = self.lib.secmeta.get(&old).map(|m| m.group.clone()).filter(|g| !g.is_empty()) {
                self.lib.secmeta.entry(s.id).or_default().group = group;
            }
            copy.sections.push(s);
        }
        self.lib.notebooks.insert(n + 1, copy);
        self.go(n + 1, 0, 0);
        self.status = if skipped > 0 { format!("Notizbuch dupliziert, ohne {skipped} geschützte Abschnitte") } else { "Notizbuch dupliziert".into() };
    }

    // ------------------------------------------------------------ archivieren

    pub fn set_archived(&mut self, id: u64, archived: bool) {
        if archived && !self.lib.notebooks.iter().any(|n| n.id != id && !n.archived) {
            self.status = "Ein Notizbuch muss sichtbar bleiben".into();
            return;
        }
        let Some(n) = self.lib.notebooks.iter().position(|x| x.id == id) else { return };
        self.lib.notebooks[n].archived = archived;
        if archived {
            // Was offen und entsperrt war, wird beim Ausblenden gesperrt.
            let open: Vec<u64> = self.lib.notebooks[n].sections.iter().map(|s| s.id).filter(|s| self.unlocked.contains(s)).collect();
            open.into_iter().for_each(|s| self.lock_section(s));
            if self.nb == n {
                let next = self.lib.notebooks.iter().position(|x| !x.archived).unwrap_or(0);
                self.go(next, 0, 0);
            }
        }
        self.status = if archived { "Notizbuch archiviert" } else { "Notizbuch wiederhergestellt" }.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorder_keeps_new_entries_behind() {
        let mut v = [3u64, 9, 1, 2];
        reorder(&mut v, &[1, 2, 3], |x| *x);
        assert_eq!(v, [1, 2, 3, 9]);
    }

    #[test]
    fn arrangement_sees_moves() {
        let mut lib = Library::sample();
        let before = arrangement(&lib);
        lib.notebooks[0].sections.swap(0, 1);
        assert_ne!(arrangement(&lib), before);
        lib.notebooks[0].sections.swap(0, 1);
        lib.notebooks[0].sections[0].pages[0].title.push('!');
        assert_eq!(arrangement(&lib), before);
    }
}
