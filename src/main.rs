#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fd;
mod web;
mod sysfonts;
mod skin;
mod classic;
mod classic_icons;
mod classic_ribbon;
mod skinui;
mod skindemo;
mod lang;
mod book;
mod bulk;
mod crypto;
mod diff;
mod docx;
mod importer;
mod htmlparse;
mod csv;
mod diagram;
mod lock;
mod store;
mod syntax;
mod calc;
mod chart;
mod overview;
mod canvas;
mod commands;
mod complete;
mod export;
mod find;
#[cfg(test)]
mod flows;
mod extras;
mod gitsync;
mod graph;
mod guide;
mod idle;
mod ink;
mod winstate;
mod io;
mod mac;
mod macos;
#[cfg(not(target_os = "macos"))]
mod linuxsys;
mod markdown;
mod math;
mod mathsyms;
mod mathtex;
mod mathview;
mod model;
mod nav;
mod palette;
mod panels;
mod plugins;
mod prefs;
mod render;
mod ribbon;
mod richtext;
mod safety;
mod robust;
mod sheet;
mod solve;
mod structure;
mod style;
mod tasks;
mod typing;
mod updater;
mod zip;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    mac::read_system_prefs();
    // A page window (--window) only looks: it takes no lock and saves nothing.
    let page_window = args.iter().any(|a| a == "--window");
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from);

    // `--size 1710x994`: Fenstergröße in Punkten (für Vergleichsaufnahmen).
    let size = args
        .iter()
        .position(|a| a == "--size")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.split_once('x'))
        .and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?]))
        .unwrap_or([1440.0, 900.0]);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Notizbuch")
        .with_inner_size(size)
        .with_min_inner_size([900.0, 560.0]);
    // Ohne Angabe setzt eframe beim ersten Bild sein eigenes Symbol (ein großes „e“) ins Dock.
    // Ein leeres lässt das Symbol der App in Ruhe.
    viewport = viewport.with_icon(std::sync::Arc::new(window_icon()));
    // macOS: unified, transparent title bar. Content runs under the traffic lights like in
    // Notes, Mail or Finder; the app draws its own toolbar there.
    #[cfg(target_os = "macos")]
    {
        viewport = viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false);
    }
    if screenshot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    // Nur eine laufende App darf auf den Datenordner schreiben. Die Sperre gilt bis zum Ende.
    if screenshot.is_none() && !page_window {
        let _ = std::fs::create_dir_all(app::data_dir());
        safety::log_panics(app::data_dir());
    }
    let _lock = if screenshot.is_none() && !page_window {
        match store::claim(&app::data_dir()) {
            Ok(file) => {
                if file.is_none() {
                    // No lock possible (read-only folder, odd file system): the app says so instead of staying silent.
                    std::env::set_var("NOTIZBUCH_OHNE_SPERRE", "1");
                }
                file
            }
            Err(()) => {
                crate::fd::MessageDialog::new()
                    .set_title("Notizbuch läuft bereits")
                    .set_description("Ein anderes Notizbuch-Fenster arbeitet schon mit deinen Notizen. Damit nichts überschrieben wird, startet kein zweites.")
                    .show();
                return Ok(());
            }
        }
    } else {
        None
    };
    eframe::run_native("Notizbuch", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot)))))
}

/// Fenstersymbol: am Mac leer (das Dock-Symbol kommt aus der App), sonst das Programm-Symbol (Titelleiste, Alt+Tab).
fn window_icon() -> egui::IconData {
    if cfg!(target_os = "macos") {
        return egui::IconData::default();
    }
    match image::load_from_memory(include_bytes!("../assets/icon.png")) {
        Ok(img) => {
            let img = img.resize(256, 256, image::imageops::FilterType::Triangle).to_rgba8();
            egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() }
        }
        Err(_) => egui::IconData::default(),
    }
}
