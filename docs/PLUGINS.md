# Plugins

Plugins sind für Entwickler und Bastler gedacht: Mit ihnen fügst du Notizbuch eigene Befehle hinzu, etwa „Wörter zählen“ oder „Seite an ein Skript übergeben“. Zum Benutzen von Notizbuch brauchst du keins. Ein Plugin ist ein Ordner mit einer `plugin.json` und einem Programm oder Skript. Es gehört in den Ordner `plugins` im Datenordner (Menü Plugins › Plugins-Ordner öffnen), danach Plugins › Plugins neu laden.

| System | Plugins-Ordner |
|---|---|
| macOS | `~/Library/Application Support/Notizbuch/plugins` |
| Linux | `~/.local/share/Notizbuch/plugins` (oder unter `$XDG_DATA_HOME`) |
| Windows | `%APPDATA%\Notizbuch\plugins` |

```
plugins/woerter/plugin.json
plugins/woerter/zaehlen.sh      (ausführbar: chmod +x)
```

`plugin.json`:
```json
{
  "name": "Wörter",
  "beschreibung": "Zählt Wörter der Seite",
  "befehle": [
    { "titel": "Wörter zählen", "start": "zaehlen.sh", "eingabe": "seite", "ausgabe": "status" }
  ]
}
```
`zaehlen.sh`:
```sh
#!/bin/sh
echo "$(wc -w) Wörter"
```

- `eingabe`: `seite` (Titel, Leerzeile, dann die Texte der Notizfelder; Standard), `auswahl` (gewähltes Feld oder Absatz) oder `keine`. Der Text kommt als UTF-8 auf stdin.
- `ausgabe`: `status` (erste Zeile in der Statusleiste; Standard), `einfuegen` (neues Notizfeld mit der ganzen Ausgabe) oder `zwischenablage`. Gelesen wird stdout als UTF-8.
- `start` ist ein Pfad innerhalb des Plugin-Ordners (kein `..`, kein absoluter Pfad) und wird direkt gestartet, nicht über eine Shell. Das Programm läuft im Plugin-Ordner, höchstens 15 Sekunden, mit höchstens 1 MB Ausgabe. Der Exit-Code wird nicht ausgewertet, stderr wird verworfen.
- Umgebungsvariable `NOTIZBUCH_PLUGIN` enthält den Namen. Weitere Felder in der `plugin.json` werden ignoriert.

## Schritt für Schritt
1. Menü **Plugins › Plugins-Ordner öffnen** und dort einen Unterordner anlegen, z. B. `woerter`.
2. `plugin.json` und das Skript hineinlegen (Beispiel oben), Skript ausführbar machen: `chmod +x zaehlen.sh`.
3. **Plugins › Plugins neu laden**. Der Befehl erscheint im Menü Plugins.
4. Beim ersten Start fragt Notizbuch nach, ob du dem Plugin vertraust.

## Beispiel in Python
`plugins/statistik/plugin.json`:
```json
{
  "name": "Statistik",
  "beschreibung": "Wörter zählen und das häufigste nennen",
  "befehle": [
    { "titel": "Seite auswerten", "start": "statistik.py", "eingabe": "seite", "ausgabe": "status" },
    { "titel": "Auswahl auswerten", "start": "statistik.py", "eingabe": "auswahl", "ausgabe": "zwischenablage" }
  ]
}
```
`plugins/statistik/statistik.py` (ausführbar):
```python
#!/usr/bin/env python3
import re
import sys
from collections import Counter

# Ein- und Ausgabe immer als UTF-8 (unter Windows sonst oft cp1252)
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")

woerter = re.findall(r"\w+", sys.stdin.read().lower())
if not woerter:
    print("Keine Wörter")
else:
    wort, n = Counter(woerter).most_common(1)[0]
    print(f"{len(woerter)} Wörter, am häufigsten „{wort}“ ({n}×)")
```

## Windows und Linux
- **Linux und macOS:** Das Programm braucht das Ausführbar-Bit und bei Skripten eine Shebang-Zeile (`#!/bin/sh`, `#!/usr/bin/env python3`).
- **Windows:** Startbar sind `.exe`, `.bat` und `.cmd`. Ein Skript wie `.py` startest du über eine `.bat` (`"start": "statistik.bat"`):
  ```bat
  @echo off
  python "%~dp0statistik.py"
  ```
  Plugins unter Windows sind noch wenig erprobt.

## Wenn etwas nicht klappt
| Beobachtung | Ursache und Abhilfe |
|---|---|
| Das Plugin fehlt im Menü | Eine fehlerhafte `plugin.json` überspringt Notizbuch ohne Meldung. JSON prüfen (`python3 -m json.tool plugin.json`). Die Datei muss direkt in `plugins/<Ordner>/` liegen; danach Plugins neu laden. Befehle ohne Titel oder mit `..` bzw. absolutem Pfad in `start` werden verworfen. |
| „Start nicht möglich: Permission denied“ | Skript nicht ausführbar: `chmod +x`. |
| „Start nicht möglich: No such file or directory“, obwohl die Datei da ist | Interpreter der Shebang-Zeile fehlt, oder die Zeile endet mit CRLF. Mit Unix-Zeilenenden speichern. |
| „Start nicht möglich: Exec format error“ | Shebang-Zeile fehlt oder die Datei ist kein Programm für dieses System. |
| „… fehlt im Plugin-Ordner“ | `start` passt nicht zum Dateinamen (Groß-/Kleinschreibung). |
| „… länger als 15 Sekunden“ | Das Plugin wurde beendet. |
| Statusleiste zeigt nur die erste Zeile oder „fertig“ | `status` zeigt nur die erste Zeile; leere Ausgabe ergibt „fertig“. |
| Umlaute sind kaputt | Ein- und Ausgabe als UTF-8 behandeln. |
| Fehlermeldungen sind nirgends zu sehen | stderr wird verworfen. Im Terminal testen (`printf 'Test' \| ./zaehlen.sh`) oder in eine Logdatei schreiben. |
| Die Vertrauensfrage kommt nicht mehr | Das Vertrauen wird je Plugin-**Name** in den Einstellungen gemerkt. Ändert sich nur das Skript, fragt Notizbuch nicht erneut; unter anderem Namen schon. |

## Plugins weitergeben
- Den ganzen Plugin-Ordner als ZIP (`zip -r statistik.zip statistik`) oder als Git-Repository weitergeben. Empfänger legen den Ordner in ihren Plugins-Ordner und wählen Plugins neu laden.
- Das Ausführbar-Bit geht bei Mail, Chat und mancher Download-Strecke verloren: `chmod +x` in die Anleitung schreiben.
- Eine kurze README (Zweck, benötigte Programme, Systeme), eine Lizenzdatei und die Version (z. B. in `beschreibung`) beilegen.
- Keine festen Pfade, keine Zugangsdaten, kein Netzzugriff ohne Hinweis.
- Empfänger sollten den Code lesen, bevor sie ihn starten. Notizbuch fragt vor dem ersten Start, prüft den Inhalt aber nicht. Ein zentrales Verzeichnis für Plugins gibt es nicht.

## Sicherheit
Ein Plugin ist ein gewöhnliches Programm und läuft mit den Rechten des Nutzers. Notizbuch fragt vor dem ersten Start je Plugin.
Bei geschützten Abschnitten bekommt ein Plugin den entschlüsselten Text der geöffneten Seite, sobald der Abschnitt entsperrt ist und das Plugin gestartet wird. Nur Plugins starten, denen du vertraust.
