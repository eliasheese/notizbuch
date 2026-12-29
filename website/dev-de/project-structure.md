# Projektstruktur

Notizbuch ist eine lokale Notiz-App für macOS (Apple Silicon), in Rust mit [egui](https://github.com/emilk/egui) geschrieben
(`eframe 0.29`). Builds für Linux und Windows gibt es als Entwicklungsstand. Es gibt keine Server, keine Konten und keine Cloud.

## Aufbau des Repositorys

```text
notizbuch/
├─ Cargo.toml, Cargo.lock       das App-Crate; die Version steht nur hier
├─ src/                         der ganze App-Code (rund 44.000 Zeilen, ein Crate)
│  └─ web/                      Live-Webserver (Host-Seite)
├─ webclient/                   WebAssembly-Client des Webservers; dist/ ist eingecheckt
├─ assets/                      Symbole, Schriften, eingebauter Hilfetext, Vorlagen
├─ scripts/                     Skripte zum Bauen, Paketieren, für Releases und Hilfsskripte
├─ docs/                        Dokumentation (deutsche Bedienungsanleitungen; englische Entwicklerdoku in docs/developer/)
├─ website/                     die Produktwebsite (statisches HTML, erzeugt von build.py)
├─ .github/                     Issue-Vorlagen, Pull-Request-Vorlage, (abgeschaltete) Workflows
├─ CLAUDE.md                    Regeln für das Projekt und für KI-Agenten (Deutsch)
├─ CONTRIBUTING.md, CODE_OF_CONDUCT.md, SECURITY.md, LICENSE (GPL-3.0-or-later)
├─ CHANGELOG.md                 Release-Notes je Version (die Seite „Neues“ der Website liest sie)
├─ MAC-TESTS.md                 alles, was noch niemand an einem echten Mac bestätigt hat
├─ AUFGABEN.md, STATUS.md       Aufgabenliste und Stand (erzeugt von scripts/fortschritt.sh)
└─ LIZENZEN.txt, NOTICE, THIRD-PARTY-LICENSES.md
```

## Quelldateien (`src/`)

### Kern

| Datei | Inhalt |
|---|---|
| `main.rs` | Start, Fenster, Kommandozeile (`--screenshot`, `--size`, `--window`, …) |
| `app.rs` | Zustand von `App`, Laden und Umzug, Autosave, Undo, Kurzbefehle, Suche, das Testskript `--do` |
| `model.rs` | Datenmodell: Bibliothek → Notizbücher → Abschnitte → Seiten → Notizfelder (Container); `Settings` |
| `store.rs` | Ablage auf der Platte: `index.json`, eine Datei je Seite, atomares Schreiben, Wiederherstellen, Sperren |
| `crypto.rs`, `lock.rs`, `idle.rs` | Verschlüsselung (CommonCrypto am Mac, sonst reines Rust), Sperren/Entsperren und Kennwörter, automatisches Sperren |
| `safety.rs`, `robust.rs` | Absturzschutz, „Bibliothek prüfen“, Testkorpus „kaputte Daten“ |
| `commands.rs` | `Cmd`: jede Aktion aus Menüleiste und Kontextmenüs; Aufbau der Menüs |
| `structure.rs`, `flows.rs`, `nav.rs` | Verschieben, Löschen, Duplizieren, Archivieren mit Undo; Abläufe ohne Fenster für Tests; Zurück/Vor-Verlauf |

### Oberfläche

| Datei | Inhalt |
|---|---|
| `canvas.rs` | Die Seite: Titel, Notizfelder, Absätze, Tabellen, Bilder, Tinte |
| `panels.rs`, `ribbon.rs`, `palette.rs`, `overview.rs`, `find.rs` | Seitenleiste und Listen, Dialoge, Menüband, Schnellwechsler und Befehlspalette, Kalender und Gliederung, Suchen und Ersetzen |
| `prefs.rs`, `guide.rs` | Einstellungen (Seiten: Allgemein, Schrift, Seiten, Schreiben, Sicherung, Skins, Webserver) und das Hilfefenster |
| `mac.rs`, `style.rs` | Das eigene Designsystem der App (Palette `mac::pal()`, Bedienelemente, Animationshelfer) sowie Farben, Vorlagen, Schriften |
| `skin.rs`, `skinui.rs`, `classic*.rs`, `skindemo.rs` | Skins: Modell, Einstellungsreiter, das Layout „Klassisch“, Beispielbibliothek für Bildschirmfotos |
| `macos.rs`, `linuxsys.rs`, `fd.rs` | Alles, was mit dem System spricht: Menüs, SF Symbols, Zwischenablage, PDF, Druck, Rechtschreibung, Texterkennung, Ton; die Ersatzlösungen für Linux/Windows; Dateidialoge |
| `lang.rs` | Sprache der Oberfläche: deutscher Text im Code, Englisch aus einer Tabelle |

### Inhaltliche Funktionen

| Datei | Inhalt |
|---|---|
| `math.rs`, `mathview.rs`, `mathtex.rs`, `mathsyms.rs`, `solve.rs`, `graph.rs` | Formelmodell, Satz und Eingabe, LaTeX/MathML, Zeichen, Gleichungslöser, Funktionsgraphen. Der Formeleditor gilt als fertig: nur mit Tests ändern |
| `richtext.rs`, `typing.rs`, `complete.rs`, `syntax.rs` | Zeichenformatierung und Links, Schreibhilfen, Vorschläge bei `[[` und `/`, Syntaxfarben |
| `sheet.rs`, `calc.rs`, `chart.rs`, `csv.rs` | Tabellenformeln, Rechnen im Fließtext, Diagramme, CSV |
| `ink.rs`, `diagram.rs`, `tasks.rs` | Tinte glätten, Mindmaps und Ablaufdiagramme, Aufgaben mit Fälligkeit |

### Dateien hinein und heraus

| Datei | Inhalt |
|---|---|
| `io.rs`, `render.rs` | Bilder, PDFs, Aufnahmen, Texterkennung; eine Seite außerhalb des Bildschirms zeichnen für PDF und Druck |
| `importer.rs`, `markdown.rs`, `htmlparse.rs`, `docx.rs` | Import von Text, HTML, Word, Excel, Markdown |
| `export.rs`, `bulk.rs`, `book.rs`, `zip.rs` | Export und Sicherung, Sammelexport, `.nbbook`-Pakete, der kleine ZIP-Leser/-Schreiber |
| `extras.rs`, `gitsync.rs`, `diff.rs` | Vorlagen, Seitenverlauf, Formen, Anhänge, automatische Sicherungen; Git-Repositories; Textvergleich |
| `plugins.rs`, `updater.rs`, `winstate.rs`, `sysfonts.rs` | Plugins, In-App-Updates aus GitHub-Releases, Fensterzustand, installierte Schriften |
| `web/` | Live-Webserver: `server.rs` (HTTP/WebSocket), `session.rs` (eine unsichtbare App je Browser), `auth.rs`, `proto.rs`, `wire.rs` |

## Tests

Tests liegen neben dem Code in `#[cfg(test)]`-Modulen; `src/robust.rs` und `src/web/tests.rs` sind größere Testsammlungen. Einen eigenen Ordner `tests/` gibt es nicht. Siehe [Mitwirken](contributing.md#testen).

## Website

`website/build.py` erzeugt jede Seite der Website auf Deutsch (`website/*.html`) und Englisch (`website/en/*.html`). Der Entwicklerbereich entsteht aus
`docs/developer/*.md` (Englisch) und `website/dev-de/*.md` (Deutsch). Siehe `website/README.md` und [Mitwirken](contributing.md#website).
