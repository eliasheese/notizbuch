# Die Bibliothek auf der Platte

So legt Notizbuch deine Notizen ab: eine Strukturdatei, eine Datei je Seite, eigene Ordner für Bilder und Anhänge.
Quellen: `src/store.rs` (Lesen, Schreiben, Wiederherstellen), `src/model.rs` (alle Datentypen), `src/crypto.rs` (Verschlüsselung).

## Datenordner

| System | Datenordner |
|---|---|
| macOS | `~/Library/Application Support/Notizbuch/` |
| Linux | `~/.local/share/Notizbuch/` (oder unter `$XDG_DATA_HOME`) |
| Windows | `%APPDATA%\Notizbuch\` |

`APPDATA=/ein/pfad` (oder `NOTIZBUCH_DATEN`) verlegt ihn nach `/ein/pfad/Notizbuch`; nutze das zum Testen und richte Werkzeuge nie auf echte Notizen.

```text
Notizbuch/
├─ bibliothek/
│  ├─ index.json            Struktur, Einstellungen, Papierkorb, Vorlagen, Schutzdaten der Abschnitte
│  ├─ index.json.bak        die Fassung vor der letzten Änderung
│  └─ seiten/
│     ├─ 12.json            Seite 12, reines JSON
│     ├─ 13.nbp             Seite 13 eines geschützten Abschnitts, verschlüsselt
│     ├─ .konflikt/         Plattenfassungen von Seiten, die von außen geändert wurden (z. B. durch einen Sync-Dienst)
│     └─ .defekt/           nicht lesbare Seitendateien, beiseitegelegt
├─ bilder/                  Bilder (verschlüsselte Dateien geschützter Seiten beginnen mit „NBENC1“)
├─ dateien/                 Anhänge
├─ plugins/                 Plugin-Ordner, siehe Plugin-Entwicklung
├─ sicherungen/             automatische Sicherungen und Absturzkopien (absturz-<Zeit>.json), siehe Sicherungen
├─ versions.json            Seitenverlauf
├─ fenster.json             Spaltenbreiten und Zoom
├─ sperre                   Sperrdatei: Rechnername und Zeit des letzten Starts
├─ .offen/                  entschlüsselte temporäre Kopien; werden beim Sperren der Abschnitte gelöscht
└─ absturz.log              Absturzvermerke
```

Regeln, die die App einhält und die auch deine Werkzeuge einhalten sollten:

- Dateien werden **atomar** geschrieben: Die Daten gehen nach `<Name>.tmp`, danach wird umbenannt. Übrig gebliebene `*.json.tmp`, `*.nbp.tmp`, `*.txt.tmp` nach einem Absturz werden beim Start gelöscht; sonst wird nie etwas stillschweigend gelöscht oder überschrieben.
- Es werden nur geänderte Dateien geschrieben (Autosave alle 2 Sekunden).
- Unbekannte oder nicht lesbare Dateien bleiben unangetastet.
- Seitennummern (`<id>`) müssen in der ganzen Bibliothek eindeutig sein; beim Laden gefundene Doppelte werden neu nummeriert, und `next_id` wird über die höchste verwendete Nummer gehoben.
- Eine Seitendatei, die sich nicht lesen lässt, bleibt unberührt, eine Kopie kommt nach `seiten/.defekt/`, und eine Platzhalterseite mit dem Titel „Nicht lesbare Seite“ wird gezeigt. Sie wird nicht überschrieben.
- Nur ein Prozess darf einen Datenordner nutzen: `sperre` hält eine Dateisperre. Zwei Programme, die gleichzeitig schreiben, können Änderungen verlieren.

## `bibliothek/index.json`

| | |
|---|---|
| Versionsfeld | `version`, derzeit **1** (`Index.version`) |
| Kodierung | UTF-8-JSON, kompakt |
| Verhalten beim Lesen | Ist die Datei beschädigt, wird `index.json.bak` versucht, dann eine Tagessicherung aus `sicherungen/`; die beschädigte Datei bleibt als `index-defekt-<Zeit>.json` erhalten, und der Nutzer wird informiert |

```json
{
  "version": 1,
  "library": {
    "notebooks": [
      {
        "id": 2, "name": "Physics", "color": 0, "expanded": true,
        "sections": [
          { "id": 3, "name": "Mechanics", "color": 1, "pages": [] }
        ]
      }
    ],
    "trash": [],
    "secmeta": { "3": { "group": "", "hint": "" } },
    "next_id": 20,
    "settings": { "dark": false, "skin": "standard" },
    "templates": []
  },
  "pages": {
    "3": [ { "id": 12, "sealed": false }, { "id": 13, "sealed": true } ]
  }
}
```

| Feld | Bedeutung |
|---|---|
| `library.notebooks[]` | `id`, `name`, `color` (Index in die Farbtabelle), `expanded`, `archived` (entfällt, wenn false), `sections[]` |
| `sections[]` | `id`, `name`, `color`. `pages` ist hier **immer leer**; Reihenfolge und Dateien der Seiten stehen in der Tabelle `pages` auf oberster Ebene |
| `library.trash[]` | Gelöschte Seiten und Abschnitte, je `{ "deleted": <Unix-Sekunden>, "what": … }`. `what` ist eins von `{"Page":{page, notebook, section, section_name}}`, `{"Section":{section, notebook}}`, `{"SealedPage":{page:{id,data}, notebook, section, section_name}}` |
| `library.secmeta` | Tabelle Abschnittsnummer → `SecMeta`: `group`, optional `template`, optional `lock`, `hint` |
| `library.next_id` | Zähler für neue Nummern (Notizbücher, Abschnitte, Seiten, Notizfelder). Immer höher als jede verwendete Nummer |
| `library.settings` | Alle Einstellungen des Nutzers (`model::Settings`), auch eigene Skins, vertraute Plugins und die Webserver-Einstellungen. Jedes Feld hat einen Standardwert |
| `library.templates[]` | Als Vorlage gespeicherte Seiten, als vollständige `Page`-Objekte direkt abgelegt |
| `pages` | Tabelle Abschnittsnummer (als Textschlüssel) → geordnete Liste von `{id, sealed}`; `sealed: true` heißt, die Datei ist `<id>.nbp` |

### `SecMeta` und die Sperre

```json
{ "group": "Work", "hint": "first pet", "lock": { "salt": "<base64, 16 bytes>", "check": "<base64>" } }
```

- `lock.salt` – das 16 Byte lange PBKDF2-Salz.
- `lock.check` – der mit dem Abschnittsschlüssel versiegelte Text `Notizbuch`; ein Kennwort ist richtig, wenn sich dieser Block öffnen lässt.
- `hint` ist **ohne** Kennwort lesbar: Nichts Geheimes gehört hinein.
- `pw` (ein Hash, nur in alten Bibliotheken) wird beim ersten Entsperren durch `lock` ersetzt.
- Ein *gesperrter* Abschnitt hat im Speicher eine leere Liste `pages` und seine verschlüsselten Seiten in `sealed`.

## Seitendateien `seiten/<id>.json`

Ein einzelnes `Page`-Objekt, kompaktes JSON. Jedes Feld außer `id`, `title` und `created` hat einen serde-Standardwert.

| Feld | Typ | Bedeutung |
|---|---|---|
| `id` | u64 | Seitennummer; muss der Nummer im Dateinamen entsprechen. Verschlüsselte Seiten nehmen ihre Nummer stattdessen aus dem Eintrag im Index |
| `title` | Text | |
| `created`, `modified` | i64 | Unix-Sekunden |
| `level` | u8 | Tiefe der Unterseite, 0 – 2 |
| `collapsed`, `favorite` | bool | Unterseiten eingeklappt; als Favorit markiert (entfällt, wenn false) |
| `mark`, `icon` | u8, Text | Farbmarke und Symbol der Seite (entfällt, wenn leer) |
| `items` | Liste von `Container` | Die Notizfelder der Seite, hinten nach vorn |
| `strokes` | Liste von `Stroke` | Tinte: `kind` (`Pen`, `Pencil`, `Highlighter`), `color` `[r,g,b]`, `mm` Stärke, `pts` `[[x,y],…]`, optional `fill`, `dashed` |
| `color`, `lines`, `line_color` | | Seitenfarbe `[r,g,b]` oder `null`; `lines` ist eins von `None`, `RuleNarrow`, `RuleCollege`, `RuleStandard`, `RuleWide`, `GridSmall`, `GridMedium`, `GridLarge`, `GridVeryLarge`, `DotsSmall`, `Dots`, `DotsLarge`, `Millimeter`, `Music` |
| `props` | Liste von `[Name, Wert]` | Seiteneigenschaften |
| `looks` | Tabelle Notiznummer → `CardLook` | Füllung, Rahmen, Drehung, Bildkorrekturen je Notizfeld |
| `connectors` | Liste | Pfeile zwischen Notizfeldern: `{from, to, label}` |
| `size` | u8 | Feste Blattgröße: 0 frei, 1 A4, 2 A5, 3 Letter |
| `maths` | Tabelle Nummer → Formel | Formeln im Fließtext (siehe unten) |
| `ink_text` | Text | Erkannter Text der Tinte, für die Suche |

Beim Lesen einer Seite repariert `Page::sanitize()` sie: Leere Tabellen und Textfelder bekommen eine Zelle bzw. einen Absatz, nicht endliche oder absurde Maße werden begrenzt, Striche ohne zwei Punkte entfallen, Pfeile zu fehlenden Notizfeldern werden entfernt.

### Container (Notizfelder)

```json
{ "id": 15, "x": 120.0, "y": 80.0, "w": 480.0,
  "body": { "Text": { "paras": [ … ] } } }
```

`body` ist eine extern markierte Aufzählung (enum). Die Varianten:

| Variante | Felder |
|---|---|
| `Text` | `paras`: Liste von Absätzen |
| `Table` | `cells` (Zeilen aus Texten), `widths`, `borders` (Standard true), `style` (Kopfzeile, Zellfüllung/-ausrichtung/Zahlenformate, verbundene Zellen, bedingte Farben, formatierte Zellen) |
| `Image` | `file` (Name in `bilder/`), `h`, `text` (Texterkennung), `caption` |
| `Graph` | `expr`, `h`, `range`, `center` |
| `Chart` | `source` (Notiznummer einer Tabelle), `kind` (0 Balken, 1 Linien, 2 Kreis), `h` |
| `Web` | `url`, `h` |
| `Embed` | `page` (Nummer der eingebetteten Seite), `h` |
| `File` | `file` (Name in `dateien/`), `name`, `size` |
| `Math` | `row`: Formelknoten |

### Absätze

Der Text wird einmal gespeichert, die Formatierung als Läufe:

```json
{
  "text": "Hello world",
  "runs": [ { "n": 6 }, { "n": 5, "bold": true, "color": [200, 30, 30] } ],
  "style": "H1",
  "list": "Bullet",
  "indent": 1,
  "tags": [ { "kind": 0, "done": false } ],
  "links": [ [123456, "https://example.org"] ]
}
```

- `runs`: aufeinanderfolgende Zeichenläufe `n` (in Unicode-Skalarwerten gezählt) mit ihrer Formatierung; entfällt, wenn der ganze Text das Standardformat hat. Die Summe aller `n` entspricht der Länge von `text`.
- Formatschlüssel in einem Lauf (`CharFmt`, alle optional): `bold`, `italic`, `underline`, `strike`, `sub`, `sup`, `mono`, `color`, `highlight`, `size`, `font`, `link`.
- `link` ist ein 32-Bit-FNV-1a-Hash der Adresse; die Adresse steht in der Liste `links` des Absatzes als `[Hash, URL]`.
- `style`: `Normal`, `H1`–`H6`, `PageTitle`, `Citation`, `Quote`, `Code`, `Info`, `Warning`, `Note`. `list`: `None`, `Bullet`, `Number`. `align`: `Left`, `Center`, `Right`.
- Weitere optionale Schlüssel: `rule`, `lang`, `list_fmt`, `list_start`, `folded`, `rec` (`[Datei, Sekunde]` einer Tonaufnahme).
- Eine Formel im Text ist ein einzelnes Zeichen aus dem privaten Bereich `U+E100 + n` (n < 1024), das auf `page.maths[n]` zeigt.

## Verschlüsselte Seiten

Geschützte Abschnitte werden **je Seite** und **je angehängter Datei** verschlüsselt; die Struktur (`index.json`) bleibt lesbar.

| Schritt | Einzelheiten |
|---|---|
| Schlüssel | PBKDF2-HMAC-SHA256, 600.000 Runden, 16 Byte Zufallssalz → 64 Bytes: die ersten 32 sind der AES-Schlüssel, die letzten 32 der HMAC-Schlüssel |
| Chiffre | AES-256-CBC mit PKCS#7-Auffüllung, zufälliger 16-Byte-IV |
| Beglaubigung | HMAC-SHA256 über alles vor dem Siegel (Encrypt-then-MAC) |
| Kennworttext | Wie getippt versucht, dann als NFC und NFD, damit Umlaute zwischen macOS und Linux funktionieren |

Aufbau einer `.nbp`-Seitendatei und verschlüsselter Bilder und Anhänge:

```text
Offset 0   "NBENC1"          6 Bytes, Kennung und Formatversion
Offset 6   IV                16 Bytes
Offset 22  Chiffretext       Vielfaches von 16 Bytes (AES-CBC, PKCS#7)
Ende-32    HMAC-SHA256-Siegel  32 Bytes, über Kennung + IV + Chiffretext
```

Der Klartext einer Seitendatei ist das kompakte Seiten-JSON. In Sicherungen und `.nbbook`-Dateien stehen dieselben Bytes Base64-kodiert in `Section.sealed[].data`, mit der Seitennummer in `Section.sealed[].id`.

Entschlüsseln mit einem Skript (Python, Paket `cryptography`):

```python
import hashlib, hmac, base64
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from cryptography.hazmat.primitives import padding

def open_nbp(data: bytes, password: str, salt_b64: str) -> bytes:
    salt = base64.b64decode(salt_b64)
    keys = hashlib.pbkdf2_hmac("sha256", password.encode(), salt, 600_000, 64)
    enc, mac = keys[:32], keys[32:]
    assert data[:6] == b"NBENC1"
    body, tag = data[:-32], data[-32:]
    if not hmac.compare_digest(hmac.new(mac, body, "sha256").digest(), tag):
        raise ValueError("wrong password or damaged file")
    dec = Cipher(algorithms.AES(enc), modes.CBC(body[6:22])).decryptor()
    padded = dec.update(body[22:]) + dec.finalize()
    unpad = padding.PKCS7(128).unpadder()
    return unpad.update(padded) + unpad.finalize()
```

Das Salz eines Abschnitts steht in `secmeta[<Abschnittsnummer>].lock.salt` in `index.json`. Ein Zurücksetzen des Kennworts gibt es nicht: Ohne das Kennwort sind die Daten nicht wiederherstellbar.

## Seitenverlauf `versions.json`

Ein JSON-Objekt: Seitennummer (als Text) → Liste der letzten 20 Stände, der älteste zuerst.

```json
{ "12": [ { "at": 1766000000, "page": { …full Page object… } } ] }
```

- Ein Stand wird höchstens alle zehn Minuten Bearbeitung festgehalten, oder wenn es erzwungen wird (vor einer Wiederherstellung).
- Frühere Stände geschützter Seiten werden **nie** in diese Datei geschrieben.
- Stände von Seiten, die es nicht mehr gibt (auch nicht im Papierkorb), werden beim Start entfernt.
- Eine nicht lesbare Datei wird in `versions-defekt.json` umbenannt.

## Kompatibilitätsregeln

1. **Neue Felder bekommen immer `#[serde(default)]`** (und `skip_serializing_if` für leere Werte), damit alte Bibliotheken laden und alte Dateien klein bleiben.
2. Leser ignorieren unbekannte Felder. Schreibe keine Felder, die die App nicht kennt, wenn du Rundreisen unverändert überstehen willst: Sie gehen beim nächsten Speichern verloren.
3. `Index.version` ändert sich nur, wenn sich der Dateiaufbau selbst ändert (zum Beispiel der Umzug von der einen `library.json` in diesen Aufbau mit einer Datei je Seite, der einmal stattfand; die alte Datei bleibt als `library-vor-seitenspeicher.json`).
4. Schreibe nie eine Seite eines geschützten Abschnitts als einfache `.json`-Datei.
