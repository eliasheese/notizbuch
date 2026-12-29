# Notizbuch-Dateien (`.nbbook`)

Eine `.nbbook`-Datei enthält **ein Notizbuch** mit seinen Bildern und Anhängen in einer einzigen Datei, zum Weitergeben an andere oder für den Umzug auf eine
andere Installation. Quelle: `src/book.rs` (`pack`, `check`, `import_book_path`) und `src/zip.rs`.

| | |
|---|---|
| Endung | `.nbbook` |
| Container | ZIP, **Einträge unkomprimiert gespeichert** (Methode 0), geschrieben vom kleinen eigenen `zip.rs` von Notizbuch |
| Formatname | `notizbuch-buch` (Feld `format` in `buch.json`) |
| Aktuelle Version | **1** (`FORMAT_VERSION`) |
| Größengrenzen | Die Datei wird ganz in den Speicher gelesen: höchstens 1.500.000.000 Bytes und 200.000 Einträge. Der Schreiber ist auf 65.535 Einträge und 4 GB begrenzt (kein ZIP64) |

## Aufbau

```text
book.nbbook (ZIP)
├─ buch.json        Manifest
├─ notizbuch.json   eine Bibliothek mit genau diesem Notizbuch
├─ bilder/…         Bilder, die die Seiten des Notizbuchs brauchen
└─ dateien/…        Anhänge, die die Seiten des Notizbuchs brauchen
```

Eintragsnamen nutzen `/`, sind UTF-8 und liegen flach in `bilder/` und `dateien/` (keine Unterordner, kein führender Punkt).

### `buch.json`

```json
{
  "format": "notizbuch-buch",
  "version": 1,
  "app": "2.0.1",
  "name": "Physics"
}
```

| Feld | Typ | Bedeutung |
|---|---|---|
| `format` | Text | Muss `"notizbuch-buch"` sein, sonst wird die Datei abgelehnt („keine Notizbuch-Datei“) |
| `version` | Ganzzahl ≥ 1 | Version des Paketformats. `0`, fehlend oder größer als `FORMAT_VERSION` der App wird abgelehnt mit „stammt aus einer neueren Version von Notizbuch“ |
| `app` | Text | Version der App, die die Datei geschrieben hat. Nur zur Information |
| `name` | Text | Name des Notizbuchs für die Statusmeldung. Standard: `"Notizbuch"` |

### `notizbuch.json`

Eine [Bibliothek](format-library.md) im Einzeldatei-Aufbau (dasselbe Objekt wie in einer [Sicherung](format-backup.md)), auf das exportierte Notizbuch verkleinert:

- `notebooks` enthält genau ein Notizbuch, mit allen Abschnitten und Seiten direkt darin.
- `trash` und `templates` sind geleert, `settings` ist auf den Standard zurückgesetzt, `secmeta` behält nur die Einträge der Abschnitte dieses Notizbuchs.
- **Geschützte Abschnitte bleiben verschlüsselt.** Ihre Seiten stehen in `Section.sealed` (Base64 des `NBENC1`-Blocks, siehe [verschlüsselte Seiten](format-library.md#verschlüsselte-seiten)). Salz, Hinweis und Gruppe wandern in `secmeta` mit. Der Empfänger braucht dasselbe Kennwort.
- Entsperrte Abschnitte werden beim Export versiegelt; ein gesperrter Abschnitt braucht zum Export keinen Schlüssel.

### `bilder/` und `dateien/`

Enthalten sind nur Dateien, auf die `Image`- und `File`-Notizfelder des Notizbuchs verweisen. Enthält das Notizbuch einen gesperrten Abschnitt (seine Verweise stecken in den verschlüsselten Seiten), kommen **alle** Bilder und Anhänge des Datenordners mit. Dateien geschützter Seiten sind schon verschlüsselt (`NBENC1`) und bleiben es.

## Verhalten beim Import

1. Die Datei wird geprüft: ZIP lesbar (ein ZIP ohne `buch.json` wird als „keine Datei für ein einzelnes Notizbuch“ gemeldet; Sicherungen der ganzen Bibliothek liest *Sicherung importieren*), `buch.json` gültig, Version unterstützt, `notizbuch.json` lesbar und mit einem Notizbuch.
2. Bilder und Anhänge kommen in den Datenordner. Gibt es den Dateinamen schon mit *anderem* Inhalt, bekommt die neue Datei ein Präfix (`2-name.png`) und die Notizfelder werden darauf umgeschrieben; gleiche Dateien werden wiederverwendet.
3. Das Notizbuch wird als **neues** Notizbuch angelegt. Alle Nummern (Notizbuch, Abschnitte, Seiten, Notizfelder) werden aus dem Zähler der importierenden Bibliothek neu vergeben, damit nichts kollidiert; Kennwörter und Gruppen wandern mit ihren Abschnitten.
4. Der Import führt nie mit einem vorhandenen Notizbuch zusammen und ändert keine anderen Notizbücher.

Ein Doppelklick auf eine `.nbbook` oder Ziehen aufs Fenster führt denselben Import aus. Im Nur-Lesen-Modus wird er abgelehnt.

## Regeln zur Versionierung

- Neue Felder im Bibliotheks-JSON brauchen **keine** Paketversion: Sie nutzen serde-Standardwerte, alte Leser ignorieren unbekannte Felder.
- Nur eine Änderung am Paket selbst (Eintragsnamen, Bedeutung des Manifests, Container) erhöht `version`.
- Ein Leser muss eine `version` ablehnen, die höher ist als das, was er versteht, und darf nicht raten.

## Eine `.nbbook` mit eigenen Werkzeugen lesen

Jede ZIP-Bibliothek liest sie. `buch.json` und `notizbuch.json` sind reines JSON; Bilder sind die Originaldateien.

```sh
unzip -p Physics.nbbook buch.json
unzip -p Physics.nbbook notizbuch.json | python3 -m json.tool | head
```

Zum Schreiben speicherst du die Einträge ohne Kompression, mit UTF-8-Namen (Flag Bit 11) und CRC-32-Werten. Der Leser von Notizbuch (`zip::read`) akzeptiert nur Archive, die ab dem ersten Byte fortlaufend gespeichert sind (er liest die lokalen Köpfe nacheinander und nutzt das Zentralverzeichnis nicht); ein ZIP mit Data-Descriptors oder Kompression wird daher **nicht** angenommen.
