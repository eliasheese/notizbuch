# File formats

Notizbuch's own formats are plain JSON or ZIP files with JSON inside. This page lists every one, shows where each is described,
and states how versioning works. All formats are free to read and write for other tools.

## Overview

| Format | Extension / name | Container | Version field | Reference |
|---|---|---|---|---|
| Notebook package | `.nbbook` | ZIP (stored) with JSON and media | `buch.json`: `format` = `notizbuch-buch`, `version` = **1** | [Notebook files](format-nbbook.md) |
| Skin | `.nbskin` | JSON | none (all fields optional) | [Skin files](format-nbskin.md) |
| Plugin manifest | `plugin.json` | JSON | none (additive) | [Plugin manifest](format-plugin.md) |
| Library structure | `bibliothek/index.json` | JSON | `version` = **1** | [Library on disk](format-library.md) |
| Page | `bibliothek/seiten/<id>.json` | JSON | none (serde defaults) | [Library on disk](format-library.md#page-files-seitenidjson) |
| Encrypted page, picture or attachment | `<id>.nbp`, files in `bilder/` and `dateien/` | Binary, magic `NBENC1` | magic string is the version (`NBENC1`) | [Library on disk](format-library.md#encrypted-pages) |
| Page history | `versions.json` | JSON | none | [Library on disk](format-library.md#page-history-versionsjson) |
| Library backup | `*.json`, `sicherungen/<date>.json` | JSON | none | [Backups](format-backup.md) |
| ZIP backup | `sicherungen/voll-<year>-W<week>.zip`, any `.zip` | ZIP (stored) with JSON and media | none | [Backups](format-backup.md#zip-backup-zip) |
| Git notebook | `git/<notebook>-<id>/` | Git repository of Markdown files | none | below |
| Window state | `fenster.json` | JSON | none | below |

## Versioning policy

Notizbuch libraries live for years and travel between machines, so the rules are conservative:

1. **Additive changes need no version.** Every new field in a data type gets `#[serde(default)]`; old files load unchanged and old versions ignore unknown fields. This covers almost all changes.
2. **A version number changes only when the layout of the container changes.** `index.json` has `version` (1) and `.nbbook` has `version` (1). Skins, plugin manifests, pages and backups carry no version.
3. **Readers reject newer versions.** `.nbbook` with `version` above the app's value is refused with a message telling the user to update Notizbuch; it is never partially imported.
4. **Readers are tolerant inside a version.** Skins drop unknown or invalid colours; plugin manifests ignore unknown fields; pages are repaired by `Page::sanitize()`.
5. **Nothing is destroyed silently.** Unreadable files are kept aside (`index-defekt-<time>.json`, `versions-defekt.json`, `seiten/.defekt/`) and never replaced by an empty file.
6. **Protected sections are never written readable.** Any new feature that saves page content (history, trash, templates, exports, temporary files) must handle protected pages.

## Identifiers are German

Several field and folder names are German: `bibliothek`, `seiten`, `bilder`, `dateien`, `sicherungen`, `befehle`, `titel`, `beschreibung`, `eingabe`, `ausgabe`, `start`, `buch.json`, `sperre`. They are part of the formats and stay.

## Git notebook

The "version control with Git" section of *Settings › Backup* turns a notebook into a local Git repository under `git/<notebook name>-<notebook id>/` in the data folder (`src/gitsync.rs`). Layout:

```text
git/Physics-2/
├─ Mechanics/                 one folder per section (name made file-system safe)
│  ├─ Newton.md               one Markdown file per page (same export as "Export page as Markdown")
│  └─ Kepler.md
├─ Private/                   a protected section
│  └─ 13.nbp                  JSON {"id": 13, "data": "<base64 NBENC1 blob>"}  (never plain text)
├─ bilder/                    pictures of unprotected pages
└─ dateien/                   attachments of unprotected pages
```

- Duplicate names get the page or section id appended: `Newton (12).md`.
- Names are cleaned: control characters and `/ \ : * ? " < > |` become `-`, at most 60 characters.
- Protected sections contribute only encrypted data, never in the Git history either. `.nbp` files here are pretty-printed `Sealed` JSON (`{id, data}`), not raw binary like in the data folder.
- The user sets up any remote; Notizbuch only commits locally.

## Window state

`fenster.json` in the data folder remembers panel widths and zoom (`src/winstate.rs`):

```json
{ "zoom": 1.0, "nav_hidden": false, "panels": [220.0, 260.0, null, null] }
```

`panels` holds the widths of the notebook list, the page list (left), the page list (right) and the right pane (`null` = default, accepted range 100–800). The window position is kept by macOS itself. The file is optional: when missing or unreadable the defaults apply. It is not part of backups.

## Importing foreign formats

The importer (`src/importer.rs`, `src/markdown.rs`, `src/csv.rs`, `src/docx.rs`, `src/htmlparse.rs`) reads text, Markdown files and folders, HTML, Word (`.docx`), Excel (`.xlsx`), CSV and images into pages. It writes **Word** (`.docx`), Markdown, HTML, text and PDF on export. These are standard formats and not specified here.

## Not a file format: the web protocol

The live web server exchanges JSON control messages and a binary frame format over a WebSocket (`src/web/proto.rs`, `src/web/wire.rs`). Both ends ship in the same app version, so it is an internal protocol without compatibility promises. See [Architecture](architecture.md#live-web-server).
