# Mac-Tests

(Alles bisher Gemergte ist am Mac bestätigt, außer den Punkten unten.)

- [ ] Tab-Reihenfolge (PR 360): Tab geht von der Seitenleiste direkt in die Seitenliste (jede Seite zeigt sich), dann Werkzeugleiste/Menüband, dann die Seite, dann Seitenpanel und Statusleiste, dann wieder von vorn; Umschalt+Tab geht rückwärts

- [ ] Nach den Optimierungen erneut prüfen (PR 361 und 362): (a) Seitenliste: Vorschauzeile, Datum, Favoritenstern, Farbmarke, Symbol, Unterseiten ein-/ausklappen, Sortierung, Mehrfachauswahl mit ⌘/⇧, Ziehen zum Umsortieren, Rechtsklick-Menü, Seite anlegen/löschen: alles wie vorher. (b) Zeile „Verlinkt von: / Erwähnt in:“ unter dem Seitentitel erscheint höchstens eine Sekunde nach dem Setzen oder Entfernen eines [[Links]] auf einer anderen Seite. (c) Durch viele Seiten mit Bildern blättern und zurück: die Bilder erscheinen jeweils wieder (Bildspeicher wird bei über 80 Bildern geleert). (d) Tippen und Scrollen auf einer großen Seite (viel Handschrift) fühlt sich nicht langsamer an als vorher.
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
