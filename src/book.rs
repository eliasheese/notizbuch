//! Notizbuch-Datei (`.nbbook`): ein einzelnes Notizbuch mit Bildern und Anhängen in einer Datei, zum
//! Weitergeben oder für den Umzug auf eine andere Installation. Innen ein ZIP (unkomprimiert, siehe `zip.rs`):
//!
//! ```text
//! buch.json        {"format":"notizbuch-buch","version":1,"app":"2.0.1","name":"…"}
//! notizbuch.json   eine Bibliothek mit genau diesem Notizbuch (geschützte Abschnitte verschlüsselt)
//! bilder/…  dateien/…
//! ```
//!
//! Geschützte Abschnitte bleiben verschlüsselt, ihre Schutzangaben (Salz, Hinweis, Gruppe) wandern mit;
//! zum Öffnen braucht man dasselbe Kennwort wie vorher. Importiert wird immer als neues Notizbuch.

use crate::app::App;
use crate::model::*;
use std::collections::HashSet;
use std::path::Path;

pub const EXTENSION: &str = "nbbook";
/// Die höchste Formatversion, die diese App versteht. Neue Felder in der Bibliothek brauchen keine neue
/// Version (sie haben Standardwerte); nur ein Umbau des Pakets selbst erhöht sie.
pub const FORMAT_VERSION: u32 = 1;
const FORMAT_NAME: &str = "notizbuch-buch";
/// Größer wird eine Datei nicht gelesen: sie läge sonst ganz im Speicher.
const MAX_BYTES: u64 = 1_500_000_000;
const MAX_ENTRIES: usize = 200_000;

pub fn is_book(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

/// Namen der Bilder und Anhänge, die die Seiten des Notizbuchs brauchen.
fn used_files(nb: &Notebook) -> (HashSet<String>, HashSet<String>) {
    let (mut images, mut files) = (HashSet::new(), HashSet::new());
    for p in nb.sections.iter().flat_map(|s| &s.pages) {
        for c in &p.items {
            match &c.body {
                Body::Image { file, .. } => {
                    images.insert(file.clone());
                }
                Body::File { file, .. } => {
                    files.insert(file.clone());
                }
                _ => {}
            }
        }
    }
    (images, files)
}

/// Packt das Notizbuch mit der Nummer `id`. Geschützte Abschnitte kommen verschlüsselt hinein (offen
/// gerade entsperrte werden dafür versiegelt); ein gesperrter Abschnitt braucht keinen Schlüssel.
pub fn pack(data: &Path, lib: &Library, keys: &crate::store::Keys, id: u64, app_version: &str) -> Result<Vec<u8>, String> {
    let nb_orig = lib.notebooks.iter().find(|n| n.id == id).ok_or("Dieses Notizbuch gibt es nicht")?;
    // Was ein gesperrter Abschnitt an Bildern braucht, steht verschlüsselt in ihm: dann kommen alle mit.
    let locked_part = nb_orig.sections.iter().any(|s| !s.sealed.is_empty());
    let (images, files) = used_files(nb_orig);
    let mut copy = crate::store::sealed_copy(lib, keys);
    copy.notebooks.retain(|n| n.id == id);
    let sections: HashSet<u64> = copy.notebooks.iter().flat_map(|n| n.sections.iter().map(|s| s.id)).collect();
    copy.secmeta.retain(|k, _| sections.contains(k));
    copy.trash.clear();
    copy.templates.clear();
    copy.settings = Settings::default();
    let name = nb_orig.name.clone();
    let mut zip = crate::zip::Writer::default();
    let manifest = serde_json::json!({ "format": FORMAT_NAME, "version": FORMAT_VERSION, "app": app_version, "name": name });
    zip.add("buch.json", manifest.to_string().as_bytes()).map_err(|e| e.to_string())?;
    zip.add("notizbuch.json", &serde_json::to_vec(&copy).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for (folder, wanted) in [("bilder", &images), ("dateien", &files)] {
        let Ok(entries) = std::fs::read_dir(data.join(folder)) else { continue };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        paths.sort();
        for f in paths {
            let Some(file) = f.file_name().and_then(|n| n.to_str()) else { continue };
            if locked_part || wanted.contains(file) {
                let bytes = std::fs::read(&f).map_err(|e| format!("{file}: {e}"))?;
                zip.add(&format!("{folder}/{file}"), &bytes).map_err(|e| e.to_string())?;
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())
}

/// Prüft eine Notizbuch-Datei, ohne etwas zu schreiben. Die Meldung ist für Nutzer gedacht.
pub fn check(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Die Datei ist zu groß zum Einlesen (über 1,5 GB).".into());
    }
    let Some(entries) = crate::zip::read(bytes) else {
        return Err("Das ist keine gültige Notizbuch-Datei, oder sie ist beschädigt oder abgeschnitten.".into());
    };
    if entries.len() > MAX_ENTRIES {
        return Err("Die Datei enthält unplausibel viele Einträge und wird nicht gelesen.".into());
    }
    let Some(manifest) = entries.iter().find(|e| e.0 == "buch.json") else {
        return Err("Das ist keine Notizbuch-Datei für ein einzelnes Notizbuch. Eine Sicherung der ganzen Bibliothek liest „Sicherung importieren …“.".into());
    };
    let m: serde_json::Value = serde_json::from_slice(manifest.1).map_err(|_| "Die Kopfdaten der Datei sind unlesbar.".to_string())?;
    if m.get("format").and_then(|f| f.as_str()) != Some(FORMAT_NAME) {
        return Err("Das ist keine Notizbuch-Datei.".into());
    }
    let version = m.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
    if version == 0 || version > FORMAT_VERSION as u64 {
        return Err(format!("Diese Datei stammt aus einer neueren Version von Notizbuch (Dateiformat {version}, diese App versteht bis {FORMAT_VERSION}). Bitte aktualisiere Notizbuch und versuche es erneut."));
    }
    let Some(lib) = entries.iter().find(|e| e.0 == "notizbuch.json") else { return Err("In der Datei fehlt der Inhalt des Notizbuchs.".into()) };
    let lib: Library = serde_json::from_slice(lib.1).map_err(|_| "Der Inhalt des Notizbuchs ist unlesbar.".to_string())?;
    if lib.notebooks.is_empty() {
        return Err("Die Datei enthält kein Notizbuch.".into());
    }
    Ok(m.get("name").and_then(|n| n.as_str()).unwrap_or("Notizbuch").to_string())
}

impl App {
    /// Datei › Exportieren › Notizbuch exportieren …: das gezeigte Notizbuch.
    pub fn export_book(&mut self) {
        let Some(nb) = self.lib.notebooks.get(self.nb) else { return };
        let (id, name) = (nb.id, nb.name.clone());
        let file = format!("{}.{EXTENSION}", crate::bulk::clean_name(&name));
        let Some(path) = rfd::FileDialog::new().set_file_name(file).add_filter("Notizbuch-Datei", &[EXTENSION]).save_file() else { return };
        let now = self.last_save;
        self.autosave(now, true);
        let result = pack(&self.data_dir, &self.lib, &self.keys, id, env!("CARGO_PKG_VERSION")).and_then(|z| crate::store::write_atomic(&path, &z).map_err(|e| e.to_string()));
        self.status = match result {
            Ok(()) => format!("Notizbuch „{name}“ exportiert"),
            Err(e) => format!("Export fehlgeschlagen: {e}"),
        };
    }

    /// Datei › Importieren › Notizbuch importieren …
    pub fn import_book(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("Notizbuch-Datei", &[EXTENSION]).pick_file() else { return };
        self.import_book_path(&path);
    }

    /// Liest eine Notizbuch-Datei als neues Notizbuch ein (auch bei Doppelklick und Ziehen aufs Fenster).
    pub fn import_book_path(&mut self, path: &Path) {
        if self.read_only || self.no_save {
            self.status = "Im Nur-Lesen-Modus lässt sich nichts importieren".into();
            return;
        }
        let bytes = match std::fs::metadata(path) {
            Ok(m) if m.len() > MAX_BYTES => {
                self.status = "Die Datei ist zu groß zum Einlesen (über 1,5 GB).".into();
                return;
            }
            Ok(_) => match std::fs::read(path) {
                Ok(b) => b,
                Err(e) => {
                    self.status = format!("Datei konnte nicht gelesen werden: {e}");
                    return;
                }
            },
            Err(e) => {
                self.status = format!("Datei konnte nicht gelesen werden: {e}");
                return;
            }
        };
        let name = match check(&bytes) {
            Ok(n) => n,
            Err(msg) => {
                self.status = msg;
                return;
            }
        };
        let Some(other) = crate::bulk::unpack_zip(&self.data_dir, &bytes) else {
            self.status = "Die Bilder und Anhänge ließen sich nicht ablegen (Platte voll?)".into();
            return;
        };
        let picks: Vec<Vec<bool>> = other.notebooks.iter().map(|n| vec![true; n.sections.len()]).collect();
        let before = self.lib.notebooks.len();
        crate::export::add_from_backup(self, other, &picks);
        if self.lib.notebooks.len() > before {
            self.nb = self.lib.notebooks.len() - 1;
            self.status = format!("Notizbuch „{name}“ importiert");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let d = std::env::temp_dir().join(format!("nb-book-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bilder")).unwrap();
        std::fs::create_dir_all(d.join("dateien")).unwrap();
        d
    }

    fn with_media(lib: &mut Library, data: &Path) {
        let page = &mut lib.notebooks[0].sections[0].pages[0];
        page.items.push(Container { id: 9001, x: 0.0, y: 0.0, w: 100.0, body: Body::Image { file: "bild-9001.png".into(), h: 50.0, text: String::new(), caption: String::new() } });
        page.items.push(Container { id: 9002, x: 0.0, y: 80.0, w: 100.0, body: Body::File { file: "9002-notiz.txt".into(), name: "notiz.txt".into(), size: 5 } });
        std::fs::write(data.join("bilder/bild-9001.png"), b"PNGDATA").unwrap();
        std::fs::write(data.join("dateien/9002-notiz.txt"), b"hallo").unwrap();
        std::fs::write(data.join("bilder/fremd.png"), b"anderes Notizbuch").unwrap();
    }

    #[test]
    fn roundtrip_with_image_attachment_and_only_own_files() {
        let src = temp("quelle");
        let mut lib = Library::sample();
        with_media(&mut lib, &src);
        let id = lib.notebooks[0].id;
        let name = lib.notebooks[0].name.clone();
        let zip = pack(&src, &lib, &Default::default(), id, "2.0.1").unwrap();
        assert_eq!(check(&zip).unwrap(), name);
        let names: Vec<String> = crate::zip::read(&zip).unwrap().into_iter().map(|e| e.0).collect();
        assert!(names.contains(&"bilder/bild-9001.png".to_string()) && names.contains(&"dateien/9002-notiz.txt".to_string()));
        assert!(!names.iter().any(|n| n.contains("fremd")), "{names:?}");
        // In eine andere „Installation“ einlesen.
        let dst = temp("ziel");
        let got = crate::bulk::unpack_zip(&dst, &zip).unwrap();
        assert_eq!(got.notebooks.len(), 1);
        assert_eq!(std::fs::read(dst.join("bilder/bild-9001.png")).unwrap(), b"PNGDATA");
        assert_eq!(std::fs::read(dst.join("dateien/9002-notiz.txt")).unwrap(), b"hallo");
        assert_eq!(got.notebooks[0].sections[0].pages[0].items.len(), lib.notebooks[0].sections[0].pages[0].items.len());
        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&dst);
    }

    #[test]
    fn sealed_sections_stay_sealed_and_carry_their_lock() {
        let src = temp("tresor");
        let mut lib = Library::sample();
        let secret = "GEHEIMER-SATZ-0815";
        let sid = lib.notebooks[0].sections[0].id;
        lib.notebooks[0].sections[0].pages[0].title = secret.into();
        let key = crate::crypto::Key::derive("kennwort", [3u8; 16]);
        let lock = Lock::new(&key);
        lib.secmeta.insert(sid, SecMeta { lock: Some(lock), hint: "Tipp".into(), ..Default::default() });
        lib.secmeta.insert(999_999, SecMeta { group: "fremd".into(), ..Default::default() });
        let mut keys = crate::store::Keys::new();
        keys.insert(sid, key);
        let id = lib.notebooks[0].id;
        let zip = pack(&src, &lib, &keys, id, "2.0.1").unwrap();
        let entries = crate::zip::read(&zip).unwrap();
        for (n, body) in &entries {
            assert!(!String::from_utf8_lossy(body).contains(secret), "{n} enthält den Klartext");
        }
        let json = entries.iter().find(|e| e.0 == "notizbuch.json").unwrap().1;
        let got: Library = serde_json::from_slice(json).unwrap();
        assert!(got.secmeta.get(&sid).is_some_and(|m| m.lock.is_some() && m.hint == "Tipp"));
        assert!(!got.secmeta.contains_key(&999_999), "fremde Schutzangaben gehören nicht hinein");
        assert!(!got.notebooks[0].sections[0].sealed.is_empty());
        assert!(got.notebooks[0].sections[0].pages.is_empty());
        let _ = std::fs::remove_dir_all(&src);
    }

    #[test]
    fn newer_format_and_broken_files_get_clear_messages() {
        let manifest = |v: u32| {
            let mut z = crate::zip::Writer::default();
            z.add("buch.json", format!("{{\"format\":\"notizbuch-buch\",\"version\":{v},\"name\":\"X\"}}").as_bytes()).unwrap();
            z.add("notizbuch.json", &serde_json::to_vec(&Library::sample()).unwrap()).unwrap();
            z.finish().unwrap()
        };
        assert!(check(&manifest(FORMAT_VERSION)).is_ok());
        let e = check(&manifest(FORMAT_VERSION + 1)).unwrap_err();
        assert!(e.contains("neueren Version") && e.contains("aktualisiere"), "{e}");
        assert!(check(&manifest(0)).is_err());
        // Müll, leer, abgeschnitten, Bit-Fehler: nie ein Absturz.
        assert!(check(b"").is_err());
        assert!(check(b"das ist kein zip").is_err());
        let good = manifest(FORMAT_VERSION);
        for cut in [10, good.len() / 2, good.len() - 1] {
            let _ = check(&good[..cut]);
        }
        assert!(check(&good[..good.len() / 2]).is_err());
        let mut flipped = good.clone();
        let at = flipped.len() / 2;
        flipped[at] ^= 0xFF;
        assert!(check(&flipped).is_err());
        // Eine Sicherung der ganzen Bibliothek ist kein Notizbuch-Paket.
        let mut z = crate::zip::Writer::default();
        z.add("notizbuch.json", &serde_json::to_vec(&Library::sample()).unwrap()).unwrap();
        assert!(check(&z.finish().unwrap()).unwrap_err().contains("Sicherung"));
    }

    #[test]
    fn hostile_names_never_leave_the_data_folder() {
        let dst = temp("slip");
        let mut z = crate::zip::Writer::default();
        z.add("buch.json", br#"{"format":"notizbuch-buch","version":1,"name":"X"}"#).unwrap();
        z.add("notizbuch.json", &serde_json::to_vec(&Library::sample()).unwrap()).unwrap();
        z.add("bilder/../../boese.txt", b"x").unwrap();
        z.add("../boese2.txt", b"x").unwrap();
        z.add("bilder/..\\boese3.txt", b"x").unwrap();
        z.add("/etc/boese4", b"x").unwrap();
        z.add("dateien/.versteckt", b"x").unwrap();
        let zip = z.finish().unwrap();
        assert!(check(&zip).is_ok());
        crate::bulk::unpack_zip(&dst, &zip).unwrap();
        let parent = dst.parent().unwrap();
        assert!(!parent.join("boese.txt").exists() && !parent.join("boese2.txt").exists());
        assert!(std::fs::read_dir(dst.join("bilder")).map(|d| d.count()).unwrap_or(0) == 0);
        assert!(std::fs::read_dir(dst.join("dateien")).map(|d| d.count()).unwrap_or(0) == 0);
        let _ = std::fs::remove_dir_all(&dst);
    }

    #[test]
    fn extension_is_recognised_in_any_case() {
        assert!(is_book(Path::new("/a/b/Mein Buch.nbbook")) && is_book(Path::new("X.NBBOOK")));
        assert!(!is_book(Path::new("x.zip")) && !is_book(Path::new("nbbook")));
    }
}
