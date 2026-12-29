# Plugin manifest (`plugin.json`)

Source: `src/plugins.rs` (`Plugin`, `PluginCmd`, `load`, `run`). Guide: [Plugin development](plugin-development.md).

| | |
|---|---|
| Location | `<data folder>/plugins/<folder>/plugin.json` (exactly one level below `plugins`) |
| Encoding | UTF-8; a leading BOM is accepted |
| Version field | **None.** The format is additive: unknown fields are ignored, missing optional fields use defaults |
| Parser | `serde_json` into `Plugin`; any parse error skips the plugin without a message |

## Top-level object

| Field | Type | Required | Meaning |
|---|---|---|---|
| `name` | string | yes | Name shown in the menu. Also the key for the "trusted" decision and the value of `NOTIZBUCH_PLUGIN` |
| `beschreibung` | string | no (default `""`) | Short description |
| `befehle` | array of command | no (default `[]`) | The commands. A plugin without valid commands has no menu entry |

## Command object

| Field | Type | Required | Values and meaning |
|---|---|---|---|
| `titel` | string | yes | Menu title. Commands whose title is empty or whitespace are dropped |
| `start` | string | yes | Path of the program, relative to the plugin folder. Dropped if it contains `..` or is an absolute path |
| `eingabe` | string | no, default `"seite"` | `seite`, `auswahl` or `keine`. Any other value behaves like `seite` |
| `ausgabe` | string | no, default `"status"` | `status`, `einfuegen` or `zwischenablage`. Any other value behaves like `status` |

## Process contract

| Aspect | Behaviour |
|---|---|
| Start | `Command::new(<folder>/<start>)`, no shell, no arguments |
| Working directory | The plugin folder |
| Environment | Inherited, plus `NOTIZBUCH_PLUGIN=<name>` |
| stdin | The input text as UTF-8, then closed |
| stdout | Read as UTF-8 (invalid bytes replaced), at most 1,000,000 bytes |
| stderr | Discarded |
| Exit code | Ignored |
| Time limit | 15 seconds, then the process is killed |

## Complete example

```json
{
  "name": "Statistics",
  "beschreibung": "Counts words and names the most frequent one",
  "version": "1.2.0",
  "befehle": [
    { "titel": "Analyse page",      "start": "stats.py",       "eingabe": "seite",   "ausgabe": "status" },
    { "titel": "Analyse selection", "start": "bin/stats.py",   "eingabe": "auswahl", "ausgabe": "zwischenablage" },
    { "titel": "Insert date",       "start": "date.sh",        "eingabe": "keine",   "ausgabe": "einfuegen" }
  ]
}
```

`"version"` is not read by Notizbuch (unknown fields are ignored); it is a convention for your own tracking.

## Compatibility notes for tool authors

- Treat the field names as fixed. They are German identifiers by design, and the app keeps them.
- Because there is no version field, any future incompatible change would have to use new field names.
- The loader sorts plugins by `name` (case-insensitive). Two plugins with the same name share one trust decision.
