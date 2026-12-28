//! The library on disk: `bibliothek/index.json` with everything but the pages, and one file per page
//! in `bibliothek/seiten`. Pages of protected sections are written encrypted, and so are the pictures
//! and attachments on them. Only files that changed are written.

use crate::crypto::{self, Key};
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub type Keys = HashMap<u64, Key>;

#[derive(Serialize, Deserialize)]
struct PageRef {
    id: u64,
    #[serde(default)]
    sealed: bool,
}

#[derive(Serialize, Deserialize)]
struct Index {
    version: u32,
    library: Library,
    /// Pages of each section, in order.
    pages: std::collections::BTreeMap<u64, Vec<PageRef>>,
}

enum Saved {
    Plain(Page),
    /// The encrypted bytes and, if it was encrypted here, what went into them.
    Sealed(Vec<u8>, Option<([u8; 16], Page)>),
    /// Could not be read; the file is left alone.
    Broken,
}

#[derive(Default)]
pub struct Store {
    saved: HashMap<u64, Saved>,
    index: String,
    /// What happened while loading that the user should hear about (rescued index, damaged pages).
    pub notice: Option<String>,
    /// Size and time of each page file as this app last wrote or read it: another machine (a sync
    /// service) changing it in between is noticed before it is overwritten.
    stamps: HashMap<PathBuf, (u64, std::time::SystemTime)>,
    /// Pages changed from outside whose disk version was kept aside before ours replaced it.
    conflicts: Vec<String>,
    /// The disk version of a plain page that was changed from outside (page number, page), to be
    /// added as a page of its own.
    conflict_pages: Vec<(u64, Page)>,
    /// Files already known to be encrypted with the key of this salt.
    checked: HashMap<PathBuf, [u8; 16]>,
}

fn stamp_of(path: &Path) -> Option<(u64, std::time::SystemTime)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// Title of the stand-in for a page that could not be read.
pub const BROKEN_TITLE: &str = "Nicht lesbare Seite";

/// Reads `index.json`. If that fails: the copy from before the last write (`index.json.bak`), then the
/// newest daily backup together with the page files that are still there. The damaged file is kept as
/// `index-defekt-<zeit>.json`, never overwritten.
fn read_index(dir: &Path) -> Result<(Index, String, Option<String>), String> {
    let file = root(dir).join("index.json");
    let first = std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Index>(&t).map(|i| (i, t)).map_err(|e| e.to_string()));
    let err = match first {
        Ok((i, t)) => return Ok((i, t, None)),
        Err(e) => e,
    };
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    let keep_damaged = || {
        if let Ok(data) = std::fs::read(&file) {
            crate::safety::note_err(write_atomic(&root(dir).join(format!("index-defekt-{stamp}.json")), &data), "Beschädigte index.json sichern");
        }
    };
    // 1. The copy of the last good write.
    let bak = root(dir).join("index.json.bak");
    if let Some((i, t)) = std::fs::read_to_string(&bak).ok().and_then(|t| serde_json::from_str::<Index>(&t).ok().map(|i| (i, t))) {
        keep_damaged();
        let _ = write_atomic(&file, t.as_bytes());
        return Ok((i, t, Some("Die Strukturdatei war beschädigt und wurde aus der letzten guten Fassung wiederhergestellt. Die beschädigte liegt als index-defekt-….json daneben.".into())));
    }
    // 2. The newest daily backup that can be read, with the pages that are on disk now.
    let mut backups: Vec<PathBuf> = std::fs::read_dir(dir.join("sicherungen")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    backups.sort();
    for path in backups.iter().rev() {
        let Some(lib) = std::fs::read(path).ok().and_then(|d| serde_json::from_slice::<Library>(&d).ok()) else { continue };
        if lib.notebooks.is_empty() {
            continue;
        }
        let mut pages = std::collections::BTreeMap::new();
        let seiten = root(dir).join("seiten");
        let _ = std::fs::create_dir_all(&seiten);
        for nb in &lib.notebooks {
            for s in &nb.sections {
                let mut list = vec![];
                for p in &s.pages {
                    // A page file that is still there is newer than the backup.
                    if !page_file(dir, p.id, false).exists() {
                        if let Ok(json) = serde_json::to_vec(p) {
                            let _ = write_atomic(&page_file(dir, p.id, false), &json);
                        }
                    }
                    list.push(PageRef { id: p.id, sealed: false });
                }
                for p in &s.sealed {
                    if !page_file(dir, p.id, true).exists() && !p.data.is_empty() {
                        let _ = write_atomic(&page_file(dir, p.id, true), &crypto::from_b64(&p.data));
                    }
                    list.push(PageRef { id: p.id, sealed: true });
                }
                pages.insert(s.id, list);
            }
        }
        let index = Index { version: 1, library: without_pages(&lib), pages };
        let Ok(text) = serde_json::to_string(&index) else { continue };
        keep_damaged();
        let _ = write_atomic(&file, text.as_bytes());
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        return Ok((index, text, Some(format!("Die Strukturdatei war nicht lesbar. Aufbau aus der Sicherung {name}; Seiten, die noch auf der Platte lagen, sind neuer und wurden behalten. Die beschädigte Datei liegt als index-defekt-….json daneben."))));
    }
    Err(err)
}

fn root(dir: &Path) -> PathBuf {
    dir.join("bibliothek")
}
fn page_file(dir: &Path, id: u64, sealed: bool) -> PathBuf {
    root(dir).join("seiten").join(format!("{id}.{}", if sealed { "nbp" } else { "json" }))
}

pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)?;
    // The rename itself lives in the folder: on Linux and network drives it is only safe after this.
    if let Some(dir) = path.parent() {
        if let Ok(d) = std::fs::File::open(dir) {
            let _ = d.sync_all();
        }
    }
    Ok(())
}

fn tmp_of(path: &Path) -> PathBuf {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    PathBuf::from(tmp)
}

/// Hands a written file to the disk. On the Mac `sync_all` empties the whole cache of the drive and
/// takes milliseconds each time; a batch needs that only once (`Batch::commit`), so plain `fsync` is
/// enough per file. Elsewhere `sync_all` is already the plain `fsync`.
fn flush_for_batch(f: &std::fs::File) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        extern "C" {
            fn fsync(fd: i32) -> i32;
        }
        if unsafe { fsync(f.as_raw_fd()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    f.sync_all()
}

/// A page file that waits under its `.tmp` name, and what is remembered once it is in place.
struct Staged {
    id: u64,
    target: PathBuf,
    saved: Saved,
}

/// Many page files written at once, as safe as `write_atomic` for each: first all contents, then one
/// flush of the drive, only then the renames, then one flush of the folder. No old file is replaced
/// before its successor is on the disk.
#[derive(Default)]
struct Batch(Vec<Staged>);

impl Batch {
    fn stage(&mut self, id: u64, target: PathBuf, data: &[u8], saved: Saved) -> std::io::Result<()> {
        use std::io::Write;
        // The same file twice: the later content is the one that counts.
        self.0.retain(|s| s.target != target);
        let mut f = std::fs::File::create(tmp_of(&target))?;
        f.write_all(data)?;
        flush_for_batch(&f)?;
        self.0.push(Staged { id, target, saved });
        Ok(())
    }

    /// The flush that everything staged needs before it may be renamed.
    fn flush(&self) -> std::io::Result<()> {
        #[cfg(target_os = "macos")]
        if let Some(last) = self.0.last() {
            std::fs::File::open(tmp_of(&last.target))?.sync_all()?;
        }
        Ok(())
    }
}

/// Deletes `*.tmp` files that a crash left behind in the data folder and the page folder
/// (only the names `write_atomic` makes: `<file>.tmp`).
pub fn clean_tmp(dir: &Path) -> usize {
    let mut n = 0;
    for d in [dir.to_path_buf(), root(dir).join("seiten"), dir.join("sicherungen")] {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".json.tmp") || name.ends_with(".nbp.tmp") || name.ends_with(".txt.tmp") {
                if std::fs::remove_file(e.path()).is_ok() {
                    n += 1;
                }
            }
        }
    }
    n
}

/// Writes a new file next to `dir`: `<stem><n>.<ext>`, taking the next free number if the name is
/// taken. Never overwrites. Returns the file name.
pub fn write_new(dir: &Path, stem: &str, ext: &str, data: &[u8]) -> std::io::Result<String> {
    use std::io::Write;
    let _ = std::fs::create_dir_all(dir);
    for n in 0..10_000u32 {
        let name = if n == 0 { format!("{stem}.{ext}") } else { format!("{stem}-{n}.{ext}") };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(&name)) {
            Ok(mut f) => {
                f.write_all(data)?;
                return Ok(name);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "kein freier Dateiname"))
}

pub fn exists(dir: &Path) -> bool {
    root(dir).join("index.json").exists()
}

/// Encrypts one page. The page number is taken from the list when it is opened again.
pub fn seal_page(key: &Key, page: &Page) -> Sealed {
    try_seal_page(key, page).expect("encryption failed")
}

/// `None` if the page cannot be serialized or the system fails to encrypt: nothing is then written or dropped.
pub fn try_seal_page(key: &Key, page: &Page) -> Option<Sealed> {
    let json = serde_json::to_vec(page).ok()?;
    Some(Sealed { id: page.id, data: crypto::to_b64(&key.try_seal(&json)?) })
}

pub fn open_page(key: &Key, sealed: &Sealed) -> Option<Page> {
    let plain = key.open(&crypto::from_b64(&sealed.data))?;
    let mut page: Page = serde_json::from_slice(&plain).ok()?;
    page.id = sealed.id;
    page.sanitize();
    Some(page)
}

/// The files a page shows: (folder, name).
fn files(page: &Page) -> impl Iterator<Item = (&'static str, &String)> {
    page.items.iter().filter_map(|c| match &c.body {
        Body::Image { file, .. } => Some(("bilder", file)),
        Body::File { file, .. } => Some(("dateien", file)),
        _ => None,
    })
}

/// A picture or attachment, decrypted if it needs to be.
pub fn read_file<'a>(path: &Path, keys: impl IntoIterator<Item = &'a Key>) -> Option<Vec<u8>> {
    let data = std::fs::read(path).ok()?;
    if !crypto::is_sealed(&data) {
        return Some(data);
    }
    keys.into_iter().find_map(|k| k.open(&data))
}

/// Reads and parses page files on several threads: id → page (`None` if unreadable).
fn read_pages_parallel(work: Vec<(u64, PathBuf)>) -> HashMap<u64, Option<Page>> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    if threads < 2 || work.len() < 64 {
        return HashMap::new();
    }
    let chunk = work.len().div_ceil(threads);
    let mut out = HashMap::with_capacity(work.len());
    std::thread::scope(|sc| {
        let jobs: Vec<_> = work
            .chunks(chunk)
            .map(|part| {
                sc.spawn(move || {
                    part.iter().map(|(id, file)| (*id, std::fs::read(file).ok().and_then(|d| serde_json::from_slice::<Page>(&d).ok()))).collect::<Vec<_>>()
                })
            })
            .collect();
        for j in jobs {
            // A thread that panicked leaves its pages to the sequential path.
            if let Ok(done) = j.join() {
                out.extend(done);
            }
        }
    });
    out
}

impl Store {
    /// Reads the per-page library. `Ok(None)` if there is none yet.
    pub fn load(dir: &Path) -> Result<Option<(Library, Store, usize)>, String> {
        if !exists(dir) {
            return Ok(None);
        }
        let (index, text, notice) = read_index(dir)?;
        let mut lib = index.library;
        let mut store = Store { index: text, notice, ..Default::default() };
        let mut broken = 0;
        // Die Seitendateien werden auf mehreren Kernen gelesen und gedeutet; der Rest läuft der Reihe nach.
        let mut parsed = read_pages_parallel(lib.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| index.pages.get(&s.id).into_iter().flatten()).filter(|r| !r.sealed).map(|r| (r.id, page_file(dir, r.id, false))).collect());
        for nb in lib.notebooks.iter_mut() {
            for sec in nb.sections.iter_mut() {
                for r in index.pages.get(&sec.id).into_iter().flatten() {
                    let file = page_file(dir, r.id, r.sealed);
                    if r.sealed {
                        match std::fs::read(&file) {
                            Ok(data) if crypto::is_sealed(&data) => {
                                store.written(&file);
                                sec.sealed.push(Sealed { id: r.id, data: crypto::to_b64(&data) });
                                store.saved.insert(r.id, Saved::Sealed(data, None));
                            }
                            _ => {
                                sec.sealed.push(Sealed { id: r.id, data: String::new() });
                                store.saved.insert(r.id, Saved::Broken);
                                broken += 1;
                            }
                        }
                    } else {
                        store.written(&file);
                        match parsed.remove(&r.id).unwrap_or_else(|| std::fs::read(&file).ok().and_then(|d| serde_json::from_slice::<Page>(&d).ok())) {
                            Some(mut page) => {
                                page.sanitize();
                                // Saved as read (before sanitizing) would rewrite every damaged page at once;
                                // what was repaired is saved with the next change of that page.
                                store.saved.insert(r.id, Saved::Plain(page.clone()));
                                sec.pages.push(page);
                            }
                            None => {
                                // The file stays as it is; a copy goes to `seiten/.defekt/` once.
                                let aside = root(dir).join("seiten").join(".defekt");
                                if file.exists() && std::fs::create_dir_all(&aside).is_ok() {
                                    let to = aside.join(file.file_name().unwrap_or_default());
                                    if !to.exists() {
                                        crate::safety::note_err(std::fs::copy(&file, to), "Defekte Seite sichern");
                                    }
                                }
                                sec.pages.push(Page::new(r.id, BROKEN_TITLE));
                                store.saved.insert(r.id, Saved::Broken);
                                broken += 1;
                            }
                        }
                    }
                }
            }
        }
        lib.raise_next_id();
        let renumbered = lib.fix_duplicate_page_ids();
        if renumbered > 0 {
            let note = format!("{renumbered} Seite(n) hatten eine doppelte Nummer und haben eine neue bekommen.");
            store.notice = Some(match store.notice.take() {
                Some(n) => format!("{n} {note}"),
                None => note,
            });
        }
        Ok(Some((lib, store, broken)))
    }

    /// Before a page file is written: was it changed from outside since this app last touched it? Then the
    /// disk version is copied to `seiten/.konflikt/` first, so neither version is lost.
    fn guard_write(&mut self, dir: &Path, path: &Path) {
        let (Some(known), Some(now)) = (self.stamps.get(path).copied(), stamp_of(path)) else { return };
        if known == now {
            return;
        }
        let aside = root(dir).join("seiten").join(".konflikt");
        let name = format!("{}-{}", chrono::Local::now().format("%Y-%m-%d-%H%M%S"), path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        if std::fs::create_dir_all(&aside).is_ok() && std::fs::copy(path, aside.join(&name)).is_ok() {
            if path.extension().is_some_and(|e| e == "json") {
                if let Some(page) = std::fs::read(path).ok().and_then(|d| serde_json::from_slice::<Page>(&d).ok()) {
                    let id = page.id;
                    self.conflict_pages.push((id, page));
                }
            }
            self.conflicts.push(format!("Die Seitendatei {} wurde von außen geändert; die andere Fassung liegt als {name} in seiten/.konflikt.", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
        }
    }

    /// Puts the staged page files in place. Only what was renamed counts as saved; the rest is written
    /// again next time.
    fn commit(&mut self, dir: &Path, batch: Batch, errs: &mut Vec<std::io::Error>) {
        if batch.0.is_empty() {
            return;
        }
        if let Err(e) = batch.flush() {
            errs.extend(batch.0.iter().map(|_| std::io::Error::new(e.kind(), e.to_string())));
            return;
        }
        for s in batch.0 {
            self.guard_write(dir, &s.target);
            match std::fs::rename(tmp_of(&s.target), &s.target) {
                Ok(()) => {
                    self.written(&s.target);
                    self.saved.insert(s.id, s.saved);
                }
                Err(e) => errs.push(e),
            }
        }
        if let Ok(d) = std::fs::File::open(root(dir).join("seiten")) {
            let _ = d.sync_all();
        }
    }

    fn written(&mut self, path: &Path) {
        if let Some(s) = stamp_of(path) {
            self.stamps.insert(path.to_path_buf(), s);
        }
    }

    /// The other versions of pages changed from outside, for `App` to add as pages.
    pub fn take_conflict_pages(&mut self) -> Vec<(u64, Page)> {
        std::mem::take(&mut self.conflict_pages)
    }

    /// What `save` found changed from outside since the last call.
    pub fn take_conflicts(&mut self) -> Vec<String> {
        std::mem::take(&mut self.conflicts)
    }

    /// Is this page a stand-in for a file that could not be read?
    pub fn is_broken(&self, id: u64) -> bool {
        matches!(self.saved.get(&id), Some(Saved::Broken))
    }

    /// Writes what changed since the last call. A page that fails does not stop the others; the index
    /// is only replaced when every page it points to is in place.
    pub fn save(&mut self, dir: &Path, lib: &Library, keys: &Keys) -> std::io::Result<()> {
        std::fs::create_dir_all(root(dir).join("seiten"))?;
        let protected = |sid: u64| lib.secmeta.get(&sid).is_some_and(|m| m.lock.is_some());
        self.record_new_locks(dir, lib)?;
        // Files that an unprotected page shows stay readable.
        let mut open_files: HashSet<(&str, &String)> = HashSet::new();
        for nb in &lib.notebooks {
            for s in nb.sections.iter().filter(|s| !protected(s.id)) {
                s.pages.iter().for_each(|p| open_files.extend(files(p)));
            }
        }
        for t in &lib.trash {
            match &t.what {
                Trashed::Page { page, .. } => open_files.extend(files(page)),
                Trashed::Section { section, .. } => section.pages.iter().for_each(|p| open_files.extend(files(p))),
                Trashed::SealedPage { .. } => {}
            }
        }
        lib.templates.iter().for_each(|p| open_files.extend(files(p)));

        let mut refs = std::collections::BTreeMap::new();
        let mut live: HashMap<u64, bool> = HashMap::new();
        let mut errs: Vec<std::io::Error> = vec![];
        let mut batch = Batch::default();
        // Writes one page's files; on a failure the page is noted and the next one is tried.
        macro_rules! tryp {
            ($e:expr, $id:expr, $sealed:expr, $list:expr, $live:expr) => {
                match $e {
                    Ok(v) => v,
                    Err(e) => {
                        errs.push(e.into());
                        $list.push(PageRef { id: $id, sealed: $sealed });
                        $live.insert($id, $sealed);
                        continue;
                    }
                }
            };
        }
        for nb in &lib.notebooks {
            for sec in &nb.sections {
                let key = if protected(sec.id) { keys.get(&sec.id) } else { None };
                let mut list = vec![];
                for page in &sec.pages {
                    if matches!(self.saved.get(&page.id), Some(Saved::Broken)) {
                        list.push(PageRef { id: page.id, sealed: false });
                        live.insert(page.id, false);
                        continue;
                    }
                    match key {
                        Some(key) => {
                            let same = matches!(self.saved.get(&page.id), Some(Saved::Sealed(_, Some((salt, p)))) if *salt == key.salt && p == page);
                            if !same {
                                let mut moved: std::io::Result<()> = Ok(());
                                for (folder, name) in files(page) {
                                    if !open_files.contains(&(folder, name)) {
                                        moved = moved.and_then(|_| self.encrypt_file(&dir.join(folder).join(name), key, keys));
                                    }
                                }
                                tryp!(moved, page.id, true, list, live);
                                let json = tryp!(serde_json::to_vec(page), page.id, true, list, live);
                                let data = tryp!(key.try_seal(&json).ok_or_else(|| std::io::Error::other("Verschlüsselung fehlgeschlagen")), page.id, true, list, live);
                                let saved = Saved::Sealed(data.clone(), Some((key.salt, page.clone())));
                                tryp!(batch.stage(page.id, page_file(dir, page.id, true), &data, saved), page.id, true, list, live);
                            }
                            list.push(PageRef { id: page.id, sealed: true });
                            live.insert(page.id, true);
                        }
                        None => {
                            let same = matches!(self.saved.get(&page.id), Some(Saved::Plain(p)) if p == page);
                            if !same {
                                let mut moved: std::io::Result<()> = Ok(());
                                for (folder, name) in files(page) {
                                    moved = moved.and_then(|_| self.decrypt_file(&dir.join(folder).join(name), keys));
                                }
                                tryp!(moved, page.id, false, list, live);
                                let json = tryp!(serde_json::to_vec(page), page.id, false, list, live);
                                tryp!(batch.stage(page.id, page_file(dir, page.id, false), &json, Saved::Plain(page.clone())), page.id, false, list, live);
                            }
                            list.push(PageRef { id: page.id, sealed: false });
                            live.insert(page.id, false);
                        }
                    }
                }
                for s in &sec.sealed {
                    if !s.data.is_empty() {
                        let data = crypto::from_b64(&s.data);
                        if !matches!(self.saved.get(&s.id), Some(Saved::Sealed(d, _)) if *d == data) {
                            let saved = Saved::Sealed(data.clone(), None);
                            tryp!(batch.stage(s.id, page_file(dir, s.id, true), &data, saved), s.id, true, list, live);
                        }
                    }
                    list.push(PageRef { id: s.id, sealed: true });
                    live.insert(s.id, true);
                }
                refs.insert(sec.id, list);
            }
        }

        // All page files are in place before the index points to them or anything is deleted.
        self.commit(dir, batch, &mut errs);
        if !errs.is_empty() {
            // Nothing is deleted and the old index stays: it only points to files that exist.
            let first = errs.remove(0);
            return Err(std::io::Error::new(first.kind(), format!("{} Seite(n) nicht geschrieben: {first}", errs.len() + 1)));
        }
        let index = serde_json::to_string(&Index { version: 1, library: without_pages(lib), pages: refs })?;
        if index != self.index {
            // The last good index stays next to the new one.
            if !self.index.is_empty() {
                crate::safety::note_err(write_atomic(&root(dir).join("index.json.bak"), self.index.as_bytes()), "index.json.bak schreiben");
            }
            write_atomic(&root(dir).join("index.json"), index.as_bytes())?;
            self.index = index;
        }

        // Only now, with the new index in place, files that nothing refers to any more go.
        let gone: Vec<u64> = self.saved.iter().filter(|(id, s)| !live.contains_key(id) && !matches!(s, Saved::Broken)).map(|(id, _)| *id).collect();
        for id in gone {
            self.saved.remove(&id);
            crate::safety::note_err(std::fs::remove_file(page_file(dir, id, false)), "Seitendatei entfernen");
            crate::safety::note_err(std::fs::remove_file(page_file(dir, id, true)), "Seitendatei entfernen");
        }
        // A page that changed between plain and encrypted leaves no copy of the other kind behind.
        for (id, sealed) in live {
            if !matches!(self.saved.get(&id), Some(Saved::Broken)) {
                let other = page_file(dir, id, !sealed);
                if other.exists() {
                    crate::safety::note_err(std::fs::remove_file(other), "Alte Seitenfassung entfernen");
                }
            }
        }
        Ok(())
    }

    /// The salt of a new password must be on disk before anything is encrypted with it: otherwise a
    /// crash in between would leave files that no password opens.
    fn record_new_locks(&mut self, dir: &Path, lib: &Library) -> std::io::Result<()> {
        if self.index.is_empty() {
            let new = lib.secmeta.values().any(|m| m.lock.is_some());
            if new {
                let index = serde_json::to_string(&Index { version: 1, library: without_pages(lib), pages: Default::default() })?;
                if !exists(dir) {
                    write_atomic(&root(dir).join("index.json"), index.as_bytes())?;
                }
            }
            return Ok(());
        }
        let mut on_disk: Index = serde_json::from_str(&self.index)?;
        let mut changed = false;
        for (sid, meta) in &lib.secmeta {
            if let Some(lock) = &meta.lock {
                let old = on_disk.library.secmeta.entry(*sid).or_default();
                if old.lock.is_none() {
                    old.lock = Some(lock.clone());
                    changed = true;
                }
            }
        }
        if changed {
            let index = serde_json::to_string(&on_disk)?;
            write_atomic(&root(dir).join("index.json"), index.as_bytes())?;
            self.index = index;
        }
        Ok(())
    }

    /// Encrypts or decrypts the files of a page outside the sections (in the trash).
    pub fn convert_files(&mut self, dir: &Path, page: &Page, key: Option<&Key>, keys: &Keys) -> std::io::Result<()> {
        for (folder, name) in files(page) {
            let path = dir.join(folder).join(name);
            match key {
                Some(k) => self.encrypt_file(&path, k, keys)?,
                None => self.decrypt_file(&path, keys)?,
            }
        }
        Ok(())
    }

    fn encrypt_file(&mut self, path: &Path, key: &Key, keys: &Keys) -> std::io::Result<()> {
        if self.checked.get(path) == Some(&key.salt) {
            return Ok(());
        }
        let Ok(data) = std::fs::read(path) else { return Ok(()) };
        if key.open(&data).is_none() {
            let plain = if crypto::is_sealed(&data) {
                match keys.values().find_map(|k| k.open(&data)) {
                    Some(p) => p,
                    None => return Ok(()), // Belongs to another password; leave it.
                }
            } else {
                data
            };
            let sealed = key.try_seal(&plain).ok_or_else(|| std::io::Error::other("Verschlüsselung fehlgeschlagen"))?;
            write_atomic(path, &sealed)?;
        }
        self.checked.insert(path.to_path_buf(), key.salt);
        Ok(())
    }

    fn decrypt_file(&mut self, path: &Path, keys: &Keys) -> std::io::Result<()> {
        use std::io::Read;
        let mut head = [0u8; 6];
        if std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_err() || !crypto::is_sealed(&head) {
            return Ok(());
        }
        self.checked.remove(path);
        match read_file(path, keys.values()) {
            Some(plain) => write_atomic(path, &plain),
            None => Ok(()),
        }
    }
}

/// Everything but the pages, without copying them first.
fn without_pages(lib: &Library) -> Library {
    Library {
        notebooks: lib
            .notebooks
            .iter()
            .map(|n| Notebook {
                id: n.id,
                name: n.name.clone(),
                color: n.color,
                expanded: n.expanded,
                archived: n.archived,
                sections: n.sections.iter().map(|s| Section { id: s.id, name: s.name.clone(), color: s.color, pages: vec![], sealed: vec![] }).collect(),
            })
            .collect(),
        trash: lib.trash.clone(),
        secmeta: lib.secmeta.clone(),
        next_id: lib.next_id,
        settings: lib.settings.clone(),
        templates: lib.templates.clone(),
    }
}

/// The whole library in one file's worth, with protected sections encrypted: for backups.
pub fn sealed_copy(lib: &Library, keys: &Keys) -> Library {
    let mut copy = lib.clone();
    for nb in copy.notebooks.iter_mut() {
        for s in nb.sections.iter_mut() {
            if let (Some(_), Some(key)) = (copy.secmeta.get(&s.id).and_then(|m| m.lock.as_ref()), keys.get(&s.id)) {
                // A page that cannot be sealed is left out of the copy: never written readable, never a panic.
                let mut sealed: Vec<Sealed> = s.pages.drain(..).filter_map(|p| crate::safety::note_err(try_seal_page(key, &p).ok_or("Verschlüsselung fehlgeschlagen"), "Sicherungskopie")).collect();
                sealed.append(&mut s.sealed);
                s.sealed = sealed;
            }
        }
    }
    copy
}

/// Moves a single-file library to the per-page layout. The old file is renamed only after the new one
/// has been read back and found equal.
pub fn migrate(dir: &Path, lib: &Library) -> Result<Store, String> {
    let mut store = Store::default();
    store.save(dir, lib, &Keys::new()).map_err(|e| e.to_string())?;
    let back = Store::load(dir)?.ok_or("nichts geschrieben")?;
    if back.0 != *lib || back.2 != 0 {
        let _ = std::fs::remove_file(root(dir).join("index.json"));
        return Err("Die neue Ablage stimmt nicht mit der alten Datei überein".into());
    }
    let old = dir.join("library.json");
    if old.exists() {
        std::fs::rename(&old, dir.join("library-vor-seitenspeicher.json")).map_err(|e| e.to_string())?;
    }
    Ok(store)
}

fn host_name() -> String {
    std::process::Command::new("hostname").output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|h| !h.is_empty()).unwrap_or_else(|| "unbekannt".into())
}

/// The `sperre` file names the computer and the time of the last start. Another computer: say so.
pub fn other_host_hint(previous: &str, me: &str) -> Option<String> {
    let mut lines = previous.lines();
    let (host, when) = (lines.next()?.trim(), lines.next().unwrap_or("").trim());
    (!host.is_empty() && host != me).then(|| format!("Zuletzt war „{host}“ ({when}) in diesem Ordner. Arbeiten zwei Rechner gleichzeitig darin, kann einer die Änderungen des anderen überschreiben."))
}

/// The name of a sync service if the folder lies in its folder (their apps change files unseen).
pub fn sync_service(dir: &Path) -> Option<&'static str> {
    let path = dir.to_string_lossy().to_lowercase();
    [("mobile documents", "iCloud Drive"), ("icloud", "iCloud Drive"), ("dropbox", "Dropbox"), ("onedrive", "OneDrive"), ("google drive", "Google Drive"), ("googledrive", "Google Drive"), ("syncthing", "Syncthing"), ("nextcloud", "Nextcloud"), ("cloudstorage", "einem Cloud-Ordner")]
        .iter()
        .find(|(k, _)| path.contains(k))
        .map(|(_, name)| *name)
}

/// Belegt den Datenordner, solange die zurückgegebene Datei offen ist. `Err`, wenn er schon belegt ist.
/// Lässt sich gar nicht sperren (etwa weil der Ordner fehlt und nicht angelegt werden kann), geht es ohne.
pub fn claim(dir: &Path) -> Result<Option<std::fs::File>, ()> {
    let _ = std::fs::create_dir_all(dir);
    let previous = std::fs::read_to_string(dir.join("sperre")).unwrap_or_default();
    let Ok(file) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("sperre")) else { return Ok(None) };
    match file.try_lock() {
        Ok(()) => {
            // Who had the folder last, and who has it now: a lock cannot reach across computers, but the
            // name shows that another one worked here (a sync service, a shared drive).
            let me = host_name();
            if let Some(hint) = other_host_hint(&previous, &me) {
                std::env::set_var("NOTIZBUCH_SPERRE_HINWEIS", hint);
            }
            if let Some(service) = sync_service(dir) {
                std::env::set_var("NOTIZBUCH_SYNC_HINWEIS", service);
            }
            use std::io::Write;
            let mut f = &file;
            let _ = file.set_len(0);
            let _ = write!(f, "{me}\n{}\n", chrono::Local::now().format("%d.%m.%Y %H:%M"));
            Ok(Some(file))
        }
        Err(std::fs::TryLockError::WouldBlock) => Err(()),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nb-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bilder")).unwrap();
        d
    }

    fn contains(dir: &Path, needle: &str) -> bool {
        std::fs::read_dir(dir).unwrap().flatten().any(|e| {
            let p = e.path();
            if p.is_dir() {
                contains(&p, needle)
            } else {
                std::fs::read(&p).unwrap().windows(needle.len()).any(|w| w == needle.as_bytes())
            }
        })
    }

    #[test]
    fn keeps_newer_fields() {
        let dir = temp("fields");
        let mut lib = Library::sample();
        lib.notebooks[1].archived = true;
        lib.notebooks[0].sections[0].pages[0].favorite = true;
        lib.settings.lock_minutes = 30;
        Store::default().save(&dir, &lib, &Keys::new()).unwrap();
        let (back, _, _) = Store::load(&dir).unwrap().unwrap();
        assert!(back == lib);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A big library must stay quick: saving, loading and the page texts for the search.
    #[test]
    fn thousand_pages_stay_quick() {
        use std::time::Instant;
        let dir = temp("viele");
        let mut lib = Library::sample();
        let text = "Ein Absatz mit einigen Wörtern, damit die Seite nicht leer ist. ".repeat(20);
        for s in 0..10 {
            let sid = lib.new_id();
            let mut sec = Section { id: sid, name: format!("Abschnitt {s}"), color: 0, pages: vec![], sealed: vec![] };
            for p in 0..150 {
                let id = lib.new_id();
                let mut page = Page::new(id, &format!("Seite {s}-{p}"));
                page.items.push(Container { id: lib.new_id(), x: 48.0, y: 140.0, w: 600.0, body: Body::Text { paras: vec![Paragraph::new(&text)] } });
                sec.pages.push(page);
            }
            lib.notebooks[0].sections.push(sec);
        }
        let mut store = Store::default();
        let t = Instant::now();
        store.save(&dir, &lib, &Keys::new()).unwrap();
        let first = t.elapsed();
        let t = Instant::now();
        store.save(&dir, &lib, &Keys::new()).unwrap();
        let again = t.elapsed();
        let t = Instant::now();
        let (back, _, _) = Store::load(&dir).unwrap().unwrap();
        let load = t.elapsed();
        let t = Instant::now();
        let words: usize = back.notebooks.iter().flat_map(|n| &n.sections).flat_map(|s| &s.pages).map(|p| p.all_text().len()).sum();
        let texts = t.elapsed();
        assert!(words > 0);
        assert!(first.as_secs() < 10 && again.as_millis() < 500 && load.as_secs() < 5 && texts.as_millis() < 1000);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// One page of a batch cannot be renamed: the others are written, the index stays, and the page
    /// is written by the next save.
    #[test]
    fn a_page_that_cannot_be_put_in_place_is_written_later() {
        let dir = temp("stapel");
        let mut lib = Library::sample();
        let mut store = Store::default();
        store.save(&dir, &lib, &Keys::new()).unwrap();
        let index = std::fs::read(root(&dir).join("index.json")).unwrap();
        let sec = &mut lib.notebooks[0].sections[0];
        let first = sec.pages[0].id;
        sec.pages[0].title = "Geändert".into();
        let added = lib.new_id();
        lib.notebooks[0].sections[0].pages.push(Page::new(added, "Neu"));
        // A folder with something in it where the file belongs: the rename fails.
        let blocked = page_file(&dir, added, false);
        std::fs::create_dir_all(blocked.join("x")).unwrap();
        assert!(store.save(&dir, &lib, &Keys::new()).is_err());
        assert_eq!(std::fs::read(root(&dir).join("index.json")).unwrap(), index);
        assert!(std::fs::read_to_string(page_file(&dir, first, false)).unwrap().contains("Geändert"));
        std::fs::remove_dir_all(&blocked).unwrap();
        store.save(&dir, &lib, &Keys::new()).unwrap();
        let (back, _, broken) = Store::load(&dir).unwrap().unwrap();
        assert!(back == lib && broken == 0);
        assert_eq!(clean_tmp(&dir), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Many pages are read on several threads; the result is the same as the saved library, and a broken file stays a stand-in.
    #[test]
    fn parallel_load_matches_and_keeps_broken_pages() {
        let dir = temp("parallel");
        let mut lib = Library::sample();
        let sid = lib.new_id();
        let mut sec = Section { id: sid, name: "Viele".into(), color: 0, pages: vec![], sealed: vec![] };
        for p in 0..200 {
            let id = lib.new_id();
            sec.pages.push(Page::new(id, &format!("Seite {p}")));
        }
        let bad = sec.pages[77].id;
        lib.notebooks[0].sections.push(sec);
        Store::default().save(&dir, &lib, &Keys::new()).unwrap();
        std::fs::write(page_file(&dir, bad, false), b"{ kaputt").unwrap();
        let (back, store, broken) = Store::load(&dir).unwrap().unwrap();
        assert_eq!(broken, 1);
        assert!(store.is_broken(bad));
        let (a, b) = (lib.notebooks[0].sections.last().unwrap(), back.notebooks[0].sections.last().unwrap());
        assert_eq!(a.pages.len(), b.pages.len());
        for (x, y) in a.pages.iter().zip(&b.pages).filter(|(x, _)| x.id != bad) {
            assert!(x == y);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_one_instance() {
        let dir = temp("claim");
        let first = claim(&dir).unwrap();
        assert!(first.is_some() && claim(&dir).is_err());
        drop(first);
        assert!(claim(&dir).unwrap().is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn migrates_and_reloads() {
        let dir = temp("migrate");
        // Set NB_LIBRARY to try a real library file (it is only read).
        let lib = std::env::var("NB_LIBRARY").ok().map(|p| serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()).unwrap_or_else(Library::sample);
        std::fs::write(dir.join("library.json"), serde_json::to_string(&lib).unwrap()).unwrap();
        migrate(&dir, &lib).unwrap();
        assert!(!dir.join("library.json").exists());
        assert!(dir.join("library-vor-seitenspeicher.json").exists());
        let (back, _, broken) = Store::load(&dir).unwrap().unwrap();
        assert!(back == lib && broken == 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn protected_sections_are_unreadable_on_disk() {
        let dir = temp("seal");
        let mut lib = Library::sample();
        std::fs::write(dir.join("bilder/x.png"), b"BILDGEHEIMNIS").unwrap();
        let sid = lib.notebooks[0].sections[0].id;
        let page = &mut lib.notebooks[0].sections[0].pages[0];
        page.title = "Streng geheim".into();
        page.items.push(Container { id: 9000, x: 0.0, y: 0.0, w: 10.0, body: Body::Image { file: "x.png".into(), h: 10.0, text: String::new(), caption: String::new() } });
        let pid = page.id;
        let mut store = Store::default();
        let mut keys = Keys::new();
        store.save(&dir, &lib, &keys).unwrap();
        assert!(contains(&dir, "Streng geheim"));

        let key = Key::derive("pw", crypto::new_salt());
        keys.insert(sid, key.clone());
        lib.secmeta.entry(sid).or_default().lock = Some(Lock::new(&key));
        store.save(&dir, &lib, &keys).unwrap();
        assert!(!contains(&dir, "Streng geheim"));
        assert!(!contains(&dir, "BILDGEHEIMNIS"));
        assert_eq!(read_file(&dir.join("bilder/x.png"), keys.values()).unwrap(), b"BILDGEHEIMNIS");

        // Locked after a restart, and still the same after saving in that state.
        let (mut back, mut store, _) = Store::load(&dir).unwrap().unwrap();
        assert!(back.notebooks[0].sections[0].pages.is_empty());
        back.settings.dark = true;
        store.save(&dir, &back, &Keys::new()).unwrap();
        let (again, mut store, _) = Store::load(&dir).unwrap().unwrap();
        let sealed = &again.notebooks[0].sections[0].sealed;
        let opened = open_page(&key, sealed.iter().find(|s| s.id == pid).unwrap()).unwrap();
        assert_eq!(opened.title, "Streng geheim");

        // Removing the password makes it readable again.
        lib.secmeta.get_mut(&sid).unwrap().lock = None;
        store.save(&dir, &lib, &keys).unwrap();
        assert!(contains(&dir, "Streng geheim"));
        assert_eq!(std::fs::read(dir.join("bilder/x.png")).unwrap(), b"BILDGEHEIMNIS");
        assert!(!page_file(&dir, pid, true).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn wrong_password_and_damage_never_open_a_page() {
        let lib = Library::sample();
        let page = &lib.notebooks[0].sections[0].pages[0];
        let salt = crypto::new_salt();
        let key = Key::derive("richtig", salt);
        let sealed = seal_page(&key, page);
        assert_eq!(open_page(&key, &sealed).unwrap().title, page.title);
        assert!(open_page(&Key::derive("falsch", salt), &sealed).is_none());
        assert!(open_page(&Key::derive("richtig", crypto::new_salt()), &sealed).is_none());
        let bytes = crypto::from_b64(&sealed.data);
        for cut in [0, 1, 15, 16, 17, 32, bytes.len() - 1] {
            let short = Sealed { id: sealed.id, data: crypto::to_b64(&bytes[..cut]) };
            assert!(open_page(&key, &short).is_none(), "cut at {cut}");
        }
        for at in [0, 8, 16, bytes.len() / 2, bytes.len() - 1] {
            let mut bad = bytes.clone();
            bad[at] ^= 0x40;
            assert!(open_page(&key, &Sealed { id: sealed.id, data: crypto::to_b64(&bad) }).is_none(), "flip at {at}");
        }
        let lock = Lock::new(&key);
        assert!(lock.key("richtig").is_some() && lock.key("Richtig").is_none() && lock.key("").is_none());
        // Same text, two seals: never the same bytes (fresh IV each time).
        assert_ne!(key.seal(b"gleich"), key.seal(b"gleich"));
        for n in [0usize, 1, 15, 16, 17, 100_000] {
            let d: Vec<u8> = (0..n).map(|i| (i * 7) as u8).collect();
            assert_eq!(key.open(&key.seal(&d)).unwrap(), d, "length {n}");
        }
    }

    /// Libraries written by older versions lack newer fields; they must still load unchanged.
    #[test]
    fn old_library_without_newer_fields_loads() {
        let mut v = serde_json::to_value(Library::sample()).unwrap();
        let o = v.as_object_mut().unwrap();
        for k in ["trash", "secmeta", "settings", "templates"] {
            o.remove(k);
        }
        let lib: Library = serde_json::from_value(v).unwrap();
        assert!(lib.settings == Settings::default() && lib.trash.is_empty() && lib.secmeta.is_empty());
        // An empty settings object and a page with only its core fields.
        let mut v = serde_json::to_value(Library::sample()).unwrap();
        v["settings"] = serde_json::json!({});
        let _: Library = serde_json::from_value(v).unwrap();
        let mut page = serde_json::to_value(Page::new(7, "Alt")).unwrap();
        let keep = ["id", "title", "items", "created", "modified"];
        page.as_object_mut().unwrap().retain(|k, _| keep.contains(&k.as_str()));
        let p: Page = serde_json::from_value(page).unwrap();
        assert_eq!(p.title, "Alt");
    }

    /// Unreadable or foreign files are reported, never deleted or overwritten.
    #[test]
    fn damaged_files_survive_loading_and_saving() {
        let dir = temp("kaputt");
        let lib = Library::sample();
        let mut store = Store::default();
        store.save(&dir, &lib, &Keys::new()).unwrap();
        let id = lib.notebooks[0].sections[0].pages[0].id;
        let file = page_file(&dir, id, false);
        std::fs::write(&file, b"{ kaputt").unwrap();
        let foreign = root(&dir).join("seiten").join("fremd.txt");
        std::fs::write(&foreign, b"nicht von uns").unwrap();
        let (mut back, mut store, broken) = Store::load(&dir).unwrap().unwrap();
        assert_eq!(broken, 1);
        back.settings.dark = !back.settings.dark;
        store.save(&dir, &back, &Keys::new()).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"{ kaputt");
        assert_eq!(std::fs::read(&foreign).unwrap(), b"nicht von uns");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Several protected sections with different passwords, restarts in between, nothing in clear on disk.
    #[test]
    fn two_protected_sections_survive_restarts() {
        let dir = temp("zwei");
        let mut lib = Library::sample();
        let ids: Vec<u64> = lib.notebooks[0].sections.iter().map(|s| s.id).collect();
        let mut keys = Keys::new();
        let mut marks = vec![];
        for (n, sid) in ids.iter().take(2).enumerate() {
            let key = Key::derive(&format!("pw{n}"), crypto::new_salt());
            lib.secmeta.entry(*sid).or_default().lock = Some(Lock::new(&key));
            keys.insert(*sid, key);
            let sec = lib.notebooks[0].sections.iter_mut().find(|s| s.id == *sid).unwrap();
            let mark = format!("GEHEIMTITEL{n}ÄÖÜ");
            sec.pages[0].title = mark.clone();
            marks.push(mark);
        }
        let mut store = Store::default();
        store.save(&dir, &lib, &keys).unwrap();
        for m in &marks {
            assert!(!contains(&dir, m));
        }
        for round in 0..3 {
            let (back, mut st, broken) = Store::load(&dir).unwrap().unwrap();
            assert_eq!(broken, 0);
            for (n, sid) in ids.iter().take(2).enumerate() {
                let sec = back.notebooks[0].sections.iter().find(|s| s.id == *sid).unwrap();
                assert!(sec.pages.is_empty() && !sec.sealed.is_empty(), "locked after restart {round}");
                let key = back.secmeta[sid].lock.as_ref().unwrap().key(&format!("pw{n}")).unwrap();
                assert!(back.secmeta[sid].lock.as_ref().unwrap().key(&format!("pw{}", 1 - n)).is_none());
                let first = open_page(&key, &sec.sealed[0]).unwrap();
                assert_eq!(first.title, marks[n]);
            }
            st.save(&dir, &back, &Keys::new()).unwrap();
            for m in &marks {
                assert!(!contains(&dir, m));
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
