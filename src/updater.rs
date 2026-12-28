//! In-App-Updates über die öffentlichen GitHub-Releases (ohne Token, ohne eigenen Server).
//!
//! Beim Start fragt ein Hintergrund-Thread `releases/latest` ab. Ist das Netz weg oder die Antwort
//! unbrauchbar, passiert nichts. Gibt es eine neuere Version, zeigt die Statusleiste einen Hinweis.
//! Auf macOS ersetzt „Aktualisieren“ die laufende `Notizbuch.app` (unter Windows die `Notizbuch.exe`) an Ort und Stelle: Zip laden,
//! SHA-256 gegen die `.sha256`-Datei des Releases prüfen, entpacken, Signatur und Version prüfen,
//! alte App weglegen, neue hinstellen, neu starten. Unter Linux ersetzt es genauso das laufende
//! Programm (Tar-Archiv statt Zip, Rechte setzen, kein Signaturtest), wenn es im Benutzerordner liegt
//! (z. B. `~/.local/bin` nach `installieren.sh`). Überall dort, wo das Ersetzen nicht sicher geht
//! (Windows, Systemordner, `cargo run`), bleibt es beim Hinweis mit Link zur Release-Seite.
//!
//! Namen der Release-Dateien (jeweils mit `.sha256` daneben):
//!   `Notizbuch-vX.Y.Z-arm64.zip`, `Notizbuch-vX.Y.Z-windows-x64.zip`, `Notizbuch-vX.Y.Z-linux-x64.tar.gz`
//!
//! Geladen wird mit `curl` (liegt auf macOS und den meisten Linux/Windows-Systemen): keine eigene
//! TLS-Bibliothek in der App.

use eframe::egui;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

pub const REPO: &str = "eliasheese/notizbuch";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const API_URL: &str = "https://api.github.com/repos/eliasheese/notizbuch/releases/latest";
const URL_PREFIX: &str = "https://github.com/eliasheese/notizbuch/";

/// Endung der Release-Datei dieses Systems.
pub const ASSET_SUFFIX: &str = if cfg!(target_os = "macos") {
    "-arm64.zip"
} else if cfg!(target_os = "windows") {
    "-windows-x64.zip"
} else {
    "-linux-x64.tar.gz"
};

#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    /// Ohne „v“, z. B. „1.2.0“.
    pub version: String,
    pub page: String,
    pub asset: Option<Asset>,
    pub sum: Option<Asset>,
}

#[derive(Deserialize)]
struct RawAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct RawRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<RawAsset>,
}

/// „v1.2.3“, „1.2“ oder „1.2.3-beta.1“ als (Haupt, Neben, Fix). Alles andere ist `None`.
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let core = s.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut it = core.split('.');
    let mut next = || -> Option<u64> { it.next().map_or(Some(0), |p| p.parse().ok()) };
    let v = (next()?, next()?, next()?);
    it.next().is_none().then_some(v)
}

/// Ist `latest` neuer als `current`?
pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((parse_version(latest), parse_version(current)), (Some(a), Some(b)) if a > b)
}

/// Liest die Antwort von `releases/latest`. Entwürfe, Vorabversionen und fremde Adressen zählen nicht.
pub fn parse_release(json: &str, suffix: &str) -> Option<Release> {
    let raw: RawRelease = serde_json::from_str(json).ok()?;
    if raw.draft || raw.prerelease {
        return None;
    }
    let version = raw.tag_name.trim_start_matches('v').to_string();
    parse_version(&version)?;
    let ok = |a: &RawAsset| a.browser_download_url.starts_with(&format!("{URL_PREFIX}releases/download/"));
    let to = |a: &RawAsset| Asset { name: a.name.clone(), url: a.browser_download_url.clone(), size: a.size };
    let asset = raw.assets.iter().find(|a| ok(a) && a.name.starts_with("Notizbuch-") && a.name.ends_with(suffix));
    let sum = asset.and_then(|m| raw.assets.iter().find(|a| ok(a) && a.name == format!("{}.sha256", m.name)));
    let page = if raw.html_url.starts_with(URL_PREFIX) { raw.html_url.clone() } else { format!("{URL_PREFIX}releases/latest") };
    Some(Release { version, page, asset: asset.map(to), sum: sum.map(to) })
}

/// Der Hash aus einer `.sha256`-Datei („<hex>  <name>“ oder nur „<hex>“).
pub fn parse_checksum(text: &str) -> Option<String> {
    let h = text.split_whitespace().next()?.to_ascii_lowercase();
    (h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())).then_some(h)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Legt `target` nach `backup` und `new` an die Stelle von `target`. Scheitert der zweite Schritt,
/// kommt die alte App zurück.
pub fn swap_bundle(new: &Path, target: &Path, backup: &Path) -> std::io::Result<()> {
    std::fs::rename(target, backup)?;
    if let Err(e) = std::fs::rename(new, target) {
        let _ = std::fs::rename(backup, target);
        return Err(e);
    }
    Ok(())
}

/// Kann „Aktualisieren“ die App auf diesem System selbst ersetzen?
pub const fn can_replace_os() -> bool {
    cfg!(any(target_os = "macos", target_os = "windows", target_os = "linux"))
}

/// Befehl, der wartet, bis die laufende App beendet ist, die alte löscht und die neue startet.
/// Pfade kommen als Argumente, nie als Teil des Skripts.
#[cfg(windows)]
pub fn restart_command(pid: u32, app: &Path, backup: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new("powershell.exe");
    c.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command"])
        .arg("& { param($p, $a, $w) Wait-Process -Id $p -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 300; Remove-Item -LiteralPath $w -Recurse -Force -ErrorAction SilentlyContinue; Start-Process -FilePath $a }")
        .arg(pid.to_string())
        .arg(app)
        .arg(backup)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

#[cfg(not(windows))]
pub fn restart_command(pid: u32, app: &Path, backup: &Path) -> Command {
    let mut c = Command::new("/bin/sh");
    let start = if cfg!(target_os = "macos") { "open -n \"$2\"" } else { "nohup \"$2\" >/dev/null 2>&1 &" };
    c.arg("-c")
        .arg(format!("while kill -0 \"$1\" 2>/dev/null; do sleep 0.2; done; rm -rf \"$3\"; {start}"))
        .arg("sh")
        .arg(pid.to_string())
        .arg(app)
        .arg(backup)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

/// Das laufende Linux-Programm, wenn es sich ersetzen lässt: heißt `notizbuch`, liegt nicht in einem
/// Systemordner (Paketverwaltung) und nicht im Bauordner (`cargo run`).
pub fn linux_target(exe: &Path) -> Result<PathBuf, &'static str> {
    let p = exe.to_string_lossy();
    if exe.file_name().is_none_or(|n| n != "notizbuch") {
        return Err("Das Programm heißt nicht „notizbuch“.");
    }
    if ["/usr/", "/opt/", "/snap/", "/nix/", "/proc/"].iter().any(|d| p.starts_with(d)) || p.contains("/target/") {
        return Err("Notizbuch läuft aus einem Systemordner oder Bauordner und wird nicht selbst ersetzt.");
    }
    Ok(exe.to_path_buf())
}

/// Die laufende `.app`, wenn sie sich ersetzen lässt: eine echte Bundle-Datei (kein `cargo run`) und
/// nicht von Gatekeeper „verschoben“ (App Translocation, dann liegt sie schreibgeschützt an einem
/// Zufallsort und die Änderung käme nie beim Nutzer an).
pub fn running_bundle() -> Result<PathBuf, &'static str> {
    let exe = std::env::current_exe().map_err(|_| "Der Ort der App ist unbekannt.")?;
    if cfg!(target_os = "windows") {
        return exe_of(&exe);
    }
    if cfg!(target_os = "linux") {
        return linux_target(&exe);
    }
    bundle_of(&exe)
}

/// Windows: die laufende `Notizbuch.exe` aus dem entpackten Paket (kein `cargo run` aus `target`).
pub fn exe_of(exe: &Path) -> Result<PathBuf, &'static str> {
    let name = exe.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let dev = exe.components().any(|c| c.as_os_str() == "target");
    if name == "notizbuch.exe" && !dev {
        Ok(exe.to_path_buf())
    } else {
        Err("Die App läuft nicht aus dem Windows-Paket (Notizbuch.exe).")
    }
}

/// Entpackt ein Zip nach `out`: `ditto` am Mac, das in Windows 10/11 mitgelieferte `tar` (versteht Zip).
fn unzip(zip: &Path, out: &Path) -> bool {
    let _ = std::fs::create_dir_all(out);
    let mut c = if cfg!(target_os = "windows") {
        let mut c = Command::new("tar.exe");
        c.arg("-xf").arg(zip).arg("-C").arg(out);
        c
    } else {
        let mut c = Command::new("/usr/bin/ditto");
        c.args(["-x", "-k"]).arg(zip).arg(out);
        c
    };
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

pub fn bundle_of(exe: &Path) -> Result<PathBuf, &'static str> {
    let macos = exe.parent().ok_or("Die App liegt nicht in einem Programmpaket.")?;
    let contents = macos.parent().ok_or("Die App liegt nicht in einem Programmpaket.")?;
    let app = contents.parent().ok_or("Die App liegt nicht in einem Programmpaket.")?;
    if macos.file_name().is_some_and(|n| n == "MacOS") && contents.file_name().is_some_and(|n| n == "Contents") && app.extension().is_some_and(|e| e == "app") {
        if exe.to_string_lossy().contains("/AppTranslocation/") {
            return Err("Notizbuch läuft noch aus dem Download-Ordner. Ziehe es zuerst in „Programme“ und starte es von dort.");
        }
        Ok(app.to_path_buf())
    } else {
        Err("Die App läuft nicht aus einem Programmpaket.")
    }
}

fn curl(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--location", "--proto", "=https", "--proto-redir", "=https", "-A", "Notizbuch-Updater"])
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

/// Fragt GitHub nach der neuesten Version. `None` bei jedem Fehler (kein Netz, Limit, kaputte Antwort).
pub fn fetch_latest() -> Option<Release> {
    let body = curl(&["--max-time", "10", "-H", "Accept: application/vnd.github+json", API_URL])?;
    parse_release(std::str::from_utf8(&body).ok()?, ASSET_SUFFIX)
}

/// Lädt, prüft und tauscht die App. Gibt Pfade der neuen App und der weggelegten alten zurück.
/// `step` meldet Zwischenschritte für die Anzeige.
pub fn install(rel: &Release, step: &dyn Fn(&str)) -> Result<(PathBuf, PathBuf), String> {
    if !can_replace_os() {
        return Err("Das Ersetzen der App geht nur auf dem Mac, unter Windows und unter Linux.".into());
    }
    let (asset, sum) = rel.asset.as_ref().zip(rel.sum.as_ref()).ok_or("Das Release hat keine Datei mit Prüfsumme für dieses System.")?;
    let app = running_bundle().map_err(|e| e.to_string())?;
    let parent = app.parent().ok_or("Der Ordner der App ist unbekannt.")?;
    // Der Arbeitsordner liegt neben der App, damit der Tausch nur ein Umbenennen auf demselben Laufwerk ist.
    let work = parent.join(format!(".Notizbuch-Update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir(&work).map_err(|_| "In den Ordner der App darf nicht geschrieben werden. Lade das Update von der Release-Seite.".to_string())?;
    let result = (|| {
        step("Lade Update …");
        let zip = work.join(if cfg!(target_os = "linux") { "update.tar.gz" } else { "update.zip" });
        let zip_s = zip.to_string_lossy().to_string();
        curl(&["--max-time", "900", "--max-filesize", "500000000", "-o", &zip_s, &asset.url]).ok_or("Der Download ist fehlgeschlagen.")?;
        let want = curl(&["--max-time", "30", &sum.url]).and_then(|b| parse_checksum(&String::from_utf8_lossy(&b))).ok_or("Die Prüfsumme des Releases ist unlesbar.")?;
        step("Prüfe Download …");
        let bytes = std::fs::read(&zip).map_err(|e| e.to_string())?;
        if asset.size > 0 && bytes.len() as u64 != asset.size {
            return Err("Der Download ist unvollständig.".to_string());
        }
        if sha256_hex(&bytes) != want {
            return Err("Die Prüfsumme stimmt nicht. Das Update wurde nicht installiert.".to_string());
        }
        drop(bytes);
        step("Entpacke …");
        let out = work.join("neu");
        if cfg!(target_os = "linux") {
            // Archiv: ein Ordner „Notizbuch-vX.Y.Z-linux-x64“ mit dem Programm; der Name trägt die Version.
            let _ = std::fs::create_dir_all(&out);
            let ok = Command::new("tar").arg("-xzf").arg(&zip).arg("-C").arg(&out).stdin(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false);
            let new_bin = out.join(format!("Notizbuch-v{}-linux-x64", rel.version)).join("notizbuch");
            if !ok || !new_bin.is_file() {
                return Err("Das Archiv enthält kein passendes Programm.".to_string());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&new_bin, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
            }
            step("Ersetze Programm …");
            // Ein laufendes Programm lässt sich unter Linux umbenennen und ersetzen.
            let backup = work.join("alt");
            swap_bundle(&new_bin, &app, &backup).map_err(|e| format!("Das Programm ließ sich nicht ersetzen: {e}"))?;
            return Ok(backup);
        }
        let ok = unzip(&zip, &out);
        if cfg!(target_os = "windows") {
            let new_exe = out.join("Notizbuch.exe");
            if !ok || !new_exe.is_file() {
                return Err("Das Archiv enthält keine gültige Notizbuch.exe.".to_string());
            }
            step("Ersetze App …");
            // Eine laufende Exe lässt sich unter Windows umbenennen (aber nicht löschen): alte weglegen, neue hinstellen.
            let backup = work.join("alt.exe");
            swap_bundle(&new_exe, &app, &backup).map_err(|e| format!("Die App ließ sich nicht ersetzen: {e}"))?;
            return Ok(backup);
        }
        let new_app = out.join("Notizbuch.app");
        if !ok || !new_app.join("Contents/MacOS/Notizbuch").is_file() {
            return Err("Das Archiv enthält keine gültige Notizbuch.app.".to_string());
        }
        if !Command::new("/usr/bin/codesign").arg("--verify").arg(&new_app).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false) {
            return Err("Die Signatur der neuen App ist ungültig.".to_string());
        }
        let plist = new_app.join("Contents/Info");
        let got = Command::new("/usr/bin/defaults").arg("read").arg(&plist).arg("CFBundleShortVersionString").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
        if got.as_deref() != Some(rel.version.as_str()) {
            return Err("Die Version in der App passt nicht zum Release.".to_string());
        }
        // Ein Download über curl trägt keine Quarantäne; sicherheitshalber ohne Fehlermeldung entfernen.
        let _ = Command::new("/usr/bin/xattr").args(["-dr", "com.apple.quarantine"]).arg(&new_app).stderr(Stdio::null()).status();
        step("Ersetze App …");
        let backup = work.join("alt.app");
        swap_bundle(&new_app, &app, &backup).map_err(|e| format!("Die App ließ sich nicht ersetzen: {e}"))?;
        Ok(backup)
    })();
    match result {
        Ok(backup) => {
            // Die alte App liegt jetzt im Arbeitsordner; der Neustart-Helfer löscht den ganzen Ordner.
            let _ = backup;
            Ok((app, work))
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&work);
            Err(e)
        }
    }
}

pub enum Msg {
    Found(Option<Release>),
    Step(String),
    Installed(Result<(PathBuf, PathBuf), String>),
}

#[derive(Default)]
pub enum State {
    #[default]
    Idle,
    Checking,
    /// Neuere Version gefunden.
    Available(Release),
    Installing(String),
    Failed(String),
}

#[derive(Default)]
pub struct Updater {
    pub state: State,
    /// Der Dialog ist offen.
    pub dialog: bool,
    /// Der Nutzer hat „Später“ gewählt: bis zum nächsten Start nur noch der Hinweis in der Statusleiste.
    pub later: bool,
    /// Gesucht wurde von Hand („Jetzt suchen“): auch „aktuell“ oder „kein Netz“ melden.
    pub manual: bool,
    rx: Option<Receiver<Msg>>,
}

impl Updater {
    pub fn check(&mut self, ctx: &egui::Context, manual: bool) {
        if matches!(self.state, State::Checking | State::Installing(_)) {
            return;
        }
        self.state = State::Checking;
        self.manual = manual;
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Found(fetch_latest()));
            ctx.request_repaint();
        });
    }

    pub fn install(&mut self, ctx: &egui::Context) {
        let State::Available(rel) = std::mem::take(&mut self.state) else { return };
        self.state = State::Installing("Starte …".into());
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let tx2 = tx.clone();
            let c2 = ctx.clone();
            let r = install(&rel, &move |s| {
                let _ = tx2.send(Msg::Step(s.into()));
                c2.request_repaint();
            });
            let _ = tx.send(Msg::Installed(r));
            ctx.request_repaint();
        });
    }

    /// Nimmt Meldungen der Hintergrund-Threads entgegen. Gibt Text für die Statusleiste zurück und
    /// `true`, wenn die App jetzt zum Neustart schließen soll.
    pub fn poll(&mut self) -> (Option<String>, bool) {
        let Some(rx) = &self.rx else { return (None, false) };
        let mut note = None;
        let mut restart = false;
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Found(Some(r)) if is_newer(&r.version, CURRENT) => {
                    self.state = State::Available(r);
                    self.later = false;
                    self.dialog = self.manual;
                }
                Msg::Found(r) => {
                    self.state = State::Idle;
                    if self.manual {
                        note = Some(if r.is_some() { "Notizbuch ist auf dem neuesten Stand" } else { "Update-Suche nicht möglich (kein Netz?)" }.to_string());
                    }
                }
                Msg::Step(s) => self.state = State::Installing(s),
                Msg::Installed(Ok((app, work))) => {
                    let _ = restart_command(std::process::id(), &app, &work).spawn();
                    restart = true;
                }
                Msg::Installed(Err(e)) => {
                    self.state = State::Failed(e);
                    self.dialog = true;
                }
            }
        }
        (note, restart)
    }

    pub fn available(&self) -> Option<&Release> {
        if let State::Available(r) = &self.state { Some(r) } else { None }
    }
}

/// Öffnet die Release-Seite im Browser.
pub fn open_page(url: &str) {
    let tool = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = Command::new(tool).arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

#[cfg(test)]
mod tests {
    #[test]
    fn linux_replaces_only_user_installed_programs() {
        assert!(linux_target(Path::new("/home/a/.local/bin/notizbuch")).is_ok());
        assert!(linux_target(Path::new("/usr/bin/notizbuch")).is_err());
        assert!(linux_target(Path::new("/home/a/src/notizbuch/target/release/notizbuch")).is_err());
        assert!(linux_target(Path::new("/home/a/.local/bin/other")).is_err());
    }

    #[test]
    fn swap_works_for_a_single_binary() {
        let d = std::env::temp_dir().join(format!("nb-upd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (old, new, back) = (d.join("notizbuch"), d.join("neu"), d.join("alt"));
        std::fs::write(&old, "alt").unwrap();
        std::fs::write(&new, "neu").unwrap();
        swap_bundle(&new, &old, &back).unwrap();
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "neu");
        assert_eq!(std::fs::read_to_string(&back).unwrap(), "alt");
        std::fs::remove_dir_all(d).unwrap();
    }

    use super::*;

    const JSON: &str = r#"{"tag_name":"v1.2.0","html_url":"https://github.com/eliasheese/notizbuch/releases/tag/v1.2.0","draft":false,"prerelease":false,
      "assets":[
        {"name":"Notizbuch-v1.2.0-linux-x64.tar.gz","browser_download_url":"https://github.com/eliasheese/notizbuch/releases/download/v1.2.0/Notizbuch-v1.2.0-linux-x64.tar.gz","size":5},
        {"name":"Notizbuch-v1.2.0-arm64.zip","browser_download_url":"https://github.com/eliasheese/notizbuch/releases/download/v1.2.0/Notizbuch-v1.2.0-arm64.zip","size":10},
        {"name":"Notizbuch-v1.2.0-arm64.zip.sha256","browser_download_url":"https://github.com/eliasheese/notizbuch/releases/download/v1.2.0/Notizbuch-v1.2.0-arm64.zip.sha256","size":90}]}"#;

    #[test]
    fn versions_compare_numerically() {
        assert_eq!(parse_version("v1.10.2"), Some((1, 10, 2)));
        assert_eq!(parse_version("1.2"), Some((1, 2, 0)));
        assert_eq!(parse_version("1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_version("latest"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
        assert!(is_newer("v1.10.0", "1.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.0", "1.0.0"));
        assert!(!is_newer("kaputt", "1.0.0"));
    }

    #[test]
    fn picks_the_asset_of_each_system() {
        let mac = parse_release(JSON, "-arm64.zip").unwrap();
        assert_eq!(mac.version, "1.2.0");
        assert_eq!(mac.asset.as_ref().unwrap().name, "Notizbuch-v1.2.0-arm64.zip");
        assert_eq!(mac.sum.as_ref().unwrap().name, "Notizbuch-v1.2.0-arm64.zip.sha256");
        let linux = parse_release(JSON, "-linux-x64.tar.gz").unwrap();
        assert_eq!(linux.asset.unwrap().size, 5);
        assert!(linux.sum.is_none(), "ohne Prüfsumme wird nie ersetzt");
        let win = parse_release(JSON, "-windows-x64.zip").unwrap();
        assert!(win.asset.is_none());
        assert!(win.page.ends_with("/releases/tag/v1.2.0"));
    }

    #[test]
    fn ignores_drafts_prereleases_and_foreign_urls() {
        assert!(parse_release(&JSON.replace("\"prerelease\":false", "\"prerelease\":true"), "-arm64.zip").is_none());
        assert!(parse_release(&JSON.replace("\"draft\":false", "\"draft\":true"), "-arm64.zip").is_none());
        assert!(parse_release("{", "-arm64.zip").is_none());
        let foreign = JSON.replace("github.com/eliasheese/notizbuch/releases/download", "evil.example/x");
        assert!(parse_release(&foreign, "-arm64.zip").unwrap().asset.is_none());
        let page = JSON.replace("https://github.com/eliasheese/notizbuch/releases/tag/v1.2.0", "https://evil.example/");
        assert_eq!(parse_release(&page, "-arm64.zip").unwrap().page, "https://github.com/eliasheese/notizbuch/releases/latest");
    }

    #[test]
    fn checksum_file_and_hash() {
        let h = sha256_hex(b"abc");
        assert_eq!(h, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(parse_checksum(&format!("{}  Notizbuch.zip\n", h.to_uppercase())), Some(h.clone()));
        assert_eq!(parse_checksum(&h), Some(h));
        assert_eq!(parse_checksum("nicht hex"), None);
        assert_eq!(parse_checksum("abcd  x"), None);
        assert_eq!(parse_checksum(""), None);
    }

    #[test]
    fn finds_the_bundle_only_for_real_apps() {
        assert_eq!(bundle_of(Path::new("/Applications/Notizbuch.app/Contents/MacOS/Notizbuch")), Ok(PathBuf::from("/Applications/Notizbuch.app")));
        assert!(bundle_of(Path::new("/home/x/notizbuch/target/release/notizbuch")).is_err());
        assert!(bundle_of(Path::new("/private/var/folders/a/AppTranslocation/B/d/Notizbuch.app/Contents/MacOS/Notizbuch")).unwrap_err().contains("Programme"));
    }

    #[test]
    fn swap_replaces_and_rolls_back() {
        let base = std::env::temp_dir().join(format!("nb-swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (target, new, backup) = (base.join("Notizbuch.app"), base.join("neu.app"), base.join("alt.app"));
        std::fs::create_dir_all(&target).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(target.join("v"), "alt").unwrap();
        std::fs::write(new.join("v"), "neu").unwrap();
        swap_bundle(&new, &target, &backup).unwrap();
        assert_eq!(std::fs::read_to_string(target.join("v")).unwrap(), "neu");
        assert_eq!(std::fs::read_to_string(backup.join("v")).unwrap(), "alt");
        // Fehlt die neue App, bleibt die laufende stehen.
        let (t2, b2) = (base.join("zwei.app"), base.join("zwei-alt.app"));
        std::fs::create_dir_all(&t2).unwrap();
        std::fs::write(t2.join("v"), "bleibt").unwrap();
        assert!(swap_bundle(&base.join("gibt-es-nicht.app"), &t2, &b2).is_err());
        assert_eq!(std::fs::read_to_string(t2.join("v")).unwrap(), "bleibt");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn finds_the_windows_exe_only_for_the_package() {
        assert!(exe_of(Path::new(r"C:\Users\x\Notizbuch\Notizbuch.exe")).is_ok());
        assert!(exe_of(Path::new(r"C:\Users\x\Notizbuch\NOTIZBUCH.EXE")).is_ok());
        assert!(exe_of(Path::new(r"C:\src\notizbuch\target\release\notizbuch.exe")).is_err());
        assert!(exe_of(Path::new(r"C:\Windows\cmd.exe")).is_err());
    }

    #[cfg(not(windows))]
    #[test]
    fn restart_passes_paths_as_arguments() {
        let c = restart_command(42, Path::new("/Applications/a b$(x).app"), Path::new("/tmp/w"));
        let args: Vec<_> = c.get_args().map(|a| a.to_string_lossy().to_string()).collect();
        assert_eq!(args[2], "sh");
        assert_eq!(args[3], "42");
        assert_eq!(args[4], "/Applications/a b$(x).app");
        assert!(!args[1].contains("a b"));
    }
}
