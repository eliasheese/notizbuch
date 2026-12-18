# Noch am Mac zu testen

Hier steht alles, was gemergt, aber noch auf keinem Mac bestätigt ist. Geprüft ist es nur mit Tests und
Bildschirmfotos unter Linux. Was funktioniert, wird aus der Liste gelöscht. Was nicht geht, bekommt ein
Issue oder wird direkt behoben und bleibt bis zum nächsten Test stehen.

Vorbereitung: App beenden, dann `sh scripts/update-mac.sh`.

## Untermenüs
- [ ] Menüleiste Ablage › „Exportieren“ ist anwählbar und klappt auf (ebenso „Eigene Formatvorlagen“ im Menü Format); Rechtsklick auf Abschnitt/Seite › „Verschieben nach“, im Text › „Schrift“, „Absatz“ und „Code-Sprache“ nicht mehr ausgegraut

## Word, Excel und Ordner
- [ ] Datei › Exportieren › „Als Word-Datei (.docx) …“ und Reiter Datei › „Seite als Word“: Datei öffnet sich in Word/Pages ohne Fehler, Überschriften, fett/kursiv, Tabellen und Aufgaben stehen drin (#115)
- [ ] Ablage › „Dateien importieren …“ mit einer .docx, .xlsx, .html, .txt, einem Bild und einer .pdf: je eine Seite, Texte und Tabellen stimmen (#112, #174)
- [ ] Ablage › „Ordner importieren …“ mit Unterordnern: jeder Ordner wird ein Abschnitt („Ordner › Unterordner“, Unterordner in der Abschnittsgruppe des Hauptordners), alle Dateien darin werden Seiten (#211)

## Nummerierung
- [ ] Rechtsklick in eine nummerierte Liste › Absatz › „Nummerierung ab hier als“ (a. b. c., I. II., 1) …) und „Nummerierung beginnt bei“ (2, 5, 10): gilt ab diesem Punkt bis zum Ende der Liste (#29)

## Vorlagen verwalten
- [ ] Einstellungen › Seiten › „Eigene Vorlagen“: umbenennen und mit „−“ löschen; die Vorlagenliste unter Einfügen/Neue Seite zeigt die neuen Namen (#101 teilweise)

## Bildunterschriften
- [ ] Bild anklicken: darunter erscheint „Bildunterschrift“ zum Tippen; mit Text bleibt sie immer sichtbar, Bild ziehen und vergrößern nimmt sie mit, Suche findet sie (#55)

## Suchfilter
- [ ] Suchfeld: `hat:bild`, `hat:tabelle`, `seit:2026-12-01`, `tag:wichtig`, `notizbuch:Name` allein (listet alle passenden Seiten) und mit Suchwort zusammen; die Trefferliste und das Gelbmarkieren richten sich nur nach dem Suchwort (#90)
