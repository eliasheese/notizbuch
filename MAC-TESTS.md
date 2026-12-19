# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt, außer den Punkten unten.)

- [ ] Tab durch Seiten (PR 355): Tab erreicht jetzt auch die Seitenliste, jede Seite wird beim Durchschalten gezeigt, Fokusring sichtbar
- [ ] Video: Klick auf das Vorschaubild ersetzt es durch den Player (gleiche Größe, Notiz wächst nicht); „✕“ rechts in der Dateileiste schließt wieder
- [ ] Ganze Bibliothek schützen (#126, ACHTUNG nur an einer KOPIE der Daten ausprobieren, z. B. `APPDATA=/pfad/test`; es gibt keinen Weg zurück ohne Kennwort): Einstellungen › Sicherung › „Ganze Bibliothek mit Kennwort schützen …“, zweimal Kennwort, Haken setzen; alle Abschnitte sind danach verschlüsselt (Abschnittsnamen ausgeblendet); App beenden und neu starten: es erscheint nur der Kennwortschirm, falsches Kennwort wird abgewiesen, richtiges öffnet alles; ein neuer Abschnitt wird automatisch geschützt; ⌥⌘L oder automatisches Sperren zeigt wieder den Kennwortschirm; „Schutz der ganzen Bibliothek aufheben …“ mit Kennwort macht alles wieder lesbar
- [ ] Zweites Fenster bearbeitbar (#85): Rechtsklick auf eine Seite › Öffnen › „In neuem Fenster öffnen“ (oder Darstellung › Tabs und Fenster): das Fenster zeigt die Seite wie im Hauptfenster; Text tippen, Tabellen, Bilder, Stift gehen dort; Änderungen erscheinen auch im Hauptfenster und umgekehrt (bei einer anderen Seite); Klick ins Fenster macht dessen Seite zur aktiven für Menüleiste/Ribbon; Fenster schließen lässt Hauptfenster unberührt; Seite aus gesperrtem Abschnitt schließt das Fenster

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
