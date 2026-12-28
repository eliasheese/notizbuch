# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Punkte kommen hier mit der Nummer des Pull Requests dazu.)

- [ ] Auswahlbalken: Menüband-Register, Seite und Notizbuch wechseln: der Balken schnappt schnell zum neuen Element (kaum Nachlauf, kein Überschwingen); bei „Bewegung reduzieren“ springt er sofort.
- [ ] In-App-Update (bisher nur auf Linux getestet: Versionsvergleich, Release-Auswertung, Prüfsumme, Tausch mit Rückweg): Die installierte App (1.0.0) startet, der Release v1.0.1 ist als „Latest“ veröffentlicht (`sh scripts/release-mac.sh`). Dann die installierte App in „Programme“ starten: unten rechts erscheint „Update X.Y.Z“; Klick › „Aktualisieren“ lädt, ersetzt, startet neu, „Über Notizbuch“ zeigt die neue Version, Notizen unverändert, Mikrofon-/Fenster-Einstellungen prüfen (die ad-hoc-Signatur ist neu, macOS könnte den Mikrofonzugriff neu erfragen). Außerdem: Schalter „Beim Start nach neuer Version suchen“ aus: kein Hinweis; offline starten: kein Fehler, kein Hänger; App aus dem Download-Ordner (Gatekeeper-Verschiebung) gestartet: Hinweis führt nur zur Release-Seite; „Jetzt suchen“ ohne neuere Version: „auf dem neuesten Stand“.
- [ ] `sh scripts/release-mac.sh` (nach `gh auth login`): baut, testet, hängt `Notizbuch-v1.0.1-arm64.zip` und `.sha256` an den Release v1.0.1 und markiert ihn als „Latest"; ein zweiter Lauf ersetzt die Dateien ohne Fehler.
