//! Fenstergröße, Position, Seitenleiste und Zoom über den Neustart merken.
//! Liegt neben der Bibliothek in `fenster.json`; fehlt die Datei, gilt die Grundeinstellung.

use std::path::Path;

use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub size: Option<[f32; 2]>,
    #[serde(default)]
    pub pos: Option<[f32; 2]>,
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

    pub fn apply(&self, mut v: egui::ViewportBuilder) -> egui::ViewportBuilder {
        if let Some([w, h]) = self.size.filter(|s| s.iter().all(|x| x.is_finite())) {
            v = v.with_inner_size([w.clamp(900.0, 10_000.0), h.clamp(560.0, 10_000.0)]);
        }
        if let Some([x, y]) = self.pos.filter(|p| p.iter().all(|x| x.is_finite() && x.abs() < 20_000.0)) {
            v = v.with_position([x, y]);
        }
        v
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
    /// Gemerkter Stand, der dem offenen Fenster noch einmal gesetzt wird.
    restore: Option<State>,
    /// So viele Bilder lang nichts merken: die Verschiebung ist noch unterwegs.
    wait: u8,
}

impl Keeper {
    pub fn load(&mut self, dir: &Path) -> Option<State> {
        let state = read(dir)?;
        (self.state, self.written) = (state, state);
        self.restore = Some(state);
        Some(state)
    }

    pub fn track(&mut self, ctx: &egui::Context, dir: &Path, zoom: f32, nav_hidden: bool, force: bool) {
        let (now, view) = ctx.input(|i| (i.time, i.viewport().clone()));
        // Beim Anlegen rechnet das Fenster mit dem Hauptbildschirm und kann verrutschen. Deshalb noch
        // einmal setzen, sobald es offen ist.
        if let Some(state) = self.restore.take() {
            if let Some([w, h]) = state.size {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            }
            if let Some([x, y]) = state.pos {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
            }
            self.wait = 10;
            ctx.request_repaint();
        }
        // Vollbild und minimiert überschreiben die normale Fenstergröße nicht. „Maximiert“ wird nicht
        // gefragt: macOS meldet das nur beim Start, der Wert bliebe die ganze Sitzung stehen.
        if self.wait > 0 {
            self.wait -= 1;
            ctx.request_repaint();
        } else if view.fullscreen != Some(true) && view.minimized != Some(true) {
            if let Some(r) = view.inner_rect {
                self.state.size = Some([r.width().round(), r.height().round()]);
            }
            if let Some(r) = view.outer_rect {
                self.state.pos = Some([r.left().round(), r.top().round()]);
            }
        }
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
            if std::fs::write(dir.join("fenster.json"), text).is_ok() {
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
