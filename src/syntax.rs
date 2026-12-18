//! Syntaxfarben für Codeabsätze: ein einfacher Zeilen-Einfärber, keine vollständige Sprachanalyse.

use crate::model::Rgb;

/// Die wählbaren Sprachen; 0 heißt ohne Farben.
pub const LANGS: [&str; 10] = ["Ohne Farben", "Rust", "Python", "JavaScript / TypeScript", "Swift", "C / C++ / Java", "JSON", "HTML / XML", "Shell", "SQL"];

/// Kurzname aus einem Markdown-Zaun („```rust“) zur Sprachnummer.
pub fn lang_from_name(name: &str) -> u8 {
    match name.trim().to_lowercase().as_str() {
        "rust" | "rs" => 1,
        "python" | "py" => 2,
        "javascript" | "js" | "typescript" | "ts" | "jsx" | "tsx" => 3,
        "swift" => 4,
        "c" | "cpp" | "c++" | "java" | "kotlin" | "go" | "cs" | "csharp" => 5,
        "json" => 6,
        "html" | "xml" | "svg" => 7,
        "sh" | "bash" | "zsh" | "shell" => 8,
        "sql" => 9,
        _ => 0,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tok {
    Plain,
    Keyword,
    Str,
    Comment,
    Number,
}

fn keywords(lang: u8) -> &'static [&'static str] {
    match lang {
        1 => &["fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "use", "mod", "match", "if", "else", "for", "while", "loop", "return", "self", "Self", "const", "static", "as", "in", "ref", "move", "where", "true", "false", "break", "continue", "type", "unsafe", "async", "await", "dyn", "crate"],
        2 => &["def", "class", "import", "from", "as", "if", "elif", "else", "for", "while", "return", "with", "try", "except", "finally", "raise", "lambda", "pass", "None", "True", "False", "and", "or", "not", "in", "is", "yield", "async", "await", "global", "break", "continue"],
        3 => &["function", "const", "let", "var", "class", "extends", "return", "if", "else", "for", "while", "import", "export", "from", "new", "this", "async", "await", "try", "catch", "throw", "switch", "case", "break", "continue", "typeof", "null", "undefined", "true", "false", "interface", "type", "default"],
        4 => &["func", "let", "var", "class", "struct", "enum", "protocol", "extension", "import", "return", "if", "else", "guard", "for", "while", "switch", "case", "self", "nil", "true", "false", "init", "private", "public", "static", "in", "try", "throws", "async", "await"],
        5 => &["int", "long", "short", "char", "float", "double", "void", "bool", "boolean", "class", "struct", "enum", "return", "if", "else", "for", "while", "switch", "case", "break", "continue", "new", "this", "public", "private", "protected", "static", "const", "final", "import", "package", "include", "null", "nullptr", "true", "false", "func", "var", "val", "fun"],
        8 => &["if", "then", "else", "elif", "fi", "for", "while", "do", "done", "case", "esac", "function", "return", "echo", "export", "local", "in", "cd", "exit"],
        9 => &["select", "from", "where", "insert", "into", "values", "update", "set", "delete", "create", "table", "drop", "alter", "join", "left", "right", "inner", "outer", "on", "group", "by", "order", "having", "limit", "and", "or", "not", "null", "as", "distinct", "union", "primary", "key", "index"],
        6 => &["true", "false", "null"],
        _ => &[],
    }
}

/// Eine Zeile in Abschnitte gleicher Art; `ranges` sind Zeichenbereiche.
pub fn tokens(line: &str, lang: u8) -> Vec<(usize, usize, Tok)> {
    let ch: Vec<char> = line.chars().collect();
    let mut out = vec![];
    if lang == 0 {
        return out;
    }
    let line_comment: &[&str] = match lang {
        2 | 8 => &["#"],
        9 => &["--"],
        6 | 7 => &[],
        _ => &["//"],
    };
    let sql = lang == 9;
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        let rest: String = ch[i..ch.len().min(i + 4)].iter().collect();
        if line_comment.iter().any(|m| rest.starts_with(m)) || (lang == 5 || lang == 3) && rest.starts_with("/*") {
            out.push((i, ch.len(), Tok::Comment));
            break;
        }
        if lang == 7 && rest.starts_with("<!--") {
            out.push((i, ch.len(), Tok::Comment));
            break;
        }
        if c == '"' || c == '\'' || (c == '`' && lang == 3) {
            // Ein einzelnes ' in Rust ist oft eine Lebensdauer: nur färben, wenn es bald wieder schließt.
            let mut j = i + 1;
            while j < ch.len() && ch[j] != c {
                j += if ch[j] == '\\' { 2 } else { 1 };
            }
            let char_lit = ch.get(i + 2) == Some(&'\'') || ch.get(i + 1) == Some(&'\\');
            if c != '\'' || lang != 1 || char_lit {
                let end = (j + 1).min(ch.len());
                out.push((i, end, Tok::Str));
                i = end;
                continue;
            }
        }
        if c.is_ascii_digit() && (i == 0 || !(ch[i - 1].is_alphanumeric() || ch[i - 1] == '_')) {
            let mut j = i;
            while j < ch.len() && (ch[j].is_ascii_alphanumeric() || ch[j] == '.' || ch[j] == '_') {
                j += 1;
            }
            out.push((i, j, Tok::Number));
            i = j;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let mut j = i;
            while j < ch.len() && (ch[j].is_alphanumeric() || ch[j] == '_') {
                j += 1;
            }
            let word: String = ch[i..j].iter().collect();
            let hit = if sql { keywords(lang).contains(&word.to_lowercase().as_str()) } else { keywords(lang).contains(&word.as_str()) };
            if hit {
                out.push((i, j, Tok::Keyword));
            }
            i = j;
            continue;
        }
        if lang == 7 && c == '<' {
            let mut j = i + 1;
            while j < ch.len() && ch[j] != '>' {
                j += 1;
            }
            out.push((i, (j + 1).min(ch.len()), Tok::Keyword));
            i = j + 1;
            continue;
        }
        i += 1;
    }
    out
}

/// Die Farbe je Zeichen; `None` bleibt in der Textfarbe.
pub fn colors(line: &str, lang: u8, dark: bool) -> Vec<Option<Rgb>> {
    let mut out = vec![None; line.chars().count()];
    for (a, b, t) in tokens(line, lang) {
        let col = match (t, dark) {
            (Tok::Plain, _) => continue,
            (Tok::Keyword, false) => [0xA6, 0x2B, 0x8C],
            (Tok::Keyword, true) => [0xE0, 0x7A, 0xC8],
            (Tok::Str, false) => [0xC2, 0x3A, 0x1F],
            (Tok::Str, true) => [0xF2, 0x8B, 0x72],
            (Tok::Comment, false) => [0x6E, 0x7B, 0x6A],
            (Tok::Comment, true) => [0x8A, 0x9A, 0x86],
            (Tok::Number, false) => [0x1C, 0x6E, 0xD6],
            (Tok::Number, true) => [0x6C, 0xB0, 0xFF],
        };
        for slot in out.iter_mut().take(b).skip(a) {
            *slot = Some(col);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_keywords_strings_comments() {
        let t = tokens("let x = \"a\"; // ok", 1);
        assert!(t.contains(&(0, 3, Tok::Keyword)));
        assert!(t.contains(&(8, 11, Tok::Str)));
        assert!(t.iter().any(|(a, _, k)| *a == 13 && *k == Tok::Comment));
        assert!(tokens("let x", 0).is_empty());
        assert_eq!(lang_from_name("Rust"), 1);
        assert_eq!(colors("fn", 1, false).len(), 2);
    }

    #[test]
    fn lifetimes_are_not_strings() {
        assert!(!tokens("fn f<'a>(x: &'a str)", 1).iter().any(|t| t.2 == Tok::Str));
    }
}
