// Prüft die Touch-Logik von dist/main.js ohne Browser:  node webclient/test-touch.js webclient/dist/main.js
const fs = require("fs"), vm = require("vm");
let src = fs.readFileSync(process.argv[2], "utf8");
src = src.replace(/^import .*$/m, "const init=null, Renderer=null;").split("await init();")[0];
const sent = [], handlers = {};
const el = () => ({ addEventListener: (n, f) => (handlers[n] = handlers[n] || []).push(f), getBoundingClientRect: () => ({ left: 0, top: 0 }), setPointerCapture() {}, focus() {}, style: {}, classList: {}, hidden: true });
const canvas = el(), ime = el();
const ctx = { document: { getElementById: (i) => (i === "c" ? canvas : i === "ime" ? ime : el()), addEventListener() {}, activeElement: ime }, window: { addEventListener() {}, innerWidth: 1000, innerHeight: 700, devicePixelRatio: 1 }, navigator: { platform: "Mac" }, matchMedia: () => ({ matches: false }), location: { protocol: "http:", host: "x" }, requestAnimationFrame() {}, setInterval() {}, setTimeout() {}, clearTimeout() {}, console, Math, JSON, Map, Set, Promise };
ctx.window.navigator = ctx.navigator;
vm.createContext(ctx);
vm.runInContext(src + "\n;globalThis.__t = { setWs(w){ ws = w; } };", ctx);
ctx.__t.setWs({ readyState: 1, send: (m) => sent.push(JSON.parse(m)) });
const ev = (id, x, y, extra = {}) => ({ pointerId: id, pointerType: "touch", clientX: x, clientY: y, button: 0, buttons: 1, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, preventDefault() {}, getCoalescedEvents: () => [], ...extra });
const fire = (n, e) => (handlers[n] || []).forEach((f) => f(e));
const take = () => sent.splice(0);
const assert = (c, m) => { if (!c) { console.error("FEHLER:", m); process.exit(1); } };
// Ein Finger = Maus
fire("pointerdown", ev(1, 100, 100)); fire("pointermove", ev(1, 110, 120)); fire("pointerup", ev(1, 110, 120));
let m = take();
assert(m.map((x) => x.t).join() === "button,move,button", "ein Finger: " + JSON.stringify(m));
// Zwei Finger: Scrollen und Zoom, danach kein Klick
fire("pointerdown", ev(1, 100, 100)); take();
fire("pointerdown", ev(2, 200, 100));
m = take(); assert(m.length === 1 && m[0].t === "button" && m[0].down === false, "erster Finger wird losgelassen: " + JSON.stringify(m));
fire("pointermove", ev(1, 100, 130)); fire("pointermove", ev(2, 200, 130));
m = take(); const wheels = m.filter((x) => x.t === "wheel");
assert(wheels.length >= 1 && wheels.reduce((a, b) => a + b.dy, 0) === -30, "Scrollen nach unten (Schwerpunkt wandert 30) = dy negativ: " + JSON.stringify(m));
fire("pointermove", ev(1, 50, 130)); fire("pointermove", ev(2, 250, 130));
m = take(); const z = m.filter((x) => x.t === "zoom");
assert(z.length >= 1 && z.every((x) => x.f > 1), "Auseinanderziehen vergrößert: " + JSON.stringify(m));
fire("pointerup", ev(2, 250, 130)); fire("pointermove", ev(1, 60, 140)); fire("pointerup", ev(1, 60, 140));
m = take(); assert(m.length === 0, "nach der Geste kein Klick und keine Mausbewegung: " + JSON.stringify(m));
// Danach wieder normal
fire("pointerdown", ev(3, 10, 10)); fire("pointerup", ev(3, 10, 10));
m = take(); assert(m.length === 2 && m[0].down === true && m[1].down === false, "wieder ein Finger: " + JSON.stringify(m));
// Maus und Stift unberührt
fire("pointerdown", ev(9, 5, 5, { pointerType: "pen" })); fire("pointerdown", ev(10, 6, 6, { pointerType: "pen" }));
m = take(); assert(m.length === 2, "Stift bleibt wie Maus: " + JSON.stringify(m));
console.log("Touch-Test ok");
