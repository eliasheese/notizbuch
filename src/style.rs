//! Colours, paragraph styles, tags, ink defaults and fonts.
//! Values and their sources are listed in MECHANICS.md.

use crate::model::{InkKind, ParaStyle, Rgb};
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static DEFAULT_SIZE: AtomicU32 = AtomicU32::new(0);
static DEFAULT_FONT: AtomicU32 = AtomicU32::new(0); // index + 1, 0 = standard

/// The font and size chosen in the settings for ordinary text.
pub fn set_default_font(font: Option<u8>, size: f32) {
    DEFAULT_FONT.store(font.map(|f| f as u32 + 1).unwrap_or(0), Ordering::Relaxed);
    DEFAULT_SIZE.store(size.to_bits(), Ordering::Relaxed);
}

pub fn default_font() -> Option<u8> {
    DEFAULT_FONT.load(Ordering::Relaxed).checked_sub(1).map(|f| f as u8)
}

pub fn default_size() -> f32 {
    let v = f32::from_bits(DEFAULT_SIZE.load(Ordering::Relaxed));
    if v > 0.0 { v } else { 11.0 }
}

pub fn c(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

/// Notebook / section colours (design values of Notizbuch).
pub const BASE_COLORS: [Rgb; 16] = [
    [0x8A, 0xA8, 0xE4],
    [0xFF, 0xD8, 0x69],
    [0xB7, 0xC9, 0x97],
    [0xEE, 0x95, 0x97],
    [0xB4, 0x9E, 0xDE],
    [0x91, 0xBA, 0xAE],
    [0xF6, 0xB0, 0x78],
    [0xD5, 0xA4, 0xBB],
    [0x9B, 0xBB, 0xD2],
    [0xAB, 0x9C, 0xB7],
    [0xE8, 0xD1, 0x99],
    [0xF5, 0xF9, 0x6F],
    [0xAD, 0xE7, 0x92],
    [0x4D, 0xBC, 0xCA],
    [0xBA, 0x75, 0x75],
    [0x95, 0x95, 0xAA],
];

/// Stronger navigation colours of the same 16 slots.
pub const NAV_COLORS: [Rgb; 16] = [
    [0x00, 0x4F, 0x8B],
    [0xFF, 0xC1, 0x14],
    [0x00, 0x8C, 0x3A],
    [0xE7, 0x12, 0x24],
    [0xAB, 0x00, 0x8B],
    [0x00, 0xA0, 0xD7],
    [0xF6, 0x63, 0x0D],
    [0xD2, 0x00, 0x78],
    [0x00, 0x69, 0xAF],
    [0x5B, 0x2D, 0x90],
    [0xC6, 0xA3, 0x77],
    [0x7E, 0xC4, 0x00],
    [0x00, 0xB4, 0x4B],
    [0x1E, 0xC3, 0xB4],
    [0xC1, 0x00, 0x52],
    [0x84, 0x93, 0x98],
];

pub const COLOR_NAMES: [&str; 16] = [
    "Blau",
    "Gelb",
    "Grün",
    "Rot",
    "Lila",
    "Zyan",
    "Orange",
    "Magenta",
    "Blaunebel",
    "Lilanebel",
    "Hellbraun",
    "Zitronengelb",
    "Apfelgrün",
    "Blaugrün",
    "Rote Kreide",
    "Silber",
];

/// The user's macOS accent colour (System Settings › Appearance).
pub fn accent() -> Color32 {
    crate::mac::accent()
}

/// A light tint of the accent colour for selected states.
pub fn accent_light() -> Color32 {
    let p = crate::mac::pal();
    crate::mac::mix_col(p.window, p.accent, 0.18)
}

/// Text highlight colours offered in the ribbon (estimated: common office highlight set).
pub const HIGHLIGHTS: [Rgb; 8] = [
    [0xFF, 0xFF, 0x00],
    [0x00, 0xFF, 0x00],
    [0x00, 0xFF, 0xFF],
    [0xFF, 0x00, 0xFF],
    [0x00, 0x80, 0xFF],
    [0xFF, 0x80, 0x00],
    [0xC0, 0xC0, 0xC0],
    [0xFF, 0xC0, 0xCB],
];

/// Font colours offered in the ribbon: black plus the 16 navigation colours.
pub fn font_colors() -> Vec<Rgb> {
    let mut v = vec![[0, 0, 0], [0x59, 0x59, 0x59]];
    v.extend_from_slice(&NAV_COLORS);
    v
}

// ---------------------------------------------------------------- paragraph styles

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fam {
    Body,
    Light,
    Mono,
}

pub struct StyleProps {
    pub size_pt: f32,
    pub color: Option<Rgb>,
    pub fam: Fam,
    pub bold: bool,
    pub italic: bool,
    /// Extra space above the paragraph, in pixels at 100 %.
    pub space_before: f32,
}

impl ParaStyle {
    pub const ALL: [ParaStyle; 14] = [
        ParaStyle::H1,
        ParaStyle::H2,
        ParaStyle::H3,
        ParaStyle::H4,
        ParaStyle::H5,
        ParaStyle::H6,
        ParaStyle::PageTitle,
        ParaStyle::Citation,
        ParaStyle::Quote,
        ParaStyle::Code,
        ParaStyle::Info,
        ParaStyle::Warning,
        ParaStyle::Note,
        ParaStyle::Normal,
    ];

    /// Farbe und Symbol einer Hinweisbox.
    pub fn callout(self) -> Option<(Rgb, &'static str)> {
        match self {
            ParaStyle::Info => Some(([0x1C, 0x6E, 0xD6], "i")),
            ParaStyle::Warning => Some(([0xF0, 0x8C, 0x00], "!")),
            ParaStyle::Note => Some(([0x2F, 0x9E, 0x44], "✓")),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            ParaStyle::Normal => "Normal",
            ParaStyle::H1 => "Überschrift 1",
            ParaStyle::H2 => "Überschrift 2",
            ParaStyle::H3 => "Überschrift 3",
            ParaStyle::H4 => "Überschrift 4",
            ParaStyle::H5 => "Überschrift 5",
            ParaStyle::H6 => "Überschrift 6",
            ParaStyle::PageTitle => "Seitentitel",
            ParaStyle::Citation => "Zitat (Quelle)",
            ParaStyle::Quote => "Zitat",
            ParaStyle::Code => "Code",
            ParaStyle::Info => "Hinweis: Info",
            ParaStyle::Warning => "Hinweis: Warnung",
            ParaStyle::Note => "Hinweis: Merke",
        }
    }
    /// Gliederungsebene einer Überschrift (1 ist die höchste), sonst `None`.
    pub fn outline_level(self) -> Option<u8> {
        match self {
            ParaStyle::H1 => Some(1),
            ParaStyle::H2 => Some(2),
            ParaStyle::H3 => Some(3),
            ParaStyle::H4 => Some(4),
            ParaStyle::H5 => Some(5),
            ParaStyle::H6 => Some(6),
            _ => None,
        }
    }

    pub fn is_heading(self) -> bool {
        matches!(
            self,
            ParaStyle::H1 | ParaStyle::H2 | ParaStyle::H3 | ParaStyle::H4 | ParaStyle::H5 | ParaStyle::H6 | ParaStyle::PageTitle
        )
    }
    /// Normal = Calibri 11; Citation = #595959 Calibri 9;
    /// heading sizes and colours are estimated.
    pub fn props(self) -> StyleProps {
        let p = |size_pt, color: Option<Rgb>, fam, bold, italic, space_before| StyleProps {
            size_pt,
            color,
            fam,
            bold,
            italic,
            space_before,
        };
        match self {
            ParaStyle::Normal => p(default_size(), None, Fam::Body, false, false, 0.0),
            ParaStyle::H1 => p(16.0, Some([0x1E, 0x4E, 0x79]), Fam::Body, false, false, 6.0),
            ParaStyle::H2 => p(14.0, Some([0x2E, 0x75, 0xB5]), Fam::Body, false, false, 5.0),
            ParaStyle::H3 => p(12.0, Some([0x1F, 0x37, 0x63]), Fam::Body, false, false, 4.0),
            ParaStyle::H4 => p(12.0, Some([0x2F, 0x54, 0x96]), Fam::Body, false, true, 4.0),
            ParaStyle::H5 => p(11.0, Some([0x2F, 0x54, 0x96]), Fam::Body, true, false, 3.0),
            ParaStyle::H6 => p(11.0, Some([0x2F, 0x54, 0x96]), Fam::Body, true, true, 3.0),
            ParaStyle::PageTitle => p(20.0, None, Fam::Light, false, false, 4.0),
            ParaStyle::Citation => p(9.0, Some([0x59, 0x59, 0x59]), Fam::Body, false, false, 0.0),
            ParaStyle::Quote => p(11.0, Some([0x59, 0x59, 0x59]), Fam::Body, false, true, 0.0),
            ParaStyle::Code => p(11.0, None, Fam::Mono, false, false, 0.0),
            ParaStyle::Info | ParaStyle::Warning | ParaStyle::Note => p(default_size(), None, Fam::Body, false, false, 2.0),
        }
    }
}

/// Points to pixels at 100 % zoom (96 dpi).
pub const PT_TO_PX: f32 = 96.0 / 72.0;
/// Millimetres to pixels at 100 % zoom (96 dpi).
pub const MM_TO_PX: f32 = 96.0 / 25.4;

pub const FONT_SIZES: [f32; 16] = [8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 36.0, 48.0];

// ---------------------------------------------------------------- tags

#[derive(Clone, Copy, PartialEq)]
pub enum TagIcon {
    Check,
    Glyph(&'static str),
    Highlight,
}

pub struct TagDef {
    pub name: &'static str,
    pub icon: TagIcon,
    pub color: Rgb,
    pub highlight: Option<Rgb>,
}

const fn t(name: &'static str, icon: TagIcon, color: Rgb, highlight: Option<Rgb>) -> TagDef {
    TagDef { name, icon, color, highlight }
}

/// The standard tag set; the first nine have Ctrl+1 … Ctrl+9.
pub const TAGS: &[TagDef] = &[
    t("Aufgabe", TagIcon::Check, [0x2F, 0x54, 0x96], None),
    t("Wichtig", TagIcon::Glyph("★"), [0xF2, 0xB7, 0x00], None),
    t("Frage", TagIcon::Glyph("?"), [0x7B, 0x2F, 0xBE], None),
    t("Für später merken", TagIcon::Highlight, [0xB0, 0x9A, 0x00], Some([0xFF, 0xFF, 0x00])),
    t("Definition", TagIcon::Highlight, [0x2E, 0x8B, 0x2E], Some([0x92, 0xF0, 0x92])),
    t("Hervorheben", TagIcon::Glyph("✎"), [0xC0, 0x30, 0x30], None),
    t("Kontakt", TagIcon::Glyph("☺"), [0x2F, 0x54, 0x96], None),
    t("Adresse", TagIcon::Glyph("⌂"), [0x2F, 0x54, 0x96], None),
    t("Telefonnummer", TagIcon::Glyph("☎"), [0x2F, 0x54, 0x96], None),
    t("Zu besuchende Website", TagIcon::Glyph("◎"), [0x00, 0x78, 0xD4], None),
    t("Idee", TagIcon::Glyph("☀"), [0xE0, 0xA0, 0x00], None),
    t("Kennwort", TagIcon::Glyph("⚿"), [0x80, 0x80, 0x80], None),
    t("Kritisch", TagIcon::Glyph("!"), [0xE7, 0x12, 0x24], None),
    t("Projekt A", TagIcon::Glyph("A"), [0xE7, 0x12, 0x24], None),
    t("Projekt B", TagIcon::Glyph("B"), [0xF2, 0xB7, 0x00], None),
    t("Film ansehen", TagIcon::Glyph("▶"), [0x5B, 0x2D, 0x90], None),
    t("Buch lesen", TagIcon::Glyph("▤"), [0x8B, 0x45, 0x13], None),
    t("Musik hören", TagIcon::Glyph("♫"), [0x00, 0x8C, 0x3A], None),
    t("Quelle für Artikel", TagIcon::Glyph("✍"), [0x2F, 0x54, 0x96], None),
    t("Für Blog merken", TagIcon::Glyph("✉"), [0xD2, 0x00, 0x78], None),
    t("Mit Person A besprechen", TagIcon::Glyph("☻"), [0x00, 0x8C, 0x3A], None),
    t("Mit Person B besprechen", TagIcon::Glyph("☻"), [0xF6, 0x63, 0x0D], None),
    t("Mit Vorgesetzten besprechen", TagIcon::Glyph("☻"), [0xE7, 0x12, 0x24], None),
    t("Per E-Mail senden", TagIcon::Glyph("✉"), [0x00, 0x78, 0xD4], None),
    t("Besprechung planen", TagIcon::Glyph("▦"), [0x00, 0x78, 0xD4], None),
    t("Rückruf", TagIcon::Glyph("☏"), [0x00, 0x78, 0xD4], None),
    t("Aufgabe Priorität 1", TagIcon::Check, [0xE7, 0x12, 0x24], None),
    t("Aufgabe Priorität 2", TagIcon::Check, [0xF2, 0xB7, 0x00], None),
    t("Kundenanfrage", TagIcon::Check, [0x00, 0x8C, 0x3A], None),
];

// ---------------------------------------------------------------- ink

/// Pen widths in mm.
pub const PEN_MM: [f32; 6] = [0.25, 0.35, 0.5, 1.0, 2.0, 3.5];
/// Highlighter widths in mm.
pub const HIGHLIGHTER_MM: [f32; 5] = [2.0, 4.0, 6.0, 8.0, 10.0];
/// Eraser sizes in mm.
pub const ERASER_MM: [f32; 5] = [2.0, 2.5, 6.5, 7.5, 9.0];
/// Highlighter alpha 127/255.
pub const HIGHLIGHTER_ALPHA: u8 = 127;
/// Default pen: black, 2.8346 pt = 1 mm.
pub const DEFAULT_PEN: (Rgb, f32) = ([0, 0, 0], 1.0);
/// Default highlighter: #FFFC00, nib 5 mm tall.
pub const DEFAULT_HIGHLIGHTER: (Rgb, f32) = ([0xFF, 0xFC, 0x00], 5.0);
/// Default pencil: #849398, 1 mm.
pub const DEFAULT_PENCIL: (Rgb, f32) = ([0x84, 0x93, 0x98], 1.0);

pub fn ink_color(kind: InkKind, rgb: Rgb) -> Color32 {
    match kind {
        InkKind::Pen => c(rgb),
        InkKind::Pencil => Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 200),
        InkKind::Highlighter => Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 255 - HIGHLIGHTER_ALPHA),
    }
}

// ---------------------------------------------------------------- fonts

/// The fonts formulas are set in (KaTeX, SIL Open Font License, see assets/fonts/OFL-KaTeX.txt) and
/// the invisible font that reserves room for formulas inside text.
fn add_math_fonts(fonts: &mut FontDefinitions) {
    const FILES: [(&str, &[u8]); 10] = [
        ("main", include_bytes!("../assets/fonts/KaTeX_Main-Regular.ttf")),
        ("bold", include_bytes!("../assets/fonts/KaTeX_Main-Bold.ttf")),
        ("math", include_bytes!("../assets/fonts/KaTeX_Math-Italic.ttf")),
        ("ams", include_bytes!("../assets/fonts/KaTeX_AMS-Regular.ttf")),
        ("cal", include_bytes!("../assets/fonts/KaTeX_Caligraphic-Regular.ttf")),
        ("frak", include_bytes!("../assets/fonts/KaTeX_Fraktur-Regular.ttf")),
        ("size1", include_bytes!("../assets/fonts/KaTeX_Size1-Regular.ttf")),
        ("size2", include_bytes!("../assets/fonts/KaTeX_Size2-Regular.ttf")),
        ("size3", include_bytes!("../assets/fonts/KaTeX_Size3-Regular.ttf")),
        ("size4", include_bytes!("../assets/fonts/KaTeX_Size4-Regular.ttf")),
    ];
    let body = fonts.families.get(&fam_body()).cloned().unwrap_or_default();
    // macOS brings a font with every mathematical sign there is; it fills the gaps of KaTeX.
    let stix = std::fs::read("/System/Library/Fonts/Supplemental/STIXTwoMath.otf").ok();
    let has_stix = stix.is_some();
    if let Some(b) = stix {
        fonts.font_data.insert("km-stix".into(), FontData::from_owned(b));
    }
    for (name, bytes) in FILES {
        fonts.font_data.insert(format!("km-{name}"), FontData::from_static(bytes));
        let mut chain = vec![format!("km-{name}")];
        for fallback in ["km-main", "km-ams", "km-math"] {
            if !chain.iter().any(|c| c == fallback) {
                chain.push(fallback.into());
            }
        }
        if has_stix {
            chain.push("km-stix".into());
        }
        chain.extend(body.iter().cloned());
        fonts.families.insert(FontFamily::Name(format!("km-{name}").into()), chain);
    }
    fonts.font_data.insert("obj".into(), FontData::from_static(include_bytes!("../assets/fonts/obj.ttf")));
    fonts.families.insert(FontFamily::Name("obj".into()), vec!["obj".into()]);
}

static REAL_ITALIC: AtomicBool = AtomicBool::new(false);

pub fn fam_body() -> FontFamily {
    FontFamily::Name("body".into())
}

/// Family for a base font with bold/italic; second value says whether egui must slant it.
pub fn family_for(fam: Fam, bold: bool, italic: bool) -> (FontFamily, bool) {
    let real_italic = REAL_ITALIC.load(Ordering::Relaxed);
    let name = match (fam, bold, italic && real_italic) {
        (Fam::Mono, true, _) => "mono_b",
        (Fam::Mono, false, _) => "mono",
        (Fam::Light, false, false) => "light",
        (_, false, false) => "body",
        (_, true, false) => "body_b",
        (_, false, true) => "body_i",
        (_, true, true) => "body_bi",
    };
    let synth = italic && (!real_italic || fam == Fam::Mono);
    (FontFamily::Name(name.into()), synth)
}

/// Fonts offered besides the standard one, with their files (macOS, Windows).
pub const FONTS: [(&str, &str, &str); 7] = [
    ("Arial", "Arial", "arial"),
    ("Georgia", "Georgia", "georgia"),
    ("Times New Roman", "Times New Roman", "times"),
    ("Verdana", "Verdana", "verdana"),
    ("Trebuchet MS", "Trebuchet MS", "trebuc"),
    ("Courier New", "Courier New", "cour"),
    ("Comic Sans MS", "Comic Sans MS", "comic"),
];

/// Family of a chosen font; the flag asks for slanting if there is no italic cut.
pub fn font_family(i: u8, bold: bool, italic: bool) -> (FontFamily, bool) {
    if i as usize >= font_count() {
        return family_for(Fam::Body, bold, italic);
    }
    let cut = match (bold, italic) {
        (false, false) => "",
        (true, false) => "b",
        (false, true) => "i",
        (true, true) => "bi",
    };
    let synth = match FONTS.get(i as usize) {
        Some(f) => italic && f.0 == "Comic Sans MS",
        None => italic && EXTRA.lock().ok().and_then(|e| e.get(i as usize - FONTS.len()).map(|f| f.files[2].is_none() && f.files[3].is_none())).unwrap_or(false),
    };
    (FontFamily::Name(format!("user{i}{cut}").into()), synth)
}

use crate::model::ExtraFont;
use std::sync::Mutex;

/// Chosen system fonts (index `FONTS.len() + k` in a character format is entry k) and the font set without them.
static EXTRA: Mutex<Vec<ExtraFont>> = Mutex::new(Vec::new());
static BASE: Mutex<Option<FontDefinitions>> = Mutex::new(None);

/// How many chosen system fonts egui already knows (it takes new font sets one frame late; asking for a
/// family it does not have would panic).
static LIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PENDING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SET_PASS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

pub fn font_count() -> usize {
    FONTS.len() + LIVE.load(Ordering::Relaxed)
}

/// At the start of every frame: fonts set in an earlier frame are in use now.
pub fn tick_fonts(ctx: &egui::Context) {
    if ctx.cumulative_pass_nr() > SET_PASS.load(Ordering::Relaxed) {
        LIVE.store(PENDING.load(Ordering::Relaxed), Ordering::Relaxed);
    }
}

/// Name of the font with this index (built in or a chosen system font).
pub fn font_name(i: u8) -> Option<String> {
    match FONTS.get(i as usize) {
        Some(f) => Some(f.0.to_string()),
        None => EXTRA.lock().ok()?.get(i as usize - FONTS.len()).map(|f| f.name.clone()),
    }
}

pub fn extra_matches(list: &[ExtraFont]) -> bool {
    EXTRA.lock().map_or(true, |e| e.as_slice() == list)
}

/// Takes the chosen system fonts into the font set (the files are read here, once).
pub fn set_extra_fonts(ctx: &egui::Context, list: &[ExtraFont]) {
    if let Ok(mut e) = EXTRA.lock() {
        *e = list.to_vec();
    }
    let base = BASE.lock().ok().and_then(|b| b.clone());
    if let Some(mut fonts) = base {
        add_user_fonts(&mut fonts);
        apply_skin_font(&mut fonts);
        PENDING.store(list.len().min(255 - FONTS.len()), Ordering::Relaxed);
        SET_PASS.store(ctx.cumulative_pass_nr(), Ordering::Relaxed);
        ctx.set_fonts(fonts);
    }
}

fn finish_fonts(ctx: &egui::Context, mut fonts: FontDefinitions) {
    if let Ok(mut b) = BASE.lock() {
        *b = Some(fonts.clone());
    }
    add_user_fonts(&mut fonts);
    apply_skin_font(&mut fonts);
    // A new context (the page renderer) has the chosen fonts from its first frame.
    LIVE.store(EXTRA.lock().map_or(0, |e| e.len().min(255 - FONTS.len())), Ordering::Relaxed);
    ctx.set_fonts(fonts);
}

/// Schrift für Notiztext aus dem aktiven Skin (Carlito, OFL 1.1, siehe LIZENZEN.txt).
fn apply_skin_font(fonts: &mut FontDefinitions) {
    if crate::skin::body_font() != "carlito" {
        return;
    }
    for (key, bytes) in [
        ("carlito", &include_bytes!("../assets/fonts/Carlito-Regular.ttf")[..]),
        ("carlito_b", &include_bytes!("../assets/fonts/Carlito-Bold.ttf")[..]),
        ("carlito_i", &include_bytes!("../assets/fonts/Carlito-Italic.ttf")[..]),
        ("carlito_bi", &include_bytes!("../assets/fonts/Carlito-BoldItalic.ttf")[..]),
    ] {
        fonts.font_data.insert(key.into(), FontData::from_static(bytes));
    }
    for (fam, key) in [("body", "carlito"), ("body_b", "carlito_b"), ("body_i", "carlito_i"), ("body_bi", "carlito_bi"), ("light", "carlito")] {
        if let Some(v) = fonts.families.get_mut(&FontFamily::Name(fam.into())) {
            v.insert(0, key.into());
        }
    }
}

/// Nach einem Skin-Wechsel: Schriften neu setzen.
pub fn refresh_fonts(ctx: &egui::Context) {
    let list = EXTRA.lock().map(|e| e.clone()).unwrap_or_default();
    set_extra_fonts(ctx, &list);
}

/// Inter (SIL OFL 1.1, siehe LIZENZEN.txt): die Standardschrift für Notiztext auf allen Systemen.
fn add_inter(fonts: &mut FontDefinitions) {
    for (key, bytes) in [
        ("inter", &include_bytes!("../assets/fonts/Inter-Regular.ttf")[..]),
        ("inter_b", &include_bytes!("../assets/fonts/Inter-Bold.ttf")[..]),
        ("inter_i", &include_bytes!("../assets/fonts/Inter-Italic.ttf")[..]),
        ("inter_bi", &include_bytes!("../assets/fonts/Inter-BoldItalic.ttf")[..]),
    ] {
        fonts.font_data.insert(key.into(), FontData::from_static(bytes));
    }
}

fn add_user_fonts(fonts: &mut FontDefinitions) {
    let mac = cfg!(target_os = "macos");
    let body = fonts.families.get(&fam_body()).cloned().unwrap_or_default();
    for (i, (_, m, w)) in FONTS.iter().enumerate() {
        let cuts = if mac { [("", ""), ("b", " Bold"), ("i", " Italic"), ("bi", " Bold Italic")] } else { [("", ""), ("b", "bd"), ("i", "i"), ("bi", "bi")] };
        for (cut, suffix) in cuts {
            let path = if mac { format!("/System/Library/Fonts/Supplemental/{m}{suffix}.ttf") } else { format!("C:\\Windows\\Fonts\\{w}{suffix}.ttf") };
            let key = format!("user{i}{cut}");
            let mut chain = vec![];
            if let Ok(bytes) = std::fs::read(path) {
                fonts.font_data.insert(key.clone(), FontData::from_owned(bytes));
                chain.push(key.clone());
            } else if fonts.font_data.contains_key(&format!("user{i}")) {
                chain.push(format!("user{i}"));
            }
            chain.extend(body.iter().cloned());
            fonts.families.insert(FontFamily::Name(key.into()), chain);
        }
    }
    let extra = EXTRA.lock().map(|e| e.clone()).unwrap_or_default();
    for (k, f) in extra.iter().enumerate().take(255 - FONTS.len()) {
        let i = FONTS.len() + k;
        let data: Vec<Option<Vec<u8>>> = f.files.iter().map(|p| p.as_ref().and_then(|p| std::fs::metadata(p).ok().filter(|m| m.len() < 60 << 20).and_then(|_| std::fs::read(p).ok()))).collect();
        for (n, cut) in ["", "b", "i", "bi"].iter().enumerate() {
            let key = format!("user{i}{cut}");
            let mut chain = vec![];
            // A missing cut borrows the regular one (or the bold one for bold italic).
            let pick = data[n].as_ref().map(|d| (n, d)).or_else(|| (n == 3).then(|| data[1].as_ref().map(|d| (1, d))).flatten()).or_else(|| data[0].as_ref().map(|d| (0, d)));
            if let Some((_, d)) = pick {
                fonts.font_data.insert(key.clone(), FontData::from_owned(d.clone()));
                chain.push(key.clone());
            }
            chain.extend(body.iter().cloned());
            fonts.families.insert(FontFamily::Name(key.into()), chain);
        }
    }
}

pub fn setup_fonts(ctx: &egui::Context) {
    #[cfg(target_os = "macos")]
    if setup_fonts_mac(ctx) {
        return;
    }
    let mut fonts = FontDefinitions::default();
    let mac = cfg!(target_os = "macos");
    let dirs: [&str; 3] = if mac {
        ["/System/Library/Fonts/Supplemental", "/System/Library/Fonts", "/Library/Fonts"]
    } else {
        ["C:\\Windows\\Fonts", "C:\\Windows\\Fonts", "C:\\Windows\\Fonts"]
    };
    let mut load = |key: &str, file: &str| -> bool {
        let file = if mac {
            match file {
                "calibri.ttf" | "segoeui.ttf" => "Arial.ttf",
                "calibrib.ttf" => "Arial Bold.ttf",
                "calibrii.ttf" => "Arial Italic.ttf",
                "calibriz.ttf" => "Arial Bold Italic.ttf",
                "calibril.ttf" => "Arial.ttf",
                "consola.ttf" => "Courier New.ttf",
                "consolab.ttf" => "Courier New Bold.ttf",
                "seguisym.ttf" => "Arial Unicode.ttf",
                f => f,
            }
        } else {
            file
        };
        let found = dirs.iter().find_map(|d| std::fs::read(std::path::Path::new(d).join(file)).ok());
        match found.ok_or(()) {
            Ok(bytes) => {
                fonts.font_data.insert(key.to_string(), FontData::from_owned(bytes));
                true
            }
            Err(_) => false,
        }
    };
    let have_body = load("calibri", "calibri.ttf");
    let have_b = load("calibrib", "calibrib.ttf");
    let have_i = load("calibrii", "calibrii.ttf");
    let have_bi = load("calibriz", "calibriz.ttf");
    let have_l = load("calibril", "calibril.ttf");
    let have_m = load("consola", "consola.ttf");
    let have_mb = load("consolab", "consolab.ttf");
    let have_ui = load("segoeui", "segoeui.ttf");
    let have_sym = load("seguisym", "seguisym.ttf");
    REAL_ITALIC.store(true, Ordering::Relaxed);

    let defaults: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mono_defaults: Vec<String> = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let chain = |first: Option<&str>, base: &Vec<String>| -> Vec<String> {
        let mut v = vec![];
        if let Some(f) = first {
            v.push(f.to_string());
        }
        if have_body {
            v.push("calibri".into());
        }
        if have_sym {
            v.push("seguisym".into());
        }
        v.extend(base.iter().cloned());
        v
    };
    // Notiztext: Inter, mit Calibri und den Systemschriften als Rückfall für fehlende Zeichen.
    add_inter(&mut fonts);
    let body = chain(Some("inter"), &defaults);
    let body_b = chain(Some("inter_b"), &defaults);
    let body_i = chain(Some("inter_i"), &defaults);
    let body_bi = chain(Some("inter_bi"), &defaults);
    let light = chain(Some("inter"), &defaults);
    let _ = (have_b, have_i, have_bi, have_l);
    let mono = chain(have_m.then_some("consola"), &mono_defaults);
    let mono_b = chain(have_mb.then_some("consolab").or(have_m.then_some("consola")), &mono_defaults);
    fonts.families.insert(FontFamily::Name("body".into()), body);
    fonts.families.insert(FontFamily::Name("body_b".into()), body_b);
    fonts.families.insert(FontFamily::Name("body_i".into()), body_i);
    fonts.families.insert(FontFamily::Name("body_bi".into()), body_bi);
    fonts.families.insert(FontFamily::Name("light".into()), light);
    fonts.families.insert(FontFamily::Name("mono".into()), mono);
    fonts.families.insert(FontFamily::Name("mono_b".into()), mono_b);

    // UI font: Segoe UI.
    if let Some(p) = fonts.families.get_mut(&FontFamily::Proportional) {
        if have_sym {
            p.insert(0, "seguisym".into());
        }
        if have_ui {
            p.insert(0, "segoeui".into());
        }
    }
    if mac {
        if let Ok(b) = std::fs::read("/System/Library/Fonts/Apple Symbols.ttf") {
            fonts.font_data.insert("applesym".into(), FontData::from_owned(b));
            for f in fonts.families.values_mut() {
                f.push("applesym".into());
            }
        }
    }
    let ui_bold = fonts.families.get(&FontFamily::Name("body_b".into())).cloned().unwrap_or_default();
    fonts.families.insert(FontFamily::Name("ui_semibold".into()), ui_bold);
    add_math_fonts(&mut fonts);
    finish_fonts(ctx, fonts);
}

/// macOS: SF Pro for the interface (Apple's system font), Helvetica Neue for note text (it has real
/// bold/italic cuts in one collection), Menlo for code. Falls back to the generic setup if missing.
#[cfg(target_os = "macos")]
fn setup_fonts_mac(ctx: &egui::Context) -> bool {
    let read = |p: &str| -> Option<&'static [u8]> { std::fs::read(p).ok().map(|b| &*Box::leak(b.into_boxed_slice())) };
    let (Some(sf), Some(hn)) = (read("/System/Library/Fonts/SFNS.ttf"), read("/System/Library/Fonts/HelveticaNeue.ttc")) else {
        return false;
    };
    let menlo = read("/System/Library/Fonts/Menlo.ttc");
    let mut fonts = FontDefinitions::default();
    let mut add = |key: &str, bytes: &'static [u8], index: u32| {
        let mut fd = FontData::from_static(bytes);
        fd.index = index;
        fonts.font_data.insert(key.to_string(), fd);
    };
    add("sf", sf, 0);
    add("hn", hn, 0);
    add("hn_b", hn, 1);
    add("hn_i", hn, 2);
    add("hn_bi", hn, 3);
    add("hn_m", hn, 10);
    if let Some(m) = menlo {
        add("menlo", m, 0);
        add("menlo_b", m, 1);
    }
    let mut fallback: Vec<String> = vec![];
    for (key, path) in [("applesym", "/System/Library/Fonts/Apple Symbols.ttf"), ("arialuni", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf")] {
        if let Some(b) = read(path) {
            add(key, b, 0);
            fallback.push(key.to_string());
        }
    }
    let defaults: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mono_defaults: Vec<String> = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let chain = |first: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = first.iter().map(|s| s.to_string()).collect();
        v.extend(fallback.iter().cloned());
        v.extend(defaults.iter().cloned());
        v
    };
    let has_menlo = menlo.is_some();
    let mono_first: Vec<&str> = if has_menlo { vec!["menlo"] } else { vec![] };
    let mono_b_first: Vec<&str> = if has_menlo { vec!["menlo_b", "menlo"] } else { vec![] };
    let mut mono = chain(&mono_first);
    mono.splice(mono_first.len()..mono_first.len(), mono_defaults.iter().cloned());
    let mut mono_b = chain(&mono_b_first);
    mono_b.splice(mono_b_first.len()..mono_b_first.len(), mono_defaults.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, chain(&["sf"]));
    fonts.families.insert(FontFamily::Monospace, mono.clone());
    fonts.families.insert(FontFamily::Name("ui_semibold".into()), chain(&["hn_m", "sf"]));
    fonts.families.insert(FontFamily::Name("body".into()), chain(&["inter"]));
    fonts.families.insert(FontFamily::Name("body_b".into()), chain(&["inter_b", "inter"]));
    fonts.families.insert(FontFamily::Name("body_i".into()), chain(&["inter_i", "inter"]));
    fonts.families.insert(FontFamily::Name("body_bi".into()), chain(&["inter_bi", "inter"]));
    fonts.families.insert(FontFamily::Name("light".into()), chain(&["inter_b", "inter"]));
    fonts.families.insert(FontFamily::Name("mono".into()), mono);
    fonts.families.insert(FontFamily::Name("mono_b".into()), mono_b);
    REAL_ITALIC.store(true, Ordering::Relaxed);
    add_inter(&mut fonts);
    add_math_fonts(&mut fonts);
    finish_fonts(ctx, fonts);
    true
}

static CUSTOM_TAGS: std::sync::Mutex<Vec<&'static TagDef>> = std::sync::Mutex::new(Vec::new());

/// Own tags follow the standard ones. The definitions are kept for the whole run (they are tiny).
pub fn set_custom_tags(list: &[(String, String, Rgb)]) {
    let mut cur = CUSTOM_TAGS.lock().unwrap();
    let mut next: Vec<&'static TagDef> = vec![];
    for (i, (name, glyph, color)) in list.iter().enumerate() {
        let same = cur.get(i).filter(|d| d.name == name.as_str() && d.color == *color && matches!(d.icon, TagIcon::Glyph(g) if g == glyph.as_str()));
        next.push(match same {
            Some(d) => *d,
            None => {
                let glyph: &'static str = Box::leak(glyph.clone().into_boxed_str());
                let name: &'static str = Box::leak(name.clone().into_boxed_str());
                Box::leak(Box::new(TagDef { name, icon: TagIcon::Glyph(glyph), color: *color, highlight: None }))
            }
        });
    }
    *cur = next;
}

pub fn tag_count() -> usize {
    TAGS.len() + CUSTOM_TAGS.lock().unwrap().len()
}

pub fn tag_def(kind: usize) -> Option<&'static TagDef> {
    TAGS.get(kind).or_else(|| CUSTOM_TAGS.lock().unwrap().get(kind - TAGS.len()).copied())
}

pub fn tag_list() -> Vec<&'static TagDef> {
    TAGS.iter().chain(CUSTOM_TAGS.lock().unwrap().iter().copied()).collect()
}
