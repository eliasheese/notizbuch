# Skins

Seit Dezember 2026 in `main` (noch ohne Release). Der Standard-Skin ist die bisherige Oberfläche, alles andere ist zuschaltbar unter Einstellungen › Skins.

## Aufbau
- `src/skin.rs`: Modell (Farben hell/dunkel, Abstände, Radien, Linienstärke, Schriftgröße, Layout, Fließtextschrift), JSON-Import/Export (`.nbskin`), eingebaute Skins: Standard, Papier, Mitternacht, Kontrast, Klassisch.
- `src/skinui.rs`: Einstellungen › Skins (Auswahl, Duplizieren, Editor, Import/Export).
- `src/classic*.rs`: Layout „Klassisch“ (Titelleiste, Reiter, Menüband, Leiste, Abschnitts- und Seitenspalte), alles mit dem egui-Painter gezeichnet, auch die Symbole.
- Aktiver Skin überschreibt `mac::Pal`; Standard-Oberfläche bleibt ohne Skin unverändert.

## Methode
Bildschirmfoto der eigenen App (`--screenshot --skin klassisch --demo skins --zoom 1.85 --size 1710x994 --dark`) gegen die vom Nutzer gelieferten Referenzbilder, Messung mit SSIM/MAE und Diffbild je Bereich, danach Maße und Farben angepasst. Stand: gesamt SSIM ca. 0,83, Menüband 0,88, Leiste 0,94.

## Grenzen und Entscheidungen
- Als Vorlage dienen nur die Nutzerbilder. Keine Programmdateien, Symbole oder Schriften Dritter; Symbole sind eigene Zeichnungen, Fließtext in Carlito (OFL, metrisch kompatibel), Oberfläche Inter (OFL).
- Name neutral: „Klassisch (OneNote-ähnlich)“ beschreibt nur die Anmutung; kein Logo, keine Marke in der Oberfläche.
- Die Referenz zeigt nur den dunklen Modus; die helle Variante ist geschätzt.
- Nicht im klassischen Menüband vorhandene Befehle liegen im „Mehr“-Menü und in der Menüleiste.
- Der Fließtext der Vorlage entspricht etwa 185 % Zoom.
- Offen: Aufgabenhäkchen in Tabellen, Details der Hover-Zustände, Reiter Tabelle/Bild/Formel im klassischen Stil.

## Funktionsparität Standard ↔ Klassisch
Alles, was der Standard-Aufbau bietet, ist auch im klassischen erreichbar:
- **Menüband:** Jeder Reiter hat rechts „Mehr“ (auch Start). Es öffnet alle Befehle des Standard-Menübands dieses Reiters in einem Auswahlfeld im selben Stil. Dazu Reiter „Datei“ (nach „Tabelle“), Reiter Tabelle, Bild und Formel.
- **Titelzeile:** Zurück und Vor (Seitenverlauf) neben Widerrufen/Wiederholen.
- **Schiene links:** zusätzlich Aufgaben, Tags, Favoriten, Papierkorb (dezent unten); Suchen, Zuletzt bearbeitet, Notizbücher wie in der Vorlage.
- **Notizbuchliste:** Kopf der Navigation öffnet eine Liste mit „Neues Notizbuch“, Archiv ein-/ausblenden; Rechtsklick auf ein Notizbuch zeigt das gleiche Kontextmenü wie im Standard (umbenennen, Farbe, duplizieren, anordnen, archivieren, löschen).
- **Statusleiste:** entfällt; Meldungen, Speicherfehler, Update-Hinweis und Tabellensumme erscheinen als kleine Anzeige unten rechts, Wörter, Zoom und Speicherstand beim Annähern mit der Maus.
- **Spalten:** Trenner Abschnitte/Seiten und der rechte Rand der Navigation sind ziehbar (Doppelklick: zurücksetzen).
- Bekannte Lücke: Ziehen von Abschnitten zwischen Notizbüchern per Maus (stattdessen Kontextmenü „Anordnen“ und „Verschieben nach“).
