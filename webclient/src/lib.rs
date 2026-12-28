#![allow(dead_code)]
//! Wasm-Teil des Live-Webservers: nimmt die Bilder des Hosts (`wire`) entgegen und malt sie mit WebGL.
//! Eingabe, Netzwerk und Oberfläche rund um das Bild stehen in `dist/main.js`.

use egui::epaint::ClippedPrimitive;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

// Gemeinsam mit dem Host: dieselbe Datei kodiert dort und dekodiert hier.
pub use egui;
#[path = "../../src/web/wire.rs"]
mod wire;

use egui_glow::glow::{self, HasContext};

#[wasm_bindgen]
pub struct Renderer {
    gl: Arc<glow::Context>,
    painter: egui_glow::Painter,
    canvas: web_sys::HtmlCanvasElement,
    prims: Vec<ClippedPrimitive>,
}

#[wasm_bindgen]
impl Renderer {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: web_sys::HtmlCanvasElement) -> Result<Renderer, JsValue> {
        let ctx = canvas.get_context("webgl2")?.ok_or("WebGL2 ist nicht verfügbar")?;
        let ctx: web_sys::WebGl2RenderingContext = ctx.dyn_into()?;
        let gl = Arc::new(glow::Context::from_webgl2_context(ctx));
        let painter = egui_glow::Painter::new(gl.clone(), "", None, false).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Renderer { gl, painter, canvas, prims: vec![] })
    }

    /// Ein Bild des Hosts annehmen: Texturen sofort einspielen, Netze fürs nächste `paint` merken.
    pub fn apply(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let f = wire::decode(bytes).map_err(|e| JsValue::from_str(&e))?;
        for (id, delta) in &f.sets {
            self.painter.set_texture(*id, delta);
        }
        for id in &f.free {
            self.painter.free_texture(*id);
        }
        self.prims = f.meshes;
        Ok(())
    }

    /// Malen. `w`/`h` in CSS-Pixeln, `dpr` Pixeldichte.
    pub fn paint(&mut self, w: f32, h: f32, dpr: f32, scale: f32) {
        let (pw, ph) = ((w * dpr).round().max(1.0) as u32, (h * dpr).round().max(1.0) as u32);
        if self.canvas.width() != pw || self.canvas.height() != ph {
            self.canvas.set_width(pw);
            self.canvas.set_height(ph);
        }
        unsafe {
            self.gl.disable(glow::SCISSOR_TEST);
            self.gl.viewport(0, 0, pw as i32, ph as i32);
            self.gl.clear_color(0.97, 0.97, 0.97, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
        }
        self.painter.paint_primitives([pw, ph], dpr * scale, &self.prims);
    }
}
