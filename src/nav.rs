//! Zurück und Vor zwischen den besuchten Seiten.

#[derive(Default)]
pub struct History {
    pages: Vec<u64>,
    pos: usize,
}

impl History {
    /// Merkt die gerade gezeigte Seite. Wer nach „Zurück“ woanders hingeht, verliert das „Vor“.
    pub fn visit(&mut self, id: u64) {
        if self.pages.get(self.pos) == Some(&id) {
            return;
        }
        self.pages.truncate(self.pos + 1);
        self.pages.push(id);
        if self.pages.len() > 100 {
            self.pages.remove(0);
        }
        self.pos = self.pages.len() - 1;
    }

    fn find(&self, back: bool, exists: impl Fn(u64) -> bool) -> Option<usize> {
        let here = self.pages.get(self.pos).copied();
        let ok = |i: &usize| Some(self.pages[*i]) != here && exists(self.pages[*i]);
        if back {
            (0..self.pos).rev().find(ok)
        } else {
            (self.pos + 1..self.pages.len()).find(ok)
        }
    }

    pub fn can(&self, back: bool, exists: impl Fn(u64) -> bool) -> bool {
        self.find(back, exists).is_some()
    }

    /// Die nächste noch vorhandene Seite in dieser Richtung; gelöschte und gesperrte werden übersprungen.
    pub fn step(&mut self, back: bool, exists: impl Fn(u64) -> bool) -> Option<u64> {
        self.pos = self.find(back, exists)?;
        Some(self.pages[self.pos])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_and_forward() {
        let all = |_| true;
        let mut h = History::default();
        for id in [1, 2, 2, 3] {
            h.visit(id);
        }
        assert_eq!(h.step(true, all), Some(2));
        assert_eq!(h.step(true, all), Some(1));
        assert_eq!(h.step(true, all), None);
        assert_eq!(h.step(false, all), Some(2));
        h.visit(4);
        assert!(!h.can(false, all));
        // Seite 2 ist gelöscht.
        assert_eq!(h.step(true, |id| id != 2), Some(1));
        assert_eq!(h.step(false, |id| id != 2), Some(4));
    }
}
