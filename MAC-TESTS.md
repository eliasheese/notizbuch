# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt, außer den Punkten unten.)

- [ ] Tab (PR 351): Fokusring liegt jetzt immer oben auf (auch auf ausgewählten Zeilen); die untere Leiste der Seitenleiste (Favoriten … Papierkorb) wird mit Tab von oben nach unten durchlaufen
- [ ] Video auf der Seite: Video sitzt jetzt bündig im Feld (nicht mehr um 50 % nach rechts verschoben), füllt das Feld, spielt mit Bedienleiste
- [ ] Website auf der Seite: dünne Leiste oben mit Adresse und „⋯“; „⋯“ (oder Rechtsklick auf die Leiste, oder Menü des Feldes) bietet Zurück, Vor, Neu laden, „Links frei folgen / Nur auf dieser Website bleiben / Keine Links und Formulare folgen“, Im Browser öffnen, Adresse kopieren; Auswahl bleibt nach Neustart erhalten und sperrt Link-Klicks entsprechend (Eingaben per Skript der Seite selbst werden nicht blockiert)
- [ ] Markieren über Absätze (#13): in einem Absatz mitten im Text ziehen und im nächsten oder übernächsten loslassen (oder ⇧-Klick): nur der Teil ab dem Startpunkt bis zum Endpunkt ist blau; ⌘C kopiert genau das; Entfernen/Ausschneiden fügt Rest vorn und Rest hinten zu einem Absatz zusammen; Tippen ersetzt die Auswahl; Fett/Kursiv wirkt nur auf die gewählten Zeichen
- [ ] Formatierter Text in Tabellenzellen (#33): in einer Zelle Text markieren und ⌘B, ⌘I, ⌘U, Farbe, Größe usw. anwenden (auch ohne Markierung: wirkt auf das Folgende); beim Tippen bleibt das Format; Zeile/Spalte davor einfügen oder sortieren: das Format wandert mit dem Text; nach Neustart noch da; mit einer älteren Version geöffnet erscheint der Text unformatiert, nichts geht verloren. Vor dem ersten formatierten Zelltext liegt eine Sicherung `sicherungen/vor-zellformaten.json` im Datenordner (nur Kopie ansehen, nicht ändern)
