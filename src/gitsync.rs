//! Ein Notizbuch als lokales Git-Repository: jede Seite als Markdown-Datei, Bilder und Anhänge daneben.
//! Das Repository liegt unter `git/` im Datenordner. Geschützte Abschnitte kommen nur verschlüsselt hinein
//! (`<Seitennummer>.nbp`, derselbe Schlüssel wie in der Ablage), nie im Klartext, auch nicht in der Historie.
//! Ein Remote richtet der Nutzer selbst ein.

use crate::model::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Ordner des Repositories eines Notizbuchs.
pub fn repo_dir(data: &Path, nb: &Notebook) -> PathBuf {
    data.join("git").join(format!("{}-{}", clean(&nb.name), nb.id))
}

/// Ein Name, der als Datei- oder Ordnername taugt.
fn clean(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
    let s = s.trim().trim_matches('.').trim();
    crate::safety::portable_name(if s.is_empty() { "Unbenannt".into() } else { s.chars().take(60).collect() })
}

/// Eine geschützte Seite verschlüsselt. Hat sie sich seit dem letzten Mal nicht geändert, bleiben die
/// alten Bytes stehen (die Verschlüsselung nimmt jedes Mal neue Zufallswerte, sonst gäbe es ständig Commits).
fn sealed_bytes(prev_file: &Path, key: &crate::crypto::Key, page: &Page) -> Vec<u8> {
    let same = std::fs::read(prev_file)
        .ok()
        .and_then(|b| serde_json::from_slice::<Sealed>(&b).ok().map(|s| (b, s)))
        .filter(|(_, s)| crate::store::open_page(key, s).is_some_and(|old| old == *page))
        .map(|(b, _)| b);
    same.unwrap_or_else(|| {
        // If the system cannot encrypt, the last good file stays (never a readable page, never a panic).
        let fresh = crate::store::try_seal_page(key, page).and_then(|s| serde_json::to_vec_pretty(&s).ok());
        fresh.or_else(|| std::fs::read(prev_file).ok()).unwrap_or_default()
    })
}

/// Alle Dateien (Pfad im Repository, Inhalt), die das Notizbuch ausmachen. Geschützte Abschnitte
/// (`protected`) kommen nur verschlüsselt hinein: entsperrte mit ihrem Schlüssel aus `keys`, gesperrte
/// so, wie sie in der Ablage liegen. Ihre Bilder und Anhänge liegen schon verschlüsselt im Datenordner.
pub fn snapshot(data: &Path, nb: &Notebook, protected: impl Fn(u64) -> bool, keys: &crate::store::Keys) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = vec![];
    let mut used = HashSet::new();
    let repo = repo_dir(data, nb);
    for sec in nb.sections.iter() {
        let dir = unique(&mut used, clean(&sec.name), sec.id);
        if protected(sec.id) {
            let mut done = HashSet::new();
            if let Some(key) = keys.get(&sec.id) {
                for page in &sec.pages {
                    let rel = PathBuf::from(&dir).join(format!("{}.nbp", page.id));
                    let bytes = sealed_bytes(&repo.join(&rel), key, page);
                    done.insert(page.id);
                    out.push((rel, bytes));
                    for c in &page.items {
                        let (folder, file) = match &c.body {
                            Body::Image { file, .. } => ("bilder", file),
                            Body::File { file, .. } => ("dateien", file),
                            _ => continue,
                        };
                        if file.contains('/') || file.contains('\\') || file.starts_with('.') {
                            continue;
                        }
                        let rel = PathBuf::from(folder).join(file);
                        if out.iter().any(|(p, _)| *p == rel) {
                            continue;
                        }
                        // Nur Verschlüsseltes darf mit; eine Klartextdatei bleibt draußen.
                        if let Ok(bytes) = std::fs::read(data.join(&rel)) {
                            if crate::crypto::is_sealed(&bytes) {
                                out.push((rel, bytes));
                            }
                        }
                    }
                }
            }
            for s in sec.sealed.iter().filter(|s| !done.contains(&s.id)) {
                out.push((PathBuf::from(&dir).join(format!("{}.nbp", s.id)), serde_json::to_vec_pretty(s).unwrap_or_default()));
            }
            continue;
        }
        let mut names = HashSet::new();
        for page in &sec.pages {
            let name = unique(&mut names, clean(&crate::app::page_title(page)), page.id);
            out.push((PathBuf::from(&dir).join(format!("{name}.md")), crate::export::page_markdown(page).into_bytes()));
            for c in &page.items {
                let (folder, file) = match &c.body {
                    Body::Image { file, .. } => ("bilder", file),
                    Body::File { file, .. } => ("dateien", file),
                    _ => continue,
                };
                // Nur schlichte Dateinamen aus dem Datenordner, nie ein Pfad nach draußen.
                if file.contains('/') || file.contains('\\') || file.starts_with('.') {
                    continue;
                }
                let rel = PathBuf::from(folder).join(file);
                if out.iter().any(|(p, _)| *p == rel) {
                    continue;
                }
                // Verschlüsselte Dateien (Bilder geschützter Seiten) werden nicht kopiert.
                if let Ok(bytes) = std::fs::read(data.join(&rel)) {
                    if !crate::crypto::is_sealed(&bytes) {
                        out.push((rel, bytes));
                    }
                }
            }
        }
    }
    out
}

/// `name`, bei doppelter Verwendung mit der Nummer.
fn unique(used: &mut HashSet<String>, name: String, id: u64) -> String {
    let key = crate::safety::name_key(&name);
    if used.insert(key) {
        name
    } else {
        let n = format!("{name} ({id})");
        used.insert(crate::safety::name_key(&n));
        n
    }
}

/// One git job at a time (start thread and „Jetzt festhalten“ must not meet in the same folder).
static GIT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The git to use. A Mac app has a short PATH, and `/usr/bin/git` there only asks to install the developer
/// tools if they are missing: it is used only when they are there.
fn git_program() -> Option<&'static str> {
    static PROG: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    *PROG.get_or_init(|| {
        let works = |p: &str| Command::new(p).arg("--version").output().map(|o| o.status.success()).unwrap_or(false);
        for p in ["git", "/opt/homebrew/bin/git", "/usr/local/bin/git"] {
            if works(p) {
                return Some(p);
            }
        }
        let tools = if cfg!(target_os = "macos") { Command::new("xcode-select").arg("-p").output().map(|o| o.status.success()).unwrap_or(false) } else { true };
        (tools && works("/usr/bin/git")).then_some("/usr/bin/git")
    })
}

/// Dateioperationen im Repository kurz wiederholen: Unter Windows halten Virenscanner, Suchindex oder ein
/// gerade beendeter Git-Prozess frisch geschriebene Dateien einen Moment fest („Zugriff verweigert“,
/// „von einem anderen Prozess verwendet“). Dauerhafte Fehler kommen nach wenigen Versuchen trotzdem an.
fn retry<T>(mut f: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut wait = 0;
    loop {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) if wait >= 5 || e.kind() == std::io::ErrorKind::NotFound => return Err(e),
            Err(_) => {
                wait += 1;
                std::thread::sleep(std::time::Duration::from_millis(40 * wait));
            }
        }
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let prog = git_program().ok_or_else(|| "Git ist nicht installiert (in Terminal „git --version“ eingeben, macOS bietet die Installation an).".to_string())?;
    let mut tries = 0;
    loop {
        let out = Command::new(prog)
            .arg("-C")
            .arg(dir)
            // Feste Einstellungen, damit weder eine globale Git-Konfiguration (Zeilenenden, Hooks, Dateiüberwachung,
            // Signieren) noch ein Hintergrundlauf von `gc` das Ergebnis beeinflusst.
            .args(["-c", "user.name=Notizbuch", "-c", "user.email=notizbuch@localhost", "-c", "commit.gpgsign=false", "-c", "core.quotepath=off"])
            .args(["-c", "core.autocrlf=false", "-c", "core.safecrlf=false", "-c", "core.fsmonitor=false", "-c", "gc.auto=0", "-c", "maintenance.auto=false"])
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args(args)
            .output()
            .map_err(|_| "Git ist nicht installiert (in Terminal „git --version“ eingeben, macOS bietet die Installation an).".to_string())?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        // Eine Sperrdatei (`index.lock`) hält meist nur ein anderer Git-Prozess für Sekundenbruchteile.
        if tries < 5 && (err.contains(".lock") || err.contains("Permission denied") || err.contains("Zugriff verweigert")) {
            tries += 1;
            std::thread::sleep(std::time::Duration::from_millis(60 * tries));
            continue;
        }
        return Err(err);
    }
}

/// Schreibt das Notizbuch ins Repository (es wird bei Bedarf angelegt) und hält die Änderungen fest.
/// `Ok(true)`, wenn es etwas Neues gab.
pub fn commit(data: &Path, nb: &Notebook, protected: impl Fn(u64) -> bool, keys: &crate::store::Keys, message: &str) -> Result<bool, String> {
    let _one_at_a_time = crate::safety::lock_ok(&GIT_LOCK);
    let dir = repo_dir(data, nb);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if !dir.join(".git").exists() {
        git(&dir, &["init", "-q"])?;
    }
    // Alles außer .git und .gitignore wird neu geschrieben; was nicht mehr vorkommt, verschwindet.
    let files = snapshot(data, nb, protected, keys);
    for e in std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
        if e.file_name() != ".git" {
            let p = e.path();
            if let Err(e) = retry(|| if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) }) {
                return Err(format!("{} ließ sich nicht entfernen: {e}", p.display()));
            }
        }
    }
    retry(|| std::fs::write(dir.join(".gitignore"), ".offen/\n.DS_Store\n")).map_err(|e| e.to_string())?;
    for (rel, bytes) in files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        retry(|| std::fs::write(&path, &bytes)).map_err(|e| e.to_string())?;
    }
    git(&dir, &["add", "-A"])?;
    if git(&dir, &["status", "--porcelain"])?.trim().is_empty() {
        return Ok(false);
    }
    git(&dir, &["commit", "-q", "--no-verify", "-m", message])?;
    Ok(true)
}

/// Hält alle Notizbücher fest, die als Repository geführt werden. Gibt eine Meldung zurück, wenn etwas schiefging.
pub fn commit_all(data: &Path, lib: &Library, keys: &crate::store::Keys, message: &str) -> Option<String> {
    let protected = |sid: u64| lib.secmeta.get(&sid).is_some_and(|m| m.lock.is_some() || m.pw.is_some());
    let mut errors = vec![];
    for nb in lib.notebooks.iter().filter(|n| lib.settings.git_notebooks.contains(&n.id)) {
        if let Err(e) = commit(data, nb, protected, keys, message) {
            errors.push(format!("{}: {e}", nb.name));
        }
    }
    (!errors.is_empty()).then(|| errors.join("\n"))
}

impl crate::app::App {
    /// Hält ein Notizbuch jetzt fest und meldet das Ergebnis in der Statuszeile.
    pub fn git_commit(&mut self, id: u64) {
        let Some(nb) = self.lib.notebooks.iter().find(|n| n.id == id) else { return };
        let message = format!("Stand vom {}", chrono::Local::now().format("%d.%m.%Y %H:%M"));
        self.status = match commit(&self.data_dir, nb, |sid| self.protected(sid), &self.keys, &message) {
            Ok(true) => format!("„{}“ in Git festgehalten", nb.name),
            Ok(false) => format!("„{}“: nichts Neues festzuhalten", nb.name),
            Err(e) => format!("Git: {e}"),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let d = std::env::temp_dir().join(format!("nb-git-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn lib() -> Library {
        let mut lib = Library::sample();
        lib.settings.git_notebooks = vec![lib.notebooks[0].id];
        lib
    }

    fn history(dir: &Path) -> String {
        git(dir, &["log", "-p", "--all"]).unwrap()
    }

    #[test]
    fn commits_pages_and_only_real_changes() {
        let data = tmp("seiten");
        let lib = lib();
        assert_eq!(commit_all(&data, &lib, &Default::default(), "eins"), None);
        let nb = &lib.notebooks[0];
        let dir = repo_dir(&data, nb);
        assert!(git(&dir, &["log", "--oneline"]).unwrap().contains("eins"));
        let files = git(&dir, &["ls-files"]).unwrap();
        assert!(files.contains(".md"), "{files}");
        // Nichts geändert: kein neuer Commit.
        assert!(!commit(&data, nb, |_| false, &Default::default(), "zwei").unwrap());
        assert_eq!(git(&dir, &["rev-list", "--count", "HEAD"]).unwrap().trim(), "1");
        // Eine Seite ändern.
        let mut changed = nb.clone();
        changed.sections[0].pages[0].title = "Ganz neu".into();
        assert!(commit(&data, &changed, |_| false, &Default::default(), "drei").unwrap());
        assert_eq!(git(&dir, &["rev-list", "--count", "HEAD"]).unwrap().trim(), "2");
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn protected_sections_reach_the_repository_only_sealed() {
        let data = tmp("tresor");
        let mut lib = lib();
        let secret = "GEHEIMER-SATZ-4711";
        let key = crate::crypto::Key::derive("kennwort", [7u8; 16]);
        let nb = &mut lib.notebooks[0];
        let sid = nb.sections[0].id;
        let pid = nb.sections[0].pages[0].id;
        nb.sections[0].pages[0].title = secret.into();
        let mut keys = crate::store::Keys::new();
        keys.insert(sid, key.clone());
        let prot = move |s: u64| s == sid;
        commit(&data, nb, prot, &keys, "eins").unwrap();
        // Unveränderte Seiten ergeben keinen neuen Commit, obwohl jede Verschlüsselung anders ausfällt.
        assert!(!commit(&data, nb, prot, &keys, "nochmal").unwrap());
        nb.sections[0].pages[0].title = format!("{secret} 2");
        assert!(commit(&data, nb, prot, &keys, "zwei").unwrap());
        let dir = repo_dir(&data, nb);
        assert!(!history(&dir).contains(secret));
        let files = git(&dir, &["ls-files"]).unwrap();
        assert!(files.contains(&format!("{pid}.nbp")), "{files}");
        assert!(!files.contains(secret));
        // Mit dem Kennwort lässt sich die Seite wieder öffnen.
        let path = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path().join(format!("{pid}.nbp"))).find(|p| p.is_file()).unwrap();
        let sealed: Sealed = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(crate::store::open_page(&key, &sealed).unwrap().title, format!("{secret} 2"));
        // Gesperrt (kein Schlüssel im Speicher): die schon verschlüsselten Seiten kommen mit.
        let mut locked = nb.clone();
        let page = locked.sections[0].pages.remove(0);
        locked.sections[0].sealed.push(crate::store::seal_page(&key, &page));
        commit(&data, &locked, prot, &crate::store::Keys::new(), "drei").unwrap();
        assert!(!history(&dir).contains(secret));
        assert!(git(&dir, &["ls-files"]).unwrap().contains(&format!("{pid}.nbp")));
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn names_are_safe_and_unique() {
        assert_eq!(clean("a/b:c"), "a-b-c");
        assert_eq!(clean(".."), "Unbenannt");
        let mut used = HashSet::new();
        assert_eq!(unique(&mut used, "Seite".into(), 1), "Seite");
        assert_eq!(unique(&mut used, "seite".into(), 2), "seite (2)");
    }
}
