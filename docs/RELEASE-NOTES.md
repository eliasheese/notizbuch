# Format der Release-Notes (für die Website)

Der Release-Text jeder Version auf GitHub (`gh api repos/eliasheese/notizbuch/releases`, Feld `body`) hat immer diesen Aufbau, und `CHANGELOG.md` enthält denselben Inhalt:

```
Zusammenfassung: ein normaler Absatz (2 bis 4 Sätze), keine Überschrift. Bei 2.0.0 beginnt er mit „Erste vollständige Version“.

## Neu
- Eintrag (#12, abc1234)

## Geändert
- Eintrag (#13, def5678)

## Behoben
- Eintrag (#14, 0a1b2c3)
```

Regeln für das Einlesen:
- Alles vor der ersten Zeile `## ` ist die Zusammenfassung.
- Die Abschnitte heißen genau `## Neu`, `## Geändert`, `## Behoben`; leere fehlen ganz, die Reihenfolge ist fest.
- Einträge sind Zeilen, die mit `- ` beginnen. Am Ende steht in Klammern eine Liste von Verweisen (`#Nummer` für PR oder Issue, sonst ein Kurz-Hash), die für die Website weggelassen oder als Links auf `https://github.com/eliasheese/notizbuch/pull/NUMMER` bzw. `/commit/HASH` gezeigt werden können.
- Eintragstext kann Inline-Code mit Backticks enthalten; sonst ist es einfacher Text.
- Sortierung der Versionen: absteigend nach Versionsnummer (`tag_name` ohne „v“, numerisch je Teil vergleichen), nicht nach Datum. Entwürfe (`draft`) und Vorabversionen (`prerelease`) auslassen.
- Ohne Netz oder bei Fehlern bleibt der Reiter bei einem Hinweis mit Link zur Release-Seite.

Die Release-Skripte erzeugen den Text aus dem CHANGELOG-Abschnitt (`### Neu` wird zu `## Neu`).
