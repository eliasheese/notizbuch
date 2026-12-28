//! Beispielbibliothek für Skin-Vergleiche (`--demo skins` im Screenshot-Modus): erfundene Inhalte, damit
//! Vergleichsaufnahmen jederzeit dieselbe Seite zeigen. Wird nirgends gespeichert.

use crate::model::*;

fn sec(lib: &mut Library, name: &str, color: usize, group: &str, title: &str) -> Section {
    let p = page(lib, title, 0, false);
    sec_p(lib, name, color, group, vec![p])
}

fn sec_p(lib: &mut Library, name: &str, color: usize, group: &str, pages: Vec<Page>) -> Section {
    let id = lib.new_id();
    if !group.is_empty() {
        lib.secmeta.entry(id).or_default().group = group.to_string();
    }
    Section { id, name: name.into(), color, pages, sealed: vec![] }
}

fn page(lib: &mut Library, title: &str, level: u8, collapsed: bool) -> Page {
    let mut p = Page::new(lib.new_id(), title);
    p.level = level;
    p.collapsed = collapsed;
    // 29.9.2026, 15:32 Uhr (Europa/Berlin = 13:32 UTC)
    p.created = 1_790_688_720;
    p.modified = p.created;
    p
}

pub fn library() -> Library {
    let mut lib = Library { notebooks: vec![], trash: vec![], secmeta: Default::default(), next_id: 0, settings: Settings::default(), templates: vec![] };
    lib.settings.always_show_containers = true;
    let nb = lib.new_id();

    // Die Seite, die in den Vergleichsaufnahmen offen ist.
    let mut main = page(&mut lib, "1. Grundlagen", 1, false);
    let c1 = lib.new_id();
    let mut def_head = Paragraph::new("Definition (Aussage)");
    def_head.format_range(0, 20, |f| f.bold = true);
    let mut ex_head = Paragraph::new("Beispiele");
    ex_head.format_range(0, 9, |f| f.bold = true);
    main.items.push(Container {
        id: c1,
        x: 34.5,
        y: 107.8,
        w: 629.0,
        body: Body::Text {
            paras: vec![
                Paragraph::styled("1.1 Aussagenlogik", ParaStyle::H2),
                Paragraph::new("Im Unterschied zur Umgangssprache benutzt die Mathematik eine sehr präzise Sprechweise, die wir hier einführen."),
                Paragraph::new(""),
                Paragraph::styled("1.1.1 Aussagen", ParaStyle::H3),
                Paragraph::new("Sachverhalte der Realität werden in Form von Aussagen erfasst."),
                Paragraph::new(""),
                def_head,
                Paragraph::new("Unter einer Aussage versteht man ein sinnvolles sprachliches Gebilde, das entweder wahr oder falsch sein kann."),
                Paragraph::new(""),
                ex_head,
            ],
        },
    });
    let c2 = lib.new_id();
    let row = |a: &str, b: &str, c: &str| vec![a.to_string(), b.to_string(), c.to_string()];
    main.items.push(Container {
        id: c2,
        x: 34.5,
        y: 330.0,
        w: 512.0,
        body: Body::Table {
            cells: vec![
                row("#", "", "Ist eine Aussage?"),
                row("1)", "5 ist kleiner als 3.", "✓"),
                row("2)", "London ist die Hauptstadt Englands.", "✓"),
                row("3)", "Das Studium ist schwierig.", "✓"),
                row("4)", "Nach dem Essen Zähneputzen!", ""),
                row("5)", "Nachts ist es kälter als draußen.", ""),
            ],
            widths: vec![38.0, 288.0, 152.0],
            borders: true,
            style: TableStyle { header: false, cells: vec![], spans: vec![], cond: vec![], rich: vec![] },
        },
    });

    let mut pages = vec![
        page(&mut lib, "Ohne Taschenrechner", 0, false),
        page(&mut lib, "29.9., 2.10., 6.10., 9.10.", 0, false),
        main,
        page(&mut lib, "Goldbach'sche Vermutung", 2, false),
        page(&mut lib, "Beispiel für Aussagen", 2, false),
        page(&mut lib, "30.10., 3.11., 6.11., 10.11.", 0, false),
        page(&mut lib, "2. Zahlen", 1, false),
        page(&mut lib, "24.11., 27.11., 1.12., 4.12.", 0, false),
        page(&mut lib, "3. Folgen und Reihen", 1, false),
        page(&mut lib, "15.12., 18.12., 22.12.", 0, false),
        page(&mut lib, "4. Stetige Funktionen", 1, false),
    ];
    // Die Vorlesungsseite „1. Grundlagen“ gehört unter das erste Datum.
    pages[2].level = 1;

    let s = vec![
        sec(&mut lib, "Orga", 11, "", "Semesterplan"),
        sec(&mut lib, "Vorlesungen", 9, "BWL", "Einführung"),
        sec(&mut lib, "Vorlesungen", 7, "Info", "Algorithmen"),
        sec(&mut lib, "Übungen", 6, "Info", "Blatt 1"),
        sec(&mut lib, "Praktikum", 10, "Info", "Versuch 1"),
        sec_p(&mut lib, "Vorlesungen", 3, "Mathe", pages),
        sec(&mut lib, "Übungen", 5, "Mathe", "Blatt 1"),
        sec(&mut lib, "Indakt^M", 7, "Mathe", "Notizen"),
        sec(&mut lib, "Tutorium", 8, "Mathe", "Woche 1"),
        sec(&mut lib, "Vorlesungen", 0, "TGdI", "Einführung"),
        sec(&mut lib, "Übungen", 12, "TGdI", "Blatt 1"),
        sec(&mut lib, "Praktikum", 5, "TGdI", "Versuch 1"),
        sec(&mut lib, "Midterm", 13, "TGdI", "Lernplan"),
    ];
    lib.notebooks.push(Notebook { id: nb, name: "1. Semester".into(), color: 9, sections: s, expanded: true, archived: false });
    lib
}
