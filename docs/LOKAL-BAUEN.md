# Selbst bauen und aktualisieren

Notizbuch entsteht direkt auf deinem Mac. Dafür brauchst du weder GitHub-Actions noch einen Download.

**Voraussetzungen:** Mac mit Apple Silicon, [Rust](https://rustup.rs) (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`) und die Kommandozeilenwerkzeuge (`xcode-select --install`).

## Aktualisieren und installieren (empfohlen)
Im Ordner des Repos:
```sh
sh scripts/lokal-aktualisieren.sh          # holt main, testet, baut, legt die App nach /Applications
TESTS=0 sh scripts/lokal-aktualisieren.sh  # ohne Tests, schneller
```
Notizbuch vorher beenden (⌘Q). Deine Notizen bleiben unberührt, die alte App wird zuerst weggelegt.

## Nur bauen
```sh
sh scripts/build-mac.sh
```
Das Ergebnis ist `Notizbuch.app` im Ordner des Repos (arm64, ad-hoc signiert). Die Versionsnummer kommt aus `Cargo.toml`.

## Fertige App laden
Wer nicht bauen will: `sh scripts/update-mac.sh` lädt die zuletzt veröffentlichte App „latest“ (braucht die [GitHub-CLI](https://cli.github.com): `brew install gh` und `gh auth login`).
Beachte: Die automatischen Builds auf GitHub sind abgeschaltet, „latest“ ist deshalb ein älterer Stand als `main`. Aktuell ist nur der Weg über `lokal-aktualisieren.sh`.

## Probleme
- **„Notizbuch läuft noch“:** App mit ⌘Q beenden und das Skript erneut starten.
- **`git pull` geht nicht:** Es liegen eigene Änderungen im Ordner (`git status`) oder du bist nicht auf `main` (`git switch main`).
- **Die App lässt sich nicht öffnen:** Rechtsklick › Öffnen (die App ist nicht notarisiert).
