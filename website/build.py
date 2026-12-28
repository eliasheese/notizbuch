#!/usr/bin/env python3
"""Erzeugt die statischen HTML-Seiten der Notizbuch-Website.
Aufruf im Ordner website/:  python3 build.py
Die fertigen .html-Dateien liegen im Repo; zum Hosten reicht der Ordner. build.py ist nur zum Bearbeiten."""
import html, os
REPO = "https://github.com/eliasheese/notizbuch"
VERSION = "1.0.0"
HERE = os.path.dirname(os.path.abspath(__file__))

NAV = [("index.html","Start"),("funktionen.html","Funktionen"),("formeln.html","Formeln"),
       ("sicherheit.html","Privatsphäre"),("anleitungen.html","Anleitungen"),("faq.html","FAQ")]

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
<meta property="og:title" content="{html.escape(title)}">
<meta property="og:description" content="{html.escape(desc)}">
<meta property="og:image" content="assets/icon.png">
<link rel="icon" type="image/png" href="assets/icon.png">
<link rel="apple-touch-icon" href="assets/icon.png">
<link rel="stylesheet" href="assets/style.css">
</head>
<body id="top">
<div class="aurora" aria-hidden="true"><i></i><i></i><i></i></div><div class="grain" aria-hidden="true"></div>
<header class="nav"><div class="wrap">
<a class="brand" href="index.html"><img src="assets/icon.png" alt="" width="30" height="30">Notizbuch</a>
<button class="burger" aria-label="Menü" aria-expanded="false">☰</button>
<nav>{nav}<a class="cta" href="download.html">Laden</a><button class="theme-toggle" aria-label="Hell/Dunkel wechseln">◐</button></nav>
</div></header>
<main class="page-in">
'''

def foot():
    return f'''</main>
<footer><div class="wrap">
<div class="cols">
<div><a class="brand" href="index.html" style="opacity:1"><img src="assets/icon.png" alt="" width="30" height="30">Notizbuch</a>
<p class="muted" style="margin-top:12px;max-width:290px">Deine Notizen auf dem Mac. Ohne Konto, ohne Cloud, ohne Werbung.</p></div>
<div><h4>Produkt</h4><a href="funktionen.html">Funktionen</a><a href="formeln.html">Formeleditor</a><a href="sicherheit.html">Privatsphäre</a><a href="download.html">Download</a></div>
<div><h4>Lernen</h4><a href="anleitungen.html">Anleitungen</a><a href="plugins.html">Plugins</a><a href="faq.html">Häufige Fragen</a><a href="changelog.html">Änderungen</a></div>
<div><h4>Projekt</h4><a href="{REPO}">GitHub</a><a href="{REPO}/issues/new/choose">Fehler melden</a><a href="{REPO}/blob/main/LICENSE">Lizenz (GPL 3)</a><a href="impressum.html">Impressum</a></div>
</div>
<div class="fine"><span>Notizbuch ist freie Software unter der GNU GPL 3 oder später.</span><span>Version {VERSION}</span></div>
<a class="to-top" href="#top" aria-label="Nach oben"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M5 12l7-7 7 7"/></svg>Nach oben</a>
</div></footer>
<script src="assets/site.js"></script>
</body></html>'''

def rv(i=0): return f'class="rv" style="--d:{i*0.07:.2f}s"'

def write(name, title, desc, body):
    with open(os.path.join(HERE,name),"w",encoding="utf-8") as f:
        f.write(head(title,desc,name)+body+foot())

def card(ic, t, p, chips=None, extra=""):
    c = "".join(f'<span class="chip">{x}</span>' for x in (chips or []))
    return f'<div class="card">{icon(ic)}<h3>{t}</h3><p>{p}</p>{f"<div class=chips>{c}</div>" if c else ""}{extra}</div>'

def cta():
    return f'''<section style="padding-top:0"><div class="wrap"><div class="cta-band rv">
<h2>Schreib los, wo du bist.</h2><p>Notizbuch ist kostenlos, quelloffen und liegt als einzelne App auf deinem Mac. Keine Anmeldung, kein Abo.</p>
<a class="btn primary" href="download.html">Notizbuch laden</a> <a class="btn ghost" href="anleitungen.html">Anleitungen lesen</a>
</div></div></section>'''

def pagehead(eyebrow,h,lead):
    return f'<section style="padding-bottom:30px"><div class="wrap center"><span class="eyebrow rv">{eyebrow}</span><h1 class="rv" style="--d:.07s;font-size:clamp(36px,5.4vw,64px)">{h}</h1><p class="lead rv" style="--d:.14s">{lead}</p></div></section>'

# ---------------------------------------------------------------- Start
def index():
    feats = [
     card("folder","Ordnen wie in OneNote","Notizbücher, Abschnitte, Seiten und Unterseiten. Favoriten, Farben, Seitenvorlagen und ein Papierkorb, der 60 Tage lang aufhebt.",["Unterseiten","Favoriten","Vorlagen"]),
     card("pen","Notizfelder frei platzieren","Klick irgendwohin und schreibe los. Jedes Notizfeld lässt sich am oberen Rand verschieben, Hilfslinien rasten ein.",["Überschriften","Listen","Aufgaben","Tags"]),
     card("sigma","Der Formeleditor","Formeln tippst du wie in OneNote, ohne LaTeX zu kennen. Dazu Funktionsgraphen, Kopfrechnen im Text und Gleichungen lösen.",["UnicodeMath","Graphen","Einheiten"]),
     card("brush","Zeichnen mit Gefühl","Stift, Bleistift, Marker, Radierer, Lineal und Geodreieck. Formen werden erkannt, Handschrift lässt sich in Text umwandeln.",["Lasso","Formenerkennung"]),
     card("search","Finden, was du suchst","Eine Suche über alle Notizen. Sie verzeiht Tippfehler und liest auch Text in Bildern. Suchen lassen sich merken.",["Tippfehler","Bildtext","Regex"]),
     card("lock","Abschnitte verschlüsseln","Mit Kennwort und AES-256. Bilder und Anhänge schließt der Schutz mit ein. Sperrt sich nach Inaktivität selbst.",["AES-256","Kein Konto"]),
    ]
    body = f'''
<section class="hero"><div class="wrap">
<img class="icon-big" src="assets/icon.png" alt="Notizbuch-Symbol" width="104" height="104">
<span class="eyebrow">Notizen für den Mac · Version {VERSION}</span>
<h1>Schreiben, rechnen, <span class="grad">zeichnen.</span><br>Alles bleibt bei dir.</h1>
<p class="lead">Notizbuch ist eine native Mac-App mit dem Aufbau von OneNote. Ohne Konto, ohne Cloud, ohne Werbung. Deine Notizen liegen als Dateien auf deinem Rechner.</p>
<div class="actions"><a class="btn primary" href="download.html">Für macOS laden</a><a class="btn ghost" href="funktionen.html">Funktionen ansehen</a></div>
<small>Kostenlos und quelloffen (GPL 3) · Apple Silicon (M1 oder neuer)</small>
<div class="shot"><div class="dots"><b></b><b></b><b></b></div><div class="frame"><img src="assets/screenshot.png" alt="Notizbuch mit Notizbüchern, Abschnitten, Seitenliste und einer Seite mit Text, Tabelle, Zeichnung und Formel" width="2880" height="1800"></div></div>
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
  card("eye","Vertraut","Notizbücher › Abschnitte › Seiten, Notizfelder frei auf der Seite. Wer OneNote kennt, findet sich sofort zurecht."),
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
    write("index.html","Notizbuch – Notizen für den Mac, privat und ohne Cloud","Notizbuch ist eine native Mac-App im Aufbau von OneNote: schreiben, rechnen, zeichnen, Formeln setzen. Ohne Konto, ohne Cloud, quelloffen.",body)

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
     ("table","Tabellen","Mit Excel-artigen Formeln",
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
      ["Export als PDF (mit unsichtbarer Textebene), Markdown, Webseite, Text, Bild, Word, ZIP","Import von Word, Excel, HTML, Markdown, Text, Bildern, PDF und ganzen Ordnern","Sicherung samt Bildern und Anhängen als ZIP","Drucken mit ⌘P","Bibliothek prüfen: meldet fehlende Dateien"]),
     ("keyboard","Bedienung","Für alle zugänglich",
      ["Vollständig per Tastatur: Fokusring, sinnvolle Tab-Reihenfolge","VoiceOver-Namen für Bedienelemente","Kontrast und reduzierte Bewegung","Eigene Kurzbefehle in den Einstellungen","Oberfläche auf Deutsch und Englisch","Helles und dunkles Aussehen"]),
    ]
    secs = ""
    for i,(ic,t,sub,items) in enumerate(groups):
        lis = "".join(f"<li>{x}</li>" for x in items)
        secs += f'<div class="card rv" id="{t.lower().replace(" ","-").replace("ö","oe").replace("ü","ue")}" style="--d:{(i%2)*.07:.2f}s">{icon(ic)}<h3>{t}</h3><p style="margin-bottom:12px"><i>{sub}</i></p><ul style="margin:0;padding-left:1.2em;color:var(--muted);font-size:15.5px">{lis}</ul></div>'
    body = pagehead("Funktionen","Alles, was drinsteckt.","Eine App, die Notizen, Rechnen, Zeichnen und Verschlüsseln unter einem Dach vereint, so leise, dass du sie vergisst.") + f'''
<section style="padding-top:20px"><div class="wrap"><div class="grid g2">{secs}</div></div></section>
<section style="padding-top:0"><div class="wrap narrow"><div class="note rv"><b>Ehrlich gesagt:</b> Notizbuch ist ein junges Projekt. Was noch fehlt, steht offen in der <a href="{REPO}/issues">Aufgabenliste</a>: unter anderem Skins, Windows- und vollständige Linux-Unterstützung. Nicht geplant sind Echtzeit-Zusammenarbeit, ein eigener Sync-Server und eine iPhone-App.</div></div></section>
{cta()}'''
    write("funktionen.html","Funktionen – Notizbuch","Alle Funktionen von Notizbuch: ordnen, schreiben, rechnen, zeichnen, finden, schützen und weitergeben.",body)

# ---------------------------------------------------------------- Formeln
def formeln():
    body = pagehead("Der Formeleditor","Formeln tippen wie in OneNote.","Kein LaTeX nötig. Du schreibst, was du meinst, Notizbuch setzt es sauber.") + f'''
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
<p class="rv">Zellen, die mit <code>=</code> beginnen, rechnen wie in Excel. Zellen heißen A1, B2, Bereiche <code>A1:B3</code>, Argumente trennt <code>;</code>, das Dezimalzeichen ist das Komma.</p>
<table class="rv"><tr><th>Gruppe</th><th>Funktionen</th></tr>
<tr><td>Summen und Zählen</td><td>SUMME, PRODUKT, MITTELWERT, MIN, MAX, MEDIAN, ANZAHL, ANZAHL2, STABW, VARIANZ, KGRÖSSTE, KKLEINSTE</td></tr>
<tr><td>Bedingt</td><td>SUMMEWENN, ZÄHLENWENN, MITTELWERTWENN</td></tr>
<tr><td>Runden und Mathe</td><td>RUNDEN, AUFRUNDEN, ABRUNDEN, GANZZAHL, ABS, VORZEICHEN, WURZEL, POTENZ, REST, PI, EXP, LN, LOG10, SIN, COS, TAN</td></tr>
<tr><td>Logik</td><td>WENN, UND, ODER, NICHT, WENNFEHLER, ISTZAHL, ISTTEXT, ISTLEER, ISTFEHLER, WAHR, FALSCH</td></tr>
<tr><td>Text</td><td>LÄNGE, GROSS, KLEIN, GLÄTTEN, LINKS, RECHTS, TEIL, VERKETTEN (oder <code>&amp;</code>)</td></tr>
<tr><td>Suchen</td><td>SVERWEIS, INDEX, ZEILEN, SPALTEN</td></tr></table>
<p class="muted rv">Operatoren: <code>+ - * / ^ &amp; = &lt;&gt; &lt; &gt; &lt;= &gt;=</code> und <code>%</code>. Englische Namen (SUM, IF, ROUND …) gelten auch. Fehler zeigen sich wie in Excel: <code>#DIV/0!</code>, <code>#WERT!</code>, <code>#NAME?</code>, <code>#BEZUG!</code>, <code>#ZAHL!</code>, <code>#NV</code>.</p></div></section>
{cta()}'''
    write("formeln.html","Formeleditor und Rechnen – Notizbuch","Formeln tippen wie in OneNote, Kopfrechnen im Text, Einheiten, Gleichungen, Funktionsgraphen und Tabellenformeln in Notizbuch.",body)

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
    body = pagehead("Download",f"Notizbuch {VERSION} laden.","Kostenlos, ohne Anmeldung. Für macOS gibt es die fertige App, die anderen Systeme befinden sich im Aufbau.") + f'''
<section style="padding-top:20px"><div class="wrap"><div class="dl">
<div class="card rv" data-os="mac"><span class="badge ok">Fertig</span>{icon("cmd")}<h3>macOS</h3><p>Apple Silicon (M1 und neuer). Lade die ZIP-Datei <code>Notizbuch-v{VERSION}-arm64.zip</code>, entpacke sie und ziehe <code>Notizbuch.app</code> in „Programme“.</p><a class="btn primary" href="{REPO}/releases/latest" id="oslabel">Für macOS laden</a></div>
<div class="card rv" data-os="linux" style="--d:.08s"><span class="badge dev">Entwicklungsstand</span>{icon("keyboard")}<h3>Linux</h3><p>Läuft mit Einschränkungen: Notizen schreiben, ordnen und verschlüsseln geht, einiges fehlt noch. Selbst bauen mit <code>sh scripts/build-linux.sh</code>.</p><a class="btn ghost" href="anleitungen.html#linux">Anleitung zum Bauen</a></div>
<div class="card rv" data-os="win" style="--d:.16s"><span class="badge soon">In Planung</span>{icon("globe")}<h3>Windows</h3><p>Windows-Unterstützung steht auf der Aufgabenliste. Es gibt noch keine fertige App.</p><a class="btn ghost" href="{REPO}/issues/179">Stand verfolgen</a></div>
</div>
<div class="note rv" style="margin-top:34px"><b>Hinweis:</b> iPhone und iPad werden nicht unterstützt. Auf einem Intel-Mac lässt sich die App mit etwas Rust-Erfahrung selbst bauen, getestet ist das nicht.</div></div></section>

<section style="padding-top:0"><div class="wrap narrow"><h2 class="rv">Installieren, Schritt für Schritt</h2>
<ol class="steps prose rv">
<li><b>Laden.</b> Auf der <a href="{REPO}/releases">Releases-Seite</a> die Datei <code>Notizbuch-vX.Y.Z-arm64.zip</code> der neuesten Version laden und entpacken.</li>
<li><b>Verschieben.</b> <code>Notizbuch.app</code> in den Ordner „Programme“ ziehen.</li>
<li><b>Erster Start.</b> Per <b>Rechtsklick › Öffnen</b> starten und die Rückfrage bestätigen. Die App ist nicht bei Apple notarisiert, weil dafür ein kostenpflichtiges Entwicklerkonto nötig wäre. macOS fragt deshalb einmalig nach.</li>
<li><b>Loslegen.</b> ⌘N legt die erste Seite an. Gespeichert wird automatisch.</li></ol>

<h2 class="rv" style="margin-top:56px">Selbst bauen (immer der neueste Stand)</h2>
<p class="rv">Installiere einmalig <a href="https://rustup.rs">Rust</a>, klone das Repo und führe im Ordner aus:</p>
<pre class="rv"><code>sh scripts/lokal-aktualisieren.sh</code></pre>
<p class="rv">Das Skript holt den neuesten Stand, führt die Tests aus, baut die App, legt sie nach „Programme“ und startet sie. Beende Notizbuch vorher mit ⌘Q, deine Notizen bleiben unberührt. Nur bauen, ohne zu installieren: <code>sh scripts/build-mac.sh</code>.</p>

<h2 class="rv" style="margin-top:56px">Aktualisieren</h2>
<p class="rv">Notizbuch beenden (⌘Q), dann entweder das Skript oben ausführen oder die neue Version von der Releases-Seite laden und die alte App ersetzen. Deine Notizen liegen in einem eigenen Ordner und bleiben dabei unberührt.</p></div></section>
{cta()}'''
    write("download.html","Download – Notizbuch","Notizbuch für macOS laden. Kostenlos und quelloffen. Linux als Entwicklungsstand, Windows in Planung.",body)

# ---------------------------------------------------------------- Plugins
def plugins():
    body = pagehead("Erweitern","Plugins: eigene Befehle in Minuten.","Ein Plugin ist ein Ordner mit einer kleinen Beschreibung und einem Skript. Mehr braucht es nicht.") + f'''
<section style="padding-top:20px"><div class="wrap narrow prose">
<h2 class="rv">So sieht ein Plugin aus</h2>
<pre class="rv"><code>plugins/woerter/plugin.json
plugins/woerter/zaehlen.sh      (ausführbar: chmod +x)</code></pre>
<p class="rv"><code>plugin.json</code>:</p>
<pre class="rv"><code>{{
  "name": "Wörter",
  "beschreibung": "Zählt Wörter der Seite",
  "befehle": [
    {{ "titel": "Wörter zählen", "start": "zaehlen.sh", "eingabe": "seite", "ausgabe": "status" }}
  ]
}}</code></pre>
<p class="rv"><code>zaehlen.sh</code>:</p>
<pre class="rv"><code>#!/bin/sh
echo "$(wc -w) Wörter"</code></pre>

<h2 class="rv">Schritt für Schritt</h2>
<ol class="steps rv">
<li>Menü <b>Plugins › Plugins-Ordner öffnen</b> und dort einen Unterordner anlegen, z. B. <code>woerter</code>.</li>
<li><code>plugin.json</code> und das Skript hineinlegen und das Skript ausführbar machen: <code>chmod +x zaehlen.sh</code>.</li>
<li><b>Plugins › Plugins neu laden.</b> Der Befehl erscheint im Menü Plugins.</li>
<li>Beim ersten Start fragt Notizbuch nach, ob du dem Plugin vertraust.</li></ol>

<h2 class="rv">Referenz</h2>
<table class="rv"><tr><th>Feld</th><th>Werte</th></tr>
<tr><td><code>eingabe</code></td><td><code>seite</code> (Titel und Text der Seite), <code>auswahl</code> (gewähltes Feld oder Absatz) oder <code>keine</code>. Der Text kommt auf stdin.</td></tr>
<tr><td><code>ausgabe</code></td><td><code>status</code> (erste Zeile in der Statusleiste), <code>einfuegen</code> (neues Notizfeld mit der ganzen Ausgabe) oder <code>zwischenablage</code>.</td></tr>
<tr><td><code>start</code></td><td>Pfad innerhalb des Plugin-Ordners, kein <code>..</code>, kein absoluter Pfad.</td></tr>
<tr><td>Grenzen</td><td>Das Programm läuft im Plugin-Ordner, höchstens 15 Sekunden, mit höchstens 1 MB Ausgabe.</td></tr>
<tr><td>Umgebung</td><td><code>NOTIZBUCH_PLUGIN</code> enthält den Namen des Plugins.</td></tr></table>

<div class="note warn rv"><b>Sicherheit:</b> Ein Plugin ist ein gewöhnliches Programm und läuft mit den Rechten des Nutzers. Notizbuch fragt vor dem ersten Start je Plugin. Bei geschützten Abschnitten bekommt ein Plugin den entschlüsselten Text der geöffneten Seite, sobald der Abschnitt entsperrt ist. Starte nur Plugins, denen du vertraust.</div>
</div></section>{cta()}'''
    write("plugins.html","Plugins – Notizbuch","Eigene Befehle für Notizbuch als einfache Skripte: Aufbau der plugin.json, Ein- und Ausgabe, Sicherheit.",body)

# ---------------------------------------------------------------- FAQ
FAQ = [
 ("Installation",[
  ("macOS sagt, die App stamme von einem nicht verifizierten Entwickler.","Notizbuch ist nicht bei Apple notarisiert, dafür wäre ein kostenpflichtiges Entwicklerkonto nötig. Einmalig mit <b>Rechtsklick › Öffnen</b> starten und bestätigen. Danach startet die App normal."),
  ("Läuft Notizbuch auf einem Intel-Mac?","Die fertigen Apps sind für Apple Silicon (M1 und neuer). Auf einem Intel-Mac lässt sich die App mit etwas Rust-Erfahrung selbst bauen, getestet ist das nicht."),
  ("Gibt es Notizbuch für Windows, Linux, iPhone oder iPad?","Linux läuft als Entwicklungsstand mit Lücken (siehe <a href=\"anleitungen.html#linux\">Anleitung</a>), Windows ist geplant. Eine App für iPhone oder iPad gibt es nicht."),
  ("Wie aktualisiere ich?","Notizbuch beenden (⌘Q) und <code>sh scripts/lokal-aktualisieren.sh</code> ausführen oder die neue Version von der Releases-Seite laden. Deine Notizen bleiben dabei unberührt.")]),
 ("Daten",[
  ("Wo liegen meine Notizen?","In <code>~/Library/Application Support/Notizbuch/</code>. Im Finder: <b>Gehe zu › Gehe zum Ordner…</b> und den Pfad einfügen."),
  ("Werden meine Notizen irgendwo hochgeladen?","Nein. Notizbuch hat keinen Server, kein Konto und keine Verbindung ins Netz für deine Notizen."),
  ("Wie ziehe ich auf einen neuen Mac um?","Entweder den Ordner <code>Notizbuch</code> aus <code>Application Support</code> kopieren (Notizbuch vorher beenden) oder <b>Ablage › Sicherung mit Bildern und Anhängen (ZIP) …</b> erstellen und auf dem neuen Mac über <b>Sicherung importieren …</b> einlesen."),
  ("Ich habe eine Seite aus Versehen gelöscht.","Sie liegt 60 Tage im Papierkorb. Außerdem gibt es täglich eine Sicherung (<b>Ablage › Automatische Sicherungen zeigen</b>) und den Versionsverlauf der Seite."),
  ("Kann ich Notizen aus OneNote übernehmen?","Ein direkter Import aus OneNote ist nicht vorgesehen. Exportiere dort als PDF oder Text, Texte lassen sich in Notizbuch einfügen. Notizbuch selbst importiert Word, Excel, HTML, Markdown, Text, Bilder, PDF und Ordner.")]),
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

# ---------------------------------------------------------------- Changelog
def changelog():
    body = pagehead("Änderungen","Was sich getan hat.",f"Von der ersten Version bis {VERSION}. Das vollständige Änderungsprotokoll steht im <a href=\"{REPO}/blob/main/CHANGELOG.md\">Projekt</a>.") + f'''
<section style="padding-top:10px"><div class="wrap narrow"><div class="timeline prose">
<div class="it rv"><span class="eyebrow">19.12.2026</span><h2 style="margin-top:0;font-size:32px">Version 1.0.0</h2>
<p class="muted">Seit 0.1.0 sind rund 250 Änderungen hinzugekommen.</p>
<h3>Neu</h3><ul>
<li>Kennwort für die ganze Bibliothek; geschützte Abschnitte schließen Bilder und Anhänge ein</li>
<li>Notizbuch als lokales Git-Repository führen, einzelne Abschnitte zum Zurückholen sichern</li>
<li>Tabellen mit Excel-artigen Formeln, verbundenen Zellen, Farben nach Wert und Diagrammen</li>
<li>Rechnen im Text mit Variablen und Einheiten, Gleichungen lösen, besondere Punkte im Graphen</li>
<li>Formeln nummerieren und darauf verweisen, Lieblingsformeln, LaTeX einsetzen</li>
<li>Zeichnen: Lineal, Geodreieck, Lasso-Werkzeuge, Teilradierer, mehr Formen, eigene Stifte, Handschrift in Text</li>
<li>Mehrere Notizfelder markieren, Hilfslinien, Einbetten von Seiten, Pfeile, Ablaufdiagramme, Mindmap, Verknüpfungsgraph, Fußnoten, Codeblöcke, Inhaltsverzeichnis</li>
<li>Videos und Websites auf der Seite, Tonaufnahme mit Spulen und Tempo, Vorschau für Anhänge, QR-Codes</li>
<li>Seiten in Tabs, geteilte Ansicht, zweites Fenster, Befehlspalette, gemerkte Suchen, Suchfilter, reguläre Ausdrücke</li>
<li>Menüleisten-Symbol, Dock-Menü, <code>notizbuch://</code>-Links, Präsentationsmodus</li>
<li>Volle Tastaturbedienung, VoiceOver-Namen, Kontrast und reduzierte Bewegung</li>
<li>Oberfläche auch auf Englisch</li>
<li>Import von Word, Excel, HTML, Markdown, Text, Bildern, PDF und Ordnern; Export nach Word, PDF, PNG und ZIP</li>
<li>Linux-Entwicklungsstand und Plugins aus eigenen Ordnern</li></ul>
<h3>Geändert</h3><ul><li>Menüs übersichtlicher gruppiert</li><li>Deutlich weniger Arbeit je Bild, schnellere Seitenliste</li><li>Register in den Einstellungen ein- und ausblendbar</li><li>Geschützte Abschnitte sperren sich nach Inaktivität selbst</li></ul>
<h3>Behoben</h3><ul><li>Tab-Reihenfolge und Fokusring, Video-Versatz und Absturz, Zoom um den Mauszeiger, Seitenversionen und Papierkorb, Tabellenfehler und weitere Kleinigkeiten</li></ul></div>
<div class="it rv"><span class="eyebrow">17.12.2026</span><h2 style="margin-top:0;font-size:32px">Version 0.1.0</h2><p>Erste Version: Notizbücher, Abschnitte, Seiten, Formeleditor, Zeichnen, Suche, verschlüsselte Abschnitte, Export.</p></div>
</div></div></section>{cta()}'''
    write("changelog.html","Änderungen – Notizbuch","Änderungsprotokoll von Notizbuch von Version 0.1.0 bis 1.0.0.",body)

# ---------------------------------------------------------------- Impressum
def impressum():
    body = pagehead("Rechtliches","Impressum und Datenschutz","Platzhalter für den Betreiber dieser Website.") + f'''
<section style="padding-top:10px"><div class="wrap narrow prose">
<div class="note warn rv"><b>Bitte vor dem Veröffentlichen ausfüllen.</b> Wer eine Website in Deutschland betreibt, braucht in der Regel ein Impressum mit Namen und ladungsfähiger Anschrift. Diese Seite enthält bewusst keine erfundenen Angaben.</div>
<h2 class="rv">Angaben nach § 5 DDG</h2><p class="rv">[Name]<br>[Straße und Hausnummer]<br>[PLZ Ort]<br>[E-Mail-Adresse]</p>
<h2 class="rv">Datenschutz</h2>
<p class="rv">Diese Website ist rein statisch. Sie setzt keine Cookies, bindet keine externen Schriften, Skripte oder Tracker ein und sendet selbst keine Daten an Dritte. Lediglich die Einstellung für helles oder dunkles Aussehen speichert der Browser lokal (<code>localStorage</code>), sie verlässt dein Gerät nicht. Der Webserver, auf dem die Seite liegt, kann technisch bedingt Zugriffsdaten (z. B. IP-Adresse) protokollieren; ergänze dazu die Angaben deines Hosters. Links zu GitHub führen auf Seiten Dritter.</p>
<p class="rv">Die App Notizbuch selbst überträgt keine Notizen und legt kein Konto an.</p>
<h2 class="rv">Lizenz</h2><p class="rv">Notizbuch steht unter der <a href="{REPO}/blob/main/LICENSE">GNU General Public License 3</a> oder später. Fremde Anteile (NoteCraft unter MIT, KaTeX-Schriften unter OFL, Rust-Bibliotheken) sind in <a href="{REPO}/blob/main/NOTICE">NOTICE</a> aufgeführt. Apple, macOS, Mac und OneNote sind Marken der jeweiligen Inhaber; Notizbuch ist unabhängig und steht in keiner Verbindung zu ihnen.</p>
</div></section>'''
    write("impressum.html","Impressum – Notizbuch","Impressum und Datenschutz der Notizbuch-Website.",body)

# ---------------------------------------------------------------- Anleitungen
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
<p>Zellen, die mit <code>=</code> beginnen, rechnen wie in Excel, zum Beispiel <code>=SUMME(A1:A3)</code>. Zellen heißen A1, B2, Bereiche <code>A1:B3</code>, Argumente trennt <code>;</code>, das Dezimalzeichen ist das Komma. Texte stehen in <code>"…"</code>.</p>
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
<li><b>Ablage › Sicherung mit Bildern und Anhängen (ZIP) …</b> nimmt alles mit, zum Beispiel für den Umzug auf einen anderen Mac. Eingelesen wird sie mit <b>Sicherung importieren …</b>.</li>
<li><b>Ablage › Bibliothek prüfen</b> meldet fehlende Dateien.</li>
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
<p>Alle Kurzbefehle und Eingabehilfen findest du in der App unter <b>Hilfe</b>.</p>'''))
    S.append(("plugins","Plugins",f'''<p>Eigene Befehle als kleine Skripte: Ordner mit <code>plugin.json</code> und einem Programm im Plugins-Ordner, danach <b>Plugins › Plugins neu laden</b>. Die komplette Anleitung mit Beispiel steht auf der Seite <a href="plugins.html">Plugins</a>.</p>'''))
    S.append(("linux","Linux (Entwicklungsstand)",'''
<p>Notizbuch ist eine Mac-App. Unter Linux läuft sie als Entwicklungsstand: Notizen schreiben, ordnen und verschlüsseln geht, einige Teile fehlen noch.</p>
<h3>Bauen</h3>
<p>Voraussetzung ist <a href="https://rustup.rs">Rust</a> samt den üblichen Entwicklungspaketen für Fenster und Grafik (X11 oder Wayland, OpenGL).</p>
<pre><code>sh scripts/build-linux.sh</code></pre>
<p>Ergebnis: <code>dist/notizbuch-linux.tar.gz</code> mit dem Programm und einer <code>.desktop</code>-Datei. Entpacken, <code>notizbuch</code> starten, die <code>.desktop</code>-Datei nach <code>~/.local/share/applications/</code> kopieren, damit die App im Anwendungsmenü erscheint.</p>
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
    toc = "".join(f'<a href="#{i}">{t}</a>' for i,t,_ in S)
    content = "".join(f'<h2 id="{i}" data-search>{t}</h2><div data-search>{h}</div>' if False else f'<h2 id="{i}">{t}</h2>{h}' for i,t,h in S)
    body = pagehead("Anleitungen","Notizbuch Schritt für Schritt.","Die Bedienungsanleitung der App, erweitert um Beispiele und Tabellen. Dieselben Grundlagen findest du in der App unter „Hilfe“.") + f'''
<section style="padding-top:10px"><div class="wrap"><div class="doc">
<aside class="toc"><h4>Inhalt</h4>{toc}</aside>
<article class="prose">{content}</article></div></div></section>{cta()}'''
    write("anleitungen.html","Anleitungen – Notizbuch","Bedienungsanleitung für Notizbuch: erste Schritte, Schreiben, Formeln, Tabellen, Zeichnen, Verschlüsseln, Sichern, Plugins und Kurzbefehle.",body)

for f in (index,funktionen,formeln,sicherheit,download,plugins,faq,changelog,impressum,anleitungen): f()
print("fertig")
