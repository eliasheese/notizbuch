#!/bin/sh
# Schreibt den Fortschritt (erledigte von allen Issues) in die README. Braucht `gh` mit Zugriff auf das Repo.
# Issues, die als „not planned“ oder Duplikat geschlossen wurden, zählen nicht mit.
set -eu
cd "$(dirname "$0")/.."
list=$(gh api --paginate 'repos/{owner}/{repo}/issues?state=all&per_page=100' \
  --jq '.[] | select(.pull_request | not) | if .state == "open" then "offen" elif (.state_reason // "completed") == "completed" then "fertig" else empty end')
done_=$(printf '%s\n' "$list" | grep -c '^fertig$' || true)
open=$(printf '%s\n' "$list" | grep -c '^offen$' || true)
total=$((done_ + open))
[ "$total" -gt 0 ] || { echo "Keine Issues gefunden" >&2; exit 1; }
percent=$((done_ * 100 / total))
bar=$(awk -v f=$((done_ * 30 / total)) 'BEGIN { for (i = 0; i < 30; i++) printf (i < f ? "█" : "░") }')
block="**Fortschritt:** $done_ von $total Aufgaben erledigt ($percent %)

\`$bar\`"
BLOCK="$block" awk '
  /<!-- fortschritt -->/ { print; print ENVIRON["BLOCK"]; skip = 1; next }
  /<!-- \/fortschritt -->/ { skip = 0 }
  !skip
' README.md > README.tmp
mv README.tmp README.md
