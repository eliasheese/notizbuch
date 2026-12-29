//! Exporting a page (Markdown, HTML, text) and backing up / restoring all notebooks.

use crate::app::{date_text, page_title, App};
use crate::model::*;

pub(crate) fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub(crate) fn runs(p: &Paragraph) -> Vec<(String, CharFmt)> {
    let mut out: Vec<(String, CharFmt)> = vec![];
    for (i, ch) in p.text.chars().enumerate() {
        let f = p.fmt.get(i).copied().unwrap_or_default();
        match out.last_mut() {
            Some((s, g)) if *g == f => s.push(ch),
            _ => out.push((ch.to_string(), f)),
        }
    }
    out
}

pub(crate) fn tag_prefix(p: &Paragraph, md: bool) -> String {
    p.tags
        .iter()
        .filter_map(|t| crate::style::tag_def(t.kind).map(|d| (d, t.done)))
        .map(|(d, done)| match d.icon {
            crate::style::TagIcon::Check if md => if done { "[x] ".to_string() } else { "[ ] ".to_string() },
            crate::style::TagIcon::Check => if done { "☑ ".to_string() } else { "☐ ".to_string() },
            _ => format!("[{}] ", d.name),
        })
        .collect()
}

pub fn page_markdown(page: &Page) -> String {
    let tex = |s: &str| resolve(s, &page.maths, |r| format!("${}$", crate::mathtex::to_tex(r)));
    let mut s = format!("# {}\n\n_{}_\n\n", page_title(page), date_text(page.created));
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
    for c in items {
        match &c.body {
            Body::Text { paras } => {
                for p in paras {
                    let mut line = String::new();
                    for (t, f) in runs(p) {
                        let mut t = tex(&t);
                        if f.bold {
                            t = format!("**{t}**");
                        }
                        if f.italic {
                            t = format!("*{t}*");
                        }
                        if f.strike {
                            t = format!("~~{t}~~");
                        }
                        line.push_str(&t);
                    }
                    let indent = "  ".repeat(p.indent as usize);
                    let prefix = match p.style {
                        ParaStyle::H1 => "## ".to_string(),
                        ParaStyle::H2 => "### ".to_string(),
                        ParaStyle::H3 => "#### ".to_string(),
                        ParaStyle::H4 | ParaStyle::H5 | ParaStyle::H6 => "##### ".to_string(),
                        ParaStyle::Quote => "> ".to_string(),
                        _ => String::new(),
                    };
                    let list = match p.list {
                        ListKind::Bullet => "- ",
                        ListKind::Number => "1. ",
                        ListKind::None => {
                            if p.tags.iter().any(|t| crate::style::tag_def(t.kind).map(|d| d.icon == crate::style::TagIcon::Check).unwrap_or(false)) {
                                "- "
                            } else {
                                ""
                            }
                        }
                    };
                    if p.rule {
                        s.push_str("\n---\n\n");
                    }
                    if p.style == ParaStyle::Code {
                        s.push_str(&format!("{indent}`{}`\n", p.text));
                    } else {
                        s.push_str(&format!("{indent}{prefix}{list}{}{line}\n", tag_prefix(p, true)));
                    }
                }
                s.push('\n');
            }
            Body::Table { cells, .. } => {
                for (i, row) in cells.iter().enumerate() {
                    let row: Vec<String> = (0..row.len()).map(|c| crate::sheet::display(cells, i, c)).collect();
                    s.push_str(&format!("| {} |\n", row.iter().map(|c| tex(c).replace('\n', " ")).collect::<Vec<_>>().join(" | ")));
                    if i == 0 {
                        s.push_str(&format!("|{}\n", " --- |".repeat(row.len())));
                    }
                }
                s.push('\n');
            }
            Body::Math { row } => s.push_str(&format!("$$\n{}\n$$\n\n", crate::mathtex::to_tex(row))),
            Body::File { name, .. } => s.push_str(&format!("[Anlage: {name}]\n\n")),
            Body::Image { file, caption, .. } => s.push_str(&format!("![{}]({file})\n\n", if caption.is_empty() { "Bild" } else { caption })),
            Body::Graph { expr, .. } => s.push_str(&format!("[Graph: {expr}]\n\n")),
            Body::Chart { .. } => s.push_str("[Diagramm]\n\n"),
            Body::Embed { .. } => s.push_str("[Eingebettete Seite]\n\n"),
            Body::Web { url, .. } => s.push_str(&format!("<{url}>\n\n")),
        }
    }
    s
}

pub fn page_html(page: &Page) -> String {
    let ml = |s: &str| resolve(&esc(s), &page.maths, |r| crate::mathtex::to_mathml(r, false));
    let mut s = format!(
        "<!DOCTYPE html><html lang=\"de\"><head><meta charset=\"utf-8\"><title>{t}</title>\
<style>body{{font-family:Calibri,Arial,sans-serif;font-size:11pt;max-width:900px;margin:40px}}\
table{{border-collapse:collapse}}td,th{{border:1px solid #a6a6a6;padding:3px 6px;text-align:left}}.meta{{color:#767676}}</style></head><body>\
<h1 style=\"font-weight:300\">{t}</h1><p class=\"meta\">{d}</p>",
        t = esc(&page_title(page)),
        d = esc(&date_text(page.created))
    );
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
    for c in items {
        s.push_str(&container_html(page, c));
    }
    s.push_str("</body></html>");
    s
}

/// HTML eines einzelnen Notizfelds (ohne Seitenrahmen), wie es die Seite beim Export schreibt.
pub fn container_html(page: &Page, c: &Container) -> String {
    let ml = |s: &str| resolve(&esc(s), &page.maths, |r| crate::mathtex::to_mathml(r, false));
    let mut s = String::new();
        match &c.body {
            Body::Text { paras } => {
                s.push_str("<div>");
                for p in paras {
                    let props = p.style.props();
                    let mut inner = esc(&tag_prefix(p, false));
                    for (t, f) in runs(p) {
                        let mut css = String::new();
                        if let Some(col) = f.color {
                            css.push_str(&format!("color:#{:02x}{:02x}{:02x};", col[0], col[1], col[2]));
                        }
                        if let Some(h) = f.highlight {
                            css.push_str(&format!("background:#{:02x}{:02x}{:02x};", h[0], h[1], h[2]));
                        }
                        if let Some(sz) = f.size {
                            css.push_str(&format!("font-size:{sz}pt;"));
                        }
                        let mut t = ml(&t);
                        if let Some(name) = f.font.and_then(crate::style::font_name) {
                            css.push_str(&format!("font-family:'{name}';"));
                        }
                        if f.bold {
                            t = format!("<b>{t}</b>");
                        }
                        if f.italic {
                            t = format!("<i>{t}</i>");
                        }
                        if f.underline {
                            t = format!("<u>{t}</u>");
                        }
                        if f.strike {
                            t = format!("<s>{t}</s>");
                        }
                        if f.sub {
                            t = format!("<sub>{t}</sub>");
                        }
                        if f.sup {
                            t = format!("<sup>{t}</sup>");
                        }
                        inner.push_str(&if css.is_empty() { t } else { format!("<span style=\"{css}\">{t}</span>") });
                    }
                    let mut css = format!("margin:0;margin-left:{}px;font-size:{}pt;", p.indent as u32 * 22, props.size_pt);
                    if let Some(col) = props.color {
                        css.push_str(&format!("color:#{:02x}{:02x}{:02x};", col[0], col[1], col[2]));
                    }
                    if props.italic {
                        css.push_str("font-style:italic;");
                    }
                    if p.style == ParaStyle::Code {
                        css.push_str("font-family:Consolas,monospace;");
                    }
                    let marker = match p.list {
                        ListKind::Bullet => "• ",
                        ListKind::Number => "# ",
                        ListKind::None => "",
                    };
                    if p.rule {
                        s.push_str("<hr>");
                    }
                    s.push_str(&format!("<p style=\"{css}\">{marker}{inner}</p>"));
                }
                s.push_str("</div><br>");
            }
            Body::Table { cells, style, .. } => {
                s.push_str("<table>");
                for (r, row) in cells.iter().enumerate() {
                    s.push_str("<tr>");
                    for (k, _) in row.iter().enumerate() {
                        let cell = &crate::sheet::display(cells, r, k);
                        let look = style.cell(r, k);
                        let mut css = match look.align {
                            Align::Left => String::new(),
                            Align::Center => "text-align:center;".into(),
                            Align::Right => "text-align:right;".into(),
                        };
                        if let Some(h) = look.shade {
                            css.push_str(&format!("background:#{:02x}{:02x}{:02x};", h[0], h[1], h[2]));
                        }
                        let tag = if style.header && r == 0 { "th" } else { "td" };
                        s.push_str(&format!("<{tag} style=\"{css}\">{}</{tag}>", ml(cell).replace('\n', "<br>")));
                    }
                    s.push_str("</tr>");
                }
                s.push_str("</table><br>");
            }
            Body::Math { row } => s.push_str(&format!("<p style=\"font-size:14pt\">{}</p>", crate::mathtex::to_mathml(row, true))),
            Body::File { name, .. } => s.push_str(&format!("<p>[Anlage: {}]</p>", esc(name))),
            Body::Image { file, caption, .. } => s.push_str(&format!("<p>[Bild: {}{}]</p>", esc(file), if caption.is_empty() { String::new() } else { format!(" – {}", esc(caption)) })),
            Body::Graph { expr, .. } => s.push_str(&format!("<p>[Graph: {}]</p>", esc(expr))),
            Body::Chart { .. } => s.push_str("<p>[Diagramm]</p>"),
            Body::Embed { .. } => s.push_str("<p>[Eingebettete Seite]</p>"),
            Body::Web { url, .. } => s.push_str(&format!("<p><a href=\"{0}\">{0}</a></p>", esc(url))),
        }
    s
}

/// Text eines Notizfelds für die Zwischenablage; Bilder bleiben außen vor.
pub fn card_text(page: &Page, c: &Container) -> String {
    match c.body {
        Body::Image { .. } => String::new(),
        _ => c.plain_text(&page.maths),
    }
}

/// Formatierter Text (HTML) eines Notizfelds; Bilder bleiben außen vor.
pub fn card_rich(page: &Page, c: &Container) -> String {
    match c.body {
        Body::Image { .. } => String::new(),
        _ => format!("<html><head><meta charset=\"utf-8\"></head><body>{}</body></html>", container_html(page, c)),
    }
}

pub fn export_page(app: &mut App, kind: &str) {
    let Some(page) = app.cur_page().cloned() else { return };
    let name: String = page_title(&page).chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).collect();
    let (filter, text) = match kind {
        "md" => ("Markdown", page_markdown(&page)),
        "html" => ("Webseite", page_html(&page)),
        "docx" => {
            if let Some(path) = crate::fd::FileDialog::new().set_file_name(format!("{name}.docx")).add_filter("Word", &["docx"]).save_file() {
                app.status = match crate::docx::page_docx(&page).and_then(|b| crate::store::write_atomic(&path, &b)) {
                    Ok(_) => format!("Exportiert: {}", path.display()),
                    Err(e) => format!("Export fehlgeschlagen: {e}"),
                };
            }
            return;
        }
        _ => ("Text", page.all_text()),
    };
    if let Some(path) = crate::fd::FileDialog::new().set_file_name(format!("{name}.{kind}")).add_filter(filter, &[kind]).save_file() {
        app.status = match crate::store::write_atomic(&path, text.as_bytes()) {
            Ok(_) => format!("Exportiert: {}", path.display()),
            Err(e) => format!("Export fehlgeschlagen: {e}"),
        };
    }
}

pub fn backup(app: &mut App) {
    if let Some(path) = crate::fd::FileDialog::new().set_file_name("notizbuch-sicherung.json").add_filter("Sicherung", &["json"]).save_file() {
        let json = serde_json::to_string_pretty(&crate::store::sealed_copy(&app.lib, &app.keys)).unwrap_or_default();
        app.status = match crate::store::write_atomic(&path, json.as_bytes()) {
            Ok(_) => "Sicherung gespeichert".into(),
            Err(e) => format!("Sicherung fehlgeschlagen: {e}"),
        };
    }
}

/// Reads a backup file and asks which notebooks should come back (dialog in `panels`).
pub fn restore_backup(app: &mut App) {
    let Some(path) = crate::fd::FileDialog::new().add_filter("Sicherung", &["json", "zip"]).pick_file() else { return };
    let Ok(data) = std::fs::read(&path) else {
        app.status = "Datei konnte nicht gelesen werden".into();
        return;
    };
    let read = if data.starts_with(b"PK") { crate::bulk::unpack_zip(&app.data_dir, &data) } else { serde_json::from_slice::<Library>(&data).ok() };
    match read {
        Some(other) => {
            let picks: Vec<Vec<bool>> = other.notebooks.iter().map(|n| vec![true; n.sections.len()]).collect();
            app.restore_plan = Some((other, picks));
        }
        None => app.status = "Das ist keine gültige Sicherung".into(),
    }
}

/// Adds the chosen notebooks of a backup (with fresh ids so nothing collides).
pub fn add_from_backup(app: &mut App, other: Library, picks: &[Vec<bool>]) {
    let mut other = other;
    let mut n = 0;
    for (i, mut nb) in std::mem::take(&mut other.notebooks).into_iter().enumerate() {
        let want = picks.get(i).cloned().unwrap_or_default();
        let mut k = 0;
        nb.sections.retain(|_| {
            k += 1;
            want.get(k - 1).copied().unwrap_or(false)
        });
        if nb.sections.is_empty() {
            continue;
        }
        n += 1;
        nb.id = app.lib.new_id();
        for s in nb.sections.iter_mut() {
            let old = s.id;
            s.id = app.lib.new_id();
            // Password and group move with the section.
            if let Some(meta) = other.secmeta.get(&old) {
                app.lib.secmeta.insert(s.id, meta.clone());
            }
            for p in s.sealed.iter_mut() {
                p.id = app.lib.new_id();
            }
            for p in s.pages.iter_mut() {
                p.id = app.lib.new_id();
                for c in p.items.iter_mut() {
                    c.id = app.lib.new_id();
                }
            }
        }
        app.lib.notebooks.push(nb);
    }
    app.status = format!("{n} Notizbuch/Notizbücher hinzugefügt");
}

#[cfg(test)]
mod card_tests {
    use super::*;
    use crate::model::{Container, Paragraph};

    fn page_with(body: Body) -> (Page, Container) {
        (Page::new(1, "T"), Container { id: 7, x: 10.0, y: 10.0, w: 200.0, body })
    }

    #[test]
    fn card_text_and_rich() {
        let (p, c) = page_with(Body::Text { paras: vec![Paragraph::new("Hallo <Welt>")] });
        assert_eq!(card_text(&p, &c), "Hallo <Welt>");
        let h = card_rich(&p, &c);
        assert!(h.starts_with("<html>") && h.contains("Hallo &lt;Welt&gt;"));
    }

    #[test]
    fn card_ignores_pictures() {
        let (p, c) = page_with(Body::Image { file: "a.png".into(), h: 50.0, text: "x".into(), caption: "y".into() });
        assert!(card_text(&p, &c).is_empty());
        assert!(card_rich(&p, &c).is_empty());
    }
}
