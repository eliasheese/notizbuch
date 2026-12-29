# Plugin-Entwicklung

Ein Notizbuch-Plugin ist ein Ordner mit einem Manifest `plugin.json` und einem oder mehreren Programmen oder Skripten. Notizbuch startet das
Programm, schreibt Text auf dessen Standardeingabe und liest die Antwort von der Standardausgabe. Plugins lassen sich in jeder Sprache schreiben,
die stdin lesen und stdout schreiben kann: Shell, Python, Node, ein übersetztes Programm.

Quelle: `src/plugins.rs`. Die Referenz des Manifests steht unter [Plugin-Manifest](format-plugin.md).

## So läuft ein Plugin

1. Beim Start und bei **Plugins › Plugins neu laden** liest Notizbuch jede `plugins/<Ordner>/plugin.json` im Datenordner.
2. Die Befehle erscheinen unter **Plugins**: Ein Plugin mit einem Befehl ist ein einzelner Eintrag `<Plugin> – <Befehl>`; ein Plugin mit mehreren Befehlen bekommt ein Untermenü mit dem Namen des Plugins. Ein Plugin ohne gültigen Befehl hat keinen Eintrag.
3. Vor dem ersten Start eines Plugins fragt Notizbuch, ob du ihm vertraust. Die Antwort wird je Plugin-**Name** gemerkt
   (`Settings.trusted_plugins`).
4. Beim Klick wird das Programm `start` direkt gestartet (ohne Shell), mit dem Plugin-Ordner als Arbeitsordner.
   Der Eingabetext geht als UTF-8 auf stdin, stdout wird als UTF-8 gelesen (höchstens 1 MB). Nach 15 Sekunden wird der Prozess beendet.
5. Die Ausgabe erscheint je nach `ausgabe` in der Statusleiste (mit dem Plugin-Namen davor), als neues Notizfeld oder in der Zwischenablage.

Exit-Code und stderr werden ignoriert. Die Umgebungsvariable `NOTIZBUCH_PLUGIN` enthält den Namen des Plugins.

## Wo Plugins liegen

| System | Plugins-Ordner |
|---|---|
| macOS | `~/Library/Application Support/Notizbuch/plugins` |
| Linux | `~/.local/share/Notizbuch/plugins` (oder unter `$XDG_DATA_HOME`) |
| Windows | `%APPDATA%\Notizbuch\plugins` |

Mit **Plugins › Plugins-Ordner öffnen** findest du ihn in der App. Jedes Plugin ist ein direkter Unterordner:

```
plugins/
  wordcount/
    plugin.json
    count.sh
```

## Dein erstes Plugin

`plugins/wordcount/plugin.json`:

```json
{
  "name": "Word count",
  "beschreibung": "Counts the words of the current page",
  "befehle": [
    { "titel": "Count words", "start": "count.sh", "eingabe": "seite", "ausgabe": "status" }
  ]
}
```

`plugins/wordcount/count.sh`:

```sh
#!/bin/sh
echo "$(wc -w) words"
```

Mach das Skript ausführbar (`chmod +x count.sh`), wähle **Plugins › Plugins neu laden** und starte dann **Count words**.

## Eingabearten (`eingabe`)

| Wert | Was das Programm auf stdin bekommt |
|---|---|
| `seite` (Standard) | Den Seitentitel, eine Leerzeile, dann den reinen Text aller Notizfelder der Seite, durch Leerzeilen getrennt |
| `auswahl` | Den Text des gewählten Notizfelds, sonst den Absatz mit dem Cursor; leer, wenn beides fehlt |
| `keine` | Nichts: stdin bekommt einen leeren Text |

## Ausgabearten (`ausgabe`)

| Wert | Was Notizbuch mit stdout macht |
|---|---|
| `status` (Standard) | Zeigt `<Plugin>: <erste Zeile>` in der Statusleiste; leere Ausgabe zeigt „fertig“ |
| `einfuegen` | Fügt die ganze Ausgabe (ohne Leerraum am Ende) als neues Notizfeld auf der aktuellen Seite ein; leere Ausgabe fügt nichts ein |
| `zwischenablage` | Kopiert die Ausgabe (ohne Leerraum am Ende) in die Zwischenablage |

## Ein Beispiel in Python

`plugins/stats/plugin.json`:

```json
{
  "name": "Statistics",
  "beschreibung": "Counts words and names the most frequent one",
  "befehle": [
    { "titel": "Analyse page", "start": "stats.py", "eingabe": "seite", "ausgabe": "status" },
    { "titel": "Analyse selection", "start": "stats.py", "eingabe": "auswahl", "ausgabe": "zwischenablage" }
  ]
}
```

`plugins/stats/stats.py` (ausführbar):

```python
#!/usr/bin/env python3
import re
import sys
from collections import Counter

# Always read and write UTF-8 (Windows often defaults to cp1252)
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")

words = re.findall(r"\w+", sys.stdin.read().lower())
if not words:
    print("No words")
else:
    word, n = Counter(words).most_common(1)[0]
    print(f"{len(words)} words, most frequent: {word} ({n}x)")
```

## Regeln, die der Lader durchsetzt

- `plugin.json` muss gültiges JSON mit einem `name` sein. Ein fehlerhaftes Manifest wird ohne Meldung übersprungen.
- Ein Befehl braucht einen nicht leeren `titel` und einen Pfad `start`. Ein Befehl, dessen `start` `..` enthält oder ein absoluter Pfad ist, wird verworfen.
- `start` wird im Plugin-Ordner aufgelöst und muss eine Datei sein; sonst scheitert der Start mit „… fehlt im Plugin-Ordner“.
- Unbekannte Felder werden ignoriert; du kannst eigene Angaben wie `"version"` oder `"author"` ergänzen.
- Plugins erscheinen nach Namen sortiert, ohne Beachtung der Groß-/Kleinschreibung.

## Hinweise zu den Systemen

- **macOS und Linux:** Die Datei braucht das Ausführbar-Bit und bei Skripten eine Shebang-Zeile (`#!/bin/sh`, `#!/usr/bin/env python3`).
  Skripte mit Unix-Zeilenenden speichern, sonst findet das System den Interpreter nicht.
- **Windows:** `.exe`, `.bat` und `.cmd` lassen sich direkt starten. Andere Skripte startest du über eine `.bat` (siehe unten). Plugins unter Windows sind noch wenig erprobt.

```bat
@echo off
python "%~dp0stats.py"
```

## Testen und Fehler suchen

Starte das Programm im Terminal genau so, wie Notizbuch es tut:

```sh
cd plugins/wordcount
printf 'Title\n\nSome text' | NOTIZBUCH_PLUGIN="Word count" ./count.sh
python3 -m json.tool plugin.json    # prüft das Manifest
```

Notizbuch verwirft stderr; schreibe Diagnosen deshalb beim Entwickeln in eine Logdatei.

| Beobachtung | Ursache |
|---|---|
| Das Plugin fehlt im Menü | Ungültige `plugin.json`, falsche Ordnertiefe oder kein Befehl mit Titel; Plugins neu laden |
| „Permission denied“ | Ausführbar-Bit fehlt |
| „No such file or directory“, obwohl die Datei da ist | Interpreter fehlt oder CRLF-Zeilenenden in der Shebang-Zeile |
| „Exec format error“ | Shebang-Zeile fehlt oder ein Programm für ein anderes System |
| „… länger als 15 Sekunden“ | Das Programm wurde nach dem Zeitlimit beendet |
| Kaputte Umlaute | Ein- oder Ausgabe nicht als UTF-8 behandelt |
| Die Vertrauensfrage kommt nicht mehr | Das Vertrauen gilt je Plugin-Name; ein geändertes Skript unter demselben Namen wird nicht erneut abgefragt |

## Ein Plugin weitergeben

- Gib den ganzen Ordner als ZIP (`zip -r stats.zip stats`) oder als Git-Repository weiter. Empfänger legen ihn in ihren Plugins-Ordner.
- Das Ausführbar-Bit geht auf vielen Download-Wegen verloren: Schreibe `chmod +x` in die Anleitung.
- Lege eine kurze README (Zweck, nötige Programme, Systeme), eine Lizenzdatei und eine Version bei.
- Keine festen Pfade, keine Zugangsdaten, kein Netzzugriff ohne Hinweis.
- Ein zentrales Verzeichnis für Plugins gibt es nicht. Notizbuch fragt vor dem ersten Start, prüft den Code aber nicht.

## Sicherheitsmodell

Ein Plugin ist ein gewöhnliches Programm und läuft mit den Rechten des Nutzers. Bei geschützten (verschlüsselten) Abschnitten bekommt ein Plugin den
entschlüsselten Text der geöffneten Seite, sobald der Abschnitt entsperrt ist und das Plugin gestartet wird. Starte nur Plugins, denen du vertraust,
und lies heruntergeladene Plugins, bevor du sie startest.
