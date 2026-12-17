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
}

impl State {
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
