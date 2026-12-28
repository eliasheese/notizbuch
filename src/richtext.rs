//! Character formatting while typing, and turning a paragraph into a laid-out text job.

use crate::model::{CharFmt, ParaStyle, Rgb};
use crate::style::{self, c, family_for, PT_TO_PX};
use eframe::egui::{self, text::LayoutJob, Color32, FontId, Stroke, TextFormat};

/// Adjusts per-character formats after the text changed from `old` to `new`.
/// Inserted characters take `insert` or the format of the character before them.
pub fn edit_fmt(old: &str, new: &str, fmt: &[CharFmt], insert: Option<CharFmt>) -> Vec<CharFmt> {
    let o: Vec<char> = old.chars().collect();
    let n: Vec<char> = new.chars().collect();
    let mut fmt = fmt.to_vec();
    fmt.resize(o.len(), fmt.last().copied().unwrap_or_default());
    let max = o.len().min(n.len());
    let mut pre = 0;
    while pre < max && o[pre] == n[pre] {
        pre += 1;
    }
    let mut suf = 0;
    while suf < max - pre && o[o.len() - 1 - suf] == n[n.len() - 1 - suf] {
        suf += 1;
    }
    let inserted = n.len() - pre - suf;
    let f = insert.unwrap_or_else(|| {
        if pre > 0 {
            fmt[pre - 1]
        } else {
            fmt.get(pre).copied().unwrap_or_default()
        }
    });
    let mut out = Vec::with_capacity(n.len());
    out.extend_from_slice(&fmt[..pre]);
    out.extend(std::iter::repeat(f).take(inserted));
    out.extend_from_slice(&fmt[o.len() - suf..]);
    out
}

use std::cell::Cell;

thread_local! {
    static LINE_SPACING: Cell<f32> = const { Cell::new(1.0) };
    /// How the search compares: set by the search pane, read wherever text is searched (all on the UI thread).
    static MATCH_CASE: Cell<bool> = const { Cell::new(false) };
    static USE_REGEX: Cell<bool> = const { Cell::new(false) };
}

pub fn set_search_mode(case: bool, regex: bool) {
    MATCH_CASE.set(case);
    USE_REGEX.set(regex);
}

pub fn set_line_spacing(f: f32) {
    LINE_SPACING.set(f.clamp(0.8, 3.0));
}

pub fn regex_mode() -> bool {
    USE_REGEX.get()
}

thread_local! {
    static COMPILED: std::cell::RefCell<Option<(String, bool, Option<regex::Regex>)>> = const { std::cell::RefCell::new(None) };
}

/// The compiled pattern, kept until the pattern or the case setting changes. `None` for an invalid pattern.
fn with_regex<T>(pattern: &str, f: impl FnOnce(&regex::Regex) -> T) -> Option<T> {
    let case = MATCH_CASE.get();
    COMPILED.with(|c| {
        let mut c = c.borrow_mut();
        if !c.as_ref().is_some_and(|(p, k, _)| p == pattern && *k == case) {
            *c = Some((pattern.to_string(), case, regex::RegexBuilder::new(pattern).case_insensitive(!case).build().ok()));
        }
        c.as_ref().and_then(|(_, _, r)| r.as_ref()).map(f)
    })
}

/// Is the pattern a usable regular expression? Always true outside regex mode.
pub fn pattern_ok(pattern: &str) -> bool {
    !regex_mode() || pattern.is_empty() || with_regex(pattern, |_| ()).is_some()
}

/// The replacement for one match: in regex mode `$1` and `${name}` stand for groups of the match.
pub fn expand_replacement(matched: &str, pattern: &str, with: &str) -> String {
    if !regex_mode() {
        return with.to_string();
    }
    with_regex(pattern, |r| r.replace(matched, with).into_owned()).unwrap_or_else(|| with.to_string())
}

/// Char ranges where `needle` occurs: ignoring case unless asked otherwise, or as a regular expression.
pub fn find_ranges(text: &str, needle: &str) -> Vec<(usize, usize)> {
    let mut out = vec![];
    if needle.is_empty() {
        return out;
    }
    if regex_mode() {
        with_regex(needle, |r| {
            // Zeichen werden fortlaufend gezählt, nicht für jeden Treffer ab Textanfang.
            let (mut at_byte, mut at_char) = (0usize, 0usize);
            for m in r.find_iter(text).filter(|m| !m.as_str().is_empty()) {
                at_char += text[at_byte..m.start()].chars().count();
                at_byte = m.start();
                out.push((at_char, at_char + m.as_str().chars().count()));
            }
        });
        return out;
    }
    let fold = |ch: char| -> Vec<char> { if MATCH_CASE.get() { vec![ch] } else { ch.to_lowercase().take(1).collect() } };
    let hay: Vec<char> = text.chars().flat_map(fold).collect();
    let nd: Vec<char> = needle.chars().flat_map(fold).collect();
    if nd.len() > hay.len() {
        return out;
    }
    let mut i = 0;
    while i + nd.len() <= hay.len() {
        if hay[i..i + nd.len()] == nd[..] {
            out.push((i, i + nd.len()));
            i += nd.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Char ranges of #keywords: a hash sign behind a space or at the start, followed by letters, digits, _ or -.
pub fn hashtag_ranges(text: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '#' && (i == 0 || chars[i - 1].is_whitespace() || chars[i - 1] == '(') {
            let mut j = i + 1;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_' || chars[j] == '-') {
                j += 1;
            }
            // A trailing dash belongs to the sentence.
            while j > i + 1 && chars[j - 1] == '-' {
                j -= 1;
            }
            if j > i + 1 {
                out.push((i, j));
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Char ranges of `[[page links]]` and web addresses.
pub fn link_ranges(text: &str) -> Vec<(usize, usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' && chars.get(i + 1) == Some(&'[') {
            if let Some(end) = (i + 2..chars.len().saturating_sub(1)).find(|&j| chars[j] == ']' && chars[j + 1] == ']') {
                let target: String = chars[i + 2..end].iter().collect();
                out.push((i, end + 2, format!("page:{target}")));
                i = end + 2;
                continue;
            }
        }
        let rest: String = chars[i..chars.len().min(i + 8)].iter().collect();
        if (rest.starts_with("http://") || rest.starts_with("https://") || rest.starts_with("www."))
            && (i == 0 || chars[i - 1].is_whitespace() || chars[i - 1] == '(')
        {
            let mut j = i;
            while j < chars.len() && !chars[j].is_whitespace() {
                j += 1;
            }
            // Satzzeichen am Ende gehören zum Satz; eine Klammer nur, wenn sie in der Adresse beginnt.
            while j > i + 1 {
                let open = |c| chars[i..j].iter().filter(|x| **x == c).count();
                if ".,;:!?\"“".contains(chars[j - 1]) || chars[j - 1] == ')' && open(')') > open('(') {
                    j -= 1;
                } else {
                    break;
                }
            }
            let url: String = chars[i..j].iter().collect();
            let url = if url.starts_with("www.") { format!("https://{url}") } else { url };
            out.push((i, j, url));
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Like `link_ranges`, plus text carrying a web address of its own.
pub fn link_ranges_fmt(text: &str, fmt: &[CharFmt]) -> Vec<(usize, usize, String)> {
    let mut out = link_ranges(text);
    let mut i = 0;
    while i < fmt.len() {
        if let Some(id) = fmt[i].link {
            let mut j = i;
            while j < fmt.len() && fmt[j].link == Some(id) {
                j += 1;
            }
            if let Some(u) = crate::model::link_url(id) {
                out.retain(|(a, b, _)| *b <= i || *a >= j);
                out.push((i, j, u));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

pub struct JobCtx<'a> {
    pub zoom: f32,
    pub text_color: Color32,
    pub search: &'a str,
    pub para_highlight: Option<Rgb>,
    pub strike_all: bool,
    /// Formulas standing in this text.
    pub objs: Option<&'a Objs>,
}

/// Room that formulas take in a line.
#[derive(Default)]
pub struct Objs {
    /// Width, height over and depth under the baseline.
    pub sizes: std::collections::HashMap<char, (f32, f32, f32)>,
    /// How far the text's baseline lies under the middle of its line.
    pub mid: f32,
}

/// Distance from the middle of a text line down to its baseline.
pub fn baseline_offset(ctx: &egui::Context, font: FontId) -> f32 {
    let g = ctx.fonts(|f| f.layout_no_wrap("x".into(), font, Color32::PLACEHOLDER));
    g.rows.first().and_then(|r| r.glyphs.first().map(|q| q.pos.y - r.rect.center().y)).unwrap_or(0.0)
}

pub fn char_format(style: ParaStyle, f: &CharFmt, jc: &JobCtx) -> TextFormat {
    let p = style.props();
    let fam = if f.mono { style::Fam::Mono } else { p.fam };
    let bold = f.bold ^ p.bold;
    let italic = f.italic ^ p.italic;
    let chosen = f.font.or_else(|| (fam == style::Fam::Body).then(style::default_font).flatten());
    let (family, synth) = match chosen {
        Some(i) if !f.mono => style::font_family(i, bold, italic),
        _ => family_for(fam, bold, italic),
    };
    let mut size = f.size.unwrap_or(p.size_pt) * PT_TO_PX * jc.zoom;
    let mut valign = egui::Align::BOTTOM;
    if f.sub || f.sup {
        size *= 0.65;
        valign = if f.sup { egui::Align::TOP } else { egui::Align::BOTTOM };
    }
    let mut color = f.color.map(c).or(p.color.map(c)).unwrap_or(jc.text_color);
    // On a dark page dark text colours are lightened so they stay readable.
    let lum = |k: Color32| 0.299 * k.r() as f32 + 0.587 * k.g() as f32 + 0.114 * k.b() as f32;
    if lum(jc.text_color) > 128.0 && lum(color) < 120.0 {
        color = color.lerp_to_gamma(Color32::WHITE, 0.6);
    }
    let background = f
        .highlight
        .or(jc.para_highlight)
        .map(|h| Color32::from_rgb(h[0], h[1], h[2]))
        .unwrap_or(Color32::TRANSPARENT);
    let line = Stroke::new((size / 14.0).max(1.0), color);
    let spacing = LINE_SPACING.get();
    let line_height = ((spacing - 1.0).abs() > 0.01 && !(f.sub || f.sup)).then(|| size * 1.2 * spacing);
    TextFormat {
        line_height,
        font_id: FontId::new(size, family),
        color,
        background,
        italics: synth,
        underline: if f.underline { line } else { Stroke::NONE },
        strikethrough: if f.strike || jc.strike_all { line } else { Stroke::NONE },
        valign,
        ..Default::default()
    }
}

/// Light text means a dark page.
fn luminance_dark(col: Color32) -> bool {
    (col.r() as u32 * 3 + col.g() as u32 * 6 + col.b() as u32) / 10 > 128
}

/// Builds the laid-out text for a paragraph.
pub fn build_job(text: &str, fmt: &[CharFmt], style: ParaStyle, jc: &JobCtx, wrap: f32, lang: u8) -> LayoutJob {
    let mut job = LayoutJob { wrap: egui::text::TextWrapping { max_width: wrap, ..Default::default() }, ..Default::default() };
    let hits = find_ranges(text, jc.search);
    let links = link_ranges_fmt(text, fmt);
    let tags = if style == ParaStyle::Code { vec![] } else { hashtag_ranges(text) };
    let syntax = if style == ParaStyle::Code && lang > 0 { crate::syntax::colors(text, lang, luminance_dark(jc.text_color)) } else { vec![] };
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        let f = fmt.first().copied().unwrap_or_default();
        job.append("", 0.0, char_format(style, &f, jc));
        return job;
    }
    let mut seg = String::new();
    let mut seg_fmt: Option<TextFormat> = None;
    for (i, ch) in chars.iter().enumerate() {
        let f = fmt.get(i).copied().unwrap_or_else(|| fmt.last().copied().unwrap_or_default());
        let mut tf = char_format(style, &f, jc);
        if let Some(o) = jc.objs.filter(|o| !o.sizes.is_empty()) {
            // Everything in such a line is centred, which keeps all baselines together.
            if f.sub || f.sup {
                let h = tf.font_id.size * 1.2;
                tf.line_height = Some(if f.sup { h * 1.7 } else { h * 0.6 });
            }
            tf.valign = egui::Align::Center;
            if let Some((w, asc, desc)) = o.sizes.get(ch) {
                tf.font_id = FontId::new(*w, egui::FontFamily::Name("obj".into()));
                tf.line_height = Some(2.0 * (asc - o.mid).max(desc + o.mid));
                tf.italics = false;
            }
        }
        if let Some(Some(rgb)) = syntax.get(i) {
            tf.color = c(*rgb);
        }
        if links.iter().any(|(a, b, _)| i >= *a && i < *b) {
            tf.color = Color32::from_rgb(0x00, 0x66, 0xCC);
            tf.underline = Stroke::new(1.0_f32, tf.color);
        }
        if tags.iter().any(|(a, b)| i >= *a && i < *b) {
            tf.color = style::accent();
        }
        if hits.iter().any(|(a, b)| i >= *a && i < *b) {
            tf.background = Color32::from_rgb(0xFF, 0xD8, 0x69);
        }
        if seg_fmt.as_ref() != Some(&tf) {
            if let Some(sf) = seg_fmt.take() {
                job.append(&seg, 0.0, sf);
                seg.clear();
            }
            seg_fmt = Some(tf);
        }
        seg.push(*ch);
    }
    if let Some(sf) = seg_fmt {
        job.append(&seg, 0.0, sf);
    }
    job
}

/// Ab wie vielen Zeichen wie viele Tippfehler verziehen werden.
fn slack(len: usize) -> usize {
    match len {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    }
}

/// Höchstens `max` Einfügungen, Auslassungen, Ersetzungen oder Vertauschungen.
fn close(a: &[char], b: &[char], max: usize) -> bool {
    if a.len().abs_diff(b.len()) > max {
        return false;
    }
    let mut two: Vec<usize> = vec![];
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut row = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            row[j] = (prev[j] + 1).min(row[j - 1] + 1).min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                row[j] = row[j].min(two[j - 2] + 1);
            }
        }
        two = std::mem::replace(&mut prev, row);
    }
    prev[b.len()] <= max
}

/// Unscharfe Suche: steht jedes Wort der Anfrage ungefähr im Text? Liefert die Stelle des ersten.
pub fn fuzzy_at(text: &str, query: &str) -> Option<usize> {
    let lower = |s: &str| s.chars().flat_map(|c| c.to_lowercase().take(1)).collect::<Vec<char>>();
    let hay = lower(text);
    let mut words: Vec<(usize, &[char])> = vec![];
    let mut start = 0;
    for i in 0..=hay.len() {
        if i == hay.len() || !hay[i].is_alphanumeric() {
            if i > start {
                words.push((start, &hay[start..i]));
            }
            start = i + 1;
        }
    }
    let mut first = None;
    for q in query.split_whitespace() {
        let q = lower(q);
        let at = words.iter().find(|(_, w)| close(w, &q, slack(q.len())))?.0;
        first.get_or_insert(at);
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_matches_are_counted_in_characters() {
        set_search_mode(false, true);
        let r = find_ranges("äö ab ü ab ab", "ab");
        set_search_mode(false, false);
        assert_eq!(r, vec![(3, 5), (8, 10), (11, 13)]);
    }

    #[test]
    fn typos_are_forgiven_in_long_words() {
        let text = "Die Besprechung ist am Montag.";
        assert_eq!(fuzzy_at(text, "Besprechnug"), Some(4));
        assert_eq!(fuzzy_at(text, "montg besprechung"), Some(23));
        assert_eq!(fuzzy_at(text, "amm"), None);
        assert_eq!(fuzzy_at(text, "Dienstag"), None);
    }

    #[test]
    fn link_with_own_text() {
        let mut para = crate::model::Paragraph::new("siehe Doku hier");
        let id = crate::model::link_id("https://a.de/x");
        para.format_range(5, 9, |f| f.link = Some(id));
        let r = link_ranges_fmt(&para.text, &para.fmt);
        assert_eq!(r, vec![(5, 9, "https://a.de/x".to_string())]);
        let json = serde_json::to_string(&para).unwrap();
        let back: crate::model::Paragraph = serde_json::from_str(&json).unwrap();
        assert_eq!(back, para);
        assert!(json.contains("https://a.de/x"));
    }

    #[test]
    fn hashtags() {
        let t = "Heute #Idee und (#todo-liste), nicht a#b, nicht # leer, #";
        let found: Vec<String> = hashtag_ranges(t).into_iter().map(|(a, b)| t.chars().skip(a).take(b - a).collect()).collect();
        assert_eq!(found, vec!["#Idee", "#todo-liste"]);
    }

    #[test]
    fn links_end_before_punctuation() {
        let url = |t: &str| link_ranges(t).pop().map(|l| l.2);
        assert_eq!(url("siehe (https://a.de/x).").as_deref(), Some("https://a.de/x"));
        assert_eq!(url("https://de.wikipedia.org/wiki/A_(B), und").as_deref(), Some("https://de.wikipedia.org/wiki/A_(B)"));
    }
}
