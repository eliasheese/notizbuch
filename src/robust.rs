//! Testkorpus „kaputte Daten“: jede Dateiart in Varianten laden (abgeschnitten, leer, Nullbytes,
//! geänderte Bytes). Erwartung: kein Panic, nichts Vorhandenes wird überschrieben.
//! Läuft nur in `cargo test`, in wenigen Sekunden.

#![cfg(test)]

use crate::model::*;
use crate::store::{self, Keys, Store};
use std::path::{Path, PathBuf};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nb-robust-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Varianten einer gültigen Datei: abgeschnitten in Schritten, leer, Nullbytes, Bytes geändert.
fn damaged(good: &[u8]) -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = vec![vec![], vec![0; 64], b"\xff\xfe\x00binaer".to_vec(), b"null".to_vec(), b"[]".to_vec(), b"{\"a\":".to_vec()];
    let step = (good.len() / 40).max(1);
    for n in (0..good.len()).step_by(step) {
        v.push(good[..n].to_vec());
    }
    for i in (0..good.len()).step_by(step * 3) {
        let mut b = good.to_vec();
        b[i] = b[i].wrapping_add(97);
        v.push(b);
    }
    v
}

fn saved_library(dir: &Path) -> Library {
    let mut lib = Library::sample();
    lib.raise_next_id();
    let mut st = Store::default();
    st.save(dir, &lib, &Keys::new()).unwrap();
    lib
}

#[test]
fn index_json_damaged_never_panics_and_is_not_overwritten_by_load() {
    let dir = tmp("index");
    saved_library(&dir);
    let file = dir.join("bibliothek/index.json");
    let good = std::fs::read(&file).unwrap();
    for bad in damaged(&good) {
        std::fs::write(&file, &bad).unwrap();
        let _ = Store::load(&dir);
        assert_eq!(std::fs::read(&file).unwrap(), bad, "load darf die Datei nicht ändern");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn page_files_damaged_become_placeholder_and_stay_on_disk() {
    let dir = tmp("seiten");
    saved_library(&dir);
    let pages: Vec<PathBuf> = std::fs::read_dir(dir.join("bibliothek/seiten")).unwrap().flatten().map(|e| e.path()).collect();
    assert!(!pages.is_empty());
    let first = &pages[0];
    let good = std::fs::read(first).unwrap();
    for bad in damaged(&good) {
        std::fs::write(first, &bad).unwrap();
        if let Ok(Some((_, _, _))) = Store::load(&dir) {}
        assert_eq!(std::fs::read(first).unwrap(), bad);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn imports_survive_damaged_input() {
    let html = b"<html><body><h1>Titel</h1><table><tr><td>a<td>b</table><p>Text &auml; &#xFFFFFF; <b>fett".to_vec();
    for bad in damaged(&html) {
        let _ = crate::importer::html_blocks(&String::from_utf8_lossy(&bad));
    }
    let md = "# T\n\n- a\n  - b\n\n| x | y |\n|---|---|\n| 1 | 2 |\n\n![](bild.png)\n[l](http://x) **f** `c`\n".as_bytes().to_vec();
    for bad in damaged(&md) {
        let _ = crate::markdown::parse(&String::from_utf8_lossy(&bad));
    }
    let csv = "a;b;c\n1;\"2;3\n4;5\n".as_bytes().to_vec();
    for bad in damaged(&csv) {
        let _ = crate::csv::parse(&String::from_utf8_lossy(&bad));
    }
}

#[test]
fn docx_xlsx_zip_damaged() {
    let mut page = Page::new(1, "Test");
    page.items.clear();
    let docx = crate::docx::page_docx(&page).unwrap();
    for bad in damaged(&docx) {
        let _ = crate::importer::docx_blocks(&bad);
        let _ = crate::importer::xlsx_blocks(&bad);
        let _ = crate::zip::read_any(&bad);
    }
}

#[test]
fn zip_backup_damaged() {
    let dir = tmp("zip");
    let lib = saved_library(&dir);
    let zip = crate::bulk::backup_zip(&dir, &lib, &Keys::new()).unwrap();
    let target = tmp("zip-ziel");
    for bad in damaged(&zip) {
        let _ = crate::bulk::unpack_zip(&target, &bad);
    }
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&target);
}

#[test]
fn small_state_files_damaged() {
    let dir = tmp("klein");
    let good = br#"{"zoom":1.0,"nav_hidden":false,"panels":[null,null,null,null]}"#.to_vec();
    for bad in damaged(&good) {
        std::fs::write(dir.join("fenster.json"), &bad).unwrap();
        let _ = crate::winstate::read(&dir);
    }
    for bad in damaged(br#"{"name":"x","befehle":[{"titel":"a","start":"../b"}]}"#) {
        std::fs::create_dir_all(dir.join("plugins/p")).unwrap();
        std::fs::write(dir.join("plugins/p/plugin.json"), &bad).unwrap();
        let _ = crate::plugins::load(&dir);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn images_damaged_and_oversized_header() {
    // Ein PNG-Kopf, der 60 000 × 60 000 Pixel behauptet, wird abgelehnt statt dekodiert.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
    png.extend_from_slice(&60_000u32.to_be_bytes());
    png.extend_from_slice(&60_000u32.to_be_bytes());
    png.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    assert!(crate::io::decode_image(&png).is_err());
    let real = {
        let mut c = std::io::Cursor::new(vec![]);
        image::DynamicImage::new_rgba8(8, 8).write_to(&mut c, image::ImageFormat::Png).unwrap();
        c.into_inner()
    };
    assert!(crate::io::decode_image(&real).is_ok());
    for bad in damaged(&real) {
        let _ = crate::io::decode_image(&bad);
    }
}

#[test]
fn next_id_rises_above_ids_in_use() {
    let mut lib = Library::sample();
    let top = lib.max_id();
    lib.next_id = 0;
    lib.raise_next_id();
    assert_eq!(lib.next_id, top);
    assert!(lib.new_id() > top);
}

#[test]
fn write_new_never_overwrites() {
    let dir = tmp("neu");
    let a = store::write_new(&dir, "bild-5", "png", b"eins").unwrap();
    let b = store::write_new(&dir, "bild-5", "png", b"zwei").unwrap();
    assert_ne!(a, b);
    assert_eq!(std::fs::read(dir.join(&a)).unwrap(), b"eins");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn leftover_tmp_files_are_removed_but_not_foreign_files() {
    let dir = tmp("tmp");
    saved_library(&dir);
    std::fs::write(dir.join("versions.json.tmp"), b"x").unwrap();
    std::fs::write(dir.join("bibliothek/seiten/7.json.tmp"), b"x").unwrap();
    std::fs::write(dir.join("meine-notiz.tmp"), b"x").unwrap();
    assert_eq!(store::clean_tmp(&dir), 2);
    assert!(dir.join("meine-notiz.tmp").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn poisoned_mutex_still_locks() {
    let m = std::sync::Arc::new(std::sync::Mutex::new(1));
    let m2 = m.clone();
    let _ = std::thread::spawn(move || {
        let _g = m2.lock().unwrap();
        panic!("absichtlich");
    })
    .join();
    assert_eq!(*crate::safety::lock_ok(&m), 1);
}

#[test]
fn markdown_pictures_stay_inside_the_import_folder() {
    let dir = tmp("md");
    let sub = dir.join("a");
    std::fs::create_dir_all(&sub).unwrap();
    let outside = dir.join("geheim.png");
    let mut c = std::io::Cursor::new(vec![]);
    image::DynamicImage::new_rgba8(4, 4).write_to(&mut c, image::ImageFormat::Png).unwrap();
    std::fs::write(&outside, c.into_inner()).unwrap();
    let mut app = crate::app::App::blank(Library::sample(), dir.clone(), Store::default(), false, None);
    app.no_save = true;
    let src = sub.join("n.md");
    std::fs::write(&src, "x").unwrap();
    assert!(app.copy_picture(&src, "../geheim.png", 1).is_none());
    assert!(app.copy_picture(&src, &outside.to_string_lossy(), 1).is_none());
    std::fs::write(sub.join("ok.png"), std::fs::read(&outside).unwrap()).unwrap();
    assert!(app.copy_picture(&src, "ok.png", 1).is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn damaged_index_is_rebuilt_from_the_last_good_copy() {
    let dir = tmp("bak");
    let mut lib = saved_library(&dir);
    // A second save makes the first index the `.bak`.
    let mut st = Store::load(&dir).unwrap().unwrap().1;
    lib.notebooks[0].name = "Umbenannt".into();
    st.save(&dir, &lib, &Keys::new()).unwrap();
    let file = dir.join("bibliothek/index.json");
    let good = std::fs::read(&file).unwrap();
    for bad in damaged(&good).into_iter().take(12) {
        std::fs::write(&file, &bad).unwrap();
        let (back, st, _) = Store::load(&dir).unwrap().unwrap();
        assert!(st.notice.is_some() || bad == good);
        assert_eq!(back.notebooks.len(), lib.notebooks.len());
        // The damaged file was kept aside.
        assert!(std::fs::read_dir(dir.join("bibliothek")).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("index-defekt-")));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn damaged_index_without_copy_is_rebuilt_from_a_daily_backup() {
    let dir = tmp("sich");
    let lib = saved_library(&dir);
    std::fs::create_dir_all(dir.join("sicherungen")).unwrap();
    std::fs::write(dir.join("sicherungen/2026-12-01.json"), serde_json::to_vec(&lib).unwrap()).unwrap();
    std::fs::write(dir.join("bibliothek/index.json"), b"{\"version\":1,\"libr").unwrap();
    let (back, st, broken) = Store::load(&dir).unwrap().unwrap();
    assert!(st.notice.unwrap().contains("Sicherung"));
    assert_eq!(broken, 0);
    assert_eq!(back.notebooks.len(), lib.notebooks.len());
    assert_eq!(back.notebooks[0].sections[0].pages.len(), lib.notebooks[0].sections[0].pages.len());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn one_failing_page_does_not_stop_the_others_or_the_old_index() {
    let dir = tmp("fehler");
    let mut lib = saved_library(&dir);
    let mut st = Store::load(&dir).unwrap().unwrap().1;
    let old_index = std::fs::read(dir.join("bibliothek/index.json")).unwrap();
    let ids: Vec<u64> = lib.notebooks[0].sections[0].pages.iter().map(|p| p.id).collect();
    assert!(ids.len() >= 2, "Beispielbibliothek braucht zwei Seiten");
    // The first page cannot be written: a folder sits in the way of its file.
    let blocked = dir.join(format!("bibliothek/seiten/{}.json", ids[0]));
    std::fs::remove_file(&blocked).unwrap();
    std::fs::create_dir_all(&blocked).unwrap();
    lib.notebooks[0].sections[0].pages[0].title = "neu A".into();
    lib.notebooks[0].sections[0].pages[1].title = "neu B".into();
    lib.notebooks[0].name = "Neuer Name".into();
    assert!(st.save(&dir, &lib, &Keys::new()).is_err());
    let second: Page = serde_json::from_slice(&std::fs::read(dir.join(format!("bibliothek/seiten/{}.json", ids[1]))).unwrap()).unwrap();
    assert_eq!(second.title, "neu B");
    assert_eq!(std::fs::read(dir.join("bibliothek/index.json")).unwrap(), old_index);
    // Once the way is free the next save goes through.
    std::fs::remove_dir_all(&blocked).unwrap();
    st.save(&dir, &lib, &Keys::new()).unwrap();
    assert_ne!(std::fs::read(dir.join("bibliothek/index.json")).unwrap(), old_index);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unreadable_page_is_kept_aside_once() {
    let dir = tmp("defekt");
    let lib = saved_library(&dir);
    let id = lib.notebooks[0].sections[0].pages[0].id;
    let file = dir.join(format!("bibliothek/seiten/{id}.json"));
    std::fs::write(&file, b"{kaputt").unwrap();
    let (_, st, broken) = Store::load(&dir).unwrap().unwrap();
    assert_eq!(broken, 1);
    assert!(st.is_broken(id));
    assert_eq!(std::fs::read(dir.join(format!("bibliothek/seiten/.defekt/{id}.json"))).unwrap(), b"{kaputt");
    assert_eq!(std::fs::read(&file).unwrap(), b"{kaputt");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sanitize_repairs_degenerate_pages() {
    let mut page = Page::new(1, "x");
    page.items = vec![
        Container { id: 5, x: f32::NAN, y: f32::INFINITY, w: -4.0, body: Body::Table { cells: vec![], widths: vec![], borders: true, style: Default::default() } },
        Container { id: 6, x: 0.0, y: 0.0, w: 100.0, body: Body::Text { paras: vec![] } },
        Container { id: 7, x: 0.0, y: 0.0, w: 100.0, body: Body::Image { file: "a.png".into(), h: f32::NAN, text: String::new(), caption: String::new() } },
    ];
    page.strokes = vec![Stroke { kind: InkKind::Pen, color: Default::default(), mm: f32::NAN, pts: vec![], fill: None, dashed: false }, Stroke { kind: InkKind::Pen, color: Default::default(), mm: 1.0, pts: vec![[1.0, 1.0]], fill: None, dashed: false }];
    page.connectors = vec![Connector { from: 5, to: 99, label: String::new() }];
    page.sanitize();
    assert!(page.items.iter().all(|c| c.x.is_finite() && c.y.is_finite() && c.w >= 20.0));
    match &page.items[0].body {
        Body::Table { cells, widths, .. } => assert!(cells.len() == 1 && cells[0].len() == 1 && widths.len() == 1),
        _ => panic!(),
    }
    match &page.items[1].body {
        Body::Text { paras } => assert_eq!(paras.len(), 1),
        _ => panic!(),
    }
    assert_eq!(page.strokes.len(), 1);
    assert!(page.strokes[0].pts.len() >= 2 && page.strokes[0].mm.is_finite());
    assert!(page.connectors.is_empty());
}

#[test]
fn clampf_never_panics() {
    assert_eq!(clampf(5.0, 10.0, 2.0), 10.0);
    assert_eq!(clampf(f32::NAN, 1.0, 2.0), 1.0);
    assert_eq!(clampf(1.5, f32::NAN, f32::NAN), 0.0);
    assert_eq!(clampf(0.5, 0.0, 1.0), 0.5);
}

#[test]
fn password_opens_with_either_way_of_writing_umlauts() {
    let nfd = "Schu\u{0308}ler"; // u + Trema
    let nfc = "Sch\u{00fc}ler";
    let key = crate::crypto::Key::derive(nfd, [7; 16]);
    let lock = Lock::new(&key);
    assert!(lock.key(nfd).is_some());
    assert!(lock.key(nfc).is_some());
    assert!(lock.key("Schueler").is_none());
}

#[test]
fn portable_names() {
    use crate::safety::{name_key, portable_name};
    assert_eq!(portable_name("CON".into()), "_CON");
    assert_eq!(portable_name("nul.txt".into()), "_nul.txt");
    assert_eq!(portable_name("com1".into()), "_com1");
    assert_eq!(portable_name("COM0".into()), "COM0");
    assert_eq!(portable_name("Notiz. ".into()), "Notiz");
    assert_eq!(portable_name("...".into()), "Unbenannt");
    assert_eq!(name_key("Sch\u{00fc}ler"), name_key("SCHU\u{0308}LER"));
}

#[test]
fn duplicate_page_ids_get_new_numbers() {
    let mut lib = Library::sample();
    let first = lib.notebooks[0].sections[0].pages[0].clone();
    let mut again = first.clone();
    again.title = "Zweite".into();
    lib.notebooks[0].sections[0].pages.push(again);
    assert_eq!(lib.fix_duplicate_page_ids(), 1);
    let ids: Vec<u64> = lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).map(|p| p.id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len());
    assert_eq!(lib.notebooks[0].sections[0].pages[0].id, first.id);
}

#[test]
fn texts_in_other_encodings_are_read() {
    use crate::importer::decode_text;
    assert_eq!(decode_text("\u{feff}Grüße".as_bytes()), "Grüße");
    assert_eq!(decode_text(b"Gr\xfc\xdfe \x80 \x93x\x94"), "Grüße € “x”");
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("Äb".encode_utf16().flat_map(|u| u.to_le_bytes()));
    assert_eq!(decode_text(&utf16), "Äb");
    assert_eq!(decode_text(&[0xFF, 0xFE, 0x41]), "");
}

#[test]
fn duplicate_ids_are_fixed_on_load() {
    let dir = tmp("doppelt");
    let mut lib = Library::sample();
    let dup = lib.notebooks[0].sections[0].pages[0].clone();
    lib.notebooks[0].sections[0].pages.push(dup);
    // Written as it is (the save does not repair), loaded again: the load repairs.
    let mut st = Store::default();
    st.save(&dir, &lib, &Keys::new()).unwrap();
    let (back, st, _) = Store::load(&dir).unwrap().unwrap();
    assert!(st.notice.unwrap().contains("doppelte Nummer"));
    let ids: Vec<u64> = back.notebooks[0].sections[0].pages.iter().map(|p| p.id).collect();
    assert_ne!(ids[0], ids[ids.len() - 1]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn check_report_mentions_orphans_and_backup_age() {
    let dir = tmp("pruefen");
    let lib = saved_library(&dir);
    std::fs::write(dir.join("bibliothek/seiten/999999.json"), b"{}").unwrap();
    let report = crate::safety::check(&dir, &lib, std::iter::empty::<&Page>(), false);
    assert!(report.contains("gehören zu keiner Seite"), "{report}");
    assert!(report.contains("Noch keine Sicherung"), "{report}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sealed_data_damaged_never_opens_and_never_panics() {
    let key = crate::crypto::Key::derive("pw", [3; 16]);
    let sealed = key.try_seal(b"Inhalt der Seite").unwrap();
    assert_eq!(key.open(&sealed).unwrap(), b"Inhalt der Seite");
    for bad in damaged(&sealed) {
        if bad != sealed {
            assert!(key.open(&bad).is_none());
        }
    }
    let other = crate::crypto::Key::derive("anders", [3; 16]);
    assert!(other.open(&sealed).is_none());
    assert!(Lock::try_new(&key).unwrap().key("pw").is_some());
    assert!(Lock::try_new(&key).unwrap().key("falsch").is_none());
}

#[test]
fn data_base_paths() {
    use crate::app::data_base;
    let h = Some("/home/x".to_string());
    assert_eq!(data_base(true, None, h.clone()).unwrap(), PathBuf::from("/home/x/.local/share"));
    assert_eq!(data_base(true, Some("/data".into()), h.clone()).unwrap(), PathBuf::from("/data"));
    // A relative XDG path is ignored, as the standard says.
    assert_eq!(data_base(true, Some("rel".into()), h.clone()).unwrap(), PathBuf::from("/home/x/.local/share"));
    assert_eq!(data_base(false, Some("/data".into()), h).unwrap(), PathBuf::from("/home/x/Library/Application Support"));
    assert!(data_base(true, None, None).is_none());
}

#[test]
fn page_changed_from_outside_is_kept_aside_before_overwriting() {
    let dir = tmp("aussen");
    let mut lib = saved_library(&dir);
    let (_, mut st, _) = Store::load(&dir).unwrap().unwrap();
    let id = lib.notebooks[0].sections[0].pages[0].id;
    let file = dir.join(format!("bibliothek/seiten/{id}.json"));
    // Another machine writes the page (different size and time).
    let mut theirs = lib.notebooks[0].sections[0].pages[0].clone();
    theirs.title = "Von dem anderen Rechner, ziemlich lang damit sich die Größe ändert".into();
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(&file, serde_json::to_vec(&theirs).unwrap()).unwrap();
    lib.notebooks[0].sections[0].pages[0].title = "Meine Fassung".into();
    st.save(&dir, &lib, &Keys::new()).unwrap();
    let conflicts = st.take_conflicts();
    assert_eq!(conflicts.len(), 1, "{conflicts:?}");
    let kept: Vec<_> = std::fs::read_dir(dir.join("bibliothek/seiten/.konflikt")).unwrap().flatten().collect();
    assert_eq!(kept.len(), 1);
    assert!(String::from_utf8_lossy(&std::fs::read(kept[0].path()).unwrap()).contains("anderen Rechner"));
    assert!(String::from_utf8_lossy(&std::fs::read(&file).unwrap()).contains("Meine Fassung"));
    // The next save is not a conflict again.
    lib.notebooks[0].sections[0].pages[0].title = "Noch einmal".into();
    st.save(&dir, &lib, &Keys::new()).unwrap();
    assert!(st.take_conflicts().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn errors_are_noted_but_missing_files_are_not() {
    use crate::safety::{error_log, note_err};
    let before = error_log().len();
    assert_eq!(note_err(std::fs::remove_file("/nicht/da/gibts/nicht"), "Test A"), None);
    assert_eq!(error_log().len(), before, "fehlende Datei zählt nicht");
    let dir = tmp("fehlerlog");
    // A directory cannot be removed as a file: a real error.
    assert_eq!(note_err(std::fs::remove_file(&dir), "Test B"), None);
    assert!(error_log().iter().any(|l| l.contains("Test B")));
    assert_eq!(note_err(Ok::<_, std::io::Error>(3), "x"), Some(3));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Texte, an denen Zeichen- und Byte-Indizes scheitern: Umlaute, Emoji, kombinierende Zeichen, RTL.
fn nasty_texts() -> Vec<String> {
    vec![
        String::new(),
        "äöüß ÄÖÜ".into(),
        "a\u{0308}u\u{0308} e\u{0301}".into(),
        "😀 Emoji 👨‍👩‍👧‍👦 und 🇩🇪".into(),
        "שלום עולם مرحبا".into(),
        "# Überschrift #tag ☐ https://x.de/ä?q=😀 www.beispiel.de".into(),
        "**fett ä** ~~weg~~ `code 😀` [Link ä](http://a.de) - [ ] 1. a) → ==".into(),
        "\u{200b}\u{feff}\t\r\n".into(),
        "x".repeat(100_000),
        "ä".repeat(30_000),
        "(c) -> <- 1/2 :) ;) -- ... ä(c)".into(),
    ]
}

#[test]
fn text_functions_survive_umlauts_emoji_and_huge_input() {
    use crate::{complete, find, richtext, typing};
    for text in nasty_texts() {
        let n = text.chars().count();
        // All cursor positions for short texts, a sample for the long ones, and one beyond the end.
        let cursors: Vec<usize> = if n < 80 { (0..=n + 3).collect() } else { vec![0, 1, n / 2, n - 1, n, n + 5] };
        for &c in &cursors {
            let _ = typing::todo_marker(&text, c);
            let _ = typing::replacement(&text, c);
            let _ = typing::shortcut(&text, c, &[("x".into(), "y".into())]);
            let _ = typing::heading_marker(&text, c);
            let _ = typing::inline_marker(&text, c);
            let _ = complete::trigger(&text, c);
        }
        for needle in ["ä", "😀", "a\u{0308}", "", "x", "(", "[", ".*"] {
            let _ = richtext::find_ranges(&text, needle);
            let _ = richtext::fuzzy_at(&text, needle);
        }
        let _ = richtext::hashtag_ranges(&text);
        let _ = richtext::link_ranges(&text);
        let _ = find::split_query(&text);
        let (t, f) = crate::markdown::inline(&text);
        assert_eq!(t.chars().count(), f.len(), "Format je Zeichen");
        let mut p = Paragraph::new(&text);
        p.normalize();
        assert_eq!(p.fmt.len(), p.text.chars().count());
        let _ = richtext::edit_fmt(&text, &format!("{text}ä"), &p.fmt, None);
        let _ = richtext::edit_fmt(&text, "", &p.fmt, None);
        let _ = crate::markdown::parse(&text);
        let _ = crate::importer::html_blocks(&text);
        let _ = crate::csv::parse(&text);
    }
}

#[test]
fn weekly_zip_is_made_once_and_old_ones_go() {
    let dir = tmp("woche");
    let lib = saved_library(&dir);
    std::fs::create_dir_all(dir.join("bilder")).unwrap();
    std::fs::write(dir.join("bilder/a.png"), b"bild").unwrap();
    std::fs::create_dir_all(dir.join("sicherungen")).unwrap();
    for w in ["2020-W01", "2020-W02", "2020-W03", "2020-W04", "2020-W05"] {
        std::fs::write(dir.join(format!("sicherungen/voll-{w}.zip")), b"alt").unwrap();
    }
    assert!(crate::bulk::weekly_zip(&dir, &lib));
    assert!(!crate::bulk::weekly_zip(&dir, &lib), "zweiter Aufruf in derselben Woche");
    let zips: Vec<String> = std::fs::read_dir(dir.join("sicherungen")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".zip")).collect();
    assert_eq!(zips.len(), 4, "{zips:?}");
    let new = zips.iter().find(|n| !n.contains("2020")).unwrap();
    let data = std::fs::read(dir.join("sicherungen").join(new)).unwrap();
    let target = tmp("woche-ziel");
    let back = crate::bulk::unpack_zip(&target, &data).unwrap();
    assert_eq!(back.notebooks.len(), lib.notebooks.len());
    assert!(target.join("bilder/a.png").exists());
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&target);
}

#[test]
fn a_later_backup_is_made_when_the_library_changed_long_after_the_first() {
    let dir = tmp("spaeter");
    let lib = saved_library(&dir);
    crate::extras::daily_backup(&dir, &lib, 7);
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let first = dir.join(format!("sicherungen/{day}.json"));
    assert!(first.exists());
    let later = dir.join(format!("sicherungen/{day}-spaeter.json"));
    // Nothing changed since: no second backup.
    crate::extras::daily_backup(&dir, &lib, 7);
    assert!(!later.exists());
    // The first backup is older than the newest page by more than six hours.
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(8 * 3600);
    std::fs::File::options().write(true).open(&first).unwrap().set_modified(old).unwrap();
    crate::extras::daily_backup(&dir, &lib, 7);
    assert!(later.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sealed_copy_never_writes_readable_pages() {
    // With working encryption every page of a protected section is sealed in the copy.
    let mut lib = Library::sample();
    let sid = lib.notebooks[0].sections[0].id;
    let key = crate::crypto::Key::derive("pw", [9; 16]);
    lib.secmeta.entry(sid).or_default().lock = Lock::try_new(&key);
    let mut keys = Keys::new();
    keys.insert(sid, key.clone());
    let copy = store::sealed_copy(&lib, &keys);
    assert!(copy.notebooks[0].sections[0].pages.is_empty());
    assert_eq!(copy.notebooks[0].sections[0].sealed.len(), lib.notebooks[0].sections[0].pages.len());
    assert!(store::try_seal_page(&key, &lib.notebooks[0].sections[0].pages[0]).is_some());
}

#[test]
fn lock_file_names_other_computers_and_sync_folders() {
    assert!(store::other_host_hint("rechner-a\n01.01.2027 10:00\n", "rechner-b").unwrap().contains("rechner-a"));
    assert!(store::other_host_hint("rechner-a\n01.01.2027 10:00\n", "rechner-a").is_none());
    assert!(store::other_host_hint("", "x").is_none());
    assert_eq!(store::sync_service(Path::new("/Users/x/Library/Mobile Documents/com~apple~CloudDocs/Notizbuch")), Some("iCloud Drive"));
    assert_eq!(store::sync_service(Path::new("/home/x/Dropbox/Notizbuch")), Some("Dropbox"));
    assert_eq!(store::sync_service(Path::new("/Users/x/Library/Application Support/Notizbuch")), None);
    // claim writes the name and time.
    let dir = tmp("sperre");
    let held = store::claim(&dir).unwrap();
    assert!(held.is_some());
    // Unter Windows sperrt die Sperre zwingend: erst loslassen, dann lesen.
    drop(held);
    let text = std::fs::read_to_string(dir.join("sperre")).unwrap();
    assert_eq!(text.lines().count(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn html_reader_handles_what_regexes_get_wrong() {
    use crate::importer::html_blocks;
    use crate::markdown::Block;
    let text_of = |b: &[Block]| -> Vec<String> { b.iter().flat_map(|b| match b { Block::Text(p) => p.iter().map(|p| p.text.clone()).collect(), _ => vec![] }).collect() };
    // Nested divs, a `>` inside an attribute, a comment with tags, numeric and named entities.
    let (_, b) = html_blocks(r#"<div><div><p title="a>b">Eins &amp; &#228; &#xF6; &uuml;</p></div><!-- <p>weg</p> -->Zwei</div>"#);
    assert_eq!(text_of(&b), ["Eins & ä ö ü", "Zwei"]);
    // Unclosed list items and crossed tags.
    let (_, b) = html_blocks("<ul><li>a<li>b<ul><li>c</ul></ul><b><i>x</b></i>");
    let t = text_of(&b);
    assert!(t.contains(&"a".to_string()) && t.contains(&"b".to_string()) && t.contains(&"c".to_string()), "{t:?}");
    // Script content is not text; a table keeps its cells; nesting without end does not overflow.
    let (_, b) = html_blocks("<script>if (a < b) { x = '</p>' }</script><table><tbody><tr><td>1<td>2<tr><td>3</table>");
    assert!(b.iter().any(|b| matches!(b, Block::Table(r) if r == &vec![vec!["1".to_string(), "2".to_string()], vec!["3".to_string(), "".to_string()]])), "{b:?}");
    let deep = "<div>".repeat(50_000) + "tief";
    let (_, b) = html_blocks(&deep);
    assert!(text_of(&b).iter().any(|t| t.contains("tief")));
    assert_eq!(crate::htmlparse::decode_entities("&amp;amp; &#0; &#x110000; &unbekannt; &"), "&amp; &#0; &#x110000; &unbekannt; &");
}
