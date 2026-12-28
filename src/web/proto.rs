//! Nachrichten zwischen Browser und Host (JSON im WebSocket). Von beiden Seiten benutzt.

use serde::{Deserialize, Serialize};

/// Umschalttasten als Bitmaske: 1 Strg, 2 Umschalt, 4 Wahl, 8 Befehl (Meta).
pub const CTRL: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const META: u8 = 8;

/// Vom Browser zum Host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Größe des Fensters in CSS-Pixeln, Pixeldichte, Mac-Browser (⌘ statt Strg), dunkles System.
    Size { w: f32, h: f32, dpr: f32, mac: bool, dark: bool },
    Move { x: f32, y: f32 },
    Leave,
    Button { x: f32, y: f32, b: u8, down: bool, m: u8 },
    Wheel { dx: f32, dy: f32, m: u8 },
    /// `k` ist `KeyboardEvent.key`.
    Key { k: String, down: bool, rep: bool, m: u8 },
    Text { s: String },
    Paste { s: String },
    Copy,
    Cut,
    Focus { on: bool },
    Zoom { f: f32 },
    /// Upload (HTTP) ist fertig; `id` aus der Aufforderung.
    Uploaded { id: u64 },
    UploadCancel,
    Ping,
}

/// Vom Host zum Browser (Text-Nachrichten; Bilder gehen binär, siehe `wire`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ServerMsg {
    Hello { id: u64, coupled: bool },
    Cursor { c: String },
    Copy { s: String },
    Open { url: String },
    /// Der Browser soll eine Datei zum Hochladen anbieten (`POST /upload?sid=<sid>&id=<id>&name=…`).
    Upload { id: u64, accept: Vec<String>, multiple: bool },
    Download { name: String, url: String },
    Note { s: String },
    Coupled { on: bool },
    Pong,
}
