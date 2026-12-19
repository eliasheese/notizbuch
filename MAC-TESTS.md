# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt, außer den Punkten unten.)

- [ ] Tab durch Seiten (PR 355): Tab erreicht jetzt auch die Seitenliste, jede Seite wird beim Durchschalten gezeigt, Fokusring sichtbar
- [ ] Video: Klick auf das Vorschaubild ersetzt es durch den Player (gleiche Größe, Notiz wächst nicht); „✕“ rechts in der Dateileiste schließt wieder
- [ ] Ganze Bibliothek schützen (#126, ACHTUNG nur an einer KOPIE der Daten ausprobieren, z. B. `APPDATA=/pfad/test`; es gibt keinen Weg zurück ohne Kennwort): Einstellungen › Sicherung › „Ganze Bibliothek mit Kennwort schützen …“, zweimal Kennwort, Haken setzen; alle Abschnitte sind danach verschlüsselt (Abschnittsnamen ausgeblendet); App beenden und neu starten: es erscheint nur der Kennwortschirm, falsches Kennwort wird abgewiesen, richtiges öffnet alles; ein neuer Abschnitt wird automatisch geschützt; ⌥⌘L oder automatisches Sperren zeigt wieder den Kennwortschirm; „Schutz der ganzen Bibliothek aufheben …“ mit Kennwort macht alles wieder lesbar
- [ ] Zweites Fenster bearbeitbar (#85): Rechtsklick auf eine Seite › Öffnen › „In neuem Fenster öffnen“ (oder Darstellung › Tabs und Fenster): das Fenster zeigt die Seite wie im Hauptfenster; Text tippen, Tabellen, Bilder, Stift gehen dort; Änderungen erscheinen auch im Hauptfenster und umgekehrt (bei einer anderen Seite); Klick ins Fenster macht dessen Seite zur aktiven für Menüleiste/Ribbon; Fenster schließen lässt Hauptfenster unberührt; Seite aus gesperrtem Abschnitt schließt das Fenster
