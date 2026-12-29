# Notizbuch

Lokale Notiz-App für macOS (Apple Silicon), in Rust mit egui. Vorbild ist OneNote, gestaltet nach den
Apple Human Interface Guidelines. Ein Nutzer, keine Server, keine Konten.

## Was der Nutzer will
- Antworten auf **Deutsch**; die Oberfläche der App ist deutsch.
- So nah an **OneNote** wie möglich; Bedienung nicht neu erfinden.
- Aussehen und Verhalten wie eine **echte Mac-App** (natives Menü, native Kontextmenüs, weiche Übergänge).
- Der **Formeleditor** ist am wichtigsten und gilt als fertig: nach OneNote/UnicodeMath-Logik, ohne
  LaTeX-Kenntnisse bedienbar. Änderungen daran nur mit Tests.
- Nur, was **ohne Apple-Developer-Account, Server oder Bezahldienst** geht.

## Gestaltung (verbindlich für jede Änderung)
Gilt für alle, auch für Agenten: Nichts davon „mal eben anders“ lösen.
- **Apple Human Interface Guidelines** einhalten: Aufbau, Begriffe, Abstände, Kurzbefehle, Dialoge wie in
  einer echten Mac-App. Native Menüs und Kontextmenüs, SF Symbols.
- **Modern und im bestehenden Stil**: Bausteine aus `mac.rs` und Farben aus `mac::pal()` / `style.rs`
  verwenden, keine eigenen Farben, Radien oder Schriften daneben. Hell und Dunkel müssen beide stimmen.
- **Weiche Übergänge statt harter Schnitte**: Ein- und Ausblenden, Aufklappen, Wechsel und Hover werden
  animiert (`mac::anim`, `mac::ease_out` und die vorhandenen Muster).
- **Aufgeräumte Oberfläche**: Selten Gebrauchtes kommt in Untermenüs oder Einstellungen, nicht in Ribbon
  oder Werkzeugleiste. Hilfslinien, Rahmen und Hinweise bleiben dezent.
- Vor dem Merge per Bildschirmfoto neben die bestehende Oberfläche halten.

## Befehle
```sh
cargo build --release            # bauen
cargo test                       # alle Tests
sh scripts/build-mac.sh          # Notizbuch.app (arm64, ad-hoc signiert) im Wurzelordner
sh scripts/shot.sh /tmp/b.png --light --do "move:900,600|do:prefs|move:900,600"   # Bildschirmfoto
```
Die Version steht nur in `Cargo.toml`; das Bauskript übernimmt sie.

## Echte Daten: nie anfassen
`~/Library/Application Support/Notizbuch/` enthält die Notizen des Nutzers.
- Zum Testen nur Kopien: `APPDATA=/pfad/test` verlegt den Datenordner nach `/pfad/test/Notizbuch`.
- `--screenshot` speichert nichts und zeigt Beispieldaten oder `--library datei.json`.
- Vor `open Notizbuch.app` prüfen, ob schon eine läuft (`pgrep -fl Notizbuch.app`); nie ungefragt beenden.
- `_lokal/` (nicht im Repo) enthält alte Sicherungen mit echten Notizen. Nicht einchecken, nicht löschen.

## Aufbau (`src/`)
| Datei | Inhalt |
|---|---|
| `main.rs` | Start, Fenster, `--screenshot` |
| `app.rs` | Zustand, Laden/Umzug, Autosave, Undo, Kurzbefehle, Suche, Testskript `--do` |
| `model.rs` | Datenmodell: Bibliothek → Notizbücher → Abschnitte → Seiten → Notizfelder |
| `store.rs` | Ablage auf der Platte, eine Datei je Seite, Verschlüsselung der Dateien |
| `crypto.rs` / `lock.rs` | CommonCrypto / Sperren, Entsperren, Kennwörter |
| `canvas.rs` | Seite: Titel, Notizfelder, Absätze, Tabellen, Bilder, Stift |
| `panels.rs` / `ribbon.rs` | Seitenleiste, Listen, Dialoge / Ribbon |
| `commands.rs` | `Cmd`: jede Aktion aus Menüleiste und Kontextmenüs |
| `macos.rs` | alles direkt an macOS (objc2/FFI): Menüs, SF Symbols, Zwischenablage, PDF, Druck, Rechtschreibung, OCR, Audio |
| `mac.rs` / `style.rs` | eigenes Designsystem / Farben, Vorlagen, Schriften |
| `math.rs`, `mathview.rs`, `mathtex.rs`, `mathsyms.rs` | Formelmodell, Satz und Eingabe, LaTeX/MathML, Zeichen |
| `richtext.rs` | Zeichenformatierung, Links |
| `io.rs`, `export.rs`, `render.rs` | Import, Export/Sicherung, Seite → PDF |
| `extras.rs` | Vorlagen, Versionen, Formen, Anhänge, Tabellenwerkzeuge, Tagessicherung |
| `graph.rs`, `prefs.rs` | Funktionsgraph, Einstellungen und Hilfe |

Weiteres: `docs/MECHANICS.md` (woher Farben, Stiftbreiten usw. stammen), `LIZENZEN.txt` (NoteCraft-Anteile
unter MIT, KaTeX-Schriften unter OFL – bei neuen Fremdanteilen ergänzen). Keine Markennamen, Logos oder
kopierten Texte anderer Produkte; eigenen Code schreiben.

## Datenablage
```
~/Library/Application Support/Notizbuch/
  bibliothek/index.json        Struktur, Einstellungen, Papierkorb, Vorlagen, secmeta
  bibliothek/seiten/<id>.json  eine Seite  (.nbp = verschlüsselt)
  bilder/  dateien/            Bilder und Anhänge
  versions.json                Seitenverlauf
  sicherungen/<datum>.json     ganze Bibliothek, eine je Tag
```
- Gespeichert wird alle 2 s, nur Geändertes, atomar (tmp + rename). Unbekannte oder unlesbare Dateien
  werden nie gelöscht oder überschrieben.
- Alte `library.json` wird beim ersten Start umgezogen und als `library-vor-seitenspeicher.json` behalten.
- **Neue Felder immer mit `#[serde(default)]`**, damit alte Bibliotheken lesbar bleiben.

## Verschlüsselte Abschnitte: Regeln
PBKDF2-SHA256, AES-256-CBC + HMAC. Kein Zurücksetzen möglich.
- Gesperrt heißt: `Section.pages` leer, Inhalt in `Section.sealed`.
- Nie eine Seite in einen gesperrten Abschnitt legen (sie würde unverschlüsselt gespeichert).
  Verschieben immer über `App::move_page`.
- Jede neue Stelle, die Seiteninhalt speichert oder kopiert (Verlauf, Papierkorb, Vorlagen, Export,
  temporäre Dateien), muss geschützte Seiten berücksichtigen. Entschlüsselte Kopien nur in `.offen/`.
- Bilder/Anhänge über `store::read_file` bzw. `App::plain_path` lesen, nie direkt.

## Stolperfallen
- `--do`-Schritte laufen nur im Screenshot-Modus (dort wird nicht gespeichert). Zwischen Aktionen
  `move:`-Schritte als Wartezeit einfügen.
- Koordinaten im Bildschirmfoto sind Pixel (2880×1800), `--do` erwartet Punkte (1440×900).
- egui: `lost_focus()` abfragen, bevor man im selben Frame wieder `request_focus()` ruft.
- egui: `with_layout(right_to_left)` nimmt die ganze Resthöhe; in Dialogen `allocate_ui_with_layout`.
- Zweite Fenster (Einstellungen) erscheinen im Screenshot nur dank `set_embed_viewports(true)`.
- Jeder Absatz ist ein eigenes `TextEdit`; Markieren über Absätze hinweg gibt es noch nicht.
- Einige Dateien beginnen mit einem UTF-8-BOM; beim Skript-Bearbeiten erhalten.
- Formeln im Fließtext sind Platzhalterzeichen, die auf `Page.maths` zeigen.
- Der Code baut mit vielen harmlosen Warnungen und ist nicht rustfmt-formatiert: kein `cargo fmt`
  über ganze Dateien, sondern am vorhandenen Stil orientieren.

## Arbeiten mit GitHub
- Aufgaben sind **Issues**; Issue-Nummer = Nummer in `AUFGABEN.md` (1–147, neue ab 174). Der Status steht im Issue.
  „Setz die 13 um“ heißt Issue #13: `gh issue view 13`.
- Nie direkt auf `main` arbeiten: Branch `aufgabe/13-kurzname`, Pull Request mit `Closes #13`,
  CI grün, dann Squash-Merge (nur wenn der Nutzer das will). Branch-Schutz gibt es im kostenlosen
  privaten Repo nicht, die Regel gilt trotzdem.
- Neue Ideen als Issue anlegen (Labels `bereich:…`, `größe:…`), nicht nur in Markdown.
- macOS-Minuten in Actions zählen zehnfach: vor dem Pushen lokal `cargo test`.
- Release: Version in `Cargo.toml` erhöhen, mergen, `git tag vX.Y.Z && git push origin vX.Y.Z`.

## Keine GitHub Actions mehr
Die Workflows (CI, Release „latest“, Fortschritt) sind abgeschaltet (`gh workflow disable`), weil GitHub-Minuten begrenzt sind und Fehler-Mails kamen. Wieder an: `gh workflow enable CI` (usw.).
Was früher automatisch lief, läuft jetzt lokal:
- **Tests und Bau:** `cargo test` (Linux, ohne Crypto-Tests) plus `cargo check --target aarch64-apple-darwin`; am Mac `sh scripts/lokal-aktualisieren.sh` (testet, baut, installiert).
- **Release „latest“:** entfällt; die App entsteht am Mac mit dem Skript. Für ein Release `sh scripts/build-mac.sh` und `gh release create` von Hand.
- **README-Fortschritt und AUFGABEN.md:** `sh scripts/fortschritt.sh` vor dem Commit der Änderung (aktualisiert beide Dateien).
- **MAC-TESTS.md:** wie bisher von Hand im selben Pull Request.
Pull Requests werden ohne CI gemergt, nachdem die Tests lokal grün waren.

## Changelog und Release-Notes
Jede Version hat in `CHANGELOG.md` einen Abschnitt und auf GitHub einen Release-Text mit **gleichem Inhalt und gleicher Gliederung**. Aufbau, in dieser Reihenfolge:
1. **Zusammenfassung** (2 bis 4 Sätze, ein normaler Absatz ohne Überschrift, für Nutzer ohne Fachjargon): worum es im Update geht und was die Hauptfeatures und Hauptänderungen sind, für alle, die nicht die ganze Liste lesen wollen. Bei 2.0.0 beginnt sie mit „Erste vollständige Version“.
2. **Neu**, 3. **Geändert**, 4. **Behoben** (leere Abschnitte entfallen, keine weiteren Zwischenüberschriften; Anleitungen zum Veröffentlichen gehören ins README).
3. **Jeder Eintrag endet mit Verweisen** auf alle zugehörigen Pull Requests, Issues und Commits, in Klammern und mit Komma getrennt: `(#392, #393, abc1234)`. GitHub verlinkt `#Nummer` und Kurz-Hashes im Release-Text selbst. Verweise ermittelst du mit `git log` und `gh pr list --state merged`.

Im CHANGELOG stehen die Abschnitte als `### Neu`, `### Geändert`, `### Behoben` unter der Versionsüberschrift `## [X.Y.Z] – Datum`; die Release-Skripte (`release-mac.sh`, `release-linux.sh`, `release-windows.ps1`) ziehen den Abschnitt der Version heraus und machen daraus `## Neu` usw. Der Release-Text ist also: Zusammenfassung, dann `## Neu`, `## Geändert`, `## Behoben`, Einträge als `- Text (#12, abc1234)`. Die Website liest genau dieses Format (Reiter „Neues“, siehe `docs/RELEASE-NOTES.md`). Bei einem nachträglichen Fix den Abschnitt ändern und `gh release edit vX.Y.Z --notes-file …` ausführen.
```
## [2.3.4] – 31.12.2026
Eine kurze Zusammenfassung in zwei bis vier Sätzen: Worum geht es, was sind die Hauptfeatures?

### Neu
- Eintrag, der sagt, was der Nutzer davon hat (#12, abc1234)
### Geändert
- … (#13, def5678)
### Behoben
- … (#14, 0a1b2c3)
```

## Release checklist
When releasing new features, ALWAYS check:
- **Website:** should the new features also appear on the website (`website/`)? Keep it uncluttered, not every small change belongs there; for major releases it is especially worthwhile.
- **Docs:** is there new documentation needed under `docs/`?
- **English variant:** every change to the website must also be made in the English version (`website/en/`, `website/i18n/`). Never update only the German one.

## Fertig heißt
`cargo test` grün, `sh scripts/build-mac.sh` baut, Änderung an der Oberfläche per Bildschirmfoto
angesehen, und ehrlich gesagt, was nicht ausprobiert wurde.

**Mac-Testliste:** `MAC-TESTS.md` führt alles, was noch auf keinem Mac bestätigt ist. Jede Änderung, die
sich nur am Mac prüfen lässt oder dort noch niemand gesehen hat, bekommt im selben Pull Request einen Eintrag
mit Issue- oder PR-Nummer. Bestätigt der Nutzer etwas, wird der Eintrag gelöscht. Wer um einen Test bittet,
verweist auf die Datei.
