//! Charts drawn from a table on the same page: bars, lines or a pie.

/// What a chart shows: labels of the rows, names and values of the series (one per further column).
#[derive(Debug, PartialEq)]
pub struct Data {
    pub labels: Vec<String>,
    pub names: Vec<String>,
    pub series: Vec<Vec<f64>>,
}

/// A number as written in a cell: „1.234,5“, „12,5“ or „3.5“; anything else is none.
pub fn number(s: &str) -> Option<f64> {
    let t = s.trim().trim_end_matches('%').trim();
    if t.is_empty() {
        return None;
    }
    let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t.to_string() };
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// First column gives the labels; every further column with numbers is a series. With a header the first row names them.
pub fn read(cells: &[Vec<String>], header: bool) -> Data {
    let cols = cells.first().map_or(0, |r| r.len());
    let start = usize::from(header && cells.len() > 1);
    let rows = &cells[start.min(cells.len())..];
    let labels: Vec<String> = rows.iter().map(|r| r.first().cloned().unwrap_or_default()).collect();
    let mut names = vec![];
    let mut series = vec![];
    for c in 1..cols {
        let vals: Vec<Option<f64>> = rows.iter().map(|r| r.get(c).and_then(|s| number(s))).collect();
        if vals.iter().any(|v| v.is_some()) {
            names.push(if start == 1 { cells[0][c].clone() } else { format!("Reihe {c}") });
            series.push(vals.into_iter().map(|v| v.unwrap_or(0.0)).collect());
        }
    }
    Data { labels, names, series }
}

/// Round axis steps: 1, 2 or 5 times a power of ten.
pub fn nice_step(range: f64, lines: f64) -> f64 {
    if range <= 0.0 {
        return 1.0;
    }
    let raw = range / lines.max(1.0);
    let mag = 10f64.powf(raw.log10().floor());
    let f = raw / mag;
    mag * if f <= 1.0 { 1.0 } else if f <= 2.0 { 2.0 } else if f <= 5.0 { 5.0 } else { 10.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect()
    }
    #[test]
    fn reads_series() {
        let cells = t(&[&["Monat", "Umsatz", "Notiz"], &["Jan", "1.200,5", "x"], &["Feb", "800", ""]]);
        let d = read(&cells, true);
        assert_eq!(d.labels, vec!["Jan", "Feb"]);
        assert_eq!(d.names, vec!["Umsatz"]);
        assert_eq!(d.series, vec![vec![1200.5, 800.0]]);
        let d = read(&cells, false);
        assert_eq!(d.labels.len(), 3);
    }
    #[test]
    fn steps() {
        assert_eq!(nice_step(100.0, 5.0), 20.0);
        assert_eq!(nice_step(7.0, 5.0), 2.0);
        assert_eq!(number("12,5%"), Some(12.5));
        assert_eq!(number("abc"), None);
    }
}
