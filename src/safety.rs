//! Absturzschutz und „Bibliothek prüfen“.

use crate::app::App;
use crate::model::*;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

/// Hält bei einem Absturz fest, wo er passiert ist. Die Meldung selbst bleibt weg: sie kann Text
/// aus den Notizen enthalten, auch aus geschützten.
pub fn log_panics(dir: std::path::PathBuf) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("absturz.log")) {
            let _ = writeln!(f, "{} Notizbuch {} abgebrochen bei {at}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), env!("CARGO_PKG_VERSION"));
        }
        before(info);
    }));
}

impl App {
    /// Nach einem Absturz: der Stand im Speicher als Sicherung neben die Notizen, ohne die
    /// gespeicherten Dateien anzufassen. Geschützte Abschnitte bleiben verschlüsselt.
    pub fn rescue_copy(&self) {
        if self.no_save || self.read_only {
            return;
        }
        let dir = self.data_dir.join("sicherungen");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_vec(&crate::store::sealed_copy(&self.lib, &self.keys)) {
            let name = format!("absturz-{}.json", chrono::Local::now().format("%Y-%m-%d-%H%M%S"));
            let _ = crate::store::write_atomic(&dir.join(name), &json);
        }
    }

    pub fn check_library(&mut self) {
        let now = self.last_save;
        self.autosave(now, true);
        let locked = self.lib.notebooks.iter().flat_map(|n| &n.sections).any(|s| self.is_locked(s.id));
        self.report = Some(check(&self.data_dir, &self.lib, self.versions.values().flatten().map(|v| &v.page), locked));
    }
}

fn pages<'a>(lib: &'a Library) -> impl Iterator<Item = &'a Page> {
    let live = lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages);
    let trash = lib.trash.iter().flat_map(|t| match &t.what {
        Trashed::Page { page, .. } => std::slice::from_ref(page),
        Trashed::Section { section, .. } => &section.pages[..],
        Trashed::SealedPage { .. } => &[],
    });
    live.chain(trash).chain(&lib.templates)
}

/// Fehlende und nicht mehr benutzte Bilder und Anhänge. Es wird nichts verändert.
pub fn check<'a>(dir: &Path, lib: &'a Library, versions: impl Iterator<Item = &'a Page>, locked: bool) -> String {
    let mut used = BTreeSet::new();
    let mut missing = vec![];
    let mut count = 0;
    let current: BTreeSet<u64> = pages(lib).map(|p| p.id).collect();
    for (i, page) in pages(lib).map(|p| (true, p)).chain(versions.map(|p| (false, p))) {
        count += i as usize;
        for c in &page.items {
            let (folder, file) = match &c.body {
                Body::Image { file, .. } => ("bilder", file),
                Body::File { file, .. } => ("dateien", file),
                _ => continue,
            };
            // Fehlt etwas nur in einer alten Version, ist die Seite selbst in Ordnung.
            if i && !dir.join(folder).join(file).is_file() && current.contains(&page.id) {
                missing.push(format!("„{}“: {folder}/{file}", crate::app::page_title(page)));
            }
            used.insert(format!("{folder}/{file}"));
        }
    }
    let mut unused = 0;
    let mut bytes = 0;
    for folder in ["bilder", "dateien"] {
        for e in std::fs::read_dir(dir.join(folder)).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.path().is_file() && !name.starts_with('.') && !used.contains(&format!("{folder}/{name}")) {
                unused += 1;
                bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    let mut out = format!("{count} Seiten geprüft. ");
    if missing.is_empty() {
        out += "Alle Bilder und Anhänge sind da. ";
    } else {
        out += &format!("{} Datei(en) fehlen:\n{}\n", missing.len(), missing.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
    }
    if locked {
        out += "Ob Dateien übrig sind, lässt sich erst sagen, wenn alle geschützten Abschnitte entsperrt sind.";
    } else if unused > 0 {
        out += &format!("{unused} Datei(en) ({:.1} MB) werden von keiner Seite benutzt. Sie bleiben liegen.", bytes as f64 / 1e6);
    } else {
        out += "Keine überflüssigen Dateien.";
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_unused_files_are_reported() {
        let dir = std::env::temp_dir().join(format!("nb-pruefen-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("bilder")).unwrap();
        std::fs::write(dir.join("bilder/uebrig.png"), b"x").unwrap();
        let mut lib = Library::sample();
        let none = || std::iter::empty::<&Page>();
        assert!(check(&dir, &lib, none(), false).contains("1 Datei(en) (0.0 MB) werden von keiner"));
        let id = lib.new_id();
        lib.notebooks[0].sections[0].pages[0].items.push(Container { id, x: 0.0, y: 0.0, w: 10.0, body: Body::Image { file: "weg.png".into(), h: 10.0, text: String::new() } });
        let report = check(&dir, &lib, none(), true);
        assert!(report.contains("bilder/weg.png") && report.contains("entsperrt"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
