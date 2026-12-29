# Architecture

## The big picture

```text
                 ┌──────────────────────────── App (app.rs) ─────────────────────────────┐
 menus, keys ──▶ │ commands.rs (Cmd) ─▶ state: Library, selection, undo, dialogs        │
 mouse           │        │                                  │                           │
                 │  canvas.rs, panels.rs, ribbon.rs  ◀── mac.rs / style.rs / skin.rs      │
                 └────────┼──────────────────────────────────┼───────────────────────────┘
                          ▼                                  ▼
                   egui (immediate mode)               store.rs ─▶ bibliothek/ on disk
                          ▼                                  ▲
                    eframe / winit / glow             crypto.rs for protected sections
```

- **One process, one library.** `App` owns a `model::Library` in memory. egui redraws the whole interface every frame from that state (immediate mode); there is no separate view model.
- **Everything the user can do is a `Cmd`.** The menu bar, context menus, command palette and shortcuts all produce `Cmd` values that `commands.rs` executes. Add a feature by adding a `Cmd`, a handler, and an entry in the places it should appear.
- **Platform code is isolated.** `macos.rs` (objc2, FFI) holds everything macOS-specific. On Linux and Windows `linuxsys.rs` provides the same services with optional system programs. Code outside these files must not call OS APIs directly.

## Data model

```text
Library
├─ notebooks[] ─ sections[] ─ pages[] ─ items[] (Container: id, x, y, w, body)
│                           └─ sealed[]  (encrypted pages of a locked section)
├─ secmeta{ section id → group, template, lock, hint }
├─ trash[], templates[]
├─ settings (Settings)
└─ next_id
```

A page is a free canvas: containers can be placed anywhere (`x`, `y`, `w`). A container's `Body` is text, table, image, graph, chart, web view, embedded page, file or formula. Ink is stored per page, not per container. Every id (notebook, section, page, container) comes from `Library::new_id`, so ids are unique library-wide. See [Library on disk](format-library.md) for the serialised form.

## Storage

- **Autosave** runs every two seconds and writes only changed pages (`Store::save` compares each page with what it last wrote or read).
- Each page is its own file; the structure, settings, trash and templates are in `bibliothek/index.json`. Pictures and attachments are separate files referenced by name.
- Writes are atomic (temporary file, then rename) and all page files are in place **before** the index is updated, so the index never points to a missing file.
- Damaged data is isolated, not deleted: unreadable pages become a stand-in page and a copy is kept; a damaged index is restored from `index.json.bak` or a daily backup.
- A lock file (`sperre`) keeps two instances away from one data folder, and a hint is shown if a different computer used the folder last or the folder lies in a sync service (iCloud, Dropbox, …). Files changed from outside while the app runs are detected by size and time; the other version is kept in `seiten/.konflikt/`.

## Protected sections and encryption

- Password → PBKDF2-HMAC-SHA256 (600,000 rounds) → AES key and HMAC key. Pages and attached files are encrypted individually with AES-256-CBC and authenticated with HMAC-SHA256 (see [encrypted pages](format-library.md#encrypted-pages)).
- A *locked* section has `pages` empty and its content in `sealed`. An *unlocked* section is decrypted in memory; on disk it stays encrypted.
- `keys: HashMap<section id, Key>` lives only in memory. Keys are dropped when the section locks (manually, after inactivity, after sleep).
- Rules for new code (also in `CLAUDE.md`):
  1. Never place a page into a locked section; use `App::move_page`.
  2. Any new place that saves or copies page content (history, trash, templates, export, temporary files) must treat protected pages: encrypted or excluded. Decrypted temporary copies go only to `.offen/`.
  3. Read pictures and attachments through `store::read_file` or `App::plain_path`, never directly.
- macOS uses CommonCrypto; other systems use the RustCrypto crates (`aes`, `cbc`, `hmac`, `pbkdf2`). Both produce identical bytes, so a library works on every system.

## Interface and design system

The interface follows the Apple Human Interface Guidelines. Building blocks and colours come from `mac.rs` and `style.rs`; the active skin (`skin.rs`) overrides `mac::Pal`. New UI must use `mac::pal()` colours, existing controls and animation helpers (`mac::anim`, `mac::ease_out`), and must look right in light and dark mode. Rarely needed items go into sub-menus or settings, not into the ribbon.

## Interface language

German is the language in the code. `lang::tr(german)` returns the English text for a known German string and passes everything else through, so a missing translation shows German and never breaks anything. Add new strings to the table in `lang.rs`.

## Plugins and skins

Both are data-driven extension points with no code loading: plugins are external programs ([Plugin development](plugin-development.md)), skins are JSON ([Skin files](format-nbskin.md)). Neither can run code inside the app process.

## Live web server

Optional, off by default (*Settings › Web server*); source in `src/web/`.

- **The host computes, the browser paints.** For every browser the host runs a hidden `App` session (`session.rs`) with its own egui context, navigation, selection and dialogs, but the **same library** as the main window. The session sends finished triangle meshes and textures (`wire.rs`, deflate-compressed, only when something changed). The WebAssembly client in `webclient/` decodes them and paints with WebGL. Mouse, keyboard, clipboard and size travel back as JSON (`proto.rs`) over a WebSocket.
- **Synchronisation without CRDTs.** All sessions and the main window run one after another on the host's UI thread. Before each session frame the host's single library is swapped in and afterwards back. There is one truth, so no merge and no conflicts; the last writer per action wins. Only the host saves.
- **Server:** a small HTTP/1.1 layer on `std::net` plus `tungstenite`, one thread per connection, no async runtime. Anything touching egui or the library runs only on the UI thread; server threads pass messages through channels.
- **Security:** loopback only by default; LAN sharing requires a password; salted, iterated SHA-256 password hash; random `HttpOnly`, `SameSite=Strict` cookie; rate limit after failed logins; `Origin` check on WebSocket and upload; strict response headers; no built-in TLS (use a VPN or a TLS proxy). Details in `docs/WEBSERVER.md` (German).
- The compiled client in `webclient/dist/` is committed so that nobody needs a Wasm toolchain; rebuild it with `sh scripts/build-web.sh`.

## Updates

`updater.rs` checks the public GitHub releases (no token, no server of our own), shows a hint and can replace the app on request. It never runs without the setting *Check for updates* being on.

## Constraints that shape the code

- Only what works **without an Apple Developer account, servers or paid services**.
- One user, local data, no network except the optional update check and the optional web server.
- The code builds with many harmless warnings and is **not** formatted with `rustfmt`: follow the existing style, do not reformat whole files.
- Some files start with a UTF-8 byte-order mark; keep it when scripting edits.
