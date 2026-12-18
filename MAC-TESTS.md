# Noch am Mac zu testen

Hier steht alles, was gemergt, aber noch auf keinem Mac bestätigt ist. Geprüft ist es nur mit Tests und
Bildschirmfotos unter Linux. Was funktioniert, wird aus der Liste gelöscht. Was nicht geht, bekommt ein
Issue oder wird direkt behoben und bleibt bis zum nächsten Test stehen.

Vorbereitung: App beenden, dann `sh scripts/update-mac.sh`.

(Alles bisher Gemergte ist am Mac bestätigt. Neue Einträge kommen mit den nächsten Änderungen.)

## Rückgängig, Bild-Anfasser, Einrasten
- [ ] Notizfeld-Hintergrund und Rahmen ändern, dann ⌘Z: die Änderung geht zurück, ⇧⌘Z stellt sie wieder her; ebenso nach Bild drehen, zuschneiden, Größe ändern (#105)
- [ ] Bild anklicken: Ziehen an den acht Anfassern ändert die Größe (die gegenüberliegende Seite bleibt stehen), die Mauszeiger zeigen die richtige Diagonale (oben links ↘, oben rechts ↙); der Punkt darüber dreht; ⌘Z macht es rückgängig (#53)
- [ ] Notizfeld am Griff ziehen: beim Einrasten an Kanten oder Mitten anderer Felder erscheint eine blaue Hilfslinie und der Trackpad-Motor „klickt“; ⌥ schaltet es ab (#103)
- [ ] Standard-Hilfslinien: Beim Ziehen eines Notizfelds stehen blasse Linien links (Schreibposition unter dem Titel) und oben (Seitenrand und unter dem Titel); das Feld rastet daran ein (#246)

## Eigene Tags
- [ ] Einstellungen › Schreiben › „Eigene Tags“: „＋ Neuer Tag“, Symbol, Name und Farbe ändern; der Tag steht im Ribbon unter Start › Tags (Menüleiste nach Neustart) und lässt sich setzen, in der Tag-Übersicht finden; „−“ löscht den letzten (#93)

## Seite in neuem Fenster
- [ ] Rechtsklick auf eine Seite › „In neuem Fenster öffnen“ (oder Darstellung › „Seite in neuem Fenster öffnen“): ein zweites Notizbuch-Fenster zeigt die Seite ohne Seitenleiste, nur zum Ansehen (Änderungen werden nicht gespeichert); die Hauptapp läuft unverändert weiter; geschützte, gesperrte Seiten lassen sich so nicht öffnen (#85, teilweise: nur lesend)

## Diagramm aus Tabelle
- [ ] In einer Tabelle (Spalte 1 Beschriftungen, weitere Spalten Zahlen, mit Kopfzeile) Reiter „Tabelle“ › „Diagramm ▾“ › Balken/Linien/Kreis (oder Einfügen › Diagramm aus Tabelle): unter der Seite entsteht ein Diagramm mit Achse, Legende und Farben; ändert man Zahlen in der Tabelle, folgt das Diagramm; Rechtsklick auf den Griff wechselt die Art; hell und dunkel lesbar (#39)

## Geteilte Ansicht
- [ ] Rechtsklick auf eine andere Seite › „Daneben öffnen (geteilte Ansicht)“: zwei Seiten stehen nebeneinander, beide lassen sich lesen und bearbeiten; ein Klick in die rechte macht sie zur aktuellen (Menüband, Seitenliste); „×“ oben rechts oder Darstellung › „Geteilte Ansicht beenden“ beendet; Rückgängig gilt nur für die linke Seite (#84)

## Vorschau für Anhänge auf der Seite
- [ ] Angehängtes PDF oder Bild (png/jpg): der Pfeil rechts in der Dateileiste klappt eine Vorschau (bei PDF die erste Seite) direkt unter der Leiste auf und wieder zu; in geschützten Abschnitten klappt es ebenso (#57)

## Geschützte Abschnitte im Git-Repository
- [ ] Einstellungen › Sicherung › Git für ein Notizbuch mit geschütztem Abschnitt einschalten, „Jetzt festhalten“: im Repository liegt für den geschützten Abschnitt ein Ordner mit `<Nummer>.nbp`-Dateien (verschlüsselt, kein Klartext, auch nicht in `git log -p`); ohne Änderung ergibt ein weiteres „Jetzt festhalten“ keinen neuen Commit; auch bei gesperrtem Abschnitt kommen die verschlüsselten Seiten mit (#231)

## Kalender und Verknüpfungen
- [ ] Ansicht › „Kalender“ (rechtes Fenster): Monatsraster mit heutigem Tag, Punkt unter Tagen mit Seiten (angelegt oder Tagesnotiz „dd.mm.yyyy“); Klick auf einen Tag listet die Seiten, „Tagesnotiz öffnen oder anlegen“ öffnet bzw. erstellt sie; ‹ › blättern, „Heute“ springt zurück (#88)
- [ ] Ansicht › „Verknüpfungen der Seite“: zeigt, worauf die Seite per [[Seitenlink]] verweist (fehlende rot), welche Seiten auf sie verweisen und die Seiten mit den meisten Links; Klick öffnet die Seite (#87, teilweise: Liste statt Grafik)

## Seiteneigenschaften
- [ ] Einfügen › „Seiteneigenschaften …“: Name/Wert-Paare (z. B. Status: offen) anlegen; sie stehen als kleine Kapseln unter dem Titel, Klick darauf öffnet das Fenster wieder; die Suche findet sie mit „eig:status=offen“ oder „eig:status“; bleiben nach Neustart (#182)

## Mehrere Seiten auswählen
- [ ] In der Seitenliste ⌘-Klick auf weitere Seiten (oder ⇧-Klick für einen Bereich): ausgewählte Seiten sind blau hinterlegt; Rechtsklick auf eine davon bietet „Verschieben nach“, „Favoriten ein/aus“ und „N Seiten löschen“ für alle; normaler Klick hebt die Auswahl auf; geschützte Abschnitte bleiben geschützt (nichts landet unverschlüsselt dort) (#78)
