#!/bin/sh
# Holt den Stand von main, testet und baut Notizbuch auf diesem Mac und legt die App nach /Applications.
# Braucht weder GitHub Actions noch Release-Download, also auch kein Minutenkontingent.
# Voraussetzung: Rust (https://rustup.rs). Aufruf:  sh scripts/lokal-aktualisieren.sh
# Mit TESTS=0 werden die Tests übersprungen (schneller).
set -e
cd "$(dirname "$0")/.."
if pgrep -x Notizbuch >/dev/null 2>&1; then
  echo "Notizbuch läuft noch. Bitte zuerst beenden (⌘Q), dann noch einmal."
  exit 1
fi
ZIEL="${ZIEL:-/Applications}"
git pull --ff-only || echo "Hinweis: „git pull“ ging nicht; es wird der Stand im Ordner gebaut."
rustup target add aarch64-apple-darwin >/dev/null 2>&1 || true
if [ "${TESTS:-1}" != "0" ]; then
  cargo test --locked --release --target aarch64-apple-darwin
fi
sh scripts/build-mac.sh
codesign --verify Notizbuch.app
if [ -d "$ZIEL/Notizbuch.app" ]; then mv "$ZIEL/Notizbuch.app" "$(mktemp -d)/alt.app"; fi
mv Notizbuch.app "$ZIEL/Notizbuch.app"
xattr -dr com.apple.quarantine "$ZIEL/Notizbuch.app" 2>/dev/null || true
echo "Fertig: $ZIEL/Notizbuch.app"
open "$ZIEL/Notizbuch.app"
