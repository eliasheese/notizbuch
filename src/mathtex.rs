//! LaTeX in and out, MathML for the web export, and the catalogue of symbols and structures that
//! the `\name` input, its suggestions and the formula tab share.

use crate::math::{self, Deco, MNode, MatAlign, Row};
use crate::mathsyms::MORE;

pub const FUNCTIONS: [&str; 62] = [
    "arcsin", "arccos", "arctan", "arccot", "arsinh", "arcosh", "artanh", "sinh", "cosh", "tanh", "coth", "sin", "cos", "tan", "cot", "sec", "csc",
    "ln", "log", "lg", "exp", "lim", "max", "min", "sup", "inf", "det", "dim", "ker", "gcd", "ggT", "kgV", "arg", "deg", "mod", "limsup", "liminf",
    "arcsec", "arccsc", "arcsinh", "arccosh", "arctanh", "asin", "acos", "atan", "sech", "csch", "arcoth", "Pr", "hom", "lcm", "sgn", "erf", "grad", "rot",
    "div", "argmax", "argmin", "ess", "Im", "Re", "Var",
];

/// Recognised even when other letters stand directly in front, as in `xsin`.
pub const COMMON_FUNCTIONS: [&str; 22] = [
    "arcsin", "arccos", "arctan", "arccot", "arsinh", "arcosh", "artanh", "sinh", "cosh", "tanh", "coth", "sin", "cos", "tan", "cot", "ln", "log", "exp",
    "lim", "max", "min", "det",
];

/// Those LaTeX knows as commands.
const LATEX_FUNCTIONS: [&str; 33] = [
    "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "sin", "cos", "tan", "cot", "sec", "csc", "ln", "log", "lg", "exp", "lim", "max", "min",
    "sup", "inf", "det", "dim", "ker", "gcd", "arg", "deg", "Pr", "hom", "limsup", "liminf", "injlim",
];

/// Functions whose index stands underneath.
pub const LIMIT_FUNCTIONS: [&str; 14] = ["lim", "lim sup", "lim inf", "max", "min", "sup", "inf", "det", "gcd", "ggT", "lcm", "Pr", "argmax", "argmin"];

/// Arrows that grow with a text on them.
pub fn stretches(c: char) -> bool {
    matches!(c, '→' | '←' | '↔' | '⇒' | '⇐' | '⇔')
}

/// Accents, typed after their letter.
pub fn accent(name: &str) -> Option<Deco> {
    Some(match name {
        "hat" | "widehat" => Deco::Hat,
        "check" => Deco::Check,
        "tilde" | "widetilde" => Deco::Tilde,
        "acute" => Deco::Acute,
        "grave" => Deco::Grave,
        "dot" => Deco::Dot,
        "ddot" => Deco::DDot,
        "dddot" => Deco::DDDot,
        "breve" => Deco::Breve,
        "bar" | "Bar" => Deco::Bar,
        "ubar" => Deco::Under,
        "vec" | "rhvec" | "hvec" => Deco::Vec,
        "lvec" | "lhvec" => Deco::LVec,
        _ => return None,
    })
}

/// Brackets and alignment of the matrix commands.
pub fn matrix_kind(name: &str) -> Option<(char, char, MatAlign)> {
    Some(match name {
        "matrix" => (' ', ' ', MatAlign::Center),
        "pmatrix" => ('(', ')', MatAlign::Center),
        "bmatrix" => ('[', ']', MatAlign::Center),
        "Bmatrix" => ('{', '}', MatAlign::Center),
        "vmatrix" => ('|', '|', MatAlign::Center),
        "Vmatrix" => ('‖', '‖', MatAlign::Center),
        "cases" => ('{', ' ', MatAlign::Left),
        "eqarray" => (' ', ' ', MatAlign::Eq),
        _ => return None,
    })
}

pub type Group = (&'static str, &'static [(&'static str, char)]);

/// LaTeX names by group. Where a character has several names the first is written out.
pub const SYMBOLS: &[Group] = &[
    (
        "Grundlagen",
        &[
            ("pm", '±'), ("mp", '∓'), ("times", '×'), ("div", '÷'), ("cdot", '·'), ("ast", '∗'), ("infty", '∞'), ("neq", '≠'), ("ne", '≠'),
            ("approx", '≈'), ("leq", '≤'), ("le", '≤'), ("geq", '≥'), ("ge", '≥'), ("equiv", '≡'), ("sim", '∼'), ("simeq", '≃'), ("cong", '≅'),
            ("propto", '∝'), ("ll", '≪'), ("gg", '≫'), ("degree", '°'), ("partial", '∂'), ("nabla", '∇'), ("ldots", '…'), ("dots", '…'),
            ("cdots", '⋯'), ("vdots", '⋮'), ("ddots", '⋱'), ("prime", '′'), ("euro", '€'),
        ],
    ),
    (
        "Griechisch",
        &[
            ("alpha", 'α'), ("beta", 'β'), ("gamma", 'γ'), ("delta", 'δ'), ("varepsilon", 'ε'), ("epsilon", 'ϵ'), ("zeta", 'ζ'), ("eta", 'η'),
            ("theta", 'θ'), ("vartheta", 'ϑ'), ("iota", 'ι'), ("kappa", 'κ'), ("lambda", 'λ'), ("mu", 'μ'), ("nu", 'ν'), ("xi", 'ξ'), ("pi", 'π'),
            ("varpi", 'ϖ'), ("rho", 'ρ'), ("varrho", 'ϱ'), ("sigma", 'σ'), ("varsigma", 'ς'), ("tau", 'τ'), ("upsilon", 'υ'), ("varphi", 'φ'),
            ("phi", 'ϕ'), ("chi", 'χ'), ("psi", 'ψ'), ("omega", 'ω'), ("Gamma", 'Γ'), ("Delta", 'Δ'), ("Theta", 'Θ'), ("Lambda", 'Λ'), ("Xi", 'Ξ'),
            ("Pi", 'Π'), ("Sigma", 'Σ'), ("Upsilon", 'Υ'), ("Phi", 'Φ'), ("Psi", 'Ψ'), ("Omega", 'Ω'),
        ],
    ),
    (
        "Mengen und Logik",
        &[
            ("in", '∈'), ("notin", '∉'), ("ni", '∋'), ("subset", '⊂'), ("subseteq", '⊆'), ("supset", '⊃'), ("supseteq", '⊇'), ("cup", '∪'),
            ("cap", '∩'), ("setminus", '∖'), ("emptyset", '∅'), ("varnothing", '∅'), ("forall", '∀'), ("exists", '∃'), ("nexists", '∄'),
            ("neg", '¬'), ("lnot", '¬'), ("land", '∧'), ("wedge", '∧'), ("lor", '∨'), ("vee", '∨'), ("therefore", '∴'), ("because", '∵'),
            ("top", '⊤'), ("bot", '⊥'), ("perp", '⊥'), ("models", '⊨'), ("vdash", '⊢'), ("mid", '∣'), ("nmid", '∤'), ("parallel", '∥'),
            ("angle", '∠'), ("triangle", '△'), ("square", '□'), ("blacksquare", '■'),
        ],
    ),
    (
        "Pfeile",
        &[
            ("to", '→'), ("rightarrow", '→'), ("leftarrow", '←'), ("gets", '←'), ("leftrightarrow", '↔'), ("uparrow", '↑'), ("downarrow", '↓'),
            ("updownarrow", '↕'), ("Rightarrow", '⇒'), ("implies", '⇒'), ("Leftarrow", '⇐'), ("Leftrightarrow", '⇔'), ("iff", '⇔'),
            ("Uparrow", '⇑'), ("Downarrow", '⇓'), ("mapsto", '↦'), ("hookrightarrow", '↪'), ("rightharpoonup", '⇀'), ("rightleftharpoons", '⇌'),
            ("nearrow", '↗'), ("searrow", '↘'), ("swarrow", '↙'), ("nwarrow", '↖'),
        ],
    ),
    (
        "Operatoren",
        &[
            ("sum", '∑'), ("prod", '∏'), ("coprod", '∐'), ("int", '∫'), ("iint", '∬'), ("iiint", '∭'), ("oint", '∮'), ("bigcup", '⋃'),
            ("bigcap", '⋂'), ("bigvee", '⋁'), ("bigwedge", '⋀'), ("bigoplus", '⨁'), ("bigotimes", '⨂'), ("oplus", '⊕'), ("ominus", '⊖'),
            ("otimes", '⊗'), ("oslash", '⊘'), ("odot", '⊙'), ("circ", '∘'), ("bullet", '∙'), ("star", '⋆'), ("dagger", '†'), ("asymp", '≍'),
            ("prec", '≺'), ("succ", '≻'), ("doteq", '≐'),
        ],
    ),
    (
        "Buchstaben",
        &[
            ("R", 'ℝ'), ("N", 'ℕ'), ("Z", 'ℤ'), ("Q", 'ℚ'), ("C", 'ℂ'), ("P", 'ℙ'), ("ell", 'ℓ'), ("hbar", 'ℏ'), ("Re", 'ℜ'), ("Im", 'ℑ'),
            ("aleph", 'ℵ'), ("wp", '℘'), ("imath", 'ı'), ("jmath", 'ȷ'),
        ],
    ),
];

/// Names that only make sense while typing; LaTeX does not know them.
const ALIASES: &[(&str, &str)] = &[
    ("bruch", "\\frac{}{}"), ("wurzel", "\\sqrt{}"), ("root", "\\sqrt[]{}"), ("matrix", "\\begin{matrix} & \\\\ & \\end{matrix}"),
    ("pmatrix", "\\begin{pmatrix} & \\\\ & \\end{pmatrix}"), ("vmatrix", "\\begin{vmatrix} & \\\\ & \\end{vmatrix}"),
    ("Bmatrix", "\\begin{Bmatrix} & \\\\ & \\end{Bmatrix}"), ("Vmatrix", "\\begin{Vmatrix} & \\\\ & \\end{Vmatrix}"),
    ("eqarray", "\\begin{aligned} & \\\\ & \\end{aligned}"), ("cbrt", "\\sqrt[3]{}"), ("qdrt", "\\sqrt[4]{}"), ("acute", "\\acute{}"),
    ("grave", "\\grave{}"), ("dddot", "\\dddot{}"), ("lvec", "\\overleftarrow{}"), ("overbar", "\\bar{}"), ("underbar", "\\underline{}"),
    ("rect", "\\boxed{}"), ("choose", "\\binom{}{}"), ("atop", "\\begin{matrix} \\\\ \\end{matrix}"), ("above", "\\overset{}{}"),
    ("below", "\\underset{}{}"), ("lbrace", "\\{"), ("lbrack", "["), ("lfloor", "\\lfloor "), ("lceil", "\\lceil "), ("bra", "\\langle "),
    ("langle", "\\langle "), ("vert", "|"), ("Vert", "\\|"), ("vbar", "|"), ("quad", "\\quad "), ("emsp", "\\quad "), ("thinsp", "\\, "),
    ("medsp", "\\, "), ("thicksp", "\\, "), ("nbsp", "\\, "), ("ensp", "\\, "),
    ("bmatrix", "\\begin{bmatrix} & \\\\ & \\end{bmatrix}"), ("det2", "\\begin{vmatrix} & \\\\ & \\end{vmatrix}"),
    ("vector", "\\begin{pmatrix}\\\\\\\\\\end{pmatrix}"), ("cases", "\\begin{cases} & \\\\ & \\end{cases}"), ("abs", "\\left|\\right|"),
    ("norm", "\\left\\|\\right\\|"), ("floor", "\\left\\lfloor\\right\\rfloor"), ("ceil", "\\left\\lceil\\right\\rceil"),
    ("lim", "\\lim_{}\\placeholder "), ("limit", "\\lim_{}\\placeholder "), ("aligned", "\\begin{aligned} & \\\\ & \\end{aligned}"), ("xrightarrow", "\\xrightarrow{}"),
    ("summe", "\\sum_{}^{}\\placeholder "), ("integral", "\\int_{}^{}\\placeholder "), ("produkt", "\\prod_{}^{}\\placeholder "), ("frac", "\\frac{}{}"), ("sqrt", "\\sqrt{}"), ("binom", "\\binom{}{}"),
    ("text", "\\text{}"), ("hat", "\\hat{}"), ("check", "\\check{}"), ("tilde", "\\tilde{}"), ("bar", "\\bar{}"), ("vec", "\\vec{}"),
    ("dot", "\\dot{}"), ("ddot", "\\ddot{}"), ("breve", "\\breve{}"), ("underline", "\\underline{}"), ("overline", "\\bar{}"),
    ("boxed", "\\boxed{}"), ("cancel", "\\cancel{}"), ("overbrace", "\\overbrace{}^{}"), ("underbrace", "\\underbrace{}_{}"),
    ("overset", "\\overset{}{}"), ("underset", "\\underset{}{}"),
];

/// Structures for the ribbon: group, then (label, LaTeX with empty fields).
pub const STRUCTURES: &[(&str, &[(&str, &str)])] = &[
    ("Bruch", &[("Bruch", "\\frac{}{}"), ("Binomial", "\\binom{}{}"), ("Ableitung", "\\frac{d}{dx}"), ("Partielle Ableitung", "\\frac{\\partial}{\\partial x}")]),
    ("Skript", &[("Hochgestellt", "^{}"), ("Tiefgestellt", "_{}"), ("Beides", "_{}^{}"), ("x²", "x^{2}"), ("Isotop", "{}_{}^{}"), ("e hoch", "e^{}")]),
    ("Wurzel", &[("Quadratwurzel", "\\sqrt{}"), ("n-te Wurzel", "\\sqrt[]{}"), ("Kubikwurzel", "\\sqrt[3]{}")]),
    (
        "Integral",
        &[("Integral", "\\int \\placeholder "), ("Mit Grenzen", "\\int_{}^{}\\placeholder "), ("Doppelt", "\\iint_{}\\placeholder "), ("Dreifach", "\\iiint_{}\\placeholder "), ("Kontur", "\\oint_{}\\placeholder "), ("Stammfunktion", "\\left[\\right]_{}^{}")],
    ),
    (
        "Summe",
        &[("Summe", "\\sum_{}^{}\\placeholder "), ("Summe, unten", "\\sum_{}\\placeholder "), ("Produkt", "\\prod_{}^{}\\placeholder "), ("Vereinigung", "\\bigcup_{}^{}\\placeholder "), ("Schnitt", "\\bigcap_{}^{}\\placeholder "), ("Koprodukt", "\\coprod_{}^{}\\placeholder ")],
    ),
    (
        "Klammer",
        &[
            ("Rund", "\\left(\\right)"), ("Eckig", "\\left[\\right]"), ("Geschweift", "\\left\\{\\right\\}"), ("Betrag", "\\left|\\right|"),
            ("Norm", "\\left\\|\\right\\|"), ("Skalarprodukt", "\\left\\langle\\right\\rangle"), ("Abrunden", "\\left\\lfloor\\right\\rfloor"),
            ("Aufrunden", "\\left\\lceil\\right\\rceil"), ("Fälle", "\\begin{cases} & \\\\ & \\end{cases}"),
        ],
    ),
    (
        "Funktion",
        &[("Grenzwert", "\\lim_{}\\placeholder "), ("Sinus", "\\sin \\placeholder "), ("Kosinus", "\\cos \\placeholder "), ("Tangens", "\\tan \\placeholder "), ("Logarithmus", "\\log_{}\\placeholder "), ("Natürlicher Log.", "\\ln \\placeholder "), ("Maximum", "\\max_{}\\placeholder "), ("Minimum", "\\min_{}\\placeholder ")],
    ),
    (
        "Akzent",
        &[
            ("Dach", "\\hat{}"), ("Vektor", "\\vec{}"), ("Balken", "\\bar{}"), ("Tilde", "\\tilde{}"), ("Punkt", "\\dot{}"), ("Zwei Punkte", "\\ddot{}"),
            ("Unterstrichen", "\\underline{}"), ("Rahmen", "\\boxed{}"), ("Durchgestrichen", "\\cancel{}"), ("Klammer oben", "\\overbrace{}^{}"),
            ("Klammer unten", "\\underbrace{}_{}"), ("Darüber", "\\overset{}{}"), ("Darunter", "\\underset{}{}"), ("Pfeil mit Text", "\\xrightarrow{}"),
        ],
    ),
    (
        "Matrix",
        &[
            ("2 × 2", "\\begin{pmatrix} & \\\\ & \\end{pmatrix}"), ("3 × 3", "\\begin{pmatrix} & & \\\\ & & \\\\ & & \\end{pmatrix}"),
            ("Eckig 2 × 2", "\\begin{bmatrix} & \\\\ & \\end{bmatrix}"), ("Determinante", "\\begin{vmatrix} & \\\\ & \\end{vmatrix}"),
            ("Vektor (3)", "\\begin{pmatrix}\\\\\\\\\\end{pmatrix}"), ("Ohne Klammern", "\\begin{matrix} & \\\\ & \\end{matrix}"),
            ("Gleichungen", "\\begin{aligned} & \\\\ & \\end{aligned}"),
        ],
    ),
];

/// Ready-made formulas.
pub const GALLERY: &[(&str, &str)] = &[
    ("Mitternachtsformel", "x_{1,2}=\\frac{-b\\pm\\sqrt{b^{2}-4ac}}{2a}"),
    ("pq-Formel", "x_{1,2}=-\\frac{p}{2}\\pm\\sqrt{\\left(\\frac{p}{2}\\right)^{2}-q}"),
    ("Satz des Pythagoras", "a^{2}+b^{2}=c^{2}"),
    ("Eulersche Identität", "e^{i\\pi}+1=0"),
    ("Binomischer Lehrsatz", "\\left(x+y\\right)^{n}=\\sum_{k=0}^{n}\\binom{n}{k}x^{k}y^{n-k}"),
    ("Taylorreihe", "f\\left(x\\right)=\\sum_{n=0}^{\\infty}\\frac{f^{\\left(n\\right)}\\left(a\\right)}{n!}\\left(x-a\\right)^{n}"),
    ("Fourierreihe", "f\\left(x\\right)=\\frac{a_{0}}{2}+\\sum_{n=1}^{\\infty}\\left(a_{n}\\cos nx+b_{n}\\sin nx\\right)"),
    ("Ableitung", "f'\\left(x\\right)=\\lim_{h\\to 0}\\frac{f\\left(x+h\\right)-f\\left(x\\right)}{h}"),
    ("Gaußsches Integral", "\\int_{-\\infty}^{\\infty}e^{-x^{2}}dx=\\sqrt{\\pi}"),
    ("Kreisfläche", "A=\\pi r^{2}"),
    ("Normalverteilung", "f\\left(x\\right)=\\frac{1}{\\sigma\\sqrt{2\\pi}}e^{-\\frac{1}{2}\\left(\\frac{x-\\mu}{\\sigma}\\right)^{2}}"),
    ("Drehmatrix", "R=\\begin{pmatrix}\\cos\\varphi&-\\sin\\varphi\\\\\\sin\\varphi&\\cos\\varphi\\end{pmatrix}"),
    ("Schrödingergleichung", "i\\hbar\\frac{\\partial}{\\partial t}\\Psi=\\hat{H}\\Psi"),
    ("Energie und Masse", "E=mc^{2}"),
];

fn symbol(name: &str) -> Option<char> {
    SYMBOLS.iter().flat_map(|g| g.1).chain(MORE).find(|(n, _)| *n == name).map(|x| x.1)
}

/// What `\name` inserts, as LaTeX with empty fields.
static CUSTOM: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

/// Sets the user's own formula names (letters only); called whenever the settings change.
pub fn set_custom(keys: &[(String, String)]) {
    let ok: Vec<(String, String)> = keys.iter().filter(|(n, t)| !n.is_empty() && !t.trim().is_empty() && n.chars().all(|c| c.is_ascii_alphabetic())).cloned().collect();
    if let Ok(mut g) = CUSTOM.lock() {
        if *g != ok {
            *g = ok;
        }
    }
}

fn custom_tex(name: &str) -> Option<String> {
    CUSTOM.lock().ok()?.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone())
}

pub fn command_tex(name: &str) -> Option<String> {
    if let Some(t) = custom_tex(name) {
        return Some(t);
    }
    if let Some((_, t)) = ALIASES.iter().find(|(n, _)| *n == name) {
        return Some(t.to_string());
    }
    // `\doubleR`, `\scriptL`, `\frakturg`
    for (p, cmd) in [("double", "mathbb"), ("script", "mathcal"), ("fraktur", "mathfrak"), ("frak", "mathfrak")] {
        let Some(rest) = name.strip_prefix(p) else { continue };
        if rest.len() == 1 && rest.chars().all(|c| c.is_ascii_alphabetic()) {
            return Some(format!("\\{cmd}{{{rest}}}"));
        }
    }
    (symbol(name).is_some() || FUNCTIONS.contains(&name)).then(|| format!("\\{name} "))
}

/// Suggestions for a half-typed `\name`, exact match first, shorter names before longer ones.
pub fn suggestions(typed: &str) -> Vec<(&'static str, String)> {
    let low = typed.to_lowercase();
    let names = ALIASES.iter().map(|a| a.0).chain(SYMBOLS.iter().flat_map(|g| g.1).chain(MORE).map(|s| s.0)).chain(FUNCTIONS);
    let mut v: Vec<&'static str> = names.filter(|n| n.to_lowercase().starts_with(&low)).collect();
    let mut seen = std::collections::HashSet::new();
    v.retain(|n| seen.insert(*n));
    v.sort_by_key(|n| (*n != typed, !n.starts_with(typed), n.len()));
    v.into_iter().take(7).filter_map(|n| Some((n, command_tex(n)?))).collect()
}

// ---------------------------------------------------------------- alphabets

const BB: &[(char, char)] = &[('C', 'ℂ'), ('H', 'ℍ'), ('N', 'ℕ'), ('P', 'ℙ'), ('Q', 'ℚ'), ('R', 'ℝ'), ('Z', 'ℤ')];
const CAL: &[(char, char)] = &[('B', 'ℬ'), ('E', 'ℰ'), ('F', 'ℱ'), ('H', 'ℋ'), ('I', 'ℐ'), ('L', 'ℒ'), ('M', 'ℳ'), ('R', 'ℛ')];
const FRAK: &[(char, char)] = &[('C', 'ℭ'), ('H', 'ℌ'), ('I', 'ℑ'), ('R', 'ℜ'), ('Z', 'ℨ')];

fn styled(cmd: &str, c: char) -> char {
    let (holes, up, low): (&[(char, char)], u32, Option<u32>) = match cmd {
        "mathbb" => (BB, 0x1D538, Some(0x1D552)),
        "mathcal" | "mathscr" => (CAL, 0x1D49C, None),
        "mathfrak" => (FRAK, 0x1D504, Some(0x1D51E)),
        _ => (&[], 0x1D400, Some(0x1D41A)),
    };
    if let Some((_, r)) = holes.iter().find(|(a, _)| *a == c) {
        return *r;
    }
    let u = match c {
        'A'..='Z' => up + (c as u32 - 'A' as u32),
        'a'..='z' if low.is_some() => low.unwrap_or(0) + (c as u32 - 'a' as u32),
        _ => return c,
    };
    char::from_u32(u).unwrap_or(c)
}

/// The alphabet a styled letter belongs to and its plain letter.
pub fn unstyle(c: char) -> Option<(&'static str, char)> {
    for (n, t) in [("mathbb", BB), ("mathcal", CAL), ("mathfrak", FRAK)] {
        if let Some((a, _)) = t.iter().find(|(_, r)| *r == c) {
            return Some((n, *a));
        }
    }
    let u = c as u32;
    for (n, start, base) in [
        ("mathbf", 0x1D400, 'A'), ("mathbf", 0x1D41A, 'a'), ("mathcal", 0x1D49C, 'A'), ("mathfrak", 0x1D504, 'A'), ("mathfrak", 0x1D51E, 'a'),
        ("mathbb", 0x1D538, 'A'), ("mathbb", 0x1D552, 'a'),
    ] {
        if (start..start + 26).contains(&u) {
            return char::from_u32(base as u32 + u - start).map(|b| (n, b));
        }
    }
    None
}

// ---------------------------------------------------------------- parsing

struct P {
    c: Vec<char>,
    i: usize,
    depth: usize,
}

/// Reads LaTeX (with or without `$` or `\[ \]` around it). Never fails; unknown commands stay visible.
pub fn parse(tex: &str) -> Row {
    let mut t = tex.trim();
    for (a, b) in [("$$", "$$"), ("\\[", "\\]"), ("\\(", "\\)"), ("$", "$")] {
        if t.len() >= a.len() + b.len() && t.starts_with(a) && t.ends_with(b) {
            t = t[a.len()..t.len() - b.len()].trim();
            break;
        }
    }
    let mut p = P { c: t.chars().collect(), i: 0, depth: 0 };
    let mut out = vec![];
    while p.i < p.c.len() {
        out.extend(p.row(false, false));
        // Whatever stopped the row has no partner here: step over it.
        if p.i < p.c.len() {
            let stop = p.c[p.i];
            p.i += 1;
            if stop == '\\' {
                p.word();
            }
        }
    }
    out
}

impl P {
    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }
    fn ahead(&self, s: &str) -> bool {
        let w: Vec<char> = s.chars().collect();
        self.c[self.i..].starts_with(&w) && !(w.len() > 2 && self.c.get(self.i + w.len()).is_some_and(|c| c.is_ascii_alphabetic()))
    }
    fn skip(&mut self) {
        while self.peek().is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
    }
    fn word(&mut self) -> String {
        let a = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.i += 1;
        }
        if self.i == a && self.i < self.c.len() {
            self.i += 1;
        }
        self.c[a..self.i].iter().collect()
    }
    /// Text up to the matching brace, untouched.
    fn raw(&mut self) -> String {
        self.skip();
        if self.peek() != Some('{') {
            self.i = (self.i + 1).min(self.c.len());
            return self.c.get(self.i.wrapping_sub(1)).map(|c| c.to_string()).unwrap_or_default();
        }
        self.i += 1;
        let (mut d, mut s) = (1, String::new());
        while let Some(c) = self.peek() {
            self.i += 1;
            match c {
                '{' => d += 1,
                '}' => d -= 1,
                _ => {}
            }
            if d == 0 {
                break;
            }
            s.push(c);
        }
        s
    }
    fn arg(&mut self) -> Row {
        self.skip();
        match self.peek() {
            Some('{') => {
                self.i += 1;
                let r = self.row(false, false);
                if self.peek() == Some('}') {
                    self.i += 1;
                }
                r
            }
            Some('}' | '&') | None => vec![],
            Some(_) => {
                let mut r = vec![];
                self.one(&mut r);
                r
            }
        }
    }
    fn opt(&mut self) -> Option<Row> {
        self.skip();
        if self.peek() != Some('[') {
            return None;
        }
        self.i += 1;
        let r = self.row(false, true);
        if self.peek() == Some(']') {
            self.i += 1;
        }
        Some(r)
    }
    fn delim(&mut self) -> char {
        self.skip();
        match self.peek() {
            Some('\\') => {
                self.i += 1;
                match self.word().as_str() {
                    "{" | "lbrace" => '{',
                    "}" | "rbrace" => '}',
                    "|" | "Vert" | "lVert" | "rVert" => '‖',
                    "vert" | "lvert" | "rvert" => '|',
                    "langle" => '⟨',
                    "rangle" => '⟩',
                    "lfloor" => '⌊',
                    "rfloor" => '⌋',
                    "lceil" => '⌈',
                    "rceil" => '⌉',
                    _ => ' ',
                }
            }
            Some(c) => {
                self.i += 1;
                match c {
                    '(' | ')' | '[' | ']' | '|' => c,
                    '<' => '⟨',
                    '>' => '⟩',
                    _ => ' ',
                }
            }
            None => ' ',
        }
    }
    /// Reads up to something that ends a row: `}`, `\right`, `\end`, in tables `&` and `\\`.
    fn row(&mut self, table: bool, bracket: bool) -> Row {
        let mut out = vec![];
        self.depth += 1;
        if self.depth > 60 {
            self.i = self.c.len();
        }
        loop {
            self.skip();
            match self.peek() {
                None | Some('}') => break,
                Some(']') if bracket => break,
                Some('&') if table => break,
                Some('&') => self.i += 1,
                Some('\\') if self.ahead("\\right") || self.ahead("\\end") => break,
                Some('\\') if self.ahead("\\\\") => {
                    if table {
                        break;
                    }
                    self.i += 2;
                }
                _ => self.one(&mut out),
            }
        }
        self.depth -= 1;
        out
    }
    fn one(&mut self, out: &mut Row) {
        let Some(c) = self.peek() else { return };
        self.i += 1;
        match c {
            '{' => {
                let r = self.row(false, false);
                if self.peek() == Some('}') {
                    self.i += 1;
                }
                out.extend(r);
            }
            '^' | '_' => {
                let a = self.arg();
                let n = match (out.last(), c) {
                    (Some(MNode::Sub(b)), '^') => Some(MNode::SubSup(b.clone(), a.clone())),
                    (Some(MNode::Pow(b)), '_') => Some(MNode::SubSup(a.clone(), b.clone())),
                    _ => None,
                };
                if let Some(n) = n {
                    out.pop();
                    out.push(n);
                } else {
                    out.push(if c == '^' { MNode::Pow(a) } else { MNode::Sub(a) });
                }
            }
            '\\' => self.command(out),
            '~' => out.push(MNode::Ch(' ')),
            '-' => out.push(MNode::Ch('−')),
            '\'' => out.push(MNode::Ch('′')),
            '$' | '%' => {}
            c => out.push(MNode::Ch(c)),
        }
    }
    fn command(&mut self, out: &mut Row) {
        let name = self.word();
        let acc = |d: Deco, a: Row| MNode::Acc(d, a);
        let node = match name.as_str() {
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let a = self.arg();
                MNode::Frac(a, self.arg())
            }
            "binom" | "dbinom" | "tbinom" => {
                let a = self.arg();
                MNode::Binom(a, self.arg())
            }
            "sqrt" => match self.opt() {
                Some(d) => MNode::Root(d, self.arg()),
                None => MNode::Sqrt(self.arg()),
            },
            "overset" | "stackrel" => {
                let l = self.arg();
                MNode::Over(self.arg(), l)
            }
            "underset" => {
                let l = self.arg();
                MNode::Under(self.arg(), l)
            }
            "xrightarrow" | "xleftarrow" | "xleftrightarrow" | "xRightarrow" | "xLeftarrow" | "xLeftrightarrow" => {
                let below = self.opt().unwrap_or_default();
                let ch = match name.as_str() {
                    "xrightarrow" => '→',
                    "xleftarrow" => '←',
                    "xleftrightarrow" => '↔',
                    "xRightarrow" => '⇒',
                    "xLeftarrow" => '⇐',
                    _ => '⇔',
                };
                MNode::Arrow(ch, self.arg(), below)
            }
            "text" | "mathrm" | "textrm" | "mbox" | "textnormal" | "rm" => MNode::Text(self.raw().chars().map(MNode::Ch).collect()),
            "operatorname" => MNode::Fun(self.raw()),
            "mathbb" | "mathcal" | "mathscr" | "mathfrak" | "mathbf" | "boldsymbol" | "bm" => {
                out.extend(self.arg().into_iter().map(|n| match n {
                    MNode::Ch(c) => MNode::Ch(styled(&name, c)),
                    n => n,
                }));
                return;
            }
            "hat" | "widehat" => acc(Deco::Hat, self.arg()),
            "check" => acc(Deco::Check, self.arg()),
            "tilde" | "widetilde" => acc(Deco::Tilde, self.arg()),
            "bar" | "overline" => acc(Deco::Bar, self.arg()),
            "vec" | "overrightarrow" => acc(Deco::Vec, self.arg()),
            "dot" => acc(Deco::Dot, self.arg()),
            "ddot" => acc(Deco::DDot, self.arg()),
            "breve" => acc(Deco::Breve, self.arg()),
            "acute" => acc(Deco::Acute, self.arg()),
            "grave" => acc(Deco::Grave, self.arg()),
            "dddot" => acc(Deco::DDDot, self.arg()),
            "overleftarrow" => acc(Deco::LVec, self.arg()),
            "placeholder" => MNode::Hole(vec![]),
            "limsup" => MNode::Fun("lim sup".into()),
            "liminf" => MNode::Fun("lim inf".into()),
            "underline" => acc(Deco::Under, self.arg()),
            "boxed" => acc(Deco::Box, self.arg()),
            "cancel" => acc(Deco::Cancel, self.arg()),
            "overbrace" => acc(Deco::OverBrace, self.arg()),
            "underbrace" => acc(Deco::UnderBrace, self.arg()),
            "left" => {
                let l = self.delim();
                let body = self.row(false, false);
                let r = if self.ahead("\\right") {
                    self.i += 6;
                    self.delim()
                } else {
                    ' '
                };
                MNode::Paren(l, r, body)
            }
            "begin" => match self.environment() {
                Some(n) => n,
                None => return,
            },
            "pmod" => {
                let mut b = vec![MNode::Fun("mod".into())];
                b.extend(self.arg());
                MNode::Paren('(', ')', b)
            }
            "bmod" => MNode::Fun("mod".into()),
            "not" => {
                let mut r = vec![];
                self.skip();
                self.one(&mut r);
                let c = match r.first() {
                    Some(MNode::Ch('=')) => '≠',
                    Some(MNode::Ch('∈')) => '∉',
                    Some(MNode::Ch('∃')) => '∄',
                    Some(MNode::Ch('∣')) => '∤',
                    _ => {
                        out.extend(r);
                        return;
                    }
                };
                MNode::Ch(c)
            }
            " " | "," | ";" | ":" => MNode::Ch(' '),
            "quad" | "qquad" => MNode::Ch('\u{2003}'),
            "{" | "lbrace" => MNode::Ch('{'),
            "}" | "rbrace" => MNode::Ch('}'),
            "%" | "#" | "&" | "$" | "_" => MNode::Ch(name.chars().next().unwrap_or(' ')),
            "|" | "Vert" => MNode::Ch('‖'),
            "vert" => MNode::Ch('|'),
            "backslash" => MNode::Ch('\\'),
            "langle" => MNode::Ch('⟨'),
            "rangle" => MNode::Ch('⟩'),
            "lfloor" => MNode::Ch('⌊'),
            "rfloor" => MNode::Ch('⌋'),
            "lceil" => MNode::Ch('⌈'),
            "rceil" => MNode::Ch('⌉'),
            "!" | "limits" | "nolimits" | "displaystyle" | "textstyle" | "scriptstyle" | "middle" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr"
            | "Bigl" | "Bigr" | "nonumber" | "hline" | "" => return,
            n => {
                if let Some(c) = symbol(n) {
                    MNode::Ch(c)
                } else if FUNCTIONS.contains(&n) {
                    MNode::Fun(n.to_string())
                } else {
                    out.push(MNode::Ch('\\'));
                    out.extend(n.chars().map(MNode::Ch));
                    return;
                }
            }
        };
        out.push(node);
    }
    fn environment(&mut self) -> Option<MNode> {
        let env = self.raw();
        let base = env.trim_end_matches('*');
        let (l, r, mut align) = match base {
            "pmatrix" => ('(', ')', MatAlign::Center),
            "bmatrix" => ('[', ']', MatAlign::Center),
            "Bmatrix" => ('{', '}', MatAlign::Center),
            "vmatrix" => ('|', '|', MatAlign::Center),
            "Vmatrix" => ('‖', '‖', MatAlign::Center),
            "cases" => ('{', ' ', MatAlign::Left),
            "aligned" | "align" | "split" | "eqnarray" | "alignat" => (' ', ' ', MatAlign::Eq),
            _ => (' ', ' ', MatAlign::Center),
        };
        if base == "array" && self.raw().starts_with('l') {
            align = MatAlign::Left;
        }
        let mut rows: Vec<Vec<Row>> = vec![vec![]];
        loop {
            let cell = self.row(true, false);
            if let Some(r) = rows.last_mut() {
                r.push(cell);
            }
            if self.peek() == Some('&') {
                self.i += 1;
            } else if self.ahead("\\\\") {
                self.i += 2;
                rows.push(vec![]);
            } else if self.ahead("\\end") {
                self.i += 4;
                self.raw();
                break;
            } else if self.peek().is_some() {
                self.i += 1;
            } else {
                break;
            }
        }
        // A break after the last line does not start another one (unless every field is still empty).
        let filled = rows.iter().flatten().any(|c| !c.is_empty());
        if filled && rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(|c| c.is_empty())) {
            rows.pop();
        }
        if matches!(base, "equation" | "math" | "displaymath") {
            return Some(MNode::Paren(' ', ' ', rows.into_iter().flatten().flatten().collect()));
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
        let mut cells = vec![];
        for mut r in rows {
            r.resize(cols, vec![]);
            cells.extend(r);
        }
        Some(MNode::Mat { l, r, cols, cells, align })
    }
}

// ---------------------------------------------------------------- writing LaTeX

fn delim_tex(c: char) -> &'static str {
    match c {
        '(' => "(",
        ')' => ")",
        '[' => "[",
        ']' => "]",
        '{' => "\\{",
        '}' => "\\}",
        '|' => "|",
        '‖' => "\\|",
        '⟨' => "\\langle ",
        '⟩' => "\\rangle ",
        '⌊' => "\\lfloor ",
        '⌋' => "\\rfloor ",
        '⌈' => "\\lceil ",
        '⌉' => "\\rceil ",
        _ => ".",
    }
}

pub fn to_tex(l: &[MNode]) -> String {
    let mut s = String::new();
    for n in l {
        match n {
            MNode::Ch(c) => s.push_str(&char_tex(*c)),
            MNode::Frac(a, b) => s.push_str(&format!("\\frac{{{}}}{{{}}}", to_tex(a), to_tex(b))),
            MNode::Binom(a, b) => s.push_str(&format!("\\binom{{{}}}{{{}}}", to_tex(a), to_tex(b))),
            MNode::Pow(a) => s.push_str(&format!("^{{{}}}", to_tex(a))),
            MNode::Sub(a) => s.push_str(&format!("_{{{}}}", to_tex(a))),
            MNode::SubSup(a, b) => s.push_str(&format!("_{{{}}}^{{{}}}", to_tex(a), to_tex(b))),
            MNode::Sqrt(a) => s.push_str(&format!("\\sqrt{{{}}}", to_tex(a))),
            MNode::Root(d, a) => s.push_str(&format!("\\sqrt[{}]{{{}}}", to_tex(d), to_tex(a))),
            MNode::Paren(l, r, a) => s.push_str(&format!("\\left{}{}\\right{}", delim_tex(*l), to_tex(a), delim_tex(*r))),
            MNode::Over(a, b) => s.push_str(&format!("\\overset{{{}}}{{{}}}", to_tex(b), to_tex(a))),
            MNode::Under(a, b) => s.push_str(&format!("\\underset{{{}}}{{{}}}", to_tex(b), to_tex(a))),
            MNode::Arrow(c, a, b) => {
                let name = match c {
                    '←' => "xleftarrow",
                    '↔' => "xleftrightarrow",
                    '⇒' => "xRightarrow",
                    '⇐' => "xLeftarrow",
                    '⇔' => "xLeftrightarrow",
                    _ => "xrightarrow",
                };
                let below = if b.is_empty() { String::new() } else { format!("[{}]", to_tex(b)) };
                s.push_str(&format!("\\{name}{below}{{{}}}", to_tex(a)));
            }
            // Only these are commands in standard LaTeX.
            MNode::Fun(f) if LATEX_FUNCTIONS.contains(&f.replace(' ', "").as_str()) => s.push_str(&format!("\\{} ", f.replace(' ', ""))),
            MNode::Hole(_) => {}
            MNode::Fun(f) => s.push_str(&format!("\\operatorname{{{f}}}")),
            MNode::Text(a) => s.push_str(&format!("\\text{{{}}}", math::to_text(a).replace(['{', '}'], ""))),
            MNode::Acc(d, a) => {
                let name = match d {
                    Deco::Hat if a.len() > 1 => "widehat",
                    Deco::Hat => "hat",
                    Deco::Check => "check",
                    Deco::Tilde if a.len() > 1 => "widetilde",
                    Deco::Tilde => "tilde",
                    Deco::Bar if a.len() > 1 => "overline",
                    Deco::Bar => "bar",
                    Deco::Vec if a.len() > 1 => "overrightarrow",
                    Deco::Vec => "vec",
                    Deco::Dot => "dot",
                    Deco::DDot => "ddot",
                    Deco::Breve => "breve",
                    Deco::Acute => "acute",
                    Deco::Grave => "grave",
                    Deco::DDDot => "dddot",
                    Deco::LVec => "overleftarrow",
                    Deco::Under => "underline",
                    Deco::Box => "boxed",
                    Deco::Cancel => "cancel",
                    Deco::OverBrace => "overbrace",
                    Deco::UnderBrace => "underbrace",
                };
                s.push_str(&format!("\\{name}{{{}}}", to_tex(a)));
            }
            MNode::Mat { l, r, cols, cells, align } => {
                let (env, wrap) = match (l, r, align) {
                    ('{', ' ', MatAlign::Left) => ("cases", false),
                    ('(', ')', _) => ("pmatrix", false),
                    ('[', ']', _) => ("bmatrix", false),
                    ('{', '}', _) => ("Bmatrix", false),
                    ('|', '|', _) => ("vmatrix", false),
                    ('‖', '‖', _) => ("Vmatrix", false),
                    (_, _, MatAlign::Eq) => ("aligned", *l != ' ' || *r != ' '),
                    _ => ("matrix", *l != ' ' || *r != ' '),
                };
                let rows: Vec<String> = cells.chunks((*cols).max(1)).map(|r| r.iter().map(|c| to_tex(c)).collect::<Vec<_>>().join("&")).collect();
                if wrap {
                    s.push_str(&format!("\\left{}", delim_tex(*l)));
                }
                s.push_str(&format!("\\begin{{{env}}}{}\\end{{{env}}}", rows.join("\\\\")));
                if wrap {
                    s.push_str(&format!("\\right{}", delim_tex(*r)));
                }
            }
        }
    }
    s
}

fn char_tex(c: char) -> String {
    if let Some((cmd, b)) = unstyle(c) {
        return format!("\\{cmd}{{{b}}}");
    }
    if let Some((n, _)) = SYMBOLS.iter().flat_map(|g| g.1).find(|(_, x)| *x == c) {
        return match c {
            '′' => "'".into(),
            '°' => "^{\\circ}".into(),
            '€' => "\\text{€}".into(),
            _ => format!("\\{n} "),
        };
    }
    match c {
        '−' => "-".into(),
        ' ' => "\\ ".into(),
        '\u{2003}' => "\\quad ".into(),
        '\\' => "\\backslash ".into(),
        '{' | '}' | '%' | '#' | '&' | '$' | '_' => format!("\\{c}"),
        '‖' => "\\|".into(),
        '⟨' | '⟩' | '⌊' | '⌋' | '⌈' | '⌉' => delim_tex(c).into(),
        '^' => "\\text{^}".into(),
        'ⅆ' | 'ⅅ' | 'ⅇ' | 'ⅈ' | 'ⅉ' => format!("\\mathrm{{{}}}", math::plain_letter(c)),
        c => c.to_string(),
    }
}

// ---------------------------------------------------------------- MathML

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A `<math>` element; every current browser typesets it without scripts.
pub fn to_mathml(l: &[MNode], block: bool) -> String {
    format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"{}\">{}</math>", if block { "block" } else { "inline" }, ml(l))
}

fn ml(l: &[MNode]) -> String {
    let mut items: Vec<String> = vec![];
    let mut i = 0;
    while i < l.len() {
        let n = &l[i];
        let big = matches!(n, MNode::Ch(c) if math::is_nary(*c) && !math::is_integral(*c)) || matches!(n, MNode::Acc(Deco::OverBrace | Deco::UnderBrace, _)) || matches!(n, MNode::Fun(f) if LIMIT_FUNCTIONS.contains(&f.as_str()));
        let base = match n {
            MNode::Ch(c) if c.is_ascii_digit() => {
                let mut s = String::new();
                while let Some(MNode::Ch(c)) = l.get(i) {
                    let sep = matches!(c, ',' | '.') && matches!(l.get(i + 1), Some(MNode::Ch(d)) if d.is_ascii_digit());
                    if !c.is_ascii_digit() && !sep {
                        break;
                    }
                    s.push(*c);
                    i += 1;
                }
                i -= 1;
                format!("<mn>{s}</mn>")
            }
            MNode::Ch(' ') => "<mspace width=\"0.22em\"/>".into(),
            MNode::Ch('\u{2003}') => "<mspace width=\"1em\"/>".into(),
            MNode::Ch(c) if c.is_alphabetic() => format!("<mi>{c}</mi>"),
            MNode::Ch(c) if big => format!("<mo movablelimits=\"false\">{c}</mo>"),
            MNode::Hole(_) => String::new(),
            MNode::Ch(c) => format!("<mo>{}</mo>", esc(&c.to_string())),
            MNode::Frac(a, b) => format!("<mfrac>{}{}</mfrac>", ml(a), ml(b)),
            MNode::Binom(a, b) => format!("<mrow><mo>(</mo><mfrac linethickness=\"0\">{}{}</mfrac><mo>)</mo></mrow>", ml(a), ml(b)),
            MNode::Sqrt(a) => format!("<msqrt>{}</msqrt>", ml(a)),
            MNode::Root(d, a) => format!("<mroot>{}{}</mroot>", ml(a), ml(d)),
            MNode::Paren(o, c, a) => {
                let mo = |c: &char| if *c == ' ' { String::new() } else { format!("<mo stretchy=\"true\">{}</mo>", esc(&c.to_string())) };
                format!("<mrow>{}{}{}</mrow>", mo(o), ml(a), mo(c))
            }
            MNode::Over(a, b) => format!("<mover>{}{}</mover>", ml(a), ml(b)),
            MNode::Under(a, b) => format!("<munder>{}{}</munder>", ml(a), ml(b)),
            MNode::Arrow(c, a, b) => format!("<munderover><mo stretchy=\"true\">{c}</mo>{}{}</munderover>", ml(b), ml(a)),
            MNode::Fun(f) => format!("<mi mathvariant=\"normal\">{}</mi><mspace width=\"0.17em\"/>", esc(f)),
            MNode::Text(a) => format!("<mtext>{}</mtext>", esc(&math::to_text(a))),
            MNode::Acc(d, a) => {
                let (tag, sign) = match d {
                    Deco::Hat => ("mover", "^"),
                    Deco::Check => ("mover", "ˇ"),
                    Deco::Tilde => ("mover", "~"),
                    Deco::Bar => ("mover", "¯"),
                    Deco::Vec => ("mover", "→"),
                    Deco::Dot => ("mover", "˙"),
                    Deco::DDot => ("mover", "¨"),
                    Deco::Breve => ("mover", "˘"),
                    Deco::Acute => ("mover", "´"),
                    Deco::Grave => ("mover", "`"),
                    Deco::DDDot => ("mover", "⃛"),
                    Deco::LVec => ("mover", "←"),
                    Deco::OverBrace => ("mover", "⏞"),
                    Deco::UnderBrace => ("munder", "⏟"),
                    Deco::Under => ("munder", "_"),
                    Deco::Box => ("", "border:1px solid;padding:.2em"),
                    Deco::Cancel => ("", "text-decoration:line-through"),
                };
                if tag.is_empty() { format!("<mrow style=\"{sign}\">{}</mrow>", ml(a)) } else { format!("<{tag}>{}<mo stretchy=\"true\">{sign}</mo></{tag}>", ml(a)) }
            }
            MNode::Mat { l, r, cols, cells, align } => {
                let rows: String = cells
                    .chunks((*cols).max(1))
                    .map(|r| {
                        let tds: String = r
                            .iter()
                            .enumerate()
                            .map(|(k, c)| {
                                let al = match align {
                                    MatAlign::Center => "center",
                                    MatAlign::Left => "left",
                                    MatAlign::Eq => if k % 2 == 0 { "right" } else { "left" },
                                };
                                format!("<mtd style=\"text-align:{al}\">{}</mtd>", ml(c))
                            })
                            .collect();
                        format!("<mtr>{tds}</mtr>")
                    })
                    .collect();
                let mo = |c: &char| if *c == ' ' { String::new() } else { format!("<mo stretchy=\"true\">{c}</mo>") };
                format!("<mrow>{}<mtable>{rows}</mtable>{}</mrow>", mo(l), mo(r))
            }
            MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..) => "<mrow></mrow>".into(),
        };
        let script = if matches!(n, MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..)) { Some(n) } else { l.get(i + 1) };
        let wrapped = match script {
            Some(MNode::Pow(a)) => Some(if big { format!("<mover>{base}{}</mover>", ml(a)) } else { format!("<msup>{base}{}</msup>", ml(a)) }),
            Some(MNode::Sub(a)) => Some(if big { format!("<munder>{base}{}</munder>", ml(a)) } else { format!("<msub>{base}{}</msub>", ml(a)) }),
            Some(MNode::SubSup(a, b)) => Some(if big { format!("<munderover>{base}{}{}</munderover>", ml(a), ml(b)) } else { format!("<msubsup>{base}{}{}</msubsup>", ml(a), ml(b)) }),
            _ => None,
        };
        match wrapped {
            Some(w) => {
                if !matches!(n, MNode::Pow(_) | MNode::Sub(_) | MNode::SubSup(..)) {
                    i += 1;
                }
                // A function's trailing space would split it into two children of the script.
                items.push(w.replace("</mi><mspace width=\"0.17em\"/>", "</mi>"));
            }
            None => items.push(base),
        }
        i += 1;
    }
    format!("<mrow>{}</mrow>", items.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for t in GALLERY.iter().map(|g| g.1).chain(STRUCTURES.iter().flat_map(|s| s.1).map(|s| s.1)) {
            let r = parse(t);
            assert!(!r.is_empty(), "{t}");
            let r: Row = r.into_iter().filter(|n| !matches!(n, MNode::Hole(_))).collect();
            assert!(!math::to_text(&r).contains('\\'), "{t}");
            assert_eq!(parse(&to_tex(&r)), r, "{t} -> {}", to_tex(&r));
        }
        let r = parse("$\\mathbb{R}^n \\subset \\mathfrak{g}, \\text{für alle } x\\in\\R$");
        assert_eq!(math::to_text(&r), "ℝ^(n)⊂𝔤,für alle x∈ℝ");
        assert_eq!(parse(&to_tex(&r)), r);
    }

    #[test]
    fn every_command_resolves() {
        for n in SYMBOLS.iter().flat_map(|g| g.1).chain(MORE).map(|s| s.0).chain(ALIASES.iter().map(|a| a.0)).chain(FUNCTIONS) {
            let t = command_tex(n).unwrap();
            assert!(!math::to_text(&parse(&t)).contains('\\'), "{n}");
        }
        assert_eq!(suggestions("al")[0].0, "alpha");
        assert_eq!(suggestions("pi")[0].0, "pi");
    }

    #[test]
    fn broken_input_is_harmless() {
        for t in ["\\frac{a", "}}{{", "\\left(", "\\right", "\\begin{pmatrix}a&b\\\\c", "\\", "^", "_{", "\\sqrt[", "\\end{x}", "a&b", "\\begin{", "\\foo x"] {
            parse(t);
        }
        parse(&"{".repeat(5000));
        assert_eq!(math::to_text(&parse("\\foo x")), "\\foox");
    }

    #[test]
    fn mathml() {
        assert_eq!(ml(&parse("x^2")), "<mrow><msup><mi>x</mi><mrow><mn>2</mn></mrow></msup></mrow>");
        assert!(ml(&parse("\\sum_{i}^{n} 12,5<3")).contains("<munderover><mo movablelimits=\"false\">∑</mo>"));
    }
}
