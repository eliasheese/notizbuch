//! Rechnen in Tabellen: eine Zelle mit „=“ am Anfang zeigt ihr Ergebnis, z. B. „=A1+B2“ oder
//! „=SUMME(A1:A3)“. Spalten heißen A, B, C …, Zeilen 1, 2, 3 ….

use crate::math::format_number;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

pub type Cells = [Vec<String>];

pub fn is_formula(cell: &str) -> bool {
    cell.len() > 1 && cell.starts_with('=')
}

/// Was die Zelle anzeigt: das Ergebnis einer Formel, sonst ihr Text.
pub fn display(cells: &Cells, r: usize, c: usize) -> String {
    let text = &cells[r][c];
    if !is_formula(text) {
        return text.clone();
    }
    let mut open = vec![];
    // Während dieser Berechnung merkt sich jede Formelzelle ihr Ergebnis; sonst würde „=A1+A1“ in einer Kette
    // verdoppelt, bis die Anzeige einfriert.
    let outer = MEMO.with(|m| m.replace(Some(HashMap::new())));
    let v = cell(cells, r, c, &mut open);
    MEMO.with(|m| *m.borrow_mut() = outer);
    show(&v)
}

thread_local! {
    static MEMO: RefCell<Option<HashMap<(usize, usize), Val>>> = const { RefCell::new(None) };
    /// Zählt erkannte Kreisbezüge; ein Ergebnis, das auf einen traf, hängt vom Weg ab und wird nicht gemerkt.
    static CYCLES: Cell<u32> = const { Cell::new(0) };
}

/// Zahl in einer Zelle; „1.234,50 €“ zählt als 1234,5.
pub fn number(text: &str) -> Option<f64> {
    let t: String = text.chars().filter(|c| !c.is_whitespace() && *c != '€' && *c != '%').collect();
    let t = t.replace('−', "-");
    let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t };
    t.parse().ok()
}

/// A result: number, text, truth value or error (with the text it shows).
#[derive(Clone, Debug, PartialEq)]
enum Val {
    Num(f64),
    Text(String),
    Bool(bool),
    Empty,
    Err(&'static str),
}

fn show(v: &Val) -> String {
    match v {
        Val::Num(n) if n.is_finite() => format_number(*n),
        Val::Num(_) => "#ZAHL!".into(),
        Val::Text(t) => t.clone(),
        Val::Bool(b) => if *b { "WAHR" } else { "FALSCH" }.into(),
        Val::Empty => String::new(),
        Val::Err(e) => (*e).into(),
    }
}

/// The value of a cell: a formula is worked out, anything else is a number if it reads like one, else text.
fn cell(cells: &Cells, r: usize, c: usize, open: &mut Vec<(usize, usize)>) -> Val {
    let Some(text) = cells.get(r).and_then(|x| x.get(c)) else { return Val::Err("#BEZUG!") };
    let t = text.trim();
    if t.is_empty() {
        return Val::Empty;
    }
    let t = &no_dollars(t);
    let Some(formula) = t.strip_prefix('=').filter(|f| !f.trim().is_empty()) else {
        return match number(t) {
            Some(n) => Val::Num(n),
            None => Val::Text(text.clone()),
        };
    };
    // Cycles (A1 refers to itself) and endless chains end here.
    if open.contains(&(r, c)) || open.len() > 50 {
        CYCLES.with(|n| n.set(n.get() + 1));
        return Val::Err("#Fehler");
    }
    if let Some(v) = MEMO.with(|m| m.borrow().as_ref().and_then(|m| m.get(&(r, c)).cloned())) {
        return v;
    }
    let cycles = CYCLES.with(|n| n.get());
    open.push((r, c));
    let v = Parser { s: formula.chars().collect(), i: 0, cells, open }.run();
    open.pop();
    if CYCLES.with(|n| n.get()) == cycles {
        MEMO.with(|m| {
            if let Some(m) = m.borrow_mut().as_mut() {
                m.insert((r, c), v.clone());
            }
        });
    }
    v
}

#[derive(Clone, Debug)]
enum Arg {
    One(Val),
    Range(Vec<Val>, usize),
}

struct Parser<'a> {
    s: Vec<char>,
    i: usize,
    cells: &'a Cells,
    open: &'a mut Vec<(usize, usize)>,
}

fn num_of(v: &Val) -> Result<f64, &'static str> {
    match v {
        Val::Num(n) => Ok(*n),
        Val::Bool(b) => Ok(*b as u8 as f64),
        Val::Empty => Ok(0.0),
        Val::Text(t) => number(t).ok_or("#WERT!"),
        Val::Err(e) => Err(e),
    }
}

fn text_of(v: &Val) -> String {
    match v {
        Val::Empty => String::new(),
        v => show(v),
    }
}

fn truth(v: &Val) -> Result<bool, &'static str> {
    match v {
        Val::Bool(b) => Ok(*b),
        Val::Text(t) if t.eq_ignore_ascii_case("wahr") => Ok(true),
        Val::Text(t) if t.eq_ignore_ascii_case("falsch") => Ok(false),
        v => num_of(v).map(|n| n != 0.0),
    }
}

impl<'a> Parser<'a> {
    fn run(mut self) -> Val {
        let v = self.compare();
        self.skip();
        if self.i < self.s.len() {
            return Val::Err("#Fehler");
        }
        v
    }

    fn skip(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn compare(&mut self) -> Val {
        let mut l = self.concat();
        loop {
            self.skip();
            let two: String = self.s[self.i.min(self.s.len())..].iter().take(2).collect();
            let (op, n) = if two == "<=" || two == ">=" || two == "<>" { (two.as_str(), 2) } else { match self.s.get(self.i) { Some('<') => ("<", 1), Some('>') => (">", 1), Some('=') => ("=", 1), _ => return l } };
            let op = op.to_string();
            self.i += n;
            let r = self.concat();
            l = compare(&l, &r, &op);
        }
    }

    fn concat(&mut self) -> Val {
        let mut l = self.add();
        while self.eat('&') {
            let r = self.add();
            l = match (&l, &r) {
                (Val::Err(e), _) | (_, Val::Err(e)) => Val::Err(e),
                _ => Val::Text(format!("{}{}", text_of(&l), text_of(&r))),
            };
        }
        l
    }

    fn add(&mut self) -> Val {
        let mut l = self.mul();
        loop {
            let plus = if self.eat('+') { true } else if self.eat('-') { false } else { return l };
            let r = self.mul();
            l = arith(&l, &r, |a, b| if plus { a + b } else { a - b });
        }
    }

    fn mul(&mut self) -> Val {
        let mut l = self.power();
        loop {
            let times = if self.eat('*') { true } else if self.eat('/') { false } else { return l };
            let r = self.power();
            l = if !times && num_of(&r) == Ok(0.0) { Val::Err("#DIV/0!") } else { arith(&l, &r, |a, b| if times { a * b } else { a / b }) };
        }
    }

    fn power(&mut self) -> Val {
        let l = self.unary();
        if self.eat('^') {
            let r = self.power();
            return arith(&l, &r, f64::powf);
        }
        l
    }

    fn unary(&mut self) -> Val {
        if self.eat('-') {
            return match num_of(&self.unary()) {
                Ok(n) => Val::Num(-n),
                Err(e) => Val::Err(e),
            };
        }
        if self.eat('+') {
            return self.unary();
        }
        let mut v = self.primary();
        while self.eat('%') {
            v = match num_of(&v) {
                Ok(n) => Val::Num(n / 100.0),
                Err(e) => Val::Err(e),
            };
        }
        v
    }

    fn primary(&mut self) -> Val {
        self.skip();
        let Some(&c) = self.s.get(self.i) else { return Val::Err("#Fehler") };
        if c == '(' {
            self.i += 1;
            let v = self.compare();
            return if self.eat(')') { v } else { Val::Err("#Fehler") };
        }
        if c == '"' {
            let mut t = String::new();
            self.i += 1;
            while let Some(&ch) = self.s.get(self.i) {
                self.i += 1;
                if ch == '"' {
                    if self.s.get(self.i) == Some(&'"') {
                        t.push('"');
                        self.i += 1;
                        continue;
                    }
                    return Val::Text(t);
                }
                t.push(ch);
            }
            return Val::Err("#Fehler");
        }
        if c.is_ascii_digit() || c == ',' || c == '.' {
            let start = self.i;
            while self.s.get(self.i).is_some_and(|c| c.is_ascii_digit() || *c == ',' || *c == '.') {
                self.i += 1;
            }
            let t: String = self.s[start..self.i].iter().collect();
            return t.replace(',', ".").parse().map(Val::Num).unwrap_or(Val::Err("#Fehler"));
        }
        if c.is_alphabetic() || c == '_' {
            let start = self.i;
            while self.s.get(self.i).is_some_and(|c| c.is_alphanumeric() || *c == '_' || *c == '.') {
                self.i += 1;
            }
            let name: String = self.s[start..self.i].iter().collect::<String>().to_uppercase();
            if self.s.get(self.i) == Some(&'(') {
                self.i += 1;
                return self.call(&name);
            }
            return match name.as_str() {
                "WAHR" | "TRUE" => Val::Bool(true),
                "FALSCH" | "FALSE" => Val::Bool(false),
                _ => self.reference(&name),
            };
        }
        Val::Err("#Fehler")
    }

    /// A cell (A1) or, with “:”, a range; a range alone gives its first cell.
    fn reference(&mut self, name: &str) -> Val {
        match self.range_of(name) {
            Some(Arg::One(v)) => v,
            Some(Arg::Range(v, _)) => v.into_iter().next().unwrap_or(Val::Empty),
            None => Val::Err("#NAME?"),
        }
    }

    fn range_of(&mut self, name: &str) -> Option<Arg> {
        let chars: Vec<char> = name.chars().collect();
        let (r, c, len) = reference(&chars)?;
        if len != chars.len() {
            return None;
        }
        if self.s.get(self.i) == Some(&':') {
            let save = self.i;
            self.i += 1;
            let start = self.i;
            while self.s.get(self.i).is_some_and(|c| c.is_alphanumeric()) {
                self.i += 1;
            }
            let second: Vec<char> = self.s[start..self.i].iter().collect::<String>().to_uppercase().chars().collect();
            let Some((r2, c2, l2)) = reference(&second).filter(|x| x.2 == second.len()) else {
                self.i = save;
                return None;
            };
            let (r1, r2) = (r.min(r2), r.max(r2).min(self.cells.len().saturating_sub(1)));
            let (c1, c2) = (c.min(c2), c.max(c2));
            let _ = l2;
            let mut out = vec![];
            for row in r1..=r2 {
                for col in c1..=c2 {
                    out.push(cell(self.cells, row, col, self.open));
                }
            }
            return Some(Arg::Range(out, c2 - c1 + 1));
        }
        Some(Arg::One(cell(self.cells, r, c, self.open)))
    }

    /// The arguments up to the closing bracket, separated by “;”.
    fn args(&mut self) -> Option<Vec<Arg>> {
        let mut out = vec![];
        if self.eat(')') {
            return Some(out);
        }
        loop {
            self.skip();
            // A range as an argument: keep it whole.
            let save = self.i;
            let mut name = String::new();
            while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric()) {
                name.push(self.s[self.i].to_ascii_uppercase());
                self.i += 1;
            }
            let ranged = self.s.get(self.i) == Some(&':');
            let arg = if ranged { self.range_of(&name) } else { None };
            match arg {
                Some(a) => out.push(a),
                None => {
                    self.i = save;
                    out.push(Arg::One(self.compare()));
                }
            }
            if self.eat(';') {
                continue;
            }
            return if self.eat(')') { Some(out) } else { None };
        }
    }

    fn call(&mut self, name: &str) -> Val {
        // WENN only works out the branch that is taken.
        let Some(args) = self.args() else { return Val::Err("#Fehler") };
        function(name, &args)
    }
}

fn compare(l: &Val, r: &Val, op: &str) -> Val {
    if let Val::Err(e) = l {
        return Val::Err(e);
    }
    if let Val::Err(e) = r {
        return Val::Err(e);
    }
    let ord = match (l, r) {
        (Val::Text(a), Val::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
        (Val::Text(_), _) => std::cmp::Ordering::Greater,
        (_, Val::Text(_)) => std::cmp::Ordering::Less,
        (a, b) => num_of(a).unwrap_or(0.0).partial_cmp(&num_of(b).unwrap_or(0.0)).unwrap_or(std::cmp::Ordering::Equal),
    };
    use std::cmp::Ordering::*;
    Val::Bool(match op {
        "=" => ord == Equal,
        "<>" => ord != Equal,
        "<" => ord == Less,
        ">" => ord == Greater,
        "<=" => ord != Greater,
        _ => ord != Less,
    })
}

fn arith(l: &Val, r: &Val, f: impl Fn(f64, f64) -> f64) -> Val {
    match (num_of(l), num_of(r)) {
        (Ok(a), Ok(b)) => Val::Num(f(a, b)),
        (Err(e), _) | (_, Err(e)) => Val::Err(e),
    }
}

/// A criterion of SUMMEWENN & Co.: “>5”, “<>x”, “=3” or a plain value.
fn matches(v: &Val, crit: &Val) -> bool {
    let c = text_of(crit);
    for op in ["<=", ">=", "<>", "<", ">", "="] {
        if let Some(rest) = c.strip_prefix(op) {
            let rhs = match number(rest) {
                Some(n) => Val::Num(n),
                None => Val::Text(rest.to_string()),
            };
            return compare(v, &rhs, op) == Val::Bool(true);
        }
    }
    let rhs = match crit {
        Val::Num(n) => Val::Num(*n),
        _ => match number(&c) {
            Some(n) => Val::Num(n),
            None => Val::Text(c),
        },
    };
    compare(v, &rhs, "=") == Val::Bool(true)
}

fn flat(args: &[Arg]) -> Vec<Val> {
    args.iter().flat_map(|a| match a { Arg::One(v) => vec![v.clone()], Arg::Range(v, _) => v.clone() }).collect()
}

/// Numbers of the arguments: from ranges only real numbers count, a single argument is converted.
fn numbers(args: &[Arg]) -> Result<Vec<f64>, &'static str> {
    let mut out = vec![];
    for a in args {
        match a {
            Arg::One(Val::Empty) => {}
            Arg::One(v) => out.push(num_of(v)?),
            Arg::Range(vs, _) => {
                for v in vs {
                    match v {
                        Val::Num(n) => out.push(*n),
                        Val::Err(e) => return Err(e),
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(out)
}

fn one(args: &[Arg], i: usize) -> Val {
    match args.get(i) {
        Some(Arg::One(v)) => v.clone(),
        Some(Arg::Range(v, _)) => v.first().cloned().unwrap_or(Val::Empty),
        None => Val::Err("#WERT!"),
    }
}

fn n(args: &[Arg], i: usize) -> Result<f64, &'static str> {
    num_of(&one(args, i))
}

fn function(name: &str, args: &[Arg]) -> Val {
    fn num(r: Result<f64, &'static str>) -> Val {
        match r {
            Ok(v) => Val::Num(v),
            Err(e) => Val::Err(e),
        }
    }
    let nums = || numbers(args);
    let name = match name {
        "SUM" => "SUMME",
        "AVERAGE" => "MITTELWERT",
        "COUNT" => "ANZAHL",
        "COUNTA" => "ANZAHL2",
        "IF" => "WENN",
        "AND" => "UND",
        "OR" => "ODER",
        "NOT" => "NICHT",
        "ROUND" => "RUNDEN",
        "ROUNDUP" => "AUFRUNDEN",
        "ROUNDDOWN" => "ABRUNDEN",
        "INT" => "GANZZAHL",
        "SQRT" => "WURZEL",
        "POWER" => "POTENZ",
        "MOD" => "REST",
        "PRODUCT" => "PRODUKT",
        "SUMIF" => "SUMMEWENN",
        "COUNTIF" => "ZÄHLENWENN",
        "AVERAGEIF" => "MITTELWERTWENN",
        "IFERROR" => "WENNFEHLER",
        "LEN" => "LÄNGE",
        "UPPER" => "GROSS",
        "LOWER" => "KLEIN",
        "LEFT" => "LINKS",
        "RIGHT" => "RECHTS",
        "MID" => "TEIL",
        "CONCATENATE" | "CONCAT" | "TEXTVERKETTEN" => "VERKETTEN",
        "TRIM" => "GLÄTTEN",
        "VLOOKUP" => "SVERWEIS",
        "STDEV" | "STABW.S" => "STABW",
        "VAR" | "VARIANZ.S" | "VAR.S" => "VARIANZ",
        "LARGE" => "KGRÖSSTE",
        "SMALL" => "KKLEINSTE",
        "SIGN" => "VORZEICHEN",
        "LOG" => "LOG10",
        n => n,
    };
    match name {
        "SUMME" => nums().map(|v| Val::Num(v.iter().sum())).unwrap_or_else(Val::Err),
        "MITTELWERT" => match nums() {
            Ok(v) if !v.is_empty() => Val::Num(v.iter().sum::<f64>() / v.len() as f64),
            Ok(_) => Val::Err("#DIV/0!"),
            Err(e) => Val::Err(e),
        },
        "MIN" | "MAX" => match nums() {
            Ok(v) if !v.is_empty() => Val::Num(v.into_iter().reduce(if name == "MIN" { f64::min } else { f64::max }).unwrap_or(0.0)),
            Ok(_) => Val::Num(0.0),
            Err(e) => Val::Err(e),
        },
        "ANZAHL" => Val::Num(flat(args).iter().filter(|v| matches!(v, Val::Num(_))).count() as f64),
        "ANZAHL2" => Val::Num(flat(args).iter().filter(|v| !matches!(v, Val::Empty)).count() as f64),
        "PRODUKT" => nums().map(|v| Val::Num(v.iter().product())).unwrap_or_else(Val::Err),
        "MEDIAN" => match nums() {
            Ok(mut v) if !v.is_empty() => {
                v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let m = v.len() / 2;
                Val::Num(if v.len() % 2 == 1 { v[m] } else { (v[m - 1] + v[m]) / 2.0 })
            }
            Ok(_) => Val::Err("#ZAHL!"),
            Err(e) => Val::Err(e),
        },
        "VARIANZ" | "STABW" => match nums() {
            Ok(v) if v.len() > 1 => {
                let mean = v.iter().sum::<f64>() / v.len() as f64;
                let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (v.len() - 1) as f64;
                Val::Num(if name == "VARIANZ" { var } else { var.sqrt() })
            }
            Ok(_) => Val::Err("#DIV/0!"),
            Err(e) => Val::Err(e),
        },
        "KGRÖSSTE" | "KKLEINSTE" => {
            let k = n(args, 1).unwrap_or(0.0) as usize;
            match numbers(&args[..1.min(args.len())]) {
                Ok(mut v) if k >= 1 && k <= v.len() => {
                    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                    Val::Num(if name == "KKLEINSTE" { v[k - 1] } else { v[v.len() - k] })
                }
                Ok(_) => Val::Err("#ZAHL!"),
                Err(e) => Val::Err(e),
            }
        }
        "RUNDEN" | "AUFRUNDEN" | "ABRUNDEN" => match (n(args, 0), if args.len() > 1 { n(args, 1) } else { Ok(0.0) }) {
            (Ok(x), Ok(d)) => {
                let f = 10f64.powi(d as i32);
                let y = x * f;
                // Rounding away from zero at .5, like the spreadsheet does.
                let r = match name {
                    "RUNDEN" => (y.abs() + 0.5 + 1e-9).floor() * y.signum(),
                    "AUFRUNDEN" => y.abs().ceil() * y.signum(),
                    _ => y.abs().floor() * y.signum(),
                };
                Val::Num(r / f)
            }
            (Err(e), _) | (_, Err(e)) => Val::Err(e),
        },
        "GANZZAHL" => num(n(args, 0).map(f64::floor)),
        "ABS" => num(n(args, 0).map(f64::abs)),
        "VORZEICHEN" => num(n(args, 0).map(|x| if x == 0.0 { 0.0 } else { x.signum() })),
        "WURZEL" => match n(args, 0) {
            Ok(x) if x >= 0.0 => Val::Num(x.sqrt()),
            Ok(_) => Val::Err("#ZAHL!"),
            Err(e) => Val::Err(e),
        },
        "POTENZ" => match (n(args, 0), n(args, 1)) {
            (Ok(a), Ok(b)) => Val::Num(a.powf(b)),
            (Err(e), _) | (_, Err(e)) => Val::Err(e),
        },
        "REST" => match (n(args, 0), n(args, 1)) {
            (Ok(_), Ok(b)) if b == 0.0 => Val::Err("#DIV/0!"),
            (Ok(a), Ok(b)) => Val::Num(a - b * (a / b).floor()),
            (Err(e), _) | (_, Err(e)) => Val::Err(e),
        },
        "PI" => Val::Num(std::f64::consts::PI),
        "EXP" => num(n(args, 0).map(f64::exp)),
        "LN" => match n(args, 0) {
            Ok(x) if x > 0.0 => Val::Num(x.ln()),
            Ok(_) => Val::Err("#ZAHL!"),
            Err(e) => Val::Err(e),
        },
        "LOG10" => match n(args, 0) {
            Ok(x) if x > 0.0 => Val::Num(x.log10()),
            Ok(_) => Val::Err("#ZAHL!"),
            Err(e) => Val::Err(e),
        },
        "SIN" => num(n(args, 0).map(f64::sin)),
        "COS" => num(n(args, 0).map(f64::cos)),
        "TAN" => num(n(args, 0).map(f64::tan)),
        "WENN" => match truth(&one(args, 0)) {
            Ok(true) => if args.len() > 1 { one(args, 1) } else { Val::Bool(true) },
            Ok(false) => if args.len() > 2 { one(args, 2) } else { Val::Bool(false) },
            Err(e) => Val::Err(e),
        },
        "UND" | "ODER" => {
            let mut all = name == "UND";
            for v in flat(args) {
                match truth(&v) {
                    Ok(b) => all = if name == "UND" { all && b } else { all || b },
                    Err(e) => return Val::Err(e),
                }
            }
            Val::Bool(all)
        }
        "NICHT" => truth(&one(args, 0)).map(|b| Val::Bool(!b)).unwrap_or_else(Val::Err),
        "WENNFEHLER" => match one(args, 0) {
            Val::Err(_) => one(args, 1),
            v => v,
        },
        "ISTZAHL" => Val::Bool(matches!(one(args, 0), Val::Num(_))),
        "ISTTEXT" => Val::Bool(matches!(one(args, 0), Val::Text(_))),
        "ISTLEER" => Val::Bool(matches!(one(args, 0), Val::Empty)),
        "ISTFEHLER" => Val::Bool(matches!(one(args, 0), Val::Err(_))),
        "SUMMEWENN" | "ZÄHLENWENN" | "MITTELWERTWENN" => {
            let Some(Arg::Range(range, _)) = args.first() else { return Val::Err("#WERT!") };
            let crit = one(args, 1);
            let sums = match args.get(2) {
                Some(Arg::Range(v, _)) => v.clone(),
                _ => range.clone(),
            };
            let hits: Vec<f64> = range.iter().zip(sums.iter()).filter(|(v, _)| matches(v, &crit)).filter_map(|(_, s)| if let Val::Num(x) = s { Some(*x) } else { None }).collect();
            match name {
                "ZÄHLENWENN" => Val::Num(range.iter().filter(|v| matches(v, &crit)).count() as f64),
                "SUMMEWENN" => Val::Num(hits.iter().sum()),
                _ if hits.is_empty() => Val::Err("#DIV/0!"),
                _ => Val::Num(hits.iter().sum::<f64>() / hits.len() as f64),
            }
        }
        "LÄNGE" => Val::Num(text_of(&one(args, 0)).chars().count() as f64),
        "GROSS" => Val::Text(text_of(&one(args, 0)).to_uppercase()),
        "KLEIN" => Val::Text(text_of(&one(args, 0)).to_lowercase()),
        "GLÄTTEN" => Val::Text(text_of(&one(args, 0)).split_whitespace().collect::<Vec<_>>().join(" ")),
        "LINKS" | "RECHTS" => {
            let t: Vec<char> = text_of(&one(args, 0)).chars().collect();
            let k = if args.len() > 1 { n(args, 1).unwrap_or(1.0).max(0.0) as usize } else { 1 }.min(t.len());
            Val::Text(if name == "LINKS" { t[..k].iter().collect() } else { t[t.len() - k..].iter().collect() })
        }
        "TEIL" => {
            let t: Vec<char> = text_of(&one(args, 0)).chars().collect();
            match (n(args, 1), n(args, 2)) {
                (Ok(a), Ok(l)) if a >= 1.0 && l >= 0.0 => Val::Text(t.iter().skip(a as usize - 1).take(l as usize).collect()),
                _ => Val::Err("#WERT!"),
            }
        }
        "VERKETTEN" => Val::Text(flat(args).iter().map(text_of).collect()),
        "SVERWEIS" => {
            let Some(Arg::Range(range, width)) = args.get(1) else { return Val::Err("#WERT!") };
            let key = one(args, 0);
            let col = n(args, 2).unwrap_or(0.0) as usize;
            if col < 1 || col > *width {
                return Val::Err("#BEZUG!");
            }
            let exact = args.get(3).map_or(false, |_| truth(&one(args, 3)) == Ok(false));
            let mut best: Option<usize> = None;
            for (row, chunk) in range.chunks(*width).enumerate() {
                let first = &chunk[0];
                if compare(first, &key, "=") == Val::Bool(true) {
                    return chunk[col - 1].clone();
                }
                if !exact && compare(first, &key, "<=") == Val::Bool(true) && !matches!(first, Val::Empty) {
                    best = Some(row);
                }
            }
            match best {
                Some(row) => range[row * *width + col - 1].clone(),
                None => Val::Err("#NV"),
            }
        }
        "INDEX" => {
            let Some(Arg::Range(range, width)) = args.first() else { return Val::Err("#WERT!") };
            let row = n(args, 1).unwrap_or(1.0) as usize;
            let col = if args.len() > 2 { n(args, 2).unwrap_or(1.0) as usize } else { 1 };
            let rows = range.len() / (*width).max(1);
            if row < 1 || row > rows || col < 1 || col > *width {
                Val::Err("#BEZUG!")
            } else {
                range[(row - 1) * *width + col - 1].clone()
            }
        }
        "ZEILEN" => match args.first() {
            Some(Arg::Range(v, w)) => Val::Num((v.len() / (*w).max(1)) as f64),
            _ => Val::Num(1.0),
        },
        "SPALTEN" => match args.first() {
            Some(Arg::Range(_, w)) => Val::Num(*w as f64),
            _ => Val::Num(1.0),
        },
        _ => Val::Err("#NAME?"),
    }
}

/// „AB12“ am Anfang: (Zeile, Spalte, Länge).
fn reference(s: &[char]) -> Option<(usize, usize, usize)> {
    let letters = s.iter().take_while(|c| c.is_ascii_uppercase()).count();
    let digits = s[letters..].iter().take_while(|c| c.is_ascii_digit()).count();
    if !(1..=2).contains(&letters) || !(1..=4).contains(&digits) {
        return None;
    }
    let col = s[..letters].iter().fold(0, |n, c| n * 26 + (*c as usize - 'A' as usize + 1)) - 1;
    let row: usize = s[letters..letters + digits].iter().collect::<String>().parse().ok()?;
    Some((row.checked_sub(1)?, col, letters + digits))
}

/// Names of the number formats for formula results.
pub const NUMBER_FORMATS: [&str; 7] = ["Standard", "Ganze Zahl", "2 Dezimalstellen", "Tausendertrennung, 2 Dezimalstellen", "Währung (€)", "Prozent", "Prozent, 1 Dezimalstelle"];

fn group(int: &str) -> String {
    let digits: Vec<char> = int.chars().collect();
    let mut out = String::new();
    for (i, c) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(*c);
    }
    out
}

/// A number of a formula written in the format chosen for its cell (other text stays).
pub fn format_as(shown: &str, fmt: u8) -> String {
    if fmt == 0 {
        return shown.to_string();
    }
    let Some(v) = number(shown) else { return shown.to_string() };
    let fixed = |x: f64, d: usize, thousands: bool| {
        let s = format!("{:.*}", d, x.abs());
        let (i, f) = s.split_once('.').map_or((s.as_str(), ""), |(a, b)| (a, b));
        let i = if thousands { group(i) } else { i.to_string() };
        let sign = if x < 0.0 && s.chars().any(|c| c.is_ascii_digit() && c != '0') { "-" } else { "" };
        if f.is_empty() { format!("{sign}{i}") } else { format!("{sign}{i},{f}") }
    };
    match fmt {
        1 => fixed(v, 0, false),
        2 => fixed(v, 2, false),
        3 => fixed(v, 2, true),
        4 => format!("{} €", fixed(v, 2, true)),
        5 => format!("{} %", fixed(v * 100.0, 0, false)),
        _ => format!("{} %", fixed(v * 100.0, 1, false)),
    }
}

/// Removes the `$` of absolute references (outside of text in quotes).
fn no_dollars(s: &str) -> String {
    let mut quoted = false;
    s.chars().filter(|c| {
        if *c == '"' {
            quoted = !quoted;
        }
        quoted || *c != '$'
    }).collect()
}

/// A formula copied `dr` rows and `dc` columns away: its relative references move along, `$A$1` stays.
pub fn shift_formula(f: &str, dr: isize, dc: isize) -> String {
    let s: Vec<char> = f.chars().collect();
    let mut out = String::new();
    let (mut i, mut quoted) = (0, false);
    while i < s.len() {
        let c = s[i];
        if c == '"' {
            quoted = !quoted;
        }
        let prev_alnum = i > 0 && (s[i - 1].is_alphanumeric() || s[i - 1] == '_' || s[i - 1] == '.');
        if !quoted && !prev_alnum && (c == '$' || c.is_ascii_alphabetic()) {
            let mut j = i;
            let abs_col = s[j] == '$';
            if abs_col {
                j += 1;
            }
            let l0 = j;
            while j < s.len() && s[j].is_ascii_alphabetic() {
                j += 1;
            }
            let letters: String = s[l0..j].iter().collect::<String>().to_uppercase();
            let abs_row = j < s.len() && s[j] == '$';
            if abs_row {
                j += 1;
            }
            let d0 = j;
            while j < s.len() && s[j].is_ascii_digit() {
                j += 1;
            }
            let digits: String = s[d0..j].iter().collect();
            let after_ok = j >= s.len() || !(s[j].is_alphanumeric() || s[j] == '(' || s[j] == '_');
            if (1..=2).contains(&letters.len()) && !digits.is_empty() && after_ok {
                let col = letters.chars().fold(0isize, |n, c| n * 26 + (c as isize - 'A' as isize + 1)) - 1;
                let row: isize = digits.parse::<isize>().unwrap_or(1) - 1;
                let col = if abs_col { col } else { (col + dc).max(0) };
                let row = if abs_row { row } else { (row + dr).max(0) };
                let name = if col >= 26 { format!("{}{}", (b'A' + (col / 26 - 1) as u8) as char, (b'A' + (col % 26) as u8) as char) } else { ((b'A' + col as u8) as char).to_string() };
                out.push_str(&format!("{}{}{}{}", if abs_col { "$" } else { "" }, name, if abs_row { "$" } else { "" }, row + 1));
                i = j;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Functions with their notation and a short explanation, for the hints while typing.
pub const HELP: &[(&str, &str, &str)] = &[
    ("SUMME", "SUMME(Bereich)", "Zählt alle Zahlen zusammen"),
    ("MITTELWERT", "MITTELWERT(Bereich)", "Durchschnitt der Zahlen"),
    ("MIN", "MIN(Bereich)", "Kleinste Zahl"),
    ("MAX", "MAX(Bereich)", "Größte Zahl"),
    ("ANZAHL", "ANZAHL(Bereich)", "Wie viele Zahlen"),
    ("ANZAHL2", "ANZAHL2(Bereich)", "Wie viele nicht leere Zellen"),
    ("PRODUKT", "PRODUKT(Bereich)", "Zahlen miteinander malnehmen"),
    ("MEDIAN", "MEDIAN(Bereich)", "Mittlerer Wert"),
    ("STABW", "STABW(Bereich)", "Standardabweichung"),
    ("VARIANZ", "VARIANZ(Bereich)", "Varianz"),
    ("KGRÖSSTE", "KGRÖSSTE(Bereich; k)", "Die k-größte Zahl"),
    ("KKLEINSTE", "KKLEINSTE(Bereich; k)", "Die k-kleinste Zahl"),
    ("SUMMEWENN", "SUMMEWENN(Bereich; Kriterium; Summenbereich)", "Addiert, wo das Kriterium passt"),
    ("ZÄHLENWENN", "ZÄHLENWENN(Bereich; Kriterium)", "Zählt, wo das Kriterium passt"),
    ("MITTELWERTWENN", "MITTELWERTWENN(Bereich; Kriterium; Mittelbereich)", "Durchschnitt, wo das Kriterium passt"),
    ("RUNDEN", "RUNDEN(Zahl; Stellen)", "Auf Stellen runden"),
    ("AUFRUNDEN", "AUFRUNDEN(Zahl; Stellen)", "Nach oben runden"),
    ("ABRUNDEN", "ABRUNDEN(Zahl; Stellen)", "Nach unten runden"),
    ("GANZZAHL", "GANZZAHL(Zahl)", "Nachkommastellen abschneiden (abrunden)"),
    ("ABS", "ABS(Zahl)", "Betrag ohne Vorzeichen"),
    ("WURZEL", "WURZEL(Zahl)", "Quadratwurzel"),
    ("POTENZ", "POTENZ(Basis; Exponent)", "Hochzahl"),
    ("REST", "REST(Zahl; Teiler)", "Rest der Division"),
    ("PI", "PI()", "Kreiszahl"),
    ("EXP", "EXP(Zahl)", "e hoch Zahl"),
    ("LN", "LN(Zahl)", "Natürlicher Logarithmus"),
    ("LOG10", "LOG10(Zahl)", "Logarithmus zur Basis 10"),
    ("SIN", "SIN(Winkel)", "Sinus (Bogenmaß)"),
    ("COS", "COS(Winkel)", "Kosinus (Bogenmaß)"),
    ("TAN", "TAN(Winkel)", "Tangens (Bogenmaß)"),
    ("WENN", "WENN(Bedingung; dann; sonst)", "Wählt je nach Bedingung"),
    ("UND", "UND(a; b; …)", "Wahr, wenn alles stimmt"),
    ("ODER", "ODER(a; b; …)", "Wahr, wenn etwas stimmt"),
    ("NICHT", "NICHT(a)", "Kehrt wahr und falsch um"),
    ("WENNFEHLER", "WENNFEHLER(Wert; Ersatz)", "Ersatz, falls ein Fehler entsteht"),
    ("LÄNGE", "LÄNGE(Text)", "Anzahl Zeichen"),
    ("GROSS", "GROSS(Text)", "In Großbuchstaben"),
    ("KLEIN", "KLEIN(Text)", "In Kleinbuchstaben"),
    ("GLÄTTEN", "GLÄTTEN(Text)", "Überzählige Leerzeichen entfernen"),
    ("LINKS", "LINKS(Text; n)", "Die ersten n Zeichen"),
    ("RECHTS", "RECHTS(Text; n)", "Die letzten n Zeichen"),
    ("TEIL", "TEIL(Text; Start; n)", "n Zeichen ab Start"),
    ("VERKETTEN", "VERKETTEN(a; b; …)", "Texte aneinanderhängen"),
    ("SVERWEIS", "SVERWEIS(Suche; Bereich; Spalte)", "Sucht in der ersten Spalte, liefert eine andere"),
    ("INDEX", "INDEX(Bereich; Zeile; Spalte)", "Wert an einer Stelle des Bereichs"),
    ("ZEILEN", "ZEILEN(Bereich)", "Anzahl Zeilen"),
    ("SPALTEN", "SPALTEN(Bereich)", "Anzahl Spalten"),
];

/// Functions whose name starts with the letters typed at the end of `text` (a formula being written).
pub fn hints(text: &str, cursor: usize) -> Option<(usize, Vec<&'static (&'static str, &'static str, &'static str)>)> {
    if !text.starts_with('=') {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let end = cursor.min(chars.len());
    let mut start = end;
    while start > 0 && (chars[start - 1].is_alphabetic() || chars[start - 1] == '.') {
        start -= 1;
    }
    if start == end || start == 0 || chars.get(end) == Some(&'(') {
        return None;
    }
    // A cell address such as A1 is no function name: the word has to start the name of a function.
    let word: String = chars[start..end].iter().collect::<String>().to_uppercase();
    if !matches!(chars[start - 1], '=' | '(' | ';' | ',' | '+' | '-' | '*' | '/' | '^' | '&' | '<' | '>' | ' ' | ':') {
        return None;
    }
    let found: Vec<_> = HELP.iter().filter(|(n, _, _)| n.starts_with(&word) && *n != word).take(6).collect();
    (!found.is_empty()).then_some((start, found))
}

/// Like a spreadsheet's status bar: for the numbers in a range of cells, "Summe … · Ø … · Anzahl …".
pub fn selection_summary(cells: &Cells, r0: usize, c0: usize, r1: usize, c1: usize) -> Option<String> {
    let mut nums = vec![];
    for r in r0..=r1.min(cells.len().saturating_sub(1)) {
        for c in c0..=c1.min(cells.get(r).map_or(0, |x| x.len()).saturating_sub(1)) {
            if let Some(v) = number(&display(cells, r, c)).filter(|v| v.is_finite()) {
                nums.push(v);
            }
        }
    }
    if nums.is_empty() {
        return None;
    }
    let sum: f64 = nums.iter().sum();
    let show = |v: f64| {
        let t = format!("{:.4}", (v * 10000.0).round() / 10000.0);
        t.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
    };
    Some(format!("Summe {} · Ø {} · Anzahl {}", show(sum), show(sum / nums.len() as f64), nums.len()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubling_chain_does_not_freeze() {
        // A1 = 1, A2 = A1+A1, … : without remembering results this would take 2^40 steps.
        let mut rows: Vec<Vec<String>> = vec![vec!["1".into()]];
        for r in 1..40 {
            rows.push(vec![format!("=A{r}+A{r}")]);
        }
        let t = std::time::Instant::now();
        assert_eq!(display(&rows, 39, 0), "549755813888");
        assert!(t.elapsed().as_secs() < 2);
    }

    #[test]
    fn cycles_stay_errors_with_results_remembered() {
        let t = table(&[&["=B1", "=A1"], &["=A1+1", "5"]]);
        assert_eq!(display(&t, 0, 0), "#Fehler");
        assert_eq!(display(&t, 1, 0), "#Fehler");
        assert_eq!(display(&t, 1, 1), "5");
    }

    use super::*;

    fn table(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }

    #[test]
    fn sums_and_references() {
        let t = table(&[&["Brot", "2,50"], &["Milch", "1.001,5 €"], &["Summe", "=SUMME(B1:B2)"], &["", "=b"], &["=B3*2", "=MITTELWERT(B1;B2)"]]);
        assert_eq!(display(&t, 2, 1), "1004");
        assert_eq!(display(&t, 4, 0), "2008");
        assert_eq!(display(&t, 4, 1), "502");
        assert!(display(&t, 3, 1).starts_with('#'));
        assert_eq!(display(&t, 0, 0), "Brot");
    }

    #[test]
    fn circles_end_with_an_error() {
        let t = table(&[&["=B1", "=A1"]]);
        assert_eq!(display(&t, 0, 0), "#Fehler");
    }

    #[test]
    fn excel_like_functions() {
        let t = table(&[
            &["Obst", "3", "a"],
            &["Brot", "5", "b"],
            &["Obst", "8", "c"],
            &["=SUMMEWENN(A1:A3;\"Obst\";B1:B3)", "=ZÄHLENWENN(A1:A3;\"Obst\")", "=WENN(B2>4;\"viel\";\"wenig\")"],
            &["=RUNDEN(2,345;2)", "=SVERWEIS(\"Brot\";A1:B3;2;FALSCH)", "=MEDIAN(B1:B3)"],
            &["=B1+B2*2", "=WENNFEHLER(1/0;\"nix\")", "=VERKETTEN(A1;\"-\";C1)"],
            &["=UND(B1>1;B2<9)", "=RUNDEN(-2,5;0)", "=MAX(B1:B3)-MIN(B1:B3)"],
            &["=ANZAHL2(A1:C3)", "=GROSS(A2)", "=ZÄHLENWENN(B1:B3;\">4\")"],
        ]);
        assert_eq!(display(&t, 3, 0), "11");
        assert_eq!(display(&t, 3, 1), "2");
        assert_eq!(display(&t, 3, 2), "viel");
        assert_eq!(display(&t, 4, 0), "2,35");
        assert_eq!(display(&t, 4, 1), "5");
        assert_eq!(display(&t, 4, 2), "5");
        assert_eq!(display(&t, 5, 0), "13");
        assert_eq!(display(&t, 5, 1), "nix");
        assert_eq!(display(&t, 5, 2), "Obst-a");
        assert_eq!(display(&t, 6, 0), "WAHR");
        assert_eq!(display(&t, 6, 1), "-3");
        assert_eq!(display(&t, 6, 2), "5");
        assert_eq!(display(&t, 7, 0), "9");
        assert_eq!(display(&t, 7, 1), "BROT");
        assert_eq!(display(&t, 7, 2), "2");
        assert_eq!(display(&table(&[&["=1/0"]]), 0, 0), "#DIV/0!");
        assert_eq!(display(&table(&[&["=2^3+10%"]]), 0, 0), "8,1");
    }

    #[test]
    fn shifting_and_formats() {
        assert_eq!(shift_formula("=A1+B$2*$C3+SUMME(A1:A3)", 1, 1), "=B2+C$2*$C4+SUMME(B2:B4)");
        assert_eq!(shift_formula("=\"A1\"&A1", 2, 0), "=\"A1\"&A3");
        assert_eq!(format_as("1234,5", 4), "1.234,50 €");
        assert_eq!(format_as("0,256", 5), "26 %");
        assert_eq!(format_as("0,256", 6), "25,6 %");
        assert_eq!(format_as("Text", 2), "Text");
        let t = table(&[&["2", "=$A$1*3"]]);
        assert_eq!(display(&t, 0, 1), "6");
    }

    #[test]
    fn typing_hints() {
        let (at, h) = hints("=SU", 3).unwrap();
        assert_eq!(at, 1);
        assert!(h.iter().any(|x| x.0 == "SUMME") && h.iter().any(|x| x.0 == "SUMMEWENN"));
        assert!(hints("=SUMME(", 7).is_none());
        assert!(hints("SU", 2).is_none());
        assert!(hints("=A1+WE", 6).unwrap().1.iter().any(|x| x.0 == "WENN"));
        assert!(hints("=ABC", 4).is_none());
        assert!(HELP.iter().all(|(n, syn, _)| syn.starts_with(n)));
    }

    #[test]
    fn summary_of_selection() {
        let t = table(&[&["1", "2,5", "x"], &["=A1+1", "", "4"]]);
        assert_eq!(selection_summary(&t, 0, 0, 1, 2).as_deref(), Some("Summe 9,5 · Ø 2,375 · Anzahl 4"));
        assert_eq!(selection_summary(&t, 0, 2, 0, 2), None);
    }
}
