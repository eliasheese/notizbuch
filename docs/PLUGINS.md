# Plugins

Mit Plugins fügst du Notizbuch eigene Befehle hinzu, etwa „Wörter zählen“ oder „Seite an ein Skript übergeben“. Ein Plugin ist ein Ordner mit einer `plugin.json` und einem Programm oder Skript. Es gehört in den Ordner
`plugins` im Datenordner (Menü Plugins › Plugins-Ordner öffnen), danach Plugins › Plugins neu laden.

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

- `eingabe`: `seite` (Titel und Text der Seite), `auswahl` (gewähltes Feld oder Absatz) oder `keine`. Der Text kommt auf stdin.
- `ausgabe`: `status` (erste Zeile in der Statusleiste), `einfuegen` (neues Notizfeld mit der ganzen Ausgabe) oder `zwischenablage`.
- `start` ist ein Pfad innerhalb des Plugin-Ordners (kein `..`, kein absoluter Pfad). Das Programm läuft im Plugin-Ordner, höchstens 15 Sekunden, mit höchstens 1 MB Ausgabe.
- Umgebungsvariable `NOTIZBUCH_PLUGIN` enthält den Namen.

## Schritt für Schritt
1. Menü **Plugins › Plugins-Ordner öffnen** und dort einen Unterordner anlegen, z. B. `woerter`.
2. `plugin.json` und das Skript hineinlegen (Beispiel oben), Skript ausführbar machen: `chmod +x zaehlen.sh`.
3. **Plugins › Plugins neu laden**. Der Befehl erscheint im Menü Plugins.
4. Beim ersten Start fragt Notizbuch nach, ob du dem Plugin vertraust.

## Sicherheit
Ein Plugin ist ein gewöhnliches Programm und läuft mit den Rechten des Nutzers. Notizbuch fragt vor dem ersten Start je Plugin.
Bei geschützten Abschnitten bekommt ein Plugin den entschlüsselten Text der geöffneten Seite, sobald der Abschnitt entsperrt ist und das Plugin gestartet wird. Nur Plugins starten, denen du vertraust.
