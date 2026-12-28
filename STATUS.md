# Stand: Stabilitätsplan

Arbeitsstand für die Umsetzung des Plans „Stabilität, Härtung und Randfälle“ (Projektdatei `Stabilitaetsplan.md`, Stand 22.12.2026). Wird in jedem Paket-PR fortgeschrieben.

> **Hinweis (28.12.2026):** Dieser Abschnitt ist ein Zwischenstand vom 27.12. Seither sind #377 (In-App-Updates, jetzt auch unter Linux und Windows), die Windows-Pakete und alle Issues geklärt; die Version ist 1.0.1 oder neuer (siehe CHANGELOG.md).

## Vorprüfung (27.12.2026, historisch)
- Zurückgestellte Issues #198, #21, #177, #12: bereits geschlossen und gemergt.
- Offener PR: **#377 In-App-Updates** (mergebar, nicht gemergt). Wartet auf Mac-Test des Nutzers; das Repo müsste dafür kurz öffentlich sein. Berührt `Cargo.toml`, `main.rs`, `app.rs`, `prefs.rs`, `macos.rs` (Überschneidung mit späteren Paketen, siehe Plan).
- Windows-Paket (eigener Thread, „review-bereit“, Sitzung offline): Exe startet auf PCs ohne OpenGL 2.0 nicht (`egui_glow requires opengl 2.0+`). Entscheidung offen: Grafiktreiber oder Mesa-Software-OpenGL als zweites Paket (wartet auf Ja des Nutzers).
- Offene Issues sonst: #1–#5 (Mac-Durchklicken), #136, #137, #178, #179, #180, #371.

## Pakete
| Paket | Inhalt | Stand |
|---|---|---|
| 1 | 5.1 Testkorpus; 1.3, 1.5, 1.10, 1.11, 2.1, 3.2, 3.5, 4.2 | gemergt (#378) |
| 2 | 1.1, 1.2, 1.7, 3.1, 3.3, 3.4 | gemergt (#379) |
| 3 | 1.4, 1.6, 1.9, 2.3, 2.5, 2.6, 4.1, 4.4, 4.5 | gemergt (#380) |
| 4 | 2.2, 2.4, 1.8, 4.3 | 2.4, 1.8, 4.3 gemergt (#381); 2.2 bewusst offen (siehe unten) |
| 5 | 5.3 Fehlerverlauf | gemergt (#382) |
| 6 | 5.2 Zufallsfolgen | gemergt (#383) |
| 7 | Reste: ZIP-Vollsicherung, zweite Tagessicherung, Zeichen-/Byte-Audit | gemergt (#384) |
| 8a | `seal_page` ohne Panic (2.4) | gemergt (#387) |
| 8b | Rechnername in `sperre`, Warnung bei Sync-Ordnern (1.8) | gemergt (#388) |
| 8c | Konflikt als Seite „(Konflikt)“ (1.8) | gemergt (#389) |
| 8d | echter HTML-Leser im Importer (4.1) | umgesetzt, PR offen |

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

## Paket 2: Was geändert wurde
- 1.1 `index.json.bak` wird bei jeder Änderung der Struktur angelegt. Ist `index.json` nicht lesbar: erst `.bak`, dann die jüngste lesbare Tagessicherung (Seiten, die noch auf der Platte liegen, sind neuer und gewinnen). Die beschädigte Datei bleibt als `index-defekt-<zeit>.json`. Meldung beim Start.
- 1.2 `Store::save` schreibt weiter, wenn eine Seite scheitert; der Index wird nur ersetzt, wenn alle Seiten geschrieben sind, und nichts wird gelöscht. Statusleiste zeigt „Nicht gespeichert“ mit Uhrzeit; nach dem dritten Fehlschlag Rettungskopie in `Notizbuch-Rettung` im Systemordner für Temporäres; beim Beenden mit offenem Fehler Rückfrage.
- 1.7 Nicht lesbare Seiten: Datei bleibt, Kopie in `seiten/.defekt/`, Seite zeigt Hinweis (schreibgeschützt) und „Rohtext als neue Seite öffnen“.
- 3.1 `safety::guard` und `spawn_guarded` für Threads (Git, OCR) und Rückrufe in `macos.rs`; Absturzschleife: Marke `start-seite` verhindert, dass die zuletzt geöffnete Seite nach einem Absturz beim Start wieder geöffnet wird.
- 3.3 `Page::sanitize` beim Laden (leere Tabellen, leerer Text, Striche ohne Punkte, NaN/absurde Größen, Pfeile zu fehlenden Notizen).
- 3.4 `clampf` ersetzt die `clamp`-Aufrufe mit veränderlichen Grenzen (Übersicht, Graph, Render, Formelsatz). Nicht umgesetzt: Audit der Zeichen-/Byte-Indizes mit Emoji-Tests (kommt in Paket 3 zu 4.1 hinzu).

## Paket 3: Was geändert wurde
- 1.4 Doppelte Seitennummern werden beim Laden neu vergeben (die erste behält ihre); „Bibliothek prüfen“ meldet doppelte Nummern, verwaiste Seitendateien, fehlende eingebettete Seiten.
- 1.6 Zeigt `ort.txt` auf einen fehlenden Ordner, fragt die App beim Start (erneut versuchen / anderen Ordner wählen / mit leerer Bibliothek starten, ohne den Verweis zu ändern).
- 1.9 Tagessicherung wird nach dem Schreiben zurückgelesen (nicht lesbar: wieder gelöscht), entsteht auch bei laufender App beim Datumswechsel; Bericht nennt das Alter der letzten Sicherung. Nicht umgesetzt: ZIP-Vollsicherung mit Bildern als Wochenaufgabe (bleibt offen).
- 2.3 Kennwort wird wie getippt, dann als NFC, dann als NFD versucht (neue Abhängigkeit `unicode-normalization`).
- 2.5 „Bibliothek prüfen“ nennt Abschnitte mit nicht lesbaren Seiten und Seiten, die beim Entsperren verschlossen blieben.
- 2.6 Ein globales Schloss für Git-Aufgaben, Fehler beim Aufräumen der Arbeitskopie werden gemeldet, Git wird auch unter `/opt/homebrew/bin` und `/usr/local/bin` gesucht; `/usr/bin/git` nur, wenn die Entwicklerwerkzeuge da sind.
- 4.1 Gemeinsame Kodierungserkennung (UTF-8, UTF-16 mit Marke, Windows-1252) für `.md`, `.txt`, `.html`, CSV; Obergrenzen (5000 Blöcke, 20 000 Zeilen, 200 Spalten) mit Hinweis im Text; Sammelimport nennt die nicht lesbaren Dateien. Nicht umgesetzt: Regex-Parser durch echten HTML/XML-Parser ersetzen.
- 4.4 `safety::portable_name` (reservierte Windows-Namen, Punkt/Leerzeichen am Ende) und `name_key` (Groß/Klein und NFC/NFD gelten als gleich) für Git, Markdown-Ordner, ZIP und PDF-Export.
- 4.5 Verlaufsabstand mit `abs()` (Uhr springt zurück). Nicht umgesetzt: zweite Tagessicherung, wenn die letzte deutlich älter als die Bibliothek ist.

## Paket 4: Was geändert wurde
- 2.4 `Key::try_derive`, `Key::try_seal`, `Lock::try_new`, `crypto::try_new_salt`: Fehler der Systemfunktionen (Zufall, PBKDF2, AES) führen nicht mehr zum Absturz. Kennwort setzen/ändern und Bibliothekskennwort legen den neuen Schlüssel zuerst an und ändern bei Fehler nichts (auch nicht den alten Schutz); Speichern und Verschlüsseln von Dateien melden den Fehler je Seite. Test: beschädigte, abgeschnittene, leere und fremd verschlüsselte Daten lassen sich nie öffnen. Nicht umgestellt: `seal_page` beim Sperren und Verschieben (dort bleibt das Panic, das die Rettungskopie auslöst) und `derive`/`seal` in Tests.
- 1.8 Je Seitendatei merkt sich die App Größe und Änderungszeit. Wurde sie von außen geändert (Sync-Dienst, zweiter Rechner), kommt die fremde Fassung vor dem Überschreiben nach `seiten/.konflikt/`, die Statusleiste meldet es. Lässt sich der Datenordner gar nicht sperren, warnt die App beim Start. Nicht umgesetzt: Rechnername in `sperre`, Warnung bei Sync-Ordnern, eigene Fassung als zusätzliche Seite „(Konflikt)“.
- 4.3 Linux: Standardordner `$XDG_DATA_HOME/Notizbuch` bzw. `~/.local/share/Notizbuch`; liegt die Bibliothek noch im Mac-Pfad, fragt die App einmal, ob sie kopiert werden soll (der alte Ordner bleibt). `NOTIZBUCH_DATEN` verlegt den Ordner zum Testen, `APPDATA` gilt weiter (und ist unter Windows der übliche Ort). Mac unverändert.

## Paket 5: Was geändert wurde
- 5.3 `safety::note_err(result, "was")` merkt Fehler, die die Arbeit nicht stoppen sollen (Entfernen und Kopieren von Seitendateien, alte Sicherungen, entschlüsselte Kopien, Umwandeln von Dateien beim Verschlüsseln, `index.json.bak`), und „Bibliothek prüfen“ zeigt die letzten sechs. Fehlende Dateien zählen nicht. Noch nicht umgestellt: die übrigen `let _ =` bei reinem `create_dir_all`/Aufräumen von Testdateien.

## Paket 6: Was geändert wurde
- 5.2 `flows.rs::random_sequences_keep_the_library_consistent`: vier feste Seeds mit je 60 zufälligen Schritten (Seite anlegen, löschen, zurückholen, verschieben, speichern und neu laden, Abschnitt schützen, sperren, entsperren). Nach jedem Schritt: Seitennummern eindeutig, keine lesbaren Seiten in gesperrten Abschnitten, Titel aus geschützten Abschnitten nirgends lesbar auf der Platte, Seitenzahl nach Neuladen gleich. Ohne funktionierende Verschlüsselung (Stub auf der VM) laufen nur die Schritte ohne Schutz. Keine Fehler gefunden. Nicht enthalten: Undo/Redo und Kennwortwechsel in der Folge.

## Paket 7: Was geändert wurde
- ZIP-Vollsicherung (aus 1.9): `bulk::weekly_zip` legt je Kalenderwoche `sicherungen/voll-JJJJ-Www.zip` an (mit Bildern und Anhängen, geschützte Abschnitte bleiben verschlüsselt), liest sie vor dem Ablegen zurück, behält die letzten vier, läuft im Hintergrund beim Start und beim Datumswechsel. Über 1 GB Bilder und Anhänge unterbleibt sie (steht im Fehlerverlauf).
- Zweite Tagessicherung (aus 4.5): Wurde die Bibliothek mehr als 6 Stunden nach der heutigen Sicherung noch geändert, entsteht beim nächsten Start bzw. Datumswechsel `<Tag>-spaeter.json` (wird ersetzt, nicht gehäuft; fällt mit der Tagessicherung aus der Aufbewahrung).
- Zeichen-/Byte-Audit (aus 3.4): Test über Eingabe-, Such-, Link-, Import- und Formatfunktionen mit Umlauten, kombinierenden Zeichen, Emoji, RTL, Nullbreit-Zeichen und 100 000 Zeichen, mit allen Cursorpositionen. Keine Panics gefunden, daher keine Änderung am Code.

## Paket 8a: Was geändert wurde
- 2.4 (Rest): `store::try_seal_page`. Vor dem Löschen einer Seite, eines Abschnitts oder Notizbuchs und vor dem Sperren prüft `App::crypto_ok`, ob die offenen Schlüssel verschlüsseln können; sonst Meldung und nichts wird geändert. `sealed_copy` (Sicherung, Rettungskopie) lässt eine nicht verschlüsselbare Seite weg statt zu paniken oder sie lesbar zu schreiben; die Git-Sicherung behält die letzte gute Datei. `seal_page` selbst behält ein `expect` für den (nach der Prüfung praktisch ausgeschlossenen) Fehler mitten in einer Folge.

## Paket 8b: Was geändert wurde
- 1.8 (Rest): `sperre` enthält jetzt Rechnername und Startzeit. Stand beim Start ein anderer Rechner darin, meldet die App es; liegt der Datenordner in einem erkennbaren Sync-Ordner (iCloud Drive, Dropbox, OneDrive, Google Drive, Syncthing, Nextcloud, Cloud-Ordner), gibt es eine Warnung.

## Paket 8c: Was geändert wurde
- 1.8 (Rest): Wurde eine unverschlüsselte Seitendatei von außen geändert, kommt deren Fassung als eigene Seite „<Titel> (Konflikt hh:mm)“ direkt hinter die Seite (neue Nummer, eigene Notiznummern); die Kopie in `seiten/.konflikt/` bleibt zusätzlich. Verschlüsselte Seiten: nur die Kopie.

## Paket 8d: Was geändert wurde
- 4.1 (Rest): `src/htmlparse.rs` liest HTML in einen Baum (Anführungszeichen mit `>` in Attributen, Kommentare, Skripte als Rohtext, benannte und numerische Zeichen, nicht geschlossene und überkreuzte Tags, Tiefe begrenzt) statt per Regex; `importer::html_blocks` läuft darauf (verschachtelte Listen und Tabellen, `<pre>`, Überschriften, Titel). Nicht umgestellt: DOCX und XLSX lesen ihr XML weiter per Regex (mit Größen- und Zeilengrenzen und Tests mit beschädigten Dateien).

## Was noch offen ist
- 2.2 Kennwortwechsel (siehe unten, braucht eigenen Auftrag).
- DOCX/XLSX mit echtem XML-Leser (4.1), falls je nötig.
- Alles in `MAC-TESTS.md`, PR #377 (In-App-Updates) und die Windows-Prüfungen.

## 2.2 Kennwortwechsel: geprüft, nicht umgebaut
Der Wechsel geht heute über „kein Kennwort“: Seiten und Dateien liegen zwischen zwei Speichervorgängen kurz im Klartext auf der Platte. Daten gehen dabei nicht verloren (nur die Vertraulichkeit leidet bei einem Absturz genau in dieser Lücke). Ein Umbau auf direktes Neuverschlüsseln hätte keine atomare Reihenfolge: Index (Salt) und Seiten sind getrennte Dateien; bei einem Absturz dazwischen wären Seiten mit dem neuen Schlüssel verschlüsselt, während der Index noch das alte Kennwort prüft, oder umgekehrt. Das wäre ein Datenverlust-Risiko und ließe sich ohne Mac-Test nicht absichern. Vorschlag, falls gewünscht: vorübergehend beide Sperren im Index führen (`lock` und `lock_next`) und beim Entsperren je Seite beide Schlüssel versuchen. Das ist ein eigener, größerer Auftrag.

## Nicht geprüft
Nur Linux-VM (`cargo test`, `cargo check --target aarch64-apple-darwin`). Mac-Punkte stehen in `MAC-TESTS.md`.

## Windows-Test auf echtem PC (28.12.2026)
- Paket Notizbuch-v1.0.0-windows-x64.zip: SHA-256 stimmt, Exe startet auf Windows 11 mit normalem Grafiktreiber (kein Mesa nötig).
- Geprüft: neue Seite (Strg+N), Tippen mit Umlauten und €, Autosave nach %APPDATA%\Notizbuch, Rechtsklick-Menü, Suche (Strg+F).
- Behoben: Ribbon-Symbole fehlten (SF Symbols gibt es nur am Mac): Ersatzzeichen; Strg+F, Strg+S und Strg+1–9 waren durch ⌃⌘-Kurzbefehle belegt (jetzt Strg+Umschalt); Tastensymbole ⌘⌥⇧⌃ erscheinen als Strg/Alt/Umschalt.
- Nicht geprüft: Kennwort-Verschlüsselung per Oberfläche (kein Test-Kennwort eingegeben; Krypto-Tests laufen in cargo test), Export/Import, Bildschirmleser (#136/#137).
- cargo test unter Windows: 171 ok, 2 Fehler in gitsync (Git ist auf dem Test-PC nicht installiert).
## Linux-Paket im Release-Job

- `scripts/build-linux.sh` baut `dist/Notizbuch-v<Version>-linux-x64.tar.gz` (+ `.sha256`) mit Programm, Symbol, `.desktop`, `installieren.sh`.
- `release.yml` hat einen `linux`-Job (ubuntu-latest, Tests, Bau, Upload). Er lief noch nie in GitHub; erster Lauf beim nächsten Tag. Lokal auf der stud-VM getestet: Bau, Paketinhalt, Installationsskript, Start unter Xvfb (Daten landen in `~/.local/share/Notizbuch`).
- Strg-Kürzel, Ersatzsymbole und XDG-Datenordner kamen schon mit #385 und #381. Automatische Updates (#377) gibt es unter Linux noch nicht.

## Windows-Release 1.0.1 (28.12.2026)
- `cargo test --locked --release` unter Windows 11: 189 ok, 0 Fehler (Git installiert; der Sperrdatei-Test liest erst nach dem Loslassen, weil Windows-Sperren zwingend sind).
- In-App-Update unter Windows: `Notizbuch.exe` wird umbenannt (alt.exe im Arbeitsordner), die neue an ihre Stelle gelegt, Neustart und Aufräumen über einen PowerShell-Helfer. Zip wird mit `tar.exe` entpackt. Nicht auf einem echten Update-Lauf ausprobiert (erst möglich, wenn nach 1.0.1 eine neuere Version erscheint).
- `scripts\release-windows.ps1` baut, testet, packt und hängt Zip und Prüfsumme an den bestehenden Release (`--clobber`, "Latest" bleibt).