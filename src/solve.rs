//! Lineare und quadratische Gleichungen in x lösen („2x+3=7 ⇒“) und besondere Punkte von Graphen.

use crate::graph::eval;
use crate::math::format_number;

/// Lösung zu „Gleichung ⇒“; `None`, wenn das keine lineare oder quadratische Gleichung in x ist.
pub fn equation(line: &str) -> Option<String> {
    let body = line.strip_suffix('⇒').or_else(|| line.strip_suffix("=>"))?.trim();
    // Vor der Gleichung darf Text stehen: „Löse: 2x=4“.
    let body = body.rsplit(':').next()?.trim();
    let (left, right) = body.split_once('=')?;
    if !body.contains('x') || right.contains('=') {
        return None;
    }
    let f = |x: f64| Some(eval(left, x)? - eval(right, x)?);
    let (m, z, p) = (f(-1.0)?, f(0.0)?, f(1.0)?);
    let (a, b, c) = ((p + m) / 2.0 - z, (p - m) / 2.0, z);
    // Passt die Parabel auch anderswo? Sonst ist es etwas Schwereres.
    for x in [2.5, -3.0, 7.0] {
        let y = f(x)?;
        if (a * x * x + b * x + c - y).abs() > 1e-7 * (1.0 + y.abs()) {
            return None;
        }
    }
    let tidy = |x: f64| format_number(if x.abs() < 1e-12 { 0.0 } else { (x * 1e9).round() / 1e9 });
    let zero = |v: f64| v.abs() < 1e-10;
    Some(if zero(a) && zero(b) {
        if zero(c) { "jedes x" } else { "keine Lösung" }.into()
    } else if zero(a) {
        format!("x = {}", tidy(-c / b))
    } else {
        let d = b * b - 4.0 * a * c;
        if d < -1e-10 {
            "keine reelle Lösung".into()
        } else if d < 1e-10 {
            format!("x = {}", tidy(-b / (2.0 * a)))
        } else {
            let (p, q) = ((-b - d.sqrt()) / (2.0 * a), (-b + d.sqrt()) / (2.0 * a));
            format!("x₁ = {}, x₂ = {}", tidy(p.min(q)), tidy(p.max(q)))
        }
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Zero,
    Minimum,
    Maximum,
    Crossing,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Zero => "Nullstelle",
            Kind::Minimum => "Tiefpunkt",
            Kind::Maximum => "Hochpunkt",
            Kind::Crossing => "Schnittpunkt",
        }
    }
}

/// Stellen, an denen `g` das Vorzeichen wechselt oder genau 0 trifft.
fn roots(g: impl Fn(f64) -> Option<f64>, from: f64, to: f64) -> Vec<f64> {
    const STEPS: usize = 400;
    let mut out: Vec<f64> = vec![];
    let step = (to - from) / STEPS as f64;
    let mut prev: Option<(f64, f64)> = None;
    for i in 0..=STEPS {
        let x = from + step * i as f64;
        let Some(y) = g(x).filter(|y| y.is_finite()) else {
            prev = None;
            continue;
        };
        if y == 0.0 {
            out.push(x);
        } else if let Some((mut a, ya)) = prev.filter(|(_, ya)| *ya != 0.0 && (*ya > 0.0) != (y > 0.0)) {
            let mut b = x;
            for _ in 0..50 {
                let mid = (a + b) / 2.0;
                match g(mid) {
                    Some(v) if (v > 0.0) == (ya > 0.0) => a = mid,
                    _ => b = mid,
                }
            }
            // Bei einem Pol wechselt auch das Vorzeichen, der Wert geht aber nicht gegen 0.
            if g(a).is_some_and(|v| v.abs() < 1e-6 * (1.0 + ya.abs())) {
                out.push(a);
            }
        }
        prev = Some((x, y));
        // Eine durchgehend flache Null ist keine Liste von Nullstellen.
        if out.len() > 40 {
            return vec![];
        }
    }
    out
}

/// Nullstellen, Hoch- und Tiefpunkte und Schnittpunkte im sichtbaren Ausschnitt.
pub fn special_points(functions: &[String], from: f64, to: f64) -> Vec<(Kind, f64, f64)> {
    let mut out = vec![];
    for f in functions {
        out.extend(roots(|x| eval(f, x), from, to).into_iter().map(|x| (Kind::Zero, x, 0.0)));
        let h = (to - from) * 1e-6;
        let slope = |x: f64| Some(eval(f, x + h)? - eval(f, x - h)?);
        for x in roots(slope, from, to) {
            let (Some(y), Some(l), Some(r)) = (eval(f, x), eval(f, x - 100.0 * h), eval(f, x + 100.0 * h)) else { continue };
            if l > y && r > y {
                out.push((Kind::Minimum, x, y));
            } else if l < y && r < y {
                out.push((Kind::Maximum, x, y));
            }
        }
    }
    for (i, f) in functions.iter().enumerate() {
        for g in &functions[i + 1..] {
            for x in roots(|x| Some(eval(f, x)? - eval(g, x)?), from, to) {
                if let Some(y) = eval(f, x) {
                    out.push((Kind::Crossing, x, y));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equations() {
        assert_eq!(equation("2x+3=7 ⇒").as_deref(), Some("x = 2"));
        assert_eq!(equation("Löse: x^2-5x+6=0 ⇒").as_deref(), Some("x₁ = 2, x₂ = 3"));
        assert_eq!(equation("x^2=-1 ⇒").as_deref(), Some("keine reelle Lösung"));
        assert_eq!(equation("x+1=x+2=>").as_deref(), Some("keine Lösung"));
        assert_eq!(equation("x^3=8 ⇒"), None);
        assert_eq!(equation("a ⇒"), None);
    }

    #[test]
    fn points_of_a_parabola_and_a_line() {
        let points = special_points(&["x^2-4".into(), "3x".into()], -10.0, 10.0);
        let has = |k: Kind, x: f64, y: f64| points.iter().any(|p| p.0 == k && (p.1 - x).abs() < 1e-3 && (p.2 - y).abs() < 1e-3);
        assert!(has(Kind::Zero, -2.0, 0.0) && has(Kind::Zero, 2.0, 0.0) && has(Kind::Zero, 0.0, 0.0));
        assert!(has(Kind::Minimum, 0.0, -4.0));
        assert!(has(Kind::Crossing, -1.0, -3.0) && has(Kind::Crossing, 4.0, 12.0));
        assert!(special_points(&["1/x".into()], -10.0, 10.0).is_empty());
    }
}
