# Notizbuch unter Linux (Entwicklungsstand)

Notizbuch ist eine Mac-App. Unter Linux läuft sie als Entwicklungsstand: Notizen schreiben, ordnen und verschlüsseln geht, einige Teile fehlen noch.

## Bauen
Voraussetzung ist [Rust](https://rustup.rs) samt den üblichen Entwicklungspaketen für Fenster und Grafik (X11 oder Wayland, OpenGL).
```sh
sh scripts/build-linux.sh
```
Ergebnis: `dist/Notizbuch-vX.Y.Z-linux-x64.tar.gz` (plus `.sha256`) mit Programm, Symbol, `.desktop`-Datei und `installieren.sh`. Das Paket wird lokal gebaut und an die Veröffentlichung gehängt (`gh release upload`). Entpacken und `sh installieren.sh` ausführen: das Programm kommt nach `~/.local/bin`, die App erscheint im Anwendungsmenü. Die Notizen liegen in `~/.local/share/Notizbuch`. Tastenkürzel nutzen Strg statt ⌘. Notizbuch meldet neue Versionen in der Statusleiste und ersetzt sich auf Wunsch selbst (Einstellungen › Allgemein › Updates); notfalls lädst du das Paket von der Release-Seite.

## Verschlüsselung
Geschützte Abschnitte nutzen unter Linux dieselben Verfahren wie am Mac (PBKDF2-SHA256, AES-256-CBC, HMAC-SHA256). Die Dateien sind zwischen beiden Systemen austauschbar.

## Optionale Systemprogramme
Diese Funktionen nutzen kleine Programme, wenn sie installiert sind (`src/linuxsys.rs`); sonst sind sie aus:

| Funktion | Programm |
|---|---|
| Rechtschreibprüfung | `hunspell` mit Wörterbuch `de_DE` (und `en_US`) |
| Texterkennung in Bildern | `tesseract` (deu, eng) |
| PDF-Seiten als Bilder, PDF-Suche | `pdftoppm`, `pdftotext` (poppler-utils) |
| Drucken | `lp` (CUPS), sonst `xdg-open` |
| Tonaufnahme | `arecord` (alsa-utils) |
| Wiedergabe mit Springen und Tempo | `ffplay` (ffmpeg); sonst `paplay` oder `aplay` ohne beides |

Debian/Ubuntu: `sudo apt install hunspell hunspell-de-de tesseract-ocr tesseract-ocr-deu poppler-utils cups-client alsa-utils ffmpeg`.

## Was noch fehlt
Alles, was direkt an macOS hängt, ist unter Linux ein Platzhalter:
- Native Menüs: Menüleiste und Kontextmenüs zeichnet die App selbst (Menüleiste oben im Fenster, Rechtsklick-Menüs am Mauszeiger), dieselben Menüs wie am Mac
- Zwischenablage: Text und Bilder gehen, andere Formate nicht; Bildschirmfoto und Seitenvorschau fehlen
- Dock-Menü, `notizbuch://`-Links, „Öffnen mit“

Windows hat dieselben Lücken; das Paket baut `scripts\release-windows.ps1` und läuft auf Windows 11 (siehe STATUS.md).
