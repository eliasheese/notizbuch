//! Rechnen in Tabellen: eine Zelle mit „=“ am Anfang zeigt ihr Ergebnis, z. B. „=A1+B2“ oder
//! „=SUMME(A1:A3)“. Spalten heißen A, B, C …, Zeilen 1, 2, 3 ….

use crate::math::format_number;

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
    match value(cells, r, c, &mut vec![]) {
        Some(v) if v.is_finite() => format_number(v),
        _ => "#Fehler".into(),
    }
}

/// Zahl in einer Zelle; „1.234,50 €“ zählt als 1234,5.
pub fn number(text: &str) -> Option<f64> {
    let t: String = text.chars().filter(|c| !c.is_whitespace() && *c != '€' && *c != '%').collect();
    let t = t.replace('−', "-");
    let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t };
    t.parse().ok()
}

fn value(cells: &Cells, r: usize, c: usize, open: &mut Vec<(usize, usize)>) -> Option<f64> {
    let text = cells.get(r)?.get(c)?.trim();
    let Some(formula) = text.strip_prefix('=') else { return number(text) };
    // Kreise (A1 verweist auf sich selbst) und endlose Ketten abbrechen.
    if open.contains(&(r, c)) || open.len() > 50 {
        return None;
    }
    open.push((r, c));
    let v = expression(cells, formula, open);
    open.pop();
    v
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

fn expression(cells: &Cells, formula: &str, open: &mut Vec<(usize, usize)>) -> Option<f64> {
    let s: Vec<char> = formula.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let rest: String = s[i..].iter().collect::<String>().to_uppercase();
        let function = ["SUMME(", "MITTELWERT(", "MIN(", "MAX(", "ANZAHL("].into_iter().find(|f| rest.starts_with(f));
        if let Some(f) = function {
            let from = i + f.chars().count();
            let to = from + s[from..].iter().position(|c| *c == ')')?;
            let numbers = list(cells, &s[from..to], open)?;
            let v = match f {
                "SUMME(" => numbers.iter().sum(),
                "MITTELWERT(" if !numbers.is_empty() => numbers.iter().sum::<f64>() / numbers.len() as f64,
                "MIN(" => numbers.iter().copied().reduce(f64::min)?,
                "MAX(" => numbers.iter().copied().reduce(f64::max)?,
                "ANZAHL(" => numbers.len() as f64,
                _ => return None,
            };
            out.push_str(&format!("({v})"));
            i = to + 1;
        } else if let Some((r, c, len)) = reference(&s[i..]) {
            // Eine leere Zelle zählt als 0.
            let cell = cells.get(r)?.get(c)?;
            let v = if cell.trim().is_empty() { 0.0 } else { value(cells, r, c, open)? };
            out.push_str(&format!("({v})"));
            i += len;
        } else {
            out.push(s[i]);
            i += 1;
        }
    }
    crate::graph::eval(&out, 0.0)
}

/// Die Zahlen aus „A1:B3; C4; 5“. Leere und Textzellen zählen nicht mit.
fn list(cells: &Cells, args: &[char], open: &mut Vec<(usize, usize)>) -> Option<Vec<f64>> {
    let mut out = vec![];
    for part in args.split(|c| *c == ';') {
        let Some((r, c, len)) = reference(part) else {
            out.push(number(&part.iter().collect::<String>())?);
            continue;
        };
        let (r2, c2) = match part.get(len) {
            Some(':') => {
                let (r2, c2, _) = reference(&part[len + 1..])?;
                (r2, c2)
            }
            None => (r, c),
            _ => return None,
        };
        for row in r.min(r2)..=r.max(r2).min(cells.len().saturating_sub(1)) {
            for col in c.min(c2)..=c.max(c2) {
                let Some(text) = cells.get(row).and_then(|x| x.get(col)) else { continue };
                if is_formula(text.trim()) {
                    out.push(value(cells, row, col, open)?);
                } else if let Some(v) = number(text) {
                    out.push(v);
                }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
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
        assert_eq!(display(&t, 3, 1), "#Fehler");
        assert_eq!(display(&t, 0, 0), "Brot");
    }

    #[test]
    fn circles_end_with_an_error() {
        let t = table(&[&["=B1", "=A1"]]);
        assert_eq!(display(&t, 0, 0), "#Fehler");
    }
}
