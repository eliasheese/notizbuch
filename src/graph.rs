//! A function plot on the page: `sin(x)/x`, `x^2-3x`, several functions separated by `;`.

/// Value of an expression at `x`; `None` if it cannot be read.
pub fn eval(expr: &str, x: f64) -> Option<f64> {
    let s: Vec<char> = expr
        .replace('·', "*")
        .replace('×', "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace('π', "pi")
        .replace('√', "sqrt")
        .replace('²', "^2")
        .replace('³', "^3")
        .replace(',', ".")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let mut p = Parser { s, i: 0, x, depth: 0 };
    let v = p.sum()?;
    (p.i == p.s.len()).then_some(v)
}

struct Parser {
    s: Vec<char>,
    i: usize,
    x: f64,
    depth: u32,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: char) -> bool {
        let hit = self.peek() == Some(c);
        self.i += hit as usize;
        hit
    }
    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.eat('+') {
                v += self.product()?;
            } else if self.eat('-') {
                v -= self.product()?;
            } else {
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.signed()?;
        loop {
            if self.eat('*') {
                v *= self.signed()?;
            } else if self.eat('/') {
                v /= self.signed()?;
            } else if self.peek().is_some_and(|c| c.is_alphanumeric() || c == '(') {
                v *= self.power()?; // 2x, 3(x+1)
            } else {
                return Some(v);
            }
        }
    }
    fn signed(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 100 {
            return None;
        }
        let v = if self.eat('-') { -self.signed()? } else if self.eat('+') { self.signed()? } else { self.power()? };
        self.depth -= 1;
        Some(v)
    }
    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        if self.eat('^') {
            Some(base.powf(self.signed()?))
        } else {
            Some(base)
        }
    }
    fn atom(&mut self) -> Option<f64> {
        if self.eat('(') {
            let v = self.sum()?;
            self.eat(')');
            return Some(v);
        }
        if self.eat('|') {
            let v = self.sum()?;
            self.eat('|');
            return Some(v.abs());
        }
        let from = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.i += 1;
        }
        if self.i > from {
            return self.s[from..self.i].iter().collect::<String>().parse().ok();
        }
        let rest: String = self.s[self.i..].iter().collect();
        let functions: [(&str, fn(f64) -> f64); 12] = [
            ("sqrt", f64::sqrt),
            ("asin", f64::asin),
            ("acos", f64::acos),
            ("atan", f64::atan),
            ("sin", f64::sin),
            ("cos", f64::cos),
            ("tan", f64::tan),
            ("exp", f64::exp),
            ("abs", f64::abs),
            ("log", f64::log10),
            ("ln", f64::ln),
            ("lg", f64::log10),
        ];
        for (name, f) in functions {
            if rest.starts_with(name) {
                self.i += name.len();
                return Some(f(self.power()?));
            }
        }
        if rest.starts_with("pi") {
            self.i += 2;
            return Some(std::f64::consts::PI);
        }
        if self.eat('e') {
            return Some(std::f64::consts::E);
        }
        self.eat('x').then_some(self.x)
    }
}

/// The functions of an input line, without a leading `f(x)=` or `y=`.
pub fn functions(line: &str) -> Vec<String> {
    line.split(';').map(|f| f.rsplit('=').next().unwrap_or("").trim().to_string()).filter(|f| !f.is_empty()).collect()
}

/// Zoomt um einen Punkt: `off` ist sein Abstand von der Mitte in Koordinaten, `factor` > 1 vergrößert.
pub fn zoom_view(center: [f32; 2], range: f32, off: [f32; 2], factor: f32) -> ([f32; 2], f32) {
    let new = (range / factor.max(0.01)).clamp(0.5, 1000.0);
    let k = 1.0 - new / range;
    ([center[0] + off[0] * k, center[1] + off[1] * k], new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_the_point_under_the_pointer() {
        // Punkt (5, 2): vorher und nachher an derselben Stelle des Bildes.
        let (c, r) = zoom_view([0.0, 0.0], 10.0, [5.0, 2.0], 2.0);
        assert_eq!((c, r), ([2.5, 1.0], 5.0));
        assert_eq!((5.0 - c[0]) / r, 5.0 / 10.0);
    }

    #[test]
    fn expressions() {
        assert_eq!(eval("2x^2-3x+1", 2.0), Some(3.0));
        assert_eq!(eval("-x^2", 3.0), Some(-9.0));
        assert_eq!(eval("sqrt(x)/2", 16.0), Some(2.0));
        assert_eq!(eval("2(x+1)", 1.0), Some(4.0));
        assert!(eval("2+", 0.0).is_none());
        assert_eq!(functions("f(x)=x; y=2x"), vec!["x", "2x"]);
    }
}
