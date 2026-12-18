#!/usr/bin/env python3
"""Hält AUFGABEN.md aufgeräumt: oben nur offene Aufgaben (in ihren Abschnitten), erledigte durchgestrichen
(~~Text~~) unter einer Trennlinie im Abschnitt „Erledigt“ am Dateiende, als „not planned“ geschlossene entfallen.
Läuft beliebig oft hintereinander mit gleichem Ergebnis. Liest die Issues von stdin als JSON-Zeilen
{"number", "state", "reason"}."""
import json, re, sys

MARK = "---\n\n## Erledigt"
status = {}
for line in sys.stdin:
    if line.strip():
        i = json.loads(line)
        status[i["number"]] = (i["state"], i.get("reason") or "completed")

text = open("AUFGABEN.md", encoding="utf-8").read().rstrip("\n")
cut = text.find(MARK)
if cut >= 0:
    old_done, text = text[cut + len(MARK):], text[:cut]
else:
    old_done = ""
rx = re.compile(r"^(- \*\*(\d+)\*\* · (?:[SML] (?:⭐ )?· )?)(.*)$")

done = {}
out, had_tasks, count = [], set(), {}
section = None
for line in text.split("\n") + ["§"] + old_done.split("\n"):
    if line == "§":
        section = None
        continue
    if line.startswith("## ") and line != "## Erledigt":
        section = len(out)
    m = rx.match(line)
    if not m:
        if line.strip() or (out and out[-1].strip()):
            if not line.startswith("## Erledigt"):
                out.append(line)
        continue
    head, num, body = m.group(1), int(m.group(2)), m.group(3)
    state, reason = status.get(num, ("open", ""))
    plain = body[2:-2] if body.startswith("~~") and body.endswith("~~") else body
    if section is not None:
        had_tasks.add(section)
    if state == "closed" and reason == "not_planned":
        continue
    if state == "closed":
        done[num] = head + "~~" + plain + "~~"
    else:
        out.append(head + plain)
        if section is not None:
            count[section] = count.get(section, 0) + 1

# Abschnitte, die nur noch erledigte Aufgaben hatten, samt Zwischenüberschriften wie „Kurzfristig:“ entfernen.
res, i = [], 0
starts = [k for k, l in enumerate(out) if l.startswith("## ")] + [len(out)]
for a, b in zip(starts, starts[1:]):
    if a in had_tasks and not count.get(a):
        continue
    block = out[a:b]
    block = [l for k, l in enumerate(block) if not (re.match(r"^\w+:$", l) and not any(rx.match(x) for x in block[k + 1:k + 4]))]
    res.extend(block)
head = out[:starts[0]]
body = "\n".join(head + res)
body = re.sub(r"\n{3,}", "\n\n", body).rstrip("\n")
doneblock = "\n".join(done[k] for k in sorted(done))
open("AUFGABEN.md", "w", encoding="utf-8").write(body + "\n\n" + MARK + "\n\n" + doneblock + "\n")
