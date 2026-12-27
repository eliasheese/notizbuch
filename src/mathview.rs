//! Typesetting formulas the way TeX does (spacing by atom class, growing brackets and roots, limits,
//! matrices) and the keyboard and mouse side of editing them in place.

use crate::app::App;
use crate::mac;
use crate::math::{self, Cursor, Deco, MKey, MNode, MatAlign, Row};
use crate::mathtex;
use crate::style::PT_TO_PX;
use eframe::egui::{self, pos2, vec2, Color32, FontFamily, FontId, Galley, Id, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};
use std::sync::Arc;

/// Height of the fraction bar and of `+` over the baseline, in em.
const AXIS: f32 = 0.25;
const RULE: f32 = 0.045;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Class {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Inner,
    Space,
}

fn class_of(c: char) -> Class {
    match c {
        '=' | '<' | '>' | ':' | '≤' | '≥' | '≠' | '≈' | '≡' | '∼' | '≃' | '≅' | '∝' | '≪' | '≫' | '≍' | '≺' | '≻' | '≐' | '∈' | '∉' | '∋' | '⊂' | '⊆' | '⊃'
        | '⊇' | '⊥' | '⊢' | '⊨' | '∣' | '∤' | '∥' | '∴' | '∵' => Class::Rel,
        '\u{2190}'..='\u{21FF}' => Class::Rel,
        '+' | '−' | '-' | '±' | '∓' | '·' | '×' | '÷' | '∗' | '*' | '∪' | '∩' | '∖' | '∧' | '∨' | '⊕' | '⊖' | '⊗' | '⊘' | '⊙' | '∘' | '∙' | '⋆' | '†' => Class::Bin,
        '(' | '[' | '{' | '⟨' | '⌊' | '⌈' => Class::Open,
        ')' | ']' | '}' | '⟩' | '⌋' | '⌉' | '!' => Class::Close,
        ',' | ';' => Class::Punct,
        ' ' | '\u{2003}' => Class::Space,
        c if math::is_nary(c) => Class::Op,
        c if crate::mathsyms::RELATIONS.contains(c) => Class::Rel,
        c if crate::mathsyms::BINARY.contains(c) => Class::Bin,
        _ => Class::Ord,
    }
}

/// TeX's spacing between neighbouring atoms, in em.
fn spacing(l: Class, r: Class, script: bool) -> f32 {
    use Class::*;
    let (thin, med, thick) = (3.0 / 18.0, 4.0 / 18.0, 5.0 / 18.0);
    match (l, r) {
        (Space, _) | (_, Space) => 0.0,
        (Op, Open) | (Open, _) | (_, Close) | (_, Punct) if !(l == Punct && r == Punct) => 0.0,
        (Op, Op) | (Op, Ord) | (Ord, Op) | (Close, Op) | (Inner, Op) => thin,
        _ if script => 0.0,
        (Rel, Rel) => 0.0,
        (Rel, _) | (_, Rel) => thick,
        (Bin, _) | (_, Bin) => med,
        (Punct, _) => thin,
        (Inner, _) | (_, Inner) => thin,
        _ => 0.0,
    }
}

enum Draw {
    Text(Arc<Galley>, Vec2),
    Line(Vec<Pos2>, f32),
    Curve([Pos2; 4], f32),
    Dot(Pos2, f32),
    /// The dotted box of an empty field.
    Field(Rect),
}

/// Where the cursor can stand in one row: x before each node, relative to the formula's baseline start.
pub struct Slot {
    pub path: Vec<(usize, usize)>,
    pub xs: Vec<f32>,
    y: f32,
    asc: f32,
    desc: f32,
}

/// A set formula. Coordinates are relative to its left end on the baseline, y pointing down.
#[derive(Default)]
pub struct Layout {
    pub w: f32,
    pub asc: f32,
    pub desc: f32,
    draws: Vec<Draw>,
    slots: Vec<Slot>,
    /// Where the degree of a square root would go.
    spots: Vec<(Vec<(usize, usize)>, Rect)>,
    /// A single character: scripts sit at fixed heights, and slanted ones overhang by `over`.
    single: bool,
    over: f32,
}

impl Layout {
    fn add(&mut self, mut o: Layout, dx: f32, dy: f32) {
        let m = vec2(dx, dy);
        for d in &mut o.draws {
            match d {
                Draw::Text(_, p) => *p += m,
                Draw::Line(v, _) => v.iter_mut().for_each(|p| *p += m),
                Draw::Curve(v, _) => v.iter_mut().for_each(|p| *p += m),
                Draw::Dot(p, _) => *p += m,
                Draw::Field(r) => *r = r.translate(m),
            }
        }
        for s in &mut o.slots {
            s.xs.iter_mut().for_each(|x| *x += dx);
            s.y += dy;
        }
        self.draws.append(&mut o.draws);
        self.slots.append(&mut o.slots);
        self.spots.extend(o.spots.into_iter().map(|(p, r)| (p, r.translate(m))));
        self.asc = self.asc.max(o.asc - dy);
        self.desc = self.desc.max(o.desc + dy);
    }

    pub fn paint(&self, painter: &egui::Painter, at: Pos2, color: Color32) {
        let o = at.to_vec2();
        for d in &self.draws {
            match d {
                Draw::Text(g, p) => {
                    painter.add(egui::epaint::TextShape::new(at + *p, g.clone(), color));
                }
                Draw::Line(v, w) => {
                    painter.add(Shape::line(v.iter().map(|p| *p + o).collect(), Stroke::new(*w, color)));
                }
                Draw::Curve(v, w) => {
                    let p = v.map(|p| p + o);
                    painter.add(egui::epaint::CubicBezierShape::from_points_stroke(p, false, Color32::TRANSPARENT, Stroke::new(*w, color)));
                }
                Draw::Dot(p, r) => {
                    painter.circle_filled(*p + o, *r, color);
                }
                Draw::Field(r) => {
                    let r = r.translate(o);
                    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                    painter.extend(Shape::dashed_line(&pts, Stroke::new(1.0_f32, color.gamma_multiply(0.45)), 2.0, 2.0));
                }
            }
        }
    }

    pub fn caret(&self, c: &Cursor) -> Option<Rect> {
        let s = self.slots.iter().find(|s| s.path == c.path)?;
        let x = *s.xs.get(c.pos)?;
        Some(Rect::from_min_max(pos2(x, s.y - s.asc), pos2(x, s.y + s.desc)))
    }

    pub fn selection(&self, c: &Cursor) -> Option<Rect> {
        let (a, b) = c.sel()?;
        let s = self.slots.iter().find(|s| s.path == c.path)?;
        Some(Rect::from_min_max(pos2(*s.xs.get(a)?, s.y - s.asc), pos2(*s.xs.get(b)?, s.y + s.desc)))
    }

    /// The cursor position nearest to a point; inner rows win where rows overlap.
    pub fn hit(&self, p: Pos2) -> Cursor {
        if let Some((path, _)) = self.spots.iter().find(|s| s.1.expand(1.5).contains(p)) {
            return Cursor::at(path.clone(), 0);
        }
        let mut best = (f32::INFINITY, Cursor::default());
        for s in &self.slots {
            let (l, r) = (s.xs[0], *s.xs.last().unwrap_or(&0.0));
            let dx = (l - 3.0 - p.x).max(p.x - r - 3.0).max(0.0);
            let dy = (s.y - s.asc - p.y).max(p.y - s.y - s.desc).max(0.0);
            let dist = dx + dy * 1.5 - s.path.len() as f32 * 0.01;
            if dist < best.0 {
                let i = (0..s.xs.len()).min_by(|a, b| (s.xs[*a] - p.x).abs().total_cmp(&(s.xs[*b] - p.x).abs())).unwrap_or(0);
                best = (dist, Cursor::at(s.path.clone(), i));
            }
        }
        best.1
    }
}

#[derive(Clone, Copy)]
struct Sty {
    /// Size of the formula in pixels.
    base: f32,
    /// 0 = display, 1 = in text, 2 = script, 3 = script of a script.
    lvl: u8,
}

impl Sty {
    fn em(self) -> f32 {
        self.base * [1.0, 1.0, 0.7, 0.55][self.lvl.min(3) as usize]
    }
    fn script(self) -> Sty {
        Sty { lvl: if self.lvl < 2 { 2 } else { 3 }, ..self }
    }
    fn frac(self) -> Sty {
        Sty { lvl: (self.lvl + 1).min(3), ..self }
    }
    fn rule(self) -> f32 {
        (self.em() * RULE).max(1.0)
    }
}

struct Setter<'a> {
    ctx: &'a egui::Context,
}

struct Ink {
    galley: Arc<Galley>,
    base: f32,
    adv: f32,
    left: f32,
    right: f32,
    up: f32,
    down: f32,
}

fn fam(name: &str) -> FontFamily {
    FontFamily::Name(format!("km-{name}").into())
}

/// Sets a formula. `display` gives it the roomy form of a formula standing on its own.
pub fn layout(ctx: &egui::Context, row: &Row, size: f32, display: bool) -> Layout {
    Setter { ctx }.row(row, Sty { base: size, lvl: if display { 0 } else { 1 } }, &mut vec![], None)
}

impl Setter<'_> {
    fn ink(&self, c: char, family: &str, size: f32) -> Ink {
        let g = self.ctx.fonts(|f| f.layout_no_wrap(c.to_string(), FontId::new(size, fam(family)), Color32::PLACEHOLDER));
        match g.rows.first().and_then(|r| r.glyphs.first()) {
            Some(q) => {
                let (o, s) = (q.uv_rect.offset, q.uv_rect.size);
                Ink { base: q.pos.y, adv: q.advance_width, left: o.x, right: o.x + s.x, up: -o.y, down: o.y + s.y, galley: g.clone() }
            }
            None => Ink { galley: g, base: 0.0, adv: 0.0, left: 0.0, right: 0.0, up: 0.0, down: 0.0 },
        }
    }

    fn glyph(&self, c: char, family: &str, size: f32) -> Layout {
        let k = self.ink(c, family, size);
        Layout { w: k.adv, asc: k.up, desc: k.down, draws: vec![Draw::Text(k.galley, vec2(0.0, -k.base))], spots: vec![], single: true, over: (k.right - k.adv).max(0.0), slots: vec![] }
    }

    fn char(&self, c: char, s: Sty, upright: bool) -> Layout {
        let em = s.em();
        match c {
            ' ' => return Layout { w: em * if upright { 0.28 } else { 0.22 }, ..Default::default() },
            '\u{2003}' => return Layout { w: em, ..Default::default() },
            '≠' | '∉' => {
                let mut l = self.glyph(if c == '≠' { '=' } else { '∈' }, "main", em);
                let (x, a) = (l.w / 2.0, AXIS * em);
                l.draws.push(Draw::Line(vec![pos2(x - 0.17 * em, -a + 0.36 * em), pos2(x + 0.17 * em, -a - 0.36 * em)], s.rule()));
                l.asc = l.asc.max(a + 0.36 * em);
                l.desc = l.desc.max(0.36 * em - a);
                return l;
            }
            'ä' | 'ö' | 'ü' | 'Ä' | 'Ö' | 'Ü' => {
                let b = match c {
                    'ä' => 'a',
                    'ö' => 'o',
                    'ü' => 'u',
                    'Ä' => 'A',
                    'Ö' => 'O',
                    _ => 'U',
                };
                let mut l = self.char(b, s, upright);
                let d = self.glyph('¨', "main", em);
                let lift = (l.asc - 0.43 * em).max(0.0);
                let x = (l.w - d.w) / 2.0 + if upright { 0.0 } else { 0.06 * em };
                l.add(d, x, -lift);
                return l;
            }
            _ => {}
        }
        if matches!(c, 'ⅆ' | 'ⅅ' | 'ⅇ' | 'ⅈ' | 'ⅉ') {
            return self.glyph(math::plain_letter(c), "main", em);
        }
        if let Some((alphabet, plain)) = mathtex::unstyle(c) {
            let family = match alphabet {
                "mathbb" if plain.is_ascii_uppercase() => "ams",
                "mathcal" => "cal",
                "mathfrak" => "frak",
                _ => "bold",
            };
            return self.glyph(plain, family, em);
        }
        let c = if c == '·' { '⋅' } else { c };
        let slanted = !upright && (c.is_ascii_alphabetic() || ('α'..='ω').contains(&c) || matches!(c, 'ϑ' | 'ϕ' | 'ϖ' | 'ϱ' | 'ϵ'));
        self.glyph(c, if slanted { "math" } else { "main" }, em)
    }

    /// A large operator, centred on the axis.
    fn big_op(&self, c: char, s: Sty) -> Layout {
        let em = s.em();
        // The rarer ones come from a text font and are drawn larger instead.
        let scale = if matches!(c, '∯'..='∳' | '⨌' | '⨅') { if s.lvl == 0 { 2.0 } else { 1.4 } } else { 1.0 };
        let k = self.ink(c, if s.lvl == 0 { "size2" } else { "size1" }, em * scale);
        let dy = (k.up - k.down) / 2.0 - AXIS * em;
        Layout {
            w: k.adv,
            asc: k.up - dy,
            desc: k.down + dy,
            draws: vec![Draw::Text(k.galley, vec2(0.0, dy - k.base))],
            over: (k.right - k.adv).max(0.0),
            ..Default::default()
        }
    }

    /// A bracket at least `need` tall, centred on the axis.
    fn delim(&self, c: char, need: f32, s: Sty) -> Layout {
        let em = s.em();
        let mid = -AXIS * em;
        if c == ' ' {
            return Layout { w: 0.06 * em, ..Default::default() };
        }
        let t = s.rule();
        let need = need.max(em);
        let (top, bot) = (mid - need / 2.0, mid + need / 2.0);
        let frame = |w: f32, draws: Vec<Draw>| Layout { w, asc: -top, desc: bot, draws, ..Default::default() };
        if c == '|' || c == '‖' {
            let xs: &[f32] = if c == '|' { &[0.14] } else { &[0.14, 0.3] };
            let draws = xs.iter().map(|x| Draw::Line(vec![pos2(x * em, top), pos2(x * em, bot)], t)).collect();
            return frame((xs[xs.len() - 1] + 0.14) * em, draws);
        }
        for f in ["main", "size1", "size2", "size3", "size4"] {
            let k = self.ink(c, f, em);
            if k.up + k.down >= need * 0.93 {
                let dy = mid + (k.up - k.down) / 2.0;
                return Layout { w: k.adv, asc: k.up - dy, desc: k.down + dy, draws: vec![Draw::Text(k.galley, vec2(0.0, dy - k.base))], ..Default::default() };
            }
        }
        if c == '⟨' || c == '⟩' {
            let (a, b) = if c == '⟨' { (0.62 * em, 0.14 * em) } else { (0.14 * em, 0.62 * em) };
            return frame(0.76 * em, vec![Draw::Line(vec![pos2(a, top), pos2(b, mid), pos2(a, bot)], t * 1.2)]);
        }
        // Taller than any glyph: put together from pieces.
        let (hi, ext, lo, middle) = match c {
            '(' => ('⎛', '⎜', '⎝', None),
            ')' => ('⎞', '⎟', '⎠', None),
            '[' => ('⎡', '⎢', '⎣', None),
            ']' => ('⎤', '⎥', '⎦', None),
            '⌊' => ('⎢', '⎢', '⎣', None),
            '⌋' => ('⎥', '⎥', '⎦', None),
            '⌈' => ('⎡', '⎢', '⎢', None),
            '⌉' => ('⎤', '⎥', '⎥', None),
            '{' => ('⎧', '⎪', '⎩', Some('⎨')),
            _ => ('⎫', '⎪', '⎭', Some('⎬')),
        };
        let mut draws = vec![];
        let mut w = 0.0f32;
        let mut put = |ch: char, y_top: f32| -> f32 {
            let k = self.ink(ch, "size4", em);
            w = w.max(k.adv);
            let h = k.up + k.down;
            draws.push(Draw::Text(k.galley, vec2(0.0, y_top + k.up - k.base)));
            h
        };
        let h_of = |ch: char| {
            let k = self.ink(ch, "size4", em);
            k.up + k.down
        };
        let (hh, hl, he) = (h_of(hi), h_of(lo), h_of(ext).max(1.0));
        put(hi, top);
        put(lo, bot - hl);
        let fill = |from: f32, to: f32, put: &mut dyn FnMut(char, f32) -> f32| {
            // Pieces overlap a little so no seams show.
            let (mut y, end) = (from - 1.0, to + 1.0);
            while y < end {
                put(ext, y.min((end - he).max(from - 1.0)));
                y += he - 1.0;
            }
        };
        match middle {
            Some(m) => {
                let hm = h_of(m);
                put(m, mid - hm / 2.0);
                fill(top + hh, mid - hm / 2.0, &mut put);
                fill(mid + hm / 2.0, bot - hl, &mut put);
            }
            None => fill(top + hh, bot - hl, &mut put),
        }
        frame(w, draws)
    }

    fn around(&self, l: char, r: char, inner: Layout, s: Sty) -> Layout {
        let a = AXIS * s.em();
        let half = (inner.asc - a).max(inner.desc + a);
        let need = (2.0 * half * 0.95).max(2.0 * half - 0.4 * s.em());
        let (dl, dr) = (self.delim(l, need, s), self.delim(r, need, s));
        let mut out = Layout::default();
        let (wl, wi, wr) = (dl.w, inner.w, dr.w);
        out.add(dl, 0.0, 0.0);
        out.add(inner, wl, 0.0);
        out.add(dr, wl + wi, 0.0);
        out.w = wl + wi + wr;
        out
    }

    fn root(&self, degree: Option<Layout>, inner: Layout, s: Sty) -> Layout {
        let em = s.em();
        let t = s.rule();
        let gap = t + if s.lvl == 0 { 0.11 * em } else { 0.06 * em };
        let need = inner.asc.max(0.5 * em) + inner.desc + gap + t;
        let mut out = Layout::default();
        let mut sign = None;
        for f in ["main", "size1", "size2", "size3", "size4"] {
            let k = self.ink('√', f, em);
            if k.up + k.down >= need {
                sign = Some(k);
                break;
            }
        }
        let h = sign.as_ref().map(|k| k.up + k.down).unwrap_or(need);
        let asc = inner.asc.max(0.5 * em) + gap + t + (h - need) / 2.0;
        let (mut x, top) = (0.0, -asc);
        if let Some(d) = degree {
            let lift = -(top + h) + 0.55 * h;
            let dw = d.w;
            x = (dw + 0.1 * em - 0.5 * em).max(0.0);
            out.add(d, (x + 0.4 * em - dw).max(0.0), -lift);
        }
        let x1 = match sign {
            Some(k) => {
                let right = x + k.right;
                out.draws.push(Draw::Text(k.galley, vec2(x, top + k.up - k.base)));
                right
            }
            None => {
                let b = top + h;
                out.draws.push(Draw::Line(vec![pos2(x + 0.12 * em, b - 0.9 * em), pos2(x + 0.3 * em, b - 1.0 * em)], t));
                out.draws.push(Draw::Line(vec![pos2(x + 0.3 * em, b - 1.0 * em), pos2(x + 0.55 * em, b)], t * 2.0));
                out.draws.push(Draw::Line(vec![pos2(x + 0.55 * em, b), pos2(x + 0.95 * em, top + t / 2.0)], t));
                x + 0.95 * em
            }
        };
        let iw = inner.w;
        out.draws.push(Draw::Line(vec![pos2(x1 - 0.5, top + t / 2.0), pos2(x1 + iw + 0.08 * em, top + t / 2.0)], t));
        out.add(inner, x1 + 0.02 * em, 0.0);
        out.w = x1 + iw + 0.12 * em;
        out.asc = out.asc.max(asc + t);
        out.desc = out.desc.max(top + h);
        out
    }

    /// Numerator over denominator, with or without a bar.
    fn stack(&self, a: Layout, b: Layout, s: Sty, bar: bool) -> Layout {
        let em = s.em();
        let t = s.rule();
        let axis = AXIS * em;
        let (n, d, clear) = if s.lvl == 0 { (0.677, 0.686, 3.0 * t) } else { (0.394, 0.345, 1.5 * t) };
        let clear = if bar { clear } else { clear + 2.0 * t };
        let up = (n * em).max(axis + t / 2.0 + clear + a.desc);
        let down = (d * em).max(b.asc + clear + t / 2.0 - axis);
        let pad = 0.1 * em;
        let w = a.w.max(b.w) + 2.0 * pad;
        let mut out = Layout::default();
        let (xa, xb) = ((w - a.w) / 2.0, (w - b.w) / 2.0);
        out.add(a, xa, -up);
        out.add(b, xb, down);
        if bar {
            out.draws.push(Draw::Line(vec![pos2(0.04 * em, -axis), pos2(w - 0.04 * em, -axis)], t));
        }
        out.w = w;
        out
    }

    /// A row above and one below `base`, both centred. The base starts at the returned x.
    fn limits(&self, base: Layout, lo: Option<Layout>, hi: Option<Layout>, s: Sty) -> (Layout, f32) {
        let em = s.em();
        let w = [Some(base.w), lo.as_ref().map(|l| l.w), hi.as_ref().map(|l| l.w)].into_iter().flatten().fold(0.0, f32::max);
        let x = (w - base.w) / 2.0;
        let (ba, bd, over) = (base.asc, base.desc, base.over);
        let mut out = Layout::default();
        out.add(base, x, 0.0);
        if let Some(h) = hi {
            let (hw, hd) = (h.w, h.desc);
            out.add(h, (w - hw) / 2.0 + over / 2.0, -(ba + hd + 0.13 * em));
        }
        if let Some(l) = lo {
            let (lw, la) = (l.w, l.asc);
            out.add(l, (w - lw) / 2.0 - over / 2.0, bd + la + 0.14 * em);
        }
        out.w = w;
        (out, x)
    }

    fn deco(&self, d: Deco, mut b: Layout, s: Sty) -> Layout {
        let em = s.em();
        let t = s.rule();
        let w = b.w;
        let lean = if b.single { 0.05 * em } else { 0.0 };
        let (mid, top) = (w / 2.0 + lean, -b.asc.max(0.43 * em));
        let half = if b.single { 0.2 * em } else { crate::model::clampf(w * 0.46, 0.2 * em, 1.1 * em) };
        let y = top - 0.1 * em;
        let mut extra = 0.0;
        match d {
            Deco::Hat | Deco::Check => {
                let (e, m) = if d == Deco::Hat { (y, y - 0.15 * em) } else { (y - 0.15 * em, y) };
                b.draws.push(Draw::Line(vec![pos2(mid - half, e), pos2(mid, m), pos2(mid + half, e)], t));
                extra = 0.27;
            }
            Deco::Tilde => {
                let h = 0.14 * em;
                b.draws.push(Draw::Curve([pos2(mid - half, y), pos2(mid - half * 0.3, y - 2.0 * h), pos2(mid + half * 0.3, y + h), pos2(mid + half, y - h)], t));
                extra = 0.28;
            }
            Deco::Bar => {
                let (l, r) = if b.single { (mid - half, mid + half) } else { (0.02 * em, w - 0.02 * em) };
                b.draws.push(Draw::Line(vec![pos2(l, y), pos2(r, y)], t));
                extra = 0.18;
            }
            Deco::Acute | Deco::Grave => {
                let k = if d == Deco::Acute { 1.0 } else { -1.0 };
                b.draws.push(Draw::Line(vec![pos2(mid - k * 0.07 * em, y), pos2(mid + k * 0.1 * em, y - 0.17 * em)], t * 1.3));
                extra = 0.29;
            }
            Deco::Vec | Deco::LVec => {
                let (l, r) = if b.single { (mid - 0.24 * em, mid + 0.26 * em) } else { (0.0, w) };
                let y = y - 0.07 * em;
                b.draws.push(Draw::Line(vec![pos2(l, y), pos2(r, y)], t));
                let (tip, back) = if d == Deco::Vec { (r, r - 0.13 * em) } else { (l, l + 0.13 * em) };
                b.draws.push(Draw::Line(vec![pos2(back, y - 0.09 * em), pos2(tip, y), pos2(back, y + 0.09 * em)], t));
                extra = 0.28;
            }
            Deco::Dot | Deco::DDot | Deco::DDDot => {
                let o: &[f32] = match d {
                    Deco::Dot => &[0.0],
                    Deco::DDot => &[-0.13, 0.13],
                    _ => &[-0.19, 0.0, 0.19],
                };
                for x in o {
                    b.draws.push(Draw::Dot(pos2(mid + x * em, y - 0.06 * em), 0.06 * em));
                }
                extra = 0.25;
            }
            Deco::Breve => {
                let h = 0.17 * em;
                b.draws.push(Draw::Curve([pos2(mid - half, y - h), pos2(mid - half * 0.7, y + h * 0.3), pos2(mid + half * 0.7, y + h * 0.3), pos2(mid + half, y - h)], t));
                extra = 0.28;
            }
            Deco::Under => {
                let y = b.desc + 0.12 * em;
                b.draws.push(Draw::Line(vec![pos2(0.0, y), pos2(w, y)], t));
                b.desc = y + t;
            }
            Deco::Box => {
                let p = 0.22 * em;
                let (a, e) = (b.asc + p, b.desc + p);
                let mut out = Layout::default();
                out.add(b, p, 0.0);
                out.w = w + 2.0 * p;
                let r = [pos2(0.0, -a), pos2(out.w, -a), pos2(out.w, e), pos2(0.0, e)];
                for i in 0..4 {
                    out.draws.push(Draw::Line(vec![r[i], r[(i + 1) % 4]], t));
                }
                out.asc = a + t;
                out.desc = e + t;
                return out;
            }
            Deco::Cancel => {
                b.draws.push(Draw::Line(vec![pos2(0.0, b.desc + 0.06 * em), pos2(w, -b.asc - 0.06 * em)], t));
            }
            Deco::OverBrace | Deco::UnderBrace => {
                let up = d == Deco::OverBrace;
                let y0 = if up { top - 0.1 * em } else { b.desc + 0.1 * em };
                let k = if up { -1.0 } else { 1.0 };
                let h = 0.12 * em;
                let q = (w / 4.0).min(0.3 * em);
                let m = w / 2.0;
                let (y1, y2) = (y0 + k * h, y0 + k * 2.0 * h);
                for (from, to, c) in [(0.0, q, true), (m, m - q, false), (m, m + q, false), (w, w - q, true)] {
                    let ys = if c { y0 } else { y2 };
                    b.draws.push(Draw::Curve([pos2(from, ys), pos2(from, y1), pos2((from + to) / 2.0, y1), pos2(to, y1)], t * 1.2));
                }
                b.draws.push(Draw::Line(vec![pos2(q, y1), pos2(m - q, y1)], t * 1.2));
                b.draws.push(Draw::Line(vec![pos2(m + q, y1), pos2(w - q, y1)], t * 1.2));
                if up {
                    b.asc = -y2 + t;
                } else {
                    b.desc = y2 + t;
                }
                b.single = false;
                return b;
            }
        }
        if extra > 0.0 {
            b.asc = -top + extra * em;
        }
        b
    }

    fn arrow(&self, c: char, hi: Layout, lo: Layout, s: Sty) -> Layout {
        let em = s.em();
        let t = s.rule();
        let y = -AXIS * em;
        let w = (hi.w.max(lo.w) + 0.9 * em).max(1.6 * em);
        let mut out = Layout::default();
        let (hw, hd, lw, la) = (hi.w, hi.desc, lo.w, lo.asc);
        out.add(hi, (w - hw) / 2.0, y - hd - 0.18 * em);
        out.add(lo, (w - lw) / 2.0, y + la + 0.18 * em);
        let (l, r) = (0.08 * em, w - 0.08 * em);
        let double = matches!(c, '⇒' | '⇐' | '⇔');
        let h = if double { 0.17 * em } else { 0.12 * em };
        let (left, right) = (matches!(c, '←' | '↔' | '⇐' | '⇔'), !matches!(c, '←' | '⇐'));
        let off: &[f32] = if double { &[-0.07, 0.07] } else { &[0.0] };
        for o in off {
            let cut = if double { 0.07 * em } else { 0.0 };
            out.draws.push(Draw::Line(vec![pos2(l + if left { cut } else { 0.0 }, y + o * em), pos2(r - if right { cut } else { 0.0 }, y + o * em)], t));
        }
        if right {
            out.draws.push(Draw::Line(vec![pos2(r - h, y - h), pos2(r, y), pos2(r - h, y + h)], t));
        }
        if left {
            out.draws.push(Draw::Line(vec![pos2(l + h, y - h), pos2(l, y), pos2(l + h, y + h)], t));
        }
        out.w = w;
        out
    }

    fn matrix(&self, l: char, r: char, cols: usize, cells: &[Row], align: MatAlign, s: Sty, path: &mut Vec<(usize, usize)>) -> Layout {
        let em = s.em();
        let cols = cols.max(1);
        let inner = Sty { lvl: if align == MatAlign::Eq { s.lvl } else { s.lvl.max(1) }, ..s };
        let at = path.len() - 1;
        let mut set: Vec<Layout> = vec![];
        for (i, c) in cells.iter().enumerate() {
            path[at].1 = i;
            let lead = (align == MatAlign::Eq && i % cols % 2 == 1).then_some(Class::Ord);
            set.push(self.row(c, inner, path, lead));
        }
        let widths: Vec<f32> = (0..cols).map(|c| set.iter().skip(c).step_by(cols).map(|b| b.w).fold(0.0, f32::max)).collect();
        let gap = |c: usize| match align {
            MatAlign::Eq if c % 2 == 1 => 0.0,
            MatAlign::Eq => 1.6 * em,
            _ => 0.9 * em,
        };
        let mut rows: Vec<(f32, f32)> = vec![];
        for r in set.chunks(cols) {
            rows.push(r.iter().fold((0.7 * em, 0.25 * em), |m, b| (m.0.max(b.asc), m.1.max(b.desc))));
        }
        let sep = 0.28 * em;
        let total: f32 = rows.iter().map(|r| r.0 + r.1).sum::<f32>() + sep * rows.len().saturating_sub(1) as f32;
        let mut y = -AXIS * em - total / 2.0;
        let mut body = Layout::default();
        let mut set = set.into_iter();
        for (asc, desc) in rows {
            let mut x = 0.0;
            for (c, w) in widths.iter().enumerate() {
                if c > 0 {
                    x += gap(c);
                }
                let Some(b) = set.next() else { break };
                let dx = match align {
                    MatAlign::Center => (w - b.w) / 2.0,
                    MatAlign::Eq if c % 2 == 0 => w - b.w,
                    _ => 0.0,
                };
                body.add(b, x + dx, y + asc);
                x += w;
            }
            body.w = x;
            y += asc + desc + sep;
        }
        if l == ' ' && r == ' ' {
            return body;
        }
        let w = body.w;
        let mut padded = Layout::default();
        padded.add(body, 0.12 * em, 0.0);
        padded.w = w + 0.24 * em;
        self.around(l, r, padded, s)
    }

    /// One node; `path`'s last entry is its slot. Returns its class too.
    fn node(&self, n: &MNode, s: Sty, path: &mut Vec<(usize, usize)>) -> (Layout, Class) {
        let last = path.len() - 1;
        let mut slot = |i: usize, st: Sty| {
            path[last].1 = i;
            self.row(n.slot(i).unwrap_or(&vec![]), st, path, None)
        };
        match n {
            MNode::Ch(c) => {
                let k = class_of(*c);
                (if k == Class::Op { self.big_op(*c, s) } else { self.char(*c, s, false) }, k)
            }
            MNode::Fun(f) => {
                let mut out = Layout::default();
                for c in f.chars() {
                    let g = self.char(c, s, true);
                    let (x, w) = (out.w, g.w);
                    out.add(g, x, 0.0);
                    out.w = x + w;
                }
                (out, Class::Op)
            }
            MNode::Text(a) => {
                path[last].1 = 0;
                (self.text(a, s, path), Class::Ord)
            }
            MNode::Frac(..) => {
                let (a, b) = (slot(0, s.frac()), slot(1, s.frac()));
                (self.stack(a, b, s, true), Class::Inner)
            }
            MNode::Binom(..) => {
                let (a, b) = (slot(0, s.frac()), slot(1, s.frac()));
                (self.around('(', ')', self.stack(a, b, s, false), s), Class::Inner)
            }
            MNode::Sqrt(_) => {
                let mut out = self.root(None, slot(0, s), s);
                let em = s.em();
                let y = out.desc - 0.55 * (out.asc + out.desc);
                path[last].1 = 1;
                out.spots.push((path.clone(), Rect::from_min_max(pos2(0.02 * em, y - 0.42 * em), pos2(0.34 * em, y))));
                (out, Class::Ord)
            }
            MNode::Root(..) => {
                let d = slot(0, Sty { lvl: 3, ..s });
                (self.root(Some(d), slot(1, s), s), Class::Ord)
            }
            MNode::Paren(l, r, _) => (self.around(*l, *r, slot(0, s), s), Class::Close),
            MNode::Hole(_) => (slot(0, s), Class::Ord),
            MNode::Acc(d, _) => (self.deco(*d, slot(0, s), s), Class::Ord),
            MNode::Over(..) => {
                let (a, b) = (slot(0, s), slot(1, s.script()));
                (self.limits(a, None, Some(b), s).0, Class::Rel)
            }
            MNode::Under(..) => {
                let (a, b) = (slot(0, s), slot(1, s.script()));
                (self.limits(a, Some(b), None, s).0, Class::Op)
            }
            MNode::Arrow(c, ..) => {
                let (a, b) = (slot(0, s.script()), slot(1, s.script()));
                (self.arrow(*c, a, b, s), Class::Rel)
            }
            MNode::Mat { l, r, cols, cells, align } => (self.matrix(*l, *r, *cols, cells, *align, s, path), Class::Inner),
            // A script without anything in front of it.
            MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..) => (Layout::default(), Class::Ord),
        }
    }

    fn text(&self, row: &Row, s: Sty, path: &mut Vec<(usize, usize)>) -> Layout {
        let mut out = Layout::default();
        let mut xs = vec![0.0];
        for n in row {
            let g = match n {
                MNode::Ch(c) => self.char(*c, s, true),
                n => {
                    path.push((xs.len() - 1, 0));
                    let g = self.node(n, s, path).0;
                    path.pop();
                    g
                }
            };
            let w = g.w;
            let x = out.w;
            out.add(g, x, 0.0);
            out.w = x + w;
            xs.push(out.w);
        }
        self.finish(out, xs, row.is_empty(), s, path)
    }

    fn finish(&self, mut out: Layout, xs: Vec<f32>, empty: bool, s: Sty, path: &[(usize, usize)]) -> Layout {
        let em = s.em();
        let (mut asc, mut desc) = (out.asc.max(0.68 * em), out.desc.max(0.18 * em));
        let mut xs = xs;
        if empty && !path.is_empty() {
            let r = Rect::from_min_max(pos2(0.06 * em, -0.68 * em), pos2(0.56 * em, 0.02 * em));
            out.draws.push(Draw::Field(r));
            out.w = 0.62 * em;
            out.asc = 0.7 * em;
            out.desc = 0.04 * em;
            xs = vec![r.center().x];
            (asc, desc) = (0.64 * em, -0.02 * em);
        }
        out.slots.push(Slot { path: path.to_vec(), xs, y: 0.0, asc, desc });
        out
    }

    fn row(&self, row: &Row, s: Sty, path: &mut Vec<(usize, usize)>, lead: Option<Class>) -> Layout {
        let em = s.em();
        let mut out = Layout::default();
        let mut xs = vec![0.0];
        let mut prev = lead;
        let mut i = 0;
        let is_script = |n: Option<&MNode>| matches!(n, Some(MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..)));
        while i < row.len() {
            let n = &row[i];
            path.push((i, 0));
            let (base, mut class) = self.node(n, s, path);
            path.pop();
            // `+` and `-` are signs, not operators, where nothing stands on one side.
            if class == Class::Bin {
                let next = row.get(i + 1).map(|n| match n {
                    MNode::Ch(c) => class_of(*c),
                    _ => Class::Ord,
                });
                if matches!(prev, None | Some(Class::Bin | Class::Op | Class::Rel | Class::Open | Class::Punct)) || matches!(next, None | Some(Class::Rel | Class::Close | Class::Punct)) {
                    class = Class::Ord;
                }
            }
            if let MNode::Ch(',') = n {
                let digit = |k: usize| matches!(row.get(k), Some(MNode::Ch(c)) if c.is_ascii_digit());
                if i > 0 && digit(i - 1) && digit(i + 1) {
                    class = Class::Ord;
                }
            }
            let first = if matches!(n, MNode::Paren(..)) { Class::Open } else { class };
            let gap = prev.map(|p| spacing(p, first, s.lvl >= 2)).unwrap_or(0.0) * em;
            prev = Some(class);
            let x = out.w + gap;
            let has_script = is_script(row.get(i + 1)) || is_script(Some(n));
            let k = if is_script(Some(n)) { i } else { i + 1 };
            if !has_script {
                // The cursor stands in the middle of the space between two signs.
                if let Some(l) = xs.last_mut() {
                    *l += gap / 2.0;
                }
                let w = base.w;
                out.add(base, x, 0.0);
                out.w = x + w;
                xs.push(out.w);
                i += 1;
                continue;
            }
            let (lo, hi) = match &row[k] {
                MNode::Pow(a) => (None, Some((0, a))),
                MNode::Sub(a) => (Some((0, a)), None),
                MNode::SubSup(a, b) => (Some((0, a)), Some((1, b))),
                _ => (None, None),
            };
            let mut set = |e: Option<(usize, &Row)>| {
                e.map(|(slot, r)| {
                    path.push((k, slot));
                    let b = self.row(r, s.script(), path, None);
                    path.pop();
                    b
                })
            };
            let (lo, hi) = (set(lo), set(hi));
            let stacked = match n {
                MNode::Ch(c) => class == Class::Op && !math::is_integral(*c),
                MNode::Fun(f) => mathtex::LIMIT_FUNCTIONS.contains(&f.as_str()),
                MNode::Acc(Deco::OverBrace | Deco::UnderBrace, _) => true,
                _ => false,
            };
            if let Some(l) = xs.last_mut() {
                *l += gap / 2.0;
            }
            let bw = base.w;
            if stacked {
                let (l, bx) = self.limits(base, lo, hi, s);
                let w = l.w;
                out.add(l, x, 0.0);
                out.w = x + w;
                xs.push(x + bx + bw);
                xs.push(out.w);
            } else {
                let (ba, bd, over, single) = (base.asc, base.desc, base.over, base.single || base.w == 0.0);
                out.add(base, x, 0.0);
                let sm = s.script().em();
                let mut up = if single { 0.0 } else { ba - 0.386 * sm };
                up = up.max(em * if s.lvl == 0 { 0.413 } else { 0.363 });
                let mut down = if single { 0.0 } else { bd + 0.05 * sm };
                if let Some(h) = &hi {
                    up = up.max(h.desc + 0.108 * em);
                }
                if let Some(l) = &lo {
                    down = down.max(if hi.is_some() { 0.247 * em } else { 0.15 * em }).max(l.asc - 0.345 * em);
                    if let Some(h) = &hi {
                        let short = 4.0 * RULE * em - ((up - h.desc) - (l.asc - down));
                        if short > 0.0 {
                            down += short;
                            let lift = 0.345 * em - (up - h.desc);
                            if lift > 0.0 {
                                up += lift;
                                down -= lift;
                            }
                        }
                    }
                }
                let mut end = x + bw;
                if let Some(h) = hi {
                    let w = h.w;
                    let hx = x + bw + over;
                    out.add(h, hx, -up);
                    end = end.max(hx + w);
                }
                if let Some(l) = lo {
                    let w = l.w;
                    // The index of an integral tucks in under its slant.
                    let lx = x + bw - if class == Class::Op { over * 0.4 } else { 0.0 };
                    out.add(l, lx, down);
                    end = end.max(lx + w);
                }
                if k > i {
                    xs.push(x + bw);
                }
                out.w = end + 0.05 * em;
                xs.push(out.w);
            }
            i = k + 1;
        }
        if row.len() == 1 && matches!(row[0], MNode::Ch(_)) {
            if let [MNode::Ch(c)] = row.as_slice() {
                let g = self.char(*c, s, false);
                out.single = g.single && class_of(*c) != Class::Op;
                out.over = g.over;
            }
        }
        self.finish(out, xs, row.is_empty(), s, path)
    }
}

// ---------------------------------------------------------------- editing

/// Formulas inside text are addressed by the number of their placeholder character.
pub const INLINE: u64 = 1 << 63;

#[derive(Clone, Copy, PartialEq)]
pub enum Leave {
    Stay,
    Before,
    After,
    /// Enter: after a formula in text a new paragraph would follow, a formula of its own is finished.
    Done,
}

/// Feeds this frame's typing into the formula.
/// The field for the short name of a saved formula has the keyboard: the editor leaves the focus and typing alone.
fn name_field_active(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(egui::Id::new("fkey_focus"))).is_some_and(|n| now.saturating_sub(n) <= 2)
}

pub fn input(app: &mut App, ctx: &egui::Context, root: &mut Row, cur: &mut Cursor) -> Leave {
    if app.tex_buf.is_some() || name_field_active(ctx) {
        return Leave::Stay;
    }
    let mut leave = Leave::Stay;
    let mut unfinished = false;
    for e in ctx.input(|i| i.events.clone()) {
        let pick = math::pending_command(root, cur).filter(|s| !s.is_empty()).map(|s| mathtex::suggestions(&s)).unwrap_or_default();
        match e {
            egui::Event::Text(t) => {
                for c in t.chars() {
                    math::type_char(root, cur, c);
                }
                app.math_pick = 0;
            }
            // On many keyboards ^ is a dead key: it arrives as unfinished input first. The exponent
            // opens at once, and the letter that completes the key goes into it.
            egui::Event::Ime(egui::ImeEvent::Preedit(t)) if t == "^" && !app.math_dead => {
                math::type_char(root, cur, '^');
                app.math_dead = true;
            }
            egui::Event::Ime(egui::ImeEvent::Commit(t)) => {
                let dead = std::mem::take(&mut app.math_dead);
                unfinished = false;
                let t = if dead { plain_after_circumflex(&t) } else { t };
                for c in t.chars() {
                    math::type_char(root, cur, c);
                }
                app.math_pick = 0;
            }
            egui::Event::Ime(egui::ImeEvent::Disabled) if app.math_dead => unfinished = true,
            egui::Event::Copy | egui::Event::Cut => {
                let part = math::selected(root, cur);
                let all = if part.is_empty() { root.clone() } else { part };
                let tex = format!("${}$", mathtex::to_tex(&all));
                app.copied_tex = tex.clone();
                ctx.copy_text(tex);
                if matches!(e, egui::Event::Cut) {
                    math::cut_sel(root, cur);
                }
            }
            egui::Event::Paste(t) => {
                let t = t.trim();
                if t.starts_with('$') || t.contains(['\\', '{', '}']) {
                    math::insert_tex(root, cur, t);
                } else {
                    t.chars().for_each(|c| math::type_char(root, cur, c));
                }
            }
            egui::Event::Key { key: egui::Key::A, pressed: true, modifiers, .. } if modifiers.command => math::select_all(root, cur),
            egui::Event::Key { key, pressed: true, modifiers, .. } => {
                use egui::Key;
                let m = match key {
                    Key::ArrowLeft if modifiers.command => MKey::Home,
                    Key::ArrowRight if modifiers.command => MKey::End,
                    Key::ArrowLeft => MKey::Left,
                    Key::ArrowRight => MKey::Right,
                    Key::ArrowUp => MKey::Up,
                    Key::ArrowDown => MKey::Down,
                    Key::Home => MKey::Home,
                    Key::End => MKey::End,
                    Key::Backspace => MKey::Backspace,
                    Key::Delete => MKey::Delete,
                    Key::Tab if modifiers.shift => MKey::BackTab,
                    Key::Tab => MKey::Tab,
                    Key::Enter => {
                        if !pick.is_empty() && !modifiers.shift {
                            let name = pick[app.math_pick.min(pick.len() - 1)].0;
                            math::accept_command(root, cur, name);
                            app.math_pick = 0;
                        } else if modifiers.shift {
                            math::new_line(root, cur);
                        } else if !math::take_result(root, cur) {
                            if math::matrix_at(root, cur).is_some() {
                                math::matrix_op(root, cur, "row_below");
                            } else {
                                math::finish(root, cur);
                                leave = Leave::Done;
                            }
                        }
                        continue;
                    }
                    Key::Escape => {
                        math::finish(root, cur);
                        leave = Leave::After;
                        continue;
                    }
                    _ => continue,
                };
                if !pick.is_empty() && matches!(m, MKey::Up | MKey::Down | MKey::Tab) {
                    let n = pick.len();
                    match m {
                        MKey::Up => app.math_pick = (app.math_pick + n - 1) % n,
                        MKey::Down => app.math_pick = (app.math_pick + 1) % n,
                        _ => {
                            math::accept_command(root, cur, pick[app.math_pick.min(n - 1)].0);
                            app.math_pick = 0;
                        }
                    }
                    continue;
                }
                let before = cur.clone();
                if modifiers.shift && matches!(m, MKey::Left | MKey::Right | MKey::Up | MKey::Down | MKey::Home | MKey::End) {
                    math::extend(root, cur, m);
                } else if m == MKey::Tab && math::take_result(root, cur) {
                } else {
                    math::key(root, cur, m);
                    let stuck = *cur == before && cur.path.is_empty();
                    match m {
                        MKey::Left | MKey::BackTab | MKey::Up if stuck => leave = Leave::Before,
                        MKey::Right | MKey::Tab | MKey::Down if stuck => leave = Leave::After,
                        MKey::Backspace if stuck && root.is_empty() => leave = Leave::Before,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    if unfinished && app.math_dead {
        app.math_dead = false;
        math::key(root, cur, MKey::Backspace);
    }
    math::fix(root, cur);
    leave
}

fn plain_after_circumflex(t: &str) -> String {
    t.chars()
        .filter(|c| *c != '^')
        .map(|c| match c {
            'â' => 'a',
            'ê' => 'e',
            'î' => 'i',
            'ô' => 'o',
            'û' => 'u',
            'Â' => 'A',
            'Ê' => 'E',
            'Î' => 'I',
            'Ô' => 'O',
            'Û' => 'U',
            c => c,
        })
        .collect()
}

/// Selection, caret, suggestions and mouse of the formula being edited. `at` is its baseline start,
/// `frame` the area that belongs to it.
pub fn edit_overlay(app: &mut App, ui: &mut Ui, key: u64, root: &mut Row, cur: &mut Cursor, lay: &Layout, at: Pos2, frame: Rect, size: f32) {
    let ctx = ui.ctx().clone();
    let pal = mac::pal();
    let id = math_id(key);
    if let Some(r) = lay.selection(cur) {
        ui.painter().rect_filled(r.translate(at.to_vec2()).expand2(vec2(1.0, 1.0)), 3.0, pal.accent.gamma_multiply(0.26));
    }
    if cur.path.is_empty() && cur.pos == root.len() && cur.sel().is_none() {
        if let Some(r) = math::pending_result(root) {
            let hint = format!(" {}   ⇥", r.replace('-', "−"));
            ui.painter().text(at + vec2(lay.w, 0.28 * size), egui::Align2::LEFT_BOTTOM, hint, FontId::new(size, fam("main")), pal.tertiary);
        }
    }
    // In a square root the field for its degree shows: arrow left or up, or a click, leads there.
    if let Some(&(i, 0)) = cur.path.last() {
        let k = cur.path.len() - 1;
        if let Some((_, r)) = lay.spots.iter().find(|(p, _)| p.len() == k + 1 && p[..k] == cur.path[..k] && p[k].0 == i) {
            ui.painter().rect_stroke(r.translate(at.to_vec2()), 1.5, Stroke::new(1.0_f32, pal.tertiary));
        }
    }
    let Some(r) = lay.caret(cur) else { return };
    let r = r.translate(at.to_vec2());
    // Smooth caret: glide to the new position instead of jumping.
    let cid = id.with("caret");
    let x = ctx.animate_value_with_time(cid.with("x"), r.left() - frame.left(), mac::dur(0.07)) + frame.left();
    let t = ctx.animate_value_with_time(cid.with("t"), r.top() - at.y, mac::dur(0.07)) + at.y;
    let b = ctx.animate_value_with_time(cid.with("b"), r.bottom() - at.y, mac::dur(0.07)) + at.y;
    let blink = ((ctx.input(|i| i.time) * 2.0 * std::f64::consts::PI / 1.06).cos() * 0.5 + 0.5) as f32;
    ctx.request_repaint_after(std::time::Duration::from_millis(33));
    if cur.sel().is_none() {
        ui.painter().line_segment([pos2(x, t), pos2(x, b)], Stroke::new(2.0_f32, pal.accent.gamma_multiply(0.25 + 0.75 * blink.sqrt())));
    }
    if app.tex_buf.is_some() {
        return;
    }
    // Asks the system for composed input, so dead keys arrive.
    ctx.output_mut(|o| o.ime = Some(egui::output::IMEOutput { rect: frame, cursor_rect: r }));
    if name_field_active(&ctx) {
        return;
    }
    ctx.memory_mut(|m| {
        m.request_focus(id);
        m.set_focus_lock_filter(id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true });
    });
    suggestions_popup(app, &ctx, root, cur, pos2(r.left(), frame.bottom().max(r.bottom()) + 6.0));
}

pub fn math_id(key: u64) -> Id {
    Id::new(("math", key))
}

fn suggestions_popup(app: &mut App, ctx: &egui::Context, root: &mut Row, cur: &mut Cursor, at: Pos2) {
    app.math_popup = Rect::NOTHING;
    let Some(typed) = math::pending_command(root, cur).filter(|s| !s.is_empty()) else { return };
    let list = mathtex::suggestions(&typed);
    if list.is_empty() {
        return;
    }
    let pal = mac::pal();
    app.math_pick = app.math_pick.min(list.len() - 1);
    let mut chosen = None;
    let out = egui::Area::new(Id::new("math_popup")).order(egui::Order::Foreground).fixed_pos(at).constrain(true).show(ctx, |ui| {
        mac::glass_frame(egui::Margin::ZERO, egui::Margin::same(5.0)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, (name, tex)) in list.iter().enumerate() {
                let l = layout(ctx, &mathtex::parse(tex), 14.0, false);
                let h = (l.asc + l.desc + 8.0).max(26.0);
                let (r, resp) = ui.allocate_exact_size(vec2(210.0, h), Sense::click());
                if resp.hovered() && ctx.input(|i| i.pointer.delta() != Vec2::ZERO) {
                    app.math_pick = i;
                }
                let on = app.math_pick == i;
                if on {
                    ui.painter().rect_filled(r, 6.0, pal.accent);
                }
                let col = if on { pal.on_accent } else { pal.label };
                l.paint(ui.painter(), pos2(r.left() + 8.0 + (52.0 - l.w).max(0.0) / 2.0, r.center().y + (l.asc - l.desc) / 2.0), col);
                let dim = if on { pal.on_accent } else { pal.secondary };
                ui.painter().text(pos2(r.left() + 72.0, r.center().y), egui::Align2::LEFT_CENTER, format!("\\{name}"), FontId::proportional(13.0), dim);
                if resp.clicked() {
                    chosen = Some(*name);
                }
            }
        });
    });
    app.math_popup = out.response.rect;
    if let Some(n) = chosen {
        math::accept_command(root, cur, n);
        app.math_pick = 0;
    }
}

/// Clicks and drags in a formula. Returns the new cursor if the pointer set one.
pub fn pointer(ui: &Ui, resp: &egui::Response, lay: &Layout, at: Pos2, root: &Row, cur: Option<&Cursor>) -> Option<Cursor> {
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
    }
    let here = resp.interact_pointer_pos().map(|p| lay.hit((p - at).to_pos2()))?;
    if resp.triple_clicked() {
        return Some(Cursor { path: vec![], pos: root.len(), anchor: Some(0), ..Default::default() });
    }
    if resp.double_clicked() {
        let len = math::list_at(root, &here.path).map(|l| l.len()).unwrap_or(0);
        return Some(Cursor { path: here.path, pos: len, anchor: Some(0), ..Default::default() });
    }
    if resp.dragged() {
        let start = ui.input(|i| i.pointer.press_origin()).map(|p| lay.hit((p - at).to_pos2()))?;
        return Some(math::select_between(&start, &here));
    }
    if resp.clicked() || resp.drag_started() {
        if let (true, Some(c)) = (ui.input(|i| i.modifiers.shift), cur) {
            let from = Cursor::at(c.path.clone(), c.anchor.unwrap_or(c.pos));
            return Some(math::select_between(&from, &here));
        }
        return Some(here);
    }
    None
}

/// A formula of its own on the page.
pub fn math_body(app: &mut App, ui: &mut Ui, cid: u64, root: &mut Row, z: f32, text_color: Color32) {
    let ctx = ui.ctx().clone();
    let size = 14.0 * PT_TO_PX * z;
    let pal = mac::pal();
    let mut cur = app.math.as_ref().filter(|(c, _)| *c == cid).map(|(_, k)| k.clone());
    app.want_math = app.want_math.filter(|c| *c != cid);
    let mut leave = Leave::Stay;
    if let Some(c) = &mut cur {
        leave = input(app, &ctx, root, c);
    }
    let lay = layout(&ctx, root, size, true);
    let pad = vec2(8.0, 6.0) * z;
    let (asc, desc) = (lay.asc.max(0.75 * size), lay.desc.max(0.3 * size));
    let hint_w = if root.is_empty() { 11.0 * size } else { size };
    let (rect, _) = ui.allocate_exact_size(vec2(lay.w.max(hint_w), asc + desc) + pad * 2.0, Sense::hover());
    let resp = ui.interact(rect, math_id(cid), Sense::click_and_drag());
    let at = pos2(rect.left() + pad.x, rect.top() + pad.y + asc);
    let on = mac::anim(&ctx, math_id(cid).with("on"), cur.is_some(), 0.15);
    if on > 0.0 {
        ui.painter().rect_filled(rect, 6.0, pal.accent.gamma_multiply(0.07 * on));
        ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.55 * on)));
    }
    if root.is_empty() {
        ui.painter().text(at + vec2(4.0, 0.28 * size), egui::Align2::LEFT_BOTTOM, "Formel hier eingeben", FontId::new(size * 0.85, FontFamily::Proportional), pal.tertiary);
    }
    if let Some(c) = pointer(ui, &resp, &lay, at, root, cur.as_ref()) {
        let mut c = c;
        math::click(root, cur.as_mut(), &mut c);
        if cur.is_none() {
            app.selected = None;
            app.last_focus = None;
        }
        cur = Some(c);
    }
    lay.paint(ui.painter(), at, text_color);
    if let Some(mut c) = cur {
        if leave != Leave::Stay || clicked_away(app, &ctx, rect) {
            math::finish(root, &mut c);
            app.leave_math(&ctx, cid);
        } else {
            edit_overlay(app, ui, cid, root, &mut c, &lay, at, rect, size);
            app.math = Some((cid, c));
        }
    }
}

/// A press outside the formula, its suggestions and the ribbon ends editing.
pub fn clicked_away(app: &App, ctx: &egui::Context, rect: Rect) -> bool {
    let p = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None });
    // Menus opened from the ribbon hang below it, in a layer of their own.
    p.is_some_and(|p| {
        let over_menu = ctx.layer_id_at(p).is_some_and(|l| l.order >= egui::Order::Foreground);
        !rect.contains(p) && !app.ribbon_rect.contains(p) && !app.math_popup.contains(p) && !over_menu
    })
}

/// A button showing a set formula, for the formula tab and its menus.
pub fn formula_button(ui: &mut Ui, tex: &str, size: f32, min: Vec2, tip: &str) -> egui::Response {
    let pal = mac::pal();
    let l = layout(ui.ctx(), &mathtex::parse(tex), size, true);
    let want = vec2(l.w + 14.0, l.asc + l.desc + 8.0).max(min);
    let (r, resp) = ui.allocate_exact_size(want, Sense::click());
    let hv = mac::anim(ui.ctx(), resp.id.with("hv"), resp.hovered(), 0.12);
    if hv > 0.0 {
        ui.painter().rect_filled(r, 7.0, pal.hover.gamma_multiply(hv));
    }
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(r, 7.0, pal.press);
    }
    let col = if ui.is_enabled() { pal.label } else { pal.tertiary };
    l.paint(ui.painter(), pos2(r.center().x - l.w / 2.0, r.center().y + (l.asc - l.desc) / 2.0), col);
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}
