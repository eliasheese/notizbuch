# Developer documentation

Everything you need to extend Notizbuch, read or write its files from other tools, or contribute code.
The pages in this folder are the single source: the website (**Guides › For Developers**) is generated from these
Markdown files by `website/build.py`, so the two never drift apart. Edit the Markdown, then run `python3 website/build.py`.

> The user-facing manuals in `docs/` (`PLUGINS.md`, `SKINS.md`, …) are written in German. The documentation in this folder is English.

## Contents

| Page | What it covers |
|---|---|
| [Plugin development](plugin-development.md) | Write a plugin step by step: manifest, input and output, examples in shell and Python, packaging, security |
| [File formats](file-formats.md) | Overview of every file format Notizbuch reads or writes, with their version fields and compatibility rules |
| [Plugin manifest (`plugin.json`)](format-plugin.md) | Complete reference of the plugin manifest |
| [Skin files (`.nbskin`)](format-nbskin.md) | Complete reference of the skin format, all colour names and limits |
| [Notebook files (`.nbbook`)](format-nbbook.md) | The single-notebook exchange package |
| [Library on disk](format-library.md) | `index.json`, page files, the page JSON model, encrypted pages, versions history |
| [Backups](format-backup.md) | Backup JSON, ZIP backups, daily and weekly automatic backups |
| [Project structure](project-structure.md) | Repository layout and what each source file does |
| [Architecture](architecture.md) | How the app, storage, encryption and the web server fit together |
| [Contributing](contributing.md) | Build, test, conventions, pull request checklist |

## Conventions used in these pages

- "Must" and "never" describe what the code enforces or what keeps files compatible; "may" describes optional behaviour.
- All JSON is UTF-8. A leading byte-order mark is accepted when reading plugin manifests and skins.
- Rust type names refer to the code in `src/`; the path is given so you can check the source.
- Identifiers on disk are German in places (`bibliothek`, `seiten`, `befehle`, `titel`). They are part of the formats and will not change.
