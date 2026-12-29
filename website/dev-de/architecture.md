# Architektur

## Das große Bild

```text
                 ┌──────────────────────────── App (app.rs) ─────────────────────────────┐
 Menüs, Tasten ─▶│ commands.rs (Cmd) ─▶ Zustand: Library, Auswahl, Undo, Dialoge         │
 Maus            │        │                                  │                           │
                 │  canvas.rs, panels.rs, ribbon.rs  ◀── mac.rs / style.rs / skin.rs      │
                 └────────┼──────────────────────────────────┼───────────────────────────┘
                          ▼                                  ▼
                   egui (Immediate Mode)               store.rs ─▶ bibliothek/ auf der Platte
                          ▼                                  ▲
                    eframe / winit / glow             crypto.rs für geschützte Abschnitte
```

- **Ein Prozess, eine Bibliothek.** `App` besitzt im Speicher eine `model::Library`. egui zeichnet die ganze Oberfläche in jedem Bild aus diesem Zustand neu (Immediate Mode); ein eigenes View-Modell gibt es nicht.
- **Alles, was der Nutzer tun kann, ist ein `Cmd`.** Menüleiste, Kontextmenüs, Befehlspalette und Kurzbefehle erzeugen `Cmd`-Werte, die `commands.rs` ausführt. Eine Funktion fügst du hinzu mit einem `Cmd`, einem Handler und einem Eintrag an den Stellen, wo sie erscheinen soll.
- **Plattformcode ist abgetrennt.** `macos.rs` (objc2, FFI) enthält alles, was nur macOS betrifft. Unter Linux und Windows liefert `linuxsys.rs` dieselben Dienste mit optionalen Systemprogrammen. Code außerhalb dieser Dateien darf keine System-APIs direkt aufrufen.

## Datenmodell

```text
Library
├─ notebooks[] ─ sections[] ─ pages[] ─ items[] (Container: id, x, y, w, body)
│                           └─ sealed[]  (verschlüsselte Seiten eines gesperrten Abschnitts)
├─ secmeta{ Abschnittsnummer → group, template, lock, hint }
├─ trash[], templates[]
├─ settings (Settings)
└─ next_id
```

Eine Seite ist eine freie Fläche: Container lassen sich überall platzieren (`x`, `y`, `w`). Der `Body` eines Containers ist Text, Tabelle, Bild, Graph, Diagramm, Webansicht, eingebettete Seite, Datei oder Formel. Tinte gehört zur Seite, nicht zu einem Container. Jede Nummer (Notizbuch, Abschnitt, Seite, Container) kommt aus `Library::new_id` und ist daher in der ganzen Bibliothek eindeutig. Die gespeicherte Form steht unter [Bibliothek auf der Platte](format-library.md).

## Ablage

- **Autosave** läuft alle zwei Sekunden und schreibt nur geänderte Seiten (`Store::save` vergleicht jede Seite mit dem, was zuletzt geschrieben oder gelesen wurde).
- Jede Seite ist eine eigene Datei; Struktur, Einstellungen, Papierkorb und Vorlagen stehen in `bibliothek/index.json`. Bilder und Anhänge sind eigene Dateien, auf die per Name verwiesen wird.
- Schreiben ist atomar (temporäre Datei, dann umbenennen), und alle Seitendateien liegen **vor** der Aktualisierung des Index bereit, damit der Index nie auf eine fehlende Datei zeigt.
- Beschädigte Daten werden abgesondert, nicht gelöscht: Nicht lesbare Seiten werden zu einer Platzhalterseite und eine Kopie bleibt erhalten; ein beschädigter Index wird aus `index.json.bak` oder einer Tagessicherung wiederhergestellt.
- Eine Sperrdatei (`sperre`) hält zwei Instanzen vom selben Datenordner fern; ein Hinweis erscheint, wenn zuletzt ein anderer Rechner den Ordner benutzt hat oder der Ordner in einem Sync-Dienst liegt (iCloud, Dropbox, …). Von außen geänderte Dateien erkennt die App an Größe und Zeit, solange sie läuft; die andere Fassung bleibt in `seiten/.konflikt/`.

## Geschützte Abschnitte und Verschlüsselung

- Kennwort → PBKDF2-HMAC-SHA256 (600.000 Runden) → AES-Schlüssel und HMAC-Schlüssel. Seiten und angehängte Dateien werden einzeln mit AES-256-CBC verschlüsselt und mit HMAC-SHA256 beglaubigt (siehe [verschlüsselte Seiten](format-library.md#verschlüsselte-seiten)).
- Ein *gesperrter* Abschnitt hat leere `pages` und seinen Inhalt in `sealed`. Ein *entsperrter* Abschnitt wird im Speicher entschlüsselt; auf der Platte bleibt er verschlüsselt.
- `keys: HashMap<Abschnittsnummer, Key>` lebt nur im Speicher. Die Schlüssel werden verworfen, wenn der Abschnitt sperrt (von Hand, nach Untätigkeit, nach dem Ruhezustand).
- Regeln für neuen Code (auch in `CLAUDE.md`):
  1. Lege nie eine Seite in einen gesperrten Abschnitt; nutze `App::move_page`.
  2. Jede neue Stelle, die Seiteninhalt speichert oder kopiert (Verlauf, Papierkorb, Vorlagen, Export, temporäre Dateien), muss geschützte Seiten behandeln: verschlüsselt oder ausgeschlossen. Entschlüsselte temporäre Kopien gehören nur nach `.offen/`.
  3. Lies Bilder und Anhänge über `store::read_file` oder `App::plain_path`, nie direkt.
- macOS nutzt CommonCrypto; andere Systeme die RustCrypto-Pakete (`aes`, `cbc`, `hmac`, `pbkdf2`). Beide erzeugen dieselben Bytes, daher funktioniert eine Bibliothek auf jedem System.

## Oberfläche und Designsystem

Die Oberfläche folgt den Apple Human Interface Guidelines. Bausteine und Farben kommen aus `mac.rs` und `style.rs`; der aktive Skin (`skin.rs`) überschreibt `mac::Pal`. Neue Oberfläche muss Farben aus `mac::pal()`, vorhandene Bedienelemente und Animationshelfer (`mac::anim`, `mac::ease_out`) nutzen und in hellem wie dunklem Modus stimmen. Selten Gebrauchtes gehört in Untermenüs oder Einstellungen, nicht ins Menüband.

## Sprache der Oberfläche

Deutsch ist die Sprache im Code. `lang::tr(deutsch)` liefert für einen bekannten deutschen Text den englischen und reicht alles andere unverändert durch; eine fehlende Übersetzung zeigt also Deutsch und bricht nie etwas. Neue Texte kommen in die Tabelle in `lang.rs`.

## Plugins und Skins

Beides sind datengesteuerte Erweiterungspunkte ohne Code-Laden: Plugins sind externe Programme ([Plugin-Entwicklung](plugin-development.md)), Skins sind JSON ([Skin-Dateien](format-nbskin.md)). Keins von beiden kann Code im Prozess der App ausführen.

## Live-Webserver

Optional und standardmäßig aus (*Einstellungen › Webserver*); Quelle in `src/web/`.

- **Der Host rechnet, der Browser malt.** Für jeden Browser führt der Host eine unsichtbare `App`-Sitzung (`session.rs`) mit eigenem egui-Kontext, eigener Navigation, Auswahl und eigenen Dialogen, aber **derselben Bibliothek** wie das Hauptfenster. Die Sitzung schickt fertige Dreiecksnetze und Texturen (`wire.rs`, deflate-komprimiert, nur bei Änderung). Der WebAssembly-Client in `webclient/` dekodiert sie und malt mit WebGL. Maus, Tastatur, Zwischenablage und Größe gehen als JSON (`proto.rs`) über einen WebSocket zurück.
- **Synchronisation ohne CRDT.** Alle Sitzungen und das Hauptfenster laufen nacheinander im UI-Thread des Hosts. Vor jedem Bild einer Sitzung wird die eine Bibliothek des Hosts hineingetauscht und danach zurück. Es gibt eine Wahrheit, also kein Zusammenführen und keine Konflikte; je Bedienschritt gewinnt der letzte Schreiber. Gespeichert wird nur vom Host.
- **Server:** eine kleine HTTP/1.1-Schicht auf `std::net` plus `tungstenite`, ein Thread je Verbindung, keine async-Laufzeit. Alles, was egui oder die Bibliothek berührt, läuft nur im UI-Thread; die Server-Threads reichen Nachrichten über Kanäle weiter.
- **Sicherheit:** standardmäßig nur Loopback; Freigabe im lokalen Netz verlangt ein Passwort; gesalzener, mehrfach verketteter SHA-256-Passwort-Hash; zufälliges Cookie mit `HttpOnly` und `SameSite=Strict`; Begrenzung nach falschen Anmeldungen; `Origin`-Prüfung bei WebSocket und Upload; strenge Antwort-Header; kein eingebautes TLS (VPN oder TLS-Proxy nutzen). Einzelheiten in `docs/WEBSERVER.md`.
- Der gebaute Client in `webclient/dist/` ist eingecheckt, damit niemand eine Wasm-Werkzeugkette braucht; neu bauen mit `sh scripts/build-web.sh`.

## Updates

`updater.rs` fragt die öffentlichen GitHub-Releases ab (ohne Token, ohne eigenen Server), zeigt einen Hinweis und kann die App auf Wunsch ersetzen. Es läuft nie, wenn die Einstellung *Nach Updates suchen* aus ist.

## Rahmenbedingungen, die den Code prägen

- Nur, was **ohne Apple-Developer-Account, Server oder Bezahldienst** funktioniert.
- Ein Nutzer, lokale Daten, kein Netz außer der optionalen Update-Abfrage und dem optionalen Webserver.
- Der Code baut mit vielen harmlosen Warnungen und ist **nicht** mit `rustfmt` formatiert: am vorhandenen Stil orientieren, keine ganzen Dateien umformatieren.
- Einige Dateien beginnen mit einem UTF-8-Byte-Order-Mark; beim Bearbeiten per Skript erhalten.
