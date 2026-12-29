# Live-Webserver

Stand: seit Dezember 2026 in `main` (noch ohne Release), am Mac noch ungetestet. Das Hauptprogramm ohne Einschalten des Servers verhält sich wie bisher
(der Server startet nie von selbst, nur über *Einstellungen → Webserver*).

## Was es kann
- *Einstellungen → Webserver*: Schalter **Live-Webserver**, Port, **Im lokalen Netz** (sonst nur `127.0.0.1`), **Passwort**,
  **Kopplung**. Die Adresse wird angezeigt und lässt sich kopieren.
- Jeder Browser, der die Adresse öffnet (und das Passwort kennt), sieht dasselbe Notizbuch-Fenster, angepasst an
  seine Fenstergröße und Pixeldichte, und kann schreiben, markieren, zeichnen, blättern, Menüs und Dialoge benutzen.
- **Gekoppelt**: Host und alle Browser zeigen dieselbe Seite (wer blättert, blättert für alle).
  **Ungekoppelt**: jeder navigiert für sich. Wer auf derselben Seite ist, sieht Änderungen der anderen sofort.
- Dialoge, die am Mac eine Datei wählen („Bild …“, „Datei …“, CSV, PDF …), fragen im Browser nach einem **Upload** vom
  eigenen Gerät. Dialoge „Sichern unter“ (Export, PDF, Sicherung) schreiben auf dem Host in `web-out/` und bieten die Datei
  im Browser als **Download** an. Am Host geht dabei nie ein Dialog auf.

## Architektur und Entscheidungen
**Kernidee: Der Host rechnet, der Browser malt.** Die App hat 38 000 Zeilen mit Dateizugriff, Threads, macOS-APIs und
CommonCrypto und lässt sich nicht sinnvoll nach Wasm übersetzen. Statt sie zu portieren, läuft für jeden Browser im Host eine
eigene unsichtbare App-Sitzung (`web/session.rs`) mit eigenem egui-Kontext, eigener Navigation, eigenem Auswahlzustand,
eigenen Dialogen, Rückgängig-Verlauf usw. Der Browser bekommt nur die fertigen Dreiecksnetze und Texturen (`web/wire.rs`,
deflate-komprimiert, nur bei Änderung) und schickt Maus, Tastatur, Zwischenablage und Fenstergröße zurück (JSON, `web/proto.rs`).
Der **Wasm-Teil** (`webclient/`, 142 KB) dekodiert die Bilder und malt sie mit WebGL (`egui_glow`). Das Bild ist deshalb
pixelgleich zum Host, mit allen Funktionen, ohne zweite Implementierung.

**Synchronisation ohne CRDT.** Alle Sitzungen und das Hauptfenster laufen nacheinander im UI-Thread des Hosts. Vor jedem Bild
einer Sitzung wird die *eine* Bibliothek des Hosts hineingetauscht (`mem::swap`, O(1)) und danach zurück. Es gibt also nur
**eine** Wahrheit; Text, Zeichnungen, Tabellen usw. sind sofort für alle sichtbar, ohne Zusammenführen, ohne Konflikte
(letzter Schreiber gewinnt je Bedienschritt). Ein Zähler erkennt Änderungen; betroffene Sitzungen rechnen ein neues Bild.
Das Speichern übernimmt wie bisher nur der Host; Sitzungen speichern nichts.
Ein CRDT wäre nötig, wenn Clients offline schreiben oder das Fenster selbst im Browser laufen soll. Das ist hier bewusst
nicht der Fall.

**Server** (`web/server.rs`): eigene kleine HTTP/1.1-Schicht auf `std::net` plus `tungstenite` für WebSocket, Thread je
Verbindung, keine async-Laufzeit (kleine Abhängigkeitsliste, leicht prüfbar). Alles, was egui oder die Bibliothek berührt,
läuft ausschließlich im UI-Thread; die Server-Threads reichen Nachrichten über Kanäle weiter und wecken das Fenster.

**Sicherheit**
- Standard: nur `127.0.0.1`. „Im lokalen Netz“ (`0.0.0.0`) lässt sich **nur mit Passwort** einschalten.
- Passwort: nie im Klartext gespeichert (Salz + 100 000-fach verkettetes SHA-256 in der Bibliothek), Vergleich in konstanter Zeit.
  Anmeldung erzeugt ein zufälliges Cookie (`HttpOnly`, `SameSite=Strict`, 12 h). Ohne Cookie gibt es weder WebSocket,
  Upload noch Download.
- Begrenzung: fünf falsche Anmeldungen je Adresse in 5 Minuten, dann eine Minute Sperre (HTTP 429). Höchstens 8 gleichzeitige
  Clients, 200 MB je Upload, Kopf ≤ 16 KB, WebSocket-Nachrichten ≤ 1 MB, höchstens 4000 Nachrichten/s je Client.
- WebSocket und Upload prüfen `Origin` gegen `Host` (Schutz vor fremden Webseiten).
- Antworten mit `Content-Security-Policy`, `X-Frame-Options: DENY`, `nosniff`, `no-store`.
- Dateinamen von Uploads werden von Pfaden und Sonderzeichen befreit; Downloads nur über zufällige Kennungen.
- Rückfragen („Wirklich löschen?“) gelten im Browser als **abgelehnt**; die Zwischenablage des Hosts wird Browsern nie gezeigt.
- **TLS gibt es nicht eingebaut.** Im Heimnetz ist `http` hinnehmbar; sonst ein VPN (WireGuard, Tailscale) oder einen
  TLS-Proxy davorsetzen (z. B. `caddy reverse-proxy --from notizbuch.example --to 127.0.0.1:8787`; der Proxy muss WebSocket
  durchreichen und `X-Forwarded-Proto: https` setzen, dann bekommt das Cookie `Secure`). Absicht: keine Zertifikate selbst
  verwalten, kein Konto, kein Dienst.
- Wer angemeldet ist, kann alles tun, was am Host möglich ist (auch Notizen löschen). Das Passwort ist der Schutz.

**Neue Abhängigkeiten** (alle mit GPL-3-kompatibler Lizenz, `THIRD-PARTY-LICENSES.md` ist ergänzt):
`tungstenite` (MIT/Apache-2.0) mit seinen Hilfspaketen (`sha1`, `base64`, `httparse`, `data-encoding`, `utf-8`, `bytes`, `rand`),
`getrandom` (MIT/Apache-2.0, zuvor nur außerhalb macOS). Der Wasm-Client nutzt `egui`/`egui_glow` (MIT/Apache-2.0, dieselbe Version
wie die App), `wasm-bindgen`, `web-sys` (MIT/Apache-2.0) und `miniz_oxide` (MIT/Zlib/Apache-2.0).

## Dateien
| Datei | Inhalt |
|---|---|
| `src/web/mod.rs` | `Hub` (Server, Sitzungen, Kopplung), Einstellungsseite |
| `src/web/session.rs` | eine Browser-Sitzung, Ereignisse, Dialog-Umleitung |
| `src/web/server.rs`, `auth.rs` | HTTP/WebSocket, Anmeldung, Begrenzung |
| `src/web/wire.rs`, `proto.rs` | Bildformat (Host ↔ Wasm) und Nachrichten |
| `src/fd.rs` | Ersatz für `rfd`: echte Dialoge am Host, Upload/Download im Browser |
| `webclient/` | Wasm-Renderer (Rust) und `dist/` (JS, HTML, fertiges Wasm; eingecheckt) |
| `scripts/build-web.sh` | baut `webclient/dist` neu (nur nötig, wenn `webclient/` oder `wire.rs` sich ändern) |

Berührte Stellen im bestehenden Code (klein): `App::update` (zwei Aufrufe), `show_frame` (Fenster optional), Tab „Webserver“
in `prefs.rs`, `rfd::…` → `crate::fd::…` überall, Schutz der Zwischenablage-Funktionen in `macos.rs`, Feld `Settings.web`
(`#[serde(default)]`, alte Bibliotheken bleiben lesbar).

## Bekannte Grenzen / noch offen
- Latenz: jede Eingabe läuft zum Host und das Bild zurück. Im WLAN ok, übers Internet spürbar. Kein Delta-Bild, jedes
  geänderte Bild wird komplett (komprimiert) gesendet.
- Der Host muss laufen. Ist sein Fenster verdeckt oder minimiert, kann macOS das Programm drosseln (App Nap) und die
  Browser-Bilder bleiben stehen. Solange der Server läuft, bittet Notizbuch macOS darum, das nicht zu tun (`macos::keep_awake`);
  ob das auf jedem Mac reicht, ist noch nicht ausprobiert. Wenn nicht: Fenster sichtbar lassen (es darf hinter anderen liegen).
- Touch: ein Finger wirkt wie die Maus (zeichnen, markieren), zwei Finger scrollen und zoomen (Pinch). Apple-Pencil-Druck fehlt noch.
  Mausrad, Trackpad und Stift am Computer funktionieren. Die Logik prüft `node webclient/test-touch.js webclient/dist/main.js`;
  am echten Handy oder iPad ist sie noch nicht ausprobiert.
- Zwischenablage: Einfügen von **Text** und von **Bildern** (Screenshot oder kopiertes Bild, ⌘V, bis 30 MB) aus dem Browser geht.
  Kopieren schreibt in die Zwischenablage des Browsers (braucht `https` oder `localhost`, sonst Ersatzweg).
- Schmale Fenster (< 900 pt, z. B. Handy): die App ist für ≥ 900 pt gebaut und wird dann **verkleinert** gezeichnet (wie am Host).
  Eine echte Handy-Anordnung gibt es nicht; in sehr schmalen Fenstern überlappen sich Teile des Menübands.
- Mikrofon-Aufnahme, Sprachausgabe, native Menüleiste und macOS-Systemdialoge sind in Browser-Sitzungen aus.
- Kennwortgeschützte Abschnitte: Der Browser muss sie selbst entsperren (eigene Sitzung); Entsperren am Host gilt nicht für ihn.
- Rückgängig ist je Sitzung getrennt und stellt den ganzen Seitenstand wieder her (überschreibt dabei Änderungen anderer).
- Port, Netz und Passwort lassen sich bei laufendem Server ändern; sie gelten nach „Änderungen übernehmen“ (startet den Server
  neu, verbundene Browser müssen sich neu anmelden).
- Nicht auf dem Mac ausprobiert (nur Linux-VM, Headless-Chromium); siehe Teststeps unten.

## Teststeps am Mac
1. `git pull && sh scripts/lokal-aktualisieren.sh` (oder `cargo run --release`).
   Die Bibliothek bleibt unverändert; zum Probieren mit einer Kopie: `APPDATA=/pfad/test cargo run --release`.
2. *Einstellungen (⌘,) → Webserver*: Schalter einschalten. Adresse (`http://127.0.0.1:8787`) im Browser öffnen:
   dasselbe Fenster erscheint. Schreiben, markieren, zeichnen, Seite wechseln, Menüs und Rechtsklick ausprobieren.
3. Zweites Fenster/Gerät: „Im lokalen Netz“ erst nach **Passwort setzen** einschalten (Server aus, ändern, wieder an), vom
   Handy/Laptop `http://<Mac-IP>:8787` öffnen, anmelden. Falsche Passwörter: nach 5 Versuchen Sperre.
4. **Kopplung**: aus: Host und Browser auf verschiedenen Seiten, dann auf dieselbe Seite: tippen im einen erscheint live im anderen.
   Ein: blättern am Host blättert den Browser mit und umgekehrt.
5. **Einfügen → Bild** im Browser: es erscheint eine Aufforderung, eine Datei vom Gerät zu wählen; danach liegt das Bild auf der Seite
   (auch am Host). **Exportieren → PDF** im Browser: Download wird angeboten.
6. Server ausschalten: Browser zeigt „Verbindung getrennt“.

Ende-zu-Ende geprüft am 28.12.2026 (Linux-VM, Headless-Chromium mit Software-WebGL): Das ganze Fenster erscheint im Browser, Klicken und Tippen
(auch Leerzeichen) ändert den Text in der Bibliothek des Hosts, Fenstergröße ändern passt die Ansicht an. Wiederholbar mit
`NB_E2E_SECS=60 cargo test serve_for_browser -- --ignored --nocapture` (Server auf Port 8799) und einem Browser-Skript.

Automatisch geprüft (`cargo test web`): Anmeldung, Sperre, Origin, Bild-Ende-zu-Ende über echten WebSocket, Bildformat,
Ereigniszuordnung, Synchronisation Browser → Host → anderer Browser, Kopplung, Upload-Ersatz für Dateidialoge, Rückfragen.
