# Contributing

Thank you for helping. This page is the developer's view of `CONTRIBUTING.md`: how to build, test, structure a change and get it merged.
Notizbuch is free software under GPL-3.0-or-later; by contributing you agree that your work is published under that licence.
The [Code of Conduct](../../CODE_OF_CONDUCT.md) applies. Report security problems privately (see [SECURITY.md](../../SECURITY.md)), never in a public issue.

## What the project is (and is not)

A local notes app for macOS in the spirit of OneNote, with the look and behaviour of a real Mac app. One user, no servers, no accounts.
Features must work **without an Apple Developer account, a server or a paid service**. Do not copy names, logos, icons or texts of other products.

## Prerequisites

- [Rust](https://rustup.rs) (stable). The crate uses edition 2021 and `eframe = 0.29.1`.
- **macOS (Apple Silicon):** Xcode command-line tools (`xcode-select --install`).
- **Linux:** the usual window and graphics development packages (X11 or Wayland, OpenGL). Linux is a development build: macOS-only parts are placeholders. See `docs/LINUX.md`.
- Optional: Python 3 for the website build; `gh` for pull requests.

## Build

```sh
cargo build --release            # build the binary
sh scripts/build-mac.sh          # Notizbuch.app (arm64, ad-hoc signed) in the repo root
sh scripts/build-linux.sh        # Linux package in dist/
sh scripts/lokal-aktualisieren.sh   # on a Mac: pull main, test, build, install to /Applications
```

The version number is set only in `Cargo.toml`; the build scripts take it from there. Debug builds use `opt-level = 1` (dependencies 2) so the app stays usable.

## Testing

```sh
cargo test                       # all tests
cargo check --target aarch64-apple-darwin   # compile-check the macOS code from Linux
```

- Tests are unit tests next to the code. Bigger suites: `src/robust.rs` (corrupt and truncated data of every file kind) and `src/web/tests.rs`.
- Encryption uses CommonCrypto on macOS and pure-Rust primitives elsewhere; both produce identical bytes, so run the crypto tests on both if you touch `crypto.rs`.
- **Changes to the formula editor need tests.** It is considered finished.
- **UI changes need a screenshot** next to the existing interface:
  ```sh
  sh scripts/shot.sh /tmp/shot.png --light --do "move:900,600|do:prefs|move:900,600"
  ```
  `--screenshot` mode never saves and shows sample data or `--library file.json`. Screenshot coordinates are pixels (2880×1800), `--do` expects points (1440×900); put `move:` steps between actions as waits.
- Anything only verifiable on a Mac goes into `MAC-TESTS.md` with the issue or PR number, in the same pull request.

### Never touch real notes

`~/Library/Application Support/Notizbuch/` holds the user's notes. For tests use a copy: `APPDATA=/path/test` moves the data folder to `/path/test/Notizbuch`. Check with `pgrep -fl Notizbuch.app` before opening the app and never quit a running instance uninvited.

## Workflow

1. **Find or open an issue.** Tasks are GitHub issues; use the labels `bereich:…` and `größe:…` for new ideas.
2. **Branch** from `main`: `aufgabe/<number>-short-name`. Never work directly on `main`.
3. **Make the change** following the rules below.
4. **Run `cargo test`** locally. The CI workflows are currently disabled to save build minutes, so local results are what counts.
5. **Open a pull request** with the template (`.github/pull_request_template.md`): what changes from the user's point of view, `Closes #<number>`, what you checked and what you did **not** try.
6. **Merge** by squash, once the maintainer agrees.

A change is *done* when `cargo test` passes, `sh scripts/build-mac.sh` builds, UI changes were looked at in a screenshot, and the pull request says honestly what was not tried.

## Rules for changes

**Data model**
- Every new field gets `#[serde(default)]` (and `skip_serializing_if` where sensible) so old libraries stay readable. Never rename or remove fields of released formats.
- Do not write to a file without the atomic write helper `store::write_atomic`. Never delete or overwrite unknown or unreadable files.

**Protected sections** (see [Architecture](architecture.md#protected-sections-and-encryption))
- Protected pages stay encrypted on disk, in backups, in the history, in the trash, in templates and in exports.
- Read pictures and attachments via `store::read_file` or `App::plain_path`.

**Interface**
- Follow the Apple Human Interface Guidelines: structure, terms, spacing, shortcuts, dialogs as in a real Mac app; native menus and context menus; SF Symbols.
- Use the building blocks of `mac.rs` and colours from `mac::pal()` / `style.rs`. No private colours, radii or fonts. Light and dark mode must both look right.
- Animate: fade, expand, switch and hover use `mac::anim` and `mac::ease_out`; avoid hard cuts.
- Keep the interface tidy: rare actions go to sub-menus or settings.
- Text in the code is German; add the English text to the table in `lang.rs`.

**Code style**
- Match the surrounding code. Do not run `cargo fmt` over whole files. Keep an existing UTF-8 BOM.
- egui pitfalls: query `lost_focus()` before calling `request_focus()` in the same frame; `with_layout(right_to_left)` takes all remaining height, so use `allocate_ui_with_layout` in dialogs.

**Licences**
- New third-party code or fonts need a compatible licence and an entry in `LIZENZEN.txt` / `THIRD-PARTY-LICENSES.md` (`sh scripts/third-party.sh` regenerates the latter).

## Documentation

- **User manuals** are in `docs/` (German) and in the app's help (`assets/anleitungen.txt`).
- **Developer documentation** (this folder, English; German translation in `website/dev-de/`) is the source of the website's *For Developers* section. Change a file format, the plugin interface or the structure? Update the matching page in **both languages** in the same pull request.
- Every release has a section in `CHANGELOG.md` with the same text on GitHub; the format is described in `docs/RELEASE-NOTES.md`.

## Website

The site in `website/` is static HTML generated by one script:

```sh
python3 website/build.py          # regenerate all pages (German and English)
python3 -m http.server -d website # preview at http://localhost:8000
```

- The German pages are defined in `build.py`; English comes from `website/i18n/en.json` (key = German text). A new German text without an entry makes the build fail with a list of the missing texts.
- The *For Developers* pages are generated from Markdown: English from `docs/developer/*.md`, German from `website/dev-de/*.md` (same file names, same structure). The page list is the table in each `README.md`. Edit the Markdown, rebuild, commit the generated HTML. The build fails if one language has a page or a heading fewer than the other. Links between pages are written as ordinary Markdown links (`format-nbskin.md`); the build turns them into site links. Links to `../../src/...` become links to the file on GitHub.
- Supported Markdown: headings, paragraphs, lists, tables, block quotes, fenced code, inline code, bold, italic, links. No raw HTML.
- Commit the generated `.html` files together with their sources. The build is deterministic; a rebuild without changes must leave the repository clean.

## Releases

Maintainers only: raise the version in `Cargo.toml`, add the `CHANGELOG.md` section, merge, tag `vX.Y.Z` and run the release scripts (`release-mac.sh`, `release-linux.sh`, `release-windows.ps1`). Contributors do not need to do anything for a release.
