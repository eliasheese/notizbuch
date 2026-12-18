//! Zeilenweiser Vergleich zweier Texte, für die Seitenversionen.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    Same,
    /// Steht nur in der alten Fassung.
    Removed,
    /// Steht nur in der neuen Fassung.
    Added,
}

/// Die Zeilen beider Texte in Reihenfolge, je mit ihrer Änderung (längste gemeinsame Teilfolge).
pub fn lines(old: &str, new: &str) -> Vec<(Change, String)> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    // Bei sehr langen Seiten nicht mehr vergleichen, die Tabelle würde zu groß.
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        return vec![];
    }
    let mut t = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            t[i][j] = if a[i] == b[j] { t[i + 1][j + 1] + 1 } else { t[i + 1][j].max(t[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = vec![];
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push((Change::Same, a[i].to_string()));
            i += 1;
            j += 1;
        } else if j >= b.len() || (i < a.len() && t[i + 1][j] >= t[i][j + 1]) {
            out.push((Change::Removed, a[i].to_string()));
            i += 1;
        } else {
            out.push((Change::Added, b[j].to_string()));
            j += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_added_and_removed_lines() {
        let d = lines("a\nb\nc", "a\nc\nd");
        assert_eq!(d, [(Change::Same, "a".into()), (Change::Removed, "b".into()), (Change::Same, "c".into()), (Change::Added, "d".into())]);
        assert!(lines("x", "x").iter().all(|(c, _)| *c == Change::Same));
    }
}
