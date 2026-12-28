# Änderungen

Format nach [Keep a Changelog](https://keepachangelog.com/de/), Versionen nach [SemVer](https://semver.org/lang/de/).

## [1.0.2] – 28.12.2026
Schriften, Tabellen, Texteingabe und Lizenzen.

### Neu
- Alle installierten Systemschriften sind wählbar (Menüband „Schriftart“ und Einstellungen › Standardschrift, mit Suche); die Liste wird beim Start im Hintergrund eingelesen
- Neue Standardschrift Inter (SIL Open Font License, Lizenztext und Quelle liegen jedem Paket bei); Text ohne eigene Schrift folgt der Standardschrift
- Gleitender Cursor beim Tippen und Löschen (Einstellungen › Textcursor, standardmäßig an)
- Rechtsklick auf ein Notizfeld › Exportieren: als PNG sichern, als Bild, als Text oder als formatierten Text in die Zwischenablage
- Pfeiltasten wechseln zwischen Tabellenzellen
- Tabelle einfügen: lückenloses, eckiges Raster mit Live-Anzeige „Zeilen × Spalten: 2×3“
- Import von `.mht`/`.mhtml` (Webseite in einer Datei, z. B. aus einem OneNote-Export); Anleitung „Von OneNote wechseln“ auf der Website
- Fenster „Über Notizbuch“ unter Windows und Linux, Lizenzliste in der App (Einstellungen › Sicherung), `THIRD-PARTY-LICENSES.md` in allen Paketen (erzeugt mit `sh scripts/third-party.sh`), Seite „Lizenzen & Danksagungen“ auf der Website

### Geändert
- Neue Tabellen haben keine hinterlegte Kopfzeile mehr; sie lässt sich im Menüband „Tabelle“ einschalten, ältere Tabellen behalten ihre
- Cursor und Markierung bleiben bei Klicks ins Menüband und in Menüs erhalten; ein leeres neues Notizfeld verschwindet dabei nicht mehr
- „Tags“ im Menüband hat ein Symbol
- Werbetexte und Skripte ohne Vergleiche mit fremden Marken; Markenhinweis in README, Website, Lizenzliste und Über-Fenster
- Dokumentation auf den aktuellen Stand gebracht (Updates unter Linux, Paketbau, Bedienung); Herkunftsangaben zu fremden Programmdateien aus den Gestaltungswerten entfernt
- Release-Skripte für Mac, Linux (neu: `scripts/release-linux.sh`) und Windows legen den Release selbst an, falls er fehlt; die Reihenfolge ist egal

## [1.0.1] – 28.12.2026
Aufräum- und Tempo-Release nach dem Stabilitäts- und Performance-Durchgang.

### Neu
- Update-Hinweis: Beim Start fragt Notizbuch im Hintergrund die GitHub-Releases ab (abschaltbar unter Einstellungen › Allgemein › Updates). Gibt es eine neuere Version, erscheint „Update X.Y.Z“ in der Statusleiste. Am Mac und unter Windows ersetzt „Aktualisieren“ die App an Ort und Stelle (Prüfsumme wird geprüft) und startet neu; sonst führt der Hinweis zur Release-Seite

### Geändert
- Menü „Notizbuch“ › „Auf Updates prüfen …“ (direkt unter „Über Notizbuch“); unter Linux ersetzt sich die App beim Update wie am Mac selbst, wenn sie im Benutzerordner liegt
- Der Auswahlbalken (Menüband-Register, Seiten- und Notizbuchliste) schnappt schnell zum neuen Element, statt gleichmäßig zu gleiten
- Weniger Arbeit je Bild: Seite wird nur bei Änderung kopiert; Suche, Tags, Aufgaben, Schlagwörter, Verknüpfungen und Seitenliste werden zwischengespeichert; Handschrift außerhalb des Sichtbaren und Zeilen außerhalb der Liste werden nicht gemalt
- Schnellerer Start: Seitendateien werden auf mehreren Kernen gelesen, Tages- und Wochensicherung laufen im Hintergrund
- Schnellerer Word-Import und Regex-Suche mit vielen Treffern
- Speichern bündelt die Seitendateien

### Behoben
- Tabellenformeln, die sich in langen Ketten aufeinander beziehen (z. B. `=A1+A1` über viele Zeilen), ließen die Anzeige einfrieren
- Nicht lesbare Bilder wurden in jedem Bild neu von der Platte gelesen
- Stabilität: Verschlüsselungsfehler führen nicht mehr zum Absturz, von außen geänderte Seiten kommen als Konfliktseite zurück, HTML-Import mit echtem Leser, Hinweis bei Sync-Ordnern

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
