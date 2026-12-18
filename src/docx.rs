//! Eine Seite als Word-Datei (.docx): Überschriften, Absätze mit Formatierung, Listen, Tabellen.
//! Bilder und Zeichnungen sind nicht dabei; Formeln stehen als Text.

use crate::app::{date_text, page_title};
use crate::export::{esc, runs, tag_prefix};
use crate::model::*;

fn run(text: &str, f: &CharFmt, size_half_pts: Option<u32>, force_bold: bool, mono: bool) -> String {
    // Reihenfolge wie im Word-Schema: Schrift, fett, kursiv, durchgestrichen, Farbe, Größe, unterstrichen, Hintergrund, hoch/tief.
    let mut pr = String::new();
    if mono || f.mono {
        pr.push_str("<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/>");
    }
    if f.bold || force_bold {
        pr.push_str("<w:b/>");
    }
    if f.italic {
        pr.push_str("<w:i/>");
    }
    if f.strike {
        pr.push_str("<w:strike/>");
    }
    if let Some(c) = f.color {
        pr.push_str(&format!("<w:color w:val=\"{:02X}{:02X}{:02X}\"/>", c[0], c[1], c[2]));
    }
    if let Some(sz) = f.size.map(|s| (s * 2.0) as u32).or(size_half_pts) {
        pr.push_str(&format!("<w:sz w:val=\"{sz}\"/>"));
    }
    if f.underline {
        pr.push_str("<w:u w:val=\"single\"/>");
    }
    if let Some(h) = f.highlight {
        pr.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{:02X}{:02X}{:02X}\"/>", h[0], h[1], h[2]));
    }
    if f.sub {
        pr.push_str("<w:vertAlign w:val=\"subscript\"/>");
    }
    if f.sup {
        pr.push_str("<w:vertAlign w:val=\"superscript\"/>");
    }
    let parts: Vec<&str> = text.split('\n').collect();
    let mut body = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            body.push_str("<w:br/>");
        }
        body.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", esc(part)));
    }
    format!("<w:r><w:rPr>{pr}</w:rPr>{body}</w:r>")
}

fn paragraph(p: &Paragraph, maths: &std::collections::BTreeMap<u32, Vec<crate::math::MNode>>) -> String {
    let props = p.style.props();
    let head = p.style.is_heading();
    let size = Some((props.size_pt * 2.0) as u32);
    let marker = match p.list {
        ListKind::Bullet => "• ".to_string(),
        ListKind::Number => "– ".to_string(),
        ListKind::None => String::new(),
    };
    let mut inner = String::new();
    let lead = format!("{marker}{}", tag_prefix(p, false));
    if !lead.is_empty() {
        inner.push_str(&run(&lead, &CharFmt::default(), size, head, false));
    }
    for (t, f) in runs(p) {
        let t = resolve(&t, maths, |r| crate::math::to_text(r));
        inner.push_str(&run(&t, &f, size, head, p.style == ParaStyle::Code));
    }
    let jc = match p.align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    };
    let ind = p.indent as u32 * 440 + if p.list != ListKind::None { 360 } else { 0 } + if props.italic { 720 } else { 0 };
    format!("<w:p><w:pPr><w:ind w:left=\"{ind}\"/><w:jc w:val=\"{jc}\"/></w:pPr>{inner}</w:p>")
}

fn xml(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>"
    )
}

pub fn document_xml(page: &Page) -> String {
    let mut body = String::new();
    let title = CharFmt { bold: false, ..Default::default() };
    body.push_str(&format!("<w:p>{}</w:p>", run(&page_title(page), &title, Some(48), false, false)));
    body.push_str(&format!("<w:p>{}</w:p>", run(&date_text(page.created), &CharFmt { color: Some([0x76, 0x76, 0x76]), ..Default::default() }, Some(20), false, false)));
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
    for c in items {
        match &c.body {
            Body::Text { paras } => paras.iter().for_each(|p| body.push_str(&paragraph(p, &page.maths))),
            Body::Table { cells, style, .. } => {
                body.push_str("<w:tbl><w:tblPr><w:tblBorders>");
                for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
                    body.push_str(&format!("<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"A6A6A6\"/>"));
                }
                body.push_str("</w:tblBorders></w:tblPr>");
                for (r, row) in cells.iter().enumerate() {
                    body.push_str("<w:tr>");
                    for (k, _) in row.iter().enumerate() {
                        let text = crate::sheet::display(cells, r, k);
                        let f = CharFmt { bold: style.header && r == 0, ..Default::default() };
                        body.push_str(&format!("<w:tc><w:tcPr><w:tcW w:w=\"2000\" w:type=\"dxa\"/></w:tcPr><w:p>{}</w:p></w:tc>", run(&text, &f, None, false, false)));
                    }
                    body.push_str("</w:tr>");
                }
                body.push_str("</w:tbl><w:p/>");
            }
            Body::Math { row } => body.push_str(&format!("<w:p>{}</w:p>", run(&crate::math::to_text(row), &CharFmt::default(), Some(28), false, false))),
            Body::File { name, .. } => body.push_str(&format!("<w:p>{}</w:p>", run(&format!("[Anlage: {name}]"), &CharFmt::default(), None, false, false))),
            Body::Image { .. } => body.push_str(&format!("<w:p>{}</w:p>", run("[Bild]", &CharFmt::default(), None, false, false))),
            Body::Web { url, .. } => body.push_str(&format!("<w:p>{}</w:p>", run(url, &CharFmt::default(), None, false, false))),
            Body::Embed { .. } => body.push_str(&format!("<w:p>{}</w:p>", run("[Eingebettete Seite]", &CharFmt::default(), None, false, false))),
            Body::Chart { .. } => body.push_str(&format!("<w:p>{}</w:p>", run("[Diagramm]", &CharFmt::default(), None, false, false))),
            Body::Graph { expr, .. } => body.push_str(&format!("<w:p>{}</w:p>", run(&format!("[Graph: {expr}]"), &CharFmt::default(), None, false, false))),
        }
    }
    xml(&body)
}

pub fn page_docx(page: &Page) -> std::io::Result<Vec<u8>> {
    let mut z = crate::zip::Writer::default();
    z.add(
        "[Content_Types].xml",
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>",
    )?;
    z.add(
        "_rels/.rels",
        b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>",
    )?;
    z.add("word/document.xml", document_xml(page).as_bytes())?;
    z.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docx_has_text_formatting_and_table() {
        let mut p = Page::new(1, "Haus & Hof");
        let mut para = Paragraph::new("Das Haus");
        para.format_range(4, 8, |f| f.bold = true);
        p.items.push(Container { id: 2, x: 0.0, y: 10.0, w: 10.0, body: Body::Text { paras: vec![para] } });
        p.items.push(Container { id: 3, x: 0.0, y: 50.0, w: 10.0, body: Body::Table { cells: vec![vec!["a".into(), "b".into()]], widths: vec![1.0, 1.0], borders: true, style: Default::default() } });
        let xml = document_xml(&p);
        assert!(xml.contains("Haus &amp; Hof") && xml.contains("<w:b/>") && xml.contains("<w:tbl>"));
        let bytes = page_docx(&p).unwrap();
        let files = crate::zip::read(&bytes).unwrap();
        assert!(files.iter().any(|(n, _)| n == "word/document.xml"));
    }
}
