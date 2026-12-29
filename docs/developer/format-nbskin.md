# Skin files (`.nbskin`)

Source: `src/skin.rs` (`Skin`, `Metrics`, `Layout`, `COLOR_NAMES`), `src/skinui.rs` (import and export dialogs).

| | |
|---|---|
| Extension | `.nbskin` (the file dialogs also accept `.json`) |
| Content | One JSON object, pretty-printed on export |
| Encoding | UTF-8; a leading BOM is accepted |
| Version field | **None.** Every field has a default, so newer and older files stay readable |
| Storage in the app | Imported skins are copied into the library settings (`Settings.custom_skins` in `index.json`); the file itself is not kept |

## Fields

| Field | Type | Default | Meaning |
|---|---|---|---|
| `id` | string | derived | Identifier: ASCII letters, digits, `-`, `_`. If missing or invalid, it is generated from `name`. On import it is made unique (`name-2`, …); it never replaces a built-in skin |
| `name` | string | – | **Required in practice**: a skin with an empty name is rejected ("The skin has no name") |
| `layout` | `"standard"` or `"klassisch"` | `"standard"` | `standard`: floating sidebar and toolbar with tabs. `klassisch`: tab row above the ribbon, icon rail on the left, section and page columns side by side |
| `body_font` | string | `""` | Font for note text: empty is Inter, `"carlito"` is Carlito (OFL, metrically compatible with Calibri). Any other value is reset to empty |
| `metrics` | object | see below | Sizes in points; factors where noted |
| `light` | object | `{}` | Colour overrides in light mode: colour name → `#rrggbb` or `#rrggbbaa` |
| `dark` | object | `{}` | Colour overrides in dark mode |

Light/dark mode stays a separate user setting and works in every skin. A missing colour falls back to the default skin's colour.

## `metrics`

All fields are optional; values outside the range are clamped, non-finite numbers fall back to the default.

| Field | Default | Range | Meaning |
|---|---|---|---|
| `radius_control` | 7 | 0 – 20 | Corner radius of buttons and fields |
| `radius_window` | 14 | 0 – 28 | Corner radius of windows and dialogs |
| `radius_panel` | 16 | 0 – 28 | Corner radius of large surfaces (sidebar, ribbon) |
| `hairline` | 1 | 0.5 – 3 | Width of fine lines and borders |
| `spacing` | 1 | 0.6 – 1.6 | Factor on spacing between elements |
| `font_scale` | 1 | 0.8 – 1.4 | Factor on the interface font size |
| `row_height` | 28 | 20 – 44 | Height of a list row |

## Colour names

31 names are valid (`COLOR_NAMES`, the fields of `mac::Pal`). Unknown names and unparsable values are silently dropped when the file is read, so files from newer versions do not fail.

| Group | Names |
|---|---|
| Accent | `accent`, `on_accent`, `action`, `destructive` |
| Surfaces | `window`, `page`, `page_text`, `popover`, `group`, `field`, `titlebar`, `ribbon`, `rail`, `sections`, `pages`, `sections_sel`, `pages_sel` |
| Sidebar and glass | `sidebar`, `glass_border` |
| Text | `label`, `secondary`, `tertiary` |
| Lines and states | `separator`, `hover`, `press`, `selection`, `shadow` |
| Controls | `control`, `control_border`, `thumb`, `track_off` |

### Colour value syntax

- `#rrggbb` – opaque, e.g. `#7c4ddb`.
- `#rrggbbaa` – with alpha, e.g. `#00000040`. Alpha is applied as premultiplied when drawing.
- Exactly 6 or 8 hexadecimal digits after `#`; no short form (`#fff`), no names, no `rgb()`. Upper or lower case.

## Example

```json
{
  "id": "forest",
  "name": "Forest",
  "layout": "standard",
  "body_font": "carlito",
  "metrics": {
    "radius_control": 5,
    "radius_window": 10,
    "radius_panel": 10,
    "hairline": 1,
    "spacing": 1.1,
    "font_scale": 1.0,
    "row_height": 30
  },
  "light": {
    "accent": "#2f7d4f",
    "window": "#eef3ee",
    "page": "#fbfdfb",
    "selection": "#2f7d4f33"
  },
  "dark": {
    "accent": "#6fcf97",
    "window": "#16201a",
    "page": "#1d2a22"
  }
}
```

## Use it

1. Save the JSON as `forest.nbskin`.
2. In Notizbuch open **Settings › Skins › Import**; the skin becomes active at once.
3. Edit, duplicate or delete it in the same tab. **Export** writes `<id>.nbskin`.

Built-in skins (`standard`, `klassisch`, `papier`, `mitternacht`, `kontrast`) cannot be deleted or overwritten; a custom skin with one of their ids is ignored.

## Notes for tool authors

- Always write full objects for `metrics` if you want a predictable result; partial objects work (missing fields use defaults) but are normalised on the next export.
- Do not rely on the order of keys; the app writes colours sorted by name.
- There is no schema version. If a future change needs one it will add a field; readers should ignore unknown top-level fields as the app does.
