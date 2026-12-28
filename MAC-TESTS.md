# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt. Neue Punkte kommen hier mit der Nummer des Pull Requests dazu.)

- [ ] #396 Gebündeltes Speichern (an einer Datenkopie): tippen, Seite anlegen und löschen, Abschnitt schützen und sperren, App neu starten: alles da, in `bibliothek/seiten` bleibt keine `.tmp`-Datei liegen.
- [ ] Stabilität 8d: Eine HTML-Datei (z. B. eine gespeicherte Webseite mit Listen, Tabelle und Umlauten wie `&auml;`) importieren: Überschriften, Listen, Tabelle und Umlaute stimmen.
- [ ] Stabilität 8c (an einer Datenkopie): Eine Seitendatei in `bibliothek/seiten` von Hand ändern (Titel im Texteditor), dann dieselbe Seite in der laufenden App bearbeiten: kurz danach erscheint hinter ihr eine Seite „… (Konflikt hh:mm)“ mit der Fassung aus der Datei.
- [ ] Stabilität 8b: Datenordner (Kopie!) in einen iCloud-Drive- oder Dropbox-Ordner verlegen, App starten: Hinweis „Der Datenordner liegt in …“ in der Statuszeile. Die Datei `sperre` im Datenordner enthält Rechnername und Zeit.
- [ ] Stabilität Paket 7: Nach dem Start liegt in `sicherungen/` eine Datei `voll-JJJJ-Www.zip` (mit Bildern); „Aus ZIP-Sicherung wiederherstellen“ liest sie. Läuft die App danach normal weiter (Start nicht merklich langsamer).
- [ ] Stabilität Paket 4 (an einer Datenkopie): Abschnitt schützen, Kennwort ändern, sperren, entsperren: alles lesbar (Verschlüsselung läuft jetzt über die `try_`-Funktionen mit CommonCrypto). Zwei Fenster/Rechner simulieren: eine Seitendatei in `bibliothek/seiten` von Hand ändern, dann in der App dieselbe Seite bearbeiten: Meldung, die fremde Fassung liegt in `seiten/.konflikt/`. Mac-Pfad der Daten bleibt `~/Library/Application Support/Notizbuch`.
- [ ] Stabilität Paket 3 (an einer Datenkopie): Datenordner per Einstellungen verlegen, den Zielordner umbenennen, App starten: Dialog „Datenordner nicht gefunden“ mit drei Knöpfen, „Erneut versuchen“ nach Zurückbenennen findet ihn. Abschnitt mit Kennwort mit Umlaut schützen, sperren, entsperren (auch mit einer Tastatur/Eingabe, die das „ü“ anders schreibt). Markdown-Datei in Windows-Kodierung (Latin-1) importieren: Umlaute stimmen. „Bibliothek prüfen“ zeigt die neuen Zeilen (letzte Sicherung, verwaiste Dateien). Git-Sicherung „Jetzt festhalten“ gleich nach dem Start: kein Fehler.
- [ ] Stabilität Paket 2 (an einer Datenkopie): `bibliothek/index.json` mit Texteditor abschneiden, App starten: Meldung „aus der letzten guten Fassung wiederhergestellt“, alle Notizen da, `index-defekt-….json` liegt daneben. Eine Seitendatei kaputt machen: Seite zeigt Hinweis mit Knopf „Rohtext als neue Seite öffnen“, Kopie liegt in `seiten/.defekt/`. Den Ordner `bibliothek/seiten` schreibgeschützt machen (`chmod -w`), tippen: unten „Nicht gespeichert“, ⌘Q fragt nach; danach wieder freigeben, es speichert wieder. Menüleiste, Rechtsklick-Menüs und Drucken einmal benutzen (Rückrufe sind jetzt abgesichert).
- [ ] Stabilität Paket 1: Geschützten Abschnitt mit Bild und Anhang gleichen Namens öffnen, Bild und Anhang per „Öffnen/Teilen“ ansehen (kopiert nach `.offen/bilder` bzw. `.offen/dateien`). Markdown-Datei mit Bild daneben importieren (Bild kommt), mit `![](../x.png)` (wird übersprungen, Hinweis „nicht gefunden"). Ein sehr großes Foto (über 100 Megapixel) einfügen: Meldung statt Hänger. Seite als PDF/Markdown exportieren und eine vorhandene Datei überschreiben: klappt.
- [ ] Version 1.0.0: Info › „Über Notizbuch“ zeigt 1.0.0; die App hat jetzt die Kennung `de.notizbuch.app` (statt `de.example.notizbuch`): Mikrofon-Zugriff beim ersten Aufnehmen neu erlauben, Fensterlage und Einstellungen bleiben (liegen im Datenordner).

---

# Deine Aufgaben am Mac (#1 bis #5, #136, #137)

**Vorbereitung (einmal):** Alles an einer Kopie der Daten prüfen, nie an den echten Notizen.
```sh
mkdir -p /tmp/nbtest && cp -R ~/Library/Application\ Support/Notizbuch /tmp/nbtest/
open --env APPDATA=/tmp/nbtest Notizbuch.app      # läuft mit der Kopie
```
Was nicht stimmt, bitte kurz mit der Nummer melden (z. B. „2b“).

## #1 · Bilder und Anhänge in geschützten Abschnitten
- [ ] 1a: Abschnitt mit Kennwort schützen, Bild einfügen (⌘V und Datei), Anhang einfügen, Abschnitt sperren, wieder entsperren: alles wieder da.
- [ ] 1b: Im gesperrten Zustand findet die Suche den Text im Bild nicht; im Ordner `dateien/` der Kopie liegt keine lesbare Kopie des Bildes/Anhangs.
- [ ] 1c: Seite aus dem geschützten Abschnitt als PDF exportieren: geht nur entsperrt.

## #2 · Papierkorb und Verschieben bei geschützten Abschnitten
- [ ] 2a: Seite in geschütztem Abschnitt löschen, aus dem Papierkorb zurückholen: sie landet wieder im selben Abschnitt.
- [ ] 2b: Seite per Ziehen in einen gesperrten Abschnitt: wird mit Meldung abgelehnt, nichts geht verloren.
- [ ] 2c: Abschnitt in ein anderes Notizbuch verschieben: bleibt geschützt, das Kennwort gilt weiter.

## #3 · Rechtsklick-Menüs
- [ ] 3a: Rechtsklick auf Notizbuch, Abschnitt, Seite, Text, Tabellenzelle, Bild, Formel, Anhang, Tonaufnahme, Website-Feld: jeder Eintrag (auch in den neuen Untermenüs) tut, was er sagt; nichts ist ohne Grund grau.

## #4 · Menüleiste
- [ ] 4a: Jedes Menü von links nach rechts öffnen (Ablage, Bearbeiten, Darstellung, Einfügen, Format, Plugins, Hilfe) und jeden Eintrag einmal auslösen: keine Abstürze, Kurzbefehle stimmen mit der Anzeige überein.

## #5 · ⌘V, Drucken, Ton, Texterkennung
- [ ] 5a: ⌘V mit Bildschirmfoto aus der Zwischenablage, Bild aus Safari, Text aus Pages.
- [ ] 5b: Drucken (⌘P): Vorschau, als PDF sichern, Seitenumbruch sinnvoll.
- [ ] 5c: Tonaufnahme starten, stoppen, abspielen; auch in geschütztem Abschnitt.
- [ ] 5d: Bild mit Text einfügen: die Suche findet den Text im Bild; handgeschriebenes Wort mit dem Stift schreiben, ca. 5 Sekunden warten, danach in der Suche finden.

## #136 · Bedienung per Tastatur
- [ ] 136a: Tab drücken: der blaue Fokusring wandert sichtbar vorwärts durch Seitenleiste (Notizbücher, Abschnitte, Favoriten bis Papierkorb von oben nach unten), Seitenliste, Menüband und Seite; Umschalt+Tab geht rückwärts.
- [ ] 136b: Leertaste/Eingabe löst das fokussierte Element aus (Knopf, Zeile, Reiter).
- [ ] 136c: Ring ist auch auf der ausgewählten (blau hinterlegten) Zeile sichtbar; nach einem Mausklick verschwindet er.

## #137 · VoiceOver
- [ ] 137a: VoiceOver mit ⌘F5 einschalten; Seitenleiste: Notizbuch-, Abschnitts- und Seitenzeilen werden mit Namen vorgelesen; ein geschützter Abschnitt heißt „Geschützter Abschnitt“, wenn „Namen gesperrter Abschnitte verbergen“ an ist.
- [ ] 137b: Menüband-Knöpfe nennen ihre Funktion (z. B. „Fett“), Symbolknöpfe in den Seitenpaneelen ebenfalls.
- [ ] 137c: Ein Text lässt sich mit VoiceOver betreten und vorlesen; Dialoge (Kennwort, Löschen) werden angesagt und lassen sich mit Tab/Eingabe bedienen.

## Nach den Linux-Änderungen (nur Absicherung)
- [ ] Rechtschreibung, Texterkennung, PDF-Vorschau, Drucken und Tonaufnahme/-wiedergabe verhalten sich am Mac wie vorher (der Mac-Zweig in `macos.rs` blieb unverändert, nur die Ersatzfunktionen für andere Systeme sind neu).
- [ ] `sh scripts/build-mac.sh` baut weiterhin (neu: Release mit `lto = "thin"` und `strip`), die App startet; PDF-Export einer Seite und Drucken gehen (die PDF-Transformation läuft jetzt über eine C-Struktur statt eines Arrays).
- [ ] Rechtsklick auf das „+“ der Seitenliste zeigt die Vorlagen; unten steht jetzt auch „Eigene Vorlage entfernen“.

## Performance-Durchgang (Dezember 2026)
- [ ] P1: Seite mit viel Handschrift/Bildern öffnen und tippen: Eingabe bleibt flüssig; Rückgängig (⌘Z) macht weiterhin einen Schritt je Tippabschnitt (Pause 1 s), Seitenverlauf legt weiterhin Versionen an.
- [ ] P2: Seitenleiste „Suche“, „Tags“, „Aufgaben“ bei großer Bibliothek: Tippen im Suchfeld und Scrollen ruckeln nicht mehr. Prüfen, dass Treffer, Tag-Listen und Aufgaben nach einer Änderung (Tag abhaken, Datum setzen, Text auf der Seite ändern, Ersetzen) sofort bzw. spätestens nach 1 s stimmen.
- [ ] P3: Seitenleiste „Verknüpfungen“ (Seitenlinks): zeigt Verweise und Rückverweise wie vorher; nach dem Tippen eines `[[Seitenlinks]]` erscheint er spätestens nach 1 s.
- [ ] P4: Seite mit einem fehlenden Bild („Bild nicht gefunden“) oder kaputter Datei: die App bleibt flüssig (die Datei wird nicht mehr in jedem Bild neu gelesen). Bild in geschütztem Abschnitt: nach dem Entsperren erscheint es.
- [ ] P5: Große Word-Datei (.docx mit vielen Absätzen) importieren: geht deutlich schneller als vorher; Text, Fett/Kursiv und Überschriften wie gewohnt.
- [ ] P6: Suche mit „.*“ (regulärer Ausdruck) in einer langen Seite mit vielen Treffern und Umlauten: Treffer werden an der richtigen Stelle markiert, kein Ruckeln.
- [ ] P7: Seite mit viel Handschrift (lang, viele Striche): Scrollen, Zoomen und Schreiben bleiben flüssig; beim Scrollen erscheinen alle Striche vollständig (nichts fehlt am Bildrand, auch Markierer und gestrichelte/gefüllte Formen); „Wiedergabe“ der Handschrift läuft wie vorher.
- [ ] P8: Start mit großer Bibliothek (viele hundert Seiten): die App öffnet schneller als vorher, alle Seiten sind da (Seitenzahl je Abschnitt stimmt), „Bibliothek prüfen“ meldet nichts Neues.
- [ ] P9: Tabelle mit Formeln, die sich gegenseitig ketten (z. B. jede Zeile `=A1+A1` auf die Zeile darüber, 40 Zeilen): die App friert nicht ein, das Ergebnis stimmt; Kreisbezüge zeigen weiter „#Fehler“.
- [ ] P10: Start der App mit großer Bibliothek: Fenster erscheint ohne Wartezeit durch die Tagessicherung; nach einigen Sekunden liegt die Tagessicherung (`sicherungen/<datum>.json`) und die Wochensicherung (ZIP) im Datenordner. Läuft die App über Mitternacht, entsteht die neue Tagessicherung ohne Ruckeln.
- [ ] P11: Abschnitt mit sehr vielen Seiten (300+): Scrollen der Seitenliste ist flüssig; Tab-Taste wandert weiter durch die Zeilen (Fokusring sichtbar, Liste scrollt mit), Ziehen zum Umsortieren und Rechtsklick auf Zeilen funktionieren wie vorher.
- [ ] P12: Seitenliste: Seite umbenennen, Favorit setzen, Farbe wählen, Unterseite einrücken/einklappen, Abschnitt umbenennen, neue Seite anlegen: die Liste zeigt jede Änderung sofort (die Kurzfassung der Liste wird zwischengespeichert).
