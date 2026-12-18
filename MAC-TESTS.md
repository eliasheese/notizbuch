# Noch am Mac zu testen

Hier steht alles, was gemergt, aber noch auf keinem Mac bestätigt ist. Geprüft ist es nur mit Tests und
Bildschirmfotos unter Linux. Was funktioniert, wird aus der Liste gelöscht. Was nicht geht, bekommt ein
Issue oder wird direkt behoben und bleibt bis zum nächsten Test stehen.

Vorbereitung: App beenden, dann `sh scripts/update-mac.sh`.

(Alles bisher Gemergte ist am Mac bestätigt. Neue Einträge kommen mit den nächsten Änderungen.)

## Seitenversionen und Papierkorb
- [ ] Ansicht › Seitenversionen: „Wiederherstellen“, „Als neue Seite“ und „Unterschiede“ unter einer Version reagieren; ebenso „Wiederherstellen“ und „Endgültig löschen“ im Papierkorb

## Links mit eigenem Text
- [ ] Text markieren, ⌘K (oder Einfügen › Link …): Fenster mit „Angezeigter Text“ und Adresse; OK macht den Text blau und unterstrichen, ⌘-Klick öffnet die Adresse; ohne Markierung wird der Text samt Link eingefügt; ⌘K im Link zeigt „Link entfernen“; nach Neustart bleibt der Link (#26)

## Fußnoten
- [ ] Cursor in einen Text, Einfügen › Fußnote (⌥⌘F): hochgestellte Zahl am Cursor, darunter ein kleines Notizfeld „¹ “ zum Ausfüllen; die zweite Fußnote bekommt „²“ (#31)

## Git-Anbindung (#176)
- [ ] Einstellungen › Sicherung › „Versionsverwaltung mit Git“: Notizbuch einschalten legt unter „Repositories zeigen“ einen Ordner mit Markdown-Dateien an; nach einer Änderung und „Jetzt festhalten“ steht ein neuer Commit darin (`git log` im Ordner; Git muss installiert sein)
- [ ] Ein geschützter Abschnitt taucht weder als Ordner noch in `git log -p` auf

## Bedienungshilfen (#135)
- [ ] Systemeinstellungen › Bedienungshilfen › Anzeige › „Kontrast erhöhen“ einschalten, App neu starten: Nebentext, Trennlinien und Rahmen von Schaltflächen sind deutlich kräftiger, in Hell und Dunkel
- [ ] „Bewegung reduzieren“ einschalten, App neu starten: Aufklappen, Umschalten Hell/Dunkel und Hinweise erscheinen ohne Übergang

## Zellen verbinden
- [ ] In einer Tabelle Ribbon › Tabelle › Einfügen/Löschen › „Zelle mit rechter verbinden“: zwei Zellen werden eine breite Zelle ohne Trennlinie, Text wird zusammengeführt; Tab springt darüber hinweg; „Verbundene Zelle teilen“ macht es rückgängig; nach Neustart bleibt es. Nur nebeneinander, nicht untereinander (#35)

## Seitengröße
- [ ] Ribbon › Ansicht › „Seitengröße ▾“ › A4 / A5 / Letter: gestrichelte Linie am rechten Seitenrand und gestrichelte Umbrüche mit „Seite 2“ usw. beim Herunterscrollen; „Frei“ blendet sie aus; bleibt nach Neustart. Der PDF-Export schneidet weiterhin in A4-Blätter (#99, teilweise)

## Mehrere Notizfelder auswählen
- [ ] Auf den Griff eines Notizfelds klicken, dann bei gedrückter ⇧-Taste auf weitere Griffe: alle bekommen den blauen Rahmen; Ziehen an einem Griff bewegt alle gemeinsam; Rücktaste löscht alle (Rückgängig holt sie zurück); Klick auf leere Fläche hebt die Auswahl auf; erneutes ⇧-Klick nimmt ein Feld heraus (#104)
