# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Einträge kommen mit den nächsten Änderungen.)

- [ ] **Eingeklapptes Ribbon: kein Reiter markiert**: Gewählten Reiter nochmal anklicken: Ribbon klappt ein und die Markierung oben blendet weich aus. Ein Klick auf einen Reiter (auch den vorigen) klappt wieder aus und markiert ihn.

- [ ] **Plugins (#178)**: Neues Menü „Plugins“. Plugins › Plugins-Ordner öffnen, Beispiel aus `docs/PLUGINS.md` (Ordner `woerter` mit `plugin.json` und ausführbarem `zaehlen.sh`) anlegen, Plugins › Plugins neu laden: „Wörter – Wörter zählen“ erscheint (nach einem Neustart sicher). Beim ersten Start Rückfrage; danach steht das Ergebnis in der Statusleiste. Auch `einfuegen` und `zwischenablage` ausprobieren.

- [ ] **Handschrift in Text (#50)**: Mit dem Stift etwas schreiben (oder mit Lasso nur einen Teil wählen), Zeichnen › „In Text“ (auch Einfügen-Menü): die Striche verschwinden, ein Textfeld mit dem erkannten Text steht an derselben Stelle; ⌘Z holt die Handschrift zurück. Bei sehr unleserlicher Schrift: Meldung „keine Schrift erkannt“.
- [ ] **Handschrift durchsuchbar (#51)**: Etwas Handschriftliches schreiben, ca. 5 Sekunden warten, dann in die Suche ein erkanntes Wort tippen: die Seite wird gefunden (nur wenn „Text in Bildern erkennen“ in den Einstellungen an ist).

- [ ] **Videos (#63)**: Eine .mov/.mp4-Datei anhängen (Einfügen › Datei anhängen oder hineinziehen): unter der Dateizeile erscheint das erste Bild mit Abspielknopf; Klick öffnet die Schnellansicht mit Wiedergabe (Leertaste spielt/pausiert). Doppelklick auf die Dateizeile öffnet im Standardplayer.

- [ ] **Dock-Menü (#139)**: Rechtsklick (oder gedrückt halten) auf das Dock-Symbol von Notizbuch: „Neue Seite“ und darunter „Zuletzt bearbeitet“ mit bis zu fünf Seiten; ein Klick öffnet sie.
- [ ] **Öffnen mit Notizbuch (#140)**: Ein Bild/PDF im Finder auf das Dock-Symbol ziehen oder Rechtsklick › Öffnen mit › Notizbuch: die Datei wird auf der gezeigten Seite eingefügt. Falls die Dateien nicht angeboten werden, nach `sh scripts/lokal-aktualisieren.sh` noch einmal prüfen (Info.plist).
- [ ] **notizbuch://-Links (#141)**: Seite › Rechtsklick in der Seitenliste › „Link für andere Programme kopieren (notizbuch://)“, im Terminal `open "notizbuch://seite/…"` (eingefügter Link): die Seite öffnet sich. Auch `open "notizbuch://Seitentitel"` mit genauem Titel (Leerzeichen als %20).

- [ ] **Markieren über Absätze (#13)**: In einem Notizfeld mit mehreren Absätzen mit der Maus von einem Absatz in einen anderen ziehen (oder ⇧-Klick in einen anderen Absatz): die Absätze dazwischen sind blau hinterlegt. ⌘C kopiert den Text, ⌘X/⌫/Entf löschen die Absätze, Tippen ersetzt sie durch einen neuen Absatz, Format-Befehle (⌘B, Formatvorlage, Tags …) gelten für alle; Esc oder Klick hebt auf; ⌘Z macht rückgängig. Das Markieren innerhalb eines Absatzes bleibt wie gehabt.

- [ ] **Verknüpfungsgraph (#87)**: Darstellung › „Verknüpfungsgraph aller Seiten“: Fenster mit allen Seiten, die per [[Seitentitel]] verlinken oder verlinkt werden, als Punkte mit Linien; die Punkte ordnen sich ein paar Sekunden lang; Klick auf einen Punkt öffnet die Seite, die gezeigte Seite ist farbig. Ohne Links steht ein Hinweis da.

- [ ] **Pfeile zwischen Notizfeldern (#49)**: Zwei Notizfelder wählen (eins anklicken, mit ⇧ am Griff oben ein zweites dazu), Einfügen › Diagramm › „Gewählte Felder mit Pfeil verbinden“ (oder Rechtsklick auf ein Feld). Der Pfeil liegt unter den Feldern und folgt, wenn man sie verschiebt; „Pfeile … entfernen“ löscht sie; ⌘Z geht.
- [ ] **Ablaufdiagramm aus Text (#188)**: Ein Notizfeld mit Zeilen wie `Start -> Prüfen`, `Prüfen -> Fertig: ja`, `Prüfen -> Überarbeiten: nein` wählen, Einfügen › Diagramm › „Ablaufdiagramm aus Text“: unter dem Inhalt der Seite entstehen Kästen von links nach rechts mit beschrifteten Pfeilen; die Kästen lassen sich wie normale Notizfelder bearbeiten.
- [ ] **Mindmap aus Gliederung (#190)**: Ein Notizfeld mit Überschriften (oder eingerückten Zeilen) wählen, Einfügen › Diagramm › „Mindmap aus Gliederung“: Seitentitel links als Wurzel, Gliederung als Baum nach rechts.

- [ ] **Seite einbetten (#186)**: Rechtsklick auf eine andere Seite in der Seitenliste › „In der geöffneten Seite einbetten“: ein Kasten mit Titel und Anfang des Textes der anderen Seite erscheint; Klick darauf öffnet sie, Änderungen dort zeigen sich im Kasten. Liegt die Seite in einem gesperrten Abschnitt, steht ein Hinweis statt Text.

- [ ] **Lineal (#43)**: Zeichnen › „Lineal“ (oder Einfügen-Menü): ein Lineal mit Millimeterskala erscheint. Mit der Maus (oder Stift) in der Mitte verschieben, am blauen Punkt rechts drehen (rastet sanft bei 0°/45°/90°, ⇧ auf 15°, Winkel wird angezeigt). Mit dem Stift am oberen oder unteren Rand ansetzen und ziehen: die Linie wird gerade am Rand entlang. Nochmal „Lineal“ blendet es aus. Ein Geodreieck gibt es noch nicht.

- [ ] **Zellbereich markieren (#36)**: In einer Tabelle von einer Zelle in eine andere ziehen: der Bereich ist blau. ⌘C kopiert ihn als Tabulator-Text (lässt sich in Numbers/Excel einsetzen), ⌘X und ⌫ leeren die Zellen, ⌘V mit Tabellentext aus Numbers/Excel füllt ab der ersten markierten Zelle; Esc oder Klick hebt auf. Das Markieren innerhalb einer Zelle bleibt wie gehabt.
- [ ] #37 Tabellen: Am linken Rand einer Zeile und über einer Spalte erscheint beim Darüberfahren ein kleiner Griff. Ziehen verschiebt Zeile oder Spalte (Einfügemarke als Linie), ⌘Z macht es rückgängig.
- [ ] #73 LaTeX einfügen: Text wie `\(x^2\)`, `\[\frac{1}{2}\]` oder `$$a_1$$` kopieren und in eine Seite einsetzen – wird zur Formel (wie bei `$…$`).
- [ ] #81 Seitensymbol: Rechtsklick auf eine Seite › Symbol › Emoji wählen; es steht in der Seitenliste vor dem Titel (Notizbücher/Abschnitte noch nicht). „Kein Symbol“ entfernt es.
- [ ] #101 Vorlagen verwalten: Einstellungen › Seiten › „Eigene Vorlagen“: Umbenennen, ↑/↓ sortieren, Vorschau beim Darüberfahren, „Bearbeiten“ öffnet eine Seite daraus (mit gleichem Titel wieder als Vorlage speichern ersetzt sie).
- [ ] #131 Eigene Tastenkürzel: Einstellungen › Allgemein › „Tastenkürzel der Menüs“ aufklappen, bei einem Eintrag „Ändern“ und neue Kombination (mit ⌘/⌃/⌥) drücken; erscheint in der Menüleiste und gilt sofort. ⌫ entfernt, „Zurücksetzen“ stellt her, doppelte Kürzel sind rot. Bitte prüfen, ob beim Aufnehmen das alte Kürzel (z. B. ⌘N) trotzdem auslöst.
- [ ] #130 Zoomen: Mit Zwei-Finger-Spreizen (oder ⌘+Mausrad) auf der Seite bleibt die Stelle unter dem Mauszeiger an ihrem Platz, statt zur linken oberen Ecke zu wandern. (Wischen zum Zurückgehen gibt es noch nicht.)
- [ ] #180 Verschlüsselung umgebaut (gleiche Bytes wie vorher): Einen geschützten Abschnitt sperren und mit Kennwort wieder öffnen; auch einen schon vorhandenen geschützten Abschnitt entsperren – beides muss wie bisher klappen.
- [ ] #40 Tabellenkopf: Eine hohe Tabelle mit Kopfzeile nach oben aus dem Bild scrollen – die Kopfzeile bleibt oben stehen, bis die Tabelle endet. (PDF-Seitenumbruch noch nicht.)
- [ ] #138 Menüleisten-Symbol: Einstellungen › Allgemein › „Menüleiste“ einschalten – ein ✎ erscheint oben rechts in der Menüleiste; Klick zeigt „Schnelle Notiz“ (holt Notizbuch nach vorn, neue Seite) und „Notizbuch öffnen“. Ausschalten entfernt das Symbol. (Globales Kürzel gibt es noch nicht.)
- [ ] #127 Einstellungen › Allgemein › „Gesperrte Abschnitte“ › Namen verbergen einschalten: Ein gesperrter geschützter Abschnitt heißt in der Liste „Geschützter Abschnitt“, nach dem Entsperren steht wieder sein Name. (Nur Anzeige: der Name liegt weiter unverschlüsselt in der Datei.)
- [ ] #121 Speicherort: Einstellungen › Sicherung › „Speicherort ändern …“, Ordner wählen (z. B. iCloud Drive): Notizen werden dorthin kopiert (Status unten nennt Anzahl); nach Neustart liegen sie dort, die alten Dateien bleiben unter ~/Library/Application Support/Notizbuch. „Zurück zum Standardort“ stellt zurück. Bitte erst mit unwichtigen Daten probieren.
- [ ] #174 Office-Dateien: Eine Word-, Excel-, PowerPoint-, Pages- oder Numbers-Datei per Ziehen oder Einfügen › Datei auf die Seite legen: unter der Dateileiste erscheint die erste Seite als Bild; Klick öffnet die Vorschau (Leertaste-Ansicht).
- [ ] #142 Sprache: Einstellungen › Allgemein › Sprache › English: Menüleiste (File, Edit, …), Menüeinträge, Ribbon-Reiter und -Gruppen, Einstellungsfenster sind englisch; vieles andere (Seitenleiste, Dialoge, Meldungen) noch deutsch. Zurück auf „Deutsch“ stellt alles wieder her. Prüfen, dass nach dem Umschalten die Menüleiste sofort englisch wird.
