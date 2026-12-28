//! Abläufe wie in der Bedienung, ohne Fenster: anlegen, verschieben, löschen, wiederherstellen,
//! auch mit geschützten Abschnitten. Geprüft wird auch, was danach auf der Platte steht.

use crate::app::App;
use crate::model::*;
use crate::store::{read_file, Store};
use std::path::{Path, PathBuf};

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn start(name: &str) -> (App, Sandbox) {
    let dir = std::env::temp_dir().join(format!("nb-ablauf-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bilder")).unwrap();
    let app = App::blank(Library::sample(), dir.clone(), Store::default(), false, None);
    (app, Sandbox(dir))
}

fn save(app: &mut App) {
    app.autosave(0.0, true);
    app.save_versions();
    assert!(!app.save_failed, "{}", app.status);
}

fn reload(dir: &Path) -> Library {
    Store::load(dir).unwrap().unwrap().0
}

/// Steht `needle` in irgendeiner Datei unter `dir`?
fn on_disk(dir: &Path, needle: &str) -> bool {
    std::fs::read_dir(dir).unwrap().flatten().any(|e| {
        let p = e.path();
        if p.is_dir() {
            on_disk(&p, needle)
        } else {
            std::fs::read(&p).unwrap().windows(needle.len()).any(|w| w == needle.as_bytes())
        }
    })
}

fn titles(app: &App, s: usize) -> Vec<String> {
    app.lib.notebooks[0].sections[s].pages.iter().map(|p| p.title.clone()).collect()
}

/// Legt eine Seite mit eigenem Bild in den Abschnitt `s` und gibt ihre Stelle zurück.
fn secret_page(app: &mut App, s: usize, title: &str, picture: &str) -> usize {
    app.go(0, s, 0);
    app.add_page(0, title);
    std::fs::write(app.data_dir.join("bilder").join(format!("{picture}.png")), picture).unwrap();
    let id = app.lib.new_id();
    let page = app.cur_page_mut().unwrap();
    assert_eq!(page.title, title);
    page.items.push(Container { id, x: 0.0, y: 0.0, w: 10.0, body: Body::Image { file: format!("{picture}.png"), h: 10.0, text: String::new(), caption: String::new() } });
    app.page
}

fn picture_of(app: &App, page: &Page) -> Vec<u8> {
    let file = page.items.iter().find_map(|c| match &c.body {
        Body::Image { file, .. } => Some(file),
        _ => None,
    });
    read_file(&app.data_dir.join("bilder").join(file.unwrap()), app.keys.values()).unwrap()
}

#[test]
fn pages_are_created_moved_deleted_and_restored() {
    let (mut app, dir) = start("seiten");
    let before = titles(&app, 0);
    let projects = titles(&app, 1).len();
    app.go(0, 0, 0);
    app.add_page(0, "Neu");
    assert_eq!(titles(&app, 0).len(), before.len() + 1);
    save(&mut app);
    assert!(reload(&dir.0) == app.lib);

    let p = app.page;
    app.remember("Seite verschoben");
    assert!(app.move_page((0, 0, p), (0, 1)));
    assert_eq!(titles(&app, 0), before);
    assert_eq!(titles(&app, 1).last().unwrap(), "Neu");
    app.undo_move();
    assert_eq!(titles(&app, 1).len(), projects);
    assert!(titles(&app, 0).contains(&"Neu".to_string()));

    let p = titles(&app, 0).iter().position(|t| t == "Neu").unwrap();
    app.delete_page(0, 0, p);
    assert_eq!(titles(&app, 0), before);
    save(&mut app);
    assert!(reload(&dir.0) == app.lib);
    app.restore(app.lib.trash.len() - 1);
    assert_eq!(titles(&app, 0).last().unwrap(), "Neu");
    assert!(app.lib.trash.is_empty());
    save(&mut app);
    assert!(reload(&dir.0) == app.lib);
}

#[test]
fn a_deleted_section_comes_back_with_its_pages() {
    let (mut app, dir) = start("abschnitt");
    let (count, pages) = (app.lib.notebooks[0].sections.len(), titles(&app, 0));
    let id = app.lib.notebooks[0].sections[0].id;
    app.delete_section(0, 0);
    assert_eq!(app.lib.notebooks[0].sections.len(), count - 1);
    save(&mut app);
    assert!(reload(&dir.0) == app.lib);
    app.restore(0);
    let back = app.lib.notebooks[0].sections.iter().position(|s| s.id == id).unwrap();
    assert_eq!(titles(&app, back), pages);
    save(&mut app);
    assert!(reload(&dir.0) == app.lib);
}

#[test]
fn protected_sections_keep_their_secrets_through_the_trash() {
    let (mut app, dir) = start("tresor-papierkorb");
    let p = secret_page(&mut app, 0, "Streng geheim", "BILDGEHEIMNIS");
    save(&mut app);
    assert!(on_disk(&dir.0, "Streng geheim"));
    let sid = app.lib.notebooks[0].sections[0].id;
    app.set_password(sid, "pw");
    let hidden = |dir: &Path| !on_disk(dir, "Streng geheim") && !on_disk(dir, "BILDGEHEIMNIS");
    assert!(hidden(&dir.0), "nach dem Schützen");

    // Ein früherer Stand bleibt nur im Speicher.
    let page = app.lib.notebooks[0].sections[0].pages[p].clone();
    app.keep_version(&page, true);
    app.versions_dirty = true;
    save(&mut app);
    assert!(hidden(&dir.0), "Verlauf");

    app.delete_page(0, 0, p);
    assert!(matches!(app.lib.trash[0].what, Trashed::SealedPage { .. }));
    save(&mut app);
    assert!(hidden(&dir.0), "im Papierkorb");

    // Auch bei gesperrtem Abschnitt kommt die Seite verschlüsselt zurück.
    app.lock_section(sid);
    assert!(app.is_locked(sid) && app.keys.is_empty());
    app.restore(0);
    save(&mut app);
    assert!(hidden(&dir.0), "gesperrt wiederhergestellt");
    assert!(!app.unlock(sid, "falsch"));
    assert!(app.unlock(sid, "pw"));
    let page = app.lib.notebooks[0].sections[0].pages.iter().find(|p| p.title == "Streng geheim").unwrap().clone();
    assert_eq!(picture_of(&app, &page), b"BILDGEHEIMNIS");

    // Der ganze Abschnitt in den Papierkorb und zurück.
    app.delete_section(0, 0);
    assert!(app.keys.is_empty());
    save(&mut app);
    assert!(hidden(&dir.0), "Abschnitt im Papierkorb");
    app.restore(0);
    save(&mut app);
    assert!(hidden(&dir.0), "Abschnitt zurück");
    assert!(app.unlock(sid, "pw"));
    let s = app.lib.notebooks[0].sections.iter().position(|s| s.id == sid).unwrap();
    let page = app.lib.notebooks[0].sections[s].pages.iter().find(|p| p.title == "Streng geheim").unwrap().clone();
    assert_eq!(picture_of(&app, &page), b"BILDGEHEIMNIS");
}

#[test]
fn protected_sections_and_moving_pages() {
    let (mut app, dir) = start("tresor-verschieben");
    let p = secret_page(&mut app, 0, "Streng geheim", "BILDGEHEIMNIS");
    let id = app.lib.notebooks[0].sections[0].pages[p].id;
    let (first, second) = (app.lib.notebooks[0].sections[0].id, app.lib.notebooks[0].sections[1].id);
    app.set_password(first, "eins");
    let hidden = |dir: &Path| !on_disk(dir, "Streng geheim") && !on_disk(dir, "BILDGEHEIMNIS");
    let find = |app: &App| {
        let (n, s, p) = app.lib.find_page(id).unwrap();
        ((n, s, p), app.lib.notebooks[n].sections[s].pages[p].clone())
    };

    // In einen offenen Abschnitt: danach ist sie bewusst lesbar.
    let (at, _) = find(&app);
    assert!(app.move_page(at, (0, 2)));
    save(&mut app);
    assert!(on_disk(&dir.0, "Streng geheim") && on_disk(&dir.0, "BILDGEHEIMNIS"));

    // Zurück, dann in einen zweiten geschützten mit anderem Kennwort.
    let (at, _) = find(&app);
    assert!(app.move_page(at, (0, 0)));
    save(&mut app);
    assert!(hidden(&dir.0), "zurück im Tresor");
    app.set_password(second, "zwei");
    let (at, _) = find(&app);
    assert!(app.move_page(at, (0, 1)));
    save(&mut app);
    assert!(hidden(&dir.0), "zwischen zwei Kennwörtern");

    // Nach dem Sperren des alten Abschnitts bleibt das Bild lesbar.
    app.lock_section(first);
    let (at, page) = find(&app);
    assert_eq!(picture_of(&app, &page), b"BILDGEHEIMNIS");

    // In einen gesperrten Abschnitt geht nichts.
    assert!(!app.move_page(at, (0, 0)));
    assert_eq!(find(&app).0, at);
    app.lock_section(second);
    save(&mut app);
    assert!(hidden(&dir.0), "alles gesperrt");

    let back = reload(&dir.0);
    assert!(back.notebooks[0].sections[0].pages.is_empty() && back.notebooks[0].sections[1].pages.is_empty());
}

#[test]
fn pages_and_sections_cut_copy_paste() {
    use crate::structure::{ListFocus, ListClip};
    let (mut app, _dir) = start("clip");
    app.go(0, 0, 0);
    app.add_page(0, "Quelle");
    let src = app.page;
    let n0 = app.lib.notebooks[0].sections[0].pages.len();
    let n1 = app.lib.notebooks[0].sections[1].pages.len();

    // Kopieren legt eine Kopie mit neuen Nummern hinter die aktuelle Seite.
    app.list_focus = ListFocus::Page;
    app.list_copy();
    app.go(0, 1, 0);
    app.list_paste();
    let sec = &app.lib.notebooks[0].sections[1];
    assert_eq!(sec.pages.len(), n1 + 1);
    let copy = &sec.pages[app.page];
    assert_eq!(copy.title, "Quelle");
    assert_ne!(copy.id, app.lib.notebooks[0].sections[0].pages[src].id);
    assert_eq!(app.lib.notebooks[0].sections[0].pages.len(), n0, "Original bleibt");

    // Ausschneiden verschiebt erst beim Einsetzen.
    app.go(0, 0, src);
    app.list_cut();
    assert!(matches!(app.clip, Some(ListClip::CutPage(_))));
    assert_eq!(app.lib.notebooks[0].sections[0].pages.len(), n0);
    app.go(0, 1, 0);
    app.list_paste();
    assert_eq!(app.lib.notebooks[0].sections[0].pages.len(), n0 - 1);
    assert_eq!(app.lib.notebooks[0].sections[1].pages.len(), n1 + 2);

    // Abschnitt kopieren.
    app.list_focus = ListFocus::Section;
    app.go(0, 1, 0);
    let before = app.lib.notebooks[0].sections.len();
    app.list_copy();
    app.list_paste();
    assert_eq!(app.lib.notebooks[0].sections.len(), before + 1);
}

#[test]
fn folder_import_keeps_structure() {
    let (mut app, dir) = start("ordner");
    let src = dir.0.join("quelle");
    std::fs::create_dir_all(src.join("unter")).unwrap();
    std::fs::write(src.join("a.txt"), "Hallo\nWelt").unwrap();
    std::fs::write(src.join("unter/b.html"), "<h1>Kopf</h1><p>Text</p>").unwrap();
    std::fs::write(src.join("egal.bin"), "x").unwrap();
    let before = app.lib.notebooks[0].sections.len();
    app.import_markdown_folder(&src);
    let secs = &app.lib.notebooks[0].sections;
    assert_eq!(secs.len(), before + 2);
    assert_eq!(secs[before].name, "quelle");
    assert_eq!(secs[before].pages[0].title, "a");
    assert_eq!(secs[before + 1].name, "quelle › unter");
    assert_eq!(app.lib.secmeta.get(&secs[before + 1].id).map(|m| m.group.as_str()), Some("quelle"));
    assert_eq!(secs[before + 1].pages[0].title, "b");
}

#[test]
fn page_tabs() {
    let (mut app, _dir) = start("tabs");
    app.go(0, 0, 0);
    let a = app.cur_page().unwrap().id;
    app.add_page(0, "Zweite");
    let b = app.cur_page().unwrap().id;
    app.go_page_id(a);
    app.sync_tabs();
    assert!(app.tabs.is_empty(), "ohne Tabs bleibt alles wie vorher");
    app.open_in_tab(b);
    app.sync_tabs();
    assert_eq!(app.tabs, vec![a, b]);
    assert_eq!(app.tab_idx, 1);
    // Eine andere Seite aus der Liste ersetzt die Seite des aktiven Tabs.
    app.add_page(0, "Dritte");
    let c = app.cur_page().unwrap().id;
    app.sync_tabs();
    assert_eq!(app.tabs, vec![a, c]);
    // Schließen lässt eine Seite übrig: die Leiste verschwindet.
    app.close_tab(1);
    assert!(app.tabs.is_empty());
    assert_eq!(app.cur_page().unwrap().id, a);
}

#[test]
fn link_graph_finds_links() {
    let (mut app, _sb) = start("graph");
    app.add_page(0, "Ziel A");
    app.add_page(0, "Quelle B");
    app.new_container_with(Paragraph::new("siehe [[Ziel A]] und [[Gibt es nicht]]"));
    let (nodes, edges) = crate::overview::link_graph(&app);
    assert_eq!(nodes.len(), 2, "nur Seiten mit einem Link zu einer vorhandenen Seite");
    assert_eq!(edges.len(), 1);
    let titles: Vec<&str> = nodes.iter().map(|n| n.1.as_str()).collect();
    assert!(titles.contains(&"Ziel A") && titles.contains(&"Quelle B"));
}

#[test]
fn diagrams_make_boxes_and_arrows() {
    let (mut app, _sb) = start("diagramm");
    app.new_container_with(Paragraph::new("A -> B: ja\nB -> C"));
    app.selected = app.cur_page().and_then(|p| p.items.last().map(|c| c.id));
    let before = app.cur_page().unwrap().items.len();
    app.flowchart();
    let page = app.cur_page().unwrap();
    assert_eq!(page.items.len(), before + 2); // der Quelltext weicht dem Diagramm
    assert_eq!(page.connectors.len(), 2);
    assert_eq!(page.connectors[0].label, "ja");
    // Pfeile wieder entfernen
    let first = page.connectors[0].from;
    app.selected = Some(first);
    app.disconnect_selected();
    assert_eq!(app.cur_page().unwrap().connectors.len(), 1);
    app.undo();
    assert_eq!(app.cur_page().unwrap().connectors.len(), 2);
    // Gliederung als Mindmap
    app.new_container_with(Paragraph::styled("Thema", crate::model::ParaStyle::H1));
    let c = app.cur_page().unwrap().items.last().unwrap().id;
    app.selected = Some(c);
    app.mindmap();
    assert!(app.cur_page().unwrap().items.len() > before + 3);
}

#[test]
fn page_can_be_embedded() {
    let (mut app, _sb) = start("einbetten");
    let a = app.cur_page().unwrap().id;
    app.add_page(0, "Zweite");
    let b = app.cur_page().unwrap().id;
    app.run(&eframe::egui::Context::default(), crate::commands::Cmd::EmbedPage(b));
    assert!(app.cur_page().unwrap().items.iter().all(|c| !matches!(c.body, crate::model::Body::Embed { .. })), "nicht in sich selbst");
    app.go_page_id(a);
    app.run(&eframe::egui::Context::default(), crate::commands::Cmd::EmbedPage(b));
    assert!(app.cur_page().unwrap().items.iter().any(|c| matches!(c.body, crate::model::Body::Embed { page, .. } if page == b)));
}

#[test]
fn backup_restores_only_chosen_sections() {
    let (mut app, _sb) = start("sicherung-auswahl");
    let other = Library::sample();
    let (secs_before, nbs_before) = (app.lib.notebooks[0].sections.len(), app.lib.notebooks.len());
    let total: usize = other.notebooks.iter().map(|n| n.sections.len()).sum();
    assert!(total >= 2);
    // Nur der erste Abschnitt des ersten Notizbuchs.
    let mut picks: Vec<Vec<bool>> = other.notebooks.iter().map(|n| vec![false; n.sections.len()]).collect();
    picks[0][0] = true;
    let name = other.notebooks[0].sections[0].name.clone();
    crate::export::add_from_backup(&mut app, other, &picks);
    assert_eq!(app.lib.notebooks.len(), nbs_before + 1);
    assert_eq!(app.lib.notebooks[0].sections.len(), secs_before);
    let added = app.lib.notebooks.last().unwrap();
    assert_eq!(added.sections.len(), 1);
    assert_eq!(added.sections[0].name, name);
}

// ---------------------------------------------------------------- Zufallsfolgen

/// Kleiner Zufallsgenerator mit festem Anfangswert: dieselbe Folge bei jedem Lauf.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn crypto_works() -> bool {
    let k = crate::crypto::Key::derive("a", [1; 16]);
    k.try_seal(b"x").and_then(|s| k.open(&s)).is_some_and(|p| p == b"x")
}

/// Was nach jedem Schritt gelten muss.
fn check_invariants(app: &App, dir: &Path, step: usize, log: &[String]) {
    let ctx = || format!("nach Schritt {step}: {}", log.join(" | "));
    let mut ids = std::collections::HashSet::new();
    for s in app.lib.notebooks.iter().flat_map(|n| &n.sections) {
        for p in &s.pages {
            assert!(ids.insert(p.id), "doppelte Seitennummer {} ({})", p.id, ctx());
        }
        for sl in &s.sealed {
            assert!(ids.insert(sl.id), "doppelte Nummer (verschlossen) {} ({})", sl.id, ctx());
        }
        if app.is_locked(s.id) {
            assert!(s.pages.is_empty(), "lesbare Seiten in gesperrtem Abschnitt ({})", ctx());
        }
    }
    // Was in einem geschützten Abschnitt liegt, steht nirgends lesbar auf der Platte.
    let mut secret = vec![];
    for s in app.lib.notebooks.iter().flat_map(|n| &n.sections).filter(|s| app.protected(s.id)) {
        secret.extend(s.pages.iter().map(|p| p.title.clone()));
    }
    for title in secret.iter().filter(|t| t.starts_with("ZUFALL-")) {
        assert!(!on_disk(dir, title), "{title} liegt lesbar auf der Platte ({})", ctx());
    }
}

fn random_run(seed: u64, steps: usize, with_crypto: bool) {
    let (mut app, dir) = start(&format!("zufall{seed}"));
    let mut rng = Rng(seed);
    let mut log: Vec<String> = vec![];
    let mut counter = 0;
    for step in 0..steps {
        let sections = app.lib.notebooks[0].sections.len();
        let s = rng.below(sections);
        let sid = app.lib.notebooks[0].sections[s].id;
        let locked = app.is_locked(sid);
        let op = rng.below(if with_crypto { 10 } else { 6 });
        match op {
            0 | 1 if !locked => {
                counter += 1;
                app.go(0, s, 0);
                app.add_page(0, &format!("ZUFALL-{seed}-{counter}"));
                log.push(format!("neu in {s}"));
            }
            2 if !locked && !app.lib.notebooks[0].sections[s].pages.is_empty() => {
                let p = rng.below(app.lib.notebooks[0].sections[s].pages.len());
                app.delete_page(0, s, p);
                log.push(format!("löschen {s}/{p}"));
            }
            3 if !app.lib.trash.is_empty() => {
                let i = rng.below(app.lib.trash.len());
                app.restore(i);
                log.push(format!("zurückholen {i}"));
            }
            4 if !locked && !app.lib.notebooks[0].sections[s].pages.is_empty() => {
                let p = rng.below(app.lib.notebooks[0].sections[s].pages.len());
                let to = rng.below(sections);
                if app.move_page((0, s, p), (0, to)) {
                    log.push(format!("verschieben {s}/{p} -> {to}"));
                }
            }
            5 => {
                save(&mut app);
                let back = reload(&dir.0);
                let count = |l: &Library| l.notebooks.iter().flat_map(|n| &n.sections).map(|s| s.pages.len() + s.sealed.len()).sum::<usize>();
                assert_eq!(count(&back), count(&app.lib), "Seitenzahl nach Neuladen ({})", log.join(" | "));
                log.push("speichern+laden".into());
            }
            6 | 7 if !locked && !app.protected(sid) => {
                app.set_password(sid, "pw");
                log.push(format!("schützen {s}"));
            }
            8 if !locked && app.protected(sid) => {
                app.lock_section(sid);
                log.push(format!("sperren {s}"));
            }
            9 if locked => {
                assert!(app.unlock(sid, "pw"), "Entsperren schlug fehl ({})", log.join(" | "));
                log.push(format!("entsperren {s}"));
            }
            _ => {}
        }
        save(&mut app);
        check_invariants(&app, &dir.0, step, &log);
    }
}

#[test]
fn random_sequences_keep_the_library_consistent() {
    let crypto = crypto_works();
    for seed in [1u64, 7, 42, 2026] {
        random_run(seed, 60, crypto);
    }
}

#[test]
fn a_page_changed_from_outside_comes_back_as_a_conflict_page() {
    let (mut app, dir) = start("konflikt");
    save(&mut app);
    let before = titles(&app, 0);
    let id = app.lib.notebooks[0].sections[0].pages[0].id;
    let file = dir.0.join(format!("bibliothek/seiten/{id}.json"));
    let mut theirs = app.lib.notebooks[0].sections[0].pages[0].clone();
    theirs.title = "Vom anderen Rechner mit einem recht langen Titel".into();
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(&file, serde_json::to_vec(&theirs).unwrap()).unwrap();
    app.lib.notebooks[0].sections[0].pages[0].title = "Meine Fassung".into();
    save(&mut app);
    let after = titles(&app, 0);
    assert_eq!(after.len(), before.len() + 1);
    assert!(after[1].starts_with("Vom anderen Rechner") && after[1].contains("(Konflikt"), "{after:?}");
    assert_eq!(after[0], "Meine Fassung");
    // The new page has its own number and is saved with the next round.
    assert_ne!(app.lib.notebooks[0].sections[0].pages[1].id, id);
    save(&mut app);
    assert_eq!(reload(&dir.0).notebooks[0].sections[0].pages.len(), after.len());
}
