//! Absturzschutz und „Bibliothek prüfen“.

use crate::app::App;
use crate::model::*;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

/// Hält bei einem Absturz fest, wo er passiert ist. Die Meldung selbst bleibt weg: sie kann Text
/// aus den Notizen enthalten, auch aus geschützten.
/// Locks a mutex even if a panic poisoned it: the data is still usable, and a second panic would only
/// bring the whole app down.
pub fn lock_ok<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Runs `f` and keeps a panic inside it from going on: callbacks from the system (a panic through
/// `extern "C"` ends the whole program) and background jobs. The panic hook has already written the place.
pub fn guard<F: FnOnce()>(f: F) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_ok()
}

/// A thread whose panic stays in the thread.
pub fn spawn_guarded<F: FnOnce() + Send + 'static>(f: F) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        guard(f);
    })
}

/// Makes a name safe on every system: no trailing dots or spaces, no reserved Windows names (`CON`,
/// `NUL`, `COM1` …, also with an extension), and a key to compare names without regard to case or
/// the way umlauts are written.
pub fn portable_name(name: String) -> String {
    let s = name.trim_end_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    let stem = s.split('.').next().unwrap_or("").to_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit() && stem.as_bytes()[3] != b'0');
    if s.is_empty() {
        "Unbenannt".into()
    } else if reserved {
        format!("_{s}")
    } else {
        s
    }
}

/// Names that differ only by case or by NFC/NFD are the same name on many file systems.
pub fn name_key(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    name.nfc().collect::<String>().to_lowercase()
}

static ERRORS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Notes a failure that must not stop the work (a file that could not be removed, a copy that did not
/// work) so it shows up under „Bibliothek prüfen“ instead of vanishing. A file that is simply not
/// there does not count. Returns the value on success.
pub fn note_err<T, E: std::fmt::Display + 'static>(result: Result<T, E>, what: &str) -> Option<T> {
    match result {
        Ok(v) => Some(v),
        Err(e) => {
            let missing = (&e as &dyn std::any::Any).downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound);
            if !missing {
                eprintln!("{what}: {e}");
                let mut log = lock_ok(&ERRORS);
                log.push(format!("{} {what}: {e}", chrono::Local::now().format("%d.%m. %H:%M")));
                let extra = log.len().saturating_sub(50);
                log.drain(..extra);
            }
            None
        }
    }
}

/// The notes of `note_err`, oldest first.
pub fn error_log() -> Vec<String> {
    lock_ok(&ERRORS).clone()
}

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

    /// A copy of the state in the temp folder: for when the data folder cannot be written.
    pub fn rescue_elsewhere(&self) -> Option<std::path::PathBuf> {
        let dir = std::env::temp_dir().join("Notizbuch-Rettung");
        std::fs::create_dir_all(&dir).ok()?;
        let json = serde_json::to_vec(&crate::store::sealed_copy(&self.lib, &self.keys)).ok()?;
        let path = dir.join(format!("rettung-{}.json", chrono::Local::now().format("%Y-%m-%d-%H%M%S")));
        crate::store::write_atomic(&path, &json).ok()?;
        Some(path)
    }

    /// Daily backups (named by date) that still hold the readable pages of a section that is protected now.
    pub fn plaintext_backups(&self) -> Vec<std::path::PathBuf> {
        let protected: BTreeSet<u64> = self.lib.notebooks.iter().flat_map(|n| &n.sections).map(|s| s.id).filter(|s| self.protected(*s)).collect();
        let mut out = vec![];
        if protected.is_empty() {
            return out;
        }
        for e in std::fs::read_dir(self.data_dir.join("sicherungen")).into_iter().flatten().flatten() {
            let path = e.path();
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let dated = path.extension().is_some_and(|x| x == "json") && stem.len() == 10 && stem.chars().filter(|c| *c == '-').count() == 2 && stem.chars().all(|c| c.is_ascii_digit() || c == '-');
            if !dated {
                continue;
            }
            let Some(lib) = std::fs::read(&path).ok().and_then(|d| serde_json::from_slice::<Library>(&d).ok()) else { continue };
            if lib.notebooks.iter().flat_map(|n| &n.sections).any(|s| protected.contains(&s.id) && !s.pages.is_empty()) {
                out.push(path);
            }
        }
        out
    }

    /// Asks, then deletes those backups (they were made before the section got its password).
    pub fn remove_plaintext_backups(&mut self) {
        let list = self.plaintext_backups();
        if list.is_empty() {
            self.status = "Keine unverschlüsselten Sicherungen geschützter Abschnitte gefunden".into();
            return;
        }
        let ok = crate::fd::MessageDialog::new()
            .set_title("Alte Sicherungen entfernen?")
            .set_description(format!("{} Tagessicherung(en) enthalten Seiten geschützter Abschnitte unverschlüsselt. Sie werden gelöscht; die heutigen Sicherungen entstehen neu und enthalten nur Verschlüsseltes.", list.len()))
            .set_buttons(crate::fd::MessageButtons::OkCancel)
            .show();
        if matches!(ok, crate::fd::MessageDialogResult::Ok) {
            let n = list.iter().filter(|p| std::fs::remove_file(p).is_ok()).count();
            self.status = format!("{n} alte Sicherung(en) entfernt");
        }
    }

    pub fn check_library(&mut self) {
        let now = self.last_save;
        self.autosave(now, true);
        let locked = self.lib.notebooks.iter().flat_map(|n| &n.sections).any(|s| self.is_locked(s.id));
        self.report = Some(check(&self.data_dir, &self.lib, self.versions.values().flatten().map(|v| &v.page), locked));
    }

    /// Moves files no page, trash entry, template or old version uses into the hidden folder `.aufgeraeumt`.
    /// Nothing is deleted; with a locked section the list of used files is incomplete, so nothing happens then.
    pub fn clean_unused(&mut self) {
        if self.no_save || self.read_only {
            return;
        }
        let now = self.last_save;
        self.autosave(now, true);
        if self.lib.notebooks.iter().flat_map(|n| &n.sections).any(|s| self.is_locked(s.id)) {
            self.status = "Erst alle geschützten Abschnitte entsperren, sonst ist nicht sicher, was benutzt wird".into();
            return;
        }
        if self.lib.trash.iter().any(|t| matches!(t.what, Trashed::SealedPage { .. })) {
            self.status = "Im Papierkorb liegen geschützte Seiten: erst den Papierkorb leeren, sonst ist nicht sicher, was benutzt wird".into();
            return;
        }
        let moved = move_unused(&self.data_dir, &self.lib, self.versions.values().flatten().map(|v| &v.page));
        self.status = if moved == 0 { "Keine überflüssigen Dateien".into() } else { format!("{moved} überflüssige Datei(en) in den Ordner „.aufgeraeumt“ verschoben") };
        self.check_library();
    }
}

/// Dateien in `bilder` und `dateien`, die keine Seite benutzt.
fn unused_files<'a>(dir: &Path, lib: &'a Library, versions: impl Iterator<Item = &'a Page>) -> Vec<(&'static str, String)> {
    let used: BTreeSet<String> = pages(lib)
        .chain(versions)
        .flat_map(|p| &p.items)
        .filter_map(|c| match &c.body {
            Body::Image { file, .. } => Some(format!("bilder/{file}")),
            Body::File { file, .. } => Some(format!("dateien/{file}")),
            _ => None,
        })
        .collect();
    let mut out = vec![];
    for folder in ["bilder", "dateien"] {
        for e in std::fs::read_dir(dir.join(folder)).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if e.path().is_file() && !name.starts_with('.') && !used.contains(&format!("{folder}/{name}")) {
                out.push((folder, name));
            }
        }
    }
    out
}

fn move_unused<'a>(dir: &Path, lib: &'a Library, versions: impl Iterator<Item = &'a Page>) -> usize {
    let mut n = 0;
    for (folder, name) in unused_files(dir, lib, versions) {
        let to = dir.join(".aufgeraeumt").join(folder);
        if std::fs::create_dir_all(&to).is_ok() && std::fs::rename(dir.join(folder).join(&name), to.join(&name)).is_ok() {
            n += 1;
        }
    }
    n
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

/// Structure, page files and backups: what a damaged library would show first.
fn integrity_report(dir: &Path, lib: &Library) -> String {
    let mut out = String::new();
    let mut ids = std::collections::HashMap::<u64, usize>::new();
    for p in lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages) {
        *ids.entry(p.id).or_default() += 1;
    }
    let dup = ids.values().filter(|n| **n > 1).count();
    if dup > 0 {
        out += &format!("{dup} Seitennummer(n) kommen doppelt vor.\n");
    }
    let all: BTreeSet<u64> = pages(lib).map(|p| p.id).chain(lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| s.sealed.iter().map(|x| x.id))).collect();
    let broken: Vec<String> = lib.notebooks.iter().flat_map(|n| &n.sections).filter(|s| s.pages.iter().any(|p| p.title == crate::store::BROKEN_TITLE)).map(|s| s.name.clone()).collect();
    if !broken.is_empty() {
        out += &format!("Nicht lesbare Seiten in: {}. Die Dateien liegen unverändert in seiten/.defekt.\n", broken.join(", "));
    }
    let stuck: Vec<String> = lib.notebooks.iter().flat_map(|n| &n.sections).filter(|s| !s.sealed.is_empty() && !s.pages.is_empty()).map(|s| format!("{} ({})", s.name, s.sealed.len())).collect();
    if !stuck.is_empty() {
        out += &format!("Beim Entsperren blieben Seiten verschlossen (beschädigt): {}. Die Dateien bleiben unverändert.\n", stuck.join(", "));
    }
    let orphans = std::fs::read_dir(dir.join("bibliothek").join("seiten"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.path().file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse::<u64>().ok()))
        .filter(|id| !all.contains(id))
        .count();
    if orphans > 0 {
        out += &format!("{orphans} Seitendatei(en) gehören zu keiner Seite der Bibliothek (sie bleiben liegen).\n");
    }
    let embeds = pages(lib).flat_map(|p| &p.items).filter(|c| matches!(&c.body, Body::Embed { page, .. } if !all.contains(page))).count();
    if embeds > 0 {
        out += &format!("{embeds} eingebettete Seite(n) gibt es nicht mehr.\n");
    }
    let newest = std::fs::read_dir(dir.join("sicherungen")).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()?.modified().ok()).max();
    match newest.and_then(|t| std::time::SystemTime::now().duration_since(t).ok()) {
        Some(age) => out += &format!("Letzte Sicherung vor {} Tag(en).\n", age.as_secs() / 86_400),
        None if dir.join("sicherungen").is_dir() => {}
        None => out += "Noch keine Sicherung.\n",
    }
    out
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
    out += &integrity_report(dir, lib);
    let errors = error_log();
    if !errors.is_empty() {
        out += &format!("{} Meldung(en) seit dem Start:\n{}\n", errors.len(), errors.iter().rev().take(6).cloned().collect::<Vec<_>>().join("\n"));
    }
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
        lib.notebooks[0].sections[0].pages[0].items.push(Container { id, x: 0.0, y: 0.0, w: 10.0, body: Body::Image { file: "weg.png".into(), h: 10.0, text: String::new(), caption: String::new() } });
        let report = check(&dir, &lib, none(), true);
        assert!(report.contains("bilder/weg.png") && report.contains("entsperrt"));
        let n = move_unused(&dir, &lib, none());
        assert_eq!(n, 1);
        assert!(dir.join(".aufgeraeumt/bilder/uebrig.png").is_file() && !dir.join("bilder/uebrig.png").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
