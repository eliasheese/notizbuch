//! Schnellwechsler (⌘O) und Befehlspalette (⇧⌘P): ein Suchfeld, darunter die Treffer.

use crate::app::{page_title, App};
use crate::commands::Cmd;
use crate::mac;
use crate::macos::MItem;
use eframe::egui::{self, vec2, Align2, Id, Key, Modifiers, RichText};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Pages,
    Commands,
}

pub struct Palette {
    pub kind: Kind,
    pub query: String,
    pick: usize,
}

impl Palette {
    pub fn new(kind: Kind) -> Self {
        Palette { kind, query: String::new(), pick: 0 }
    }
}

enum Target {
    Page(u64),
    Command(Cmd),
}

struct Entry {
    title: String,
    detail: String,
    target: Target,
}

/// Wie gut `query` passt (kleiner ist besser); `None`, wenn gar nicht. Alle Wörter müssen vorkommen,
/// notfalls reicht, dass die Buchstaben der Reihe nach im Titel stehen.
pub fn score(title: &str, detail: &str, query: &str) -> Option<u32> {
    let (t, q) = (title.to_lowercase(), query.trim().to_lowercase());
    if q.is_empty() || t.starts_with(&q) {
        return Some(0);
    }
    if t.contains(&q) {
        return Some(1);
    }
    let all = format!("{t} {}", detail.to_lowercase());
    if q.split_whitespace().all(|w| all.contains(w)) {
        return Some(2);
    }
    let mut rest = t.chars();
    q.chars().filter(|c| !c.is_whitespace()).all(|c| rest.any(|x| x == c)).then_some(3)
}

/// „⇧⌘P“ aus Taste und Umschalttasten eines Menüeintrags.
pub fn shortcut(key: &str, mods: u8) -> String {
    if key.is_empty() {
        return String::new();
    }
    let mut s = String::new();
    for (bit, sign) in [(crate::macos::CTRL, "⌃"), (crate::macos::ALT, "⌥"), (crate::macos::SHIFT, "⇧"), (crate::macos::CMD, "⌘")] {
        if mods & bit != 0 {
            s.push_str(sign);
        }
    }
    s + &key.to_uppercase()
}

/// Alle Menüeinträge als flache Liste: (Titel, Menüpfad, Kurzbefehl, Aktion).
pub fn flatten(path: &str, items: Vec<MItem>, out: &mut Vec<(String, String, String, Cmd)>) {
    for i in items {
        match i {
            MItem::Item { title, cmd, key, mods, .. } => out.push((title, path.to_string(), shortcut(key, mods), cmd)),
            MItem::Sub(name, sub) => flatten(&format!("{path} › {name}"), sub, out),
            MItem::Sep | MItem::Label(_) => {}
        }
    }
}

impl App {
    /// Die Befehle der Menüleiste; was ein Textfeld mit Auswahl braucht, fehlt.
    pub fn command_list(&self) -> Vec<(String, String, String, Cmd)> {
        let mut out = vec![];
        for (menu, items) in self.menus() {
            flatten(menu, items, &mut out);
        }
        out.retain(|c| !matches!(c.3, Cmd::Cut | Cmd::Copy | Cmd::Paste | Cmd::PastePlain | Cmd::SelectAll | Cmd::Commands));
        out
    }

    /// Seiten, die zu `query` passen: Titel und Ort. Gesperrte Abschnitte bleiben außen vor.
    pub fn page_titles(&self, query: &str) -> Vec<(String, String)> {
        self.entries(Kind::Pages, query).into_iter().map(|e| (e.title, e.detail)).collect()
    }

    fn entries(&self, kind: Kind, query: &str) -> Vec<Entry> {
        let mut found: Vec<(u32, Entry)> = vec![];
        let mut add = |title: String, detail: String, target| {
            if let Some(s) = score(&title, &detail, query) {
                found.push((s, Entry { title, detail, target }));
            }
        };
        match kind {
            Kind::Pages => {
                let mut pages = vec![];
                for nb in &self.lib.notebooks {
                    for sec in nb.sections.iter().filter(|s| !self.is_locked(s.id)) {
                        pages.extend(sec.pages.iter().map(|p| (p.modified.max(p.created), p.id, page_title(p), format!("{} › {}", nb.name, sec.name))));
                    }
                }
                // Ohne Eingabe stehen die zuletzt geänderten oben.
                pages.sort_by(|a, b| b.0.cmp(&a.0));
                pages.into_iter().for_each(|(_, id, t, d)| add(t, d, Target::Page(id)));
            }
            Kind::Commands => {
                for (title, path, keys, cmd) in self.command_list() {
                    let detail = if keys.is_empty() { path } else { format!("{path}   {keys}") };
                    add(title, detail, Target::Command(cmd));
                }
            }
        }
        found.sort_by_key(|f| f.0);
        found.into_iter().map(|f| f.1).take(50).collect()
    }
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut pal) = app.palette.take() else { return };
    let p = mac::pal();
    let (up, down, enter, esc) = ctx.input_mut(|i| {
        let mut key = |k| i.consume_key(Modifiers::NONE, k);
        (key(Key::ArrowUp), key(Key::ArrowDown), key(Key::Enter), key(Key::Escape))
    });
    let entries = app.entries(pal.kind, &pal.query);
    let n = entries.len();
    if n > 0 {
        pal.pick = pal.pick.min(n - 1);
        if down {
            pal.pick = (pal.pick + 1) % n;
        }
        if up {
            pal.pick = (pal.pick + n - 1) % n;
        }
    }
    let mut chosen = (enter && n > 0).then_some(pal.pick);
    let area = egui::Window::new("palette")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_width(520.0);
            let hint = if pal.kind == Kind::Pages { "Seite öffnen …" } else { "Befehl suchen …" };
            let id = Id::new("palette_field");
            let r = mac::search_field(ui, &mut pal.query, hint, 520.0, id);
            if r.changed() {
                pal.pick = 0;
            }
            ui.memory_mut(|m| m.request_focus(id));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
                for (i, e) in entries.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), egui::Sense::click());
                    let on = i == pal.pick;
                    if on {
                        ui.painter().rect_filled(rect, 7.0, p.accent);
                        if up || down {
                            ui.scroll_to_rect(rect, None);
                        }
                    } else {
                        mac::row_hover(ui, &resp, rect, false);
                    }
                    let (a, b) = if on { (p.on_accent, p.on_accent.gamma_multiply(0.85)) } else { (p.label, p.secondary) };
                    let clip = ui.painter().with_clip_rect(rect);
                    clip.text(rect.left_top() + vec2(10.0, 5.0), Align2::LEFT_TOP, &e.title, mac::font(13.0), a);
                    clip.text(rect.left_top() + vec2(10.0, 23.0), Align2::LEFT_TOP, &e.detail, mac::font(11.0), b);
                    if resp.clicked() {
                        chosen = Some(i);
                    }
                }
                if entries.is_empty() {
                    ui.label(RichText::new("Nichts gefunden").color(p.secondary));
                }
            });
        });
    let outside = area.is_some_and(|a| a.response.clicked_elsewhere()) && chosen.is_none();
    if let Some(e) = chosen.and_then(|i| entries.into_iter().nth(i)) {
        match e.target {
            Target::Page(id) => app.go_page_id(id),
            // Erst im nächsten Bild, wenn das Suchfeld den Fokus abgegeben hat.
            Target::Command(c) => app.pending_cmd = Some(c),
        }
        ctx.memory_mut(|m| m.surrender_focus(Id::new("palette_field")));
        ctx.request_repaint();
    } else if !esc && !outside {
        app.palette = Some(pal);
    } else {
        ctx.memory_mut(|m| m.surrender_focus(Id::new("palette_field")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching() {
        assert_eq!(score("Besprechung", "", "bes"), Some(0));
        assert_eq!(score("Besprechung", "", "sprech"), Some(1));
        assert_eq!(score("Plan", "Arbeit › Projekte", "plan projekte"), Some(2));
        assert_eq!(score("Besprechung", "", "bspr"), Some(3));
        assert_eq!(score("Besprechung", "", "xyz"), None);
    }

    #[test]
    fn shortcut_text() {
        use crate::macos::{CMD, SHIFT};
        assert_eq!(shortcut("p", CMD | SHIFT), "⇧⌘P");
        assert_eq!(shortcut("", 0), "");
    }
}
