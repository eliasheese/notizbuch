//! Sehr kleines ZIP: nur unkomprimiert gespeicherte Einträge, genug für die Sicherung (Bilder sind
//! ohnehin schon gepackt). Lesen kann es genau solche Archive.

use std::io::{self, Write};

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        *t = (0..8).fold(i as u32, |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 });
    }
    !data.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8))
}

fn too_big() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "zu groß für ein ZIP (mehr als 4 GB)")
}

#[derive(Default)]
pub struct Writer {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

impl Writer {
    pub fn add(&mut self, name: &str, data: &[u8]) -> io::Result<()> {
        let at = u32::try_from(self.out.len()).map_err(|_| too_big())?;
        let size = u32::try_from(data.len()).map_err(|_| too_big())?;
        self.count = self.count.checked_add(1).ok_or_else(too_big)?;
        // Version, Flags (UTF-8), Methode 0, Zeit, Datum (1.1.1980), Prüfsumme, Größen, Namenslänge.
        let mut common = vec![];
        for v in [20u16, 0x0800, 0, 0, 0x21] {
            common.extend(v.to_le_bytes());
        }
        for v in [crc32(data), size, size] {
            common.extend(v.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());
        common.extend(0u16.to_le_bytes());
        self.out.write_all(b"PK\x03\x04")?;
        self.out.write_all(&common)?;
        self.out.write_all(name.as_bytes())?;
        self.out.write_all(data)?;
        self.central.write_all(b"PK\x01\x02")?;
        self.central.write_all(&20u16.to_le_bytes())?;
        self.central.write_all(&common)?;
        self.central.write_all(&[0; 10])?;
        self.central.write_all(&at.to_le_bytes())?;
        self.central.write_all(name.as_bytes())
    }

    pub fn finish(mut self) -> io::Result<Vec<u8>> {
        let start = u32::try_from(self.out.len()).map_err(|_| too_big())?;
        let len = self.central.len() as u32;
        self.out.append(&mut self.central);
        self.out.write_all(b"PK\x05\x06\0\0\0\0")?;
        self.out.write_all(&self.count.to_le_bytes())?;
        self.out.write_all(&self.count.to_le_bytes())?;
        self.out.write_all(&len.to_le_bytes())?;
        self.out.write_all(&start.to_le_bytes())?;
        self.out.write_all(&0u16.to_le_bytes())?;
        Ok(self.out)
    }
}

/// Name und Inhalt aller Einträge; `None` bei fremden oder beschädigten Archiven.
pub fn read(data: &[u8]) -> Option<Vec<(String, &[u8])>> {
    let le16 = |at: usize| data.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let le32 = |at: usize| data.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut at = 0;
    let mut out = vec![];
    while data.get(at..at + 4) == Some(b"PK\x03\x04") {
        if le16(at + 8)? != 0 {
            return None;
        }
        let (crc, size, name_len, extra) = (le32(at + 14)?, le32(at + 18)? as usize, le16(at + 26)?, le16(at + 28)?);
        let name = std::str::from_utf8(data.get(at + 30..at + 30 + name_len)?).ok()?;
        let from = at + 30 + name_len + extra;
        let body = data.get(from..from.checked_add(size)?)?;
        if crc32(body) != crc {
            return None;
        }
        out.push((name.to_string(), body));
        at = from + size;
    }
    (!out.is_empty()).then_some(out)
}

/// Liest beliebige ZIP-Archive (auch gepackte, wie .docx, .xlsx) über das Verzeichnis am Ende.
/// Einträge über 64 MB und fremde Packverfahren werden übersprungen.
pub fn read_any(data: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let le16 = |at: usize| data.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let le32 = |at: usize| data.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let eocd = (0..=data.len().checked_sub(22)?).rev().take(70_000).find(|&i| data[i..i + 4] == *b"PK\x05\x06")?;
    let (count, mut at) = (le16(eocd + 10)?, le32(eocd + 16)?);
    let mut out = vec![];
    for _ in 0..count {
        if data.get(at..at + 4) != Some(b"PK\x01\x02") {
            return None;
        }
        let (method, csize, usize_, nlen, xlen, clen, local) = (le16(at + 10)?, le32(at + 20)?, le32(at + 24)?, le16(at + 28)?, le16(at + 30)?, le16(at + 32)?, le32(at + 42)?);
        let name = String::from_utf8_lossy(data.get(at + 46..at + 46 + nlen)?).into_owned();
        at += 46 + nlen + xlen + clen;
        if usize_ > 64 << 20 || data.get(local..local + 4) != Some(b"PK\x03\x04") {
            continue;
        }
        let from = local + 30 + le16(local + 26)? + le16(local + 28)?;
        let raw = data.get(from..from.checked_add(csize)?)?;
        let body = match method {
            0 => raw.to_vec(),
            8 => match miniz_oxide::inflate::decompress_to_vec_with_limit(raw, 64 << 20) {
                Ok(b) => b,
                Err(_) => continue,
            },
            _ => continue,
        };
        out.push((name, body));
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w2() -> Vec<u8> {
        let mut w = Writer::default();
        w.add("x.txt", b"hallo").unwrap();
        w.finish().unwrap()
    }

    #[test]
    fn reads_packed_archives() {
        let hex = "504b0304140000000800bd4d925d49b924830a0000001700000007000000612f622e747874cb48ccc9c957c8402701504b01021403140000000800bd4d925d49b924830a00000017000000070000000000000000000000800100000000612f622e747874504b05060000000001000100350000002f0000000000";
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
        let files = read_any(&bytes).unwrap();
        assert_eq!(files, [("a/b.txt".to_string(), b"hallo hallo hallo hallo".to_vec())]);
    }

    #[test]
    fn writes_and_reads() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let mut w = Writer::default();
        w.add("a.json", b"{}").unwrap();
        w.add("bilder/ü.png", &[0, 1, 2, 255]).unwrap();
        let mut zip = w.finish().unwrap();
        let back = read(&zip).unwrap();
        assert_eq!(back, [("a.json".to_string(), &b"{}"[..]), ("bilder/ü.png".to_string(), &[0u8, 1, 2, 255][..])]);
        // Ein gekipptes Byte fällt auf.
        let at = zip.windows(2).position(|w| w == b"{}").unwrap();
        zip[at] = b'[';
        assert!(read(&zip).is_none());
        assert!(read(b"keine zip").is_none());
        let any = read_any(&w2()).unwrap();
        assert_eq!(any[0], ("x.txt".to_string(), b"hallo".to_vec()));
    }
}
