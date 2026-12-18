//! Plugins aus der Community: Ordner mit einer `plugin.json` und einem Programm oder Skript.
//!
//! Ein Plugin liegt in `<Datenordner>/plugins/<Name>/plugin.json`:
//! ```json
//! { "name": "Wörter zählen", "beschreibung": "…",
//!   "befehle": [ { "titel": "Wörter zählen", "start": "zaehlen.sh", "eingabe": "seite", "ausgabe": "status" } ] }
//! ```
//! `eingabe`: `seite` (Titel und Text der Seite), `auswahl` (gewähltes Feld oder Absatz) oder `keine`.
//! `ausgabe`: `status` (erste Zeile in die Statusleiste), `einfuegen` (neues Notizfeld mit der Ausgabe),
//! `zwischenablage`. Das Programm bekommt den Text auf stdin, läuft im Ordner des Plugins und höchstens
//! 15 Sekunden. Es läuft mit den Rechten des Nutzers; deshalb fragt Notizbuch vor dem ersten Start je Plugin.

use serde::Deserialize;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct PluginCmd {
    pub titel: String,
    pub start: String,
    #[serde(default = "seite")]
    pub eingabe: String,
    #[serde(default = "status")]
    pub ausgabe: String,
}

fn seite() -> String {
    "seite".into()
}
fn status() -> String {
    "status".into()
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Plugin {
    pub name: String,
    #[serde(default)]
    pub beschreibung: String,
    #[serde(default)]
    pub befehle: Vec<PluginCmd>,
    #[serde(skip)]
    pub dir: PathBuf,
}

/// All plugins under `<data>/plugins`; broken manifests are skipped.
pub fn load(data: &Path) -> Vec<Plugin> {
    let mut out = vec![];
    for e in std::fs::read_dir(data.join("plugins")).into_iter().flatten().flatten() {
        let dir = e.path();
        let Ok(text) = std::fs::read_to_string(dir.join("plugin.json")) else { continue };
        let Ok(mut p) = serde_json::from_str::<Plugin>(text.trim_start_matches('\u{feff}')) else { continue };
        // A command may only start something inside its own folder.
        p.befehle.retain(|c| !c.start.contains("..") && !Path::new(&c.start).is_absolute() && !c.titel.trim().is_empty());
        p.dir = dir;
        out.push(p);
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Starts the command with `input` on stdin; returns what it printed (at most 1 MB) or an error text.
pub fn run(p: &Plugin, c: &PluginCmd, input: &str) -> Result<String, String> {
    let exe = p.dir.join(&c.start);
    if !exe.is_file() {
        return Err(format!("„{}“ fehlt im Plugin-Ordner", c.start));
    }
    let mut child = Command::new(&exe)
        .current_dir(&p.dir)
        .env("NOTIZBUCH_PLUGIN", &p.name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Start nicht möglich: {e}"))?;
    let mut stdin = child.stdin.take();
    let text = input.to_string();
    let writer = std::thread::spawn(move || {
        if let Some(s) = stdin.as_mut() {
            let _ = s.write_all(text.as_bytes());
        }
    });
    let mut stdout = child.stdout.take().ok_or("keine Ausgabe")?;
    let reader = std::thread::spawn(move || {
        let mut buf = vec![];
        let _ = (&mut stdout).take(1_000_000).read_to_end(&mut buf);
        buf
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > Duration::from_secs(15) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Das Plugin brauchte länger als 15 Sekunden und wurde beendet".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let _ = writer.join();
    let out = reader.join().unwrap_or_default();
    Ok(String::from_utf8_lossy(&out).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn plugin_loads_and_runs() {
        let dir = std::env::temp_dir().join(format!("nb-plugin-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pd = dir.join("plugins").join("zaehler");
        std::fs::create_dir_all(&pd).unwrap();
        std::fs::write(pd.join("plugin.json"), r#"{"name":"Zähler","befehle":[{"titel":"Zeilen","start":"z.sh"},{"titel":"Böse","start":"../x.sh"}]}"#).unwrap();
        std::fs::write(pd.join("z.sh"), "#!/bin/sh\nwc -l\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(pd.join("z.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let list = load(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].befehle.len(), 1, "ein Befehl außerhalb des Ordners wird ignoriert");
        let out = run(&list[0], &list[0].befehle[0], "a\nb\nc\n").unwrap();
        assert_eq!(out.trim(), "3");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
