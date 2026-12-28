//! Installed system fonts: a background scan of the font folders reads only the `name` table of each file.
//! Broken or oversized files are skipped; nothing here panics on bad data.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// One family with its files: regular, bold, italic, bold italic.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SysFont {
    pub name: String,
    pub files: [Option<PathBuf>; 4],
}

const MAX_FILE: u64 = 200 * 1024 * 1024;
const MAX_FILES: usize = 20_000;

pub fn font_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let mut v: Vec<PathBuf> = vec![];
    if cfg!(target_os = "macos") {
        v.push("/System/Library/Fonts".into());
        v.push("/System/Library/Fonts/Supplemental".into());
        v.push("/Library/Fonts".into());
        v.extend(home.iter().map(|h| h.join("Library/Fonts")));
    } else if cfg!(target_os = "windows") {
        v.push(PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts"));
        if let Some(l) = std::env::var_os("LOCALAPPDATA") {
            v.push(PathBuf::from(l).join("Microsoft\\Windows\\Fonts"));
        }
    } else {
        v.push("/usr/share/fonts".into());
        v.push("/usr/local/share/fonts".into());
        v.extend(home.iter().flat_map(|h| [h.join(".local/share/fonts"), h.join(".fonts")]));
    }
    v
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 6 || out.len() >= MAX_FILES {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            walk(&p, depth + 1, out);
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc")) {
            out.push(p);
        }
    }
}

fn be16(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize)
}
fn be32(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
}

fn decode(raw: &[u8], utf16: bool) -> String {
    if utf16 {
        let u: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u)
    } else {
        raw.iter().map(|&b| if b < 128 { b as char } else { '?' }).collect()
    }
}

/// Family and style of the font that starts at `base` in the file (0 for single fonts).
fn names_at(f: &mut std::fs::File, base: u64) -> Option<(String, String)> {
    f.seek(SeekFrom::Start(base)).ok()?;
    let mut head = [0u8; 12];
    f.read_exact(&mut head).ok()?;
    let n = be16(&head, 4)?;
    if n == 0 || n > 64 {
        return None;
    }
    let mut dir = vec![0u8; n * 16];
    f.read_exact(&mut dir).ok()?;
    let mut table = None;
    for i in 0..n {
        if dir.get(i * 16..i * 16 + 4)? == b"name" {
            table = Some((be32(&dir, i * 16 + 8)?, be32(&dir, i * 16 + 12)?));
        }
    }
    let (off, len) = table?;
    if len < 6 || len > 1 << 20 {
        return None;
    }
    f.seek(SeekFrom::Start(off as u64)).ok()?;
    let mut t = vec![0u8; len];
    f.read_exact(&mut t).ok()?;
    let count = be16(&t, 2)?.min(2000);
    let str_off = be16(&t, 4)?;
    let mut best: [Option<(u8, String)>; 4] = Default::default(); // ids 1, 2, 16, 17 ranked by platform
    for i in 0..count {
        let r = 6 + i * 12;
        let (plat, id, l, o) = (be16(&t, r)?, be16(&t, r + 6)?, be16(&t, r + 8)?, be16(&t, r + 10)?);
        let slot = match id {
            1 => 0,
            2 => 1,
            16 => 2,
            17 => 3,
            _ => continue,
        };
        let rank = match plat {
            3 => 2u8,
            0 => 2,
            1 => 1,
            _ => continue,
        };
        let Some(raw) = t.get(str_off + o..str_off + o + l) else { continue };
        if best[slot].as_ref().map_or(true, |(r0, _)| rank > *r0) {
            best[slot] = Some((rank, decode(raw, plat != 1)));
        }
    }
    let get = |a: usize, b: usize| best[a].clone().or_else(|| best[b].clone()).map(|x| x.1);
    let fam = get(2, 0)?;
    let style = get(3, 1).unwrap_or_default();
    Some((fam.trim().to_string(), style.trim().to_string()))
}

fn read_names(path: &Path) -> Vec<(String, String)> {
    let Ok(mut f) = std::fs::File::open(path) else { return vec![] };
    if f.metadata().map_or(true, |m| m.len() > MAX_FILE || m.len() < 12) {
        return vec![];
    }
    let mut tag = [0u8; 4];
    if f.read_exact(&mut tag).is_err() {
        return vec![];
    }
    if &tag == b"ttcf" {
        let mut h = [0u8; 8];
        if f.read_exact(&mut h).is_err() {
            return vec![];
        }
        let n = u32::from_be_bytes([h[4], h[5], h[6], h[7]]).min(64) as usize;
        let mut offs = vec![0u8; n * 4];
        if f.read_exact(&mut offs).is_err() {
            return vec![];
        }
        // Collections are not loaded face by face: only the first face is used.
        return offs.chunks_exact(4).take(1).filter_map(|o| names_at(&mut f, u32::from_be_bytes([o[0], o[1], o[2], o[3]]) as u64)).collect();
    }
    if tag != [0, 1, 0, 0] && &tag != b"OTTO" && &tag != b"true" {
        return vec![];
    }
    names_at(&mut f, 0).into_iter().collect()
}

/// Slot of a style name: 0 regular, 1 bold, 2 italic, 3 bold italic; None for other weights (light, black, …).
pub fn style_slot(style: &str) -> Option<usize> {
    let s = style.to_lowercase();
    let it = s.contains("italic") || s.contains("oblique");
    let bold = s.contains("bold") && !s.contains("semi") && !s.contains("demi") && !s.contains("extra") && !s.contains("ultra");
    let other = ["light", "thin", "black", "heavy", "medium", "semi", "demi", "condensed", "narrow", "extra", "ultra", "book"].iter().any(|w| s.contains(w));
    if other && !bold {
        return None;
    }
    Some(usize::from(bold) + 2 * usize::from(it))
}

/// Scans the font folders; sorted by family name, one entry per family.
pub fn scan() -> Vec<SysFont> {
    let mut files = vec![];
    for d in font_dirs() {
        walk(&d, 0, &mut files);
    }
    let mut fams: std::collections::BTreeMap<String, SysFont> = Default::default();
    for p in files {
        for (fam, style) in read_names(&p) {
            if fam.is_empty() || fam.starts_with('.') || fam.chars().any(|c| c.is_control()) {
                continue;
            }
            let Some(slot) = style_slot(&style) else { continue };
            let e = fams.entry(fam.to_lowercase()).or_insert_with(|| SysFont { name: fam.clone(), files: Default::default() });
            if e.files[slot].is_none() {
                e.files[slot] = Some(p.clone());
            }
        }
    }
    fams.into_values().filter(|f| f.files[0].is_some()).collect()
}

/// Number of the font for a system font; it joins the chosen ones on first use (None when too many).
pub fn index_for(extra: &mut Vec<crate::model::ExtraFont>, f: &SysFont) -> Option<u8> {
    let built_in = crate::style::FONTS.len();
    if let Some(i) = crate::style::FONTS.iter().position(|b| b.0.eq_ignore_ascii_case(&f.name)) {
        return Some(i as u8);
    }
    if let Some(k) = extra.iter().position(|e| e.name == f.name) {
        return Some((built_in + k) as u8);
    }
    if built_in + extra.len() >= 255 {
        return None;
    }
    extra.push(crate::model::ExtraFont { name: f.name.clone(), files: std::array::from_fn(|n| f.files[n].as_ref().map(|p| p.to_string_lossy().into_owned())) });
    Some((built_in + extra.len() - 1) as u8)
}

/// The list part of a font menu: standard, the built-in fonts, then a searchable list of every installed
/// family. Returns the choice (`Some(None)` is "Standard").
pub fn picker(
    ui: &mut eframe::egui::Ui,
    sys: &std::sync::Mutex<Option<Vec<SysFont>>>,
    search: &mut String,
    extra: &mut Vec<crate::model::ExtraFont>,
    current: Option<u8>,
    preview: bool,
) -> Option<Option<u8>> {
    use eframe::egui::{self, RichText};
    let mut pick = None;
    let name = |i: Option<u8>, extra: &[crate::model::ExtraFont]| -> String {
        match i {
            None => crate::lang::tr("Standard"),
            Some(i) => crate::style::FONTS.get(i as usize).map(|f| f.0.to_string()).or_else(|| extra.get(i as usize - crate::style::FONTS.len()).map(|f| f.name.clone())).unwrap_or_default(),
        }
    };
    for i in std::iter::once(None).chain((0..crate::style::FONTS.len() as u8).map(Some)) {
        let mut t = RichText::new(name(i, extra));
        if let (Some(i), true) = (i, preview) {
            t = t.family(crate::style::font_family(i, false, false).0);
        }
        if ui.selectable_label(current == i, t).clicked() {
            pick = Some(i);
        }
    }
    ui.separator();
    ui.add(egui::TextEdit::singleline(search).hint_text(crate::lang::tr("Alle Schriften durchsuchen …")).desired_width(180.0));
    let guard = sys.lock().ok();
    match guard.as_ref().and_then(|g| g.as_ref()) {
        None => {
            ui.label(RichText::new(crate::lang::tr("Lade Schriften …")).weak());
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
        }
        Some(list) => {
            let q = search.trim().to_lowercase();
            egui::ScrollArea::vertical().max_height(240.0).id_salt("sysfont_scroll").show(ui, |ui| {
                let mut shown = 0;
                for f in list.iter().filter(|f| q.is_empty() || f.name.to_lowercase().contains(&q)) {
                    shown += 1;
                    if shown > 400 {
                        break;
                    }
                    let on = current.is_some_and(|c| name(Some(c), extra) == f.name);
                    if ui.selectable_label(on, &f.name).clicked() {
                        pick = index_for(extra, f).map(Some);
                    }
                }
                if shown == 0 {
                    ui.label(RichText::new(crate::lang::tr("Keine Schrift gefunden")).weak());
                }
            });
        }
    }
    pick
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal font file: one table directory entry "name" with family and style records.
    fn fake(family: &str, style: &str) -> Vec<u8> {
        let enc = |s: &str| s.encode_utf16().flat_map(|u| u.to_be_bytes()).collect::<Vec<u8>>();
        let (f, s) = (enc(family), enc(style));
        let mut name = vec![0, 0, 0, 2, 0, 30]; // format, count, string offset
        for (id, len, off) in [(1u16, f.len(), 0usize), (2, s.len(), f.len())] {
            for v in [3u16, 1, 0x409, id, len as u16, off as u16] {
                name.extend(v.to_be_bytes());
            }
        }
        name.extend(&f);
        name.extend(&s);
        let mut file = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        file.extend(b"name");
        file.extend([0, 0, 0, 0]);
        file.extend(28u32.to_be_bytes());
        file.extend((name.len() as u32).to_be_bytes());
        file.extend(&name);
        file
    }

    #[test]
    fn reads_family_and_style() {
        let d = std::env::temp_dir().join(format!("nb-sysfont-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.ttf");
        std::fs::write(&p, fake("Beispiel Sans", "Bold Italic")).unwrap();
        assert_eq!(read_names(&p), vec![("Beispiel Sans".to_string(), "Bold Italic".to_string())]);
        // Truncated and garbage files give nothing and do not panic.
        std::fs::write(&p, &fake("X", "Regular")[..30]).unwrap();
        assert!(read_names(&p).is_empty());
        std::fs::write(&p, b"not a font at all, really").unwrap();
        assert!(read_names(&p).is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn style_slots() {
        assert_eq!(style_slot("Regular"), Some(0));
        assert_eq!(style_slot("Bold"), Some(1));
        assert_eq!(style_slot("Italic"), Some(2));
        assert_eq!(style_slot("Bold Italic"), Some(3));
        assert_eq!(style_slot("Light"), None);
        assert_eq!(style_slot("SemiBold"), None);
    }

    #[test]
    fn scanning_this_system_is_harmless() {
        let list = scan();
        eprintln!("{} Schriftfamilien gefunden", list.len());
        assert!(list.iter().all(|f| f.files[0].is_some() && !f.name.is_empty()));
    }

    #[test]
    fn reads_the_bundled_inter() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/Inter-BoldItalic.ttf");
        let n = read_names(&p);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].0, "Inter");
        assert_eq!(style_slot(&n[0].1), Some(3));
    }
}
