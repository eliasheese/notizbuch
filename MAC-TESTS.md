# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Punkte kommen hier mit der Nummer des Pull Requests dazu.)

- [ ] Auswahlbalken: Menüband-Register, Seite und Notizbuch wechseln: der Balken schnappt schnell zum neuen Element (kaum Nachlauf, kein Überschwingen); bei „Bewegung reduzieren“ springt er sofort.
- [ ] In-App-Update (bisher nur auf Linux getestet: Versionsvergleich, Release-Auswertung, Prüfsumme, Tausch mit Rückweg): Die installierte App (1.0.0) startet, der Release v1.0.1 ist als „Latest“ veröffentlicht (`sh scripts/release-mac.sh`). Dann die installierte App in „Programme“ starten: unten rechts erscheint „Update X.Y.Z“; Klick › „Aktualisieren“ lädt, ersetzt, startet neu, „Über Notizbuch“ zeigt die neue Version, Notizen unverändert, Mikrofon-/Fenster-Einstellungen prüfen (die ad-hoc-Signatur ist neu, macOS könnte den Mikrofonzugriff neu erfragen). Außerdem: Schalter „Beim Start nach neuer Version suchen“ aus: kein Hinweis; offline starten: kein Fehler, kein Hänger; App aus dem Download-Ordner (Gatekeeper-Verschiebung) gestartet: Hinweis führt nur zur Release-Seite; „Jetzt suchen“ ohne neuere Version: „auf dem neuesten Stand“.
- [ ] `sh scripts/release-mac.sh` (nach `gh auth login`): baut, testet, hängt `Notizbuch-v1.0.1-arm64.zip` und `.sha256` an den Release v1.0.1 und markiert ihn als „Latest"; ein zweiter Lauf ersetzt die Dateien ohne Fehler.
- [ ] Linux-Selbst-Update (an einer Kopie von `~/.local/bin/notizbuch`, nur Linux): Hinweis „Notizbuch X ist verfügbar“ › „Aktualisieren“ ersetzt das Programm und startet neu; aus `/usr/bin` oder `cargo run` nur Link zur Release-Seite. Am Mac unverändert.
- [ ] Menü „Notizbuch“ › „Auf Updates prüfen …“ (direkt unter „Über Notizbuch“): bei neuerer Version erscheint der Update-Dialog, sonst „Notizbuch ist auf dem neuesten Stand“ in der Statusleiste, ohne Netz „Update-Suche nicht möglich“; auch auf Englisch („Check for Updates …“).
- [ ] Standardschrift Inter: Neue Seite, Text tippen: erscheint in Inter (modern, serifenlos); fett, kursiv und fett-kursiv sehen richtig aus (echte Schnitte); alte Seiten ohne eigene Schrift erscheinen jetzt ebenfalls in Inter, Seiten mit ausdrücklich gewählter Schrift (z. B. Arial) bleiben unverändert; Zeilenumbrüche können sich gegenüber Helvetica Neue leicht verschieben. Einstellungen › Standardschrift „Standard“ = Inter. „Über“/Lizenzen nennt Inter.
- [ ] Gleitender Cursor (Einstellungen › Allgemein › „Gleitender Cursor beim Tippen“, Standard an): beim Tippen und Löschen gleitet der Strich in ca. 0,1 s zur neuen Stelle, blinkt erst nach einer kurzen Pause; Pfeiltasten und Klick bewegen ihn weich; Markieren, Zeilenwechsel und IME (Umlaute, ´ + e) funktionieren wie vorher; Schalter aus: normaler Cursor; „Bewegung reduzieren“: normaler Cursor.

- [ ] **Caret bleibt bei Ribbon-Klicks**: In einem Absatz Text markieren, im Ribbon Tab wechseln oder Fett klicken: Markierung/Caret bleiben. Neues leeres Notizfeld anlegen, Ribbon „Einfügen“ öffnen: Feld wird nicht verworfen. Klick ins Leere der Seitenliste oder Notizbuchliste verwirft den Caret weiterhin.

- [ ] **Tags-Symbol**: Ribbon „Start“ → Gruppe Tags: „Tags ▾“ hat ein Symbol wie „Aufgabe“ und „Übersicht“; Klick öffnet die Tag-Liste, Auswahl schließt sie.

- [ ] **Notizfeld exportieren**: Rechtsklick auf ein Notizfeld → „Exportieren“: PNG sichern (Dateidialog), als Bild kopieren (in Vorschau/Pages einfügen: Hintergrund wie in der App, hell und dunkel, kein Alpha), als Text kopieren (Bilder fehlen), als formatierten Text kopieren (in Pages/Mail einfügen: Fett/Farbe bleiben).

- [ ] **Tabellen ohne Kopfzeile**: Neue Tabelle hat keine hinterlegte erste Zeile; Ribbon „Tabelle“ → Kopfzeile schaltet sie ein/aus. Eine ältere Tabelle mit Kopfzeile behält sie.
- [ ] **Pfeiltasten in Tabellen**: ←/→ am Anfang/Ende des Zelltextes wechseln die Zelle (am Zeilenende in die nächste Zeile); ↑/↓ in der ersten/letzten Textzeile der Zelle wechseln die Zeile. Mit ⇧ wird weiter markiert, Tab/⇧Tab unverändert.

- [ ] **Tabellen-Raster**: Einfügen → Tabelle ▾: lückenloses, eckiges 8×8-Raster mit dünnen Linien; beim Überfahren färbt sich der Bereich von links oben bis zur Zelle, die Überschrift zeigt live „Zeilen × Spalten: 2×3“. Klick fügt ein. Hell/Dunkel prüfen.

- [ ] **Systemschriften**: Ribbon Start und Einstellungen → Standardschrift: unter den eingebauten Schriften „Alle Schriften durchsuchen …“ listet alle installierten Familien (kurz „Lade Schriften …“ nach dem Start). Eine wählen: Text wechselt (Fett/Kursiv nutzen die passenden Schnitte), nach Neustart bleibt die Wahl; Export als HTML nennt den Schriftnamen. Wählbare Schrift danach deinstalliert: Text fällt auf Inter zurück, kein Absturz.

- [ ] **MHT-Import**: Eine in OneNote als „Webseite (.mht)“ exportierte Seite per Import öffnen: Titel, Überschriften, Absätze, Listen und Tabellen kommen an (Bilder nicht).

- [ ] **Lizenzen und Über-Fenster**: Notizbuch → „Über Notizbuch“ zeigt die Credits (Inter, KaTeX, GPL, Marken-Hinweis). Einstellungen → letzter Reiter → „Lizenzen und Danksagungen …“ öffnet die Liste. Das Paket enthält THIRD-PARTY-LICENSES.md, NOTICE, OFL-Inter.txt in Contents/Resources.

- [ ] **Release-Skripte**: `sh scripts/release-mac.sh` legt den Release an oder hängt das Paket an einen vorhandenen (auch wenn Linux oder Windows ihn zuerst angelegt haben) und setzt „Latest“. Windows: `scripts\release-windows.ps1` legt bei Bedarf den Release an.
