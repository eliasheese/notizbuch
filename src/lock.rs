//! Protected sections: unlocking, locking and passwords.

use crate::app::App;
use crate::crypto::{self, Key};
use crate::model::*;
use crate::store;
use std::path::{Path, PathBuf};

/// Decrypted copies handed to other programs live here until the section is locked or the app quits.
pub fn wipe_open_files(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir.join(".offen"));
}

impl App {
    pub fn protected(&self, sid: u64) -> bool {
        self.lib.secmeta.get(&sid).is_some_and(|m| m.lock.is_some() || m.pw.is_some())
    }

    fn section_mut(&mut self, sid: u64) -> Option<&mut Section> {
        self.lib.notebooks.iter_mut().flat_map(|n| n.sections.iter_mut()).find(|s| s.id == sid)
    }

    /// Opens a section with its password. `false` if it is wrong.
    pub fn unlock(&mut self, sid: u64, password: &str) -> bool {
        let Some(meta) = self.lib.secmeta.get(&sid).cloned() else { return false };
        if let Some(lock) = &meta.lock {
            let Some(key) = lock.key(password) else { return false };
            let mut failed = 0;
            if let Some(sec) = self.section_mut(sid) {
                for s in std::mem::take(&mut sec.sealed) {
                    match store::open_page(&key, &s) {
                        Some(p) => sec.pages.push(p),
                        None => {
                            failed += 1;
                            sec.sealed.push(s);
                        }
                    }
                }
            }
            if failed > 0 {
                self.status = format!("{failed} Seite(n) sind beschädigt und bleiben verschlossen");
            }
            self.keys.insert(sid, key);
            self.unlocked.insert(sid);
            true
        } else if meta.pw == Some(pw_hash(password)) {
            // A lock from before encryption becomes a real one now.
            self.unlocked.insert(sid);
            self.set_password(sid, password);
            true
        } else {
            false
        }
    }

    /// Can the system encrypt with the keys that are open? Checked before something is moved to a closed
    /// place (trash, lock), so a failure leaves everything as it was.
    pub fn crypto_ok(&mut self) -> bool {
        let ok = self.keys.values().all(|k| k.try_seal(b"Notizbuch").is_some());
        if !ok {
            self.status = "Die Verschlüsselung ist auf diesem System fehlgeschlagen; es wurde nichts geändert.".into();
        }
        ok
    }

    pub fn lock_section(&mut self, sid: u64) {
        if !self.crypto_ok() {
            return;
        }
        if self.recording.is_some() {
            self.toggle_recording();
        }
        let now = self.last_save;
        self.autosave(now, true);
        let mut ids = vec![];
        if let Some(key) = self.keys.remove(&sid) {
            if let Some(sec) = self.section_mut(sid) {
                let mut sealed: Vec<Sealed> = sec.pages.drain(..).map(|p| store::seal_page(&key, &p)).collect();
                sealed.append(&mut sec.sealed);
                ids = sealed.iter().map(|s| s.id).collect();
                sec.sealed = sealed;
            }
        }
        self.unlocked.remove(&sid);
        // Nothing readable stays behind in memory.
        self.undo.clear();
        self.redo.clear();
        for id in ids {
            self.versions.remove(&id);
        }
        self.textures.clear();
        self.spell_cache.clear();
        crate::macos::stop_playing();
        wipe_open_files(&self.data_dir);
        self.reset_focus();
        self.clamp_nav();
    }

    pub fn lock_all(&mut self) {
        let open: Vec<u64> = self.unlocked.iter().copied().collect();
        for sid in open {
            self.lock_section(sid);
        }
        if self.lib.settings.lib_lock.is_some() {
            // The whole library goes back behind its password.
            self.lib_pw = None;
            self.lib_gate = true;
            self.gate_pw.clear();
            self.gate_err = false;
        }
        self.status = "Geschützte Abschnitte sind gesperrt".into();
    }

    /// Protects an open section, or gives it a new password.
    pub fn set_password(&mut self, sid: u64, password: &str) {
        if self.is_locked(sid) {
            return;
        }
        // First the new key: if the system cannot make one, nothing changes (not even the old protection).
        let made = crypto::try_new_salt().and_then(|salt| Key::try_derive(password, salt)).and_then(|k| Lock::try_new(&k).map(|l| (k, l)));
        let Some((key, lock)) = made else {
            self.status = "Die Verschlüsselung ist auf diesem System fehlgeschlagen; der Abschnitt bleibt unverändert.".into();
            return;
        };
        // A change goes by way of no password, so a crash never leaves two keys behind.
        if self.lib.secmeta.get(&sid).is_some_and(|m| m.lock.is_some()) && !self.remove_password(sid) {
            return;
        }
        self.keys.insert(sid, key.clone());
        self.unlocked.insert(sid);
        let meta = self.lib.secmeta.entry(sid).or_default();
        meta.lock = Some(lock);
        meta.pw = None;
        let mut pages = vec![];
        for t in self.lib.trash.iter_mut() {
            if let Trashed::Page { page, notebook, section, section_name } = &t.what {
                if *section == sid {
                    pages.push(page.clone());
                    t.what = Trashed::SealedPage { page: store::seal_page(&key, page), notebook: *notebook, section: sid, section_name: section_name.clone() };
                }
            }
        }
        self.versions_dirty = true;
        let now = self.last_save;
        self.autosave(now, true);
        for p in pages {
            if !self.no_save && !self.read_only {
                crate::safety::note_err(self.store.convert_files(&self.data_dir, &p, Some(&key), &self.keys), "Dateien verschlüsseln");
            }
        }
        self.status = "Abschnitt ist verschlüsselt. Ältere Sicherungen enthalten ihn noch im Klartext.".into();
    }

    /// Protects the whole library with one password: from now on every section is encrypted with it.
    pub fn enable_lib_lock(&mut self, password: &str) {
        let made = crypto::try_new_salt().and_then(|salt| Key::try_derive(password, salt)).and_then(|k| Lock::try_new(&k));
        let Some(lock) = made else {
            self.status = "Die Verschlüsselung ist auf diesem System fehlgeschlagen; die Bibliothek bleibt ungeschützt.".into();
            return;
        };
        self.lib.settings.lib_lock = Some(lock);
        self.lib_pw = Some(password.to_string());
        self.lib.settings.hide_locked_names = true;
        self.enforce_lib_lock(true);
        self.status = "Die ganze Bibliothek ist mit dem Kennwort geschützt. Es gibt keine Möglichkeit, es zurückzusetzen.".into();
    }

    /// While the library password is known, sections without protection (new, imported, duplicated) get it; one per frame unless `all`.
    pub fn enforce_lib_lock(&mut self, all: bool) {
        let Some(pw) = self.lib_pw.clone() else { return };
        if self.lib.settings.lib_lock.is_none() || self.read_only {
            return;
        }
        let todo: Vec<u64> = self.lib.notebooks.iter().flat_map(|n| n.sections.iter()).map(|s| s.id).filter(|sid| !self.protected(*sid)).collect();
        for sid in todo.into_iter().take(if all { usize::MAX } else { 1 }) {
            self.set_password(sid, &pw);
        }
    }

    /// The password screen: opens every section that uses the library password.
    pub fn gate_unlock(&mut self, password: &str) -> bool {
        let Some(lock) = self.lib.settings.lib_lock.clone() else {
            self.lib_gate = false;
            return true;
        };
        if lock.key(password).is_none() {
            return false;
        }
        self.lib_pw = Some(password.to_string());
        let sids: Vec<u64> = self.lib.secmeta.iter().filter(|(_, m)| m.lock.is_some()).map(|(sid, _)| *sid).collect();
        for sid in sids {
            if !self.unlocked.contains(&sid) {
                self.unlock(sid, password);
            }
        }
        self.lib_gate = false;
        self.gate_pw.clear();
        self.gate_err = false;
        true
    }

    /// Lifts the library password: sections that use it lose their protection. `false` if the password is wrong.
    pub fn disable_lib_lock(&mut self, password: &str) -> bool {
        let Some(lock) = self.lib.settings.lib_lock.clone() else { return true };
        if lock.key(password).is_none() {
            return false;
        }
        let sids: Vec<u64> = self.lib.notebooks.iter().flat_map(|n| n.sections.iter()).map(|s| s.id).collect();
        for sid in sids {
            let own = self.lib.secmeta.get(&sid).and_then(|m| m.lock.as_ref()).is_some_and(|l| l.key(password).is_some());
            if own && !self.is_locked(sid) {
                self.remove_password(sid);
            }
        }
        self.lib.settings.lib_lock = None;
        self.lib_pw = None;
        self.status = "Der Schutz der ganzen Bibliothek ist aufgehoben".into();
        true
    }

    pub fn remove_password(&mut self, sid: u64) -> bool {
        if self.is_locked(sid) {
            return false;
        }
        let key = self.keys.get(&sid).cloned();
        let mut pages = vec![];
        if let Some(key) = &key {
            for t in self.lib.trash.iter_mut() {
                if let Trashed::SealedPage { page, notebook, section, section_name } = &t.what {
                    if *section == sid {
                        if let Some(p) = store::open_page(key, page) {
                            pages.push(p.clone());
                            t.what = Trashed::Page { page: p, notebook: *notebook, section: sid, section_name: section_name.clone() };
                        }
                    }
                }
            }
        }
        if let Some(meta) = self.lib.secmeta.get_mut(&sid) {
            meta.lock = None;
            meta.pw = None;
        }
        self.versions_dirty = true;
        let now = self.last_save;
        self.autosave(now, true);
        for p in pages {
            if !self.no_save && !self.read_only {
                crate::safety::note_err(self.store.convert_files(&self.data_dir, &p, None, &self.keys), "Dateien entschlüsseln");
            }
        }
        self.status = "Schutz entfernt".into();
        true
    }

    /// Moves a page to another section. `false` if that section is locked.
    pub fn move_page(&mut self, (n, s, p): (usize, usize, usize), (tn, ts): (usize, usize)) -> bool {
        let from = self.lib.notebooks[n].sections[s].id;
        let to = self.lib.notebooks[tn].sections[ts].id;
        if self.is_locked(to) {
            self.status = "Entsperre den Zielabschnitt zuerst".into();
            return false;
        }
        let mut page = self.lib.notebooks[n].sections[s].pages.remove(p);
        page.level = 0;
        // Between two passwords the page takes copies of its files with it: a file has one key, and
        // other pages under the old password may show the same one.
        if from != to && self.protected(from) && self.protected(to) && !self.no_save {
            for c in page.items.iter_mut() {
                let (folder, file) = match &mut c.body {
                    Body::Image { file, .. } => ("bilder", file),
                    Body::File { file, .. } => ("dateien", file),
                    _ => continue,
                };
                let dir = self.data_dir.join(folder);
                let mut copy = format!("{}-{file}", self.lib.next_id);
                while dir.join(&copy).exists() {
                    self.lib.next_id += 1;
                    copy = format!("{}-{file}", self.lib.next_id);
                }
                if let Some(data) = store::read_file(&dir.join(&*file), self.keys.values()) {
                    if store::write_atomic(&dir.join(&copy), &self.keys[&to].seal(&data)).is_ok() {
                        *file = copy;
                        self.lib.next_id += 1;
                    }
                }
            }
        }
        self.versions_dirty = true;
        self.lib.notebooks[tn].sections[ts].pages.push(page);
        true
    }

    /// A section that goes to the trash goes there closed.
    pub fn seal_for_trash(&mut self, sec: &mut Section) {
        if let Some(key) = self.keys.remove(&sec.id) {
            if self.lib.secmeta.get(&sec.id).is_some_and(|m| m.lock.is_some()) {
                let mut sealed: Vec<Sealed> = sec.pages.drain(..).map(|p| store::seal_page(&key, &p)).collect();
                sealed.append(&mut sec.sealed);
                sec.sealed = sealed;
                self.undo.clear();
                self.redo.clear();
            }
            self.unlocked.remove(&sec.id);
        }
    }

    /// A path other programs can read: the file itself, or a decrypted copy of it.
    pub fn plain_path(&self, folder: &str, file: &str) -> PathBuf {
        let path = self.data_dir.join(folder).join(file);
        let mut head = [0u8; 6];
        use std::io::Read;
        if std::fs::File::open(&path).and_then(|mut f| f.read_exact(&mut head)).is_err() || !crypto::is_sealed(&head) {
            return path;
        }
        // Pictures and attachments may share a name: each folder gets its own place.
        let out = self.data_dir.join(".offen").join(folder).join(file);
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        // A copy older than its source (or from another file of the same name) is made again.
        let fresh = std::fs::metadata(&out).and_then(|m| m.modified()).ok().zip(std::fs::metadata(&path).and_then(|m| m.modified()).ok()).is_some_and(|(o, s)| o >= s);
        if !(out.exists() && fresh && size > 0) {
            if let Some(data) = store::read_file(&path, self.keys.values()) {
                if let Some(parent) = out.parent() {
                    crate::safety::note_err(std::fs::create_dir_all(parent), "Ordner für entschlüsselte Kopien anlegen");
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(self.data_dir.join(".offen"), std::fs::Permissions::from_mode(0o700));
                        let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
                    }
                }
                crate::safety::note_err(std::fs::write(&out, data), "Entschlüsselte Kopie schreiben");
            }
        }
        out
    }
}
