//! Wann geschützte Abschnitte von selbst gesperrt werden: nach Untätigkeit und nach dem Ruhezustand.

#[derive(Default)]
pub struct Idle {
    /// Uhrzeit und laufende Zeit beim letzten Bild, in Sekunden.
    last: Option<(f64, f64)>,
    /// Uhrzeit der letzten Eingabe.
    active: f64,
}

impl Idle {
    /// Einmal je Bild. `wall` ist die Uhrzeit, `run` eine Uhr, die im Ruhezustand stehen bleibt.
    /// `true`, wenn jetzt gesperrt werden soll; `limit` ist die erlaubte Untätigkeit.
    pub fn due(&mut self, wall: f64, run: f64, input: bool, limit: Option<f64>) -> bool {
        let slept = self.last.is_some_and(|(w, r)| (wall - w) - (run - r) > 30.0);
        let idle = self.last.is_some() && limit.is_some_and(|l| wall - self.active >= l);
        if input || self.last.is_none() || slept || idle {
            self.active = wall;
        }
        self.last = Some((wall, run));
        slept || idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_after_inactivity_and_sleep() {
        let mut i = Idle::default();
        let ten = Some(600.0);
        assert!(!i.due(1000.0, 0.0, false, ten));
        assert!(!i.due(1500.0, 500.0, true, ten));
        assert!(!i.due(2099.0, 1099.0, false, ten));
        assert!(i.due(2100.0, 1100.0, false, ten));
        assert!(!i.due(2101.0, 1101.0, false, ten));
        // Der Deckel war eine Stunde zu: die laufende Uhr stand.
        assert!(i.due(5701.0, 1102.0, true, ten));
        // „Nie“ sperrt nicht bei Untätigkeit, aber nach dem Ruhezustand.
        assert!(!i.due(99000.0, 94401.0, false, None));
        assert!(i.due(99100.0, 94402.0, false, None));
    }
}
