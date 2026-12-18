//! Mindmaps aus einer Gliederung und Ablaufdiagramme aus Text. Hier nur Lesen und Anordnen; die Kästen sind
//! gewöhnliche Notizfelder, die Pfeile `Page.connectors` (sie folgen den Feldern beim Verschieben).

use crate::model::{Paragraph, ParaStyle};
use std::collections::HashMap;

pub const NODE_W: f32 = 150.0;
pub const NODE_H: f32 = 34.0;
const GAP_X: f32 = 70.0;
const GAP_Y: f32 = 18.0;

/// The outline of a note: (level, text). Headings count by their rank, other paragraphs by their indent.
pub fn outline(paras: &[Paragraph]) -> Vec<(usize, String)> {
    let level = |p: &Paragraph| match p.style {
        ParaStyle::PageTitle => 0,
        ParaStyle::H1 => 0,
        ParaStyle::H2 => 1,
        ParaStyle::H3 => 2,
        ParaStyle::H4 => 3,
        ParaStyle::H5 => 4,
        ParaStyle::H6 => 5,
        _ => p.indent as usize,
    };
    let has_heading = paras.iter().any(|p| !matches!(p.style, ParaStyle::Normal));
    paras
        .iter()
        .filter(|p| !p.text.trim().is_empty())
        // Plain paragraphs below headings hang one level under them.
        .map(|p| (level(p) + if has_heading && matches!(p.style, ParaStyle::Normal) { 1 } else { 0 }, p.text.trim().to_string()))
        .collect()
}

/// Positions (x, y of the top left corner) of an outline as a tree from left to right, and its edges (parent, child).
/// The first entry is the root; shallower entries after it are attached to the root, so any outline gives one tree.
pub fn tree(items: &[(usize, String)]) -> (Vec<[f32; 2]>, Vec<(usize, usize)>) {
    let n = items.len();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut stack: Vec<usize> = vec![];
    let mut depth = vec![0usize; n];
    for i in 0..n {
        while stack.last().is_some_and(|&j| items[j].0 >= items[i].0) {
            stack.pop();
        }
        parent[i] = stack.last().copied().or(if i == 0 { None } else { Some(0) });
        depth[i] = parent[i].map_or(0, |p| depth[p] + 1);
        stack.push(i);
    }
    let mut children: Vec<Vec<usize>> = vec![vec![]; n];
    for i in 1..n {
        if let Some(p) = parent[i] {
            children[p].push(i);
        }
    }
    // Leaves get rows one after the other; a parent sits in the middle of its children.
    let mut y = vec![0.0f32; n];
    let mut next = 0.0f32;
    fn place(i: usize, children: &[Vec<usize>], y: &mut [f32], next: &mut f32) {
        if children[i].is_empty() {
            y[i] = *next;
            *next += NODE_H + GAP_Y;
        } else {
            for &c in &children[i] {
                place(c, children, y, next);
            }
            y[i] = (y[children[i][0]] + y[*children[i].last().unwrap()]) / 2.0;
        }
    }
    if n > 0 {
        place(0, &children, &mut y, &mut next);
    }
    let pos = (0..n).map(|i| [depth[i] as f32 * (NODE_W + GAP_X), y[i]]).collect();
    let edges = (1..n).filter_map(|i| parent[i].map(|p| (p, i))).collect();
    (pos, edges)
}

/// Lines like `A -> B`, `A -> B: Beschriftung` or `A -> B -> C` become boxes and arrows: (names, (from, to, label)).
pub fn flow(text: &str) -> (Vec<String>, Vec<(usize, usize, String)>) {
    let mut names: Vec<String> = vec![];
    let mut edges: Vec<(usize, usize, String)> = vec![];
    let mut id = |name: &str, names: &mut Vec<String>| -> usize {
        let name = name.trim().to_string();
        match names.iter().position(|n| *n == name) {
            Some(i) => i,
            None => {
                names.push(name);
                names.len() - 1
            }
        }
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (chain, label) = match line.split_once(':') {
            Some((a, b)) => (a, b.trim().to_string()),
            None => (line, String::new()),
        };
        let norm = chain.replace("-->", "->").replace("→", "->").replace("=>", "->");
        let parts: Vec<&str> = norm.split("->").map(str::trim).filter(|p| !p.is_empty()).collect();
        if parts.len() == 1 {
            id(parts[0], &mut names);
            continue;
        }
        let ids: Vec<usize> = parts.iter().map(|p| id(p, &mut names)).collect();
        for (k, w) in ids.windows(2).enumerate() {
            // The label belongs to the last arrow of the line.
            let l = if k + 2 == ids.len() { label.clone() } else { String::new() };
            if w[0] != w[1] && !edges.iter().any(|e| e.0 == w[0] && e.1 == w[1]) {
                edges.push((w[0], w[1], l));
            }
        }
    }
    (names, edges)
}

/// Layers from left to right: a box sits one column right of its furthest predecessor (loops are cut).
pub fn layers(n: usize, edges: &[(usize, usize)]) -> Vec<[f32; 2]> {
    // Arrows that lead back to a box still being walked (loops) do not count for the columns.
    let mut state = vec![0u8; n];
    let mut forward: Vec<(usize, usize)> = vec![];
    fn walk(i: usize, edges: &[(usize, usize)], state: &mut [u8], forward: &mut Vec<(usize, usize)>) {
        state[i] = 1;
        for &(a, b) in edges.iter().filter(|e| e.0 == i) {
            match state[b] {
                1 => {}
                2 => forward.push((a, b)),
                _ => {
                    forward.push((a, b));
                    walk(b, edges, state, forward);
                }
            }
        }
        state[i] = 2;
    }
    // Start at boxes nothing points to, so the first line of the text is the left edge.
    for i in (0..n).filter(|i| !edges.iter().any(|e| e.1 == *i)).chain(0..n) {
        if state[i] == 0 {
            walk(i, edges, &mut state, &mut forward);
        }
    }
    let mut col = vec![0usize; n];
    for _ in 0..n {
        let mut changed = false;
        for &(a, b) in &forward {
            if col[b] < col[a] + 1 {
                col[b] = col[a] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut rows: HashMap<usize, usize> = HashMap::new();
    (0..n)
        .map(|i| {
            let r = rows.entry(col[i]).or_insert(0);
            let p = [col[i] as f32 * (NODE_W + GAP_X), *r as f32 * (NODE_H + GAP_Y + 10.0)];
            *r += 1;
            p
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_becomes_a_tree() {
        let items = vec![(0, "Wurzel".to_string()), (1, "A".into()), (2, "A1".into()), (2, "A2".into()), (1, "B".into())];
        let (pos, edges) = tree(&items);
        assert_eq!(edges, vec![(0, 1), (1, 2), (1, 3), (0, 4)]);
        assert_eq!(pos[0][0], 0.0);
        assert!(pos[2][0] > pos[1][0] && pos[1][0] > pos[0][0]);
        assert!(pos[3][1] > pos[2][1], "Kinder stehen untereinander");
        let mid = (pos[2][1] + pos[3][1]) / 2.0;
        assert!((pos[1][1] - mid).abs() < 0.01, "der Vater steht mittig");
    }

    #[test]
    fn flow_text_is_read() {
        let (names, edges) = flow("Start -> Prüfen\nPrüfen --> Ende: ok\nPrüfen -> Start: nein\nA -> B -> C\nEinzeln");
        assert_eq!(names, vec!["Start", "Prüfen", "Ende", "A", "B", "C", "Einzeln"]);
        assert_eq!(edges[1], (1, 2, "ok".to_string()));
        assert_eq!(edges.len(), 5);
        let pos = layers(names.len(), &edges.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>());
        assert!(pos[2][0] > pos[1][0], "Ende liegt rechts von Prüfen");
        // Kreise (Prüfen -> Start) laufen nicht endlos
        assert_eq!(pos.len(), 7);
        assert!(pos[1][0] > pos[0][0], "Prüfen liegt rechts von Start, trotz Schleife");
    }
}

use crate::app::App;
use crate::model::{Body, CardLook, Connector, Container};

impl App {
    /// The note a command works on: the selected one, else the one with the caret.
    fn source_note(&self) -> Option<u64> {
        let page = self.cur_page()?;
        let ok = |id: u64| page.items.iter().any(|c| c.id == id && matches!(c.body, Body::Text { .. }));
        self.selected.filter(|s| ok(*s)).or_else(|| self.target_para().map(|t| t.0))
    }

    /// New boxes with arrows below the existing content of the page.
    fn build_diagram(&mut self, boxes: Vec<(String, [f32; 2])>, edges: Vec<(usize, usize, String)>, replace: Option<u64>) {
        self.push_page_undo();
        let heights = self.heights.clone();
        let ids: Vec<u64> = boxes.iter().map(|_| self.lib.new_id()).collect();
        let Some(page) = self.cur_page_mut() else { return };
        let guess = |c: &Container| match &c.body {
            Body::Text { paras } => paras.len() as f32 * 20.0 + 14.0,
            Body::Image { h, .. } | Body::Graph { h, .. } | Body::Chart { h, .. } | Body::Embed { h, .. } | Body::Web { h, .. } => *h,
            _ => 80.0,
        };
        let mut y0 = page.items.iter().map(|c| c.y + heights.get(&c.id).copied().unwrap_or_else(|| guess(c))).fold(120.0f32, f32::max) + 70.0;
        let mut x0 = 48.0;
        // The text the diagram was made from gives way to it.
        if let Some(src) = replace {
            if let Some(i) = page.items.iter().position(|c| c.id == src) {
                let c = page.items.remove(i);
                (x0, y0) = (c.x, c.y);
                page.looks.remove(&src);
                page.connectors.retain(|k| k.from != src && k.to != src);
            }
        }
        for ((text, p), id) in boxes.into_iter().zip(&ids) {
            page.items.push(Container { id: *id, x: x0 + p[0], y: y0 + p[1], w: NODE_W, body: Body::Text { paras: vec![Paragraph::new(&text)] } });
            page.looks.insert(*id, CardLook { fill: Some([0xDD, 0xEA, 0xFB]), border: true, ..Default::default() });
        }
        for (a, b, label) in edges {
            page.connectors.push(Connector { from: ids[a], to: ids[b], label });
        }
        self.selected = None;
    }

    /// A mindmap from the outline of the chosen note (headings, indented lines); the page title is the middle.
    pub fn mindmap(&mut self) {
        let Some(cid) = self.source_note() else {
            self.status = "Wähle zuerst das Notizfeld mit der Gliederung (Überschriften oder eingerückte Zeilen)".into();
            return;
        };
        let Some(Body::Text { paras }) = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid)).map(|c| c.body.clone()) else { return };
        let mut items: Vec<(usize, String)> = outline(&paras).into_iter().map(|(l, t)| (l + 1, t)).collect();
        if items.is_empty() {
            self.status = "Das Notizfeld hat keinen Text".into();
            return;
        }
        let root = self.cur_page().map(crate::app::page_title).unwrap_or_default();
        items.insert(0, (0, root));
        let (pos, edges) = tree(&items);
        let boxes = items.into_iter().map(|i| i.1).zip(pos).collect();
        self.build_diagram(boxes, edges.into_iter().map(|(a, b)| (a, b, String::new())).collect(), None);
        self.status = "Mindmap erstellt: die Kästen sind normale Notizfelder, die Pfeile folgen ihnen".into();
    }

    /// A flow chart from lines like `Start -> Prüfen: ja` of the chosen note.
    pub fn flowchart(&mut self) {
        let Some(cid) = self.source_note() else {
            self.status = "Wähle zuerst das Notizfeld mit dem Ablauf (Zeilen wie „A -> B“ oder „A -> B: Beschriftung“)".into();
            return;
        };
        let text = self.cur_page().and_then(|p| p.items.iter().find(|c| c.id == cid).map(|c| c.plain_text(&p.maths))).unwrap_or_default();
        let (names, edges) = flow(&text);
        if names.is_empty() || edges.is_empty() {
            self.status = "Keine Zeilen mit „->“ gefunden, z. B. „Start -> Prüfen“".into();
            return;
        }
        let pos = layers(names.len(), &edges.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>());
        self.build_diagram(names.into_iter().zip(pos).collect(), edges, Some(cid));
        self.status = "Diagramm erstellt und den Text dadurch ersetzt (⌘Z bringt ihn zurück)".into();
    }

    /// Arrows between the notes of the group, in the order they were picked (⇧-click on the handles).
    pub fn connect_group(&mut self) {
        let ids = self.group.clone();
        if ids.len() < 2 {
            self.status = "Wähle zwei Notizfelder: eins anklicken, mit ⇧ am Griff ein zweites dazunehmen".into();
            return;
        }
        let mut chain: Vec<u64> = ids;
        if let Some(s) = self.selected.filter(|s| !chain.contains(s)) {
            chain.push(s);
        }
        self.push_page_undo();
        if let Some(page) = self.cur_page_mut() {
            for w in chain.windows(2) {
                if !page.connectors.iter().any(|c| c.from == w[0] && c.to == w[1]) {
                    page.connectors.push(Connector { from: w[0], to: w[1], label: String::new() });
                }
            }
        }
        self.status = "Pfeil gesetzt".into();
    }

    /// Takes the arrows of the selected notes away.
    pub fn disconnect_selected(&mut self) {
        let mut ids = self.group.clone();
        ids.extend(self.selected);
        self.push_page_undo();
        if let Some(page) = self.cur_page_mut() {
            let before = page.connectors.len();
            page.connectors.retain(|c| !ids.contains(&c.from) && !ids.contains(&c.to));
            let gone = before - page.connectors.len();
            self.status = if gone == 0 { "An den gewählten Feldern hängen keine Pfeile".into() } else { format!("{gone} Pfeil(e) entfernt") };
        }
    }
}

#[cfg(test)]
mod copy_tests {
    use crate::model::*;

    #[test]
    fn copied_pages_keep_arrows_and_looks_on_their_own_notes() {
        let mut lib = Library::sample();
        let mut page = Page::new(1, "x");
        let (a, b) = (lib.new_id(), lib.new_id());
        for id in [a, b] {
            page.items.push(Container { id, x: 0.0, y: 0.0, w: 100.0, body: Body::Text { paras: vec![Paragraph::new("t")] } });
        }
        page.looks.insert(a, CardLook { border: true, ..Default::default() });
        page.connectors.push(Connector { from: a, to: b, label: String::new() });
        let mut copy = page.clone();
        lib.fresh_note_ids(&mut copy);
        let (na, nb) = (copy.items[0].id, copy.items[1].id);
        assert!(na != a && nb != b);
        assert!(copy.looks.contains_key(&na) && !copy.looks.contains_key(&a));
        assert_eq!((copy.connectors[0].from, copy.connectors[0].to), (na, nb));
    }
}

#[cfg(test)]
mod picture_tests {
    use crate::model::CardLook;

    #[test]
    fn corrections_change_pixels() {
        let mut img = image::RgbaImage::from_pixel(2, 1, image::Rgba([200, 40, 40, 255]));
        CardLook { gray: 1, ..Default::default() }.correct(&mut img);
        let p = img.get_pixel(0, 0);
        assert!(p[0] == p[1] && p[1] == p[2]);
        let mut scan = image::RgbaImage::from_pixel(1, 1, image::Rgba([240, 240, 235, 255]));
        CardLook { gray: 2, ..Default::default() }.correct(&mut scan);
        assert!(scan.get_pixel(0, 0)[0] > 250);
        let mut dark = image::RgbaImage::from_pixel(1, 1, image::Rgba([60, 60, 60, 255]));
        CardLook { gray: 2, ..Default::default() }.correct(&mut dark);
        assert!(dark.get_pixel(0, 0)[0] < 5);
    }
}
