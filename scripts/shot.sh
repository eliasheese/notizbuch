#!/bin/sh
# Bildschirmfoto der App ohne sie in den Vordergrund zu holen. Liest nur, speichert keine Notizen.
#   sh scripts/shot.sh bild.png [--library datei.json] [--light|--dark] [--page TITEL] [--do "schritt|schritt"]
# Vorher bauen:  cargo build --release
# Schritte: move:x,y  click:x,y  right:x,y  down:x,y  up:x,y  text:abc  paste:abc  copy  key:cmd+Enter
#           do:prefs  do:graph  do:pdf  do:insert-pdf=PFAD  do:protect=KENNWORT  do:lock
set -e
[ -n "$1" ] || { sed -n '2,6p' "$0"; exit 1; }
out=$1; shift
rm -f "$out"
"$(dirname "$0")/../target/release/notizbuch" --screenshot "$out" "$@" &
p=$!
i=0
while kill -0 $p 2>/dev/null && [ $i -lt 40 ]; do sleep 1; i=$((i+1)); done
if kill $p 2>/dev/null; then echo "Abgebrochen nach 40 s"; exit 1; fi
ls "$out"
