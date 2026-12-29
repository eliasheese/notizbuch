# The library on disk

How Notizbuch stores your notes: one structure file, one file per page, separate folders for pictures and attachments.
Sources: `src/store.rs` (reading, writing, recovery), `src/model.rs` (all data types), `src/crypto.rs` (encryption).

## Data folder

| System | Data folder |
|---|---|
| macOS | `~/Library/Application Support/Notizbuch/` |
| Linux | `~/.local/share/Notizbuch/` (or below `$XDG_DATA_HOME`) |
| Windows | `%APPDATA%\Notizbuch\` |

`APPDATA=/some/path` (or `NOTIZBUCH_DATEN`) moves it to `/some/path/Notizbuch`; use this for tests and never point tools at real notes.

```text
Notizbuch/
├─ bibliothek/
│  ├─ index.json            structure, settings, trash, templates, section protection data
│  ├─ index.json.bak        the copy from before the last change
│  └─ seiten/
│     ├─ 12.json            page 12, plain JSON
│     ├─ 13.nbp             page 13 of a protected section, encrypted
│     ├─ .konflikt/         disk versions of pages changed from outside (e.g. by a sync service)
│     └─ .defekt/           unreadable page files, kept aside
├─ bilder/                  pictures (encrypted files start with "NBENC1" on protected pages)
├─ dateien/                 attachments
├─ plugins/                 plugin folders, see Plugin development
├─ sicherungen/             automatic backups and crash copies (absturz-<time>.json), see Backups
├─ versions.json            page history
├─ fenster.json             window position and size
├─ sperre                   lock file: computer name and time of the last start
├─ .offen/                  decrypted temporary copies; deleted when sections lock
└─ absturz.log              crash notes
```

Rules the app follows and your tools should too:

- Files are written **atomically**: data goes to `<name>.tmp`, then is renamed. Leftover `*.json.tmp`, `*.nbp.tmp`, `*.txt.tmp` files from a crash are deleted at start; nothing else is ever deleted or overwritten silently.
- Only changed files are written (autosave every 2 seconds).
- Unknown or unreadable files are left alone.
- Page numbers (`<id>`) must be unique across the whole library; duplicates found at load time are renumbered, and `next_id` is raised above the highest id in use.
- A page file that cannot be parsed is left untouched, a copy goes to `seiten/.defekt/`, and a stand-in page titled "Nicht lesbare Seite" is shown. It is not overwritten.
- A single process may use a data folder: `sperre` holds a file lock. Two programs writing at once can lose changes.

## `bibliothek/index.json`

| | |
|---|---|
| Version field | `version`, currently **1** (`Index.version`) |
| Encoding | UTF-8 JSON, compact |
| Reader behaviour | If the file is damaged, `index.json.bak` is tried, then a daily backup from `sicherungen/`; the damaged file is kept as `index-defekt-<time>.json` and the user is told |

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

| Field | Meaning |
|---|---|
| `library.notebooks[]` | `id`, `name`, `color` (index into the colour table), `expanded`, `archived` (omitted if false), `sections[]` |
| `sections[]` | `id`, `name`, `color`. `pages` is **always empty** here; the order and files of pages are in the top-level `pages` map |
| `library.trash[]` | Deleted pages and sections, each `{ "deleted": <unix seconds>, "what": … }`. `what` is one of `{"Page":{page, notebook, section, section_name}}`, `{"Section":{section, notebook}}`, `{"SealedPage":{page:{id,data}, notebook, section, section_name}}` |
| `library.secmeta` | Map of section id → `SecMeta`: `group`, optional `template`, optional `lock`, `hint` |
| `library.next_id` | Counter for new ids (notebooks, sections, pages, notes). Always higher than every id in use |
| `library.settings` | All user preferences (`model::Settings`), also the custom skins, trusted plugins and the web server settings. Every field has a default |
| `library.templates[]` | Pages saved as templates, stored inline as full `Page` objects |
| `pages` | Map of section id (as a string key) → ordered list of `{id, sealed}`; `sealed: true` means the file is `<id>.nbp` |

### `SecMeta` and the lock

```json
{ "group": "Work", "hint": "first pet", "lock": { "salt": "<base64, 16 bytes>", "check": "<base64>" } }
```

- `lock.salt` – the 16-byte PBKDF2 salt.
- `lock.check` – the text `Notizbuch` sealed with the section key; a password is right if this opens.
- `hint` is readable **without** the password: nothing secret belongs there.
- `pw` (a hash, old libraries only) is replaced by `lock` on the first unlock.
- A *locked* section has an empty `pages` list in memory and its encrypted pages in `sealed`.

## Page files `seiten/<id>.json`

A single `Page` object, compact JSON. Every field except `id`, `title` and `created` has a serde default.

| Field | Type | Meaning |
|---|---|---|
| `id` | u64 | Page number; must equal the number in the file name. Encrypted pages take their id from the index entry instead |
| `title` | string | |
| `created`, `modified` | i64 | Unix seconds |
| `level` | u8 | Sub-page depth, 0 – 2 |
| `collapsed`, `favorite` | bool | Sub-pages folded; marked as favourite (omitted if false) |
| `mark`, `icon` | u8, string | Colour mark and icon of the page (omitted when empty) |
| `items` | array of `Container` | The notes on the page, back to front |
| `strokes` | array of `Stroke` | Ink: `kind` (`Pen`, `Pencil`, `Highlighter`), `color` `[r,g,b]`, `mm` width, `pts` `[[x,y],…]`, optional `fill`, `dashed` |
| `color`, `lines`, `line_color` | | Page colour `[r,g,b]` or `null`; `lines` is one of `None`, `RuleNarrow`, `RuleCollege`, `RuleStandard`, `RuleWide`, `GridSmall`, `GridMedium`, `GridLarge`, `GridVeryLarge`, `DotsSmall`, `Dots`, `DotsLarge`, `Millimeter`, `Music` |
| `props` | array of `[name, value]` | Page properties |
| `looks` | map note id → `CardLook` | Fill, border, rotation, image corrections per note |
| `connectors` | array | Arrows between notes: `{from, to, label}` |
| `size` | u8 | Fixed sheet size: 0 free, 1 A4, 2 A5, 3 Letter |
| `maths` | map number → formula | Formulas used inside text (see below) |
| `ink_text` | string | Recognised text of the ink, for search |

When a page is read, `Page::sanitize()` repairs it: empty tables and text notes get a cell or paragraph, non-finite or absurd sizes are clamped, strokes without two points are dropped, arrows to missing notes are removed.

### Containers (notes)

```json
{ "id": 15, "x": 120.0, "y": 80.0, "w": 480.0,
  "body": { "Text": { "paras": [ … ] } } }
```

`body` is an externally tagged enum. The variants:

| Variant | Fields |
|---|---|
| `Text` | `paras`: array of paragraph |
| `Table` | `cells` (rows of strings), `widths`, `borders` (default true), `style` (header row, cell shading/alignment/number formats, merged cells, conditional colours, rich cells) |
| `Image` | `file` (name in `bilder/`), `h`, `text` (OCR text), `caption` |
| `Graph` | `expr`, `h`, `range`, `center` |
| `Chart` | `source` (note id of a table), `kind` (0 bars, 1 lines, 2 pie), `h` |
| `Web` | `url`, `h` |
| `Embed` | `page` (id of the embedded page), `h` |
| `File` | `file` (name in `dateien/`), `name`, `size` |
| `Math` | `row`: formula nodes |

### Paragraphs

Text is stored once, formatting as run-lengths:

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

- `runs`: consecutive character runs `n` (counted in Unicode scalar values) with their format; omitted when the whole text has the default format. The sum of `n` equals the length of `text`.
- Format keys inside a run (`CharFmt`, all optional): `bold`, `italic`, `underline`, `strike`, `sub`, `sup`, `mono`, `color`, `highlight`, `size`, `font`, `link`.
- `link` is a 32-bit FNV-1a hash of the address; the address is stored in the paragraph's `links` list as `[hash, url]`.
- `style`: `Normal`, `H1`–`H6`, `PageTitle`, `Citation`, `Quote`, `Code`, `Info`, `Warning`, `Note`. `list`: `None`, `Bullet`, `Number`. `align`: `Left`, `Center`, `Right`.
- Other optional keys: `rule`, `lang`, `list_fmt`, `list_start`, `folded`, `rec` (`[file, second]` of an audio recording).
- A formula inside text is one private-use character `U+E100 + n` (n < 1024) that points to `page.maths[n]`.

## Encrypted pages

Protected sections are encrypted **per page** and **per attached file**; the structure (`index.json`) stays readable.

| Step | Detail |
|---|---|
| Key | PBKDF2-HMAC-SHA256, 600,000 rounds, 16-byte random salt → 64 bytes: first 32 are the AES key, last 32 the HMAC key |
| Cipher | AES-256-CBC with PKCS#7 padding, random 16-byte IV |
| Authentication | HMAC-SHA256 over everything before the tag (encrypt-then-MAC) |
| Password text | Tried as typed, then as NFC and NFD, so umlauts work across macOS and Linux |

File layout of a `.nbp` page file and of encrypted pictures and attachments:

```text
offset 0   "NBENC1"          6 bytes, magic and format version
offset 6   IV                16 bytes
offset 22  ciphertext        multiple of 16 bytes (AES-CBC, PKCS#7)
end-32     HMAC-SHA256 tag   32 bytes, over magic + IV + ciphertext
```

The plaintext of a page file is the compact page JSON. In backups and `.nbbook` files the same bytes appear base64-encoded in `Section.sealed[].data`, with the page id in `Section.sealed[].id`.

Decrypting with a script (Python, `cryptography` package):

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

The salt of a section is `secmeta[<section id>].lock.salt` in `index.json`. There is no password reset: without the password the data cannot be recovered.

## Page history `versions.json`

A JSON object: page id (string) → list of the last 20 states, oldest first.

```json
{ "12": [ { "at": 1766000000, "page": { …full Page object… } } ] }
```

- A state is kept at most every ten minutes of editing, or when forced (before a restore).
- Earlier states of protected pages are **never** written to this file.
- Versions of pages that no longer exist (not even in the trash) are removed at start.
- An unreadable file is renamed to `versions-defekt.json`.

## Compatibility rules

1. **New fields always get `#[serde(default)]`** (and `skip_serializing_if` for empty values) so old libraries load and old files stay minimal.
2. Unknown fields are ignored by readers. Do not write fields the app does not know if you want round-trip safety: they are dropped on the next save.
3. `Index.version` changes only if the file layout itself changes (for example the move from the single `library.json` to this per-page layout, which happened once; the old file is kept as `library-vor-seitenspeicher.json`).
4. Never write a page of a protected section as a plain `.json` file.
