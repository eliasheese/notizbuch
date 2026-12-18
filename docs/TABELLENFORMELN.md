# Rechnen in Tabellen

Eine Zelle, die mit `=` beginnt, rechnet. Zellen heißen wie in Excel (A1, B2), Bereiche `A1:B3`, Argumente trennt `;`,
Dezimalzeichen ist das Komma. Texte stehen in `"…"`. Operatoren: `+ - * / ^ & = <> < > <= >=` und `%`.
Englische Namen (SUM, IF, ROUND …) gelten auch.

| Gruppe | Funktionen |
|---|---|
| Summen und Zählen | SUMME, PRODUKT, MITTELWERT, MIN, MAX, MEDIAN, ANZAHL, ANZAHL2, STABW, VARIANZ, KGRÖSSTE, KKLEINSTE |
| Bedingt | SUMMEWENN, ZÄHLENWENN, MITTELWERTWENN (Kriterium z. B. `">4"`, `"Obst"`) |
| Runden und Mathe | RUNDEN, AUFRUNDEN, ABRUNDEN, GANZZAHL, ABS, VORZEICHEN, WURZEL, POTENZ, REST, PI, EXP, LN, LOG10, SIN, COS, TAN |
| Logik | WENN, UND, ODER, NICHT, WENNFEHLER, ISTZAHL, ISTTEXT, ISTLEER, ISTFEHLER, WAHR, FALSCH |
| Text | LÄNGE, GROSS, KLEIN, GLÄTTEN, LINKS, RECHTS, TEIL, VERKETTEN (oder `&`) |
| Suchen | SVERWEIS, INDEX, ZEILEN, SPALTEN |

Fehler zeigen sich wie in Excel: `#DIV/0!`, `#WERT!`, `#NAME?`, `#BEZUG!`, `#ZAHL!`, `#NV`.
