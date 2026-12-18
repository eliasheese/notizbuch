#!/bin/sh
# Baut Notizbuch für Linux (Entwicklungsstand, siehe docs/LINUX.md) und packt es nach dist/.
set -e
cd "$(dirname "$0")/.."
cargo build --release
mkdir -p dist/notizbuch-linux
cp target/release/notizbuch dist/notizbuch-linux/
cat > dist/notizbuch-linux/notizbuch.desktop <<'D'
[Desktop Entry]
Type=Application
Name=Notizbuch
Comment=Notizen wie in OneNote
Exec=notizbuch
Categories=Office;
Terminal=false
D
tar -C dist -czf dist/notizbuch-linux.tar.gz notizbuch-linux
echo "Fertig: dist/notizbuch-linux.tar.gz"
