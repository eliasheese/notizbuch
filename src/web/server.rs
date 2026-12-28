//! HTTP- und WebSocket-Server des Live-Webservers (Threads, ohne async-Laufzeit).
//! Er prüft Anmeldung und Herkunft, liefert den Wasm-Client aus und reicht Eingaben an die Oberfläche weiter.
//! Alles, was egui oder die Bibliothek berührt, geschieht nicht hier, sondern im UI-Thread (`Hub::pump`).

use super::auth::{self, Limiter, Tokens};
use super::proto::{ClientMsg, ServerMsg};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Von den Server-Threads an die Oberfläche.
pub enum ToUi {
    Open { id: u64, out: SyncSender<Out> },
    Msg(u64, ClientMsg),
    Close(u64),
    Uploaded { sid: u64, id: u64, path: PathBuf },
}

/// Von der Oberfläche an die Verbindung.
pub enum Out {
    Frame(Vec<u8>),
    Msg(ServerMsg),
    Close,
}

pub struct Shared {
    pub ui: Mutex<Sender<ToUi>>,
    pub wake: Box<dyn Fn() + Send + Sync>,
    pub tokens: Mutex<Tokens>,
    pub limiter: Mutex<Limiter>,
    pub salt: String,
    pub hash: String,
    pub downloads: Mutex<HashMap<String, (PathBuf, String)>>,
    pub owners: Mutex<HashMap<u64, String>>,
    pub stop: AtomicBool,
    pub next_id: AtomicU64,
    pub live: AtomicUsize,
    pub upload_dir: PathBuf,
    pub max_clients: usize,
}

const MAX_HEAD: usize = 16 * 1024;
pub const MAX_UPLOAD: u64 = 200 << 20;

pub struct Req {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub head_len: usize,
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    o.push(v);
                    i += 3;
                    continue;
                }
                o.push(b'%');
            }
            b'+' => o.push(b' '),
            c => o.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

fn parse_query(q: &str) -> HashMap<String, String> {
    q.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (url_decode(k), url_decode(v))
    }).collect()
}

/// `None`: Kopf noch nicht vollständig. `Some(Err)`: ungültig.
pub fn parse_head(buf: &[u8]) -> Option<Result<Req, ()>> {
    let end = buf.windows(4).position(|w| w == b"\r\n\r\n")?;
    let text = match std::str::from_utf8(&buf[..end]) {
        Ok(t) => t,
        Err(_) => return Some(Err(())),
    };
    let mut lines = text.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split(' ');
    let (Some(method), Some(target), Some(ver)) = (parts.next(), parts.next(), parts.next()) else { return Some(Err(())) };
    if !ver.starts_with("HTTP/1.") || !target.starts_with('/') {
        return Some(Err(()));
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let mut headers = HashMap::new();
    for l in lines {
        let Some((k, v)) = l.split_once(':') else { return Some(Err(())) };
        headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
    }
    Some(Ok(Req { method: method.to_string(), path: url_decode(path), query: parse_query(query), headers, head_len: end + 4 }))
}

fn cookie(req: &Req, name: &str) -> Option<String> {
    req.headers.get("cookie")?.split(';').find_map(|c| {
        let (k, v) = c.trim().split_once('=')?;
        (k == name).then(|| v.to_string())
    })
}

/// Stimmt der Absender (Origin) mit dem angefragten Host überein? Schützt vor fremden Webseiten, die sich verbinden wollen.
pub fn same_origin(req: &Req) -> bool {
    match (req.headers.get("origin"), req.headers.get("host")) {
        (None, _) => true,
        (Some(o), Some(h)) => o.split_once("://").is_some_and(|(_, rest)| rest.eq_ignore_ascii_case(h)),
        _ => false,
    }
}

const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self' ws: wss:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

fn respond(s: &mut TcpStream, status: &str, ctype: &str, extra: &[(&str, String)], body: &[u8]) {
    let mut h = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {CSP}\r\n", body.len());
    for (k, v) in extra {
        h.push_str(&format!("{k}: {v}\r\n"));
    }
    h.push_str("\r\n");
    let _ = s.write_all(h.as_bytes());
    let _ = s.write_all(body);
}

fn text(s: &mut TcpStream, status: &str, msg: &str) {
    respond(s, status, "text/plain; charset=utf-8", &[], msg.as_bytes());
}

pub fn asset(path: &str) -> Option<(&'static str, &'static [u8])> {
    Some(match path {
        "/main.js" => ("text/javascript; charset=utf-8", include_bytes!("../../webclient/dist/main.js")),
        "/notizbuch_web.js" => ("text/javascript; charset=utf-8", include_bytes!("../../webclient/dist/notizbuch_web.js")),
        "/notizbuch_web_bg.wasm" => ("application/wasm", include_bytes!("../../webclient/dist/notizbuch_web_bg.wasm")),
        "/style.css" => ("text/css; charset=utf-8", include_bytes!("../../webclient/dist/style.css")),
        _ => return None,
    })
}

const INDEX: &[u8] = include_bytes!("../../webclient/dist/index.html");
const LOGIN: &[u8] = include_bytes!("../../webclient/dist/login.html");

pub fn spawn(listener: TcpListener, shared: Arc<Shared>) {
    let _ = listener.set_nonblocking(true);
    std::thread::spawn(move || {
        while !shared.stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((s, _)) => {
                    let sh = shared.clone();
                    std::thread::spawn(move || handle(s, sh));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(30)),
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    });
}

fn handle(mut s: TcpStream, sh: Arc<Shared>) {
    let _ = s.set_nonblocking(false);
    let _ = s.set_nodelay(true);
    let _ = s.set_write_timeout(Some(Duration::from_secs(15)));
    let ip = match s.peer_addr() {
        Ok(a) => a.ip(),
        Err(_) => return,
    };
    // Kopf mitlesen, ohne ihn zu verbrauchen (der WebSocket-Handshake liest ihn selbst).
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut buf = vec![0u8; MAX_HEAD];
    let req = loop {
        let n = match s.peek(&mut buf) {
            Ok(0) => return,
            Ok(n) => n,
            Err(_) => return,
        };
        match parse_head(&buf[..n]) {
            Some(Ok(r)) => break r,
            Some(Err(())) => return text(&mut s, "400 Bad Request", "Ungültige Anfrage"),
            None if n >= MAX_HEAD => return text(&mut s, "431 Request Header Fields Too Large", "Kopf zu groß"),
            None if Instant::now() > deadline => return,
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    let now = Instant::now();
    let needs_pw = !sh.hash.is_empty();
    let authed = cookie(&req, "nb_sid").is_some_and(|t| sh.tokens.lock().unwrap().valid(&t, now));
    let upgrade = req.headers.get("upgrade").is_some_and(|u| u.eq_ignore_ascii_case("websocket"));

    if upgrade {
        if req.path != "/ws" || !authed || !same_origin(&req) {
            return text(&mut s, "403 Forbidden", "Nicht erlaubt");
        }
        if sh.live.load(Ordering::Relaxed) >= sh.max_clients {
            return text(&mut s, "503 Service Unavailable", "Zu viele Clients");
        }
        let owner = cookie(&req, "nb_sid").unwrap_or_default();
        return websocket(s, sh, owner);
    }
    // Normale Anfrage: Kopf verbrauchen.
    let mut head = vec![0u8; req.head_len];
    if s.read_exact(&mut head).is_err() {
        return;
    }
    let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
    let secure = req.headers.get("x-forwarded-proto").is_some_and(|p| p == "https");
    let cookie_attr = |t: &str| format!("nb_sid={t}; HttpOnly; SameSite=Strict; Path=/; Max-Age=43200{}", if secure { "; Secure" } else { "" });
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            if authed {
                respond(&mut s, "200 OK", "text/html; charset=utf-8", &[], INDEX);
            } else if !needs_pw {
                let t = sh.tokens.lock().unwrap().grant(now);
                respond(&mut s, "200 OK", "text/html; charset=utf-8", &[("Set-Cookie", cookie_attr(&t))], INDEX);
            } else {
                respond(&mut s, "200 OK", "text/html; charset=utf-8", &[], LOGIN);
            }
        }
        ("POST", "/login") => {
            if !same_origin(&req) {
                return text(&mut s, "403 Forbidden", "Nicht erlaubt");
            }
            if sh.limiter.lock().unwrap().blocked(ip, now) {
                return respond(&mut s, "429 Too Many Requests", "text/plain; charset=utf-8", &[("Retry-After", "60".into())], "Zu viele Versuche. Bitte eine Minute warten.".as_bytes());
            }
            let len = req.headers.get("content-length").and_then(|l| l.parse::<usize>().ok()).unwrap_or(0);
            if len > 1024 {
                return text(&mut s, "413 Payload Too Large", "Zu groß");
            }
            let mut body = vec![0u8; len];
            if s.read_exact(&mut body).is_err() {
                return;
            }
            let form = parse_query(&String::from_utf8_lossy(&body));
            let pw = form.get("pw").cloned().unwrap_or_default();
            if needs_pw && auth::verify(&sh.salt, &sh.hash, &pw) {
                sh.limiter.lock().unwrap().ok(ip);
                let t = sh.tokens.lock().unwrap().grant(now);
                respond(&mut s, "303 See Other", "text/plain", &[("Location", "/".into()), ("Set-Cookie", cookie_attr(&t))], b"");
            } else {
                sh.limiter.lock().unwrap().fail(ip, now);
                respond(&mut s, "401 Unauthorized", "text/html; charset=utf-8", &[], LOGIN);
            }
        }
        ("POST", "/upload") => {
            if !authed || !same_origin(&req) {
                return text(&mut s, "403 Forbidden", "Nicht erlaubt");
            }
            upload(&mut s, &sh, &req, cookie(&req, "nb_sid").unwrap_or_default());
        }
        ("GET", p) if p.starts_with("/download/") => {
            if !authed {
                return text(&mut s, "403 Forbidden", "Nicht erlaubt");
            }
            let entry = sh.downloads.lock().unwrap().get(&p["/download/".len()..]).cloned();
            match entry.and_then(|(path, name)| std::fs::read(path).ok().map(|d| (d, name))) {
                Some((data, name)) => {
                    let safe: String = name.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\\' | '/')).collect();
                    respond(&mut s, "200 OK", "application/octet-stream", &[("Content-Disposition", format!("attachment; filename=\"{safe}\""))], &data)
                }
                None => text(&mut s, "404 Not Found", "Nicht gefunden"),
            }
        }
        ("GET", p) => match asset(p) {
            Some((ct, data)) => respond(&mut s, "200 OK", ct, &[], data),
            None => text(&mut s, "404 Not Found", "Nicht gefunden"),
        },
        _ => text(&mut s, "405 Method Not Allowed", "Nicht erlaubt"),
    }
}

/// Dateiname ohne Pfad und Steuerzeichen; nie leer.
pub fn safe_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = base.chars().filter(|c| !c.is_control() && !matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|')).collect();
    let clean = clean.trim_matches('.').trim().to_string();
    if clean.is_empty() { "Datei".into() } else { clean.chars().take(120).collect() }
}

fn upload(s: &mut TcpStream, sh: &Shared, req: &Req, owner: String) {
    let q = |k: &str| req.query.get(k).and_then(|v| v.parse::<u64>().ok());
    let (Some(sid), Some(id)) = (q("sid"), q("id")) else { return text(s, "400 Bad Request", "sid/id fehlt") };
    if sh.owners.lock().unwrap().get(&sid) != Some(&owner) {
        return text(s, "403 Forbidden", "Nicht deine Sitzung");
    }
    let len = req.headers.get("content-length").and_then(|l| l.parse::<u64>().ok());
    let Some(len) = len.filter(|l| *l <= MAX_UPLOAD) else { return text(s, "413 Payload Too Large", "Datei zu groß (höchstens 200 MB)") };
    let dir = sh.upload_dir.join(format!("{sid}-{}", auth::random_hex(4)));
    let name = safe_name(req.query.get("name").map(|s| s.as_str()).unwrap_or(""));
    if std::fs::create_dir_all(&dir).is_err() {
        return text(s, "500 Internal Server Error", "Ablage nicht beschreibbar");
    }
    let path = dir.join(&name);
    let ok = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&path)?;
        std::io::copy(&mut s.take(len), &mut f)?;
        Ok(())
    })();
    if ok.is_err() || std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) != len {
        let _ = std::fs::remove_dir_all(&dir);
        return text(s, "400 Bad Request", "Upload unvollständig");
    }
    let _ = sh.ui.lock().unwrap().send(ToUi::Uploaded { sid, id, path });
    (sh.wake)();
    text(s, "200 OK", "ok");
}

fn websocket(s: TcpStream, sh: Arc<Shared>, owner: String) {
    use tungstenite::protocol::WebSocketConfig;
    use tungstenite::Message;
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let cfg = WebSocketConfig::default().max_message_size(Some(1 << 20)).max_frame_size(Some(1 << 20));
    let Ok(mut ws) = tungstenite::accept_with_config(s, Some(cfg)) else { return };
    let _ = ws.get_ref().set_read_timeout(Some(Duration::from_millis(4)));
    let id = sh.next_id.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::sync_channel::<Out>(6);
    sh.live.fetch_add(1, Ordering::Relaxed);
    sh.owners.lock().unwrap().insert(id, owner);
    let _ = sh.ui.lock().unwrap().send(ToUi::Open { id, out: tx });
    (sh.wake)();
    let mut last_in = Instant::now();
    let (mut window, mut count) = (Instant::now(), 0u32);
    'conn: loop {
        if sh.stop.load(Ordering::Relaxed) {
            break;
        }
        match ws.read() {
            Ok(Message::Text(t)) => {
                last_in = Instant::now();
                if window.elapsed() > Duration::from_secs(1) {
                    (window, count) = (Instant::now(), 0);
                }
                count += 1;
                if count > 4000 {
                    break;
                }
                match serde_json::from_str::<ClientMsg>(t.as_str()) {
                    Ok(ClientMsg::Ping) => {
                        let j = serde_json::to_string(&ServerMsg::Pong).unwrap();
                        if ws.send(Message::text(j)).is_err() {
                            break;
                        }
                    }
                    Ok(m) => {
                        if sh.ui.lock().unwrap().send(ToUi::Msg(id, m)).is_err() {
                            break;
                        }
                        (sh.wake)();
                    }
                    Err(_) => {}
                }
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => last_in = Instant::now(),
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
        if last_in.elapsed() > Duration::from_secs(60) {
            break;
        }
        while let Ok(o) = rx.try_recv() {
            let r = match o {
                Out::Frame(b) => ws.send(Message::binary(b)),
                Out::Msg(m) => ws.send(Message::text(serde_json::to_string(&m).unwrap())),
                Out::Close => break 'conn,
            };
            if r.is_err() {
                break 'conn;
            }
        }
    }
    let _ = ws.close(None);
    sh.live.fetch_sub(1, Ordering::Relaxed);
    sh.owners.lock().unwrap().remove(&id);
    let _ = sh.ui.lock().unwrap().send(ToUi::Close(id));
    (sh.wake)();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_parsing() {
        assert!(parse_head(b"GET / HTTP/1.1\r\nHost: a").is_none());
        let r = parse_head(b"GET /ws?x=a%20b&y=1 HTTP/1.1\r\nHost: h:1\r\nCookie: a=1; nb_sid=zz\r\n\r\nrest").unwrap().unwrap();
        assert_eq!((r.method.as_str(), r.path.as_str()), ("GET", "/ws"));
        assert_eq!(r.query["x"], "a b");
        assert_eq!(cookie(&r, "nb_sid").unwrap(), "zz");
        assert!(parse_head(b"GARBAGE\r\n\r\n").unwrap().is_err());
        assert!(parse_head(b"GET x HTTP/1.1\r\n\r\n").unwrap().is_err());
    }

    #[test]
    fn origin_must_match_host() {
        let mk = |o: Option<&str>| {
            let mut s = String::from("GET /ws HTTP/1.1\r\nHost: 192.168.1.5:8787\r\n");
            if let Some(o) = o {
                s += &format!("Origin: {o}\r\n");
            }
            s += "\r\n";
            parse_head(s.as_bytes()).unwrap().unwrap()
        };
        assert!(same_origin(&mk(None)));
        assert!(same_origin(&mk(Some("http://192.168.1.5:8787"))));
        assert!(!same_origin(&mk(Some("http://evil.example"))));
    }

    #[test]
    fn upload_names_cannot_escape() {
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("C:\\x\\a.png"), "a.png");
        assert_eq!(safe_name(".."), "Datei");
        assert_eq!(safe_name("a\u{0}b.txt"), "ab.txt");
    }

    #[test]
    fn url_decoding() {
        assert_eq!(url_decode("a%2Fb+c%"), "a/b c%");
        assert_eq!(url_decode("%zz"), "%zz");
    }
}
