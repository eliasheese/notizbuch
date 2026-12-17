//! Rechnen im Fließtext: Variablen aus den Zeilen darüber und Einheiten umrechnen.

use std::collections::HashMap;

use crate::math::{eval_text_tail, format_number};

/// Ergebnis für eine Zeile, die auf „=“ endet. `above` sind die Zeilen davor im selben Notizfeld.
pub fn result(above: &[&str], head: &str) -> Option<String> {
    let body = head.strip_suffix('=')?;
    if let Some(r) = convert(body) {
        return Some(r);
    }
    let vars = variables(above);
    // „b = a·2 =“: gerechnet wird nur, was nach dem vorletzten „=“ steht.
    let expr = body.rsplit('=').next().unwrap_or(body);
    let used = substitute(expr, &vars);
    // Ein bloßer Name ohne Rechenzeichen ist eine neue Zuweisung, keine Rechnung.
    if used != expr && has_operator(expr) {
        return eval_text_tail(&format!("{used}="));
    }
    eval_text_tail(head)
}

fn has_operator(s: &str) -> bool {
    s.chars().any(|c| "+-*/·×÷^()−√!%".contains(c))
}

fn number(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").replace('−', "-").parse().ok()
}

/// Zuweisungen wie „a = 5“, „preis = 3*a“ oder „b = a·2 = 10“.
fn variables(lines: &[&str]) -> HashMap<String, f64> {
    let mut vars = HashMap::new();
    for line in lines {
        let mut parts = line.split('=');
        let (Some(name), Some(rhs)) = (parts.next(), parts.next()) else { continue };
        let name = name.trim();
        let plain = name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_');
        if !plain || rhs.trim().is_empty() {
            continue;
        }
        let value = number(rhs).or_else(|| eval_text_tail(&format!("{}=", substitute(rhs.trim(), &vars))).and_then(|r| number(&r)));
        if let Some(v) = value {
            vars.insert(name.to_string(), v);
        }
    }
    vars
}

/// Ersetzt bekannte Namen durch ihren Wert in Klammern.
fn substitute(expr: &str, vars: &HashMap<String, f64>) -> String {
    let chars: Vec<char> = expr.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < chars.len() {
        if chars[i].is_alphabetic() {
            let mut j = i;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            let word: String = chars[i..j].iter().collect();
            match vars.get(&word) {
                // Vor einer Klammer ist es eine Funktion.
                Some(v) if chars.get(j) != Some(&'(') => out.push_str(&format!("({})", format_number(*v))),
                _ => out.push_str(&word),
            }
            i = j;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Einheit: Größe, Faktor und Verschiebung zur Grundeinheit.
fn unit(name: &str) -> Option<(u8, f64, f64)> {
    Some(match name {
        "mm" => (0, 0.001, 0.0),
        "cm" => (0, 0.01, 0.0),
        "dm" => (0, 0.1, 0.0),
        "m" => (0, 1.0, 0.0),
        "km" => (0, 1000.0, 0.0),
        "mg" => (1, 1e-6, 0.0),
        "g" => (1, 0.001, 0.0),
        "kg" => (1, 1.0, 0.0),
        "t" => (1, 1000.0, 0.0),
        "ms" => (2, 0.001, 0.0),
        "s" => (2, 1.0, 0.0),
        "min" => (2, 60.0, 0.0),
        "h" => (2, 3600.0, 0.0),
        "d" => (2, 86400.0, 0.0),
        "ml" => (3, 0.001, 0.0),
        "cl" => (3, 0.01, 0.0),
        "l" => (3, 1.0, 0.0),
        "m²" | "m2" => (4, 1.0, 0.0),
        "a" => (4, 100.0, 0.0),
        "ha" => (4, 10_000.0, 0.0),
        "km²" | "km2" => (4, 1e6, 0.0),
        "m/s" => (5, 1.0, 0.0),
        "km/h" => (5, 1.0 / 3.6, 0.0),
        "°C" => (6, 1.0, 273.15),
        "K" => (6, 1.0, 0.0),
        "°F" => (6, 5.0 / 9.0, 255.372_222_222),
        "B" => (7, 1.0, 0.0),
        "kB" | "KB" => (7, 1e3, 0.0),
        "MB" => (7, 1e6, 0.0),
        "GB" => (7, 1e9, 0.0),
        "TB" => (7, 1e12, 0.0),
        _ => return None,
    })
}

/// „5 km in m“ → „5000 m“.
fn convert(text: &str) -> Option<String> {
    let mut words = text.split_whitespace().rev();
    let (to_name, word, from_name) = (words.next()?, words.next()?, words.next()?);
    if word != "in" {
        return None;
    }
    // Zahl und Einheit dürfen zusammenstehen: „5km in m“.
    let glued = from_name.find(|c: char| !(c.is_ascii_digit() || ",.-−".contains(c))).filter(|&i| i > 0);
    let (amount, from_name) = match glued {
        Some(i) => (number(&from_name[..i])?, &from_name[i..]),
        None => (number(words.next()?)?, from_name),
    };
    let (from, to) = (unit(from_name)?, unit(to_name)?);
    if from.0 != to.0 {
        return None;
    }
    let value = (amount * from.1 + from.2 - to.2) / to.1;
    // Rundungsreste aus der Umrechnung nicht anzeigen.
    let value = (value * 1e6).round() / 1e6;
    Some(format!("{} {to_name}", format_number(value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_from_the_lines_above() {
        let above = ["a = 5", "b = a·2 = 10", "Summe: offen"];
        assert_eq!(result(&above, "b+a=").as_deref(), Some("15"));
        assert_eq!(result(&above, "c = a*b=").as_deref(), Some("50"));
        assert_eq!(result(&above, "a="), None);
        assert_eq!(result(&[], "12*3+1=").as_deref(), Some("37"));
    }

    #[test]
    fn units() {
        assert_eq!(result(&[], "5 km in m=").as_deref(), Some("5000 m"));
        assert_eq!(result(&[], "Strecke: 250cm in m =").as_deref(), Some("2,5 m"));
        assert_eq!(result(&[], "100 °C in °F=").as_deref(), Some("212 °F"));
        assert_eq!(result(&[], "90 km/h in m/s=").as_deref(), Some("25 m/s"));
        assert_eq!(result(&[], "5 km in kg="), None);
    }
}
