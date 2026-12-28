#!/bin/sh
# Baut Notizbuch für Linux, testet, packt und hängt das Paket an den Release der Version aus Cargo.toml.
# Aufruf im Repo-Ordner (einmal vorher: gh auth login; Rust und die Entwicklungspakete für Fenster/Grafik müssen da sein):
#   sh scripts/release-linux.sh
# Was passiert:
#   1. main holen, Version aus Cargo.toml lesen
#   2. cargo test (ohne die CommonCrypto-Tests, falls sie hier nicht laufen: TESTS=0 überspringt alle) und Bau:
#      dist/Notizbuch-vX.Y.Z-linux-x64.tar.gz + .sha256 (scripts/build-linux.sh)
#   3. Existiert der Release noch nicht, wird er angelegt (Text aus CHANGELOG.md, „Latest“ bleibt dem Mac-Skript
#      überlassen); sonst werden die Dateien ersetzt (--clobber). Reihenfolge der drei Skripte ist egal.
# Mit NUR_BAUEN=1 wird gebaut und gepackt, aber nichts veröffentlicht.
set -e
cd "$(dirname "$0")/.."
command -v gh >/dev/null || { echo "GitHub-CLI fehlt: https://cli.github.com und gh auth login"; exit 1; }
if [ "${NUR_BAUEN:-0}" != "1" ]; then gh auth status >/dev/null 2>&1 || { echo "Nicht angemeldet: gh auth login"; exit 1; }; fi
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "Es liegen nicht eingecheckte Änderungen im Ordner (git status)."; exit 1; }
git switch main
git pull --ff-only
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
TAG="v$VERSION"
if [ "${TESTS:-1}" != "0" ]; then cargo test --locked --release -- --skip seals_and_opens --skip protected_sections; fi
sh scripts/build-linux.sh
PKG="dist/Notizbuch-$TAG-linux-x64.tar.gz"
[ -f "$PKG" ] && [ -f "$PKG.sha256" ] || { echo "Paket fehlt: $PKG"; exit 1; }
if [ "${NUR_BAUEN:-0}" = "1" ]; then echo "Gebaut, nicht veröffentlicht: $PKG"; exit 0; fi
NOTES=$(mktemp)
awk -v v="## [$VERSION]" 'index($0,v)==1{on=1;next} on&&/^## \[/{exit} on' CHANGELOG.md | sed 's/^### /## /' > "$NOTES"
[ -s "$NOTES" ] || echo "Siehe CHANGELOG.md" > "$NOTES"
if gh release view "$TAG" >/dev/null 2>&1; then
  gh release upload "$TAG" "$PKG" "$PKG.sha256" --clobber
else
  gh release create "$TAG" "$PKG" "$PKG.sha256" --target main --title "Notizbuch $VERSION" --notes-file "$NOTES" --latest=false \
    || gh release upload "$TAG" "$PKG" "$PKG.sha256" --clobber
fi
rm -f "$NOTES"
echo "Fertig: $(gh release view "$TAG" --json url -q .url)"
echo "Neueste Version laut GitHub: $(gh release list --limit 20 --json tagName,isLatest -q '.[]|select(.isLatest)|.tagName')"
