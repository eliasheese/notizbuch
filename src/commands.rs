//! Every action of the menu bar and the context menus, and the menus themselves.

use crate::app::{date_text, time_text, App, CharOp, RightPanel};
use crate::macos::{self, item, keyed, MItem, ALT, CMD, CTRL, SHIFT};
use crate::model::*;
use eframe::egui::{self, Event, Key, Modifiers};

#[derive(Clone, PartialEq, Debug)]
pub enum Cmd {
    Quit,
    About,
    CheckUpdates,
    Prefs,
    NewNotebook,
    NewSection,
    NewPage,
    Activate,
    NewSubpage,
    QuickNote,
    ImportPdf,
    ImportBackup,
    ExportBook,
    ImportBook,
    ImportCsv,
    ImportMarkdown,
    ImportMarkdownFolder,
    /// Ganzes Notizbuch (sonst Abschnitt), als Webseite (sonst Markdown).
    ExportMany(bool, bool),
    ExportPng,
    ExportManyPdf(bool),
    /// Fällig in so vielen Tagen; `None` entfernt das Datum.
    Due(Option<u64>),
    ExportIcs,
    FullBackup,
    CheckLibrary,
    CleanUnused,
    Guide,
    ExportPdf,
    ExportMd,
    ExportHtml,
    ExportTxt,
    ExportDocx,
    Backup,
    OpenBackups,
    Print,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    PastePlain,
    SelectAll,
    Find,
    ToggleSpell,
    Sidebar,
    NotebookList,
    FullPage,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    /// A web page from the clipboard address as an embedded view on the page.
    InsertWeb,
    /// A QR code picture from the clipboard text or the current line.
    InsertQr,
    /// A date block (see `DATE_FORMS`).
    DateForm(u8),
    /// Zoom so that everything on the page fits the width of the window.
    ZoomFit,
    PagesLeft,
    Theme(u8),
    Pane(u8),
    PageLines(u8),
    InsertNote,
    InsertTable,
    InsertImage,
    Screenshot,
    InsertFile,
    InsertGraph,
    InsertRule,
    Link,
    PageProps,
    Footnote,
    Emoji,
    Today,
    ReadAloud,
    RotateImage(u64),
    InsertFormula,
    Record,
    Date,
    Time,
    DateTime,
    Bold,
    Italic,
    Underline,
    Strike,
    Sub,
    Sup,
    Highlight,
    ClearFormat,
    Bullets,
    Numbers,
    Indent,
    Outdent,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Style(u8),
    TagToggle(u8),
    TagClear,
    Help,
    // Context menus.
    CardDelete(u64),
    CardCopy(u64),
    CardSavePng(u64),
    CardCopyImage(u64),
    CardCopyRich(u64),
    CardFront(u64),
    Present,
    CardFill(u64, Option<Rgb>),
    CardBorder(u64),
    /// A reference to a numbered formula, put into a paragraph (note, paragraph, character, formula).
    EqRef(u64, usize, usize, u64),
    /// Website on the page: back, forward, reload, open in the browser, copy the address.
    WebDo(u64, u8),
    /// What links of a website may do: 0 free, 1 same site, 2 none.
    WebNav(u64, u8),
    CardBack(u64),
    Ruler,
    Protractor,
    /// Play a recording of the page from the second a note was written at (file, tenths of seconds).
    PlayFrom(String, u32),
    /// A new quick note with the text of the clipboard.
    ClipNote,
    /// 0 = UPPER, 1 = lower, 2 = Each Word.
    Case(u8),
    /// Section id, notebook id, position there (dropped by dragging).
    SectionDrop(u64, u64, usize),
    /// Notebook id, new position.
    NotebookDrop(u64, usize),
    EmbedPage(u64),
    Mindmap,
    Flowchart,
    Connect,
    Disconnect,
    LinkGraph,
    PageCopyUrl(u64),
    InkToText,
    PluginRun(usize, usize),
    PluginsFolder,
    PluginsReload,
    CardNumber(u64),
    FoldRibbon,
    PageBackground(u64),
    CopyImageText(u64),
    SaveImage(u64),
    /// A list of links to all pages of the section.
    InsertToc,
    /// Picture correction: "grau", "sw", "heller", "dunkler", "kontrast+", "kontrast-", "original".
    ImageFix(u64, &'static str),
    OpenAttachment(u64),
    QuickLook(u64),
    Replace(u64, usize, usize, usize, String),
    Learn(String),
    /// Look the word up in the system dictionary (definition and synonyms).
    LookUp(String),
    RenameNotebook(u64),
    /// Zu einem Notizbuch wechseln (Auswahl im klassischen Aufbau).
    OpenNotebook(u64),
    DeleteNotebook(u64),
    NotebookColor(u64, usize),
    NewSectionIn(u64),
    RenameSection(u64),
    DeleteSection(u64),
    SectionColor(u64, usize),
    SectionPassword(u64),
    SectionLock(u64),
    SectionGroup(u64),
    SectionTemplate(u64, Option<String>),
    OpenPage(u64),
    /// Brings the app to the front, then runs the command (used by the menu-bar icon).
    Front(Box<Cmd>),
    PageLevel(u64, i8),
    PageDuplicate(u64),
    PageClip(u64, bool),
    SectionClip(u64, bool),
    SectionCopyLink(u64),
    CodeLang(u64, usize, u8),
    CodeCopy(u64, usize),
    ListFormat(u64, usize, u8),
    ListStart(u64, usize, u16),
    ListPaste,
    PageExportPdf(u64),
    PageDelete(u64),
    /// Open a page in a tab (0: the shown page again).
    PageTab(u64),
    /// Pages picked together: delete, move, favourite.
    PagesDelete(Vec<u64>),
    PagesMoveTo(Vec<u64>, u64),
    PagesFavorite(Vec<u64>),
    /// Open a page beside the shown one (0 ends the split view).
    Split(u64),
    /// Chart of the table at the cursor: 0 bars, 1 lines, 2 pie.
    InsertChart(u8),
    ChartKind(u64, u8),
    /// Page in a window of its own (0: the shown page).
    PageWindow(u64),
    PageCopyLink(u64),
    PageMoveTo(u64, u64),
    PageMove(u64, i8),
    PageDemote(u64),
    PageNewSub(u64),
    NotebookMove(u64, i8),
    SectionMove(u64, i8),
    SectionTo(u64, u64),
    Template(usize),
    OwnTemplate(usize),
    InsertLink(u64),
    LockAll,
    Back,
    Forward,
    PageFavorite(u64),
    /// Colour mark of a page: 0 = none, else index + 1 into `PAGE_COLORS`.
    PageMark(u64, u8),
    PageIcon(u64, String),
    StartPage(u64),
    ThisWeek,
    TableToText,
    StyleSave,
    StyleApply(u8),
    StyleDelete(u8),
    TextToTable,
    Favorite,
    DuplicateSection(u64),
    DuplicateNotebook(u64),
    Archive(u64, bool),
    QuickSwitch,
    Commands,
    FindNext,
    FindPrev,
    RemoveTemplate(usize),
}

impl Cmd {
    #[cfg(target_os = "macos")]
    /// The AppKit action for the same job, used while a system panel has the keyboard.
    pub fn native_selector(&self) -> Option<objc2::runtime::Sel> {
        use objc2::sel;
        Some(match self {
            Cmd::Cut => sel!(cut:),
            Cmd::Copy => sel!(copy:),
            Cmd::Paste | Cmd::PastePlain => sel!(paste:),
            Cmd::SelectAll => sel!(selectAll:),
            Cmd::Undo => sel!(undo:),
            Cmd::Redo => sel!(redo:),
            _ => return None,
        })
    }
}

/// The key event winit would have sent, so the text fields do their usual work.
fn key_events(key: Key, shift: bool) -> [Event; 2] {
    let modifiers = Modifiers { command: true, mac_cmd: true, shift, ..Default::default() };
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers })
}

impl App {
    pub fn install_menu_bar(&self, ctx: &egui::Context) {
        let mut menus = self.menus();
        for (_, items) in menus.iter_mut() {
            apply_keys(items, &self.lib.settings.custom_keys);
        }
        let app_menu = menus.remove(0).1;
        macos::set_menu_bar(ctx, app_menu, menus);
    }

    /// Alle Menüs; das erste ist das App-Menü.
    pub fn menus(&self) -> Vec<(&'static str, Vec<MItem>)> {
        let s = &self.lib.settings;
        let app_menu = vec![item("Über Notizbuch", Cmd::About), item("Auf Updates prüfen …", Cmd::CheckUpdates), MItem::Sep, keyed("Einstellungen …", Cmd::Prefs, ",", CMD)];
        let file = vec![
            keyed("Neue Seite", Cmd::NewPage, "n", CMD),
            keyed("Neue Unterseite", Cmd::NewSubpage, "n", CMD | ALT),
            keyed("Neuer Abschnitt", Cmd::NewSection, "t", CMD),
            keyed("Neues Notizbuch", Cmd::NewNotebook, "n", CMD | SHIFT | ALT),
            MItem::Sub(
                "Besondere Notizen".into(),
                vec![keyed("Tagesnotiz", Cmd::Today, "t", CMD | SHIFT), item("Wochennotiz", Cmd::ThisWeek), keyed("Schnelle Notiz", Cmd::QuickNote, "n", CMD | CTRL), item("Zwischenablage als Notiz", Cmd::ClipNote)],
            ),
            MItem::Sub(
                "Duplizieren".into(),
                vec![item("Abschnitt duplizieren", Cmd::DuplicateSection(self.cur_section().map(|s| s.id).unwrap_or(0))), item("Notizbuch duplizieren", Cmd::DuplicateNotebook(self.lib.notebooks.get(self.nb).map(|n| n.id).unwrap_or(0)))],
            ),
            MItem::Sep,
            MItem::Sub(
                "Importieren".into(),
                vec![
                    item("Dateien importieren (Markdown, Text, Word, Excel, HTML, Bilder, PDF) …", Cmd::ImportMarkdown),
                    item("Ordner importieren (Unterordner werden Abschnitte) …", Cmd::ImportMarkdownFolder),
                    MItem::Sep,
                    item("PDF als Ausdruck einfügen …", Cmd::ImportPdf),
                    item("CSV als Tabelle einfügen …", Cmd::ImportCsv),
                    MItem::Sep,
                    item("Notizbuch importieren …", Cmd::ImportBook),
                    item("Sicherung importieren …", Cmd::ImportBackup),
                ],
            ),
            MItem::Sub(
                "Exportieren".into(),
                vec![item("Notizbuch exportieren …", Cmd::ExportBook), MItem::Sep, keyed("Seite als PDF …", Cmd::ExportPdf, "e", CMD | SHIFT), item("Als Markdown …", Cmd::ExportMd), item("Als Webseite …", Cmd::ExportHtml), item("Als Text …", Cmd::ExportTxt), item("Als Word-Datei (.docx) …", Cmd::ExportDocx), item("Als Bild (PNG) …", Cmd::ExportPng), MItem::Sep, item("Abschnitt als PDF …", Cmd::ExportManyPdf(false)), item("Notizbuch als PDF …", Cmd::ExportManyPdf(true)), item("Abschnitt als Markdown …", Cmd::ExportMany(false, false)), item("Abschnitt als Webseite …", Cmd::ExportMany(false, true)), item("Notizbuch als Markdown …", Cmd::ExportMany(true, false)), item("Notizbuch als Webseite …", Cmd::ExportMany(true, true))],
            ),
            MItem::Sub(
                "Sicherung und Pflege".into(),
                vec![
                    item("Sicherung speichern …", Cmd::Backup),
                    item("Sicherung mit Bildern und Anhängen (ZIP) …", Cmd::FullBackup),
                    item("Automatische Sicherungen zeigen", Cmd::OpenBackups),
                    MItem::Sep,
                    item("Bibliothek prüfen", Cmd::CheckLibrary),
                    item("Überflüssige Bilder und Anhänge aufräumen", Cmd::CleanUnused),
                ],
            ),
            MItem::Sep,
            item("Seite als Favorit merken/entfernen", Cmd::Favorite),
            keyed("Drucken …", Cmd::Print, "p", CMD),
        ];
        let edit = vec![
            keyed("Widerrufen", Cmd::Undo, "z", CMD),
            keyed("Wiederholen", Cmd::Redo, "z", CMD | SHIFT),
            MItem::Sep,
            keyed("Ausschneiden", Cmd::Cut, "x", CMD),
            keyed("Kopieren", Cmd::Copy, "c", CMD),
            keyed("Einsetzen", Cmd::Paste, "v", CMD),
            keyed("Einsetzen und Stil anpassen", Cmd::PastePlain, "v", CMD | SHIFT | ALT),
            keyed("Alles auswählen", Cmd::SelectAll, "a", CMD),
            MItem::Sep,
            keyed("Suchen und Ersetzen …", Cmd::Find, "f", CMD),
            keyed("Weitersuchen", Cmd::FindNext, "g", CMD),
            keyed("Rückwärts suchen", Cmd::FindPrev, "g", CMD | SHIFT),
            item("Seite vorlesen / anhalten", Cmd::ReadAloud),
            MItem::Item { title: "Rechtschreibung prüfen".into(), cmd: Cmd::ToggleSpell, key: "", mods: 0, checked: s.spellcheck },
        ];
        let theme = |n: u8, t: &str| {
            let cur = if s.follow_system { 0 } else if s.dark { 2 } else { 1 };
            MItem::Item { title: t.into(), cmd: Cmd::Theme(n), key: "", mods: 0, checked: cur == n }
        };
        let view = vec![
            keyed("Seitenleiste ein-/ausblenden", Cmd::Sidebar, "s", CMD | CTRL),
            item("Notizbuchliste ein-/ausblenden", Cmd::NotebookList),
            keyed("Ribbon ein-/ausklappen", Cmd::FoldRibbon, "r", CMD | ALT),
            keyed("Ganze Seite", Cmd::FullPage, "f", CMD | CTRL),
            item("Seitenliste links/rechts", Cmd::PagesLeft),
            item("Präsentation starten/beenden", Cmd::Present),
            MItem::Sep,
            keyed("Seite öffnen …", Cmd::QuickSwitch, "o", CMD),
            keyed("Befehlspalette …", Cmd::Commands, "p", CMD | SHIFT),
            keyed("Zurück", Cmd::Back, "[", CMD),
            keyed("Vor", Cmd::Forward, "]", CMD),
            MItem::Sub("Tabs und Fenster".into(), vec![item("Seite in neuem Tab öffnen", Cmd::PageTab(0)), item("Seite in neuem Fenster öffnen", Cmd::PageWindow(0)), item("Geteilte Ansicht beenden", Cmd::Split(0))]),
            MItem::Sep,
            keyed("Vergrößern", Cmd::ZoomIn, "+", CMD | ALT),
            keyed("Verkleinern", Cmd::ZoomOut, "-", CMD | ALT),
            keyed("Standardgröße", Cmd::ZoomReset, "0", CMD | ALT),
            keyed("An Fensterbreite anpassen", Cmd::ZoomFit, "9", CMD | ALT),
            MItem::Sep,
            MItem::Sub(
                "Bereiche".into(),
                vec![
                    item("Suche", Cmd::Pane(0)),
                    item("Zuletzt bearbeitet", Cmd::Pane(2)),
                    item("Favoriten", Cmd::Pane(5)),
                    item("Papierkorb", Cmd::Pane(4)),
                    MItem::Sep,
                    item("Aufgaben", Cmd::Pane(6)),
                    item("Kalender", Cmd::Pane(8)),
                    item("Tags", Cmd::Pane(1)),
                    item("Aufgaben als Kalenderdatei …", Cmd::ExportIcs),
                    MItem::Sep,
                    item("Gliederung der Seite", Cmd::Pane(7)),
                    item("Seitenversionen", Cmd::Pane(3)),
                    item("Verknüpfungen der Seite", Cmd::Pane(9)),
                    item("Verknüpfungsgraph aller Seiten", Cmd::LinkGraph),
                ],
            ),
            MItem::Sub("Linien".into(), Lines::ALL.iter().enumerate().map(|(i, l)| item(l.label(), Cmd::PageLines(i as u8))).collect()),
            MItem::Sub("Erscheinungsbild".into(), vec![theme(0, "Wie System"), theme(1, "Hell"), theme(2, "Dunkel")]),
            MItem::Sep,
            keyed("Geschützte Abschnitte sperren", Cmd::LockAll, "l", CMD | ALT),
        ];
        let insert = vec![
            item("Notizfeld", Cmd::InsertNote),
            MItem::Sub(
                "Tabelle".into(),
                vec![item("Tabelle", Cmd::InsertTable), item("CSV als Tabelle …", Cmd::ImportCsv), MItem::Sep, item("Text in Tabelle umwandeln", Cmd::TextToTable), item("Tabelle in Text umwandeln", Cmd::TableToText)],
            ),
            keyed("Link …", Cmd::Link, "k", CMD),
            keyed("Fußnote", Cmd::Footnote, "f", CMD | ALT),
            item("Trennlinie", Cmd::InsertRule),
            item("Inhaltsverzeichnis des Abschnitts", Cmd::InsertToc),
            MItem::Sep,
            item("Bild …", Cmd::InsertImage),
            item("Bildschirmfoto aufnehmen …", Cmd::Screenshot),
            item("Datei anhängen …", Cmd::InsertFile),
            item("PDF als Ausdruck …", Cmd::ImportPdf),
            item("Tonaufnahme starten/stoppen", Cmd::Record),
            item("Website aus Zwischenablage einbetten", Cmd::InsertWeb),
            item("QR-Code aus Zwischenablage oder Zeile", Cmd::InsertQr),
            MItem::Sep,
            keyed("Formel", Cmd::InsertFormula, "m", CMD | ALT),
            item("Funktionsgraph", Cmd::InsertGraph),
            MItem::Sub("Diagramm aus Tabelle".into(), vec![item("Balken", Cmd::InsertChart(0)), item("Linien", Cmd::InsertChart(1)), item("Kreis", Cmd::InsertChart(2))]),
            MItem::Sub("Diagramm".into(), vec![
                item("Mindmap aus Gliederung", Cmd::Mindmap),
                item("Ablaufdiagramm aus Text („A -> B“)", Cmd::Flowchart),
                MItem::Sep,
                item("Gewählte Felder mit Pfeil verbinden", Cmd::Connect),
                item("Pfeile der gewählten Felder entfernen", Cmd::Disconnect),
            ]),
            MItem::Sep,
            item("Handschrift in Text umwandeln", Cmd::InkToText),
            item("Lineal ein-/ausblenden", Cmd::Ruler),
            MItem::Sep,
            MItem::Sub("Datum".into(), crate::app::DATE_FORMS.iter().enumerate().map(|(i, n)| item(*n, Cmd::DateForm(i as u8))).collect()),
            item("Uhrzeit", Cmd::Time),
            item("Datum und Uhrzeit", Cmd::DateTime),
            MItem::Sep,
            item("Seiteneigenschaften …", Cmd::PageProps),
            item("Emoji und Symbole …", Cmd::Emoji),
        ];
        let mut styles: Vec<MItem> = ParaStyle::ALL.iter().enumerate().map(|(i, st)| item(st.label(), Cmd::Style(i as u8))).collect();
        styles.insert(0, MItem::Label("⌥⌘1 … ⌥⌘6 für Überschriften".into()));
        let mut tags: Vec<MItem> = crate::style::tag_list()
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
                if i < 9 {
                    keyed(t.name, Cmd::TagToggle(i as u8), DIGITS[i], CMD)
                } else {
                    item(t.name, Cmd::TagToggle(i as u8))
                }
            })
            .collect();
        tags.push(MItem::Sep);
        tags.push(keyed("Alle Tags entfernen", Cmd::TagClear, "0", CMD));
        let mut own_styles: Vec<MItem> = self
            .lib
            .settings
            .styles
            .iter()
            .take(9)
            .enumerate()
            .map(|(i, s)| keyed(s.name.clone(), Cmd::StyleApply(i as u8), ["1", "2", "3", "4", "5", "6", "7", "8", "9"][i], CMD | CTRL))
            .collect();
        if !own_styles.is_empty() {
            own_styles.push(MItem::Sep);
        }
        own_styles.push(item("Aus der Auswahl sichern", Cmd::StyleSave));
        if !self.lib.settings.styles.is_empty() {
            let del = self.lib.settings.styles.iter().take(9).enumerate().map(|(i, s)| item(s.name.clone(), Cmd::StyleDelete(i as u8))).collect();
            own_styles.push(MItem::Sub("Löschen".into(), del));
        }
        let format = vec![
            MItem::Sub("Eigene Formatvorlagen".into(), own_styles),
            MItem::Sep,
            keyed("Fett", Cmd::Bold, "b", CMD),
            keyed("Kursiv", Cmd::Italic, "i", CMD),
            keyed("Unterstrichen", Cmd::Underline, "u", CMD),
            keyed("Durchgestrichen", Cmd::Strike, "-", CMD),
            keyed("Tiefgestellt", Cmd::Sub, "=", CMD),
            keyed("Hochgestellt", Cmd::Sup, "+", CMD),
            keyed("Hervorheben", Cmd::Highlight, "h", CMD | ALT),
            MItem::Sub("Groß-/Kleinschreibung".into(), vec![item("GROSSBUCHSTABEN", Cmd::Case(0)), item("kleinbuchstaben", Cmd::Case(1)), item("Jedes Wort Groß", Cmd::Case(2))]),
            keyed("Formatierung löschen", Cmd::ClearFormat, "n", CMD | SHIFT),
            MItem::Sep,
            keyed("Aufzählungszeichen", Cmd::Bullets, ".", CMD),
            keyed("Nummerierung", Cmd::Numbers, "/", CMD),
            item("Einzug vergrößern", Cmd::Indent),
            item("Einzug verkleinern", Cmd::Outdent),
            MItem::Sep,
            keyed("Linksbündig", Cmd::AlignLeft, "l", CMD),
            item("Zentriert", Cmd::AlignCenter),
            keyed("Rechtsbündig", Cmd::AlignRight, "r", CMD),
            MItem::Sep,
            MItem::Sub("Formatvorlage".into(), styles),
            MItem::Sub("Tags".into(), tags),
            MItem::Sub("Fälligkeit".into(), vec![item("Heute fällig", Cmd::Due(Some(0))), item("Morgen fällig", Cmd::Due(Some(1))), item("In einer Woche fällig", Cmd::Due(Some(7))), item("Fälligkeit entfernen", Cmd::Due(None))]),
        ];
        let window = vec![];
        let mut plugins: Vec<MItem> = vec![];
        for (i, p) in self.plugins.iter().enumerate() {
            let cmds: Vec<MItem> = p.befehle.iter().enumerate().map(|(j, c)| item(c.titel.clone(), Cmd::PluginRun(i, j))).collect();
            if cmds.len() == 1 {
                plugins.push(item(format!("{} – {}", p.name, p.befehle[0].titel), Cmd::PluginRun(i, 0)));
            } else if !cmds.is_empty() {
                plugins.push(MItem::Sub(p.name.clone(), cmds));
            }
        }
        if !plugins.is_empty() {
            plugins.push(MItem::Sep);
        }
        plugins.push(item("Plugins-Ordner öffnen", Cmd::PluginsFolder));
        plugins.push(item("Plugins neu laden", Cmd::PluginsReload));
        let help = vec![item("Anleitungen", Cmd::Guide), item("Tastaturkurzbefehle und Eingabehilfen", Cmd::Help)];
        vec![("Notizbuch", app_menu), ("Ablage", file), ("Bearbeiten", edit), ("Darstellung", view), ("Einfügen", insert), ("Format", format), ("Plugins", plugins), ("Fenster", window), ("Hilfe", help)]
    }

    /// Carries out the menu choices made since the last frame.
    pub fn run_menu_commands(&mut self, ctx: &egui::Context) {
        for c in macos::take_commands() {
            self.run(ctx, c);
        }
    }

    fn page_loc(&self, id: u64) -> Option<(usize, usize, usize)> {
        self.lib.find_page(id)
    }

    fn section_loc(&self, id: u64) -> Option<(usize, usize)> {
        self.lib.notebooks.iter().enumerate().find_map(|(n, nb)| nb.sections.iter().position(|s| s.id == id).map(|s| (n, s)))
    }

    /// Fußnote: a raised number at the cursor and a small note with the same number at the foot of the page.
    pub fn insert_footnote(&mut self, ctx: &egui::Context) {
        let Some((cid, pi)) = self.target_para() else {
            self.status = "Klicke zuerst in einen Text".into();
            return;
        };
        let n = self.cur_page().map(|p| footnote_count(p) + 1).unwrap_or(1);
        let mark = sup_number(n);
        let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
        let (_, b) = self.selection(ctx, cid, pi, len);
        self.with_para(cid, pi, |p| p.insert_text(b, &mark));
        let mut note = Paragraph::new(&format!("{mark} "));
        note.format_range(0, note.char_len(), |f| f.size = Some(10.0));
        self.new_container_with(note);
        self.status = format!("Fußnote {n} eingefügt: Text unten auf der Seite");
    }

    /// ⌘K: asks for a web address for the selected text, or for text and address.
    pub fn open_link_dialog(&mut self, ctx: &egui::Context) {
        let Some((cid, pi)) = self.target_para() else {
            self.status = "Klicke zuerst in einen Text".into();
            return;
        };
        let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
        let (mut a, mut b) = self.selection(ctx, cid, pi, len);
        let info = self
            .with_para(cid, pi, |p| {
                p.normalize();
                let ranges = crate::richtext::link_ranges_fmt(&p.text, &p.fmt);
                let hit = ranges.into_iter().find(|(x, y, _)| a >= *x && a < *y || a == b && a == *y && a > 0 && a - 1 >= *x);
                (hit, p.text.clone())
            })
            .unwrap_or_default();
        let (hit, full) = info;
        let mut url = String::new();
        let mut existing = false;
        if let Some((x, y, u)) = hit {
            if a == b {
                a = x;
                b = y;
            }
            existing = true;
            url = u;
        }
        let text: String = full.chars().skip(a).take(b - a).collect();
        self.link_dlg = Some(crate::app::LinkDlg { cid, pi, a, b, text, url, existing });
    }

    /// Puts the address of the link window onto the text.
    pub fn apply_link(&mut self, ctx: &egui::Context, d: crate::app::LinkDlg) {
        let url = d.url.trim().to_string();
        let url = if !url.is_empty() && !url.contains("://") && !url.starts_with("page:") && !url.starts_with("abschnitt:") && !url.starts_with("mailto:") { format!("https://{url}") } else { url };
        let id = (!url.is_empty()).then(|| crate::model::link_id(&url));
        let text = if d.text.is_empty() { url.clone() } else { d.text.clone() };
        if text.is_empty() {
            return;
        }
        let end = self
            .with_para(d.cid, d.pi, |p| {
                p.normalize();
                let cur: String = p.text.chars().skip(d.a).take(d.b - d.a).collect();
                let mut b = d.b;
                if cur != text {
                    // Replace the shown text.
                    let f = p.fmt.get(d.a).copied().unwrap_or_default();
                    let tail = p.split_off(d.a);
                    let mut rest = tail;
                    let rest_tail = rest.split_off(d.b - d.a);
                    p.append(Paragraph::new(&text));
                    let n = text.chars().count();
                    let start = p.char_len() - n;
                    p.format_range(start, start + n, |x| *x = CharFmt { link: None, ..f });
                    p.append(rest_tail);
                    b = d.a + n;
                }
                p.format_range(d.a, b, |f| f.link = id);
                b
            })
            .unwrap_or(d.b);
        let mut st = egui::text_edit::TextEditState::load(ctx, Self::para_id(d.cid, d.pi)).unwrap_or_default();
        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(end))));
        st.store(ctx, Self::para_id(d.cid, d.pi));
        self.status = if id.is_some() { "Link gesetzt".into() } else { "Link entfernt".into() };
    }

    pub fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        // A locked library takes no commands, apart from quitting.
        if self.lib_gate && !matches!(cmd, Cmd::Quit | Cmd::About) {
            return;
        }
        if self.web {
            self.web_cmd = Some(cmd.clone());
        }
        match cmd {
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::About => {
                if cfg!(target_os = "macos") {
                    macos::about_panel()
                } else {
                    self.show_about = true;
                }
            }
            // Wie „Jetzt suchen“ in den Einstellungen: das Ergebnis erscheint als Dialog oder in der Statusleiste.
            Cmd::CheckUpdates => self.updater.check(ctx, true),
            Cmd::Prefs => {
                // Liegt das Fenster schon offen im Hintergrund, kommt es nach vorn, wie frisch geöffnet.
                if self.show_prefs {
                    ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of("prefs"), egui::ViewportCommand::Focus);
                }
                self.show_prefs = true;
            }
            Cmd::Help => self.show_help = true,
            Cmd::Guide => self.guide = Some(self.guide.unwrap_or(0)),
            Cmd::NewNotebook => self.add_notebook(),
            Cmd::NewSection => self.add_section(),
            Cmd::NewPage => self.add_page(0, ""),
            Cmd::Activate => macos::activate(),
            Cmd::NewSubpage => self.add_page(1, ""),
            Cmd::QuickNote => {
                macos::activate();
                self.quick_note()
            }
            Cmd::PlayFrom(file, tenths) => {
                let path = self.plain_path("dateien", &file);
                if !macos::playing(&path) {
                    macos::play_toggle(&path);
                }
                macos::play_seek(tenths as f64 / 10.0);
            }
            Cmd::ClipNote => {
                macos::activate();
                match macos::clipboard_string().filter(|t| !t.trim().is_empty()) {
                    Some(t) => self.quick_note_with(&t),
                    None => self.status = "Die Zwischenablage enthält keinen Text".into(),
                }
            }
            Cmd::ImportPdf => self.import_pdf(),
            Cmd::ImportBackup => crate::export::restore_backup(self),
            Cmd::ExportBook => self.export_book(),
            Cmd::ImportBook => self.import_book(),
            Cmd::ImportCsv => self.choose_csv(),
            Cmd::ImportMarkdown => self.choose_markdown(),
            Cmd::ImportMarkdownFolder => self.choose_markdown_folder(),
            Cmd::ExportMany(nb, html) => self.export_many(nb, html),
            Cmd::ExportManyPdf(nb) => self.export_many_pdf(nb),
            Cmd::ExportPng => self.export_png(),
            Cmd::Due(d) => self.set_due(d),
            Cmd::ExportIcs => self.export_ics(),
            Cmd::FullBackup => self.full_backup(),
            Cmd::CheckLibrary => self.check_library(),
            Cmd::CleanUnused => self.clean_unused(),
            Cmd::ExportPdf => self.export_pdf(),
            Cmd::ExportMd => crate::export::export_page(self, "md"),
            Cmd::ExportHtml => crate::export::export_page(self, "html"),
            Cmd::ExportTxt => crate::export::export_page(self, "txt"),
            Cmd::ExportDocx => crate::export::export_page(self, "docx"),
            Cmd::Backup => crate::export::backup(self),
            Cmd::OpenBackups => self.open_backups(),
            Cmd::Print => self.print_page(),
            Cmd::Undo => {
                if !self.text_undo(ctx) {
                    self.undo();
                }
            }
            Cmd::Redo => self.redo(),
            Cmd::Cut if self.list_clip_active(ctx) => self.list_cut(),
            Cmd::Copy if self.list_clip_active(ctx) => self.list_copy(),
            Cmd::Paste if self.list_clip_active(ctx) && self.clip.is_some() => self.list_paste(),
            Cmd::Cut => self.inject.push(Event::Cut),
            Cmd::Copy => self.inject.push(Event::Copy),
            Cmd::Paste | Cmd::PastePlain => self.paste(ctx),
            Cmd::SelectAll => self.inject.extend(key_events(Key::A, false)),
            Cmd::Find => {
                self.focus_search = true;
                self.right = RightPanel::Search;
            }
            Cmd::ToggleSpell => {
                self.lib.settings.spellcheck = !self.lib.settings.spellcheck;
                self.menu_dirty = true;
            }
            Cmd::Sidebar => self.nav_hidden = !self.nav_hidden,
            Cmd::NotebookList => self.lib.settings.notebooks_hidden = !self.lib.settings.notebooks_hidden,
            Cmd::FullPage => self.full_page = !self.full_page,
            Cmd::FoldRibbon => self.lib.settings.ribbon_folded = !self.lib.settings.ribbon_folded,
            Cmd::Present => {
                self.presenting = !self.presenting;
                self.full_page = self.presenting;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.presenting));
                self.status = if self.presenting { "Präsentation: ←/→ blättern, Esc beendet".into() } else { String::new() };
            }
            Cmd::ZoomIn => self.zoom = (self.zoom * 1.1).min(4.0),
            Cmd::ZoomOut => self.zoom = (self.zoom / 1.1).max(0.25),
            Cmd::InsertQr => self.insert_qr(),
            Cmd::InsertWeb => {
                let url = macos::clipboard_string().map(|s| s.trim().to_string()).filter(|s| s.starts_with("https://") || s.starts_with("http://"));
                let Some(url) = url else {
                    self.status = "Kopiere zuerst die Adresse der Webseite (https://…)".into();
                    return;
                };
                self.push_page_undo();
                let cid = self.lib.new_id();
                let y = self.below_all();
                if let Some(page) = self.cur_page_mut() {
                    page.items.push(Container { id: cid, x: 48.0, y, w: 560.0, body: Body::Web { url, h: 340.0 } });
                }
                self.selected = Some(cid);
            }
            Cmd::ZoomReset => self.zoom = self.lib.settings.default_zoom,
            Cmd::ZoomFit => {
                let right = self.cur_page().map_or(0.0, |p| p.items.iter().map(|c| c.x + c.w).fold(0.0f32, f32::max));
                if right > 0.0 && self.view_w > 100.0 {
                    self.zoom = (self.view_w / (right + 48.0)).clamp(0.25, 4.0);
                }
            }
            Cmd::PagesLeft => self.lib.settings.pages_left = !self.lib.settings.pages_left,
            Cmd::Theme(n) => {
                self.lib.settings.follow_system = n == 0;
                if n > 0 {
                    self.lib.settings.dark = n == 2;
                }
                self.menu_dirty = true;
            }
            Cmd::Pane(n) => {
                let p = [RightPanel::Search, RightPanel::Tags, RightPanel::Recent, RightPanel::Versions, RightPanel::Trash, RightPanel::Favorites, RightPanel::Tasks, RightPanel::Outline, RightPanel::Calendar, RightPanel::Links][n.min(9) as usize];
                self.toggle_pane(p);
                self.focus_search = self.right == RightPanel::Search;
            }
            Cmd::PageLines(i) => {
                if let Some(p) = self.cur_page_mut() {
                    p.lines = Lines::ALL[i as usize % Lines::ALL.len()];
                }
            }
            Cmd::InsertNote => self.new_container_with(Paragraph::new("")),
            Cmd::InsertTable => self.insert_table(3, 3),
            Cmd::InsertImage => self.insert_image(),
            Cmd::Screenshot => {
                // The system's own selection tool; Esc cancels and leaves no file.
                let tmp = std::env::temp_dir().join(format!("notizbuch-foto-{}.png", std::process::id()));
                let _ = std::fs::remove_file(&tmp);
                match std::process::Command::new("screencapture").arg("-i").arg("-x").arg(&tmp).status() {
                    Ok(_) if tmp.exists() => {
                        self.insert_file(&tmp);
                        let _ = std::fs::remove_file(&tmp);
                    }
                    Ok(_) => self.status = "Bildschirmfoto abgebrochen".into(),
                    Err(_) => self.status = "Das Bildschirmfoto ließ sich nicht aufnehmen".into(),
                }
            }
            Cmd::InsertFile => self.attach_file(),
            Cmd::InsertGraph => self.insert_graph(),
            Cmd::InsertRule => self.insert_rule(),
            Cmd::Link => self.open_link_dialog(ctx),
            Cmd::PageProps => self.props_dlg = self.cur_page().map(|p| p.props.clone()),
            Cmd::Footnote => self.insert_footnote(ctx),
            Cmd::Emoji => crate::macos::character_palette(),
            Cmd::Today => self.open_today(),
            Cmd::ThisWeek => self.open_week(),
            Cmd::TableToText => self.table_to_text(),
            Cmd::StyleSave => self.save_style(ctx),
            Cmd::StyleDelete(i) => {
                if (i as usize) < self.lib.settings.styles.len() {
                    let name = self.lib.settings.styles.remove(i as usize).name;
                    self.menu_dirty = true;
                    self.status = format!("Formatvorlage „{name}“ gelöscht");
                }
            }
            Cmd::StyleApply(i) => self.apply_style(ctx, i as usize),
            Cmd::TextToTable => self.text_to_table(),
            Cmd::ReadAloud => self.read_aloud(),
            Cmd::InsertFormula => self.insert_formula(ctx),
            Cmd::Record => self.toggle_recording(),
            Cmd::Date => self.insert_text(ctx, &date_text(now_secs())),
            Cmd::DateForm(k) => self.insert_text(ctx, &crate::app::date_form(k, now_secs())),
            Cmd::Time => self.insert_text(ctx, &time_text(now_secs())),
            Cmd::DateTime => {
                let t = now_secs();
                self.insert_text(ctx, &format!("{} {}", date_text(t), time_text(t)));
            }
            Cmd::Bold => self.apply_char(ctx, CharOp::Bold),
            Cmd::Italic => self.apply_char(ctx, CharOp::Italic),
            Cmd::Underline => self.apply_char(ctx, CharOp::Underline),
            Cmd::Strike => self.apply_char(ctx, CharOp::Strike),
            Cmd::Sub => self.apply_char(ctx, CharOp::Sub),
            Cmd::Sup => self.apply_char(ctx, CharOp::Sup),
            Cmd::Case(mode) => {
                if let Some((cid, pi)) = self.target_para() {
                    let len = self.with_para(cid, pi, |p| p.char_len()).unwrap_or(0);
                    let (a, b) = self.selection(ctx, cid, pi, len);
                    let (a, b) = if a == b { (0, len) } else { (a, b) };
                    self.push_page_undo();
                    self.with_para(cid, pi, |p| p.change_case(a, b, mode));
                    self.want_focus = Some(crate::app::FocusReq { cid, para: pi, cursor: Some(b) });
                } else {
                    self.status = "Klicke zuerst in einen Text".into();
                }
            }
            Cmd::Highlight => {
                let h = self.last_highlight;
                self.apply_char(ctx, CharOp::Highlight(Some(h)));
            }
            Cmd::ClearFormat => self.apply_para(|p| {
                p.style = ParaStyle::Normal;
                p.fmt.iter_mut().for_each(|f| *f = CharFmt::default());
            }),
            Cmd::Bullets => self.set_list(ListKind::Bullet),
            Cmd::Numbers => self.set_list(ListKind::Number),
            Cmd::Indent => self.apply_para(|p| p.indent = (p.indent + 1).min(8)),
            Cmd::Outdent => self.apply_para(|p| p.indent = p.indent.saturating_sub(1)),
            Cmd::AlignLeft => self.apply_para(|p| p.align = Align::Left),
            Cmd::AlignCenter => self.apply_para(|p| p.align = Align::Center),
            Cmd::AlignRight => self.apply_para(|p| p.align = Align::Right),
            Cmd::Style(i) => {
                let st = ParaStyle::ALL[i as usize % ParaStyle::ALL.len()];
                self.apply_para(move |p| p.style = st);
            }
            Cmd::TagToggle(i) => self.toggle_tag(i as usize),
            Cmd::TagClear => self.apply_para(|p| p.tags.clear()),

            Cmd::CardDelete(id) => {
                if let Some(p) = self.cur_page_mut() {
                    p.items.retain(|c| c.id != id);
                }
            }
            Cmd::CardCopy(id) => {
                if let Some(t) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id).map(|c| crate::export::card_text(p, c))) {
                    ctx.copy_text(t);
                }
            }
            Cmd::CardCopyRich(id) => {
                let both = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id).map(|c| (crate::export::card_rich(p, c), crate::export::card_text(p, c))));
                if let Some((html, plain)) = both {
                    self.status = if html.is_empty() { "Dieses Feld enthält keinen Text".into() } else if macos::set_clipboard_html(&html, &plain) { "Formatierter Text liegt in der Zwischenablage".into() } else { "Zwischenablage nicht verfügbar".into() };
                }
            }
            Cmd::CardCopyImage(id) | Cmd::CardSavePng(id) => {
                let Some(png) = crate::render::card(self, id).and_then(|i| crate::render::png_bytes(&i)) else {
                    self.status = "Das Feld konnte nicht als Bild gerendert werden".into();
                    return;
                };
                if matches!(cmd, Cmd::CardSavePng(_)) {
                    if let Some(path) = crate::fd::FileDialog::new().set_file_name("Notizfeld.png").add_filter("PNG", &["png"]).save_file() {
                        self.status = match crate::store::write_atomic(&path, &png) {
                            Ok(_) => format!("Gesichert: {}", path.display()),
                            Err(e) => format!("Sichern fehlgeschlagen: {e}"),
                        };
                    }
                } else {
                    self.status = if macos::set_clipboard_png(&png) { "Bild liegt in der Zwischenablage".into() } else { "Zwischenablage nicht verfügbar".into() };
                }
            }
            Cmd::CardFill(id, col) => {
                self.push_page_undo();
                if let Some(p) = self.cur_page_mut() {
                    let l = p.looks.entry(id).or_default();
                    l.fill = col;
                    if *l == Default::default() {
                        p.looks.remove(&id);
                    }
                }
            }
            Cmd::InsertToc => {
                let here = self.cur_page().map(|p| p.id);
                let Some(sec) = self.cur_section() else { return };
                let mut paras = vec![Paragraph::styled("Inhalt", ParaStyle::H2)];
                for pg in sec.pages.iter().filter(|p| Some(p.id) != here && !p.title.trim().is_empty()) {
                    let mut p = Paragraph::new(&format!("[[{}]]", pg.title));
                    p.list = ListKind::Bullet;
                    p.indent = pg.level.min(2);
                    paras.push(p);
                }
                if paras.len() < 2 {
                    self.status = "Dieser Abschnitt hat keine anderen Seiten mit Titel".into();
                    return;
                }
                self.push_page_undo();
                let first = paras.remove(0);
                self.new_container_with(first);
                if let Some(Body::Text { paras: ps }) = self.cur_page_mut().and_then(|p| p.items.last_mut()).map(|c| &mut c.body) {
                    ps.extend(paras);
                }
                self.status = "Inhaltsverzeichnis eingefügt: ⌘-Klick auf einen Eintrag öffnet die Seite".into();
            }
            Cmd::ImageFix(id, op) => {
                self.push_page_undo();
                if let Some(p) = self.cur_page_mut() {
                    let l = p.looks.entry(id).or_default();
                    match op {
                        "grau" => l.gray = if l.gray == 1 { 0 } else { 1 },
                        "sw" => l.gray = if l.gray == 2 { 0 } else { 2 },
                        "heller" => l.bright = (l.bright + 1).min(5),
                        "dunkler" => l.bright = (l.bright - 1).max(-5),
                        "kontrast+" => l.contrast = (l.contrast + 1).min(5),
                        "kontrast-" => l.contrast = (l.contrast - 1).max(-5),
                        _ => {
                            l.gray = 0;
                            l.bright = 0;
                            l.contrast = 0;
                        }
                    }
                    if *l == Default::default() {
                        p.looks.remove(&id);
                    }
                }
            }
            Cmd::EqRef(cid, pi, at, formula) => {
                let Some(n) = self.eq_nums.get(&formula).copied() else { return };
                self.push_page_undo();
                let label = format!("({n})");
                let link = crate::model::link_id(&format!("eq:{formula}"));
                let len = label.chars().count();
                self.with_para(cid, pi, |p| {
                    p.insert_text(at, &label);
                    p.format_range(at, at + len, |f| f.link = Some(link));
                });
                self.want_focus = Some(crate::app::FocusReq { cid, para: pi, cursor: Some(at + len) });
            }
            Cmd::CardNumber(id) => {
                self.push_page_undo();
                if let Some(p) = self.cur_page_mut() {
                    let l = p.looks.entry(id).or_default();
                    l.numbered = !l.numbered;
                    if *l == Default::default() {
                        p.looks.remove(&id);
                    }
                }
            }
            Cmd::WebDo(id, op) => {
                let url = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id)).and_then(|c| if let Body::Web { url, .. } = &c.body { Some(url.clone()) } else { None });
                match (op, url) {
                    (0..=2, _) => macos::web_do(id, op),
                    (3, Some(u)) => {
                        let tool = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
                        let _ = std::process::Command::new(tool).arg(u).spawn();
                    }
                    (4, Some(u)) => ctx.copy_text(u),
                    _ => {}
                }
            }
            Cmd::WebNav(id, n) => {
                self.push_page_undo();
                if let Some(p) = self.cur_page_mut() {
                    let l = p.looks.entry(id).or_default();
                    l.web_nav = n;
                    if *l == Default::default() {
                        p.looks.remove(&id);
                    }
                }
            }
            Cmd::CardBorder(id) => {
                self.push_page_undo();
                if let Some(p) = self.cur_page_mut() {
                    let l = p.looks.entry(id).or_default();
                    l.border = !l.border;
                    if *l == Default::default() {
                        p.looks.remove(&id);
                    }
                }
            }
            Cmd::PageBackground(id) => {
                self.push_page_undo();
                let sheet = self.cur_page().map(|p| crate::model::SHEETS.get(p.size as usize).map_or(0.0, |s| s.1)).unwrap_or(0.0);
                if let Some(p) = self.cur_page_mut() {
                    if let Some(i) = p.items.iter().position(|c| c.id == id) {
                        let mut it = p.items.remove(i);
                        let new_w = if sheet > 0.0 { sheet } else { 900.0 };
                        if let Body::Image { h, .. } = &mut it.body {
                            *h *= new_w / it.w.max(1.0);
                        }
                        it.w = new_w;
                        it.x = 0.0;
                        it.y = 0.0;
                        p.items.insert(0, it);
                    }
                }
                self.status = "Bild liegt jetzt als Hintergrund hinter dem Text".into();
            }
            Cmd::InkToText => self.ink_to_text(),
            Cmd::EmbedPage(id) => {
                self.push_page_undo();
                let heights = self.heights.clone();
                let cid = self.lib.new_id();
                if let Some(page) = self.cur_page_mut() {
                    if page.id == id {
                        self.status = "Eine Seite lässt sich nicht in sich selbst einbetten".into();
                        return;
                    }
                    let y = page.items.iter().map(|c| c.y + heights.get(&c.id).copied().unwrap_or(30.0)).fold(140.0f32, f32::max) + 20.0;
                    page.items.push(Container { id: cid, x: 48.0, y, w: 480.0, body: Body::Embed { page: id, h: 150.0 } });
                    self.selected = Some(cid);
                }
            }
            Cmd::Protractor => {
                // Only the protractor: a second click hides it; coming from the ruler it replaces it.
                if self.ruler.is_some() && self.protractor {
                    self.ruler = None;
                    self.protractor = false;
                } else {
                    self.protractor = true;
                    if self.ruler.is_none() {
                        self.ruler = Some((self.view_center, 0.0));
                    }
                }
                if matches!(self.tool, crate::app::Tool::Type) {
                    self.tool = crate::app::Tool::Ink(crate::model::InkKind::Pen);
                }
            }
            Cmd::Ruler => {
                if self.ruler.is_some() && !self.protractor {
                    self.ruler = None;
                } else if self.ruler.is_some() {
                    // From the protractor to the plain ruler.
                    self.protractor = false;
                } else {
                    // In the middle of what is shown, a little turned so that it is obvious it can be turned.
                    self.ruler = Some((self.view_center, 0.0));
                    if matches!(self.tool, crate::app::Tool::Type) {
                        self.tool = crate::app::Tool::Ink(crate::model::InkKind::Pen);
                    }
                }
            }
            Cmd::Mindmap => self.mindmap(),
            Cmd::Flowchart => self.flowchart(),
            Cmd::Connect => self.connect_group(),
            Cmd::Disconnect => self.disconnect_selected(),
            Cmd::LinkGraph => {
                self.show_graph = !self.show_graph;
                self.graph_pos.clear();
            }
            Cmd::PluginsFolder => {
                let dir = self.data_dir.join("plugins");
                let _ = std::fs::create_dir_all(&dir);
                crate::extras::open_path(&dir);
            }
            Cmd::PluginsReload => {
                self.plugins = crate::plugins::load(&self.data_dir);
                self.menu_dirty = true;
                self.status = format!("{} Plugin(s) geladen", self.plugins.len());
            }
            Cmd::PluginRun(i, j) => {
                let Some((plugin, cmd)) = self.plugins.get(i).and_then(|p| p.befehle.get(j).map(|c| (p.clone(), c.clone()))) else { return };
                if !self.lib.settings.trusted_plugins.contains(&plugin.name) {
                    let ok = crate::fd::MessageDialog::new()
                        .set_title(format!("Plugin „{}“ starten?", plugin.name))
                        .set_description("Ein Plugin ist ein Programm, das mit deinen Rechten läuft und den Text der Seite bekommt. Starte nur Plugins, denen du vertraust.")
                        .set_buttons(crate::fd::MessageButtons::YesNo)
                        .show();
                    if !matches!(ok, crate::fd::MessageDialogResult::Yes) {
                        return;
                    }
                    self.lib.settings.trusted_plugins.push(plugin.name.clone());
                }
                let input = match cmd.eingabe.as_str() {
                    "keine" => String::new(),
                    "auswahl" => {
                        let sel = self.selected.and_then(|s| self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == s).map(|c| c.plain_text(&p.maths))));
                        sel.or_else(|| self.target_para().and_then(|(cid, pi)| self.with_para(cid, pi, |p| p.text.clone()))).unwrap_or_default()
                    }
                    _ => self.cur_page().map(|p| format!("{}\n\n{}", p.title, p.items.iter().map(|c| c.plain_text(&p.maths)).collect::<Vec<_>>().join("\n\n"))).unwrap_or_default(),
                };
                match crate::plugins::run(&plugin, &cmd, &input) {
                    Err(e) => self.status = format!("{}: {e}", plugin.name),
                    Ok(out) => match cmd.ausgabe.as_str() {
                        "einfuegen" if !out.trim().is_empty() => {
                            self.push_page_undo();
                            self.new_container_with(Paragraph::new(out.trim_end()));
                            self.status = format!("{}: Ausgabe eingefügt", plugin.name);
                        }
                        "zwischenablage" => {
                            ctx.copy_text(out.trim_end().to_string());
                            self.status = format!("{}: in die Zwischenablage kopiert", plugin.name);
                        }
                        _ => self.status = format!("{}: {}", plugin.name, out.lines().next().unwrap_or("fertig")),
                    },
                }
            }
            Cmd::CardFront(id) | Cmd::CardBack(id) => {
                let back = matches!(cmd, Cmd::CardBack(_));
                if let Some(p) = self.cur_page_mut() {
                    if let Some(i) = p.items.iter().position(|c| c.id == id) {
                        let it = p.items.remove(i);
                        if back {
                            p.items.insert(0, it);
                        } else {
                            p.items.push(it);
                        }
                    }
                }
            }
            Cmd::CopyImageText(id) => {
                let text = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id)).and_then(|c| match &c.body {
                    Body::Image { text, .. } => Some(text.clone()),
                    _ => None,
                });
                match text {
                    Some(t) if !t.trim().is_empty() => {
                        ctx.copy_text(t);
                        self.status = "Text aus dem Bild kopiert".into();
                    }
                    _ => self.status = "In diesem Bild wurde (noch) kein Text erkannt".into(),
                }
            }
            Cmd::SaveImage(id) => self.save_image(id),
            Cmd::RotateImage(id) => self.rotate_image(id),
            Cmd::QuickLook(id) => {
                let file = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id)).and_then(|c| match &c.body {
                    Body::File { file, .. } => Some(file.clone()),
                    _ => None,
                });
                if let Some(f) = file {
                    self.quick_look(&f);
                }
            }
            Cmd::OpenAttachment(id) => {
                let file = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == id)).and_then(|c| match &c.body {
                    Body::File { file, .. } => Some(file.clone()),
                    _ => None,
                });
                if let Some(f) = file {
                    self.open_file(&f);
                }
            }
            Cmd::Replace(cid, pi, a, b, word) => {
                if let Some(p) = self.cur_page_mut() {
                    if let Some(Container { body: Body::Text { paras }, .. }) = p.items.iter_mut().find(|c| c.id == cid) {
                        if let Some(para) = paras.get_mut(pi) {
                            replace_chars(para, a, b, &word);
                        }
                    }
                }
            }
            Cmd::ListFormat(cid, pi, f) => {
                self.remember("Nummerierung");
                if let Some(p) = self.para_at(cid, pi) {
                    p.list_fmt = f;
                }
            }
            Cmd::ListStart(cid, pi, n) => {
                self.remember("Nummerierung");
                if let Some(p) = self.para_at(cid, pi) {
                    p.list_start = n;
                }
            }
            Cmd::LookUp(word) => {
                let enc: String = word.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                let tool = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
                let _ = std::process::Command::new(tool).arg(format!("dict://{enc}")).spawn();
            }
            Cmd::Learn(word) => {
                macos::learn_word(&word);
                self.spell_cache.clear();
            }
            Cmd::RenameNotebook(id) => {
                if let Some(nb) = self.lib.notebooks.iter().find(|n| n.id == id) {
                    self.rename_buf = nb.name.clone();
                    self.renaming = Some(crate::app::RenameTarget::Notebook(id));
                }
            }
            Cmd::OpenNotebook(id) => {
                if let Some(i) = self.lib.notebooks.iter().position(|n| n.id == id) {
                    self.go(i, 0, 0);
                }
            }
            Cmd::DeleteNotebook(id) => self.confirm_delete_nb = Some(id),
            Cmd::NotebookColor(id, col) => {
                if let Some(nb) = self.lib.notebooks.iter_mut().find(|n| n.id == id) {
                    nb.color = col;
                }
            }
            Cmd::NewSectionIn(id) => {
                if let Some(n) = self.lib.notebooks.iter().position(|n| n.id == id) {
                    let pg = self.lib.notebooks[n].sections.len().saturating_sub(1);
                    self.go(n, pg, 0);
                    self.add_section();
                }
            }
            Cmd::RenameSection(id) => {
                if let Some((n, s)) = self.section_loc(id) {
                    self.rename_buf = self.lib.notebooks[n].sections[s].name.clone();
                    self.renaming = Some(crate::app::RenameTarget::Section(id));
                }
            }
            Cmd::DeleteSection(id) => {
                if let Some((n, s)) = self.section_loc(id) {
                    self.delete_section(n, s);
                }
            }
            Cmd::SectionColor(id, col) => {
                if let Some((n, s)) = self.section_loc(id) {
                    self.lib.notebooks[n].sections[s].color = col;
                }
            }
            Cmd::SectionPassword(id) if self.is_locked(id) => {
                if let Some((n, s)) = self.section_loc(id) {
                    self.go(n, s, 0);
                }
                self.status = "Entsperre den Abschnitt zuerst".into();
            }
            Cmd::SectionPassword(id) => {
                self.pw_repeat.clear();
                self.pw_entry.clear();
                let hint = self.lib.secmeta.get(&id).map(|m| m.hint.clone()).unwrap_or_default();
                self.pw_dialog = Some((id, hint, false));
            }
            Cmd::SectionTemplate(id, key) => {
                self.status = if key.is_some() { "Neue Seiten dieses Abschnitts beginnen mit der Vorlage".into() } else { "Neue Seiten bleiben leer".into() };
                self.lib.secmeta.entry(id).or_default().template = key;
            }
            Cmd::SectionLock(id) => self.lock_section(id),
            Cmd::LockAll => self.lock_all(),
            Cmd::SectionGroup(id) => {
                let cur = self.lib.secmeta.get(&id).map(|m| m.group.clone()).unwrap_or_default();
                self.group_edit = Some((id, cur));
            }
            Cmd::OpenPage(id) => self.go_page_id(id),
            Cmd::Front(c) => {
                macos::activate();
                self.run(ctx, *c);
            }
            Cmd::QuickSwitch => self.palette = Some(crate::palette::Palette::new(crate::palette::Kind::Pages)),
            Cmd::Commands => self.palette = Some(crate::palette::Palette::new(crate::palette::Kind::Commands)),
            Cmd::FindNext => self.step_hit(ctx, false),
            Cmd::FindPrev => self.step_hit(ctx, true),
            Cmd::DuplicateSection(id) => self.duplicate_section(id),
            Cmd::DuplicateNotebook(id) => self.duplicate_notebook(id),
            Cmd::Archive(id, on) => self.set_archived(id, on),
            Cmd::Back => self.navigate(true),
            Cmd::Forward => self.navigate(false),
            Cmd::PageFavorite(id) => self.toggle_favorite(id),
            Cmd::PageMark(id, m) => {
                if let Some((n, s, p)) = self.lib.find_page(id) {
                    self.lib.notebooks[n].sections[s].pages[p].mark = m;
                }
            }
            Cmd::PageIcon(id, s) => self.set_page_icon(id, &s),
            Cmd::StartPage(id) => {
                let on = self.lib.settings.start_page != Some(id);
                self.lib.settings.start_page = on.then_some(id);
                self.status = if on { "Diese Seite wird beim Start gezeigt".into() } else { "Keine feste Startseite mehr".into() };
            }
            Cmd::Favorite => {
                if let Some(id) = self.cur_page().map(|p| p.id) {
                    self.toggle_favorite(id);
                }
            }
            Cmd::PageLevel(id, d) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    self.remember("Seite umgestuft");
                    let pg = &mut self.lib.notebooks[n].sections[s].pages[p];
                    pg.level = (pg.level as i8 + d).clamp(0, 2) as u8;
                }
            }
            Cmd::PageClip(id, cut) => {
                if let Some(loc) = self.page_loc(id) {
                    self.go(loc.0, loc.1, loc.2);
                    self.list_focus = crate::structure::ListFocus::Page;
                    if cut { self.list_cut() } else { self.list_copy() }
                }
            }
            Cmd::SectionClip(id, cut) => {
                if let Some((n, s)) = self.section_loc(id) {
                    self.go(n, s, 0);
                    self.list_focus = crate::structure::ListFocus::Section;
                    if cut { self.list_cut() } else { self.list_copy() }
                }
            }
            Cmd::SectionCopyLink(id) => {
                if let Some((n, s)) = self.section_loc(id) {
                    ctx.copy_text(format!("[[Abschnitt: {}]]", self.lib.notebooks[n].sections[s].name));
                    self.status = "Link kopiert – in einen Text einfügen, ⌘-Klick öffnet ihn".into();
                }
            }
            Cmd::CodeLang(cid, pi, lang) => {
                if let Some((a, b)) = self.code_block(cid, pi) {
                    self.remember("Code-Sprache");
                    if let Some(Body::Text { paras }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == cid)).map(|c| &mut c.body) {
                        paras[a..b].iter_mut().for_each(|p| p.lang = lang);
                    }
                }
            }
            Cmd::CodeCopy(cid, pi) => {
                if let Some((a, b)) = self.code_block(cid, pi) {
                    if let Some(Body::Text { paras }) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).map(|c| &c.body) {
                        let text = paras[a..b].iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n");
                        ctx.copy_text(text);
                        self.status = "Code kopiert".into();
                    }
                }
            }
            Cmd::ListPaste => self.list_paste(),
            Cmd::PageExportPdf(id) => {
                if let Some(loc) = self.page_loc(id) {
                    self.go(loc.0, loc.1, loc.2);
                    self.export_pdf();
                }
            }
            Cmd::PageDuplicate(id) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    let mut copy = self.lib.notebooks[n].sections[s].pages[p].clone();
                    copy.id = self.lib.new_id();
                    self.lib.fresh_note_ids(&mut copy);
                    copy.title = format!("{} (Kopie)", copy.title);
                    self.lib.notebooks[n].sections[s].pages.insert(p + 1, copy);
                    self.go(n, s, p + 1);
                }
            }
            Cmd::PageTab(id) => {
                let id = if id == 0 { self.cur_page().map(|p| p.id).unwrap_or(0) } else { id };
                self.open_in_tab(id);
            }
            Cmd::Split(id) => self.split = (id != 0 && self.cur_page().map_or(true, |p| p.id != id)).then_some(id),
            Cmd::InsertChart(kind) => {
                let Some((source, ..)) = self.cur_table() else {
                    self.status = "Klicke zuerst in die Tabelle, aus der das Diagramm entstehen soll".into();
                    return;
                };
                let (x, y, w) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == source)).map(|c| (c.x, c.y, c.w)).unwrap_or((48.0, 140.0, 400.0));
                let below = self.below_all();
                let cid = self.lib.new_id();
                if let Some(p) = self.cur_page_mut() {
                    let _ = y;
                    p.items.push(Container { id: cid, x, y: below, w: w.max(360.0), body: Body::Chart { source, kind, h: 260.0 } });
                }
                self.selected = Some(cid);
            }
            Cmd::ChartKind(id, k) => {
                self.push_page_undo();
                if let Some(Container { body: Body::Chart { kind, .. }, .. }) = self.cur_page_mut().and_then(|p| p.items.iter_mut().find(|c| c.id == id)) {
                    *kind = k;
                }
            }
            Cmd::PageWindow(id) => {
                let id = if id == 0 { self.cur_page().map(|p| p.id).unwrap_or(0) } else { id };
                if id != 0 && !self.windows.contains(&id) {
                    self.windows.push(id);
                }
                self.status = "Seite in neuem Fenster geöffnet".into();
            }
            Cmd::PageDelete(id) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    self.delete_page(n, s, p);
                }
            }
            Cmd::PagesDelete(ids) => {
                let n = ids.len();
                for id in ids {
                    if let Some((n, s, p)) = self.page_loc(id) {
                        self.delete_page(n, s, p);
                    }
                }
                self.page_sel.clear();
                self.status = format!("{n} Seiten in den Papierkorb verschoben");
            }
            Cmd::PagesMoveTo(ids, sid) => {
                let mut moved = 0;
                if let Some((tn, ts)) = self.section_loc(sid) {
                    for id in &ids {
                        if let Some(from) = self.page_loc(*id) {
                            if (from.0, from.1) == (tn, ts) {
                                continue;
                            }
                            self.remember("Seiten verschoben");
                            if self.move_page(from, (tn, ts)) {
                                moved += 1;
                            } else {
                                self.moves.pop();
                            }
                        }
                    }
                }
                self.page_sel.clear();
                self.reset_focus();
                self.clamp_nav();
                self.status = format!("{moved} Seiten verschoben");
            }
            Cmd::PagesFavorite(ids) => {
                let on = !ids.iter().all(|id| self.lib.find_page(*id).is_some_and(|(n, s, p)| self.lib.notebooks[n].sections[s].pages[p].favorite));
                for id in ids {
                    if let Some((n, s, p)) = self.page_loc(id) {
                        self.lib.notebooks[n].sections[s].pages[p].favorite = on;
                    }
                }
            }
            Cmd::PageCopyUrl(id) => {
                ctx.copy_text(format!("notizbuch://seite/{id}"));
                self.status = "Link „notizbuch://…“ kopiert: öffnet die Seite von außen".into();
            }
            Cmd::PageCopyLink(id) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    ctx.copy_text(format!("[[{}]]", self.lib.notebooks[n].sections[s].pages[p].title));
                    self.status = "Link zur Seite kopiert".into();
                }
            }
            Cmd::PageMoveTo(id, sid) => {
                if let (Some(from), Some((tn, ts))) = (self.page_loc(id), self.section_loc(sid)) {
                    self.remember("Seite verschoben");
                    if !self.move_page(from, (tn, ts)) {
                        self.moves.pop();
                    } else {
                        let name = self.lib.notebooks[tn].sections[ts].name.clone();
                        self.reset_focus();
                        self.clamp_nav();
                        self.status = format!("Seite nach „{name}“ verschoben");
                    }
                }
            }
            Cmd::PageMove(id, d) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    let to = p as isize + d as isize;
                    if to >= 0 && (to as usize) < self.lib.notebooks[n].sections[s].pages.len() {
                        self.remember("Seite verschoben");
                        self.lib.notebooks[n].sections[s].pages.swap(p, to as usize);
                        self.go(n, s, to as usize);
                    }
                }
            }
            Cmd::PageDemote(id) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    self.remember("Seite umgestuft");
                    let pages = &mut self.lib.notebooks[n].sections[s].pages;
                    // At most two levels below a page, and only below a page of the level above.
                    let max = if p > 0 { pages[p - 1].level + 1 } else { 0 };
                    pages[p].level = (pages[p].level + 1).min(max).min(2);
                }
            }
            Cmd::PageNewSub(id) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    let level = (self.lib.notebooks[n].sections[s].pages[p].level + 1).min(2);
                    self.go(n, s, p);
                    self.add_page(level, "");
                }
            }
            Cmd::NotebookMove(id, d) => {
                if let Some(n) = self.lib.notebooks.iter().position(|x| x.id == id) {
                    let to = n as isize + d as isize;
                    if to >= 0 && (to as usize) < self.lib.notebooks.len() {
                        self.remember("Notizbuch verschoben");
                        self.lib.notebooks.swap(n, to as usize);
                        self.nb = to as usize;
                        self.reset_focus();
                        self.clamp_nav();
                    }
                }
            }
            Cmd::SectionMove(id, d) => {
                if let Some((n, s)) = self.section_loc(id) {
                    let to = s as isize + d as isize;
                    if to >= 0 && (to as usize) < self.lib.notebooks[n].sections.len() {
                        self.remember("Abschnitt verschoben");
                        self.lib.notebooks[n].sections.swap(s, to as usize);
                        self.go(n, to as usize, 0);
                    }
                }
            }
            Cmd::SectionDrop(id, nb, at) => {
                if let (Some((n, s)), Some(t)) = (self.section_loc(id), self.lib.notebooks.iter().position(|x| x.id == nb)) {
                    if !(n == t && s == at) {
                        self.remember("Abschnitt verschoben");
                        let sec = self.lib.notebooks[n].sections.remove(s);
                        let at = at.min(self.lib.notebooks[t].sections.len());
                        self.lib.notebooks[t].sections.insert(at, sec);
                        self.go(t, at, 0);
                    }
                }
            }
            Cmd::NotebookDrop(id, at) => {
                if let Some(n) = self.lib.notebooks.iter().position(|x| x.id == id) {
                    if n != at && at < self.lib.notebooks.len() {
                        self.remember("Notizbuch verschoben");
                        let nb = self.lib.notebooks.remove(n);
                        self.lib.notebooks.insert(at, nb);
                        self.nb = at;
                        self.reset_focus();
                        self.clamp_nav();
                    }
                }
            }
            Cmd::SectionTo(id, nb) => {
                if let (Some((n, s)), Some(t)) = (self.section_loc(id), self.lib.notebooks.iter().position(|x| x.id == nb)) {
                    self.remember("Abschnitt verschoben");
                    let sec = self.lib.notebooks[n].sections.remove(s);
                    self.lib.notebooks[t].sections.push(sec);
                    self.reset_focus();
                    self.clamp_nav();
                }
            }
            Cmd::Template(i) => {
                if let Some(t) = crate::extras::TEMPLATES.get(i) {
                    self.add_from_template(t);
                }
            }
            Cmd::OwnTemplate(i) => self.add_from_own_template(i),
            Cmd::InsertLink(id) => {
                if let Some((n, s, p)) = self.page_loc(id) {
                    let link = format!("[[{}]]", self.lib.notebooks[n].sections[s].pages[p].title);
                    self.insert_text(ctx, &link);
                }
            }
            Cmd::RemoveTemplate(i) => {
                if i < self.lib.templates.len() {
                    self.lib.templates.remove(i);
                }
            }
        }
        ctx.request_repaint();
    }

    /// While text is being written, ⌘Z belongs to the text field.
    fn text_undo(&mut self, ctx: &egui::Context) -> bool {
        if self.math.is_none() && ctx.memory(|m| m.focused().is_some()) {
            self.inject.extend(key_events(Key::Z, false));
            true
        } else {
            false
        }
    }

    fn paste(&mut self, ctx: &egui::Context) {
        let text = macos::clipboard_string().filter(|t| !t.is_empty());
        match text {
            Some(t) => self.inject.push(Event::Paste(t)),
            None => match macos::clipboard_image() {
                Some(png) => self.paste_image(ctx, &png),
                None => self.status = "Die Zwischenablage ist leer".into(),
            },
        }
    }

    fn para_at(&mut self, cid: u64, pi: usize) -> Option<&mut Paragraph> {
        match &mut self.cur_page_mut()?.items.iter_mut().find(|c| c.id == cid)?.body {
            Body::Text { paras } => paras.get_mut(pi),
            _ => None,
        }
    }

    /// The run of code paragraphs around paragraph `pi` of container `cid`, as a range.
    pub fn code_block(&self, cid: u64, pi: usize) -> Option<(usize, usize)> {
        let Body::Text { paras } = &self.cur_page()?.items.iter().find(|c| c.id == cid)?.body else { return None };
        if paras.get(pi)?.style != ParaStyle::Code {
            return None;
        }
        let a = (0..pi).rev().take_while(|&i| paras[i].style == ParaStyle::Code).last().unwrap_or(pi);
        let b = (pi + 1..paras.len()).take_while(|&i| paras[i].style == ParaStyle::Code).last().map_or(pi + 1, |i| i + 1);
        Some((a, b))
    }

    /// The menu of a website on the page: navigation, and what its links may do.
    pub fn web_menu(&self, id: u64, _url: &str, nav: u8) -> Vec<MItem> {
        let n = |t: &str, v: u8| MItem::Item { title: t.into(), cmd: Cmd::WebNav(id, v), key: "", mods: 0, checked: nav == v };
        vec![
            item("Zurück", Cmd::WebDo(id, 0)),
            item("Vor", Cmd::WebDo(id, 1)),
            item("Neu laden", Cmd::WebDo(id, 2)),
            MItem::Sep,
            n("Links frei folgen", 0),
            n("Nur auf dieser Website bleiben", 1),
            n("Keine Links und Formulare folgen", 2),
            MItem::Sep,
            item("Im Browser öffnen", Cmd::WebDo(id, 3)),
            item("Adresse kopieren", Cmd::WebDo(id, 4)),
        ]
    }

    /// The context menu of a note container.
    pub fn card_menu_for(&self, id: u64, body: &Body) -> Vec<MItem> {
        let mut m = vec![];
        match body {
            Body::Image { .. } => {
                m.push(item("Text aus Bild kopieren", Cmd::CopyImageText(id)));
                m.push(item("Bild sichern unter …", Cmd::SaveImage(id)));
                m.push(item("Nach rechts drehen", Cmd::RotateImage(id)));
                m.push(MItem::Sub("Bildkorrektur".into(), vec![
                    item("Graustufen", Cmd::ImageFix(id, "grau")),
                    item("Schwarzweiß (wie ein Scan)", Cmd::ImageFix(id, "sw")),
                    MItem::Sep,
                    item("Heller", Cmd::ImageFix(id, "heller")),
                    item("Dunkler", Cmd::ImageFix(id, "dunkler")),
                    item("Mehr Kontrast", Cmd::ImageFix(id, "kontrast+")),
                    item("Weniger Kontrast", Cmd::ImageFix(id, "kontrast-")),
                    MItem::Sep,
                    item("Original wiederherstellen", Cmd::ImageFix(id, "original")),
                ]));
                m.push(item("Als Seitenhintergrund (zum Daraufschreiben)", Cmd::PageBackground(id)));
                m.push(MItem::Sep);
            }
            Body::File { .. } => {
                m.push(item("Schnellansicht (Leertaste)", Cmd::QuickLook(id)));
                m.push(item("Datei öffnen", Cmd::OpenAttachment(id)));
                m.push(MItem::Sep);
            }
            Body::Math { .. } => {
                let on = self.cur_page().and_then(|p| p.looks.get(&id)).is_some_and(|l| l.numbered);
                m.push(item(if on { "Nummer entfernen" } else { "Formel nummerieren" }, Cmd::CardNumber(id)));
                m.push(MItem::Sep);
            }
            Body::Chart { .. } => {
                m.push(item("Als Balken", Cmd::ChartKind(id, 0)));
                m.push(item("Als Linien", Cmd::ChartKind(id, 1)));
                m.push(item("Als Kreis", Cmd::ChartKind(id, 2)));
                m.push(MItem::Sep);
            }
            Body::Web { url, .. } => {
                let nav = self.cur_page().and_then(|p| p.looks.get(&id)).map_or(0, |l| l.web_nav);
                m.extend(self.web_menu(id, url, nav));
                m.push(MItem::Sep);
            }
            _ => m.push(item("Text kopieren", Cmd::CardCopy(id))),
        }
        let mut fills = vec![item("Kein Hintergrund", Cmd::CardFill(id, None))];
        for (i, col) in crate::style::BASE_COLORS.iter().enumerate() {
            let light = col.map(|v| ((v as u16 + 2 * 255) / 3) as u8);
            fills.push(item(crate::style::COLOR_NAMES[i], Cmd::CardFill(id, Some(light))));
        }
        m.push(MItem::Sub("Hintergrund".into(), fills));
        m.push(MItem::Sub("Exportieren".into(), vec![
            item("Als PNG sichern …", Cmd::CardSavePng(id)),
            item("Als Bild kopieren", Cmd::CardCopyImage(id)),
            item("Als Text kopieren", Cmd::CardCopy(id)),
            item("Als formatierten Text kopieren", Cmd::CardCopyRich(id)),
        ]));
        m.push(item("Rahmen ein/aus", Cmd::CardBorder(id)));
        m.push(MItem::Sep);
        m.push(MItem::Sub("Pfeile".into(), vec![item("Mit Pfeil verbinden (zweites Feld mit ⇧ am Griff dazuwählen)", Cmd::Connect), item("Pfeile dieses Feldes entfernen", Cmd::Disconnect)]));
        m.push(MItem::Sub("Anordnen".into(), vec![item("In den Vordergrund", Cmd::CardFront(id)), item("In den Hintergrund", Cmd::CardBack(id))]));
        m.push(MItem::Sep);
        m.push(item("Löschen", Cmd::CardDelete(id)));
        m
    }

    /// The context menu inside a paragraph: spelling first, then editing.
    pub fn text_menu(&mut self, cid: u64, pi: usize, text: &str, at: usize, code: bool, numbered: bool) -> Vec<MItem> {
        let mut m = vec![];
        if self.lib.settings.spellcheck {
            if let Some((a, b)) = self.misspelled(text).into_iter().find(|(a, b)| at >= *a && at <= *b) {
                let word: String = text.chars().skip(a).take(b - a).collect();
                let guesses = macos::guesses(&word);
                if guesses.is_empty() {
                    m.push(MItem::Label("Keine Vorschläge".into()));
                }
                for g in guesses {
                    m.push(item(g.clone(), Cmd::Replace(cid, pi, a, b, g)));
                }
                m.push(item(format!("„{word}“ lernen"), Cmd::Learn(word)));
                m.push(MItem::Sep);
            }
        }
        // A word under the pointer: look it up, synonyms included (the system's Dictionary).
        {
            let chars: Vec<char> = text.chars().collect();
            let word_char = |c: char| c.is_alphanumeric() || c == '\'' || c == '-';
            let at = at.min(chars.len());
            let (mut a, mut b) = (at, at);
            while a > 0 && word_char(chars[a - 1]) {
                a -= 1;
            }
            while b < chars.len() && word_char(chars[b]) {
                b += 1;
            }
            if b > a {
                let word: String = chars[a..b].iter().collect();
                m.push(item(format!("Synonyme und Definition: „{word}“ …"), Cmd::LookUp(word)));
                m.push(MItem::Sep);
            }
        }
        // `code` comes from the caller: while a page is drawn it is not in the library to look up.
        if code {
            m.push(item("Code kopieren", Cmd::CodeCopy(cid, pi)));
            m.push(MItem::Sub("Code-Sprache".into(), crate::syntax::LANGS.iter().enumerate().map(|(i, n)| item(*n, Cmd::CodeLang(cid, pi, i as u8))).collect()));
            m.push(MItem::Sep);
        }
        if let Some((file, secs)) = self.menu_rec.take() {
            let s = secs as u32;
            m.push(item(format!("Aufnahme ab hier abspielen ({}:{:02})", s / 60, s % 60), Cmd::PlayFrom(file, (secs * 10.0) as u32)));
            m.push(MItem::Sep);
        }
        m.extend([item("Ausschneiden", Cmd::Cut), item("Kopieren", Cmd::Copy), item("Einsetzen", Cmd::Paste), item("Alles auswählen", Cmd::SelectAll), MItem::Sep]);
        if !self.eq_nums.is_empty() {
            let refs: Vec<MItem> = self.eq_nums.iter().map(|(id, n)| item(format!("Formel ({n})"), Cmd::EqRef(cid, pi, at, *id))).collect();
            m.push(MItem::Sub("Auf Formel verweisen".into(), refs));
        }
        m.push(MItem::Sub("Schrift".into(), vec![item("Fett", Cmd::Bold), item("Kursiv", Cmd::Italic), item("Unterstrichen", Cmd::Underline), item("Durchgestrichen", Cmd::Strike), item("Hervorheben", Cmd::Highlight), item("Formatierung löschen", Cmd::ClearFormat)]));
        let mut para = vec![item("Aufzählungszeichen", Cmd::Bullets), item("Nummerierung", Cmd::Numbers), item("Aufgabe", Cmd::TagToggle(0))];
        if numbered {
            para.push(MItem::Sep);
            let fmts = [("1. 2. 3.", 1), ("a. b. c.", 2), ("A. B. C.", 3), ("i. ii. iii.", 4), ("I. II. III.", 5), ("1) 2) 3)", 6), ("Nach Ebene (Standard)", 0)];
            para.push(MItem::Sub("Nummerierung ab hier als".into(), fmts.iter().map(|(n, f)| item(*n, Cmd::ListFormat(cid, pi, *f))).collect()));
            para.push(MItem::Sub("Nummerierung beginnt bei".into(), [1u16, 2, 3, 4, 5, 10].iter().map(|n| item(n.to_string(), Cmd::ListStart(cid, pi, *n))).collect()));
        }
        m.push(MItem::Sub("Absatz".into(), para));
        m
    }
}

fn replace_chars(p: &mut Paragraph, a: usize, b: usize, word: &str) {
    p.normalize();
    let chars: Vec<char> = p.text.chars().collect();
    if a > b || b > chars.len() {
        return;
    }
    let f = p.fmt.get(a).copied().unwrap_or_default();
    p.text = chars[..a].iter().copied().chain(word.chars()).chain(chars[b..].iter().copied()).collect();
    p.fmt.splice(a..b, std::iter::repeat(f).take(word.chars().count()));
}

const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

/// 12 as „¹²“.
pub fn sup_number(n: usize) -> String {
    n.to_string().chars().map(|d| SUP[d.to_digit(10).unwrap_or(0) as usize]).collect()
}

/// Number of footnotes at the foot of a page: notes that start with a raised number and a space.
pub fn footnote_count(page: &crate::model::Page) -> usize {
    page.items
        .iter()
        .filter(|c| match &c.body {
            Body::Text { paras } => paras.first().is_some_and(|p| {
                let digits = p.text.chars().take_while(|ch| SUP.contains(ch)).count();
                digits > 0 && p.text.chars().nth(digits) == Some(' ')
            }),
            _ => false,
        })
        .count()
}

#[cfg(test)]
mod footnote_tests {
    use super::*;
    #[test]
    fn numbers() {
        assert_eq!(sup_number(12), "¹²");
        let mut page = crate::model::Page::new(1, "T");
        page.items.clear();
        assert_eq!(footnote_count(&page), 0);
        page.items.push(crate::model::Container { id: 1, x: 0.0, y: 0.0, w: 100.0, body: Body::Text { paras: vec![Paragraph::new("¹ Quelle")] } });
        page.items.push(crate::model::Container { id: 2, x: 0.0, y: 0.0, w: 100.0, body: Body::Text { paras: vec![Paragraph::new("² x")] } });
        page.items.push(crate::model::Container { id: 3, x: 0.0, y: 0.0, w: 100.0, body: Body::Text { paras: vec![Paragraph::new("Text¹ Quelle")] } });
        assert_eq!(footnote_count(&page), 2);
    }
}

/// Puts the user's own shortcuts onto the menu entries (matched by title).
fn apply_keys(items: &mut [MItem], custom: &[(String, String, u8)]) {
    for it in items.iter_mut() {
        match it {
            MItem::Sub(_, sub) => apply_keys(sub, custom),
            MItem::Item { title, key, mods, .. } => {
                if let Some((_, k, m)) = custom.iter().find(|(t, _, _)| t == title) {
                    *key = Box::leak(k.clone().into_boxed_str());
                    *mods = *m;
                }
            }
            _ => {}
        }
    }
}

/// "⌃⌥⇧⌘N" for a key and its modifiers.
pub fn key_label(key: &str, mods: u8) -> String {
    if key.is_empty() {
        return String::new();
    }
    format!("{}{}{}{}{}", if mods & CTRL != 0 { "⌃" } else { "" }, if mods & ALT != 0 { "⌥" } else { "" }, if mods & SHIFT != 0 { "⇧" } else { "" }, if mods & CMD != 0 { "⌘" } else { "" }, key.to_uppercase())
}

/// Every menu entry with its standard shortcut: (menu, title, key, mods).
pub fn menu_keys(app: &App) -> Vec<(String, String, String, u8)> {
    fn walk(out: &mut Vec<(String, String, String, u8)>, menu: &str, items: &[MItem]) {
        for it in items {
            match it {
                MItem::Sub(t, sub) => walk(out, &format!("{menu} › {t}"), sub),
                MItem::Item { title, key, mods, .. } => out.push((menu.to_string(), title.clone(), key.to_string(), *mods)),
                _ => {}
            }
        }
    }
    let mut out = vec![];
    for (name, items) in app.menus() {
        walk(&mut out, name, &items);
    }
    out
}

#[cfg(test)]
mod tip_tests {
    use super::*;

    /// Every shortcut named in a tooltip of ribbon or panels must be one the menu really has.
    #[test]
    fn tooltips_name_real_shortcuts() {
        let menu = include_str!("commands.rs");
        let mut known = std::collections::HashSet::new();
        for part in menu.split("keyed(").skip(1) {
            let line = part.lines().next().unwrap_or("");
            let q: Vec<&str> = line.split('"').collect();
            // keyed("Titel", Cmd::X, "k", MODS)
            if q.len() >= 5 {
                let mods = q[4].split(')').next().unwrap_or("");
                let mut m = 0;
                for (name, bit) in [("CMD", CMD), ("SHIFT", SHIFT), ("ALT", ALT), ("CTRL", CTRL)] {
                    if mods.contains(name) {
                        m |= bit;
                    }
                }
                known.insert(key_label(q[3], m));
            }
        }
        // Per Tastenabfrage in app.rs oder über die Markierungsliste, nicht über `keyed("…")` im Menü.
        known.extend(["⌥⇧T", "⌥⇧F", "⇧⇥", "⌘1"].map(String::from));
        let mut bad = vec![];
        for (file, src) in [("ribbon", include_str!("ribbon.rs")), ("panels", include_str!("panels.rs"))] {
            for tip in src.split('"') {
                if let Some(open) = tip.rfind(" (") {
                    let sc = tip[open + 2..].trim_end_matches(')');
                    let glyphs = sc.chars().next().map_or(false, |c| "⌃⌥⇧⌘".contains(c));
                    // Tips with text after the key (⌘-Klick, ⌘ + Mausrad, ⇧ für …, "oder") are descriptions, not shortcuts.
                    let plain = sc.chars().count() <= 6 && !sc.contains(' ');
                    if tip.ends_with(')') && glyphs && plain && !known.contains(sc) {
                        bad.push(format!("{file}: {tip}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "Kürzel im Tooltip ohne Menüeintrag: {bad:#?}");
    }
}

#[cfg(test)]
mod lock_tests {
    /// Writing context data from inside `ctx.input(…)` waits for itself forever; the code must read first and write after.
    #[test]
    fn data_written_after_input_does_not_hang() {
        let ctx = eframe::egui::Context::default();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let click = ctx.input(|i| i.events.iter().any(|e| matches!(e, eframe::egui::Event::PointerButton { pressed: true, .. })));
            ctx.data_mut(|d| d.insert_temp(eframe::egui::Id::new("x"), click));
            let _ = tx.send(());
        });
        assert!(rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok());
    }
}
