# Noch am Mac zu testen

Hier steht alles, was gemergt, aber noch auf keinem Mac bestätigt ist. Geprüft ist es nur mit Tests und
Bildschirmfotos unter Linux. Was funktioniert, wird aus der Liste gelöscht. Was nicht geht, bekommt ein
Issue oder wird direkt behoben und bleibt bis zum nächsten Test stehen.

Vorbereitung: App beenden, dann `sh scripts/update-mac.sh`.

(Alles bisher Gemergte ist am Mac bestätigt. Neue Einträge kommen mit den nächsten Änderungen.)

## Notizfeld-Hintergrund im Dunkelmodus
- [ ] Notizfeld mit Hintergrundfarbe im Dunkelmodus: Farbe ist gedimmt, Text bleibt gut lesbar; im Hellmodus unverändert (#105)

## Bild skalieren und drehen
- [ ] Bild anklicken: acht Anfasser an Ecken und Seiten skalieren proportional (die gegenüberliegende Seite bleibt stehen), der Punkt über dem Bild dreht es frei (⇧ rastet in 15°-Schritten ein); Drehung und Größe bleiben nach Neustart; „Drehen“ im Reiter Bild dreht weiter um 90° (#53)

## Hilfslinien und Einrasten
- [ ] Notizfeld am Griff ziehen: nahe an Kanten oder Mitten anderer Felder rastet es ein, eine gestrichelte blaue Hilfslinie erscheint; mit gedrückter ⌥-Taste rastet nichts ein; Gruppenauswahl bewegt sich weiter gemeinsam (#103)

## Schnellansicht für Anhänge
- [ ] Angehängte Datei (PDF, Bild, Office) anklicken, Leertaste: Quick-Look-Fenster zeigt die Datei, Leertaste oder Esc schließt es; auch per Rechtsklick auf den Griff › „Schnellansicht“; bei geschützten Abschnitten klappt es ebenso (#57, teilweise: keine Vorschau direkt auf der Seite)
