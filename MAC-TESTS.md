# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt, außer den Punkten hier. Neue Punkte kommen mit der Nummer des Pull Requests oder des Commits dazu.)

## Webserver und Standard-Skin
- [ ] Webserver im Netz: Passwort setzen, „Auch von anderen Geräten erreichbar“ einschalten, Server starten. Vom zweiten Gerät `http://<Mac-IP>:8787` öffnen, Passwort eingeben: die Seite erscheint (kein rohes „Nicht erlaubt“); Bild einfügen/Datei hochladen im Browser geht auch (1c9ed2b)
- [ ] Standard-Skin: Menü Ansicht › „Notizbuchliste ein-/ausblenden“ (oder Rechtsklick auf den Seitenleisten-Knopf oben links): nur die linke Spalte verschwindet, die Seitenliste bleibt und Seiten lassen sich wechseln; die Seitenleisten-Taste (⌃⌘S) blendet weiter beide aus; nach Neustart bleibt der Zustand; ohne die Option sieht alles aus wie vorher (9ad5616)

## Skin „Klassisch“, Feinschliff
- [ ] Tag-Pfeil in der Menüleiste öffnet die Tag-Liste; Überschriften-Pfeil die Vorlagenliste (beides egui, keine native Liste)
- [ ] „Formatieren“: anklicken (bleibt markiert), anderen Text markieren, Format wird übernommen
- [ ] Trennstrich zwischen Abschnitten und Seiten und rechter Rand der Navigation lassen sich ziehen
- [ ] „Mehr“ auf jedem Reiter zeigt alle Standard-Befehle; Reiter „Datei“; Zurück/Vor in der Titelzeile; Schiene unten mit Aufgaben, Tags, Favoriten, Papierkorb; Notizbuchliste mit „Neues Notizbuch“
- [ ] Meldungen und Speicherstand erscheinen unten rechts auf der Seite
- [ ] Klassisch: Abschnitt in der Liste ziehen (Reihenfolge) und auf ein Notizbuch im unteren Feld ablegen; Reiter Tabelle und Bild; Hover über Reiter und Formatvorlagen; Tabellenzelle mit nur „✓“ als lila Häkchen
- [ ] Klassisch: „Formatieren“ im Textfeld anklicken hängt nicht mehr; Ausschneiden, Kopieren, Einfügen im Band wirken auf die Auswahl; „Datei“ steht links vor „Start“; Rückgängig/Wiederholen auf Höhe der Ampel; Zahnrad reagiert auf Hover und Klick; „Mehr“ zeigt nur Befehle, die nicht schon im Band stehen
