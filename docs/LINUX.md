# Linux und Windows (Stand: Entwicklung)

Die App läuft auf Linux, und die Verschlüsselung geschützter Abschnitte ist dort in reinem Rust umgesetzt
(PBKDF2-SHA256, AES-256-CBC, HMAC-SHA256 – dieselben Bytes wie unter macOS, Bibliotheken sind austauschbar).

Bauen: `sh scripts/build-linux.sh` → `dist/notizbuch-linux.tar.gz` (Programm und `.desktop`-Datei).

## Was unter Linux noch fehlt
Alles, was direkt an macOS hängt, ist dort ein Platzhalter (`src/macos.rs`, Zweig ohne `macos`):
- native Menüleiste und Kontextmenüs: die Menüleiste wird unter Linux/Windows oben im Fenster von der App selbst gezeichnet (`panels::menu_bar`, dieselben Menüs wie am Mac); Kontextmenüs fehlen noch
- Zwischenablage mit Bildern und Formaten, Screenshot, Seitenvorschau (QuickLook)
- Texterkennung (OCR) in Bildern und Handschrift, Rechtschreibprüfung
- Audio-Aufnahme und -Wiedergabe, PDF-Ausgabe über das System, Druckdialog
- Dock-Menü, `notizbuch://`-Links, „Öffnen mit“

Windows: gleiche Lücken; zusätzlich ist der Bau noch nicht ausprobiert.
