# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Punkte kommen hier mit der Nummer des Pull Requests dazu.)

## Skins
- Einstellungen › Skins: Skin „Klassisch (OneNote-ähnlich)“ wählen; Layout, Menüband, Abschnitts- und Seitenliste wechseln sofort. Zoom ca. 185 % für das Vergleichsbild.
- Eigenen Skin: „Zum Bearbeiten duplizieren“, Farben ändern, Exportieren (.nbskin), löschen, wieder Importieren.
- Hell/Dunkel im Skin „Klassisch“ prüfen (Hell ist abgeleitet, nicht nach Vorlage).
- Zurück auf „Standard“: Oberfläche muss unverändert sein.

## Live-Webserver (docs/WEBSERVER.md, „Teststeps am Mac“)
- [ ] Einstellungen › Webserver: Schalter einschalten, Adresse `http://127.0.0.1:8787` im Browser öffnen: dasselbe Fenster erscheint; schreiben, markieren, zeichnen, blättern, Rechtsklick gehen
- [ ] Browser: „Einfügen › Bild“ fragt nach einer Datei vom Gerät; „Exportieren › PDF“ bietet einen Download an
- [ ] „Im lokalen Netz“ lässt sich nur mit Passwort einschalten; vom zweiten Gerät anmelden; nach 5 falschen Passwörtern Sperre
- [ ] Kopplung ein/aus: blättern wirkt auf alle bzw. nur auf sich
- [ ] Server ausschalten: Browser zeigt „Verbindung getrennt“; ohne Einschalten startet nie ein Server
- [ ] Webserver mit „Auch von anderen Geräten erreichbar“: ohne Passwort lässt sich das Häkchen nicht setzen und eine rote Meldung erklärt warum; mit Passwort (Setzen, dann Häkchen, dann einschalten) startet der Server und zeigt die Adresse mit der IP; ist der Port belegt, steht das als rote Meldung unter dem Schalter (cc8361f)
- [ ] ⌘, bei offenem, aber verdecktem Einstellungsfenster holt es nach vorn (af6da1a)
- [ ] Einstellungen › Skins: Klick irgendwo auf eine Skin-Zeile (auch auf den Namen) wählt den Skin, der Name lässt sich nicht markieren, der Zeiger wird zur Hand; dasselbe gilt für Beschriftungen in den anderen Reitern (cac28eb)
- [ ] Eigener Skin angelegt: das Einstellungsfenster lässt sich in der Höhe aufziehen, der Inhalt scrollt, nichts ist abgeschnitten (82e06fb)

## Live-Webserver, Feinschliff
- [ ] Am Handy oder iPad im Browser: ein Finger zeichnet/markiert, zwei Finger scrollen die Seite (beide Richtungen), Pinch zoomt die Seite; nach dem Loslassen entsteht kein ungewollter Klick (bc1e0ae, ee9d903, 10de17a, a04f027)
- [ ] Im Browser ein Bild kopieren (Screenshot) und ⌘V/Strg+V: das Bild erscheint auf der Seite (auch am Mac-Fenster); ein Text wird weiter als Text eingefügt
- [ ] Bei laufendem Server Port oder Passwort ändern: „Änderungen übernehmen“ erscheint, startet den Server neu, die neue Adresse/das neue Passwort gilt
- [ ] Mac-Fenster von einem anderen Fenster verdecken lassen (oder minimieren) und im Browser tippen: bleibt das Bild lebendig? Wenn nicht, bitte melden

## 2.0.1
- [ ] Menüband „Zeichnen“: alle Werkzeuge einschließlich „Platz“ und „Laser“ stehen in einer Reihe (c3a9ab0, ab3c9ab)
- [ ] In jedem Zeichenmodus (Stift, Bleistift, Textmarker, Radierer, Lasso, Platz, Laser) lässt sich kein Text markieren, auch nicht durch Ziehen über mehrere Absätze, Tabellenzellen und den Seitentitel; im Modus „Eingabe“ geht Markieren wie gewohnt (c3a9ab0)

## Notizbuch-Datei (.nbbook)
- [ ] Ablage › Exportieren › „Notizbuch exportieren …“ legt eine `.nbbook`-Datei an; das Symbol der Datei und der Name stimmen
- [ ] Doppelklick im Finder auf die `.nbbook`-Datei startet Notizbuch (oder bringt es nach vorn) und legt das Notizbuch als neues an; „Öffnen mit“ und Ziehen aufs Fenster gehen auch
- [ ] Ablage › Importieren › „Notizbuch importieren …“ liest dieselbe Datei; Bilder, Anhänge, Zeichnungen sind da, ein geschützter Abschnitt öffnet sich mit dem alten Kennwort
- [ ] Eine beschädigte oder umbenannte Datei (z. B. `.nbbook` aus einer Textdatei) zeigt eine verständliche Meldung statt eines Absturzes


## Skin „Klassisch“, Feinschliff
- [ ] Tag-Pfeil in der Menüleiste öffnet die Tag-Liste; Überschriften-Pfeil die Vorlagenliste (beides egui, keine native Liste)
- [ ] „Formatieren“: anklicken (bleibt markiert), anderen Text markieren, Format wird übernommen
- [ ] Trennstrich zwischen Abschnitten und Seiten und rechter Rand der Navigation lassen sich ziehen
- [ ] „Mehr“ auf jedem Reiter zeigt alle Standard-Befehle; Reiter „Datei“; Zurück/Vor in der Titelzeile; Schiene unten mit Aufgaben, Tags, Favoriten, Papierkorb; Notizbuchliste mit „Neues Notizbuch“
- [ ] Meldungen und Speicherstand erscheinen unten rechts auf der Seite
- [ ] Klassisch: Abschnitt in der Liste ziehen (Reihenfolge) und auf ein Notizbuch im unteren Feld ablegen; Reiter Tabelle und Bild; Hover über Reiter und Formatvorlagen; Tabellenzelle mit nur „✓“ als lila Häkchen
- [ ] Klassisch: „Formatieren“ im Textfeld anklicken hängt nicht mehr; Ausschneiden, Kopieren, Einfügen im Band wirken auf die Auswahl; „Datei“ steht links vor „Start“; Rückgängig/Wiederholen auf Höhe der Ampel; Zahnrad reagiert auf Hover und Klick; „Mehr“ zeigt nur Befehle, die nicht schon im Band stehen
