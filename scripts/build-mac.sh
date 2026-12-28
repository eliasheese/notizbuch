#!/bin/sh
# Baut Notizbuch auf einem Mac (Apple Silicon) und packt es als Notizbuch.app.
# Voraussetzung: Rust (https://rustup.rs). Aufruf:  sh scripts/build-mac.sh
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rustup target add aarch64-apple-darwin >/dev/null 2>&1 || true
cargo build --release --target aarch64-apple-darwin

APP="Notizbuch.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/aarch64-apple-darwin/release/notizbuch "$APP/Contents/MacOS/Notizbuch"
cp LIZENZEN.txt NOTICE THIRD-PARTY-LICENSES.md assets/AppIcon.icns assets/Credits.rtf "$APP/Contents/Resources/"
cp assets/fonts/OFL-Inter.txt "$APP/Contents/Resources/OFL-Inter.txt"
chmod +x "$APP/Contents/MacOS/Notizbuch"
cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Notizbuch</string>
  <key>CFBundleDisplayName</key><string>Notizbuch</string>
  <key>CFBundleIdentifier</key><string>de.notizbuch.app</string>
  <key>CFBundleExecutable</key><string>Notizbuch</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleDevelopmentRegion</key><string>de</string>
  <key>NSMicrophoneUsageDescription</key><string>Notizbuch nimmt Ton auf, wenn du „Tonaufnahme“ startest.</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleURLTypes</key>
  <array><dict>
    <key>CFBundleURLName</key><string>Notizbuch-Link</string>
    <key>CFBundleURLSchemes</key><array><string>notizbuch</string></array>
  </dict></array>
  <key>UTExportedTypeDeclarations</key>
  <array><dict>
    <key>UTTypeIdentifier</key><string>de.notizbuch.book</string>
    <key>UTTypeDescription</key><string>Notizbuch-Datei</string>
    <key>UTTypeConformsTo</key><array><string>public.data</string><string>public.archive</string></array>
    <key>UTTypeTagSpecification</key>
    <dict><key>public.filename-extension</key><array><string>nbbook</string></array></dict>
  </dict></array>
  <key>CFBundleDocumentTypes</key>
  <array><dict>
    <key>CFBundleTypeName</key><string>Notizbuch-Datei</string>
    <key>CFBundleTypeRole</key><string>Editor</string>
    <key>LSHandlerRank</key><string>Owner</string>
    <key>LSItemContentTypes</key><array><string>de.notizbuch.book</string></array>
  </dict><dict>
    <key>CFBundleTypeName</key><string>Bild, PDF oder Datei zum Einfügen</string>
    <key>CFBundleTypeRole</key><string>Viewer</string>
    <key>LSHandlerRank</key><string>Alternate</string>
    <key>LSItemContentTypes</key>
    <array><string>public.image</string><string>com.adobe.pdf</string><string>public.plain-text</string><string>public.audio</string><string>public.movie</string></array>
  </dict></array>
</dict>
</plist>
EOF
# Ohne Entwickler-Konto: ad-hoc signieren, damit Apple Silicon die App startet.
codesign --force --deep --sign - "$APP" 2>/dev/null || true
echo "Fertig: $(pwd)/$APP  (Rechtsklick > Öffnen beim ersten Start)"
