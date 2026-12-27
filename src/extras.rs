//! Page templates, page versions, shapes, file attachments, table tools and automatic backups.

use crate::app::{date_text, App, RightPanel};
use crate::model::*;
use std::path::Path;

// ---------------------------------------------------------------- templates

pub struct Template {
    pub group: &'static str,
    pub name: &'static str,
    build: fn(&mut Builder),
}

/// Fills a new page with containers from top to bottom.
pub struct Builder<'a> {
    lib: &'a mut Library,
    pub page: Page,
}

impl Builder<'_> {
    fn text(&mut self, x: f32, y: f32, w: f32, paras: Vec<Paragraph>) {
        let id = self.lib.new_id();
        self.page.items.push(Container { id, x, y, w, body: Body::Text { paras } });
    }
    fn table(&mut self, x: f32, y: f32, widths: &[f32], rows: &[&[&str]]) {
        let id = self.lib.new_id();
        let cells = rows.iter().map(|r| (0..widths.len()).map(|c| r.get(c).unwrap_or(&"").to_string()).collect()).collect();
        let style = TableStyle { header: true, cells: vec![], spans: vec![], cond: vec![], rich: vec![] };
        self.page.items.push(Container { id, x, y, w: widths.iter().sum(), body: Body::Table { cells, widths: widths.to_vec(), borders: true, style } });
    }
}

fn head(t: &str) -> Paragraph {
    Paragraph::styled(t, ParaStyle::H2)
}
fn item() -> Paragraph {
    Paragraph::new("").with_list(ListKind::Bullet, 0)
}
fn todo(t: &str) -> Paragraph {
    Paragraph::new(t).with_tag(0, false)
}

macro_rules! color_page {
    ($name:literal, $rgb:expr) => {
        Template { group: "Farbige Seiten", name: $name, build: |b| b.page.color = Some($rgb) }
    };
}

impl Library {
    /// Die Seite, die eine Vorlage (`o:Titel` oder `b:Name`) ergibt.
    fn template_page(&mut self, key: &str) -> Option<Page> {
        match key.split_once(':')? {
            ("o", title) => self.templates.iter().find(|p| p.title == title).cloned(),
            ("b", name) => {
                let t = TEMPLATES.iter().find(|t| t.name == name)?;
                let mut b = Builder { lib: self, page: Page::new(0, "") };
                (t.build)(&mut b);
                Some(b.page)
            }
            _ => None,
        }
    }

    /// Füllt eine neue Seite mit der Vorlage ihres Abschnitts, falls er eine hat.
    pub fn apply_section_template(&mut self, section: u64, page: &mut Page) {
        let Some(key) = self.secmeta.get(&section).and_then(|m| m.template.clone()) else { return };
        let Some(mut src) = self.template_page(&key) else { return };
        for c in &mut src.items {
            c.id = self.new_id();
        }
        page.items = src.items;
        page.strokes = src.strokes;
        page.maths = src.maths;
        page.lines = src.lines;
        page.line_color = src.line_color;
        page.color = src.color.or(page.color);
        crate::typing::fill_placeholders(page, &crate::typing::placeholders(chrono::Local::now().naive_local(), &page.title.clone()));
    }
}

pub const TEMPLATES: &[Template] = &[
    Template {
        group: "Studium",
        name: "Vorlesungsnotizen",
        build: |b| {
            b.text(48.0, 130.0, 640.0, vec![Paragraph::new("Kurs: "), Paragraph::new("Dozent/in: "), Paragraph::new("Thema: ")]);
            b.text(48.0, 220.0, 640.0, vec![head("Mitschrift"), item()]);
            b.text(48.0, 460.0, 640.0, vec![head("Wichtige Begriffe"), item()]);
            b.text(48.0, 580.0, 640.0, vec![head("Offene Fragen"), Paragraph::new("").with_tag(2, false)]);
            b.text(48.0, 680.0, 640.0, vec![head("Zusammenfassung"), Paragraph::new("")]);
        },
    },
    Template {
        group: "Studium",
        name: "Cornell-Methode",
        build: |b| {
            b.text(48.0, 130.0, 220.0, vec![head("Stichworte & Fragen"), item()]);
            b.text(300.0, 130.0, 560.0, vec![head("Notizen"), item()]);
            b.text(48.0, 560.0, 812.0, vec![head("Zusammenfassung"), Paragraph::new("")]);
            b.page.strokes.push(Stroke { kind: InkKind::Pencil, color: [0xA6, 0xA6, 0xA6], mm: 0.25, pts: vec![[282.0, 130.0], [282.0, 540.0]], fill: None, dashed: false });
            b.page.strokes.push(Stroke { kind: InkKind::Pencil, color: [0xA6, 0xA6, 0xA6], mm: 0.25, pts: vec![[48.0, 545.0], [860.0, 545.0]], fill: None, dashed: false });
        },
    },
    Template {
        group: "Studium",
        name: "Lernhilfe",
        build: |b| {
            b.text(48.0, 130.0, 640.0, vec![head("Lernziele"), todo(""), todo("")]);
            b.table(48.0, 240.0, &[200.0, 320.0, 120.0], &[&["Begriff", "Erklärung", "Sitzt?"], &[], &[], &[], &[]]);
            b.text(48.0, 420.0, 640.0, vec![head("Formeln"), Paragraph::new("")]);
            b.text(48.0, 520.0, 640.0, vec![head("Übungsaufgaben"), Paragraph::new("").with_list(ListKind::Number, 0)]);
        },
    },
    Template {
        group: "Studium",
        name: "Lernkarten",
        build: |b| {
            b.text(48.0, 130.0, 640.0, vec![Paragraph::new("Thema: ")]);
            b.table(48.0, 180.0, &[300.0, 340.0], &[&["Frage", "Antwort"], &[], &[], &[], &[], &[], &[]]);
        },
    },
    Template { group: "Studium", name: "Collegeblock", build: |b| b.page.lines = Lines::RuleCollege },
    Template { group: "Studium", name: "Kariertes Papier", build: |b| b.page.lines = Lines::GridSmall },
    Template {
        group: "Arbeit",
        name: "Besprechungsnotizen",
        build: |b| {
            let t = now_secs();
            b.text(48.0, 130.0, 640.0, vec![Paragraph::new(&format!("Datum: {}", date_text(t))), Paragraph::new("Ort: "), Paragraph::new("Teilnehmende: ")]);
            b.text(48.0, 220.0, 640.0, vec![head("Tagesordnung"), Paragraph::new("").with_list(ListKind::Number, 0)]);
            b.text(48.0, 320.0, 640.0, vec![head("Notizen"), item()]);
            b.text(48.0, 460.0, 640.0, vec![head("Beschlüsse"), item()]);
            b.table(48.0, 570.0, &[340.0, 160.0, 140.0], &[&["Aufgabe", "Wer", "Bis wann"], &[], &[], &[]]);
        },
    },
    Template {
        group: "Arbeit",
        name: "Projektübersicht",
        build: |b| {
            b.text(48.0, 130.0, 640.0, vec![head("Ziel"), Paragraph::new("")]);
            b.table(48.0, 220.0, &[280.0, 120.0, 120.0, 120.0], &[&["Meilenstein", "Verantwortlich", "Termin", "Status"], &[], &[], &[], &[]]);
            b.text(48.0, 400.0, 310.0, vec![head("Risiken"), item()]);
            b.text(378.0, 400.0, 310.0, vec![head("Nächste Schritte"), todo(""), todo("")]);
        },
    },
    Template {
        group: "Planung",
        name: "Aufgabenliste",
        build: |b| {
            b.text(48.0, 130.0, 420.0, vec![head("Heute"), todo(""), todo(""), todo("")]);
            b.text(48.0, 280.0, 420.0, vec![head("Diese Woche"), todo(""), todo(""), todo("")]);
            b.text(48.0, 430.0, 420.0, vec![head("Später"), todo(""), todo("")]);
        },
    },
    Template {
        group: "Planung",
        name: "Wochenplaner",
        build: |b| {
            b.table(
                48.0,
                130.0,
                &[90.0, 130.0, 130.0, 130.0, 130.0, 130.0],
                &[&["", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag"], &["8–10"], &["10–12"], &["12–14"], &["14–16"], &["16–18"]],
            );
            b.text(48.0, 340.0, 360.0, vec![head("Wochenende"), item()]);
            b.text(430.0, 340.0, 360.0, vec![head("Ziele der Woche"), todo(""), todo("")]);
        },
    },
    Template {
        group: "Planung",
        name: "Kanban",
        build: |b| {
            b.text(48.0, 130.0, 260.0, vec![head("Offen"), todo(""), todo(""), todo("")]);
            b.text(330.0, 130.0, 260.0, vec![head("In Arbeit"), todo(""), todo("")]);
            b.text(612.0, 130.0, 260.0, vec![head("Fertig"), Paragraph::new("").with_tag(0, true)]);
        },
    },
    Template {
        group: "Privat",
        name: "Tagebuch",
        build: |b| {
            b.text(48.0, 130.0, 640.0, vec![Paragraph::new(&format!("Datum: {}", date_text(now_secs()))), Paragraph::new("Stimmung: ")]);
            b.text(48.0, 210.0, 640.0, vec![head("Heute passiert"), Paragraph::new("")]);
            b.text(48.0, 380.0, 640.0, vec![head("Dankbar für"), item()]);
            b.text(48.0, 480.0, 640.0, vec![head("Morgen"), todo("")]);
        },
    },
    Template {
        group: "Privat",
        name: "Rezept",
        build: |b| {
            b.text(48.0, 130.0, 640.0, vec![Paragraph::new("Portionen: "), Paragraph::new("Zeit: ")]);
            b.table(48.0, 200.0, &[120.0, 120.0, 300.0], &[&["Menge", "Einheit", "Zutat"], &[], &[], &[], &[], &[]]);
            b.text(48.0, 380.0, 640.0, vec![head("Zubereitung"), Paragraph::new("").with_list(ListKind::Number, 0)]);
            b.text(48.0, 500.0, 640.0, vec![head("Notizen"), Paragraph::new("")]);
        },
    },
    color_page!("Gelb", [0xFF, 0xF4, 0xB8]),
    color_page!("Grün", [0xD8, 0xF3, 0xE4]),
    color_page!("Blau", [0xD6, 0xEB, 0xFA]),
    color_page!("Rosa", [0xFA, 0xDC, 0xE8]),
    color_page!("Grau", [0xE6, 0xE8, 0xEB]),
];

impl App {
    fn page_from(&mut self, title: &str, mut src: Page) {
        if self.cur_section().is_some_and(|s| self.is_locked(s.id)) {
            self.status = "Dieser Abschnitt ist gesperrt".into();
            return;
        }
        self.add_page(0, title);
        self.lib.fresh_note_ids(&mut src);
        crate::typing::fill_placeholders(&mut src, &crate::typing::placeholders(chrono::Local::now().naive_local(), title));
        if let Some(p) = self.cur_page_mut() {
            *p = Page { id: p.id, title: p.title.clone(), created: p.created, modified: p.modified, level: p.level, collapsed: false, favorite: false, ..src };
        }
    }

    pub fn add_from_template(&mut self, t: &Template) {
        let mut b = Builder { lib: &mut self.lib, page: Page::new(0, "") };
        (t.build)(&mut b);
        let page = b.page;
        self.page_from(if t.group == "Farbige Seiten" || page.items.is_empty() { "" } else { t.name }, page);
    }

    pub fn add_from_own_template(&mut self, i: usize) {
        if let Some(p) = self.lib.templates.get(i).cloned() {
            let title = p.title.clone();
            self.page_from(&title, p);
        }
    }

    pub fn save_as_template(&mut self) {
        if self.cur_section().is_some_and(|s| self.protected(s.id)) {
            self.status = "Seiten aus geschützten Abschnitten werden nicht als Vorlage gespeichert".into();
            return;
        }
        let Some(mut p) = self.cur_page().cloned() else { return };
        if p.title.trim().is_empty() {
            p.title = format!("Vorlage {}", self.lib.templates.len() + 1);
        }
        self.status = format!("Vorlage „{}“ gespeichert", p.title);
        self.lib.templates.retain(|t| t.title != p.title);
        self.lib.templates.push(p);
    }

    // ------------------------------------------------------------ page versions

    /// Keeps a page's earlier state, at most every ten minutes of editing.
    pub fn keep_version(&mut self, page: &Page, force: bool) {
        const KEEP: usize = 20;
        let now = now_secs();
        if page.items.is_empty() && page.strokes.is_empty() {
            return;
        }
        let list = self.versions.entry(page.id).or_default();
        if let Some(last) = list.last() {
            if last.page == *page || (!force && (now - last.at).abs() < 600) {
                return;
            }
        }
        list.push(Version { at: if page.modified > 0 { page.modified } else { now }, page: page.clone() });
        if list.len() > KEEP {
            list.remove(0);
        }
        self.versions_dirty = true;
    }

    pub fn restore_version(&mut self, i: usize, as_new: bool) {
        let Some(cur) = self.cur_page().cloned() else { return };
        let Some(v) = self.versions.get(&cur.id).and_then(|l| l.get(i)).cloned() else { return };
        if as_new {
            let title = format!("{} (frühere Version)", crate::app::page_title(&v.page));
            self.page_from(&title, v.page);
            return;
        }
        self.keep_version(&cur, true);
        self.undo.push(cur.clone());
        if let Some(p) = self.cur_page_mut() {
            *p = Page { id: cur.id, level: cur.level, collapsed: cur.collapsed, favorite: cur.favorite, modified: now_secs(), ..v.page };
        }
        self.reset_focus();
        self.status = "Frühere Version wiederhergestellt".into();
    }

    pub fn load_versions(&mut self) {
        let file = self.data_dir.join("versions.json");
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        self.versions = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(_) => {
                // Unreadable (not just missing): keep it aside, a save must not replace it with nothing.
                if !text.trim().is_empty() || file.exists() {
                    let aside = self.data_dir.join("versions-defekt.json");
                    if file.exists() && std::fs::rename(&file, &aside).is_ok() {
                        self.status = "Der Seitenverlauf war nicht lesbar; die Datei liegt als versions-defekt.json daneben".into();
                    }
                }
                Default::default()
            }
        };
        // Versions of pages that no longer exist, not even in the trash, go.
        let mut ids: std::collections::HashSet<u64> = self.lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).map(|p| p.id).collect();
        for t in &self.lib.trash {
            match &t.what {
                Trashed::Page { page, .. } => {
                    ids.insert(page.id);
                }
                Trashed::Section { section, .. } => ids.extend(section.pages.iter().map(|p| p.id)),
                Trashed::SealedPage { .. } => {}
            }
        }
        self.versions.retain(|id, _| ids.contains(id));
    }

    pub fn save_versions(&mut self) {
        if !self.versions_dirty || self.no_save || self.read_only {
            return;
        }
        self.versions_dirty = false;
        // Earlier states of protected pages stay in memory only.
        let mut secret: std::collections::HashSet<u64> = self
            .lib
            .notebooks
            .iter()
            .flat_map(|n| &n.sections)
            .filter(|s| self.lib.secmeta.get(&s.id).is_some_and(|m| m.lock.is_some()))
            .flat_map(|s| s.pages.iter().map(|p| p.id).chain(s.sealed.iter().map(|p| p.id)))
            .collect();
        for t in &self.lib.trash {
            match &t.what {
                Trashed::SealedPage { page, .. } => {
                    secret.insert(page.id);
                }
                Trashed::Section { section, .. } => secret.extend(section.sealed.iter().map(|p| p.id)),
                Trashed::Page { .. } => {}
            }
        }
        let shown: std::collections::BTreeMap<_, _> = self.versions.iter().filter(|(id, _)| !secret.contains(id)).collect();
        if let Ok(json) = serde_json::to_string(&shown) {
            if let Err(e) = crate::store::write_atomic(&self.data_dir.join("versions.json"), json.as_bytes()) {
                self.status = format!("Seitenverlauf nicht gespeichert: {e}");
                self.versions_dirty = true;
            }
        }
    }

    // ------------------------------------------------------------ files

    pub fn below_all(&self) -> f32 {
        self.cur_page().map(|p| p.items.iter().map(|c| c.y + self.heights.get(&c.id).copied().unwrap_or(30.0)).fold(120.0f32, f32::max) + 20.0).unwrap_or(140.0)
    }

    /// Puts a picture or any other file on the page. The file is copied, the original is not needed later.
    pub fn insert_file(&mut self, path: &Path) {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let name = path.file_name().and_then(|e| e.to_str()).unwrap_or("Datei").to_string();
        if self.cur_page().is_none() || !path.is_file() {
            self.status = format!("„{name}“ lässt sich nicht einfügen");
            return;
        }
        let cid = self.lib.new_id();
        let y = self.below_all();
        let dims = if matches!(ext.as_str(), "png" | "jpg" | "jpeg") { image::image_dimensions(path).ok() } else { None };
        let (dir, file) = match dims {
            Some(_) => ("bilder", format!("bild-{cid}.{ext}")),
            None => ("dateien", format!("{cid}-{name}")),
        };
        let dir = self.data_dir.join(dir);
        let _ = std::fs::create_dir_all(&dir);
        if std::fs::copy(path, dir.join(&file)).is_err() {
            self.status = format!("„{name}“ konnte nicht kopiert werden");
            return;
        }
        let (w, body) = match dims {
            Some((iw, ih)) => {
                let w = (iw as f32).min(600.0);
                (w, Body::Image { file, h: w * ih as f32 / iw.max(1) as f32, text: String::new(), caption: String::new() })
            }
            None => (250.0, Body::File { file, name, size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0) }),
        };
        if let Some(page) = self.cur_page_mut() {
            let image = matches!(body, Body::Image { .. });
            let pid = page.id;
            page.items.push(Container { id: cid, x: 48.0, y, w, body });
            if image {
                if let Ok(data) = std::fs::read(dir.join(format!("bild-{cid}.{ext}"))) {
                    self.recognize(pid, cid, data);
                }
            }
        }
    }

    pub fn open_file(&mut self, file: &str) {
        let path = self.plain_path("dateien", file);
        if !open_path(&path) {
            self.status = "Die Datei lässt sich nicht öffnen".into();
        }
    }

    /// Quick look at an attachment (qlmanage shows the macOS preview window).
    pub fn quick_look(&mut self, file: &str) {
        let path = self.plain_path("dateien", file);
        // The system's preview of videos crashes on some systems: videos open in the default player.
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if ["mov", "mp4", "m4v"].contains(&ext.as_str()) {
            if !open_path(&path) {
                self.status = "Das Video lässt sich nicht öffnen".into();
            }
            return;
        }
        let shown = std::process::Command::new("qlmanage").arg("-p").arg(&path).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok();
        if !shown {
            self.status = "Die Schnellansicht ist nicht möglich".into();
        }
    }

    pub fn open_backups(&mut self) {
        let dir = self.data_dir.join("sicherungen");
        let _ = std::fs::create_dir_all(&dir);
        open_path(&dir);
    }

    // ------------------------------------------------------------ tables

    /// A table from copied spreadsheet cells, if the text is one.
    pub fn paste_table(&mut self, text: &str) -> bool {
        let Some(cells) = tab_cells(text) else { return false };
        let cols = cells[0].len();
        let id = self.lib.new_id();
        let y = self.below_all();
        let Some(page) = self.cur_page_mut() else { return false };
        let w = (640.0 / cols as f32).clamp(70.0, 160.0);
        page.items.push(Container { id, x: 48.0, y, w: w * cols as f32, body: Body::Table { cells, widths: vec![w; cols], borders: true, style: TableStyle::default() } });
        self.status = "Als Tabelle eingefügt".into();
        true
    }

    /// The table the cursor is or was in.
    pub fn cur_table(&mut self) -> Option<(u64, usize, usize)> {
        let (cid, r, c) = self.focused_cell.or(self.last_cell)?;
        match self.cur_page()?.items.iter().find(|x| x.id == cid).map(|x| &x.body) {
            Some(Body::Table { cells, widths, .. }) if r < cells.len() && c < widths.len() => Some((cid, r, c)),
            _ => None,
        }
    }

    pub fn table_csv(&mut self) -> Option<String> {
        let (cid, ..) = self.cur_table()?;
        let p = self.cur_page()?;
        match p.items.iter().find(|x| x.id == cid).map(|x| &x.body) {
            Some(Body::Table { cells, .. }) => Some(csv(&cells.iter().map(|r| r.iter().map(|c| resolve(c, &p.maths, |m| crate::math::to_text(m))).collect()).collect::<Vec<Vec<String>>>())),
            _ => None,
        }
    }

    pub fn toggle_pane(&mut self, pane: RightPanel) {
        self.right = if self.right == pane { RightPanel::None } else { pane };
    }
}

/// Jede Zeile wird ein Absatz, die Zellen durch Tabulatoren getrennt.
pub fn table_to_paras(cells: &[Vec<String>]) -> Vec<Paragraph> {
    cells.iter().map(|r| Paragraph::new(&r.join("\t"))).collect()
}

/// Zeilen mit Tabulator, Semikolon oder Komma als Trenner werden Zellen.
pub fn paras_to_cells(paras: &[Paragraph]) -> Option<Vec<Vec<String>>> {
    let lines: Vec<&str> = paras.iter().map(|p| p.text.as_str()).filter(|t| !t.trim().is_empty()).collect();
    let sep = ['\t', ';', ','].into_iter().find(|s| lines.iter().any(|l| l.contains(*s)))?;
    let mut rows: Vec<Vec<String>> = lines.iter().map(|l| l.split(sep).map(|c| c.trim().to_string()).collect()).collect();
    let cols = rows.iter().map(Vec::len).max()?;
    rows.iter_mut().for_each(|r| r.resize(cols, String::new()));
    Some(rows)
}

impl App {
    pub fn table_to_text(&mut self) {
        let Some((cid, ..)) = self.cur_table() else {
            self.status = "Klicke zuerst in eine Tabellenzelle".into();
            return;
        };
        let Some(c) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)) else { return };
        if let Body::Table { cells, .. } = &c.body {
            c.body = Body::Text { paras: table_to_paras(cells) };
            self.reset_focus();
        }
    }

    pub fn text_to_table(&mut self) {
        let cid = self.target_para().map(|t| t.0).or(self.selected);
        let Some(c) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| Some(c.id) == cid)) else {
            self.status = "Klicke zuerst in den Text".into();
            return;
        };
        let Body::Text { paras } = &c.body else { return };
        let Some(cells) = paras_to_cells(paras) else {
            self.status = "Trenne die Spalten mit Tabulator, Semikolon oder Komma".into();
            return;
        };
        let widths = vec![120.0; cells[0].len()];
        c.w = widths.iter().sum();
        c.body = Body::Table { cells, widths, borders: true, style: Default::default() };
        self.reset_focus();
    }
}

pub fn open_path(p: &Path) -> bool {
    if !p.exists() {
        return false;
    }
    let tool = if cfg!(target_os = "macos") { "open" } else if cfg!(target_os = "windows") { "explorer" } else { "xdg-open" };
    std::process::Command::new(tool).arg(p).spawn().is_ok()
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Version {
    pub at: i64,
    pub page: Page,
}

pub fn size_text(n: u64) -> String {
    let s = match n {
        0..=999 => return format!("{n} Byte"),
        1_000..=999_999 => format!("{:.0} KB", n as f64 / 1e3),
        _ => format!("{:.1} MB", n as f64 / 1e6),
    };
    s.replace('.', ",")
}

/// Writes the whole library as it was at the start of the day into `sicherungen`.
pub fn daily_backup(dir: &Path, lib: &crate::model::Library, keep: u32) {
    let newest = newest_page_change(dir);
    dated_backup(&dir.join("sicherungen"), lib, keep, newest);
    if let Some(second) = &lib.settings.backup_dir {
        // Nur in einen vorhandenen Ordner: ein abgezogenes Laufwerk wird nicht nachgebaut.
        let second = Path::new(second);
        if second.is_dir() {
            dated_backup(second, lib, keep, newest);
        }
    }
}

/// The newest change time among the page files and the index.
fn newest_page_change(dir: &Path) -> Option<std::time::SystemTime> {
    let root = dir.join("bibliothek");
    std::fs::read_dir(root.join("seiten"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .chain(std::fs::metadata(root.join("index.json")).and_then(|m| m.modified()).ok())
        .max()
}

/// Eine Sicherung je Tag in `out`. Hat sich die Bibliothek nach der heutigen Sicherung noch lange
/// geändert (mehr als 6 Stunden später, etwa bei einer App, die tagelang läuft), kommt eine zweite,
/// `<Tag>-spaeter.json`, die bei jedem solchen Anlass ersetzt wird.
fn dated_backup(out: &Path, lib: &crate::model::Library, keep: u32, newest: Option<std::time::SystemTime>) {
    let _ = std::fs::create_dir_all(out);
    let today = out.join(format!("{}.json", chrono::Local::now().format("%Y-%m-%d")));
    if today.exists() {
        let made = std::fs::metadata(&today).and_then(|m| m.modified()).ok();
        let stale = matches!((made, newest), (Some(m), Some(n)) if n > m + std::time::Duration::from_secs(6 * 3600));
        if stale {
            let later = out.join(format!("{}-spaeter.json", chrono::Local::now().format("%Y-%m-%d")));
            if let Ok(json) = serde_json::to_vec(lib) {
                crate::safety::note_err(crate::store::write_atomic(&later, &json), "Zweite Tagessicherung schreiben");
            }
        }
        return;
    }
    let Ok(json) = serde_json::to_vec(lib) else { return };
    if crate::store::write_atomic(&today, &json).is_err() {
        return;
    }
    // A backup that cannot be read again is none: it goes, so the next start tries once more.
    if std::fs::read(&today).ok().and_then(|d| serde_json::from_slice::<crate::model::Library>(&d).ok()).is_none() {
        let _ = std::fs::remove_file(&today);
        return;
    }
    // The last `keep` days are kept. Only files with a date for a name are ever touched.
    let mut days: Vec<_> = std::fs::read_dir(out)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json") && p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()))
        .collect();
    days.sort();
    for old in days.iter().take(days.len().saturating_sub(keep.max(1) as usize)) {
        crate::safety::note_err(std::fs::remove_file(old), "Alte Sicherung entfernen");
        if let Some(stem) = old.file_stem().and_then(|s| s.to_str()) {
            let _ = std::fs::remove_file(out.join(format!("{stem}-spaeter.json")));
        }
    }
}

fn tab_cells(text: &str) -> Option<Vec<Vec<String>>> {
    let lines: Vec<&str> = text.trim_end_matches(['\n', '\r']).lines().collect();
    let cells: Vec<Vec<String>> = lines.iter().map(|l| l.split('\t').map(|c| c.trim().to_string()).collect()).collect();
    let cols = cells.first()?.len();
    // Indented text has tabs too, but not the same number of them in each line.
    (lines.len() > 1 && cols > 1 && cells.iter().all(|r| r.len() == cols) && !lines.iter().all(|l| l.starts_with('\t'))).then_some(cells)
}

fn csv(cells: &[Vec<String>]) -> String {
    let quote = |c: &String| if c.contains([';', '"', '\n']) { format!("\"{}\"", c.replace('"', "\"\"")) } else { c.clone() };
    cells.iter().map(|r| r.iter().map(quote).collect::<Vec<_>>().join(";") + "\n").collect()
}

fn number(s: &str) -> Option<f64> {
    let t: String = s.chars().filter(|c| !c.is_whitespace() && !"€$%'".contains(*c)).collect();
    if t.contains(',') { t.replace('.', "").replace(',', ".").parse().ok() } else { t.parse().ok() }
}

/// Rows become columns and columns rows.
pub fn transpose(cells: &[Vec<String>]) -> Vec<Vec<String>> {
    let cols = cells.iter().map(|r| r.len()).max().unwrap_or(0);
    (0..cols).map(|c| cells.iter().map(|r| r.get(c).cloned().unwrap_or_default()).collect()).collect()
}

/// Trims every cell and collapses runs of blanks; returns how many cells changed.
pub fn clean_cells(cells: &mut [Vec<String>]) -> usize {
    let mut n = 0;
    for cell in cells.iter_mut().flatten() {
        let t = cell.split_whitespace().collect::<Vec<_>>().join(" ");
        if t != *cell {
            *cell = t;
            n += 1;
        }
    }
    n
}

/// Removes rows below the header that repeat an earlier row (compared without regard to case); returns how many went.
pub fn dedupe_rows(cells: &mut Vec<Vec<String>>, style: &mut TableStyle) -> usize {
    let first = style.header as usize;
    let mut seen = std::collections::HashSet::new();
    let keep: Vec<bool> = cells
        .iter()
        .enumerate()
        .map(|(i, r)| i < first || seen.insert(r.iter().map(|c| c.trim().to_lowercase()).collect::<Vec<_>>()))
        .collect();
    remove_rows(cells, style, &keep)
}

/// Removes rows below the header in which every cell is empty; returns how many went.
pub fn drop_empty_rows(cells: &mut Vec<Vec<String>>, style: &mut TableStyle) -> usize {
    let first = style.header as usize;
    let keep: Vec<bool> = cells.iter().enumerate().map(|(i, r)| i < first || r.iter().any(|c| !c.trim().is_empty())).collect();
    remove_rows(cells, style, &keep)
}

fn remove_rows(cells: &mut Vec<Vec<String>>, style: &mut TableStyle, keep: &[bool]) -> usize {
    let gone = keep.iter().filter(|k| !**k).count();
    if gone == 0 || gone == cells.len() {
        return 0;
    }
    style.spans.clear();
    style.fit(cells.len(), cells.first().map_or(0, |r| r.len()));
    let mut i = 0;
    cells.retain(|_| {
        i += 1;
        keep[i - 1]
    });
    let mut j = 0;
    style.cells.retain(|_| {
        j += 1;
        keep.get(j - 1).copied().unwrap_or(true)
    });
    gone
}

/// Sorts whole rows by one column: numbers by value, text by the alphabet, empty cells last.
pub fn sort_rows(cells: &mut Vec<Vec<String>>, style: &mut TableStyle, col: usize, down: bool) {
    use std::cmp::Ordering;
    let first = style.header as usize;
    if cells.len() <= first {
        return;
    }
    let fold = |s: &str| s.to_lowercase().replace('ä', "a").replace('ö', "o").replace('ü', "u").replace('ß', "ss");
    let mut order: Vec<usize> = (first..cells.len()).collect();
    order.sort_by(|a, b| {
        let (x, y) = (cells[*a][col].trim(), cells[*b][col].trim());
        let o = match (x.is_empty(), y.is_empty()) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Greater,
            (false, true) => return Ordering::Less,
            _ => match (number(x), number(y)) {
                (Some(p), Some(q)) => p.total_cmp(&q),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                _ => fold(x).cmp(&fold(y)),
            },
        };
        if down { o.reverse() } else { o }
    });
    let all: Vec<usize> = (0..first).chain(order).collect();
    *cells = all.iter().map(|i| cells[*i].clone()).collect();
    style.cells = all.iter().map(|i| style.cells.get(*i).cloned().unwrap_or_default()).collect();
}

// ---------------------------------------------------------------- shapes

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShapeKind {
    Line,
    Arrow,
    Rect,
    Ellipse,
    Triangle,
    Diamond,
    Rounded,
    Pentagon,
    Hexagon,
    Star,
    Axes,
}

impl ShapeKind {
    pub const ALL: [(ShapeKind, &'static str); 11] = [
        (ShapeKind::Line, "Linie"),
        (ShapeKind::Arrow, "Pfeil"),
        (ShapeKind::Rect, "Rechteck"),
        (ShapeKind::Ellipse, "Ellipse"),
        (ShapeKind::Triangle, "Dreieck"),
        (ShapeKind::Diamond, "Raute"),
        (ShapeKind::Rounded, "Abgerundetes Rechteck"),
        (ShapeKind::Pentagon, "Fünfeck"),
        (ShapeKind::Hexagon, "Sechseck"),
        (ShapeKind::Star, "Stern"),
        (ShapeKind::Axes, "Koordinatensystem"),
    ];

    /// The outline between two corners. `even` (⇧) gives circles, squares and lines in steps of 15°.
    pub fn points(self, a: [f32; 2], mut b: [f32; 2], even: bool) -> Vec<[f32; 2]> {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        if even {
            if matches!(self, ShapeKind::Line | ShapeKind::Arrow) {
                let step = std::f32::consts::PI / 12.0;
                let (len, ang) = (dx.hypot(dy), (dy.atan2(dx) / step).round() * step);
                b = [a[0] + len * ang.cos(), a[1] + len * ang.sin()];
            } else {
                let m = dx.abs().max(dy.abs());
                b = [a[0] + m.copysign(dx), a[1] + m.copysign(dy)];
            }
        }
        let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        match self {
            ShapeKind::Line => vec![a, b],
            ShapeKind::Arrow => arrow(a, b),
            ShapeKind::Rect => vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]],
            ShapeKind::Triangle => vec![[cx, y0], [x1, y1], [x0, y1], [cx, y0]],
            ShapeKind::Diamond => vec![[cx, y0], [x1, cy], [cx, y1], [x0, cy], [cx, y0]],
            ShapeKind::Ellipse => (0..=72)
                .map(|i| {
                    let t = i as f32 / 72.0 * std::f32::consts::TAU;
                    [cx + (x1 - x0) / 2.0 * t.cos(), cy + (y1 - y0) / 2.0 * t.sin()]
                })
                .collect(),
            ShapeKind::Rounded => {
                let r = ((x1 - x0).min(y1 - y0) * 0.22).min(24.0);
                // Vier Viertelkreise; die Geraden ergeben sich dazwischen.
                let mut v: Vec<[f32; 2]> = [(x1 - r, y0 + r, -90.0f32), (x1 - r, y1 - r, 0.0), (x0 + r, y1 - r, 90.0), (x0 + r, y0 + r, 180.0)]
                    .into_iter()
                    .flat_map(|(x, y, from)| (0..=8).map(move |i| (from + i as f32 * 11.25).to_radians()).map(move |t| [x + r * t.cos(), y + r * t.sin()]))
                    .collect();
                v.push(v[0]);
                v
            }
            ShapeKind::Pentagon | ShapeKind::Hexagon | ShapeKind::Star => {
                let (n, inner) = match self {
                    ShapeKind::Pentagon => (5, 1.0),
                    ShapeKind::Hexagon => (6, 1.0),
                    _ => (10, 0.42),
                };
                // Die Spitze zeigt nach oben, beim Sechseck liegt eine zur Seite.
                let turn = if self == ShapeKind::Hexagon { 0.0 } else { -std::f32::consts::FRAC_PI_2 };
                (0..=n)
                    .map(|i| {
                        let t = turn + (i % n) as f32 / n as f32 * std::f32::consts::TAU;
                        let k = if i % n % 2 == 1 { inner } else { 1.0 };
                        [cx + (x1 - x0) / 2.0 * k * t.cos(), cy + (y1 - y0) / 2.0 * k * t.sin()]
                    })
                    .collect()
            }
            ShapeKind::Axes => {
                let mut v = arrow([x0, cy], [x1, cy]);
                v.extend([[x1, cy], [cx, cy], [cx, y1]]);
                v.extend(arrow([cx, y1], [cx, y0]));
                v
            }
        }
    }
}

fn arrow(a: [f32; 2], b: [f32; 2]) -> Vec<[f32; 2]> {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    let ang = (b[1] - a[1]).atan2(b[0] - a[0]);
    let h = (len * 0.25).min(13.0);
    let barb = |d: f32| [b[0] - h * (ang + d).cos(), b[1] - h * (ang + d).sin()];
    vec![a, b, barb(0.45), b, barb(-0.45), b]
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn off_line(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let l = far(a, b);
    if l < 1e-3 {
        return far(p, a);
    }
    ((b[0] - a[0]) * (a[1] - p[1]) - (a[0] - p[0]) * (b[1] - a[1])).abs() / l
}

/// Drops all points closer than `eps` to the simplified line (Ramer–Douglas–Peucker).
fn simplify(p: &[[f32; 2]], eps: f32) -> Vec<[f32; 2]> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let (i, d) = (1..p.len() - 1).map(|i| (i, off_line(p[i], a, b))).fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
    if d <= eps {
        return vec![a, b];
    }
    let mut l = simplify(&p[..=i], eps);
    l.pop();
    l.extend(simplify(&p[i..], eps));
    l
}

/// A neat shape for a roughly drawn one, or nothing if it looks like none.
pub fn recognize(p: &[[f32; 2]]) -> Option<Vec<[f32; 2]>> {
    if p.len() < 5 {
        return None;
    }
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for q in p {
        (x0, x1, y0, y1) = (x0.min(q[0]), x1.max(q[0]), y0.min(q[1]), y1.max(q[1]));
    }
    let diag = (x1 - x0).hypot(y1 - y0);
    if diag < 28.0 {
        return None;
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let chord = far(a, b);
    if chord > 0.8 * diag {
        let bend = p.iter().map(|q| off_line(*q, a, b)).fold(0.0, f32::max);
        if bend > 0.05 * chord {
            return None;
        }
        // Nearly level or upright lines become exactly that.
        let (mut a, mut b) = (a, b);
        if (a[1] - b[1]).abs() < 0.06 * chord {
            let y = (a[1] + b[1]) / 2.0;
            (a[1], b[1]) = (y, y);
        } else if (a[0] - b[0]).abs() < 0.06 * chord {
            let x = (a[0] + b[0]) / 2.0;
            (a[0], b[0]) = (x, x);
        }
        return Some(vec![a, b]);
    }
    if chord > 0.25 * diag || (x1 - x0).min(y1 - y0) < 0.1 * diag {
        return None;
    }
    let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let miss = p.iter().map(|q| (((q[0] - cx) / rx).hypot((q[1] - cy) / ry) - 1.0).abs()).sum::<f32>() / p.len() as f32;
    if miss < 0.085 {
        let round = (rx - ry).abs() < 0.12 * rx.max(ry);
        let (rx, ry) = if round { ((rx + ry) / 2.0, (rx + ry) / 2.0) } else { (rx, ry) };
        return Some(ShapeKind::Ellipse.points([cx - rx, cy - ry], [cx + rx, cy + ry], false));
    }
    // Start at the point farthest from the middle: that is a corner for sure.
    let start = (0..p.len()).max_by(|i, j| far(p[*i], [cx, cy]).total_cmp(&far(p[*j], [cx, cy])))?;
    let mut ring: Vec<[f32; 2]> = p[start..].iter().chain(&p[..=start]).copied().collect();
    ring = simplify(&ring, 0.09 * diag);
    ring.pop();
    if ring.len() != 3 && ring.len() != 4 {
        return None;
    }
    if ring.len() == 4 {
        let near = |q: [f32; 2], x: f32, y: f32| (q[0] - x).abs() < 0.3 * rx && (q[1] - y).abs() < 0.3 * ry;
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let sides = [(cx, y0), (x1, cy), (cx, y1), (x0, cy)];
        if corners.iter().all(|c| ring.iter().any(|q| near(*q, c.0, c.1))) {
            return Some(ShapeKind::Rect.points([x0, y0], [x1, y1], false));
        }
        if sides.iter().all(|c| ring.iter().any(|q| near(*q, c.0, c.1))) {
            return Some(ShapeKind::Diamond.points([x0, y0], [x1, y1], false));
        }
    }
    ring.push(ring[0]);
    Some(ring)
}

#[cfg(test)]
mod tests {
    #[test]
    fn table_cleanup() {
        let t = vec![vec!["a".to_string(), "b".into(), "c".into()], vec!["d".into(), "e".into(), "f".into()]];
        assert_eq!(transpose(&t), vec![vec!["a", "d"], vec!["b", "e"], vec!["c", "f"]]);
        let mut cells: Vec<Vec<String>> = [["Name", "Wert"], ["a", "1"], ["  A ", "1"], ["", ""], ["b", " 2   x"]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        let mut st = TableStyle { header: true, ..Default::default() };
        assert_eq!(clean_cells(&mut cells), 2);
        assert_eq!(cells[4][1], "2 x");
        assert_eq!(dedupe_rows(&mut cells, &mut st), 1);
        assert_eq!(cells.len(), 4);
        assert_eq!(drop_empty_rows(&mut cells, &mut st), 1);
        assert_eq!(cells.len(), 3);
        assert_eq!(cells[0][0], "Name");
        assert_eq!(st.cells.len(), 3);
    }

    use super::*;

    /// A shape as a hand would draw it: many points, all a little off.
    fn wobbly(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
        let mut out = vec![];
        for w in corners.windows(2) {
            let n = (far(w[0], w[1]) / 4.0).ceil().max(1.0) as usize;
            for i in 0..n {
                let t = i as f32 / n as f32;
                let k = out.len() as f32;
                out.push([w[0][0] + (w[1][0] - w[0][0]) * t + 2.0 * (k * 0.7).sin(), w[0][1] + (w[1][1] - w[0][1]) * t + 2.0 * (k * 1.1).cos()]);
            }
        }
        out
    }

    #[test]
    fn shapes_are_recognized() {
        let n = |k: ShapeKind| recognize(&wobbly(&k.points([100.0, 100.0], [260.0, 200.0], false))).map(|v| v.len());
        assert_eq!(n(ShapeKind::Line), Some(2));
        assert_eq!(n(ShapeKind::Rect), Some(5));
        assert_eq!(n(ShapeKind::Diamond), Some(5));
        assert_eq!(n(ShapeKind::Triangle), Some(4));
        assert_eq!(n(ShapeKind::Ellipse), Some(73));
        let scribble: Vec<[f32; 2]> = (0..80).map(|i| [i as f32 * 2.0, 60.0 * (i as f32 * 0.6).sin()]).collect();
        assert!(recognize(&scribble).is_none());
    }

    #[test]
    fn templates_build_and_groups_stay_together() {
        let mut groups: Vec<&str> = TEMPLATES.iter().map(|t| t.group).collect();
        groups.dedup();
        let mut unique = groups.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), groups.len());
        let mut lib = Library::sample();
        for t in TEMPLATES {
            let mut b = Builder { lib: &mut lib, page: Page::new(0, "") };
            (t.build)(&mut b);
        }
    }

    #[test]
    fn tables_sort_and_export() {
        let row = |s: &str| s.split('|').map(String::from).collect::<Vec<_>>();
        let mut t = vec![row("Name|Preis"), row("B|10,5"), row("Ä|9"), row("c|"), row("a|1.200")];
        let mut st = TableStyle { header: true, cells: vec![], spans: vec![], cond: vec![], rich: vec![] };
        sort_rows(&mut t, &mut st, 1, false);
        assert_eq!(t.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), ["Name", "a", "Ä", "B", "c"]);
        sort_rows(&mut t, &mut st, 0, false);
        assert_eq!(t[4][0], "c");
        assert_eq!(csv(&[row("a;b|c\"d")]), "\"a;b\";\"c\"\"d\"\n");
        assert_eq!(tab_cells("a\tb\n1\t2\n").map(|c| c.len()), Some(2));
        assert!(tab_cells("fn x\n\tlet y").is_none());
    }
}

#[cfg(test)]
mod section_template_tests {
    use crate::model::*;

    #[test]
    fn new_pages_start_with_the_sections_template() {
        let mut lib = Library::sample();
        let sid = lib.notebooks[0].sections[0].id;
        let mut own = Page::new(lib.new_id(), "Protokoll");
        own.items.push(Container { id: lib.new_id(), x: 1.0, y: 2.0, w: 300.0, body: Body::Text { paras: vec![Paragraph::new("Teilnehmer")] } });
        let old = own.items[0].id;
        lib.templates.push(own);
        let mut page = Page::new(lib.new_id(), "");
        lib.apply_section_template(sid, &mut page);
        assert!(page.items.is_empty());
        lib.secmeta.entry(sid).or_default().template = Some("o:Protokoll".into());
        lib.apply_section_template(sid, &mut page);
        assert_eq!(page.items.len(), 1);
        assert_ne!(page.items[0].id, old);
    }
}

#[cfg(test)]
mod table_text_tests {
    use super::*;

    #[test]
    fn text_and_tables_convert_both_ways() {
        let cells = paras_to_cells(&[Paragraph::new("a; b"), Paragraph::new(""), Paragraph::new("c")]).unwrap();
        assert_eq!(cells, [["a", "b"], ["c", ""]]);
        assert_eq!(table_to_paras(&cells)[0].text, "a\tb");
        assert!(paras_to_cells(&[Paragraph::new("nur ein Satz")]).is_none());
    }
}

impl App {
    /// All #keywords of the library with the number of pages that use them, most used first.
    pub fn all_hashtags(&self) -> Vec<(String, usize)> {
        let mut count: std::collections::BTreeMap<String, usize> = Default::default();
        for nb in &self.lib.notebooks {
            for sec in &nb.sections {
                for page in &sec.pages {
                    let text = page.all_text();
                    let mut seen: std::collections::BTreeSet<String> = Default::default();
                    for (a, b) in crate::richtext::hashtag_ranges(&text) {
                        seen.insert(text.chars().skip(a).take(b - a).collect::<String>().to_lowercase());
                    }
                    for t in seen {
                        *count.entry(t).or_default() += 1;
                    }
                }
            }
        }
        let mut v: Vec<_> = count.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }
}
