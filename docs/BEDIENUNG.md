# Bedienungsanleitung

Diese Anleitung führt durch Notizbuch von den ersten Schritten bis zu Verschlüsselung und Plugins. Dieselben Hinweise findest du in der App unter **Hilfe**.

## Inhalt
1. [Aufbau](#aufbau)
2. [Schreiben](#schreiben)
3. [Seiten verbinden](#seiten-verbinden)
4. [Formeln und Rechnen](#formeln-und-rechnen)
5. [Tabellen](#tabellen)
6. [Zeichnen](#zeichnen)
7. [Ordnen und Finden](#ordnen-und-finden)
8. [Vorlagen](#vorlagen)
9. [Geschützte Abschnitte](#geschützte-abschnitte)
10. [Sichern und Weitergeben](#sichern-und-weitergeben)
11. [Einstellungen und eigene Kurzbefehle](#einstellungen-und-eigene-kurzbefehle)
12. [Plugins](#plugins)

## Aufbau
Ein **Notizbuch** enthält **Abschnitte**, ein Abschnitt enthält **Seiten** (und Unterseiten). Links stehen Notizbücher und Abschnitte, daneben die Seitenliste, rechts die Seite selbst.
Auf der Seite stehen **Notizfelder**, die du frei platzieren kannst.

| Aktion | Kurzbefehl |
|---|---|
| Neue Seite | ⌘N |
| Neue Unterseite | ⌥⌘N |
| Neuer Abschnitt | ⌘T |
| Seite über den Namen öffnen | ⌘O |
| Alle Befehle durchsuchen | ⇧⌘P |

Alles wird von selbst gespeichert, du musst nichts sichern.

## Schreiben
Klicke irgendwo auf die Seite und tippe. Ein Notizfeld verschiebst du an seinem oberen Rand.

| Eingabe | Ergebnis |
|---|---|
| `- ` oder `* ` | Aufzählung |
| `1. ` | Nummerierung |
| `[ ] ` | Aufgabe mit Kästchen |
| `# `, `## `, `### ` | Überschriften |
| `> ` | Zitat |
| `---` in leerer Zeile | Trennlinie |
| `**fett**`, `*kursiv*`, `~~durchgestrichen~~` | wird beim Tippen übernommen |
| `->`, `<-`, `=>` | Pfeile |
| `/` | Menü zum Einfügen |
| ⇥ / ⇧⇥ | Einzug vergrößern / verkleinern |
| ⌥⇧↑ / ⌥⇧↓ | Absatz verschieben |

Eigene Kürzel („mfg“ wird zu „Mit freundlichen Grüßen“) legst du unter **Einstellungen › Schreiben** an.
Bilder und Screenshots fügst du mit ⌘V ein, Dateien als Anhang über das Menü **Einfügen**.

## Seiten verbinden
- `[[` tippen und eine Seite oder einen Abschnitt wählen. **⌘-Klick** auf den Link öffnet sie. Abschnittslinks sehen so aus: `[[Abschnitt: Name]]`. Den Link kopierst du im Rechtsklick-Menü des Abschnitts.
- Unter dem Seitentitel steht, welche Seiten hierher verlinken oder den Titel erwähnen.
- ⌘[ und ⌘] gehen zurück und vor.
- **Ablage › Tagesnotiz** (⇧⌘T) und **Wochennotiz** öffnen die Seite für heute oder diese Woche.

## Formeln und Rechnen
- **⌥=** oder **⌥⌘M** beginnt eine Formel. LaTeX brauchst du nicht; Zeichen und Vorlagen findest du im Menüband.
- In der Formel: `^` hochstellen, `_` tiefstellen.
- Wer mag, tippt `\alpha` und wählt das Zeichen; unter **Hilfe** lassen sich alle Zeichen durchsuchen.
- **Kopfrechnen im Text:** `12*3=` und ein Leerzeichen setzen das Ergebnis ein. `a = 5` gilt in späteren Zeilen desselben Felds.
- **Einheiten:** `5 km in m=` rechnet um.
- **Gleichungen:** `2x+3=7 =>` löst sie.

## Tabellen
- **Einfügen › Tabelle ▾** zeigt ein Raster; beim Überfahren steht „Zeilen × Spalten: 2×3“, ein Klick fügt die Tabelle ein. Neue Tabellen haben keine Kopfzeile; im Menüband **Tabelle** schaltest du sie ein.
- Mit den Pfeiltasten wechselst du zwischen den Zellen, sobald der Cursor am Rand des Zelltextes steht. Tab und ⇧Tab gehen wie bisher vor und zurück.
Zellen, die mit `=` beginnen, rechnen wie in einer Tabellenkalkulation, zum Beispiel `=SUMME(A1:A3)`. Alle Funktionen stehen in [TABELLENFORMELN.md](TABELLENFORMELN.md).

## Schrift und Cursor
- Die Standardschrift ist Inter. Unter **Einstellungen** (Standardschrift) und im Menüband (Schriftart) wählst du auch jede andere installierte Schrift; die Suche im Menü hilft bei langen Listen. Text ohne eigene Schrift folgt der Standardschrift.
- Der Cursor gleitet beim Tippen (abschaltbar unter Einstellungen › Textcursor). Er und die Markierung bleiben stehen, wenn du im Menüband klickst; nur ein Klick auf die Seite oder ins Leere der Listen löst sie.
- Rechtsklick auf ein Notizfeld › **Exportieren**: als PNG sichern, als Bild, als Text oder als formatierten Text kopieren.

## Zeichnen
Im Reiter **Zeichnen** wählst du Stift, Bleistift, Marker, Radierer oder eine Form. Mit dem **Lasso** umkreist du Striche und kannst sie färben, vergrößern, drehen oder duplizieren. Stifte, die du oft brauchst, merkst du dir unter „Meine Stifte“.
Gezeichnete Formen werden erkannt und begradigt.

## Ordnen und Finden
- **⌘F** sucht in allen Notizen, auch bei kleinen Tippfehlern und im Text von Bildern. Suchen lassen sich merken.
- **Tags:** ⌘1 bis ⌘9 setzen sie, ⌘0 entfernt sie. Offene Aufgaben findest du unten links.
- **Papierkorb:** Gelöschte Seiten bleiben 60 Tage erhalten.
- **Rechtsklick auf einen Abschnitt** legt Farbe, Vorlage für neue Seiten und Kennwort fest.
- Seiten lassen sich per Ziehen umsortieren, als Favorit markieren und mit Farbe oder Symbol versehen.
- Frühere Stände einer Seite findest du im Versionsverlauf.

## Vorlagen
Eine Seite lässt sich als eigene Vorlage speichern. In Vorlagen werden `{{datum}}`, `{{uhrzeit}}`, `{{wochentag}}`, `{{kw}}` und `{{jahr}}` beim Anlegen einer Seite ersetzt.

## Geschützte Abschnitte
Rechtsklick auf den Abschnitt › **Kennwort festlegen**. Der Inhalt wird mit AES-256 verschlüsselt, auch Bilder und Anhänge.
- **Ein vergessenes Kennwort lässt sich nicht zurücksetzen.** Notiere es dir an einem sicheren Ort.
- **⌥⌘L** sperrt sofort; sonst sperrt die App nach einiger Zeit von selbst.
- Gesperrt sind Abschnitte nicht durchsuchbar; Exportieren und Drucken gehen nur entsperrt.
- Ältere automatische Sicherungen, die vor dem Schützen entstanden sind, enthalten den Inhalt weiterhin unverschlüsselt.
- Plugins erhalten bei entsperrtem Abschnitt den Klartext der geöffneten Seite.

## Sichern und Weitergeben
- **Ablage › Exportieren:** PDF, Markdown, Webseite, Text oder Bild, für eine Seite, einen Abschnitt oder das Notizbuch.
- **Tagessicherung:** Jeden Tag entsteht eine Sicherung. **Ablage › Automatische Sicherungen zeigen** öffnet den Ordner.
- **Ablage › Exportieren › Notizbuch exportieren …** packt ein einzelnes Notizbuch samt Bildern, Anhängen und Zeichnungen in eine `.nbbook`-Datei; **Ablage › Importieren › Notizbuch importieren …** (oder Doppelklick auf die Datei) legt es auf einem anderen Rechner als neues Notizbuch an. Geschützte Abschnitte bleiben verschlüsselt.
- **Ablage › Sicherung mit Bildern und Anhängen (ZIP) …** nimmt alles mit, zum Beispiel für den Umzug auf einen anderen Mac; eingelesen wird sie mit **Sicherung importieren …**.
- **Ablage › Bibliothek prüfen** meldet fehlende Dateien.
- Drucken mit ⌘P.

## Einstellungen und eigene Kurzbefehle
**⌘,** öffnet die Einstellungen. Unter „Tastenkürzel der Menüs“ wählst du **Ändern** und drückst die neue Kombination; ⌫ entfernt das Kürzel, ⎋ bricht ab.

## Plugins
Eigene Befehle als kleine Skripte: siehe [PLUGINS.md](PLUGINS.md).
