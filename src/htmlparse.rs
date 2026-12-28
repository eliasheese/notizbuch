//! A small, forgiving HTML reader: tags, attributes (with `>` inside quotes), comments, scripts,
//! entities, and unclosed or crossed tags give a tree instead of a regex's guess. Used by the importer.

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text(String),
    Element { tag: String, children: Vec<Node> },
}

const VOID: [&str; 14] = ["br", "hr", "img", "input", "meta", "link", "area", "base", "col", "embed", "source", "track", "wbr", "param"];
/// The deepest nesting that is kept; deeper tags are folded into their parent (no stack overflow).
const MAX_DEPTH: usize = 128;

/// `&amp;`, `&auml;` … and `&#228;` / `&#xE4;`.
pub fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.char_indices().take(12).find(|(_, c)| *c == ';').map(|(i, _)| i);
        let decoded = end.and_then(|e| entity(&rest[1..e]));
        match (decoded, end) {
            (Some(c), Some(e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<char> {
    if let Some(num) = name.strip_prefix('#') {
        let code = match num.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => num.parse().ok()?,
        };
        return char::from_u32(code).filter(|c| *c != '\0');
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "auml" => 'ä',
        "ouml" => 'ö',
        "uuml" => 'ü',
        "Auml" => 'Ä',
        "Ouml" => 'Ö',
        "Uuml" => 'Ü',
        "szlig" => 'ß',
        "euro" => '€',
        "copy" => '©',
        "reg" => '®',
        "hellip" => '…',
        "ndash" => '–',
        "mdash" => '—',
        "laquo" => '«',
        "raquo" => '»',
        "bdquo" => '„',
        "ldquo" => '“',
        "rdquo" => '”',
        "lsquo" => '‘',
        "rsquo" => '’',
        "middot" | "bull" => '·',
        "deg" => '°',
        "times" => '×',
        _ => return None,
    })
}

/// Reads HTML into a list of top-level nodes.
pub fn parse(html: &str) -> Vec<Node> {
    // Stack of open elements; the bottom entry is the root.
    let mut stack: Vec<(String, Vec<Node>)> = vec![(String::new(), vec![])];
    let b = html.as_bytes();
    let mut i = 0;
    let mut text_start = 0;
    let push_text = |stack: &mut Vec<(String, Vec<Node>)>, s: &str| {
        if !s.is_empty() {
            if let Some(top) = stack.last_mut() {
                top.1.push(Node::Text(decode_entities(s)));
            }
        }
    };
    while i < b.len() {
        if b[i] != b'<' {
            i += 1;
            continue;
        }
        let rest = &html[i..];
        // Comments, doctype, CDATA, processing instructions: dropped.
        if rest.starts_with("<!--") {
            push_text(&mut stack, &html[text_start..i]);
            i = rest.find("-->").map_or(html.len(), |e| i + e + 3);
            text_start = i;
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            push_text(&mut stack, &html[text_start..i]);
            i = rest.find('>').map_or(html.len(), |e| i + e + 1);
            text_start = i;
            continue;
        }
        let closing = rest.starts_with("</");
        let name_at = i + 1 + closing as usize;
        let name_len = html[name_at..].bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'-' || *c == b':').count();
        if name_len == 0 {
            // A lone `<` in the text.
            i += 1;
            continue;
        }
        push_text(&mut stack, &html[text_start..i]);
        let tag = html[name_at..name_at + name_len].to_ascii_lowercase();
        // To the closing `>`, skipping quoted attribute values.
        let mut j = name_at + name_len;
        let mut quote = 0u8;
        while j < b.len() {
            match (quote, b[j]) {
                (0, b'>') => break,
                (0, q @ (b'"' | b'\'')) => quote = q,
                (q, c) if q != 0 && c == q => quote = 0,
                _ => {}
            }
            j += 1;
        }
        let self_closing = j > 0 && j <= b.len() && b.get(j - 1) == Some(&b'/');
        i = (j + 1).min(html.len());
        text_start = i;
        if closing {
            if let Some(pos) = stack.iter().rposition(|(t, _)| *t == tag) {
                if pos > 0 {
                    while stack.len() > pos {
                        close_top(&mut stack);
                    }
                }
            }
            continue;
        }
        if tag == "script" || tag == "style" {
            // Raw text up to the closing tag, not parsed.
            let lower_rest = html[i..].to_ascii_lowercase();
            let end = lower_rest.find(&format!("</{tag}")).map_or(html.len(), |e| i + e);
            i = html[end..].find('>').map_or(html.len(), |e| end + e + 1);
            text_start = i;
            continue;
        }
        // A new <li>, <p>, <td> … closes an open one of its own kind (`<li>a<li>b`).
        if matches!(tag.as_str(), "li" | "p" | "td" | "th" | "tr" | "option") {
            if let Some(pos) = stack.iter().rposition(|(t, _)| *t == tag) {
                let blocked = stack[pos + 1..].iter().any(|(t, _)| matches!(t.as_str(), "ul" | "ol" | "table" | "div"));
                if pos > 0 && !blocked {
                    while stack.len() > pos {
                        close_top(&mut stack);
                    }
                }
            }
        }
        if VOID.contains(&tag.as_str()) || self_closing {
            if let Some(top) = stack.last_mut() {
                top.1.push(Node::Element { tag, children: vec![] });
            }
        } else if stack.len() < MAX_DEPTH {
            stack.push((tag, vec![]));
        }
    }
    push_text(&mut stack, &html[text_start.min(html.len())..]);
    while stack.len() > 1 {
        close_top(&mut stack);
    }
    stack.pop().map(|(_, c)| c).unwrap_or_default()
}

fn close_top(stack: &mut Vec<(String, Vec<Node>)>) {
    if let Some((tag, children)) = stack.pop() {
        if let Some(parent) = stack.last_mut() {
            parent.1.push(Node::Element { tag, children });
        }
    }
}

impl Node {
    /// All the text below, tags dropped.
    pub fn text(&self) -> String {
        match self {
            Node::Text(t) => t.clone(),
            Node::Element { children, .. } => children.iter().map(|c| c.text()).collect(),
        }
    }
}
