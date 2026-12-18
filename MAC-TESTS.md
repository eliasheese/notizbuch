# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt, außer den Punkten unten.)

- [ ] **Zoomen (Ursache gefunden)**: Zwei Finger spreizen/zusammenziehen oder ⌘+Mausrad: die Stelle unter dem Mauszeiger bleibt stehen (auf Linux per Bildschirmfoto belegt). Die Seite lässt sich dafür etwas über ihren Rand hinaus scrollen.
- [ ] **Excel-Formeln in Tabellen**: In einer Zelle z. B. =WENN(B2>4;"viel";"wenig"), =RUNDEN(2,345;2), =SUMMEWENN(A1:A5;"Obst";B1:B5), =ZÄHLENWENN(B1:B5;">4"), =SVERWEIS(…), =VERKETTEN(A1;" ";B1), =MEDIAN(B1:B9): das Ergebnis erscheint in der Zelle, beim Anklicken steht die Formel da. Liste aller Funktionen: docs/TABELLENFORMELN.md.
- [ ] **Menüleisten-Symbol mit Schnellaktionen**: Klick auf das Symbol zeigt Neue Seite, Schnelle Notiz, Tagesnotiz, Datei einfügen …, Bildschirmfoto einfügen …, Tonaufnahme, Suchen, darunter die 8 zuletzt bearbeiteten Seiten (Klick holt das Notizbuch nach vorn und öffnet die Seite) und „Notizbuch öffnen“. Die Liste der Seiten aktualisiert sich nach einigen Sekunden.

- [ ] Tabelle: Ribbon › Tabelle › „Ausfüllen ▾“: Formel in A3 (=A1+A2) markieren zusammen mit Zellen darunter, „Nach unten ausfüllen“ → Verweise rücken mit; Zahlenformat (Währung, Prozent) ändert nur die Anzeige der Formel-Ergebnisse (PR 319)
