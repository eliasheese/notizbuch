#!/usr/bin/env python3
"""Streicht in AUFGABEN.md erledigte Aufgaben durch (~~Text~~) und entfernt die als „not planned“ geschlossenen.
Liest die Issues von stdin als JSON-Zeilen {"number", "state", "reason"}."""
import json, re, sys

status = {}
for line in sys.stdin:
    if line.strip():
        i = json.loads(line)
        status[i["number"]] = (i["state"], i.get("reason") or "completed")

out = []
for line in open("AUFGABEN.md", encoding="utf-8").read().split("\n"):
    m = re.match(r"^(- \*\*(\d+)\*\* · (?:[SML] (?:⭐ )?· )?)(.*)$", line)
    if not m:
        out.append(line)
        continue
    head, num, text = m.group(1), int(m.group(2)), m.group(3)
    state, reason = status.get(num, ("open", ""))
    struck = text.startswith("~~") and text.endswith("~~")
    plain = text[2:-2] if struck else text
    if state == "closed" and reason == "not_planned":
        continue
    if state == "closed":
        out.append(head + "~~" + plain + "~~")
    else:
        out.append(head + plain)
open("AUFGABEN.md", "w", encoding="utf-8").write("\n".join(out))
