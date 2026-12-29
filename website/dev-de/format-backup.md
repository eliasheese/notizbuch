# Sicherungen

Notizbuch schreibt und liest drei Arten von Sicherungen. Alle halten geschützte Abschnitte **verschlüsselt**. Quellen: `src/export.rs` (manuelle Sicherung, Wiederherstellen), `src/extras.rs` (Tagessicherungen), `src/bulk.rs` (ZIP-Sicherungen), `src/store.rs` (`sealed_copy`).

| Art | Datei | Inhalt | Entsteht |
|---|---|---|---|
| Manuelle Sicherung | `notizbuch-sicherung.json` (beliebiger Name) | Ganze Bibliothek, eingerücktes JSON, ohne Bilder | Befehl **Sicherung speichern** |
| Tagessicherung | `sicherungen/JJJJ-MM-TT.json`, ggf. `JJJJ-MM-TT-spaeter.json` | Ganze Bibliothek, kompaktes JSON, ohne Bilder | Automatisch beim Start und im Betrieb |
| Manuelle ZIP-Sicherung | `*.zip` | Wie die wöchentliche ZIP-Sicherung unten | Befehl **Sicherung mit Bildern und Anhängen (ZIP)** |
| Wöchentliche ZIP-Sicherung | `sicherungen/voll-JJJJ-Www.zip` | Ganze Bibliothek **mit** Bildern und Anhängen | Automatisch, einmal je ISO-Woche |
| Notizbuch-Datei | `*.nbbook` | Ein Notizbuch mit seinen Medien | Siehe [Notizbuch-Dateien](format-nbbook.md) |

## Sicherung als Bibliotheks-JSON

Die Datei ist ein einziges `Library`-Objekt, derselbe Aufbau wie das Feld `library` in `index.json`, aber mit den Seiten **direkt darin**:

```json
{
  "notebooks": [
    { "id": 2, "name": "Physics", "color": 0, "expanded": true,
      "sections": [
        { "id": 3, "name": "Mechanics", "color": 1,
          "pages": [ { "id": 12, "title": "Newton", "created": 1766000000, "items": [ … ] } ] },
        { "id": 4, "name": "Private", "color": 2, "pages": [],
          "sealed": [ { "id": 13, "data": "TkJFTkMx…" } ] }
      ] }
  ],
  "trash": [],
  "secmeta": { "4": { "lock": { "salt": "…", "check": "…" }, "hint": "" } },
  "next_id": 20,
  "settings": { },
  "templates": []
}
```

- **Kein Versionsfeld.** Das Format ist die Bibliothek selbst; Kompatibilität beruht auf serde-Standardwerten (siehe [Kompatibilitätsregeln](format-library.md#kompatibilitätsregeln)).
- Ein geschützter Abschnitt hat `pages: []` und seine Seiten in `sealed[]`: `data` ist das Base64 des `NBENC1`-Blocks, beschrieben unter [verschlüsselte Seiten](format-library.md#verschlüsselte-seiten).
- Bilder und Anhänge stehen **nicht** im JSON; die Seiten nennen nur die Dateien (`Image.file`, `File.file`).
- Die manuelle Sicherung ist eingerückt, die tägliche kompakt.

## Tagessicherungen (`sicherungen/`)

- Eine Datei je Kalendertag, benannt nach dem lokalen Datum. Die neuesten `backup_days` bleiben (Standard 14; `Settings.backup_days`); gelöscht werden nur Dateien, deren Name ein Datum ist.
- Haben sich Seiten mehr als sechs Stunden nach dem Schreiben der Tagessicherung geändert (eine App, die tagelang läuft), entsteht eine zweite Datei `JJJJ-MM-TT-spaeter.json`, die bei jedem solchen Anlass ersetzt wird.
- Eine Sicherung, die sich direkt nach dem Schreiben nicht wieder lesen lässt, wird gelöscht; der nächste Start versucht es erneut.
- Ist `Settings.backup_dir` gesetzt, gehen dieselben Dateien in einen zweiten Ordner, sofern er existiert (ein abgezogenes Laufwerk wird nicht nachgebaut).
- Sicherungen, die *vor* dem Kennwort eines Abschnitts entstanden, können lesbare Seiten enthalten; die App bietet an, sie zu löschen (`safety.rs`).

## ZIP-Sicherung (`.zip`)

```text
voll-2026-W52.zip
├─ notizbuch.json    das Bibliotheks-JSON wie oben (geschützte Abschnitte versiegelt)
├─ bilder/…
└─ dateien/…
```

- Derselbe Container wie `.nbbook`: ZIP mit **gespeicherten** (nicht komprimierten) Einträgen, siehe `src/zip.rs`.
- Einmal je ISO-Woche (`%G-W%V`) geschrieben, die letzten vier bleiben. Entfällt, wenn Bilder und Anhänge zusammen über 1 GB haben. Sie wird zur Kontrolle wieder eingelesen, bevor sie zählt.
- **Wiederherstellen** (**Sicherung importieren**) nimmt die JSON-Sicherung oder ein ZIP (erkannt an der Signatur `PK`). Der Nutzer wählt die Notizbücher und Abschnitte, die hinzukommen; sie werden als neue Notizbücher angelegt, Nummern neu vergeben, Bilder mit kollidierendem Namen bekommen ein Zahlenpräfix. Vorhandene Notizbücher werden nie überschrieben.

## Weitere Exporte

Das sind Exporte in eine Richtung, keine Sicherungen: Seite als Markdown, HTML, Text oder PDF; viele Seiten als HTML oder Markdown (geschützte Abschnitte bleiben immer draußen). Der Markdown-Export schreibt den Titel als `#`, Überschriften um eine Ebene verschoben, Formeln als `$…$`-TeX, Aufgaben als `[ ]` / `[x]`.
