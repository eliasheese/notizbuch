//! Dateien als Seiten einlesen: Text, HTML, Word (.docx), Excel (.xlsx) und Bilder.
//! Markdown liest `markdown.rs`, PDF-Dateien setzt `io.rs` als Ausdruck ein.

use crate::markdown::{parse, Block};
use crate::model::*;
use regex::Regex;
use std::path::Path;

/// Welche Endungen sich importieren lassen.
pub const EXTENSIONS: [&str; 12] = ["md", "markdown", "txt", "html", "htm", "docx", "xlsx", "png", "jpg", "jpeg", "gif", "pdf"];

pub fn extension(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

pub fn supported(path: &Path) -> bool {
    EXTENSIONS.contains(&extension(path).as_str())
}

/// Titel und Blöcke einer Datei; `None` bei PDF (kommt als Ausdruck) und unlesbaren Dateien.
pub fn load(path: &Path) -> Option<(Option<String>, Vec<Block>)> {
    let name = || path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    match extension(path).as_str() {
        "md" | "markdown" => parse(&read_text(path)?).pipe_limited(),
        "txt" => Some((None, limited(vec![Block::Text(text_paragraphs(&read_text(path)?))]))),
        "html" | "htm" => html_blocks(&read_text(path)?).pipe_limited(),
        "docx" => Some((None, limited(docx_blocks(&read_limited(path)?)?))),
        "xlsx" => Some((None, limited(xlsx_blocks(&read_limited(path)?)?))),
        "png" | "jpg" | "jpeg" | "gif" => Some((None, vec![Block::Image(name())])),
        _ => None,
    }
}

fn text_paragraphs(text: &str) -> Vec<Paragraph> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return vec![Paragraph::new("")];
    }
    lines.into_iter().map(Paragraph::new).collect()
}

/// Ein fester Ausdruck, der nur einmal übersetzt wird (nicht für jeden Absatz neu).
macro_rules! re {
    ($pat:expr) => {{
        static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
        RE.get_or_init(|| Regex::new($pat).unwrap())
    }};
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&nbsp;", " ").replace("&amp;", "&")
}

fn strip_tags(s: &str) -> String {
    let tag = re!(r"(?s)<[^>]*>");
    unescape(&tag.replace_all(s, ""))
}

// ------------------------------------------------------------ HTML

pub fn html_blocks(html: &str) -> (Option<String>, Vec<Block>) {
    use crate::htmlparse::{parse, Node};
    let tree = parse(html);
    let mut title: Option<String> = None;
    let mut blocks: Vec<Block> = vec![];
    let mut paras: Vec<Paragraph> = vec![];

    fn flush(paras: &mut Vec<Paragraph>, blocks: &mut Vec<Block>) {
        if !paras.is_empty() {
            blocks.push(Block::Text(std::mem::take(paras)));
        }
    }
    /// Text below a node with spaces collapsed; `<br>` becomes a line break.
    fn inline(nodes: &[Node], pre: bool, out: &mut String) {
        for n in nodes {
            match n {
                Node::Text(t) => {
                    if pre {
                        out.push_str(t);
                    } else {
                        let mut last_space = out.ends_with([' ', '\n']);
                        for c in t.chars() {
                            if c.is_whitespace() {
                                if !last_space {
                                    out.push(' ');
                                }
                                last_space = true;
                            } else {
                                out.push(c);
                                last_space = false;
                            }
                        }
                    }
                }
                Node::Element { tag, children } => match tag.as_str() {
                    "br" => out.push('\n'),
                    "script" | "style" | "head" => {}
                    _ => inline(children, pre || tag == "pre", out),
                },
            }
        }
    }
    fn lines(text: &str, paras: &mut Vec<Paragraph>) {
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            paras.push(Paragraph::new(line));
        }
    }
    fn table(nodes: &[Node], rows: &mut Vec<Vec<String>>) {
        for n in nodes {
            if let Node::Element { tag, children } = n {
                match tag.as_str() {
                    "tr" => {
                        let cells: Vec<String> = children
                            .iter()
                            .filter_map(|c| match c {
                                Node::Element { tag, children } if tag == "td" || tag == "th" => {
                                    let mut s = String::new();
                                    inline(children, false, &mut s);
                                    Some(s.trim().to_string())
                                }
                                _ => None,
                            })
                            .collect();
                        if !cells.is_empty() {
                            rows.push(cells);
                        }
                    }
                    "thead" | "tbody" | "tfoot" => table(children, rows),
                    _ => {}
                }
            }
        }
    }
    fn walk(nodes: &[Node], paras: &mut Vec<Paragraph>, blocks: &mut Vec<Block>, title: &mut Option<String>, depth: usize) {
        // Loose text and inline elements between blocks collect here.
        let mut loose: Vec<Node> = vec![];
        let mut take_loose = |loose: &mut Vec<Node>, paras: &mut Vec<Paragraph>| {
            if !loose.is_empty() {
                let mut s = String::new();
                inline(loose, false, &mut s);
                lines(&s, paras);
                loose.clear();
            }
        };
        for n in nodes {
            let Node::Element { tag, children } = n else {
                loose.push(n.clone());
                continue;
            };
            match tag.as_str() {
                "script" | "style" => {}
                "head" => {
                    if title.is_none() {
                        *title = children.iter().find_map(|c| match c {
                            Node::Element { tag, .. } if tag == "title" => Some(c.text().trim().to_string()),
                            _ => None,
                        }).filter(|t| !t.is_empty());
                    }
                }
                "title" => {
                    if title.is_none() {
                        *title = Some(n.text().trim().to_string()).filter(|t| !t.is_empty());
                    }
                }
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    take_loose(&mut loose, paras);
                    let mut s = String::new();
                    inline(children, false, &mut s);
                    let text = s.replace('\n', " ").trim().to_string();
                    if !text.is_empty() {
                        let mut p = Paragraph::new(&text);
                        p.style = match tag.as_str() {
                            "h1" => ParaStyle::H1,
                            "h2" => ParaStyle::H2,
                            _ => ParaStyle::H3,
                        };
                        paras.push(p);
                    }
                }
                "li" => {
                    take_loose(&mut loose, paras);
                    // The item's own text first, then lists nested inside it.
                    let (own, nested): (Vec<Node>, Vec<Node>) = children.iter().cloned().partition(|c| !matches!(c, Node::Element { tag, .. } if tag == "ul" || tag == "ol"));
                    let mut s = String::new();
                    inline(&own, false, &mut s);
                    let text = s.replace('\n', " ").trim().to_string();
                    if !text.is_empty() {
                        let mut p = Paragraph::new(&text);
                        p.list = ListKind::Bullet;
                        paras.push(p);
                    }
                    if depth < 60 {
                        walk(&nested, paras, blocks, title, depth + 1);
                    }
                }
                "table" => {
                    take_loose(&mut loose, paras);
                    flush(paras, blocks);
                    let mut rows = vec![];
                    table(children, &mut rows);
                    if let Some(cols) = rows.iter().map(|r| r.len()).max() {
                        rows.iter_mut().for_each(|r| r.resize(cols, String::new()));
                        blocks.push(Block::Table(rows));
                    }
                }
                "pre" => {
                    take_loose(&mut loose, paras);
                    let mut s = String::new();
                    inline(children, true, &mut s);
                    lines(&s, paras);
                }
                "p" | "blockquote" | "div" | "section" | "article" | "main" | "body" | "html" | "ul" | "ol" | "header" | "footer" | "nav" | "aside" | "form" | "tbody" | "figure" | "dl" | "dd" | "dt" | "details" | "center" | "span" | "a" | "b" | "i" | "em" | "strong" | "u" | "font" | "small" | "sup" | "sub" | "code" | "label" | "figcaption" | "summary" | "cite" | "mark" | "s" | "del" | "ins" | "abbr" | "q" | "time" | "tr" | "td" | "th" | "thead" | "tfoot" => {
                    // A container holding blocks is walked; one with only inline content is a paragraph.
                    let has_block = children.iter().any(|c| matches!(c, Node::Element { tag, .. } if matches!(tag.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "ul" | "ol" | "table" | "pre" | "p" | "div" | "blockquote" | "section" | "article" | "head" | "body" | "title")));
                    if has_block && depth < 60 {
                        take_loose(&mut loose, paras);
                        walk(children, paras, blocks, title, depth + 1);
                    } else if matches!(tag.as_str(), "p" | "blockquote" | "div" | "section" | "article" | "main" | "body" | "html" | "header" | "footer" | "dd" | "dt" | "center" | "figure" | "details" | "form" | "nav" | "aside" | "figcaption" | "summary" | "tr" | "td" | "th") {
                        take_loose(&mut loose, paras);
                        let mut s = String::new();
                        inline(children, false, &mut s);
                        lines(&s, paras);
                    } else {
                        loose.push(n.clone());
                    }
                }
                _ => loose.push(n.clone()),
            }
        }
        take_loose(&mut loose, paras);
    }

    walk(&tree, &mut paras, &mut blocks, &mut title, 0);
    flush(&mut paras, &mut blocks);
    if blocks.is_empty() {
        let text: String = tree.iter().map(|n| n.text()).collect();
        blocks.push(Block::Text(text_paragraphs(text.trim())));
    }
    (title, blocks)
}

// ------------------------------------------------------------ Word

fn docx_paragraph(xml: &str) -> Option<Paragraph> {
    let run = re!(r"(?s)<w:r[ >].*?</w:r>");
    let piece = re!(r"(?s)<w:t[^>]*>(.*?)</w:t>|<w:tab/>|<w:br/>");
    let on = |rpr: &str, tag: &str| rpr.contains(&format!("<w:{tag}/>")) || (rpr.contains(&format!("<w:{tag} ")) && !rpr.contains(&format!("<w:{tag} w:val=\"0\"")) && !rpr.contains(&format!("<w:{tag} w:val=\"false\"")));
    let mut text = String::new();
    let mut marks: Vec<(usize, usize, bool, bool, bool, bool)> = vec![];
    for r in run.find_iter(xml) {
        let r = r.as_str();
        let rpr = r.split("</w:rPr>").next().filter(|_| r.contains("<w:rPr>")).unwrap_or("");
        let start = text.chars().count();
        for m in piece.captures_iter(r) {
            match m.get(1) {
                Some(t) => text.push_str(&unescape(t.as_str())),
                None => text.push(if m[0].contains("tab") { '\t' } else { '\n' }),
            }
        }
        let end = text.chars().count();
        if end > start {
            marks.push((start, end, on(rpr, "b"), on(rpr, "i"), on(rpr, "u") && !rpr.contains("w:val=\"none\""), on(rpr, "strike")));
        }
    }
    let style = re!(r#"<w:pStyle w:val="([^"]*)""#).captures(xml).map(|c| c[1].to_lowercase()).unwrap_or_default();
    let mut p = Paragraph::new(&text);
    for (a, b, bold, italic, underline, strike) in marks {
        p.format_range(a, b, |f| {
            f.bold |= bold;
            f.italic |= italic;
            f.underline |= underline;
            f.strike |= strike;
        });
    }
    p.style = match style.as_str() {
        "heading1" | "berschrift1" | "title" | "titel" => ParaStyle::H1,
        "heading2" | "berschrift2" | "subtitle" | "untertitel" => ParaStyle::H2,
        "heading3" | "berschrift3" | "heading4" | "berschrift4" => ParaStyle::H3,
        _ => ParaStyle::Normal,
    };
    if xml.contains("<w:numPr>") {
        p.list = ListKind::Bullet;
    }
    (!text.is_empty() || style.is_empty()).then_some(p)
}

pub fn docx_blocks(bytes: &[u8]) -> Option<Vec<Block>> {
    let files = crate::zip::read_any(bytes)?;
    let xml = String::from_utf8_lossy(&files.iter().find(|(n, _)| n == "word/document.xml")?.1).into_owned();
    let piece = Regex::new(r"(?s)<w:tbl>.*?</w:tbl>|<w:p[ >].*?</w:p>").unwrap();
    let row = Regex::new(r"(?s)<w:tr[ >].*?</w:tr>").unwrap();
    let cell = Regex::new(r"(?s)<w:tc>.*?</w:tc>").unwrap();
    let para = Regex::new(r"(?s)<w:p[ >].*?</w:p>").unwrap();
    let mut blocks: Vec<Block> = vec![];
    let mut paras: Vec<Paragraph> = vec![];
    for m in piece.find_iter(&xml) {
        let s = m.as_str();
        if s.starts_with("<w:tbl>") {
            if !paras.is_empty() {
                blocks.push(Block::Text(std::mem::take(&mut paras)));
            }
            let mut rows: Vec<Vec<String>> = row
                .find_iter(s)
                .map(|r| cell.find_iter(r.as_str()).map(|c| para.find_iter(c.as_str()).filter_map(|p| docx_paragraph(p.as_str())).map(|p| p.text).collect::<Vec<_>>().join("\n")).collect())
                .collect();
            let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
            rows.iter_mut().for_each(|r| r.resize(cols, String::new()));
            if cols > 0 {
                blocks.push(Block::Table(rows));
            }
        } else if let Some(p) = docx_paragraph(s) {
            paras.push(p);
        }
    }
    if !paras.is_empty() {
        blocks.push(Block::Text(paras));
    }
    Some(blocks)
}

// ------------------------------------------------------------ Excel

fn column(letters: &str) -> usize {
    letters.bytes().fold(0, |n, b| n * 26 + (b.to_ascii_uppercase() - b'A') as usize + 1).saturating_sub(1)
}

pub fn xlsx_blocks(bytes: &[u8]) -> Option<Vec<Block>> {
    let files = crate::zip::read_any(bytes)?;
    let get = |name: &str| files.iter().find(|(n, _)| n == name).map(|(_, b)| String::from_utf8_lossy(b).into_owned());
    let si = Regex::new(r"(?s)<si>(.*?)</si>").unwrap();
    let t = Regex::new(r"(?s)<t[^>]*>(.*?)</t>").unwrap();
    let shared: Vec<String> = get("xl/sharedStrings.xml").map(|x| si.captures_iter(&x).map(|s| t.captures_iter(&s[1]).map(|c| unescape(&c[1])).collect()).collect()).unwrap_or_default();
    let names: Vec<String> = get("xl/workbook.xml").map(|x| Regex::new(r#"<sheet [^>]*name="([^"]*)""#).unwrap().captures_iter(&x).map(|c| unescape(&c[1])).collect()).unwrap_or_default();
    let mut sheets: Vec<(String, String)> = files.iter().filter(|(n, _)| n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml")).map(|(n, b)| (n.clone(), String::from_utf8_lossy(b).into_owned())).collect();
    sheets.sort_by_key(|(n, _)| n.trim_start_matches("xl/worksheets/sheet").trim_end_matches(".xml").parse::<u32>().unwrap_or(0));
    let cellx = Regex::new(r#"(?s)<c r="([A-Z]+)(\d+)"([^>]*?)(?:/>|>(.*?)</c>)"#).unwrap();
    let v = Regex::new(r"(?s)<v>(.*?)</v>").unwrap();
    let mut blocks = vec![];
    for (i, (_, xml)) in sheets.iter().enumerate() {
        let mut grid: Vec<Vec<String>> = vec![];
        for c in cellx.captures_iter(xml) {
            let (col, row) = (column(&c[1]), c[2].parse::<usize>().ok()?.saturating_sub(1));
            if row >= 2000 || col >= 100 {
                continue;
            }
            let inner = c.get(4).map(|m| m.as_str()).unwrap_or("");
            let value = if c[3].contains("t=\"s\"") {
                v.captures(inner).and_then(|x| x[1].trim().parse::<usize>().ok()).and_then(|k| shared.get(k).cloned()).unwrap_or_default()
            } else if c[3].contains("t=\"inlineStr\"") {
                t.captures_iter(inner).map(|x| unescape(&x[1])).collect()
            } else {
                v.captures(inner).map(|x| unescape(&x[1])).unwrap_or_default()
            };
            if grid.len() <= row {
                grid.resize(row + 1, vec![]);
            }
            if grid[row].len() <= col {
                grid[row].resize(col + 1, String::new());
            }
            grid[row][col] = value;
        }
        while grid.last().is_some_and(|r| r.iter().all(|c| c.is_empty())) {
            grid.pop();
        }
        let cols = grid.iter().map(|r| r.len()).max().unwrap_or(0);
        if cols == 0 {
            continue;
        }
        grid.iter_mut().for_each(|r| r.resize(cols, String::new()));
        if sheets.len() > 1 {
            let mut p = Paragraph::new(names.get(i).map(String::as_str).unwrap_or("Tabelle"));
            p.style = ParaStyle::H2;
            blocks.push(Block::Text(vec![p]));
        }
        blocks.push(Block::Table(grid));
    }
    Some(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip(files: &[(&str, &str)]) -> Vec<u8> {
        let mut w = crate::zip::Writer::default();
        for (n, c) in files {
            w.add(n, c.as_bytes()).unwrap();
        }
        w.finish().unwrap()
    }

    #[test]
    fn reads_word_text_headings_and_tables() {
        let xml = r#"<w:document><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Titel</w:t></w:r></w:p><w:p><w:r><w:t xml:space="preserve">Das </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>Haus &amp; Hof</w:t></w:r></w:p><w:tbl><w:tr><w:tc><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>b</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>"#;
        let blocks = docx_blocks(&zip(&[("word/document.xml", xml)])).unwrap();
        let Block::Text(p) = &blocks[0] else { panic!() };
        assert_eq!((p[0].style, p[0].text.as_str()), (ParaStyle::H1, "Titel"));
        assert_eq!(p[1].text, "Das Haus & Hof");
        assert!(!p[1].fmt[0].bold && p[1].fmt[5].bold);
        assert_eq!(blocks[1], Block::Table(vec![vec!["a".into(), "b".into()]]));
    }

    #[test]
    fn reads_excel_cells() {
        let sheet = r#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1"><v>2.5</v></c></row><row r="2"><c r="B2" t="inlineStr"><is><t>x</t></is></c></row></sheetData></worksheet>"#;
        let shared = r#"<sst><si><t>Name</t></si></sst>"#;
        let blocks = xlsx_blocks(&zip(&[("xl/sharedStrings.xml", shared), ("xl/worksheets/sheet1.xml", sheet)])).unwrap();
        assert_eq!(blocks, [Block::Table(vec![vec!["Name".into(), "2.5".into()], vec!["".into(), "x".into()]])]);
        assert_eq!(column("AB"), 27);
    }

    #[test]
    fn reads_html_and_text() {
        let (title, blocks) = html_blocks("<html><head><title>Seite</title><style>p{}</style></head><body><h1>Kopf</h1><p>Hallo<br>Welt</p><ul><li>eins</li></ul><table><tr><th>a</th><td>b</td></tr></table></body></html>");
        assert_eq!(title.as_deref(), Some("Seite"));
        assert!(matches!(&blocks[0], Block::Text(p) if p[0].style == ParaStyle::H1 && p[1].text == "Hallo"));
        assert!(blocks.iter().any(|b| matches!(b, Block::Table(r) if r == &vec![vec!["a".to_string(), "b".to_string()]])));
        assert_eq!(text_paragraphs("a\nb").len(), 2);
    }
}

/// Largest file an import reads (100 MB).
pub const MAX_IMPORT: u64 = 100 * 1024 * 1024;

/// Reads a file unless it is larger than `MAX_IMPORT`.
pub fn read_limited(path: &std::path::Path) -> Option<Vec<u8>> {
    if std::fs::metadata(path).ok()?.len() > MAX_IMPORT {
        return None;
    }
    std::fs::read(path).ok()
}

fn read_text(path: &std::path::Path) -> Option<String> {
    Some(decode_text(&read_limited(path)?))
}

/// Text of a file in any of the usual encodings: UTF-8 (with or without the mark), UTF-16 with the
/// mark, otherwise Windows-1252 (what older programs on Windows write).
pub fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]).or_else(|| bytes.strip_prefix(&[0xFE, 0xFF])) {
        let le = bytes[0] == 0xFF;
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        return String::from_utf16_lossy(&units);
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
        Err(_) => bytes.iter().map(|b| cp1252(*b)).collect(),
    }
}

fn cp1252(b: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    if (0x80..0xA0).contains(&b) {
        HIGH[(b - 0x80) as usize]
    } else {
        b as char
    }
}

/// An import stops somewhere sensible: a pathological file must not make an unusable page.
const MAX_BLOCKS: usize = 5000;
const MAX_ROWS: usize = 20_000;
const MAX_COLS: usize = 200;

fn limited(mut blocks: Vec<Block>) -> Vec<Block> {
    let mut cut = false;
    if blocks.len() > MAX_BLOCKS {
        blocks.truncate(MAX_BLOCKS);
        cut = true;
    }
    for b in blocks.iter_mut() {
        if let Block::Table(rows) = b {
            if rows.len() > MAX_ROWS || rows.iter().any(|r| r.len() > MAX_COLS) {
                rows.truncate(MAX_ROWS);
                rows.iter_mut().for_each(|r| r.truncate(MAX_COLS));
                cut = true;
            }
        }
    }
    if cut {
        blocks.push(Block::Text(text_paragraphs("[Der Rest der Datei wurde beim Import weggelassen: zu groß.]")));
    }
    blocks
}

trait PipeLimited {
    fn pipe_limited(self) -> Option<(Option<String>, Vec<Block>)>;
}

impl PipeLimited for (Option<String>, Vec<Block>) {
    fn pipe_limited(self) -> Option<(Option<String>, Vec<Block>)> {
        Some((self.0, limited(self.1)))
    }
}
