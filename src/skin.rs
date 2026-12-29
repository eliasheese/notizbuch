//! Skins: Farben, Maße und Aufbau der Oberfläche als austauschbares Paket.
//!
//! Ein Skin ist eine kleine JSON-Datei (`.nbskin`): Name, Aufbau (`standard` oder `klassisch`),
//! Farbüberschreibungen für Hell und Dunkel (nach Namen der Farben in `mac::Pal`) und Maße
//! (Radien, Linienstärke, Abstände, Schriftgröße). Fehlt ein Wert, gilt der des Standard-Skins.
//! Hell/Dunkel bleibt eine eigene Einstellung und wirkt in jedem Skin.

use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::RwLock;

/// Grundaufbau der Fenster.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// Schwebende Seitenleiste, Werkzeugleiste mit Reitern (wie bisher).
    #[default]
    Standard,
    /// Reiterzeile über dem Menüband, Symbolleiste links, Abschnitts- und Seitenspalte nebeneinander.
    Klassisch,
}

/// Maße; alles Punkte, `1.0` bei Faktoren heißt unverändert.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Metrics {
    /// Radius von Knöpfen und Feldern.
    pub radius_control: f32,
    /// Radius von Fenstern und Dialogen.
    pub radius_window: f32,
    /// Radius großer Flächen (Seitenleiste, Menüband).
    pub radius_panel: f32,
    /// Stärke feiner Linien und Ränder.
    pub hairline: f32,
    /// Faktor auf Abstände zwischen Elementen.
    pub spacing: f32,
    /// Faktor auf die Schriftgröße der Oberfläche.
    pub font_scale: f32,
    /// Höhe einer Listenzeile.
    pub row_height: f32,
}

impl Default for Metrics {
    fn default() -> Self {
        Metrics { radius_control: 7.0, radius_window: 14.0, radius_panel: 16.0, hairline: 1.0, spacing: 1.0, font_scale: 1.0, row_height: 28.0 }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug, Default)]
#[serde(default)]
pub struct Skin {
    /// Kennung (Dateiname, Auswahl in den Einstellungen).
    pub id: String,
    pub name: String,
    pub layout: Layout,
    /// Schrift für Notiztext: leer = Inter (Standard), `carlito` = Carlito (Calibri-ähnlich, OFL).
    pub body_font: String,
    pub metrics: Metrics,
    /// Farben im hellen Modus: Name → `#rrggbb` oder `#rrggbbaa`.
    pub light: BTreeMap<String, String>,
    /// Farben im dunklen Modus.
    pub dark: BTreeMap<String, String>,
}

/// Namen der Farben, die ein Skin überschreiben darf (Felder von `mac::Pal`).
pub const COLOR_NAMES: [&str; 31] = [
    "accent", "on_accent", "window", "page", "page_text", "sidebar", "glass_border", "popover", "label", "secondary", "tertiary", "separator", "hover", "press",
    "selection", "control", "control_border", "field", "group", "thumb", "track_off", "destructive", "shadow", "titlebar", "ribbon", "rail", "sections", "pages",
    "pages_sel", "sections_sel", "action",
];

pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().strip_prefix('#')?;
    if !h.is_ascii() || (h.len() != 6 && h.len() != 8) {
        return None;
    }
    let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let a = if h.len() == 8 { v(6)? } else { 255 };
    // Halbtransparente Farben liegen im Malraum vormultipliziert (wie in mac.rs).
    let m = |x: u8| ((x as u16 * a as u16 + 127) / 255) as u8;
    Some(Color32::from_rgba_premultiplied(m(v(0)?), m(v(2)?), m(v(4)?), a))
}

pub fn to_hex(c: Color32) -> String {
    let a = c.a();
    let un = |x: u8| if a == 0 { 0 } else { ((x as u16 * 255 + a as u16 / 2) / a as u16).min(255) as u8 };
    if a == 255 {
        format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", un(c.r()), un(c.g()), un(c.b()), a)
    }
}

impl Skin {
    pub fn colors(&self, dark: bool) -> &BTreeMap<String, String> {
        if dark {
            &self.dark
        } else {
            &self.light
        }
    }
    pub fn colors_mut(&mut self, dark: bool) -> &mut BTreeMap<String, String> {
        if dark {
            &mut self.dark
        } else {
            &mut self.light
        }
    }

    /// Als Datei lesen. Unbekannte Farbnamen und ungültige Werte werden ignoriert, damit Dateien aus
    /// neueren Versionen nicht scheitern; die Maße werden auf sinnvolle Grenzen gebracht.
    pub fn from_json(text: &str) -> Result<Skin, String> {
        let mut s: Skin = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("Keine gültige Skin-Datei: {e}"))?;
        if s.name.trim().is_empty() {
            return Err("Der Skin hat keinen Namen.".into());
        }
        for map in [&mut s.light, &mut s.dark] {
            map.retain(|k, v| COLOR_NAMES.contains(&k.as_str()) && parse_hex(v).is_some());
        }
        s.metrics = s.metrics.clamped();
        if !matches!(s.body_font.as_str(), "" | "carlito") {
            s.body_font.clear();
        }
        if s.id.trim().is_empty() || !s.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            s.id = slug(&s.name);
        }
        Ok(s)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

impl Metrics {
    pub fn clamped(mut self) -> Metrics {
        let c = |v: f32, lo: f32, hi: f32, d: f32| if v.is_finite() { v.clamp(lo, hi) } else { d };
        self.radius_control = c(self.radius_control, 0.0, 20.0, 7.0);
        self.radius_window = c(self.radius_window, 0.0, 28.0, 14.0);
        self.radius_panel = c(self.radius_panel, 0.0, 28.0, 16.0);
        self.hairline = c(self.hairline, 0.5, 3.0, 1.0);
        self.spacing = c(self.spacing, 0.6, 1.6, 1.0);
        self.font_scale = c(self.font_scale, 0.8, 1.4, 1.0);
        self.row_height = c(self.row_height, 20.0, 44.0, 28.0);
        self
    }
}

pub fn slug(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() {
        "skin".into()
    } else {
        s
    }
}

// ------------------------------------------------------------------ aktiver Skin

/// Was `mac::pal()` und die Zeichenfunktionen pro Bild brauchen: fertig aufgelöst, ohne Zeichenketten.
#[derive(Clone)]
struct Active {
    id: String,
    layout: Layout,
    body_font: String,
    metrics: Metrics,
    light: Vec<(&'static str, Color32)>,
    dark: Vec<(&'static str, Color32)>,
}

static ACTIVE: RwLock<Option<Active>> = RwLock::new(None);
static FONT_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f800000); // 1.0

/// Schriftfaktor des aktiven Skins (schnell, ohne Sperre).
pub fn font_scale() -> f32 {
    f32::from_bits(FONT_SCALE.load(std::sync::atomic::Ordering::Relaxed))
}

fn resolve(map: &BTreeMap<String, String>) -> Vec<(&'static str, Color32)> {
    COLOR_NAMES.iter().filter_map(|n| map.get(*n).and_then(|v| parse_hex(v)).map(|c| (*n, c))).collect()
}

/// Macht den Skin zum aktiven. Der Standard-Skin hebt alle Überschreibungen auf.
pub fn activate(skin: &Skin) {
    let a = Active { id: skin.id.clone(), layout: skin.layout, body_font: skin.body_font.clone(), metrics: skin.metrics.clamped(), light: resolve(&skin.light), dark: resolve(&skin.dark) };
    FONT_SCALE.store(a.metrics.font_scale.to_bits(), std::sync::atomic::Ordering::Relaxed);
    *ACTIVE.write().unwrap() = Some(a);
}

/// Ob der aktive Skin vom gewünschten abweicht (Wechsel oder Bearbeitung).
pub fn needs_update(want: &Skin) -> bool {
    let g = ACTIVE.read().unwrap();
    match g.as_ref() {
        None => true,
        Some(a) => a.id != want.id || a.layout != want.layout || a.body_font != want.body_font || a.metrics != want.metrics.clamped() || a.light != resolve(&want.light) || a.dark != resolve(&want.dark),
    }
}

pub fn active_id() -> String {
    ACTIVE.read().unwrap().as_ref().map(|a| a.id.clone()).unwrap_or_else(|| "standard".into())
}

pub fn layout() -> Layout {
    ACTIVE.read().unwrap().as_ref().map(|a| a.layout).unwrap_or_default()
}

pub fn body_font() -> String {
    ACTIVE.read().unwrap().as_ref().map(|a| a.body_font.clone()).unwrap_or_default()
}

pub fn classic() -> bool {
    layout() == Layout::Klassisch
}

pub fn metrics() -> Metrics {
    ACTIVE.read().unwrap().as_ref().map(|a| a.metrics).unwrap_or_default()
}

/// Überschreibungen für Hell oder Dunkel, leer beim Standard-Skin.
pub fn overrides(dark: bool) -> Vec<(&'static str, Color32)> {
    ACTIVE.read().unwrap().as_ref().map(|a| if dark { a.dark.clone() } else { a.light.clone() }).unwrap_or_default()
}

// ------------------------------------------------------------------ vordefinierte Skins

fn map(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub fn standard() -> Skin {
    Skin { id: "standard".into(), name: "Standard".into(), ..Default::default() }
}

pub fn builtin() -> Vec<Skin> {
    vec![standard(), crate::classic::skin(), papier(), mitternacht(), kontrast()]
}

fn papier() -> Skin {
    Skin {
        id: "papier".into(),
        name: "Papier".into(),
        layout: Layout::Standard,
        body_font: String::new(),
        metrics: Metrics { radius_control: 5.0, radius_panel: 10.0, ..Default::default() },
        light: map(&[
            ("window", "#f6f1e7"),
            ("page", "#fffdf8"),
            ("sidebar", "#ece5d6"),
            ("popover", "#fbf8f0"),
            ("separator", "#ddd3bf"),
            ("accent", "#a4552a"),
            ("page_text", "#2b2418"),
            ("label", "#2b2418"),
            ("secondary", "#7a6e58"),
        ]),
        dark: map(&[("window", "#1f1b16"), ("page", "#241f19"), ("sidebar", "#2c2620"), ("popover", "#332c25"), ("separator", "#40382e"), ("accent", "#d88a5a")]),
    }
}

fn mitternacht() -> Skin {
    Skin {
        id: "mitternacht".into(),
        name: "Mitternacht".into(),
        layout: Layout::Standard,
        body_font: String::new(),
        metrics: Metrics { radius_control: 9.0, ..Default::default() },
        light: map(&[("accent", "#0f766e"), ("sidebar", "#e9f1f4"), ("window", "#f7fafb")]),
        dark: map(&[
            ("window", "#0e1420"),
            ("page", "#111a28"),
            ("sidebar", "#162235"),
            ("popover", "#1a2940"),
            ("separator", "#243650"),
            ("accent", "#2dd4bf"),
            ("page_text", "#e6edf7"),
            ("label", "#e6edf7"),
            ("secondary", "#8aa0bd"),
            ("control", "#22334d"),
        ]),
    }
}

fn kontrast() -> Skin {
    Skin {
        id: "kontrast".into(),
        name: "Hoher Kontrast".into(),
        layout: Layout::Standard,
        body_font: String::new(),
        metrics: Metrics { radius_control: 4.0, hairline: 2.0, font_scale: 1.1, ..Default::default() },
        light: map(&[("separator", "#000000"), ("secondary", "#333333"), ("tertiary", "#555555"), ("control_border", "#000000"), ("accent", "#0040dd")]),
        dark: map(&[("separator", "#ffffff"), ("secondary", "#dddddd"), ("tertiary", "#bbbbbb"), ("control_border", "#ffffff"), ("accent", "#5cb0ff")]),
    }
}

/// Alle wählbaren Skins: die mitgelieferten, dann die eigenen.
pub fn all(custom: &[Skin]) -> Vec<Skin> {
    let mut v = builtin();
    for c in custom {
        if !v.iter().any(|b| b.id == c.id) {
            v.push(c.clone());
        }
    }
    v
}

pub fn find(id: &str, custom: &[Skin]) -> Skin {
    all(custom).into_iter().find(|s| s.id == id).unwrap_or_else(standard)
}

pub fn is_builtin(id: &str) -> bool {
    builtin().iter().any(|b| b.id == id)
}

/// Eine freie Kennung für einen neuen eigenen Skin.
pub fn unique_id(base: &str, custom: &[Skin]) -> String {
    let base = slug(base);
    let taken = |id: &str| is_builtin(id) || custom.iter().any(|c| c.id == id);
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|id| !taken(id)).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        for h in ["#1e1e20", "#ffffff", "#00000010", "#ffffff22"] {
            assert_eq!(to_hex(parse_hex(h).unwrap()), h);
        }
        assert!(parse_hex("rot").is_none());
        assert!(parse_hex("#12345").is_none());
        assert!(parse_hex("#ääääää").is_none());
    }

    #[test]
    fn json_roundtrip_and_cleanup() {
        let mut s = papier();
        s.dark.insert("gibtsnicht".into(), "#000000".into());
        s.light.insert("accent".into(), "kaputt".into());
        s.metrics.hairline = 99.0;
        let back = Skin::from_json(&s.to_json()).unwrap();
        assert!(!back.dark.contains_key("gibtsnicht"));
        assert!(!back.light.contains_key("accent"));
        assert_eq!(back.metrics.hairline, 3.0);
        assert_eq!(back.name, "Papier");
        assert!(Skin::from_json("{}").is_err());
        assert!(Skin::from_json("kein json").is_err());
    }

    #[test]
    fn builtin_colour_names_are_valid() {
        for s in builtin() {
            for dark in [false, true] {
                for (k, v) in s.colors(dark) {
                    assert!(COLOR_NAMES.contains(&k.as_str()), "{}: {k}", s.id);
                    assert!(parse_hex(v).is_some(), "{}: {k}={v}", s.id);
                }
            }
        }
    }

    #[test]
    fn ids_are_unique() {
        let c = vec![Skin { id: "meins".into(), name: "Meins".into(), ..Default::default() }];
        assert_eq!(unique_id("Meins", &c), "meins-2");
        assert_eq!(unique_id("Papier", &c), "papier-2");
        assert_eq!(unique_id("Neu", &c), "neu");
    }
}
