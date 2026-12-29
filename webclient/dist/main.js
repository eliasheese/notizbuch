// Browser-Teil des Live-Webservers: Netzwerk, Eingabe, Zwischenablage, Upload/Download.
// Das Bild selbst malt der Wasm-Renderer (notizbuch_web.js); gerechnet wird am Host.
import init, { Renderer } from "./notizbuch_web.js";

const canvas = document.getElementById("c");
const ime = document.getElementById("ime");
const overlay = document.getElementById("overlay");
const toast = document.getElementById("toast");
const MOD = (e) => (e.ctrlKey ? 1 : 0) | (e.shiftKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
const MIN_W = 900; // Die App ist für mindestens 900 pt Breite gebaut; schmaler wird verkleinert gezeichnet (wie am Host).
const isMac = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

let ws = null, renderer = null, sid = 0, dirty = false, retry = 0;
const send = (m) => { if (ws && ws.readyState === 1) ws.send(JSON.stringify(m)); };
const size = () => ({ w: window.innerWidth, h: window.innerHeight, dpr: window.devicePixelRatio || 1 });
const sendSize = () => { const s = size(); send({ t: "size", ...s, mac: isMac, dark: matchMedia("(prefers-color-scheme: dark)").matches }); };

function showToast(html, ms = 6000) {
  toast.innerHTML = html; toast.hidden = false;
  clearTimeout(showToast.t); showToast.t = setTimeout(() => (toast.hidden = true), ms);
}
const esc = (s) => s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

function paintSoon() {
  if (dirty) return; dirty = true;
  requestAnimationFrame(() => { dirty = false; const s = size(); renderer.paint(s.w, s.h, s.dpr, Math.min(1, s.w / MIN_W)); });
}

function connect() {
  ws = new WebSocket((location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/ws");
  ws.binaryType = "arraybuffer";
  ws.onopen = () => { retry = 0; overlay.hidden = true; sendSize(); };
  ws.onmessage = (ev) => {
    if (typeof ev.data !== "string") {
      try { renderer.apply(new Uint8Array(ev.data)); paintSoon(); } catch (e) { console.error(e); }
      return;
    }
    const m = JSON.parse(ev.data);
    switch (m.t) {
      case "hello": sid = m.id; break;
      case "cursor": canvas.style.cursor = m.c; break;
      case "copy": copyText(m.s); break;
      case "open": window.open(m.url, "_blank", "noopener,noreferrer"); break;
      case "note": showToast(esc(m.s)); break;
      case "download": {
        showToast(`<a href="${esc(m.url)}" download="${esc(m.name)}">${esc(m.name)} herunterladen</a>`, 20000);
        const a = document.createElement("a"); a.href = m.url; a.download = m.name; document.body.appendChild(a); a.click(); a.remove();
        break;
      }
      case "upload": askUpload(m); break;
    }
  };
  ws.onclose = () => {
    overlay.innerHTML = '<div class="box">Verbindung getrennt. Verbinde neu …</div>'; overlay.hidden = false;
    setTimeout(connect, Math.min(5000, 500 * ++retry));
  };
}

function copyText(s) {
  const fallback = () => { ime.value = s; ime.select(); document.execCommand("copy"); ime.value = ""; };
  if (navigator.clipboard && window.isSecureContext) navigator.clipboard.writeText(s).catch(fallback); else fallback();
}

function askUpload(m) {
  overlay.innerHTML = '<div class="box"><p>Notizbuch möchte eine Datei von diesem Gerät.</p><input type="file" id="f" hidden><button id="pick">Datei wählen …</button><button class="plain" id="no">Abbrechen</button></div>';
  overlay.hidden = false;
  const f = document.getElementById("f");
  f.accept = (m.accept || []).join(","); f.multiple = !!m.multiple;
  document.getElementById("pick").onclick = () => f.click();
  document.getElementById("no").onclick = () => { overlay.hidden = true; send({ t: "upload_cancel" }); };
  f.onchange = async () => {
    overlay.innerHTML = '<div class="box">Lade hoch …</div>';
    try {
      for (const file of f.files) {
        const r = await fetch(`/upload?sid=${sid}&id=${m.id}&name=${encodeURIComponent(file.name)}`, { method: "POST", body: file });
        if (!r.ok) throw new Error(await r.text());
      }
      send({ t: "uploaded", id: m.id });
    } catch (e) { showToast("Upload fehlgeschlagen: " + esc(String(e.message || e))); send({ t: "upload_cancel" }); }
    overlay.hidden = true;
  };
}

// ---------- Eingabe
const pos = (e) => { const r = canvas.getBoundingClientRect(); return { x: e.clientX - r.left, y: e.clientY - r.top }; };

// Berührung: ein Finger wirkt wie die Maus (zeichnen, markieren). Zwei Finger scrollen (beide Richtungen) und
// zoomen (Pinch); dabei wird der erste Finger wie ein Loslassen behandelt, der Rest der Geste bleibt wirkungslos.
const touches = new Map();
let gesture = null, ignoreTouch = false;
const pair = () => [...touches.values()].slice(0, 2);
const centre = ([a, b]) => ({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, d: Math.hypot(a.x - b.x, a.y - b.y) });
function touchDown(e) {
  touches.set(e.pointerId, { x: e.clientX, y: e.clientY, first: pos(e), m: MOD(e) });
  if (touches.size === 2 && !gesture) {
    const first = [...touches.values()][0];
    if (!ignoreTouch) send({ t: "button", ...first.first, b: 0, down: false, m: first.m });
    gesture = centre(pair()); ignoreTouch = true; return true;
  }
  return ignoreTouch;
}
function touchMove(e) {
  const t = touches.get(e.pointerId); if (!t) return ignoreTouch;
  t.x = e.clientX; t.y = e.clientY;
  if (gesture && touches.size >= 2) {
    const c = centre(pair());
    const dx = c.x - gesture.x, dy = c.y - gesture.y;
    if (dx || dy) send({ t: "wheel", dx: -dx, dy: -dy, m: 0 });
    if (gesture.d > 8 && c.d > 8 && Math.abs(c.d / gesture.d - 1) > 0.003) send({ t: "zoom", f: c.d / gesture.d });
    gesture = c;
  }
  return ignoreTouch;
}
function touchUp(e) {
  touches.delete(e.pointerId);
  if (touches.size < 2) gesture = null;
  const skip = ignoreTouch;
  if (touches.size === 0) ignoreTouch = false;
  return skip;
}
canvas.addEventListener("pointerdown", (e) => {
  canvas.setPointerCapture(e.pointerId); ime.focus({ preventScroll: true });
  e.preventDefault();
  if (e.pointerType === "touch" && touchDown(e)) return;
  send({ t: "button", ...pos(e), b: e.button, down: true, m: MOD(e) });
});
canvas.addEventListener("pointerup", (e) => {
  e.preventDefault();
  if (e.pointerType === "touch" && touchUp(e)) return;
  send({ t: "button", ...pos(e), b: e.button, down: false, m: MOD(e) });
});
canvas.addEventListener("pointercancel", (e) => {
  if (e.pointerType === "touch" && touchUp(e)) return;
  send({ t: "button", ...pos(e), b: e.button, down: false, m: MOD(e) });
});
canvas.addEventListener("pointermove", (e) => {
  if (e.pointerType === "touch" && touchMove(e)) return;
  // Beim Zeichnen jede Zwischenstelle schicken, sonst nur die letzte.
  const list = e.buttons && e.getCoalescedEvents ? e.getCoalescedEvents() : [e];
  for (const c of list.length ? list : [e]) send({ t: "move", ...pos(c) });
});
canvas.addEventListener("pointerleave", (e) => { if (!e.buttons) send({ t: "leave" }); });
canvas.addEventListener("contextmenu", (e) => e.preventDefault());
canvas.addEventListener("wheel", (e) => {
  const k = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? window.innerHeight : 1;
  send({ t: "wheel", dx: e.deltaX * k, dy: e.deltaY * k, m: MOD(e) }); e.preventDefault();
}, { passive: false });

const PASS = new Set(["F5", "F11", "F12"]);
function onKey(e, down) {
  if (e.isComposing || PASS.has(e.key)) return;
  const cmd = isMac ? e.metaKey : e.ctrlKey;
  // ⌘V soll das Einfügen-Ereignis des Browsers auslösen (liefert den Text der Zwischenablage).
  if (cmd && e.key.toLowerCase() === "v") return;
  const printable = e.key.length === 1 && !e.ctrlKey && !e.metaKey;
  if (!printable || e.key === " ") e.preventDefault();
  send({ t: "key", k: e.key, down, rep: e.repeat, m: MOD(e) });
  // Leertaste: erzeugt kein Eingabeereignis (wir unterdrücken die Standardaktion), also Text selbst schicken.
  if (down && e.key === " " && !e.ctrlKey && !e.metaKey) send({ t: "text", s: " " });
}
ime.addEventListener("keydown", (e) => onKey(e, true));
ime.addEventListener("keyup", (e) => onKey(e, false));
ime.addEventListener("input", (e) => { if (!e.isComposing && ime.value) { send({ t: "text", s: ime.value }); ime.value = ""; } });
ime.addEventListener("compositionend", (e) => { if (e.data) send({ t: "text", s: e.data }); ime.value = ""; });
ime.addEventListener("paste", (e) => {
  e.preventDefault();
  const s = e.clipboardData.getData("text/plain");
  if (s) return send({ t: "paste", s });
  // Ein Bild aus der Zwischenablage (Screenshot, kopiertes Bild): als Upload mit der Kennung 0, der Host setzt es ein.
  const item = [...(e.clipboardData.items || [])].find((i) => i.kind === "file" && i.type.startsWith("image/"));
  const file = item && item.getAsFile();
  if (!file) return;
  const ext = (file.type.split("/")[1] || "png").replace(/[^a-z0-9]/gi, "");
  fetch(`/upload?sid=${sid}&id=0&name=${encodeURIComponent("einfuegen." + ext)}`, { method: "POST", body: file })
    .then(async (r) => { if (!r.ok) throw new Error(await r.text()); })
    .catch((err) => showToast("Bild einfügen fehlgeschlagen: " + esc(String(err.message || err))));
});
ime.addEventListener("copy", (e) => e.preventDefault());
window.addEventListener("focus", () => send({ t: "focus", on: true }));
window.addEventListener("blur", () => send({ t: "focus", on: false }));
window.addEventListener("resize", () => { sendSize(); });
document.addEventListener("keydown", (e) => { if (document.activeElement !== ime && !PASS.has(e.key)) ime.focus({ preventScroll: true }); });
setInterval(() => send({ t: "ping" }), 10000);

await init();
renderer = new Renderer(canvas);
ime.focus({ preventScroll: true });
connect();
