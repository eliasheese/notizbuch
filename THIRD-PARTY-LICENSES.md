# Drittanbieter-Lizenzen und Danksagungen

Notizbuch 2.1.0 steht unter der **GNU General Public License 3 oder später** (Datei `LICENSE`). Diese Datei nennt alles, was von anderen stammt und im Programm steckt. Sie wird mit `sh scripts/third-party.sh` aus `Cargo.lock` erzeugt und liegt in jedem Paket.

*Third-party licences and credits. Notizbuch is free software under the GNU GPL v3 or later. The list below names every library and font that ships inside the app.*

## Marken

Alle genannten Produkt- und Firmennamen (zum Beispiel OneNote, Microsoft, Word, Excel, Windows, Apple, macOS, Mac, GitHub, Google, Cloudflare, Linux) sind Marken ihrer jeweiligen Inhaber. Notizbuch steht in keiner Verbindung zu diesen Firmen und wird von ihnen weder unterstützt noch empfohlen. Namen werden nur genannt, um Dateiformate, Systeme und Vergleiche sachlich zu beschreiben.

*All product and company names mentioned are trademarks of their respective owners. Notizbuch is not affiliated with, endorsed or sponsored by them.*

## Schriften und Daten im Programm

| Was | Lizenz | Quelle |
|---|---|---|
| Inter (Regular, Bold, Italic, Bold Italic), Copyright (c) 2016 The Inter Project Authors, unverändert | SIL Open Font License 1.1, kein Reserved Font Name | https://github.com/rsms/inter (Release 4.0), Text: `assets/fonts/OFL-Inter.txt` |
| Carlito (Regular, Bold, Italic, Bold Italic), Copyright 2013 The Carlito Project Authors (Reserved Font Name "Carlito"), unverändert; nur für den Skin „Klassisch“ | SIL Open Font License 1.1 | https://github.com/google/fonts/tree/main/ofl/carlito, Text: `assets/fonts/OFL-Carlito.txt` |
| KaTeX-Schriften (Formelsatz), unverändert | SIL Open Font License 1.1 | https://github.com/KaTeX/KaTeX, Text: `assets/fonts/OFL-KaTeX.txt` |
| Standardschriften der Oberfläche (Paket `epaint_default_fonts`: Ubuntu-Light, Hack, Noto Emoji, Emoji Icon Font) | OFL 1.1, Ubuntu Font Licence 1.0, MIT | https://github.com/emilk/egui |
| Formel-Befehle, Seitenvorlagen, Farben und Formenerkennung (angepasst aus NoteCraft, AlienTech Software) | MIT | siehe `NOTICE` und `LIZENZEN.txt` |
| Symbole der Oberfläche | unter macOS die SF Symbols des Systems (nicht mitgeliefert); sonst eigene Zeichen und Systemzeichen | |

Die Schriften werden nur mitgeliefert und nicht einzeln verkauft, wie es die OFL erlaubt. Der vollständige OFL-Text steht in `LIZENZEN.txt` und in `OFL-Inter.txt` im Paket.

## Benötigte und genutzte Programme

Notizbuch liefert keine fremden Programme mit. Je nach System ruft es vorhandene Werkzeuge des Systems auf; sie gehören ihren Herstellern und stehen unter deren Lizenzen:

- macOS: Rechtschreibung, Texterkennung (Vision), Druck, PDF, Zwischenablage und Audio des Systems.
- Linux (nur wenn installiert, sonst ist die Funktion aus): `hunspell` (Rechtschreibung), `tesseract` (Texterkennung), Poppler (`pdftoppm`, `pdftotext`; PDF), `lp` (Druck), `arecord` (Aufnahme), `ffplay`/`paplay`/`aplay` (Wiedergabe), `xdg-open` (Dateien öffnen).
- Zum Bauen: Rust-Werkzeugkette (MIT/Apache-2.0), `git`, `gh` (GitHub CLI, MIT), unter macOS Xcode-Kommandozeilenwerkzeuge (Apple), unter Windows PowerShell.

## Rust-Bibliotheken (442)

| Name | Version | Lizenz | Urheber / Quelle |
|---|---|---|---|
| ab_glyph | 0.2.32 | Apache-2.0 | Alex Butler – https://github.com/alexheretic/ab-glyph |
| ab_glyph_rasterizer | 0.1.10 | Apache-2.0 | Alex Butler – https://github.com/alexheretic/ab-glyph |
| accesskit | 0.16.3 | MIT OR Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| accesskit_atspi_common | 0.9.3 | MIT OR Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| accesskit_consumer | 0.24.3 | MIT OR Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| accesskit_macos | 0.17.4 | MIT OR Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| accesskit_unix | 0.12.3 | MIT OR Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| accesskit_windows | 0.23.2 | MIT OR Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| accesskit_winit | 0.22.4 | Apache-2.0 | The AccessKit contributors – https://github.com/AccessKit/accesskit |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Jonas Schievink, oyvindln – https://github.com/oyvindln/adler2 |
| aes | 0.8.4 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/block-ciphers |
| ahash | 0.8.15 | MIT OR Apache-2.0 | Tom Kaitchuck – https://github.com/tkaitchuck/ahash |
| aho-corasick | 1.1.5 | Unlicense OR MIT | Andrew Gallant – https://github.com/BurntSushi/aho-corasick |
| android-activity | 0.6.1 | MIT OR Apache-2.0 | https://github.com/rust-mobile/android-activity |
| android-properties | 0.2.2 | MIT | Mikhail Lappo – https://github.com/miklelappo/android-properties |
| android_system_properties | 0.1.6 | MIT OR Apache-2.0 | Nicolas Silva – https://github.com/nical/android_system_properties |
| arboard | 3.7.0 | MIT OR Apache-2.0 | https://github.com/1Password/arboard |
| arrayref | 0.3.9 | BSD-2-Clause | David Roundy – https://github.com/droundy/arrayref |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | bluss – https://github.com/bluss/arrayvec |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | https://github.com/psychon/as-raw-xcb-connection |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | Maik Klein, Benjamin Saunders, Marijn Suijten – https://github.com/ash-rs/ash |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | Stjepan Glavina, Yoshua Wuyts, Zeeshan Ali Khan – https://github.com/smol-rs/async-broadcast |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/async-channel |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | Stjepan Glavina, John Nunley – https://github.com/smol-rs/async-executor |
| async-fs | 2.2.0 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/async-fs |
| async-io | 2.6.0 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/async-io |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/async-lock |
| async-process | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/async-process |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 | Robert Usher – https://github.com/dcchut/async-recursion |
| async-signal | 0.2.14 | Apache-2.0 OR MIT | John Nunley – https://github.com/smol-rs/async-signal |
| async-task | 4.7.1 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/async-task |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/async-trait |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | Stjepan Glavina, Contributors to futures-rs – https://github.com/smol-rs/atomic-waker |
| atspi | 0.22.0 | Apache-2.0 OR MIT | Michael Connor Buchan, Tait Hoyem, Alberto Tirla – https://github.com/odilia-app/atspi |
| atspi-common | 0.6.0 | Apache-2.0 OR MIT | https://github.com/odilia-app/atspi |
| atspi-connection | 0.6.0 | Apache-2.0 OR MIT | https://github.com/odilia-app/atspi/ |
| atspi-proxies | 0.6.0 | Apache-2.0 OR MIT | https://github.com/odilia-app/atspi |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | Josh Stone – https://github.com/cuviper/autocfg |
| bit-set | 0.6.0 | MIT/Apache-2.0 | Alexis Beingessner – https://github.com/contain-rs/bit-set |
| bit-vec | 0.7.0 | MIT/Apache-2.0 | Alexis Beingessner – https://github.com/contain-rs/bit-vec |
| bitflags | 1.3.2 | MIT/Apache-2.0 | The Rust Project Developers – https://github.com/bitflags/bitflags |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | The Rust Project Developers – https://github.com/bitflags/bitflags |
| block | 0.1.6 | MIT | Steven Sheldon – http://github.com/SSheldon/rust-block |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/utils |
| block-padding | 0.3.3 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/utils |
| block2 | 0.5.1 | MIT | Steven Sheldon, Mads Marquart – https://github.com/madsmtm/objc2 |
| block2 | 0.6.2 | MIT | Mads Marquart – https://github.com/madsmtm/objc2 |
| blocking | 1.7.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/blocking |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | Nick Fitzgerald – https://github.com/fitzgen/bumpalo |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | Lokathor – https://github.com/Lokathor/bytemuck |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | Lokathor – https://github.com/Lokathor/bytemuck |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | https://github.com/image-rs/byteorder-lite |
| bytes | 1.12.2 | MIT | Carl Lerche, Sean McArthur – https://github.com/tokio-rs/bytes |
| calloop | 0.13.0 | MIT | Elinor Berger – https://github.com/Smithay/calloop |
| calloop | 0.14.5 | MIT | Elinor Berger – https://github.com/Smithay/calloop |
| calloop-wayland-source | 0.3.0 | MIT | Kirill Chibisov – https://github.com/smithay/calloop-wayland-source |
| calloop-wayland-source | 0.4.1 | MIT | Kirill Chibisov – https://github.com/smithay/calloop-wayland-source |
| cbc | 0.1.2 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/block-modes |
| cc | 1.12.0 | MIT OR Apache-2.0 | https://github.com/rust-lang/cc-rs |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | Alex Crichton – https://github.com/rust-lang/cfg-if |
| cfg_aliases | 0.1.1 | MIT | Zicklag – https://github.com/katharostech/cfg_aliases |
| cfg_aliases | 0.2.2 | MIT | Zicklag – https://github.com/katharostech/cfg_aliases |
| cgl | 0.3.2 | MIT / Apache-2.0 | The Servo Project Developers – https://github.com/servo/cgl-rs |
| chrono | 0.4.46 | MIT OR Apache-2.0 | https://github.com/chronotope/chrono |
| cipher | 0.4.4 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/traits |
| clipboard-win | 5.4.3 | BSL-1.0 | Douman – https://github.com/DoumanAsh/clipboard-win |
| codespan-reporting | 0.11.1 | Apache-2.0 | Brendan Zabarauskas – https://github.com/brendanzab/codespan |
| com | 0.6.0 | MIT | Microsoft Corp. – https://github.com/microsoft/com-rs |
| com_macros | 0.6.0 | MIT | Microsoft Corp. – https://github.com/microsoft/com-rs |
| com_macros_support | 0.6.0 | MIT | Microsoft Corp. – https://github.com/microsoft/com-rs |
| combine | 4.6.9 | MIT | Markus Westerlind – https://github.com/Marwes/combine |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina, Taiki Endo, John Nunley – https://github.com/smol-rs/concurrent-queue |
| core-foundation | 0.9.4 | MIT OR Apache-2.0 | The Servo Project Developers – https://github.com/servo/core-foundation-rs |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | The Servo Project Developers – https://github.com/servo/core-foundation-rs |
| core-graphics | 0.23.2 | MIT OR Apache-2.0 | The Servo Project Developers – https://github.com/servo/core-foundation-rs |
| core-graphics-types | 0.1.3 | MIT OR Apache-2.0 | The Servo Project Developers – https://github.com/servo/core-foundation-rs |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/utils |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | Sam Rijs, Alex Crichton – https://github.com/srijs/rust-crc32fast |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam |
| crunchy | 0.2.4 | MIT | Eira Fransham – https://github.com/eira-fransham/crunchy |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/traits |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | Kirill Chibisov – https://github.com/rust-windowing/cursor-icon |
| data-encoding | 2.11.1 | MIT | https://github.com/ia0/data-encoding |
| digest | 0.10.7 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/traits |
| dispatch | 0.2.0 | MIT | Steven Sheldon – http://github.com/SSheldon/rust-dispatch |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | Mads Marquart, Mary – https://github.com/madsmtm/objc2 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | Jane Lusby – https://github.com/yaahc/displaydoc |
| dlib | 0.5.3 | MIT | Elinor Berger – https://github.com/elinorbgr/dlib |
| document-features | 0.2.12 | MIT OR Apache-2.0 | Slint Developers – https://github.com/slint-ui/document-features |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | Ashish Myles, Runji Wang – https://github.com/marcianx/downcast-rs |
| dpi | 0.1.2 | Apache-2.0 AND MIT | https://github.com/rust-windowing/winit |
| ecolor | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt, Andreas Reich – https://github.com/emilk/egui |
| eframe | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/eframe |
| egui | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt – https://github.com/emilk/egui |
| egui-wgpu | 0.29.1 | MIT OR Apache-2.0 | Nils Hasenbanck, embotech, Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/egui-wgpu |
| egui-winit | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/egui-winit |
| egui_glow | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/egui_glow |
| emath | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/emath |
| endi | 1.1.1 | MIT | Zeeshan Ali Khan – https://github.com/zeenix/endi |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | maik klein, Maja Kądziołka – https://github.com/meithecatte/enumflags2 |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | maik klein, Maja Kądziołka – https://github.com/meithecatte/enumflags2 |
| epaint | 0.29.1 | MIT OR Apache-2.0 | Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/epaint |
| epaint_default_fonts | 0.29.1 | (MIT OR Apache-2.0) AND OFL-1.1 AND LicenseRef-UFL-1.0 | Emil Ernerfeldt – https://github.com/emilk/egui/tree/master/crates/epaint_default_fonts |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/equivalent |
| errno | 0.3.15 | MIT OR Apache-2.0 | Chris Wong, Dan Gohman – https://github.com/lambda-fairy/rust-errno |
| error-code | 3.4.0 | BSL-1.0 | Douman – https://github.com/DoumanAsh/error-code |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | Stjepan Glavina, John Nunley – https://github.com/smol-rs/event-listener |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | John Nunley – https://github.com/smol-rs/event-listener-strategy |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | Stjepan Glavina – https://github.com/smol-rs/fastrand |
| fax | 0.2.7 | MIT | Sebastian K – https://github.com/pdf-rs/fax |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | The image-rs Developers – https://github.com/image-rs/fdeflate |
| find-msvc-tools | 0.1.16 | MIT OR Apache-2.0 | https://github.com/rust-lang/cc-rs |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | Alex Crichton, Josh Triplett – https://github.com/rust-lang/flate2-rs |
| foldhash | 0.1.5 | Zlib | Orson Peters – https://github.com/orlp/foldhash |
| foreign-types | 0.5.0 | MIT/Apache-2.0 | Steven Fackler – https://github.com/sfackler/foreign-types |
| foreign-types-macros | 0.2.4 | MIT/Apache-2.0 | Steven Fackler – https://github.com/sfackler/foreign-types |
| foreign-types-shared | 0.3.1 | MIT/Apache-2.0 | Steven Fackler – https://github.com/sfackler/foreign-types |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | The rust-url developers – https://github.com/servo/rust-url |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| futures-lite | 2.6.1 | Apache-2.0 OR MIT | Stjepan Glavina, Contributors to futures-rs – https://github.com/smol-rs/futures-lite |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs |
| generic-array | 0.14.7 | MIT | Bartłomiej Kamiński, Aaron Trent – https://github.com/fizyk20/generic-array.git |
| gethostname | 1.1.0 | Apache-2.0 | Sebastian Wiesner – https://codeberg.org/swsnr/gethostname.rs.git |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | The Rand Project Developers – https://github.com/rust-random/getrandom |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | The Rand Project Developers – https://github.com/rust-random/getrandom |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | The Rand Project Developers – https://github.com/rust-random/getrandom |
| gl_generator | 0.14.0 | Apache-2.0 | Brendan Zabarauskas, Corey Richardson, Arseny Kapoulkine – https://github.com/brendanzab/gl-rs/ |
| glow | 0.13.1 | MIT OR Apache-2.0 OR Zlib | Joshua Groves, Dzmitry Malyshau – https://github.com/grovesNL/glow |
| glow | 0.14.2 | MIT OR Apache-2.0 OR Zlib | Joshua Groves, Dzmitry Malyshau – https://github.com/grovesNL/glow |
| glutin | 0.32.3 | Apache-2.0 | Kirill Chibisov – https://github.com/rust-windowing/glutin |
| glutin-winit | 0.5.0 | MIT | Kirill Chibisov – https://github.com/rust-windowing/glutin |
| glutin_egl_sys | 0.7.1 | Apache-2.0 | Kirill Chibisov – https://github.com/rust-windowing/glutin |
| glutin_glx_sys | 0.6.1 | Apache-2.0 | Kirill Chibisov – https://github.com/rust-windowing/glutin |
| glutin_wgl_sys | 0.6.1 | Apache-2.0 | Kirill Chibisov – https://github.com/rust-windowing/glutin |
| gpu-alloc | 0.6.2 | MIT OR Apache-2.0 | Zakarum – https://github.com/zakarumych/gpu-alloc |
| gpu-alloc-types | 0.3.1 | MIT OR Apache-2.0 | Zakarum – https://github.com/zakarumych/gpu-alloc |
| gpu-allocator | 0.26.0 | MIT OR Apache-2.0 | Traverse Research – https://github.com/Traverse-Research/gpu-allocator |
| gpu-descriptor | 0.3.2 | MIT OR Apache-2.0 | Zakarum – https://github.com/zakarumych/gpu-descriptor |
| gpu-descriptor-types | 0.2.0 | MIT OR Apache-2.0 | Zakarum – https://github.com/zakarumych/gpu-descriptor |
| half | 2.7.1 | MIT OR Apache-2.0 | Kathryn Long – https://github.com/VoidStarKat/half-rs |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | Amanieu d'Antras – https://github.com/rust-lang/hashbrown |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown |
| hassle-rs | 0.11.0 | MIT | Traverse-Research – https://github.com/Traverse-Research/hassle-rs |
| hermit-abi | 0.5.3 | MIT OR Apache-2.0 | https://github.com/hermit-os/hermit-rs |
| hex | 0.4.3 | MIT OR Apache-2.0 | KokaKiwi – https://github.com/KokaKiwi/rust-hex |
| hexf-parse | 0.2.1 | CC0-1.0 | Kang Seonghoon – https://github.com/lifthrasiir/hexf |
| hmac | 0.12.1 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/MACs |
| http | 1.6.0 | MIT OR Apache-2.0 | Alex Crichton, Carl Lerche, Sean McArthur – https://github.com/hyperium/http |
| httparse | 1.10.1 | MIT OR Apache-2.0 | Sean McArthur – https://github.com/seanmonstar/httparse |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | Andrew Straw, René Kijewski, Ryan Lopopolo – https://github.com/strawlab/iana-time-zone |
| iana-time-zone-haiku | 0.1.2 | MIT OR Apache-2.0 | René Kijewski – https://github.com/strawlab/iana-time-zone |
| icu_collections | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| icu_locale_core | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| icu_normalizer | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| icu_properties | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| icu_properties_data | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| icu_provider | 2.4.0 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| idna | 1.1.0 | MIT OR Apache-2.0 | The rust-url developers – https://github.com/servo/rust-url/ |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | The rust-url developers – https://github.com/hsivonen/idna_adapter |
| image | 0.25.10 | MIT OR Apache-2.0 | The image-rs Developers – https://github.com/image-rs/image |
| immutable-chunkmap | 2.1.6 | Apache-2.0 OR MIT | Eric Stokes – https://github.com/estokes/immutable-chunkmap |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/indexmap |
| inout | 0.1.4 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/utils |
| itoa | 1.0.19 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/itoa |
| jni | 0.22.4 | MIT OR Apache-2.0 | jni team – https://github.com/jni-rs/jni-rs |
| jni-macros | 0.22.4 | MIT OR Apache-2.0 | https://github.com/jni-rs/jni-rs |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | Steven Fackler – https://github.com/jni-rs/jni-sys |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | Steven Fackler, Robert Bragg – https://github.com/jni-rs/jni-sys |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | Robert Bragg – https://github.com/jni-rs/jni-sys |
| jobserver | 0.1.35 | MIT OR Apache-2.0 | Alex Crichton – https://github.com/rust-lang/jobserver-rs |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys |
| khronos-egl | 6.0.0 | MIT/Apache-2.0 | Timothée Haudebourg, Sean Kerr – https://github.com/timothee-haudebourg/khronos-egl |
| khronos_api | 3.1.0 | Apache-2.0 | Brendan Zabarauskas, Corey Richardson, Arseny Kapoulkine – https://github.com/brendanzab/gl-rs/ |
| libc | 0.2.191 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc |
| libloading | 0.8.9 | ISC | Simonas Kazlauskas – https://github.com/nagisa/rust_libloading/ |
| libredox | 0.1.25 | MIT | 4lDO2 – https://gitlab.redox-os.org/redox-os/libredox.git |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Dan Gohman – https://github.com/sunfishcode/linux-raw-sys |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Dan Gohman – https://github.com/sunfishcode/linux-raw-sys |
| litemap | 0.8.3 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| litrs | 1.1.0 | MIT OR Apache-2.0 | Lukas Kalbertodt – https://github.com/LukasKalbertodt/litrs |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | Amanieu d'Antras – https://github.com/Amanieu/parking_lot |
| log | 0.4.35 | MIT OR Apache-2.0 | The Rust Project Developers – https://github.com/rust-lang/log |
| malloc_buf | 0.0.6 | MIT | Steven Sheldon – https://github.com/SSheldon/malloc_buf |
| memchr | 2.8.3 | Unlicense OR MIT | Andrew Gallant, bluss – https://github.com/BurntSushi/memchr |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | Dan Burkert, Yevhenii Reizner, The Contributors – https://github.com/RazrFalcon/memmap2-rs |
| memoffset | 0.9.1 | MIT | Gilad Naaman – https://github.com/Gilnaa/memoffset |
| metal | 0.29.0 | MIT OR Apache-2.0 | gfx-rs developers – https://github.com/gfx-rs/metal-rs |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | Frommi, oyvindln, Rich Geldreich richgel99@gmail.com – https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Frommi, oyvindln, Rich Geldreich richgel99@gmail.com – https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | Radzivon Bartoshyk – https://github.com/awxkee/moxcms.git |
| naga | 22.1.0 | MIT OR Apache-2.0 | gfx-rs developers – https://github.com/gfx-rs/wgpu/tree/trunk/naga |
| ndk | 0.9.0 | MIT OR Apache-2.0 | The Rust Mobile contributors – https://github.com/rust-mobile/ndk |
| ndk-context | 0.1.1 | MIT OR Apache-2.0 | The Rust Windowing contributors – https://github.com/rust-windowing/android-ndk-rs |
| ndk-sys | 0.5.0+25.2.9519653 | MIT OR Apache-2.0 | The Rust Windowing contributors – https://github.com/rust-mobile/ndk |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | The Rust Windowing contributors – https://github.com/rust-mobile/ndk |
| nix | 0.29.0 | MIT | The nix-rust Project Developers – https://github.com/nix-rust/nix |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | Parity Technologies – https://github.com/paritytech/nohash-hasher |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | The Rust Project Developers – https://github.com/rust-num/num-traits |
| num_enum | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | Daniel Wagner-Hall, Daniel Henry-Mantilla, Vincent Esche – https://github.com/illicitonion/num_enum |
| num_enum_derive | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | Daniel Wagner-Hall, Daniel Henry-Mantilla, Vincent Esche – https://github.com/illicitonion/num_enum |
| objc | 0.2.7 | MIT | Steven Sheldon – http://github.com/SSheldon/rust-objc |
| objc-sys | 0.3.5 | MIT | Mads Marquart – https://github.com/madsmtm/objc2 |
| objc2 | 0.5.3 | MIT | Steven Sheldon, Mads Marquart – https://github.com/madsmtm/objc2 |
| objc2 | 0.6.5 | MIT | Mads Marquart – https://github.com/madsmtm/objc2 |
| objc2-app-kit | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-cloud-kit | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-contacts | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-core-data | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-core-image | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-core-location | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-encode | 4.1.0 | MIT | Mads Marquart – https://github.com/madsmtm/objc2 |
| objc2-foundation | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-foundation | 0.3.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-link-presentation | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-metal | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-quartz-core | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-symbols | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-ui-kit | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-uniform-type-identifiers | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| objc2-uniform-type-identifiers | 0.3.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/madsmtm/objc2 |
| objc2-user-notifications | 0.2.2 | MIT | https://github.com/madsmtm/objc2 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | Aleksey Kladov – https://github.com/matklad/once_cell |
| orbclient | 0.3.55 | MIT | Jeremy Soller – https://gitlab.redox-os.org/redox-os/orbclient |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | Daniel De Graaf, Zeeshan Ali Khan – https://github.com/danieldg/ordered-stream |
| owned_ttf_parser | 0.25.1 | Apache-2.0 | Alex Butler – https://github.com/alexheretic/owned-ttf-parser |
| parking | 2.2.1 | Apache-2.0 OR MIT | Stjepan Glavina, The Rust Project Developers – https://github.com/smol-rs/parking |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | Amanieu d'Antras – https://github.com/Amanieu/parking_lot |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | Amanieu d'Antras – https://github.com/Amanieu/parking_lot |
| paste | 1.0.15 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/paste |
| pbkdf2 | 0.12.2 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/password-hashes/tree/master/pbkdf2 |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | The rust-url developers – https://github.com/servo/rust-url/ |
| pin-project | 1.2.0 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project |
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite |
| piper | 0.2.5 | MIT OR Apache-2.0 | Stjepan Glavina, John Nunley – https://github.com/smol-rs/piper |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | Alex Crichton – https://github.com/rust-lang/pkg-config-rs |
| plain | 0.2.3 | MIT/Apache-2.0 | jzr – https://github.com/randomites/plain |
| png | 0.18.1 | MIT OR Apache-2.0 | The image-rs Developers – https://github.com/image-rs/image-png |
| polling | 3.11.0 | Apache-2.0 OR MIT | Stjepan Glavina, John Nunley – https://github.com/smol-rs/polling |
| pollster | 1.0.3 | MIT OR Apache-2.0 | Joshua Barretto – https://github.com/zesterer/pollster |
| potential_utf | 0.1.6 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | The CryptoCorrosion Contributors – https://github.com/cryptocorrosion/cryptocorrosion |
| presser | 0.3.1 | MIT OR Apache-2.0 | Embark, Gray Olson – https://github.com/EmbarkStudios/presser |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | Bastian Köcher – https://github.com/bkchr/proc-macro-crate |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | David Tolnay, Alex Crichton – https://github.com/dtolnay/proc-macro2 |
| profiling | 1.0.18 | MIT OR Apache-2.0 | Philip Degarmo – https://github.com/aclysma/profiling |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | Radzivon Bartoshyk – https://github.com/awxkee/pxfm |
| qrcode | 0.14.1 | MIT OR Apache-2.0 | kennytm – https://github.com/kennytm/qrcode-rust |
| quick-error | 2.0.1 | MIT/Apache-2.0 | Paul Colomiets, Colin Kiegel – http://github.com/tailhook/quick-error |
| quick-xml | 0.30.0 | MIT | https://github.com/tafia/quick-xml |
| quick-xml | 0.41.0 | MIT | https://github.com/tafia/quick-xml |
| quote | 1.0.47 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/quote |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| rand | 0.8.8 | MIT OR Apache-2.0 | The Rand Project Developers, The Rust Project Developers – https://github.com/rust-random/rand |
| rand | 0.9.5 | MIT OR Apache-2.0 | The Rand Project Developers, The Rust Project Developers – https://github.com/rust-random/rand |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | The Rand Project Developers, The Rust Project Developers, The CryptoCorrosion Contributors – https://github.com/rust-random/rand |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | The Rand Project Developers, The Rust Project Developers, The CryptoCorrosion Contributors – https://github.com/rust-random/rand |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | The Rand Project Developers, The Rust Project Developers – https://github.com/rust-random/rand |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | The Rand Project Developers, The Rust Project Developers – https://github.com/rust-random/rand |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | Osspial – https://github.com/rust-windowing/raw-window-handle |
| redox_syscall | 0.4.1 | MIT | Jeremy Soller – https://gitlab.redox-os.org/redox-os/syscall |
| redox_syscall | 0.5.18 | MIT | Jeremy Soller – https://gitlab.redox-os.org/redox-os/syscall |
| redox_syscall | 0.9.5 | MIT | Jeremy Soller – https://gitlab.redox-os.org/redox-os/kernel |
| regex | 1.13.2 | MIT OR Apache-2.0 | The Rust Project Developers, Andrew Gallant – https://github.com/rust-lang/regex |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | The Rust Project Developers, Andrew Gallant – https://github.com/rust-lang/regex |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | The Rust Project Developers, Andrew Gallant – https://github.com/rust-lang/regex |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | Eyal Kalderon – https://github.com/ebkalderon/renderdoc-rs |
| rfd | 0.18.0 | MIT | Poly – https://github.com/PolyMeilex/rfd |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | The Rust Project Developers – https://github.com/rust-lang-nursery/rustc-hash |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | The Rust Project Developers – https://github.com/rust-lang/rustc-hash |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | https://github.com/djc/rustc-version-rs |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Dan Gohman, Jakub Konka – https://github.com/bytecodealliance/rustix |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Dan Gohman, Jakub Konka – https://github.com/bytecodealliance/rustix |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/rustversion |
| same-file | 1.0.6 | Unlicense/MIT | Andrew Gallant – https://github.com/BurntSushi/same-file |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | Alex Crichton – https://github.com/alexcrichton/scoped-tls |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | bluss – https://github.com/bluss/scopeguard |
| sctk-adwaita | 0.10.1 | MIT | Poly – https://github.com/PolyMeilex/sctk-adwaita |
| semver | 1.0.28 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/semver |
| serde | 1.0.230 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay – https://github.com/serde-rs/serde |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay – https://github.com/serde-rs/serde |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay – https://github.com/serde-rs/serde |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | https://github.com/serde-rs/json |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/serde-repr |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/hashes |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | RustCrypto Developers – https://github.com/RustCrypto/hashes |
| shlex | 2.0.1 | MIT OR Apache-2.0 | comex, Fenhl, Adrian Taylor – https://github.com/comex/rust-shlex |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | Michal 'vorner' Vaner, Masaki Hara – https://github.com/vorner/signal-hook |
| simd-adler32 | 0.3.10 | MIT | Marvin Countryman – https://github.com/mcountryman/simd-adler32 |
| simd_cesu8 | 1.2.0 | Apache-2.0 OR MIT | Sean C. Roach – https://github.com/seancroach/simd_cesu8 |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | Hans Kratz – https://github.com/rusticstuff/simdutf8 |
| slab | 0.4.12 | MIT | Carl Lerche – https://github.com/tokio-rs/slab |
| slotmap | 1.1.1 | Zlib | Orson Peters – https://github.com/orlp/slotmap |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | The Servo Project Developers – https://github.com/smallvec/smallvec |
| smithay-client-toolkit | 0.19.2 | MIT | Elinor Berger, i509VCB, Ashley Wulber – https://github.com/smithay/client-toolkit |
| smithay-client-toolkit | 0.20.0 | MIT | Elinor Berger, i509VCB, Ashley Wulber – https://github.com/smithay/client-toolkit |
| smithay-clipboard | 0.7.3 | MIT | Kirill Chibisov, Elinor Berger – https://github.com/smithay/smithay-clipboard |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | Aleksey Kladov – https://github.com/rust-analyzer/smol_str |
| spirv | 0.3.0+sdk-1.3.268.0 | Apache-2.0 | Lei Zhang – https://github.com/gfx-rs/rspirv |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | Robert Grosse – https://github.com/storyyeller/stable_deref_trait |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | Nikolai Vazquez – https://github.com/nvzqz/static-assertions-rs |
| strict-num | 0.1.1 | MIT | Yevhenii Reizner – https://github.com/RazrFalcon/strict-num |
| subtle | 2.6.1 | BSD-3-Clause | Isis Lovecruft, Henry de Valence – https://github.com/dalek-cryptography/subtle |
| syn | 1.0.109 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/syn |
| syn | 2.0.119 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/syn |
| syn | 3.0.10 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/syn |
| synstructure | 0.14.0 | MIT | Nika Layzell – https://github.com/mystor/synstructure |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | Steven Allen, The Rust Project Developers, Ashley Mannix – https://github.com/Stebalien/tempfile |
| termcolor | 1.4.1 | Unlicense OR MIT | Andrew Gallant – https://github.com/BurntSushi/termcolor |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/thiserror |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/thiserror |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/thiserror |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | David Tolnay – https://github.com/dtolnay/thiserror |
| tiff | 0.11.3 | MIT | The image-rs Developers – https://github.com/image-rs/image-tiff |
| tiny-skia | 0.11.4 | BSD-3-Clause | Yevhenii Reizner – https://github.com/RazrFalcon/tiny-skia |
| tiny-skia-path | 0.11.4 | BSD-3-Clause | Yevhenii Reizner – https://github.com/RazrFalcon/tiny-skia/tree/master/path |
| tinystr | 0.8.5 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | Lokathor – https://github.com/Lokathor/tinyvec |
| tokio | 1.54.1 | MIT | Tokio Contributors – https://github.com/tokio-rs/tokio |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| toml_edit | 0.25.21+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml |
| tracing | 0.1.44 | MIT | Eliza Weisman, Tokio Contributors – https://github.com/tokio-rs/tracing |
| tracing-attributes | 0.1.31 | MIT | Tokio Contributors, Eliza Weisman, David Barsky – https://github.com/tokio-rs/tracing |
| tracing-core | 0.1.36 | MIT | Tokio Contributors – https://github.com/tokio-rs/tracing |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | Caleb Maclennan, Laurenz Stampfl, Yevhenii Reizner – https://github.com/harfbuzz/ttf-parser |
| tungstenite | 0.26.2 | MIT OR Apache-2.0 | Alexey Galakhov, Daniel Abramov – https://github.com/snapview/tungstenite-rs |
| type-map | 0.5.1 | MIT/Apache-2.0 | Jacob Brown – https://github.com/kardeiz/type-map |
| typenum | 1.20.1 | MIT OR Apache-2.0 | https://github.com/paholg/typenum |
| uds_windows | 1.2.1 | MIT | Azure IoT Edge Devs, Harald Hoyer – https://github.com/haraldh/rust_uds_windows |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | David Tolnay – https://github.com/dtolnay/unicode-ident |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | kwantam, Manish Goregaokar – https://github.com/unicode-rs/unicode-normalization |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | kwantam, Manish Goregaokar – https://github.com/unicode-rs/unicode-segmentation |
| unicode-width | 0.1.14 | MIT OR Apache-2.0 | kwantam, Manish Goregaokar – https://github.com/unicode-rs/unicode-width |
| unicode-xid | 0.2.6 | MIT OR Apache-2.0 | erick.tryzelaar, kwantam, Manish Goregaokar – https://github.com/unicode-rs/unicode-xid |
| url | 2.5.9 | MIT OR Apache-2.0 | The rust-url developers – https://github.com/servo/rust-url |
| utf-8 | 0.7.6 | MIT OR Apache-2.0 | Simon Sapin – https://github.com/SimonSapin/rust-utf8 |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | Henri Sivonen – https://github.com/hsivonen/utf8_iter |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | Henri Sivonen – https://github.com/hsivonen/utf_types |
| version_check | 0.9.5 | MIT/Apache-2.0 | Sergio Benitez – https://github.com/SergioBenitez/version_check |
| walkdir | 2.5.1 | Unlicense/MIT | Andrew Gallant – https://github.com/BurntSushi/walkdir |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | The Cranelift Project Developers – https://github.com/bytecodealliance/wasi |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasi-rs |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen |
| wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared |
| wayland-backend | 0.3.17 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-client | 0.31.15 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-csd-frame | 0.3.0 | MIT | Kirill Chibisov – https://github.com/rust-windowing/wayland-csd-frame |
| wayland-cursor | 0.31.14 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-protocols | 0.32.13 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-protocols-experimental | 20250721.0.1 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-protocols-misc | 0.3.12 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-protocols-plasma | 0.3.12 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-protocols-wlr | 0.3.12 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-scanner | 0.31.11 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| wayland-sys | 0.31.11 | MIT | Elinor Berger – https://github.com/smithay/wayland-rs |
| web-sys | 0.3.107 | MIT OR Apache-2.0 | The wasm-bindgen Developers – https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys |
| web-time | 1.1.0 | MIT OR Apache-2.0 | https://github.com/daxpedda/web-time |
| webbrowser | 1.2.8 | MIT OR Apache-2.0 | Amod Malviya @amodm – https://github.com/amodm/webbrowser-rs |
| weezl | 0.1.12 | MIT OR Apache-2.0 | The image-rs Developers – https://github.com/image-rs/weezl |
| wgpu | 22.1.0 | MIT OR Apache-2.0 | gfx-rs developers – https://github.com/gfx-rs/wgpu |
| wgpu-core | 22.1.0 | MIT OR Apache-2.0 | gfx-rs developers – https://github.com/gfx-rs/wgpu |
| wgpu-hal | 22.0.0 | MIT OR Apache-2.0 | gfx-rs developers – https://github.com/gfx-rs/wgpu |
| wgpu-types | 22.0.0 | MIT OR Apache-2.0 | gfx-rs developers – https://github.com/gfx-rs/wgpu |
| widestring | 1.2.1 | MIT OR Apache-2.0 | https://github.com/VoidStarKat/widestring-rs |
| winapi | 0.3.9 | MIT/Apache-2.0 | Peter Atashian – https://github.com/retep998/winapi-rs |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | Peter Atashian – https://github.com/retep998/winapi-rs |
| winapi-util | 0.1.11 | Unlicense OR MIT | Andrew Gallant – https://github.com/BurntSushi/winapi-util |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | Peter Atashian – https://github.com/retep998/winapi-rs |
| windows | 0.52.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows | 0.58.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-core | 0.52.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-core | 0.58.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-implement | 0.58.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-interface | 0.58.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-result | 0.2.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-strings | 0.1.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | Microsoft – https://github.com/microsoft/windows-rs |
| winit | 0.30.13 | Apache-2.0 | The winit contributors, Pierre Krieger – https://github.com/rust-windowing/winit |
| winnow | 1.0.5 | MIT | https://github.com/winnow-rs/winnow |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Alex Crichton – https://github.com/bytecodealliance/wit-bindgen |
| writeable | 0.6.4 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| x11-dl | 2.21.0 | MIT | daggerbot, Erle Pereira, AltF02 – https://github.com/AltF02/x11-rs.git |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | Uli Schlachter, Eduardo Sánchez Muñoz, notgull – https://github.com/psychon/x11rb |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | Uli Schlachter, Eduardo Sánchez Muñoz, notgull – https://github.com/psychon/x11rb |
| xcursor | 0.3.11 | MIT | Samuele Esposito – https://github.com/esposm03/xcursor-rs |
| xdg-home | 1.3.0 | MIT | Zeeshan Ali Khan – https://github.com/zeenix/xdg-home |
| xkbcommon-dl | 0.4.2 | MIT | Francesca Frangipane – https://github.com/rust-windowing/xkbcommon-dl |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | John Nunley – https://github.com/notgull/xkeysym |
| xml-rs | 0.8.29 | MIT | Vladimir Matveev – https://github.com/kornelski/xml-rs |
| yoke | 0.8.4 | Unicode-3.0 | Manish Goregaokar – https://github.com/unicode-org/icu4x |
| yoke-derive | 0.8.4 | Unicode-3.0 | Manish Goregaokar – https://github.com/unicode-org/icu4x |
| zbus | 4.4.0 | MIT | Zeeshan Ali Khan – https://github.com/dbus2/zbus/ |
| zbus-lockstep | 0.4.4 | MIT | Luuk van der Duim, Tait Hoyem – https://github.com/luukvanderduim/zbus-lockstep |
| zbus-lockstep-macros | 0.4.4 | MIT | Luuk van der Duim – https://github.com/luukvanderduim/zbus-lockstep |
| zbus_macros | 4.4.0 | MIT | Marc-André Lureau, Zeeshan Ali Khan – https://github.com/dbus2/zbus/ |
| zbus_names | 3.0.0 | MIT | Zeeshan Ali Khan – https://github.com/dbus2/zbus/ |
| zbus_xml | 4.0.0 | MIT | Zeeshan Ali Khan – https://github.com/dbus2/zbus/ |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy |
| zerofrom | 0.1.8 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | Manish Goregaokar – https://github.com/unicode-org/icu4x |
| zerotrie | 0.2.5 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| zerovec | 0.11.9 | Unicode-3.0 | The ICU4X Project Developers – https://github.com/unicode-org/icu4x |
| zerovec-derive | 0.11.7 | Unicode-3.0 | Manish Goregaokar – https://github.com/unicode-org/icu4x |
| zlib-rs | 0.6.9 | Zlib | https://github.com/trifectatechfoundation/zlib-rs |
| zmij | 1.0.23 | MIT | David Tolnay – https://github.com/dtolnay/zmij |
| zune-core | 0.5.4 | MIT OR Apache-2.0 OR Zlib | https://github.com/etemesi254/zune-image |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | caleb – https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg |
| zvariant | 4.2.0 | MIT | Zeeshan Ali Khan – https://github.com/dbus2/zbus/ |
| zvariant_derive | 4.2.0 | MIT | Zeeshan Ali Khan – https://github.com/dbus2/zbus/ |
| zvariant_utils | 2.1.0 | MIT | Zeeshan Ali Khan, turbocooler – https://github.com/dbus2/zbus/ |

Alle diese Lizenzen sind mit der GPL 3 vereinbar (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0, Unlicense, 0BSD). Wo mehrere zur Wahl stehen („OR“), gilt jeweils die Wahl, die mit der GPL zusammenpasst.

## Lizenztexte

### MIT-Lizenz

```
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

Das Urheberrecht („Copyright (c) …“) liegt bei den in der Tabelle genannten Urhebern der jeweiligen Bibliothek.

### Apache License 2.0

```
Apache License
                        Version 2.0, January 2004
                     https://www.apache.org/licenses/LICENSE-2.0

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	https://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

### Zlib-Lizenz

```
This software is provided 'as-is', without any express or implied warranty. In no event will the authors be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and redistribute it freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
```

### BSD-2/3-Clause, ISC, 0BSD, Unicode-3.0, CC0-1.0, Unlicense

Die Texte stehen in den Quellpaketen der jeweiligen Bibliothek (Datei LICENSE bzw. COPYING) und unter https://spdx.org/licenses/ .

### SIL Open Font License 1.1 (Inter, KaTeX)

Der vollständige Text liegt in `assets/fonts/OFL-Inter.txt` und `assets/fonts/OFL-KaTeX.txt` und im Paket (`LIZENZEN.txt`, `OFL-Inter.txt`).
