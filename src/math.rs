//! The formula model and how it is edited. A formula is a row of nodes; nodes have slots, which are
//! rows again. Typing builds it up as in OneNote: `/` makes a fraction, `^` and `_` scripts, `\name`
//! plus space a symbol or structure. LaTeX lives in `mathtex`, typesetting in `mathview`.

use crate::mathtex;
use serde::{Deserialize, Serialize};

pub type Row = Vec<MNode>;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Deco {
    Hat,
    Check,
    Tilde,
    Bar,
    Vec,
    Dot,
    DDot,
    Breve,
    Under,
    Box,
    Cancel,
    OverBrace,
    UnderBrace,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MatAlign {
    Center,
    Left,
    /// Columns alternate right/left, so equations line up at their relation sign.
    Eq,
}

/// The first five variants are stored in existing libraries and must keep their shape.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum MNode {
    Ch(char),
    Frac(Row, Row),
    Pow(Row),
    Sub(Row),
    Sqrt(Row),
    /// Lower and upper script together.
    SubSup(Row, Row),
    /// Degree, radicand.
    Root(Row, Row),
    /// Growing brackets; a space stands for "no bracket on this side".
    Paren(char, char, Row),
    Binom(Row, Row),
    Mat { l: char, r: char, cols: usize, cells: Vec<Row>, align: MatAlign },
    Acc(Deco, Row),
    /// Base, label above.
    Over(Row, Row),
    /// Base, label below.
    Under(Row, Row),
    /// Long arrow with text above and below.
    Arrow(char, Row, Row),
    /// Upright function name (sin, lim …).
    Fun(String),
    Text(Row),
}

impl MNode {
    pub fn nslots(&self) -> usize {
        match self {
            MNode::Ch(_) | MNode::Fun(_) => 0,
            MNode::Frac(..) | MNode::SubSup(..) | MNode::Root(..) | MNode::Binom(..) | MNode::Over(..) | MNode::Under(..) | MNode::Arrow(..) => 2,
            MNode::Mat { cells, .. } => cells.len(),
            _ => 1,
        }
    }
    pub fn slot(&self, i: usize) -> Option<&Row> {
        use MNode::*;
        match (self, i) {
            (Frac(a, _) | SubSup(a, _) | Root(a, _) | Binom(a, _) | Over(a, _) | Under(a, _) | Arrow(_, a, _), 0) => Some(a),
            (Frac(_, b) | SubSup(_, b) | Root(_, b) | Binom(_, b) | Over(_, b) | Under(_, b) | Arrow(_, _, b), 1) => Some(b),
            (Pow(a) | Sub(a) | Sqrt(a) | Paren(_, _, a) | Acc(_, a) | Text(a), 0) => Some(a),
            (Mat { cells, .. }, i) => cells.get(i),
            _ => None,
        }
    }
    pub fn slot_mut(&mut self, i: usize) -> Option<&mut Row> {
        use MNode::*;
        match (self, i) {
            (Frac(a, _) | SubSup(a, _) | Root(a, _) | Binom(a, _) | Over(a, _) | Under(a, _) | Arrow(_, a, _), 0) => Some(a),
            (Frac(_, b) | SubSup(_, b) | Root(_, b) | Binom(_, b) | Over(_, b) | Under(_, b) | Arrow(_, _, b), 1) => Some(b),
            (Pow(a) | Sub(a) | Sqrt(a) | Paren(_, _, a) | Acc(_, a) | Text(a), 0) => Some(a),
            (Mat { cells, .. }, i) => cells.get_mut(i),
            _ => None,
        }
    }
    fn all_empty(&self) -> bool {
        (0..self.nslots()).all(|i| self.slot(i).map(|s| s.is_empty()).unwrap_or(true))
    }
}

/// Where the typing position is: a path through nested slots, then an index in that row.
/// With an anchor, everything between anchor and position (in the same row) is selected.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cursor {
    pub path: Vec<(usize, usize)>,
    pub pos: usize,
    pub anchor: Option<usize>,
    /// Depths of the fields opened by typing `/`, `^` or `_`: an operator typed at their end leaves them.
    pub auto: Vec<usize>,
}

impl Cursor {
    pub fn at(path: Vec<(usize, usize)>, pos: usize) -> Cursor {
        Cursor { path, pos, anchor: None, auto: vec![] }
    }
    pub fn end(row: &[MNode]) -> Cursor {
        Cursor::at(vec![], row.len())
    }
    pub fn sel(&self) -> Option<(usize, usize)> {
        self.anchor.filter(|a| *a != self.pos).map(|a| (a.min(self.pos), a.max(self.pos)))
    }
}

pub fn list_at<'a>(mut l: &'a Row, path: &[(usize, usize)]) -> Option<&'a Row> {
    for &(i, s) in path {
        l = l.get(i)?.slot(s)?;
    }
    Some(l)
}

pub fn list_mut<'a>(l: &'a mut Row, path: &[(usize, usize)]) -> Option<&'a mut Row> {
    match path.split_first() {
        None => Some(l),
        Some((&(i, s), rest)) => list_mut(l.get_mut(i)?.slot_mut(s)?, rest),
    }
}

/// Linear text of a formula, for search, previews and plain-text export.
pub fn to_text(l: &[MNode]) -> String {
    let mut s = String::new();
    for n in l {
        match n {
            MNode::Ch(c) => s.push(*c),
            MNode::Frac(a, b) => s.push_str(&format!("({})/({})", to_text(a), to_text(b))),
            MNode::Pow(a) => s.push_str(&format!("^({})", to_text(a))),
            MNode::Sub(a) => s.push_str(&format!("_({})", to_text(a))),
            MNode::SubSup(a, b) => s.push_str(&format!("_({})^({})", to_text(a), to_text(b))),
            MNode::Sqrt(a) => s.push_str(&format!("√({})", to_text(a))),
            MNode::Root(n, a) => s.push_str(&format!("√[{}]({})", to_text(n), to_text(a))),
            MNode::Paren(l, r, a) => s.push_str(&format!("{}{}{}", nb(*l), to_text(a), nb(*r))),
            MNode::Binom(a, b) => s.push_str(&format!("({} über {})", to_text(a), to_text(b))),
            MNode::Mat { l, r, cols, cells, .. } => {
                let rows: Vec<String> = cells.chunks((*cols).max(1)).map(|r| r.iter().map(|c| to_text(c)).collect::<Vec<_>>().join(" ; ")).collect();
                s.push_str(&format!("{}{}{}", nb(*l), rows.join(" | "), nb(*r)));
            }
            MNode::Acc(_, a) | MNode::Text(a) => s.push_str(&to_text(a)),
            MNode::Over(a, b) => s.push_str(&format!("{}^({})", to_text(a), to_text(b))),
            MNode::Under(a, b) => s.push_str(&format!("{}_({})", to_text(a), to_text(b))),
            MNode::Arrow(c, a, _) => s.push_str(&format!(" {} {c} ", to_text(a))),
            MNode::Fun(f) => s.push_str(f),
        }
    }
    s
}

fn nb(c: char) -> String {
    if c == ' ' { String::new() } else { c.to_string() }
}

// ---------------------------------------------------------------- inserting

pub fn fix(root: &Row, cur: &mut Cursor) {
    match list_at(root, &cur.path) {
        Some(l) => {
            cur.pos = cur.pos.min(l.len());
            cur.anchor = cur.anchor.map(|a| a.min(l.len()));
        }
        None => *cur = Cursor::end(root),
    }
}

fn put(root: &mut Row, cur: &mut Cursor, n: MNode) {
    fix(root, cur);
    cut_sel(root, cur);
    if let Some(l) = list_mut(root, &cur.path) {
        l.insert(cur.pos, n);
        cur.pos += 1;
    }
}

pub fn selected(root: &Row, cur: &Cursor) -> Row {
    match (list_at(root, &cur.path), cur.sel()) {
        (Some(l), Some((a, b))) => l[a.min(l.len())..b.min(l.len())].to_vec(),
        _ => vec![],
    }
}

/// Removes the selection and returns it.
pub fn cut_sel(root: &mut Row, cur: &mut Cursor) -> Row {
    let sel = cur.sel();
    cur.anchor = None;
    if let (Some((a, b)), Some(l)) = (sel, list_mut(root, &cur.path)) {
        let (a, b) = (a.min(l.len()), b.min(l.len()));
        cur.pos = a;
        return l.drain(a..b).collect();
    }
    vec![]
}

/// Inserts nodes. A selection moves into their first empty slot; the cursor goes to the next one.
pub fn insert_row(root: &mut Row, cur: &mut Cursor, mut nodes: Row) {
    fix(root, cur);
    let held = cut_sel(root, cur);
    if !held.is_empty() {
        if let Some(p) = first_empty(&nodes) {
            if let Some(l) = list_mut(&mut nodes, &p) {
                *l = held;
            }
        } else {
            nodes.splice(0..0, held);
        }
    }
    let target = first_empty(&nodes);
    let n = nodes.len();
    if let Some(l) = list_mut(root, &cur.path) {
        l.splice(cur.pos..cur.pos, nodes);
    }
    match target {
        Some(mut p) => {
            p[0].0 += cur.pos;
            cur.path.extend(p);
            cur.pos = 0;
        }
        None => cur.pos += n,
    }
}

pub fn insert_tex(root: &mut Row, cur: &mut Cursor, tex: &str) {
    insert_row(root, cur, mathtex::parse(tex));
}

fn first_empty(l: &Row) -> Option<Vec<(usize, usize)>> {
    for (i, n) in l.iter().enumerate() {
        for s in 0..n.nslots() {
            let slot = n.slot(s)?;
            if slot.is_empty() {
                return Some(vec![(i, s)]);
            }
            if let Some(mut p) = first_empty(slot) {
                p.insert(0, (i, s));
                return Some(p);
            }
        }
    }
    None
}

fn prev_char(root: &Row, cur: &Cursor) -> Option<char> {
    match list_at(root, &cur.path)?.get(cur.pos.checked_sub(1)?)? {
        MNode::Ch(c) => Some(*c),
        _ => None,
    }
}

fn replace_prev(root: &mut Row, cur: &Cursor, c: char) {
    if let Some(l) = list_mut(root, &cur.path) {
        if cur.pos > 0 {
            l[cur.pos - 1] = MNode::Ch(c);
        }
    }
}

fn ch_at(l: &Row, i: usize) -> Option<char> {
    match l.get(i) {
        Some(MNode::Ch(c)) => Some(*c),
        _ => None,
    }
}

fn is_atom(l: &Row, i: usize) -> bool {
    match ch_at(l, i) {
        Some(',') => i > 0 && ch_at(l, i - 1).is_some_and(|c| c.is_ascii_digit()) && ch_at(l, i + 1).is_some_and(|c| c.is_ascii_digit()),
        Some(c) => c.is_alphanumeric() || matches!(c, '.' | '′' | '!' | '∞' | '∂' | '°' | '%'),
        None => false,
    }
}

/// `/`: the selection or the thing just typed becomes the numerator.
fn fraction(root: &mut Row, cur: &mut Cursor) {
    fix(root, cur);
    let held = cut_sel(root, cur);
    let Some(l) = list_mut(root, &cur.path) else { return };
    let end = cur.pos;
    let mut start = end;
    let num = if !held.is_empty() {
        held
    } else if end > 0 && matches!(&l[end - 1], MNode::Paren('(', ')', _)) && !(end > 1 && matches!(&l[end - 2], MNode::Fun(_))) {
        start = end - 1;
        match l.remove(start) {
            MNode::Paren(_, _, body) => body,
            n => vec![n],
        }
    } else {
        while start > 0 {
            match &l[start - 1] {
                MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..) => start -= 1,
                MNode::Ch(_) => {
                    while start > 0 && is_atom(l, start - 1) {
                        start -= 1;
                    }
                    break;
                }
                MNode::Arrow(..) | MNode::Text(_) => break,
                MNode::Paren(..) => {
                    start -= 1;
                    if start > 0 && matches!(&l[start - 1], MNode::Fun(_)) {
                        start -= 1;
                    }
                    break;
                }
                _ => {
                    start -= 1;
                    break;
                }
            }
        }
        l.drain(start..end).collect()
    };
    let slot = if num.is_empty() { 0 } else { 1 };
    l.insert(start, MNode::Frac(num, vec![]));
    cur.path.push((start, slot));
    if slot == 1 {
        cur.auto.push(cur.path.len());
    }
    cur.pos = 0;
}

/// `^` and `_`: a script; next to the other kind both share one node.
fn script(root: &mut Row, cur: &mut Cursor, sup: bool) {
    fix(root, cur);
    if let Some((_, b)) = cur.sel() {
        cur.pos = b;
    }
    cur.anchor = None;
    let Some(l) = list_mut(root, &cur.path) else { return };
    let mut slot = 0;
    let at = cur.pos;
    let merged = match at.checked_sub(1).map(|i| &l[i]) {
        Some(MNode::Sub(a)) if sup => {
            slot = 1;
            Some(MNode::SubSup(a.clone(), vec![]))
        }
        Some(MNode::Pow(a)) if !sup => Some(MNode::SubSup(vec![], a.clone())),
        _ => None,
    };
    let idx = match merged {
        Some(n) => {
            l[at - 1] = n;
            at - 1
        }
        None => {
            l.insert(at, if sup { MNode::Pow(vec![]) } else { MNode::Sub(vec![]) });
            at
        }
    };
    cur.path.push((idx, slot));
    cur.auto.push(cur.path.len());
    cur.pos = 0;
}

fn closing(c: char) -> char {
    match c {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '⟨' => '⟩',
        '⌊' => '⌋',
        '⌈' => '⌉',
        c => c,
    }
}

/// A closing bracket joins with its opening one to a pair that grows with its content.
fn close_paren(root: &mut Row, cur: &mut Cursor, c: char) -> bool {
    let Some(l) = list_mut(root, &cur.path) else { return false };
    let bar = matches!(c, '|' | '‖');
    for i in (0..cur.pos).rev() {
        if let Some(o) = ch_at(l, i) {
            let hit = if bar { o == c && i + 1 < cur.pos } else { matches!(o, '(' | '[' | '{' | '⟨' | '⌊' | '⌈') };
            if hit {
                let body: Row = l.drain(i + 1..cur.pos).collect();
                l[i] = MNode::Paren(o, c, body);
                cur.pos = i + 1;
                return true;
            }
        }
    }
    false
}

/// The `\name` being typed before the cursor (without the backslash).
pub fn pending_command(root: &Row, cur: &Cursor) -> Option<String> {
    let l = list_at(root, &cur.path)?;
    let mut s = cur.pos.min(l.len());
    while s > 0 && ch_at(l, s - 1).is_some_and(|c| c.is_ascii_alphabetic()) {
        s -= 1;
    }
    (s > 0 && ch_at(l, s - 1) == Some('\\')).then(|| l[s..cur.pos].iter().filter_map(|n| if let MNode::Ch(c) = n { Some(*c) } else { None }).collect())
}

/// Replaces the pending `\name` by what it stands for.
pub fn accept_command(root: &mut Row, cur: &mut Cursor, name: &str) -> bool {
    let Some(typed) = pending_command(root, cur) else { return false };
    let Some(tex) = mathtex::command_tex(name) else { return false };
    let n = typed.chars().count() + 1;
    if let Some(l) = list_mut(root, &cur.path) {
        l.drain(cur.pos - n..cur.pos);
        cur.pos -= n;
    }
    insert_tex(root, cur, &tex);
    true
}

/// Letters before the cursor that spell a function name become that function.
fn function_word(root: &mut Row, cur: &mut Cursor) -> bool {
    let Some(l) = list_mut(root, &cur.path) else { return false };
    let mut s = cur.pos;
    while s > 0 && ch_at(l, s - 1).is_some_and(|c| c.is_ascii_alphabetic()) {
        s -= 1;
    }
    for a in s..cur.pos {
        let w: String = (a..cur.pos).filter_map(|i| ch_at(l, i)).collect();
        if w.len() >= 2 && w != "inf" && w != "sup" && mathtex::FUNCTIONS.contains(&w.as_str()) {
            l.drain(a..cur.pos);
            l.insert(a, MNode::Fun(w));
            cur.pos = a + 1;
            return true;
        }
    }
    false
}

/// Whole words that turn into symbols after a space even without a backslash.
fn plain_word(root: &mut Row, cur: &mut Cursor) -> bool {
    const WORDS: [&str; 28] = [
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "kappa", "lambda", "mu", "nu", "xi", "pi", "rho", "sigma", "tau", "phi",
        "chi", "psi", "omega", "Delta", "Omega", "sum", "int", "prod", "infty", "times",
    ];
    let Some(l) = list_mut(root, &cur.path) else { return false };
    let mut s = cur.pos;
    while s > 0 && ch_at(l, s - 1).is_some_and(|c| c.is_ascii_alphabetic()) {
        s -= 1;
    }
    let w: String = (s..cur.pos).filter_map(|i| ch_at(l, i)).collect();
    let name = match w.as_str() {
        "sqrt" => "sqrt",
        "inf" => "infty",
        w => match WORDS.iter().find(|k| **k == w) {
            Some(k) => k,
            None => return false,
        },
    };
    let tex = mathtex::command_tex(name).unwrap_or_default();
    l.drain(s..cur.pos);
    cur.pos = s;
    insert_tex(root, cur, &tex);
    true
}

fn in_text(root: &Row, cur: &Cursor) -> bool {
    (0..cur.path.len()).any(|k| matches!(list_at(root, &cur.path[..k]).and_then(|l| l.get(cur.path[k].0)), Some(MNode::Text(_))))
}

/// Steps out of a field that typing opened; brackets that only grouped its content go.
fn leave_auto(root: &mut Row, cur: &mut Cursor) {
    if let Some(l) = list_mut(root, &cur.path) {
        if let [MNode::Paren('(', ')', body)] = l.as_mut_slice() {
            let body = std::mem::take(body);
            *l = body;
        }
    }
    cur.auto.pop();
    if let Some((i, _)) = cur.path.pop() {
        cur.pos = i + 1;
    }
}

/// As in OneNote, `x^2+1` and `a/b=c` need no key to get out of the exponent or the denominator.
fn leave_by_operator(root: &mut Row, cur: &mut Cursor, c: char) {
    let open = |l: &Row| l.iter().any(|n| matches!(n, MNode::Ch('(' | '[' | '{' | '⟨' | '⌊' | '⌈')));
    let closer = matches!(c, ')' | ']' | '}');
    let start = (root.clone(), cur.clone());
    while cur.sel().is_none() && (closer || cur.auto.last() == Some(&cur.path.len())) {
        let Some(&(i, s)) = cur.path.last() else { return };
        let Some(l) = list_at(root, &cur.path) else { return };
        let dangling = matches!(l.last(), None | Some(MNode::Ch('+' | '−' | '±' | '∓' | '·' | '×' | '=' | '<' | '>' | '≤' | '≥' | '→' | '\\')));
        if cur.pos != l.len() || dangling || open(l) {
            break;
        }
        let Some(outer) = list_at(root, &cur.path[..cur.path.len() - 1]) else { return };
        let (sub, pow) = match &outer[i] {
            MNode::Sub(_) => (true, false),
            MNode::Pow(_) => (false, true),
            MNode::SubSup(..) => (s == 0, s == 1),
            _ => (false, false),
        };
        // `i=1` under a sum belongs together.
        let limit = sub
            && match i.checked_sub(1).map(|k| &outer[k]) {
                Some(MNode::Ch(o)) => "∑∏∐∫∬∭∮⋃⋂⋁⋀⨁⨂".contains(*o),
                Some(MNode::Fun(f)) => mathtex::LIMIT_FUNCTIONS.contains(&f.as_str()),
                _ => false,
            };
        let go = match c {
            '^' => sub,
            '_' => pow,
            '+' | '-' | '*' | '/' | '=' | '<' | '>' | '±' | '·' | '×' | '÷' | '≤' | '≥' | '≠' | '≈' | '→' | '⇒' => !limit,
            _ => closer,
        };
        if !go {
            break;
        }
        if cur.auto.last() == Some(&cur.path.len()) {
            leave_auto(root, cur);
        } else {
            cur.path.pop();
            cur.pos = i + 1;
        }
    }
    if closer && !list_at(root, &cur.path).is_some_and(open) {
        (*root, *cur) = start;
    }
}

pub fn type_char(root: &mut Row, cur: &mut Cursor, c: char) {
    fix(root, cur);
    let depth = cur.path.len();
    cur.auto.retain(|d| *d <= depth);
    if c.is_control() {
        return;
    }
    if in_text(root, cur) {
        put(root, cur, MNode::Ch(c));
        return;
    }
    if !c.is_ascii_alphabetic() && cur.sel().is_none() {
        if let Some(name) = pending_command(root, cur) {
            if !name.is_empty() && accept_command(root, cur, &name) {
                if c != ' ' {
                    type_char(root, cur, c);
                }
                return;
            }
            if name.is_empty() && matches!(c, '{' | '}' | '\\') {
                replace_prev(root, cur, c);
                return;
            }
        } else if (c != '.' && c != ',') && function_word(root, cur) {
            if c != ' ' {
                type_char(root, cur, c);
            }
            return;
        }
    }
    leave_by_operator(root, cur, c);
    let prev = if cur.sel().is_none() { prev_char(root, cur) } else { None };
    // Pairs typed one after the other become one sign.
    let joined = match (prev, c) {
        (Some('+'), '-') => Some('±'),
        (Some('−'), '+') => Some('∓'),
        (Some('<'), '=') => Some('≤'),
        (Some('>'), '=') => Some('≥'),
        (Some('!'), '=') => Some('≠'),
        (Some('~'), '=') => Some('≈'),
        (Some('='), '=') => Some('≡'),
        (Some('<'), '<') => Some('≪'),
        (Some('>'), '>') => Some('≫'),
        (Some('−'), '>') => Some('→'),
        (Some('='), '>') => Some('⇒'),
        (Some('≤'), '>') => Some('⇔'),
        _ => None,
    };
    if let Some(j) = joined {
        replace_prev(root, cur, j);
        return;
    }
    match c {
        '/' => fraction(root, cur),
        '^' => script(root, cur, true),
        '_' => script(root, cur, false),
        '*' => put(root, cur, MNode::Ch('·')),
        '-' => put(root, cur, MNode::Ch('−')),
        '\'' | '’' => put(root, cur, MNode::Ch('′')),
        '(' | '[' | '{' if cur.sel().is_some() => {
            let body = cut_sel(root, cur);
            put(root, cur, MNode::Paren(c, closing(c), body));
        }
        ')' | ']' | '}' | '⟩' | '⌋' | '⌉' | '|' | '‖' if close_paren(root, cur, c) => {}
        '.' if prev == Some('.') && cur.pos >= 2 && list_at(root, &cur.path).and_then(|l| ch_at(l, cur.pos - 2)) == Some('.') => {
            if let Some(l) = list_mut(root, &cur.path) {
                l.drain(cur.pos - 2..cur.pos);
                cur.pos -= 2;
            }
            put(root, cur, MNode::Ch('…'));
        }
        ' ' => {
            if plain_word(root, cur) {
                return;
            }
            let filled = list_at(root, &cur.path).map(|l| !l.is_empty()).unwrap_or(false);
            if cur.path.is_empty() {
                put(root, cur, MNode::Ch(' '));
            } else if filled && cur.auto.last() == Some(&cur.path.len()) {
                leave_auto(root, cur);
            } else if filled {
                leave_slot(root, cur);
            }
        }
        c => put(root, cur, MNode::Ch(c)),
    }
}

// ---------------------------------------------------------------- moving and deleting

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
    BackTab,
}

fn move_right(root: &Row, cur: &mut Cursor) {
    let Some(l) = list_at(root, &cur.path) else { return };
    if cur.pos < l.len() {
        if l[cur.pos].nslots() > 0 {
            cur.path.push((cur.pos, 0));
            cur.pos = 0;
        } else {
            cur.pos += 1;
        }
    } else {
        leave_slot(root, cur);
    }
}

fn move_left(root: &Row, cur: &mut Cursor) {
    let Some(l) = list_at(root, &cur.path) else { return };
    if cur.pos > 0 {
        let n = &l[cur.pos - 1];
        if n.nslots() > 0 {
            let s = n.nslots() - 1;
            cur.path.push((cur.pos - 1, s));
            cur.pos = n.slot(s).map(|x| x.len()).unwrap_or(0);
        } else {
            cur.pos -= 1;
        }
    } else if let Some((i, s)) = cur.path.pop() {
        if s > 0 {
            cur.path.push((i, s - 1));
            cur.pos = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0);
        } else {
            cur.pos = i;
        }
    }
}

fn leave_slot(root: &Row, cur: &mut Cursor) {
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

/// Every position in reading order.
fn positions(l: &Row, path: &mut Vec<(usize, usize)>, out: &mut Vec<Cursor>) {
    for i in 0..=l.len() {
        out.push(Cursor::at(path.clone(), i));
        if let Some(n) = l.get(i) {
            for s in 0..n.nslots() {
                path.push((i, s));
                if let Some(x) = n.slot(s) {
                    positions(x, path, out);
                }
                path.pop();
            }
        }
    }
}

/// Jumps to the next (or previous) empty field; false if there is none.
fn jump_empty(root: &Row, cur: &mut Cursor, fwd: bool) -> bool {
    let mut all = vec![];
    positions(root, &mut vec![], &mut all);
    let here = all.iter().position(|c| c.path == cur.path && c.pos == cur.pos).unwrap_or(0);
    let empty = |c: &&Cursor| !c.path.is_empty() && list_at(root, &c.path).map(|l| l.is_empty()).unwrap_or(false);
    let hit = if fwd { all[here + 1..].iter().find(empty) } else { all[..here].iter().rev().find(empty) };
    if let Some(c) = hit {
        *cur = c.clone();
        return true;
    }
    false
}

/// What lies above or below: the innermost structure with a vertical neighbour decides.
fn vertical(root: &Row, cur: &mut Cursor, up: bool) -> bool {
    for k in (0..cur.path.len()).rev() {
        let (i, s) = cur.path[k];
        let Some(n) = list_at(root, &cur.path[..k]).and_then(|l| l.get(i)) else { return false };
        let to = match n {
            MNode::Frac(..) | MNode::Binom(..) | MNode::Arrow(..) | MNode::Under(..) => if up { (s == 1).then_some(0) } else { (s == 0).then_some(1) },
            MNode::SubSup(..) | MNode::Over(..) => if up { (s == 0).then_some(1) } else { (s == 1).then_some(0) },
            MNode::Mat { cols, cells, .. } => if up { s.checked_sub(*cols) } else { Some(s + cols).filter(|x| *x < cells.len()) },
            MNode::Pow(_) if !up => None,
            MNode::Sub(_) if up => None,
            _ => continue,
        };
        match to {
            Some(t) => {
                cur.path.truncate(k);
                cur.path.push((i, t));
                cur.pos = cur.pos.min(list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0));
                return true;
            }
            None if matches!(n, MNode::Pow(_) | MNode::Sub(_)) => {
                cur.path.truncate(k);
                cur.pos = i + 1;
                return true;
            }
            None => {}
        }
    }
    false
}

fn splice_node(root: &mut Row, path: &[(usize, usize)], i: usize, with: Row) {
    if let Some(l) = list_mut(root, path) {
        if i < l.len() {
            l.splice(i..i + 1, with);
        }
    }
}

fn backspace(root: &mut Row, cur: &mut Cursor) {
    fix(root, cur);
    if cur.sel().is_some() {
        cut_sel(root, cur);
        return;
    }
    cur.anchor = None;
    if cur.pos > 0 {
        let i = cur.pos - 1;
        let Some(l) = list_mut(root, &cur.path) else { return };
        match &l[i] {
            // The closing bracket goes first, the content stays.
            MNode::Paren(o, _, body) => {
                let mut with = body.clone();
                if *o != ' ' {
                    with.insert(0, MNode::Ch(*o));
                }
                cur.pos = i + with.len();
                l.splice(i..i + 1, with);
            }
            n if n.all_empty() => {
                l.remove(i);
                cur.pos = i;
            }
            _ => move_left(root, cur),
        }
        return;
    }
    let Some(&(i, s)) = cur.path.last() else { return };
    let outer = cur.path[..cur.path.len() - 1].to_vec();
    let Some(n) = list_at(root, &outer).and_then(|l| l.get(i)).cloned() else { return };
    // `with` replaces the node, the cursor lands `off` nodes after its start.
    let (with, off): (Row, usize) = match n {
        ref n if n.all_empty() => (vec![], 0),
        MNode::Frac(a, b) | MNode::Over(a, b) | MNode::Under(a, b) if s == 1 && b.is_empty() => {
            let k = a.len();
            (a, k)
        }
        MNode::SubSup(a, b) if s == 1 && b.is_empty() => (vec![MNode::Sub(a)], 1),
        MNode::SubSup(a, b) if s == 0 && a.is_empty() => (vec![MNode::Pow(b)], 0),
        MNode::Root(a, b) if s == 0 && a.is_empty() => (vec![MNode::Sqrt(b)], 0),
        MNode::Paren(_, _, a) | MNode::Sqrt(a) | MNode::Acc(_, a) | MNode::Text(a) => (a, 0),
        MNode::Mat { l, r, cols, mut cells, align } if cells.len() > cols && s % cols == 0 && cells[s..(s + cols).min(cells.len())].iter().all(|c| c.is_empty()) => {
            cells.drain(s..s + cols);
            splice_node(root, &outer, i, vec![MNode::Mat { l, r, cols, cells, align }]);
            let to = s.saturating_sub(1);
            cur.path = outer;
            cur.path.push((i, to));
            cur.pos = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0);
            return;
        }
        _ => {
            move_left(root, cur);
            return;
        }
    };
    splice_node(root, &outer, i, with);
    cur.path = outer;
    cur.pos = i + off;
}

pub fn key(root: &mut Row, cur: &mut Cursor, k: MKey) {
    fix(root, cur);
    let sel = cur.sel();
    if k != MKey::Backspace && k != MKey::Delete {
        cur.auto.clear();
        cur.anchor = None;
    }
    match k {
        // Left/right first collapse a selection to its edge, as in any Mac text field.
        MKey::Left if sel.is_some() => cur.pos = sel.map(|s| s.0).unwrap_or(0),
        MKey::Right if sel.is_some() => cur.pos = sel.map(|s| s.1).unwrap_or(0),
        MKey::Left => move_left(root, cur),
        MKey::Right => move_right(root, cur),
        MKey::Tab => {
            if !jump_empty(root, cur, true) {
                leave_slot(root, cur);
            }
        }
        MKey::BackTab => {
            if !jump_empty(root, cur, false) {
                move_left(root, cur);
            }
        }
        MKey::Backspace => backspace(root, cur),
        MKey::Delete => {
            if sel.is_some() {
                cut_sel(root, cur);
            } else if let Some(l) = list_mut(root, &cur.path) {
                match l.get(cur.pos).map(|n| n.all_empty()) {
                    Some(true) => {
                        l.remove(cur.pos);
                    }
                    Some(false) => move_right(root, cur),
                    None => {}
                }
            }
        }
        MKey::Home => cur.pos = 0,
        MKey::End => cur.pos = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0),
        MKey::Up | MKey::Down => {
            vertical(root, cur, k == MKey::Up);
        }
    }
}

/// Shift + arrow: grows the selection; at the edge of a slot it takes the whole structure.
pub fn extend(root: &Row, cur: &mut Cursor, k: MKey) {
    fix(root, cur);
    let len = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0);
    let a = cur.anchor.unwrap_or(cur.pos);
    cur.anchor = Some(a);
    match k {
        MKey::Left if cur.pos > 0 => cur.pos -= 1,
        MKey::Right if cur.pos < len => cur.pos += 1,
        MKey::Home => cur.pos = 0,
        MKey::End => cur.pos = len,
        MKey::Left | MKey::Up => {
            if let Some((i, _)) = cur.path.pop() {
                cur.anchor = Some(i + 1);
                cur.pos = i;
            }
        }
        MKey::Right | MKey::Down => {
            if let Some((i, _)) = cur.path.pop() {
                cur.anchor = Some(i);
                cur.pos = i + 1;
            }
        }
        _ => {}
    }
}

/// ⌘A: first the field, then the structure around it, up to the whole formula.
pub fn select_all(root: &Row, cur: &mut Cursor) {
    fix(root, cur);
    let len = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0);
    if (cur.sel() == Some((0, len)) || len == 0) && !cur.path.is_empty() {
        cur.path.pop();
        cur.anchor = None;
        select_all(root, cur);
        return;
    }
    cur.anchor = Some(0);
    cur.pos = len;
}

/// The selection from dragging between two positions, lifted to the row they share.
pub fn select_between(a: &Cursor, b: &Cursor) -> Cursor {
    let k = a.path.iter().zip(&b.path).take_while(|(x, y)| x == y).count();
    if a.path.len() == k && b.path.len() == k {
        return Cursor { path: a.path.clone(), pos: b.pos, anchor: Some(a.pos), auto: vec![] };
    }
    let span = |c: &Cursor| if c.path.len() > k { (c.path[k].0, c.path[k].0 + 1) } else { (c.pos, c.pos) };
    let ((a0, a1), (b0, b1)) = (span(a), span(b));
    let path = a.path[..k].to_vec();
    if b0 < a0 {
        Cursor { path, anchor: Some(a1.max(b1)), pos: b0, auto: vec![] }
    } else {
        Cursor { path, anchor: Some(a0.min(b0)), pos: b1.max(a1), auto: vec![] }
    }
}

// ---------------------------------------------------------------- matrices and lines

/// The innermost matrix around the cursor: path to its row, index, slot.
pub fn matrix_at(root: &Row, cur: &Cursor) -> Option<usize> {
    (0..cur.path.len()).rev().find(|&k| matches!(list_at(root, &cur.path[..k]).and_then(|l| l.get(cur.path[k].0)), Some(MNode::Mat { .. })))
}

pub fn matrix_op(root: &mut Row, cur: &mut Cursor, op: &str) {
    let Some(k) = matrix_at(root, cur) else { return };
    let (i, s) = cur.path[k];
    let Some(MNode::Mat { cols, cells, .. }) = list_mut(root, &cur.path[..k]).and_then(|l| l.get_mut(i)) else { return };
    let (r, c, rows) = (s / *cols, s % *cols, cells.len() / *cols);
    let to = match op {
        "row_above" | "row_below" => {
            let at = if op == "row_above" { r } else { r + 1 };
            cells.splice(at * *cols..at * *cols, vec![vec![]; *cols]);
            (at, 0)
        }
        "col_left" | "col_right" => {
            let at = if op == "col_left" { c } else { c + 1 };
            for y in (0..rows).rev() {
                cells.insert(y * *cols + at, vec![]);
            }
            *cols += 1;
            (r, at)
        }
        "del_row" if rows > 1 => {
            cells.drain(r * *cols..(r + 1) * *cols);
            (r.min(rows - 2), c)
        }
        "del_col" if *cols > 1 => {
            for y in (0..rows).rev() {
                cells.remove(y * *cols + c);
            }
            *cols -= 1;
            (r, c.min(*cols - 1))
        }
        _ => return,
    };
    let slot = to.0 * *cols + to.1;
    cur.path.truncate(k);
    cur.path.push((i, slot));
    cur.pos = 0;
    cur.anchor = None;
}

/// ⇧↩: a new line. Inside a matrix a new row, otherwise the formula becomes aligned equations.
pub fn new_line(root: &mut Row, cur: &mut Cursor) {
    if matrix_at(root, cur).is_some() {
        matrix_op(root, cur, "row_below");
        return;
    }
    let mut left = std::mem::take(root);
    let at = left.iter().position(|n| matches!(n, MNode::Ch('=' | '≤' | '≥' | '<' | '>' | '≈' | '→' | '⇒' | '⇔' | '≡'))).unwrap_or(left.len());
    let right = left.split_off(at);
    root.push(MNode::Mat { l: ' ', r: ' ', cols: 2, cells: vec![left, right, vec![], vec![]], align: MatAlign::Eq });
    *cur = Cursor::at(vec![(0, 2)], 0);
}

/// Simulates typing; `→` is the right arrow key.
pub fn type_str(s: &str) -> Row {
    let (mut root, mut cur) = (vec![], Cursor::default());
    for c in s.chars() {
        if c == '→' {
            key(&mut root, &mut cur, MKey::Right);
        } else {
            type_char(&mut root, &mut cur, c);
        }
    }
    root
}

// ---------------------------------------------------------------- calculating

struct Calc<'a> {
    l: &'a [MNode],
    i: usize,
    depth: usize,
}

/// The value of a formula without variables, e.g. `√(16)+1/2`.
pub fn eval(row: &[MNode]) -> Option<f64> {
    eval_in(row, 0)
}

fn eval_in(row: &[MNode], depth: usize) -> Option<f64> {
    if depth > 40 {
        return None;
    }
    let mut c = Calc { l: row, i: 0, depth };
    let v = c.sum()?;
    c.skip();
    (c.i == row.len() && v.is_finite()).then_some(v)
}

impl Calc<'_> {
    fn skip(&mut self) {
        while matches!(self.l.get(self.i), Some(MNode::Ch(' '))) {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.skip();
        match self.l.get(self.i) {
            Some(MNode::Ch(c)) => Some(*c),
            _ => None,
        }
    }
    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.i += 1;
                    v += self.product()?;
                }
                Some('−' | '-') => {
                    self.i += 1;
                    v -= self.product()?;
                }
                _ => return Some(v),
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.signed()?;
        loop {
            match self.peek() {
                Some('·' | '×' | '*' | '⋅') => {
                    self.i += 1;
                    v *= self.signed()?;
                }
                Some('/' | '÷' | ':') => {
                    self.i += 1;
                    v /= self.signed()?;
                }
                Some('+' | '−' | '-' | ')' | '=') => return Some(v),
                _ if self.i >= self.l.len() => return Some(v),
                _ => v *= self.power()?,
            }
        }
    }
    fn signed(&mut self) -> Option<f64> {
        match self.peek() {
            Some('−' | '-') => {
                self.i += 1;
                Some(-self.signed()?)
            }
            Some('+') => {
                self.i += 1;
                self.signed()
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> Option<f64> {
        let mut v = self.atom()?;
        loop {
            match self.l.get(self.i) {
                Some(MNode::Pow(e)) => {
                    v = v.powf(eval_in(e, self.depth + 1)?);
                    self.i += 1;
                }
                Some(MNode::Ch('^')) => {
                    self.i += 1;
                    return Some(v.powf(self.signed()?));
                }
                Some(MNode::Ch('!')) => {
                    if v < 0.0 || v.fract() != 0.0 || v > 170.0 {
                        return None;
                    }
                    v = (1..=v as u32).map(f64::from).product();
                    self.i += 1;
                }
                Some(MNode::Ch('°')) => {
                    v = v.to_radians();
                    self.i += 1;
                }
                Some(MNode::Ch('%')) => {
                    v /= 100.0;
                    self.i += 1;
                }
                _ => return Some(v),
            }
        }
    }
    fn atom(&mut self) -> Option<f64> {
        self.skip();
        let d = self.depth + 1;
        let n = self.l.get(self.i)?;
        match n {
            MNode::Ch(c) if c.is_ascii_digit() => {
                let mut s = String::new();
                while let Some(MNode::Ch(c)) = self.l.get(self.i) {
                    let next_digit = matches!(self.l.get(self.i + 1), Some(MNode::Ch(x)) if x.is_ascii_digit());
                    match c {
                        c if c.is_ascii_digit() => s.push(*c),
                        ',' | '.' if next_digit => s.push('.'),
                        _ => break,
                    }
                    self.i += 1;
                }
                s.parse().ok()
            }
            MNode::Ch('(') => {
                self.i += 1;
                let v = self.sum()?;
                if self.peek() != Some(')') {
                    return None;
                }
                self.i += 1;
                Some(v)
            }
            MNode::Ch('√') => {
                self.i += 1;
                Some(self.power()?.sqrt())
            }
            MNode::Ch('π') => {
                self.i += 1;
                Some(std::f64::consts::PI)
            }
            MNode::Ch('e') => {
                self.i += 1;
                Some(std::f64::consts::E)
            }
            MNode::Frac(a, b) => {
                self.i += 1;
                Some(eval_in(a, d)? / eval_in(b, d)?)
            }
            MNode::Sqrt(a) => {
                self.i += 1;
                Some(eval_in(a, d)?.sqrt())
            }
            MNode::Root(k, a) => {
                self.i += 1;
                let (k, a) = (eval_in(k, d)?, eval_in(a, d)?);
                Some(if a < 0.0 && k % 2.0 == 1.0 { -(-a).powf(1.0 / k) } else { a.powf(1.0 / k) })
            }
            MNode::Binom(a, b) => {
                self.i += 1;
                let (n, k) = (eval_in(a, d)?, eval_in(b, d)?);
                if n.fract() != 0.0 || k.fract() != 0.0 || k < 0.0 || n < k || n > 1000.0 {
                    return None;
                }
                Some((1..=k as u32).fold(1.0, |v, i| v * (n - k + i as f64) / i as f64).round())
            }
            MNode::Paren(l, r, a) => {
                self.i += 1;
                let v = eval_in(a, d)?;
                match (l, r) {
                    ('|', '|') => Some(v.abs()),
                    ('⌊', '⌋') => Some(v.floor()),
                    ('⌈', '⌉') => Some(v.ceil()),
                    _ => Some(v),
                }
            }
            MNode::Fun(f) => {
                self.i += 1;
                let mut exp = None;
                let mut base = None;
                match self.l.get(self.i) {
                    Some(MNode::Pow(e)) => exp = Some(eval_in(e, d)?),
                    Some(MNode::Sub(b)) => base = Some(eval_in(b, d)?),
                    _ => {}
                }
                if exp.is_some() || base.is_some() {
                    self.i += 1;
                }
                let x = self.power()?;
                let v = match f.as_str() {
                    "sin" => x.sin(),
                    "cos" => x.cos(),
                    "tan" => x.tan(),
                    "cot" => 1.0 / x.tan(),
                    "arcsin" => x.asin(),
                    "arccos" => x.acos(),
                    "arctan" => x.atan(),
                    "sinh" => x.sinh(),
                    "cosh" => x.cosh(),
                    "tanh" => x.tanh(),
                    "exp" => x.exp(),
                    "ln" => x.ln(),
                    "lg" => x.log10(),
                    "log" => x.log(base.unwrap_or(10.0)),
                    _ => return None,
                };
                Some(exp.map(|e| v.powf(e)).unwrap_or(v))
            }
            _ => None,
        }
    }
}

/// A result with a decimal comma, at most ten significant digits.
pub fn format_number(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let mag = v.abs().log10().floor() as i32;
    if !(-6..15).contains(&mag) {
        let m = v / 10f64.powi(mag);
        let m = format!("{m:.6}");
        return format!("{}·10^{}", m.trim_end_matches('0').trim_end_matches('.').replace('.', ","), mag);
    }
    let s = format!("{:.*}", (9 - mag).clamp(0, 12) as usize, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    if s == "-0" { "0".into() } else { s.replace('.', ",") }
}

/// The result to offer after a trailing `=`.
pub fn pending_result(root: &Row) -> Option<String> {
    let (last, rest) = root.split_last()?;
    if *last != MNode::Ch('=') || rest.iter().all(|n| matches!(n, MNode::Ch(c) if c.is_ascii_digit() || *c == ',')) {
        return None;
    }
    let from = rest.iter().rposition(|n| *n == MNode::Ch('=')).map(|i| i + 1).unwrap_or(0);
    eval(&rest[from..]).map(format_number)
}

/// Calculator in running text: `12*3=` ends a calculation; returns its result.
pub fn eval_text_tail(text: &str) -> Option<String> {
    let t = text.strip_suffix('=')?;
    let chars: Vec<char> = t.chars().collect();
    let mut starts = vec![0];
    starts.extend((1..chars.len()).filter(|&i| chars[i - 1].is_whitespace()));
    for s in starts {
        let part = &chars[s..];
        if !part.iter().any(|c| c.is_ascii_digit() || *c == 'π') || !part.iter().any(|c| "+-*/·×÷^()−√!%".contains(*c)) {
            continue;
        }
        let (mut row, mut i) = (Row::new(), 0);
        while i < part.len() {
            let w: String = part[i..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
            if w.len() >= 2 {
                i += w.len();
                row.push(if w == "pi" { MNode::Ch('π') } else if w == "sqrt" { MNode::Ch('√') } else { MNode::Fun(w) });
            } else {
                row.push(MNode::Ch(part[i]));
                i += 1;
            }
        }
        if let Some(v) = eval(&row) {
            return Some(format_number(v));
        }
    }
    None
}

/// With the cursor behind a final `=`, appends the calculated value.
pub fn take_result(root: &mut Row, cur: &mut Cursor) -> bool {
    if !cur.path.is_empty() || cur.pos != root.len() {
        return false;
    }
    let Some(r) = pending_result(root) else { return false };
    if let Some((m, e)) = r.split_once("·10^") {
        root.extend(m.chars().map(|c| MNode::Ch(if c == '-' { '−' } else { c })));
        root.extend([MNode::Ch('·'), MNode::Ch('1'), MNode::Ch('0'), MNode::Pow(e.chars().map(|c| MNode::Ch(if c == '-' { '−' } else { c })).collect())]);
    } else {
        root.extend(r.chars().map(|c| MNode::Ch(if c == '-' { '−' } else { c })));
    }
    *cur = Cursor::end(root);
    true
}

/// Adds `=` if it is missing and then the value.
pub fn append_result(root: &mut Row, cur: &mut Cursor) -> bool {
    let added = !matches!(root.last(), Some(MNode::Ch('=')));
    if added {
        root.push(MNode::Ch('='));
    }
    *cur = Cursor::end(root);
    let ok = take_result(root, cur);
    if !ok && added {
        root.pop();
        *cur = Cursor::end(root);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str) -> (Row, Cursor) {
        let mut r = vec![];
        let mut c = Cursor::default();
        for ch in s.chars() {
            match ch {
                '→' => key(&mut r, &mut c, MKey::Right),
                '←' => key(&mut r, &mut c, MKey::Left),
                '⌫' => key(&mut r, &mut c, MKey::Backspace),
                '↓' => key(&mut r, &mut c, MKey::Down),
                '↑' => key(&mut r, &mut c, MKey::Up),
                '⇥' => key(&mut r, &mut c, MKey::Tab),
                '⇐' => extend(&r, &mut c, MKey::Left),
                '⏎' => new_line(&mut r, &mut c),
                _ => type_char(&mut r, &mut c, ch),
            }
        }
        (r, c)
    }
    fn t(s: &str) -> String {
        to_text(&run(s).0)
    }

    #[test]
    fn fraction_and_power() {
        assert_eq!(t("12/"), "(12)/()");
        assert_eq!(t("1/2→+x^2"), "(1)/(2)+x^(2)");
        assert_eq!(t("x^2→/"), "(x^(2))/()");
        assert_eq!(t("(a+b)/c"), "(a+b)/(c)");
        assert_eq!(t("a_1→+pi "), "a_(1)+π");
        assert_eq!(t("sqrt 2→"), "√(2)");
        assert_eq!(t("a<=b"), "a≤b");
        assert_eq!(t("3,5/2"), "(3,5)/(2)");
    }

    #[test]
    fn navigation_and_backspace() {
        assert_eq!(t("1/⌫"), "1");
        assert_eq!(t("1/2↑3"), "(13)/(2)");
        assert_eq!(t("1/2↑→x"), "(1)/(x2)");
        assert_eq!(t("x^⌫"), "x");
        assert_eq!(t("ab←←←c"), "cab");
        assert_eq!(t("(a+b)⌫c"), "(a+bc");
        assert_eq!(t("x_1→^2⌫⌫"), "x_(1)");
    }

    #[test]
    fn build_up() {
        assert_eq!(run("x_1→^2").0, vec![MNode::Ch('x'), MNode::SubSup(vec![MNode::Ch('1')], vec![MNode::Ch('2')])]);
        assert_eq!(t("\\alpha+"), "α+");
        assert_eq!(t("\\sum_i=1→^n→i"), "∑_(i=1)^(n)i");
        assert_eq!(run("2sin(x)").0[1], MNode::Fun("sin".into()));
        assert_eq!(t("1/2 +3"), "(1)/(2)+3");
        assert_eq!(t("\\frac a⇥b⇥+c"), "(a)/(b)+c");
        assert_eq!(t("a+b⇐⇐⇐/2"), "(a+b)/(2)");
        assert_eq!(t("x^2+1/2=3"), "x^(2)+(1)/(2)=3");
        assert_eq!(t("e^-x^2+1"), "e^(−x^(2))+1");
        assert_eq!(t("\\sum_i=1^n i"), "∑_(i=1)^(n)i");
        assert_eq!(t("x_1^2+(a/b)c"), "x_(1)^(2)+((a)/(b))c");
        assert_eq!(t("2^(n+1)-1"), "2^(n+1)−1");
        assert_eq!(run("2^(n+1)-1").0.len(), 4);
        assert_eq!(t("x=(-b+-\\sqrt b^2-4ac)/2a"), "x=(−b±√(b^(2)−4ac))/(2a)");
        assert_eq!(t("1/(1+x/2)+3"), "(1)/(1+(x)/(2))+3");
        assert_eq!(t("a=b⏎c"), "a ; =b | c ; ");
    }

    #[test]
    fn calculates() {
        let e = |s: &str| eval(&run(s).0).map(format_number);
        assert_eq!(e("1/2→+sqrt 16→").as_deref(), Some("4,5"));
        assert_eq!(e("2(3+4)^2").as_deref(), Some("98"));
        assert_eq!(e("5!").as_deref(), Some("120"));
        assert_eq!(e("x+1"), None);
        assert_eq!(e("-2^2").as_deref(), Some("-4"));
        assert_eq!(pending_result(&run("0,1+0,2=").0).as_deref(), Some("0,3"));
        assert_eq!(eval_text_tail("Summe: 12*3+1=").as_deref(), Some("37"));
        assert_eq!(eval_text_tail("a="), None);
        assert_eq!(eval_text_tail("Haus 5="), None);
    }

    #[test]
    fn old_files_load() {
        let old = r#"[{"Ch":"x"},{"Frac":[[{"Ch":"1"}],[{"Sqrt":[{"Ch":"2"}]}]]},{"Pow":[{"Ch":"2"}]},{"Sub":[]}]"#;
        let r: Row = serde_json::from_str(old).unwrap();
        assert_eq!(to_text(&r), "x(1)/(√(2))^(2)_()");
    }

    /// Random key presses must never panic or lose the cursor.
    #[test]
    fn survives_any_keys() {
        let keys: Vec<char> = "ab1+/^_()[]|= \\→←↑↓⌫⇥⇐⏎".chars().collect();
        let mut seed = 7u64;
        for _ in 0..400 {
            let s: String = (0..60)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    keys[(seed >> 33) as usize % keys.len()]
                })
                .collect();
            let (r, c) = run(&s);
            assert!(list_at(&r, &c.path).is_some_and(|l| c.pos <= l.len()), "{s}");
            let tex = mathtex::to_tex(&r);
            mathtex::parse(&tex);
        }
    }
}
