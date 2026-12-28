# Mechanics sheet

Design values of Notizbuch (sizes, colours, pen widths, navigation) and how the app uses them. They are Notizbuch's own design choices.
"estimated" means the value is a design guess, not a fixed rule.

## Structure
- Library → notebooks → sections → pages (subpages up to level 2) → free-floating note containers.
- Page list can sit left or right.
- Quick notes section.
- Rule lines / grid per page.
- Note container frames shown on hover or always (option).
- Page colour and recycle bin.

## Text
| Value | Number | Source |
|---|---|---|
| Normal paragraph font | Calibri 11 pt, automatic colour |
| Citation style | Calibri 9 pt, #595959 |
| Newer default font switch | Calibri → Aptos (feature gate) |
| Page title font | Calibri Light, 20 pt (size estimated) |
| UI font | Segoe UI 12, weight 400 |
| Heading 1–6 sizes/colours | 16/14/12/12i/11b/11bi pt, blue tones | estimated |
| Quote / Code | 11 pt italic #595959 / Consolas 11 pt | estimated |
| Indent step | 22 px per level | estimated |
| New container width | 480 px | estimated |

## Colours
- 16 notebook/section colours:
  #8AA8E4 #FFD869 #B7C997 #EE9597 #B49EDE #91BAAE #F6B078 #D5A4BB #9BBBD2 #AB9CB7 #E8D199 #F5F96F #ADE792 #4DBCCA #BA7575 #9595AA
- 16 strong navigation colours:
  #004F8B #FFC114 #008C3A #E71224 #AB008B #00A0D7 #F6630D #D20078 #0069AF #5B2D90 #C6A377 #7EC400 #00B44B #1EC3B4 #C10052 #849398
  Used for notebook icons and as pen / font colours (that use is estimated).

## Ink
| Value | Number | Source |
|---|---|---|
| Default pen | black, 2.8346 pt = 1 mm |
| Default pencil | #849398, 1 mm |
| Default highlighter | #FFFC00, nib 0.7 × 5 mm |
| Highlighter transparency | 127 of 255 |
| Pen transparency | 0 |
| Pen widths | 0.25, 0.35, 0.5, 1, 2, 3.5 mm |
| Highlighter widths | 2, 4, 6, 8, 10 mm |
| Eraser sizes | 2, 2.5, 6.5, 7.5, 9 mm |
| Laser pointer | red, 2 mm (not rebuilt) |

Eraser removes whole strokes touched by its circle (stroke eraser).

## Tags
Standard tag set with Ctrl+1…9 for the first nine; To Do tags are clickable check boxes; "Remember for later" and "Definition" highlight the paragraph.
Tag labels and icons are Notizbuch's own design.

## Behaviour
- Enter splits a paragraph; Enter on an empty list item ends the list; Backspace at the start removes list → tags → indent → merges.
- Tab / Shift+Tab indent; Alt+Shift+↑/↓ moves a paragraph; Ctrl+Alt+1…6 headings; Ctrl+Shift+N normal.
- Alt+Shift+D/T/F insert date / time / both. Ctrl+Z / Ctrl+Y undo/redo (one step per editing pause of 1 s, estimated).
- Recycle bin keeps items 60 days (estimated). Autosave every 2 s to %APPDATA%\Notizbuch\library.json.
- Zoom 25–400 % (estimated).

## Left out
Cloud sync, sharing, assistant, audio/video recording, text recognition in pictures, ink-to-text, section groups, password-protected sections, lasso selection, laser pointer.

## Formula editor (own design, behaviour estimated)
- Alt+= or the formula button creates a formula; typing / turns the thing before the cursor (number or letters, a bracket group, or a power/index/root) into the numerator of a fraction and jumps into the empty denominator field; ^ opens a power field, _ an index field, 'sqrt' + space a root; 'pi ', 'alpha ', 'sum ', 'inf ' (also with a leading backslash) become symbols; <=, >=, !=, +-, -> become the matching symbols.
- Arrow keys / Tab move between fields, Backspace in an empty denominator turns the fraction back into plain text, Enter/Esc ends editing. Ribbon buttons insert the same structures and a symbol palette.
- Dark mode: whole window, page and ink (black ink is shown white); switch in the View tab, or start with --dark.

## Added later
- Laser pointer (red dot with short fading trail, nothing stored), rectangle selection for ink strokes (move, Delete), section groups (group name per section, shown as folder header), password-protected sections (hash lock, not encryption; unlock per session). Behaviour estimated.
- Mac: build-mac.sh builds Notizbuch.app on an Apple Silicon Mac; the code compiles for aarch64-apple-darwin (cargo check) but cannot be linked on Windows.
