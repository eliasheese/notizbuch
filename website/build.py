#!/usr/bin/env python3
"""Erzeugt die statischen HTML-Seiten der Notizbuch-Website.
Aufruf im Ordner website/:  python3 build.py
Die fertigen .html-Dateien liegen im Repo; zum Hosten reicht der Ordner. build.py ist nur zum Bearbeiten."""
import html, os, hashlib, json, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import i18n, devdocs
REPO = "https://github.com/eliasheese/notizbuch"
VERSION = "2.1.0"
HERE = os.path.dirname(os.path.abspath(__file__))
# Englische Fassung: Dateiname der deutschen Seite -> Dateiname unter en/ (die deutschen Seiten sind die Quelle)
PAGES = {"index.html":"index.html","funktionen.html":"features.html","formeln.html":"formulas.html","sicherheit.html":"privacy.html",
         "download.html":"download.html","installation.html":"installation.html","plugins.html":"plugins.html","faq.html":"faq.html",
         "neues.html":"news.html","impressum.html":"imprint.html","anleitungen.html":"guides.html","lizenzen.html":"licenses.html"}
SITE = os.environ.get("SITE_URL","").rstrip("/")   # z. B. https://notizbuch.pages.dev: dann absolute hreflang- und canonical-Adressen
EN_TABLE = json.load(open(os.path.join(HERE,"i18n","en.json"),encoding="utf-8"))
MISSING = set()

def asset(name):
    """assets/<name> mit Inhalts-Hash: so darf der Browser CSS und JS lange zwischenspeichern (siehe _headers)."""
    with open(os.path.join(HERE,"assets",name),"rb") as f:
        return f"assets/{name}?v={hashlib.sha1(f.read()).hexdigest()[:8]}"

NAV = [("index.html","Start"),("funktionen.html","Funktionen"),("formeln.html","Formeln"),
       ("sicherheit.html","Privatsphäre"),("anleitungen.html","Anleitungen"),("faq.html","FAQ"),("neues.html","Neues")]

def icon(name):
    p = {
     "folder":'<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
     "pen":'<path d="M4 20l1-4L16 5l3 3L8 19z"/><path d="M14 7l3 3"/>',
     "sigma":'<path d="M18 5H7l6 7-6 7h11"/>',
     "brush":'<path d="M4 20c3 0 5-1 5-4a3 3 0 0 0-3-3c-3 0-2 7-2 7z"/><path d="M9 14L19 4l1 1-10 10"/>',
     "image":'<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="9" cy="10" r="1.6"/><path d="M4 18l5-5 4 4 3-3 4 4"/>',
     "search":'<circle cx="11" cy="11" r="6"/><path d="M20 20l-4-4"/>',
     "lock":'<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
     "share":'<path d="M12 3v12"/><path d="M8 7l4-4 4 4"/><path d="M5 13v6h14v-6"/>',
     "plug":'<path d="M9 3v5M15 3v5"/><path d="M6 8h12v3a6 6 0 0 1-12 0z"/><path d="M12 17v4"/>',
     "table":'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 10h18M9 4v16M15 4v16"/>',
     "link":'<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>',
     "cmd":'<path d="M9 9V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z"/>',
     "check":'<rect x="4" y="4" width="16" height="16" rx="4"/><path d="M8 12l3 3 5-6"/>',
     "clock":'<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
     "globe":'<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
     "eye":'<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
     "mic":'<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>',
     "layers":'<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/>',
     "keyboard":'<rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"/>',
    }[name]
    return f'<span class="ico"><svg viewBox="0 0 24 24">{p}</svg></span>'

def head(title, desc, page):
    nav = "".join(f'<a href="{h}"{" aria-current=\"page\"" if h==page else ""}>{t}</a>' for h,t in NAV)
    return f'''<!DOCTYPE html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{html.escape(title)}</title>
<meta name="description" content="{html.escape(desc)}">
<meta name="theme-color" content="#7c4ddb">
<!--ALT-->
<meta property="og:title" content="{html.escape(title)}">
<meta property="og:description" content="{html.escape(desc)}">
<meta property="og:image" content="assets/icon.png">
<link rel="icon" type="image/png" href="assets/icon-208.png">
<link rel="apple-touch-icon" href="assets/icon-208.png">
<link rel="stylesheet" href="{asset("style.css")}">
<script>try{{var t=localStorage.getItem("nb-theme");if(t)document.documentElement.dataset.theme=t}}catch(e){{}}</script>
<!--REDIR-->
</head>
<body id="top">
<div class="aurora" aria-hidden="true"><i></i><i></i><i></i></div><div class="grain" aria-hidden="true"></div>
<header class="nav"><div class="wrap">
<a class="brand" href="index.html"><img src="assets/icon-208.png" alt="" width="30" height="30">Notizbuch</a>
<button class="burger" aria-label="Menü" aria-expanded="false">☰</button>
<nav>{nav}<a class="cta" href="download.html">Laden</a><a class="gh-link" href="{REPO}" aria-label="Quellcode auf GitHub" title="Quellcode auf GitHub"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg></a><button class="theme-toggle" aria-label="Hell/Dunkel wechseln">◐</button><!--LANG--></nav>
</div></header>
<main class="page-in">
'''

def foot():
    return f'''</main>
<footer><div class="wrap">
<div class="cols">
<div><a class="brand" href="index.html" style="opacity:1"><img src="assets/icon-208.png" alt="" width="30" height="30">Notizbuch</a>
<p class="muted" style="margin-top:12px;max-width:290px">Deine Notizen auf dem Mac. Ohne Konto, ohne Cloud, ohne Werbung.</p></div>
<div><h4>Produkt</h4><a href="funktionen.html">Funktionen</a><a href="formeln.html">Formeleditor</a><a href="sicherheit.html">Privatsphäre</a><a href="download.html">Download</a><a href="installation.html">Installieren</a></div>
<div><h4>Lernen</h4><a href="anleitungen.html">Anleitungen</a><a href="developers.html">Für Entwickler</a><a href="plugins.html">Plugins (für Entwickler)</a><a href="faq.html">Häufige Fragen</a><a href="neues.html">Neues</a></div>
<div><h4>Projekt</h4><a href="{REPO}">Quellcode auf GitHub</a><a href="{REPO}/issues/new/choose">Fehler melden</a><a href="{REPO}/blob/main/LICENSE">Lizenz (GPL 3)</a><a href="lizenzen.html">Lizenzen &amp; Danksagungen</a><a href="impressum.html">Impressum</a></div>
</div>
<div class="fine"><span>Notizbuch ist freie Software unter der GNU GPL 3 oder später. Alle genannten Marken gehören ihren Inhabern; keine Verbindung zu oder Billigung durch diese.</span><span>Version {VERSION}</span></div>
<a class="to-top" href="#top" aria-label="Nach oben"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M5 12l7-7 7 7"/></svg>Nach oben</a>
</div></footer>
<script src="{asset("site.js")}" defer></script>
</body></html>'''

def rv(i=0): return f'class="rv" style="--d:{i*0.07:.2f}s"'

def lang_switch(name, lang):
    glob = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/></svg>'
    if lang == "de":
        href, code, title = f"en/{PAGES[name]}", "EN", "Switch to English"
    else:
        href, code, title = f"../{name}", "DE", "Auf Deutsch lesen"
    l = code.lower()
    return f'<a class="lang-sw" href="{href}" hreflang="{l}" lang="{l}" data-lang="{l}" title="{title}" aria-label="{title}">{glob}{code}</a>'

def alt_links(name, lang):
    en = f"en/{PAGES[name]}"
    def url(p): return f"{SITE}/{p}" if SITE else (p if lang == "de" else (p[3:] if p.startswith("en/") else "../" + p))
    me = name if lang == "de" else en
    out = f'<link rel="alternate" hreflang="de" href="{url(name)}">\n<link rel="alternate" hreflang="en" href="{url(en)}">\n<link rel="alternate" hreflang="x-default" href="{url(name)}">'
    if SITE: out += f'\n<link rel="canonical" href="{SITE}/{me}">'
    return out

def redirect_script(name):
    # Deutsch ist Standard. Nur wer den Umschalter selbst auf EN gestellt hat, landet auf der englischen Seite;
    # die Browsersprache wird bewusst nicht ausgewertet.
    return f'<script>try{{if(localStorage.getItem("nb-lang")==="en")location.replace("en/{PAGES[name]}"+location.search+location.hash)}}catch(e){{}}</script>'

def write(name, title, desc, body):
    page = head(title,desc,name)+body+foot()
    de = page.replace("<!--ALT-->",alt_links(name,"de")).replace("<!--REDIR-->",redirect_script(name)).replace("<!--LANG-->",lang_switch(name,"de"))
    with open(os.path.join(HERE,name),"w",encoding="utf-8") as f: f.write(de)
    en = i18n.translate(page, EN_TABLE, VERSION, MISSING, PAGES)
    en = en.replace("<!--ALT-->",alt_links(name,"en")).replace("<!--REDIR-->","").replace("<!--LANG-->",lang_switch(name,"en"))
    os.makedirs(os.path.join(HERE,"en"),exist_ok=True)
    with open(os.path.join(HERE,"en",PAGES[name]),"w",encoding="utf-8") as f: f.write(en)

def card(ic, t, p, chips=None, extra=""):
    c = "".join(f'<span class="chip">{x}</span>' for x in (chips or []))
    return f'<div class="card">{icon(ic)}<h3>{t}</h3><p>{p}</p>{f"<div class=chips>{c}</div>" if c else ""}{extra}</div>'

def cta():
    return f'''<section style="padding-top:0"><div class="wrap"><div class="cta-band rv">
<h2>Schreib los, wo du bist.</h2><p>Notizbuch ist kostenlos, quelloffen und liegt als einzelne App auf deinem Mac. Keine Anmeldung, kein Abo.</p>
<a class="btn primary" href="download.html">Notizbuch laden</a> <a class="btn ghost" href="anleitungen.html">Anleitungen lesen</a> <a class="btn ghost gh-btn" href="{REPO}"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg> Quellcode auf GitHub</a>
</div></div></section>'''

def pagehead(eyebrow,h,lead):
    return f'<section style="padding-bottom:30px"><div class="wrap center"><span class="eyebrow rv">{eyebrow}</span><h1 class="rv" style="--d:.07s;font-size:clamp(36px,5.4vw,64px)">{h}</h1><p class="lead rv" style="--d:.14s">{lead}</p></div></section>'

# ---------------------------------------------------------------- Start
def index():
    feats = [
     card("folder","Ordnen in Notizbüchern","Notizbücher, Abschnitte, Seiten und Unterseiten. Favoriten, Farben, Seitenvorlagen und ein Papierkorb, der 60 Tage lang aufhebt.",["Unterseiten","Favoriten","Vorlagen"]),
     card("pen","Notizfelder frei platzieren","Klick irgendwohin und schreibe los. Jedes Notizfeld lässt sich am oberen Rand verschieben, Hilfslinien rasten ein.",["Überschriften","Listen","Aufgaben","Tags"]),
     card("sigma","Der Formeleditor","Formeln tippst du als Text, ohne LaTeX zu kennen. Dazu Funktionsgraphen, Kopfrechnen im Text und Gleichungen lösen.",["UnicodeMath","Graphen","Einheiten"]),
     card("brush","Zeichnen mit Gefühl","Stift, Bleistift, Marker, Radierer, Lineal und Geodreieck. Formen werden erkannt, Handschrift lässt sich in Text umwandeln.",["Lasso","Formenerkennung"]),
     card("search","Finden, was du suchst","Eine Suche über alle Notizen. Sie verzeiht Tippfehler und liest auch Text in Bildern. Suchen lassen sich merken.",["Tippfehler","Bildtext","Regex"]),
     card("lock","Abschnitte verschlüsseln","Mit Kennwort und AES-256. Bilder und Anhänge schließt der Schutz mit ein. Sperrt sich nach Inaktivität selbst.",["AES-256","Kein Konto"]),
    ]
    body = f'''
<section class="hero"><div class="wrap">
<img class="icon-big" src="assets/icon-208.png" alt="Notizbuch-Symbol" width="104" height="104">
<span class="eyebrow">Notizen für den Mac · Version {VERSION}</span>
<h1>Schreiben, rechnen, <span class="grad">zeichnen.</span><br>Alles bleibt bei dir.</h1>
<p class="lead">Notizbuch ist eine native Mac-App mit Notizbüchern, Abschnitten und Seiten. Ohne Konto, ohne Cloud, ohne Werbung. Deine Notizen liegen als Dateien auf deinem Rechner.</p>
<div class="actions"><div class="dlwrap"><a class="btn primary" id="dl-main" href="download.html">Für macOS laden</a><span class="ver" id="dl-ver">v{VERSION}</span></div><a class="btn ghost" href="funktionen.html">Funktionen ansehen</a></div>
<small id="dl-note">Kostenlos und quelloffen (GPL 3) · Apple Silicon (M1 oder neuer)</small>
<div class="shot"><div class="dots"><b></b><b></b><b></b></div><div class="frame"><picture><source type="image/webp" srcset="assets/screenshot-1060.webp 1060w, assets/screenshot.webp 2120w" sizes="(max-width:1128px) 94vw, 1060px"><img src="assets/screenshot.png" decoding="async" alt="Notizbuch mit Notizbüchern, Abschnitten, Seitenliste und einer Seite mit Text, Tabelle, Zeichnung und Formel" width="2880" height="1800"></picture></div></div>
</div></section>

<section><div class="wrap"><div class="grid g4 stats">
<div class="rv"><b class="grad">0</b><span>Konten, Server, Werbebanner</span></div>
<div class="rv" style="--d:.07s"><b class="grad">AES-256</b><span>für geschützte Abschnitte</span></div>
<div class="rv" style="--d:.14s"><b class="grad">60 Tage</b><span>Papierkorb für Seiten</span></div>
<div class="rv" style="--d:.21s"><b class="grad">1 App</b><span>in Rust, keine Browser-Hülle</span></div>
</div></div></section>

<section style="padding-top:20px"><div class="wrap">
<div class="center" style="margin-bottom:48px"><span class="eyebrow rv">Warum Notizbuch</span><h2 class="rv" style="--d:.07s">Vertraut im Aufbau.<br>Neu in der Ruhe.</h2></div>
<div class="grid g3">{"".join(f'<div {rv(i)}>{c}</div>' for i,c in enumerate([
  card("eye","Vertraut","Notizbücher › Abschnitte › Seiten, Notizfelder frei auf der Seite. Der Aufbau ist schnell verstanden."),
  card("lock","Privat","Keine Anmeldung, kein Server, keine Datenübertragung. Notizbuch löscht oder überschreibt nie Dateien, die es nicht kennt."),
  card("cmd","Wie eine Mac-App","Native Menüleiste, Kontextmenüs und Kurzbefehle. Helles und dunkles Aussehen, sanfte Übergänge, voll per Tastatur bedienbar.")]))}</div>
</div></section>

<section><div class="wrap"><div class="demo">
<div><span class="eyebrow rv">Direkt im Text</span><h2 class="rv" style="--d:.07s">Rechnen, wo du schreibst.</h2>
<p class="lead rv" style="--d:.14s">Tippe <code>12*3=</code> und ein Leerzeichen, schon steht das Ergebnis da. Variablen gelten im ganzen Feld, Einheiten rechnet Notizbuch um und Gleichungen löst es auf Wunsch.</p>
<div class="tabs rv" style="--d:.2s"><button class="on" data-k="rechnen">Kopfrechnen</button><button data-k="gleichung">Gleichungen</button><button data-k="markdown">Schreiben</button></div>
<p style="margin-top:22px"><a href="formeln.html">Mehr zum Formeleditor →</a></p></div>
<div class="rv" style="--d:.1s"><div class="paper" id="typedemo"><div class="t">Kopfrechnen</div><div class="lines" aria-live="off"></div></div></div>
</div></div></section>

<section><div class="wrap">
<div class="center" style="margin-bottom:48px"><span class="eyebrow rv">Funktionen</span><h2 class="rv" style="--d:.07s">Alles, was ein Notizbuch braucht.</h2><p class="lead rv" style="--d:.14s">Und einiges, was du in anderen Notiz-Apps vergeblich suchst.</p></div>
<div class="grid g3">{"".join(f'<div {rv(i%3)}>{c}</div>' for i,c in enumerate(feats))}</div>
<p class="center" style="margin-top:36px"><a class="btn ghost" href="funktionen.html">Alle Funktionen</a></p>
</div></section>

<section><div class="wrap"><div class="grid g2" style="align-items:stretch">
<div class="card rv"><span class="eyebrow">Anleitungen</span><h3 style="font-size:28px">Von den ersten Schritten bis zu Plugins</h3><p>Die Bedienungsanleitung aus der App, deutlich erweitert: mit Beispielen, Tabellen mit Kurzbefehlen und Lösungen für typische Fragen.</p><a href="anleitungen.html">Zu den Anleitungen →</a></div>
<div class="card rv" style="--d:.1s"><span class="eyebrow">Erweitern</span><h3 style="font-size:28px">Eigene Befehle als Plugin</h3><p>Ein Ordner, eine <code>plugin.json</code> und ein Skript. Schon steht dein Befehl im Menü „Plugins“.</p><a href="plugins.html">Plugins ansehen →</a></div>
</div></div></section>
{cta()}'''
    write("index.html","Notizbuch – Notizen für den Mac, privat und ohne Cloud","Notizbuch ist eine native Mac-App mit Notizbüchern, Abschnitten und Seiten: schreiben, rechnen, zeichnen, Formeln setzen. Ohne Konto, ohne Cloud, quelloffen.",body)

# ---------------------------------------------------------------- Funktionen
def funktionen():
    groups = [
     ("folder","Ordnen","Struktur, die mitwächst",
      ["<b>Notizbücher, Abschnitte, Seiten</b> und Unterseiten","<b>Favoriten</b>, Farben und Symbole für Seiten","<b>Seitenvorlagen</b> mit Platzhaltern wie <code>{{datum}}</code> und <code>{{kw}}</code>","<b>Papierkorb</b> mit 60 Tagen Aufbewahrung","Seiten per Ziehen umsortieren","<b>Versionsverlauf</b> je Seite","Tages- und Wochennotizen mit einem Kurzbefehl"]),
     ("pen","Schreiben","Frei und trotzdem geordnet",
      ["Notizfelder frei auf der Seite platzieren","Überschriften, Listen, Zitate, Trennlinien per Tastatur","Aufgaben mit Kästchen, Fälligkeit und Kalenderdatei","<b>Tags</b> mit ⌘1 bis ⌘9, Aufgabenübersicht","Hinweisboxen, Fußnoten, Inhaltsverzeichnis","Codeblöcke mit Syntaxfarben","Eigene Kürzel („mfg“ wird zu „Mit freundlichen Grüßen“)"]),
     ("link","Verknüpfen","Notizen, die zusammengehören",
      ["Links zwischen Seiten und Abschnitten mit <code>[[…]]</code>","Rückverweise: wer verlinkt oder erwähnt diese Seite?","Verknüpfungsgraph über alle Seiten","Seiten ineinander einbetten","Mindmap aus einer Gliederung","Ablaufdiagramme aus Text","<code>notizbuch://</code>-Links von außen"]),
     ("sigma","Formeln und Rechnen","Der Kern der App",
      ["Formeleditor mit UnicodeMath-Eingabe, ganz ohne LaTeX","Formeln nummerieren und darauf verweisen","Lieblingsformeln und eigene Kürzel","LaTeX einsetzen mit <code>\\(..\\)</code>, <code>\\[..\\]</code> und <code>$$</code>","Funktionsgraphen mit besonderen Punkten","Kopfrechnen, Variablen und Einheiten im Text","Gleichungen lösen"]),
     ("table","Tabellen","Mit Tabellenformeln",
      ["Zellen mit <code>=</code> rechnen, z. B. <code>=SUMME(A1:A3)</code>","Über 50 Funktionen, auch mit englischen Namen","Zellen verbinden und teilen","Zeilen und Spalten per Ziehen umsortieren","Farben nach Wert, formatierter Text in Zellen","Summe der Markierung in der Statusleiste","Diagramme aus Tabellen"]),
     ("brush","Zeichnen","Für Hand und Stift",
      ["Stift, Bleistift, Marker, Radierer, Teilradierer","<b>Formenerkennung</b>: Gezeichnetes wird begradigt","Lasso: färben, vergrößern, drehen, duplizieren","Lineal und Geodreieck mit Winkelmesser","„Meine Stifte“ für Favoriten","Handschrift in Text umwandeln und durchsuchbar machen"]),
     ("image","Medien","Mehr als nur Text",
      ["Bilder und Bildschirmfotos mit ⌘V einfügen","PDF-Ausdrucke und Anhänge, mit Vorschau für PDF, Bild und Office","Videos und Websites direkt auf der Seite","Bildkorrektur und QR-Codes","Tonaufnahmen mit Spulen, Tempo und Merken der Stelle"]),
     ("search","Finden","Auch bei Tippfehlern",
      ["Suche über alle Notizen mit ⌘F","Findet Text in Bildern (Texterkennung)","Suchfilter und reguläre Ausdrücke","Gemerkte Suchen","Schnellwechsler (⌘O) und Befehlspalette (⇧⌘P)"]),
     ("layers","Navigieren","Mehrere Dinge gleichzeitig",
      ["Seiten in Tabs","Geteilte Ansicht","Zweites Fenster, ebenfalls bearbeitbar","Zurück und Vor per ⌘[ und ⌘] oder Wischen","Präsentationsmodus","Menüleisten-Symbol und Dock-Menü"]),
     ("lock","Schützen","Echte Verschlüsselung",
      ["Abschnitte mit Kennwort und AES-256 schützen, samt Bildern und Anhängen","Kennwort für die ganze Bibliothek","Sperrt sich nach Inaktivität oder sofort mit ⌥⌘L","Tägliche automatische Sicherungen","Ins Git-Repository sichern, geschützte Abschnitte bleiben verschlüsselt"]),
     ("share","Weitergeben","Raus aus der App und wieder hinein",
      ["Export als PDF (mit unsichtbarer Textebene), Markdown, Webseite, Text, Bild, Word, ZIP","Ein einzelnes Notizbuch als .nbbook-Datei weitergeben und auf einem anderen Rechner einlesen","Import von Word, Excel, HTML, Markdown, Text, Bildern, PDF und ganzen Ordnern","Sicherung samt Bildern und Anhängen als ZIP","Drucken mit ⌘P","Bibliothek prüfen: meldet fehlende Dateien","<b>Live-Webserver</b> (aus, bis du ihn einschaltest): Notizbuch mit Passwort im Browser öffnen, auch vom Handy-Browser aus im Heimnetz"]),
     ("keyboard","Bedienung","Für alle zugänglich",
      ["Vollständig per Tastatur: Fokusring, sinnvolle Tab-Reihenfolge","VoiceOver-Namen für Bedienelemente","Kontrast und reduzierte Bewegung","Eigene Kurzbefehle in den Einstellungen","Oberfläche auf Deutsch und Englisch","Helles und dunkles Aussehen","<b>Skins</b>: Standard, Papier, Mitternacht, Kontrast und „Klassisch“ mit Menüband; eigene Skins als .nbskin"]),
    ]
    secs = ""
    for i,(ic,t,sub,items) in enumerate(groups):
        lis = "".join(f"<li>{x}</li>" for x in items)
        secs += f'<div class="card rv" id="{t.lower().replace(" ","-").replace("ö","oe").replace("ü","ue")}" style="--d:{(i%2)*.07:.2f}s">{icon(ic)}<h3>{t}</h3><p style="margin-bottom:12px"><i>{sub}</i></p><ul style="margin:0;padding-left:1.2em;color:var(--muted);font-size:15.5px">{lis}</ul></div>'
    body = pagehead("Funktionen","Alles, was drinsteckt.","Eine App, die Notizen, Rechnen, Zeichnen und Verschlüsseln unter einem Dach vereint, so leise, dass du sie vergisst.") + f'''
<section style="padding-top:20px"><div class="wrap"><div class="grid g2">{secs}</div></div></section>
<section style="padding-top:0"><div class="wrap narrow"><div class="note rv"><b>Ehrlich gesagt:</b> Notizbuch ist ein junges Projekt. Was noch fehlt, steht offen in der <a href="{REPO}/issues">Aufgabenliste</a>: unter anderem noch mehr Feinschliff bei Windows und Linux. Nicht geplant sind Echtzeit-Zusammenarbeit, ein eigener Sync-Server und eine iPhone-App.</div></div></section>
{cta()}'''
    write("funktionen.html","Funktionen – Notizbuch","Alle Funktionen von Notizbuch: ordnen, schreiben, rechnen, zeichnen, finden, schützen und weitergeben.",body)

# ---------------------------------------------------------------- Formeln
def formeln():
    body = pagehead("Der Formeleditor","Formeln einfach tippen.","Kein LaTeX nötig. Du schreibst, was du meinst, Notizbuch setzt es sauber.") + f'''
<section style="padding-top:20px"><div class="wrap"><div class="demo">
<div><h2 class="rv">Los geht’s mit <kbd>⌥=</kbd></h2>
<p class="lead rv" style="--d:.07s">Drücke <kbd>⌥=</kbd> oder <kbd>⌥⌘M</kbd> und tippe los. Mit <code>^</code> stellst du hoch, mit <code>_</code> tief. Zeichen und Vorlagen liegen im Menüband.</p>
<p class="rv" style="--d:.14s">Wer mag, tippt <code>\\alpha</code> und wählt das Zeichen. Unter <b>Hilfe</b> lassen sich alle Zeichen durchsuchen. Fertiges LaTeX fügst du mit <code>\\(..\\)</code>, <code>\\[..\\]</code> oder <code>$$</code> ein.</p></div>
<div class="rv" style="--d:.1s"><div class="paper" style="text-align:center;padding:44px 20px"><div style="font-family:var(--serif);font-size:clamp(24px,3.4vw,38px);font-style:italic">x = <span style="display:inline-block;vertical-align:middle;text-align:center"><span style="display:block;padding:0 6px;border-bottom:1.5px solid #1b1730">−b ± √(b² − 4ac)</span><span style="display:block">2a</span></span></div><p class="muted" style="margin:18px 0 0;font-size:14px">So sieht die Mitternachtsformel auf der Seite aus.</p></div></div>
</div></div></section>

<section><div class="wrap"><div class="center" style="margin-bottom:40px"><span class="eyebrow rv">Rechnen im Text</span><h2 class="rv" style="--d:.07s">Schreib die Aufgabe, nimm das Ergebnis.</h2></div>
<div class="grid g2">
<div class="card rv"><h3>Kopfrechnen</h3><p><code>12*3=</code> und ein Leerzeichen setzt <b>36</b> ein. Schreibst du kein Leerzeichen, bleibt der Text, wie er ist.</p></div>
<div class="card rv" style="--d:.07s"><h3>Variablen</h3><p><code>a = 5</code> gilt in allen späteren Zeilen desselben Notizfelds. <code>a*4=</code> ergibt dann <b>20</b>.</p></div>
<div class="card rv"><h3>Einheiten</h3><p><code>5 km in m=</code> rechnet um und schreibt <b>5000 m</b>.</p></div>
<div class="card rv" style="--d:.07s"><h3>Gleichungen</h3><p><code>2x+3=7 =></code> löst die Gleichung nach <b>x = 2</b> auf.</p></div>
</div></div></section>

<section><div class="wrap"><div class="grid g3">
{"".join(f'<div {rv(i)}>{c}</div>' for i,c in enumerate([
 card("sigma","Funktionsgraphen","Zeichne Funktionen direkt auf die Seite, samt besonderen Punkten im Graphen."),
 card("check","Nummerieren und verweisen","Formeln bekommen Nummern, auf die du an anderer Stelle verweisen kannst."),
 card("keyboard","Eigene Kürzel","Lieblingsformeln und eigene Kürzel sparen Tipparbeit, wenn du oft dasselbe setzt.")]))}
</div></div></section>

<section><div class="wrap narrow"><h2 class="rv">Tabellen mit Formeln</h2>
<p class="rv">Zellen, die mit <code>=</code> beginnen, rechnen wie in einer Tabellenkalkulation. Zellen heißen A1, B2, Bereiche <code>A1:B3</code>, Argumente trennt <code>;</code>, das Dezimalzeichen ist das Komma.</p>
<table class="rv"><tr><th>Gruppe</th><th>Funktionen</th></tr>
<tr><td>Summen und Zählen</td><td>SUMME, PRODUKT, MITTELWERT, MIN, MAX, MEDIAN, ANZAHL, ANZAHL2, STABW, VARIANZ, KGRÖSSTE, KKLEINSTE</td></tr>
<tr><td>Bedingt</td><td>SUMMEWENN, ZÄHLENWENN, MITTELWERTWENN</td></tr>
<tr><td>Runden und Mathe</td><td>RUNDEN, AUFRUNDEN, ABRUNDEN, GANZZAHL, ABS, VORZEICHEN, WURZEL, POTENZ, REST, PI, EXP, LN, LOG10, SIN, COS, TAN</td></tr>
<tr><td>Logik</td><td>WENN, UND, ODER, NICHT, WENNFEHLER, ISTZAHL, ISTTEXT, ISTLEER, ISTFEHLER, WAHR, FALSCH</td></tr>
<tr><td>Text</td><td>LÄNGE, GROSS, KLEIN, GLÄTTEN, LINKS, RECHTS, TEIL, VERKETTEN (oder <code>&amp;</code>)</td></tr>
<tr><td>Suchen</td><td>SVERWEIS, INDEX, ZEILEN, SPALTEN</td></tr></table>
<p class="muted rv">Operatoren: <code>+ - * / ^ &amp; = &lt;&gt; &lt; &gt; &lt;= &gt;=</code> und <code>%</code>. Englische Namen (SUM, IF, ROUND …) gelten auch. Fehler zeigen sich so: <code>#DIV/0!</code>, <code>#WERT!</code>, <code>#NAME?</code>, <code>#BEZUG!</code>, <code>#ZAHL!</code>, <code>#NV</code>.</p></div></section>
{cta()}'''
    write("formeln.html","Formeleditor und Rechnen – Notizbuch","Formeln einfach tippen, Kopfrechnen im Text, Einheiten, Gleichungen, Funktionsgraphen und Tabellenformeln in Notizbuch.",body)

# ---------------------------------------------------------------- Privatsphäre
def sicherheit():
    body = pagehead("Privatsphäre","Deine Notizen gehören dir.","Kein Konto, kein Server, keine Datenübertragung. So einfach ist das Konzept und so konsequent ist es umgesetzt.") + f'''
<section style="padding-top:20px"><div class="wrap"><div class="grid g3">
{"".join(f'<div {rv(i)}>{c}</div>' for i,c in enumerate([
 card("folder","Normale Dateien","Eine Datei je Seite im Ordner <code>~/Library/Application Support/Notizbuch/</code>. Du kannst sie mit Time Machine sichern oder einfach kopieren."),
 card("globe","Offline","Notizbuch hat keine Verbindung ins Netz für deine Notizen. Es gibt kein Konto, keine Telemetrie und keine Werbung."),
 card("check","Fasst nichts Fremdes an","Notizbuch löscht oder überschreibt nie Dateien, die es nicht kennt. Gespeichert wird atomar, nur was sich geändert hat.")]))}
</div></div></section>

<section><div class="wrap"><div class="demo"><div><span class="eyebrow rv">Geschützte Abschnitte</span><h2 class="rv" style="--d:.07s">Verschlüsselt, nicht nur versteckt.</h2>
<p class="lead rv" style="--d:.14s">Rechtsklick auf einen Abschnitt › „Kennwort festlegen“. Der Inhalt wird mit AES-256 verschlüsselt, auch Bilder und Anhänge.</p></div>
<div class="rv" style="--d:.1s"><table style="margin:0"><tr><th>Baustein</th><th>Verfahren</th></tr><tr><td>Schlüsselableitung</td><td>PBKDF2-SHA256</td></tr><tr><td>Verschlüsselung</td><td>AES-256-CBC</td></tr><tr><td>Echtheit</td><td>HMAC-SHA256</td></tr><tr><td>Gilt für</td><td>Seiten, Bilder, Anhänge</td></tr></table></div></div></div></section>

<section><div class="wrap narrow"><h2 class="rv">Worauf du achten solltest</h2>
<ul class="prose rv" style="padding-left:1.2em"><li><b>Ein vergessenes Kennwort lässt sich nicht zurücksetzen.</b> Auch von uns aus nicht. Das ist der Preis echter Verschlüsselung.</li>
<li><b>⌥⌘L</b> sperrt alle geschützten Abschnitte sofort, sonst sperrt die App nach einiger Zeit von selbst.</li>
<li>Gesperrte Abschnitte sind nicht durchsuchbar. Exportieren und Drucken gehen nur entsperrt.</li>
<li>Ältere automatische Sicherungen, die vor dem Schützen entstanden sind, enthalten den Inhalt weiterhin unverschlüsselt.</li>
<li>Plugins erhalten bei entsperrtem Abschnitt den Klartext der geöffneten Seite. Starte nur Plugins, denen du vertraust.</li>
<li>Die App ist nicht bei Apple notarisiert. Das ändert nichts an der Verschlüsselung, macOS fragt beim ersten Start nur einmal nach.</li></ul></div></section>

<section><div class="wrap narrow"><h2 class="rv">Sichern, ohne zu sammeln</h2>
<p class="rv">Jeden Tag entsteht eine Sicherung der Bibliothek. Zusätzlich gibt es den Versionsverlauf je Seite und die ZIP-Sicherung samt Bildern und Anhängen, ideal für den Umzug auf einen neuen Mac. Wer möchte, führt sein Notizbuch als lokales Git-Repository, geschützte Abschnitte bleiben dabei verschlüsselt.</p>
<p class="rv"><a href="{REPO}/blob/main/SECURITY.md">Sicherheitshinweise im Projekt →</a></p></div></section>
{cta()}'''
    write("sicherheit.html","Privatsphäre und Verschlüsselung – Notizbuch","Notizbuch speichert alles lokal, ohne Konto und Cloud. Geschützte Abschnitte sind mit AES-256 verschlüsselt.",body)

# ---------------------------------------------------------------- Download
def download():
    body = pagehead("Download",f"Notizbuch <span data-ver>v{VERSION}</span> laden.","Kostenlos, ohne Anmeldung. Wähle dein System, die Schritte zum Einrichten stehen auf der Seite „Installieren“.") + f'''
<section style="padding-top:20px"><div class="wrap"><div class="dl">
<div class="card rv" id="mac" data-os="mac"><span class="badge ok">Fertig</span>{icon("cmd")}<h3>macOS</h3><p>Apple Silicon (M1 und neuer), macOS 11 oder neuer. ZIP-Datei laden, entpacken und <code>Notizbuch.app</code> in „Programme“ ziehen.</p><a class="btn primary" data-asset="-arm64.zip" href="{REPO}/releases/latest">Für macOS laden</a><a class="more" href="installation.html#mac">Anleitung für macOS →</a></div>
<div class="card rv" id="windows" data-os="win" style="--d:.08s"><span class="badge soon">Vorabversion</span>{icon("globe")}<h3>Windows</h3><p>Windows 10 und 11 (64 Bit). Die Tests laufen unter Windows 11, im Alltag ist das Paket aber noch wenig erprobt. Es hat dieselben Lücken wie Linux.</p><a class="btn ghost" data-asset="-windows-x64.zip" href="{REPO}/releases/latest">Für Windows laden</a><a class="more" href="installation.html#windows">Anleitung für Windows →</a></div>
<div class="card rv" id="linux" data-os="linux" style="--d:.16s"><span class="badge dev">Entwicklungsstand</span>{icon("keyboard")}<h3>Linux</h3><p>x86-64. Läuft mit Einschränkungen: Notizen schreiben, ordnen und verschlüsseln geht, einiges fehlt noch.</p><a class="btn ghost" data-asset="-linux-x64.tar.gz" href="{REPO}/releases/latest">Für Linux laden</a><a class="more" href="installation.html#linux">Anleitung für Linux →</a></div>
</div>
<p class="center muted rv" style="margin-top:22px;font-size:14px">Aktuelle Version: <span data-ver>v{VERSION}</span> · <a href="neues.html">Was ist neu?</a> · <a href="{REPO}/releases">Alle Versionen</a></p>
<div class="note rv" style="margin-top:34px"><b>Hinweis:</b> iPhone und iPad werden nicht unterstützt. Auf einem Intel-Mac lässt sich die App mit etwas Rust-Erfahrung selbst bauen, getestet ist das nicht. Fehlt für ein System eine Datei im neuesten Release, führt der Knopf zur Releases-Seite.</div></div></section>
{cta()}'''
    write("download.html","Download – Notizbuch","Notizbuch für macOS, Windows und Linux laden. Kostenlos und quelloffen.",body)

# ---------------------------------------------------------------- Installieren
def installation():
    body = pagehead("Installieren","Notizbuch einrichten.","Schritt für Schritt für macOS, Windows und Linux. Deine Notizen bleiben bei jedem Update und jeder Deinstallation unberührt.") + f'''
<section style="padding-top:0"><div class="wrap narrow"><div class="tabs ostabs rv"><a href="#mac">macOS</a><a href="#windows">Windows</a><a href="#linux">Linux</a></div></div></section>

<section style="padding-top:0"><div class="wrap narrow prose">
<div class="osblock" id="mac" data-os="mac"><span class="badge ok">Fertig</span>
<h2 class="rv">macOS</h2>
<p class="rv">Voraussetzung: Mac mit Apple Silicon (M1 oder neuer), macOS 11 oder neuer.</p>
<ol class="steps rv">
<li><b>Laden.</b> Auf der <a href="download.html">Download-Seite</a> die Datei <code>Notizbuch-vX.Y.Z-arm64.zip</code> laden. Ein Doppelklick entpackt sie.</li>
<li><b>Verschieben.</b> <code>Notizbuch.app</code> in den Ordner „Programme“ ziehen.</li>
<li><b>Erster Start.</b> Die App ist nicht bei Apple notarisiert, weil dafür ein kostenpflichtiges Entwicklerkonto nötig wäre. macOS fragt deshalb einmalig nach. Bis macOS 14: <b>Rechtsklick › Öffnen</b> und die Rückfrage bestätigen. Ab macOS 15: einmal normal öffnen, dann in den <b>Systemeinstellungen › Datenschutz &amp; Sicherheit</b> ganz unten <b>Trotzdem öffnen</b> wählen.</li>
<li><b>Loslegen.</b> <kbd>⌘N</kbd> legt die erste Seite an. Gespeichert wird automatisch.</li></ol>
<h3 class="rv">Prüfen, ob die Datei echt ist (optional)</h3>
<p class="rv">Neben der ZIP-Datei liegt eine <code>.sha256</code>-Datei im Release. Im Terminal den Wert berechnen und mit dem Inhalt der Datei vergleichen:</p>
<pre class="rv"><code>shasum -a 256 Notizbuch-vX.Y.Z-arm64.zip</code></pre>
<h3 class="rv">Aktualisieren</h3>
<p class="rv">Notizbuch fragt beim Start im Hintergrund die GitHub-Releases ab (abschaltbar unter <b>Einstellungen › Allgemein › Updates</b>). Gibt es eine neuere Version, steht „Update X.Y.Z“ in der Statusleiste, und die App tauscht sich selbst aus. Alternativ die neue ZIP-Datei laden und die alte App ersetzen.</p>
<h3 class="rv">Deinstallieren</h3>
<p class="rv"><code>Notizbuch.app</code> in den Papierkorb ziehen. Die Notizen bleiben in <code>~/Library/Application Support/Notizbuch/</code>, bis du den Ordner selbst löschst.</p>
<h3 class="rv">Selbst bauen (immer der neueste Stand)</h3>
<p class="rv"><a href="https://rustup.rs">Rust</a> installieren, das <a href="{REPO}">Repo</a> klonen und im Ordner ausführen. Das Skript holt den neuesten Stand, testet, baut, legt die App nach „Programme“ und startet sie (Notizbuch vorher mit <kbd>⌘Q</kbd> beenden):</p>
<pre class="rv"><code>sh scripts/lokal-aktualisieren.sh</code></pre>
</div>

<div class="osblock" id="windows" data-os="win"><span class="badge soon">Vorabversion</span>
<h2 class="rv">Windows</h2>
<p class="rv">Voraussetzung: Windows 10 oder 11, 64 Bit. Das Windows-Paket entsteht aus demselben Quellstand wie die Mac-App, die Tests laufen unter Windows 11. Im Alltag ist es aber noch wenig erprobt und hat dieselben Lücken wie unter Linux (siehe <a href="anleitungen.html#linux">Anleitung</a>). Fehler gern <a href="{REPO}/issues/new/choose">melden</a>.</p>
<ol class="steps rv">
<li><b>Laden.</b> Auf der <a href="download.html">Download-Seite</a> die Datei <code>Notizbuch-vX.Y.Z-windows-x64.zip</code> laden.</li>
<li><b>Entpacken.</b> Rechtsklick auf die ZIP-Datei › <b>Alle extrahieren …</b> und den Ordner an einen festen Ort legen, zum Beispiel in dein Benutzerverzeichnis.</li>
<li><b>Erster Start.</b> <code>Notizbuch.exe</code> doppelklicken. Weil das Programm nicht signiert ist, zeigt Windows eventuell „Der Computer wurde durch Windows geschützt“. Dann <b>Weitere Informationen › Trotzdem ausführen</b> wählen.</li>
<li><b>Verknüpfung (optional).</b> Rechtsklick auf <code>Notizbuch.exe</code> › <b>Verknüpfung erstellen</b> und sie auf den Desktop oder ins Startmenü-Verzeichnis legen.</li></ol>
<p class="rv">Tastenkürzel nutzen <kbd>Strg</kbd> statt <kbd>⌘</kbd>. Die Notizen liegen in <code>%APPDATA%\\Notizbuch</code>.</p>
<h3 class="rv">Prüfen, ob die Datei echt ist (optional)</h3>
<pre class="rv"><code>Get-FileHash .\\Notizbuch-vX.Y.Z-windows-x64.zip -Algorithm SHA256</code></pre>
<p class="rv">Den Wert mit dem Inhalt der <code>.sha256</code>-Datei aus dem Release vergleichen (PowerShell).</p>
<h3 class="rv">Aktualisieren und Deinstallieren</h3>
<p class="rv">Notizbuch fragt beim Start im Hintergrund die GitHub-Releases ab (abschaltbar unter <b>Einstellungen › Allgemein › Updates</b>). Gibt es eine neuere Version, steht „Update X.Y.Z“ in der Statusleiste, und die App ersetzt sich selbst (Prüfsumme wird geprüft) und startet neu. Alternativ die neue ZIP-Datei laden und den Programmordner ersetzen. Zum Deinstallieren löschst du den Programmordner; die Notizen in <code>%APPDATA%\\Notizbuch</code> bleiben, bis du sie selbst löschst.</p>
<h3 class="rv">Selbst bauen</h3>
<p class="rv"><a href="https://rustup.rs">Rust</a> installieren, Repo klonen, dann in einer Eingabeaufforderung im Repo-Ordner <code>cargo build --release</code>. Das Programm liegt danach in <code>target\\release\\notizbuch.exe</code>.</p>
</div>

<div class="osblock" id="linux" data-os="linux"><span class="badge dev">Entwicklungsstand</span>
<h2 class="rv">Linux</h2>
<p class="rv">Voraussetzung: 64-Bit-Linux (x86-64) mit grafischer Oberfläche (X11 oder Wayland, OpenGL). Notizen schreiben, ordnen und verschlüsseln geht, einiges fehlt noch (siehe <a href="anleitungen.html#linux">Anleitung</a>).</p>
<ol class="steps rv">
<li><b>Laden.</b> Auf der <a href="download.html">Download-Seite</a> die Datei <code>Notizbuch-vX.Y.Z-linux-x64.tar.gz</code> laden.</li>
<li><b>Entpacken und einrichten.</b> Im Terminal im Download-Ordner:
<pre><code>tar xzf Notizbuch-vX.Y.Z-linux-x64.tar.gz
cd Notizbuch-vX.Y.Z-linux-x64
sh installieren.sh</code></pre>
Das Skript braucht kein <code>root</code>: Das Programm kommt nach <code>~/.local/bin</code>, Symbol und Menüeintrag in <code>~/.local/share</code>.</li>
<li><b>Starten.</b> Über das Anwendungsmenü („Notizbuch“) oder im Terminal mit <code>notizbuch</code> (steht <code>~/.local/bin</code> nicht im <code>PATH</code>, den vollen Pfad nutzen).</li>
<li><b>Optional: Zusatzprogramme.</b> Rechtschreibung, Texterkennung, PDF, Druck und Ton nutzen kleine Systemprogramme, sofern vorhanden. Debian/Ubuntu:
<pre><code>sudo apt install hunspell hunspell-de-de tesseract-ocr tesseract-ocr-deu poppler-utils cups-client alsa-utils ffmpeg</code></pre></li></ol>
<p class="rv">Tastenkürzel nutzen <kbd>Strg</kbd> statt <kbd>⌘</kbd>. Die Notizen liegen in <code>~/.local/share/Notizbuch</code>.</p>
<h3 class="rv">Prüfen, ob die Datei echt ist (optional)</h3>
<pre class="rv"><code>sha256sum Notizbuch-vX.Y.Z-linux-x64.tar.gz</code></pre>
<p class="rv">Den Wert mit dem Inhalt der <code>.sha256</code>-Datei aus dem Release vergleichen.</p>
<h3 class="rv">Aktualisieren und Deinstallieren</h3>
<p class="rv">Notizbuch meldet neue Versionen in der Statusleiste und ersetzt sich auf Wunsch selbst (abschaltbar unter <b>Einstellungen › Allgemein › Updates</b>). Von Hand: Paket von der Release-Seite entpacken und <code>installieren.sh</code> erneut ausführen. Zum Deinstallieren:</p>
<pre class="rv"><code>rm ~/.local/bin/notizbuch ~/.local/share/applications/notizbuch.desktop \\
   ~/.local/share/icons/hicolor/512x512/apps/notizbuch.png</code></pre>
<p class="rv">Die Notizen in <code>~/.local/share/Notizbuch</code> bleiben, bis du sie selbst löschst.</p>
<h3 class="rv">Selbst bauen</h3>
<p class="rv"><a href="https://rustup.rs">Rust</a> und die Entwicklungspakete für Fenster und Grafik installieren, dann <code>sh scripts/build-linux.sh</code>. Das Ergebnis liegt in <code>dist/</code>.</p>
</div>
<div class="note rv"><b>Probleme?</b> Schau in die <a href="faq.html">häufigen Fragen</a> oder lege im Projekt ein <a href="{REPO}/issues/new/choose">Issue</a> an.</div>
</div></section>{cta()}'''
    write("installation.html","Installieren – Notizbuch","Installationsanleitung für Notizbuch auf macOS, Windows und Linux: laden, einrichten, aktualisieren, deinstallieren.",body)

# ---------------------------------------------------------------- Plugins
def plugins():
    body = pagehead('<span class="badge dev" style="margin:0 8px 0 0">Für Entwickler</span> Erweitern',"Plugins: eigene Befehle in Minuten.","Ein Plugin ist ein Ordner mit einer kleinen Beschreibung und einem Skript. Mehr braucht es nicht.") + '''
<section style="padding-top:0"><div class="wrap narrow"><div class="note rv"><b>Diese Seite richtet sich an Entwickler und Bastler.</b> Du brauchst Grundkenntnisse in einer Skriptsprache oder Shell. Um Notizbuch zu benutzen, ist kein Plugin nötig.</div>
<p class="muted rv" style="margin-top:14px">Die vollständige Referenz steht unter <a href="dev-plugin-development.html">Plugin-Entwicklung</a> und <a href="dev-format-plugin.html">Plugin-Manifest</a> (Bereich <a href="developers.html">Für Entwickler</a>).</p></div></section>
<section style="padding-top:20px"><div class="wrap narrow prose">
<h2 class="rv">So sieht ein Plugin aus</h2>
<pre class="rv"><code>plugins/woerter/plugin.json
plugins/woerter/zaehlen.sh      (ausführbar: chmod +x)</code></pre>
<p class="rv"><code>plugin.json</code>:</p>
<pre class="rv"><code>{
  "name": "Wörter",
  "beschreibung": "Zählt Wörter der Seite",
  "befehle": [
    { "titel": "Wörter zählen", "start": "zaehlen.sh", "eingabe": "seite", "ausgabe": "status" }
  ]
}</code></pre>
<p class="rv"><code>zaehlen.sh</code>:</p>
<pre class="rv"><code>#!/bin/sh
echo "$(wc -w) Wörter"</code></pre>

<h2 class="rv">Schritt für Schritt</h2>
<ol class="steps rv">
<li>Menü <b>Plugins › Plugins-Ordner öffnen</b> und dort einen Unterordner anlegen, z. B. <code>woerter</code>.</li>
<li><code>plugin.json</code> und das Skript hineinlegen und das Skript ausführbar machen: <code>chmod +x zaehlen.sh</code>.</li>
<li><b>Plugins › Plugins neu laden.</b> Der Befehl erscheint im Menü Plugins.</li>
<li>Beim ersten Start fragt Notizbuch nach, ob du dem Plugin vertraust.</li></ol>

<h2 class="rv">Beispiel in Python</h2>
<p class="rv">Jede Sprache geht, solange das Programm direkt startbar ist. Dieses Plugin zählt die Wörter und nennt das häufigste.</p>
<pre class="rv"><code>plugins/statistik/plugin.json
plugins/statistik/statistik.py      (ausführbar: chmod +x)</code></pre>
<pre class="rv"><code>{
  "name": "Statistik",
  "beschreibung": "Wörter zählen und das häufigste nennen",
  "befehle": [
    { "titel": "Seite auswerten", "start": "statistik.py", "eingabe": "seite", "ausgabe": "status" },
    { "titel": "Auswahl auswerten", "start": "statistik.py", "eingabe": "auswahl", "ausgabe": "zwischenablage" }
  ]
}</code></pre>
<pre class="rv"><code>#!/usr/bin/env python3
import re
import sys
from collections import Counter

# Ein- und Ausgabe immer als UTF-8 (unter Windows sonst oft cp1252)
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")

woerter = re.findall(r"\\w+", sys.stdin.read().lower())
if not woerter:
    print("Keine Wörter")
else:
    wort, n = Counter(woerter).most_common(1)[0]
    print(f"{len(woerter)} Wörter, am häufigsten „{wort}“ ({n}×)")</code></pre>
<p class="rv">Bei <code>eingabe: "seite"</code> bekommt das Skript zuerst den Seitentitel, dann eine Leerzeile und die Texte aller Notizfelder, getrennt durch Leerzeilen.</p>

<h2 class="rv">Referenz</h2>
<table class="rv"><tr><th>Feld</th><th>Werte</th></tr>
<tr><td><code>name</code></td><td>Name des Plugins, zugleich der Schlüssel für die Vertrauensabfrage. <code>beschreibung</code> ist optional; weitere Felder werden ignoriert.</td></tr>
<tr><td><code>titel</code></td><td>Text im Menü Plugins. Befehle ohne Titel werden verworfen.</td></tr>
<tr><td><code>eingabe</code></td><td><code>seite</code> (Titel und Text der Seite, Standard), <code>auswahl</code> (gewähltes Feld oder Absatz) oder <code>keine</code>. Der Text kommt als UTF-8 auf stdin.</td></tr>
<tr><td><code>ausgabe</code></td><td><code>status</code> (erste Zeile in der Statusleiste, Standard), <code>einfuegen</code> (neues Notizfeld mit der ganzen Ausgabe) oder <code>zwischenablage</code>. Gelesen wird stdout als UTF-8.</td></tr>
<tr><td><code>start</code></td><td>Pfad innerhalb des Plugin-Ordners, kein <code>..</code>, kein absoluter Pfad. Das Programm wird direkt gestartet, nicht über eine Shell.</td></tr>
<tr><td>Grenzen</td><td>Das Programm läuft im Plugin-Ordner, höchstens 15 Sekunden, mit höchstens 1 MB Ausgabe. Der Exit-Code wird nicht ausgewertet, stderr wird verworfen.</td></tr>
<tr><td>Umgebung</td><td><code>NOTIZBUCH_PLUGIN</code> enthält den Namen des Plugins.</td></tr></table>

<h2 class="rv">Windows und Linux</h2>
<table class="rv"><tr><th>System</th><th>Plugins-Ordner</th><th>Startbar sind</th></tr>
<tr><td>macOS</td><td><code>~/Library/Application Support/Notizbuch/plugins</code></td><td>Programme und Skripte mit Shebang und gesetztem Ausführbar-Bit</td></tr>
<tr><td>Linux</td><td><code>~/.local/share/Notizbuch/plugins</code> (oder unter <code>$XDG_DATA_HOME</code>)</td><td>wie macOS</td></tr>
<tr><td>Windows</td><td><code>%APPDATA%\\Notizbuch\\plugins</code></td><td><code>.exe</code>, <code>.bat</code> und <code>.cmd</code>; ein Skript wie <code>.py</code> startest du über eine <code>.bat</code></td></tr></table>
<p class="rv">Menü <b>Plugins › Plugins-Ordner öffnen</b> legt den Ordner an und öffnet ihn, auch wenn du den Datenordner verlegt hast. Ein Python-Plugin unter Windows braucht diese Starter-Datei (<code>"start": "statistik.bat"</code>):</p>
<pre class="rv"><code>@echo off
python "%~dp0statistik.py"</code></pre>
<p class="rv">Plugins unter Windows sind noch wenig erprobt. Schreibe Plugins am besten so, dass sie keine Pfade fest verdrahten und mit <code>/</code> und <code>\\</code> zurechtkommen.</p>

<h2 class="rv">Wenn etwas nicht klappt</h2>
<table class="rv"><tr><th>Beobachtung</th><th>Ursache und Abhilfe</th></tr>
<tr><td>Das Plugin fehlt im Menü</td><td>Notizbuch überspringt ein Plugin mit fehlerhafter <code>plugin.json</code> ohne Meldung. Prüfe das JSON (<code>python3 -m json.tool plugin.json</code>; Kommas, Anführungszeichen). Die Datei muss direkt in <code>plugins/&lt;Ordner&gt;/</code> liegen. Danach <b>Plugins › Plugins neu laden</b>. Einzelne Befehle mit <code>..</code> oder absolutem Pfad in <code>start</code> verwirft Notizbuch.</td></tr>
<tr><td>„Start nicht möglich: Permission denied“</td><td>Das Skript ist nicht ausführbar: <code>chmod +x zaehlen.sh</code>. Nach dem Entpacken eines Downloads geht das Bit manchmal verloren.</td></tr>
<tr><td>„Start nicht möglich: No such file or directory“, obwohl die Datei da ist</td><td>Der Interpreter in der ersten Zeile (Shebang) fehlt oder die Zeile endet mit Windows-Zeilenumbruch (CRLF). Speichere das Skript mit Unix-Zeilenenden und prüfe den Pfad, z. B. <code>#!/usr/bin/env python3</code>.</td></tr>
<tr><td>„Start nicht möglich: Exec format error“</td><td>Es fehlt die Shebang-Zeile, oder die Datei ist kein Programm für dieses System.</td></tr>
<tr><td>„… fehlt im Plugin-Ordner“</td><td>Der Wert in <code>start</code> passt nicht zum Dateinamen (Groß- und Kleinschreibung beachten).</td></tr>
<tr><td>„… länger als 15 Sekunden“</td><td>Das Plugin wurde beendet. Arbeite weniger oder lagere Langes in ein eigenes Programm aus.</td></tr>
<tr><td>Statusleiste zeigt nur „Name: fertig“ oder die falsche Zeile</td><td><code>status</code> zeigt nur die <i>erste</i> Zeile der Ausgabe. Leere Ausgabe ergibt „fertig“.</td></tr>
<tr><td>Umlaute sind kaputt</td><td>Ein- und Ausgabe sind UTF-8. Stelle deine Sprache darauf ein (Python siehe oben).</td></tr>
<tr><td>Fehlermeldungen des Skripts sind nirgends zu sehen</td><td>stderr wird verworfen. Teste im Terminal: <code>printf 'Test' | ./zaehlen.sh</code>, oder schreibe zum Suchen in eine Logdatei (<code>echo "..." &gt;&gt; /tmp/plugin.log</code>).</td></tr>
<tr><td>Die Ausgabe wird abgeschnitten</td><td>Mehr als 1 MB Ausgabe wird nicht gelesen.</td></tr>
<tr><td>Die Vertrauensfrage kommt nicht mehr</td><td>Notizbuch merkt sich das Vertrauen je Plugin-<i>Name</i> in den Einstellungen. Ändert sich nur das Skript, fragt es nicht erneut; unter anderem Namen schon.</td></tr></table>

<h2 class="rv">Plugins weitergeben</h2>
<ul class="rv">
<li><b>Verpacken:</b> den ganzen Plugin-Ordner als ZIP, z. B. <code>zip -r statistik.zip statistik</code>, oder als Git-Repository. Wer es nutzt, entpackt den Ordner in seinen Plugins-Ordner und wählt <b>Plugins neu laden</b>.</li>
<li><b>Ausführbar-Bit:</b> geht bei Mail, Chat und manchen Downloads verloren. Schreibe <code>chmod +x</code> in die Anleitung.</li>
<li><b>Beilegen:</b> eine kurze README (was es tut, welche Programme es braucht, welche Systeme), eine Lizenzdatei und die Version, etwa in <code>beschreibung</code>.</li>
<li><b>Nichts Fest-Verdrahtetes:</b> keine absoluten Pfade, keine Zugangsdaten, kein Netzzugriff ohne Hinweis. Ein Plugin sieht den Text der Seite.</li>
<li><b>Vertrauen:</b> Empfänger sollten den Code lesen, bevor sie ihn starten. Notizbuch fragt vor dem ersten Start, prüft aber den Inhalt nicht. Ein zentrales Verzeichnis für Plugins gibt es nicht.</li></ul>

<div class="note warn rv"><b>Sicherheit:</b> Ein Plugin ist ein gewöhnliches Programm und läuft mit den Rechten des Nutzers. Notizbuch fragt vor dem ersten Start je Plugin. Bei geschützten Abschnitten bekommt ein Plugin den entschlüsselten Text der geöffneten Seite, sobald der Abschnitt entsperrt ist. Starte nur Plugins, denen du vertraust.</div>
</div></section>''' + cta()
    write("plugins.html","Plugins für Entwickler – Notizbuch","Für Entwickler: eigene Befehle für Notizbuch als einfache Skripte. Aufbau der plugin.json, Python-Beispiel, Windows und Linux, Fehlersuche, Weitergeben.",body)

# ---------------------------------------------------------------- FAQ
FAQ = [
 ("Installation",[
  ("macOS sagt, die App stamme von einem nicht verifizierten Entwickler.","Notizbuch ist nicht bei Apple notarisiert, dafür wäre ein kostenpflichtiges Entwicklerkonto nötig. Einmalig mit <b>Rechtsklick › Öffnen</b> starten und bestätigen. Danach startet die App normal."),
  ("Läuft Notizbuch auf einem Intel-Mac?","Die fertigen Apps sind für Apple Silicon (M1 und neuer). Auf einem Intel-Mac lässt sich die App mit etwas Rust-Erfahrung selbst bauen, getestet ist das nicht."),
  ("Gibt es Notizbuch für Windows, Linux, iPhone oder iPad?","Für Linux (Entwicklungsstand) und Windows (Vorabversion, unter Windows 11 getestet) gibt es Pakete mit Lücken, siehe <a href=\"installation.html\">Installieren</a>. Eine App für iPhone oder iPad gibt es nicht."),
  ("Wie aktualisiere ich?","Auf Mac, Windows und Linux meldet Notizbuch eine neuere Version als „Update X.Y.Z“ in der Statusleiste und tauscht sich selbst aus (abschaltbar unter Einstellungen › Allgemein › Updates; unter Linux, wenn das Programm in einem beschreibbaren Ordner wie <code>~/.local/bin</code> liegt). Sonst die neue Version von der Releases-Seite laden oder am Mac <code>sh scripts/lokal-aktualisieren.sh</code> ausführen. Deine Notizen bleiben dabei unberührt."),
  ("Wie installiere ich Notizbuch?","Für macOS, Windows und Linux steht jeweils eine Schritt-für-Schritt-Anleitung auf der Seite <a href=\"installation.html\">Installieren</a>.")]),
 ("Daten",[
  ("Wo liegen meine Notizen?","In <code>~/Library/Application Support/Notizbuch/</code>. Im Finder: <b>Gehe zu › Gehe zum Ordner…</b> und den Pfad einfügen."),
  ("Werden meine Notizen irgendwo hochgeladen?","Nein. Notizbuch hat keinen Server, kein Konto und keine Verbindung ins Netz für deine Notizen."),
  ("Wie ziehe ich auf einen neuen Mac um?","Entweder den Ordner <code>Notizbuch</code> aus <code>Application Support</code> kopieren (Notizbuch vorher beenden) oder <b>Ablage › Sicherung mit Bildern und Anhängen (ZIP) …</b> erstellen und auf dem neuen Mac über <b>Sicherung importieren …</b> einlesen."),
  ("Wie gebe ich ein einzelnes Notizbuch weiter?","<b>Ablage › Exportieren › Notizbuch exportieren …</b> packt das gezeigte Notizbuch mit Bildern, Anhängen und Zeichnungen in eine <code>.nbbook</code>-Datei. Auf dem anderen Rechner genügt ein Doppelklick, oder <b>Ablage › Importieren › Notizbuch importieren …</b>. Es kommt als neues Notizbuch dazu, nichts wird überschrieben. Geschützte Abschnitte bleiben verschlüsselt und öffnen sich mit dem alten Kennwort."),
  ("Ich habe eine Seite aus Versehen gelöscht.","Sie liegt 60 Tage im Papierkorb. Außerdem gibt es täglich eine Sicherung (<b>Ablage › Automatische Sicherungen zeigen</b>) und den Versionsverlauf der Seite."),
  ("Kann ich Notizen aus OneNote übernehmen?","Ja, über einen Export aus OneNote. Die OneNote-Dateien (.one, .onepkg) liest Notizbuch nicht direkt. Exportiere in OneNote als Word-Dokument (.docx) oder Webseite (.mht) und importiere die Dateien in Notizbuch: Text, Überschriften, Listen und Tabellen kommen an, Bilder, Handschrift und Tags nicht. Ein PDF-Export lässt sich als PDF-Ausdruck einfügen. Die Anleitung steht unter <a href=\"anleitungen.html#onenote\">Von OneNote wechseln</a>.")]),
 ("Kennwörter",[
  ("Ich habe das Kennwort eines Abschnitts vergessen.","Es gibt keine Möglichkeit, es zurückzusetzen. Das ist der Preis echter Verschlüsselung. Eine Tagessicherung aus der Zeit vor dem Schützen kann den Inhalt noch enthalten."),
  ("Sind meine Bilder im geschützten Abschnitt auch verschlüsselt?","Ja, Bilder und Anhänge liegen dort nur verschlüsselt auf der Platte.")]),
 ("Bedienung",[
  ("Wie finde ich einen Kurzbefehl?","⇧⌘P durchsucht alle Befehle, <b>Hilfe</b> zeigt eine Liste der Kurzbefehle und Eingabehilfen. Eigene Kurzbefehle legst du in den Einstellungen (⌘,) fest."),
  ("Die Formel soll nicht gerechnet werden, nur stehen bleiben.","<code>12*3=</code> rechnet erst nach einem Leerzeichen. Schreibst du keins, bleibt der Text, wie er ist."),
  ("Die Suche findet Text in einem Bild nicht.","Die Texterkennung braucht nach dem Einfügen einen Moment. Bei geschützten Abschnitten wird der Inhalt von Bildern erst durchsucht, wenn der Abschnitt entsperrt ist.")]),
 ("Projekt",[
  ("Kostet Notizbuch etwas?","Nein. Notizbuch ist freie Software unter der GNU General Public License 3 (oder später). Du darfst sie nutzen, ändern und weitergeben, Abwandlungen müssen unter derselben Lizenz bleiben."),
  ("Etwas funktioniert nicht.",f"Lege im Projekt ein <a href=\"{REPO}/issues/new/choose\">Issue</a> an. Hilfreich sind: was du getan hast, was passiert ist, was du erwartet hast, und deine macOS-Version. Hänge bitte <b>keine</b> echten Notizen an.")]),
]
def faq():
    out = ""
    for g,qs in FAQ:
        out += f'<h2 class="rv" style="font-size:28px;margin:44px 0 14px" data-search>{g}</h2>' if False else f'<h3 class="rv" style="margin:40px 0 8px;color:var(--accent)">{g}</h3>'
        for q,a in qs:
            out += f'<details class="rv" data-search><summary>{q}</summary><div><p>{a}</p></div></details>'
    body = pagehead("Häufige Fragen","Antworten, kurz und klar.","Nichts gefunden? Dann schau in die Anleitungen oder frag im Projekt nach.") + f'''
<section style="padding-top:10px"><div class="wrap narrow"><input class="search" type="search" placeholder="Fragen durchsuchen …" aria-label="Fragen durchsuchen">{out}</div></section>{cta()}'''
    write("faq.html","Häufige Fragen – Notizbuch","Antworten zu Installation, Daten, Kennwörtern und Bedienung von Notizbuch.",body)

# ---------------------------------------------------------------- Neues (Release-Notes)
import re
_SHA = re.compile(r'\b(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}\b')
_INL = re.compile(r'(`[^`\n]+`)|\[([^\]\n]+)\]\(([^)\s]+)\)|\*\*([^*\n]+)\*\*|(?<![\w*])\*([^*\s][^*\n]*?)\*(?![\w*])|(https?://[^\s)<]+)|(?<![\w/&])#(\d+)\b|\b((?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{7,40})\b')

def _href(u):
    """Nur http(s) und Pfade im Projekt; alles andere (javascript: usw.) wird kein Link."""
    if re.match(r'https?://', u): return u
    if re.match(r'[a-z][a-z0-9+.-]*:', u, re.I) or u.startswith('#') or u.startswith('//'): return None
    if u.startswith('../../'): return REPO + '/' + u[6:]
    return REPO + '/blob/main/' + u.lstrip('./')

def md_inline(t):
    out, pos = [], 0
    for m in _INL.finditer(t):
        out.append(html.escape(t[pos:m.start()]))
        code, txt, url, bold, ital, bare, num, sha = m.groups()
        if code: out.append('<code>%s</code>' % html.escape(code[1:-1]))
        elif txt is not None:
            h = _href(url)
            out.append('<a href="%s" rel="noopener noreferrer">%s</a>' % (html.escape(h, True), html.escape(txt)) if h else html.escape(txt))
        elif bold: out.append('<b>%s</b>' % html.escape(bold))
        elif ital: out.append('<i>%s</i>' % html.escape(ital))
        elif bare: out.append('<a href="%s" rel="noopener noreferrer">%s</a>' % (html.escape(bare, True), html.escape(bare)))
        elif num: out.append('<a class="ref" href="%s/issues/%s" rel="noopener noreferrer">#%s</a>' % (REPO, num, num))
        elif sha: out.append('<a class="ref" href="%s/commit/%s" rel="noopener noreferrer"><code>%s</code></a>' % (REPO, sha, sha[:7]))
        pos = m.end()
    out.append(html.escape(t[pos:]))
    return ''.join(out)

def md_html(md):
    """Kleine, sichere Markdown-Teilmenge: Überschriften, Absätze, Listen, Zitate, Code. Kein rohes HTML."""
    lines = md.replace('\r', '').split('\n'); out = []; i = 0; first = True
    while i < len(lines):
        ln = lines[i]; s = ln.strip()
        if not s: i += 1; continue
        m = re.match(r'(#{1,6})\s+(.*)', s)
        if m:
            if first and len(m.group(1)) == 1: i += 1; first = False; continue
            out.append('<h%d>%s</h%d>' % (3 if len(m.group(1)) <= 2 else 4, md_inline(m.group(2)), 3 if len(m.group(1)) <= 2 else 4)); i += 1; first = False; continue
        first = False
        if s.startswith('```'):
            buf = []; i += 1
            while i < len(lines) and not lines[i].strip().startswith('```'): buf.append(lines[i]); i += 1
            i += 1; out.append('<pre><code>%s</code></pre>' % html.escape('\n'.join(buf))); continue
        if re.match(r'([-*+]|\d+\.)\s+', s):
            ordered = bool(re.match(r'\d+\.', s)); items = []
            while i < len(lines) and (re.match(r'\s*([-*+]|\d+\.)\s+', lines[i]) or (lines[i].startswith('  ') and lines[i].strip() and items)):
                l = lines[i]
                if re.match(r'\s*([-*+]|\d+\.)\s+', l) and not (l.startswith('  ') and items):
                    items.append(re.sub(r'^\s*([-*+]|\d+\.)\s+', '', l))
                else: items[-1] += ' ' + l.strip()
                i += 1
            tag = 'ol' if ordered else 'ul'
            out.append('<%s>%s</%s>' % (tag, ''.join('<li>%s</li>' % md_inline(x) for x in items), tag)); continue
        if s.startswith('>'):
            buf = []
            while i < len(lines) and lines[i].strip().startswith('>'): buf.append(lines[i].strip().lstrip('>').strip()); i += 1
            out.append('<blockquote>%s</blockquote>' % md_inline(' '.join(buf))); continue
        if re.match(r'-{3,}$', s): i += 1; continue
        buf = []
        while i < len(lines) and lines[i].strip() and not re.match(r'(#{1,6}\s|```|([-*+]|\d+\.)\s|>)', lines[i].strip()): buf.append(lines[i].strip()); i += 1
        out.append('<p>%s</p>' % md_inline(' '.join(buf)))
    return '\n'.join(out)

def changelog_entries():
    """(Version, Datum, Markdown) aus ../CHANGELOG.md; Stand beim Bau der Seite, dient als Rückfall zur Laufzeit-Abfrage."""
    path = os.path.join(HERE, "..", "CHANGELOG.md")
    if not os.path.exists(path): return []
    txt = open(path, encoding="utf-8-sig").read()
    res = []
    for m in re.finditer(r'^## \[([0-9][^\]]*)\]\s*[–-]\s*([0-9.]+)\s*\n(.*?)(?=^## \[|\Z)', txt, re.S | re.M):
        res.append((m.group(1), m.group(2), m.group(3).strip()))
    key = lambda e: tuple(int(x) for x in re.findall(r'\d+', e[0]))
    return sorted(res, key=key, reverse=True)

def release_box(ver, date, md, is_open):
    return (f'<details class="rel" data-tag="{html.escape(ver)}"{" open" if is_open else ""}><summary><span class="rv-title">Version {html.escape(ver)}</span>'
            f'<span class="rv-date">{html.escape(date)}</span></summary><div class="rel-body">{md_html(md)}</div></details>')

def neues():
    ents = changelog_entries()
    boxes = "".join(release_box(v, d, md, i == 0) for i, (v, d, md) in enumerate(ents))
    body = pagehead("Neues", "Was ist neu in Notizbuch.", "Die Release-Notes aller Versionen, die neueste zuerst. Oben steht jeweils, worum es ging, darunter das Wichtigste als Liste.") + f'''
<section style="padding-top:10px"><div class="wrap narrow">
<div id="rel-list" class="rel-list" aria-live="polite">{boxes}</div>
<p class="muted rel-note" id="rel-note">Die Notizen stammen aus den Releases auf <a href="{REPO}/releases">GitHub</a> und sind auf Deutsch. Hinter den Einträgen stehen Verweise auf die zugehörigen Pull Requests, Issues und Commits.</p>
</div></section>{cta()}'''
    write("neues.html", "Neues – Notizbuch", "Die Release-Notes von Notizbuch: Was ist neu, was hat sich geändert, was wurde behoben.", body)

# ---------------------------------------------------------------- Impressum
def impressum():
    body = pagehead("Rechtliches","Impressum und Datenschutz","Platzhalter für den Betreiber dieser Website.") + f'''
<section style="padding-top:10px"><div class="wrap narrow prose">
<div class="note warn rv"><b>Bitte vor dem Veröffentlichen ausfüllen.</b> Wer eine Website in Deutschland betreibt, braucht in der Regel ein Impressum mit Namen und ladungsfähiger Anschrift. Diese Seite enthält bewusst keine erfundenen Angaben.</div>
<h2 class="rv">Angaben nach § 5 DDG</h2><p class="rv">[Name]<br>[Straße und Hausnummer]<br>[PLZ Ort]<br>[E-Mail-Adresse]</p>
<h2 class="rv">Datenschutz</h2>
<p class="rv">Diese Website ist rein statisch. Sie setzt keine Cookies, bindet keine externen Schriften, Skripte oder Tracker ein und sendet selbst keine Daten an Dritte. Lediglich die Einstellung für helles oder dunkles Aussehen speichert der Browser lokal (<code>localStorage</code>), sie verlässt dein Gerät nicht. Der Webserver, auf dem die Seite liegt, kann technisch bedingt Zugriffsdaten (z. B. IP-Adresse) protokollieren; ergänze dazu die Angaben deines Hosters. Links zu GitHub führen auf Seiten Dritter.</p>
<p class="rv">Die App Notizbuch selbst überträgt keine Notizen und legt kein Konto an.</p>
<h2 class="rv">Lizenz</h2><p class="rv">Notizbuch steht unter der <a href="{REPO}/blob/main/LICENSE">GNU General Public License 3</a> oder später. Fremde Anteile (NoteCraft unter MIT, die Schriften Inter und KaTeX unter OFL, Rust-Bibliotheken) sind auf der Seite <a href="lizenzen.html">Lizenzen &amp; Danksagungen</a> und in <a href="{REPO}/blob/main/THIRD-PARTY-LICENSES.md">THIRD-PARTY-LICENSES.md</a> aufgeführt. Alle genannten Marken (zum Beispiel Apple, macOS, Mac, Microsoft, OneNote, Windows, GitHub) gehören ihren jeweiligen Inhabern; Notizbuch ist unabhängig und steht in keiner Verbindung zu ihnen.</p>
</div></section>'''
    write("impressum.html","Impressum – Notizbuch","Impressum und Datenschutz der Notizbuch-Website.",body)

# ---------------------------------------------------------------- Anleitungen
# ---------------------------------------------------------------- Für Entwickler (Markdown: docs/developer = EN, website/dev-de = DE)
DEV_ICONS = {"plugin-development.md":"plug","file-formats.md":"layers","format-plugin.md":"cmd","format-nbskin.md":"brush","format-nbbook.md":"folder",
             "format-library.md":"lock","format-backup.md":"clock","project-structure.md":"table","architecture.md":"globe","contributing.md":"check"}
GLOBE = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/></svg>'
DEV_TXT = {
    "en": {"eyebrow":"For Developers","overview":"Overview","here":"On this page","src":"This page is generated from <a href=\"{src}\" rel=\"noopener noreferrer\"><code>docs/developer/{f}</code></a> in the repository. Found a mistake? Fix it there.",
           "lead":"Plugins, file formats, project structure and contributing: everything to extend, integrate with and work on Notizbuch.","title":"For Developers","suffix":"Notizbuch Developers"},
    "de": {"eyebrow":"Für Entwickler","overview":"Übersicht","here":"Auf dieser Seite","src":"Diese Seite wird aus <a href=\"{src}\" rel=\"noopener noreferrer\"><code>website/dev-de/{f}</code></a> erzeugt; die englische Vorlage steht in <a href=\"{srcen}\" rel=\"noopener noreferrer\"><code>docs/developer/{f}</code></a>.",
           "lead":"Plugins, Dateiformate, Projektstruktur und Mitwirken: alles, um Notizbuch zu erweitern, anzubinden und weiterzuentwickeln.","title":"Für Entwickler","suffix":"Notizbuch für Entwickler"},
}

def dev_band():
    """Gut sichtbarer Bereich auf der Seite „Anleitungen“. Die Karten kommen aus der Tabelle in website/dev-de/README.md; die englische Seite
    bekommt die Texte aus docs/developer/README.md (gleiche Reihenfolge)."""
    de, en = devdocs.load_pages("de"), devdocs.load_pages("en")
    assert [p[0] for p in de] == [p[0] for p in en], "dev-de/README.md und docs/developer/README.md führen unterschiedliche Seiten"
    cards = []
    for i, ((f,pn,t,sm), (_,_,t_en,sm_en)) in enumerate(zip(de, en)):
        EN_TABLE[html.escape(t, quote=False)] = html.escape(t_en, quote=False)
        EN_TABLE[md_inline(sm)] = md_inline(sm_en)
        cards.append(f'<div {rv(i%3)}><a class="card devcard" href="{pn}">{icon(DEV_ICONS.get(f,"cmd"))}<h3>{html.escape(t, quote=False)}</h3><p>{md_inline(sm)}</p></a></div>')
    return f'''
<section id="fuer-entwickler" style="padding-top:10px"><div class="wrap"><div class="dev-band rv">
<span class="eyebrow">Für Entwickler</span>
<h2>Notizbuch erweitern und mitentwickeln.</h2>
<p class="lead">Plugins schreiben, die Dateiformate lesen und schreiben, den Aufbau des Projekts verstehen und Code beitragen: Die Entwicklerdokumentation liegt im Repository (auf Englisch) und hier auf der Website auf Deutsch und Englisch.</p>
<p><a class="btn primary" href="developers.html">Zur Entwicklerdokumentation</a> <a class="btn ghost" href="{REPO}/tree/main/docs/developer">Auf GitHub ansehen</a></p>
<div class="grid g3 devgrid">{"".join(cards)}</div>
</div></div></section>'''

DEV_DESC_SRC = "Bedienungsanleitung für Notizbuch: erste Schritte, Schreiben, Formeln, Tabellen, Zeichnen, Verschlüsseln, Sichern, Plugins und Kurzbefehle."

def write_dev(lang, fname, title, desc, main):
    """Eine Entwicklerseite. Kopf und Fuß sind die der Seite „Anleitungen“ (Deutsch bzw. übersetzt), der Inhalt kommt fertig aus dem Markdown."""
    page = head("Anleitungen – Notizbuch", DEV_DESC_SRC, "anleitungen.html") + "<!--MAIN-->" + foot()
    en_url = (f"{SITE}/en/{fname}" if SITE else f"en/{fname}") if lang == "de" else (f"{SITE}/en/{fname}" if SITE else fname)
    de_url = f"{SITE}/{fname}" if SITE else (fname if lang == "de" else f"../{fname}")
    alt = (f'<link rel="alternate" hreflang="de" href="{de_url}">\n<link rel="alternate" hreflang="en" href="{en_url}">\n<link rel="alternate" hreflang="x-default" href="{de_url}">'
           + (f'\n<link rel="canonical" href="{de_url if lang=="de" else en_url}">' if SITE else ""))
    if lang == "de":
        full_title = f"{title} – {DEV_TXT['de']['suffix']}"
        out = page
        sw = f'<a class="lang-sw" href="en/{fname}" hreflang="en" lang="en" data-lang="en" title="Switch to English" aria-label="Switch to English">{GLOBE}EN</a>'
        redir = f'<script>try{{if(localStorage.getItem("nb-lang")==="en")location.replace("en/{fname}"+location.search+location.hash)}}catch(e){{}}</script>'
        out = out.replace("<title>Anleitungen – Notizbuch</title>", f"<title>{html.escape(full_title)}</title>")
        out = out.replace(html.escape("Anleitungen – Notizbuch", True), html.escape(full_title, True)).replace(html.escape(DEV_DESC_SRC, True), html.escape(desc, True))
        out = out.replace("<!--ALT-->", alt).replace("<!--REDIR-->", redir).replace("<!--LANG-->", sw).replace("<!--MAIN-->", main)
        path = os.path.join(HERE, fname)
    else:
        en = i18n.translate(page, EN_TABLE, VERSION, MISSING, PAGES)
        t_en = EN_TABLE["Anleitungen – Notizbuch"]; d_en = EN_TABLE[DEV_DESC_SRC]
        full_title = f"{title} – {DEV_TXT['en']['suffix']}"
        en = en.replace(f"<title>{html.escape(t_en)}</title>", f"<title>{html.escape(full_title)}</title>")
        en = en.replace(html.escape(t_en, True), html.escape(full_title, True)).replace(html.escape(d_en, True), html.escape(desc, True))
        sw = f'<a class="lang-sw" href="../{fname}" hreflang="de" lang="de" data-lang="de" title="Auf Deutsch lesen" aria-label="Auf Deutsch lesen">{GLOBE}DE</a>'
        out = en.replace("<!--ALT-->", alt).replace("<!--REDIR-->", "").replace("<!--LANG-->", sw).replace("<!--MAIN-->", main)
        os.makedirs(os.path.join(HERE, "en"), exist_ok=True)
        path = os.path.join(HERE, "en", fname)
    with open(path, "w", encoding="utf-8") as f: f.write(out)

def heading_shape(md):
    """Gliederung einer Seite (Überschriftenebenen und Zahl der Tabellen/Codeblöcke): beide Sprachen müssen gleich aufgebaut sein."""
    in_code, shape = False, []
    for l in md.split("\n"):
        if l.strip().startswith("```"): in_code = not in_code; shape.append("`"); continue
        if in_code: continue
        m = re.match(r'(#{1,4})\s', l)
        if m: shape.append(m.group(1))
        elif re.match(r'^\|[\s:|-]+\|\s*$', l): shape.append("|")
    return shape

def dev_pages():
    en_pages = devdocs.load_pages("en")
    for lang in ("en", "de"):
        pages = devdocs.load_pages(lang)
        present = {f for f in os.listdir(devdocs.ROOTS[lang]) if f.endswith(".md")}
        unlisted = present - {"README.md"} - {f for f,_,_,_ in pages}
        if unlisted or [p[0] for p in pages] != [p[0] for p in en_pages]:
            print(f"Entwicklerseiten ({lang}): Tabelle in README.md passt nicht zu den Dateien oder zur anderen Sprache:", ", ".join(sorted(unlisted)) or "Reihenfolge/Seiten", file=sys.stderr); sys.exit(1)
        t = DEV_TXT[lang]
        for f in ["README.md"] + [p[0] for p in pages]:
            md = open(os.path.join(devdocs.ROOTS[lang], f), encoding="utf-8").read()
            if heading_shape(md) != heading_shape(open(os.path.join(devdocs.ROOTS["en"], f), encoding="utf-8").read()):
                print(f"Entwicklerseite {f}: Gliederung ({lang}) weicht von der englischen ab (Überschriften, Tabellen, Codeblöcke)", file=sys.stderr); sys.exit(1)
            title, body, toc = devdocs.render(md, lang)
            fname = devdocs.page_name(f)
            nav = f'<a href="developers.html"{" class=\"on\"" if f=="README.md" else ""}>{t["overview"]}</a>' + "".join(
                f'<a href="{pn}"{" class=\"on\"" if pn==fname else ""}>{html.escape(ti, quote=False)}</a>' for _,pn,ti,_ in pages)
            here = "".join(f'<a href="#{i}">{html.escape(x, quote=False)}</a>' for i,x in toc)
            lead = t["lead"] if f == "README.md" else next(sm for ff,_,_,sm in pages if ff == f)
            src = f"{REPO}/blob/main/" + ("docs/developer/" if lang == "en" else "website/dev-de/") + f
            srcen = f"{REPO}/blob/main/docs/developer/{f}"
            main = (pagehead(t["eyebrow"], html.escape(title, quote=False), md_inline(lead)) +
                f'''<section style="padding-top:10px"><div class="wrap"><div class="doc">
<aside class="toc"><h4>{t["eyebrow"]}</h4>{nav}{f'<h4 style="margin-top:22px">{t["here"]}</h4>{here}' if here else ''}</aside>
<article class="prose devdoc">{body}
<p class="muted devsrc">{t["src"].format(src=src, srcen=srcen, f=f)}</p></article></div></div></section>''')
            desc = re.sub(r'[`*]', '', lead)
            write_dev(lang, fname, t["title"] if f == "README.md" else title, desc if len(desc) < 200 else desc[:197] + "…", main)

def anleitungen():
    S = []  # (id, titel, html)
    S.append(("start","Erste Schritte",'''
<p>Ein <b>Notizbuch</b> enthält <b>Abschnitte</b>, ein Abschnitt enthält <b>Seiten</b> (und Unterseiten). Links stehen Notizbücher und Abschnitte, daneben die Seitenliste, rechts die Seite selbst. Auf der Seite stehen <b>Notizfelder</b>, die du frei platzieren kannst.</p>
<ol class="steps">
<li><b>Seite anlegen:</b> <kbd>⌘N</kbd>.</li>
<li><b>Schreiben:</b> Klicke irgendwo auf die Seite und tippe. Jedes Notizfeld verschiebst du am oberen Rand.</li>
<li><b>Formatieren:</b> <code>- </code> beginnt eine Aufzählung, <code># </code> eine Überschrift, <code>[ ] </code> eine Aufgabe. <code>/</code> öffnet das Einfügen-Menü.</li>
<li><b>Seiten verknüpfen:</b> <code>[[</code> tippen und eine Seite wählen. <kbd>⌘</kbd>-Klick öffnet den Link.</li>
<li><b>Formel:</b> <kbd>⌥=</kbd> drücken und lostippen.</li>
<li><b>Suchen:</b> <kbd>⌘F</kbd> durchsucht alles. <kbd>⌘O</kbd> springt zu einer Seite, <kbd>⇧⌘P</kbd> zeigt alle Befehle.</li>
<li><b>Schützen:</b> Rechtsklick auf einen Abschnitt › „Kennwort festlegen“.</li></ol>
<div class="note">Gespeichert wird automatisch, alle zwei Sekunden und nur, was sich geändert hat. Du musst nichts sichern.</div>
<table><tr><th>Aktion</th><th>Kurzbefehl</th></tr><tr><td>Neue Seite</td><td><kbd>⌘N</kbd></td></tr><tr><td>Neue Unterseite</td><td><kbd>⌥⌘N</kbd></td></tr><tr><td>Neuer Abschnitt</td><td><kbd>⌘T</kbd></td></tr><tr><td>Seite über den Namen öffnen</td><td><kbd>⌘O</kbd></td></tr><tr><td>Alle Befehle durchsuchen</td><td><kbd>⇧⌘P</kbd></td></tr></table>''')) 
    S.append(("schreiben","Schreiben",'''
<p>Klicke irgendwo auf die Seite und tippe. Ein Notizfeld verschiebst du an seinem oberen Rand. Viele Formatierungen entstehen beim Tippen:</p>
<table><tr><th>Eingabe</th><th>Ergebnis</th></tr>
<tr><td><code>- </code> oder <code>* </code></td><td>Aufzählung</td></tr><tr><td><code>1. </code></td><td>Nummerierung</td></tr><tr><td><code>[ ] </code></td><td>Aufgabe mit Kästchen</td></tr>
<tr><td><code># </code>, <code>## </code>, <code>### </code></td><td>Überschriften</td></tr><tr><td><code>&gt; </code></td><td>Zitat</td></tr><tr><td><code>---</code> in leerer Zeile</td><td>Trennlinie</td></tr>
<tr><td><code>**fett**</code>, <code>*kursiv*</code>, <code>~~durchgestrichen~~</code></td><td>wird beim Tippen übernommen</td></tr>
<tr><td><code>-&gt;</code>, <code>&lt;-</code>, <code>=&gt;</code></td><td>Pfeile</td></tr><tr><td><code>/</code></td><td>Menü zum Einfügen</td></tr>
<tr><td><kbd>⇥</kbd> / <kbd>⇧⇥</kbd></td><td>Einzug vergrößern / verkleinern</td></tr><tr><td><kbd>⌥⇧↑</kbd> / <kbd>⌥⇧↓</kbd></td><td>Absatz verschieben</td></tr></table>
<h3>Kürzel</h3><p>Eigene Kürzel („mfg“ wird zu „Mit freundlichen Grüßen“) legst du unter <b>Einstellungen › Schreiben</b> an.</p>
<h3>Bilder und Anhänge</h3><p>Bilder und Screenshots fügst du mit <kbd>⌘V</kbd> ein, Dateien als Anhang über das Menü <b>Einfügen</b>. PDF-, Bild- und Office-Anhänge zeigen eine Vorschau.</p>'''))
    S.append(("verbinden","Seiten verbinden",'''
<ul><li><code>[[</code> tippen und eine Seite oder einen Abschnitt wählen. <kbd>⌘</kbd>-Klick auf den Link öffnet sie. Abschnittslinks sehen so aus: <code>[[Abschnitt: Name]]</code>. Den Link kopierst du im Rechtsklick-Menü des Abschnitts.</li>
<li>Unter dem Seitentitel steht, welche Seiten hierher verlinken oder den Titel erwähnen.</li>
<li><kbd>⌘[</kbd> und <kbd>⌘]</kbd> gehen zurück und vor.</li>
<li><b>Ablage › Tagesnotiz</b> (<kbd>⇧⌘T</kbd>) und <b>Wochennotiz</b> öffnen die Seite für heute oder diese Woche.</li></ul>
<div class="note">Tipp: Lege eine Tagesnotiz als Vorlage mit <code>{{datum}}</code> an und verlinke aus ihr auf deine laufenden Projekte. So wächst von selbst ein Netz aus Seiten.</div>'''))
    S.append(("formeln","Formeln und Rechnen",'''
<ul><li><kbd>⌥=</kbd> oder <kbd>⌥⌘M</kbd> beginnt eine Formel. LaTeX brauchst du nicht; Zeichen und Vorlagen findest du im Menüband.</li>
<li>In der Formel: <code>^</code> hochstellen, <code>_</code> tiefstellen.</li>
<li>Wer mag, tippt <code>\\alpha</code> und wählt das Zeichen; unter <b>Hilfe</b> lassen sich alle Zeichen durchsuchen.</li></ul>
<h3>Rechnen im Text</h3>
<table><tr><th>Du tippst</th><th>Ergebnis</th></tr>
<tr><td><code>12*3= </code></td><td>36 (das Ergebnis erscheint nach dem Leerzeichen)</td></tr>
<tr><td><code>a = 5</code></td><td>gilt in späteren Zeilen desselben Felds</td></tr>
<tr><td><code>5 km in m= </code></td><td>rechnet Einheiten um</td></tr>
<tr><td><code>2x+3=7 =&gt; </code></td><td>löst die Gleichung</td></tr></table>'''))
    S.append(("tabellen","Tabellen",'''
<p>Zellen, die mit <code>=</code> beginnen, rechnen wie in einer Tabellenkalkulation, zum Beispiel <code>=SUMME(A1:A3)</code>. Zellen heißen A1, B2, Bereiche <code>A1:B3</code>, Argumente trennt <code>;</code>, das Dezimalzeichen ist das Komma. Texte stehen in <code>"…"</code>.</p>
<p>Zellen lassen sich verbinden und teilen, Zeilen und Spalten per Ziehen umsortieren, nach Wert einfärben, und aus Tabellen entstehen Diagramme. Die Summe der Markierung steht in der Statusleiste. Alle Funktionen listet die Seite <a href="formeln.html">Formeleditor und Rechnen</a>.</p>'''))
    S.append(("zeichnen","Zeichnen",'''
<p>Im Reiter <b>Zeichnen</b> wählst du Stift, Bleistift, Marker, Radierer oder eine Form.</p>
<ul><li>Mit dem <b>Lasso</b> umkreist du Striche und kannst sie färben, vergrößern, drehen oder duplizieren.</li>
<li>Stifte, die du oft brauchst, merkst du dir unter „Meine Stifte“.</li>
<li>Gezeichnete Formen werden erkannt und begradigt.</li>
<li>Lineal und Geodreieck (mit Winkelmesser) helfen bei sauberen Linien.</li>
<li>Handschrift lässt sich in Text umwandeln und durchsuchbar machen.</li></ul>'''))
    S.append(("medien","Medien und Aufnahmen",'''
<ul><li><b>Bilder:</b> mit <kbd>⌘V</kbd> einfügen, korrigieren und mit Rahmen versehen.</li>
<li><b>PDF-Ausdrucke und Anhänge:</b> über <b>Einfügen</b>; PDF, Bilder und Office-Dateien zeigen eine Vorschau.</li>
<li><b>Videos und Websites</b> lassen sich direkt auf der Seite einbetten.</li>
<li><b>Tonaufnahmen:</b> mit Spulen, Tempo und Merken der Stelle.</li>
<li><b>QR-Codes</b> lassen sich auf der Seite erzeugen.</li></ul>'''))
    S.append(("finden","Ordnen und Finden",'''
<ul><li><kbd>⌘F</kbd> sucht in allen Notizen, auch bei kleinen Tippfehlern und im Text von Bildern. Suchen lassen sich merken, Filter und reguläre Ausdrücke sind möglich.</li>
<li><b>Tags:</b> <kbd>⌘1</kbd> bis <kbd>⌘9</kbd> setzen sie, <kbd>⌘0</kbd> entfernt sie. Offene Aufgaben findest du unten links.</li>
<li><b>Papierkorb:</b> Gelöschte Seiten bleiben 60 Tage erhalten.</li>
<li><b>Rechtsklick auf einen Abschnitt</b> legt Farbe, Vorlage für neue Seiten und Kennwort fest.</li>
<li>Seiten lassen sich per Ziehen umsortieren, als Favorit markieren und mit Farbe oder Symbol versehen.</li>
<li>Frühere Stände einer Seite findest du im <b>Versionsverlauf</b>.</li></ul>'''))
    S.append(("ansicht","Tabs und Fenster",'''
<ul><li>Seiten lassen sich in <b>Tabs</b> öffnen, nebeneinander in der <b>geteilten Ansicht</b> oder in einem <b>zweiten Fenster</b>, das ebenfalls bearbeitbar ist.</li>
<li><kbd>⌘O</kbd> ist der Schnellwechsler, <kbd>⇧⌘P</kbd> die Befehlspalette.</li>
<li>Das Menüband lässt sich einklappen; unter Einstellungen wählst du, welche Register es zeigt (Start, Formel, Tabelle, Bild und weitere).</li>
<li>Es gibt einen <b>Präsentationsmodus</b>.</li></ul>'''))
    S.append(("vorlagen","Vorlagen",'''
<p>Eine Seite lässt sich als eigene Vorlage speichern. Für jeden Abschnitt legst du per Rechtsklick fest, welche Vorlage neue Seiten bekommen. In Vorlagen werden diese Platzhalter beim Anlegen einer Seite ersetzt:</p>
<table><tr><th>Platzhalter</th><th>Wird zu</th></tr><tr><td><code>{{datum}}</code></td><td>heutiges Datum</td></tr><tr><td><code>{{uhrzeit}}</code></td><td>aktuelle Uhrzeit</td></tr><tr><td><code>{{wochentag}}</code></td><td>Wochentag</td></tr><tr><td><code>{{kw}}</code></td><td>Kalenderwoche</td></tr><tr><td><code>{{jahr}}</code></td><td>Jahr</td></tr></table>'''))
    S.append(("schutz","Geschützte Abschnitte",'''
<p>Rechtsklick auf den Abschnitt › <b>Kennwort festlegen</b>. Der Inhalt wird mit AES-256 verschlüsselt, auch Bilder und Anhänge.</p>
<ul><li><b>Ein vergessenes Kennwort lässt sich nicht zurücksetzen.</b> Notiere es dir an einem sicheren Ort.</li>
<li><kbd>⌥⌘L</kbd> sperrt sofort; sonst sperrt die App nach einiger Zeit von selbst.</li>
<li>Gesperrte Abschnitte sind nicht durchsuchbar; Exportieren und Drucken gehen nur entsperrt.</li>
<li>Ältere automatische Sicherungen, die vor dem Schützen entstanden sind, enthalten den Inhalt weiterhin unverschlüsselt.</li>
<li>Plugins erhalten bei entsperrtem Abschnitt den Klartext der geöffneten Seite.</li></ul>'''))
    S.append(("sichern","Sichern und Weitergeben",'''
<ul><li><b>Ablage › Exportieren:</b> PDF, Markdown, Webseite, Text oder Bild, für eine Seite, einen Abschnitt oder das Notizbuch.</li>
<li><b>Tagessicherung:</b> Jeden Tag entsteht eine Sicherung. <b>Ablage › Automatische Sicherungen zeigen</b> öffnet den Ordner.</li>
<li><b>Ablage › Exportieren › Notizbuch exportieren …</b> packt ein einzelnes Notizbuch mit Bildern, Anhängen und Zeichnungen in eine <code>.nbbook</code>-Datei. Auf dem anderen Rechner Doppelklick oder <b>Ablage › Importieren › Notizbuch importieren …</b>; es kommt als neues Notizbuch dazu, geschützte Abschnitte bleiben verschlüsselt.</li>
<li><b>Ablage › Sicherung mit Bildern und Anhängen (ZIP) …</b> nimmt alles mit, zum Beispiel für den Umzug auf einen anderen Mac. Eingelesen wird sie mit <b>Sicherung importieren …</b>.</li>
<li><b>Ablage › Bibliothek prüfen</b> meldet fehlende Dateien.</li>
<li><b>Konfliktseiten:</b> Schreibt ein Sync-Dienst oder ein zweiter Rechner in denselben Ordner und ändert eine Seite von außen, kommt die fremde Fassung als Seite „… (Konflikt hh:mm)“ dazu. Nichts geht verloren, du entscheidest, welche Fassung bleibt.</li>
<li>Drucken mit <kbd>⌘P</kbd>.</li></ul>
<h3>Wo liegen die Dateien?</h3>
<pre><code>~/Library/Application Support/Notizbuch/
  bibliothek/index.json        Struktur, Einstellungen, Papierkorb, Vorlagen
  bibliothek/seiten/<id>.json  eine Seite  (.nbp = verschlüsselt)
  bilder/  dateien/            Bilder und Anhänge
  versions.json                Seitenverlauf
  sicherungen/<datum>.json     ganze Bibliothek, eine je Tag</code></pre>'''.replace("<id>","&lt;id&gt;").replace("<datum>","&lt;datum&gt;")))
    S.append(("einstellungen","Einstellungen und Kurzbefehle",'''
<p><kbd>⌘,</kbd> öffnet die Einstellungen. Unter „Tastenkürzel der Menüs“ wählst du <b>Ändern</b> und drückst die neue Kombination; <kbd>⌫</kbd> entfernt das Kürzel, <kbd>⎋</kbd> bricht ab.</p>
<table><tr><th>Kurzbefehl</th><th>Wirkung</th></tr>
<tr><td><kbd>⌘N</kbd> / <kbd>⌥⌘N</kbd> / <kbd>⌘T</kbd></td><td>Neue Seite / Unterseite / Abschnitt</td></tr>
<tr><td><kbd>⌘F</kbd></td><td>In allen Notizen suchen</td></tr><tr><td><kbd>⌘O</kbd></td><td>Seite über den Namen öffnen</td></tr>
<tr><td><kbd>⇧⌘P</kbd></td><td>Alle Befehle durchsuchen</td></tr><tr><td><kbd>⌘[</kbd> / <kbd>⌘]</kbd></td><td>Zurück / Vor</td></tr>
<tr><td><kbd>⌥=</kbd> oder <kbd>⌥⌘M</kbd></td><td>Formel einfügen</td></tr><tr><td><kbd>⌘1</kbd> bis <kbd>⌘9</kbd>, <kbd>⌘0</kbd></td><td>Tags setzen, entfernen</td></tr>
<tr><td><kbd>⇧⌘T</kbd></td><td>Tagesnotiz</td></tr><tr><td><kbd>⌥⌘L</kbd></td><td>Geschützte Abschnitte sofort sperren</td></tr>
<tr><td><kbd>⌘P</kbd></td><td>Drucken</td></tr><tr><td><kbd>⌘,</kbd></td><td>Einstellungen</td></tr></table>
<h3>Updates</h3>
<p>Beim Start fragt Notizbuch im Hintergrund die GitHub-Releases ab. Gibt es eine neuere Version, steht „Update X.Y.Z“ in der Statusleiste. Das lässt sich unter <b>Einstellungen › Allgemein › Updates</b> abschalten. Am Mac und unter Windows ersetzt sich die App dann selbst (Prüfsumme wird geprüft) und startet neu, sonst führt der Hinweis zur Release-Seite.</p>
<p>Alle Kurzbefehle und Eingabehilfen findest du in der App unter <b>Hilfe</b>.</p>'''))
    S.append(("plugins","Plugins",f'''<p>Eigene Befehle als kleine Skripte: Ordner mit <code>plugin.json</code> und einem Programm im Plugins-Ordner, danach <b>Plugins › Plugins neu laden</b>. Die komplette Anleitung für Entwickler mit Beispielen in Shell und Python steht auf der Seite <a href="plugins.html">Plugins</a>.</p>'''))
    S.append(("linux","Linux (Entwicklungsstand)",'''
<p>Notizbuch ist eine Mac-App. Unter Linux läuft sie als Entwicklungsstand: Notizen schreiben, ordnen und verschlüsseln geht, einige Teile fehlen noch.</p>
<h3>Bauen</h3>
<p>Voraussetzung ist <a href="https://rustup.rs">Rust</a> samt den üblichen Entwicklungspaketen für Fenster und Grafik (X11 oder Wayland, OpenGL).</p>
<pre><code>sh scripts/build-linux.sh</code></pre>
<p>Ergebnis: <code>dist/Notizbuch-vX.Y.Z-linux-x64.tar.gz</code> mit Programm, Symbol und <code>installieren.sh</code>. Entpacken und <code>sh installieren.sh</code> ausführen, dann erscheint die App im Anwendungsmenü. Die Notizen liegen in <code>~/.local/share/Notizbuch</code>. Eine fertige Schritt-für-Schritt-Anleitung steht unter <a href="installation.html#linux">Installieren</a>.</p>
<h3>Optionale Systemprogramme</h3>
<table><tr><th>Funktion</th><th>Programm</th></tr><tr><td>Rechtschreibprüfung</td><td><code>hunspell</code> mit Wörterbuch <code>de_DE</code> (und <code>en_US</code>)</td></tr><tr><td>Texterkennung in Bildern</td><td><code>tesseract</code> (deu, eng)</td></tr><tr><td>PDF-Seiten als Bilder, PDF-Suche</td><td><code>pdftoppm</code>, <code>pdftotext</code> (poppler-utils)</td></tr><tr><td>Drucken</td><td><code>lp</code> (CUPS), sonst <code>xdg-open</code></td></tr><tr><td>Tonaufnahme</td><td><code>arecord</code> (alsa-utils)</td></tr><tr><td>Wiedergabe mit Springen und Tempo</td><td><code>ffplay</code> (ffmpeg)</td></tr></table>
<pre><code>sudo apt install hunspell hunspell-de-de tesseract-ocr tesseract-ocr-deu poppler-utils cups-client alsa-utils ffmpeg</code></pre>
<h3>Was noch fehlt</h3>
<ul><li>Zwischenablage: Text und Bilder gehen, andere Formate nicht; Bildschirmfoto und Seitenvorschau fehlen.</li><li>Dock-Menü, <code>notizbuch://</code>-Links, „Öffnen mit“.</li></ul>
<p>Die Menüleiste und Kontextmenüs zeichnet die App unter Linux selbst. Verschlüsselte Dateien sind zwischen Mac und Linux austauschbar.</p>'''))
    S.append(("hilfe","Wenn etwas nicht klappt",f'''
<ul><li>Die Suche findet Text in einem Bild nicht? Die Texterkennung braucht nach dem Einfügen einen Moment.</li>
<li>Eine Seite fehlt? Schau in den Papierkorb, in die Tagessicherungen und in den Versionsverlauf.</li>
<li>Dateien fehlen? <b>Ablage › Bibliothek prüfen</b> meldet es.</li>
<li>Mehr in den <a href="faq.html">häufigen Fragen</a>.</li></ul>
<p>Fehler melden kannst du als <a href="{REPO}/issues/new/choose">Issue</a>. Nenne, was du getan hast, was passiert ist, was du erwartet hast und deine macOS-Version, aber hänge keine echten Notizen an.</p>'''))
    S.append(("onenote","Von OneNote wechseln",'''
<p>Notizbuch liest <b>keine</b> OneNote-Dateien (<code>.one</code>, <code>.onepkg</code>) direkt, weil dieses Format nicht offen dokumentiert ist und ein Import nicht zuverlässig wäre. Die Notizen kommen trotzdem hinüber, wenn du sie in OneNote in ein offenes Format exportierst und dann in Notizbuch importierst. Welche Wege dein OneNote anbietet, hängt von Version und System ab; die Menünamen können abweichen.</p>
<table><tr><th>Export in OneNote</th><th>Import in Notizbuch</th><th>Was ankommt</th></tr>
<tr><td><b>Word-Dokument</b> (<code>.docx</code>), je Seite oder Abschnitt</td><td>Ablage › Importieren, oder Datei auf das Fenster ziehen</td><td>Text, Überschriften, Listen, Tabellen. Bilder, Handschrift, Tags und Audio nicht.</td></tr>
<tr><td><b>Webseite</b> (<code>.mht</code> oder <code>.htm</code>)</td><td>wie oben</td><td>Titel, Text, Überschriften, Listen, Tabellen. Bilder nicht.</td></tr>
<tr><td><b>PDF</b></td><td>Einfügen › PDF-Ausdruck</td><td>Aussehen bleibt erhalten, du schreibst darauf. Der Text ist durchsuchbar, aber nicht bearbeitbar.</td></tr>
<tr><td><b>Markdown</b> über Werkzeuge anderer Anbieter</td><td>Ordner importieren</td><td>Text, Überschriften, Listen, Tabellen, Bilder, die im Ordner liegen. Prüfe das Werkzeug selbst; Notizbuch empfiehlt keines.</td></tr></table>
<ol class="steps"><li>In OneNote die Seiten oder Abschnitte exportieren (Datei › Exportieren), am besten als Word-Dokument.</li>
<li>In Notizbuch den Abschnitt wählen, in den die Seiten sollen, und <b>Ablage › Importieren</b> wählen. Mehrere Dateien auf einmal gehen.</li>
<li>Prüfe die wichtigsten Seiten. Was nicht ankommt (Bilder, Handschrift), holst du bei Bedarf aus dem PDF-Export dazu.</li></ol>
<div class="note">Die Exportdateien <code>.one</code> und <code>.onepkg</code> eignen sich nur zum Aufbewahren des Originals. OneNote und Microsoft sind Marken von Microsoft; Notizbuch ist unabhängig und steht in keiner Verbindung zu ihnen.</div>'''))
    toc = "".join(f'<a href="#{i}">{t}</a>' for i,t,_ in S) + '<a href="#fuer-entwickler">Für Entwickler</a>'
    content = "".join(f'<h2 id="{i}" data-search>{t}</h2><div data-search>{h}</div>' if False else f'<h2 id="{i}">{t}</h2>{h}' for i,t,h in S)
    body = pagehead("Anleitungen","Notizbuch Schritt für Schritt.","Die Bedienungsanleitung der App, erweitert um Beispiele und Tabellen. Dieselben Grundlagen findest du in der App unter „Hilfe“.") + f'''
<section style="padding-top:10px"><div class="wrap"><div class="doc">
<aside class="toc"><h4>Inhalt</h4>{toc}</aside>
<article class="prose">{content}</article></div></div></section>{dev_band()}{cta()}'''
    write("anleitungen.html","Anleitungen – Notizbuch","Bedienungsanleitung für Notizbuch: erste Schritte, Schreiben, Formeln, Tabellen, Zeichnen, Verschlüsseln, Sichern, Plugins und Kurzbefehle.",body)

def lizenzen():
    body = pagehead("Lizenzen","Lizenzen &amp; Danksagungen.","Notizbuch ist freie Software. Hier steht, was von anderen darin steckt und unter welchen Bedingungen.") + f'''
<section style="padding-top:10px"><div class="wrap narrow prose">
<h2 class="rv">Notizbuch selbst</h2>
<p class="rv">GNU General Public License 3 oder später. Den Text findest du in der Datei <a href="{REPO}/blob/main/LICENSE">LICENSE</a>; er liegt auch jedem Paket bei.</p>
<h2 class="rv">Schriften</h2>
<table class="rv"><tr><th>Schrift</th><th>Lizenz</th><th>Quelle</th></tr>
<tr><td><b>Inter</b> (Standardschrift für Notizen), © 2016 The Inter Project Authors, unverändert</td><td>SIL Open Font License 1.1</td><td><a href="https://github.com/rsms/inter">github.com/rsms/inter</a></td></tr>
<tr><td><b>KaTeX</b>-Schriften (Formelsatz)</td><td>SIL Open Font License 1.1</td><td><a href="https://github.com/KaTeX/KaTeX">github.com/KaTeX/KaTeX</a></td></tr></table>
<p class="muted rv">Die Schriften werden nur mitgeliefert und nicht einzeln verkauft. Diese Website lädt keine Schriften von Dritten; sie nutzt Systemschriften.</p>
<h2 class="rv">Code und Daten anderer</h2>
<p class="rv">Formel-Befehle, Seitenvorlagen, Farben und Formenerkennung sind aus <b>NoteCraft</b> (AlienTech Software, MIT-Lizenz) angepasst. Dazu kommen über 400 freie Rust-Bibliotheken (MIT, Apache-2.0, BSD, Zlib, Unicode und ähnliche, alle mit der GPL 3 vereinbar). Die vollständige, maschinell erzeugte Liste mit Lizenztexten steht in <a href="{REPO}/blob/main/THIRD-PARTY-LICENSES.md">THIRD-PARTY-LICENSES.md</a>, die kurze Übersicht in <a href="{REPO}/blob/main/NOTICE">NOTICE</a>. Beides liegt auch in jedem Paket und in der App unter Einstellungen › Sicherung › „Lizenzen und Danksagungen …“.</p>
<h2 class="rv">Programme des Systems</h2>
<p class="rv">Notizbuch liefert keine fremden Programme mit. Unter Linux nutzt es, falls vorhanden, <code>hunspell</code>, <code>tesseract</code>, Poppler, <code>lp</code>, <code>arecord</code>, <code>ffplay</code>; am Mac die Dienste des Systems (Rechtschreibung, Texterkennung, Druck).</p>
<h2 class="rv">Marken</h2>
<p class="rv">Alle genannten Produkt- und Firmennamen, zum Beispiel OneNote, Microsoft, Word, Excel, Windows, Apple, macOS, Mac, GitHub, Google, Cloudflare und Linux, sind Marken ihrer jeweiligen Inhaber. Notizbuch ist unabhängig und steht in keiner Verbindung zu diesen Firmen; sie unterstützen oder empfehlen es nicht. Namen werden nur genannt, um Dateiformate und Systeme sachlich zu beschreiben.</p>
</div></section>'''
    write("lizenzen.html","Lizenzen und Danksagungen – Notizbuch","Lizenzen, Schriften (Inter, KaTeX), Bibliotheken und Marken-Hinweise von Notizbuch.",body)

for f in (index,funktionen,formeln,sicherheit,download,installation,plugins,faq,neues,impressum,anleitungen,lizenzen,dev_pages): f()
print("fertig")
if MISSING:
    print("Fehlende englische Übersetzungen (i18n/en.json, Schlüssel = deutscher Text):", file=sys.stderr)
    for m in sorted(MISSING): print("  -", m.replace(VERSION,"{V}"), file=sys.stderr)
    sys.exit(1)
