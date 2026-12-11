//! WYSIWYG formula editor: typing `/` makes a fraction with fillable fields, `^` a power field,
//! `_` an index field, `sqrt ` a root; arrow keys move between the fields.

use crate::app::App;
use crate::style::{self, Fam, PT_TO_PX};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Id, Rect, Sense, Stroke, Ui};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum MNode {
    Ch(char),
    Frac(Vec<MNode>, Vec<MNode>),
    Pow(Vec<MNode>),
    Sub(Vec<MNode>),
    Sqrt(Vec<MNode>),
}

impl MNode {
    pub fn nslots(&self) -> usize {
        match self {
            MNode::Ch(_) => 0,
            MNode::Frac(..) => 2,
            _ => 1,
        }
    }
    pub fn slot(&self, i: usize) -> Option<&Vec<MNode>> {
        match (self, i) {
            (MNode::Frac(a, _), 0) => Some(a),
            (MNode::Frac(_, b), 1) => Some(b),
            (MNode::Pow(a) | MNode::Sub(a) | MNode::Sqrt(a), 0) => Some(a),
            _ => None,
        }
    }
    pub fn slot_mut(&mut self, i: usize) -> Option<&mut Vec<MNode>> {
        match (self, i) {
            (MNode::Frac(a, _), 0) => Some(a),
            (MNode::Frac(_, b), 1) => Some(b),
            (MNode::Pow(a) | MNode::Sub(a) | MNode::Sqrt(a), 0) => Some(a),
            _ => None,
        }
    }
    fn all_empty(&self) -> bool {
        (0..self.nslots()).all(|i| self.slot(i).map(|s| s.is_empty()).unwrap_or(true))
    }
}

/// Where the typing position is: a path through nested fields, then an index in that field.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cursor {
    pub path: Vec<(usize, usize)>,
    pub pos: usize,
}

pub fn list_at<'a>(mut l: &'a Vec<MNode>, path: &[(usize, usize)]) -> Option<&'a Vec<MNode>> {
    for &(i, s) in path {
        l = l.get(i)?.slot(s)?;
    }
    Some(l)
}

pub fn list_mut<'a>(l: &'a mut Vec<MNode>, path: &[(usize, usize)]) -> Option<&'a mut Vec<MNode>> {
    match path.split_first() {
        None => Some(l),
        Some((&(i, s), rest)) => list_mut(l.get_mut(i)?.slot_mut(s)?, rest),
    }
}

pub fn text_of(l: &[MNode]) -> String {
    let mut s = String::new();
    for n in l {
        match n {
            MNode::Ch(c) => s.push(*c),
            MNode::Frac(a, b) => s.push_str(&format!("({})/({})", text_of(a), text_of(b))),
            MNode::Pow(a) => s.push_str(&format!("^({})", text_of(a))),
            MNode::Sub(a) => s.push_str(&format!("_({})", text_of(a))),
            MNode::Sqrt(a) => s.push_str(&format!("√({})", text_of(a))),
        }
    }
    s
}

// ---------------------------------------------------------------- editing

pub fn fix(root: &Vec<MNode>, cur: &mut Cursor) {
    match list_at(root, &cur.path) {
        Some(l) => cur.pos = cur.pos.min(l.len()),
        None => *cur = Cursor { path: vec![], pos: root.len() },
    }
}

fn put(root: &mut Vec<MNode>, cur: &mut Cursor, n: MNode) {
    fix(root, cur);
    if let Some(l) = list_mut(root, &cur.path) {
        l.insert(cur.pos, n);
        cur.pos += 1;
    }
}

fn put_and_enter(root: &mut Vec<MNode>, cur: &mut Cursor, n: MNode) {
    put(root, cur, n);
    cur.path.push((cur.pos - 1, 0));
    cur.pos = 0;
}

pub fn put_char(root: &mut Vec<MNode>, cur: &mut Cursor, c: char) {
    put(root, cur, MNode::Ch(c));
}

pub fn insert_symbol(root: &mut Vec<MNode>, cur: &mut Cursor, c: char) {
    put_char(root, cur, c);
}

pub fn insert_node(root: &mut Vec<MNode>, cur: &mut Cursor, kind: &str) {
    match kind {
        "frac" => type_char(root, cur, '/'),
        "sup" => type_char(root, cur, '^'),
        "sub" => type_char(root, cur, '_'),
        "sqrt" => put_sqrt(root, cur),
        _ => {
            put_char(root, cur, '(');
            put_char(root, cur, ')');
            cur.pos -= 1;
        }
    }
}

pub fn put_sqrt(root: &mut Vec<MNode>, cur: &mut Cursor) {
    put_and_enter(root, cur, MNode::Sqrt(vec![]));
}

fn prev_char(root: &Vec<MNode>, cur: &Cursor) -> Option<char> {
    let l = list_at(root, &cur.path)?;
    match l.get(cur.pos.checked_sub(1)?)? {
        MNode::Ch(c) => Some(*c),
        _ => None,
    }
}

fn replace_prev(root: &mut Vec<MNode>, cur: &Cursor, c: char) {
    if let Some(l) = list_mut(root, &cur.path) {
        if cur.pos > 0 {
            l[cur.pos - 1] = MNode::Ch(c);
        }
    }
}

fn is_atom(n: &MNode) -> bool {
    matches!(n, MNode::Ch(c) if c.is_alphanumeric() || *c == '.')
}

/// `/`: the thing just typed before the cursor becomes the numerator.
fn fraction(root: &mut Vec<MNode>, cur: &mut Cursor) {
    fix(root, cur);
    let Some(l) = list_mut(root, &cur.path) else { return };
    let end = cur.pos;
    let mut start = end;
    let mut strip = false;
    if end > 0 && matches!(l[end - 1], MNode::Ch(')')) {
        let mut depth = 0i32;
        let mut k = end;
        let mut found = None;
        while k > 0 {
            k -= 1;
            match l[k] {
                MNode::Ch(')') => depth += 1,
                MNode::Ch('(') => {
                    depth -= 1;
                    if depth == 0 {
                        found = Some(k);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(k) = found {
            start = k;
            strip = true;
        }
    }
    if !strip {
        while start > 0 {
            match &l[start - 1] {
                MNode::Pow(_) | MNode::Sub(_) => start -= 1,
                MNode::Sqrt(_) | MNode::Frac(..) => {
                    start -= 1;
                    break;
                }
                n if is_atom(n) => {
                    while start > 0 && is_atom(&l[start - 1]) {
                        start -= 1;
                    }
                    break;
                }
                _ => break,
            }
        }
    }
    let mut num: Vec<MNode> = l.drain(start..end).collect();
    if strip {
        num.remove(0);
        num.pop();
    }
    let slot = if num.is_empty() { 0 } else { 1 };
    l.insert(start, MNode::Frac(num, vec![]));
    cur.path.push((start, slot));
    cur.pos = 0;
}

fn word_replace(root: &mut Vec<MNode>, cur: &mut Cursor) {
    fix(root, cur);
    let Some(l) = list_mut(root, &cur.path) else { return };
    let mut start = cur.pos;
    while start > 0 && matches!(&l[start - 1], MNode::Ch(c) if c.is_ascii_alphabetic()) {
        start -= 1;
    }
    let mut start = start;
    let word0_start = start;
    if start > 0 && matches!(&l[start - 1], MNode::Ch('\\')) {
        start -= 1;
    }
    let word: String = l[word0_start..cur.pos].iter().map(|n| if let MNode::Ch(c) = n { *c } else { ' ' }).collect();
    const TABLE: [(&str, char); 21] = [
        ("alpha", 'α'),
        ("beta", 'β'),
        ("gamma", 'γ'),
        ("delta", 'δ'),
        ("epsilon", 'ε'),
        ("theta", 'θ'),
        ("lambda", 'λ'),
        ("mu", 'μ'),
        ("pi", 'π'),
        ("rho", 'ρ'),
        ("sigma", 'σ'),
        ("tau", 'τ'),
        ("phi", 'φ'),
        ("omega", 'ω'),
        ("Delta", 'Δ'),
        ("sum", '∑'),
        ("int", '∫'),
        ("prod", '∏'),
        ("inf", '∞'),
        ("infty", '∞'),
        ("times", '×'),
    ];
    if word == "sqrt" {
        l.drain(start..cur.pos);
        cur.pos = start;
        put_sqrt(root, cur);
    } else if let Some((_, ch)) = TABLE.iter().find(|(k, _)| *k == word) {
        l.drain(start..cur.pos);
        l.insert(start, MNode::Ch(*ch));
        cur.pos = start + 1;
    }
}

pub fn type_char(root: &mut Vec<MNode>, cur: &mut Cursor, c: char) {
    match c {
        '/' => fraction(root, cur),
        '^' => put_and_enter(root, cur, MNode::Pow(vec![])),
        '_' => put_and_enter(root, cur, MNode::Sub(vec![])),
        '*' => put_char(root, cur, '·'),
        '-' => {
            if prev_char(root, cur) == Some('+') {
                replace_prev(root, cur, '±');
            } else {
                put_char(root, cur, '−');
            }
        }
        '=' => match prev_char(root, cur) {
            Some('<') => replace_prev(root, cur, '≤'),
            Some('>') => replace_prev(root, cur, '≥'),
            Some('!') => replace_prev(root, cur, '≠'),
            _ => put_char(root, cur, '='),
        },
        '>' => {
            if prev_char(root, cur) == Some('−') {
                replace_prev(root, cur, '→');
            } else {
                put_char(root, cur, '>');
            }
        }
        ' ' => word_replace(root, cur),
        c if c.is_control() => {}
        c => put_char(root, cur, c),
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum MKey {
    Left,
    Right,
    Up,
    Down,
    Backspace,
    Delete,
    Home,
    End,
    Tab,
}

fn move_right(root: &Vec<MNode>, cur: &mut Cursor) {
    let Some(l) = list_at(root, &cur.path) else { return };
    if cur.pos < l.len() {
        if l[cur.pos].nslots() > 0 {
            cur.path.push((cur.pos, 0));
            cur.pos = 0;
        } else {
            cur.pos += 1;
        }
    } else if let Some((i, s)) = cur.path.pop() {
        let ns = list_at(root, &cur.path).and_then(|p| p.get(i)).map(|n| n.nslots()).unwrap_or(0);
        if s + 1 < ns {
            cur.path.push((i, s + 1));
            cur.pos = 0;
        } else {
            cur.pos = i + 1;
        }
    }
}

fn move_left(root: &Vec<MNode>, cur: &mut Cursor) {
    let Some(l) = list_at(root, &cur.path) else { return };
    if cur.pos > 0 {
        let n = &l[cur.pos - 1];
        if n.nslots() > 0 {
            let s = n.nslots() - 1;
            let len = n.slot(s).map(|x| x.len()).unwrap_or(0);
            cur.path.push((cur.pos - 1, s));
            cur.pos = len;
        } else {
            cur.pos -= 1;
        }
    } else if let Some((i, s)) = cur.path.pop() {
        if s > 0 {
            let len = list_at(root, &cur.path).and_then(|p| p.get(i)).and_then(|n| n.slot(s - 1)).map(|x| x.len()).unwrap_or(0);
            cur.path.push((i, s - 1));
            cur.pos = len;
        } else {
            cur.pos = i;
        }
    }
}

fn leave_slot(root: &Vec<MNode>, cur: &mut Cursor) {
    if let Some((i, s)) = cur.path.pop() {
        let ns = list_at(root, &cur.path).and_then(|p| p.get(i)).map(|n| n.nslots()).unwrap_or(0);
        if s + 1 < ns {
            cur.path.push((i, s + 1));
            cur.pos = 0;
        } else {
            cur.pos = i + 1;
        }
    }
}

fn backspace(root: &mut Vec<MNode>, cur: &mut Cursor) {
    fix(root, cur);
    enum Do {
        Remove,
        MoveLeft,
        Unwrap(usize),
        RemoveParent(usize),
        Nothing,
    }
    let act = {
        let Some(l) = list_at(root, &cur.path) else { return };
        if cur.pos > 0 {
            match &l[cur.pos - 1] {
                MNode::Ch(_) => Do::Remove,
                n if n.all_empty() => Do::Remove,
                _ => Do::MoveLeft,
            }
        } else if let Some(&(i, s)) = cur.path.last() {
            let parent = list_at(root, &cur.path[..cur.path.len() - 1]);
            match parent.and_then(|p| p.get(i)) {
                Some(MNode::Frac(_, den)) if s == 1 && den.is_empty() => Do::Unwrap(i),
                Some(n) if n.all_empty() => Do::RemoveParent(i),
                Some(_) => Do::MoveLeft,
                None => Do::Nothing,
            }
        } else {
            Do::Nothing
        }
    };
    match act {
        Do::Remove => {
            if let Some(l) = list_mut(root, &cur.path) {
                l.remove(cur.pos - 1);
                cur.pos -= 1;
            }
        }
        Do::MoveLeft => move_left(root, cur),
        Do::Unwrap(i) => {
            cur.path.pop();
            if let Some(l) = list_mut(root, &cur.path) {
                if let MNode::Frac(num, _) = l.remove(i) {
                    let n = num.len();
                    for (k, node) in num.into_iter().enumerate() {
                        l.insert(i + k, node);
                    }
                    cur.pos = i + n;
                }
            }
        }
        Do::RemoveParent(i) => {
            cur.path.pop();
            if let Some(l) = list_mut(root, &cur.path) {
                l.remove(i);
            }
            cur.pos = i;
        }
        Do::Nothing => {}
    }
}

pub fn key(root: &mut Vec<MNode>, cur: &mut Cursor, k: MKey) {
    fix(root, cur);
    match k {
        MKey::Left => move_left(root, cur),
        MKey::Right => move_right(root, cur),
        MKey::Tab => leave_slot(root, cur),
        MKey::Backspace => backspace(root, cur),
        MKey::Delete => {
            let act = list_at(root, &cur.path).and_then(|l| l.get(cur.pos)).map(|n| matches!(n, MNode::Ch(_)));
            match act {
                Some(true) => {
                    if let Some(l) = list_mut(root, &cur.path) {
                        l.remove(cur.pos);
                    }
                }
                Some(false) => move_right(root, cur),
                None => {}
            }
        }
        MKey::Home => cur.pos = 0,
        MKey::End => cur.pos = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0),
        MKey::Up | MKey::Down => {
            if let Some(&(i, s)) = cur.path.last() {
                let parent = list_at(root, &cur.path[..cur.path.len() - 1]).and_then(|p| p.get(i));
                match parent {
                    Some(MNode::Frac(a, b)) => {
                        let (ns, len) = if k == MKey::Up { (0, a.len()) } else { (1, b.len()) };
                        if ns != s {
                            let n = cur.path.len();
                            cur.path[n - 1] = (i, ns);
                            cur.pos = cur.pos.min(len);
                        }
                    }
                    Some(MNode::Pow(_)) if k == MKey::Down => leave_slot(root, cur),
                    Some(MNode::Sub(_)) if k == MKey::Up => leave_slot(root, cur),
                    _ => {}
                }
            }
        }
    }
}

/// Simulates typing; `→` is the right arrow key.
pub fn type_str(s: &str) -> Vec<MNode> {
    let mut root = vec![];
    let mut cur = Cursor::default();
    for c in s.chars() {
        if c == '→' {
            key(&mut root, &mut cur, MKey::Right);
        } else {
            type_char(&mut root, &mut cur, c);
        }
    }
    root
}

// ---------------------------------------------------------------- layout and drawing

#[derive(Clone, Copy)]
struct M {
    w: f32,
    up: f32,
    down: f32,
}

fn big_op(c: char) -> bool {
    matches!(c, '∑' | '∫' | '∏')
}

fn glyph_font(c: char, size: f32) -> FontId {
    let italic = c.is_alphabetic() && !big_op(c) && !matches!(c, '∞');
    let size = if big_op(c) { size * 1.4 } else { size };
    FontId::new(size, style::family_for(Fam::Body, false, italic).0)
}

fn glyph_w(ui: &Ui, c: char, size: f32) -> f32 {
    let f = glyph_font(c, size);
    ui.fonts(|fo| fo.glyph_width(&f, c)) + size * 0.12
}

fn measure_list(ui: &Ui, l: &[MNode], size: f32, slot: bool) -> M {
    if l.is_empty() {
        return if slot {
            M { w: size * 0.6, up: size * 0.55, down: size * 0.55 }
        } else {
            M { w: size * 0.3, up: size * 0.62, down: size * 0.62 }
        };
    }
    let mut m = M { w: 0.0, up: size * 0.62, down: size * 0.62 };
    for n in l {
        let nm = measure_node(ui, n, size);
        m.w += nm.w;
        m.up = m.up.max(nm.up);
        m.down = m.down.max(nm.down);
    }
    m
}

const GAP: f32 = 0.18;

fn measure_node(ui: &Ui, n: &MNode, size: f32) -> M {
    match n {
        MNode::Ch(c) => {
            let k = if big_op(*c) { 0.9 } else { 0.62 };
            M { w: glyph_w(ui, *c, size), up: size * k, down: size * k }
        }
        MNode::Frac(a, b) => {
            let s = size * 0.92;
            let (ma, mb) = (measure_list(ui, a, s, true), measure_list(ui, b, s, true));
            M { w: ma.w.max(mb.w) + size * 0.3, up: size * GAP + ma.down + ma.up, down: size * GAP + mb.up + mb.down }
        }
        MNode::Pow(a) => {
            let m = measure_list(ui, a, size * 0.7, true);
            let off = size * 0.45;
            M { w: m.w + size * 0.04, up: off + m.up, down: (m.down - off).max(0.0) }
        }
        MNode::Sub(a) => {
            let m = measure_list(ui, a, size * 0.7, true);
            let off = size * 0.32;
            M { w: m.w + size * 0.04, up: (m.up - off).max(0.0), down: off + m.down }
        }
        MNode::Sqrt(a) => {
            let m = measure_list(ui, a, size, true);
            M { w: size * 0.55 + m.w + size * 0.1, up: m.up + size * 0.2, down: m.down }
        }
    }
}

struct Lay<'a> {
    ui: &'a Ui,
    color: Color32,
    carets: Vec<(Cursor, Rect)>,
}

fn draw_list(lay: &mut Lay, l: &[MNode], size: f32, x: f32, axis: f32, path: &mut Vec<(usize, usize)>, slot: bool) -> f32 {
    let row = measure_list(lay.ui, l, size, slot);
    let rup = row.up.max(size * 0.62);
    let rdown = row.down.max(size * 0.62);
    let ph = Color32::from_gray(150);
    if l.is_empty() {
        if slot {
            let r = Rect::from_center_size(pos2(x + row.w / 2.0, axis), vec2(row.w * 0.8, row.up + row.down) * 0.9);
            lay.ui.painter().rect_stroke(r, 2.0, Stroke::new(1.0, ph));
        }
        lay.carets.push((Cursor { path: path.clone(), pos: 0 }, Rect::from_min_max(pos2(x + row.w / 2.0, axis - rup), pos2(x + row.w / 2.0, axis + rdown))));
        return row.w;
    }
    let mut cx = x;
    for (i, n) in l.iter().enumerate() {
        lay.carets.push((Cursor { path: path.clone(), pos: i }, Rect::from_min_max(pos2(cx, axis - rup), pos2(cx, axis + rdown))));
        cx += draw_node(lay, n, size, cx, axis, path, i);
    }
    lay.carets.push((Cursor { path: path.clone(), pos: l.len() }, Rect::from_min_max(pos2(cx, axis - rup), pos2(cx, axis + rdown))));
    cx - x
}

fn draw_node(lay: &mut Lay, n: &MNode, size: f32, x: f32, axis: f32, path: &mut Vec<(usize, usize)>, idx: usize) -> f32 {
    let m = measure_node(lay.ui, n, size);
    let col = lay.color;
    match n {
        MNode::Ch(c) => {
            lay.ui.painter().text(pos2(x + m.w / 2.0, axis), Align2::CENTER_CENTER, c.to_string(), glyph_font(*c, size), col);
        }
        MNode::Frac(a, b) => {
            let s = size * 0.92;
            let (ma, mb) = (measure_list(lay.ui, a, s, true), measure_list(lay.ui, b, s, true));
            lay.ui.painter().line_segment([pos2(x + size * 0.05, axis), pos2(x + m.w - size * 0.05, axis)], Stroke::new((size / 14.0).max(1.0), col));
            path.push((idx, 0));
            draw_list(lay, a, s, x + (m.w - ma.w) / 2.0, axis - size * GAP - ma.down, path, true);
            path.pop();
            path.push((idx, 1));
            draw_list(lay, b, s, x + (m.w - mb.w) / 2.0, axis + size * GAP + mb.up, path, true);
            path.pop();
        }
        MNode::Pow(a) => {
            path.push((idx, 0));
            draw_list(lay, a, size * 0.7, x, axis - size * 0.45, path, true);
            path.pop();
        }
        MNode::Sub(a) => {
            path.push((idx, 0));
            draw_list(lay, a, size * 0.7, x, axis + size * 0.32, path, true);
            path.pop();
        }
        MNode::Sqrt(a) => {
            let inner = measure_list(lay.ui, a, size, true);
            let rw = size * 0.55;
            let top = axis - m.up + size * 0.05;
            let st = Stroke::new((size / 12.0).max(1.2), col);
            let p = lay.ui.painter();
            p.line_segment([pos2(x + rw * 0.05, axis + size * 0.1), pos2(x + rw * 0.3, axis + m.down)], st);
            p.line_segment([pos2(x + rw * 0.3, axis + m.down), pos2(x + rw * 0.85, top)], st);
            p.line_segment([pos2(x + rw * 0.85, top), pos2(x + m.w, top)], st);
            path.push((idx, 0));
            draw_list(lay, a, size, x + rw, axis, path, true);
            path.pop();
            let _ = inner;
        }
    }
    m.w
}

pub fn math_body(app: &mut App, ui: &mut Ui, cid: u64, root: &mut Vec<MNode>, z: f32, text_color: Color32) {
    let ctx = ui.ctx().clone();
    let size = 14.0 * PT_TO_PX * z;
    let id = Id::new(("math", cid));
    let mut active = matches!(&app.math, Some((c, _)) if *c == cid);
    let mut cur = match &app.math {
        Some((c, k)) if *c == cid => k.clone(),
        _ => Cursor::default(),
    };
    app.want_math = None;
    let pad = vec2(8.0, 5.0) * z;

    if active {
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            match e {
                egui::Event::Text(t) => {
                    for ch in t.chars() {
                        type_char(root, &mut cur, ch);
                    }
                }
                egui::Event::Key { key: k, pressed: true, modifiers, .. } if !modifiers.command && !modifiers.alt => {
                    use egui::Key;
                    match k {
                        Key::ArrowLeft => key(root, &mut cur, MKey::Left),
                        Key::ArrowRight => key(root, &mut cur, MKey::Right),
                        Key::ArrowUp => key(root, &mut cur, MKey::Up),
                        Key::ArrowDown => key(root, &mut cur, MKey::Down),
                        Key::Backspace => key(root, &mut cur, MKey::Backspace),
                        Key::Delete => key(root, &mut cur, MKey::Delete),
                        Key::Home => key(root, &mut cur, MKey::Home),
                        Key::End => key(root, &mut cur, MKey::End),
                        Key::Tab => key(root, &mut cur, MKey::Tab),
                        Key::Enter | Key::Escape => {
                            active = false;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        fix(root, &mut cur);
    }

    let m = measure_list(ui, root, size, false);
    let total = vec2((m.w + pad.x * 2.0).max(size * 2.0), m.up + m.down + pad.y * 2.0);
    let (rect, _) = ui.allocate_exact_size(total, Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    let axis = rect.top() + pad.y + m.up;
    if active {
        ui.painter().rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(0x77, 0x19, 0xAA, 18));
        ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.0, style::ACCENT));
    }
    let mut lay = Lay { ui, color: text_color, carets: vec![] };
    draw_list(&mut lay, root, size, rect.left() + pad.x, axis, &mut vec![], false);
    let carets = std::mem::take(&mut lay.carets);

    if resp.clicked() || resp.drag_started() {
        if let Some(p) = resp.interact_pointer_pos() {
            let best = carets.iter().min_by(|a, b| a.1.distance_to_pos(p).partial_cmp(&b.1.distance_to_pos(p)).unwrap_or(std::cmp::Ordering::Equal));
            if let Some((c, _)) = best {
                cur = c.clone();
            }
        }
        if !active {
            ctx.memory_mut(|m| {
                if let Some(f) = m.focused() {
                    m.surrender_focus(f);
                }
            });
            app.selected = None;
            active = true;
        }
    }
    if active {
        // A click anywhere outside the formula (but not on the ribbon) ends editing.
        let pressed = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None });
        if let Some(p) = pressed {
            if !rect.contains(p) && !app.ribbon_rect.contains(p) {
                active = false;
            }
        }
    }
    if active {
        if let Some((_, r)) = carets.iter().find(|(c, _)| *c == cur) {
            // Smooth caret: glide to the new position instead of jumping.
            let cid_ = egui::Id::new(("math_caret", cid));
            let cx = ctx.animate_value_with_time(cid_.with("x"), r.center().x, 0.08);
            let ct = ctx.animate_value_with_time(cid_.with("t"), r.top(), 0.08);
            let cb = ctx.animate_value_with_time(cid_.with("b"), r.bottom(), 0.08);
            let blink = ((ctx.input(|i| i.time) * 2.0 * std::f64::consts::PI / 1.06).cos() * 0.5 + 0.5) as f32;
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
            let a = 0.25 + 0.75 * blink.sqrt();
            ui.painter().line_segment([egui::pos2(cx, ct), egui::pos2(cx, cb)], Stroke::new(2.0, style::ACCENT.gamma_multiply(a)));
        }
        ctx.memory_mut(|mem| {
            mem.request_focus(id);
            mem.set_focus_lock_filter(id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: false });
        });
        app.math = Some((cid, cur));
    } else if matches!(&app.math, Some((c, _)) if *c == cid) {
        app.math = None;
    }
}

impl Cursor {
    pub fn end(row: &[MNode]) -> Cursor {
        Cursor { path: vec![], pos: row.len() }
    }
}

pub fn to_text(row: &[MNode]) -> String {
    text_of(row)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str) -> (Vec<MNode>, Cursor) {
        let mut r = vec![];
        let mut c = Cursor::default();
        for ch in s.chars() {
            match ch {
                '→' => key(&mut r, &mut c, MKey::Right),
                '←' => key(&mut r, &mut c, MKey::Left),
                '⌫' => key(&mut r, &mut c, MKey::Backspace),
                '↓' => key(&mut r, &mut c, MKey::Down),
                '↑' => key(&mut r, &mut c, MKey::Up),
                _ => type_char(&mut r, &mut c, ch),
            }
        }
        (r, c)
    }

    #[test]
    fn fraction_and_power() {
        assert_eq!(text_of(&run("12/").0), "(12)/()");
        assert_eq!(text_of(&run("1/2→+x^2").0), "(1)/(2)+x^(2)");
        assert_eq!(text_of(&run("x^2→/").0), "(x^(2))/()");
        assert_eq!(text_of(&run("(a+b)/c").0), "(a+b)/(c)");
        assert_eq!(text_of(&run("a_1→+pi ").0), "a_(1)+π");
        assert_eq!(text_of(&run("sqrt 2→").0), "√(2)");
        assert_eq!(text_of(&run("a<=b").0), "a≤b");
    }

    #[test]
    fn navigation_and_backspace() {
        assert_eq!(text_of(&run("1/⌫").0), "1");
        assert_eq!(text_of(&run("1/2↑3").0), "(13)/(2)");
        assert_eq!(text_of(&run("1/2↑→x").0), "(1)/(x2)");
        assert_eq!(text_of(&run("x^⌫").0), "x");
        assert_eq!(text_of(&run("ab←←←c").0), "cab");
    }
}
