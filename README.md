# Notizbuch

Eine lokale Notiz-App für den Mac, angelehnt an OneNote. Rust + egui, ohne Konto und ohne Server.

<!-- fortschritt -->
**Fortschritt:** 158 von 172 Aufgaben erledigt (91 %)

`███████████████████████████░░░`
<!-- /fortschritt -->

![Notizbuch](docs/screenshot.png)

## Kann
- Notizbücher, Abschnitte, Seiten und Unterseiten; Notizfelder frei auf der Seite
- Formeleditor mit Eingabe wie in OneNote (UnicodeMath), Funktionsgraphen
- Tabellen mit Excel-artigen Formeln (SUMME, WENN, SVERWEIS …), Tags, Stift und Formen, Bilder, PDF-Ausdrucke, Anhänge, Tonaufnahmen
- Suche (auch Text in Bildern), Seitenlinks, Vorlagen, Versionen, Papierkorb
- Verschlüsselte Abschnitte, tägliche Sicherungen, Export nach PDF/Markdown/HTML/Text

## Installieren
**Neuester Stand** (Apple Silicon): einmalig `brew install gh` und `gh auth login`, dann im Ordner des Repos

```sh
sh scripts/update-mac.sh
```

Das Skript macht zuerst selbst `git pull`, holt dann die zuletzt aus `main` gebaute App, legt sie nach „Programme“ und startet sie. Vorher
die App beenden. Die Notizen bleiben unberührt.

**Von Hand:** unter [Releases](../../releases) die `.zip` laden, entpacken, beim ersten Start Rechtsklick →
Öffnen (die App ist nicht notarisiert). „latest“ ist der Stand von `main`, `v…` sind Versionen (Tag
`vX.Y.Z` pushen). Einen Bau ohne Release startet man unter Actions → CI → „Run workflow“; die `.zip`
hängt dann am Lauf.

**Selbst bauen** (Rust über [rustup](https://rustup.rs)):

```sh
sh scripts/build-mac.sh
```

## Entwickeln
Aufbau, Regeln und Testwege stehen in [CLAUDE.md](CLAUDE.md). Aufgaben stehen in den
[Issues](../../issues), eine Übersicht in [AUFGABEN.md](AUFGABEN.md). Was noch am Mac zu
testen ist, steht in [MAC-TESTS.md](MAC-TESTS.md).

Lizenzen fremder Anteile: [LIZENZEN.txt](LIZENZEN.txt).
