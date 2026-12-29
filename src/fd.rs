//! Datei- und Meldungsdialoge. Am Host sind das die echten Dialoge (`rfd`). Läuft gerade ein Bild
//! für einen Web-Client (Live-Webserver), laufen sie stattdessen über dessen Browser:
//! „Datei wählen“ wird zu einem Upload, „Sichern unter“ zu einem Download, Rückfragen gelten als abgelehnt.
//! So öffnet nie ein Dialog am Host, während jemand im Browser arbeitet.

use std::path::PathBuf;

pub use rfd::{MessageButtons, MessageDialogResult, MessageLevel};

#[derive(Default)]
pub struct FileDialog {
    inner: Option<rfd::FileDialog>,
    name: String,
    exts: Vec<String>,
}

impl FileDialog {
    pub fn new() -> Self {
        FileDialog { inner: Some(rfd::FileDialog::new()), ..Default::default() }
    }
    fn map(mut self, f: impl FnOnce(rfd::FileDialog) -> rfd::FileDialog) -> Self {
        self.inner = self.inner.take().map(f);
        self
    }
    pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        let n = self.name.clone();
        self.map(|d| d.set_file_name(n))
    }
    pub fn set_title(self, title: impl Into<String>) -> Self {
        self.map(|d| d.set_title(title))
    }
    pub fn add_filter(mut self, name: impl Into<String>, extensions: &[impl ToString]) -> Self {
        let list: Vec<String> = extensions.iter().map(|e| e.to_string()).collect();
        self.exts.extend(list.iter().map(|e| e.to_lowercase()));
        self.map(|d| d.add_filter(name, &list))
    }
    pub fn pick_file(self) -> Option<PathBuf> {
        if crate::web::in_session() {
            return crate::web::session_pick(&self.exts, false).into_iter().next();
        }
        self.inner?.pick_file()
    }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> {
        if crate::web::in_session() {
            let v = crate::web::session_pick(&self.exts, true);
            return (!v.is_empty()).then_some(v);
        }
        self.inner?.pick_files()
    }
    pub fn pick_folder(self) -> Option<PathBuf> {
        if crate::web::in_session() {
            crate::web::session_note("Ordner lassen sich im Web-Client nicht wählen.");
            return None;
        }
        self.inner?.pick_folder()
    }
    pub fn save_file(self) -> Option<PathBuf> {
        if crate::web::in_session() {
            return crate::web::session_save(&self.name);
        }
        self.inner?.save_file()
    }
}

pub struct MessageDialog {
    inner: rfd::MessageDialog,
    buttons: MessageButtons,
}

impl MessageDialog {
    pub fn new() -> Self {
        MessageDialog { inner: rfd::MessageDialog::new(), buttons: MessageButtons::Ok }
    }
    pub fn set_title(mut self, t: impl Into<String>) -> Self {
        self.inner = self.inner.set_title(t);
        self
    }
    pub fn set_description(mut self, t: impl Into<String>) -> Self {
        self.inner = self.inner.set_description(t);
        self
    }
    pub fn set_level(mut self, l: MessageLevel) -> Self {
        self.inner = self.inner.set_level(l);
        self
    }
    pub fn set_buttons(mut self, b: MessageButtons) -> Self {
        self.buttons = b.clone();
        self.inner = self.inner.set_buttons(b);
        self
    }
    /// Im Web-Client gilt jede Rückfrage als abgelehnt (nichts wird ungefragt gelöscht oder überschrieben).
    pub fn show(self) -> MessageDialogResult {
        if crate::web::in_session() {
            crate::web::session_note("Diese Rückfrage lässt sich im Web-Client nicht beantworten; sie gilt als abgelehnt. Bitte am Host ausführen.");
            return match self.buttons {
                MessageButtons::Ok => MessageDialogResult::Ok,
                MessageButtons::OkCancel => MessageDialogResult::Cancel,
                MessageButtons::YesNo => MessageDialogResult::No,
                MessageButtons::YesNoCancel => MessageDialogResult::Cancel,
                _ => MessageDialogResult::Cancel,
            };
        }
        self.inner.show()
    }
}
