//! Eine Browser-Sitzung: eigener egui-Kontext und eigene `App` (Navigation, Auswahl, Dialoge),
//! aber die Bibliothek des Hosts (siehe Modulkopf in `mod.rs`).

use super::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect};
use super::proto::{self, ClientMsg, ServerMsg};
use super::server::{Out, Shared};
use super::wire;
use crate::app::App;
use crate::commands::Cmd;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc::{SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Was ein Dialog während eines Sitzungsbildes will (Thread-lokal, solange das Bild läuft).
#[derive(Default)]
struct Dlg {
    uploads: Vec<PathBuf>,
    request: Option<(Vec<String>, bool)>,
    saves: Vec<(PathBuf, String)>,
    notes: Vec<String>,
    out_dir: PathBuf,
    counter: u32,
}

thread_local! {
    static DLG: RefCell<Option<Dlg>> = const { RefCell::new(None) };
}

pub fn in_session() -> bool {
    DLG.with(|d| d.borrow().is_some())
}

/// „Datei wählen“ im Browser: liefert die hochgeladenen Dateien, sonst bittet es den Browser darum und
/// gibt nichts zurück (der Befehl läuft nach dem Upload noch einmal und findet die Dateien dann vor).
pub fn session_pick(exts: &[String], multiple: bool) -> Vec<PathBuf> {
    DLG.with(|d| {
        let mut d = d.borrow_mut();
        let Some(d) = d.as_mut() else { return vec![] };
        if !d.uploads.is_empty() {
            return if multiple { std::mem::take(&mut d.uploads) } else { vec![d.uploads.remove(0)] };
        }
        d.request = Some((exts.to_vec(), multiple));
        vec![]
    })
}

/// „Sichern unter“: die Datei entsteht in einem Ordner des Hosts und wird danach zum Download angeboten.
pub fn session_save(name: &str) -> Option<PathBuf> {
    DLG.with(|d| {
        let mut d = d.borrow_mut();
        let d = d.as_mut()?;
        d.counter += 1;
        let shown = super::server::safe_name(name);
        let dir = d.out_dir.join(d.counter.to_string());
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join(&shown);
        d.saves.push((path.clone(), shown));
        Some(path)
    })
}

pub fn session_note(s: &str) {
    DLG.with(|d| {
        if let Some(d) = d.borrow_mut().as_mut() {
            d.notes.push(s.to_string());
        }
    });
}

/// Größtes Bild, das sich aus der Zwischenablage des Browsers einfügen lässt.
const MAX_PASTED_IMAGE: u64 = 30 << 20;

/// Breite in Punkten, unter der die Oberfläche verkleinert wird (gleicher Wert in `webclient/dist/main.js`).
pub const MIN_WIDTH: f32 = 900.0;

pub struct Session {
    pub id: u64,
    pub out: SyncSender<Out>,
    pub app: App,
    ctx: egui::Context,
    size: egui::Vec2,
    dpr: f32,
    mac: bool,
    pub(super) events: Vec<Event>,
    mods: Modifiers,
    pointer: Option<Pos2>,
    t0: Instant,
    due: Arc<Mutex<Option<Instant>>>,
    need_frame: bool,
    last_hash: u64,
    carry: Vec<(egui::TextureId, egui::epaint::ImageDelta)>,
    carry_free: Vec<egui::TextureId>,
    cursor: egui::CursorIcon,
    pub seen_rev: u64,
    pub pending_page: Option<u64>,
    pub(super) last_page: Option<u64>,
    next_upload: u64,
    upload_req: Option<(u64, Option<Cmd>)>,
    uploads_ready: Vec<PathBuf>,
    downloads: Vec<(PathBuf, String, u32)>,
    tokens: Vec<String>,
    out_dir: PathBuf,
    pub frames: u64,
}

fn empty_library() -> crate::model::Library {
    crate::model::Library { notebooks: vec![], trash: vec![], secmeta: Default::default(), next_id: 0, settings: Default::default(), templates: vec![] }
}

impl Session {
    pub fn new(host: &App, id: u64, out: SyncSender<Out>, host_ctx: &egui::Context) -> Session {
        let ctx = egui::Context::default();
        crate::style::setup_fonts(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        ctx.set_embed_viewports(true);
        let mut app = App::blank(empty_library(), host.data_dir.clone(), crate::store::Store::default(), false, None);
        app.no_save = true;
        app.web = true;
        app.zoom = host.zoom;
        let due: Arc<Mutex<Option<Instant>>> = Default::default();
        {
            let (due, host_ctx) = (due.clone(), host_ctx.clone());
            ctx.set_request_repaint_callback(move |info| {
                let at = Instant::now() + info.delay;
                let mut d = due.lock().unwrap();
                if d.map_or(true, |x| at < x) {
                    *d = Some(at);
                }
                host_ctx.request_repaint_after(info.delay);
            });
        }
        let out_dir = host.data_dir.join("web-out").join(id.to_string());
        let mut s = Session {
            id,
            out,
            app,
            ctx,
            size: egui::vec2(1280.0, 800.0),
            dpr: 1.0,
            mac: false,
            events: vec![],
            mods: Modifiers::NONE,
            pointer: None,
            t0: Instant::now(),
            due,
            need_frame: true,
            last_hash: 0,
            carry: vec![],
            carry_free: vec![],
            cursor: egui::CursorIcon::Default,
            seen_rev: 0,
            pending_page: host.cur_page().map(|p| p.id),
            last_page: None,
            next_upload: 1,
            upload_req: None,
            uploads_ready: vec![],
            downloads: vec![],
            tokens: vec![],
            out_dir,
            frames: 0,
        };
        s.app.nav_hidden = false;
        s
    }

    pub fn close(&mut self) {
        let _ = self.out.try_send(Out::Close);
        let _ = std::fs::remove_dir_all(&self.out_dir);
    }

    pub fn wants_frame(&self, now: Instant) -> bool {
        self.need_frame || !self.events.is_empty() || !self.carry.is_empty() || self.due.lock().unwrap().is_some_and(|d| d <= now)
    }

    /// Kleiner als 900 pt breite Fenster werden verkleinert dargestellt (die Oberfläche ist für mehr gebaut).
    fn scale(&self) -> f32 {
        (self.size.x / MIN_WIDTH).min(1.0)
    }

    fn set_mods(&mut self, m: u8) {
        self.mods = Modifiers {
            alt: m & proto::ALT != 0,
            ctrl: m & proto::CTRL != 0,
            shift: m & proto::SHIFT != 0,
            mac_cmd: self.mac && m & proto::META != 0,
            command: if self.mac { m & proto::META != 0 } else { m & proto::CTRL != 0 },
        };
    }

    pub fn handle(&mut self, m: ClientMsg) {
        let f = self.scale();
        let pos = move |x: f32, y: f32| egui::pos2(x / f, y / f);
        match m {
            ClientMsg::Size { w, h, dpr, mac, .. } => {
                self.size = egui::vec2(w.clamp(200.0, 8000.0), h.clamp(200.0, 8000.0));
                self.dpr = dpr.clamp(0.5, 4.0);
                self.mac = mac;
                self.need_frame = true;
                // Nach Größenänderung alles neu senden (z. B. nach Wiederverbinden).
                self.last_hash = 0;
            }
            ClientMsg::Move { x, y } => {
                let p = pos(x, y);
                self.pointer = Some(p);
                self.events.push(Event::PointerMoved(p));
            }
            ClientMsg::Leave => {
                self.pointer = None;
                self.events.push(Event::PointerGone);
            }
            ClientMsg::Button { x, y, b, down, m } => {
                self.set_mods(m);
                let p = pos(x, y);
                if self.pointer != Some(p) {
                    self.pointer = Some(p);
                    self.events.push(Event::PointerMoved(p));
                }
                let button = match b {
                    1 => PointerButton::Middle,
                    2 => PointerButton::Secondary,
                    3 => PointerButton::Extra1,
                    4 => PointerButton::Extra2,
                    _ => PointerButton::Primary,
                };
                self.events.push(Event::PointerButton { pos: p, button, pressed: down, modifiers: self.mods });
            }
            ClientMsg::Wheel { dx, dy, m } => {
                self.set_mods(m);
                self.events.push(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(-dx, -dy) / f, modifiers: self.mods });
            }
            ClientMsg::Key { k, down, rep, m } => {
                self.set_mods(m);
                let Some(key) = key_from_name(&k) else { return };
                if down && self.mods.command && !self.mods.shift && !self.mods.alt {
                    match key {
                        egui::Key::C => return self.events.push(Event::Copy),
                        egui::Key::X => return self.events.push(Event::Cut),
                        egui::Key::V => return,
                        _ => {}
                    }
                }
                self.events.push(Event::Key { key, physical_key: Some(key), pressed: down, repeat: rep, modifiers: self.mods });
            }
            ClientMsg::Text { s } => {
                if !s.is_empty() && s.chars().all(|c| !c.is_control()) {
                    self.events.push(Event::Text(s));
                }
            }
            ClientMsg::Paste { s } => self.events.push(Event::Paste(s)),
            ClientMsg::Copy => self.events.push(Event::Copy),
            ClientMsg::Cut => self.events.push(Event::Cut),
            ClientMsg::Focus { on } => self.events.push(Event::WindowFocused(on)),
            ClientMsg::Zoom { f } => self.events.push(Event::Zoom(f.clamp(0.5, 2.0))),
            ClientMsg::Uploaded { id } => {
                if let Some((rid, replay)) = self.upload_req.take() {
                    if rid == id {
                        if let Some(c) = replay {
                            self.app.pending_cmd = Some(c);
                        }
                        self.need_frame = true;
                    }
                }
            }
            ClientMsg::UploadCancel => {
                self.upload_req = None;
                self.uploads_ready.clear();
            }
            ClientMsg::Ping => {}
        }
    }

    pub fn on_upload(&mut self, id: u64, path: PathBuf) {
        // Kennung 0: ein Bild, das im Browser eingefügt wurde (kein Dialog, der darauf wartet).
        if id == 0 {
            let bytes = std::fs::metadata(&path).ok().filter(|m| m.len() <= MAX_PASTED_IMAGE).and_then(|_| std::fs::read(&path).ok());
            let _ = std::fs::remove_file(&path);
            match bytes {
                Some(b) => self.app.web_paste = Some(b),
                None => {
                    let _ = self.out.try_send(Out::Msg(ServerMsg::Note { s: "Das Bild ist zu groß zum Einfügen (höchstens 30 MB)".into() }));
                }
            }
            self.need_frame = true;
            return;
        }
        if self.upload_req.as_ref().is_some_and(|(r, _)| *r == id) {
            self.uploads_ready.push(path);
        } else {
            let _ = std::fs::remove_file(&path);
        }
    }

    /// Ein Bild rechnen. `coupled`: gekoppelte Seite und Zähler. Gibt bei Kopplung die jetzt gezeigte Seite zurück.
    pub fn run(&mut self, host: &mut App, coupled: Option<(Option<u64>, u64)>) -> Result<Option<u64>, ()> {
        *self.due.lock().unwrap() = None;
        self.need_frame = false;
        let mut raw = egui::RawInput::default();
        let (f, dpr) = (self.scale(), self.dpr);
        let rect = Rect::from_min_size(Pos2::ZERO, self.size / f);
        raw.screen_rect = Some(rect);
        raw.time = Some(self.t0.elapsed().as_secs_f64());
        raw.modifiers = self.mods;
        raw.focused = true;
        raw.events = std::mem::take(&mut self.events);
        raw.viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo { native_pixels_per_point: Some(dpr * f), focused: Some(true), inner_rect: Some(rect), outer_rect: Some(rect), ..Default::default() },
        );
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);

        std::mem::swap(&mut host.lib, &mut self.app.lib);
        // Seite: gekoppelt die gemeinsame, sonst die eigene, auch wenn sich die Listen verschoben haben.
        let target = match coupled {
            Some((page, rev)) if rev != self.seen_rev => {
                self.seen_rev = rev;
                page
            }
            _ => self.pending_page.take().or(self.last_page),
        };
        if let Some(p) = target {
            if self.app.cur_page().map(|c| c.id) != Some(p) {
                self.app.go_page_id(p);
            }
        }
        DLG.with(|d| {
            *d.borrow_mut() = Some(Dlg { uploads: std::mem::take(&mut self.uploads_ready), out_dir: self.out_dir.clone(), ..Default::default() });
        });
        let app = &mut self.app;
        let ctx = self.ctx.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ctx.run(raw, |c| app.update_web(c))));
        let dlg = DLG.with(|d| d.borrow_mut().take()).unwrap_or_default();
        // Die Seite muss gelesen werden, solange die Bibliothek noch in der Sitzung steckt.
        let shown = self.app.cur_page().map(|p| p.id);
        std::mem::swap(&mut host.lib, &mut self.app.lib);
        let Ok(full) = result else { return Err(()) };
        self.frames += 1;
        self.last_page = shown;

        for n in dlg.notes {
            self.app.status = n;
        }
        for (path, name) in dlg.saves {
            self.downloads.push((path, name, 0));
        }
        if let Some((accept, multiple)) = dlg.request {
            if self.upload_req.is_none() {
                let id = self.next_upload;
                self.next_upload += 1;
                self.upload_req = Some((id, self.app.web_cmd.clone()));
                let accept = accept.iter().map(|e| format!(".{e}")).collect();
                let _ = self.out.try_send(Out::Msg(ServerMsg::Upload { id, accept, multiple }));
            }
        }
        let po = &full.platform_output;
        if !po.copied_text.is_empty() {
            let _ = self.out.try_send(Out::Msg(ServerMsg::Copy { s: po.copied_text.clone() }));
        }
        if let Some(u) = &po.open_url {
            if u.url.starts_with("http://") || u.url.starts_with("https://") {
                let _ = self.out.try_send(Out::Msg(ServerMsg::Open { url: u.url.clone() }));
            }
        }
        if po.cursor_icon != self.cursor {
            self.cursor = po.cursor_icon;
            let _ = self.out.try_send(Out::Msg(ServerMsg::Cursor { c: css_cursor(po.cursor_icon).into() }));
        }
        // Netze und Texturen.
        let prims = self.ctx.tessellate(full.shapes, full.pixels_per_point);
        let mut sets = std::mem::take(&mut self.carry);
        sets.extend(full.textures_delta.set);
        let mut free = std::mem::take(&mut self.carry_free);
        free.extend(full.textures_delta.free);
        let raw_bytes = wire::encode_raw(&sets, &free, &prims);
        let hash = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            raw_bytes.hash(&mut h);
            h.finish()
        };
        if hash != self.last_hash || !sets.is_empty() {
            let mut payload = vec![1u8];
            payload.extend(miniz_oxide::deflate::compress_to_vec(&raw_bytes, 1));
            match self.out.try_send(Out::Frame(payload)) {
                Ok(()) => self.last_hash = hash,
                Err(TrySendError::Full(_)) => {
                    self.carry = sets;
                    self.carry_free = free;
                    self.last_hash = 0;
                }
                Err(TrySendError::Disconnected(_)) => return Err(()),
            }
        }
        Ok(coupled.map(|_| self.last_page).flatten())
    }

    /// Fertig geschriebene Dateien zum Download anbieten.
    pub fn flush_downloads(&mut self, sh: &Shared) {
        let mut keep = vec![];
        for (path, name, tries) in std::mem::take(&mut self.downloads) {
            let ready = std::fs::metadata(&path).ok().filter(|m| m.len() > 0).and_then(|m| m.modified().ok()).is_some_and(|t| t.elapsed().map_or(true, |e| e > Duration::from_millis(300)));
            if ready {
                let token = super::auth::random_hex(16);
                sh.downloads.lock().unwrap().insert(token.clone(), (path, name.clone()));
                self.tokens.push(token.clone());
                let _ = self.out.try_send(Out::Msg(ServerMsg::Download { name, url: format!("/download/{token}") }));
            } else if tries < 200 {
                keep.push((path, name, tries + 1));
                self.need_frame = true;
            }
        }
        self.downloads = keep;
    }
}

/// `KeyboardEvent.key` → egui-Taste.
pub fn key_from_name(k: &str) -> Option<egui::Key> {
    let name = match k {
        " " => "Space",
        "Esc" => "Escape",
        "Del" => "Delete",
        k if k.chars().count() == 1 => return egui::Key::from_name(&k.to_uppercase()),
        k => k,
    };
    egui::Key::from_name(name)
}

pub fn css_cursor(c: egui::CursorIcon) -> &'static str {
    use egui::CursorIcon::*;
    match c {
        PointingHand => "pointer",
        Text => "text",
        VerticalText => "vertical-text",
        Grab => "grab",
        Grabbing => "grabbing",
        Crosshair => "crosshair",
        Move | AllScroll => "move",
        NotAllowed | NoDrop => "not-allowed",
        Wait => "wait",
        Progress => "progress",
        Help => "help",
        ResizeHorizontal | ResizeColumn | ResizeEast | ResizeWest => "ew-resize",
        ResizeVertical | ResizeRow | ResizeNorth | ResizeSouth => "ns-resize",
        ResizeNeSw | ResizeNorthEast | ResizeSouthWest => "nesw-resize",
        ResizeNwSe | ResizeNorthWest | ResizeSouthEast => "nwse-resize",
        ZoomIn => "zoom-in",
        ZoomOut => "zoom-out",
        None => "none",
        _ => "default",
    }
}

#[cfg(test)]
pub fn enter_for_test() {
    DLG.with(|d| *d.borrow_mut() = Some(Dlg::default()));
}
#[cfg(test)]
pub fn leave_for_test() {
    DLG.with(|d| *d.borrow_mut() = None);
}
