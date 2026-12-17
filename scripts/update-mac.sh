#!/bin/sh
# Holt den neuesten Stand von Notizbuch von GitHub und legt ihn nach /Applications.
# Voraussetzung: gh (brew install gh) und einmal „gh auth login“. Aufruf:  sh scripts/update-mac.sh
set -e
command -v gh >/dev/null 2>&1 || { echo "gh fehlt: brew install gh && gh auth login"; exit 1; }
if pgrep -x Notizbuch >/dev/null 2>&1; then
  echo "Notizbuch läuft noch. Bitte zuerst beenden (⌘Q), dann noch einmal."
  exit 1
fi
ZIEL="${ZIEL:-/Applications}"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
gh release download latest --repo eliasheese/notizbuch --pattern 'Notizbuch-arm64.zip' --dir "$TMP"
ditto -x -k "$TMP/Notizbuch-arm64.zip" "$TMP/neu"
test -d "$TMP/neu/Notizbuch.app"
# Die alte App erst weglegen, damit bei einem Fehler nichts fehlt.
if [ -d "$ZIEL/Notizbuch.app" ]; then mv "$ZIEL/Notizbuch.app" "$TMP/alt.app"; fi
if ! mv "$TMP/neu/Notizbuch.app" "$ZIEL/Notizbuch.app"; then
  [ -d "$TMP/alt.app" ] && mv "$TMP/alt.app" "$ZIEL/Notizbuch.app"
  exit 1
fi
xattr -dr com.apple.quarantine "$ZIEL/Notizbuch.app" 2>/dev/null || true
echo "Neuer Stand liegt in $ZIEL/Notizbuch.app"
open "$ZIEL/Notizbuch.app"
