# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Einträge kommen mit den nächsten Änderungen.)

- [ ] **Eingeklapptes Ribbon: kein Reiter markiert**: Gewählten Reiter nochmal anklicken: Ribbon klappt ein und die Markierung oben blendet weich aus. Ein Klick auf einen Reiter (auch den vorigen) klappt wieder aus und markiert ihn.

- [ ] **Plugins (#178)**: Neues Menü „Plugins“. Plugins › Plugins-Ordner öffnen, Beispiel aus `docs/PLUGINS.md` (Ordner `woerter` mit `plugin.json` und ausführbarem `zaehlen.sh`) anlegen, Plugins › Plugins neu laden: „Wörter – Wörter zählen“ erscheint (nach einem Neustart sicher). Beim ersten Start Rückfrage; danach steht das Ergebnis in der Statusleiste. Auch `einfuegen` und `zwischenablage` ausprobieren.

- [ ] **Handschrift in Text (#50)**: Mit dem Stift etwas schreiben (oder mit Lasso nur einen Teil wählen), Zeichnen › „In Text“ (auch Einfügen-Menü): die Striche verschwinden, ein Textfeld mit dem erkannten Text steht an derselben Stelle; ⌘Z holt die Handschrift zurück. Bei sehr unleserlicher Schrift: Meldung „keine Schrift erkannt“.
- [ ] **Handschrift durchsuchbar (#51)**: Etwas Handschriftliches schreiben, ca. 5 Sekunden warten, dann in die Suche ein erkanntes Wort tippen: die Seite wird gefunden (nur wenn „Text in Bildern erkennen“ in den Einstellungen an ist).

- [ ] **Videos (#63)**: Eine .mov/.mp4-Datei anhängen (Einfügen › Datei anhängen oder hineinziehen): unter der Dateizeile erscheint das erste Bild mit Abspielknopf; Klick öffnet die Schnellansicht mit Wiedergabe (Leertaste spielt/pausiert). Doppelklick auf die Dateizeile öffnet im Standardplayer.
