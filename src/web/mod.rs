//! Live-Webserver (Branch `feature/web-server`, siehe docs/WEBSERVER.md).
//!
//! Architektur in Kürze: Der Host führt für jeden Browser eine eigene, unsichtbare App-Sitzung (`Session`)
//! mit eigenem egui-Kontext, eigener Navigation und eigenen Dialogen, aber **derselben Bibliothek** wie das
//! Hauptfenster: Vor jedem Bild der Sitzung wird die Bibliothek des Hosts hineingetauscht (O(1)), danach
//! zurück. Weil alles im UI-Thread nacheinander läuft, gibt es keine Schreibkonflikte und keine
//! Synchronisation von Text oder Zeichnungen: Wer etwas ändert, ändert die eine Bibliothek, alle anderen
//! sehen es im nächsten Bild. Der Browser (Wasm + WebGL) malt nur die fertigen Dreiecksnetze und schickt
//! Maus, Tastatur und Größe zurück.

pub mod auth;
pub mod proto;
pub mod server;
mod session;
#[cfg(test)]
mod tests;
pub mod wire;

pub use eframe::egui;
pub use session::{in_session, session_note, session_pick, session_save};

use crate::app::App;
use server::{Out, Shared, ToUi};
use session::Session;
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Hub {
    pub shared: Arc<Shared>,
    rx: Receiver<ToUi>,
    pub sessions: Vec<Session>,
    pub addr: SocketAddr,
    pub lan: bool,
    pub password: bool,
    /// Mit welchen Einstellungen der Server gestartet wurde (Port, Netz, Passwort-Hash): zum Erkennen offener Änderungen.
    pub started: (u16, bool, String),
    /// Gekoppelte Seite (id) und wie oft sie sich geändert hat.
    page: Option<u64>,
    rev: u64,
    host_seen_rev: u64,
    host_page: Option<u64>,
    last_stamp: (u64, u64),
    ctx: egui::Context,
}

/// Auf welcher Adresse der Server lauschen darf: im lokalen Netz nur mit Passwort.
pub fn listen_ip(w: &crate::model::WebSettings) -> Result<[u8; 4], String> {
    if w.lan && w.pw_hash.is_empty() {
        return Err("Für die Freigabe im lokalen Netz brauchst du zuerst ein Passwort. Setze eines (Feld „Passwort“, dann „Setzen“) und schalte den Server dann ein.".into());
    }
    Ok(if w.lan { [0, 0, 0, 0] } else { [127, 0, 0, 1] })
}

/// Eine Meldung, die sagt, woran das Öffnen des Anschlusses gescheitert ist.
pub fn bind_error(port: u16, e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::AddrInUse => format!("Der Port {port} ist schon belegt (läuft Notizbuch oder ein anderes Programm dort?). Wähle einen anderen Port."),
        std::io::ErrorKind::PermissionDenied => format!("Der Port {port} darf nicht geöffnet werden (Berechtigung oder Firewall). Wähle einen Port ab 1024 oder erlaube Notizbuch in den Firewall-Einstellungen."),
        std::io::ErrorKind::AddrNotAvailable => format!("Die Adresse ist nicht verfügbar (kein Netz?). Port {port} konnte nicht geöffnet werden."),
        _ => format!("Port {port} lässt sich nicht öffnen: {e}"),
    }
}

/// Starten. Im lokalen Netz nur mit Passwort.
pub fn start(app: &App, ctx: &egui::Context, port: u16) -> Result<Box<Hub>, String> {
    let w = &app.lib.settings.web;
    let ip = listen_ip(w)?;
    let listener = TcpListener::bind((std::net::Ipv4Addr::from(ip), port)).map_err(|e| bind_error(port, &e))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let (tx, rx) = std::sync::mpsc::channel();
    let upload_dir = app.data_dir.join("web-uploads");
    let _ = std::fs::remove_dir_all(&upload_dir);
    let c = ctx.clone();
    let shared = Arc::new(Shared {
        ui: Mutex::new(tx),
        wake: Box::new(move || c.request_repaint()),
        tokens: Default::default(),
        limiter: Default::default(),
        salt: w.pw_salt.clone(),
        hash: w.pw_hash.clone(),
        downloads: Default::default(),
        owners: Default::default(),
        stop: AtomicBool::new(false),
        next_id: AtomicU64::new(1),
        live: AtomicUsize::new(0),
        upload_dir,
        max_clients: 8,
    });
    server::spawn(listener, shared.clone());
    // Solange der Server läuft, soll macOS das Programm nicht drosseln (App Nap), auch wenn das Fenster verdeckt ist.
    crate::macos::keep_awake(true);
    Ok(Box::new(Hub { shared, rx, sessions: vec![], addr, lan: w.lan, password: !w.pw_hash.is_empty(), started: (addr.port(), w.lan, w.pw_hash.clone()), page: None, rev: 0, host_seen_rev: 0, host_page: None, last_stamp: (0, 0), ctx: ctx.clone() }))
}

impl Hub {
    #[cfg(test)]
    pub fn dbg(&self) -> (Option<u64>, u64, u64) {
        (self.page, self.rev, self.host_seen_rev)
    }

    pub fn clients(&self) -> usize {
        self.sessions.len()
    }

    /// Adresse zum Eintippen im Browser.
    pub fn url(&self) -> String {
        let host = if self.lan { local_ip().unwrap_or_else(|| "<IP-Adresse dieses Geräts>".into()) } else { "127.0.0.1".into() };
        format!("http://{host}:{}", self.addr.port())
    }

    pub fn stop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        for s in &mut self.sessions {
            s.close();
        }
        self.sessions.clear();
        self.shared.tokens.lock().unwrap().revoke_all();
        let _ = std::fs::remove_dir_all(&self.shared.upload_dir);
        crate::macos::keep_awake(false);
    }

    fn stamp(&self, host: &App) -> (u64, u64) {
        let mut e = host.edits.wrapping_add(host.last_change.to_bits());
        let mut l = host.lib.notebooks.len() as u64;
        for s in &self.sessions {
            e = e.wrapping_add(s.app.edits).wrapping_add(s.app.last_change.to_bits());
            l = l.wrapping_add(1);
        }
        (e, l)
    }

    /// Am Anfang jedes Host-Bildes: Eingaben der Browser verarbeiten und deren Bilder rechnen.
    pub fn pump(&mut self, host: &mut App) {
        let coupled = host.lib.settings.web.coupled;
        while let Ok(m) = self.rx.try_recv() {
            match m {
                ToUi::Open { id, out } => {
                    let mut s = Session::new(host, id, out, &self.ctx);
                    if coupled {
                        if let Some(p) = self.page {
                            s.pending_page = Some(p);
                        }
                    }
                    let _ = s.out.try_send(Out::Msg(proto::ServerMsg::Hello { id, coupled }));
                    self.sessions.push(s);
                }
                ToUi::Msg(id, m) => {
                    if let Some(s) = self.sessions.iter_mut().find(|s| s.id == id) {
                        s.handle(m);
                    }
                }
                ToUi::Uploaded { sid, id, path } => {
                    if let Some(s) = self.sessions.iter_mut().find(|s| s.id == sid) {
                        s.on_upload(id, path);
                    }
                }
                ToUi::Close(id) => {
                    if let Some(i) = self.sessions.iter().position(|s| s.id == id) {
                        self.sessions.remove(i).close();
                    }
                }
            }
        }
        // Host: gekoppelte Seite übernehmen; sonst bei verschobenen Listen auf der eigenen Seite bleiben.
        if coupled && self.rev != self.host_seen_rev {
            if let Some(p) = self.page {
                host.go_page_id(p);
            }
        } else if let Some(p) = self.host_page {
            if host.cur_page().map(|c| c.id) != Some(p) {
                host.go_page_id(p);
            }
        }
        self.host_seen_rev = self.rev;
        self.host_page = host.cur_page().map(|p| p.id);

        let now = Instant::now();
        let mut changed = self.stamp(host) != self.last_stamp;
        let mut dead = vec![];
        for round in 0..3 {
            let mut any = false;
            for i in 0..self.sessions.len() {
                let s = &mut self.sessions[i];
                if !(s.wants_frame(now) || (changed && round == 0) || (any && round > 0) || (coupled && s.seen_rev != self.rev)) {
                    continue;
                }
                let before = (s.app.edits, s.app.last_change.to_bits());
                let page = if coupled { Some((self.page, self.rev)) } else { None };
                match s.run(host, page) {
                    Ok(p) => {
                        if let Some(p) = p {
                            if self.page != Some(p) {
                                self.page = Some(p);
                                self.rev += 1;
                                any = true;
                            }
                            s.seen_rev = self.rev;
                        }
                        if before != (s.app.edits, s.app.last_change.to_bits()) {
                            any = true;
                        }
                    }
                    Err(()) => dead.push(s.id),
                }
            }
            changed = false;
            if !any {
                break;
            }
        }
        for id in dead {
            if let Some(i) = self.sessions.iter().position(|s| s.id == id) {
                self.sessions.remove(i).close();
            }
        }
        self.last_stamp = self.stamp(host);
        for s in &mut self.sessions {
            s.flush_downloads(&self.shared);
        }
    }

    /// Am Ende des Host-Bildes: Seite merken, bei Kopplung weitergeben, Browser über Änderungen informieren.
    pub fn after_host(&mut self, host: &App) {
        let cur = host.cur_page().map(|p| p.id);
        // Nur wenn der Host selbst geblättert hat (nicht, wenn er gerade einem Browser gefolgt ist).
        if host.lib.settings.web.coupled && cur != self.host_page {
            if let Some(p) = cur {
                self.page = Some(p);
                self.rev += 1;
                self.host_seen_rev = self.rev;
            }
        }
        self.host_page = cur;
        if self.stamp(host) != self.last_stamp && !self.sessions.is_empty() {
            self.ctx.request_repaint();
        }
        if !self.sessions.is_empty() && self.sessions.iter().any(|s| s.wants_frame(Instant::now())) {
            self.ctx.request_repaint();
        }
    }
}

/// In `App::update` vor dem Zeichnen.
pub fn pump(app: &mut App) {
    if let Some(mut hub) = app.web_hub.take() {
        hub.pump(app);
        app.web_hub = Some(hub);
    }
}

/// In `App::update` nach dem Zeichnen.
pub fn after_host(app: &mut App) {
    if let Some(mut hub) = app.web_hub.take() {
        hub.after_host(app);
        app.web_hub = Some(hub);
    }
}

fn local_ip() -> Option<String> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_unspecified()).then(|| ip.to_string())
}

/// Reiter „Webserver“ in den Einstellungen.
pub fn prefs_ui(app: &mut App, ui: &mut egui::Ui) {
    use crate::mac;
    let running = app.web_hub.is_some();
    let note = |ui: &mut egui::Ui, t: &str| {
        ui.label(egui::RichText::new(t).font(mac::font(11.0)).color(mac::pal().secondary));
    };
    ui.horizontal(|ui| {
        let mut on = running;
        if mac::switch(ui, &mut on, "Live-Webserver") {
            if on {
                let port = app.lib.settings.web.port;
                match start(app, ui.ctx(), port) {
                    Ok(h) => {
                        app.web_hub = Some(h);
                        app.web_error.clear();
                    }
                    Err(e) => app.web_error = e,
                }
            } else if let Some(mut h) = app.web_hub.take() {
                h.stop();
                app.web_error.clear();
            }
        }
    });
    // Die Freigabe im Netz ohne Passwort gibt es nicht: ein altes Häkchen ohne Passwort wird zurückgenommen.
    if !running && app.lib.settings.web.lan && app.lib.settings.web.pw_hash.is_empty() {
        app.lib.settings.web.lan = false;
        app.web_error = "Die Freigabe im lokalen Netz wurde ausgeschaltet, weil kein Passwort gesetzt ist.".into();
    }
    if !app.web_error.is_empty() {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(app.web_error.clone()).font(mac::font(12.0)).color(egui::Color32::from_rgb(200, 60, 50)));
    }
    note(ui, "Zeigt dieses Fenster im Browser, auch auf anderen Geräten: dort lässt sich schreiben, markieren, zeichnen und blättern.");
    ui.add_space(8.0);
    if let Some(h) = &app.web_hub {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(h.url()).strong());
            if ui.small_button("Kopieren").clicked() {
                ui.ctx().copy_text(h.url());
            }
        });
        note(ui, &format!("{} Client(s) verbunden.{}", h.clients(), if h.password { "" } else { " Ohne Passwort, nur von diesem Mac aus erreichbar." }));
        ui.add_space(8.0);
    }
    let s = &mut app.lib.settings.web;
    egui::Grid::new("web_grid").num_columns(2).spacing(egui::vec2(18.0, 12.0)).min_col_width(170.0).show(ui, |ui| {
        ui.label(crate::lang::tr("Port"));
        ui.add(egui::DragValue::new(&mut s.port).range(1024..=65535));
        ui.end_row();
        ui.label(crate::lang::tr("Im lokalen Netz"));
        ui.scope(|ui| {
            let mut lan = s.lan;
            if mac::switch(ui, &mut lan, "Auch von anderen Geräten erreichbar") {
                if lan && s.pw_hash.is_empty() {
                    app.web_error = "Für die Freigabe im lokalen Netz brauchst du zuerst ein Passwort. Setze eines (Feld „Passwort“, dann „Setzen“).".into();
                } else {
                    s.lan = lan;
                    app.web_error.clear();
                }
            }
        });
        ui.end_row();
        ui.label(crate::lang::tr("Kopplung"));
        mac::switch(ui, &mut s.coupled, "Host und Browser zeigen dieselbe Seite");
        ui.end_row();
        ui.label(crate::lang::tr("Passwort"));
        let key = egui::Id::new("web_pw_entry");
        let mut pw: String = ui.data(|d| d.get_temp(key)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut pw).password(true).desired_width(140.0).hint_text(if s.pw_hash.is_empty() { "keins gesetzt" } else { "gesetzt" }));
            if ui.add_enabled(!pw.is_empty(), egui::Button::new("Setzen")).clicked() {
                (s.pw_salt, s.pw_hash) = auth::new_password(&pw);
                pw.clear();
            }
            if ui.add_enabled(!s.pw_hash.is_empty(), egui::Button::new("Entfernen")).clicked() {
                s.pw_salt.clear();
                s.pw_hash.clear();
                s.lan = false;
            }
        });
        ui.data_mut(|d| d.insert_temp(key, pw));
        ui.end_row();
    });
    ui.add_space(8.0);
    // Geänderter Port, geändertes Netz oder Passwort gelten nach einem Neustart des Servers; der geht mit einem Klick.
    let pending = app.web_hub.as_ref().is_some_and(|h| h.started != (app.lib.settings.web.port, app.lib.settings.web.lan, app.lib.settings.web.pw_hash.clone()));
    if pending {
        ui.horizontal(|ui| {
            if mac::push_button(ui, "Änderungen übernehmen", mac::ButtonKind::Primary).clicked() {
                if let Some(mut h) = app.web_hub.take() {
                    h.stop();
                }
                let port = app.lib.settings.web.port;
                match start(app, ui.ctx(), port) {
                    Ok(h) => {
                        app.web_hub = Some(h);
                        app.web_error.clear();
                    }
                    Err(e) => app.web_error = e,
                }
            }
            note(ui, "Startet den Server neu; verbundene Browser werden getrennt und müssen sich neu anmelden.");
        });
        ui.add_space(4.0);
    }
    note(ui, "Die Verbindung ist unverschlüsselt (http):");
    note(ui, "außerhalb des eigenen Heimnetzes nur über ein VPN oder einen TLS-Proxy nutzen. Siehe docs/WEBSERVER.md.");
    let _ = Duration::from_secs(0);
}
