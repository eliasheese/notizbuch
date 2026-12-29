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
