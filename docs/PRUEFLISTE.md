# Prüfliste für den Mac (Aufgaben 1 bis 5)

Diese Punkte kann nur jemand am Mac durchklicken. Bitte nur mit einer **Kopie** der Daten testen
(`APPDATA=/pfad/test open Notizbuch.app` oder ein Testnotizbuch), nie mit den echten Notizen.
Was nicht stimmt, bitte kurz mit Punktnummer melden; abgehakt wird in diesem Dokument nicht.

## 1 · Bilder und Anhänge in geschützten Abschnitten
- [ ] Abschnitt mit Kennwort schützen, Bild einfügen (⌘V, Datei), Anhang einfügen, Abschnitt sperren und wieder entsperren: alles wieder da.
- [ ] Im gesperrten Zustand: Suche findet den Text im Bild nicht, Dateien liegen nur verschlüsselt (Ordner `dateien/` enthält keine lesbare Kopie).
- [ ] Seite aus dem geschützten Abschnitt exportieren/als PDF: fragt nicht nach, funktioniert nur entsperrt.

## 2 · Papierkorb und Verschieben bei geschützten Abschnitten
- [ ] Seite in geschütztem Abschnitt löschen, aus dem Papierkorb zurückholen: Seite landet wieder im selben Abschnitt.
- [ ] Seite per Ziehen in einen gesperrten Abschnitt: wird abgelehnt (Meldung), nichts geht verloren.
- [ ] Abschnitt in anderes Notizbuch ziehen/verschieben: bleibt geschützt, Kennwort geht weiter.

## 3 · Rechtsklick-Menüs
- [ ] Rechtsklick auf Notizbuch, Abschnitt, Seite, Text, Tabellenzelle, Bild, Formel, Anhang, Tonaufnahme: jeder Eintrag tut, was er sagt, keiner bleibt grau ohne Grund.

## 4 · Menüleiste
- [ ] Jedes Menü von links nach rechts öffnen, jeden Eintrag einmal auslösen (Datei, Bearbeiten, Format, Einfügen, Ansicht, Fenster, Hilfe): keine Abstürze, Kurzbefehle stimmen mit der Anzeige überein.

## 5 · ⌘V, Drucken, Ton, Texterkennung
- [ ] ⌘V mit Bildschirmfoto aus der Zwischenablage, Bild aus Safari, Text aus Pages.
- [ ] Drucken (⌘P): Vorschau, PDF speichern, Seitenumbruch sinnvoll.
- [ ] Tonaufnahme starten, stoppen, abspielen, in geschütztem Abschnitt.
- [ ] Bild mit Text einfügen: Suche findet den Text im Bild.

## Abschlussprüfung (Stand 19.12.2026, #181)
- Leistung: Pro Bild laufen nur günstige Prüfungen (Formelverweise, Tabellenformate nur bei vorhandenen Einträgen, Sperrprüfung je Abschnitt); gemerkte Absatz-Layouts werden bei über 4000 Einträgen verworfen.
- Sicherheit: Bibliothekskennwort nutzt dieselbe Verschlüsselung wie geschützte Abschnitte (PBKDF2, AES-256, HMAC), kein Zurücksetzen, gesperrt nimmt die App keine Befehle an. Offen bleibt: Das Video-Fenster darf für seine eigene kleine Hülle in `/tmp` lesen (Dateizugriff nur durch diese Hülle); ältere Tagessicherungen enthalten Notizen weiterhin im Klartext (steht im Dialog).
- Altlasten: Warnungen zu nie gebauten Varianten (`Cmd::Tab`, `Cmd::Front`, `ContAct::Delete` …) sind harmlos und bleiben, bis die Menüs sie wieder brauchen; Tests sind grün (127).
