# Backups

Notizbuch writes and reads three kinds of backup. All of them keep protected sections **encrypted**. Sources: `src/export.rs` (manual backup, restore), `src/extras.rs` (daily backups), `src/bulk.rs` (ZIP backups), `src/store.rs` (`sealed_copy`).

| Kind | File | Content | Made |
|---|---|---|---|
| Manual backup | `notizbuch-sicherung.json` (any name) | Whole library, pretty-printed JSON, no pictures | **Save Backup** command |
| Daily backup | `sicherungen/YYYY-MM-DD.json`, optionally `YYYY-MM-DD-spaeter.json` | Whole library, compact JSON, no pictures | Automatically at start and while running |
| Manual ZIP backup | `*.zip` | Same as the weekly ZIP below | **Backup with Images and Attachments (ZIP)** command |
| Weekly ZIP backup | `sicherungen/voll-YYYY-Www.zip` | Whole library **with** pictures and attachments | Automatically, once per ISO week |
| Notebook file | `*.nbbook` | One notebook with its media | See [Notebook files](format-nbbook.md) |

## Library JSON backup

The file is a single `Library` object, the same structure as the `library` member of `index.json`, but with the pages **inline**:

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

- **No version field.** The format is the library itself; compatibility rests on serde defaults (see [compatibility rules](format-library.md#compatibility-rules)).
- A protected section has `pages: []` and its pages in `sealed[]`: `data` is the base64 of the `NBENC1` blob described in [encrypted pages](format-library.md#encrypted-pages).
- Pictures and attachments are **not** inside the JSON; pages only name the files (`Image.file`, `File.file`).
- The manual backup is pretty-printed; the daily one is compact.

## Daily backups (`sicherungen/`)

- One file per calendar day, named by local date. The newest `backup_days` are kept (default 14; `Settings.backup_days`); only files whose name is a date are ever deleted.
- If pages changed more than six hours after the day's backup was written (an app that runs for days), a second file `YYYY-MM-DD-spaeter.json` is written and replaced on each such occasion.
- A backup that cannot be read back right after writing is deleted, so the next start tries again.
- With `Settings.backup_dir` set, the same files go to a second folder if it exists (an unplugged drive is not recreated).
- Backups made *before* a section got its password may contain readable pages; the app offers to delete them (`safety.rs`).

## ZIP backup (`.zip`)

```text
voll-2026-W52.zip
├─ notizbuch.json    the library JSON as above (protected sections sealed)
├─ bilder/…
└─ dateien/…
```

- Same container as `.nbbook`: ZIP with entries **stored** (not compressed), see `src/zip.rs`.
- Written once per ISO week (`%G-W%V`), the last four are kept. Skipped if pictures and attachments together exceed 1 GB. It is read back for verification before it counts.
- **Restoring** (**Import Backup**) accepts the JSON backup or a ZIP (detected by the `PK` signature). The user picks the notebooks and sections to add; they are added as new notebooks, ids are renumbered, pictures with a clashing name get a numeric prefix. Existing notebooks are never overwritten.

## Other exports

These are one-way exports, not backups: page as Markdown, HTML, text or PDF; many pages as HTML or Markdown (protected sections are always excluded). Markdown export writes the title as `#`, headings shifted one level, formulas as `$…$` TeX, tasks as `[ ]` / `[x]`.
