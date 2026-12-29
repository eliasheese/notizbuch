//! Binäres Bildformat Host → Browser: Texturänderungen und Dreiecksnetze von egui, deflate-komprimiert.
//! Von Host (Encoder) und Wasm-Client (Decoder) benutzt.

use super::egui;
use egui::epaint::{ClippedPrimitive, ImageDelta, Mesh, Primitive, Vertex};
use egui::{Color32, ImageData, TextureFilter, TextureId, TextureOptions, TextureWrapMode};

pub struct Frame {
    pub sets: Vec<(TextureId, ImageDelta)>,
    pub free: Vec<TextureId>,
    pub meshes: Vec<ClippedPrimitive>,
}

fn tex_u64(id: TextureId) -> u64 {
    match id {
        TextureId::Managed(n) => n << 1,
        TextureId::User(n) => (n << 1) | 1,
    }
}
fn tex_from(n: u64) -> TextureId {
    if n & 1 == 0 {
        TextureId::Managed(n >> 1)
    } else {
        TextureId::User(n >> 1)
    }
}
fn filter(f: TextureFilter) -> u8 {
    matches!(f, TextureFilter::Linear) as u8
}
fn unfilter(b: u8) -> TextureFilter {
    if b == 1 {
        TextureFilter::Linear
    } else {
        TextureFilter::Nearest
    }
}
fn wrap(w: TextureWrapMode) -> u8 {
    match w {
        TextureWrapMode::ClampToEdge => 0,
        TextureWrapMode::Repeat => 1,
        TextureWrapMode::MirroredRepeat => 2,
    }
}
fn unwrap_mode(b: u8) -> TextureWrapMode {
    match b {
        1 => TextureWrapMode::Repeat,
        2 => TextureWrapMode::MirroredRepeat,
        _ => TextureWrapMode::ClampToEdge,
    }
}

/// Textur-Änderungen und Netze zu Bytes (noch nicht komprimiert).
pub fn encode_raw(sets: &[(TextureId, ImageDelta)], free: &[TextureId], prims: &[ClippedPrimitive]) -> Vec<u8> {
    let mut o: Vec<u8> = Vec::with_capacity(4096);
    let u32le = |o: &mut Vec<u8>, v: u32| o.extend_from_slice(&v.to_le_bytes());
    let f32le = |o: &mut Vec<u8>, v: f32| o.extend_from_slice(&v.to_le_bytes());
    u32le(&mut o, sets.len() as u32);
    for (id, d) in sets {
        o.extend_from_slice(&tex_u64(*id).to_le_bytes());
        match d.pos {
            Some([x, y]) => {
                o.push(1);
                u32le(&mut o, x as u32);
                u32le(&mut o, y as u32);
            }
            None => o.push(0),
        }
        o.push(filter(d.options.magnification));
        o.push(filter(d.options.minification));
        o.push(wrap(d.options.wrap_mode));
        let [w, h] = d.image.size();
        u32le(&mut o, w as u32);
        u32le(&mut o, h as u32);
        match &d.image {
            ImageData::Color(c) => {
                for p in &c.pixels {
                    o.extend_from_slice(&p.to_array());
                }
            }
            ImageData::Font(f) => {
                for p in f.srgba_pixels(None) {
                    o.extend_from_slice(&p.to_array());
                }
            }
        }
    }
    u32le(&mut o, free.len() as u32);
    for id in free {
        o.extend_from_slice(&tex_u64(*id).to_le_bytes());
    }
    let meshes: Vec<(&ClippedPrimitive, &Mesh)> = prims
        .iter()
        .filter_map(|p| match &p.primitive {
            Primitive::Mesh(m) => Some((p, m)),
            Primitive::Callback(_) => None,
        })
        .collect();
    u32le(&mut o, meshes.len() as u32);
    for (p, m) in meshes {
        for v in [p.clip_rect.min.x, p.clip_rect.min.y, p.clip_rect.max.x, p.clip_rect.max.y] {
            f32le(&mut o, v);
        }
        o.extend_from_slice(&tex_u64(m.texture_id).to_le_bytes());
        u32le(&mut o, m.vertices.len() as u32);
        for v in &m.vertices {
            f32le(&mut o, v.pos.x);
            f32le(&mut o, v.pos.y);
            f32le(&mut o, v.uv.x);
            f32le(&mut o, v.uv.y);
            o.extend_from_slice(&v.color.to_array());
        }
        u32le(&mut o, m.indices.len() as u32);
        for i in &m.indices {
            u32le(&mut o, *i);
        }
    }
    o
}

/// Komprimiertes Bild: ein Byte Kennung (1), dann deflate.
pub fn encode(sets: &[(TextureId, ImageDelta)], free: &[TextureId], prims: &[ClippedPrimitive]) -> Vec<u8> {
    let raw = encode_raw(sets, free, prims);
    let mut out = vec![1u8];
    out.extend(miniz_oxide::deflate::compress_to_vec(&raw, 1));
    out
}

struct Rd<'a>(&'a [u8], usize);
impl Rd<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.1.checked_add(n).filter(|e| *e <= self.0.len()).ok_or("Bild abgeschnitten")?;
        let s = &self.0[self.1..end];
        self.1 = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
}

pub fn decode(bytes: &[u8]) -> Result<Frame, String> {
    if bytes.first() != Some(&1) {
        return Err("Unbekanntes Bildformat".into());
    }
    let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes[1..], 256 << 20).map_err(|e| format!("{e:?}"))?;
    decode_raw(&raw)
}

pub fn decode_raw(raw: &[u8]) -> Result<Frame, String> {
    let mut r = Rd(raw, 0);
    let mut sets = vec![];
    for _ in 0..r.u32()? {
        let id = tex_from(r.u64()?);
        let pos = if r.u8()? == 1 { Some([r.u32()? as usize, r.u32()? as usize]) } else { None };
        let (mag, min, wr) = (unfilter(r.u8()?), unfilter(r.u8()?), unwrap_mode(r.u8()?));
        let (w, h) = (r.u32()? as usize, r.u32()? as usize);
        let n = w.checked_mul(h).ok_or("Textur zu groß")?;
        let data = r.take(n.checked_mul(4).ok_or("Textur zu groß")?)?;
        let pixels: Vec<Color32> = data.chunks_exact(4).map(|c| Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])).collect();
        let image = ImageData::Color(std::sync::Arc::new(egui::ColorImage { size: [w, h], pixels }));
        let mut options = TextureOptions::default();
        options.magnification = mag;
        options.minification = min;
        options.wrap_mode = wr;
        sets.push((id, ImageDelta { image, options, pos }));
    }
    let mut free = vec![];
    for _ in 0..r.u32()? {
        free.push(tex_from(r.u64()?));
    }
    let mut meshes = vec![];
    for _ in 0..r.u32()? {
        let clip = egui::Rect::from_min_max(egui::pos2(r.f32()?, r.f32()?), egui::pos2(r.f32()?, r.f32()?));
        let mut mesh = Mesh::with_texture(tex_from(r.u64()?));
        let nv = r.u32()? as usize;
        for _ in 0..nv {
            let (x, y, u, v) = (r.f32()?, r.f32()?, r.f32()?, r.f32()?);
            let c = r.take(4)?;
            mesh.vertices.push(Vertex { pos: egui::pos2(x, y), uv: egui::pos2(u, v), color: Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3]) });
        }
        let ni = r.u32()? as usize;
        for _ in 0..ni {
            let i = r.u32()?;
            if i as usize >= nv {
                return Err("Index außerhalb".into());
            }
            mesh.indices.push(i);
        }
        meshes.push(ClippedPrimitive { clip_rect: clip, primitive: Primitive::Mesh(mesh) });
    }
    Ok(Frame { sets, free, meshes })
}
