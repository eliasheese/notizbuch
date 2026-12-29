//! Markdown-Dateien und -Ordner als Seiten einlesen.

use crate::app::App;
use crate::model::*;
use std::path::{Path, PathBuf};

/// Ein Stück der Datei, das ein eigenes Notizfeld wird.
#[derive(Debug, PartialEq)]
pub enum Block {
    Text(Vec<Paragraph>),
    Table(Vec<Vec<String>>),
    Image(String),
}

/// Zeichenformate aus `**fett**`, `*kursiv*`, `~~gestrichen~~`, `` `Code` `` und `[Text](Adresse)`.
pub fn inline(text: &str) -> (String, Vec<CharFmt>) {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut fmt) = (String::new(), vec![]);
    let mut cur = CharFmt::default();
    let (mut bold, mut italic, mut strike) = (false, false, false);
    let word = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(|x| x.is_alphanumeric());
    // Steht das Zeichen weiter hinten noch einmal? Sonst ist es gewöhnlicher Text.
    let closes = |from: usize, mark: &str| {
        let m: Vec<char> = mark.chars().collect();
        (from..c.len()).any(|i| c[i..].starts_with(&m) && i > 0 && !c[i - 1].is_whitespace())
    };
    let mut i = 0;
    while i < c.len() {
        let two: String = c[i..(i + 2).min(c.len())].iter().collect();
        let mut push = |ch: char, f: CharFmt| {
            out.push(ch);
            fmt.push(f);
        };
        if c[i] == '\\' && c.get(i + 1).is_some_and(|x| x.is_ascii_punctuation()) {
            push(c[i + 1], cur);
            i += 2;
        } else if c[i] == '`' && c[i + 1..].contains(&'`') {
            let end = i + 1 + c[i + 1..].iter().position(|x| *x == '`').unwrap_or(0);
            c[i + 1..end].iter().for_each(|x| push(*x, cur));
            i = end + 1;
        } else if (two == "**" || two == "__") && (bold || closes(i + 2, &two)) {
            bold = !bold;
            cur.bold = bold;
            i += 2;
        } else if two == "~~" && (strike || closes(i + 2, "~~")) {
            strike = !strike;
            cur.strike = strike;
            i += 2;
        } else if (c[i] == '*' && (italic || c.get(i + 1).is_some_and(|x| !x.is_whitespace()) && closes(i + 1, "*")))
            || (c[i] == '_' && (italic && !word(Some(i + 1)) || !italic && !word(i.checked_sub(1)) && closes(i + 1, "_")))
        {
            italic = !italic;
            cur.italic = italic;
            i += 1;
        } else if c[i] == '[' && c.get(i + 1) != Some(&'[') {
            let close = c[i..].iter().position(|x| *x == ']').map(|p| i + p);
            let link = close.filter(|p| c.get(p + 1) == Some(&'(')).and_then(|p| c[p..].iter().position(|x| *x == ')').map(|q| (p, p + q)));
            match link {
                Some((p, q)) => {
                    let label: String = c[i + 1..p].iter().collect();
                    let url: String = c[p + 2..q].iter().collect();
                    let shown = if label.is_empty() || label == url { url } else { format!("{label} ({url})") };
                    shown.chars().for_each(|x| push(x, cur));
                    i = q + 1;
                }
                None => {
                    push('[', cur);
                    i += 1;
                }
            }
        } else {
            push(c[i], cur);
            i += 1;
        }
    }
    (out, fmt)
}

fn paragraph(text: &str) -> Paragraph {
    let (text, fmt) = inline(text);
    let mut p = Paragraph::new(&text);
    p.fmt = fmt;
    p
}

fn table_row(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    inner.replace("\\|", "\u{1}").split('|').map(|c| inline(c.trim().replace('\u{1}', "|").as_str()).0).collect()
}

fn image(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("![")?;
    let (_, target) = rest.split_once("](")?;
    target.strip_suffix(')').map(|t| t.trim_matches(['<', '>']).replace("%20", " "))
}

/// Die erste Überschrift `# …` wird der Titel.
pub fn parse(source: &str) -> (Option<String>, Vec<Block>) {
    let mut title = None;
    let mut blocks: Vec<Block> = vec![];
    let mut paras: Vec<Paragraph> = vec![];
    let mut lines = source.trim_start_matches('\u{feff}').lines().peekable();
    // Kopfbereich zwischen `---` (Angaben für andere Programme) überspringen.
    if lines.peek() == Some(&"---") {
        lines.next();
        lines.by_ref().find(|l| *l == "---");
    }
    let flush = |paras: &mut Vec<Paragraph>, blocks: &mut Vec<Block>| {
        while paras.last().is_some_and(|p| p.text.is_empty() && p.list == ListKind::None && p.tags.is_empty()) {
            paras.pop();
        }
        if !paras.is_empty() {
            blocks.push(Block::Text(std::mem::take(paras)));
        }
    };
    let mut code = false;
    let mut code_lang = 0u8;
    while let Some(line) = lines.next() {
        let t = line.trim_start();
        if t.starts_with("```") {
            code = !code;
            if code {
                code_lang = crate::syntax::lang_from_name(t.trim_start_matches('`'));
            }
            continue;
        }
        if code {
            let mut p = Paragraph::new(line);
            p.style = ParaStyle::Code;
            p.lang = code_lang;
            paras.push(p);
            continue;
        }
        let spaces = line.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 2 } else { 1 }).sum::<usize>();
        let hashes = t.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
            let text = t[hashes..].trim().trim_end_matches('#').trim();
            if hashes == 1 && title.is_none() && blocks.is_empty() && paras.is_empty() {
                title = Some(inline(text).0);
                continue;
            }
            let mut p = paragraph(text);
            p.style = [ParaStyle::H1, ParaStyle::H2, ParaStyle::H3, ParaStyle::H4, ParaStyle::H5, ParaStyle::H6][hashes - 1];
            paras.push(p);
        } else if t.starts_with('|') && lines.peek().is_some_and(|n| n.contains("---") && n.trim().starts_with('|')) {
            flush(&mut paras, &mut blocks);
            let mut rows = vec![table_row(t)];
            lines.next();
            while lines.peek().is_some_and(|n| n.trim().starts_with('|')) {
                rows.push(table_row(lines.next().unwrap_or("")));
            }
            let cols = rows.iter().map(Vec::len).max().unwrap_or(1);
            rows.iter_mut().for_each(|r| r.resize(cols, String::new()));
            blocks.push(Block::Table(rows));
        } else if let Some(target) = image(t) {
            flush(&mut paras, &mut blocks);
            blocks.push(Block::Image(target));
        } else if matches!(t, "---" | "***" | "___") {
            let mut p = Paragraph::new("");
            p.rule = true;
            paras.push(p);
        } else if t.is_empty() {
            if paras.last().is_some_and(|p| !p.text.is_empty()) {
                paras.push(Paragraph::new(""));
            }
        } else {
            let (mut rest, mut list, mut style) = (t, ListKind::None, ParaStyle::Normal);
            let digits = t.chars().take_while(char::is_ascii_digit).count();
            if let Some(r) = ["- ", "* ", "+ "].iter().find_map(|m| t.strip_prefix(m)) {
                (rest, list) = (r, ListKind::Bullet);
            } else if digits > 0 && (t[digits..].starts_with(". ") || t[digits..].starts_with(") ")) {
                (rest, list) = (&t[digits + 2..], ListKind::Number);
            } else if let Some(r) = t.strip_prefix('>') {
                (rest, style) = (r.trim_start(), ParaStyle::Quote);
            }
            let mut done = None;
            for (mark, d) in [("[ ] ", false), ("[x] ", true), ("[X] ", true)] {
                if let Some(r) = rest.strip_prefix(mark).filter(|_| list != ListKind::None) {
                    (rest, done, list) = (r, Some(d), ListKind::None);
                }
            }
            // Eine Leerzeile direkt vor einem Listenpunkt ist nur Abstand im Quelltext.
            if list != ListKind::None && paras.last().is_some_and(|p| p.text.is_empty()) && paras.len() > 1 && paras[paras.len() - 2].list == list {
                paras.pop();
            }
            let mut p = paragraph(rest);
            p.list = list;
            p.style = style;
            p.indent = (spaces / 2).min(8) as u8;
            if let Some(done) = done {
                p.tags.push(Tag { kind: 0, done, due: None });
            }
            paras.push(p);
        }
    }
    flush(&mut paras, &mut blocks);
    (title, blocks)
}

/// `$…$` wird wie beim Einfügen zur Formel; die übrigen Zeichen behalten ihr Format.
fn formulas_in(page: &mut Page, p: &mut Paragraph) {
    if p.style == ParaStyle::Code {
        return;
    }
    p.normalize();
    let mut from = 0;
    loop {
        let chars: Vec<char> = p.text.chars().collect();
        let Some(a) = (from..chars.len()).find(|&i| chars[i] == '$') else { return };
        let Some(b) = (a + 1..chars.len()).find(|&i| chars[i] == '$') else { return };
        let inner: String = chars[a + 1..b].iter().collect();
        let mathy = inner.contains(['\\', '^', '_', '{', '=']) && !inner.starts_with(' ') && !inner.ends_with(' ');
        match mathy.then(|| page.add_math(crate::mathtex::parse(&inner))).flatten() {
            Some(ch) => {
                let fmt = p.fmt[a];
                p.text.replace_range(char_to_byte(&p.text, a)..char_to_byte(&p.text, b + 1), &ch.to_string());
                p.fmt.splice(a..b + 1, [fmt]);
                from = a + 1;
            }
            // Vielleicht öffnet das zweite Zeichen die Formel (Geldbeträge).
            None => from = b,
        }
    }
}

/// Alle importierbaren Dateien im Ordner und darunter, nach Namen sortiert, je Ordner gesammelt.
fn folder_files(dir: &Path, depth: u8, rel: &mut Vec<String>, out: &mut Vec<(Vec<String>, Vec<PathBuf>)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    entries.sort();
    let mut here = vec![];
    for p in &entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        // Verknüpfungen auf Ordner nicht verfolgen, sie können im Kreis führen.
        if name.starts_with('.') {
            continue;
        } else if std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()) {
            continue;
        } else if crate::importer::supported(p) {
            here.push(p.clone());
        }
    }
    if !here.is_empty() {
        out.push((rel.clone(), here));
    }
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if !name.starts_with('.') && depth < 6 && std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
            rel.push(name);
            folder_files(&p, depth + 1, rel, out);
            rel.pop();
        }
    }
}

impl App {
    pub fn choose_markdown(&mut self) {
        if let Some(files) = crate::fd::FileDialog::new().add_filter("Dokumente und Bilder", &crate::importer::EXTENSIONS).pick_files() {
            self.import_markdown(&files);
        }
    }

    pub fn choose_markdown_folder(&mut self) {
        let Some(dir) = crate::fd::FileDialog::new().pick_folder() else { return };
        self.import_markdown_folder(&dir);
    }

    /// Ein Ordner wird ein neuer Abschnitt, jede Datei darin eine Seite.
    pub fn import_markdown_folder(&mut self, dir: &Path) {
        let root = dir.file_name().and_then(|n| n.to_str()).unwrap_or("Import").to_string();
        let mut groups = vec![];
        folder_files(dir, 0, &mut vec![], &mut groups);
        if groups.is_empty() {
            self.status = "In diesem Ordner liegen keine Dateien, die sich importieren lassen".into();
            return;
        }
        self.clamp_nav();
        // Jeder Ordner wird ein Abschnitt; Unterordner heißen „Ordner › Unterordner“ und liegen in der Abschnittsgruppe des Hauptordners.
        let mut made = 0;
        for (rel, files) in groups {
            let id = self.lib.new_id();
            let name = std::iter::once(root.clone()).chain(rel.iter().cloned()).collect::<Vec<_>>().join(" › ");
            let nb = &mut self.lib.notebooks[self.nb];
            let color = (nb.sections.len() + 1) % 16;
            nb.sections.push(Section { id, name, color, pages: vec![], sealed: vec![] });
            let s = nb.sections.len() - 1;
            if !rel.is_empty() {
                self.lib.secmeta.entry(id).or_default().group = root.clone();
            }
            self.go(self.nb, s, 0);
            self.import_markdown(&files);
            made += 1;
        }
        self.status = format!("{made} Abschnitt(e) aus dem Ordner angelegt");
    }

    /// Hängt die Dateien als Seiten an den offenen Abschnitt an.
    pub fn import_markdown(&mut self, files: &[PathBuf]) {
        self.clamp_nav();
        if self.cur_section().is_none_or(|s| self.is_locked(s.id)) {
            self.status = "Öffne zuerst einen entsperrten Abschnitt".into();
            return;
        }
        let (mut done, mut failed, mut pictures) = (0, 0, 0);
        let mut failed_names: Vec<String> = vec![];
        for path in files {
            if crate::importer::extension(path) == "pdf" {
                // PDF-Dateien kommen als Ausdruck auf eine eigene Seite.
                let id = self.lib.new_id();
                let title = path.file_stem().and_then(|n| n.to_str()).unwrap_or("PDF").to_string();
                if let Some((n, s)) = self.cur_section().map(|_| (self.nb, self.sec)) {
                    self.lib.notebooks[n].sections[s].pages.push(Page::new(id, &title));
                    let at = self.lib.notebooks[n].sections[s].pages.len() - 1;
                    self.go(n, s, at);
                    self.insert_pdf(path);
                    done += 1;
                }
                continue;
            }
            let Some((title, blocks)) = crate::importer::load(path) else {
                failed += 1;
                failed_names.push(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                continue;
            };
            let title = title.unwrap_or_else(|| path.file_stem().and_then(|n| n.to_str()).unwrap_or("").to_string());
            let id = self.lib.new_id();
            let mut page = Page::new(id, &title);
            let mut y = 130.0f32;
            for block in blocks {
                let cid = self.lib.new_id();
                let (body, w, h) = match block {
                    Block::Text(mut paras) => {
                        for p in &mut paras {
                            formulas_in(&mut page, p);
                        }
                        let h = paras.iter().map(|p| (p.char_len() / 85 + 1) as f32 * if p.style.is_heading() { 30.0 } else { 19.0 }).sum();
                        (Body::Text { paras }, 640.0, h)
                    }
                    Block::Table(cells) => {
                        let (rows, cols) = (cells.len(), cells[0].len());
                        let w = (640.0 / cols as f32).clamp(70.0, 200.0);
                        let style = TableStyle { header: true, cells: vec![], spans: vec![], cond: vec![], rich: vec![] };
                        (Body::Table { cells, widths: vec![w; cols], borders: true, style }, w * cols as f32, rows as f32 * 24.0)
                    }
                    Block::Image(target) => match self.copy_picture(path, &target, cid) {
                        Some((file, iw, ih)) => {
                            let w = (iw as f32).min(640.0);
                            let h = w * ih as f32 / iw.max(1) as f32;
                            (Body::Image { file, h, text: String::new(), caption: String::new() }, w, h)
                        }
                        None => {
                            pictures += 1;
                            (Body::Text { paras: vec![Paragraph::new(&format!("[Bild: {target}]"))] }, 640.0, 19.0)
                        }
                    },
                };
                page.items.push(Container { id: cid, x: 48.0, y, w, body });
                y += h + 24.0;
            }
            if let Some((n, s)) = self.cur_section().map(|_| (self.nb, self.sec)) {
                self.lib.notebooks[n].sections[s].pages.push(page);
                self.page = self.lib.notebooks[n].sections[s].pages.len() - 1;
                done += 1;
            }
        }
        self.reset_focus();
        self.status = format!("{done} Seite(n) importiert");
        if failed > 0 {
            let shown: Vec<_> = failed_names.iter().take(3).cloned().collect();
            self.status += &format!(", {failed} Datei(en) nicht lesbar ({}{})", shown.join(", "), if failed > 3 { ", …" } else { "" });
        }
        if pictures > 0 {
            self.status += &format!(", {pictures} Bild(er) nicht gefunden");
        }
    }

    /// Kopiert ein Bild, das neben der Datei liegt, in den Bilderordner. Adressen im Netz bleiben aus.
    pub(crate) fn copy_picture(&mut self, source: &Path, target: &str, cid: u64) -> Option<(String, u32, u32)> {
        if target.contains("://") {
            return None;
        }
        // Only pictures below the folder of the imported file: a foreign file must not pull in
        // private pictures from elsewhere (`../../x.png`, `/Users/...`).
        let base = source.parent()?.canonicalize().ok()?;
        let path = base.join(target.trim()).canonicalize().ok()?;
        if !path.starts_with(&base) {
            return None;
        }
        let data = crate::importer::read_limited(&path)?;
        let img = crate::io::decode_image(&data).ok()?;
        let mut png = std::io::Cursor::new(vec![]);
        img.write_to(&mut png, image::ImageFormat::Png).ok()?;
        let mut file = format!("bild-{cid}.png");
        if !self.no_save {
            let dir = self.data_dir.join("bilder");
            // In geschützten Abschnitten liegt auch das Bild verschlüsselt auf der Platte (beim Speichern).
            file = crate::store::write_new(&dir, &format!("bild-{cid}"), "png", &png.into_inner()).ok()?;
        }
        Some((file, img.width(), img.height()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_formats() {
        let (t, f) = inline("a **fett** und *kursiv*, ~~weg~~ `x_y` snake_case 2 * 3 [hier](http://a.de)");
        assert_eq!(t, "a fett und kursiv, weg x_y snake_case 2 * 3 hier (http://a.de)");
        assert_eq!(t.chars().count(), f.len());
        assert!(f[2].bold && !f[7].bold && f[11].italic && f[19].strike);
    }

    #[test]
    fn formulas_keep_formats() {
        let mut page = Page::new(1, "");
        let mut p = paragraph("5$ und $v = s/t$ sind **fett**");
        formulas_in(&mut page, &mut p);
        assert_eq!(page.maths.len(), 1);
        assert!(p.text.starts_with("5$ und ") && p.text.ends_with(" sind fett"));
        assert_eq!(p.fmt.len(), p.char_len());
        assert!(p.fmt.last().is_some_and(|f| f.bold) && !p.fmt[0].bold);
    }

    #[test]
    fn blocks() {
        let md = "---\ntags: x\n---\n# Titel\n\n## Kopf\n- eins\n  - zwei\n1. drei\n- [x] fertig\n> Zitat\n\n```\nlet x = **1**;\n```\n\n| a | b |\n|---|:-:|\n| 1 | x\\|y |\n\n![b](bild%201.png)\n";
        let (title, blocks) = parse(md);
        assert_eq!(title.as_deref(), Some("Titel"));
        let Block::Text(p) = &blocks[0] else { panic!() };
        assert_eq!(p[0].style, ParaStyle::H2);
        assert_eq!((p[1].list, p[2].indent, p[3].list), (ListKind::Bullet, 1, ListKind::Number));
        assert_eq!(p[4].tags, [Tag { kind: 0, done: true, due: None }]);
        assert_eq!(p[5].style, ParaStyle::Quote);
        assert_eq!(p.last().map(|p| (p.style, p.text.as_str())), Some((ParaStyle::Code, "let x = **1**;")));
        assert_eq!(blocks[1], Block::Table(vec![vec!["a".into(), "b".into()], vec!["1".into(), "x|y".into()]]));
        assert_eq!(blocks[2], Block::Image("bild 1.png".into()));
    }
}
