//! Ganze Abschnitte und Notizbücher exportieren, die Seite als Bild, Sicherung als ZIP.

use crate::app::{page_title, App};
use crate::model::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Ein Dateiname, der auf jedem System geht.
pub fn clean_name(name: &str) -> String {
    clean(name)
}

fn clean(name: &str) -> String {
    let s: String = name.chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).collect();
    let s = s.trim().trim_start_matches('.').chars().take(80).collect::<String>();
    crate::safety::portable_name(s)
}

/// Hängt eine Zahl an, bis der Name in `used` noch nicht vorkommt (Groß und klein gilt als gleich).
fn unique(used: &mut HashSet<String>, name: &str) -> String {
    let mut n = 1;
    let mut out = name.to_string();
    while !used.insert(crate::safety::name_key(&out)) {
        n += 1;
        out = format!("{name} {n}");
    }
    out
}

/// Schreibt je Abschnitt einen Ordner mit einer Markdown-Datei je Seite; Bilder liegen daneben.
/// Vorhandene Dateien werden nicht überschrieben.
pub fn markdown_tree(data: &Path, sections: &[&Section], out: &Path) -> std::io::Result<usize> {
    let mut pages = 0;
    let mut used_dirs = HashSet::new();
    for s in sections {
        let mut name = unique(&mut used_dirs, &clean(&s.name));
        while out.join(&name).exists() {
            name = unique(&mut used_dirs, &clean(&s.name));
        }
        let dir = out.join(name);
        std::fs::create_dir_all(&dir)?;
        let mut used = HashSet::new();
        for p in &s.pages {
            let file = unique(&mut used, &clean(&page_title(p)));
            std::fs::write(dir.join(format!("{file}.md")), crate::export::page_markdown(p))?;
            for c in &p.items {
                if let Body::Image { file, .. } = &c.body {
                    if let Some(img) = crate::store::read_file(&data.join("bilder").join(file), []) {
                        std::fs::write(dir.join(file), img)?;
                    }
                }
            }
            pages += 1;
        }
    }
    Ok(pages)
}

/// Alle Seiten in einer Webseite, mit Inhaltsverzeichnis.
pub fn html_book(title: &str, sections: &[&Section]) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let (mut toc, mut body) = (String::new(), String::new());
    let mut head = String::new();
    for s in sections {
        toc.push_str(&format!("<h2>{}</h2><ul>", esc(&s.name)));
        for p in &s.pages {
            let html = crate::export::page_html(p);
            if let Some((h, rest)) = html.split_once("<body>") {
                if head.is_empty() {
                    head = h.to_string();
                }
                toc.push_str(&format!("<li><a href=\"#s{}\">{}</a></li>", p.id, esc(&page_title(p))));
                body.push_str(&format!("<hr><section id=\"s{}\">{}</section>", p.id, rest.trim_end_matches("</body></html>")));
            }
        }
        toc.push_str("</ul>");
    }
    // Der Kopf der ersten Seite bringt die Stile mit; nur sein Titel wird ersetzt.
    let style = head.split_once("<style>").map(|(_, s)| s.split("</style>").next().unwrap_or("")).unwrap_or("");
    format!("<!DOCTYPE html><html lang=\"de\"><head><meta charset=\"utf-8\"><title>{t}</title><style>{style}</style></head><body><h1>{t}</h1>{toc}{body}</body></html>", t = esc(title))
}

/// Die ganze Bibliothek mit Bildern und Anhängen. Geschützte Inhalte bleiben verschlüsselt.
pub fn backup_zip(data: &Path, lib: &Library, keys: &crate::store::Keys) -> std::io::Result<Vec<u8>> {
    let mut zip = crate::zip::Writer::default();
    zip.add("notizbuch.json", &serde_json::to_vec(&crate::store::sealed_copy(lib, keys))?)?;
    for folder in ["bilder", "dateien"] {
        let Ok(entries) = std::fs::read_dir(data.join(folder)) else { continue };
        let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        files.sort();
        for f in files {
            let Some(name) = f.file_name().and_then(|n| n.to_str()) else { continue };
            zip.add(&format!("{folder}/{name}"), &std::fs::read(&f)?)?;
        }
    }
    zip.finish()
}

/// Eine ZIP-Vollsicherung je Kalenderwoche in `sicherungen/voll-JJJJ-Www.zip` (mit Bildern und Anhängen;
/// geschützte Abschnitte bleiben verschlüsselt). Die letzten vier bleiben. Bei mehr als 1 GB Bildern
/// und Anhängen unterbleibt sie (die Sicherung läge sonst ganz im Speicher). `true`, wenn eine entstand.
pub fn weekly_zip(data: &Path, lib: &Library) -> bool {
    let week = chrono::Local::now().format("%G-W%V").to_string();
    let dir = data.join("sicherungen");
    let file = dir.join(format!("voll-{week}.zip"));
    if file.exists() {
        return false;
    }
    let size: u64 = ["bilder", "dateien"].iter().flat_map(|f| std::fs::read_dir(data.join(f)).into_iter().flatten().flatten()).filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
    if size > 1_000_000_000 {
        crate::safety::note_err(Err::<(), _>("zu groß für die Wochensicherung (über 1 GB Bilder und Anhänge)"), "ZIP-Vollsicherung");
        return false;
    }
    let _ = std::fs::create_dir_all(&dir);
    // The library as loaded already holds protected sections sealed, so no keys are needed.
    let Some(zip) = crate::safety::note_err(backup_zip(data, lib, &Default::default()), "ZIP-Vollsicherung") else { return false };
    // Only a backup that reads back counts.
    if unpack_check(&zip).is_none() {
        crate::safety::note_err(Err::<(), _>("nicht lesbar nach dem Schreiben"), "ZIP-Vollsicherung");
        return false;
    }
    if crate::safety::note_err(crate::store::write_atomic(&file, &zip), "ZIP-Vollsicherung schreiben").is_none() {
        return false;
    }
    let mut old: Vec<PathBuf> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("voll-") && n.ends_with(".zip"))).collect();
    old.sort();
    for f in old.iter().take(old.len().saturating_sub(4)) {
        crate::safety::note_err(std::fs::remove_file(f), "Alte ZIP-Sicherung entfernen");
    }
    true
}

fn unpack_check(zip: &[u8]) -> Option<()> {
    let entries = crate::zip::read(zip)?;
    let json = entries.iter().find(|e| e.0 == "notizbuch.json")?.1;
    serde_json::from_slice::<Library>(json).ok().map(|_| ())
}

/// Holt die Bibliothek aus einer ZIP-Sicherung und legt fehlende Bilder und Anhänge ab. Vorhandene
/// Dateien bleiben; steht unter demselben Namen etwas anderes, bekommt das neue einen neuen Namen.
pub fn unpack_zip(data: &Path, zip: &[u8]) -> Option<Library> {
    let entries = crate::zip::read(zip)?;
    let json = entries.iter().find(|e| e.0 == "notizbuch.json")?.1;
    let mut lib: Library = serde_json::from_slice(json).ok()?;
    for (name, body) in &entries {
        let Some((folder, file)) = name.split_once('/').filter(|(d, f)| (*d == "bilder" || *d == "dateien") && !f.is_empty() && !f.contains(['/', '\\']) && !f.starts_with('.')) else { continue };
        let dir = data.join(folder);
        std::fs::create_dir_all(&dir).ok()?;
        let mut target = file.to_string();
        let mut n = 1;
        while std::fs::read(dir.join(&target)).is_ok_and(|old| old != *body) {
            n += 1;
            target = format!("{n}-{file}");
        }
        if !dir.join(&target).exists() {
            std::fs::write(dir.join(&target), body).ok()?;
        }
        if target != file {
            for p in lib.notebooks.iter_mut().flat_map(|n| &mut n.sections).flat_map(|s| &mut s.pages) {
                for c in &mut p.items {
                    match &mut c.body {
                        Body::Image { file: f, .. } if folder == "bilder" && f == file => *f = target.clone(),
                        Body::File { file: f, .. } if folder == "dateien" && f == file => *f = target.clone(),
                        _ => {}
                    }
                }
            }
        }
    }
    Some(lib)
}

impl App {
    /// Die Abschnitte für den Sammelexport; geschützte bleiben immer draußen.
    fn export_sections(&self, whole_notebook: bool) -> Vec<&Section> {
        let Some(nb) = self.lib.notebooks.get(self.nb) else { return vec![] };
        nb.sections.iter().enumerate().filter(|(i, s)| (whole_notebook || *i == self.sec) && !self.protected(s.id)).map(|x| x.1).collect()
    }

    pub fn export_many(&mut self, whole_notebook: bool, html: bool) {
        let sections = self.export_sections(whole_notebook);
        if sections.is_empty() {
            self.status = "Geschützte Abschnitte werden nicht gesammelt exportiert".into();
            return;
        }
        let title = if whole_notebook { self.lib.notebooks[self.nb].name.clone() } else { sections[0].name.clone() };
        let skipped = whole_notebook && sections.len() < self.lib.notebooks[self.nb].sections.len();
        let result = if html {
            let Some(path) = crate::fd::FileDialog::new().set_file_name(format!("{}.html", clean(&title))).add_filter("Webseite", &["html"]).save_file() else { return };
            crate::store::write_atomic(&path, html_book(&title, &sections).as_bytes()).map(|_| format!("Exportiert: {}", path.display()))
        } else {
            let Some(dir) = crate::fd::FileDialog::new().pick_folder() else { return };
            markdown_tree(&self.data_dir, &sections, &dir).map(|n| format!("{n} Seite(n) nach {} exportiert", dir.display()))
        };
        self.status = match result {
            Ok(s) if skipped => s + " (ohne geschützte Abschnitte)",
            Ok(s) => s,
            Err(e) => format!("Export fehlgeschlagen: {e}"),
        };
    }

    /// Alle Seiten des Abschnitts oder Notizbuchs in einem PDF; geschützte bleiben draußen.
    pub fn export_many_pdf(&mut self, whole_notebook: bool) {
        let ids: Vec<u64> = self.export_sections(whole_notebook).iter().flat_map(|s| s.pages.iter().map(|p| p.id)).collect();
        if ids.is_empty() {
            self.status = "Geschützte Abschnitte werden nicht gesammelt exportiert".into();
            return;
        }
        let nb = &self.lib.notebooks[self.nb];
        let title = if whole_notebook { nb.name.clone() } else { nb.sections[self.sec].name.clone() };
        let Some(path) = crate::fd::FileDialog::new().set_file_name(format!("{}.pdf", clean(&title))).add_filter("PDF", &["pdf"]).save_file() else { return };
        let data = self.pages_pdf(&ids);
        self.status = match crate::store::write_atomic(&path, &data) {
            Ok(()) => format!("{} Seite(n) exportiert: {}", ids.len(), path.display()),
            Err(e) => format!("Export fehlgeschlagen: {e}"),
        };
    }

    fn pages_pdf(&mut self, ids: &[u64]) -> Vec<u8> {
        let here = (self.nb, self.sec, self.page);
        let mut pictures = vec![];
        for &id in ids {
            if let Some((n, s, p)) = self.lib.find_page(id) {
                (self.nb, self.sec, self.page) = (n, s, p);
                pictures.extend(crate::render::page(self));
            }
        }
        (self.nb, self.sec, self.page) = here;
        crate::render::pdf_pages(&pictures.iter().map(|(img, bg)| (img, *bg)).collect::<Vec<_>>())
    }

    pub fn export_png(&mut self) {
        let Some(title) = self.cur_page().map(page_title) else { return };
        let Some(path) = crate::fd::FileDialog::new().set_file_name(format!("{}.png", clean(&title))).add_filter("Bild", &["png"]).save_file() else { return };
        self.status = match self.write_png(&path) {
            true => format!("Exportiert: {}", path.display()),
            false => "Das Bild konnte nicht erstellt werden".into(),
        };
    }

    pub fn write_png(&mut self, path: &Path) -> bool {
        crate::render::page(self).is_some_and(|(img, _)| img.save_with_format(path, image::ImageFormat::Png).is_ok())
    }

    pub fn full_backup(&mut self) {
        let Some(path) = crate::fd::FileDialog::new().set_file_name("notizbuch-sicherung.zip").add_filter("Sicherung", &["zip"]).save_file() else { return };
        let now = self.last_save;
        self.autosave(now, true);
        let result = backup_zip(&self.data_dir, &self.lib, &self.keys).and_then(|z| crate::store::write_atomic(&path, &z));
        self.status = match result {
            Ok(()) => "Sicherung mit Bildern und Anhängen gespeichert".into(),
            Err(e) => format!("Sicherung fehlgeschlagen: {e}"),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nb-bulk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bilder")).unwrap();
        d
    }

    #[test]
    fn names() {
        assert_eq!(clean("a/b: c?"), "ab c");
        assert_eq!(clean("..."), "Unbenannt");
        let mut used = HashSet::new();
        assert_eq!([unique(&mut used, "A"), unique(&mut used, "a"), unique(&mut used, "A")], ["A", "a 2", "A 3"]);
    }

    #[test]
    fn zip_backup_comes_back_without_overwriting() {
        let (from, to) = (temp("from"), temp("to"));
        std::fs::write(from.join("bilder/x.png"), b"neu").unwrap();
        std::fs::write(to.join("bilder/x.png"), b"alt").unwrap();
        let mut lib = Library::sample();
        lib.notebooks[0].sections[0].pages[0].items.push(Container { id: 9000, x: 0.0, y: 0.0, w: 1.0, body: Body::Image { file: "x.png".into(), h: 1.0, text: String::new(), caption: String::new() } });
        let zip = backup_zip(&from, &lib, &Default::default()).unwrap();
        let back = unpack_zip(&to, &zip).unwrap();
        assert_eq!(std::fs::read(to.join("bilder/x.png")).unwrap(), b"alt");
        assert_eq!(std::fs::read(to.join("bilder/2-x.png")).unwrap(), b"neu");
        assert!(matches!(&back.notebooks[0].sections[0].pages[0].items.last().unwrap().body, Body::Image { file, .. } if file == "2-x.png"));

        let out = temp("out");
        let secs: Vec<&Section> = lib.notebooks[0].sections.iter().collect();
        let n = markdown_tree(&from, &secs, &out).unwrap();
        assert_eq!(n, secs.iter().map(|s| s.pages.len()).sum::<usize>());
        assert!(out.join(clean(&secs[0].name)).join("x.png").exists());
        assert!(html_book("B", &secs).contains("<section id="));
        for d in [from, to, out] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }
}
