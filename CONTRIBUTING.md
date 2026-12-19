# Mitwirken

Danke für dein Interesse! Notizbuch ist eine lokale Mac-App in Rust (egui).

## Fehler und Ideen
Lege ein [Issue](../../issues/new/choose) an. Bei Fehlern helfen: Schritte zum Nachmachen, erwartetes und tatsächliches Ergebnis, Version der App und von macOS. **Hänge keine echten Notizen an.**
Sicherheitslücken bitte nicht öffentlich melden, siehe [SECURITY.md](SECURITY.md).

## Code beitragen
1. Fork anlegen oder Branch `aufgabe/<nummer>-kurzname` erstellen, nie direkt auf `main` arbeiten.
2. Aufbau, Gestaltungsregeln (Apple Human Interface Guidelines, vorhandene Bausteine aus `mac.rs`) und Testwege stehen in [CLAUDE.md](CLAUDE.md). Bitte vorher lesen.
3. `cargo test` muss grün sein; für Änderungen an der Oberfläche ein Bildschirmfoto (`sh scripts/shot.sh`) beilegen.
4. Neue Felder im Datenmodell mit `#[serde(default)]`, damit alte Bibliotheken lesbar bleiben. Geschützte Abschnitte müssen verschlüsselt bleiben.
5. Was nur am Mac prüfbar ist, kommt mit Nummer in [MAC-TESTS.md](MAC-TESTS.md).
6. Pull Request mit der Vorlage öffnen.

Keine Marken, Logos oder kopierten Texte anderer Produkte verwenden. Mit deinem Beitrag stimmst du zu, dass er unter der [GPL 3 oder später](LICENSE) steht.
Es gilt der [Verhaltenskodex](CODE_OF_CONDUCT.md).
