# Notebook files (`.nbbook`)

A `.nbbook` file carries **one notebook** with its pictures and attachments in a single file, for handing it to someone else or
moving it to another installation. Source: `src/book.rs` (`pack`, `check`, `import_book_path`) and `src/zip.rs`.

| | |
|---|---|
| Extension | `.nbbook` |
| Container | ZIP, **entries stored uncompressed** (method 0), written by Notizbuch's own minimal `zip.rs` |
| Format name | `notizbuch-buch` (`format` field of `buch.json`) |
| Current version | **1** (`FORMAT_VERSION`) |
| Size limits | The file is read completely into memory: at most 1,500,000,000 bytes and 200,000 entries. The writer is limited to 65,535 entries and 4 GB (no ZIP64) |

## Layout

```text
book.nbbook (ZIP)
├─ buch.json        manifest
├─ notizbuch.json   a library that contains exactly this notebook
├─ bilder/…         pictures used by the notebook's pages
└─ dateien/…        attachments used by the notebook's pages
```

Entry names use `/`, are UTF-8, and are flat inside `bilder/` and `dateien/` (no subfolders, no leading dot).

### `buch.json`

```json
{
  "format": "notizbuch-buch",
  "version": 1,
  "app": "2.1.0",
  "name": "Physics"
}
```

| Field | Type | Meaning |
|---|---|---|
| `format` | string | Must be `"notizbuch-buch"`, otherwise the file is rejected ("not a Notizbuch file") |
| `version` | integer ≥ 1 | Package format version. `0`, missing, or greater than the app's `FORMAT_VERSION` is rejected with "comes from a newer version of Notizbuch" |
| `app` | string | Version of the app that wrote the file. Informational |
| `name` | string | Notebook name for the status message. Defaults to `"Notizbuch"` |

### `notizbuch.json`

A [library](format-library.md) in the single-file layout (the same object a [backup](format-backup.md) contains), reduced to the exported notebook:

- `notebooks` holds exactly one notebook, with all its sections and pages inline.
- `trash` and `templates` are emptied, `settings` is reset to defaults, `secmeta` only keeps entries of the notebook's sections.
- **Protected sections stay encrypted.** Their pages are in `Section.sealed` (base64 of the `NBENC1` blob, see [encrypted pages](format-library.md#encrypted-pages)). Salt, hint and group travel in `secmeta`. The recipient needs the same password.
- Unlocked sections are sealed on export; a locked section needs no key to be exported.

### `bilder/` and `dateien/`

Only files referenced by the notebook's `Image` and `File` notes are included. If the notebook contains a locked section (its references are hidden inside the encrypted pages) **all** pictures and attachments of the data folder are included. Files of protected pages are already encrypted (`NBENC1`) and stay so.

## Import behaviour

1. The file is checked: ZIP readable (a ZIP without `buch.json` is reported as "not a single-notebook file"; whole-library backups use *Import Backup* instead), `buch.json` valid, version supported, `notizbuch.json` parses and contains a notebook.
2. Pictures and attachments are written into the data folder. If a file name already exists with *different* content, the new file gets a prefix (`2-name.png`) and the notes are rewritten to point to it; identical files are reused.
3. The notebook is added as a **new** notebook. All ids (notebook, sections, pages, notes) are renumbered from the importing library's counter so nothing collides; passwords and groups move with their sections.
4. Importing never merges into an existing notebook and never changes other notebooks.

Double-clicking a `.nbbook` or dropping it on the window runs the same import. Read-only mode refuses it.

## Versioning rules

- New fields in the library JSON need **no** package version: they use serde defaults, old readers ignore unknown fields.
- Only a change to the package itself (entry names, manifest semantics, container) raises `version`.
- A reader must reject `version` above what it understands and must not guess.

## Reading a `.nbbook` with your own tools

Any ZIP library reads it. `buch.json` and `notizbuch.json` are plain JSON; pictures are the original files.

```sh
unzip -p Physics.nbbook buch.json
unzip -p Physics.nbbook notizbuch.json | python3 -m json.tool | head
```

For writing, store entries without compression, UTF-8 names (general-purpose flag bit 11), and CRC-32 values; Notizbuch's reader (`zip::read`) only accepts archives that are stored sequentially from the first byte (it reads the local headers one after the other and does not use the central directory), so a ZIP with data descriptors or compression is **not** accepted.
