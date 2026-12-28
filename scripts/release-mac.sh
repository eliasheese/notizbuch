#!/bin/sh
# Veröffentlicht den Stand von main als Release: baut am Mac, testet, packt und hängt die App an.
# Aufruf im Repo-Ordner (einmal vorher: brew install gh && gh auth login):
#   sh scripts/release-mac.sh
# Was passiert:
#   1. main holen, Version aus Cargo.toml lesen (muss höher sein als die zuletzt veröffentlichte,
#      sonst meldet sich die App bei niemandem; erhöhen und in CHANGELOG.md einen Abschnitt anlegen)
#   2. Tests (cargo test) und Bau (scripts/paketieren.sh): dist/Notizbuch-vX.Y.Z-arm64.zip + .sha256
#   3. Release vX.Y.Z anlegen, falls es fehlt (Text aus CHANGELOG.md), sonst die Dateien ersetzen
#      (gh release upload --clobber); danach als „Latest“ markieren
# Genau diese beiden Dateien sucht die Update-Funktion der App („Update X.Y.Z“ beim Start).
# Mit NUR_BAUEN=1 wird gebaut und gepackt, aber nichts veröffentlicht.
set -e
cd "$(dirname "$0")/.."
command -v gh >/dev/null || { echo "GitHub-CLI fehlt: brew install gh && gh auth login"; exit 1; }
if [ "${NUR_BAUEN:-0}" != "1" ]; then gh auth status >/dev/null 2>&1 || { echo "Nicht angemeldet: gh auth login"; exit 1; }; fi
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "Es liegen nicht eingecheckte Änderungen im Ordner (git status)."; exit 1; }
git switch main
git pull --ff-only
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
TAG="v$VERSION"
sh scripts/paketieren.sh
ZIP="dist/Notizbuch-$TAG-arm64.zip"
[ -f "$ZIP" ] && [ -f "$ZIP.sha256" ] || { echo "Paket fehlt: $ZIP"; exit 1; }
if [ "${NUR_BAUEN:-0}" = "1" ]; then echo "Gebaut, nicht veröffentlicht: $ZIP"; exit 0; fi
# Text des Release: der Abschnitt dieser Version aus CHANGELOG.md
NOTES=$(mktemp)
awk -v v="## [$VERSION]" 'index($0,v)==1{on=1;next} on&&/^## \[/{exit} on' CHANGELOG.md | sed 's/^### /## /' > "$NOTES"
[ -s "$NOTES" ] || echo "Siehe CHANGELOG.md" > "$NOTES"
if gh release view "$TAG" >/dev/null 2>&1; then
  gh release upload "$TAG" "$ZIP" "$ZIP.sha256" --clobber
  gh release edit "$TAG" --notes-file "$NOTES" --latest
else
  # Legt ein anderes Skript (Linux, Windows) den Release gleichzeitig an, wird nur angehängt.
  gh release create "$TAG" "$ZIP" "$ZIP.sha256" --target main --title "Notizbuch $VERSION" --notes-file "$NOTES" --latest \
    || { gh release upload "$TAG" "$ZIP" "$ZIP.sha256" --clobber && gh release edit "$TAG" --notes-file "$NOTES" --latest; }
fi
rm -f "$NOTES"
echo "Fertig: $(gh release view "$TAG" --json url -q .url)"
echo "Neueste Version laut GitHub: $(gh release list --limit 20 --json tagName,isLatest -q '.[]|select(.isLatest)|.tagName')"
