//! CSV-Dateien lesen und als Tabelle auf die Seite legen.

use crate::app::App;
use crate::model::*;
use std::path::Path;

/// Mehr Zellen bremsen die Seite spürbar.
const MAX_CELLS: usize = 5000;

/// UTF-8 (mit oder ohne BOM); sonst Latin-1, wie ältere Tabellenprogramme speichern.
fn decode(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
        Err(_) => bytes.iter().map(|b| *b as char).collect(),
    }
}

/// Das Trennzeichen, das in der ersten Zeile am häufigsten außerhalb von Anführungszeichen steht.
fn delimiter(text: &str) -> char {
    let mut n = [0usize; 3];
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\n' if !quoted => break,
            ';' if !quoted => n[0] += 1,
            '\t' if !quoted => n[1] += 1,
            ',' if !quoted => n[2] += 1,
            _ => {}
        }
    }
    // Bei Gleichstand gewinnt das Semikolon, dann der Tabulator.
    let best = (0..3).rev().max_by_key(|i| n[*i]).unwrap_or(0);
    [';', '\t', ','][best]
}

/// Zeilen und Zellen; alle Zeilen sind gleich lang. Leere Zeilen am Ende fallen weg.
pub fn parse(text: &str) -> Vec<Vec<String>> {
    let sep = delimiter(text);
    let mut rows: Vec<Vec<String>> = vec![];
    let (mut row, mut cell, mut quoted) = (vec![], String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    cell.push('"');
                }
                '"' => quoted = false,
                '\r' => {}
                _ => cell.push(c),
            }
        } else if c == '"' && cell.is_empty() {
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut cell));
        } else if c == '\n' {
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
        } else if c != '\r' {
            cell.push(c);
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    while rows.last().is_some_and(|r| r.iter().all(|c| c.is_empty())) {
        rows.pop();
    }
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    rows.iter_mut().for_each(|r| r.resize(cols, String::new()));
    rows
}

impl App {
    pub fn choose_csv(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv", "tsv", "txt"]).pick_file() {
            self.import_csv(&path);
        }
    }

    pub fn import_csv(&mut self, path: &Path) {
        if self.cur_page().is_none() || self.cur_section().is_some_and(|s| self.is_locked(s.id)) {
            self.status = "Öffne zuerst eine Seite".into();
            return;
        }
        let Some(bytes) = crate::importer::read_limited(path) else {
            self.status = "Datei konnte nicht gelesen werden".into();
            return;
        };
        let cells = parse(&decode(&bytes));
        let cols = cells.first().map(Vec::len).unwrap_or(0);
        if cols == 0 {
            self.status = "Die Datei enthält keine Tabelle".into();
            return;
        }
        if cells.len() * cols > MAX_CELLS {
            self.status = format!("Zu groß für eine Tabelle ({} Zeilen, {cols} Spalten). Hänge sie als Datei an.", cells.len());
            return;
        }
        let id = self.lib.new_id();
        let y = self.below_all();
        let w = (640.0 / cols as f32).clamp(70.0, 160.0);
        let rows = cells.len();
        let Some(page) = self.cur_page_mut() else { return };
        let style = TableStyle { header: true, cells: vec![], spans: vec![], cond: vec![], rich: vec![] };
        page.items.push(Container { id, x: 48.0, y, w: w * cols as f32, body: Body::Table { cells, widths: vec![w; cols], borders: true, style } });
        self.status = format!("Tabelle mit {rows} Zeilen eingefügt");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_common_files() {
        assert_eq!(parse("a;b;c\r\n1,5;\"x;y\";\r\n\r\n"), [["a", "b", "c"], ["1,5", "x;y", ""]]);
        assert_eq!(parse("name,note\n\"Meier, A\",\"sagt \"\"ja\"\"\nzweite Zeile\""), [["name", "note"], ["Meier, A", "sagt \"ja\"\nzweite Zeile"]]);
        assert_eq!(parse("a\tb\n1\n"), [["a", "b"], ["1", ""]]);
        assert_eq!(parse("nur eine Spalte\nzwei"), [["nur eine Spalte"], ["zwei"]]);
        assert!(parse("").is_empty());
        assert_eq!(decode(b"\xef\xbb\xbfa"), "a");
        assert_eq!(decode(b"gr\xfcn"), "grün");
    }
}
