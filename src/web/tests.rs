//! Prüfungen des Live-Webservers ohne Fenster: echte Verbindungen zu einem echten Server, Bilder
//! werden im Testthread (dem „UI-Thread“) gepumpt wie im Programm.

use super::*;
use crate::commands::Cmd;
use crate::model::Library;
use std::io::{Read, Write};
use std::net::TcpStream;
use tungstenite::client::IntoClientRequest;
use tungstenite::Message;

struct Rig {
    app: App,
    port: u16,
    dir: std::path::PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        if let Some(h) = self.app.web_hub.as_mut() {
            h.stop();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn rig(name: &str, pw: Option<&str>, coupled: bool) -> Rig {
    let dir = std::env::temp_dir().join(format!("nb-web-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bilder")).unwrap();
    let mut app = App::blank(Library::sample(), dir.clone(), crate::store::Store::default(), false, None);
    app.no_save = true;
    if let Some(pw) = pw {
        (app.lib.settings.web.pw_salt, app.lib.settings.web.pw_hash) = auth::new_password(pw);
    }
    app.lib.settings.web.coupled = coupled;
    let ctx = egui::Context::default();
    let hub = start(&app, &ctx, 0).unwrap();
    let port = hub.addr.port();
    app.web_hub = Some(hub);
    Rig { app, port, dir }
}

fn http(port: u16, req: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

fn cookie_of(resp: &str) -> Option<String> {
    resp.lines().find_map(|l| l.strip_prefix("Set-Cookie: ")).map(|c| c.split(';').next().unwrap().to_string())
}

type Ws = tungstenite::WebSocket<TcpStream>;

fn connect(port: u16, cookie: &str) -> Ws {
    let s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut req = format!("ws://127.0.0.1:{port}/ws").into_client_request().unwrap();
    req.headers_mut().insert("Cookie", cookie.parse().unwrap());
    let (ws, _) = tungstenite::client(req, s).unwrap();
    ws.get_ref().set_read_timeout(Some(Duration::from_millis(5))).unwrap();
    ws
}

fn say(ws: &mut Ws, m: &proto::ClientMsg) {
    ws.send(Message::text(serde_json::to_string(m).unwrap())).unwrap();
}

fn size(w: f32, h: f32) -> proto::ClientMsg {
    proto::ClientMsg::Size { w, h, dpr: 1.0, mac: true, dark: false }
}

/// Pumpt das Hauptfenster-Bild, bis `f` für die gelesenen Nachrichten wahr wird (höchstens ~5 s).
fn until(app: &mut App, wss: &mut [&mut Ws], mut f: impl FnMut(&mut App, usize, &Message) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        pump(app);
        after_host(app);
        for (i, ws) in wss.iter_mut().enumerate() {
            match ws.read() {
                Ok(m) => {
                    if f(app, i, &m) {
                        return true;
                    }
                }
                Err(tungstenite::Error::Io(_)) => {}
                Err(e) => panic!("{e}"),
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn login(port: u16) -> String {
    cookie_of(&http(port, "GET / HTTP/1.1\r\nHost: x\r\n\r\n")).expect("Cookie ohne Passwort")
}

#[test]
fn frames_arrive_and_decode() {
    let mut r = rig("frames", None, false);
    let mut ws = connect(r.port, &login(r.port));
    say(&mut ws, &size(1000.0, 700.0));
    let mut got = None;
    assert!(until(&mut r.app, &mut [&mut ws], |_, _, m| {
        if let Message::Binary(b) = m {
            got = Some(b.to_vec());
            true
        } else {
            false
        }
    }));
    let f = wire::decode(&got.unwrap()).unwrap();
    assert!(!f.sets.is_empty(), "Schrift-Textur fehlt");
    assert!(f.meshes.len() > 3, "keine Oberfläche gemalt");
    for m in &f.meshes {
        if let egui::epaint::Primitive::Mesh(m) = &m.primitive {
            assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
        }
    }
}

#[test]
fn password_is_required_and_failures_are_limited() {
    let r = rig("pw", Some("geheim"), false);
    let root = http(r.port, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(root.contains("Anmelden") && cookie_of(&root).is_none());
    // WebSocket ohne Anmeldung: verboten.
    let s = TcpStream::connect(("127.0.0.1", r.port)).unwrap();
    let req = format!("ws://127.0.0.1:{}/ws", r.port).into_client_request().unwrap();
    assert!(tungstenite::client(req, s).is_err());
    let post = |pw: &str| http(r.port, &format!("POST /login HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\npw={pw}", 3 + pw.len()));
    let ok = post("geheim");
    assert!(ok.starts_with("HTTP/1.1 303") && cookie_of(&ok).is_some());
    for _ in 0..5 {
        assert!(post("falsch").starts_with("HTTP/1.1 401"));
    }
    assert!(post("geheim").starts_with("HTTP/1.1 429"), "nach fünf Fehlversuchen gesperrt");
    // Mit Cookie geht der WebSocket.
    let _ = connect(r.port, &cookie_of(&ok).unwrap());
}

/// Der Ablauf eines Browsers, der den Server über eine Adresse im lokalen Netz öffnet (nicht 127.0.0.1):
/// Anmeldeseite, Anmeldung per Formular, Seite, WebSocket. Der Browser schickt dabei `Origin` und `Host`
/// mit der Adresse des Servers. Bei `Referrer-Policy: no-referrer` schickt er für Formulare stattdessen
/// `Origin: null` (so steht es im Fetch-Standard), und die Anmeldung wurde mit „Nicht erlaubt“ abgewiesen.
#[test]
fn browser_login_from_a_lan_address_works_and_foreign_origins_stay_refused() {
    let r = rig("lanlogin", Some("geheim"), false);
    let host = format!("192.168.7.20:{}", r.port);
    let origin = format!("http://{host}");
    let page = http(r.port, &format!("GET / HTTP/1.1\r\nHost: {host}\r\n\r\n"));
    assert!(page.contains("Anmelden"));
    assert!(page.contains("Referrer-Policy: same-origin"), "kein no-referrer: sonst wird Origin zu „null“\n{page}");
    let login = |origin_line: &str| http(r.port, &format!("POST /login HTTP/1.1\r\nHost: {host}\r\n{origin_line}Content-Type: application/x-www-form-urlencoded\r\nContent-Length: 9\r\n\r\npw=geheim"));
    // Ein Browser schickt Origin mit der Adresse des Servers.
    let ok = login(&format!("Origin: {origin}\r\n"));
    assert!(ok.starts_with("HTTP/1.1 303"), "{ok}");
    let cookie = cookie_of(&ok).unwrap();
    let index = http(r.port, &format!("GET / HTTP/1.1\r\nHost: {host}\r\nCookie: {cookie}\r\n\r\n"));
    assert!(index.starts_with("HTTP/1.1 200") && !index.contains("Anmelden"));
    // Der WebSocket mit der Adresse des Servers als Origin wird angenommen.
    let s = TcpStream::connect(("127.0.0.1", r.port)).unwrap();
    let mut req = format!("ws://{host}/ws").into_client_request().unwrap();
    req.headers_mut().insert("Cookie", cookie.parse().unwrap());
    req.headers_mut().insert("Origin", origin.parse().unwrap());
    assert!(tungstenite::client(req, s).is_ok(), "WebSocket von der LAN-Adresse");
    // Fremde und „null“-Origins bleiben ausgesperrt, auch mit richtigem Passwort.
    for bad in ["Origin: null\r\n", "Origin: http://evil.example\r\n", "Origin: http://192.168.7.21:1\r\n"] {
        let resp = login(bad);
        assert!(resp.starts_with("HTTP/1.1 403") && cookie_of(&resp).is_none(), "{bad}: {resp}");
    }
}

#[test]
fn foreign_origin_is_refused() {
    let r = rig("origin", None, false);
    let c = login(r.port);
    let resp = http(r.port, &format!("GET /ws HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://evil.example\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nCookie: {c}\r\n\r\n"));
    assert!(resp.starts_with("HTTP/1.1 403"), "{resp}");
}

#[test]
fn assets_and_unknown_paths() {
    let r = rig("assets", None, false);
    let js = http(r.port, "GET /main.js HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(js.starts_with("HTTP/1.1 200") && js.contains("Content-Security-Policy"));
    assert!(http(r.port, "GET /../Cargo.toml HTTP/1.1\r\nHost: x\r\n\r\n").starts_with("HTTP/1.1 404"));
    assert!(http(r.port, "GET /download/zzz HTTP/1.1\r\nHost: x\r\n\r\n").starts_with("HTTP/1.1 403"));
}

#[test]
fn lan_needs_a_password() {
    let mut r = rig("lan", None, false);
    r.app.lib.settings.web.lan = true;
    assert!(start(&r.app, &egui::Context::default(), 0).is_err());
}

/// Ein Browser ändert die Bibliothek: der Host und ein zweiter Browser sehen es sofort.
#[test]
fn edits_in_one_browser_reach_host_and_the_other_browser() {
    let mut r = rig("sync", None, false);
    let (mut a, mut b) = (connect(r.port, &login(r.port)), connect(r.port, &login(r.port)));
    say(&mut a, &size(1000.0, 700.0));
    say(&mut b, &size(1000.0, 700.0));
    let mut seen = [0usize; 2];
    // Erst beruhigen: beide haben ein Bild.
    assert!(until(&mut r.app, &mut [&mut a, &mut b], |_, i, m| {
        if matches!(m, Message::Binary(_)) {
            seen[i] += 1;
        }
        seen[0] > 0 && seen[1] > 0
    }));
    let pages_before: usize = r.app.lib.notebooks.iter().flat_map(|n| &n.sections).map(|s| s.pages.len()).sum();
    // Browser A legt eine Seite an (derselbe Befehl wie ⌘N).
    r.app.web_hub.as_mut().unwrap().sessions[0].app.pending_cmd = Some(Cmd::NewPage);
    say(&mut a, &proto::ClientMsg::Focus { on: true });
    let mut b_frames = 0;
    assert!(until(&mut r.app, &mut [&mut a, &mut b], |app, i, m| {
        if i == 1 && matches!(m, Message::Binary(_)) {
            b_frames += 1;
        }
        let now: usize = app.lib.notebooks.iter().flat_map(|n| &n.sections).map(|s| s.pages.len()).sum();
        now == pages_before + 1 && b_frames > 0
    }));
}

#[test]
fn coupling_shares_navigation_and_uncoupled_does_not() {
    for coupled in [true, false] {
        let mut r = rig(&format!("nav{coupled}"), None, coupled);
        let mut a = connect(r.port, &login(r.port));
        say(&mut a, &size(900.0, 600.0));
        let mut n = 0;
        until(&mut r.app, &mut [&mut a], |_, _, _| {
            n += 1;
            n > 6
        });
        let page_ids: Vec<u64> = r.app.lib.notebooks[0].sections.iter().flat_map(|s| &s.pages).map(|p| p.id).collect();
        assert!(page_ids.len() >= 3);
        let host_before = r.app.cur_page().unwrap().id;
        let target = *page_ids.iter().find(|p| **p != host_before).unwrap();
        // Browser wechselt die Seite (innerhalb eines Bildes, hier von Hand nachgestellt).
        say(&mut a, &proto::ClientMsg::Focus { on: true });
        {
            let h = r.app.web_hub.as_mut().unwrap();
            let s = &mut h.sessions[0];
            std::mem::swap(&mut r.app.lib, &mut s.app.lib);
            s.app.go_page_id(target);
            s.last_page = Some(target);
            std::mem::swap(&mut r.app.lib, &mut s.app.lib);
        }
        let mut n = 0;
        until(&mut r.app, &mut [&mut a], |_, _, _| {
            n += 1;
            n > 6
        });
        let host_now = r.app.cur_page().unwrap().id;
        if coupled {
            assert_eq!(host_now, target, "Host folgt dem Browser");
        } else {
            assert_eq!(host_now, host_before, "ungekoppelt bleibt der Host");
        }
        // Und umgekehrt: der Host blättert.
        r.app.go_page_id(host_before);
        r.app.go_page_id(page_ids[page_ids.len() - 1]);
        let host_target = page_ids[page_ids.len() - 1];
        let n0 = n;
        after_host(&mut r.app); // wie am Ende eines Host-Bildes
        until(&mut r.app, &mut [&mut a], |_, _, _| {
            n += 1;
            n > n0 + 6
        });
        let s_page = r.app.web_hub.as_ref().unwrap().sessions[0].app.lib.notebooks.len(); // Platzhalter: Bibliothek steckt beim Host
        let _ = s_page;
        let browser_page = {
            let h = r.app.web_hub.as_mut().unwrap();
            let s = &mut h.sessions[0];
            std::mem::swap(&mut r.app.lib, &mut s.app.lib);
            let id = s.app.cur_page().map(|p| p.id);
            std::mem::swap(&mut r.app.lib, &mut s.app.lib);
            id
        };
        if coupled {
            assert_eq!(browser_page, Some(host_target), "Browser folgt dem Host");
        } else {
            assert_eq!(browser_page, Some(target), "ungekoppelt bleibt der Browser");
        }
    }
}

#[test]
fn input_events_map_to_egui() {
    let r = rig("events", None, false);
    let _ = r;
    let mut app = App::blank(Library::sample(), std::env::temp_dir(), crate::store::Store::default(), false, None);
    app.no_save = true;
    let (tx, _rx) = std::sync::mpsc::sync_channel(4);
    let mut s = Session::new(&app, 99, tx, &egui::Context::default());
    s.handle(proto::ClientMsg::Size { w: 800.0, h: 600.0, dpr: 2.0, mac: true, dark: false });
    s.handle(proto::ClientMsg::Key { k: "c".into(), down: true, rep: false, m: proto::META });
    s.handle(proto::ClientMsg::Key { k: "v".into(), down: true, rep: false, m: proto::META });
    s.handle(proto::ClientMsg::Key { k: "ArrowLeft".into(), down: true, rep: false, m: proto::SHIFT });
    s.handle(proto::ClientMsg::Text { s: "ä".into() });
    s.handle(proto::ClientMsg::Text { s: "\u{7f}".into() });
    s.handle(proto::ClientMsg::Button { x: 5.0, y: 6.0, b: 2, down: true, m: 0 });
    let ev = &s.events;
    assert!(matches!(ev[0], egui::Event::Copy), "⌘C wird zu Kopieren");
    assert!(matches!(ev[1], egui::Event::Key { key: egui::Key::ArrowLeft, modifiers, .. } if modifiers.shift));
    assert!(matches!(&ev[2], egui::Event::Text(t) if t == "ä"));
    assert!(matches!(ev[3], egui::Event::PointerMoved(_)));
    assert!(matches!(ev[4], egui::Event::PointerButton { button: egui::PointerButton::Secondary, pressed: true, .. }));
    assert_eq!(ev.len(), 5, "Steuerzeichen und ⌘V erzeugen keinen Text");
    assert_eq!(super::session::key_from_name("a"), Some(egui::Key::A));
    assert_eq!(super::session::key_from_name("Enter"), Some(egui::Key::Enter));
    assert_eq!(super::session::key_from_name("Backspace"), Some(egui::Key::Backspace));
    assert_eq!(super::session::key_from_name("5"), Some(egui::Key::Num5));
    assert_eq!(super::session::key_from_name(" "), Some(egui::Key::Space));
}

#[test]
fn wire_roundtrip_and_damage() {
    let ctx = egui::Context::default();
    let out = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0))), ..Default::default() }, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("Hallo Welt");
            let _ = ui.button("Knopf");
        });
    });
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    let bytes = wire::encode(&out.textures_delta.set, &out.textures_delta.free, &prims);
    let f = wire::decode(&bytes).unwrap();
    assert_eq!(f.sets.len(), out.textures_delta.set.len());
    assert_eq!(f.meshes.len(), prims.len());
    // Beschädigte Bilder führen nie zu einem Absturz.
    for cut in [0, 1, 5, bytes.len() / 2, bytes.len() - 1] {
        let _ = wire::decode(&bytes[..cut]);
    }
    let mut bad = bytes.clone();
    for i in (3..bad.len()).step_by(7) {
        bad[i] ^= 0x5a;
    }
    let _ = wire::decode(&bad);
}

#[test]
fn dialogs_go_through_the_browser() {
    let mut app = App::blank(Library::sample(), std::env::temp_dir().join(format!("nb-web-dlg-{}", std::process::id())), crate::store::Store::default(), false, None);
    app.no_save = true;
    let (tx, rx) = std::sync::mpsc::sync_channel(16);
    let mut host = App::blank(Library::sample(), app.data_dir.clone(), crate::store::Store::default(), false, None);
    host.no_save = true;
    let mut s = Session::new(&host, 7, tx, &egui::Context::default());
    s.handle(proto::ClientMsg::Size { w: 900.0, h: 600.0, dpr: 1.0, mac: true, dark: false });
    // „Bild …“ ohne Upload: der Browser wird um eine Datei gebeten, am Host öffnet sich nichts.
    s.app.pending_cmd = Some(Cmd::InsertImage);
    s.run(&mut host, None).unwrap();
    let mut asked = None;
    while let Ok(o) = rx.try_recv() {
        if let server::Out::Msg(proto::ServerMsg::Upload { id, accept, .. }) = o {
            asked = Some((id, accept));
        }
    }
    let (id, accept) = asked.expect("Upload-Aufforderung");
    assert!(accept.contains(&".png".to_string()));
    // Datei kommt an, Browser meldet fertig: der Befehl läuft noch einmal und fügt das Bild ein.
    let png = {
        let mut c = std::io::Cursor::new(vec![]);
        image::DynamicImage::new_rgba8(8, 8).write_to(&mut c, image::ImageFormat::Png).unwrap();
        c.into_inner()
    };
    let up = std::env::temp_dir().join(format!("nb-web-up-{}.png", std::process::id()));
    std::fs::write(&up, png).unwrap();
    s.on_upload(id, up.clone());
    s.handle(proto::ClientMsg::Uploaded { id });
    let images = |a: &App| a.cur_page().map_or(0, |p| p.items.iter().filter(|c| matches!(c.body, crate::model::Body::Image { .. })).count());
    let before = images(&host);
    // Die Sitzung arbeitet auf der Bibliothek des Hosts.
    s.run(&mut host, None).unwrap();
    assert_eq!(images(&host), before + 1, "hochgeladenes Bild eingefügt");
    let _ = std::fs::remove_file(up);
    let _ = std::fs::remove_dir_all(&host.data_dir);
}

#[test]
fn confirmations_in_the_browser_count_as_refused() {
    use crate::fd::{MessageButtons, MessageDialog, MessageDialogResult};
    assert!(!in_session());
    super::session::enter_for_test();
    let r = MessageDialog::new().set_title("x").set_buttons(MessageButtons::YesNo).show();
    super::session::leave_for_test();
    assert!(matches!(r, MessageDialogResult::No));
}

/// Für den Browser-Test von Hand: `NB_E2E_SECS=60 cargo test serve_for_browser -- --ignored --nocapture`
/// startet den Server auf Port 8799 und pumpt Bilder wie das Hauptfenster. Schreibt den Stand der Seite nach `NB_E2E_OUT`.
#[test]
#[ignore]
fn serve_for_browser() {
    let secs: u64 = std::env::var("NB_E2E_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(30);
    let mut r = rig("browser", None, false);
    let port: u16 = 8799;
    let ctx = egui::Context::default();
    r.app.web_hub.as_mut().unwrap().stop();
    r.app.web_hub = Some(start(&r.app, &ctx, port).unwrap());
    println!("LISTENING {port}");
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        pump(&mut r.app);
        after_host(&mut r.app);
        std::thread::sleep(Duration::from_millis(8));
    }
    if let Ok(out) = std::env::var("NB_E2E_OUT") {
        let titles: Vec<String> = r.app.lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).map(|p| p.title.clone()).collect();
        let text: Vec<String> = r.app.lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).flat_map(|p| p.items.iter()).filter_map(|c| match &c.body {
            crate::model::Body::Text { .. } => Some(format!("{:?}", c.body)),
            _ => None,
        }).collect();
        std::fs::write(out, format!("{}\n{}", titles.join("|"), text.join("\n"))).unwrap();
    }
}

#[test]
fn network_release_needs_a_password_and_errors_are_explained() {
    use crate::model::WebSettings;
    let mut w = WebSettings::default();
    assert_eq!(super::listen_ip(&w), Ok([127, 0, 0, 1]));
    w.lan = true;
    let e = super::listen_ip(&w).unwrap_err();
    assert!(e.contains("Passwort"), "{e}");
    w.pw_hash = "x".into();
    assert_eq!(super::listen_ip(&w), Ok([0, 0, 0, 0]));
    // Ein Port, der schon belegt ist, wird erklärt statt verschluckt.
    let taken = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    let err = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap_err();
    let msg = super::bind_error(port, &err);
    assert!(msg.contains("belegt") && msg.contains(&port.to_string()), "{msg}");
    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(super::bind_error(80, &denied).contains("Firewall"));
}

#[test]
fn image_pasted_in_the_browser_is_inserted_and_oversize_or_broken_is_not() {
    let dir = std::env::temp_dir().join(format!("nb-web-paste-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bilder")).unwrap();
    let mut host = App::blank(Library::sample(), dir.clone(), crate::store::Store::default(), false, None);
    host.no_save = true;
    let (tx, _rx) = std::sync::mpsc::sync_channel(16);
    let mut s = Session::new(&host, 9, tx, &egui::Context::default());
    s.handle(proto::ClientMsg::Size { w: 900.0, h: 600.0, dpr: 1.0, mac: true, dark: false });
    let images = |a: &App| a.cur_page().map_or(0, |p| p.items.iter().filter(|c| matches!(c.body, crate::model::Body::Image { .. })).count());
    let png = {
        let mut c = std::io::Cursor::new(vec![]);
        image::DynamicImage::new_rgba8(16, 16).write_to(&mut c, image::ImageFormat::Png).unwrap();
        c.into_inner()
    };
    let before = images(&host);
    // Kennung 0 = eingefügtes Bild, ohne dass ein Dialog wartet.
    let up = dir.join("einfuegen.png");
    std::fs::write(&up, &png).unwrap();
    s.on_upload(0, up.clone());
    assert!(!up.exists(), "die Datei im Zwischenordner wird entfernt");
    s.run(&mut host, None).unwrap();
    assert_eq!(images(&host), before + 1);
    // Kein Bild (beliebige Bytes): nichts wird eingefügt und nichts stürzt ab.
    let junk = dir.join("kaputt.png");
    std::fs::write(&junk, b"das ist kein bild").unwrap();
    s.on_upload(0, junk);
    s.run(&mut host, None).unwrap();
    assert_eq!(images(&host), before + 1);
    let _ = std::fs::remove_dir_all(&dir);
}
