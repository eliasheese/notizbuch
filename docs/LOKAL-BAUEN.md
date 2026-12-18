# Ohne GitHub-Minuten bauen und testen

GitHub rechnet macOS-Läufe zehnfach. Ist das Kontingent oder die Zahlung ein Problem, gibt es zwei Wege, die nichts davon brauchen.

## 1. Direkt am Mac (einfachster Weg)
```sh
sh scripts/lokal-aktualisieren.sh        # main holen, testen, bauen, nach /Applications legen
TESTS=0 sh scripts/lokal-aktualisieren.sh # ohne Tests, schneller
```
Voraussetzung: Rust (rustup.rs). Notizbuch vorher beenden (⌘Q).

## 2. Eigener Runner auf dem Mac (CI läuft weiter)
1. Im Repo: Settings › Actions › Runners › New self-hosted runner › macOS, den Anweisungen folgen.
2. Settings › Secrets and variables › Actions › Variables › `MAC_RUNNER` = `self-hosted`.
Danach läuft der Job „Test und Bau (macOS)“ auf dem eigenen Mac; ohne die Variable bleibt `macos-latest`.
Hinweis: Der Job „Release latest erneuern“ läuft auf `ubuntu-latest` und braucht GitHub-Minuten; wer das nicht will, nimmt Weg 1.
