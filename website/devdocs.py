"""Rendert die englische Entwicklerdokumentation (docs/developer/*.md) zu HTML für die Website.
Die Markdown-Dateien sind die einzige Quelle: Sie liegen im Repo und erscheinen hier unverändert als Seiten.
Unterstützt: Überschriften, Absätze, Listen (auch verschachtelt eingerückt), Tabellen, Zitate, Codeblöcke,
Inline-Code, fett, kursiv, Links. Kein rohes HTML (alles wird maskiert)."""
import html, os, re

REPO = "https://github.com/eliasheese/notizbuch"
HERE = os.path.dirname(os.path.abspath(__file__))
# Quellen je Sprache: Englisch im Repo unter docs/developer, Deutsch daneben für die Website
ROOTS = {"en": os.path.join(HERE, "..", "docs", "developer"), "de": os.path.join(HERE, "dev-de")}
ROOT = ROOTS["en"]   # wird von render() und load_pages() auf die Sprache gestellt

def page_name(md_file):
    """README.md -> developers.html, foo-bar.md -> dev-foo-bar.html"""
    stem = os.path.splitext(md_file)[0]
    return "developers.html" if stem == "README" else f"dev-{stem}.html"

def href(u):
    """Links im Markdown: andere Entwicklerseiten, Dateien im Repo, http(s). Alles andere wird kein Link."""
    if re.match(r'https?://', u): return u
    m = re.match(r'^([A-Za-z0-9_-]+\.md)(#[\w-]+)?$', u)
    if m and os.path.exists(os.path.join(ROOT, m.group(1))): return page_name(m.group(1)) + (m.group(2) or "")
    if u.startswith('#') and re.match(r'^#[\w-]+$', u): return u
    if re.match(r'[a-z][a-z0-9+.-]*:', u, re.I) or u.startswith('//'): return None
    if u.startswith('../../'): return REPO + '/blob/main/' + u[6:]
    if u.startswith('../'): return REPO + '/blob/main/docs/' + u[3:]
    return None

INL = re.compile(r'(`[^`\n]+`)|\[([^\]\n]+)\]\(([^)\s]+)\)|\*\*([^*\n]+)\*\*|(?<![\w*])\*([^*\s][^*\n]*?)\*(?![\w*])')

def inline(t):
    out, pos = [], 0
    for m in INL.finditer(t):
        out.append(html.escape(t[pos:m.start()], quote=False))
        code, txt, url, bold, ital = m.groups()
        if code: out.append('<code>%s</code>' % html.escape(code[1:-1], quote=False))
        elif txt is not None:
            h = href(url)
            inner = inline(txt)
            if h is None: out.append(inner)
            elif h.startswith('http') or h.startswith(REPO): out.append('<a href="%s" rel="noopener noreferrer">%s</a>' % (html.escape(h, True), inner))
            else: out.append('<a href="%s">%s</a>' % (html.escape(h, True), inner))
        elif bold: out.append('<b>%s</b>' % inline(bold))
        elif ital: out.append('<i>%s</i>' % inline(ital))
        pos = m.end()
    out.append(html.escape(t[pos:], quote=False))
    return ''.join(out)

def slug(text):
    """Wie GitHub: klein, nur Buchstaben/Ziffern/Leerzeichen/-/_, Leerzeichen zu -."""
    s = re.sub(r'`', '', text).lower()
    s = re.sub(r'[^\w\- ]', '', s)
    return s.strip().replace(' ', '-')

ITEM = re.compile(r'^(\s*)([-*+]|\d+\.)\s+(.*)$')

def use(lang):
    global ROOT
    ROOT = ROOTS[lang]

def render(md, lang="en"):
    """-> (title, html, toc[(id, text)])"""
    use(lang)
    lines = md.replace('\r', '').split('\n')
    out, toc, title = [], [], None
    ids = {}
    i = 0
    def uid(text):
        base = slug(text) or 'section'
        n = ids.get(base, 0); ids[base] = n + 1
        return base if n == 0 else f'{base}-{n}'
    while i < len(lines):
        ln = lines[i]; s = ln.strip()
        if not s: i += 1; continue
        m = re.match(r'^(#{1,4})\s+(.*)$', s)
        if m:
            lvl, text = len(m.group(1)), m.group(2).strip()
            if lvl == 1 and title is None: title = re.sub(r'`', '', text); i += 1; continue
            hid = uid(text)
            if lvl == 2: toc.append((hid, re.sub(r'`', '', text)))
            out.append('<h%d id="%s">%s</h%d>' % (lvl, hid, inline(text), lvl)); i += 1; continue
        if s.startswith('```'):
            buf = []; i += 1
            while i < len(lines) and not lines[i].strip().startswith('```'): buf.append(lines[i]); i += 1
            i += 1
            out.append('<pre><code>%s</code></pre>' % html.escape('\n'.join(buf), quote=False)); continue
        if s.startswith('|') and i + 1 < len(lines) and re.match(r'^\s*\|[\s:|-]+\|\s*$', lines[i + 1]):
            def cells(l):
                l = l.strip().strip('|')
                parts = re.split(r'(?<!\\)\|', l)  # \| bleibt Inhalt
                return [p.strip().replace('\\|', '|') for p in parts]
            head = cells(lines[i]); i += 2; rows = []
            while i < len(lines) and lines[i].strip().startswith('|'): rows.append(cells(lines[i])); i += 1
            t = '<div class="tbl"><table><thead><tr>%s</tr></thead><tbody>%s</tbody></table></div>' % (
                ''.join('<th>%s</th>' % inline(c) for c in head),
                ''.join('<tr>%s</tr>' % ''.join('<td>%s</td>' % inline(c) for c in r) for r in rows))
            out.append(t); continue
        if ITEM.match(ln) and not ln.startswith('  '):
            ordered = bool(re.match(r'\d+\.', ITEM.match(ln).group(2)))
            items = []
            while i < len(lines):
                l = lines[i]; mm = ITEM.match(l)
                if mm and not l.startswith('  '): items.append(mm.group(3)); i += 1
                elif l.startswith('  ') and l.strip() and items: items[-1] += ' ' + l.strip(); i += 1
                else: break
            tag = 'ol' if ordered else 'ul'
            out.append('<%s>%s</%s>' % (tag, ''.join('<li>%s</li>' % inline(x) for x in items), tag)); continue
        if s.startswith('>'):
            buf = []
            while i < len(lines) and lines[i].strip().startswith('>'): buf.append(lines[i].strip().lstrip('>').strip()); i += 1
            out.append('<div class="note">%s</div>' % inline(' '.join(buf))); continue
        if re.match(r'^-{3,}$', s): i += 1; continue
        buf = []
        while i < len(lines) and lines[i].strip() and not re.match(r'^(#{1,4}\s|```|>|\|)', lines[i].strip()) and not (ITEM.match(lines[i]) and not lines[i].startswith('  ')):
            buf.append(lines[i].strip()); i += 1
        if not buf: buf = [s]; i += 1
        out.append('<p>%s</p>' % inline(' '.join(buf)))
    return title or '', '\n'.join(out), toc

def load_pages(lang="en"):
    use(lang)
    """Alle Seiten in der Reihenfolge der Tabelle in README.md: [(md_file, page_name, title, summary)]."""
    readme = open(os.path.join(ROOT, "README.md"), encoding="utf-8").read()
    pages = []
    for m in re.finditer(r'^\|\s*\[([^\]]+)\]\(([A-Za-z0-9_-]+\.md)\)\s*\|\s*(.*?)\s*\|\s*$', readme, re.M):
        title, f, summary = m.groups()
        pages.append((f, page_name(f), re.sub(r'`', '', title), summary))
    return pages
