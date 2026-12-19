# Notizbuch unter Linux (Entwicklungsstand)

Notizbuch ist eine Mac-App. Unter Linux läuft sie als Entwicklungsstand: Notizen schreiben, ordnen und verschlüsseln geht, einige Teile fehlen noch.

## Bauen
Voraussetzung ist [Rust](https://rustup.rs) samt den üblichen Entwicklungspaketen für Fenster und Grafik (X11 oder Wayland, OpenGL).
```sh
sh scripts/build-linux.sh
```
Ergebnis: `dist/notizbuch-linux.tar.gz` mit dem Programm und einer `.desktop`-Datei. Entpacken, `notizbuch` starten, die `.desktop`-Datei nach `~/.local/share/applications/` kopieren, damit die App im Anwendungsmenü erscheint.

## Verschlüsselung
Geschützte Abschnitte nutzen unter Linux dieselben Verfahren wie am Mac (PBKDF2-SHA256, AES-256-CBC, HMAC-SHA256). Die Dateien sind zwischen beiden Systemen austauschbar.

## Was noch fehlt
Alles, was direkt an macOS hängt, ist unter Linux ein Platzhalter:
- Native Menüs: Menüleiste und Kontextmenüs zeichnet die App selbst (Menüleiste oben im Fenster, Rechtsklick-Menüs am Mauszeiger), dieselben Menüs wie am Mac
- Zwischenablage: Text und Bilder gehen (arboard), andere Formate nicht; Bildschirmfoto, Seitenvorschau
- Texterkennung in Bildern und Handschrift, Rechtschreibprüfung
- Tonaufnahme und -wiedergabe, PDF-Ausgabe über das System, Druckdialog
- Dock-Menü, `notizbuch://`-Links, „Öffnen mit“

Windows hat dieselben Lücken; der Bau ist dort noch nicht ausprobiert.
