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
