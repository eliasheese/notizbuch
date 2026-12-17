# Noch am Mac zu testen

Hier steht alles, was gemergt, aber noch auf keinem Mac bestätigt ist. Geprüft ist es nur mit Tests und
Bildschirmfotos unter Linux. Was funktioniert, wird aus der Liste gelöscht. Was nicht geht, bekommt ein
Issue oder wird direkt behoben und bleibt bis zum nächsten Test stehen.

Vorbereitung: App beenden, dann `sh scripts/update-mac.sh`.

## Seite
- [ ] Hilfslinien (Ansicht › Linien, alle Arten) sind dezent genug, hell und dunkel, auch im PDF-Export

## Vorlagen, Startseite, Erwähnungen
- [ ] `{{datum}}`, `{{uhrzeit}}`, `{{wochentag}}`, `{{kw}}`, `{{jahr}}` in einer eigenen Vorlage (#187)
- [ ] Ablage › „Wochennotiz“ (#191)
- [ ] Rechtsklick auf eine Seite › „Als Startseite festlegen“, App neu starten (#191)
- [ ] „Erwähnt in:“ unter dem Seitentitel, wenn eine andere Seite den Titel nennt (#192)

## Hilfe
- [ ] Hilfe › „Anleitungen“: Fenster, Kapitelwechsel, Texte verständlich und richtig (#175)

## Tabellen umwandeln, eigene Farben
- [ ] Einfügen › „Text in Tabelle umwandeln“ und zurück („In Text“ im Tabellen-Ribbon) (#196)
- [ ] Einstellungen › Schrift: eigene Farben anlegen; erscheinen sie bei Schrift, Marker und Stift? (#197)

## Eigene Formatvorlagen
- [ ] Format › Eigene Formatvorlagen › „Aus der Auswahl sichern“, mit ⌃⌘1 anwenden, in den Einstellungen umbenennen und löschen (#199)

## Fenster und Start
- [ ] Fenster verschieben und vergrößern, App neu starten: gleiche Position, Größe und Leistenbreiten (#161, #160)
- [ ] `sh scripts/update-mac.sh` läuft durch, holt selbst den Repo-Stand und startet die neue App (#162, #165)

## Schreiben
- [ ] `# `, `## `, `> `, ` ``` ` am Zeilenanfang; `**fett**`, `*kursiv*`, `~~durch~~`, `` `Code` `` (#163)
- [ ] `/`-Menü und Seitenvorschläge bei `[[`, Bedienung mit Pfeilen, Return, Tab, Esc (#163)
- [ ] Einfügen › „Emoji und Symbole …“ öffnet die Zeichenauswahl (#163)
- [ ] Einstellungen › Schreiben: eigenes Kürzel anlegen, tippen, wieder löschen; passt alles ins Fenster? (#168)
- [ ] Bearbeiten › „Seite vorlesen / anhalten“ (#164)
- [ ] Ablage › „Tagesnotiz“ (⇧⌘T) (#164)

## Rechnen, Tabellen, Graph
- [ ] `a = 5`, dann `a*3= `; Einheiten wie `5 km in m= ` (#164)
- [ ] Tabellenzellen `=A1+B2`, `=SUMME(A1:A3)`, auch im Export (#166)
- [ ] `2x+3=7 => ` und eine quadratische Gleichung (#166)
- [ ] Graph: ziehen verschiebt, Zwei-Finger-Zoom und ⌘ + Mausrad zoomen, Doppelklick setzt zurück (#161)
- [ ] Graph: Nullstellen, Hoch-, Tief- und Schnittpunkte beim Überfahren (#166)

## Zeichnen und Bilder
- [ ] Lasso: Farbe, Gestrichelt, Füllen, Dünner/Dicker, Größer/Kleiner, Drehen, Duplizieren, Rückgängig (#167, #170)
- [ ] Radierer „Nur Berührtes“ (#170)
- [ ] Neue Formen: abgerundetes Rechteck, Fünfeck, Sechseck, Stern (#170)
- [ ] „Meine Stifte“: merken, anwählen, vergessen, bleibt nach Neustart (#167)
- [ ] Bild per Rechtsklick drehen, auch in einem geschützten Abschnitt (#167)
- [ ] Sehr großes Bild einsetzen: wird verkleinert, abschaltbar (#167)

## Ordnen, Suche, Export
- [ ] Rechtsklick auf Abschnitt › „Vorlage für neue Seiten“, dann neue Seite (#168)
- [ ] Suche merken, gemerkte Suche anklicken (#168)
- [ ] Suche mit Tippfehler findet die Seite (#171)
- [ ] Exportieren › „Abschnitt als PDF“ und „Notizbuch als PDF“: alle Seiten, lesbar, geschützte fehlen (#168)
- [ ] Ablage › „Bibliothek prüfen“ (#171)

Der Absturzschutz (#171) lässt sich nicht absichtlich auslösen. Falls die App je abstürzt: Gibt es
`absturz.log` im Datenordner und `sicherungen/absturz-….json`?
