# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Punkte kommen hier mit der Nummer des Pull Requests dazu.)

## Skins (Branch feature/skins)
- Einstellungen › Skins: Skin „Klassisch (OneNote-ähnlich)“ wählen; Layout, Menüband, Abschnitts- und Seitenliste wechseln sofort. Zoom ca. 185 % für das Vergleichsbild.
- Eigenen Skin: „Zum Bearbeiten duplizieren“, Farben ändern, Exportieren (.nbskin), löschen, wieder Importieren.
- Hell/Dunkel im Skin „Klassisch“ prüfen (Hell ist abgeleitet, nicht nach Vorlage).
- Zurück auf „Standard“: Oberfläche muss unverändert sein.

## 2.0.1
- [ ] Menüband „Zeichnen“: alle Werkzeuge einschließlich „Platz“ und „Laser“ stehen in einer Reihe (c3a9ab0, ab3c9ab)
- [ ] In jedem Zeichenmodus (Stift, Bleistift, Textmarker, Radierer, Lasso, Platz, Laser) lässt sich kein Text markieren, auch nicht durch Ziehen über mehrere Absätze, Tabellenzellen und den Seitentitel; im Modus „Eingabe“ geht Markieren wie gewohnt (c3a9ab0)

## Notizbuch-Datei (.nbbook)
- [ ] Ablage › Exportieren › „Notizbuch exportieren …“ legt eine `.nbbook`-Datei an; das Symbol der Datei und der Name stimmen
- [ ] Doppelklick im Finder auf die `.nbbook`-Datei startet Notizbuch (oder bringt es nach vorn) und legt das Notizbuch als neues an; „Öffnen mit“ und Ziehen aufs Fenster gehen auch
- [ ] Ablage › Importieren › „Notizbuch importieren …“ liest dieselbe Datei; Bilder, Anhänge, Zeichnungen sind da, ein geschützter Abschnitt öffnet sich mit dem alten Kennwort
- [ ] Eine beschädigte oder umbenannte Datei (z. B. `.nbbook` aus einer Textdatei) zeigt eine verständliche Meldung statt eines Absturzes

