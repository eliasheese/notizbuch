#!/bin/sh
# Baut Notizbuch für Linux (siehe docs/LINUX.md) und packt es nach dist/:
#   Notizbuch-vX.Y.Z-linux-x64.tar.gz und Prüfsumme. Ohne Bau (Programm liegt schon in target/release):
#   sh scripts/build-linux.sh --ohne-bau
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[ "$1" = "--ohne-bau" ] || cargo build --locked --release
NAME="Notizbuch-v$VERSION-linux-x64"
rm -rf "dist/$NAME" "dist/$NAME.tar.gz" "dist/$NAME.tar.gz.sha256"
mkdir -p "dist/$NAME"
cp target/release/notizbuch "dist/$NAME/"
cp assets/icon.png "dist/$NAME/notizbuch.png"
cp LICENSE LIZENZEN.txt NOTICE THIRD-PARTY-LICENSES.md README.md "dist/$NAME/"
cp assets/fonts/OFL-Inter.txt "dist/$NAME/"
cat > "dist/$NAME/notizbuch.desktop" <<'D'
[Desktop Entry]
Type=Application
Name=Notizbuch
Comment=Notizen mit Notizbüchern, Abschnitten und Seiten
Exec=notizbuch %f
Icon=notizbuch
Categories=Office;
MimeType=application/x-notizbuch-book;
StartupWMClass=notizbuch
Terminal=false
D
cat > "dist/$NAME/notizbuch-book.xml" <<'X'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-notizbuch-book">
    <comment>Notizbuch-Datei</comment>
    <comment xml:lang="en">Notizbuch notebook file</comment>
    <glob pattern="*.nbbook"/>
  </mime-type>
</mime-info>
X
cat > "dist/$NAME/installieren.sh" <<'I'
#!/bin/sh
# Legt Programm, Symbol und Menüeintrag im Benutzerordner an (kein root nötig): sh installieren.sh
set -e
cd "$(dirname "$0")"
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/512x512/apps"
cp notizbuch "$HOME/.local/bin/"
cp notizbuch.png "$HOME/.local/share/icons/hicolor/512x512/apps/notizbuch.png"
sed "s|^Exec=.*|Exec=$HOME/.local/bin/notizbuch %f|" notizbuch.desktop > "$HOME/.local/share/applications/notizbuch.desktop"
# Dateityp .nbbook (Notizbuch-Datei): Doppelklick öffnet Notizbuch. Fehlt ein Werkzeug, geht der Rest trotzdem.
mkdir -p "$HOME/.local/share/mime/packages"
cp notizbuch-book.xml "$HOME/.local/share/mime/packages/"
update-mime-database "$HOME/.local/share/mime" 2>/dev/null || true
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
echo "Fertig. Notizbuch steht jetzt im Anwendungsmenü; die Notizen liegen in ~/.local/share/Notizbuch."
I
chmod +x "dist/$NAME/installieren.sh" "dist/$NAME/notizbuch"
tar -C dist -czf "dist/$NAME.tar.gz" "$NAME"
( cd dist && sha256sum "$NAME.tar.gz" > "$NAME.tar.gz.sha256" )
echo "Fertig: dist/$NAME.tar.gz"
cat "dist/$NAME.tar.gz.sha256"
