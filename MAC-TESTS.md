# Noch am Mac zu testen

Hier steht alles, was gemergt, aber noch auf keinem Mac bestätigt ist. Geprüft ist es nur mit Tests und
Bildschirmfotos unter Linux. Was funktioniert, wird aus der Liste gelöscht. Was nicht geht, bekommt ein
Issue oder wird direkt behoben und bleibt bis zum nächsten Test stehen.

Vorbereitung: App beenden, dann `sh scripts/update-mac.sh`.

## Seiten und Abschnitte
- [ ] Seite in der Liste anklicken, ⌘C, andere Seite oder anderen Abschnitt anklicken, ⌘V: Kopie erscheint hinter der aktuellen Seite
- [ ] Seite ⌘X, anderen Abschnitt anklicken, ⌘V: Seite zieht um (erst beim Einsetzen). Im Text tippen: ⌘C/⌘X/⌘V gelten wieder für den Text
- [ ] Abschnitt anklicken, ⌘C/⌘X/⌘V (ausgeschnitten: in anderes Notizbuch einsetzen); auch über Rechtsklick „Ausschneiden/Kopieren/Einsetzen“
- [ ] Geschützte Abschnitte: Kopieren und Einsetzen werden mit Hinweis abgelehnt
- [ ] Rechtsklick auf eine Seite › „Als PDF exportieren …“

## Eigene Formatvorlagen
- [ ] Rechtsklick auf den Eintrag in Start › „Eigene ▾“ › „Formatvorlage löschen“; im Menü Format › Eigene Formatvorlagen › „Löschen“

## Verschieben durch Ziehen
- [ ] Schreibmodus: Bild oder PDF-Ausdruck anklicken und ziehen verschiebt es, die Seite bleibt stehen (Doppelklick öffnet weiter die Großansicht)
- [ ] Schreibmodus: Strich oder Form anklicken und ziehen verschiebt sie, die Seite bleibt stehen; Klick wählt weiter aus

## Suche
- [ ] Suchleiste rechts: „Aa“ beachtet Groß-/Kleinschreibung, „.*“ liest den Begriff als regulären Ausdruck (z. B. `\d+`); ungültiger Ausdruck zeigt „Ungültiger Ausdruck“, nichts stürzt ab; Treffer auf der Seite, in der Trefferliste und beim Ersetzen mit `$1` stimmen (#198)

## Links auf Abschnitte
- [ ] Im Text „[[“ tippen: unter den Seiten stehen Abschnitte („Abschnitt: …“); Wahl fügt `[[Abschnitt: Name]]` ein, ⌘-Klick springt in den Abschnitt (#177)
- [ ] Rechtsklick auf Abschnitt › „Link zum Abschnitt kopieren“, in einen Text einsetzen, ⌘-Klick

## Codeblöcke
- [ ] Absatz im Stil „Code“ (oder „/Code“): Rechtsklick › „Code-Sprache“ › Rust/Python/…, Farben für Schlüsselwörter, Texte, Kommentare, Zahlen; hell und dunkel; aus Markdown importiertes ```rust bekommt die Sprache selbst (#21)
- [ ] Beim Überfahren des ersten Codeabsatzes erscheint „Kopieren“ und kopiert den ganzen Block; auch Rechtsklick › „Code kopieren“

## Kürzel zurücknehmen
- [ ] `# ` tippen (wird Überschrift), sofort Rücktaste: „# “ steht als Text da; ebenso `- `, `1. `, `[ ] `, `> `, und `**fett**` (danach Rücktaste zeigt die Sternchen wieder). Nach weiterem Tippen gilt wieder die normale Rücktaste (#207)
