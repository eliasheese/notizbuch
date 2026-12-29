# Plugin-Manifest (`plugin.json`)

Quelle: `src/plugins.rs` (`Plugin`, `PluginCmd`, `load`, `run`). Anleitung: [Plugin-Entwicklung](plugin-development.md).

| | |
|---|---|
| Ablageort | `<Datenordner>/plugins/<Ordner>/plugin.json` (genau eine Ebene unter `plugins`) |
| Kodierung | UTF-8; ein führendes BOM wird akzeptiert |
| Versionsfeld | **Keins.** Das Format ist additiv: Unbekannte Felder werden ignoriert, fehlende optionale Felder nehmen den Standardwert |
| Leser | `serde_json` in `Plugin`; jeder Lesefehler überspringt das Plugin ohne Meldung |

## Objekt auf oberster Ebene

| Feld | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `name` | Text | ja | Name im Menü. Zugleich Schlüssel der Vertrauensfrage und Wert von `NOTIZBUCH_PLUGIN` |
| `beschreibung` | Text | nein (Standard `""`) | Kurze Beschreibung |
| `befehle` | Liste von Befehlen | nein (Standard `[]`) | Die Befehle. Ein Plugin ohne gültige Befehle hat keinen Menüeintrag |

## Befehlsobjekt

| Feld | Typ | Pflicht | Werte und Bedeutung |
|---|---|---|---|
| `titel` | Text | ja | Menütitel. Befehle mit leerem oder nur aus Leerraum bestehendem Titel werden verworfen |
| `start` | Text | ja | Pfad des Programms, relativ zum Plugin-Ordner. Wird verworfen, wenn er `..` enthält oder absolut ist |
| `eingabe` | Text | nein, Standard `"seite"` | `seite`, `auswahl` oder `keine`. Jeder andere Wert verhält sich wie `seite` |
| `ausgabe` | Text | nein, Standard `"status"` | `status`, `einfuegen` oder `zwischenablage`. Jeder andere Wert verhält sich wie `status` |

## Prozessvertrag

| Aspekt | Verhalten |
|---|---|
| Start | `Command::new(<Ordner>/<start>)`, keine Shell, keine Argumente |
| Arbeitsordner | Der Plugin-Ordner |
| Umgebung | Geerbt, dazu `NOTIZBUCH_PLUGIN=<Name>` |
| stdin | Der Eingabetext als UTF-8, danach geschlossen |
| stdout | Als UTF-8 gelesen (ungültige Bytes ersetzt), höchstens 1.000.000 Bytes |
| stderr | Verworfen |
| Exit-Code | Ignoriert |
| Zeitlimit | 15 Sekunden, danach wird der Prozess beendet |

## Vollständiges Beispiel

```json
{
  "name": "Statistics",
  "beschreibung": "Counts words and names the most frequent one",
  "version": "1.2.0",
  "befehle": [
    { "titel": "Analyse page",      "start": "stats.py",       "eingabe": "seite",   "ausgabe": "status" },
    { "titel": "Analyse selection", "start": "bin/stats.py",   "eingabe": "auswahl", "ausgabe": "zwischenablage" },
    { "titel": "Insert date",       "start": "date.sh",        "eingabe": "keine",   "ausgabe": "einfuegen" }
  ]
}
```

`"version"` liest Notizbuch nicht (unbekannte Felder werden ignoriert); es ist eine Konvention für deine eigene Buchführung.

## Hinweise zur Kompatibilität für Werkzeug-Autoren

- Behandle die Feldnamen als fest. Sie sind mit Absicht deutsch, und die App behält sie bei.
- Weil es kein Versionsfeld gibt, müsste eine künftige inkompatible Änderung neue Feldnamen verwenden.
- Der Lader sortiert Plugins nach `name` (ohne Beachtung der Groß-/Kleinschreibung). Zwei Plugins mit gleichem Namen teilen sich eine Vertrauensentscheidung.
