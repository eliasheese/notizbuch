//! Exporting a page (Markdown, HTML, text) and backing up / restoring all notebooks.

use crate::app::{date_text, page_title, App};
use crate::model::*;
use crate::style::TAGS;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn runs(p: &Paragraph) -> Vec<(String, CharFmt)> {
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

fn tag_prefix(p: &Paragraph, md: bool) -> String {
    p.tags
        .iter()
        .filter_map(|t| TAGS.get(t.kind).map(|d| (d, t.done)))
        .map(|(d, done)| match d.icon {
            crate::style::TagIcon::Check if md => if done { "[x] ".to_string() } else { "[ ] ".to_string() },
            crate::style::TagIcon::Check => if done { "☑ ".to_string() } else { "☐ ".to_string() },
            _ => format!("[{}] ", d.name),
        })
        .collect()
}

pub fn page_markdown(page: &Page) -> String {
    let mut s = format!("# {}\n\n_{}_\n\n", page_title(page), date_text(page.created));
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
    for c in items {
        match &c.body {
            Body::Text { paras } => {
                for p in paras {
                    let mut line = String::new();
                    for (t, f) in runs(p) {
                        let mut t = t;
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
                            if p.tags.iter().any(|t| TAGS.get(t.kind).map(|d| d.icon == crate::style::TagIcon::Check).unwrap_or(false)) {
                                "- "
                            } else {
                                ""
                            }
                        }
                    };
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
                    s.push_str(&format!("| {} |\n", row.iter().map(|c| c.replace('\n', " ")).collect::<Vec<_>>().join(" | ")));
                    if i == 0 {
                        s.push_str(&format!("|{}\n", " --- |".repeat(row.len())));
                    }
                }
                s.push('\n');
            }
            Body::Math { row } => s.push_str(&format!("`{}`\n\n", crate::math::to_text(row))),
            Body::Image { file, .. } => s.push_str(&format!("![Bild]({file})\n\n")),
        }
    }
    s
}

pub fn page_html(page: &Page) -> String {
    let mut s = format!(
        "<!DOCTYPE html><html lang=\"de\"><head><meta charset=\"utf-8\"><title>{t}</title>\
<style>body{{font-family:Calibri,Arial,sans-serif;font-size:11pt;max-width:900px;margin:40px}}\
table{{border-collapse:collapse}}td{{border:1px solid #a6a6a6;padding:3px 6px}}.meta{{color:#767676}}</style></head><body>\
<h1 style=\"font-weight:300\">{t}</h1><p class=\"meta\">{d}</p>",
        t = esc(&page_title(page)),
        d = esc(&date_text(page.created))
    );
    let mut items: Vec<&Container> = page.items.iter().collect();
    items.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal));
    for c in items {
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
                        let mut t = esc(&t);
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
                    s.push_str(&format!("<p style=\"{css}\">{marker}{inner}</p>"));
                }
                s.push_str("</div><br>");
            }
            Body::Table { cells, .. } => {
                s.push_str("<table>");
                for row in cells {
                    s.push_str("<tr>");
                    for cell in row {
                        s.push_str(&format!("<td>{}</td>", esc(cell).replace('\n', "<br>")));
                    }
                    s.push_str("</tr>");
                }
                s.push_str("</table><br>");
            }
            Body::Math { row } => s.push_str(&format!("<p style=\"font-family:Cambria Math,serif;font-size:14pt\">{}</p>", esc(&crate::math::to_text(row)))),
            Body::Image { file, .. } => s.push_str(&format!("<p>[Bild: {}]</p>", esc(file))),
        }
    }
    s.push_str("</body></html>");
    s
}

pub fn export_page(app: &mut App, kind: &str) {
    let Some(page) = app.cur_page().cloned() else { return };
    let name: String = page_title(&page).chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).collect();
    let (filter, text) = match kind {
        "md" => ("Markdown", page_markdown(&page)),
        "html" => ("Webseite", page_html(&page)),
        _ => ("Text", page.all_text()),
    };
    if let Some(path) = rfd::FileDialog::new().set_file_name(format!("{name}.{kind}")).add_filter(filter, &[kind]).save_file() {
        app.status = match std::fs::write(&path, text) {
            Ok(_) => format!("Exportiert: {}", path.display()),
            Err(e) => format!("Export fehlgeschlagen: {e}"),
        };
    }
}

pub fn backup(app: &mut App) {
    if let Some(path) = rfd::FileDialog::new().set_file_name("notizbuch-sicherung.json").add_filter("Sicherung", &["json"]).save_file() {
        let json = serde_json::to_string_pretty(&app.lib).unwrap_or_default();
        app.status = match std::fs::write(&path, json) {
            Ok(_) => "Sicherung gespeichert".into(),
            Err(e) => format!("Sicherung fehlgeschlagen: {e}"),
        };
    }
}

/// Adds the notebooks of a backup file (with fresh ids so nothing collides).
pub fn restore_backup(app: &mut App) {
    let Some(path) = rfd::FileDialog::new().add_filter("Sicherung", &["json"]).pick_file() else { return };
    let Ok(text) = std::fs::read_to_string(&path) else {
        app.status = "Datei konnte nicht gelesen werden".into();
        return;
    };
    match serde_json::from_str::<Library>(&text) {
        Ok(other) => {
            let n = other.notebooks.len();
            for mut nb in other.notebooks {
                nb.id = app.lib.new_id();
                for s in nb.sections.iter_mut() {
                    s.id = app.lib.new_id();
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
        Err(_) => app.status = "Das ist keine gültige Sicherung".into(),
    }
}
