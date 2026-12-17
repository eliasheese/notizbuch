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

#[cfg(test)]
mod tests {
    use super::*;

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
    }
}
