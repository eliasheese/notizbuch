# Skin-Dateien (`.nbskin`)

Quelle: `src/skin.rs` (`Skin`, `Metrics`, `Layout`, `COLOR_NAMES`), `src/skinui.rs` (Dialoge zum Importieren und Exportieren).

| | |
|---|---|
| Endung | `.nbskin` (die Dateidialoge akzeptieren auch `.json`) |
| Inhalt | Ein JSON-Objekt, beim Export eingerückt |
| Kodierung | UTF-8; ein führendes BOM wird akzeptiert |
| Versionsfeld | **Keins.** Jedes Feld hat einen Standardwert, neuere und ältere Dateien bleiben lesbar |
| Ablage in der App | Importierte Skins werden in die Bibliothekseinstellungen kopiert (`Settings.custom_skins` in `index.json`); die Datei selbst bleibt nicht erhalten |

## Felder

| Feld | Typ | Standard | Bedeutung |
|---|---|---|---|
| `id` | Text | abgeleitet | Kennung: ASCII-Buchstaben, Ziffern, `-`, `_`. Fehlt sie oder ist sie ungültig, entsteht sie aus `name`. Beim Import wird sie eindeutig gemacht (`name-2`, …); sie ersetzt nie einen eingebauten Skin |
| `name` | Text | – | **In der Praxis Pflicht**: Ein Skin mit leerem Namen wird abgelehnt („Der Skin hat keinen Namen“) |
| `layout` | `"standard"` oder `"klassisch"` | `"standard"` | `standard`: schwebende Seitenleiste und Werkzeugleiste mit Reitern. `klassisch`: Reiterzeile über dem Menüband, Symbolleiste links, Abschnitts- und Seitenspalte nebeneinander |
| `body_font` | Text | `""` | Schrift für Notiztext: leer ist Inter, `"carlito"` ist Carlito (OFL, metrisch kompatibel zu Calibri). Jeder andere Wert wird auf leer zurückgesetzt |
| `metrics` | Objekt | siehe unten | Maße in Punkten; Faktoren, wo angegeben |
| `light` | Objekt | `{}` | Farbüberschreibungen im hellen Modus: Farbname → `#rrggbb` oder `#rrggbbaa` |
| `dark` | Objekt | `{}` | Farbüberschreibungen im dunklen Modus |

Hell/Dunkel bleibt eine eigene Einstellung und wirkt in jedem Skin. Eine fehlende Farbe fällt auf die Farbe des Standard-Skins zurück.

## `metrics`

Alle Felder sind optional; Werte außerhalb des Bereichs werden begrenzt, Werte, die keine endlichen Zahlen sind, fallen auf den Standard zurück.

| Feld | Standard | Bereich | Bedeutung |
|---|---|---|---|
| `radius_control` | 7 | 0 – 20 | Eckenradius von Knöpfen und Feldern |
| `radius_window` | 14 | 0 – 28 | Eckenradius von Fenstern und Dialogen |
| `radius_panel` | 16 | 0 – 28 | Eckenradius großer Flächen (Seitenleiste, Menüband) |
| `hairline` | 1 | 0,5 – 3 | Stärke feiner Linien und Ränder |
| `spacing` | 1 | 0,6 – 1,6 | Faktor auf die Abstände zwischen Elementen |
| `font_scale` | 1 | 0,8 – 1,4 | Faktor auf die Schriftgröße der Oberfläche |
| `row_height` | 28 | 20 – 44 | Höhe einer Listenzeile |

## Farbnamen

31 Namen sind gültig (`COLOR_NAMES`, die Felder von `mac::Pal`). Unbekannte Namen und nicht lesbare Werte werden beim Einlesen stillschweigend verworfen, damit Dateien aus neueren Versionen nicht scheitern.

| Gruppe | Namen |
|---|---|
| Akzent | `accent`, `on_accent`, `action`, `destructive` |
| Flächen | `window`, `page`, `page_text`, `popover`, `group`, `field`, `titlebar`, `ribbon`, `rail`, `sections`, `pages`, `sections_sel`, `pages_sel` |
| Seitenleiste und Glas | `sidebar`, `glass_border` |
| Text | `label`, `secondary`, `tertiary` |
| Linien und Zustände | `separator`, `hover`, `press`, `selection`, `shadow` |
| Bedienelemente | `control`, `control_border`, `thumb`, `track_off` |

### Schreibweise der Farbwerte

- `#rrggbb` – deckend, z. B. `#7c4ddb`.
- `#rrggbbaa` – mit Transparenz, z. B. `#00000040`. Die Transparenz wird beim Zeichnen vormultipliziert angewendet.
- Genau 6 oder 8 Hexadezimalziffern nach `#`; keine Kurzform (`#fff`), keine Namen, kein `rgb()`. Groß- oder Kleinschreibung.

## Beispiel

```json
{
  "id": "forest",
  "name": "Forest",
  "layout": "standard",
  "body_font": "carlito",
  "metrics": {
    "radius_control": 5,
    "radius_window": 10,
    "radius_panel": 10,
    "hairline": 1,
    "spacing": 1.1,
    "font_scale": 1.0,
    "row_height": 30
  },
  "light": {
    "accent": "#2f7d4f",
    "window": "#eef3ee",
    "page": "#fbfdfb",
    "selection": "#2f7d4f33"
  },
  "dark": {
    "accent": "#6fcf97",
    "window": "#16201a",
    "page": "#1d2a22"
  }
}
```

## Benutzen

1. Speichere das JSON als `forest.nbskin`.
2. Öffne in Notizbuch **Einstellungen › Skins › Importieren**; der Skin wird sofort aktiv.
3. Bearbeite, dupliziere oder lösche ihn im selben Reiter. **Exportieren** schreibt `<id>.nbskin`.

Eingebaute Skins (`standard`, `klassisch`, `papier`, `mitternacht`, `kontrast`) lassen sich nicht löschen oder überschreiben; ein eigener Skin mit einer ihrer Kennungen wird ignoriert.

## Hinweise für Werkzeug-Autoren

- Schreibe `metrics` vollständig, wenn du ein vorhersehbares Ergebnis willst; unvollständige Objekte funktionieren (fehlende Felder nehmen den Standard), werden aber beim nächsten Export vereinheitlicht.
- Verlasse dich nicht auf die Reihenfolge der Schlüssel; die App schreibt Farben nach Namen sortiert.
- Es gibt keine Schema-Version. Braucht eine künftige Änderung eine, kommt dafür ein neues Feld; Leser sollten unbekannte Felder auf oberster Ebene wie die App ignorieren.
