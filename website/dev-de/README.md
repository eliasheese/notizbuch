# Entwicklerdokumentation

Alles, was du brauchst, um Notizbuch zu erweitern, seine Dateien mit anderen Werkzeugen zu lesen oder zu schreiben oder Code beizutragen.
Die Markdown-Dateien in `docs/developer/` sind die Quelle (Englisch). Die Website erzeugt daraus die englischen Seiten
(**Anleitungen › Für Entwickler**) und zeigt daneben diese deutschen Fassungen, die in `website/dev-de/` liegen. Beide Fassungen werden
von `website/build.py` gebaut; beim Ändern einer Seite beide Sprachen anpassen.

> Die Bedienungsanleitungen in `docs/` (`PLUGINS.md`, `SKINS.md`, …) sind auf Deutsch. Die Entwicklerdokumentation im Repository (`docs/developer/`) ist Englisch; die deutsche Fassung gibt es auf der Website.

## Inhalt

| Seite | Worum es geht |
|---|---|
| [Plugin-Entwicklung](plugin-development.md) | Ein Plugin Schritt für Schritt schreiben: Manifest, Ein- und Ausgabe, Beispiele in Shell und Python, Weitergeben, Sicherheit |
| [Dateiformate](file-formats.md) | Überblick über alle Dateiformate, die Notizbuch liest oder schreibt, mit Versionsfeldern und Kompatibilitätsregeln |
| [Plugin-Manifest (`plugin.json`)](format-plugin.md) | Vollständige Referenz des Plugin-Manifests |
| [Skin-Dateien (`.nbskin`)](format-nbskin.md) | Vollständige Referenz des Skin-Formats mit allen Farbnamen und Grenzen |
| [Notizbuch-Dateien (`.nbbook`)](format-nbbook.md) | Das Austauschpaket für ein einzelnes Notizbuch |
| [Bibliothek auf der Platte](format-library.md) | `index.json`, Seitendateien, das JSON-Modell einer Seite, verschlüsselte Seiten, Seitenverlauf |
| [Sicherungen](format-backup.md) | Sicherungs-JSON, ZIP-Sicherungen, tägliche und wöchentliche automatische Sicherungen |
| [Projektstruktur](project-structure.md) | Aufbau des Repositorys und was jede Quelldatei tut |
| [Architektur](architecture.md) | Wie App, Ablage, Verschlüsselung und Webserver zusammenspielen |
| [Mitwirken](contributing.md) | Bauen, Testen, Regeln, Checkliste für Pull Requests |

## Schreibweisen auf diesen Seiten

- „Muss“ und „nie“ beschreiben, was der Code erzwingt oder was Dateien kompatibel hält; „kann“ beschreibt optionales Verhalten.
- Alles JSON ist UTF-8. Ein führendes Byte-Order-Mark wird beim Lesen von Plugin-Manifesten und Skins akzeptiert.
- Rust-Typnamen beziehen sich auf den Code in `src/`; der Pfad steht dabei, damit du die Quelle nachlesen kannst.
- Bezeichner auf der Platte sind teils deutsch (`bibliothek`, `seiten`, `befehle`, `titel`). Sie gehören zu den Formaten und ändern sich nicht.
