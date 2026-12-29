# Änderungen

Format nach [Keep a Changelog](https://keepachangelog.com/de/), Versionen nach [SemVer](https://semver.org/lang/de/).

## [2.1.0] – 29.12.2026
Notizbuch bekommt Skins: Neben dem bisherigen Standard gibt es den „Klassischen“ Aufbau mit Menüband, Papier, Mitternacht, Kontrast und eigene Skins zum Selbstgestalten. Wer möchte, öffnet seine Notizen live im Browser (Live-Webserver, standardmäßig aus, auch mit Zwei-Finger-Bedienung und Bildern aus der Zwischenablage). Einzelne Notizbücher lassen sich als eine `.nbbook`-Datei weitergeben und auf einem anderen Rechner einlesen, und im Standard-Skin kann die Notizbuchliste einzeln ausgeblendet werden.

### Neu
- Skins: Einstellungen › Skins bietet Standard, Papier, Mitternacht, Kontrast und „Klassisch (OneNote-ähnlich)“ mit eigenem Menüband und Navigation; eigene Skins lassen sich duplizieren, bearbeiten und als `.nbskin` austauschen. Der Standard bleibt unverändert (b959d49, 3e76541, 3ab676f, b68e283, cc84a9a)
- Klassisch, Feinschliff: Tag- und Formatvorlagen-Listen, „Format übertragen“, verschiebbare Spalten, Datei-Reiter, „Mehr“ mit allen Standard-Befehlen, Abschnitte per Ziehen ordnen, weiches Überblenden beim Überfahren der Reiter (bce36ee, 486cd90, b706cfb, ea02bd5, e50a787)
- Live-Webserver (Einstellungen › Webserver, standardmäßig aus): Notizbuch im Browser öffnen und bedienen, mit Passwort, Kopplung und Upload/Download statt Dateidialogen; ohne Passwort nur auf dem eigenen Rechner (647a888, a3b5a96, b4079e0)
- Live-Webserver, Feinschliff: zwei Finger scrollen und zoomen im Browser, Bilder aus der Zwischenablage des Browsers lassen sich einfügen, Port, Netz und Passwort ändern sich bei laufendem Server mit „Änderungen übernehmen“, und macOS drosselt das Programm bei verdecktem Fenster nicht mehr (bc1e0ae, ee9d903, 10de17a, a04f027)
- Ablage › Exportieren › „Notizbuch exportieren …“ packt das gezeigte Notizbuch in eine `.nbbook`-Datei; „Notizbuch importieren …“, Doppelklick oder Ziehen aufs Fenster legt es auf einem anderen Rechner als neues Notizbuch an, ohne etwas zu überschreiben. Geschützte Abschnitte bleiben verschlüsselt und öffnen sich mit dem alten Kennwort; neuere Dateiformate und beschädigte Dateien werden mit einer klaren Meldung abgelehnt (19bd72d, aa416ba)
- Notizbuchliste einzeln aus- und einblenden (Ansicht, oder Rechtsklick auf den Seitenleisten-Knopf): nur die linke Spalte verschwindet, die Seitenliste bleibt; mehr Platz beim Arbeiten in einem Fach (9ad5616)
- Entwicklerdokumentation für alle Dateiformate unter `docs/developer` und auf der Website (8e3ac9d)

### Geändert
- Einstellungen: Das Fenster lässt sich in der Höhe verändern und scrollt; ⌘, holt ein offenes Einstellungsfenster nach vorn; Beschriftungen sind nicht mehr markierbar, Skin-Zeilen sind ganz anklickbar (82e06fb, af6da1a, cac28eb)

### Behoben
- Live-Webserver im lokalen Netz: Nach der Anmeldung mit richtigem Passwort erschien „Nicht erlaubt“; die Anmeldung vom zweiten Gerät funktioniert jetzt (1c9ed2b)
- Live-Webserver: Scheitert der Start (z. B. Port belegt), zeigen die Einstellungen den Grund; die Freigabe im Netz ist nur mit Passwort möglich (cc8361f)
- Klassisch: „Formatieren“ ließ das Programm hängen (ea02bd5)
- Die Git-Sicherung ist robuster gegen Dateisperren und fremde Git-Einstellungen (20b5576)

## [2.0.1] – 28.12.2026
Korrektur-Update für zwei Fehler im Zeichnen-Bereich, die in 2.0.0 nur halb behoben waren: Alle Zeichenwerkzeuge stehen jetzt wirklich in einer Reihe, und in den Zeichenmodi lässt sich kein Text mehr markieren, auch nicht über mehrere Absätze hinweg.

### Behoben
- Zeichnen-Menüband: „Platz“ und „Laser“ rutschten durch eine zweite Breitenbegrenzung weiter in eine zweite Reihe; jetzt stehen alle Werkzeuge in einer Reihe (ab3c9ab, 365bdf1)
- In allen Zeichenmodi (alles außer „Eingabe“) lässt sich kein Text mehr markieren, auch nicht durch Ziehen über mehrere Absätze, Tabellenzellen oder den Seitentitel (c3a9ab0, eb4b500)

## [2.0.0] – 28.12.2026
Erste vollständige Version: Notizbuch ist jetzt auf Mac, Windows und Linux nutzbar, hält sich selbst aktuell und fühlt sich rund an. Die größten Neuerungen sind die moderne Standardschrift Inter mit Zugriff auf alle installierten Schriften, ein gleitender Cursor, Tabellen mit Pfeiltasten-Bedienung und einem Einfüge-Raster, der Export einzelner Notizfelder und ein deutlich schnellerer Start. Dazu kommen Lizenzliste und Credits in der App, eine Anleitung für den Umstieg von OneNote und viele Verbesserungen an Stabilität und Bedienung.

### Neu
- Notizbuch gibt es für Mac, Windows und Linux; beim Start meldet es neue Versionen und ersetzt sich auf Wunsch selbst (abschaltbar unter Einstellungen › Allgemein › Updates) (#377, #398, #365, #366, #367, #368, #369, 3ad7b4f)
- Neue Standardschrift Inter; alle installierten Systemschriften sind wählbar, mit Suche (0913f99, 4fe01e9)
- Gleitender Cursor beim Tippen und Löschen, abschaltbar unter Einstellungen › Textcursor (42479d0)
- Rechtsklick auf ein Notizfeld › Exportieren: als PNG sichern, als Bild, als Text oder als formatierten Text kopieren (912579c)
- Tabellen: Pfeiltasten wechseln zwischen Zellen, neues Einfüge-Raster mit Live-Anzeige „Zeilen × Spalten: 2×3“, Kopfzeile nach Wunsch im Menüband „Tabelle“ (4fbb2d7, ef5d9f0, 715e303)
- Import von Webseiten (`.mht`/`.mhtml`) und Anleitung „Von OneNote wechseln“ (38295fc, e39ec70)
- Lizenzen und Danksagungen: „Über Notizbuch“ unter Windows und Linux, Lizenzliste in der App, `THIRD-PARTY-LICENSES.md` in allen Paketen, eigene Seite auf der Website (d2d7fe0, e39ec70)
- Website mit Funktionen, Anleitungen, Download, Installation, Plugin-Seite für Entwickler und dem Reiter „Neues“ (#376, #397, #399, #400, #401, #402, #403, #404, 6b82afd)
- Stabilitäts-Werkzeuge: Index-Rettung, Konsistenzprüfung, Fehlerverlauf, zweite Tagessicherung und ZIP-Wochensicherung (#378, #379, #380, #381, #382, #383, #384)

### Geändert
- Deutlich schnellerer Start und flüssigere Bedienung bei großen Bibliotheken: Seitendateien werden parallel gelesen, Sicherungen laufen im Hintergrund, Suche, Tags, Aufgaben und Seitenliste werden zwischengespeichert (#392, #393, #394, #396, 9398f62, bd32611)
- Cursor und Markierung bleiben bei Klicks ins Menüband und in Menüs erhalten; ein leeres neues Notizfeld verschwindet dabei nicht mehr (5f8c061)
- Zeichnen-Menüband: alle Werkzeuge stehen in einer Reihe, „Platz“ und „Laser“ oben (365bdf1)
- Auswahlbalken schnappt schnell zum neuen Element (9e6c5d9); „Tags“ im Menüband hat ein Symbol (f8aab52)
- Neutrale Texte ohne Vergleiche mit fremden Marken, Markenhinweise überall, Release-Skripte für alle drei Systeme (4c44295, 2052fc4, c8b3290)

### Behoben
- Ist ein Zeichenmodus aktiv (alles außer „Eingabe“), lässt sich auf der Seite kein Text mehr markieren (eb4b500)
- Verschlüsselungsfehler führen nicht mehr zum Absturz; von außen geänderte Seiten kommen als Konfliktseite zurück; HTML-Import mit echtem Leser (#387, #388, #389, #390)
- Tabellenformeln mit langen Ketten (z. B. `=A1+A1` über viele Zeilen) ließen die Anzeige einfrieren (99c923b)

## [1.0.2] – 28.12.2026
Dieses Update bringt eine moderne Standardschrift (Inter), alle installierten Schriften zur Auswahl und einen gleitenden Cursor. Tabellen lassen sich mit den Pfeiltasten durchwandern und haben keine Kopfzeile mehr, solange du sie nicht einschaltest. Dazu kommen der Export einzelner Notizfelder, der Import von Webseiten aus OneNote-Exporten und eine vollständige Lizenzliste.

### Neu
- Alle installierten Systemschriften sind wählbar, mit Suche im Menü; die Liste wird im Hintergrund eingelesen (4fe01e9)
- Neue Standardschrift Inter; Text ohne eigene Schrift folgt der Standardschrift (0913f99, 80e0145)
- Gleitender Cursor beim Tippen und Löschen, abschaltbar unter Einstellungen › Textcursor (42479d0)
- Rechtsklick auf ein Notizfeld › Exportieren: als PNG sichern, als Bild, als Text oder als formatierten Text kopieren (912579c)
- Pfeiltasten wechseln zwischen Tabellenzellen (4fbb2d7)
- Tabelle einfügen mit lückenlosem Raster und Live-Anzeige „Zeilen × Spalten: 2×3“ (ef5d9f0)
- Import von `.mht`/`.mhtml` (Webseite in einer Datei, z. B. aus einem OneNote-Export) und Anleitung „Von OneNote wechseln“ (38295fc, e39ec70)
- Fenster „Über Notizbuch“ unter Windows und Linux, Lizenzliste in der App, `THIRD-PARTY-LICENSES.md` in allen Paketen, Website-Seite „Lizenzen & Danksagungen“ (d2d7fe0, e39ec70)

### Geändert
- Neue Tabellen haben keine hinterlegte Kopfzeile mehr; sie lässt sich im Menüband „Tabelle“ einschalten, ältere Tabellen behalten ihre (715e303)
- Cursor und Markierung bleiben bei Klicks ins Menüband und in Menüs erhalten; ein leeres neues Notizfeld verschwindet dabei nicht mehr (5f8c061)
- „Tags“ im Menüband hat ein Symbol (f8aab52)
- Werbetexte und Skripte ohne Vergleiche mit fremden Marken, Markenhinweis in README, Website, Lizenzliste und Über-Fenster (4c44295)
- Dokumentation auf den aktuellen Stand gebracht; Herkunftsangaben zu fremden Programmdateien aus den Gestaltungswerten entfernt (9b80e08, c8b3290)
- Release-Skripte für Mac, Linux (neu: `scripts/release-linux.sh`) und Windows legen den Release selbst an, falls er fehlt (2052fc4)

## [1.0.1] – 28.12.2026
Aufräum- und Tempo-Release: Notizbuch meldet neue Versionen selbst und aktualisiert sich auf Wunsch, startet schneller und arbeitet bei großen Bibliotheken flüssiger.

### Neu
- Update-Hinweis: Beim Start fragt Notizbuch im Hintergrund die GitHub-Releases ab (abschaltbar unter Einstellungen › Allgemein › Updates). Gibt es eine neuere Version, erscheint „Update X.Y.Z“ in der Statusleiste. Am Mac und unter Windows ersetzt „Aktualisieren“ die App an Ort und Stelle (Prüfsumme wird geprüft) und startet neu; sonst führt der Hinweis zur Release-Seite (#377, #398, a662524, 4a3ba29)

### Geändert
- Menü „Notizbuch“ › „Auf Updates prüfen …“ (direkt unter „Über Notizbuch“); unter Linux ersetzt sich die App beim Update wie am Mac selbst, wenn sie im Benutzerordner liegt (454e378, 3ad7b4f)
- Der Auswahlbalken (Menüband-Register, Seiten- und Notizbuchliste) schnappt schnell zum neuen Element, statt gleichmäßig zu gleiten (9e6c5d9)
- Weniger Arbeit je Bild: Seite wird nur bei Änderung kopiert; Suche, Tags, Aufgaben, Schlagwörter, Verknüpfungen und Seitenliste werden zwischengespeichert; Handschrift außerhalb des Sichtbaren und Zeilen außerhalb der Liste werden nicht gemalt (#392, #393, #394, 042469b, 8db350c)
- Schnellerer Start: Seitendateien werden auf mehreren Kernen gelesen, Tages- und Wochensicherung laufen im Hintergrund (#394, 9398f62, bd32611)
- Schnellerer Word-Import und Regex-Suche mit vielen Treffern (#393, 1aaefd1, f237f1f)
- Speichern bündelt die Seitendateien (#396, 2cbbc6d)

### Behoben
- Tabellenformeln, die sich in langen Ketten aufeinander beziehen (z. B. `=A1+A1` über viele Zeilen), ließen die Anzeige einfrieren (#393, 99c923b)
- Nicht lesbare Bilder wurden in jedem Bild neu von der Platte gelesen (#392, 53b01b5)
- Stabilität: Verschlüsselungsfehler führen nicht mehr zum Absturz, von außen geänderte Seiten kommen als Konfliktseite zurück, HTML-Import mit echtem Leser, Hinweis bei Sync-Ordnern (#387, #388, #389, #390)

## [1.0.0] – 19.12.2026
Seit 0.1.0 (17.12.2026) sind rund 250 Änderungen hinzugekommen. Alle Aufgaben stehen in den geschlossenen [Issues](../../issues?q=is%3Aissue+is%3Aclosed) und in [AUFGABEN.md](AUFGABEN.md).

### Neu
- Kennwort für die ganze Bibliothek; geschützte Abschnitte schließen Bilder und Anhänge ein und gehen verschlüsselt in Exporte und ins Git-Repository
- Notizbuch als lokales Git-Repository führen, Sicherung einzelner Abschnitte zum Zurückholen
- Tabellen: Excel-artige Formeln (WENN, RUNDEN, SUMMEWENN, SVERWEIS …), Zellen verbinden und teilen, Zeilen und Spalten per Ziehen umsortieren, Farben nach Wert, formatierter Text in Zellen, Summe der Markierung in der Statusleiste, Diagramme aus Tabellen
- Rechnen im Text mit Variablen und Einheiten, Gleichungen lösen, besondere Punkte im Graphen
- Formeln: nummerieren und darauf verweisen, Lieblingsformeln und eigene Kürzel, LaTeX mit `\(..\)`, `\[..\]` und `$$` einsetzen
- Zeichnen: Lineal und Geodreieck mit Winkelmesser, Auswahl vergrößern, drehen und duplizieren, Teilradierer, mehr Formen, eigene Stifte; Handschrift in Text umwandeln und durchsuchbar machen
- Seiten und Notizfelder: mehrere Notizfelder und mehrere Absätze markieren, Hilfslinien mit Einrasten, Hintergrund und Rahmen, Seiten ineinander einbetten, Pfeile, Ablaufdiagramme aus Text, Mindmap aus Gliederung, Verknüpfungsgraph, Hinweisboxen, Fußnoten, Codeblöcke mit Syntaxfarben, Inhaltsverzeichnis
- Medien: Videos und Websites direkt auf der Seite, Tonaufnahme mit Spulen, Tempo und Merken der Stelle, Vorschau für PDF-, Bild- und Office-Anhänge, Bildkorrektur, QR-Codes, Bildschirmfoto einfügen
- Navigation: Seiten in Tabs, geteilte Ansicht, zweites Fenster (bearbeitbar), Zurück/Vor per Wischen, Schnellwechsler und Befehlspalette, gemerkte Suchen, Suchfilter und reguläre Ausdrücke, Tages- und Wochennotizen, Aufgaben mit Fälligkeit und Kalenderdatei
- Mac-Gefühl: Menüleisten-Symbol, Dock-Menü, `notizbuch://`-Links, aufgeräumte Menüs, einklappbares Menüband mit wählbaren Registern, Präsentationsmodus
- Bedienung: vollständig per Tastatur (Fokusring, Tab-Reihenfolge), VoiceOver-Namen, Kontrast und reduzierte Bewegung
- Englisch als Oberflächensprache
- Import von Word, Excel, HTML, Markdown, Text, Bildern, PDF und Ordnern; Export nach Word, PDF (mit unsichtbarer Textebene), PNG, ZIP
- Linux-Entwicklungsstand: eigene Menüleiste und Kontextmenüs, Zwischenablage, Rechtschreibung, Texterkennung, Druck und Ton über Systemprogramme ([docs/LINUX.md](docs/LINUX.md))
- Plugins aus eigenen Ordnern ([docs/PLUGINS.md](docs/PLUGINS.md))
- Dokumentation: Bedienungsanleitung, FAQ, Lizenz GPL 3.0, SECURITY.md, CONTRIBUTING.md

### Geändert
- Menüs übersichtlicher gruppiert, Untermenüs nicht mehr ausgegraut
- Deutlich weniger Arbeit je Bild: schnellere Seitenliste und Verknüpfungen, begrenzter Bildspeicher, Release-Bau mit LTO
- Einstellungen: Register ein- und ausblenden (auch Start, Formel, Tabelle, Bild)
- Geschützte Abschnitte sperren sich nach Inaktivität selbst; es läuft nur noch eine App gleichzeitig
- Toter Code, Debug- und Testreste entfernt; PDF-Transformation sauber an macOS übergeben

### Behoben
- Tab führt jetzt von der Seitenleiste direkt in die Seitenliste; Fokusring sichtbar und ohne Hänger
- Video: Versatz auf der Seite, Absturz, Vorschaubild wird ersetzt
- Zoom um den Mauszeiger, Scroll-Zustand beim Zoomen
- ⌘A, Lineal, Diagramm ersetzt Text, Auswahl per Klick, ESC
- Fensterlage und Dock-Symbol beim Start
- Seitenversionen und Papierkorb: Knöpfe reagieren wieder
- Formel-Kürzelfeld und Geodreieck getrennt vom Lineal
- Bild-Rahmen dreht mit; Einstellungen ohne überlappende Zeilen
- Zeilen- und Spaltenfehler in Tabellen, die Formatierung folgt dem Text

## [0.1.0] – 17.12.2026
Erste Version: Notizbücher, Abschnitte, Seiten, Formeleditor, Zeichnen, Suche, verschlüsselte Abschnitte, Export.
