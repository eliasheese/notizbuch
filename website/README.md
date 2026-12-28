# Website

Statische Produktseite für Notizbuch. Kein Build-Server nötig: den Ordner `website/` auf einen beliebigen Webserver legen (oder lokal testen mit `python3 -m http.server -d website`).

- Seiten: Start, Funktionen, Formeleditor, Privatsphäre, Anleitungen, Plugins (für Entwickler), FAQ, Download, Installieren, Änderungen, Impressum
- `build.py` erzeugt die HTML-Seiten aus gemeinsamen Bausteinen (`python3 build.py`); die fertigen `.html`-Dateien liegen im Repo
- `assets/style.css`, `assets/site.js`: Gestaltung und Animationen (beachten `prefers-reduced-motion`)
- Das Repo-Adresse für Download- und Issue-Links steht oben in `build.py` (`REPO`)
- `impressum.html` enthält Platzhalter und muss vor dem Veröffentlichen ausgefüllt werden
- Keine externen Schriften, Skripte oder Tracker. Einzige Netzabfrage: `assets/site.js` liest die neueste Version und die Download-Links von `api.github.com/.../releases/latest` (Zwischenspeicher: sessionStorage); ohne Antwort bleiben die festen Links und die Version aus `build.py` stehen. Die Version in `build.py` (`VERSION`) bei jedem Release mitziehen.
- Seitenwechsel ohne Neuladen: `assets/site.js` holt nach dem Laden alle Unterseiten in den Speicher und tauscht beim Klick nur `<main>`, Titel und den aktiven Reiter aus (`history.pushState`, Zurück-Knopf und Scrollposition funktionieren; bei Fehlern, Strg-/Cmd-Klick und neuen Tabs lädt der Browser normal). Seiten mit eigenem Skript müssen ihre Einrichtung in `initPage()` ablegen und Aufräumfunktionen in `cleanups` eintragen.
- `_headers` (Cloudflare Pages): CSS und JS tragen ihren Hash in der Adresse (`asset()` in `build.py`) und werden ein Jahr zwischengespeichert, Bilder einen Tag. Bilder neu erzeugen: `screenshot.webp` (2120 px) und `screenshot-1060.webp` aus `screenshot.png`, `icon-208.png` aus `icon.png`.
