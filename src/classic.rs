//! Skin „Klassisch (OneNote-ähnlich)“: Farben, Maße und die Zeichenfunktionen des klassischen Aufbaus.
//!
//! Vorlage waren allein vom Nutzer gelieferte Bildschirmfotos (siehe docs/SKINS.md). Es sind keine
//! Programmdateien, Symbole oder Schriften fremder Hersteller verwendet; Symbole sind selbst gezeichnet,
//! die Schrift ist Inter (OFL).

use crate::skin::{Layout, Metrics, Skin};
use std::collections::BTreeMap;

fn map(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub fn skin() -> Skin {
    Skin {
        id: "klassisch".into(),
        name: "Klassisch (OneNote-ähnlich)".into(),
        layout: Layout::Klassisch,
        metrics: Metrics { radius_control: 4.0, radius_window: 10.0, radius_panel: 10.0, hairline: 1.0, spacing: 1.0, font_scale: 1.0, row_height: 36.0 },
        // Hell: aus dem Dunkel abgeleitet (nur Dunkel lag als Vorlage vor), sinngemäß.
        light: map(&[
            ("window", "#f3f3f3"),
            ("titlebar", "#f3f3f3"),
            ("ribbon", "#fbfbfb"),
            ("rail", "#e6e6e6"),
            ("sections", "#f0f0f0"),
            ("pages", "#f7f7f7"),
            ("sidebar", "#f0f0f0"),
            ("sections_sel", "#e1e1e1"),
            ("pages_sel", "#e1e1e1"),
            ("page", "#ffffff"),
            ("page_text", "#1b1a19"),
            ("label", "#1f1f1f"),
            ("separator", "#dcdcdc"),
            ("accent", "#7719aa"),
            ("action", "#7719aa"),
        ]),
        dark: map(&[
            ("window", "#1a1a1a"),
            ("titlebar", "#1a1a1a"),
            ("ribbon", "#292929"),
            ("rail", "#323232"),
            ("sections", "#242424"),
            ("pages", "#242424"),
            ("sidebar", "#242424"),
            ("sections_sel", "#3a3a3a"),
            ("pages_sel", "#3a3a3a"),
            ("page", "#201f1e"),
            ("page_text", "#ffffff"),
            ("label", "#ebebeb"),
            ("separator", "#3b3a39"),
            ("accent", "#882fb7"),
            ("action", "#c9a6ff"),
        ]),
    }
}
