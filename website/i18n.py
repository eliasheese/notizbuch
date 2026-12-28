"""Übersetzt die erzeugten deutschen Seiten in eine andere Sprache.
Die deutschen Seiten sind die Quelle (build.py). Jeder zusammenhängende Textabschnitt
(Absatz, Listenpunkt, Überschrift, Zelle …, samt Inline-Auszeichnung) und die Attribute
alt/title/aria-label/placeholder/content/data-* wird als Ganzes in i18n/<lang>.json nachgeschlagen
(Schlüssel = deutscher Text, Wert = Übersetzung). Fehlende Einträge meldet build.py."""
import re, json
from html.parser import HTMLParser

VOID = {"br","img","meta","link","input","source","hr","area","base","col","embed","wbr","path","circle","rect","line","polyline","polygon","ellipse","use"}
INLINE = {"a","b","i","em","strong","code","kbd","span","sup","sub","br","mark","small","abbr","u","s","time","samp","var","cite","q"}
RAW = {"script","style","svg","pre","textarea"}   # pre: unten gesondert
ATTRS = ("alt","title","aria-label","placeholder","data-label","data-note","data-t")

class N:
    def __init__(s,tag,raw,parent): s.tag=tag; s.raw=raw; s.kids=[]; s.parent=parent; s.close=""
class P(HTMLParser):
    def __init__(s):
        super().__init__(convert_charrefs=False); s.root=N(None,"",None); s.cur=s.root
    def handle_decl(s,d): s.cur.kids.append("<!"+d+">")
    def handle_comment(s,d): s.cur.kids.append("<!--"+d+"-->")
    def handle_data(s,d): s.cur.kids.append(d)
    def handle_entityref(s,n): s.cur.kids.append("&"+n+";")
    def handle_charref(s,n): s.cur.kids.append("&#"+n+";")
    def handle_starttag(s,tag,attrs):
        n=N(tag,s.get_starttag_text(),s.cur); s.cur.kids.append(n)
        if tag not in VOID: s.cur=n
    def handle_startendtag(s,tag,attrs):
        n=N(tag,s.get_starttag_text(),s.cur); s.cur.kids.append(n)
    def handle_endtag(s,tag):
        c=s.cur
        while c is not s.root and c.tag!=tag: c=c.parent
        if c is s.root: return
        c.close=f"</{tag}>"; s.cur=c.parent

def parse(h):
    p=P(); p.feed(h); p.close(); return p.root

def ser(n):
    if isinstance(n,str): return n
    return n.raw+"".join(ser(k) for k in n.kids)+n.close
def serkids(ks): return "".join(ser(k) for k in ks)

def is_inline(k):
    if isinstance(k,str): return True
    if k.tag in INLINE: return all(is_inline(x) for x in k.kids)
    return False

def runs(node):
    """Zerlegt die Kinder in (Text-/Inline-Läufe, Blöcke)."""
    out=[];cur=[]
    for k in node.kids:
        if is_inline(k): cur.append(k)
        else:
            if cur: out.append(cur);cur=[]
            out.append(k)
    if cur: out.append(cur)
    return out

HASLET=re.compile(r"[A-Za-zÄÖÜäöüß]{2,}")
def translatable(txt):
    t=re.sub(r"<[^>]+>","",txt)
    return bool(HASLET.search(t))

def walk(node,fn):
    """Ruft fn(text)->text für jeden Lauf; gibt neuen Baum zurück (in place)."""
    if node.tag in ("script","style","svg","textarea"): return
    if node.tag and re.search(r'class="[^"]*\brel-body\b',node.raw): return   # Release-Notes bleiben wie auf GitHub
    new=[]
    for r in runs(node):
        if isinstance(r,list) and all(isinstance(k,N) and k.tag=="a" or (isinstance(k,str) and not k.strip()) for k in r) and sum(isinstance(k,N) for k in r)>0:
            # Linkleisten (Navigation, Fußzeile): jeder Link einzeln, ohne das a-Tag selbst
            for k in r:
                if isinstance(k,N):
                    core=serkids(k.kids); 
                    if core.strip() and translatable(core): lead=core[:len(core)-len(core.lstrip())]; k.kids=[lead+fn(core.strip())+core[len(core.rstrip()):]]
            new.extend(r)
        elif isinstance(r,list):
            s=serkids(r); lead=s[:len(s)-len(s.lstrip())]; trail=s[len(s.rstrip()):]; core=s.strip()
            if core and translatable(core):
                out=fn(core)
                new.append(lead+out+trail)
            else: new.append(s)
        else:
            walk(r,fn); new.append(r)
    node.kids=new

def attr_map(raw,fn):
    def rep(m):
        v=m.group(3)
        return m.group(1)+m.group(2)+fn(v)+m.group(2) if translatable(v) else m.group(0)
    return re.sub(r'(\s(?:'+"|".join(ATTRS)+r')=)(["\'])(.*?)\2',rep,raw,flags=re.S)

def fix_attrs(node,fn):
    if isinstance(node,str): return
    if node.tag:
        node.raw=attr_map(node.raw,fn)
        if node.tag=="meta" and re.search(r'(name="description"|property="og:(title|description)")',node.raw):
            node.raw=re.sub(r'(content=")(.*?)(")',lambda m:m.group(1)+fn(m.group(2))+m.group(3),node.raw,flags=re.S)
    for k in node.kids: fix_attrs(k,fn)

def collect(html_text):
    seen=[]
    def fn(t): seen.append(t); return t
    root=parse(html_text); walk(root,fn); fix_attrs(root,fn)
    # <title>
    return seen

MONTHS_EN=["January","February","March","April","May","June","July","August","September","October","November","December"]
REL=re.compile(r'^<span class="rv-title">Version (.+?)</span><span class="rv-date">(\d\d)\.(\d\d)\.(\d{4})</span>$')

def translate(page, table, version, missing, hrefs, lang="en"):
    """Gibt die Seite in der Zielsprache zurück. hrefs: {"funktionen.html":"features.html", …} für interne Links.
    Texte ohne Eintrag in table werden in missing gesammelt und bleiben deutsch."""
    def fn(t):
        m=REL.match(t)
        if m: return f'<span class="rv-title">Version {m.group(1)}</span><span class="rv-date">{MONTHS_EN[int(m.group(3))-1]} {int(m.group(2))}, {m.group(4)}</span>'
        k=t.replace(version,"{V}")
        if k in table: return table[k].replace("{V}",version)
        missing.add(t); return t
    root=parse(page); walk(root,fn); fix_attrs(root,fn)
    out=ser(root)
    out=out.replace('<html lang="de">',f'<html lang="{lang}">',1)
    out=re.sub(r'(?<=["\s,])assets/',"../assets/",out)       # EN-Seiten liegen in en/
    out=re.sub(r'href="([a-z]+\.html)(#[^"]*)?"',lambda m:'href="'+hrefs.get(m.group(1),m.group(1))+(m.group(2) or "")+'"',out)
    return out
