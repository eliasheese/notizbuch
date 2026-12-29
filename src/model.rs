//! Data model: library → notebooks → sections → pages → note containers.
//! Everything is saved as JSON in the user's data folder.

use serde::{Deserialize, Serialize};

pub type Rgb = [u8; 3];

pub fn now_secs() -> i64 {
    chrono::Local::now().timestamp()
}

// ---------------------------------------------------------------- characters

/// Formatting of a single character.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct CharFmt {
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub strike: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sub: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sup: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Rgb>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<Rgb>,
    /// Font size in points; `None` uses the paragraph style's size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub mono: bool,
    /// Index into the list of fonts; `None` is the standard font.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<u8>,
    /// Web address behind the text (see `link_id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<u32>,
}

fn link_reg() -> &'static std::sync::Mutex<std::collections::HashMap<u32, String>> {
    static REG: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<u32, String>>> = std::sync::OnceLock::new();
    REG.get_or_init(Default::default)
}

/// Number standing for a web address in `CharFmt::link`; the address itself is kept in a table
/// and saved with every paragraph that uses it.
pub fn link_id(url: &str) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for b in url.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    link_reg().lock().unwrap().insert(h, url.to_string());
    h
}

pub fn link_url(id: u32) -> Option<String> {
    link_reg().lock().unwrap().get(&id).cloned()
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

fn is_zero16(n: &u16) -> bool {
    *n == 0
}

// ---------------------------------------------------------------- paragraphs

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum ParaStyle {
    #[default]
    Normal,
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
    PageTitle,
    Citation,
    Quote,
    Code,
    /// Hinweisboxen mit Farbe und Symbol.
    Info,
    Warning,
    Note,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum ListKind {
    #[default]
    None,
    Bullet,
    Number,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Tag {
    pub kind: usize,
    #[serde(default)]
    pub done: bool,
    /// Fälligkeit als Tagesnummer ab dem 1.1. des Jahres 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<i32>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Paragraph {
    pub text: String,
    /// One entry per character of `text`.
    pub fmt: Vec<CharFmt>,
    pub style: ParaStyle,
    pub indent: u8,
    pub list: ListKind,
    pub tags: Vec<Tag>,
    pub align: Align,
    /// Eine Trennlinie über dem Absatz.
    pub rule: bool,
    /// Programmiersprache eines Codeabsatzes (Nummer in `syntax::LANGS`).
    pub lang: u8,
    /// Nummerierung: 0 nach Ebene, 1 „1.“, 2 „a.“, 3 „A.“, 4 „i.“, 5 „I.“, 6 „1)“; gilt ab diesem Absatz.
    pub list_fmt: u8,
    /// Nummer des ersten Punkts, 0 heißt 1.
    pub list_start: u16,
    /// A folded heading hides the paragraphs below it up to the next heading of its level or higher.
    pub folded: bool,
    /// Written while a recording ran: (file of the recording, second); a click can jump there.
    pub rec: Option<(String, f32)>,
}

#[derive(Serialize, Deserialize)]
struct Run {
    n: usize,
    #[serde(flatten)]
    f: CharFmt,
}

#[derive(Serialize, Deserialize)]
pub struct ParagraphData {
    text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    runs: Vec<Run>,
    #[serde(default)]
    style: ParaStyle,
    #[serde(default)]
    indent: u8,
    #[serde(default)]
    list: ListKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<Tag>,
    #[serde(default)]
    align: Align,
    #[serde(default, skip_serializing_if = "is_false")]
    rule: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    lang: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    list_fmt: u8,
    #[serde(default, skip_serializing_if = "is_zero16")]
    list_start: u16,
    #[serde(default, skip_serializing_if = "is_false")]
    folded: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rec: Option<(String, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    links: Vec<(u32, String)>,
}

impl From<ParagraphData> for Paragraph {
    fn from(d: ParagraphData) -> Self {
        let mut fmt = Vec::new();
        for r in d.runs {
            fmt.extend(std::iter::repeat(r.f).take(r.n));
        }
        for (id, url) in &d.links {
            link_reg().lock().unwrap().insert(*id, url.clone());
        }
        let mut p = Paragraph {
            text: d.text,
            fmt,
            style: d.style,
            indent: d.indent,
            list: d.list,
            tags: d.tags,
            align: d.align,
            rule: d.rule,
            lang: d.lang,
            list_fmt: d.list_fmt,
            list_start: d.list_start,
            folded: d.folded,
            rec: d.rec,
        };
        p.normalize();
        p
    }
}

impl From<Paragraph> for ParagraphData {
    fn from(p: Paragraph) -> Self {
        let mut runs: Vec<Run> = Vec::new();
        for f in &p.fmt {
            match runs.last_mut() {
                Some(r) if r.f == *f => r.n += 1,
                _ => runs.push(Run { n: 1, f: *f }),
            }
        }
        if runs.len() == 1 && runs[0].f == CharFmt::default() {
            runs.clear();
        }
        let mut links: Vec<(u32, String)> = vec![];
        for r in &runs {
            if let Some(id) = r.f.link {
                if let (false, Some(u)) = (links.iter().any(|l| l.0 == id), link_url(id)) {
                    links.push((id, u));
                }
            }
        }
        ParagraphData {
            links,
            text: p.text,
            runs,
            style: p.style,
            indent: p.indent,
            list: p.list,
            tags: p.tags,
            align: p.align,
            rule: p.rule,
            lang: p.lang,
            list_fmt: p.list_fmt,
            list_start: p.list_start,
            folded: p.folded,
            rec: p.rec,
        }
    }
}

impl Serialize for Paragraph {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        ParagraphData::from(self.clone()).serialize(s)
    }
}

impl<'de> Deserialize<'de> for Paragraph {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(ParagraphData::deserialize(d)?.into())
    }
}

impl Paragraph {
    pub fn new(text: &str) -> Self {
        let mut p = Paragraph { text: text.to_string(), ..Default::default() };
        p.normalize();
        p
    }
    pub fn styled(text: &str, style: ParaStyle) -> Self {
        let mut p = Self::new(text);
        p.style = style;
        p
    }
    pub fn with_list(mut self, list: ListKind, indent: u8) -> Self {
        self.list = list;
        self.indent = indent;
        self
    }
    pub fn with_tag(mut self, kind: usize, done: bool) -> Self {
        self.tags.push(Tag { kind, done, due: None });
        self
    }
    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }
    /// Keeps one format entry per character.
    pub fn normalize(&mut self) {
        let n = self.char_len();
        let mut fill = self.fmt.last().copied().unwrap_or_default();
        // Text typed behind a link does not become part of it.
        fill.link = None;
        self.fmt.resize(n, fill);
    }
    /// Applies a format to characters `a..b`.
    pub fn format_range(&mut self, a: usize, b: usize, f: impl Fn(&mut CharFmt)) {
        self.normalize();
        let b = b.min(self.fmt.len());
        for x in &mut self.fmt[a.min(b)..b] {
            f(x);
        }
    }
    /// Splits at character index `at`; returns the second half.
    pub fn split_off(&mut self, at: usize) -> Paragraph {
        self.normalize();
        let byte = char_to_byte(&self.text, at);
        let rest_text = self.text.split_off(byte);
        let rest_fmt = self.fmt.split_off(at.min(self.fmt.len()));
        Paragraph {
            text: rest_text,
            fmt: rest_fmt,
            style: self.style,
            indent: self.indent,
            list: self.list,
            tags: self.tags.iter().map(|t| Tag { kind: t.kind, done: false, due: None }).collect(),
            align: self.align,
            rule: false,
            lang: self.lang,
            list_fmt: self.list_fmt,
            list_start: 0,
            folded: false,
            rec: None,
        }
    }
    pub fn append(&mut self, other: Paragraph) {
        self.normalize();
        self.text.push_str(&other.text);
        self.fmt.extend(other.fmt);
        self.normalize();
    }
    /// Changes the case of characters `a..b` one for one (so the formatting stays in place):
    /// 0 = UPPER, 1 = lower, 2 = Each Word Capitalised.
    pub fn change_case(&mut self, a: usize, b: usize, mode: u8) {
        self.normalize();
        let one = |c: char, up: bool| -> char {
            let mut it: Vec<char> = if up { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
            if it.len() == 1 { it.remove(0) } else { c }
        };
        let mut prev_letter = a > 0 && self.text.chars().nth(a - 1).is_some_and(|c| c.is_alphanumeric() || c == '\'');
        let out: String = self
            .text
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if i < a || i >= b {
                    return c;
                }
                let r = match mode {
                    0 => one(c, true),
                    1 => one(c, false),
                    _ => one(c, !prev_letter),
                };
                prev_letter = c.is_alphanumeric() || c == '\'';
                r
            })
            .collect();
        self.text = out;
    }

    pub fn insert_text(&mut self, at: usize, s: &str) {
        self.normalize();
        let at = at.min(self.char_len());
        let f = if at > 0 { self.fmt[at - 1] } else { self.fmt.first().copied().unwrap_or_default() };
        let byte = char_to_byte(&self.text, at);
        self.text.insert_str(byte, s);
        let n = s.chars().count();
        for i in 0..n {
            self.fmt.insert(at + i, f);
        }
    }
}

pub fn char_to_byte(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(s.len())
}

// ---------------------------------------------------------------- containers

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Body {
    Text { paras: Vec<Paragraph> },
    Table { cells: Vec<Vec<String>>, widths: Vec<f32>, #[serde(default = "yes")] borders: bool, #[serde(default)] style: TableStyle },
    Image {
        file: String,
        h: f32,
        /// Words found in the picture, for the search.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
        /// Caption below the picture.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        caption: String,
    },
    /// A function plot.
    Graph {
        expr: String,
        h: f32,
        range: f32,
        /// Der Punkt des Koordinatensystems in der Bildmitte.
        #[serde(default)]
        center: [f32; 2],
    },
    /// A chart of a table on the same page: kind 0 bars, 1 lines, 2 pie.
    Chart { source: u64, kind: u8, h: f32 },
    /// A web page shown in a window of its own kind on the page (macOS: a web view over the page).
    Web { url: String, h: f32 },
    /// Another page shown inside this one (read only; a click opens it).
    Embed { page: u64, h: f32 },
    /// An attached file, copied into the app's folder.
    File { file: String, name: String, size: u64 },
    /// A formula written in the formula editor.
    Math { row: Vec<crate::math::MNode> },
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct TableStyle {
    #[serde(default, skip_serializing_if = "is_false")]
    pub header: bool,
    /// Shading and alignment per cell; missing entries are plain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<Vec<CellStyle>>,
    /// Merged cells: (row, column, number of columns); the cells to the right are covered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<(usize, usize, usize)>,
    /// Conditional colouring per column: (column, kind) with 1 = colour scale, 2 = negatives red, 3 = highest green / lowest red.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cond: Vec<(usize, u8)>,
    /// Character formats of cells (bold, colour …). Old versions of the app ignore this and show plain text; a format only counts while the cell still holds the text it was made for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rich: Vec<RichCell>,
}

/// The character formats of one table cell.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct RichCell {
    pub r: usize,
    pub c: usize,
    pub text: String,
    pub fmt: Vec<CharFmt>,
}

impl TableStyle {
    /// The formats of a cell, if there are any for exactly this text.
    pub fn rich_fmt(&self, r: usize, c: usize, text: &str) -> Option<&[CharFmt]> {
        self.rich.iter().find(|x| x.r == r && x.c == c && x.text == text && x.fmt.len() == text.chars().count()).map(|x| x.fmt.as_slice())
    }

    /// Remembers the formats of a cell; all-plain formats leave no trace.
    pub fn set_rich(&mut self, r: usize, c: usize, text: &str, fmt: Vec<CharFmt>) {
        self.rich.retain(|x| !(x.r == r && x.c == c));
        if fmt.iter().any(|f| *f != CharFmt::default()) {
            self.rich.push(RichCell { r, c, text: text.to_string(), fmt });
        }
    }

    /// After rows or columns moved (insert, delete, sort …): a format follows its text when that text is unique in the table; otherwise it is dropped.
    pub fn reanchor(&mut self, cells: &[Vec<String>]) {
        if self.rich.is_empty() {
            return;
        }
        let at = |r: usize, c: usize| cells.get(r).and_then(|row| row.get(c));
        let old = std::mem::take(&mut self.rich);
        let mut taken: Vec<(usize, usize)> = vec![];
        let mut moved = vec![];
        for x in old {
            if at(x.r, x.c) == Some(&x.text) {
                taken.push((x.r, x.c));
                self.rich.push(x);
            } else {
                moved.push(x);
            }
        }
        for x in moved {
            let spots: Vec<(usize, usize)> = cells.iter().enumerate().flat_map(|(r, row)| row.iter().enumerate().filter(|(_, t)| **t == x.text).map(move |(c, _)| (r, c))).collect();
            if let [(r, c)] = spots[..] {
                if !taken.contains(&(r, c)) {
                    taken.push((r, c));
                    self.rich.push(RichCell { r, c, ..x });
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct CellStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shade: Option<Rgb>,
    #[serde(default)]
    pub align: Align,
    /// How the result of a formula is written (see `sheet::NUMBER_FORMATS`).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub numfmt: u8,
}

impl TableStyle {
    /// Colours (RGBA) that the column rules give to the cells; `None` where no rule applies.
    pub fn cond_colors(&self, cells: &[Vec<String>]) -> Vec<Vec<Option<[u8; 4]>>> {
        let mut out = vec![vec![None; cells.first().map_or(0, |r| r.len())]; cells.len()];
        let first = self.header as usize;
        for &(col, kind) in &self.cond {
            let vals: Vec<(usize, f64)> = (first..cells.len()).filter_map(|r| cells[r].get(col).and_then(|_| crate::sheet::number(&crate::sheet::display(cells, r, col))).filter(|v| v.is_finite()).map(|v| (r, v))).collect();
            let (lo, hi) = vals.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (_, v)| (a.min(*v), b.max(*v)));
            for &(r, v) in &vals {
                out[r][col] = match kind {
                    1 if hi > lo => Some([0x3B, 0x82, 0xF6, (30.0 + 110.0 * (v - lo) / (hi - lo)) as u8]),
                    2 if v < 0.0 => Some([0xE5, 0x48, 0x4D, 80]),
                    3 if hi > lo && v == hi => Some([0x30, 0xA4, 0x6C, 90]),
                    3 if hi > lo && v == lo => Some([0xE5, 0x48, 0x4D, 80]),
                    _ => None,
                };
            }
        }
        out
    }

    /// Number of columns the cell at (r, c) spans, when a merged cell starts there.
    pub fn span(&self, r: usize, c: usize) -> Option<usize> {
        self.spans.iter().find(|s| s.0 == r && s.1 == c).map(|s| s.2)
    }
    /// Start column of the merged cell that covers (r, c) from the left.
    pub fn covered_by(&self, r: usize, c: usize) -> Option<usize> {
        self.spans.iter().find(|s| s.0 == r && c > s.1 && c < s.1 + s.2).map(|s| s.1)
    }
    /// Merges (r, c) with the cell to its right; texts are joined into the first cell.
    pub fn merge_right(&mut self, cells: &mut [Vec<String>], r: usize, c: usize) -> bool {
        let cols = cells.first().map_or(0, |x| x.len());
        let start = self.covered_by(r, c).unwrap_or(c);
        let n = self.span(r, start).unwrap_or(1);
        if start + n >= cols {
            return false;
        }
        let next = start + n;
        let add = self.span(r, next).unwrap_or(1);
        self.spans.retain(|s| !(s.0 == r && s.1 == next));
        self.spans.retain(|s| !(s.0 == r && s.1 == start));
        self.spans.push((r, start, n + add));
        for k in next..next + add {
            let t = std::mem::take(&mut cells[r][k]);
            if !t.trim().is_empty() {
                let first = &mut cells[r][start];
                if !first.is_empty() {
                    first.push(' ');
                }
                first.push_str(&t);
            }
        }
        true
    }
    /// Splits the merged cell at (r, c) into single cells again.
    pub fn split(&mut self, r: usize, c: usize) -> bool {
        let start = self.covered_by(r, c).unwrap_or(c);
        let before = self.spans.len();
        self.spans.retain(|s| !(s.0 == r && s.1 == start));
        self.spans.len() != before
    }
    pub fn cell(&self, r: usize, c: usize) -> CellStyle {
        self.cells.get(r).and_then(|x| x.get(c)).copied().unwrap_or_default()
    }
    /// Gives every cell an entry, so rows and columns can be moved together with the text.
    pub fn fit(&mut self, rows: usize, cols: usize) {
        self.cells.resize(rows, vec![]);
        self.cells.iter_mut().for_each(|r| r.resize(cols, CellStyle::default()));
    }
}

fn default_skin() -> String {
    "standard".into()
}

fn yes() -> bool {
    true
}

/// A note container placed freely on the page (page coordinates in pixels at 100 % zoom).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Container {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub body: Body,
}

impl Container {
    pub fn is_empty_text(&self) -> bool {
        match &self.body {
            Body::Text { paras } => paras.iter().all(|p| p.text.trim().is_empty() && p.tags.is_empty()),
            Body::Math { row } => row.is_empty(),
            _ => false,
        }
    }
    /// Text without formatting; formulas inside it are written out linearly.
    pub fn plain_text(&self, maths: &Maths) -> String {
        match &self.body {
            Body::Text { paras } => resolve(&paras.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n"), maths, |r| crate::math::to_text(r)),
            Body::Table { cells, .. } => resolve(&cells.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\n"), maths, |r| crate::math::to_text(r)),
            Body::Image { text, caption, .. } => format!("{caption} {text}").trim().to_string(),
            Body::Graph { expr, .. } => expr.clone(),
            Body::Chart { .. } | Body::Embed { .. } => String::new(),
            Body::Web { url, .. } => url.clone(),
            Body::File { name, .. } => name.clone(),
            Body::Math { row } => crate::math::to_text(row),
        }
    }
}

// ---------------------------------------------------------------- ink

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum InkKind {
    Pen,
    Pencil,
    Highlighter,
}

/// Eine benannte Zeichenformatierung.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct OwnStyle {
    pub name: String,
    pub fmt: CharFmt,
}

/// Ein gemerkter Stift: Art, Farbe und Stärke.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct SavedPen {
    pub kind: InkKind,
    pub color: Rgb,
    pub mm: f32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Stroke {
    pub kind: InkKind,
    pub color: Rgb,
    /// Width in millimetres.
    pub mm: f32,
    pub pts: Vec<[f32; 2]>,
    /// Füllfarbe einer geschlossenen Form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Rgb>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub dashed: bool,
}

// ---------------------------------------------------------------- formulas in text

pub type Maths = std::collections::BTreeMap<u32, crate::math::Row>;

/// A formula in text is one private-use character; the page keeps the formula under its number.
pub const OBJ_COUNT: u32 = 1024;

pub fn obj_char(k: u32) -> Option<char> {
    char::from_u32(0xE100 + k).filter(|_| k < OBJ_COUNT)
}

pub fn obj_key(c: char) -> Option<u32> {
    (c as u32).checked_sub(0xE100).filter(|k| *k < OBJ_COUNT)
}

/// Replaces the placeholders in `text` by what `f` makes of their formulas.
pub fn resolve(text: &str, maths: &Maths, f: impl Fn(&crate::math::Row) -> String) -> String {
    if !text.chars().any(|c| obj_key(c).is_some()) {
        return text.to_string();
    }
    let mut s = String::new();
    for c in text.chars() {
        match obj_key(c) {
            Some(k) => s.push_str(&maths.get(&k).map(&f).unwrap_or_default()),
            None => s.push(c),
        }
    }
    s
}

// ---------------------------------------------------------------- pages

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Lines {
    #[default]
    None,
    RuleNarrow,
    RuleCollege,
    RuleStandard,
    RuleWide,
    GridSmall,
    GridMedium,
    GridLarge,
    GridVeryLarge,
    DotsSmall,
    Dots,
    DotsLarge,
    Millimeter,
    Music,
}

impl Lines {
    pub const ALL: [Lines; 14] = [
        Lines::None,
        Lines::RuleNarrow,
        Lines::RuleCollege,
        Lines::RuleStandard,
        Lines::RuleWide,
        Lines::GridSmall,
        Lines::GridMedium,
        Lines::GridLarge,
        Lines::GridVeryLarge,
        Lines::DotsSmall,
        Lines::Dots,
        Lines::DotsLarge,
        Lines::Millimeter,
        Lines::Music,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Lines::None => "Keine Linien",
            Lines::RuleNarrow => "Schmale Linien",
            Lines::RuleCollege => "Collegeblock-Linien",
            Lines::RuleStandard => "Standardlinien",
            Lines::RuleWide => "Breite Linien",
            Lines::GridSmall => "Kleines Raster",
            Lines::GridMedium => "Mittleres Raster",
            Lines::GridLarge => "Großes Raster",
            Lines::GridVeryLarge => "Sehr großes Raster",
            Lines::DotsSmall => "Enges Punktraster",
            Lines::Dots => "Punktraster",
            Lines::DotsLarge => "Weites Punktraster",
            Lines::Millimeter => "Millimeterpapier",
            Lines::Music => "Notenlinien",
        }
    }
    /// Line spacing in pixels at 100 % zoom (estimated).
    pub fn spacing(self) -> f32 {
        match self {
            Lines::None => 0.0,
            Lines::RuleNarrow => 18.0,
            Lines::RuleCollege => 21.0,
            Lines::RuleStandard => 24.0,
            Lines::RuleWide => 30.0,
            Lines::GridSmall => 9.0,
            Lines::GridMedium => 18.0,
            Lines::GridLarge => 27.0,
            Lines::GridVeryLarge => 36.0,
            Lines::DotsSmall => 9.0,
            Lines::Dots => 18.0,
            Lines::DotsLarge => 27.0,
            Lines::Millimeter => crate::style::MM_TO_PX,
            // Abstand von Notenzeile zu Notenzeile.
            Lines::Music => 80.0,
        }
    }
    pub fn is_grid(self) -> bool {
        matches!(self, Lines::GridSmall | Lines::GridMedium | Lines::GridLarge | Lines::GridVeryLarge)
    }
}

/// A system font chosen by the user: family name and the files of regular, bold, italic, bold italic.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ExtraFont {
    pub name: String,
    #[serde(default)]
    pub files: [Option<String>; 4],
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Page {
    pub id: u64,
    pub title: String,
    pub created: i64,
    #[serde(default)]
    pub modified: i64,
    /// 0 = page, 1 = subpage, 2 = sub-subpage.
    #[serde(default)]
    pub level: u8,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub favorite: bool,
    /// A colour mark of the page in the list (index into `PAGE_COLORS` + 1, 0 = none).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub mark: u8,
    /// A symbol or emoji shown in front of the title in the lists.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    #[serde(default)]
    pub items: Vec<Container>,
    #[serde(default)]
    pub strokes: Vec<Stroke>,
    /// Words read from the handwriting, for the search only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ink_text: String,
    #[serde(default)]
    pub color: Option<Rgb>,
    #[serde(default)]
    pub lines: Lines,
    #[serde(default)]
    pub line_color: Option<Rgb>,
    /// Own properties of the page: (name, value), such as „Status: offen“.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<(String, String)>,
    /// Background colour and permanent frame of single note containers, by container number.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub looks: std::collections::BTreeMap<u64, CardLook>,
    /// Arrows between notes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connectors: Vec<Connector>,
    /// Fixed sheet size: 0 free, 1 A4, 2 A5, 3 Letter.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size: u8,
    /// Formulas inside text, by the number of their placeholder character.
    #[serde(default, skip_serializing_if = "Maths::is_empty")]
    pub maths: Maths,
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct CardLook {
    #[serde(default)]
    pub fill: Option<Rgb>,
    #[serde(default)]
    pub border: bool,
    /// Turning of a picture in radians.
    #[serde(default)]
    pub rot: f32,
    /// A formula that carries a running number (n) at its right.
    #[serde(default)]
    pub numbered: bool,
    /// Picture correction: 0 = as is, 1 = grey, 2 = black and white (a scanned sheet).
    #[serde(default)]
    pub gray: u8,
    /// Brightness and contrast in steps of 10 % (−5 … 5).
    #[serde(default)]
    pub bright: i8,
    #[serde(default)]
    pub contrast: i8,
    /// Website on the page: 0 free, 1 stay on the same site, 2 no links followed at all.
    #[serde(default)]
    pub web_nav: u8,
}

impl CardLook {
    /// Applies the picture correction to the pixels.
    pub fn correct(&self, img: &mut image::RgbaImage) {
        let (b, c) = (self.bright as f32 * 0.1, 1.0 + self.contrast as f32 * 0.15);
        for p in img.pixels_mut() {
            let mut v = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0];
            if self.gray > 0 {
                let l = 0.299 * v[0] + 0.587 * v[1] + 0.114 * v[2];
                v = [l; 3];
            }
            for x in v.iter_mut() {
                *x = ((*x - 0.5) * c + 0.5 + b).clamp(0.0, 1.0);
                if self.gray == 2 {
                    // Paper white, ink black, with a soft edge.
                    *x = ((*x - 0.45) * 6.0 + 0.5).clamp(0.0, 1.0);
                }
            }
            *p = image::Rgba([(v[0] * 255.0) as u8, (v[1] * 255.0) as u8, (v[2] * 255.0) as u8, p[3]]);
        }
    }

    pub fn corrected(&self) -> bool {
        self.gray != 0 || self.bright != 0 || self.contrast != 0
    }
}

/// An arrow from one note to another; it follows the notes when they are moved.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Connector {
    pub from: u64,
    pub to: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// Names and sizes (width, height in page units) of the fixed sheet sizes.
pub const SHEETS: [(&str, f32, f32); 4] = [("Frei", 0.0, 0.0), ("A4", 794.0, 1123.0), ("A5", 559.0, 794.0), ("Letter", 816.0, 1056.0)];

/// Like `f32::clamp`, but without a panic when the bounds are swapped or NaN (tiny windows, bad data).
pub fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    let lo = if lo.is_nan() { 0.0 } else { lo };
    let hi = if hi.is_nan() { lo } else { hi.max(lo) };
    if v.is_nan() {
        lo
    } else {
        v.max(lo).min(hi)
    }
}

impl Page {
    /// Makes a page that was read from a file safe to draw: no empty tables, no empty text, no
    /// strokes without points, no NaN or absurd sizes, no arrows to notes that do not exist.
    pub fn sanitize(&mut self) {
        let fin = |v: f32, lo: f32, hi: f32, dflt: f32| if v.is_finite() { v.clamp(lo, hi) } else { dflt };
        for c in self.items.iter_mut() {
            c.x = fin(c.x, -1.0e6, 1.0e6, 0.0);
            c.y = fin(c.y, -1.0e6, 1.0e6, 0.0);
            c.w = fin(c.w, 20.0, 20_000.0, 300.0);
            match &mut c.body {
                Body::Text { paras } => {
                    if paras.is_empty() {
                        paras.push(Paragraph::new(""));
                    }
                    paras.iter_mut().for_each(|p| p.normalize());
                }
                Body::Table { cells, widths, .. } => {
                    cells.retain(|r| !r.is_empty());
                    if cells.is_empty() {
                        cells.push(vec![String::new()]);
                    }
                    let cols = cells.iter().map(|r| r.len()).max().unwrap_or(1);
                    cells.iter_mut().for_each(|r| r.resize(cols, String::new()));
                    widths.resize(cols, 120.0);
                    widths.iter_mut().for_each(|w| *w = fin(*w, 10.0, 5000.0, 120.0));
                }
                Body::Image { h, .. } | Body::Graph { h, .. } | Body::Chart { h, .. } | Body::Web { h, .. } | Body::Embed { h, .. } => *h = fin(*h, 1.0, 20_000.0, 200.0),
                _ => {}
            }
            if let Body::Graph { range, center, .. } = &mut c.body {
                *range = fin(*range, 1.0e-6, 1.0e9, 10.0);
                center.iter_mut().for_each(|v| *v = fin(*v, -1.0e9, 1.0e9, 0.0));
            }
        }
        let ids: std::collections::HashSet<u64> = self.items.iter().map(|c| c.id).collect();
        self.looks.retain(|id, _| ids.contains(id));
        self.connectors.retain(|c| ids.contains(&c.from) && ids.contains(&c.to));
        for s in self.strokes.iter_mut() {
            s.pts.retain(|p| p[0].is_finite() && p[1].is_finite());
            s.mm = fin(s.mm, 0.05, 100.0, 0.5);
            if s.pts.len() == 1 {
                let p = s.pts[0];
                s.pts.push(p);
            }
        }
        self.strokes.retain(|s| s.pts.len() >= 2);
    }

    pub fn new(id: u64, title: &str) -> Self {
        let t = now_secs();
        Page {
            id,
            title: title.into(),
            created: t,
            modified: t,
            level: 0,
            collapsed: false,
            favorite: false,
            icon: String::new(),
            mark: 0,
            items: vec![],
            strokes: vec![],
            ink_text: String::new(),
            color: None,
            lines: Lines::None,
            line_color: None,
            size: 0,
            looks: Default::default(),
            connectors: vec![],
            props: vec![],
            maths: Maths::new(),
        }
    }
    /// The formula being edited under this key: a container's id or a placeholder in text.
    pub fn math_row(&mut self, key: u64) -> Option<&mut crate::math::Row> {
        if key & crate::mathview::INLINE != 0 {
            return self.maths.get_mut(&((key & 0xFFFF) as u32));
        }
        self.items.iter_mut().find(|c| c.id == key).and_then(|c| match &mut c.body {
            Body::Math { row } => Some(row),
            _ => None,
        })
    }
    /// Stores a formula for use in text and returns its placeholder.
    pub fn add_math(&mut self, row: crate::math::Row) -> Option<char> {
        let k = (0..OBJ_COUNT).find(|k| !self.maths.contains_key(k))?;
        self.maths.insert(k, row);
        obj_char(k)
    }
    /// Copied placeholders get a formula of their own; formulas whose placeholder is gone are dropped.
    pub fn tidy_maths(&mut self) {
        if self.maths.is_empty() {
            return;
        }
        let mut seen = std::collections::HashSet::new();
        let mut doubles = false;
        self.each_text(&mut |t| {
            for k in t.chars().filter_map(obj_key) {
                doubles |= !seen.insert(k);
            }
        });
        if self.maths.len() > seen.len() {
            self.maths.retain(|k, _| seen.contains(k));
        }
        if !doubles {
            return;
        }
        let mut maths = std::mem::take(&mut self.maths);
        seen.clear();
        self.each_text(&mut |t| {
            *t = t
                .chars()
                .map(|c| match obj_key(c) {
                    Some(k) if !seen.insert(k) => {
                        let row = maths.get(&k).cloned().unwrap_or_default();
                        let free = (0..OBJ_COUNT).find(|f| !maths.contains_key(f)).unwrap_or(k);
                        maths.insert(free, row);
                        seen.insert(free);
                        obj_char(free).unwrap_or(c)
                    }
                    _ => c,
                })
                .collect();
        });
        self.maths = maths;
    }
    fn each_text(&mut self, f: &mut dyn FnMut(&mut String)) {
        for c in &mut self.items {
            match &mut c.body {
                Body::Text { paras } => paras.iter_mut().for_each(|p| f(&mut p.text)),
                Body::Table { cells, .. } => cells.iter_mut().flatten().for_each(&mut *f),
                _ => {}
            }
        }
    }
    pub fn all_text(&self) -> String {
        let mut s = self.title.clone();
        for c in &self.items {
            s.push('\n');
            s.push_str(&c.plain_text(&self.maths));
        }
        if !self.ink_text.is_empty() {
            s.push('\n');
            s.push_str(&self.ink_text);
        }
        s
    }
    /// Only what the page list shows (title, marks, first words), without the contents: cheap to copy in every frame.
    pub fn stub(&self) -> Page {
        let mut s = Page::new(self.id, &self.title);
        s.created = self.created;
        s.modified = self.modified;
        s.level = self.level;
        s.collapsed = self.collapsed;
        s.favorite = self.favorite;
        s.mark = self.mark;
        s.icon = self.icon.clone();
        let text = self.preview();
        if !text.is_empty() {
            s.items = vec![Container { id: 1, x: 0.0, y: 0.0, w: 100.0, body: Body::Text { paras: vec![Paragraph::new(&text)] } }];
        }
        s
    }

    pub fn preview(&self) -> String {
        for c in &self.items {
            let t = c.plain_text(&self.maths);
            let t = t.trim();
            if !t.is_empty() {
                return t.lines().next().unwrap_or("").chars().take(60).collect();
            }
        }
        String::new()
    }
}

impl Section {
    /// The section with page stubs (see `Page::stub`).
    pub fn stub(&self) -> Section {
        Section { id: self.id, name: self.name.clone(), color: self.color, pages: self.pages.iter().map(Page::stub).collect(), sealed: vec![] }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Section {
    pub id: u64,
    pub name: String,
    pub color: usize,
    pub pages: Vec<Page>,
    /// Encrypted pages of a locked section.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sealed: Vec<Sealed>,
}

/// One encrypted page.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Sealed {
    pub id: u64,
    pub data: String,
}

/// What is needed to check a password: the salt and something encrypted with its key.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Lock {
    pub salt: String,
    pub check: String,
}

impl Lock {
    pub fn new(key: &crate::crypto::Key) -> Lock {
        Self::try_new(key).expect("encryption failed")
    }
    pub fn try_new(key: &crate::crypto::Key) -> Option<Lock> {
        Some(Lock { salt: crate::crypto::to_b64(&key.salt), check: crate::crypto::to_b64(&key.try_seal(b"Notizbuch")?) })
    }
    /// The key, if the password is right.
    pub fn key(&self, password: &str) -> Option<crate::crypto::Key> {
        let salt: [u8; 16] = crate::crypto::from_b64(&self.salt).try_into().ok()?;
        let check = crate::crypto::from_b64(&self.check);
        // As typed first; then the other ways to write umlauts (NFC from one keyboard or system,
        // NFD from another): the same password must open on Mac and Linux alike.
        use unicode_normalization::UnicodeNormalization;
        let mut tries = vec![password.to_string()];
        for alt in [password.nfc().collect::<String>(), password.nfd().collect::<String>()] {
            if !tries.contains(&alt) {
                tries.push(alt);
            }
        }
        tries.iter().find_map(|p| {
            let key = crate::crypto::Key::try_derive(p, salt)?;
            key.open(&check).map(|_| key)
        })
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Notebook {
    pub id: u64,
    pub name: String,
    pub color: usize,
    pub sections: Vec<Section>,
    #[serde(default = "yes")]
    pub expanded: bool,
    /// Ausgeblendet, aber nicht gelöscht.
    #[serde(default, skip_serializing_if = "is_false")]
    pub archived: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Trashed {
    Page { page: Page, notebook: u64, section: u64, section_name: String },
    Section { section: Section, notebook: u64 },
    /// A deleted page of a protected section.
    SealedPage { page: Sealed, notebook: u64, section: u64, section_name: String },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct TrashItem {
    pub deleted: i64,
    pub what: Trashed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum PageSort {
    #[default]
    Manual,
    Title,
    Created,
    Modified,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "yes")]
    pub pages_left: bool,
    /// Nur die Notizbuchliste (linke Spalte) ausgeblendet; die Seitenliste bleibt.
    #[serde(default)]
    pub notebooks_hidden: bool,
    #[serde(default)]
    pub dark: bool,
    /// Gewählter Skin (Kennung) und die eigenen Skins.
    #[serde(default = "default_skin")]
    pub skin: String,
    #[serde(default)]
    pub custom_skins: Vec<crate::skin::Skin>,
    /// Breite der Abschnittsspalte im Skin „Klassisch“ (0 = Standard).
    #[serde(default)]
    pub classic_sections_w: f32,
    /// Gesamtbreite von Abschnitts- und Seitenspalte im Skin „Klassisch“ (0 = Standard).
    #[serde(default)]
    pub classic_nav_w: f32,
    #[serde(default)]
    pub always_show_containers: bool,
    #[serde(default)]
    pub new_page_lines: Lines,
    #[serde(default)]
    pub page_sort: PageSort,
    #[serde(default = "yes")]
    pub show_dates: bool,
    /// Follow the macOS appearance (light/dark) automatically.
    #[serde(default = "yes")]
    pub follow_system: bool,
    /// Der Textcursor gleitet beim Tippen und Löschen zur neuen Stelle (wie in VS Code).
    #[serde(default = "yes")]
    pub smooth_caret: bool,
    /// Font of text without one of its own; `None` is the standard font.
    #[serde(default)]
    pub default_font: Option<u8>,
    /// System fonts that were picked; font number 7 + k in a format means entry k.
    #[serde(default)]
    pub extra_fonts: Vec<ExtraFont>,
    #[serde(default = "eleven")]
    pub default_size: f32,
    #[serde(default = "one")]
    pub default_zoom: f32,
    /// Line spacing factor of all text; 1.0 is the font's own.
    #[serde(default = "one")]
    pub line_spacing: f32,
    /// Printing and PDF: sheet turned sideways, margin in points, page numbers, title in the header.
    /// Own tags after the standard ones: name, symbol, colour.
    #[serde(default)]
    pub custom_tags: Vec<(String, String, Rgb)>,
    #[serde(default)]
    pub print_landscape: bool,
    #[serde(default = "margin28")]
    pub print_margin: u8,
    #[serde(default)]
    pub print_numbers: bool,
    #[serde(default)]
    pub print_header: bool,
    /// Saved formulas (LaTeX) to insert again.
    #[serde(default)]
    pub fav_formulas: Vec<String>,
    /// Own short names for saved formulas: (name, LaTeX); `\name` plus space types the formula.
    #[serde(default)]
    pub formula_keys: Vec<(String, String)>,
    /// Plugins that the user allowed to run.
    #[serde(default)]
    pub trusted_plugins: Vec<String>,
    /// The ribbon is folded away; only the tabs stay.
    #[serde(default)]
    pub ribbon_folded: bool,
    /// While the ribbon is folded away, a slim bar with the most used tools stays.
    #[serde(default)]
    pub compact_bar: bool,
    /// Wiping sideways with two fingers goes back / forward in the page history.
    #[serde(default)]
    pub swipe_nav: bool,
    /// An icon in the menu bar for a quick note.
    #[serde(default)]
    pub menubar_icon: bool,
    /// Ribbon tabs the user hid (0 File, 2 Insert, 3 Draw, 4 View; Start stays).
    #[serde(default)]
    pub hidden_tabs: Vec<u8>,
    /// The interface in English (German is the default).
    #[serde(default)]
    pub english: bool,
    /// Locked sections show “Geschützter Abschnitt” instead of their name in the sidebar.
    #[serde(default)]
    pub hide_locked_names: bool,
    /// Beim Start auf GitHub nach einer neueren Version fragen.
    #[serde(default = "yes")]
    pub check_updates: bool,
    /// Whole library protected by one password: every section is encrypted with it and the app asks for it at start. There is no way to reset it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lib_lock: Option<Lock>,
    /// Own menu shortcuts: (menu item title, key, modifiers). An empty key removes the shortcut.
    #[serde(default)]
    pub custom_keys: Vec<(String, String, u8)>,
    #[serde(default = "yes")]
    pub spellcheck: bool,
    /// `* `, `- `, `+ ` and `1. ` start a list.
    #[serde(default = "yes")]
    pub auto_lists: bool,
    #[serde(default = "yes")]
    pub auto_calc: bool,
    /// Typografische Anführungszeichen, Gedankenstriche und Pfeile beim Tippen.
    #[serde(default = "yes")]
    pub auto_typography: bool,
    #[serde(default)]
    pub shape_assist: bool,
    /// Freihandstriche beim Absetzen glätten.
    #[serde(default = "yes")]
    pub smooth_ink: bool,
    /// Sehr große Bilder beim Einsetzen verkleinern.
    #[serde(default = "yes")]
    pub shrink_images: bool,
    #[serde(default)]
    pub pens: Vec<SavedPen>,
    /// Eigene Schrift- und Stiftfarben.
    #[serde(default)]
    pub own_colors: Vec<Rgb>,
    /// Eigene Textmarkerfarben.
    #[serde(default)]
    pub own_highlights: Vec<Rgb>,
    /// Eigene Formatvorlagen.
    #[serde(default)]
    pub styles: Vec<OwnStyle>,
    /// Eigene Kürzel: getipptes Wort und sein Ersatz.
    #[serde(default)]
    pub replacements: Vec<(String, String)>,
    /// Gemerkte Suchbegriffe.
    #[serde(default)]
    pub saved_searches: Vec<String>,
    /// Read the text in pictures for the search.
    #[serde(default = "yes")]
    pub ocr: bool,
    #[serde(default = "yes")]
    pub reopen_last: bool,
    #[serde(default)]
    pub last_page: u64,
    /// Seite, die beim Start immer gezeigt wird.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_page: Option<u64>,
    /// Whether the short introduction was shown; notes from before this field count as seen.
    #[serde(default = "yes")]
    pub intro_seen: bool,
    #[serde(default = "fortnight")]
    pub backup_days: u32,
    /// Geschützte Abschnitte nach so vielen Minuten ohne Eingabe sperren; 0 = nie.
    #[serde(default = "ten")]
    pub lock_minutes: u32,
    /// Die Tagessicherung zusätzlich in diesen Ordner legen.
    #[serde(default)]
    pub backup_dir: Option<String>,
    /// Notizbücher, die als lokales Git-Repository geführt werden.
    #[serde(default)]
    pub git_notebooks: Vec<u64>,
    #[serde(default)]
    pub new_page_color: Option<Rgb>,
    #[serde(default = "yes")]
    pub ribbon_labels: bool,
    /// Live-Webserver (Branch feature/web-server).
    #[serde(default)]
    pub web: WebSettings,
}

/// Einstellungen des Live-Webservers. Der Server selbst läuft nie ungefragt: er wird in den Einstellungen gestartet.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct WebSettings {
    pub port: u16,
    /// Auch von anderen Geräten im lokalen Netz erreichbar (sonst nur von diesem Mac).
    pub lan: bool,
    /// Salz und Hash des Passworts (nie das Passwort selbst).
    pub pw_salt: String,
    pub pw_hash: String,
    /// Gekoppelt: Host und Web-Clients zeigen dieselbe Seite.
    pub coupled: bool,
}

impl Default for WebSettings {
    fn default() -> Self {
        WebSettings { port: 8787, lan: false, pw_salt: String::new(), pw_hash: String::new(), coupled: false }
    }
}

fn margin28() -> u8 {
    28
}
fn eleven() -> f32 {
    11.0
}
fn one() -> f32 {
    1.0
}
fn ten() -> u32 {
    10
}
fn fortnight() -> u32 {
    14
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            pages_left: true,
            notebooks_hidden: false,
            dark: false,
            skin: default_skin(),
            classic_sections_w: 0.0,
            classic_nav_w: 0.0,
            custom_skins: vec![],
            always_show_containers: false,
            new_page_lines: Lines::None,
            page_sort: PageSort::Manual,
            show_dates: true,
            follow_system: true,
            smooth_caret: true,
            default_font: None,
            extra_fonts: vec![],
            default_size: 11.0,
            default_zoom: 1.0,
            line_spacing: 1.0,
            custom_tags: vec![],
            print_landscape: false,
            print_margin: 28,
            print_numbers: false,
            print_header: false,
            fav_formulas: vec![],
            formula_keys: vec![],
            ribbon_folded: false,
            compact_bar: false,
            swipe_nav: false,
            menubar_icon: false,
            hidden_tabs: vec![],
            english: false,
            hide_locked_names: false,
            check_updates: true,
            lib_lock: None,
            custom_keys: vec![],
            trusted_plugins: vec![],
            spellcheck: true,
            auto_lists: true,
            auto_calc: true,
            auto_typography: true,
            shape_assist: false,
            smooth_ink: true,
            shrink_images: true,
            pens: vec![],
            own_colors: vec![],
            own_highlights: vec![],
            styles: vec![],
            replacements: vec![],
            saved_searches: vec![],
            ocr: true,
            reopen_last: true,
            last_page: 0,
            start_page: None,
            intro_seen: false,
            backup_days: 14,
            lock_minutes: 10,
            backup_dir: None,
            git_notebooks: vec![],
            new_page_color: None,
            ribbon_labels: true,
            web: WebSettings::default(),
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct SecMeta {
    #[serde(default)]
    pub group: String,
    /// Vorlage für neue Seiten: `o:` + Titel der eigenen oder `b:` + Name der mitgelieferten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Hash of the password (a lock against casual opening, not encryption).
    /// Only in libraries from before encryption; replaced on the first unlock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pw: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock: Option<Lock>,
    /// Hint for the password, readable without it (so nothing secret belongs in it).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hint: String,
}

pub fn pw_hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    ("notizbuch-salt", s).hash(&mut h);
    h.finish()
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Library {
    pub notebooks: Vec<Notebook>,
    #[serde(default)]
    pub trash: Vec<TrashItem>,
    /// Section groups and passwords, by section id.
    #[serde(default)]
    pub secmeta: std::collections::HashMap<u64, SecMeta>,
    pub next_id: u64,
    #[serde(default)]
    pub settings: Settings,
    /// Page templates made from the user's own pages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub templates: Vec<Page>,
}

impl Library {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    /// The highest id in use anywhere: notebooks, sections, pages, notes, trash and templates.
    pub fn max_id(&self) -> u64 {
        fn page(p: &Page) -> u64 {
            p.items.iter().map(|c| c.id).chain([p.id]).max().unwrap_or(0)
        }
        fn section(s: &Section) -> u64 {
            s.pages.iter().map(page).chain(s.sealed.iter().map(|x| x.id)).chain([s.id]).max().unwrap_or(0)
        }
        let nb = self.notebooks.iter().flat_map(|n| n.sections.iter().map(section).chain([n.id])).max().unwrap_or(0);
        let trash = self
            .trash
            .iter()
            .map(|t| match &t.what {
                Trashed::Page { page: p, .. } => page(p),
                Trashed::Section { section: s, .. } => section(s),
                Trashed::SealedPage { page: p, .. } => p.id,
            })
            .max()
            .unwrap_or(0);
        let templates = self.templates.iter().map(page).max().unwrap_or(0);
        let meta = self.secmeta.keys().copied().max().unwrap_or(0);
        nb.max(trash).max(templates).max(meta)
    }

    /// Two pages with one id share one file on disk, and the later one would be lost. The first keeps
    /// its id, each later one gets a new one (its content is the same until it is edited). Returns how many.
    pub fn fix_duplicate_page_ids(&mut self) -> usize {
        let mut seen: std::collections::HashSet<u64> = Default::default();
        let mut dup: Vec<(usize, usize, usize)> = vec![];
        for (n, nb) in self.notebooks.iter().enumerate() {
            for (s, sec) in nb.sections.iter().enumerate() {
                for (p, page) in sec.pages.iter().enumerate() {
                    if !seen.insert(page.id) {
                        dup.push((n, s, p));
                    }
                }
                for sl in &sec.sealed {
                    seen.insert(sl.id);
                }
            }
        }
        let mut fixed = dup.len();
        for (n, s, p) in dup {
            let id = self.new_id();
            self.notebooks[n].sections[s].pages[p].id = id;
        }
        for i in 0..self.trash.len() {
            let id = match &self.trash[i].what {
                Trashed::Page { page, .. } if seen.contains(&page.id) => self.new_id(),
                _ => continue,
            };
            if let Trashed::Page { page, .. } = &mut self.trash[i].what {
                page.id = id;
                fixed += 1;
            }
        }
        fixed
    }

    /// After loading (an older backup, an import): new ids must never repeat one that is in use, or a
    /// new picture file could overwrite a picture that is still shown somewhere.
    pub fn raise_next_id(&mut self) {
        self.next_id = self.next_id.max(self.max_id());
    }

    /// Gives every note of a copied page its own id and keeps what refers to notes (looks, arrows,
    /// charts, embedded notes) pointing at the copies.
    pub fn fresh_note_ids(&mut self, page: &mut Page) {
        let map: std::collections::BTreeMap<u64, u64> = page.items.iter().map(|c| c.id).collect::<Vec<_>>().into_iter().map(|old| (old, self.new_id())).collect();
        for c in page.items.iter_mut() {
            if let Some(n) = map.get(&c.id) {
                c.id = *n;
            }
            if let Body::Chart { source, .. } = &mut c.body {
                if let Some(n) = map.get(source) {
                    *source = *n;
                }
            }
        }
        page.looks = std::mem::take(&mut page.looks).into_iter().map(|(k, v)| (map.get(&k).copied().unwrap_or(k), v)).collect();
        for k in page.connectors.iter_mut() {
            k.from = map.get(&k.from).copied().unwrap_or(k.from);
            k.to = map.get(&k.to).copied().unwrap_or(k.to);
        }
    }

    /// Notebook, section and page given by ids, if they still exist.
    pub fn find_page(&self, page: u64) -> Option<(usize, usize, usize)> {
        for (ni, nb) in self.notebooks.iter().enumerate() {
            for (si, s) in nb.sections.iter().enumerate() {
                if let Some(pi) = s.pages.iter().position(|p| p.id == page) {
                    return Some((ni, si, pi));
                }
            }
        }
        None
    }

    /// Shows what formulas can do.
    fn formula_page(lib: &mut Library) -> Page {
        use crate::mathtex::parse;
        let mut p = Page::new(lib.new_id(), "Formeln");
        let text = |p: &mut Page, paras: &[&str]| {
            paras
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let t: String = s.split('$').enumerate().map(|(k, part)| if k % 2 == 0 { part.to_string() } else { p.add_math(parse(part)).map(String::from).unwrap_or_default() }).collect();
                    if i == 0 { Paragraph::styled(&t, ParaStyle::H2) } else { Paragraph::new(&t) }
                })
                .collect::<Vec<_>>()
        };
        let left = text(
            &mut p,
            &[
                "Formeln im Text",
                "Drücke ⌥= oder ⌥⌘M und tippe los: Aus a/b wird $\\frac{a}{b}$, aus x^2 wird $x^{2}$ und aus \\alpha + Leertaste $\\alpha$.",
                "Die Lösungen von $ax^{2}+bx+c=0$ sind $x_{1,2}=\\frac{-b\\pm\\sqrt{b^{2}-4ac}}{2a}$, sofern $a\\neq 0$ ist.",
                "Für alle $n\\in\\mathbb{N}$ gilt $\\sum_{k=1}^{n}k=\\frac{n\\left(n+1\\right)}{2}$.",
                "Tippst du in einer Formel = und drückst ⇥, wird gerechnet: $\\frac{3}{4}+\\sqrt{16}=4,75$",
            ],
        );
        let right = text(&mut p, &["Formeln auf der Seite", "Sie stehen für sich und lassen sich frei verschieben."]);
        for (x, y, paras) in [(48.0, 140.0, left), (640.0, 140.0, right)] {
            let id = lib.new_id();
            p.items.push(Container { id, x, y, w: 520.0, body: Body::Text { paras } });
        }
        for (x, y, tex) in [
            (640.0, 220.0, "f\\left(x\\right)=\\sum_{n=0}^{\\infty}\\frac{f^{\\left(n\\right)}\\left(a\\right)}{n!}\\left(x-a\\right)^{n}"),
            (640.0, 310.0, "\\int_{-\\infty}^{\\infty}e^{-x^{2}}dx=\\sqrt{\\pi}"),
            (640.0, 390.0, "R=\\begin{pmatrix}\\cos\\varphi&-\\sin\\varphi&0\\\\\\sin\\varphi&\\cos\\varphi&0\\\\0&0&1\\end{pmatrix}"),
            (640.0, 500.0, "\\left|x\\right|=\\begin{cases}x&\\text{für }x\\ge 0\\\\-x&\\text{sonst}\\end{cases}"),
            (48.0, 470.0, "\\vec{F}=m\\cdot\\ddot{\\vec{x}},\\quad\\lim_{h\\to 0}\\frac{f\\left(x+h\\right)-f\\left(x\\right)}{h}"),
        ] {
            let id = lib.new_id();
            p.items.push(Container { id, x, y, w: 300.0, body: Body::Math { row: parse(tex) } });
        }
        p
    }

    pub fn sample() -> Library {
        let mut lib = Library { notebooks: vec![], trash: vec![], secmeta: Default::default(), next_id: 0, settings: Settings::default(), templates: vec![] };
        let nb_id = lib.new_id();
        let mut sections = vec![];

        // Section 1: quick notes
        let sid = lib.new_id();
        let pid = lib.new_id();
        let mut p = Page::new(pid, "Willkommen");
        let cid = lib.new_id();
        let mut intro = Paragraph::new("Klicke irgendwo auf die Seite und schreibe los.");
        intro.format_range(0, 7, |f| f.bold = true);
        p.items.push(Container {
            id: cid,
            x: 48.0,
            y: 140.0,
            w: 520.0,
            body: Body::Text {
                paras: vec![
                    Paragraph::styled("Erste Schritte", ParaStyle::H1),
                    intro,
                    Paragraph::new("Notizfelder lassen sich am oberen Rand verschieben.").with_list(ListKind::Bullet, 0),
                    Paragraph::new("Mit ⇥ rückst du ein, mit ⇧⇥ wieder aus.").with_list(ListKind::Bullet, 0),
                    Paragraph::new("Unterpunkte funktionieren genauso.").with_list(ListKind::Bullet, 1),
                    Paragraph::new("Tags setzt du mit ⌘1 bis ⌘9.").with_list(ListKind::Bullet, 0),
                ],
            },
        });
        let cid2 = lib.new_id();
        p.items.push(Container {
            id: cid2,
            x: 620.0,
            y: 140.0,
            w: 300.0,
            body: Body::Text {
                paras: vec![
                    Paragraph::styled("Heute erledigen", ParaStyle::H3),
                    Paragraph::new("Einkaufsliste schreiben").with_tag(0, true),
                    Paragraph::new("Ideen sammeln").with_tag(0, false),
                    Paragraph::new("Wichtigen Termin eintragen").with_tag(1, false),
                    Paragraph::new("Wie funktioniert das Raster?").with_tag(2, false),
                ],
            },
        });
        let tid = lib.new_id();
        p.items.push(Container {
            id: tid,
            x: 48.0,
            y: 380.0,
            w: 420.0,
            body: Body::Table {
                cells: vec![
                    vec!["Tag".into(), "Thema".into(), "Status".into()],
                    vec!["Montag".into(), "Planung".into(), "fertig".into()],
                    vec!["Dienstag".into(), "Entwurf".into(), "offen".into()],
                ],
                widths: vec![110.0, 160.0, 110.0],
                borders: true,
                style: TableStyle { header: true, cells: vec![], spans: vec![], cond: vec![], rich: vec![] },
            },
        });
        let mid = lib.new_id();
        p.items.push(Container {
            id: mid,
            x: 520.0,
            y: 520.0,
            w: 300.0,
            body: Body::Math { row: crate::math::type_str("x=(-b+-√(b^2-4ac))/2a") },
        });
        p.strokes.push(Stroke {
            kind: InkKind::Highlighter,
            color: [0xFF, 0xFC, 0x00],
            mm: 5.0,
            pts: (0..30).map(|i| [640.0 + i as f32 * 6.0, 170.0 + (i as f32 * 0.3).sin()]).collect(),
            fill: None,
            dashed: false,
        });
        p.strokes.push(Stroke {
            kind: InkKind::Pen,
            color: [0xE7, 0x12, 0x24],
            mm: 0.5,
            pts: (0..=40)
                .map(|i| {
                    let a = i as f32 / 40.0 * std::f32::consts::TAU;
                    [760.0 + 70.0 * a.cos(), 430.0 + 34.0 * a.sin()]
                })
                .collect(),
            fill: None,
            dashed: false,
        });
        let mut p2 = Page::new(lib.new_id(), "Besprechungsnotizen");
        let c3 = lib.new_id();
        p2.items.push(Container {
            id: c3,
            x: 48.0,
            y: 140.0,
            w: 500.0,
            body: Body::Text {
                paras: vec![
                    Paragraph::styled("Teilnehmende", ParaStyle::H2),
                    Paragraph::new("Team A").with_list(ListKind::Number, 0),
                    Paragraph::new("Team B").with_list(ListKind::Number, 0),
                    Paragraph::styled("Beschlüsse", ParaStyle::H2),
                    Paragraph::new("Nächstes Treffen in zwei Wochen.").with_tag(4, false),
                    Paragraph::styled("Gute Notizen sparen später Zeit.", ParaStyle::Quote),
                    Paragraph::styled("Tipp: Tippe „/“ und wähle „Hinweis“ für eine farbige Box.", ParaStyle::Info),
                ],
            },
        });
        let mut p3 = Page::new(lib.new_id(), "Details");
        p3.level = 1;
        let c4 = lib.new_id();
        p3.items.push(Container {
            id: c4,
            x: 48.0,
            y: 140.0,
            w: 460.0,
            body: Body::Text {
                paras: vec![
                    Paragraph::new("Eine Unterseite gehört zur Seite darüber."),
                    Paragraph::styled("let summe = a + b;", ParaStyle::Code),
                ],
            },
        });
        let p4 = Library::formula_page(&mut lib);
        sections.push(Section { id: sid, name: "Schnelle Notizen".into(), color: 0, pages: vec![p, p2, p3, p4], sealed: vec![] });

        let s2 = lib.new_id();
        let mut pp = Page::new(lib.new_id(), "Projektübersicht");
        pp.lines = Lines::RuleCollege;
        let c5 = lib.new_id();
        pp.items.push(Container {
            id: c5,
            x: 48.0,
            y: 140.0,
            w: 480.0,
            body: Body::Text {
                paras: vec![
                    Paragraph::styled("Ziele", ParaStyle::H1),
                    Paragraph::new("Erste Version fertigstellen").with_tag(0, false),
                    Paragraph::new("Rückmeldungen einholen").with_tag(0, false),
                ],
            },
        });
        sections.push(Section { id: s2, name: "Projekte".into(), color: 1, pages: vec![pp], sealed: vec![] });

        let s3 = lib.new_id();
        let pi = Page::new(lib.new_id(), "Ideensammlung");
        sections.push(Section { id: s3, name: "Ideen".into(), color: 2, pages: vec![pi], sealed: vec![] });

        lib.notebooks.push(Notebook { id: nb_id, name: "Mein Notizbuch".into(), color: 0, sections, expanded: true, archived: false });

        let nb2 = lib.new_id();
        let s4 = lib.new_id();
        let pr = Page::new(lib.new_id(), "Rezepte");
        lib.notebooks.push(Notebook {
            id: nb2,
            name: "Privat".into(),
            color: 6,
            sections: vec![Section { id: s4, name: "Allgemein".into(), color: 5, pages: vec![pr], sealed: vec![] }],
            expanded: false,
            archived: false,
        });
        lib
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;
    #[test]
    fn recording_mark_survives_saving_and_old_files_load() {
        let mut p = Paragraph::new("Notiz");
        assert!(serde_json::to_string(&p).unwrap().find("rec").is_none());
        p.rec = Some(("Aufnahme.m4a".into(), 12.5));
        let json = serde_json::to_string(&p).unwrap();
        let back: Paragraph = serde_json::from_str(&json).unwrap();
        assert_eq!(back.rec, Some(("Aufnahme.m4a".to_string(), 12.5)));
        let old: Paragraph = serde_json::from_str(r#"{"text":"alt"}"#).unwrap();
        assert!(old.rec.is_none() && old.text == "alt");
        let (_, second) = p.split_off(2).rec.map_or((0, 0.0), |r| (1, r.1));
        assert_eq!(second, 0.0);
    }

    #[test]
    fn column_rules_colour_cells() {
        let cells: Vec<Vec<String>> = [["Wert"], ["-2"], ["5"], ["10"]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        let mut st = TableStyle { header: true, ..Default::default() };
        assert!(st.cond_colors(&cells).iter().all(|r| r[0].is_none()));
        st.cond = vec![(0, 2)];
        let c = st.cond_colors(&cells);
        assert!(c[0][0].is_none() && c[1][0].is_some() && c[2][0].is_none());
        st.cond = vec![(0, 3)];
        let c = st.cond_colors(&cells);
        assert_eq!((c[1][0].map(|x| x[0]), c[3][0].map(|x| x[1])), (Some(0xE5), Some(0xA4)));
        st.cond = vec![(0, 1)];
        let c = st.cond_colors(&cells);
        assert!(c[1][0].unwrap()[3] < c[3][0].unwrap()[3]);
    }

    #[test]
    fn case_change_keeps_length_and_format() {
        let mut p = Paragraph::new("hallo große Welt");
        p.change_case(0, 16, 0);
        assert_eq!(p.text, "HALLO GROßE WELT");
        p.change_case(0, 16, 1);
        assert_eq!(p.text, "hallo große welt");
        p.change_case(6, 16, 2);
        assert_eq!(p.text, "hallo Große Welt");
        assert_eq!(p.char_len(), 16);
        p.change_case(0, 5, 2);
        assert_eq!(p.text, "Hallo Große Welt");
    }

    #[test]
    fn merge_and_split() {
        let mut cells = vec![vec!["a".to_string(), "b".into(), "c".into()], vec!["x".into(), "y".into(), "z".into()]];
        let mut st = TableStyle::default();
        assert!(st.merge_right(&mut cells, 0, 0));
        assert_eq!(cells[0], vec!["a b", "", "c"]);
        assert_eq!(st.span(0, 0), Some(2));
        assert_eq!(st.covered_by(0, 1), Some(0));
        assert!(st.merge_right(&mut cells, 0, 1));
        assert_eq!(st.span(0, 0), Some(3));
        assert!(!st.merge_right(&mut cells, 0, 0));
        assert!(st.split(0, 2));
        assert_eq!(st.covered_by(0, 1), None);
        assert_eq!(st.span(1, 0), None);
    }
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

/// The colours a page can be marked with in the page list.
pub const PAGE_COLORS: [(&str, [u8; 3]); 7] = [
    ("Rot", [0xE5, 0x4B, 0x4B]),
    ("Orange", [0xF2, 0x8C, 0x28]),
    ("Gelb", [0xF2, 0xC9, 0x4C]),
    ("Grün", [0x4C, 0xB0, 0x5C]),
    ("Blau", [0x3B, 0x82, 0xF6]),
    ("Violett", [0x9B, 0x6B, 0xDB]),
    ("Grau", [0x8E, 0x8E, 0x93]),
];

#[cfg(test)]
mod rich_cell_tests {
    use super::*;

    fn bold(n: usize) -> Vec<CharFmt> {
        vec![CharFmt { bold: true, ..Default::default() }; n]
    }

    #[test]
    fn formats_follow_their_text_and_old_files_load() {
        let mut st = TableStyle::default();
        st.set_rich(1, 0, "Montag", bold(6));
        let mut cells = vec![vec!["Tag".to_string()], vec!["Montag".to_string()]];
        assert!(st.rich_fmt(1, 0, "Montag").is_some());
        // A row is inserted above: the format moves with its unique text.
        cells.insert(1, vec!["neu".to_string()]);
        st.reanchor(&cells);
        assert!(st.rich_fmt(2, 0, "Montag").is_some());
        assert!(st.rich_fmt(1, 0, "Montag").is_none());
        // Text changed from outside: the format no longer counts.
        assert!(st.rich_fmt(2, 0, "Montag!").is_none());
        // Plain formats leave nothing behind.
        st.set_rich(2, 0, "Montag", vec![CharFmt::default(); 6]);
        assert!(st.rich.is_empty());
        // A table written before this field existed loads, and an unchanged style writes no new key.
        let old: TableStyle = serde_json::from_str(r#"{"header":true}"#).unwrap();
        assert!(old.rich.is_empty());
        assert!(!serde_json::to_string(&old).unwrap().contains("rich"));
    }
}

#[cfg(test)]
mod frame_cost_tests {
    use super::*;

    /// Every frame copies the shown page and compares it afterwards (for undo); this must stay cheap even for a page full of ink.
    #[test]
    fn copy_and_compare_of_a_heavy_page_is_quick() {
        let mut p = Page::new(1, "Schwer");
        for i in 0..3000 {
            let pts = (0..100).map(|k| [k as f32 + i as f32, k as f32]).collect();
            p.strokes.push(Stroke { kind: InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts, fill: None, dashed: false });
        }
        let t = std::time::Instant::now();
        for _ in 0..20 {
            let c = p.clone();
            assert!(c == p);
        }
        let per_frame = t.elapsed().as_secs_f64() / 20.0;
        eprintln!("Kopieren und Vergleichen einer Seite mit 3000 Strichen: {:.2} ms", per_frame * 1000.0);
        assert!(per_frame < 0.05, "zu langsam: {per_frame}");
    }
}

#[cfg(test)]
mod stub_tests {
    use super::*;

    #[test]
    fn a_stub_shows_what_the_page_list_needs() {
        let mut p = Page::new(7, "Titel");
        p.level = 1;
        p.favorite = true;
        p.mark = 2;
        p.items.push(Container { id: 3, x: 0.0, y: 0.0, w: 200.0, body: Body::Text { paras: vec![Paragraph::new("Erste Zeile"), Paragraph::new("zweite")] } });
        p.strokes.push(Stroke { kind: InkKind::Pen, color: [0, 0, 0], mm: 0.5, pts: vec![[0.0, 0.0]; 500], fill: None, dashed: false });
        let s = p.stub();
        assert_eq!((s.id, s.title.as_str(), s.level, s.favorite, s.mark), (7, "Titel", 1, true, 2));
        assert_eq!(s.preview(), p.preview());
        assert!(s.strokes.is_empty());
        let sec = Section { id: 1, name: "A".into(), color: 0, pages: vec![p], sealed: vec![] };
        assert_eq!(sec.stub().pages.len(), 1);
    }
}

#[cfg(test)]
mod notebook_list_tests {
    use super::*;

    #[test]
    fn notebook_list_option_is_off_by_default_and_old_libraries_stay_readable() {
        assert!(!Settings::default().notebooks_hidden);
        let mut v = serde_json::to_value(Settings::default()).unwrap();
        v.as_object_mut().unwrap().remove("notebooks_hidden");
        let old: Settings = serde_json::from_value(v).unwrap();
        assert!(!old.notebooks_hidden, "fehlendes Feld heißt: Liste bleibt sichtbar");
        let mut on = Settings::default();
        on.notebooks_hidden = true;
        let back: Settings = serde_json::from_value(serde_json::to_value(&on).unwrap()).unwrap();
        assert!(back.notebooks_hidden);
    }
}
