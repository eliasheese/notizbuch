# Plugin development

A Notizbuch plugin is a folder with a `plugin.json` manifest and one or more programs or scripts. Notizbuch starts the
program, writes text to its standard input and reads the answer from standard output. Plugins can be written in any language
that can read stdin and write stdout: shell, Python, Node, a compiled binary.

Source: `src/plugins.rs`. The manifest reference is in [Plugin manifest](format-plugin.md).

## How a plugin runs

1. At start, and whenever you choose **Plugins › Reload Plugins**, Notizbuch reads every `plugins/<folder>/plugin.json` in the data folder.
2. Commands appear under **Plugins**: a plugin with one command is a single item named `<plugin> – <command>`; a plugin with several commands gets a submenu named after the plugin. A plugin without a valid command has no entry.
3. Before the first run of a plugin Notizbuch asks whether you trust it. The answer is remembered per plugin **name**
   (`Settings.trusted_plugins`).
4. On a click the program `start` is executed directly (no shell), with the plugin folder as working directory.
   The input text is written to stdin as UTF-8, stdout is read as UTF-8 (at most 1 MB). The process is killed after 15 seconds.
5. The output is shown in the status bar (prefixed with the plugin name), inserted as a new note, or copied to the clipboard, depending on `ausgabe`.

Exit code and stderr are ignored. The environment variable `NOTIZBUCH_PLUGIN` holds the plugin name.

## Where plugins live

| System | Plugins folder |
|---|---|
| macOS | `~/Library/Application Support/Notizbuch/plugins` |
| Linux | `~/.local/share/Notizbuch/plugins` (or below `$XDG_DATA_HOME`) |
| Windows | `%APPDATA%\Notizbuch\plugins` |

Use **Plugins › Open Plugins Folder** in the app to find it. Each plugin is a direct subfolder:

```
plugins/
  wordcount/
    plugin.json
    count.sh
```

## Your first plugin

`plugins/wordcount/plugin.json`:

```json
{
  "name": "Word count",
  "beschreibung": "Counts the words of the current page",
  "befehle": [
    { "titel": "Count words", "start": "count.sh", "eingabe": "seite", "ausgabe": "status" }
  ]
}
```

`plugins/wordcount/count.sh`:

```sh
#!/bin/sh
echo "$(wc -w) words"
```

Make the script executable (`chmod +x count.sh`), choose **Plugins › Reload Plugins**, then run **Count words**.

## Input modes (`eingabe`)

| Value | What the program receives on stdin |
|---|---|
| `seite` (default) | The page title, an empty line, then the plain text of every note on the page, separated by empty lines |
| `auswahl` | The text of the selected note, otherwise the paragraph that has the cursor; empty if neither exists |
| `keine` | Nothing: stdin receives an empty text |

## Output modes (`ausgabe`)

| Value | What Notizbuch does with stdout |
|---|---|
| `status` (default) | Shows `<plugin>: <first line>` in the status bar; empty output shows "done" |
| `einfuegen` | Inserts the whole output (trailing whitespace trimmed) as a new note on the current page; empty output inserts nothing |
| `zwischenablage` | Copies the output (trailing whitespace trimmed) to the clipboard |

## A Python example

`plugins/stats/plugin.json`:

```json
{
  "name": "Statistics",
  "beschreibung": "Counts words and names the most frequent one",
  "befehle": [
    { "titel": "Analyse page", "start": "stats.py", "eingabe": "seite", "ausgabe": "status" },
    { "titel": "Analyse selection", "start": "stats.py", "eingabe": "auswahl", "ausgabe": "zwischenablage" }
  ]
}
```

`plugins/stats/stats.py` (executable):

```python
#!/usr/bin/env python3
import re
import sys
from collections import Counter

# Always read and write UTF-8 (Windows often defaults to cp1252)
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")

words = re.findall(r"\w+", sys.stdin.read().lower())
if not words:
    print("No words")
else:
    word, n = Counter(words).most_common(1)[0]
    print(f"{len(words)} words, most frequent: {word} ({n}x)")
```

## Rules the loader enforces

- `plugin.json` must be valid JSON with a `name`. A broken manifest is skipped silently.
- A command needs a non-empty `titel` and a `start` path. A command whose `start` contains `..` or is an absolute path is dropped.
- `start` is resolved inside the plugin folder and must be a file; otherwise the run fails with "… missing in the plugin folder".
- Unknown fields are ignored, so you can add your own metadata such as `"version"` or `"author"`.
- Plugins are listed sorted by name, case-insensitively.

## Platform notes

- **macOS and Linux:** the file needs the executable bit and, for scripts, a shebang line (`#!/bin/sh`, `#!/usr/bin/env python3`).
  Save scripts with Unix line endings, or the interpreter lookup fails.
- **Windows:** `.exe`, `.bat` and `.cmd` can be started directly. Start other scripts through a `.bat` wrapper (see below). Plugins on Windows have had little testing.

```bat
@echo off
python "%~dp0stats.py"
```

## Testing and debugging

Run the program in a terminal exactly as Notizbuch would:

```sh
cd plugins/wordcount
printf 'Title\n\nSome text' | NOTIZBUCH_PLUGIN="Word count" ./count.sh
python3 -m json.tool plugin.json    # validates the manifest
```

stderr is discarded by Notizbuch, so write diagnostics to a log file while developing.

| Symptom | Cause |
|---|---|
| Plugin missing from the menu | Invalid `plugin.json`, wrong folder depth, or no command with a title; reload the plugins |
| "Permission denied" | Missing executable bit |
| "No such file or directory" although the file exists | Missing interpreter, or CRLF line endings in the shebang line |
| "Exec format error" | No shebang line, or a binary for another system |
| "… longer than 15 seconds" | The program was killed after the time limit |
| Broken umlauts | Input or output not handled as UTF-8 |
| No trust prompt any more | Trust is stored per plugin name; a changed script under the same name is not asked again |

## Distributing a plugin

- Share the whole folder as a ZIP (`zip -r stats.zip stats`) or a Git repository. Receivers drop it into their plugins folder.
- The executable bit is lost by many download paths: document `chmod +x`.
- Ship a short README (purpose, required programs, supported systems), a licence file and a version.
- Do not hard-code paths, ship credentials, or use the network without telling users.
- There is no central plugin directory. Notizbuch asks before the first run but does not inspect the code.

## Security model

A plugin is an ordinary program and runs with the rights of the user. For protected (encrypted) sections a plugin receives the
decrypted text of the open page as soon as the section is unlocked and the plugin is run. Only run plugins you trust, and read
plugins you download before starting them.
