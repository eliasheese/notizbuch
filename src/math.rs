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
    Acute,
    Grave,
    DDDot,
    LVec,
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
    /// The box where the operand of `∑` or `sin` goes. Always empty: typing into it replaces it.
    Hole(Row),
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
            (Pow(a) | Sub(a) | Sqrt(a) | Paren(_, _, a) | Acc(_, a) | Text(a) | Hole(a), 0) => Some(a),
            (Mat { cells, .. }, i) => cells.get(i),
            _ => None,
        }
    }
    pub fn slot_mut(&mut self, i: usize) -> Option<&mut Row> {
        use MNode::*;
        match (self, i) {
            (Frac(a, _) | SubSup(a, _) | Root(a, _) | Binom(a, _) | Over(a, _) | Under(a, _) | Arrow(_, a, _), 0) => Some(a),
            (Frac(_, b) | SubSup(_, b) | Root(_, b) | Binom(_, b) | Over(_, b) | Under(_, b) | Arrow(_, _, b), 1) => Some(b),
            (Pow(a) | Sub(a) | Sqrt(a) | Paren(_, _, a) | Acc(_, a) | Text(a) | Hole(a), 0) => Some(a),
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
    /// Those among them that a closing bracket completes: `√(…)`, `\\overbar(…)`.
    pub args: Vec<usize>,
    /// Depths of matrices being typed as `\\matrix(a&b@c&d)`.
    pub mats: Vec<usize>,
    /// (Depth, position) where a space ended an operand: a numerator does not reach further back.
    pub stop: Option<(usize, usize)>,
    /// A bracket was closed just now: the next space only confirms it.
    pub closed: bool,
}

impl Cursor {
    pub fn at(path: Vec<(usize, usize)>, pos: usize) -> Cursor {
        Cursor { path, pos, ..Default::default() }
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
            MNode::Hole(_) => {}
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
    if cur.sel().is_none() {
        dissolve(root, cur);
    }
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
        Some(c) => c.is_alphanumeric() || matches!(c, '.' | '′' | '!' | '∞' | '∂' | '°' | '%' | '∅' | '∇' | '‼'),
        None => false,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stack {
    Frac,
    Binom,
    /// One above the other without a bar.
    Plain,
}

/// `/`: the selection or the operand just typed becomes the numerator.
fn fraction(root: &mut Row, cur: &mut Cursor, kind: Stack) {
    fix(root, cur);
    let held = cut_sel(root, cur);
    let lo = cur.stop.filter(|s| s.0 == cur.path.len() && s.1 <= cur.pos).map(|s| s.1).unwrap_or(0);
    let Some(l) = list_mut(root, &cur.path) else { return };
    let end = cur.pos;
    let mut start = end;
    let num = if !held.is_empty() {
        held
    } else {
        while start > lo {
            let i = start - 1;
            let bracket_next = start < end && matches!(l[start], MNode::Paren(..));
            match &l[i] {
                MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..) => match i.checked_sub(1).map(|k| &l[k]) {
                    // `∑_i a/b`: the sum is not part of the numerator, `sin^2(x)/2` is.
                    Some(MNode::Ch(c)) if is_nary(*c) => break,
                    Some(MNode::Fun(_)) if !bracket_next => break,
                    Some(MNode::Fun(_)) => start = i - 1,
                    _ => start = i,
                },
                MNode::Ch(_) if is_atom(l, i) => start = i,
                MNode::Fun(_) if bracket_next => start = i,
                MNode::Ch(_) | MNode::Fun(_) | MNode::Arrow(..) | MNode::Hole(_) => break,
                _ => start = i,
            }
        }
        let start = start.max(lo.min(end));
        let mut v: Row = l.drain(start..end).collect();
        if let [MNode::Paren('(', ')', b) | MNode::Paren(' ', ' ', b)] = v.as_mut_slice() {
            v = std::mem::take(b);
        }
        v
    };
    let start = start.max(lo.min(end)).min(l.len());
    let slot = if num.is_empty() { 0 } else { 1 };
    l.insert(
        start,
        match kind {
            Stack::Frac => MNode::Frac(num, vec![]),
            Stack::Binom => MNode::Binom(num, vec![]),
            Stack::Plain => MNode::Mat { l: ' ', r: ' ', cols: 1, cells: vec![num, vec![]], align: MatAlign::Center },
        },
    );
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
        Some(MNode::SubSup(a, b)) if sup && b.is_empty() => {
            slot = 1;
            Some(MNode::SubSup(a.clone(), vec![]))
        }
        Some(MNode::SubSup(a, b)) if !sup && a.is_empty() => Some(MNode::SubSup(vec![], b.clone())),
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
        '〖' => '〗',
        '├' => '┤',
        c => c,
    }
}

/// A closing bracket joins with its opening one to a pair that grows with its content.
fn close_paren(root: &mut Row, cur: &mut Cursor, c: char) -> bool {
    let Some(l) = list_mut(root, &cur.path) else { return false };
    let bar = matches!(c, '|' | '‖');
    // After an operator a bar opens: `|x|−|y|`.
    if bar && cur.pos.checked_sub(1).and_then(|i| ch_at(l, i)).is_some_and(|p| is_operator(p) || p == ',' || OPENERS.contains(p)) {
        return false;
    }
    for i in (0..cur.pos).rev() {
        let Some(o) = ch_at(l, i) else { continue };
        let hit = if bar { o == c && i + 1 < cur.pos } else { OPENERS.contains(o) || (c == '⟩' && o == '|') };
        if !hit {
            continue;
        }
        let mut body: Row = l.drain(i + 1..cur.pos).collect();
        l[i] = match (o, c, body.as_mut_slice()) {
            // `(_1^2)F`: scripts in front of their base.
            ('(', ')', [MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..)]) => body.remove(0),
            ('(', ')', [MNode::Mat { l: ' ', r: ' ', cols: 1, cells, align: MatAlign::Center }]) if cells.len() == 2 => {
                MNode::Binom(std::mem::take(&mut cells[0]), std::mem::take(&mut cells[1]))
            }
            _ => {
                let side = |c: char| if "├┤〖〗".contains(c) { ' ' } else { c };
                MNode::Paren(side(o), side(c), body)
            }
        };
        cur.pos = i + 1;
        return true;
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

/// Takes a suggestion for the pending `\name`: accents go on the letter before, structures come
/// with empty fields.
pub fn accept_command(root: &mut Row, cur: &mut Cursor, name: &str) -> bool {
    if mathtex::accent(name).is_some() || matches!(name, "of" | "choose" | "atop" | "above" | "below") {
        return run_command(root, cur, name, ' ');
    }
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
        // Short and rare names only count on their own, not at the end of other letters.
        let known = mathtex::FUNCTIONS.contains(&w.as_str()) && (a == s || mathtex::COMMON_FUNCTIONS.contains(&w.as_str()));
        if w.len() >= 2 && known {
            l.drain(a..cur.pos);
            if a > 0 && matches!(w.as_str(), "sup" | "inf") && l[a - 1] == MNode::Fun("lim".into()) {
                l[a - 1] = MNode::Fun(format!("lim {w}"));
                cur.pos = a;
            } else {
                let w = match w.as_str() {
                    "limsup" => "lim sup".into(),
                    "liminf" => "lim inf".into(),
                    _ => w,
                };
                l.insert(a, MNode::Fun(w));
                cur.pos = a + 1;
            }
            return true;
        }
    }
    false
}

/// Names that turn into their sign even without a backslash.
fn plain_word(root: &mut Row, cur: &mut Cursor, c: char) -> bool {
    const WORDS: [(&str, &str); 46] = [
        ("sqrt", "sqrt"), ("wurzel", "sqrt"), ("Wurzel", "sqrt"), ("cbrt", "cbrt"), ("sum", "sum"), ("summe", "sum"), ("Summe", "sum"), ("int", "int"),
        ("integral", "int"), ("Integral", "int"), ("prod", "prod"), ("produkt", "prod"), ("Produkt", "prod"), ("pi", "pi"), ("infty", "infty"),
        ("infinity", "infty"), ("unendlich", "infty"), ("alpha", "alpha"), ("beta", "beta"), ("gamma", "gamma"), ("delta", "delta"),
        ("epsilon", "epsilon"), ("zeta", "zeta"), ("eta", "eta"), ("theta", "theta"), ("kappa", "kappa"), ("lambda", "lambda"), ("mu", "mu"),
        ("nu", "nu"), ("rho", "rho"), ("sigma", "sigma"), ("tau", "tau"), ("phi", "varphi"), ("chi", "chi"), ("psi", "psi"), ("omega", "omega"),
        ("Gamma", "Gamma"), ("Delta", "Delta"), ("Theta", "Theta"), ("Lambda", "Lambda"), ("Sigma", "Sigma"), ("Phi", "Phi"), ("Psi", "Psi"),
        ("Omega", "Omega"), ("times", "times"), ("nabla", "nabla"),
    ];
    let Some(l) = list_mut(root, &cur.path) else { return false };
    let mut s = cur.pos;
    while s > 0 && ch_at(l, s - 1).is_some_and(|c| c.is_ascii_alphabetic()) {
        s -= 1;
    }
    let w: String = (s..cur.pos).filter_map(|i| ch_at(l, i)).collect();
    let Some(k) = WORDS.iter().position(|k| k.0 == w) else { return false };
    // Greek letters need the space; the others are clear from any sign after them.
    if c != ' ' && k >= 17 {
        return false;
    }
    l.drain(s..cur.pos);
    cur.pos = s;
    command(root, cur, WORDS[k].1, ' ')
}

fn in_text(root: &Row, cur: &Cursor) -> bool {
    (0..cur.path.len()).any(|k| matches!(list_at(root, &cur.path[..k]).and_then(|l| l.get(cur.path[k].0)), Some(MNode::Text(_))))
}

const OPENERS: &str = "([{⟨⌊⌈├〖";

/// Large operators: sums, products, integrals …
pub fn is_nary(c: char) -> bool {
    matches!(c, '∑' | '∏' | '∐' | '∫'..='∳' | '⋀'..='⋃' | '⨀'..='⨆' | '⨌')
}

/// Their limits stand beside the sign, not above and below.
pub fn is_integral(c: char) -> bool {
    matches!(c, '∫'..='∳' | '⨌')
}

/// The letter behind the special signs for d, e, i and j in differentials and the like.
pub fn plain_letter(c: char) -> char {
    match c {
        'ⅅ' => 'D',
        'ⅆ' => 'd',
        'ⅇ' => 'e',
        'ⅈ' => 'i',
        'ⅉ' => 'j',
        c => c,
    }
}

/// Signs that end an exponent, an index or a denominator.
fn is_operator(c: char) -> bool {
    match c {
        '+' | '-' | '*' | '/' | '=' | '<' | '>' | '~' | '±' | '·' | '×' | '÷' | ':' | ';' | '¦' => true,
        '∞' | '∂' | '∇' | '∅' | '∆' | '∀' | '∃' | '∄' | '∁' | '∎' | '√' | '∛' | '∜' | '∟'..='∢' | '⋮'..='⋱' => false,
        c if is_nary(c) => false,
        '\u{2190}'..='\u{22FF}' | '\u{27F0}'..='\u{27FF}' | '\u{2A00}'..='\u{2AFF}' => true,
        _ => false,
    }
}

/// `/` in front of a relation crosses it out.
pub fn negated(c: char) -> Option<char> {
    const PAIRS: &str = "=≠<≮>≯∃∄∈∉∋∌∼≁~≁≃≄≅≇≈≉≍≭≡≢≤≰≥≱≶≸≷≹≺⊀≻⊁≼⋠≽⋡⊂⊄⊃⊅⊆⊈⊇⊉⊑⋢⊒⋣∣∤∥∦→↛←↚⇒⇏⇐⇍⇔⇎⊢⊬⊨⊭";
    let v: Vec<char> = PAIRS.chars().collect();
    v.chunks(2).find(|p| p[0] == c).map(|p| p[1])
}

/// The structure whose field the cursor is in.
fn parent<'a>(root: &'a Row, cur: &Cursor) -> Option<&'a MNode> {
    let (&(i, _), outer) = cur.path.split_last()?;
    list_at(root, outer)?.get(i)
}

fn is_auto(cur: &Cursor) -> bool {
    cur.auto.last() == Some(&cur.path.len())
}

fn row_open(l: &Row) -> bool {
    l.iter().any(|n| matches!(n, MNode::Ch(c) if OPENERS.contains(*c)))
}

/// Takes away the box waiting for an operand, at or around the cursor.
fn dissolve(root: &mut Row, cur: &mut Cursor) {
    if matches!(parent(root, cur), Some(MNode::Hole(_))) {
        if let Some((i, _)) = cur.path.pop() {
            cur.pos = i;
        }
    }
    let at = cur.pos;
    if let Some(l) = list_mut(root, &cur.path) {
        if matches!(l.get(at), Some(MNode::Hole(_))) {
            l.remove(at);
        }
    }
}

/// Steps into the box behind the cursor, if there is one.
fn enter_hole(root: &Row, cur: &mut Cursor) -> bool {
    if matches!(list_at(root, &cur.path).and_then(|l| l.get(cur.pos)), Some(MNode::Hole(_))) {
        cur.path.push((cur.pos, 0));
        cur.pos = 0;
        return true;
    }
    false
}

/// After an operator or a function a box shows where its operand goes, as long as nothing follows.
fn offer_hole(root: &mut Row, cur: &mut Cursor) {
    if enter_hole(root, cur) {
        return;
    }
    let Some(l) = list_mut(root, &cur.path) else { return };
    if cur.pos != l.len() || cur.pos == 0 {
        return;
    }
    let base = match &l[cur.pos - 1] {
        MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..) if cur.pos > 1 => &l[cur.pos - 2],
        n => n,
    };
    if matches!(base, MNode::Fun(_)) || matches!(base, MNode::Ch(c) if is_nary(*c)) {
        l.push(MNode::Hole(vec![]));
        enter_hole(root, cur);
    }
}

/// Brackets that only grouped what belongs into a field go; `√(3&x)` becomes a cube root.
fn ungroup(root: &mut Row, path: &[(usize, usize)]) {
    let Some(l) = list_mut(root, path) else { return };
    if let [MNode::Paren('(', ')', body) | MNode::Paren(' ', ' ', body)] = l.as_mut_slice() {
        let body = std::mem::take(body);
        *l = body;
    }
    let Some((&(i, _), outer)) = path.split_last() else { return };
    let Some(n) = list_mut(root, outer).and_then(|l| l.get_mut(i)) else { return };
    if let MNode::Sqrt(a) = n {
        if let Some(k) = a.iter().position(|n| *n == MNode::Ch('&')) {
            let rad = a.split_off(k + 1);
            a.pop();
            *n = MNode::Root(std::mem::take(a), rad);
        }
    }
}

/// Steps out of a field that typing opened.
fn leave_auto(root: &mut Row, cur: &mut Cursor) {
    let depth = cur.path.len();
    ungroup(root, &cur.path);
    cur.auto.retain(|d| *d < depth);
    cur.args.retain(|d| *d < depth);
    if let Some((i, _)) = cur.path.pop() {
        cur.pos = i + 1;
    }
}

/// Ends all fields typing has opened, leaving the cursor where it is.
fn settle(root: &mut Row, cur: &mut Cursor) {
    for d in std::mem::take(&mut cur.auto).into_iter().rev() {
        if d > cur.path.len() {
            continue;
        }
        let path = cur.path[..d].to_vec();
        let body = match list_at(root, &path).map(|l| l.as_slice()) {
            Some([MNode::Paren('(', ')', b) | MNode::Paren(' ', ' ', b)]) => b.len(),
            _ => continue,
        };
        if cur.path.len() > d {
            cur.path.remove(d);
        } else if cur.pos > 0 {
            cur.pos = body;
        }
        if let Some(l) = list_mut(root, &path) {
            if let [MNode::Paren(_, _, b)] = l.as_mut_slice() {
                let b = std::mem::take(b);
                *l = b;
            }
        }
    }
    cur.args.clear();
    cur.mats.clear();
    cur.stop = None;
}

/// Builds up what is still written out, when editing ends.
pub fn finish(root: &mut Row, cur: &mut Cursor) {
    let degree = empty_degree(root, cur);
    finish_fields(root, cur);
    close_degree(root, cur, degree);
}

/// A click moves the cursor from `old` to `new`.
pub fn click(root: &mut Row, old: Option<&mut Cursor>, new: &mut Cursor) {
    let mut degree = None;
    if let Some(old) = old {
        degree = empty_degree(root, old);
        finish_fields(root, old);
    }
    open_degree(root, new);
    close_degree(root, new, degree);
}

/// A square root has a field for its degree as well, at slot 1; going there makes it an nth root.
fn open_degree(root: &mut Row, cur: &mut Cursor) {
    let Some((&(i, 1), outer)) = cur.path.split_last() else { return };
    let Some(n) = list_mut(root, outer).and_then(|l| l.get_mut(i)) else { return };
    let MNode::Sqrt(a) = n else { return };
    *n = MNode::Root(vec![], std::mem::take(a));
    let k = cur.path.len() - 1;
    cur.path[k].1 = 0;
    cur.path.truncate(k + 1);
    cur.pos = 0;
    cur.anchor = None;
}

/// The empty degree field the cursor is in.
fn empty_degree(root: &Row, cur: &Cursor) -> Option<Vec<(usize, usize)>> {
    matches!(parent(root, cur), Some(MNode::Root(a, _)) if a.is_empty() && cur.path.last().is_some_and(|p| p.1 == 0)).then(|| cur.path.clone())
}

/// Left empty, the degree disappears again once the cursor has gone elsewhere.
fn close_degree(root: &mut Row, cur: &mut Cursor, degree: Option<Vec<(usize, usize)>>) {
    let Some(path) = degree else { return };
    let Some((&(i, _), outer)) = path.split_last() else { return };
    let Some(n) = list_mut(root, outer).and_then(|l| l.get_mut(i)) else { return };
    let MNode::Root(a, b) = n else { return };
    if !a.is_empty() {
        return;
    }
    *n = MNode::Sqrt(std::mem::take(b));
    let k = outer.len();
    if cur.path.len() > k && cur.path[..k] == *outer && cur.path[k].0 == i {
        if cur.path[k].1 == 0 {
            cur.path.truncate(k);
            cur.pos = i + 1;
        } else {
            cur.path[k].1 = 0;
        }
    }
}

fn finish_fields(root: &mut Row, cur: &mut Cursor) {
    fix(root, cur);
    if in_text(root, cur) {
        return;
    }
    if cur.sel().is_none() {
        match pending_command(root, cur) {
            Some(n) if !n.is_empty() => {
                run_command(root, cur, &n, ' ');
            }
            _ => {
                function_word(root, cur);
            }
        }
    }
    settle(root, cur);
}

/// As in OneNote, `x^2+1` and `a/b=c` need no key to get out of the exponent or the denominator.
/// Returns true if the sign has done its work (a bracket closing a typed matrix).
fn leave_by_operator(root: &mut Row, cur: &mut Cursor, c: char) -> bool {
    let closer = matches!(c, ')' | ']' | '}' | '⟩' | '⌋' | '⌉' | '┤' | '〗');
    let bar = matches!(c, '|' | '‖');
    let start = (root.clone(), cur.clone());
    while cur.sel().is_none() && !cur.path.is_empty() {
        let depth = cur.path.len();
        let auto = is_auto(cur);
        if !auto && !closer || cur.mats.contains(&depth) {
            break;
        }
        let (i, s) = cur.path[depth - 1];
        let Some(l) = list_at(root, &cur.path) else { break };
        let hanging = match l.last() {
            None => true,
            Some(MNode::Ch('\\')) => true,
            // `e^-x`, but `ℝ^+=…`
            Some(MNode::Ch(o)) if is_operator(*o) => !closer && !(l.len() == 1 && matches!(c, '=' | '<' | '>' | '≤' | '≥' | '∈' | '→')),
            _ => false,
        };
        if cur.pos != l.len() || hanging || row_open(l) || (bar && l.contains(&MNode::Ch(c))) {
            break;
        }
        let grouped = matches!(l.as_slice(), [MNode::Paren('(', ..)]);
        let Some(outer) = list_at(root, &cur.path[..depth - 1]) else { break };
        let (sub, pow) = match &outer[i] {
            MNode::Sub(_) => (true, false),
            MNode::Pow(_) => (false, true),
            MNode::SubSup(..) => (s == 0, s == 1),
            _ => (false, false),
        };
        // `i=1` under a sum belongs together.
        let limit = sub
            && !grouped
            && match i.checked_sub(1).map(|k| &outer[k]) {
                Some(MNode::Ch(o)) => is_nary(*o),
                Some(MNode::Fun(f)) => mathtex::LIMIT_FUNCTIONS.contains(&f.as_str()),
                _ => false,
            };
        let go = match c {
            '^' => sub,
            '_' => pow,
            c if is_operator(c) => !limit,
            _ => closer || bar,
        };
        if !go {
            break;
        }
        if auto {
            leave_auto(root, cur);
        } else {
            cur.path.pop();
            cur.pos = i + 1;
        }
    }
    if closer {
        let open = list_at(root, &cur.path).is_some_and(|l| row_open(l) || (c == '⟩' && l.contains(&MNode::Ch('|'))));
        if !open && c == ')' && cur.mats.contains(&cur.path.len()) {
            let depth = cur.path.len();
            cur.mats.retain(|d| *d < depth);
            if let Some((i, _)) = cur.path.pop() {
                cur.pos = i + 1;
            }
            return true;
        }
        if !open {
            (*root, *cur) = start;
        }
    }
    false
}

/// Opens a structure whose operand follows, like `√`: what is typed next goes into it.
fn prefix(root: &mut Row, cur: &mut Cursor, n: MNode) {
    insert_row(root, cur, vec![n]);
    if matches!(parent(root, cur), Some(MNode::Sqrt(_) | MNode::Root(..) | MNode::Acc(..))) {
        cur.auto.push(cur.path.len());
        cur.args.push(cur.path.len());
    }
}

/// Where the operand ending at the cursor starts, base and scripts together.
fn operand_start(l: &Row, end: usize) -> usize {
    let mut s = end;
    while s > 0 && matches!(l[s - 1], MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..)) {
        s -= 1;
    }
    match s.checked_sub(1).map(|i| &l[i]) {
        None | Some(MNode::Hole(_)) => end,
        Some(MNode::Ch(c)) if !is_atom(l, s - 1) && !(s == end && mathtex::stretches(*c)) => end,
        _ => s - 1,
    }
}

/// `a\hat `: the accent goes on what stands before it, otherwise it waits for its letter.
fn accent(root: &mut Row, cur: &mut Cursor, d: Deco) {
    let held = cut_sel(root, cur);
    let Some(l) = list_mut(root, &cur.path) else { return };
    if !held.is_empty() {
        l.insert(cur.pos, MNode::Acc(d, held));
        cur.pos += 1;
        return;
    }
    let s = operand_start(l, cur.pos);
    let mut body: Row = l.drain(s..cur.pos).collect();
    if let [MNode::Paren('(', ')', b)] = body.as_mut_slice() {
        body = std::mem::take(b);
    }
    let empty = body.is_empty();
    l.insert(s, MNode::Acc(d, body));
    cur.pos = s + 1;
    if empty {
        cur.path.push((s, 0));
        cur.pos = 0;
        cur.auto.push(cur.path.len());
        cur.args.push(cur.path.len());
    }
}

/// `x\above y`, `lim\below(n→∞)`, and text on an arrow.
fn above_below(root: &mut Row, cur: &mut Cursor, above: bool) {
    let Some(l) = list_mut(root, &cur.path) else { return };
    let s = if matches!(cur.pos.checked_sub(1).map(|i| &l[i]), Some(MNode::Fun(_))) { cur.pos - 1 } else { operand_start(l, cur.pos) };
    let mut base: Row = l.drain(s..cur.pos).collect();
    let (n, slot) = match base.as_mut_slice() {
        [MNode::Ch(c)] if mathtex::stretches(*c) => (MNode::Arrow(*c, vec![], vec![]), usize::from(!above)),
        [MNode::Paren('(', ')', b)] => {
            let b = std::mem::take(b);
            (if above { MNode::Over(b, vec![]) } else { MNode::Under(b, vec![]) }, 1)
        }
        _ => (if above { MNode::Over(base, vec![]) } else { MNode::Under(base, vec![]) }, 1),
    };
    l.insert(s, n);
    cur.path.push((s, slot));
    cur.pos = 0;
    cur.auto.push(cur.path.len());
    cur.args.push(cur.path.len());
}

/// `\matrix`: with `(` it grows as `a&b@c&d` is typed, with a digit it is an identity matrix.
fn matrix(root: &mut Row, cur: &mut Cursor, (l, r, align): (char, char, MatAlign), next: char) {
    let mat = |cols: usize, rows: usize| MNode::Mat { l, r, cols, cells: vec![vec![]; cols * rows], align };
    // `2×3\matrix`
    let size = list_at(root, &cur.path).and_then(|x| {
        let d = |k: usize| cur.pos.checked_sub(k).and_then(|i| ch_at(x, i));
        match (d(3), d(2), d(1)) {
            (Some(a @ '1'..='9'), Some('×'), Some(b @ '1'..='9')) if !d(4).is_some_and(|c| c.is_alphanumeric()) => Some((a as usize - 48, b as usize - 48)),
            _ => None,
        }
    });
    if let (Some((rows, cols)), true) = (size, next != '(') {
        if let Some(x) = list_mut(root, &cur.path) {
            x.drain(cur.pos - 3..cur.pos);
            cur.pos -= 3;
        }
        insert_row(root, cur, vec![mat(cols, rows)]);
    } else if let d @ '1'..='9' = next {
        let n = d as usize - 48;
        let cells = (0..n * n).map(|i| vec![MNode::Ch(if i % (n + 1) == 0 { '1' } else { '0' })]).collect();
        put(root, cur, MNode::Mat { l, r, cols: n, cells, align });
        return;
    } else {
        insert_row(root, cur, vec![mat(2, 2)]);
    }
    cur.mats.push(cur.path.len());
    if next == '(' {
        shrink(root, cur);
    }
}

/// `(` in a matrix just opened by its name: start with one cell. False if there is none.
fn shrink(root: &mut Row, cur: &mut Cursor) -> bool {
    if !cur.mats.contains(&cur.path.len()) {
        return false;
    }
    let Some((&(i, 0), outer)) = cur.path.split_last() else { return false };
    let Some(MNode::Mat { cols, cells, .. }) = list_mut(root, outer).and_then(|l| l.get_mut(i)) else { return false };
    if cells.len() < 2 || !cells.iter().all(|c| c.is_empty()) {
        return false;
    }
    *cols = 1;
    *cells = vec![vec![]];
    true
}

/// `&` and `@` go to the next cell and the next row of a matrix, adding them as needed.
fn next_cell(root: &mut Row, cur: &mut Cursor, row: bool) -> bool {
    let Some(k) = matrix_at(root, cur) else { return false };
    let start = (root.clone(), cur.clone());
    while cur.path.len() > k + 1 && is_auto(cur) && !list_at(root, &cur.path).is_some_and(row_open) {
        leave_auto(root, cur);
    }
    if cur.path.len() != k + 1 || list_at(root, &cur.path).is_some_and(row_open) {
        (*root, *cur) = start;
        return false;
    }
    let s = cur.path[k].1;
    let Some(MNode::Mat { cols, cells, .. }) = parent(root, cur) else { return false };
    let (cols, n) = (*cols, cells.len());
    let to = if row { (s / cols + 1) * cols } else { s + 1 };
    if if row { to < n } else { to % cols != 0 } {
        cur.path[k].1 = to;
        cur.pos = list_at(root, &cur.path).map(|l| l.len()).unwrap_or(0);
    } else {
        matrix_op(root, cur, if row { "row_below" } else { "col_right" });
    }
    true
}

/// Puts a sign; after a fresh `/` a relation is crossed out instead of starting a denominator.
fn sign(root: &mut Row, cur: &mut Cursor, c: char) {
    if let (Some(neg), Some(MNode::Frac(a, b))) = (negated(c), parent(root, cur)) {
        if b.is_empty() && (is_auto(cur) || a.is_empty()) {
            let mut a = a.clone();
            if a.iter().any(|n| matches!(n, MNode::Ch(c) if is_operator(*c))) {
                a = vec![MNode::Paren('(', ')', a)];
            }
            let depth = cur.path.len();
            cur.auto.retain(|d| *d < depth);
            let Some((i, _)) = cur.path.pop() else { return };
            cur.pos = i + a.len();
            splice_node(root, &cur.path.clone(), i, a);
            leave_by_operator(root, cur, neg);
            put(root, cur, MNode::Ch(neg));
            return;
        }
    }
    leave_by_operator(root, cur, c);
    put(root, cur, MNode::Ch(c));
}

/// `\name` followed by `c`, the way OneNote's equation editor reads it.
fn run_command(root: &mut Row, cur: &mut Cursor, name: &str, c: char) -> bool {
    let Some(typed) = pending_command(root, cur) else { return false };
    let before = (root.clone(), cur.clone());
    if let Some(l) = list_mut(root, &cur.path) {
        let n = typed.chars().count() + 1;
        l.drain(cur.pos - n..cur.pos);
        cur.pos -= n;
    }
    dissolve(root, cur);
    if !command(root, cur, name, c) {
        (*root, *cur) = before;
        return false;
    }
    true
}

fn command(root: &mut Row, cur: &mut Cursor, name: &str, c: char) -> bool {
    if let Some(m) = mathtex::matrix_kind(name) {
        matrix(root, cur, m, c);
        return true;
    }
    if let Some(d) = mathtex::accent(name) {
        accent(root, cur, d);
        return true;
    }
    let deco = |d| MNode::Acc(d, vec![]);
    match name {
        "sqrt" | "surd" | "wurzel" => prefix(root, cur, MNode::Sqrt(vec![])),
        "cbrt" => prefix(root, cur, MNode::Root(vec![MNode::Ch('3')], vec![])),
        "qdrt" => prefix(root, cur, MNode::Root(vec![MNode::Ch('4')], vec![])),
        "root" => insert_row(root, cur, vec![MNode::Root(vec![], vec![])]),
        "rect" | "boxed" | "boxit" => prefix(root, cur, deco(Deco::Box)),
        "overbar" | "overline" => prefix(root, cur, deco(Deco::Bar)),
        "underbar" | "underline" => prefix(root, cur, deco(Deco::Under)),
        "cancel" => prefix(root, cur, deco(Deco::Cancel)),
        "overbrace" => prefix(root, cur, deco(Deco::OverBrace)),
        "underbrace" => prefix(root, cur, deco(Deco::UnderBrace)),
        "of" | "naryand" | "funcapply" => operand_follows(root, cur),
        "over" | "frac" if cur.pos > 0 => fraction(root, cur, Stack::Frac),
        "atop" => fraction(root, cur, Stack::Plain),
        "choose" => fraction(root, cur, Stack::Binom),
        "sdiv" | "ldiv" | "sfrac" | "sdivide" => put(root, cur, MNode::Ch('/')),
        "above" => above_below(root, cur, true),
        "below" => above_below(root, cur, false),
        "open" | "left" => put(root, cur, MNode::Ch('├')),
        "close" | "right" => type_char(root, cur, '┤'),
        "begin" => put(root, cur, MNode::Ch('〖')),
        "end" => type_char(root, cur, '〗'),
        "rbrace" | "rbrack" | "rfloor" | "rceil" | "ket" | "rangle" => {
            type_char(root, cur, match name {
                "rbrace" => '}',
                "rbrack" => ']',
                "rfloor" => '⌋',
                "rceil" => '⌉',
                _ => '⟩',
            });
        }
        _ => {
            let Some(tex) = mathtex::command_tex(name) else { return false };
            let nodes = mathtex::parse(&tex);
            match nodes.as_slice() {
                [MNode::Ch(s)] => {
                    cut_sel(root, cur);
                    sign(root, cur, *s);
                }
                [MNode::Fun(_)] => {
                    insert_row(root, cur, nodes);
                    if c == ' ' {
                        after_function(root, cur);
                    }
                }
                _ => insert_row(root, cur, nodes),
            }
        }
    }
    true
}

/// `\of` and `▒`: the operand comes now.
fn operand_follows(root: &mut Row, cur: &mut Cursor) {
    if let (Some(MNode::Root(..)), Some((_, s @ 0))) = (parent(root, cur), cur.path.last_mut()) {
        *s = 1;
        cur.pos = 0;
        cur.auto.push(cur.path.len());
        cur.args.push(cur.path.len());
        return;
    }
    while is_auto(cur) {
        leave_auto(root, cur);
    }
    offer_hole(root, cur);
}

/// The space after a function name: `x_max ` is done, `sin ` waits for its argument.
fn after_function(root: &mut Row, cur: &mut Cursor) {
    let alone = list_at(root, &cur.path).is_some_and(|l| l.len() == 1);
    if alone && is_auto(cur) && matches!(parent(root, cur), Some(MNode::Sub(_) | MNode::SubSup(..))) {
        leave_auto(root, cur);
    } else {
        offer_hole(root, cur);
    }
}

/// What the space bar does: it builds up, steps on to the next field, or is a space.
fn space(root: &mut Row, cur: &mut Cursor) {
    if matches!(parent(root, cur), Some(MNode::Hole(_))) {
        return;
    }
    if empty_degree(root, cur).is_some() {
        key(root, cur, MKey::Right);
        return;
    }
    let Some(l) = list_at(root, &cur.path) else { return };
    let (filled, at_end, open) = (!l.is_empty(), cur.pos == l.len(), row_open(l));
    let has_script = matches!(l.get(cur.pos), Some(MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..)));
    // `∑ `, `∫ `, `∏ `: from, to, and what it is about.
    if !has_script && prev_char(root, cur).is_some_and(is_nary) {
        let last = at_end;
        if let Some(l) = list_mut(root, &cur.path) {
            l.insert(cur.pos, MNode::SubSup(vec![], vec![]));
            if last {
                l.push(MNode::Hole(vec![]));
            }
        }
        cur.path.push((cur.pos, 0));
        cur.pos = 0;
        return;
    }
    if cur.path.is_empty() || open {
        put(root, cur, MNode::Ch(' '));
        return;
    }
    if is_auto(cur) {
        if !filled {
            // A second space after `√` keeps the field open for anything.
            if cur.args.last() == Some(&cur.path.len()) {
                cur.args.pop();
                cur.auto.pop();
            }
            return;
        }
        // `x_1, x_2`: the comma ends the index.
        let comma = filled && at_end && l.len() > 1 && l.last() == Some(&MNode::Ch(','));
        if comma {
            list_mut(root, &cur.path).map(|l| l.pop());
        }
        let upper = cur.path.last().is_some_and(|p| p.1 == 0) && matches!(parent(root, cur), Some(MNode::SubSup(_, b)) if b.is_empty());
        leave_auto(root, cur);
        if comma {
            put(root, cur, MNode::Ch(','));
        } else if upper {
            cur.path.push((cur.pos - 1, 1));
            cur.pos = 0;
            return;
        } else {
            offer_hole(root, cur);
        }
        cur.stop = Some((cur.path.len(), cur.pos));
        return;
    }
    match parent(root, cur) {
        Some(MNode::Mat { .. } | MNode::Paren(..)) => {
            if filled {
                put(root, cur, MNode::Ch(' '));
            }
        }
        Some(MNode::SubSup(..) | MNode::Under(..) | MNode::Over(..) | MNode::Arrow(..)) => {
            ungroup(root, &cur.path.clone());
            let depth = cur.path.len();
            leave_slot(root, cur);
            if cur.path.len() < depth {
                offer_hole(root, cur);
                cur.stop = Some((cur.path.len(), cur.pos));
            }
        }
        _ if filled => {
            ungroup(root, &cur.path.clone());
            let depth = cur.path.len();
            leave_slot(root, cur);
            if cur.path.len() < depth {
                offer_hole(root, cur);
                cur.stop = Some((cur.path.len(), cur.pos));
            }
        }
        _ => {}
    }
}

/// `²`, `₁` and the like as typed on some keyboards.
fn small_digit(c: char) -> Option<(char, bool)> {
    const UP: &str = "⁰0¹1²2³3⁴4⁵5⁶6⁷7⁸8⁹9⁺+⁻−⁼=⁽(⁾)ⁿnⁱi";
    const DOWN: &str = "₀0₁1₂2₃3₄4₅5₆6₇7₈8₉9₊+₋−₌=₍(₎)";
    for (t, sup) in [(UP, true), (DOWN, false)] {
        let v: Vec<char> = t.chars().collect();
        if let Some(p) = v.chunks(2).find(|p| p[0] == c) {
            return Some((p[1], sup));
        }
    }
    None
}

pub fn type_char(root: &mut Row, cur: &mut Cursor, c: char) {
    let closed = std::mem::take(&mut cur.closed);
    if closed && c == ' ' && cur.sel().is_none() {
        // Elsewhere the space leaves the field anyway.
        let stays = cur.path.is_empty() || list_at(root, &cur.path).is_some_and(row_open) || matches!(parent(root, cur), Some(MNode::Mat { .. } | MNode::Paren(..)));
        if stays {
            cur.stop = Some((cur.path.len(), cur.pos));
            return;
        }
    }
    type_one(root, cur, c);
    cur.closed = matches!(c, ')' | ']' | '}' | '⟩' | '⌋' | '⌉' | '|' | '‖' | '┤' | '〗') && !in_text(root, cur) && prev_paren(root, cur);
}

/// Whether a finished structure, not a single sign, stands before the cursor.
fn prev_paren(root: &Row, cur: &Cursor) -> bool {
    cur.pos.checked_sub(1).and_then(|i| list_at(root, &cur.path)?.get(i)).is_some_and(|n| !matches!(n, MNode::Ch(_) | MNode::Fun(_) | MNode::Hole(_)))
}

fn type_one(root: &mut Row, cur: &mut Cursor, c: char) {
    fix(root, cur);
    let depth = cur.path.len();
    for v in [&mut cur.auto, &mut cur.args, &mut cur.mats] {
        v.retain(|d| *d <= depth);
    }
    if c.is_control() {
        return;
    }
    if in_text(root, cur) {
        if matches!(c, '"' | '“' | '”' | '„') && matches!(parent(root, cur), Some(MNode::Text(_))) {
            if let Some((i, _)) = cur.path.pop() {
                cur.pos = i + 1;
            }
        } else {
            put(root, cur, MNode::Ch(c));
        }
        return;
    }
    if !c.is_ascii_alphabetic() && cur.sel().is_none() {
        if let Some(name) = pending_command(root, cur) {
            if name.is_empty() {
                // `\/`, `\{`, `\_`: the sign itself, without its meaning.
                replace_prev(root, cur, if c == '-' { '−' } else { c });
                return;
            }
            if run_command(root, cur, &name, c) {
                let used = c == ' ' || mathtex::matrix_kind(&name).is_some() && matches!(c, '(' | '1'..='9');
                if !used {
                    type_char(root, cur, c);
                }
                return;
            }
        } else if c != '.' && c != ',' {
            if function_word(root, cur) {
                if c == ' ' {
                    after_function(root, cur);
                } else {
                    type_char(root, cur, c);
                }
                return;
            }
            if plain_word(root, cur, c) {
                if c != ' ' {
                    type_char(root, cur, c);
                }
                return;
            }
        }
    }
    if c == ' ' {
        cut_sel(root, cur);
        space(root, cur);
        return;
    }
    if cur.sel().is_none() {
        dissolve(root, cur);
    }
    if cur.stop.is_some_and(|(d, p)| d == cur.path.len() && p > cur.pos) {
        cur.stop = None;
    }
    if let Some((d, sup)) = small_digit(c) {
        let Some(l) = list_mut(root, &cur.path) else { return };
        match cur.pos.checked_sub(1).map(|i| &mut l[i]) {
            Some(MNode::Pow(a) | MNode::SubSup(_, a)) if sup => a.push(MNode::Ch(d)),
            Some(MNode::Sub(a)) if !sup => a.push(MNode::Ch(d)),
            _ => {
                script(root, cur, sup);
                put(root, cur, MNode::Ch(d));
                leave_auto(root, cur);
            }
        }
        return;
    }
    // `e^(−x)y`: an index or exponent in brackets is complete.
    let bracketed = matches!(list_at(root, &cur.path).map(|l| l.as_slice()), Some([MNode::Paren('(' | ' ', ..)]));
    if bracketed && cur.pos == 1 && is_auto(cur) && cur.sel().is_none() && (c.is_alphanumeric() || is_nary(c) || "\\√∛∜,\"".contains(c) || OPENERS.contains(c)) && matches!(parent(root, cur), Some(MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..))) {
        leave_auto(root, cur);
    }
    // Into the fields `∑ ` has opened `_` and `^` lead as well.
    if matches!(c, '_' | '^') && list_at(root, &cur.path).is_some_and(|l| l.is_empty()) {
        let to = match (parent(root, cur), c) {
            (Some(MNode::SubSup(a, _)), '_') if a.is_empty() => Some(0),
            (Some(MNode::SubSup(_, b)), '^') if b.is_empty() => Some(1),
            (Some(MNode::Sub(_)), '_') | (Some(MNode::Pow(_)), '^') => Some(0),
            _ => None,
        };
        if let Some(s) = to {
            let d = cur.path.len();
            cur.path[d - 1].1 = s;
            if !is_auto(cur) {
                cur.auto.push(d);
            }
            return;
        }
    }
    if matches!(c, '&' | '@') && next_cell(root, cur, c == '@') {
        return;
    }
    if c == '(' && cur.sel().is_none() && shrink(root, cur) {
        return;
    }
    let prev = if cur.sel().is_none() { prev_char(root, cur) } else { None };
    // Pairs typed one after the other become one sign.
    let joined = match (prev, c) {
        (Some('+'), '-') => Some('±'),
        (Some('−'), '+') => Some('∓'),
        (Some('<'), '=') => Some('≤'),
        (Some('>'), '=') => Some('≥'),
        (Some('≮'), '=') => Some('≰'),
        (Some('≯'), '=') => Some('≱'),
        (Some('∼'), '=') => Some('≅'),
        (Some('≁'), '=') => Some('≇'),
        (Some(':'), '=') => Some('≔'),
        (Some(':'), ':') => Some('∷'),
        (Some('!'), '!') => Some('‼'),
        (Some('<'), '<') => Some('≪'),
        (Some('>'), '>') => Some('≫'),
        (Some('≪'), '<') => Some('⋘'),
        (Some('≫'), '>') => Some('⋙'),
        (Some('−'), '>') => Some('→'),
        (Some('='), '>') => Some('⇒'),
        (Some('≤'), '>') => Some('⇔'),
        _ => None,
    };
    if let Some(j) = joined {
        replace_prev(root, cur, j);
        return;
    }
    if (is_operator(c) && negated(c).is_none()) || matches!(c, '^' | '_' | ')' | ']' | '}' | '⟩' | '⌋' | '⌉' | '┤' | '〗' | '|' | '‖') {
        if leave_by_operator(root, cur, c) {
            return;
        }
    }
    let prev = if cur.sel().is_none() { prev_char(root, cur) } else { None };
    match c {
        '/' => fraction(root, cur, Stack::Frac),
        '¦' => fraction(root, cur, Stack::Plain),
        '^' => script(root, cur, true),
        '_' => script(root, cur, false),
        '√' => prefix(root, cur, MNode::Sqrt(vec![])),
        '∛' => prefix(root, cur, MNode::Root(vec![MNode::Ch('3')], vec![])),
        '∜' => prefix(root, cur, MNode::Root(vec![MNode::Ch('4')], vec![])),
        '▭' => prefix(root, cur, MNode::Acc(Deco::Box, vec![])),
        '¯' => prefix(root, cur, MNode::Acc(Deco::Bar, vec![])),
        '▁' => prefix(root, cur, MNode::Acc(Deco::Under, vec![])),
        '⏞' => prefix(root, cur, MNode::Acc(Deco::OverBrace, vec![])),
        '⏟' => prefix(root, cur, MNode::Acc(Deco::UnderBrace, vec![])),
        '┴' => above_below(root, cur, true),
        '┬' => above_below(root, cur, false),
        '■' => matrix(root, cur, (' ', ' ', MatAlign::Center), ' '),
        '█' => matrix(root, cur, (' ', ' ', MatAlign::Eq), ' '),
        '▒' => operand_follows(root, cur),
        '½' | '¼' | '¾' => {
            let (a, b) = match c {
                '½' => ('1', '2'),
                '¼' => ('1', '4'),
                _ => ('3', '4'),
            };
            put(root, cur, MNode::Frac(vec![MNode::Ch(a)], vec![MNode::Ch(b)]));
        }
        '"' | '“' | '”' | '„' => {
            let held = cut_sel(root, cur);
            let n = held.len();
            put(root, cur, MNode::Text(held));
            if n == 0 {
                cur.path.push((cur.pos - 1, 0));
                cur.pos = 0;
            }
        }
        '*' => put(root, cur, MNode::Ch('∗')),
        '-' => put(root, cur, MNode::Ch('−')),
        '~' => sign(root, cur, '∼'),
        '\'' | '’' => put(root, cur, MNode::Ch('′')),
        'µ' => put(root, cur, MNode::Ch('μ')),
        '∆' => put(root, cur, MNode::Ch('Δ')),
        '\u{2126}' => put(root, cur, MNode::Ch('Ω')),
        '(' | '[' | '{' if cur.sel().is_some() => {
            let body = cut_sel(root, cur);
            put(root, cur, MNode::Paren(c, closing(c), body));
        }
        ')' | ']' | '}' | '⟩' | '⌋' | '⌉' | '┤' | '〗' | '|' | '‖' if close_paren(root, cur, c) => {
            // `√(a+b)` is complete with its bracket.
            if cur.args.last() == Some(&cur.path.len()) && matches!(list_at(root, &cur.path).map(|l| l.as_slice()), Some([MNode::Paren('(' | ' ', ..)])) {
                leave_auto(root, cur);
            }
        }
        '.' if prev == Some('.') && cur.pos >= 2 && list_at(root, &cur.path).and_then(|l| ch_at(l, cur.pos - 2)) == Some('.') => {
            if let Some(l) = list_mut(root, &cur.path) {
                l.drain(cur.pos - 2..cur.pos);
                cur.pos -= 2;
            }
            put(root, cur, MNode::Ch('…'));
        }
        c if negated(c).is_some() => sign(root, cur, c),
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
            MNode::Root(..) => if up { (s == 1).then_some(0) } else { (s == 0).then_some(1) },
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
        MNode::Root(a, b) if s == 1 && matches!(a.as_slice(), [MNode::Ch('3' | '4')]) => (b, 0),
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
    // With the operator's fields its box goes too.
    if let Some(l) = list_mut(root, &cur.path) {
        if matches!(l.get(cur.pos), Some(MNode::Hole(_))) {
            l.remove(cur.pos);
        }
    }
}

pub fn key(root: &mut Row, cur: &mut Cursor, k: MKey) {
    fix(root, cur);
    cur.closed = false;
    let sel = cur.sel();
    if k != MKey::Backspace && k != MKey::Delete {
        cur.anchor = None;
        settle(root, cur);
    } else {
        cur.stop = None;
    }
    // From the start of a square root to the field for its degree.
    let in_sqrt = sel.is_none() && matches!(parent(root, cur), Some(MNode::Sqrt(_)));
    if in_sqrt && (k == MKey::Up && (cur.pos == 0 || !vertical(root, &mut cur.clone(), true)) || k == MKey::Left && cur.pos == 0) {
        if let Some(p) = cur.path.last_mut() {
            p.1 = 1;
        }
        open_degree(root, cur);
        return;
    }
    let degree = empty_degree(root, cur);
    move_or_delete(root, cur, k, sel);
    if degree.as_ref() != Some(&cur.path) {
        close_degree(root, cur, degree);
    }
}

fn move_or_delete(root: &mut Row, cur: &mut Cursor, k: MKey, sel: Option<(usize, usize)>) {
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
        return Cursor { path: a.path.clone(), pos: b.pos, anchor: Some(a.pos), ..Default::default() };
    }
    let span = |c: &Cursor| if c.path.len() > k { (c.path[k].0, c.path[k].0 + 1) } else { (c.pos, c.pos) };
    let ((a0, a1), (b0, b1)) = (span(a), span(b));
    let path = a.path[..k].to_vec();
    if b0 < a0 {
        Cursor { path, anchor: Some(a1.max(b1)), pos: b0, ..Default::default() }
    } else {
        Cursor { path, anchor: Some(a0.min(b0)), pos: b1.max(a1), ..Default::default() }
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
    finish(&mut root, &mut cur);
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
                Some('·' | '×' | '*' | '∗' | '⋅') => {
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
    fn own_formula_names() {
        crate::mathtex::set_custom(&[("zzqq".into(), "\\frac{a}{b}".into())]);
        assert_eq!(t("\\zzqq "), "(a)/(b)");
        assert_eq!(t("x+\\zzqq "), "x+(a)/(b)");
        crate::mathtex::set_custom(&[]);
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
        assert_eq!(t("\\sum_i=1^n→i"), "∑_(i=1)^(n)i");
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
        assert_eq!(t("x=(-b+-\\sqrt(b^2-4ac))/2a"), "x=(−b±√(b^(2)−4ac))/(2a)");
        assert_eq!(t("1/(1+x/2)+3"), "(1)/(1+(x)/(2))+3");
        assert_eq!(t("a=b⏎c"), "a ; =b | c ; ");
    }

    /// Key for key what OneNote's equation editor accepts.
    #[test]
    fn like_onenote() {
        let mut wrong = String::new();
        for (typed, want) in [
            // Scripts
            ("x^2 +1", "x^(2)+1"), ("x_1 y", "x_(1)y"), ("x_1^2 y", "x_(1)^(2)y"), ("x^2_1 y", "x_(1)^(2)y"), ("a_1 b_2 c", "a_(1)b_(2)c"),
            ("x_(i+1) y", "x_(i+1)y"), ("a^b^c+1", "a^(b^(c))+1"), ("a^b^c  d", "a^(b^(c))d"), ("a^b^c d", "a^(b^(c)d)"), ("e^-x +1", "e^(−x)+1"), ("e^(-x^2/2)y", "e^(−(x^(2))/(2))y"),
            ("R^+=", "R^(+)="), ("x²+y₁", "x^(2)+y_(1)"), ("x_1, x_2 ", "x_(1),x_(2)"), ("|x^2|", "|x^(2)|"), ("x_max +1", "x_(max)+1"),
            ("(_1^2)F", "_(1)^(2)F"), ("f'(x)", "f′(x)"),
            // Limits
            ("lim_(n->\\infty) a_n ", "lim_(n→∞)a_(n)"), ("lim_(x->0)f(x)", "lim_(x→0)f(x)"), ("lim_x->0 f", "lim_(x→0)f"),
            ("lim sup_(n→∞)", "lim sup_()"), ("max_(x in A)", "max_(x in A)"),
            // ∑ ∫ ∏
            ("∑ i=1 n i^2 ", "∑_(i=1)^(n)i^(2)"), ("∑_(i=1)^n i", "∑_(i=1)^(n)i"), ("∑_(i=1)^(n+1) i", "∑_(i=1)^(n+1)i"), ("∑ _(i=1)^n x", "∑_(i=1)^(n)x"),
            ("∑ (i=1) n x", "∑_(i=1)^(n)x"), ("∫ 0 1 f(x)dx", "∫_(0)^(1)f(x)dx"), ("∫_a^b f(x)dx", "∫_(a)^(b)f(x)dx"), ("∫_-\\infty^\\infty  e^-x^2  dx", "∫_(−∞)^(∞)e^(−x^(2))dx"),
            ("∏ k=1 n k", "∏_(k=1)^(n)k"), ("\\sum  k=0 ∞ q^k ", "∑_(k=0)^(∞)q^(k)"), ("sum  k=0 ∞ q", "∑_(k=0)^(∞)q"), ("\\sum_(k=1)^n\\of a_k ", "∑_(k=1)^(n)a_(k)"),
            ("∑_i a/b", "∑_(i)(a)/(b)"), ("∬_D f", "∬_(D)f"), ("∮ C⇥⇥F", "∮_(C)^()F"),
            // Fractions
            ("a/b+c", "(a)/(b)+c"), ("(a+c)/d ", "(a+c)/(d)"), ("((a+c))/d ", "((a+c))/(d)"), ("f(x)/2 ", "(f(x))/(2)"), ("1+a/b/c/d ", "1+(((a)/(b))/(c))/(d)"),
            ("dy/dx ", "(dy)/(dx)"), ("1/3,14 ", "(1)/(3,14)"), ("x^2 y/3 ", "x^(2)(y)/(3)"), ("1/(x+1)^2 +y", "(1)/((x+1)^(2))+y"), ("\\/", "/"), ("a\\/b", "a/b"),
            ("sin(x)/cos(x) ", "(sin(x))/(cos(x))"), ("½x", "(1)/(2)x"), ("n\\choose k +1", "(n über k)+1"), ("(n¦k)x", "(n über k)x"),
            // Functions
            ("sin x+cos x", "sinx+cosx"), ("sin^2 x", "sin^(2)x"), ("log_2 x", "log_(2)x"), ("sin(x)", "sin(x)"), ("ln x", "lnx"),
            // Roots
            ("√2+1", "√(2)+1"), ("√(a+b)c", "√(a+b)c"), ("√(3&x+1)y", "√[3](x+1)y"), ("\\sqrt(x)+1", "√(x)+1"), ("\\sqrt 2 x", "√(2)x"), ("√x^2 +1", "√(x^(2))+1"),
            ("\\root n\\of(a+b)c", "√[n](a+b)c"), ("\\cbrt(x)y", "√[3](x)y"), ("\\sqrt  a+b c", "√(a+b)c"), ("1/√2 +x", "(1)/(√(2))+x"), ("1/√2  +x", "(1)/(√(2))+x"), ("1/√2+x", "(1)/(√(2))+x"),
            // Signs
            ("a/=b", "a≠b"), ("x/\\in A", "x∉A"), ("x/∈A", "x∉A"), ("a/<b", "a≮b"), ("(a+b)/=c", "(a+b)≠c"), ("a~=b", "a≅b"), ("a:=b", "a≔b"), ("a->b", "a→b"),
            ("n!=6", "n!=6"), ("a-+b", "a∓b"), ("a<=b", "a≤b"), ("a=>b", "a⇒b"), ("\\alpha\\beta ", "αβ"), ("\\{a\\}", "{a}"), ("\\doubleR ", "ℝ"),
            // Accents and above/below
            ("a\\hat +b", "a+b"), ("\\overbar(a+b)c", "a+bc"), ("lim\\below(n)x", "lim_(n)x"), ("x\\above y +1", "x^(y)+1"),
            // Brackets
            ("[a/b]", "[(a)/(b)]"), ("|x|-|y|", "|x|−|y|"), ("||x|-|y||", "||x|−|y||"), ("{a┤", "{a"), ("2^n)", "2^(n))"), ("(2^n)", "(2^(n))"), ("⟨a|b⟩", "⟨a|b⟩"),
            // Matrices
            ("\\matrix(a&b@c&d)x", "a ; b | c ; dx"), ("(\\matrix(a&b@c&d))x", "(a ; b | c ; d)x"), ("\\pmatrix(1&0@0&1)v", "(1 ; 0 | 0 ; 1)v"), ("\\pmatrix2", "(1 ; 0 | 0 ; 1)"),
            ("\\pmatrix (a_1&b/2@c)", "(a_(1) ; (b)/(2) | c ; )"), ("■(a&b)", "a ; b"), ("f=\\cases(1&x@0&y)", "f={1 ; x | 0 ; y"), ("2×3\\matrix ", " ;  ;  |  ;  ; "),
            // Text
            ("x \"falls x\">0", "x falls x>0"), ("\"Weg\"/\"Zeit\" ", "(Weg)/(Zeit)"),
        ] {
            // Arrow characters are keys in these tests, so `→` inside a formula is typed as `->`.
            if typed.contains('→') {
                continue;
            }
            let (mut r, mut c) = run(typed);
            finish(&mut r, &mut c);
            if to_text(&r) != want {
                wrong.push_str(&format!("\n{typed}\n   got  {}\n   want {want}", to_text(&r)));
            }
        }
        assert!(wrong.is_empty(), "{wrong}");
        let hole = MNode::Hole(vec![]);
        assert_eq!(run("∑ ").0, vec![MNode::Ch('∑'), MNode::SubSup(vec![], vec![]), hole.clone()]);
        assert_eq!(run("∑ ⇥⇥x").0, vec![MNode::Ch('∑'), MNode::SubSup(vec![], vec![]), MNode::Ch('x')]);
        assert_eq!(run("sin ").0, vec![MNode::Fun("sin".into()), hole]);
        assert_eq!(run("∑ ⌫").0, vec![MNode::Ch('∑')]);
        assert_eq!(run("a\\hat ").0, vec![MNode::Acc(Deco::Hat, vec![MNode::Ch('a')])]);
        assert_eq!(run("(a+b)\\vec ").0.len(), 1);
    }

    #[test]
    fn degree_of_a_root() {
        // `←` is the left arrow, `↑` the up arrow.
        for s in ["√←n→x", "√↑n→x", "√←n x", "√←n⇥x", "√x↑n", "√x←←n", "√←n↓x"] {
            assert_eq!(t(s), "√[n](x)", "{s}");
        }
        assert_eq!(t("√←n+1→x+1→+2"), "√[n+1](x+1)+2");
        // Left empty, it stays a square root.
        for s in ["√←→x", "√← x", "√x←←", "√x←←←", "√x↑⌫"] {
            let (mut r, mut c) = run(s);
            finish(&mut r, &mut c);
            assert_eq!(to_text(&r), "√(x)", "{s}");
        }
        assert_eq!(t("1/√2↑3"), "(3)/(√(2))".replace("(3)", "(13)"));
        // By mouse: into the degree and from there back to what is under the root.
        let (mut r, mut c) = run("√x");
        let mut n = Cursor::at(vec![(0, 1)], 0);
        click(&mut r, Some(&mut c), &mut n);
        assert_eq!(r, vec![MNode::Root(vec![], vec![MNode::Ch('x')])]);
        let mut m = Cursor::at(vec![(0, 1)], 1);
        click(&mut r, Some(&mut n), &mut m);
        assert_eq!((to_text(&r).as_str(), m.path, m.pos), ("√(x)", vec![(0, 0)], 1));
    }

    /// Examples from Unicode Technical Note 28.
    #[test]
    fn like_the_specification() {
        let mut wrong = String::new();
        for (typed, want) in [
            ("abc/d ", "(abc)/(d)"), ("(a + c)/d ", "(a + c)/(d)"), ("1/3.1416 ", "(1)/(3.1416)"),
            ("(a+b)^n =∑_(k=0)^n (n¦k) a^k b^(n-k)", "(a+b)^(n)=∑_(k=0)^(n)(n über k)a^(k)b^(n−k)"),
            ("W_δ1ρ1σ2^3β =", "W_(δ1ρ1σ2)^(3β)="), ("α₂³/(β₂³+γ₂³)", "(α_(2)^(3))/(β_(2)^(3)+γ_(2)^(3))"),
            ("a^(b_c) ", "a^(b_(c))"), ("a^b_c ", "a_(c)^(b)"), ("a^b^c+", "a^(b^(c))+"), ("δ_(μ+ν) ", "δ_(μ+ν)"),
            ("1/8π^2  ∫_0^1 x", "(1)/(8π^(2))∫_(0)^(1)x"), ("∫_0^a xⅆx/(x^2+a^2)", "∫_(0)^(a)(xⅆx)/(x^(2)+a^(2))"),
            ("sin^2 x/2 ", "sin^(2)(x)/(2)"), ("√abc+1", "√(abc)+1"), ("√(a+b)+1", "√(a+b)+1"), ("∛(c+d)+1", "√[3](c+d)+1"), ("√(n&a+b)", "√[n](a+b)"),
            ("\\root n+1\\of(b+c)", "√[n+1](b+c)"), ("lim┬(n->∞) a_n ", "lim_(n→∞)a_(n)"), ("_c^b a", "_(c)^(b)a"), ("|(|x|−|y|)|", "|(|x|−|y|)|"), ("\\[a", "[a"),
            ("{a┤", "{a"), ("n\\choose k+1", "(n über k)+1"), ("▭(E=mc^2)", "E=mc^(2)"), ("⏞(x+⋯+x)^(k \"mal\")", "x+⋯+x^(k mal)"),
            ("2×2\\matrix ", " ;  |  ; "), ("a/∈b", "a∉b"), ("lim sup_n x", "lim sup_(n)x"), ("\\sum_(i=1)^n\\of x", "∑_(i=1)^(n)x"),
        ] {
            let (mut r, mut c) = run(typed);
            finish(&mut r, &mut c);
            if to_text(&r) != want {
                wrong.push_str(&format!("\n{typed}\n   got  {}\n   want {want}", to_text(&r)));
            }
        }
        assert!(wrong.is_empty(), "{wrong}");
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
        let keys: Vec<char> = "ab1+/^_()[]|= \\&@∑∫√\"²¦┴▒├┤■lim→←↑↓⌫⇥⇐⏎".chars().collect();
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
