//! Application state, saving, undo, keyboard shortcuts and editing commands.

use crate::model::*;
use crate::richtext;
use crate::style::{self, DEFAULT_HIGHLIGHTER, DEFAULT_PEN, DEFAULT_PENCIL, ERASER_MM};
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RibbonTab {
    File,
    Home,
    Insert,
    Draw,
    View,
    /// Only there while a formula is being edited.
    Math,
    /// Only there while a table is selected or being edited.
    Table,
    /// Only there while a picture is selected.
    Picture,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Laser,
    Lasso,
    Type,
    Eraser,
    Ink(InkKind),
    Shape(crate::extras::ShapeKind),
    /// Moves everything below the pointer up or down.
    Space,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RightPanel {
    None,
    Search,
    Tags,
    Trash,
    Recent,
    Versions,
    Favorites,
    Tasks,
    Outline,
    Calendar,
    Links,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    All,
    Notebook,
    Section,
    Page,
}

impl Scope {
    pub fn label(self) -> &'static str {
        match self {
            Scope::All => "Alle Notizbücher",
            Scope::Notebook => "Dieses Notizbuch",
            Scope::Section => "Dieser Abschnitt",
            Scope::Page => "Diese Seite",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum RenameTarget {
    Notebook(u64),
    Section(u64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RulerGrab {
    /// Moving: offset from the centre to where it was taken.
    Move([f32; 2]),
    Turn,
}

pub struct FocusReq {
    pub cid: u64,
    pub para: usize,
    /// Cursor to place; `None` keeps the previous selection.
    pub cursor: Option<usize>,
}

#[derive(Clone, Copy)]
pub enum CharOp {
    Bold,
    Italic,
    Underline,
    Strike,
    Sub,
    Sup,
    Color(Option<Rgb>),
    Highlight(Option<Rgb>),
    Size(f32),
    Font(Option<u8>),
    /// Replaces the whole formatting (format painter).
    All(CharFmt),
    Grow(bool),
    Clear,
}

#[derive(Clone)]
pub struct LinkDlg {
    pub cid: u64,
    pub pi: usize,
    pub a: usize,
    pub b: usize,
    pub text: String,
    pub url: String,
    /// The selection is already a link.
    pub existing: bool,
}

pub struct App {
    pub lib: Library,
    pub nb: usize,
    pub sec: usize,
    pub page: usize,
    pub zoom: f32,
    pub tab: RibbonTab,
    pub tab_switched: f64,
    /// Direction of the last tab switch (+1 right, -1 left) for the slide.
    pub tab_dir: f32,
    pub confirm_empty_trash: bool,
    pub updater: crate::updater::Updater,
    pub tool: Tool,
    pub pen: (Rgb, f32),
    pub pencil: (Rgb, f32),
    pub highlighter: (Rgb, f32),
    pub eraser_mm: f32,
    /// Radierer nimmt nur das Berührte weg statt ganzer Striche.
    pub eraser_partial: bool,
    pub last_highlight: Rgb,
    pub last_font_color: Rgb,

    pub focus: Option<(u64, usize)>,
    pub prev_focus: Option<(u64, usize)>,
    pub last_focus: Option<(u64, usize)>,
    pub want_focus: Option<FocusReq>,
    /// Installed fonts, scanned in the background once the app is up.
    pub sys_fonts: std::sync::Arc<std::sync::Mutex<Option<Vec<crate::sysfonts::SysFont>>>>,
    pub font_search: String,
    /// Obere Leiste (Menü, Ribbon): Klicks dort lassen Caret und Auswahl der Seite stehen.
    pub keep_focus_click: bool,
    pub focused_cell: Option<(u64, usize, usize)>,
    pub last_cell: Option<(u64, usize, usize)>,
    pub selected: Option<u64>,
    /// Pages open in tabs (shown from two on) and the one that is shown.
    /// Page shown next to the current one (split view).
    pub split: Option<u64>,
    pub tabs: Vec<u64>,
    pub tab_idx: usize,
    /// More selected note containers (⇧-click on the handle); they move and get deleted together.
    pub group: Vec<u64>,
    /// Edges of the other note containers while one is dragged: (id, x, y, width, height) in page units.
    /// Tables of the page that charts read from: container → (cells, first row is a header).
    /// Attachments whose preview is open.
    /// Month shown in the calendar pane and the day picked there.
    pub cal_month: Option<(i32, u32)>,
    pub cal_day: Option<u32>,
    pub preview_open: std::collections::HashSet<u64>,
    /// Videos that play on the page (by note id).
    pub video_open: std::collections::HashSet<u64>,
    pub chart_tables: std::collections::HashMap<u64, (Vec<Vec<String>>, bool)>,
    pub snap_rects: Vec<(u64, f32, f32, f32, f32)>,
    /// Last drag of a group member, for the others to follow: (member, distance in page units).
    pub group_move: Option<(u64, egui::Vec2)>,
    pub pending_fmt: Option<CharFmt>,
    pub single_row: HashMap<(u64, usize), bool>,
    pub heights: HashMap<u64, f32>,
    pub drawing: Option<Stroke>,
    pub open_link: Option<String>,
    pub focus_title: bool,
    pub laser_trail: Vec<(egui::Pos2, f64)>,
    pub lasso_rect: Option<Vec<[f32; 2]>>,
    pub sel_strokes: Vec<usize>,
    pub lasso_move: bool,
    pub unlocked: std::collections::HashSet<u64>,
    pub pw_dialog: Option<(u64, String, bool)>,
    pub pw_entry: String,
    pub pw_error: bool,
    pub group_edit: Option<(u64, String)>,
    /// Window for ⌘K: where the link goes, its text and address.
    pub link_dlg: Option<LinkDlg>,
    /// Several pages picked in the page list (⌘-click, ⇧-click).
    pub page_sel: Vec<u64>,
    /// Window for the properties of the page: the list being edited.
    pub props_dlg: Option<Vec<(String, String)>>,
    /// Ergebnis von „Bibliothek prüfen“, solange der Hinweis offen ist.
    pub report: Option<String>,
    /// Gezeigtes Kapitel der Anleitungen, solange das Fenster offen ist.
    pub guide: Option<usize>,
    pub math: Option<(u64, crate::math::Cursor)>,
    pub want_math: Option<u64>,
    /// Formulas in the text of the page being drawn (on loan from the page).
    pub maths: Maths,
    /// Highlighted entry of the suggestions for a half-typed `\name`.
    pub math_pick: usize,
    pub math_popup: egui::Rect,
    /// A `^` typed as dead key has already opened an exponent.
    pub math_dead: bool,
    pub copied_tex: String,
    /// Earlier states of pages, by page id.
    pub versions: std::collections::BTreeMap<u64, Vec<crate::extras::Version>>,
    pub versions_dirty: bool,
    /// Format waiting to be painted onto the next selection.
    pub painter: Option<(CharFmt, ParaStyle)>,
    pub shape_assist: bool,
    /// While making room: where the drag began and what it moves.
    pub space: Option<(f32, f32, Vec<u64>, Vec<usize>)>,
    pub shape_from: Option<[f32; 2]>,
    /// When replaying the ink of the page began.
    pub replay: Option<f64>,
    /// The LaTeX line of the formula tab while it is being edited.
    pub tex_buf: Option<String>,
    /// Tab to return to when the formula is finished.
    pub tab_before: Option<RibbonTab>,
    pub ribbon_rect: egui::Rect,
    pub want_cell: Option<(u64, usize, usize)>,

    pub undo: Vec<Page>,
    pub redo: Vec<Page>,
    pub last_change: f64,

    pub search: String,
    pub search_scope: Scope,
    /// Search options: exact upper and lower case, regular expression.
    pub search_case: bool,
    pub search_regex: bool,
    pub focus_search: bool,
    pub right: RightPanel,
    /// The pane last shown on the right, kept while it slides out.
    pub right_shown: RightPanel,
    pub tag_scope: Scope,
    pub hide_done: bool,
    pub full_page: bool,
    /// Presentation: window fills the screen, ←/→ turn the pages, Esc ends it.
    pub presenting: bool,
    /// Sidebar and page list hidden (⌃⌘S), toolbar stays.
    pub nav_hidden: bool,
    /// When the status message was set, so it can fade out.
    pub status_since: (String, f64),
    pub renaming: Option<RenameTarget>,
    pub rename_buf: String,
    pub confirm_delete_nb: Option<u64>,
    pub textures: HashMap<String, egui::TextureHandle>,
    pub status: String,

    pub data_dir: PathBuf,
    pub store: crate::store::Store,
    /// Keys of the sections unlocked in this session.
    pub keys: crate::store::Keys,
    /// Set when nothing may be written (the library could not be read or moved).
    pub read_only: bool,
    pub pw_repeat: String,
    pub last_save: f64,
    pub no_save: bool,
    /// Sitzung eines Web-Clients (Live-Webserver): speichert nichts, öffnet keine Systemdialoge.
    pub web: bool,
    pub web_hub: Option<Box<crate::web::Hub>>,
    /// Warum der Webserver nicht startet (in den Einstellungen sichtbar).
    pub web_error: String,
    /// Letzter Befehl, damit ein Befehl nach dem Upload einer Datei noch einmal laufen kann.
    pub web_cmd: Option<crate::commands::Cmd>,
    pub screenshot: Option<PathBuf>,
    /// Meldung der Skin-Einstellungen (Import/Export).
    pub skin_msg: Option<String>,
    pub frame: u64,
    pub shot_requested: bool,
    /// With `--screenshot`: `--do "click:300,200|text:abc|key:alt+Equals"`, one step every few frames.
    pub script: std::collections::VecDeque<String>,
    /// Input made by a menu choice, handed to egui with the next frame.
    pub inject: Vec<egui::Event>,
    /// What ⌘C/⌘X took from the page or section list, and which list was clicked last.
    pub clip: Option<crate::structure::ListClip>,
    /// The version whose differences to the current page are shown (page id, index).
    pub diff_version: Option<(u64, usize)>,
    /// The last `# `-style conversion while typing, so that backspace can take it back.
    pub conv: Option<crate::typing::Conv>,
    pub list_focus: crate::structure::ListFocus,
    pub show_prefs: bool,
    pub prefs_tab: usize,
    pub show_help: bool,
    pub show_about: bool,
    pub show_licenses: bool,
    /// The menu bar shows check marks that need updating.
    pub menu_dirty: bool,
    /// Zoom step of this frame (factor, pointer position) so the page can keep the spot under the pointer.
    pub zoom_anchor: Option<(f32, egui::Pos2)>,
    /// Sideways wipe of the current gesture: (sum in points, time of the last movement, already used).
    pub swipe: (f32, f64, bool),
    /// The menu item whose new shortcut is being recorded in the settings.
    pub key_capture: Option<String>,
    pub spell_cache: HashMap<String, Vec<(usize, usize)>>,
    pub ocr_tx: std::sync::mpsc::Sender<(u64, u64, String)>,
    pub ocr_rx: std::sync::mpsc::Receiver<(u64, u64, String)>,
    pub recording: Option<(PathBuf, u64)>,
    /// When the running recording began, and the paragraph typed in last: (container, paragraph, length).
    pub rec_start: Option<std::time::Instant>,
    pub rec_prev: (u64, usize, usize),
    /// The recording mark of the paragraph a context menu is opened on.
    pub menu_rec: Option<(String, f32)>,
    /// The page is being drawn for a printout.
    pub printing: bool,
    pub script_command: Option<String>,
    /// A page to open once the current one has been drawn.
    pub go_later: Option<u64>,
    pub history: crate::nav::History,
    pub idle: crate::idle::Idle,
    pub palette: Option<crate::palette::Palette>,
    /// Ein in der Befehlspalette gewählter Befehl, ausgeführt im nächsten Bild.
    pub pending_cmd: Option<crate::commands::Cmd>,
    /// Ein im Browser eingefügtes Bild (Live-Webserver), das im nächsten Bild der Sitzung eingesetzt wird.
    pub web_paste: Option<Vec<u8>>,
    /// Pages shown in extra windows of this same program.
    pub windows: Vec<u64>,
    /// A row or column being dragged to a new place in a table: (table, is row, from, target index before the move).
    pub table_drag: Option<(u64, bool, usize, usize)>,
    pub table_move: Option<(u64, bool, usize, usize)>,
    /// Cells of a table selected as a range: (table, first row, first column, last row, last column).
    pub cell_sel: Option<(u64, usize, usize, usize, usize)>,
    pub press_cell: Option<(u64, usize, usize)>,
    /// The ruler on the page (centre in page units, angle in radians) and how it is held right now; neither is saved.
    pub ruler: Option<([f32; 2], f32)>,
    /// The ruler carries a protractor (half disc) at its lower edge.
    pub protractor: bool,
    /// A section (true) or notebook (false) that is being dragged in the navigation, by id.
    pub list_drag: Option<(bool, u64)>,
    pub ruler_grab: Option<RulerGrab>,
    /// The middle of what the page view shows, in page units.
    pub view_center: [f32; 2],
    /// Width of the page view in points.
    pub view_w: f32,
    /// The edge of the ruler that the stroke being drawn follows.
    pub ruler_edge: Option<([f32; 2], [f32; 2])>,
    pub show_graph: bool,
    pub graph_pos: Vec<[f32; 2]>,
    /// Paragraphs of one note selected as a whole: (note, first, last).
    pub para_sel: Option<(u64, usize, usize)>,
    /// ⌘A pressed a third time: all notes of the page are picked.
    pub select_all_page: bool,
    pub press_para: Option<(u64, usize)>,
    /// Character under the pointer where the press began (for selecting across paragraphs).
    pub press_char: usize,
    /// Pages that link to the shown page, kept for a moment: (page, last change, number of pages, time, links, mentions).
    /// Stand der Seite am Ende des letzten Bildes: so muss nicht jedes Bild die ganze Seite kopieren.
    pub page_base: Option<Page>,
    /// Bis zu diesem Bild werden Seitenleisten-Auswertungen neu berechnet (nach Klicks und Tasten).
    pub scan_busy_until: u64,
    pub search_cache: ScanCache<Vec<(u64, String, String, String)>>,
    pub tag_cache: ScanCache<Vec<TagHit>>,
    pub task_cache: ScanCache<Vec<(TagHit, Option<chrono::NaiveDate>)>>,
    pub links_cache: ScanCache<(Vec<String>, std::collections::HashMap<String, u64>, Vec<(u64, String)>, Vec<(u64, String, usize)>)>,
    pub stub_cache: ScanCache<Section>,
    pub hashtag_cache: ScanCache<Vec<(String, usize)>>,
    pub backlink_cache: Option<(u64, u64, usize, f64, Vec<(u64, String)>, Vec<(u64, String)>)>,
    /// The whole library is locked: only the password screen is shown.
    pub lib_gate: bool,
    /// The library password while the library is open (never saved).
    pub lib_pw: Option<String>,
    pub gate_pw: String,
    pub gate_err: bool,
    pub gate_work: bool,
    /// Dialog to protect the library (false) or lift the protection (true): mode, password, repeat, understood.
    pub lib_dlg: Option<(bool, String, String, bool)>,
    /// A note to scroll into view on the next draw (a click on a formula reference).
    pub reveal: Option<u64>,
    /// The table cell whose text the formatting buttons work on (the last one edited, until a paragraph is).
    pub cell_fmt_target: Option<(u64, usize, usize)>,
    /// A selection over several paragraphs starts at this character of its first and ends at this one of its last paragraph; None = whole paragraphs.
    pub para_ends: Option<(usize, usize)>,
    /// The laid-out text of the paragraphs drawn last, to find the character under the pointer.
    pub para_galleys: std::collections::HashMap<(u64, usize), (egui::Pos2, std::sync::Arc<egui::Galley>)>,
    pub dock_t: f64,
    pub status_on: bool,
    /// Videos whose first picture could not be made.
    pub failed_posters: std::collections::BTreeSet<String>,
    /// (page, stroke count/points) last seen, when it changed, and whether it has been read already.
    pub ink_seen: ((u64, u64), f64, bool),
    pub plugins: Vec<crate::plugins::Plugin>,
    /// Running numbers of the numbered formulas of the page that is drawn.
    pub eq_nums: std::collections::BTreeMap<u64, usize>,
    /// A backup that was opened, with the notebooks ticked to come back.
    pub restore_plan: Option<(Library, Vec<Vec<bool>>)>,
    /// Der angesprungene Suchtreffer: Seite und Stelle.
    pub spot: Option<(u64, crate::find::Spot)>,
    pub replacement: String,
    /// Rückfrage vor „Alle ersetzen“: Treffer und Seiten.
    pub confirm_replace: Option<(usize, usize)>,
    /// Die Seite soll zum fokussierten Absatz rollen.
    pub scroll_to_focus: bool,
    pub help_search: String,
    /// Verschiebungen und Löschungen, die sich zurücknehmen lassen.
    pub moves: Vec<crate::structure::Undo>,
    /// Zählt die Textänderungen, um ⌘Z in der richtigen Reihenfolge abzuarbeiten.
    pub edits: u64,
    pub show_archived: bool,
    /// Bild, das gerade groß angezeigt wird.
    pub viewer: Option<String>,
    /// Das letzte Speichern ist fehlgeschlagen.
    pub save_failed: bool,
    /// Seit wann (hh:mm) und wie oft hintereinander das Speichern scheitert.
    pub save_failed_since: Option<String>,
    pub save_fail_count: u32,
    /// Der Tag (JJJJ-MM-TT), für den die Tagessicherung schon da ist.
    pub backup_day: String,
    pub window: crate::winstate::Keeper,
    pub window_placed: bool,
    /// Laufende Sprachausgabe.
    pub speech: Option<std::process::Child>,
    /// Vorschläge zu „[[“ und „/“.
    pub completion: Option<crate::complete::Open>,
    /// Die Maus steht über einem Graphen: Zoomgesten gelten ihm, nicht der Seite.
    pub over_graph: bool,
    pub started: std::time::Instant,
}

/// Das Verzeichnis, in dem der Ordner „Notizbuch“ liegt: unter Linux `$XDG_DATA_HOME` oder `~/.local/share`,
/// sonst `~/Library/Application Support` (macOS).
pub fn data_base(linux: bool, xdg: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let home = home.filter(|h| !h.is_empty()).map(PathBuf::from);
    if linux {
        xdg.filter(|x| x.starts_with('/')).map(PathBuf::from).or_else(|| home.map(|h| h.join(".local").join("share")))
    } else {
        home.map(|h| h.join("Library").join("Application Support"))
    }
}

/// Der Ort der Notizen vor der Linux-Anpassung (auf jedem System der Mac-Pfad).
fn old_data_dir() -> Option<PathBuf> {
    data_base(false, None, std::env::var("HOME").ok()).map(|b| b.join("Notizbuch"))
}

/// Der Standard-Datenordner; `NOTIZBUCH_DATEN` oder `APPDATA` verlegen ihn (zum Testen; unter Windows ist
/// `APPDATA` ohnehin der übliche Ort).
pub fn default_data_dir() -> PathBuf {
    std::env::var("NOTIZBUCH_DATEN")
        .or_else(|_| std::env::var("APPDATA"))
        .map(PathBuf::from)
        .ok()
        .or_else(|| data_base(cfg!(target_os = "linux"), std::env::var("XDG_DATA_HOME").ok(), std::env::var("HOME").ok()))
        .unwrap_or_else(std::env::temp_dir)
        .join("Notizbuch")
}

/// Linux: lag die Bibliothek bisher im Mac-Pfad, wird einmal gefragt, ob sie in den neuen Ordner kopiert
/// werden soll (der alte bleibt unberührt). `None`: nichts zu tun.
fn linux_migration(new: &std::path::Path) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") || std::env::var("APPDATA").is_ok() || std::env::var("NOTIZBUCH_DATEN").is_ok() || std::env::args().any(|a| a == "--screenshot") {
        return None;
    }
    let old = old_data_dir()?;
    if new.exists() || old == new || !crate::store::exists(&old) {
        return None;
    }
    let copy = matches!(
        crate::fd::MessageDialog::new()
            .set_title("Notizen übernehmen?")
            .set_description(format!("Die Notizen liegen bisher in „{}“. Unter Linux ist der Ort jetzt „{}“. Kopieren? (Der alte Ordner bleibt unverändert.)", old.display(), new.display()))
            .set_buttons(crate::fd::MessageButtons::YesNo)
            .show(),
        crate::fd::MessageDialogResult::Yes
    );
    if copy && copy_data(&old, new).is_ok() {
        None
    } else {
        // Not copied (or the copy failed): keep working where the notes are.
        Some(old)
    }
}

/// Der Datenordner: der Standard, oder der Ordner, auf den `ort.txt` im Standardordner zeigt.
pub fn data_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let base = default_data_dir();
        if let Some(old) = linux_migration(&base) {
            return old;
        }
        let moved = std::fs::read_to_string(base.join("ort.txt")).map(|s| PathBuf::from(s.trim())).ok();
        match moved {
            Some(p) if !p.as_os_str().is_empty() && p.is_dir() && std::env::var("APPDATA").is_err() => p,
            // The folder is set but not there (drive not plugged in): never start an empty library silently.
            Some(p) if !p.as_os_str().is_empty() && std::env::var("APPDATA").is_err() && !std::env::args().any(|a| a == "--screenshot") => missing_data_dir(&base, p),
            _ => base,
        }
    })
    .clone()
}

/// `ort.txt` points to a folder that does not exist: ask what to do, and change nothing on disk unless
/// the user picks another folder.
fn missing_data_dir(base: &std::path::Path, target: PathBuf) -> PathBuf {
    loop {
        if target.is_dir() {
            return target;
        }
        let answer = crate::fd::MessageDialog::new()
            .set_level(crate::fd::MessageLevel::Warning)
            .set_title("Datenordner nicht gefunden")
            .set_description(format!("Die Notizen sollen in „{}“ liegen, der Ordner ist aber nicht da (ist die Festplatte angeschlossen?).", target.display()))
            .set_buttons(crate::fd::MessageButtons::YesNoCancelCustom("Erneut versuchen".into(), "Anderen Ordner wählen".into(), "Mit leerer Bibliothek starten".into()))
            .show();
        match answer {
            crate::fd::MessageDialogResult::Custom(c) if c == "Erneut versuchen" => continue,
            crate::fd::MessageDialogResult::Custom(c) if c == "Anderen Ordner wählen" => {
                if let Some(dir) = crate::fd::FileDialog::new().set_title("Ordner mit den Notizen").pick_folder() {
                    let _ = crate::store::write_atomic(&base.join("ort.txt"), dir.to_string_lossy().as_bytes());
                    return dir;
                }
            }
            // The link stays as it is: the next start asks again.
            _ => return base.to_path_buf(),
        }
    }
}

/// Kopiert den Datenordner nach `to` (ohne Sperrdatei und Verweis) und prüft, dass alles ankam.
pub fn copy_data(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<usize> {
    let mut n = 0;
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.flatten() {
        let name = e.file_name();
        if name == "sperre" || name == "ort.txt" {
            continue;
        }
        let (src, dst) = (e.path(), to.join(&name));
        if src.is_dir() {
            n += copy_data(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst)?;
            if std::fs::metadata(&dst)?.len() != std::fs::metadata(&src)?.len() {
                return Err(std::io::Error::other("Datei unvollständig kopiert"));
            }
            n += 1;
        }
    }
    Ok(n)
}

fn script_events(step: &str) -> Vec<egui::Event> {
    let (kind, arg) = step.split_once(':').unwrap_or((step, ""));
    let mut m = Modifiers::NONE;
    let mut name = arg;
    while let Some((a, b)) = name.split_once('+').filter(|x| kind != "text" && !x.1.is_empty()) {
        match a {
            "cmd" => m = m | Modifiers { command: true, mac_cmd: true, ..Default::default() },
            "shift" => m.shift = true,
            "ctrl" => m.ctrl = true,
            _ => m.alt = true,
        }
        name = b;
    }
    match kind {
        "text" => arg.chars().map(|c| egui::Event::Text(c.to_string())).collect(),
        "paste" => vec![egui::Event::Paste(arg.to_string())],
        "copy" => vec![egui::Event::Copy],
        "zoom" => vec![egui::Event::Zoom(arg.parse().unwrap_or(1.0))],
        "key" => Key::from_name(name)
            .map(|key| [true, false].map(|pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: m }).to_vec())
            .unwrap_or_default(),
        "cmd" => vec![],
        "click" | "down" | "move" | "up" | "right" => {
            let mut p = name.split(',').filter_map(|v| v.trim().parse::<f32>().ok());
            let pos = egui::pos2(p.next().unwrap_or(0.0), p.next().unwrap_or(0.0));
            let button = if kind == "right" { egui::PointerButton::Secondary } else { egui::PointerButton::Primary };
            let b = |pressed| egui::Event::PointerButton { pos, button, pressed, modifiers: m };
            match kind {
                "down" => vec![egui::Event::PointerMoved(pos), b(true)],
                "up" => vec![egui::Event::PointerMoved(pos), b(false)],
                "move" => vec![egui::Event::PointerMoved(pos)],
                _ => vec![egui::Event::PointerMoved(pos), b(true), b(false)],
            }
        }
        _ => vec![],
    }
}

/// Text can only be selected, clicked into or edited in the mode „Eingabe“; every drawing mode
/// (pen, pencil, marker, lasso, eraser, ruler, shapes, space, laser) leaves the text alone.
pub fn text_selection_allowed(tool: Tool) -> bool {
    tool == Tool::Type
}

impl App {
    /// Die App mit geladener Bibliothek, noch ohne Fenster; auch für die Ablauftests.
    pub(crate) fn blank(lib: Library, data_dir: PathBuf, store: crate::store::Store, read_only: bool, screenshot: Option<PathBuf>) -> Self {
        let no_save = screenshot.is_some();
        let (ocr_tx, ocr_rx) = std::sync::mpsc::channel();
        App {
            lib,
            nb: 0,
            sec: 0,
            page: 0,
            zoom: 1.0,
            tab: RibbonTab::Home,
            tab_switched: -10.0,
            tab_dir: 1.0,
            confirm_empty_trash: false,
            updater: Default::default(),
            tool: Tool::Type,
            pen: DEFAULT_PEN,
            pencil: DEFAULT_PENCIL,
            highlighter: DEFAULT_HIGHLIGHTER,
            eraser_mm: ERASER_MM[2],
            eraser_partial: false,
            last_highlight: style::HIGHLIGHTS[0],
            last_font_color: style::NAV_COLORS[3],
            focus: None,
            prev_focus: None,
            last_focus: None,
            want_focus: None,
            sys_fonts: Default::default(),
            font_search: String::new(),
            keep_focus_click: false,
            focused_cell: None,
            last_cell: None,
            selected: None,
            split: None,
            tabs: vec![],
            tab_idx: 0,
            group: vec![],
            cal_month: None,
            cal_day: None,
            preview_open: Default::default(),
            video_open: Default::default(),
            chart_tables: Default::default(),
            snap_rects: vec![],
            group_move: None,
            pending_fmt: None,
            single_row: HashMap::new(),
            heights: HashMap::new(),
            drawing: None,
            open_link: None,
            focus_title: false,
            laser_trail: vec![],
            lasso_rect: None,
            sel_strokes: vec![],
            lasso_move: false,
            unlocked: Default::default(),
            pw_dialog: None,
            pw_entry: String::new(),
            pw_error: false,
            group_edit: None,
            link_dlg: None,
            page_sel: vec![],
            props_dlg: None,
            report: None,
            guide: None,
            math: None,
            want_math: None,
            maths: Maths::new(),
            math_pick: 0,
            math_popup: egui::Rect::NOTHING,
            math_dead: false,
            copied_tex: String::new(),
            versions: Default::default(),
            versions_dirty: false,
            painter: None,
            shape_assist: false,
            space: None,
            shape_from: None,
            replay: None,
            tex_buf: None,
            tab_before: None,
            ribbon_rect: egui::Rect::NOTHING,
            want_cell: None,
            undo: vec![],
            redo: vec![],
            last_change: -10.0,
            search: String::new(),
            search_scope: Scope::All,
            search_case: false,
            search_regex: false,
            focus_search: false,
            right: RightPanel::None,
            right_shown: RightPanel::None,
            tag_scope: Scope::All,
            hide_done: false,
            full_page: false,
            presenting: false,
            nav_hidden: false,
            status_since: (String::new(), 0.0),
            renaming: None,
            rename_buf: String::new(),
            confirm_delete_nb: None,
            textures: HashMap::new(),
            status: String::new(),
            plugins: crate::plugins::load(&data_dir),
            data_dir,
            store,
            keys: Default::default(),
            windows: vec![],
            table_drag: None,
            table_move: None,
            cell_sel: None,
            press_cell: None,
            ruler: None,
            protractor: false,
            list_drag: None,
            ruler_grab: None,
            view_center: [420.0, 300.0],
            view_w: 0.0,
            ruler_edge: None,
            show_graph: false,
            graph_pos: vec![],
            para_sel: None,
            select_all_page: false,
            press_para: None,
            press_char: 0,
            page_base: None,
            scan_busy_until: 0,
            search_cache: Default::default(),
            tag_cache: Default::default(),
            task_cache: Default::default(),
            hashtag_cache: Default::default(),
            stub_cache: Default::default(),
            links_cache: Default::default(),
            backlink_cache: None,
            lib_gate: false,
            lib_pw: None,
            gate_pw: String::new(),
            gate_err: false,
            gate_work: false,
            lib_dlg: None,
            reveal: None,
            cell_fmt_target: None,
            para_ends: None,
            para_galleys: Default::default(),
            dock_t: -100.0,
            status_on: false,
            failed_posters: Default::default(),
            ink_seen: ((0, 0), 0.0, true),
            eq_nums: Default::default(),
            restore_plan: None,
            read_only,
            pw_repeat: String::new(),
            last_save: 0.0,
            no_save,
            web: false,
            web_hub: None,
            web_error: String::new(),
            web_cmd: None,
            screenshot,
            skin_msg: None,
            frame: 0,
            shot_requested: false,
            script: Default::default(),
            inject: vec![],
            clip: None,
            diff_version: None,
            conv: None,
            list_focus: Default::default(),
            show_prefs: false,
            prefs_tab: 0,
            show_help: false,
            show_about: false,
            show_licenses: false,
            menu_dirty: true,
            zoom_anchor: None,
            swipe: (0.0, 0.0, false),
            key_capture: None,
            spell_cache: HashMap::new(),
            ocr_tx,
            ocr_rx,
            recording: None,
            rec_start: None,
            rec_prev: (0, 0, 0),
            menu_rec: None,
            printing: false,
            script_command: None,
            go_later: None,
            history: Default::default(),
            idle: Default::default(),
            palette: None,
            pending_cmd: None,
            web_paste: None,
            spot: None,
            replacement: String::new(),
            confirm_replace: None,
            scroll_to_focus: false,
            help_search: String::new(),
            moves: vec![],
            edits: 0,
            show_archived: false,
            viewer: None,
            save_failed: false,
            save_failed_since: None,
            save_fail_count: 0,
            backup_day: chrono::Local::now().format("%Y-%m-%d").to_string(),
            window: Default::default(),
            window_placed: false,
            speech: None,
            completion: None,
            over_graph: false,
            started: std::time::Instant::now(),
        }
    }

    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>) -> Self {
        style::setup_fonts(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        if screenshot.is_some() {
            // Secondary windows must appear in the picture.
            cc.egui_ctx.set_embed_viewports(true);
        }
        if screenshot.is_none() {
            crate::macos::install_delegate_hooks();
        }
        let data_dir = data_dir();
        let no_save = screenshot.is_some();
        let mut store = crate::store::Store::default();
        let mut read_only = false;
        let mut notice: Option<String> = None;
        let lib = if no_save {
            // Screenshots show the sample, or a library given with --library, which is only read.
            let path = std::env::args().skip_while(|a| a != "--library").nth(1);
            let demo = std::env::args().skip_while(|a| a != "--demo").nth(1);
            if demo.as_deref() == Some("skins") {
                crate::skindemo::library()
            } else {
                path.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(Library::sample)
            }
        } else {
            let opened = open_library(&data_dir);
            store = opened.1;
            read_only = opened.2 || std::env::args().any(|x| x == "--window");
            notice = opened.3;
            for (var, text) in [("NOTIZBUCH_SPERRE_HINWEIS", None), ("NOTIZBUCH_SYNC_HINWEIS", Some("Der Datenordner liegt in {}. Ein Sync-Dienst kann Dateien verändern, während Notizbuch läuft; Änderungen von außen werden gesichert (seiten/.konflikt).".to_string()))] {
                if let Ok(v) = std::env::var(var) {
                    let msg = text.map(|t| t.replace("{}", &v)).unwrap_or(v);
                    notice = Some(match notice {
                        Some(n) => format!("{n} {msg}"),
                        None => msg,
                    });
                }
            }
            if std::env::var("NOTIZBUCH_OHNE_SPERRE").is_ok() {
                let warn = "Der Datenordner lässt sich nicht sperren. Starte Notizbuch nicht ein zweites Mal und lass keinen zweiten Rechner gleichzeitig darin arbeiten.";
                notice = Some(match notice {
                    Some(n) => format!("{n} {warn}"),
                    None => warn.into(),
                });
            }
            opened.0
        };
        let mut app = App::blank(lib, data_dir, store, read_only, screenshot);
        app.zoom = app.lib.settings.default_zoom.clamp(0.25, 4.0);
        app.shape_assist = app.lib.settings.shape_assist;
        if !app.no_save {
            if let Some(state) = app.window.load(&app.data_dir) {
                app.zoom = state.zoom.clamp(0.25, 4.0);
                app.nav_hidden = state.nav_hidden;
                state.apply_panels(&cc.egui_ctx);
            }
        }
        let window_page: Option<u64> = std::env::args().skip_while(|a| a != "--window").nth(1).and_then(|s| s.parse().ok());
        if let Some(id) = window_page {
            app.nav_hidden = true;
            app.go_page_id(id);
            app.status = "Seitenfenster: nur zum Ansehen, Änderungen werden nicht gespeichert".into();
        }
        // Absturzschleife brechen: blieb die Marke vom letzten Start liegen, brach der Start beim Öffnen
        // einer Seite ab; dann wird keine Seite automatisch geöffnet.
        let marker = app.data_dir.join("start-seite");
        let crashed_last = !app.no_save && marker.exists();
        if crashed_last {
            let _ = std::fs::remove_file(&marker);
            app.status = "Der letzte Start endete beim Öffnen einer Seite. Es wurde keine Seite automatisch geöffnet.".into();
        }
        if window_page.is_none() && !crashed_last {
            if !app.no_save && !app.read_only {
                let _ = std::fs::write(&marker, b"1");
            }
            if app.lib.settings.reopen_last {
                let last = app.lib.settings.last_page;
                app.go_page_id(last);
            }
            // Eine gelöschte oder gesperrte Startseite wird einfach übergangen.
            if let Some(start) = app.lib.settings.start_page {
                app.go_page_id(start);
            }
        }
        crate::macos::set_app_icon(include_bytes!("../assets/icon.png"));
        // First start: the guide opens once.
        if !app.lib.settings.intro_seen && !app.no_save && !app.read_only {
            app.lib.settings.intro_seen = true;
            app.guide = Some(0);
        }
        if !app.no_save {
            app.load_versions();
        }
        if app.no_save {
            let args: Vec<String> = std::env::args().collect();
            let arg = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1));
            app.script = arg("--do").map(|s| s.split('|').map(String::from).collect()).unwrap_or_default();
            if let Some(title) = arg("--page") {
                for (si, s) in app.lib.notebooks[0].sections.iter().enumerate() {
                    if let Some(i) = s.pages.iter().position(|p| p.title == *title) {
                        (app.sec, app.page) = (si, i);
                    }
                }
            }
            if let Some(z) = arg("--zoom").and_then(|z| z.parse::<f32>().ok()) {
                app.zoom = z.clamp(0.25, 4.0);
            }
            if let Some(id) = arg("--skin") {
                app.lib.settings.skin = id.clone();
            }
        }
        if std::env::args().any(|a| a == "--dark") {
            app.lib.settings.dark = true;
            app.lib.settings.follow_system = false;
        }
        if std::env::args().any(|a| a == "--light") {
            app.lib.settings.dark = false;
            app.lib.settings.follow_system = false;
        }
        crate::mac::set_theme_mix(if app.lib.settings.dark { 1.0 } else { 0.0 });
        app.purge_trash();
        // Nicht blockierend (eigener Thread) und still, wenn das Netz fehlt. Nie in Screenshots, Seitenfenstern, Tests.
        if app.lib.settings.check_updates && !app.no_save && !app.read_only && window_page.is_none() && std::env::var_os("NOTIZBUCH_NO_UPDATE_CHECK").is_none() {
            app.updater.check(&cc.egui_ctx, false);
        }
        if let Some(msg) = notice {
            app.status = msg;
        }
        if window_page.is_none() {
            app.scan_system_fonts();
        }
        app.apply_visuals(&cc.egui_ctx);
        app
    }

    /// Applies the macOS style for the current (possibly animating) appearance.
    pub fn apply_visuals(&self, ctx: &egui::Context) {
        crate::mac::apply_style(ctx);
    }

    /// Light/dark appearance: follows the system if wanted and cross-fades every colour
    /// instead of switching in one frame.
    fn update_appearance(&mut self, ctx: &egui::Context) {
        if self.lib.settings.follow_system {
            if let Some(theme) = ctx.system_theme() {
                self.lib.settings.dark = theme == egui::Theme::Dark;
            }
        }
        let target = if self.lib.settings.dark { 1.0 } else { 0.0 };
        let t = ctx.animate_value_with_time(egui::Id::new("theme_mix"), target, crate::mac::dur(0.35));
        // Skin gewechselt oder bearbeitet: neu aufbauen.
        let want = crate::skin::find(&self.lib.settings.skin, &self.lib.settings.custom_skins);
        let changed = crate::skin::needs_update(&want);
        if changed {
            let font_changed = crate::skin::body_font() != want.body_font;
            crate::skin::activate(&want);
            if font_changed {
                crate::style::refresh_fonts(ctx);
            }
        }
        if changed || (t - crate::mac::theme_mix()).abs() > 1e-4 || self.frame <= 1 {
            crate::mac::set_theme_mix(t);
            self.apply_visuals(ctx);
        }
    }

    // ------------------------------------------------------------ navigation

    pub fn clamp_nav(&mut self) {
        if self.lib.notebooks.is_empty() {
            let id = self.lib.new_id();
            self.lib.notebooks.push(Notebook { id, name: "Notizbuch".into(), color: 0, sections: vec![], expanded: true, archived: false });
        }
        self.nb = self.nb.min(self.lib.notebooks.len() - 1);
        let nb = &self.lib.notebooks[self.nb];
        self.sec = self.sec.min(nb.sections.len().saturating_sub(1));
        let pages = nb.sections.get(self.sec).map(|s| s.pages.len()).unwrap_or(0);
        self.page = self.page.min(pages.saturating_sub(1));
    }

    pub fn cur(&self) -> Option<(usize, usize, usize)> {
        let s = self.lib.notebooks.get(self.nb)?.sections.get(self.sec)?;
        if self.page < s.pages.len() {
            Some((self.nb, self.sec, self.page))
        } else {
            None
        }
    }

    pub fn cur_page(&self) -> Option<&Page> {
        let (n, s, p) = self.cur()?;
        Some(&self.lib.notebooks[n].sections[s].pages[p])
    }

    pub fn cur_page_mut(&mut self) -> Option<&mut Page> {
        let (n, s, p) = self.cur()?;
        Some(&mut self.lib.notebooks[n].sections[s].pages[p])
    }

    pub fn is_locked(&self, sid: u64) -> bool {
        self.protected(sid) && !self.unlocked.contains(&sid)
    }

    pub fn cur_section(&self) -> Option<&Section> {
        self.lib.notebooks.get(self.nb)?.sections.get(self.sec)
    }

    /// Starts the scan of the installed fonts (once; never while testing or taking pictures).
    pub fn scan_system_fonts(&self) {
        let slot = self.sys_fonts.clone();
        if slot.lock().map_or(true, |s| s.is_some()) {
            return;
        }
        std::thread::spawn(move || {
            let list = crate::sysfonts::scan();
            if let Ok(mut s) = slot.lock() {
                *s = Some(list);
            }
        });
    }

    /// Number of the font for a system font; it is added to the chosen ones on first use.
    pub fn system_font_index(&mut self, f: &crate::sysfonts::SysFont) -> Option<u8> {
        crate::sysfonts::index_for(&mut self.lib.settings.extra_fonts, f)
    }

    pub fn reset_focus(&mut self) {
        self.focus = None;
        self.prev_focus = None;
        self.last_focus = None;
        self.want_focus = None;
        self.focused_cell = None;
        self.last_cell = None;
        self.selected = None;
        self.pending_fmt = None;
        self.drawing = None;
        self.math = None;
        self.tex_buf = None;
        self.sel_strokes.clear();
        self.lasso_rect = None;
    }

    pub fn go(&mut self, nb: usize, sec: usize, page: usize) {
        if (nb, sec, page) != (self.nb, self.sec, self.page) {
            self.reset_focus();
        }
        self.nb = nb;
        self.sec = sec;
        self.page = page;
        if let Some(n) = self.lib.notebooks.get_mut(nb) {
            n.expanded = true;
        }
        self.clamp_nav();
    }

    pub fn go_page_id(&mut self, id: u64) {
        if let Some((n, s, p)) = self.lib.find_page(id) {
            self.go(n, s, p);
        }
    }

    /// ⌘[ und ⌘]: zur vorher gezeigten Seite und wieder vor.
    pub fn navigate(&mut self, back: bool) {
        let lib = &self.lib;
        if let Some(id) = self.history.step(back, |id| lib.find_page(id).is_some()) {
            self.go_page_id(id);
        }
    }

    pub fn set_page_icon(&mut self, id: u64, icon: &str) {
        let Some((n, s, p)) = self.lib.find_page(id) else { return };
        self.lib.notebooks[n].sections[s].pages[p].icon = icon.to_string();
    }

    pub fn toggle_favorite(&mut self, id: u64) {
        let Some((n, s, p)) = self.lib.find_page(id) else { return };
        let page = &mut self.lib.notebooks[n].sections[s].pages[p];
        page.favorite = !page.favorite;
        self.status = if page.favorite { "Zu den Favoriten hinzugefügt" } else { "Aus den Favoriten entfernt" }.into();
    }

    /// Die Seite mit dem heutigen Datum als Titel; gibt es sie noch nicht, entsteht sie im offenen Abschnitt.
    pub fn open_today(&mut self) {
        self.open_titled(&chrono::Local::now().format("%d.%m.%Y").to_string());
    }

    pub fn open_week(&mut self) {
        self.open_titled(&week_title(chrono::Local::now().date_naive()));
    }

    /// Öffnet die Seite mit diesem Titel oder legt sie im aktuellen Abschnitt an.
    pub fn open_day_note(&mut self, year: i32, month: u32, day: u32) {
        self.open_titled(&format!("{day:02}.{month:02}.{year}"));
    }

    fn open_titled(&mut self, title: &str) {
        let found = self
            .lib
            .notebooks
            .iter()
            .flat_map(|n| &n.sections)
            .filter(|s| !self.is_locked(s.id))
            .flat_map(|s| &s.pages)
            .find(|p| p.title == title)
            .map(|p| p.id);
        match found {
            Some(id) => self.go_page_id(id),
            None => self.add_page(0, title),
        }
    }

    /// Liest die Seite mit der Stimme von macOS vor; ein zweiter Aufruf hält an.
    pub fn read_aloud(&mut self) {
        if self.stop_speech() {
            return;
        }
        let Some(page) = self.cur_page() else { return };
        let mut items: Vec<_> = page.items.iter().collect();
        items.sort_by(|a, b| a.y.total_cmp(&b.y));
        let text = std::iter::once(page.title.clone()).chain(items.iter().map(|c| c.plain_text(&page.maths))).collect::<Vec<_>>().join("\n");
        // Über die Standardeingabe: in der Prozessliste steht so nichts vom Inhalt.
        let child = std::process::Command::new("say").stdin(std::process::Stdio::piped()).spawn();
        match child {
            Ok(mut child) => {
                if let Some(mut input) = child.stdin.take() {
                    // Lange Texte füllen die Leitung; das Schreiben darf die Oberfläche nicht anhalten.
                    std::thread::spawn(move || std::io::Write::write_all(&mut input, text.as_bytes()));
                }
                self.speech = Some(child);
                self.status = "Wird vorgelesen; derselbe Befehl hält an".into();
            }
            Err(_) => self.status = "Vorlesen ist hier nicht möglich".into(),
        }
    }

    /// `true`, wenn gerade noch vorgelesen wurde.
    pub fn stop_speech(&mut self) -> bool {
        let Some(mut child) = self.speech.take() else { return false };
        let running = matches!(child.try_wait(), Ok(None));
        let _ = child.kill();
        let _ = child.wait();
        running
    }

    pub fn add_page(&mut self, level: u8, title: &str) {
        self.clamp_nav();
        if self.lib.notebooks[self.nb].sections.is_empty() {
            self.add_section();
        }
        if self.cur_section().is_some_and(|s| self.is_locked(s.id)) {
            self.status = "Entsperre den Abschnitt zuerst".into();
            return;
        }
        let id = self.lib.new_id();
        let mut p = Page::new(id, title);
        p.level = level;
        p.lines = self.lib.settings.new_page_lines;
        p.color = self.lib.settings.new_page_color;
        if title.is_empty() {
            let sid = self.lib.notebooks[self.nb].sections[self.sec].id;
            self.lib.apply_section_template(sid, &mut p);
        }
        let sec = &mut self.lib.notebooks[self.nb].sections[self.sec];
        // Insert after the current page and its subpages.
        let mut at = sec.pages.len();
        if level > 0 && self.page < sec.pages.len() {
            at = self.page + 1;
            let base = sec.pages[self.page].level;
            while at < sec.pages.len() && sec.pages[at].level > base {
                at += 1;
            }
        }
        sec.pages.insert(at, p);
        let (n, s) = (self.nb, self.sec);
        self.go(n, s, at);
        self.focus_title = true;
        self.status = "Neue Seite erstellt".into();
    }

    pub fn add_section(&mut self) {
        self.clamp_nav();
        let id = self.lib.new_id();
        let pid = self.lib.new_id();
        let nb = &mut self.lib.notebooks[self.nb];
        let color = (nb.sections.len() + 1) % 16;
        let name = format!("Neuer Abschnitt {}", nb.sections.len() + 1);
        nb.sections.push(Section { id, name: name.clone(), color, pages: vec![Page::new(pid, "")], sealed: vec![] });
        let s = nb.sections.len() - 1;
        let n = self.nb;
        self.go(n, s, 0);
        self.renaming = Some(RenameTarget::Section(id));
        self.rename_buf = name;
    }

    pub fn add_notebook(&mut self) {
        let id = self.lib.new_id();
        let sid = self.lib.new_id();
        let pid = self.lib.new_id();
        let color = self.lib.notebooks.len() % 16;
        let name = format!("Neues Notizbuch {}", self.lib.notebooks.len() + 1);
        self.lib.notebooks.push(Notebook {
            id,
            name: name.clone(),
            color,
            sections: vec![Section { id: sid, name: "Neuer Abschnitt 1".into(), color: (color + 1) % 16, pages: vec![Page::new(pid, "")], sealed: vec![] }],
            expanded: true,
            archived: false,
        });
        let n = self.lib.notebooks.len() - 1;
        self.go(n, 0, 0);
        self.renaming = Some(RenameTarget::Notebook(id));
        self.rename_buf = name;
    }

    /// A new page in the first notebook's "Schnelle Notizen" section.
    /// While a recording runs, a paragraph that is typed into gets the second of the recording (to jump there later).
    fn stamp_recording(&mut self) {
        let (Some((path, page)), Some(start)) = (self.recording.clone(), self.rec_start) else { return };
        if self.cur_page().map(|p| p.id) != Some(page) {
            return;
        }
        let Some((cid, pi)) = self.target_para() else { return };
        let Some(len) = self.with_para(cid, pi, |p| p.char_len()) else { return };
        let prev = self.rec_prev;
        self.rec_prev = (cid, pi, len);
        let typed = if prev.0 == cid && prev.1 == pi { len != prev.2 } else { len == 1 };
        if typed {
            let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let secs = start.elapsed().as_secs_f32();
            self.with_para(cid, pi, |p| {
                if p.rec.is_none() {
                    p.rec = Some((file, secs));
                }
            });
        }
    }

    pub fn quick_note(&mut self) {
        self.quick_note_with("");
    }

    /// A new page in "Schnelle Notizen"; `text` (e.g. from the clipboard) is its first note.
    pub fn quick_note_with(&mut self, text: &str) {
        self.clamp_nav();
        let nb = self.lib.notebooks.iter().position(|n| !n.archived).unwrap_or(0);
        let si = match self.lib.notebooks[nb].sections.iter().position(|s| s.name == "Schnelle Notizen" && !self.is_locked(s.id)) {
            Some(i) => i,
            None => {
                let id = self.lib.new_id();
                self.lib.notebooks[nb].sections.push(Section { id, name: "Schnelle Notizen".into(), color: 0, pages: vec![], sealed: vec![] });
                self.lib.notebooks[nb].sections.len() - 1
            }
        };
        self.go(nb, si, 0);
        self.add_page(0, "");
        self.focus_title = false;
        let cid = self.lib.new_id();
        if let Some(p) = self.cur_page_mut() {
            let paras: Vec<Paragraph> = if text.is_empty() { vec![Paragraph::new("")] } else { text.lines().take(2000).map(Paragraph::new).collect() };
            p.items.push(Container { id: cid, x: 48.0, y: 140.0, w: 480.0, body: Body::Text { paras } });
        }
        self.want_focus = Some(FocusReq { cid, para: 0, cursor: Some(text.lines().next().map_or(0, |l| l.chars().count())) });
    }

    pub fn delete_page(&mut self, n: usize, s: usize, p: usize) {
        if !self.crypto_ok() {
            return;
        }
        let nb_id = self.lib.notebooks[n].id;
        let sec = &mut self.lib.notebooks[n].sections[s];
        if p >= sec.pages.len() {
            return;
        }
        self.remember("Seite gelöscht");
        let sec = &mut self.lib.notebooks[n].sections[s];
        let page = sec.pages.remove(p);
        let (sid, sname) = (sec.id, sec.name.clone());
        // Subpages move up one level.
        let base = page.level;
        let mut i = p;
        while i < sec.pages.len() && sec.pages[i].level > base {
            sec.pages[i].level -= 1;
            i += 1;
        }
        let what = match self.keys.get(&sid) {
            Some(key) if self.lib.secmeta.get(&sid).is_some_and(|m| m.lock.is_some()) => {
                Trashed::SealedPage { page: crate::store::seal_page(key, &page), notebook: nb_id, section: sid, section_name: sname }
            }
            _ => Trashed::Page { page, notebook: nb_id, section: sid, section_name: sname },
        };
        self.lib.trash.push(TrashItem { deleted: now_secs(), what });
        self.reset_focus();
        self.clamp_nav();
        self.status = "Seite in den Papierkorb verschoben".into();
    }

    pub fn delete_section(&mut self, n: usize, s: usize) {
        if !self.crypto_ok() {
            return;
        }
        self.remember("Abschnitt gelöscht");
        let nb_id = self.lib.notebooks[n].id;
        let mut section = self.lib.notebooks[n].sections.remove(s);
        self.seal_for_trash(&mut section);
        self.lib.trash.push(TrashItem { deleted: now_secs(), what: Trashed::Section { section, notebook: nb_id } });
        self.reset_focus();
        self.clamp_nav();
        self.status = "Abschnitt in den Papierkorb verschoben".into();
    }

    pub fn restore(&mut self, i: usize) {
        // Nothing goes back into a locked section: it could not be encrypted.
        let into = match &self.lib.trash[i].what {
            Trashed::Page { section, .. } => Some(*section),
            _ => None,
        };
        if into.is_some_and(|s| self.is_locked(s) && self.lib.notebooks.iter().any(|n| n.sections.iter().any(|x| x.id == s))) {
            self.status = "Entsperre den Abschnitt zuerst, dann lässt sich die Seite wiederherstellen".into();
            return;
        }
        let item = self.lib.trash.remove(i);
        match item.what {
            Trashed::Page { page, notebook, section, section_name } => {
                let ni = self.lib.notebooks.iter().position(|n| n.id == notebook).unwrap_or(0);
                let si = match self.lib.notebooks[ni].sections.iter().position(|s| s.id == section) {
                    Some(s) => s,
                    None => {
                        let id = self.lib.new_id();
                        self.lib.notebooks[ni].sections.push(Section { id, name: section_name, color: 0, pages: vec![], sealed: vec![] });
                        self.lib.notebooks[ni].sections.len() - 1
                    }
                };
                let pid = page.id;
                self.lib.notebooks[ni].sections[si].pages.push(page);
                self.go_page_id(pid);
            }
            Trashed::SealedPage { page, notebook, section, section_name } => {
                let ni = self.lib.notebooks.iter().position(|n| n.id == notebook).unwrap_or(0);
                let found = self.lib.notebooks.iter().enumerate().find_map(|(n, nb)| nb.sections.iter().position(|s| s.id == section).map(|s| (n, s)));
                // A section that is gone comes back under its old number, so its password still fits.
                let (ni, si) = found.unwrap_or_else(|| {
                    self.lib.notebooks[ni].sections.push(Section { id: section, name: section_name, color: 0, pages: vec![], sealed: vec![] });
                    (ni, self.lib.notebooks[ni].sections.len() - 1)
                });
                let sec = &mut self.lib.notebooks[ni].sections[si];
                match self.keys.get(&section).and_then(|k| crate::store::open_page(k, &page)) {
                    Some(p) => sec.pages.push(p),
                    None => sec.sealed.push(page),
                }
                self.go(ni, si, 0);
            }
            Trashed::Section { section, notebook } => {
                let ni = self.lib.notebooks.iter().position(|n| n.id == notebook).unwrap_or(0);
                self.lib.notebooks[ni].sections.push(section);
                let si = self.lib.notebooks[ni].sections.len() - 1;
                self.go(ni, si, 0);
            }
        }
        self.status = "Wiederhergestellt".into();
    }

    /// Keeps the page tabs in step with the page that is shown and with deleted pages.
    pub fn sync_tabs(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        let ids: Vec<u64> = self.tabs.clone();
        let shown = self.cur_page().map(|p| p.id);
        let was = ids.get(self.tab_idx).copied();
        self.tabs.retain(|id| Some(*id) == shown || self.lib.find_page(*id).is_some());
        if self.tabs.len() < 2 && !self.tabs.is_empty() && shown.is_some() {
            self.tabs.clear();
            return;
        }
        let Some(cur) = shown else { return };
        if let Some(j) = self.tabs.iter().position(|t| *t == cur) {
            self.tab_idx = j;
        } else if !self.tabs.is_empty() {
            // Going to another page in the list changes the page of the active tab.
            let at = was.and_then(|w| self.tabs.iter().position(|t| *t == w)).unwrap_or(0);
            self.tabs[at] = cur;
            self.tab_idx = at;
        }
    }

    /// Opens a page in a tab of its own.
    pub fn open_in_tab(&mut self, id: u64) {
        if self.tabs.is_empty() {
            if let Some(cur) = self.cur_page().map(|p| p.id) {
                self.tabs.push(cur);
            }
        }
        if !self.tabs.contains(&id) {
            self.tabs.push(id);
        }
        self.tab_idx = self.tabs.iter().position(|t| *t == id).unwrap_or(0);
        self.go_page_id(id);
    }

    pub fn close_tab(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        self.tabs.remove(i);
        if self.tabs.len() < 2 {
            let left = self.tabs.pop();
            self.tabs.clear();
            if let Some(id) = left {
                self.go_page_id(id);
            }
            return;
        }
        let at = if i < self.tab_idx { self.tab_idx - 1 } else { self.tab_idx.min(self.tabs.len() - 1) };
        self.tab_idx = at;
        let id = self.tabs[at];
        self.go_page_id(id);
    }

    /// The tab that belongs to what is selected: table or picture.
    pub fn context_tab(&self) -> Option<RibbonTab> {
        let page = self.cur_page()?;
        let body = |id: u64| page.items.iter().find(|c| c.id == id).map(|c| &c.body);
        if let Some(Body::Image { .. }) = self.selected.and_then(body) {
            return Some(RibbonTab::Picture);
        }
        if matches!(self.selected.and_then(body), Some(Body::Table { .. })) || self.last_cell.or(self.focused_cell).is_some_and(|(cid, ..)| matches!(body(cid), Some(Body::Table { .. }))) {
            return Some(RibbonTab::Table);
        }
        None
    }

    /// The formula tab comes with a formula and goes with it.
    fn formula_tab(&mut self, now: f64) {
        let on = self.math.is_some();
        if on == self.tab_before.is_some() {
            return;
        }
        if on {
            self.tab_before = Some(self.tab);
            self.tab = RibbonTab::Math;
        } else if let Some(t) = self.tab_before.take().filter(|_| self.tab == RibbonTab::Math) {
            self.tab = t;
        }
        self.tab_dir = if on { 1.0 } else { -1.0 };
        self.tab_switched = now;
    }

    /// Items stay 60 days in the recycle bin (estimated).
    pub fn purge_trash(&mut self) {
        let limit = now_secs() - 60 * 24 * 3600;
        self.lib.trash.retain(|t| t.deleted >= limit);
    }

    // ------------------------------------------------------------ editing helpers

    pub(crate) fn para_id(cid: u64, pi: usize) -> egui::Id {
        egui::Id::new(("para", cid, pi))
    }

    /// The paragraph the formatting commands act on.
    /// Trennlinie über dem Absatz, in dem gerade geschrieben wird; sonst ein neues Notizfeld mit Linie.
    pub fn insert_rule(&mut self) {
        if let Some((cid, pi)) = self.target_para() {
            let para = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)).and_then(|c| match &mut c.body {
                crate::model::Body::Text { paras } => paras.get_mut(pi),
                _ => None,
            });
            if let Some(p) = para {
                p.rule = true;
                return;
            }
        }
        let mut p = crate::model::Paragraph::new("");
        p.rule = true;
        self.new_container_with(p);
    }

    /// Puts a row or column of a table at another place (after it was dragged there).
    pub fn move_table_line(&mut self, cid: u64, is_row: bool, from: usize, target: usize) {
        let Some(Body::Table { cells, widths, style: _, .. }) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).map(|c| c.body.clone()) else { return };
        let (len, to) = if is_row { (cells.len(), if target > from { target - 1 } else { target }) } else { (widths.len(), if target > from { target - 1 } else { target }) };
        if from >= len || to >= len || from == to {
            return;
        }
        self.push_page_undo();
        let Some(Body::Table { cells, widths, style, .. }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)).map(|c| &mut c.body) else { return };
        let cols = widths.len();
        style.fit(cells.len(), cols);
        style.spans.clear();
        if is_row {
            let r = cells.remove(from);
            cells.insert(to, r);
            let s = style.cells.remove(from);
            style.cells.insert(to, s);
        } else {
            for row in cells.iter_mut() {
                let v = row.remove(from);
                row.insert(to, v);
            }
            for row in style.cells.iter_mut() {
                let v = row.remove(from);
                row.insert(to, v);
            }
            let w = widths.remove(from);
            widths.insert(to, w);
        }
        let _ = style;
    }

    /// Moves the paragraph with the caret one place up (-1) or down (1) inside its note.
    pub fn move_para(&mut self, d: i32) {
        let Some((cid, pi)) = self.target_para() else { return };
        let to = pi as i32 + d;
        let len = match self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).map(|c| &c.body) {
            Some(Body::Text { paras }) => paras.len() as i32,
            _ => return,
        };
        if to < 0 || to >= len {
            return;
        }
        self.push_page_undo();
        let Some(page) = self.cur_page_mut() else { return };
        let Some(Body::Text { paras }) = page.items.iter_mut().find(|c| c.id == cid).map(|c| &mut c.body) else { return };
        if to < 0 || to as usize >= paras.len() {
            return;
        }
        paras.swap(pi, to as usize);
        self.want_focus = Some(FocusReq { cid, para: to as usize, cursor: None });
    }

    pub fn target_para(&self) -> Option<(u64, usize)> {
        let (cid, pi) = self.focus.or(self.last_focus)?;
        let page = self.cur_page()?;
        let c = page.items.iter().find(|c| c.id == cid)?;
        match &c.body {
            Body::Text { paras } if pi < paras.len() => Some((cid, pi)),
            _ => None,
        }
    }

    pub(crate) fn selection(&self, ctx: &egui::Context, cid: u64, pi: usize, len: usize) -> (usize, usize) {
        let st = egui::text_edit::TextEditState::load(ctx, Self::para_id(cid, pi));
        match st.and_then(|s| s.cursor.char_range()) {
            Some(r) => {
                let a = r.primary.index.min(r.secondary.index).min(len);
                let b = r.primary.index.max(r.secondary.index).min(len);
                (a, b)
            }
            None => (0, 0),
        }
    }

    pub(crate) fn with_para<R>(&mut self, cid: u64, pi: usize, f: impl FnOnce(&mut Paragraph) -> R) -> Option<R> {
        let page = self.cur_page_mut()?;
        let c = page.items.iter_mut().find(|c| c.id == cid)?;
        match &mut c.body {
            Body::Text { paras } => paras.get_mut(pi).map(f),
            _ => None,
        }
    }

    pub fn refocus(&mut self) {
        if let Some((cid, pi)) = self.target_para() {
            self.want_focus = Some(FocusReq { cid, para: pi, cursor: None });
        }
    }

    /// Bold, colour … inside a table cell: the formats live next to the text in `TableStyle::rich`.
    fn format_cell(&mut self, ctx: &egui::Context, (cid, r, c): (u64, usize, usize), op: CharOp) {
        let id = egui::Id::new(("cell", cid, r, c));
        let (a, b) = egui::text_edit::TextEditState::load(ctx, id)
            .and_then(|s| s.cursor.char_range())
            .map(|rg| (rg.primary.index.min(rg.secondary.index), rg.primary.index.max(rg.secondary.index)))
            .unwrap_or((0, 0));
        let cell_text = |app: &Self| match app.cur_page().and_then(|p| p.items.iter().find(|x| x.id == cid)).map(|x| &x.body) {
            Some(Body::Table { cells, .. }) => cells.get(r).and_then(|row| row.get(c)).cloned(),
            _ => None,
        };
        let Some(text) = cell_text(self) else { return };
        let n = text.chars().count();
        let (a, b) = (a.min(n), b.min(n));
        self.want_cell = Some((cid, r, c));
        if a == b {
            // Nothing chosen: what is typed next gets the format.
            let cur = match self.cur_page().and_then(|p| p.items.iter().find(|x| x.id == cid)).map(|x| &x.body) {
                Some(Body::Table { style, .. }) => style.rich_fmt(r, c, &text).and_then(|f| f.get(a.saturating_sub(1)).copied()).unwrap_or_default(),
                _ => CharFmt::default(),
            };
            let mut f = self.pending_fmt.unwrap_or(cur);
            let on = is_on(&f, op);
            mutate(&mut f, op, on, ParaStyle::Normal);
            self.pending_fmt = Some(f);
            return;
        }
        // The first time a cell gets a format, the library is kept as it was.
        if !self.no_save {
            let keep = self.data_dir.join("sicherungen").join("vor-zellformaten.json");
            if !keep.exists() {
                let _ = std::fs::create_dir_all(self.data_dir.join("sicherungen"));
                if let Ok(json) = serde_json::to_vec(&self.lib) {
                    let _ = crate::store::write_atomic(&keep, &json);
                }
            }
        }
        self.push_page_undo();
        if let Some(Body::Table { style, .. }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|x| x.id == cid)).map(|x| &mut x.body) {
            let mut fmt: Vec<CharFmt> = style.rich_fmt(r, c, &text).map(|f| f.to_vec()).unwrap_or_else(|| vec![CharFmt::default(); n]);
            let all_on = fmt[a..b].iter().all(|f| is_on(f, op));
            for f in &mut fmt[a..b] {
                mutate(f, op, all_on, ParaStyle::Normal);
            }
            style.set_rich(r, c, &text, fmt);
        }
    }

    pub fn apply_char(&mut self, ctx: &egui::Context, op: CharOp) {
        if let (Some(t), None) = (self.cell_fmt_target, self.para_sel) {
            self.format_cell(ctx, t, op);
            return;
        }
        let across = self.para_sel.and_then(|(cid, a, b)| {
            let page = self.cur_page()?;
            match page.items.iter().find(|c| c.id == cid).map(|c| &c.body) {
                Some(Body::Text { paras }) if b < paras.len() => {
                    let (s, e) = self.para_ends.unwrap_or((0, usize::MAX));
                    Some((a..=b).map(|i| (cid, i, if i == a { s.min(paras[i].char_len()) } else { 0 }, if i == b { e.min(paras[i].char_len()) } else { paras[i].char_len() })).collect::<Vec<_>>())
                }
                _ => None,
            }
        });
        let targets: Vec<(u64, usize, usize, usize)> = if let Some(t) = across {
            t
        } else if let Some((cid, pi)) = self.target_para() {
            let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
            let (a, b) = self.selection(ctx, cid, pi, len);
            if a == b {
                // No selection: format what is typed next.
                let cur = self
                    .with_para(cid, pi, |p| {
                        p.normalize();
                        if a > 0 { p.fmt[a - 1] } else { p.fmt.first().copied().unwrap_or_default() }
                    })
                    .unwrap_or_default();
                let mut f = self.pending_fmt.unwrap_or(cur);
                let style = self.with_para(cid, pi, |p| p.style).unwrap_or_default();
                let on = is_on(&f, op);
                mutate(&mut f, op, on, style);
                self.pending_fmt = Some(f);
                self.refocus();
                return;
            }
            vec![(cid, pi, a, b)]
        } else if let Some(sel) = self.selected {
            // A selected note container: format all of it.
            let page = match self.cur_page() {
                Some(p) => p,
                None => return,
            };
            match page.items.iter().find(|c| c.id == sel).map(|c| &c.body) {
                Some(Body::Text { paras }) => paras.iter().enumerate().map(|(i, p)| (sel, i, 0, p.char_len())).collect(),
                _ => vec![],
            }
        } else {
            vec![]
        };
        if targets.is_empty() {
            self.status = "Klicke zuerst in einen Text".into();
            return;
        }
        // Toggles switch on unless every selected character already has it.
        let all_on = targets.iter().all(|&(cid, pi, a, b)| {
            self.with_para(cid, pi, |p| {
                p.normalize();
                p.fmt[a..b].iter().all(|f| is_on(f, op))
            })
            .unwrap_or(false)
        });
        for (cid, pi, a, b) in targets {
            self.with_para(cid, pi, |p| {
                let style = p.style;
                p.format_range(a, b, |f| mutate(f, op, all_on, style));
            });
        }
        self.refocus();
    }

    /// Merkt sich die Formatierung an der Schreibmarke (oder am Anfang der Markierung) als Vorlage.
    pub fn save_style(&mut self, ctx: &egui::Context) {
        let Some((cid, pi)) = self.target_para() else {
            self.status = "Klicke zuerst in den Text, dessen Aussehen du sichern willst".into();
            return;
        };
        let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
        let (a, b) = self.selection(ctx, cid, pi, len);
        let typed = self.pending_fmt.filter(|_| a == b);
        let fmt = typed.or_else(|| {
            self.with_para(cid, pi, |p| {
                p.normalize();
                p.fmt.get(if a < b { a } else { a.saturating_sub(1) }).copied()
            })
            .flatten()
        });
        let fmt = fmt.unwrap_or_default();
        let styles = &mut self.lib.settings.styles;
        if styles.len() >= 9 {
            self.status = "Neun eigene Formatvorlagen sind das Höchste; lösche eine in den Einstellungen".into();
            return;
        }
        let name = (1..).map(|n| format!("Vorlage {n}")).find(|n| styles.iter().all(|s| s.name != *n)).unwrap_or_default();
        self.status = format!("„{name}“ gesichert, Name änderbar unter Einstellungen › Schrift");
        styles.push(OwnStyle { name, fmt });
        self.menu_dirty = true;
        self.refocus();
    }

    pub fn apply_style(&mut self, ctx: &egui::Context, i: usize) {
        if let Some(fmt) = self.lib.settings.styles.get(i).map(|s| s.fmt) {
            self.apply_char(ctx, CharOp::All(fmt));
        }
    }

    pub fn apply_para(&mut self, f: impl Fn(&mut Paragraph)) {
        if let Some((cid, a, b)) = self.para_sel {
            if let Some(Body::Text { paras }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)).map(|c| &mut c.body) {
                for p in paras.iter_mut().take(b + 1).skip(a) {
                    f(p);
                }
            }
            return;
        }
        if let Some((cid, pi)) = self.target_para() {
            self.with_para(cid, pi, f);
            self.refocus();
        } else if let Some(sel) = self.selected {
            if let Some(page) = self.cur_page_mut() {
                if let Some(Body::Text { paras }) = page.items.iter_mut().find(|c| c.id == sel).map(|c| &mut c.body) {
                    for p in paras.iter_mut() {
                        f(p);
                    }
                }
            }
        } else {
            self.status = "Klicke zuerst in einen Text".into();
        }
    }

    pub fn toggle_tag(&mut self, kind: usize) {
        self.apply_para(|p| {
            if let Some(i) = p.tags.iter().position(|t| t.kind == kind) {
                p.tags.remove(i);
            } else {
                p.tags.push(Tag { kind, done: false, due: None });
            }
        });
    }

    pub fn set_list(&mut self, list: ListKind) {
        let current = self
            .target_para()
            .and_then(|(c, p)| self.with_para(c, p, |p| p.list))
            .unwrap_or(ListKind::None);
        let new = if current == list { ListKind::None } else { list };
        self.apply_para(|p| p.list = new);
    }

    pub fn insert_text(&mut self, ctx: &egui::Context, s: &str) {
        if let Some((cid, pi)) = self.target_para() {
            let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
            let (_, b) = self.selection(ctx, cid, pi, len);
            self.with_para(cid, pi, |p| p.insert_text(b, s));
            self.want_focus = Some(FocusReq { cid, para: pi, cursor: Some(b + s.chars().count()) });
        } else {
            self.new_container_with(Paragraph::new(s));
        }
    }

    /// New note container below the existing ones.
    pub fn new_container_with(&mut self, p: Paragraph) {
        let cid = self.lib.new_id();
        let heights = self.heights.clone();
        let len = p.char_len();
        if let Some(page) = self.cur_page_mut() {
            let y = page.items.iter().map(|c| c.y + heights.get(&c.id).copied().unwrap_or(30.0)).fold(140.0f32, f32::max) + 20.0;
            page.items.push(Container { id: cid, x: 48.0, y, w: 480.0, body: Body::Text { paras: vec![p] } });
            self.want_focus = Some(FocusReq { cid, para: 0, cursor: Some(len) });
        }
    }

    /// New formula container below the others; the cursor goes into it.
    pub fn new_math(&mut self) -> Option<u64> {
        let cid = self.lib.new_id();
        let heights = self.heights.clone();
        let page = self.cur_page_mut()?;
        let y = page.items.iter().map(|c| c.y + heights.get(&c.id).copied().unwrap_or(30.0)).fold(140.0f32, f32::max) + 20.0;
        page.items.push(Container { id: cid, x: 48.0, y, w: 300.0, body: Body::Math { row: vec![] } });
        self.math = Some((cid, crate::math::Cursor::default()));
        self.want_math = Some(cid);
        self.selected = None;
        Some(cid)
    }

    /// Runs an action on the formula being edited (creating a formula if there is none).
    pub fn math_edit(&mut self, ctx: &egui::Context, f: impl FnOnce(&mut Vec<crate::math::MNode>, &mut crate::math::Cursor)) {
        let open = self.math.as_ref().map(|m| m.0).filter(|k| self.cur_page_mut().and_then(|p| p.math_row(*k)).is_some());
        if open.is_none() {
            // A selected formula container is edited too.
            let sel = self.selected.and_then(|s| self.cur_page_mut().and_then(|p| p.math_row(s)).map(|r| (s, crate::math::Cursor::end(r))));
            match sel {
                Some(m) => self.math = Some(m),
                None => self.insert_formula(ctx),
            }
        }
        let Some((key, mut cur)) = self.math.clone() else { return };
        if let Some(row) = self.cur_page_mut().and_then(|p| p.math_row(key)) {
            crate::math::fix(row, &mut cur);
            f(row, &mut cur);
        }
        self.math = Some((key, cur));
        self.want_math = Some(key);
    }

    /// ⌥=: a formula at the caret (selected text becomes one), or on its own if no text is active.
    pub fn insert_formula(&mut self, ctx: &egui::Context) {
        if let Some((key, _)) = self.math {
            self.leave_math(ctx, key);
            self.refocus();
            return;
        }
        if let Some((cid, r, c)) = self.last_cell.filter(|_| self.focus.or(self.prev_focus).is_none()) {
            let id = egui::Id::new(("cell", cid, r, c));
            let Some(page) = self.cur_page_mut() else { return };
            let Some(Body::Table { cells, .. }) = page.items.iter_mut().find(|x| x.id == cid).map(|x| &mut x.body) else { return };
            let Some(text) = cells.get_mut(r).and_then(|row| row.get_mut(c)).map(std::mem::take) else { return };
            let at = egui::text_edit::TextEditState::load(ctx, id).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index).unwrap_or(usize::MAX);
            let ch = page.add_math(vec![]);
            let mut t: Vec<char> = text.chars().collect();
            if let Some(ch) = ch {
                t.insert(at.min(t.len()), ch);
                self.edit_inline(ctx, ch, crate::math::Cursor::default());
            }
            if let Some(Body::Table { cells, .. }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|x| x.id == cid)).map(|x| &mut x.body) {
                cells[r][c] = t.into_iter().collect();
            }
            return;
        }
        let Some((cid, pi)) = self.target_para().filter(|_| self.selected.is_none()) else {
            self.new_math();
            return;
        };
        let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
        let (a, b) = self.selection(ctx, cid, pi, len);
        let picked: String = self.with_para(cid, pi, |p| p.text.chars().skip(a).take(b - a).filter(|c| obj_key(*c).is_none()).collect()).unwrap_or_default();
        let row = if picked.contains('\\') { crate::mathtex::parse(&picked) } else { crate::math::type_str(&picked) };
        let cur = crate::math::Cursor::end(&row);
        let Some(ch) = self.cur_page_mut().and_then(|p| p.add_math(row)) else { return };
        self.with_para(cid, pi, |p| {
            p.normalize();
            let tail = p.split_off(b);
            let _ = p.split_off(a);
            p.insert_text(a, &ch.to_string());
            p.text.push_str(&tail.text);
            p.fmt.extend(tail.fmt);
            p.normalize();
        });
        self.edit_inline(ctx, ch, cur);
    }

    /// Moves typing into a formula that stands in text.
    pub fn edit_inline(&mut self, ctx: &egui::Context, ch: char, cur: crate::math::Cursor) {
        ctx.memory_mut(|m| {
            if let Some(f) = m.focused() {
                m.surrender_focus(f);
            }
        });
        self.math = obj_key(ch).map(|k| (crate::mathview::INLINE | k as u64, cur));
        self.math_pick = 0;
        self.selected = None;
        self.want_focus = None;
    }

    pub fn leave_math(&mut self, ctx: &egui::Context, key: u64) {
        self.math = None;
        self.math_popup = egui::Rect::NOTHING;
        self.math_dead = false;
        self.tex_buf = None;
        ctx.memory_mut(|m| m.surrender_focus(crate::mathview::math_id(key)));
    }

    /// Turns `$LaTeX$` in pasted text into formulas. Amounts of money stay as they are.
    pub fn formulas_from_tex(&mut self, text: &str) -> String {
        let text = &normalize_tex_delims(text);
        let parts: Vec<&str> = text.split('$').collect();
        let mut out = parts[0].to_string();
        let mut i = 1;
        while i < parts.len() {
            let inner = parts[i];
            let ours = self.copied_tex.contains(&format!("${inner}$"));
            let mathy = inner.contains(['\\', '^', '_', '{', '=']) && !inner.contains('\n') && !inner.starts_with(' ') && !inner.ends_with(' ');
            if i + 1 < parts.len() && !inner.is_empty() && (ours || mathy) {
                if let Some(ch) = self.cur_page_mut().and_then(|p| p.add_math(crate::mathtex::parse(inner))) {
                    out.push(ch);
                    out.push_str(parts[i + 1]);
                    i += 2;
                    continue;
                }
            }
            out.push('$');
            out.push_str(inner);
            i += 1;
        }
        out
    }

    pub fn insert_table(&mut self, rows: usize, cols: usize) {
        let cid = self.lib.new_id();
        let heights = self.heights.clone();
        if let Some(page) = self.cur_page_mut() {
            let y = page.items.iter().map(|c| c.y + heights.get(&c.id).copied().unwrap_or(30.0)).fold(140.0f32, f32::max) + 20.0;
            page.items.push(Container {
                id: cid,
                x: 48.0,
                y,
                w: 120.0 * cols as f32,
                body: Body::Table { cells: vec![vec![String::new(); cols]; rows], widths: vec![120.0; cols], borders: true, style: TableStyle { header: false, cells: vec![], spans: vec![], cond: vec![], rich: vec![] } },
            });
            self.selected = Some(cid);
        }
    }

    pub fn insert_image(&mut self) {
        if self.web {
            self.web_cmd = Some(crate::commands::Cmd::InsertImage);
        }
        if let Some(path) = crate::fd::FileDialog::new().add_filter("Bilder", &["png", "jpg", "jpeg"]).pick_file() {
            self.insert_file(&path);
        }
    }

    pub fn attach_file(&mut self) {
        if self.web {
            self.web_cmd = Some(crate::commands::Cmd::InsertFile);
        }
        for path in crate::fd::FileDialog::new().pick_files().unwrap_or_default() {
            self.insert_file(&path);
        }
    }

    pub fn table_op(&mut self, op: &str) {
        let sel = self.cell_sel;
        let Some((cid, r, c)) = self.cur_table() else {
            self.status = "Klicke zuerst in eine Tabellenzelle".into();
            return;
        };
        let Some(page) = self.cur_page_mut() else { return };
        let Some(cont) = page.items.iter_mut().find(|x| x.id == cid) else { return };
        let mut width = None;
        let mut note: Option<&str> = None;
        let mut to = (r, c);
        if let Body::Table { cells, widths, borders, style } = &mut cont.body {
            let cols = widths.len();
            style.fit(cells.len(), cols);
            match op {
                "merge" => {
                    if !style.merge_right(cells, r, c) {
                        note = Some("Rechts davon gibt es keine Zelle zum Verbinden");
                    }
                }
                "split" => {
                    if !style.split(r, c) {
                        note = Some("Diese Zelle ist nicht verbunden");
                    }
                }
                "row_above" | "row_below" => {
                    let at = if op == "row_above" { r } else { r + 1 };
                    for s in style.spans.iter_mut().filter(|s| s.0 >= at) {
                        s.0 += 1;
                    }
                    cells.insert(at, vec![String::new(); cols]);
                    let look = if style.header && r == 0 { vec![CellStyle::default(); cols] } else { style.cells[r].clone() };
                    style.cells.insert(at, look);
                }
                "col_left" | "col_right" => {
                    style.spans.clear();
                    style.cond.clear();
                    let at = if op == "col_left" { c } else { c + 1 };
                    for row in cells.iter_mut() {
                        row.insert(at, String::new());
                    }
                    for row in style.cells.iter_mut() {
                        let look = row[c];
                        row.insert(at, look);
                    }
                    widths.insert(at, 120.0);
                }
                "del_row" if cells.len() > 1 => {
                    style.spans.retain(|s| s.0 != r);
                    style.spans.iter_mut().filter(|s| s.0 > r).for_each(|s| s.0 -= 1);
                    cells.remove(r);
                    style.cells.remove(r);
                }
                "del_col" if cols > 1 => {
                    style.spans.clear();
                    style.cond.clear();
                    for row in cells.iter_mut() {
                        row.remove(c);
                    }
                    style.cells.iter_mut().for_each(|row| {
                        row.remove(c);
                    });
                    widths.remove(c);
                }
                "row_up" if r > 0 => {
                    style.spans.iter_mut().for_each(|s| if s.0 == r { s.0 = r - 1 } else if s.0 == r - 1 { s.0 = r });
                    cells.swap(r, r - 1);
                    style.cells.swap(r, r - 1);
                    to = (r - 1, c);
                }
                "row_down" if r + 1 < cells.len() => {
                    style.spans.iter_mut().for_each(|s| if s.0 == r { s.0 = r + 1 } else if s.0 == r + 1 { s.0 = r });
                    cells.swap(r, r + 1);
                    style.cells.swap(r, r + 1);
                    to = (r + 1, c);
                }
                "move_left" | "move_right" if (op == "move_left" && c > 0) || (op == "move_right" && c + 1 < cols) => {
                    let d = if op == "move_left" { c - 1 } else { c + 1 };
                    style.cond.clear();
                    style.spans.clear();
                    cells.iter_mut().for_each(|row| row.swap(c, d));
                    style.cells.iter_mut().for_each(|row| row.swap(c, d));
                    widths.swap(c, d);
                    to = (r, d);
                }
                "sort_up" | "sort_down" => {
                    style.spans.clear();
                    crate::extras::sort_rows(cells, style, c, op == "sort_down");
                }
                o if o.starts_with("cond_") => {
                    let kind: u8 = o[5..].parse().unwrap_or(0);
                    style.cond.retain(|x| x.0 != c);
                    if kind > 0 {
                        style.cond.push((c, kind));
                    }
                    note = Some(if kind > 0 { "Farben für diese Spalte gesetzt" } else { "Farben dieser Spalte entfernt" });
                }
                "transpose" if !cells.is_empty() && cols > 0 => {
                    let flipped = crate::extras::transpose(cells);
                    let avg = widths.iter().sum::<f32>() / cols as f32;
                    *widths = vec![avg.max(60.0); flipped.len()];
                    *cells = flipped;
                    *style = TableStyle { header: false, cells: vec![], spans: vec![], cond: vec![], rich: vec![] };
                    to = (0, 0);
                    note = Some("Zeilen und Spalten getauscht (Formeln mit Zellbezügen prüfen)");
                }
                "clean" => {
                    let n = crate::extras::clean_cells(cells);
                    note = Some(if n > 0 { "Zellen bereinigt" } else { "Alle Zellen waren schon sauber" });
                }
                "dedupe" => {
                    let n = crate::extras::dedupe_rows(cells, style);
                    note = Some(if n > 0 { "Doppelte Zeilen entfernt" } else { "Keine doppelten Zeilen gefunden" });
                }
                "drop_empty" => {
                    let n = crate::extras::drop_empty_rows(cells, style);
                    note = Some(if n > 0 { "Leere Zeilen entfernt" } else { "Keine leeren Zeilen gefunden" });
                    to = (r.min(cells.len() - 1), c);
                }
                "equal_cols" => {
                    let w = widths.iter().sum::<f32>() / cols.max(1) as f32;
                    widths.iter_mut().for_each(|x| *x = w);
                    note = Some("Spalten gleich breit");
                }
                "sum_row" => {
                    // A last row that adds up every column that holds numbers.
                    let first = style.header as usize;
                    let last = cells.len();
                    let letter = |i: usize| (b'A' + i as u8) as char;
                    if last > first && cols <= 26 {
                        let row: Vec<String> = (0..cols)
                            .map(|k| {
                                let nums = (first..last).filter(|i| crate::sheet::number(&cells[*i][k]).is_some()).count();
                                if nums * 2 >= last - first && nums > 0 { format!("=SUMME({0}{1}:{0}{2})", letter(k), first + 1, last) } else { String::new() }
                            })
                            .collect();
                        if row.iter().any(|x| !x.is_empty()) {
                            let mut row = row;
                            if row[0].is_empty() {
                                row[0] = "Summe".into();
                            }
                            cells.push(row);
                            style.fit(cells.len(), cols);
                            note = Some("Summenzeile angehängt");
                        } else {
                            note = Some("In dieser Tabelle stehen keine Zahlen zum Addieren");
                        }
                    }
                }
                "header" => style.header = !style.header,
                "fill_down" | "fill_right" => {
                    // Copies the first row (column) of the selection over the rest, formulas move their references.
                    let (r0, c0, r1, c1) = sel.filter(|s| s.0 == cid).map_or((r, c, r, c), |s| (s.1, s.2, s.3, s.4));
                    let (r1, c1) = if sel.is_none() { if op == "fill_down" { (r + 1, c) } else { (r, c + 1) } } else { (r1, c1) };
                    let (r1, c1) = (r1.min(cells.len() - 1), c1.min(cols - 1));
                    let down = op == "fill_down";
                    let mut n = 0;
                    for rr in r0..=r1 {
                        for cc in c0..=c1 {
                            if (down && rr == r0) || (!down && cc == c0) {
                                continue;
                            }
                            let (sr, sc) = if down { (r0, cc) } else { (rr, c0) };
                            let src = cells[sr][sc].clone();
                            cells[rr][cc] = if src.starts_with('=') { crate::sheet::shift_formula(&src, rr as isize - sr as isize, cc as isize - sc as isize) } else { src };
                            n += 1;
                        }
                    }
                    note = Some(if n > 0 { "Ausgefüllt" } else { "Markiere zuerst mehrere Zellen" });
                }
                o if o.starts_with("numfmt_") => {
                    let f: u8 = o[7..].parse().unwrap_or(0);
                    style.fit(cells.len(), cols);
                    let (r0, c0, r1, c1) = sel.filter(|s| s.0 == cid).map_or((r, c, r, c), |s| (s.1, s.2, s.3, s.4));
                    for rr in r0..=r1.min(cells.len() - 1) {
                        for cc in c0..=c1.min(cols - 1) {
                            style.cells[rr][cc].numfmt = f;
                        }
                    }
                }
                "left" => style.cells[r][c].align = Align::Left,
                "center" => style.cells[r][c].align = Align::Center,
                "right" => style.cells[r][c].align = Align::Right,
                "borders" => *borders = !*borders,
                _ => {}
            }
            width = Some(widths.iter().sum::<f32>());
        }
        if let Some(w) = width {
            cont.w = w;
        }
        if let Some(n) = note {
            self.status = n.into();
        }
        self.focused_cell = None;
        self.last_cell = Some((cid, to.0, to.1));
        self.last_cell = self.cur_table();
        self.want_cell = self.last_cell;
    }

    pub fn table_shade(&mut self, color: Option<Rgb>, whole_row: bool) {
        let Some((cid, r, c)) = self.cur_table() else { return };
        if let Some(Body::Table { cells, widths, style, .. }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|x| x.id == cid)).map(|x| &mut x.body) {
            style.fit(cells.len(), widths.len());
            for (i, s) in style.cells[r].iter_mut().enumerate() {
                if whole_row || i == c {
                    s.shade = color;
                }
            }
        }
    }

    /// Paints the copied format onto the text selected with the mouse.
    fn paint_format(&mut self, ctx: &egui::Context) {
        let Some((f, st)) = self.painter else { return };
        if !ctx.input(|i| i.pointer.any_released()) {
            return;
        }
        if format_painter_armed(ctx) {
            return;
        }
        let Some((cid, pi)) = self.focus else { return };
        let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
        let (a, b) = self.selection(ctx, cid, pi, len);
        if a == b {
            return;
        }
        self.apply_char(ctx, CharOp::All(f));
        if b - a == len {
            self.with_para(cid, pi, |p| p.style = st);
        }
        self.painter = None;
    }

    // ------------------------------------------------------------ undo

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || !self.moves.is_empty()
    }

    pub fn undo(&mut self) {
        let cur = self.cur_page().cloned();
        let entry = cur.as_ref().and_then(|c| self.undo.iter().rposition(|p| p.id == c.id));
        // Zuletzt Geschehenes zuerst: erst neuere Textänderungen, dann das Verschieben oder Löschen.
        if let Some(m) = self.moves.last() {
            if entry.is_none() || self.edits <= m.seq {
                self.undo_move();
                return;
            }
        }
        let Some(cur) = cur else { return };
        if let Some(i) = entry {
            self.edits = self.edits.saturating_sub(1);
            let prev = self.undo.remove(i);
            self.redo.push(cur);
            if let Some(p) = self.cur_page_mut() {
                *p = Page { favorite: p.favorite, ..prev };
            }
            self.last_change = 0.0;
            self.reset_focus();
        }
    }

    pub fn redo(&mut self) {
        let Some(cur) = self.cur_page().cloned() else { return };
        if let Some(i) = self.redo.iter().rposition(|p| p.id == cur.id) {
            let next = self.redo.remove(i);
            self.undo.push(cur);
            self.edits += 1;
            if let Some(p) = self.cur_page_mut() {
                *p = Page { favorite: p.favorite, ..next };
            }
            self.last_change = 0.0;
            self.reset_focus();
        }
    }

    // ------------------------------------------------------------ saving

    pub fn autosave(&mut self, now: f64, force: bool) {
        if self.no_save || self.read_only || (!force && now - self.last_save < 2.0) {
            return;
        }
        self.last_save = now;
        let _ = std::fs::create_dir_all(&self.data_dir);
        // An app that runs for days still makes one backup per day.
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        if day != self.backup_day {
            self.backup_day = day;
            let copy = crate::store::sealed_copy(&self.lib, &self.keys);
            let (dir, keep) = (self.data_dir.clone(), self.lib.settings.backup_days);
            crate::safety::spawn_guarded(move || {
                crate::extras::daily_backup(&dir, &copy, keep);
                crate::bulk::weekly_zip(&dir, &copy);
            });
        }
        let saved = self.store.save(&self.data_dir, &self.lib, &self.keys);
        let conflicts = self.store.take_conflicts();
        let adopted = self.adopt_conflict_pages(now);
        if !conflicts.is_empty() {
            self.status = format!(
                "{}{} (Ein Sync-Dienst oder ein zweiter Rechner schreibt in denselben Ordner.)",
                if adopted > 0 { format!("{adopted} Seite(n) mit „(Konflikt …)“ im Titel hinzugefügt. ") } else { String::new() },
                conflicts.join(" ")
            );
        }
        self.save_failed = saved.is_err();
        if let Err(e) = saved {
            self.status = format!("Speichern fehlgeschlagen: {e}");
            self.save_fail_count += 1;
            if self.save_failed_since.is_none() {
                self.save_failed_since = Some(chrono::Local::now().format("%H:%M").to_string());
            }
            // After three failures a copy goes to a place that is not the data folder.
            if self.save_fail_count == 3 {
                self.rescue_elsewhere();
            }
        } else {
            self.save_fail_count = 0;
            self.save_failed_since = None;
        }
        self.save_versions();
    }

    /// The version of a page that another computer wrote is added right after the page, titled
    /// „… (Konflikt hh:mm)“; nothing is lost and the user decides which to keep.
    pub fn adopt_conflict_pages(&mut self, now: f64) -> usize {
        let mut n = 0;
        let stamp = chrono::Local::now().format("%H:%M").to_string();
        for (id, mut page) in self.store.take_conflict_pages() {
            let Some((nb, s, p)) = self.lib.find_page(id) else { continue };
            page.id = self.lib.new_id();
            self.lib.fresh_note_ids(&mut page);
            page.level = self.lib.notebooks[nb].sections[s].pages[p].level;
            page.title = format!("{} (Konflikt {stamp})", if page.title.is_empty() { "Ohne Titel" } else { page.title.as_str() });
            self.lib.notebooks[nb].sections[s].pages.insert(p + 1, page);
            n += 1;
        }
        if n > 0 {
            self.last_change = now;
        }
        n
    }

    /// Sperrt geschützte Abschnitte nach Untätigkeit oder Ruhezustand, bevor wieder etwas gezeigt wird.
    fn auto_lock(&mut self, ctx: &egui::Context) {
        let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
        let input = ctx.input(|i| !i.raw.events.is_empty());
        let minutes = self.lib.settings.lock_minutes;
        let due = self.idle.due(wall, self.started.elapsed().as_secs_f64(), input, (minutes > 0).then(|| minutes as f64 * 60.0));
        if self.unlocked.is_empty() {
            return;
        }
        // Eine laufende Aufnahme wird nicht abgebrochen.
        if due && self.recording.is_none() {
            self.lock_all();
            self.status = "Geschützte Abschnitte wurden automatisch gesperrt".into();
        }
        // Auch ohne Eingaben regelmäßig nachsehen.
        ctx.request_repaint_after(std::time::Duration::from_secs(5));
    }

    // ------------------------------------------------------------ shortcuts

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let k = |m: Modifiers, key: Key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, key)));
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let cmd_alt = Modifiers::COMMAND | Modifiers::ALT;
        let alt_shift = Modifiers::ALT | Modifiers::SHIFT;
        // macOS standard shortcuts: ⌃⌘S toggles the sidebar, ⇧⌘Z redoes, ⌃⌘F full page.
        // Auf Windows und Linux ist COMMAND dieselbe Taste wie Strg. ⌃⌘ wäre dort nur Strg und würde
        // Strg+S, Strg+F und Strg+1–9 schlucken; deshalb nehmen dort Strg+Umschalt.
        let ctrl_cmd = if cfg!(target_os = "macos") { Modifiers::COMMAND | Modifiers::CTRL } else { Modifiers::COMMAND | Modifiers::SHIFT };
        if k(ctrl_cmd, Key::S) {
            self.nav_hidden = !self.nav_hidden;
        }
        if k(ctrl_cmd, Key::F) {
            self.full_page = !self.full_page;
        }
        if k(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) {
            self.redo();
        }

        // ⌃⌘1–9: eigene Formatvorlagen.
        let digits = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        for (i, key) in digits.into_iter().enumerate().take(self.lib.settings.styles.len()) {
            if k(ctrl_cmd, key) {
                self.apply_style(ctx, i);
            }
        }

        // Most specific combinations first.
        let heads = [
            (Key::Num1, ParaStyle::H1),
            (Key::Num2, ParaStyle::H2),
            (Key::Num3, ParaStyle::H3),
            (Key::Num4, ParaStyle::H4),
            (Key::Num5, ParaStyle::H5),
            (Key::Num6, ParaStyle::H6),
        ];
        for (key, st) in heads {
            if k(cmd_alt, key) {
                self.apply_para(move |p| p.style = st);
            }
        }
        if k(cmd_alt, Key::H) {
            let h = self.last_highlight;
            self.apply_char(ctx, CharOp::Highlight(Some(h)));
        }
        if k(cmd_shift, Key::N) {
            self.apply_para(|p| {
                p.style = ParaStyle::Normal;
                p.fmt.iter_mut().for_each(|f| *f = CharFmt::default());
            });
        }
        if k(cmd_shift, Key::Equals) || k(cmd_shift, Key::Plus) {
            self.apply_char(ctx, CharOp::Sup);
        }
        if k(alt_shift, Key::D) {
            self.insert_text(ctx, &date_text(now_secs()));
        }
        if k(alt_shift, Key::T) {
            self.insert_text(ctx, &time_text(now_secs()));
        }
        if k(alt_shift, Key::F) {
            let t = now_secs();
            self.insert_text(ctx, &format!("{} {}", date_text(t), time_text(t)));
        }
        // ⌥⌘M as well: on a German keyboard = needs the shift key, so ⌥= is no shortcut there.
        if k(Modifiers::ALT, Key::Equals) || k(cmd_alt, Key::M) {
            self.insert_formula(ctx);
        }
        // Mit ⇧ zuerst: die Prüfung ohne ⇧ würde es mit schlucken.
        if k(cmd_shift, Key::G) {
            self.step_hit(ctx, true);
        }
        if k(cmd, Key::G) {
            self.step_hit(ctx, false);
        }
        if k(cmd_shift, Key::P) {
            self.palette = Some(crate::palette::Palette::new(crate::palette::Kind::Commands));
        }
        if k(cmd, Key::O) {
            self.palette = Some(crate::palette::Palette::new(crate::palette::Kind::Pages));
        }
        if k(cmd, Key::OpenBracket) {
            self.navigate(true);
        }
        if k(cmd, Key::CloseBracket) {
            self.navigate(false);
        }
        if k(cmd, Key::N) {
            self.add_page(0, "");
        }
        if k(cmd_shift, Key::T) {
            self.open_today();
        }
        if k(cmd, Key::T) {
            self.add_section();
        }
        if k(cmd, Key::E) || k(cmd, Key::F) {
            self.focus_search = true;
            self.right = RightPanel::Search;
        }
        if k(cmd, Key::K) {
            self.pending_cmd = Some(crate::commands::Cmd::Link);
        }
        if k(cmd, Key::B) {
            self.apply_char(ctx, CharOp::Bold);
        }
        if k(cmd, Key::I) {
            self.apply_char(ctx, CharOp::Italic);
        }
        if k(cmd, Key::U) {
            self.apply_char(ctx, CharOp::Underline);
        }
        if k(cmd, Key::Minus) {
            self.apply_char(ctx, CharOp::Strike);
        }
        if k(cmd, Key::Equals) {
            self.apply_char(ctx, CharOp::Sub);
        }
        if k(cmd, Key::Period) {
            self.set_list(ListKind::Bullet);
        }
        if k(cmd, Key::Slash) {
            self.set_list(ListKind::Number);
        }
        if k(cmd, Key::L) {
            self.apply_para(|p| p.align = Align::Left);
        }
        if k(cmd, Key::R) {
            self.apply_para(|p| p.align = Align::Right);
        }
        let nums = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        for (i, key) in nums.iter().enumerate() {
            if k(cmd, *key) {
                self.toggle_tag(i);
            }
        }
        if k(cmd, Key::Num0) {
            self.apply_para(|p| p.tags.clear());
        }
        let alt_shift = Modifiers { alt: true, shift: true, ..Modifiers::NONE };
        if k(alt_shift, Key::ArrowUp) {
            self.move_para(-1);
        }
        if k(alt_shift, Key::ArrowDown) {
            self.move_para(1);
        }
        if k(cmd, Key::Z) {
            self.undo();
        }
        if k(cmd, Key::Y) {
            self.redo();
        }
        if k(Modifiers::NONE, Key::F11) {
            self.full_page = !self.full_page;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        if !typing && !self.presenting && ctx.input(|i| i.key_pressed(Key::Space) && !i.modifiers.any()) {
            if let Some(id) = self.selected.filter(|id| self.cur_page().is_some_and(|p| p.items.iter().any(|c| c.id == *id && matches!(c.body, Body::File { .. })))) {
                self.run(ctx, crate::commands::Cmd::QuickLook(id));
            }
        }
        if self.presenting && !typing {
            let next = ctx.input(|i| i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::PageDown) || i.key_pressed(Key::Space));
            let prev = ctx.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::PageUp));
            if next || prev {
                let (n, s, p) = (self.nb, self.sec, self.page);
                let count = self.cur_section().map_or(0, |s| s.pages.len());
                if next && p + 1 < count {
                    self.go(n, s, p + 1);
                } else if prev && p > 0 {
                    self.go(n, s, p - 1);
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.run(ctx, crate::commands::Cmd::Present);
            }
        }
        // Escape wird nur gelesen, nicht verbraucht: Befehlspalette, Bildansicht und Dialoge brauchen es auch.
        // Die Suche verliert beim selben Tastendruck den Fokus, deshalb gilt sie hier schon als verlassen.
        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.palette.is_none() && self.viewer.is_none() && self.math.is_none() && self.completion.as_ref().map_or(true, |c| c.dismissed) {
            if self.right != RightPanel::None {
                self.right = RightPanel::None;
            } else if !typing {
                self.tool = Tool::Type;
                self.selected = None;
                self.sel_strokes.clear();
            }
        }
        self.stamp_recording();
        // Two fingers wiped far to the side: back / forward (only if switched on in the settings).
        if self.lib.settings.swipe_nav {
            let (dx, dy, now) = ctx.input(|i| (i.raw_scroll_delta.x, i.raw_scroll_delta.y, i.time));
            if dx != 0.0 || dy != 0.0 {
                if now - self.swipe.1 > 0.35 {
                    self.swipe = (0.0, now, false);
                }
                if dx.abs() > dy.abs() * 2.0 {
                    self.swipe.0 += dx;
                } else {
                    self.swipe.0 = 0.0;
                }
                self.swipe.1 = now;
                if !self.swipe.2 && self.swipe.0.abs() > 240.0 {
                    self.swipe.2 = true;
                    self.pending_cmd = Some(if self.swipe.0 > 0.0 { crate::commands::Cmd::Back } else { crate::commands::Cmd::Forward });
                }
            }
        }
        // Ctrl + mouse wheel zooms the page.
        let zd = ctx.input(|i| i.zoom_delta());
        if !std::mem::take(&mut self.over_graph) && zd != 1.0 {
            let old = self.zoom;
            self.zoom = (self.zoom * zd).clamp(0.25, 4.0);
            // Keep the spot under the pointer in place while zooming.
            if let Some(m) = ctx.input(|i| i.pointer.hover_pos()) {
                self.zoom_anchor = Some((self.zoom / old, m));
            }
        }
    }
}

fn is_on(f: &CharFmt, op: CharOp) -> bool {
    match op {
        CharOp::Bold => f.bold,
        CharOp::Italic => f.italic,
        CharOp::Underline => f.underline,
        CharOp::Strike => f.strike,
        CharOp::Sub => f.sub,
        CharOp::Sup => f.sup,
        _ => false,
    }
}

fn mutate(f: &mut CharFmt, op: CharOp, all_on: bool, style: ParaStyle) {
    match op {
        CharOp::Bold => f.bold = !all_on,
        CharOp::Italic => f.italic = !all_on,
        CharOp::Underline => f.underline = !all_on,
        CharOp::Strike => f.strike = !all_on,
        CharOp::Sub => {
            f.sub = !all_on;
            f.sup = false;
        }
        CharOp::Sup => {
            f.sup = !all_on;
            f.sub = false;
        }
        CharOp::Color(c) => f.color = c,
        CharOp::Highlight(h) => f.highlight = h,
        CharOp::Size(s) => f.size = Some(s),
        CharOp::Font(i) => {
            f.font = i;
            f.mono = false;
        }
        CharOp::All(g) => *f = CharFmt { link: f.link, ..g },
        CharOp::Grow(up) => {
            let cur = f.size.unwrap_or(style.props().size_pt);
            let sizes = style::FONT_SIZES;
            let next = if up {
                sizes.iter().copied().find(|s| *s > cur + 0.01).unwrap_or(cur + 2.0)
            } else {
                sizes.iter().rev().copied().find(|s| *s < cur - 0.01).unwrap_or((cur - 1.0).max(6.0))
            };
            f.size = Some(next);
        }
        CharOp::Clear => *f = CharFmt::default(),
    }
}

pub const WEEKDAYS: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
const MONTHS: [&str; 12] = [
    "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember",
];

/// Reads the library, moving an old single-file one to the per-page layout. Returns the library, its
/// store, whether writing is forbidden, and a message for the status bar.
fn open_library(dir: &std::path::Path) -> (Library, crate::store::Store, bool, Option<String>) {
    use crate::store::{self, Store};
    let days = |l: &Library| l.settings.backup_days;
    crate::lock::wipe_open_files(dir);
    crate::store::clean_tmp(dir);
    if store::exists(dir) {
        return match Store::load(dir) {
            Ok(Some((lib, st, broken))) => {
                // Tages- und Wochensicherung laufen im Hintergrund, damit der Start nicht auf sie wartet.
                {
                    let (dir, lib, keep) = (dir.to_path_buf(), lib.clone(), days(&lib));
                    crate::safety::spawn_guarded(move || {
                        crate::extras::daily_backup(&dir, &lib, keep);
                        crate::bulk::weekly_zip(&dir, &lib);
                    });
                }
                if !lib.settings.git_notebooks.is_empty() {
                    // Beim Start festhalten, was das letzte Mal übrig blieb; Fehler zeigt „Jetzt festhalten“.
                    let (dir, lib) = (dir.to_path_buf(), lib.clone());
                    crate::safety::spawn_guarded(move || {
                        crate::gitsync::commit_all(&dir, &lib, &Default::default(), &format!("Stand vom {}", chrono::Local::now().format("%d.%m.%Y %H:%M")));
                    });
                }
                let broken_note = (broken > 0).then(|| format!("{broken} Seite(n) ließen sich nicht lesen; die Dateien bleiben unangetastet (Kopie in seiten/.defekt)."));
                let note = match (st.notice.clone(), broken_note) {
                    (Some(a), Some(b)) => Some(format!("{a} {b}")),
                    (a, b) => a.or(b),
                };
                (lib, st, false, note)
            }
            _ => (Library::sample(), Store::default(), true, Some("Die Bibliothek ist nicht lesbar. Es wird nichts gespeichert.".into())),
        };
    }
    let single = dir.join("library.json");
    if !single.exists() {
        return (Library::sample(), Store::default(), false, None);
    }
    let read = std::fs::read_to_string(&single).ok().and_then(|s| serde_json::from_str::<Library>(&s).ok());
    match read.filter(|l| !l.notebooks.is_empty()) {
        Some(lib) => {
            crate::extras::daily_backup(dir, &lib, days(&lib));
            match store::migrate(dir, &lib) {
                Ok(st) => (lib, st, false, Some("Die Notizen werden jetzt Seite für Seite gespeichert.".into())),
                Err(e) => (lib, Store::default(), true, Some(format!("Umstellung fehlgeschlagen, es wird nichts gespeichert: {e}"))),
            }
        }
        None => {
            let copy = dir.join(format!("library-unlesbar-{}.json", now_secs()));
            let kept = std::fs::copy(&single, copy).is_ok();
            (Library::sample(), Store::default(), !kept, Some("library.json war nicht lesbar; eine Kopie wurde aufgehoben.".into()))
        }
    }
}

/// „KW 51 · 2026“ nach ISO 8601: Das Jahr ist das der Woche, nicht immer das des Tages.
pub fn week_title(day: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    let w = day.iso_week();
    format!("KW {:02} · {}", w.week(), w.year())
}

pub fn date_text(t: i64) -> String {
    use chrono::{Datelike, TimeZone};
    match chrono::Local.timestamp_opt(t, 0).single() {
        Some(d) => format!(
            "{}, {}. {} {}",
            WEEKDAYS[d.weekday().num_days_from_monday() as usize],
            d.day(),
            MONTHS[d.month0() as usize],
            d.year()
        ),
        None => String::new(),
    }
}

pub fn short_date(t: i64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(t, 0).single().map(|d| d.format("%d.%m.%Y").to_string()).unwrap_or_default()
}

pub fn time_text(t: i64) -> String {
    use chrono::TimeZone;
    chrono::Local.timestamp_opt(t, 0).single().map(|d| d.format("%H:%M").to_string()).unwrap_or_default()
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        crate::mac::tab_redirect(ctx, input);
        input.events.append(&mut self.inject);
        if self.screenshot.is_some() {
            // Screenshots must not depend on where the real mouse happens to be.
            input.events.retain(|e| matches!(e, egui::Event::Screenshot { .. }));
            input.focused = true;
            if self.frame > 30 && self.frame % 4 == 0 {
                if let Some(step) = self.script.pop_front() {
                    // `do:newpage` and friends run a menu command.
                    if let Some(c) = step.strip_prefix("do:") {
                        self.script_command = Some(c.to_string());
                    }
                    input.events.extend(script_events(&step));
                    if self.script.is_empty() {
                        self.frame = self.frame.max(90);
                    }
                }
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        crate::mac::pal().window.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Tab (or arrows in menus) turns the focus ring on, a click turns it off again.
        let (tab, click) = ctx.input(|i| {
            (
                i.events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::Tab, pressed: true, .. })),
                i.events.iter().any(|e| matches!(e, egui::Event::PointerButton { pressed: true, .. })),
            )
        });
        if tab || click {
            // Not inside ctx.input(…): the context is locked there and writing data would wait for itself forever.
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("kbd_nav"), tab && !click));
        }
        // Stürzt ein Bild ab, wird vorher noch eine Kopie des Stands geschrieben.
        crate::web::pump(self);
        let shown = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.show_frame(ctx, Some(frame))));
        crate::web::after_host(self);
        if let Err(panic) = shown {
            self.rescue_copy();
            std::panic::resume_unwind(panic);
        }
    }
}

impl App {
    /// Extra windows of the same program (like several windows of one browser), each showing a page that can be edited there.
    fn page_windows(&mut self, ctx: &egui::Context) {
        let mut closed = vec![];
        for id in self.windows.clone() {
            let Some((n, s, p)) = self.lib.find_page(id) else { closed.push(id); continue };
            let page = &self.lib.notebooks[n].sections[s].pages[p];
            let title = if page.title.is_empty() { "Ohne Titel".to_string() } else { page.title.clone() };
            let vid = egui::ViewportId::from_hash_of(("seite", id));
            let builder = egui::ViewportBuilder::default().with_title(title).with_inner_size([700.0, 760.0]);
            ctx.show_viewport_immediate(vid, builder, |ctx, _| {
                // The page is drawn by the same code as in the main window, with the position of the page swapped in.
                let saved = (self.nb, self.sec, self.page);
                (self.nb, self.sec, self.page) = (n, s, p);
                egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
                    crate::canvas::page_area(self, ui);
                });
                (self.nb, self.sec, self.page) = saved;
                // A click in this window makes its page the one that the ribbon and the menus work on.
                if ctx.input(|i| i.pointer.primary_pressed()) && self.cur_page().map_or(false, |c| c.id != id) {
                    self.go_later = Some(id);
                }
                if ctx.input(|i| i.viewport().close_requested()) {
                    closed.push(id);
                }
            });
        }
        self.windows.retain(|w| !closed.contains(w));
    }

    /// Ein Bild für einen Web-Client (ohne Fenster).
    pub fn update_web(&mut self, ctx: &egui::Context) {
        self.web_cmd = None;
        self.show_frame(ctx, None);
    }

    fn show_frame(&mut self, ctx: &egui::Context, _frame: Option<&mut eframe::Frame>) {
        self.page_windows(ctx);
        let (note, restart) = self.updater.poll();
        if let Some(n) = note {
            self.status = n;
        }
        if restart {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        #[cfg(target_os = "macos")]
        if let Some(f) = _frame.as_deref() {
            crate::mac::place_traffic_lights(f, 20.0, crate::panels::TOOLBAR_H as f64 / 2.0);
        }
        #[cfg(target_os = "macos")]
        if let (false, false, Some(f)) = (self.no_save, self.window_placed, _frame.as_deref()) {
            self.window_placed = true;
            crate::mac::remember_window_frame(f);
        }
        let now = ctx.input(|i| i.time);
        self.frame += 1;
        if self.frame == 60 {
            // The first seconds drew fine: the start is not stuck on its page.
            let _ = std::fs::remove_file(self.data_dir.join("start-seite"));
        }
        // Pictures are loaded again when a page needs them; browsing through many pages must not pile them up.
        if self.textures.len() > 80 {
            self.textures.clear();
            self.failed_posters.clear();
        }
        let busy = ctx.input(|i| i.events.iter().any(|e| !matches!(e, egui::Event::PointerMoved(_) | egui::Event::MouseWheel { .. } | egui::Event::PointerGone | egui::Event::WindowFocused(_))));
        if busy || self.pending_cmd.is_some() {
            self.scan_busy_until = self.frame + 3;
        }
        self.auto_lock(ctx);
        self.clamp_nav();
        richtext::set_search_mode(self.search_case, self.search_regex);
        richtext::set_line_spacing(self.lib.settings.line_spacing);
        self.prev_focus = self.focus.take();
        // Ein Klick ins Ribbon, in ein Menü oder einen Dialog darüber verwirft Caret und Markierung nicht.
        self.keep_focus_click = ctx.input(|i| i.pointer.any_pressed()) && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| {
            p.y < self.ribbon_rect.max.y || ctx.layer_id_at(p).is_some_and(|l| l.order != egui::Order::Background)
        });
        // The page and section lists claim ⌘C/⌘X/⌘V again when they are clicked.
        if ctx.input(|i| i.pointer.any_pressed()) {
            self.list_focus = Default::default();
        }
        // A selected page goes to the trash with backspace, as with the menu entry.
        if self.list_focus == crate::structure::ListFocus::Page
            && !self.read_only
            && ctx.memory(|m| m.focused().is_none())
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace) || i.consume_key(egui::Modifiers::NONE, egui::Key::Delete))
        {
            if let Some(id) = self.cur_page().map(|p| p.id) {
                self.pending_cmd = Some(crate::commands::Cmd::PageDelete(id));
            }
        }
        if self.focused_cell.is_some() {
            self.last_cell = self.focused_cell;
        }
        // Only notes and cells can hold formulas, not titles or the search field.
        crate::style::tick_fonts(ctx);
        if !crate::style::extra_matches(&self.lib.settings.extra_fonts) {
            crate::style::set_extra_fonts(ctx, &self.lib.settings.extra_fonts);
        }
        crate::style::set_default_font(self.lib.settings.default_font, self.lib.settings.default_size);
        crate::mathtex::set_custom(&self.lib.settings.formula_keys);
        if crate::lang::english() != self.lib.settings.english {
            crate::lang::set_english(self.lib.settings.english);
            self.menu_dirty = true;
        }
        crate::macos::web_end_frame();
        if self.menu_dirty && !self.no_save && self.frame > 2 {
            self.menu_dirty = false;
            self.install_menu_bar(ctx);
        }
        let takes_formulas = self.prev_focus.is_some() || self.focused_cell.is_some();
        self.focused_cell = None;
        crate::macos::draw_popup(ctx);
        self.run_menu_commands(ctx);
        if let Some(c) = self.pending_cmd.take() {
            self.run(ctx, c);
        }
        if let Some(png) = self.web_paste.take() {
            self.paste_image(ctx, &png);
        }
        if let Some(c) = self.script_command.take() {
            use crate::commands::Cmd;
            match c.as_str() {
                "prefs" => self.run(ctx, Cmd::Prefs),
                "linkgraph" => self.run(ctx, Cmd::LinkGraph),
                "english" => self.lib.settings.english = true,
                "bold" => self.run(ctx, Cmd::Bold),
                "underline" => self.run(ctx, Cmd::Underline),
                "ruler" => self.run(ctx, Cmd::Ruler),
                "compact" => {
                    self.lib.settings.compact_bar = true;
                    self.lib.settings.ribbon_folded = true;
                }
                "protractor" => self.run(ctx, Cmd::Protractor),
                "demoflow" => {
                    self.new_container_with(Paragraph::new("Start -> Prüfen\nPrüfen -> Fertig: ja\nPrüfen -> Überarbeiten: nein\nÜberarbeiten -> Prüfen"));
                    self.selected = self.cur_page().and_then(|p| p.items.last().map(|c| c.id));
                    self.flowchart();
                }
                "prefs2" => {
                    self.prefs_tab = 2;
                    self.run(ctx, Cmd::Prefs)
                }
                "prefs1" => {
                    self.prefs_tab = 1;
                    self.run(ctx, Cmd::Prefs)
                }
                "prefs3" => {
                    self.prefs_tab = 3;
                    self.run(ctx, Cmd::Prefs)
                }
                "guide" => self.run(ctx, Cmd::Guide),
                "graph" => self.run(ctx, Cmd::InsertGraph),
                "calendar" => self.right = RightPanel::Calendar,
                "links" => self.right = RightPanel::Links,
                "split" => {
                    let other = self.cur_section().and_then(|s| s.pages.iter().map(|p| p.id).find(|id| Some(*id) != self.cur_page().map(|p| p.id)));
                    self.split = other;
                }
                "pdf" => {
                    let out = std::env::var("NB_PDF").unwrap_or_default();
                    if let Some((img, bg)) = crate::render::page(self) {
                        if let Err(e) = crate::store::write_atomic(std::path::Path::new(&out), &crate::render::pdf(&img, bg)) {
                            self.status = format!("PDF nicht geschrieben: {e}");
                        }
                    }
                }
                _ => {
                    let sid = self.cur_section().map(|s| s.id).unwrap_or(0);
                    if let Some(pw) = c.strip_prefix("protect=") {
                        self.set_password(sid, pw);
                    }
                    if c == "favorite" {
                        if let Some(id) = self.cur_page().map(|p| p.id) {
                            self.toggle_favorite(id);
                        }
                    }
                    if c == "favorites" {
                        self.toggle_pane(RightPanel::Favorites);
                    }
                    if let Some(p) = c.strip_prefix("import-csv=") {
                        self.import_csv(std::path::Path::new(p));
                    }
                    if let Some(name) = c.strip_prefix("template=") {
                        if let Some(t) = crate::extras::TEMPLATES.iter().find(|t| t.name == name) {
                            self.add_from_template(t);
                        }
                    }
                    if let Some(q) = c.strip_prefix("search=") {
                        self.search = q.to_string();
                        self.right = RightPanel::Search;
                    }
                    if c == "next" {
                        self.step_hit(ctx, false);
                    }
                    if let Some(w) = c.strip_prefix("replace=") {
                        self.replacement = w.to_string();
                        self.replace_current(ctx);
                    }
                    if c == "palette" {
                        self.run(ctx, Cmd::Commands);
                    }
                    if c == "switch" {
                        self.run(ctx, Cmd::QuickSwitch);
                    }
                    if c == "help" {
                        self.run(ctx, Cmd::Help);
                    }
                    if c == "delete-page" {
                        if let Some((n, s, p)) = self.cur() {
                            self.delete_page(n, s, p);
                        }
                    }
                    if c == "undo" {
                        self.undo();
                    }
                    if c == "duplicate-section" {
                        self.duplicate_section(sid);
                    }
                    if c == "archive" {
                        let id = self.lib.notebooks[self.nb].id;
                        self.set_archived(id, true);
                    }
                    if let Some(p) = c.strip_prefix("import-md=") {
                        self.import_markdown_folder(std::path::Path::new(p));
                    }
                    if let Some(p) = c.strip_prefix("png=") {
                        self.write_png(std::path::Path::new(p));
                    }
                    if c == "tasks" {
                        self.toggle_pane(RightPanel::Tasks);
                    }
                    if c == "outline" {
                        self.toggle_pane(RightPanel::Outline);
                    }
                    if c == "lock" {
                        self.lock_section(sid);
                    }
                    if let Some(p) = c.strip_prefix("insert-pdf=") {
                        self.data_dir = std::env::temp_dir().join("notizbuch-test");
                        self.insert_pdf(std::path::Path::new(p));
                    }
                }
            }
        }
        self.shortcuts(ctx);
        self.take_recognized();
        self.index_ink(now);
        self.handle_opened();
        if let Some((cid, is_row, from, target)) = self.table_move.take() {
            self.move_table_line(cid, is_row, from, target);
        }
        if !self.no_save && self.status_on != self.lib.settings.menubar_icon {
            self.status_on = self.lib.settings.menubar_icon;
            crate::macos::set_status_item(self.status_on);
        }
        if now - self.dock_t > 5.0 {
            self.dock_t = now;
            let mut pages: Vec<(i64, u64, String)> = self.lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).map(|p| (p.modified, p.id, page_title(p))).collect();
            pages.sort_by(|a, b| b.0.cmp(&a.0));
            let recent: Vec<(String, crate::commands::Cmd)> = pages.into_iter().take(8).map(|(_, id, t)| (t, crate::commands::Cmd::OpenPage(id))).collect();
            crate::macos::set_dock_items(recent.iter().take(5).cloned().collect());
            crate::macos::set_status_recent(recent);
        }
        self.formula_tab(now);
        if self.math.is_none() && takes_formulas && ctx.memory(|m| m.focused().is_some()) {
            let pasted = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(t) if t.contains('$'))));
            // Cells copied from a spreadsheet become a table of their own.
            let table = self.focus.or(self.prev_focus).and(ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Paste(t) = e { Some(t.clone()) } else { None })));
            if table.is_some_and(|t| self.paste_table(&t)) {
                ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Paste(_))));
            }
            if pasted {
                let mut events = ctx.input_mut(|i| std::mem::take(&mut i.events));
                for e in &mut events {
                    if let egui::Event::Paste(t) = e {
                        *t = self.formulas_from_tex(t);
                    }
                }
                ctx.input_mut(|i| i.events = events);
            }
        }

        self.update_appearance(ctx);
        if self.right != RightPanel::None {
            self.right_shown = self.right;
        }

        crate::style::set_custom_tags(&self.lib.settings.custom_tags);
        // Nur bei einer Änderung wird die Seite kopiert, nicht in jedem Bild.
        let before = match self.cur_page() {
            Some(cur) => {
                if self.page_base.as_ref() != Some(cur) {
                    self.page_base = Some(cur.clone());
                }
                self.page_base.take()
            }
            None => {
                self.page_base = None;
                None
            }
        };

        // Window background behind the floating sidebar and inspector.
        let p = crate::mac::pal();
        ctx.layer_painter(egui::LayerId::background()).rect_filled(ctx.screen_rect(), 0.0, p.window);

        // Layout like a modern Mac app: full-height sidebar, unified toolbar to its right,
        // then the page list, the inspector and the page itself.
        if self.frame <= 2 && self.lib.settings.lib_lock.is_some() && self.lib_pw.is_none() {
            self.lib_gate = true;
        }
        if self.lib_gate {
            crate::panels::lib_gate(self, ctx);
            return;
        }
        self.enforce_lib_lock(false);
        crate::mac::tab_group(ctx, "side");
        if !crate::skin::classic() {
            crate::panels::notebook_panel(self, ctx);
        }
        crate::mac::tab_group(ctx, "inspector");
        crate::panels::right_panel(self, ctx);
        crate::mac::tab_group(ctx, "top");
        if crate::skin::classic() {
            // Klassischer Aufbau (Skin): eigene Titelzeile, Reiter, Menüband und dreigeteilte Navigation.
            #[cfg(not(target_os = "macos"))]
            if self.screenshot.is_none() {
                crate::panels::menu_bar(self, ctx);
            }
            crate::classic::chrome(self, ctx);
            self.sync_tabs();
            crate::panels::tab_strip(self, ctx);
            crate::mac::tab_group(ctx, "pages");
            crate::classic::nav(self, ctx);
            crate::mac::tab_group(ctx, "status");
            crate::classic::status_pill(self, ctx);
        } else {
            #[cfg(not(target_os = "macos"))]
            crate::panels::menu_bar(self, ctx);
            crate::panels::top_bar(self, ctx);
            crate::ribbon::ribbon(self, ctx);
            self.sync_tabs();
            crate::panels::tab_strip(self, ctx);
            crate::mac::tab_group(ctx, "pages");
            crate::panels::page_panel(self, ctx);
            crate::mac::tab_group(ctx, "status");
            crate::panels::status_bar(self, ctx);
        }
        crate::mac::tab_group(ctx, "canvas");
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            crate::canvas::panes(self, ui);
        });
        crate::mac::tab_group(ctx, "other");
        crate::panels::dialogs(self, ctx);
        crate::palette::show(self, ctx);
        if let Some(id) = self.go_later.take() {
            self.go_page_id(id);
        }
        crate::prefs::windows(self, ctx);
        crate::overview::graph_window(self, ctx);
        if let Some(id) = self.cur_page().map(|p| p.id) {
            self.lib.settings.last_page = id;
            self.history.visit(id);
        }

        self.paint_format(ctx);
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        for path in dropped {
            if crate::book::is_book(&path) {
                self.import_book_path(&path);
            } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
                self.insert_pdf(&path);
            } else {
                self.insert_file(&path);
            }
        }

        // Formulas leave the app as LaTeX.
        let copied = ctx.output(|o| o.copied_text.clone());
        if copied.chars().any(|c| obj_key(c).is_some()) {
            if let Some(p) = self.cur_page() {
                let t = resolve(&copied, &p.maths, |r| format!("${}$", crate::mathtex::to_tex(r)));
                self.copied_tex = t.clone();
                ctx.output_mut(|o| o.copied_text = t);
            }
        }

        if let Some(link) = self.open_link.take() {
            if let Some(id) = link.strip_prefix("eq:").and_then(|n| n.parse::<u64>().ok()) {
                if self.eq_nums.contains_key(&id) {
                    self.selected = Some(id);
                    self.reveal = Some(id);
                } else {
                    self.status = "Diese Formel ist nicht mehr nummeriert".into();
                }
            } else if let Some(name) = link.strip_prefix("page:").filter(|n| n.trim().to_lowercase().starts_with("abschnitt:")) {
                let want = name.trim()["abschnitt:".len()..].trim().to_lowercase();
                let hit = self.lib.notebooks.iter().enumerate().find_map(|(n, nb)| nb.sections.iter().position(|s| s.name.to_lowercase() == want).map(|s| (n, s)));
                match hit {
                    Some((n, s)) => self.go(n, s, 0),
                    None => self.status = format!("Kein Abschnitt namens „{}“ gefunden", name.trim()["abschnitt:".len()..].trim()),
                }
            } else if let Some(name) = link.strip_prefix("page:") {
                let hit = self.lib.notebooks.iter().enumerate().find_map(|(n, nb)| {
                    nb.sections.iter().enumerate().find_map(|(s, sec)| {
                        sec.pages.iter().position(|p| p.title.eq_ignore_ascii_case(name.trim())).map(|p| (n, s, p))
                    })
                });
                match hit {
                    Some((n, s, p)) => self.go(n, s, p),
                    None => self.status = format!("Keine Seite namens „{name}“ gefunden"),
                }
            } else {
                ctx.open_url(egui::OpenUrl::new_tab(link));
            }
        }

        // Undo history: one step per editing burst (pause of 1 s).
        let unchanged = matches!((&before, self.cur_page()), (Some(b), Some(cur)) if b == cur);
        if unchanged {
            self.page_base = before;
        } else if let (Some(b), Some(cur)) = (before, self.cur_page()) {
            if b.id == cur.id && *cur != b {
                self.keep_version(&b, false);
                if now - self.last_change > 1.0 {
                    self.undo.push(b);
                    self.edits += 1;
                    if self.undo.len() > 200 {
                        self.undo.remove(0);
                    }
                    self.redo.clear();
                }
                self.last_change = now;
                if let Some(p) = self.cur_page_mut() {
                    p.modified = now_secs();
                }
            }
        }

        let closing = ctx.input(|i| i.viewport().close_requested());
        if closing && self.recording.is_some() {
            self.toggle_recording();
        }
        self.autosave(now, closing);
        // Ohne weitere Eingaben käme kein Bild mehr und das Speichern bliebe aus.
        let input = ctx.input(|i| !i.raw.events.is_empty());
        if !self.no_save && !self.read_only && (input || self.last_change > self.last_save) {
            ctx.request_repaint_after(std::time::Duration::from_millis(2100));
        }
        if !self.no_save && !self.read_only {
            self.window.track(ctx, &self.data_dir, self.zoom, self.nav_hidden, closing);
        }
        crate::ink::viewer(self, ctx);
        if closing && self.save_failed && !self.no_save && !self.read_only {
            // Quitting now would lose what could not be written: a copy first, then ask.
            let copy = self.rescue_elsewhere();
            let leave = crate::fd::MessageDialog::new()
                .set_title("Nicht gespeichert")
                .set_description(format!(
                    "Das Speichern ist seit {} fehlgeschlagen. Der Stand liegt als Kopie in {}. Trotzdem beenden?",
                    self.save_failed_since.clone().unwrap_or_default(),
                    copy.map(|p| p.display().to_string()).unwrap_or_else(|| "(Kopie ebenfalls fehlgeschlagen)".into())
                ))
                .set_buttons(crate::fd::MessageButtons::OkCancel)
                .show();
            if !matches!(leave, crate::fd::MessageDialogResult::Ok) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                return;
            }
        }
        if closing {
            self.stop_speech();
            crate::macos::stop_playing();
            if !self.no_save {
                crate::lock::wipe_open_files(&self.data_dir);
            }
        }

        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            if self.frame >= 120 && self.script.is_empty() && !self.shot_requested {
                self.shot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            let shot = ctx.input(|i| {
                i.raw.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(img) = shot {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let [w, h] = img.size;
                let bytes: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                    let _ = buf.save(&path);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else if self.drawing.is_some() || self.want_focus.is_some() {
            ctx.request_repaint();
        }
    }
}

/// Ergebnis einer Auswertung über die ganze Bibliothek, das nur bei Änderungen neu berechnet wird.
pub struct ScanCache<T> {
    key: u64,
    at: f64,
    val: Option<std::rc::Rc<T>>,
}

impl<T> Default for ScanCache<T> {
    fn default() -> Self {
        ScanCache { key: 0, at: 0.0, val: None }
    }
}

impl<T> ScanCache<T> {
    /// Liefert den gemerkten Wert, solange Schlüssel gleich, die Ruhe gegeben und er höchstens eine Sekunde alt ist.
    pub fn get(&mut self, key: u64, now: f64, quiet: bool, f: impl FnOnce() -> T) -> std::rc::Rc<T> {
        if let Some(v) = self.val.as_ref().filter(|_| quiet && self.key == key && (0.0..1.0).contains(&(now - self.at))) {
            return v.clone();
        }
        let v = std::rc::Rc::new(f());
        self.val = Some(v.clone());
        self.key = key;
        self.at = now;
        v
    }
}

impl App {
    /// Kennzahl der Bibliothek für Zwischenspeicher: ändert sich bei Bearbeitung, Seitenwechsel, Entsperren und Suchoptionen.
    pub fn scan_key(&self, extra: &str, scope: Scope) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let (mut pages, mut modified) = (0usize, 0i64);
        for p in self.lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages) {
            pages += 1;
            modified = modified.wrapping_add(p.modified as i64);
        }
        (pages, modified, self.last_change.to_bits(), self.edits, self.unlocked.len(), self.nb, self.sec, self.page).hash(&mut h);
        (self.search_case, self.search_regex, scope as u8, extra).hash(&mut h);
        h.finish()
    }

    /// Wahr, wenn seit zwei Bildern keine Eingabe kam, die etwas geändert haben könnte.
    pub fn scan_quiet(&self) -> bool {
        self.frame >= self.scan_busy_until
    }
}

/// Searches the scope for pages whose text contains `query`.
pub fn search_hits(app: &App, query: &str, scope: Scope) -> Vec<(u64, String, String, String)> {
    let mut out = vec![];
    // Treffer mit Tippfehlern stehen hinter den genauen.
    let mut near = vec![];
    let (query, filter) = crate::find::split_query(query);
    let query = query.as_str();
    if query.trim().is_empty() && filter.is_empty() {
        return out;
    }
    for (ni, nb) in app.lib.notebooks.iter().enumerate() {
        if matches!(scope, Scope::Notebook | Scope::Section | Scope::Page) && ni != app.nb {
            continue;
        }
        for (si, s) in nb.sections.iter().enumerate() {
            if matches!(scope, Scope::Section | Scope::Page) && si != app.sec {
                continue;
            }
            if app.is_locked(s.id) {
                continue;
            }
            for (pi, p) in s.pages.iter().enumerate() {
                if scope == Scope::Page && pi != app.page {
                    continue;
                }
                if !filter.pass(p, &nb.name) {
                    continue;
                }
                let text = p.all_text();
                if query.trim().is_empty() {
                    // Nur Filter: alle passenden Seiten, mit dem Anfang des Textes.
                    out.push((p.id, page_title(p), format!("{} › {}", nb.name, s.name), text.chars().take(70).collect::<String>().replace('\n', " · ")));
                    continue;
                }
                let hits = richtext::find_ranges(&text, query);
                let exact = hits.first().map(|&(a, _)| a);
                if let Some(a) = exact.or_else(|| if app.search_regex { None } else { richtext::fuzzy_at(&text, query) }) {
                    let chars: Vec<char> = text.chars().collect();
                    let from = a.saturating_sub(25);
                    let to = (a + 45).min(chars.len());
                    let snippet: String = chars[from..to].iter().collect::<String>().replace('\n', " · ");
                    let list = if exact.is_some() { &mut out } else { &mut near };
                    list.push((p.id, page_title(p), format!("{} › {}", nb.name, s.name), snippet));
                }
            }
        }
    }
    out.append(&mut near);
    out
}

/// Title with the page's symbol in front, for the lists.
pub fn page_label(p: &Page) -> String {
    if p.icon.is_empty() { page_title(p) } else { format!("{} {}", p.icon, page_title(p)) }
}

/// Merkt sich, dass „Formatieren“ in diesem Durchlauf eingeschaltet wurde. Wichtig: den Durchlauf zuerst
/// erfragen und erst dann in den Speicher schreiben; `ctx.data_mut` hält die Sperre des Kontexts, und eine
/// zweite Abfrage darin (`cumulative_pass_nr`) bliebe für immer hängen.
pub fn arm_format_painter(ctx: &egui::Context) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("painter_armed"), pass));
}

pub fn format_painter_armed(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(egui::Id::new("painter_armed"))) == Some(pass)
}

pub fn page_title(p: &Page) -> String {
    if p.title.trim().is_empty() {
        "Unbenannte Seite".into()
    } else {
        p.title.clone()
    }
}

/// Every tagged paragraph in the scope: (page id, container id, paragraph, tag index in paragraph).
#[derive(Clone)]
pub struct TagHit {
    pub page: u64,
    pub cid: u64,
    pub para: usize,
    pub tag: usize,
    pub kind: usize,
    pub done: bool,
    pub due: Option<i32>,
    pub text: String,
    pub page_title: String,
}

pub fn tag_hits(app: &App, scope: Scope) -> Vec<TagHit> {
    let mut out = vec![];
    for (ni, nb) in app.lib.notebooks.iter().enumerate() {
        if scope != Scope::All && ni != app.nb {
            continue;
        }
        for (si, s) in nb.sections.iter().enumerate() {
            if matches!(scope, Scope::Section | Scope::Page) && si != app.sec {
                continue;
            }
            if app.is_locked(s.id) {
                continue;
            }
            for (pi, p) in s.pages.iter().enumerate() {
                if scope == Scope::Page && pi != app.page {
                    continue;
                }
                for c in &p.items {
                    if let Body::Text { paras } = &c.body {
                        for (i, para) in paras.iter().enumerate() {
                            for (ti, t) in para.tags.iter().enumerate() {
                                if t.kind < crate::style::tag_count() {
                                    out.push(TagHit {
                                        page: p.id,
                                        cid: c.id,
                                        para: i,
                                        tag: ti,
                                        kind: t.kind,
                                        done: t.done,
                                        due: t.due,
                                        text: resolve(&para.text, &p.maths, |r| crate::math::to_text(r)),
                                        page_title: page_title(p),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Writes the other usual LaTeX delimiters (`\(..\)`, `\[..\]`, `$$..$$`) as `$..$`.
pub fn normalize_tex_delims(text: &str) -> String {
    let t = text.replace("$$", "$").replace("\\(", "$").replace("\\)", "$").replace("\\[", "$").replace("\\]", "$");
    t
}

#[cfg(test)]
mod tex_delims_tests {
    #[test]
    fn other_delimiters_become_dollars() {
        assert_eq!(super::normalize_tex_delims("a \\(x^2\\) b"), "a $x^2$ b");
        assert_eq!(super::normalize_tex_delims("$$\\frac{1}{2}$$"), "$\\frac{1}{2}$");
        assert_eq!(super::normalize_tex_delims("\\[a_1\\]"), "$a_1$");
    }
}

#[cfg(test)]
mod data_move_tests {
    #[test]
    fn copies_everything_but_the_lock() {
        let base = std::env::temp_dir().join(format!("nb-move-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(a.join("bibliothek/seiten")).unwrap();
        std::fs::write(a.join("bibliothek/index.json"), b"{}").unwrap();
        std::fs::write(a.join("bibliothek/seiten/1.json"), b"seite").unwrap();
        std::fs::write(a.join("sperre"), b"").unwrap();
        std::fs::write(a.join("ort.txt"), b"x").unwrap();
        assert_eq!(super::copy_data(&a, &b).unwrap(), 2);
        assert_eq!(std::fs::read(b.join("bibliothek/seiten/1.json")).unwrap(), b"seite");
        assert!(!b.join("sperre").exists() && !b.join("ort.txt").exists());
        std::fs::remove_dir_all(base).unwrap();
    }
}

/// Names of the date blocks of the Insert menu, the ribbon and the slash menu.
pub const DATE_FORMS: [&str; 9] = ["Heute", "Heute, kurz (18.12.2026)", "Heute, international (2026-12-18)", "Morgen", "Gestern", "Nächster Montag", "Kalenderwoche", "Wochentag", "Monat und Jahr"];

/// The text of a date block for the moment `t`.
pub fn date_form(kind: u8, t: i64) -> String {
    use chrono::{Datelike, Duration, TimeZone};
    let Some(now) = chrono::Local.timestamp_opt(t, 0).single() else { return String::new() };
    let day = |d: chrono::DateTime<chrono::Local>| date_text(d.timestamp());
    match kind {
        0 => day(now),
        1 => now.format("%d.%m.%Y").to_string(),
        2 => now.format("%Y-%m-%d").to_string(),
        3 => day(now + Duration::days(1)),
        4 => day(now - Duration::days(1)),
        5 => {
            let add = (7 - now.weekday().num_days_from_monday() as i64) % 7;
            day(now + Duration::days(if add == 0 { 7 } else { add }))
        }
        6 => format!("KW {} / {}", now.iso_week().week(), now.iso_week().year()),
        7 => WEEKDAYS[now.weekday().num_days_from_monday() as usize].to_string(),
        _ => format!("{} {}", MONTHS[now.month0() as usize], now.year()),
    }
}

#[cfg(test)]
mod date_form_tests {
    #[test]
    fn date_blocks() {
        use chrono::TimeZone;
        let t = chrono::Local.with_ymd_and_hms(2026, 12, 18, 12, 0, 0).unwrap().timestamp();
        assert_eq!(super::date_form(1, t), "18.12.2026");
        assert_eq!(super::date_form(2, t), "2026-12-18");
        assert_eq!(super::date_form(6, t), "KW 51 / 2026");
        assert_eq!(super::date_form(7, t), "Freitag");
        assert!(super::date_form(3, t).starts_with("Samstag, 19. Dezember"));
        assert!(super::date_form(5, t).starts_with("Montag, 21. Dezember"));
    }
}

#[cfg(test)]
mod tool_tests {
    use super::*;
    use crate::model::InkKind;

    #[test]
    fn text_is_selectable_only_in_type_mode() {
        assert!(text_selection_allowed(Tool::Type));
        for t in [Tool::Ink(InkKind::Pen), Tool::Ink(InkKind::Pencil), Tool::Ink(InkKind::Highlighter), Tool::Eraser, Tool::Lasso, Tool::Space, Tool::Laser] {
            assert!(!text_selection_allowed(t));
        }
    }
}

#[cfg(test)]
mod format_painter_tests {
    use super::*;

    /// Regression: „Formatieren“ im klassischen Menüband hängte die App auf, weil innerhalb von
    /// `ctx.data_mut` noch einmal der Kontext gelesen wurde (Selbstsperre).
    #[test]
    fn arming_the_format_painter_does_not_deadlock() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let ctx = egui::Context::default();
            let mut armed = false;
            let _ = ctx.run(Default::default(), |ctx| {
                assert!(!format_painter_armed(ctx));
                arm_format_painter(ctx);
                armed = format_painter_armed(ctx);
            });
            let _ = tx.send(armed);
        });
        let armed = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("Selbstsperre: arm_format_painter hängt");
        assert!(armed);
    }
}
