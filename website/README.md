# Website

Statische Produktseite für Notizbuch. Kein Build-Server nötig: den Ordner `website/` auf einen beliebigen Webserver legen (oder lokal testen mit `python3 -m http.server -d website`).

- Seiten: Start, Funktionen, Formeleditor, Privatsphäre, Anleitungen, Plugins, FAQ, Download, Änderungen, Impressum
- `build.py` erzeugt die HTML-Seiten aus gemeinsamen Bausteinen (`python3 build.py`); die fertigen `.html`-Dateien liegen im Repo
- `assets/style.css`, `assets/site.js`: Gestaltung und Animationen (beachten `prefers-reduced-motion`)
- Das Repo-Adresse für Download- und Issue-Links steht oben in `build.py` (`REPO`)
- `impressum.html` enthält Platzhalter und muss vor dem Veröffentlichen ausgefüllt werden
- Keine externen Schriften, Skripte oder Tracker
