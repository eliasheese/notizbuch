# Häufige Fragen

## Installation
**macOS sagt, die App stamme von einem nicht verifizierten Entwickler.**
Notizbuch ist nicht bei Apple notarisiert (dafür wäre ein kostenpflichtiges Entwicklerkonto nötig). Einmalig mit **Rechtsklick › Öffnen** starten und bestätigen. Danach startet die App normal.

**Läuft Notizbuch auf einem Intel-Mac?**
Die fertigen Apps sind für Apple Silicon (M1 und neuer). Auf einem Intel-Mac lässt sich die App mit etwas Rust-Erfahrung selbst bauen, getestet ist das nicht.

**Gibt es Notizbuch für Windows, Linux, iPhone oder iPad?**
Linux läuft als Entwicklungsstand mit Lücken ([LINUX.md](LINUX.md)). Für Windows gibt es ein Paket (`Notizbuch-vX.Y.Z-windows-x64.zip` in den Releases; Exe entpacken und starten, Daten in `%APPDATA%\Notizbuch`), mit denselben Lücken wie unter Linux. Eine App für iPhone oder iPad gibt es nicht.

**Wie aktualisiere ich?**
Notizbuch zeigt beim Start in der Statusleiste „Update X.Y.Z“, sobald auf GitHub eine neuere Version liegt; ein Klick darauf und „Aktualisieren“ ersetzt die App und startet sie neu (abschaltbar unter Einstellungen › Allgemein › Updates; am Mac nur, wenn die App in „Programme“ liegt, unter Linux nur in einem beschreibbaren Ordner wie `~/.local/bin`). Von Hand: Notizbuch beenden (⌘Q) und `sh scripts/lokal-aktualisieren.sh` ausführen, oder die neue Version von der Releases-Seite des Repos laden. Deine Notizen bleiben dabei unberührt.

## Daten
**Wo liegen meine Notizen?**
In `~/Library/Application Support/Notizbuch/`. Im Finder: **Gehe zu › Gehe zum Ordner…** und den Pfad einfügen.

**Werden meine Notizen irgendwo hochgeladen?**
Nein. Notizbuch hat keinen Server, kein Konto und keine Verbindung ins Netz für deine Notizen.

**Wie ziehe ich auf einen neuen Mac um?**
Entweder den Ordner `Notizbuch` aus `Application Support` kopieren (Notizbuch vorher beenden), oder **Ablage › Sicherung mit Bildern und Anhängen (ZIP) …** erstellen und auf dem neuen Mac über **Sicherung importieren …** einlesen.

## Wie gebe ich ein einzelnes Notizbuch weiter oder bringe es auf einen anderen Rechner?

**Ablage › Exportieren › Notizbuch exportieren …** packt das gezeigte Notizbuch mit seinen Bildern, Anhängen und Zeichnungen in eine Datei mit der Endung `.nbbook`. Auf dem anderen Rechner genügt ein Doppelklick auf die Datei, oder **Ablage › Importieren › Notizbuch importieren …**, oder die Datei auf das Notizbuch-Fenster ziehen. Das Notizbuch kommt als neues Notizbuch dazu, nichts wird überschrieben. Geschützte Abschnitte bleiben verschlüsselt und lassen sich mit demselben Kennwort wie vorher öffnen; zum Exportieren muss man sie nicht entsperren. Stammt die Datei aus einer neueren Version, meldet Notizbuch das und bittet um ein Update.


**Ich habe eine Seite aus Versehen gelöscht.**
Sie liegt 60 Tage im Papierkorb. Außerdem gibt es täglich eine Sicherung (**Ablage › Automatische Sicherungen zeigen**) und den Versionsverlauf der Seite.

**Kann ich Notizen aus OneNote übernehmen?**
Ja, über einen Export aus OneNote. Die OneNote-Dateien (.one, .onepkg) liest Notizbuch nicht direkt. Exportiere in OneNote als Word-Dokument (.docx) oder Webseite (.mht) und importiere die Dateien (Ablage › Importieren): Text, Überschriften, Listen und Tabellen kommen an, Bilder, Handschrift und Tags nicht. Ein PDF-Export lässt sich als PDF-Ausdruck einfügen. Ausführlich: Website › Anleitungen › „Von OneNote wechseln“.

## Kennwörter
**Ich habe das Kennwort eines Abschnitts vergessen.**
Es gibt keine Möglichkeit, es zurückzusetzen, auch nicht für uns. Das ist der Preis echter Verschlüsselung. Eine Tagessicherung aus der Zeit vor dem Schützen kann den Inhalt noch enthalten.

**Sind meine Bilder im geschützten Abschnitt auch verschlüsselt?**
Ja, Bilder und Anhänge liegen dort nur verschlüsselt auf der Platte.

## Bedienung
**Wie finde ich einen Kurzbefehl?**
⇧⌘P durchsucht alle Befehle, **Hilfe** zeigt eine Liste der Kurzbefehle und Eingabehilfen. Eigene Kurzbefehle legst du in den Einstellungen (⌘,) fest.

**Die Formel soll nicht gerechnet werden, nur stehen bleiben.**
`12*3=` rechnet erst nach einem Leerzeichen; schreibst du keins, bleibt der Text, wie er ist.

**Die Suche findet Text in einem Bild nicht.**
Die Texterkennung braucht nach dem Einfügen einen Moment. Bei geschützten Abschnitten wird der Inhalt von Bildern erst durchsucht, wenn der Abschnitt entsperrt ist.

## Hilfe und Fehler
**Etwas funktioniert nicht.**
Lege im Repo ein Issue an. Hilfreich sind: was du getan hast, was passiert ist, was du erwartet hast, und deine macOS-Version. Hänge bitte **keine** echten Notizen an.
