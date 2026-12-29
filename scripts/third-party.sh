#!/bin/sh
# Erzeugt THIRD-PARTY-LICENSES.md neu: alle Rust-Bibliotheken aus Cargo.lock (alle Systeme), dazu die
# eingebetteten Schriften und die Hinweise zu Marken. Aufruf im Wurzelordner: sh scripts/third-party.sh
# Nach jeder Änderung an Cargo.lock oder an den Schriften ausführen und die Datei einchecken.
set -e
cd "$(dirname "$0")/.."
PATH="$HOME/.cargo/bin:$PATH"
cargo metadata --format-version 1 --locked --offline 2>/dev/null > /tmp/nb-metadata.json || cargo metadata --format-version 1 --locked > /tmp/nb-metadata.json
python3 - <<'PY'
import json, re
m = json.load(open('/tmp/nb-metadata.json'))
root = m['workspace_members'][0]
pk = sorted((p for p in m['packages'] if p['id'] != root), key=lambda p: p['name'].lower())
version = next(p['version'] for p in m['packages'] if p['id'] == root)
apache = ''
for p in pk:
    import os
    d = os.path.dirname(p['manifest_path'])
    f = os.path.join(d, 'LICENSE-APACHE')
    if os.path.exists(f):
        apache = open(f, encoding='utf-8', errors='replace').read().strip()
        break
out = []
w = out.append
w('# Drittanbieter-Lizenzen und Danksagungen\n')
w(f'Notizbuch {version} steht unter der **GNU General Public License 3 oder später** (Datei `LICENSE`). Diese Datei nennt alles, was von anderen stammt und im Programm steckt. Sie wird mit `sh scripts/third-party.sh` aus `Cargo.lock` erzeugt und liegt in jedem Paket.\n')
w('*Third-party licences and credits. Notizbuch is free software under the GNU GPL v3 or later. The list below names every library and font that ships inside the app.*\n')
w('## Marken\n')
w('Alle genannten Produkt- und Firmennamen (zum Beispiel OneNote, Microsoft, Word, Excel, Windows, Apple, macOS, Mac, GitHub, Google, Cloudflare, Linux) sind Marken ihrer jeweiligen Inhaber. Notizbuch steht in keiner Verbindung zu diesen Firmen und wird von ihnen weder unterstützt noch empfohlen. Namen werden nur genannt, um Dateiformate, Systeme und Vergleiche sachlich zu beschreiben.\n')
w('*All product and company names mentioned are trademarks of their respective owners. Notizbuch is not affiliated with, endorsed or sponsored by them.*\n')
w('## Schriften und Daten im Programm\n')
w('| Was | Lizenz | Quelle |\n|---|---|---|')
w('| Inter (Regular, Bold, Italic, Bold Italic), Copyright (c) 2016 The Inter Project Authors, unverändert | SIL Open Font License 1.1, kein Reserved Font Name | https://github.com/rsms/inter (Release 4.0), Text: `assets/fonts/OFL-Inter.txt` |')
w('| Carlito (Regular, Bold, Italic, Bold Italic), Copyright 2013 The Carlito Project Authors (Reserved Font Name "Carlito"), unverändert; nur für den Skin „Klassisch“ | SIL Open Font License 1.1 | https://github.com/google/fonts/tree/main/ofl/carlito, Text: `assets/fonts/OFL-Carlito.txt` |')
w('| KaTeX-Schriften (Formelsatz), unverändert | SIL Open Font License 1.1 | https://github.com/KaTeX/KaTeX, Text: `assets/fonts/OFL-KaTeX.txt` |')
w('| Standardschriften der Oberfläche (Paket `epaint_default_fonts`: Ubuntu-Light, Hack, Noto Emoji, Emoji Icon Font) | OFL 1.1, Ubuntu Font Licence 1.0, MIT | https://github.com/emilk/egui |')
w('| Formel-Befehle, Seitenvorlagen, Farben und Formenerkennung (angepasst aus NoteCraft, AlienTech Software) | MIT | siehe `NOTICE` und `LIZENZEN.txt` |')
w('| Symbole der Oberfläche | unter macOS die SF Symbols des Systems (nicht mitgeliefert); sonst eigene Zeichen und Systemzeichen | |')
w('')
w('Die Schriften werden nur mitgeliefert und nicht einzeln verkauft, wie es die OFL erlaubt. Der vollständige OFL-Text steht in `LIZENZEN.txt` und in `OFL-Inter.txt` im Paket.\n')
w('## Benötigte und genutzte Programme\n')
w('Notizbuch liefert keine fremden Programme mit. Je nach System ruft es vorhandene Werkzeuge des Systems auf; sie gehören ihren Herstellern und stehen unter deren Lizenzen:\n')
w('- macOS: Rechtschreibung, Texterkennung (Vision), Druck, PDF, Zwischenablage und Audio des Systems.')
w('- Linux (nur wenn installiert, sonst ist die Funktion aus): `hunspell` (Rechtschreibung), `tesseract` (Texterkennung), Poppler (`pdftoppm`, `pdftotext`; PDF), `lp` (Druck), `arecord` (Aufnahme), `ffplay`/`paplay`/`aplay` (Wiedergabe), `xdg-open` (Dateien öffnen).')
w('- Zum Bauen: Rust-Werkzeugkette (MIT/Apache-2.0), `git`, `gh` (GitHub CLI, MIT), unter macOS Xcode-Kommandozeilenwerkzeuge (Apple), unter Windows PowerShell.')
w('')
w(f'## Rust-Bibliotheken ({len(pk)})\n')
w('| Name | Version | Lizenz | Urheber / Quelle |\n|---|---|---|---|')
used = set()
for p in pk:
    lic = (p.get('license') or ('siehe ' + str(p.get('license_file')) if p.get('license_file') else 'unbekannt')).replace('|', '/')
    used.update(re.findall(r'[A-Za-z0-9.\-]+', lic))
    au = ', '.join(a.split('<')[0].strip() for a in (p.get('authors') or [])[:3]) or (p.get('repository') or '')
    au = au.replace('|', '/')
    repo = p.get('repository') or ''
    w(f"| {p['name']} | {p['version']} | {lic} | {au}{' – ' + repo if repo and au != repo else ''} |")
w('')
w('Alle diese Lizenzen sind mit der GPL 3 vereinbar (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0, Unlicense, 0BSD). Wo mehrere zur Wahl stehen („OR“), gilt jeweils die Wahl, die mit der GPL zusammenpasst.\n')
w('## Lizenztexte\n')
w('### MIT-Lizenz\n')
w('```\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.\n```\n')
w('Das Urheberrecht („Copyright (c) …“) liegt bei den in der Tabelle genannten Urhebern der jeweiligen Bibliothek.\n')
if apache:
    w('### Apache License 2.0\n')
    w('```\n' + apache + '\n```\n')
w('### Zlib-Lizenz\n')
w('```\nThis software is provided \'as-is\', without any express or implied warranty. In no event will the authors be held liable for any damages arising from the use of this software.\n\nPermission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and redistribute it freely, subject to the following restrictions:\n\n1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.\n2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.\n3. This notice may not be removed or altered from any source distribution.\n```\n')
w('### BSD-2/3-Clause, ISC, 0BSD, Unicode-3.0, CC0-1.0, Unlicense\n')
w('Die Texte stehen in den Quellpaketen der jeweiligen Bibliothek (Datei LICENSE bzw. COPYING) und unter https://spdx.org/licenses/ .\n')
w('### SIL Open Font License 1.1 (Inter, KaTeX)\n')
w('Der vollständige Text liegt in `assets/fonts/OFL-Inter.txt` und `assets/fonts/OFL-KaTeX.txt` und im Paket (`LIZENZEN.txt`, `OFL-Inter.txt`).\n')
open('THIRD-PARTY-LICENSES.md', 'w', encoding='utf-8').write('\n'.join(out))
print('THIRD-PARTY-LICENSES.md:', len(pk), 'Bibliotheken')
PY
