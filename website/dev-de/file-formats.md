# Dateiformate

Die eigenen Formate von Notizbuch sind reines JSON oder ZIP-Dateien mit JSON darin. Diese Seite listet jedes einzelne auf, zeigt, wo es beschrieben ist,
und erklärt, wie die Versionierung funktioniert. Alle Formate dürfen andere Werkzeuge frei lesen und schreiben.

## Überblick

| Format | Endung / Name | Container | Versionsfeld | Referenz |
|---|---|---|---|---|
| Notizbuch-Paket | `.nbbook` | ZIP (gespeichert) mit JSON und Medien | `buch.json`: `format` = `notizbuch-buch`, `version` = **1** | [Notizbuch-Dateien](format-nbbook.md) |
| Skin | `.nbskin` | JSON | keins (alle Felder optional) | [Skin-Dateien](format-nbskin.md) |
| Plugin-Manifest | `plugin.json` | JSON | keins (additiv) | [Plugin-Manifest](format-plugin.md) |
| Bibliotheksstruktur | `bibliothek/index.json` | JSON | `version` = **1** | [Bibliothek auf der Platte](format-library.md) |
| Seite | `bibliothek/seiten/<id>.json` | JSON | keins (serde-Standardwerte) | [Bibliothek auf der Platte](format-library.md#seitendateien-seitenidjson) |
| Verschlüsselte Seite, Bild oder Anhang | `<id>.nbp`, Dateien in `bilder/` und `dateien/` | Binär, Kennung `NBENC1` | die Kennung ist die Version (`NBENC1`) | [Bibliothek auf der Platte](format-library.md#verschlüsselte-seiten) |
| Seitenverlauf | `versions.json` | JSON | keins | [Bibliothek auf der Platte](format-library.md#seitenverlauf-versionsjson) |
| Bibliothekssicherung | `*.json`, `sicherungen/<Datum>.json` | JSON | keins | [Sicherungen](format-backup.md) |
| ZIP-Sicherung | `sicherungen/voll-<Jahr>-W<Woche>.zip`, beliebige `.zip` | ZIP (gespeichert) mit JSON und Medien | keins | [Sicherungen](format-backup.md#zip-sicherung-zip) |
| Git-Notizbuch | `git/<Notizbuch>-<id>/` | Git-Repository aus Markdown-Dateien | keins | unten |
| Fensterzustand | `fenster.json` | JSON | keins | unten |

## Regeln zur Versionierung

Notizbuch-Bibliotheken leben jahrelang und wandern zwischen Rechnern, deshalb sind die Regeln vorsichtig:

1. **Additive Änderungen brauchen keine Version.** Jedes neue Feld eines Datentyps bekommt `#[serde(default)]`; alte Dateien laden unverändert, alte Versionen ignorieren unbekannte Felder. Das deckt fast alle Änderungen ab.
2. **Eine Versionsnummer ändert sich nur, wenn sich der Aufbau des Containers ändert.** `index.json` hat `version` (1) und `.nbbook` hat `version` (1). Skins, Plugin-Manifeste, Seiten und Sicherungen tragen keine Version.
3. **Leser lehnen neuere Versionen ab.** Eine `.nbbook` mit höherer `version` als die App versteht wird mit dem Hinweis abgelehnt, Notizbuch zu aktualisieren; sie wird nie teilweise importiert.
4. **Leser sind innerhalb einer Version nachsichtig.** Skins verwerfen unbekannte oder ungültige Farben; Plugin-Manifeste ignorieren unbekannte Felder; Seiten werden von `Page::sanitize()` repariert.
5. **Nichts wird stillschweigend zerstört.** Nicht lesbare Dateien werden beiseitegelegt (`index-defekt-<Zeit>.json`, `versions-defekt.json`, `seiten/.defekt/`) und nie durch eine leere Datei ersetzt.
6. **Geschützte Abschnitte werden nie lesbar geschrieben.** Jede neue Funktion, die Seiteninhalt speichert (Verlauf, Papierkorb, Vorlagen, Exporte, temporäre Dateien), muss geschützte Seiten berücksichtigen.

## Bezeichner sind deutsch

Mehrere Feld- und Ordnernamen sind deutsch: `bibliothek`, `seiten`, `bilder`, `dateien`, `sicherungen`, `befehle`, `titel`, `beschreibung`, `eingabe`, `ausgabe`, `start`, `buch.json`, `sperre`. Sie gehören zu den Formaten und bleiben.

## Git-Notizbuch

Der Bereich „Versionsverwaltung mit Git“ unter *Einstellungen › Sicherung* macht aus einem Notizbuch ein lokales Git-Repository unter `git/<Notizbuchname>-<Notizbuchnummer>/` im Datenordner (`src/gitsync.rs`). Aufbau:

```text
git/Physics-2/
├─ Mechanics/                 ein Ordner je Abschnitt (Name dateisystemtauglich gemacht)
│  ├─ Newton.md               eine Markdown-Datei je Seite (derselbe Export wie „Seite als Markdown exportieren“)
│  └─ Kepler.md
├─ Private/                   ein geschützter Abschnitt
│  └─ 13.nbp                  JSON {"id": 13, "data": "<Base64 des NBENC1-Blocks>"}  (nie Klartext)
├─ bilder/                    Bilder ungeschützter Seiten
└─ dateien/                   Anhänge ungeschützter Seiten
```

- Doppelte Namen bekommen die Seiten- oder Abschnittsnummer angehängt: `Newton (12).md`.
- Namen werden bereinigt: Steuerzeichen und `/ \ : * ? " < > |` werden zu `-`, höchstens 60 Zeichen.
- Geschützte Abschnitte liefern nur verschlüsselte Daten, auch nicht in der Git-Historie. Die `.nbp`-Dateien sind hier eingerücktes `Sealed`-JSON (`{id, data}`), nicht Binärdaten wie im Datenordner.
- Ein Remote richtet der Nutzer selbst ein; Notizbuch committet nur lokal.

## Fensterzustand

`fenster.json` im Datenordner merkt sich Spaltenbreiten und Zoom (`src/winstate.rs`):

```json
{ "zoom": 1.0, "nav_hidden": false, "panels": [220.0, 260.0, null, null] }
```

`panels` enthält die Breiten von Notizbuchliste, Seitenliste (links), Seitenliste (rechts) und rechter Leiste (`null` = Standard, zulässiger Bereich 100–800). Die Lage des Fensters merkt sich macOS selbst. Die Datei ist optional: Fehlt sie oder ist sie nicht lesbar, gelten die Standardwerte. Sie gehört nicht zu den Sicherungen.

## Fremde Formate importieren

Der Import (`src/importer.rs`, `src/markdown.rs`, `src/csv.rs`, `src/docx.rs`, `src/htmlparse.rs`) liest Text, Markdown-Dateien und -Ordner, HTML, Word (`.docx`), Excel (`.xlsx`), CSV und Bilder in Seiten ein. Beim Export schreibt er **Word** (`.docx`), Markdown, HTML, Text und PDF. Das sind Standardformate und werden hier nicht beschrieben.

## Kein Dateiformat: das Webprotokoll

Der Live-Webserver tauscht über einen WebSocket JSON-Steuernachrichten und ein binäres Bildformat aus (`src/web/proto.rs`, `src/web/wire.rs`). Beide Seiten werden in derselben App-Version ausgeliefert; es ist ein internes Protokoll ohne Kompatibilitätsversprechen. Siehe [Architektur](architecture.md#live-webserver).
