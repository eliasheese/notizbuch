# Notizbuch

Eine lokale Notiz-App für den Mac, angelehnt an OneNote. Rust + egui, ohne Konto und ohne Server.

![Notizbuch](docs/screenshot.png)

## Kann
- Notizbücher, Abschnitte, Seiten und Unterseiten; Notizfelder frei auf der Seite
- Formeleditor mit Eingabe wie in OneNote (UnicodeMath), Funktionsgraphen
- Tabellen, Tags, Stift und Formen, Bilder, PDF-Ausdrucke, Anhänge, Tonaufnahmen
- Suche (auch Text in Bildern), Seitenlinks, Vorlagen, Versionen, Papierkorb
- Verschlüsselte Abschnitte, tägliche Sicherungen, Export nach PDF/Markdown/HTML/Text

## Installieren
Fertige App unter [Releases](../../releases) herunterladen, entpacken, beim ersten Start Rechtsklick →
Öffnen (die App ist nicht notarisiert). Oder selbst bauen (Rust über [rustup](https://rustup.rs)):

```sh
sh scripts/build-mac.sh
```

## Entwickeln
Aufbau, Regeln und Testwege stehen in [CLAUDE.md](CLAUDE.md). Aufgaben stehen in den
[Issues](../../issues), eine Übersicht in [AUFGABEN.md](AUFGABEN.md).

Lizenzen fremder Anteile: [LIZENZEN.txt](LIZENZEN.txt).
