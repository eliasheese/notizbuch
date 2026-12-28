<div align="center">

# Notizbuch

**Deine Notizen auf dem Mac – vertraut aufgebaut, ganz ohne Konto und Cloud.**

Notizbücher, Abschnitte und Seiten. Schreiben, zeichnen, rechnen, Formeln setzen. Alles bleibt auf deinem Rechner.

![Notizbuch](docs/screenshot.png)

</div>

## Warum Notizbuch?
- **Privat:** Keine Anmeldung, kein Server, keine Werbung, keine Datenübertragung. Deine Notizen liegen als Dateien auf deinem Mac.
- **Vertraut:** Notizbücher › Abschnitte › Seiten, Notizfelder frei auf der Seite – ein bewährter Aufbau, schnell verstanden.
- **Wie eine Mac-App:** Native Menüleiste, Kontextmenüs und Kurzbefehle, helles und dunkles Aussehen, sanfte Übergänge.
- **Mit starkem Formeleditor:** Formeln tippst du als Text (UnicodeMath-Schreibweise), ohne LaTeX zu kennen.
- **Schnell und klein:** Eine einzelne App in Rust, keine Browser-Hülle.

## Funktionen
| | |
|---|---|
| **Ordnen** | Notizbücher, Abschnitte, Seiten und Unterseiten, Favoriten, Farben, Seitenvorlagen, Papierkorb (60 Tage) |
| **Schreiben** | Notizfelder frei platzieren, Überschriften, Listen, Aufgaben mit Kästchen, Tags, Links zwischen Seiten mit `[[…]]`, Tages- und Wochennotizen |
| **Formeln und Rechnen** | Formeleditor, Funktionsgraphen, Kopfrechnen im Text (`12*3=`), Einheiten, Gleichungen, Tabellen mit Tabellenkalkulations-Formeln |
| **Zeichnen** | Stift, Bleistift, Marker, Radierer, Formenerkennung, Lasso |
| **Medien** | Bilder, PDF-Ausdrucke, Anhänge, Tonaufnahmen |
| **Finden** | Suche über alle Notizen, auch bei Tippfehlern und im Text von Bildern; gemerkte Suchen |
| **Schützen** | Abschnitte mit Kennwort verschlüsseln (AES-256), tägliche Sicherungen, Versionsverlauf |
| **Weitergeben** | Export als PDF, Markdown, Webseite, Text oder Bild; ein Notizbuch als `.nbbook`-Datei weitergeben; Sicherung mit allen Bildern als ZIP |
| **Erweitern** | Eigene Plugins als einfache Skripte ([Anleitung](docs/PLUGINS.md)) |

Eine ausführliche Bedienungsanleitung steht unter [docs/BEDIENUNG.md](docs/BEDIENUNG.md).

## Installieren
**Voraussetzung:** Mac mit Apple Silicon (M1 oder neuer).

### Variante A: Fertige App laden
1. Unter [Releases](../../releases) die Datei `Notizbuch-vX.Y.Z-arm64.zip` der neuesten Version (liegt sie nicht bei, Variante B) laden und entpacken.
2. `Notizbuch.app` in den Ordner „Programme“ ziehen.
3. Beim ersten Start per **Rechtsklick › Öffnen** starten und die Rückfrage bestätigen.
   Die App ist nicht bei Apple notarisiert, weil dafür ein kostenpflichtiges Entwicklerkonto nötig wäre. macOS fragt deshalb einmalig nach.

### Variante B: Selbst bauen (immer der neueste Stand)
Einmalig [Rust](https://rustup.rs) installieren, das Repo klonen und im Ordner ausführen:

```sh
sh scripts/lokal-aktualisieren.sh
```

Das Skript holt den neuesten Stand, führt die Tests aus, baut die App, legt sie nach „Programme“ und startet sie.
Notizbuch vorher beenden (⌘Q); deine Notizen bleiben unberührt. Mehr dazu in [docs/LOKAL-BAUEN.md](docs/LOKAL-BAUEN.md).

Nur bauen, ohne zu installieren: `sh scripts/build-mac.sh` legt `Notizbuch.app` in den Ordner des Repos.

### Release veröffentlichen (für Entwickler)
Ein Befehl am Mac baut, testet und hängt die App an den GitHub-Release; die App findet sie beim Start als „Update X.Y.Z“:

```sh
sh scripts/release-mac.sh      # einmal vorher: brew install gh && gh auth login
```

Vorher die Version in `Cargo.toml` erhöhen und in `CHANGELOG.md` einen Abschnitt dafür anlegen (die Version muss höher sein als die zuletzt veröffentlichte). Das Skript legt den Release `vX.Y.Z` an, falls es ihn noch nicht gibt, lädt `Notizbuch-vX.Y.Z-arm64.zip` samt `.sha256` hoch (`--clobber`, also beliebig oft wiederholbar) und markiert ihn als „Latest“. `NUR_BAUEN=1` baut und packt nur.

Die Pakete für Linux und Windows entstehen auf den jeweiligen Systemen und hängen am selben Release; es ist egal, welches Skript zuerst läuft (das erste legt den Release an, das Mac-Skript setzt „Latest“):

```sh
sh scripts/release-linux.sh                                          # auf Linux, einmal vorher: gh auth login
powershell -ExecutionPolicy Bypass -File scripts\release-windows.ps1 # auf Windows
```

`NUR_BAUEN=1` baut und packt nur; unter Linux überspringt `TESTS=0` die Tests.

### Linux und Windows
Linux läuft als Entwicklungsstand mit Einschränkungen ([docs/LINUX.md](docs/LINUX.md)). Für Windows gibt es ein Paket (`Notizbuch-vX.Y.Z-windows-x64.zip` in den Releases; Exe entpacken und starten, Daten in `%APPDATA%\Notizbuch`), mit denselben Lücken wie unter Linux.

## Schnellstart
1. **Seite anlegen:** ⌘N.
2. **Schreiben:** Klicke irgendwo auf die Seite und tippe. Jedes Notizfeld verschiebst du am oberen Rand.
3. **Formatieren:** `- ` beginnt eine Aufzählung, `# ` eine Überschrift, `[ ] ` eine Aufgabe; `/` öffnet das Einfügen-Menü.
4. **Seiten verknüpfen:** `[[` tippen und eine Seite wählen; ⌘-Klick öffnet den Link.
5. **Formel:** ⌥= drücken und lostippen.
6. **Suchen:** ⌘F durchsucht alles. ⌘O springt zu einer Seite, ⇧⌘P zeigt alle Befehle.
7. **Schützen:** Rechtsklick auf einen Abschnitt › „Kennwort festlegen“.

Gespeichert wird automatisch.

## Wichtige Kurzbefehle
| Kurzbefehl | Wirkung |
|---|---|
| ⌘N / ⌥⌘N / ⌘T | Neue Seite / Unterseite / Abschnitt |
| ⌘F | In allen Notizen suchen |
| ⌘O | Seite über den Namen öffnen |
| ⇧⌘P | Alle Befehle durchsuchen |
| ⌘[ / ⌘] | Zurück / Vor |
| ⌥= oder ⌥⌘M | Formel einfügen |
| ⌘1 bis ⌘9, ⌘0 | Tags setzen, entfernen |
| ⇧⌘T | Tagesnotiz |
| ⌥⌘L | Geschützte Abschnitte sofort sperren |
| ⌘, | Einstellungen (dort lassen sich Kurzbefehle ändern) |

Alle Kurzbefehle und Eingabehilfen findest du in der App unter **Hilfe**.

## Deine Daten
Alles liegt in `~/Library/Application Support/Notizbuch/`: eine Datei je Seite, dazu Bilder, Anhänge und eine Tagessicherung je Tag in `sicherungen/`.
Das sind normale Dateien, du kannst sie mit Time Machine sichern oder kopieren. Notizbuch löscht oder überschreibt nie Dateien, die es nicht kennt.

## Häufige Fragen
Antworten zu Kennwörtern, Sicherungen, Umzug auf einen neuen Mac und mehr stehen in der [FAQ](docs/FAQ.md).

## Mitwirken
Fehler gefunden oder eine Idee? Lege ein [Issue](../../issues/new/choose) an. Wer am Code mitarbeiten will, findet Aufbau, Gestaltungsregeln und Testwege in [CLAUDE.md](CLAUDE.md).
Offene Aufgaben stehen in den [Issues](../../issues) und in [AUFGABEN.md](AUFGABEN.md), was noch am Mac geprüft werden muss in [MAC-TESTS.md](MAC-TESTS.md).

<!-- fortschritt -->
**Fortschritt:** 162 von 173 Aufgaben erledigt (93 %)

`████████████████████████████░░`
<!-- /fortschritt -->

## Lizenz
Notizbuch ist freie Software unter der [GNU General Public License 3](LICENSE) (oder später). Du darfst sie nutzen, ändern und weitergeben; Abwandlungen müssen unter derselben Lizenz bleiben.
Fremde Anteile (NoteCraft unter MIT, die Schriften Inter und KaTeX unter OFL, Rust-Bibliotheken) sind in [NOTICE](NOTICE), [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) (erzeugt mit `sh scripts/third-party.sh`) und [LIZENZEN.txt](LIZENZEN.txt) aufgeführt; die App zeigt sie unter „Über Notizbuch“ und in den Einstellungen.

Alle genannten Marken (zum Beispiel Apple, macOS, Microsoft, OneNote, Windows, GitHub) gehören ihren jeweiligen Inhabern. Notizbuch ist unabhängig und steht in keiner Verbindung zu ihnen; sie unterstützen oder empfehlen es nicht.
