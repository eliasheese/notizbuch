#!/bin/sh
# Hält den Fortschrittsbalken in der README und die durchgestrichenen Aufgaben in AUFGABEN.md aktuell.
# Läuft lokal (früher als GitHub-Workflow „Fortschritt“) und wird von der Kurzform fürs Ausliefern vor dem Commit aufgerufen.
# Braucht `gh` mit Zugriff auf das Repo. Aufruf:  sh scripts/fortschritt.sh
set -e
cd "$(dirname "$0")/.."
sh scripts/progress.sh
gh api --paginate 'repos/{owner}/{repo}/issues?state=all&per_page=100' \
  --jq '.[] | select(.pull_request | not) | {number, state, reason: .state_reason}' | python3 scripts/aufgaben.py
