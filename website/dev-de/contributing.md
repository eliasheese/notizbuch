# Mitwirken

Danke für deine Hilfe. Diese Seite ist die Entwicklersicht auf `CONTRIBUTING.md`: wie man baut, testet, eine Änderung aufbaut und sie zum Merge bringt.
Notizbuch ist freie Software unter GPL-3.0-or-later; mit deinem Beitrag stimmst du zu, dass er unter dieser Lizenz steht.
Es gilt der [Verhaltenskodex](../../CODE_OF_CONDUCT.md). Melde Sicherheitslücken nicht öffentlich, sondern privat (siehe [SECURITY.md](../../SECURITY.md)).

## Was das Projekt ist (und was nicht)

Eine lokale Notiz-App für macOS im Geist von OneNote, mit Aussehen und Verhalten einer echten Mac-App. Ein Nutzer, keine Server, keine Konten.
Funktionen müssen **ohne Apple-Developer-Account, Server oder Bezahldienst** gehen. Übernimm keine Namen, Logos, Symbole oder Texte anderer Produkte.

## Voraussetzungen

- [Rust](https://rustup.rs) (stable). Das Crate nutzt Edition 2021 und `eframe = 0.29.1`.
- **macOS (Apple Silicon):** Kommandozeilenwerkzeuge von Xcode (`xcode-select --install`).
- **Linux:** die üblichen Entwicklungspakete für Fenster und Grafik (X11 oder Wayland, OpenGL). Linux ist ein Entwicklungsstand: Was nur macOS betrifft, ist ein Platzhalter. Siehe `docs/LINUX.md`.
- Optional: Python 3 für den Website-Bau; `gh` für Pull Requests.

## Bauen

```sh
cargo build --release            # Programm bauen
sh scripts/build-mac.sh          # Notizbuch.app (arm64, ad-hoc signiert) im Wurzelordner
sh scripts/build-linux.sh        # Linux-Paket in dist/
sh scripts/lokal-aktualisieren.sh   # am Mac: main holen, testen, bauen, nach /Applications legen
```

Die Versionsnummer steht nur in `Cargo.toml`; die Bauskripte übernehmen sie von dort. Debug-Builds nutzen `opt-level = 1` (Abhängigkeiten 2), damit die App benutzbar bleibt.

## Testen

```sh
cargo test                       # alle Tests
cargo check --target aarch64-apple-darwin   # den macOS-Code von Linux aus auf Übersetzbarkeit prüfen
```

- Tests sind Unit-Tests neben dem Code. Größere Sammlungen: `src/robust.rs` (kaputte und abgeschnittene Daten jeder Dateiart) und `src/web/tests.rs`.
- Die Verschlüsselung nutzt am Mac CommonCrypto und sonst reine Rust-Bausteine; beide erzeugen dieselben Bytes. Wer `crypto.rs` ändert, lässt die Krypto-Tests auf beiden laufen.
- **Änderungen am Formeleditor brauchen Tests.** Er gilt als fertig.
- **Änderungen an der Oberfläche brauchen ein Bildschirmfoto** neben der bestehenden Oberfläche:
  ```sh
  sh scripts/shot.sh /tmp/shot.png --light --do "move:900,600|do:prefs|move:900,600"
  ```
  Der Modus `--screenshot` speichert nie und zeigt Beispieldaten oder `--library datei.json`. Koordinaten im Bildschirmfoto sind Pixel (2880×1800), `--do` erwartet Punkte (1440×900); zwischen Aktionen `move:`-Schritte als Wartezeit einfügen.
- Was sich nur am Mac prüfen lässt, kommt im selben Pull Request mit Issue- oder PR-Nummer in `MAC-TESTS.md`.

### Echte Notizen nie anfassen

`~/Library/Application Support/Notizbuch/` enthält die Notizen des Nutzers. Zum Testen nur Kopien: `APPDATA=/pfad/test` verlegt den Datenordner nach `/pfad/test/Notizbuch`. Vor dem Öffnen der App mit `pgrep -fl Notizbuch.app` prüfen, ob schon eine läuft, und eine laufende nie ungefragt beenden.

## Ablauf

1. **Issue finden oder anlegen.** Aufgaben sind GitHub-Issues; für neue Ideen die Labels `bereich:…` und `größe:…` nutzen.
2. **Branch** von `main`: `aufgabe/<Nummer>-kurzname`. Nie direkt auf `main` arbeiten.
3. **Änderung machen** nach den Regeln unten.
4. **`cargo test`** lokal ausführen. Die CI-Workflows sind derzeit abgeschaltet, um Build-Minuten zu sparen; es zählt also das lokale Ergebnis.
5. **Pull Request** mit der Vorlage (`.github/pull_request_template.md`) öffnen: was sich aus Sicht des Nutzers ändert, `Closes #<Nummer>`, was du geprüft hast und was du **nicht** ausprobiert hast.
6. **Squash-Merge**, sobald der Maintainer zustimmt.

Eine Änderung ist *fertig*, wenn `cargo test` besteht, `sh scripts/build-mac.sh` baut, Änderungen an der Oberfläche im Bildschirmfoto angesehen wurden und der Pull Request ehrlich sagt, was nicht ausprobiert wurde.

## Regeln für Änderungen

**Datenmodell**
- Jedes neue Feld bekommt `#[serde(default)]` (und wo sinnvoll `skip_serializing_if`), damit alte Bibliotheken lesbar bleiben. Felder veröffentlichter Formate nie umbenennen oder entfernen.
- Schreibe nie in eine Datei ohne den atomaren Helfer `store::write_atomic`. Lösche oder überschreibe nie unbekannte oder nicht lesbare Dateien.

**Geschützte Abschnitte** (siehe [Architektur](architecture.md#geschützte-abschnitte-und-verschlüsselung))
- Geschützte Seiten bleiben auf der Platte, in Sicherungen, im Verlauf, im Papierkorb, in Vorlagen und in Exporten verschlüsselt.
- Lies Bilder und Anhänge über `store::read_file` oder `App::plain_path`.

**Oberfläche**
- Halte dich an die Apple Human Interface Guidelines: Aufbau, Begriffe, Abstände, Kurzbefehle, Dialoge wie in einer echten Mac-App; native Menüs und Kontextmenüs; SF Symbols.
- Nutze die Bausteine aus `mac.rs` und Farben aus `mac::pal()` / `style.rs`. Keine eigenen Farben, Radien oder Schriften. Hell und Dunkel müssen beide stimmen.
- Animiere: Ein- und Ausblenden, Aufklappen, Wechsel und Hover nutzen `mac::anim` und `mac::ease_out`; harte Schnitte vermeiden.
- Halte die Oberfläche aufgeräumt: Selten Gebrauchtes kommt in Untermenüs oder Einstellungen.
- Texte im Code sind deutsch; den englischen Text in die Tabelle in `lang.rs` eintragen.

**Codestil**
- Am umgebenden Code orientieren. Kein `cargo fmt` über ganze Dateien. Ein vorhandenes UTF-8-BOM erhalten.
- egui-Stolperfallen: `lost_focus()` abfragen, bevor man im selben Bild `request_focus()` aufruft; `with_layout(right_to_left)` nimmt die ganze Resthöhe, in Dialogen deshalb `allocate_ui_with_layout`.

**Lizenzen**
- Neuer Fremdcode oder neue Schriften brauchen eine kompatible Lizenz und einen Eintrag in `LIZENZEN.txt` / `THIRD-PARTY-LICENSES.md` (`sh scripts/third-party.sh` erzeugt Letztere neu).

## Dokumentation

- **Bedienungsanleitungen** stehen in `docs/` (Deutsch) und in der Hilfe der App (`assets/anleitungen.txt`).
- **Die Entwicklerdokumentation** ist die Quelle des Website-Bereichs *Für Entwickler*: Englisch in `docs/developer/`, die deutsche Fassung in `website/dev-de/`. Änderst du ein Dateiformat, die Plugin-Schnittstelle oder die Struktur, passe die passende Seite **in beiden Sprachen** im selben Pull Request an.
- Jede Version hat in `CHANGELOG.md` einen Abschnitt mit demselben Text auf GitHub; das Format steht in `docs/RELEASE-NOTES.md`.

## Website

Die Seite in `website/` ist statisches HTML, erzeugt von einem Skript:

```sh
python3 website/build.py          # alle Seiten neu erzeugen (Deutsch und Englisch)
python3 -m http.server -d website # Vorschau unter http://localhost:8000
```

- Die deutschen Seiten sind in `build.py` festgelegt; Englisch kommt aus `website/i18n/en.json` (Schlüssel = deutscher Text). Ein neuer deutscher Text ohne Eintrag lässt den Bau mit einer Liste der fehlenden Texte scheitern.
- Die *Für-Entwickler*-Seiten entstehen aus Markdown: Englisch aus `docs/developer/*.md`, Deutsch aus `website/dev-de/*.md` (gleiche Dateinamen, gleiche Gliederung). Die Seitenliste steht in der Tabelle der jeweiligen `README.md`. Markdown ändern, neu bauen, die erzeugten HTML-Dateien einchecken. Der Bau bricht ab, wenn eine Sprache eine Seite oder eine Überschrift weniger hat als die andere. Links zwischen Seiten sind gewöhnliche Markdown-Links (`format-nbskin.md`); der Bau macht Website-Links daraus. Links nach `../../src/...` werden zu Links auf die Datei bei GitHub.
- Unterstütztes Markdown: Überschriften, Absätze, Listen, Tabellen, Zitate, eingezäunter Code, Inline-Code, fett, kursiv, Links. Kein rohes HTML.
- Die erzeugten `.html`-Dateien gehören zusammen mit ihren Quellen ins Commit. Der Bau ist deterministisch; ein erneuter Bau ohne Änderungen muss das Repository sauber lassen.

## Releases

Nur Maintainer: Version in `Cargo.toml` erhöhen, den Abschnitt in `CHANGELOG.md` ergänzen, mergen, `vX.Y.Z` taggen und die Release-Skripte (`release-mac.sh`, `release-linux.sh`, `release-windows.ps1`) ausführen. Beitragende müssen für ein Release nichts tun.
