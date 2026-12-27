//! Seitenleiste, Leistenbreiten und Zoom über den Neustart merken. Die Lage des Fensters merkt sich
//! macOS selbst (`mac::remember_window_frame`).
//! Liegt neben der Bibliothek in `fenster.json`; fehlt die Datei, gilt die Grundeinstellung.

use std::path::Path;

use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub zoom: f32,
    #[serde(default)]
    pub nav_hidden: bool,
    /// Breite von Seitenleiste, Seitenliste (links oder rechts) und rechter Leiste.
    #[serde(default)]
    pub panels: [Option<f32>; 4],
}

/// Die Namen, unter denen `mac::side_panel` die Breiten führt.
const PANELS: [&str; 4] = ["notebooks", "pages", "pages_r", "rightpane"];

fn width_key(name: &str) -> egui::Id {
    egui::Id::new(name).with("w")
}

impl State {
    /// Vor dem ersten Bild: danach merkt sich egui die Breiten selbst.
    pub fn apply_panels(&self, ctx: &egui::Context) {
        for (name, w) in PANELS.iter().zip(self.panels) {
            if let Some(w) = w.filter(|w| (100.0..=800.0).contains(w)) {
                ctx.data_mut(|d| d.insert_temp(width_key(name), w));
            }
        }
    }
}

pub fn read(dir: &Path) -> Option<State> {
    serde_json::from_slice(&std::fs::read(dir.join("fenster.json")).ok()?).ok()
}

/// Schreibt Änderungen höchstens einmal je Sekunde.
#[derive(Default)]
pub struct Keeper {
    state: State,
    written: State,
    at: f64,
}

impl Keeper {
    pub fn load(&mut self, dir: &Path) -> Option<State> {
        let state = read(dir)?;
        (self.state, self.written) = (state, state);
        Some(state)
    }

    pub fn track(&mut self, ctx: &egui::Context, dir: &Path, zoom: f32, nav_hidden: bool, force: bool) {
        let now = ctx.input(|i| i.time);
        for (i, name) in PANELS.iter().enumerate() {
            if let Some(w) = ctx.data(|d| d.get_temp::<f32>(width_key(name))) {
                self.state.panels[i] = Some(w.round());
            }
        }
        self.state.zoom = zoom;
        self.state.nav_hidden = nav_hidden;
        if self.state == self.written {
            return;
        }
        if !force && now - self.at < 1.0 {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
            return;
        }
        self.at = now;
        if let Ok(text) = serde_json::to_vec(&self.state) {
            if crate::store::write_atomic(&dir.join("fenster.json"), &text).is_ok() {
                self.written = self.state;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_survives_a_restart() {
        let dir = std::env::temp_dir().join(format!("nb-fenster-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(read(&dir), None);
        let ctx = egui::Context::default();
        let mut keeper = Keeper::default();
        keeper.track(&ctx, &dir, 1.5, true, true);
        let state = Keeper::default().load(&dir).unwrap();
        assert_eq!((state.zoom, state.nav_hidden), (1.5, true));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
