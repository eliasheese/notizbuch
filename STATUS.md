# Stand: Stabilitätsplan

Arbeitsstand für die Umsetzung des Plans „Stabilität, Härtung und Randfälle“ (Projektdatei `Stabilitaetsplan.md`, Stand 22.12.2026). Wird in jedem Paket-PR fortgeschrieben.

## Vorprüfung (27.12.2026)
- Zurückgestellte Issues #198, #21, #177, #12: bereits geschlossen und gemergt.
- Offener PR: **#377 In-App-Updates** (mergebar, nicht gemergt). Wartet auf Mac-Test des Nutzers; das Repo müsste dafür kurz öffentlich sein. Berührt `Cargo.toml`, `main.rs`, `app.rs`, `prefs.rs`, `macos.rs` (Überschneidung mit späteren Paketen, siehe Plan).
- Windows-Paket (eigener Thread, „review-bereit“, Sitzung offline): Exe startet auf PCs ohne OpenGL 2.0 nicht (`egui_glow requires opengl 2.0+`). Entscheidung offen: Grafiktreiber oder Mesa-Software-OpenGL als zweites Paket (wartet auf Ja des Nutzers).
- Offene Issues sonst: #1–#5 (Mac-Durchklicken), #136, #137, #178, #179, #180, #371.

## Pakete
| Paket | Inhalt | Stand |
|---|---|---|
| 1 | 5.1 Testkorpus; 1.3, 1.5, 1.10, 1.11, 2.1, 3.2, 3.5, 4.2 | umgesetzt, PR offen (siehe unten) |
| 2 | 1.1, 1.2, 1.7, 3.1, 3.3, 3.4 | offen |
| 3 | 1.4, 1.6, 1.9, 2.3, 2.5, 2.6, 4.1, 4.4, 4.5 | offen |
| 4 | 2.2, 2.4, 1.8, 4.3 (einzeln, mit Mac-Test) | offen |
| später | 5.2 Zufallsfolgen, 5.3 Fehlerverlauf | offen |

## Paket 1: Was geändert wurde
- 5.1 `src/robust.rs`: Testkorpus mit beschädigten Varianten von `index.json`, Seitendateien, HTML/Markdown/CSV, DOCX/XLSX/ZIP, ZIP-Sicherung, `fenster.json`, Plugin-Manifest, Bildern. Prüft: kein Panic, Datei bleibt unverändert.
- 1.3 `Library::raise_next_id` beim Laden; Bilder über `store::write_new` (`create_new`, nie überschreiben); Kopiename in `lock.rs` prüft Kollision.
- 1.5 `versions.json`: unlesbare Datei wird nach `versions-defekt.json` verschoben statt überschrieben; atomares Schreiben auch für `fenster.json` und `ort.txt`.
- 1.10 `write_atomic` synchronisiert den Ordner; beim Start werden verwaiste `*.json.tmp`/`.nbp.tmp`/`.txt.tmp` gelöscht.
- 1.11 Exporte (Seite, Sicherung, ZIP, PDF, CSV, Bild, Druck) schreiben atomar.
- 2.1 `.offen/<bilder|dateien>/<datei>`, Rechte 0700, Kopie wird bei älterem Stand neu erzeugt.
- 3.2 `safety::lock_ok` statt `lock().unwrap()` in `macos.rs` und `linuxsys.rs`.
- 3.5 `io::decode_image` (Maße vorab, Speichergrenze, 100 Mio. Pixel); Importdateien höchstens 100 MB.
- 4.2 Markdown-Import lädt Bilder nur unterhalb des Ordners der Datei (Hinweis: Bilder in Geschwisterordnern per `../` werden nun übersprungen).

## Nicht geprüft
Nur Linux-VM (`cargo test`, `cargo check --target aarch64-apple-darwin`). Mac-Punkte stehen in `MAC-TESTS.md`.
