#!/bin/sh
# Baut Notizbuch am Mac und packt es für ein GitHub-Release (nichts wird veröffentlicht):
#   Notizbuch-vX.Y.Z-arm64.zip und Prüfsumme in dist/. Aufruf: sh scripts/paketieren.sh
# Danach von Hand:  git tag vX.Y.Z && git push origin vX.Y.Z
#                   gh release create vX.Y.Z dist/Notizbuch-vX.Y.Z-arm64.zip* --title "Notizbuch X.Y.Z" --notes-file docs/RELEASE-NOTES-ENTWURF.md --draft
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
grep -q "## \[$VERSION\]" CHANGELOG.md || { echo "CHANGELOG.md hat keinen Abschnitt für $VERSION (Cargo.toml erhöht? Abschnitt „Unveröffentlicht“ umbenennen?)"; exit 1; }
cargo test --locked --release --target aarch64-apple-darwin
sh scripts/build-mac.sh
codesign --verify Notizbuch.app
mkdir -p dist
ZIP="dist/Notizbuch-v$VERSION-arm64.zip"
rm -f "$ZIP" "$ZIP.sha256"
ditto -c -k --keepParent Notizbuch.app "$ZIP"
( cd dist && shasum -a 256 "$(basename "$ZIP")" > "$(basename "$ZIP").sha256" )
echo "Fertig: $ZIP"; cat "$ZIP.sha256"
