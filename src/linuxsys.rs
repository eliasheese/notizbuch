//! Linux and Windows: what macOS gives for free (spelling, text recognition, PDF pictures, printing,
//! sound) comes from small standard programs when they are installed (hunspell, tesseract, poppler,
//! lp, arecord, ffplay). Without them the feature is simply off.
#![cfg(not(target_os = "macos"))]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Runs a program with input and returns what it printed; `None` if it is missing or fails.
fn run(prog: &str, args: &[&str], input: &[u8]) -> Option<Vec<u8>> {
    let mut child = Command::new(prog).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut stdin = child.stdin.take()?;
    let data = input.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&data);
    });
    let out = child.wait_with_output().ok()?;
    let _ = writer.join();
    out.status.success().then_some(out.stdout)
}

fn have(prog: &str) -> bool {
    Command::new(prog).arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

// ------------------------------------------------------------------ spelling

fn personal() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))).unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Notizbuch");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("woerter.txt")
}

/// The dictionaries hunspell can use, German and English together if possible.
fn dictionary() -> Option<&'static str> {
    static D: OnceLock<Option<&'static str>> = OnceLock::new();
    *D.get_or_init(|| {
        ["de_DE,en_US", "de_DE", "en_US"].into_iter().find(|d| run("hunspell", &["-d", d, "-a"], b"").is_some())
    })
}

fn hunspell(text: &str) -> Option<String> {
    let d = dictionary()?;
    let p = personal();
    let mut input = String::new();
    for line in text.lines() {
        input.push('^');
        input.push_str(line);
        input.push('\n');
    }
    run("hunspell", &["-d", d, "-p", &p.to_string_lossy(), "-a"], input.as_bytes()).map(|o| String::from_utf8_lossy(&o).into_owned())
}

/// Reads hunspell's `-a` answer for one line of text: (word, suggestions) of every misspelled word.
pub fn parse_spell(answer: &str) -> Vec<(String, Vec<String>)> {
    answer
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("& ").or_else(|| l.strip_prefix("# "))?;
            let word = rest.split_whitespace().next()?.to_string();
            let sugg = l.split_once(": ").map(|(_, s)| s.split(", ").map(|x| x.trim().to_string()).collect()).unwrap_or_default();
            Some((word, sugg))
        })
        .collect()
}

pub fn spell(text: &str) -> Vec<(usize, usize)> {
    let mut out = vec![];
    if text.trim().is_empty() {
        return out;
    }
    let Some(answer) = hunspell(&text.replace('\n', " ")) else { return out };
    let chars: Vec<char> = text.chars().collect();
    let mut from = 0;
    for (word, _) in parse_spell(&answer) {
        let w: Vec<char> = word.chars().collect();
        let Some(at) = (from..chars.len().saturating_sub(w.len() - 1)).find(|&i| chars[i..i + w.len()] == w[..]) else { continue };
        out.push((at, at + w.len()));
        from = at + w.len();
        if out.len() >= 60 {
            break;
        }
    }
    out
}

pub fn guesses(word: &str) -> Vec<String> {
    let Some(answer) = hunspell(word) else { return vec![] };
    parse_spell(&answer).into_iter().next().map(|(_, s)| s.into_iter().take(6).collect()).unwrap_or_default()
}

pub fn learn_word(word: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(personal()) {
        let _ = writeln!(f, "{word}");
    }
}

// ------------------------------------------------------------------ text recognition

pub fn ocr(png: &[u8]) -> String {
    run("tesseract", &["stdin", "stdout", "-l", "deu+eng"], png)
        .or_else(|| run("tesseract", &["stdin", "stdout"], png))
        .map(|o| String::from_utf8_lossy(&o).trim().to_string())
        .unwrap_or_default()
}

// ------------------------------------------------------------------ PDF

pub fn pdf_text(path: &Path) -> Vec<String> {
    let p = path.to_string_lossy();
    let Some(out) = run("pdftotext", &["-layout", &p, "-"], b"") else { return vec![] };
    let mut pages: Vec<String> = String::from_utf8_lossy(&out).split('\u{c}').map(|s| s.to_string()).collect();
    if pages.last().is_some_and(|l| l.trim().is_empty()) {
        pages.pop();
    }
    pages
}

pub fn pdf_pages(path: &Path, scale: f64, max: usize) -> Vec<(image::RgbaImage, f32, f32)> {
    let dir = std::env::temp_dir().join(format!("nb-pdf-{}-{}", std::process::id(), Instant::now().elapsed().as_nanos() as u64 ^ path.to_string_lossy().len() as u64));
    if std::fs::create_dir_all(&dir).is_err() {
        return vec![];
    }
    let dpi = (72.0 * scale).round().to_string();
    let last = max.max(1).to_string();
    let ok = run("pdftoppm", &["-r", &dpi, "-l", &last, "-png", &path.to_string_lossy(), &dir.join("s").to_string_lossy()], b"").is_some();
    let mut files: Vec<PathBuf> = if ok { std::fs::read_dir(&dir).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default() } else { vec![] };
    files.sort();
    let out = files
        .iter()
        .filter_map(|f| std::fs::read(f).ok().and_then(|d| crate::io::decode_image(&d).ok()))
        .map(|i| {
            let rgba = i.to_rgba8();
            let (w, h) = (rgba.width() as f32 / scale as f32, rgba.height() as f32 / scale as f32);
            (rgba, w, h)
        })
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    out
}

pub fn print_pdf(path: &Path) {
    let p = path.to_string_lossy().to_string();
    if run("lp", &[&p], b"").is_none() {
        let _ = Command::new("xdg-open").arg(&p).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    }
}

// ------------------------------------------------------------------ sound

static REC: Mutex<Option<Child>> = Mutex::new(None);

pub fn record_start(path: &Path) -> bool {
    let child = Command::new("arecord").args(["-q", "-f", "cd", "-t", "wav"]).arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    match child {
        Ok(c) => {
            *crate::safety::lock_ok(&REC) = Some(c);
            true
        }
        Err(_) => false,
    }
}

pub fn record_stop() {
    if let Some(mut c) = crate::safety::lock_ok(&REC).take() {
        // SIGINT lets arecord finish the file header.
        let _ = Command::new("kill").args(["-INT", &c.id().to_string()]).status();
        let _ = c.wait();
    }
}

struct Play {
    path: PathBuf,
    child: Child,
    from: f64,
    since: Instant,
    rate: f32,
}

static PLAY: Mutex<Option<Play>> = Mutex::new(None);
static RATE: Mutex<f32> = Mutex::new(1.0);

/// Length in seconds of a WAV file (the recordings), from its header; 0 if unknown.
pub fn wav_seconds(path: &Path) -> f64 {
    let Ok(d) = std::fs::read(path) else { return 0.0 };
    if d.len() < 44 || &d[0..4] != b"RIFF" {
        return 0.0;
    }
    let byte_rate = u32::from_le_bytes([d[28], d[29], d[30], d[31]]) as f64;
    if byte_rate == 0.0 {
        return 0.0;
    }
    (d.len() - 44) as f64 / byte_rate
}

fn spawn_player(path: &Path, from: f64, rate: f32) -> Option<Child> {
    let quiet = |c: &mut Command| c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
    let mut ff = Command::new("ffplay");
    ff.args(["-nodisp", "-autoexit", "-loglevel", "quiet", "-ss", &format!("{from:.2}"), "-af", &format!("atempo={rate}")]).arg(path);
    if let Some(c) = quiet(&mut ff) {
        return Some(c);
    }
    // Without ffplay: no seeking and no speed change.
    for p in ["paplay", "aplay"] {
        let mut c = Command::new(p);
        c.arg(path);
        if let Some(c) = quiet(&mut c) {
            return Some(c);
        }
    }
    None
}

fn start(path: &Path, from: f64) {
    let rate = *crate::safety::lock_ok(&RATE);
    *crate::safety::lock_ok(&PLAY) = spawn_player(path, from, rate).map(|child| Play { path: path.to_path_buf(), child, from, since: Instant::now(), rate });
}

fn stop() {
    if let Some(mut p) = crate::safety::lock_ok(&PLAY).take() {
        let _ = p.child.kill();
        let _ = p.child.wait();
    }
}

pub fn playing(path: &Path) -> bool {
    let mut g = crate::safety::lock_ok(&PLAY);
    match g.as_mut() {
        Some(p) if p.path == path => p.child.try_wait().ok().flatten().is_none(),
        _ => false,
    }
}

pub fn play_toggle(path: &Path) {
    let same = playing(path);
    stop();
    if !same {
        start(path, 0.0);
    }
}

pub fn play_pos(path: &Path) -> Option<(f64, f64)> {
    if !playing(path) {
        return None;
    }
    let g = crate::safety::lock_ok(&PLAY);
    let p = g.as_ref()?;
    let dur = wav_seconds(path);
    let t = p.from + p.since.elapsed().as_secs_f64() * p.rate as f64;
    Some((if dur > 0.0 { t.min(dur) } else { t }, dur))
}

pub fn play_seek(t: f64) {
    let path = crate::safety::lock_ok(&PLAY).as_ref().map(|p| p.path.clone());
    if let Some(path) = path {
        stop();
        start(&path, t.max(0.0));
    }
}

pub fn play_rate(r: f32) {
    let now = crate::safety::lock_ok(&PLAY).as_ref().map(|p| (p.path.clone(), p.from + p.since.elapsed().as_secs_f64() * p.rate as f64));
    *crate::safety::lock_ok(&RATE) = r.clamp(0.5, 2.0);
    if let Some((path, t)) = now {
        stop();
        start(&path, t);
    }
}

pub fn rate() -> f32 {
    *crate::safety::lock_ok(&RATE)
}

pub fn stop_playing() {
    stop();
}

#[allow(dead_code)]
pub fn available() -> Vec<(&'static str, bool)> {
    ["hunspell", "tesseract", "pdftoppm", "pdftotext", "lp", "arecord", "ffplay"].into_iter().map(|p| (p, have(p))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_spelling_answer() {
        let a = "@(#) International Ispell Version 3.2.06 (but really Hunspell 1.7.2)\n& Haus 3 5: Haus, Hauss, Hals\n*\n# Xqzv 12\n\n";
        let r = parse_spell(a);
        assert_eq!(r[0].0, "Haus");
        assert_eq!(r[0].1, vec!["Haus", "Hauss", "Hals"]);
        assert_eq!(r[1], ("Xqzv".to_string(), vec![]));
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn measures_a_recording() {
        let dir = std::env::temp_dir().join(format!("nb-wav-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut d = vec![0u8; 44];
        d[0..4].copy_from_slice(b"RIFF");
        d[28..32].copy_from_slice(&176_400u32.to_le_bytes());
        d.extend(vec![0u8; 176_400 * 3]);
        let f = dir.join("a.wav");
        std::fs::write(&f, d).unwrap();
        assert!((wav_seconds(&f) - 3.0).abs() < 1e-9);
        assert_eq!(wav_seconds(&dir.join("fehlt.wav")), 0.0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_programs_mean_no_result() {
        assert!(run("gibt-es-nicht-xyz", &[], b"").is_none());
        assert!(pdf_text(Path::new("/nicht/da.pdf")).is_empty() || have("pdftotext"));
    }
}
