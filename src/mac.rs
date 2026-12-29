//! A small macOS-style design system on top of egui, following Apple's Human Interface Guidelines:
//! system accent colour, light/dark appearance with a smooth cross-fade, "Reduce Motion",
//! SF-style controls (switches, segmented controls, sidebar rows, search field, toolbar buttons)
//! and a handful of vector icons.

use eframe::egui::{
    self, epaint::Shadow, pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Margin, Painter,
    Rect, Response, Rounding, Sense, Shape, Stroke, TextStyle, Ui, Vec2, WidgetText,
};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// ------------------------------------------------------------------ global appearance state

static THEME_MIX: AtomicU32 = AtomicU32::new(0); // f32 bits, 0 = light, 1 = dark
static ACCENT_IDX: AtomicU32 = AtomicU32::new(5); // AppleAccentColor + 1; 5 = blue (default)
static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);
static INCREASE_CONTRAST: AtomicBool = AtomicBool::new(false);

pub fn theme_mix() -> f32 {
    f32::from_bits(THEME_MIX.load(Ordering::Relaxed))
}

pub fn set_theme_mix(t: f32) {
    THEME_MIX.store(t.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
}

pub fn reduce_motion() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

/// "Increase Contrast" of the macOS accessibility settings (read at start).
pub fn increase_contrast() -> bool {
    INCREASE_CONTRAST.load(Ordering::Relaxed)
}

/// Reads the user's macOS accent colour and the "Reduce Motion" and "Increase Contrast" settings.
pub fn read_system_prefs() {
    #[cfg(target_os = "macos")]
    {
        let read = |args: &[&str]| -> Option<String> {
            let out = std::process::Command::new("/usr/bin/defaults").args(args).output().ok()?;
            out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
        };
        if let Some(v) = read(&["read", "-g", "AppleAccentColor"]).and_then(|s| s.parse::<i32>().ok()) {
            ACCENT_IDX.store((v + 1) as u32, Ordering::Relaxed);
        } else {
            ACCENT_IDX.store(5, Ordering::Relaxed); // key missing = blue
        }
        if read(&["read", "com.apple.universalaccess", "reduceMotion"]).as_deref() == Some("1") {
            REDUCE_MOTION.store(true, Ordering::Relaxed);
        }
        if read(&["read", "com.apple.universalaccess", "increaseContrast"]).as_deref() == Some("1") {
            INCREASE_CONTRAST.store(true, Ordering::Relaxed);
        }
    }
}

/// Animation duration that honours "Reduce Motion".
pub fn dur(seconds: f32) -> f32 {
    if reduce_motion() {
        0.0
    } else {
        seconds
    }
}

/// An eased (cubic-out) boolean animation, the standard motion curve of this app.
pub fn anim(ctx: &egui::Context, id: Id, on: bool, seconds: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, dur(seconds), egui::emath::easing::cubic_out)
}

/// A number that snaps to its target: very fast start, short settle (ease-out quint), no overshoot.
/// A new target during the move continues from where the value is.
pub fn anim_snap(ctx: &egui::Context, id: Id, target: f32, seconds: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    // (from, to, start time)
    let (from, to, t0) = ctx.data(|d| d.get_temp::<(f32, f32, f64)>(id)).unwrap_or((target, target, now));
    let secs = dur(seconds) as f64;
    let at = |from: f32, to: f32, t0: f64| {
        let t = if secs <= 0.0 { 1.0 } else { ((now - t0) / secs).clamp(0.0, 1.0) as f32 };
        from + (to - from) * (1.0 - (1.0 - t).powi(5))
    };
    let (from, to, t0) = if (to - target).abs() > 0.01 { (at(from, to, t0), target, now) } else { (from, to, t0) };
    ctx.data_mut(|d| d.insert_temp(id, (from, to, t0)));
    if secs > 0.0 && now - t0 < secs {
        ctx.request_repaint();
    }
    at(from, to, t0)
}

/// Der Textcursor wie in VS Code: gleitet in ca. 0,1 s zur neuen Stelle, blinkt erst nach einer Pause.
/// Der eigene Cursor des Textfelds ist dafür ausgeblendet (Strich auf `NONE`); `native` ist dessen Stil.
pub fn smooth_caret(ui: &Ui, id: Id, out: &egui::text_edit::TextEditOutput, native: egui::Stroke) {
    let ctx = ui.ctx();
    let key = id.with("smooth_caret");
    let Some(range) = out.cursor_range.filter(|_| out.response.has_focus()) else {
        ctx.data_mut(|d| d.remove_temp::<(f32, f32, f64)>(key));
        return;
    };
    let now = ctx.input(|i| i.time);
    let r = out.galley.pos_from_cursor(&range.primary).translate(out.galley_pos.to_vec2());
    let (x, y) = (anim_snap(ctx, key.with("x"), r.center().x, 0.1), anim_snap(ctx, key.with("y"), r.top(), 0.1));
    // Zeitpunkt der letzten Bewegung: während des Tippens bleibt der Strich sichtbar.
    let (lx, ly, since) = ctx.data(|d| d.get_temp::<(f32, f32, f64)>(key)).unwrap_or((r.center().x, r.top(), now));
    let since = if (lx - r.center().x).abs() > 0.5 || (ly - r.top()).abs() > 0.5 { now } else { since };
    ctx.data_mut(|d| d.insert_temp(key, (r.center().x, r.top(), since)));
    let idle = now - since;
    let on = idle < 0.5 || ((idle - 0.5) / 0.53) as u32 % 2 == 1;
    if idle >= 0.5 {
        ctx.request_repaint_after(std::time::Duration::from_millis(530));
    }
    if on {
        ui.painter().line_segment([pos2(x, y), pos2(x, y + r.height())], egui::Stroke::new(native.width.max(1.5), native.color));
    }
}

/// A smoothly animated number (cubic ease-out towards the target).
pub fn anim_value(ctx: &egui::Context, id: Id, target: f32, seconds: f32) -> f32 {
    ctx.animate_value_with_time(id, target, dur(seconds))
}

pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

// ------------------------------------------------------------------ palette

/// Translucent colour, premultiplied in gamma space – the space egui blends in – so a
/// gray fill really reads as that gray over white and over black alike.
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let m = |v: u8| ((v as u16 * a as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(m(r), m(g), m(b), a)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// Semantic colours (macOS system colours), interpolated between light and dark.
#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    pub t: f32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub window: Color32,
    pub page: Color32,
    pub page_text: Color32,
    pub sidebar: Color32,
    pub glass_border: Color32,
    pub popover: Color32,
    pub label: Color32,
    pub secondary: Color32,
    pub tertiary: Color32,
    pub separator: Color32,
    pub hover: Color32,
    pub press: Color32,
    pub selection: Color32,
    pub control: Color32,
    pub control_border: Color32,
    pub field: Color32,
    pub group: Color32,
    pub thumb: Color32,
    pub track_off: Color32,
    pub destructive: Color32,
    pub shadow: Color32,
    // Zusätze für Skins mit klassischem Aufbau (im Standard-Skin = bestehende Flächen).
    pub titlebar: Color32,
    pub ribbon: Color32,
    pub rail: Color32,
    pub sections: Color32,
    pub pages: Color32,
    pub pages_sel: Color32,
    pub sections_sel: Color32,
    pub action: Color32,
}

fn accent_for(dark: bool) -> Color32 {
    let (l, d) = match ACCENT_IDX.load(Ordering::Relaxed) {
        0 => ([0x8C, 0x8C, 0x91], [0x98, 0x98, 0x9D]), // graphite
        1 => ([0xFF, 0x3B, 0x30], [0xFF, 0x45, 0x3A]),
        2 => ([0xF7, 0x82, 0x1B], [0xFF, 0x9F, 0x0A]),
        3 => ([0xE5, 0xA9, 0x00], [0xFF, 0xD6, 0x0A]),
        4 => ([0x34, 0xA8, 0x53], [0x30, 0xD1, 0x58]),
        6 => ([0xA5, 0x50, 0xA7], [0xBF, 0x5A, 0xF2]),
        7 => ([0xF7, 0x4F, 0x9E], [0xFF, 0x37, 0x5F]),
        _ => ([0x00, 0x7A, 0xFF], [0x0A, 0x84, 0xFF]),
    };
    let c = if dark { d } else { l };
    Color32::from_rgb(c[0], c[1], c[2])
}

impl Pal {
    fn light() -> Pal {
        Pal::skinned(Pal {
            dark: false,
            t: 0.0,
            accent: accent_for(false),
            on_accent: Color32::WHITE,
            window: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            page: Color32::WHITE,
            page_text: Color32::from_rgb(0x1D, 0x1D, 0x1F),
            sidebar: Color32::from_rgb(0xF2, 0xF2, 0xF5),
            glass_border: rgba(0, 0, 0, 16),
            popover: Color32::from_rgb(0xFA, 0xFA, 0xFC),
            label: Color32::from_rgb(0x1D, 0x1D, 0x1F),
            secondary: Color32::from_rgb(0x6E, 0x6E, 0x73),
            tertiary: Color32::from_rgb(0xA1, 0xA1, 0xA6),
            separator: Color32::from_rgb(0xE3, 0xE3, 0xE8),
            hover: rgba(0, 0, 0, 12),
            press: rgba(0, 0, 0, 22),
            selection: rgba(0, 0, 0, 18),
            control: Color32::WHITE,
            control_border: rgba(0, 0, 0, 30),
            field: rgba(118, 118, 128, 40),
            group: rgba(0, 0, 0, 8),
            thumb: Color32::WHITE,
            track_off: rgba(120, 120, 128, 50),
            destructive: Color32::from_rgb(0xFF, 0x3B, 0x30),
            shadow: rgba(0, 0, 0, 36),
            titlebar: Color32::TRANSPARENT,
            ribbon: Color32::TRANSPARENT,
            rail: Color32::TRANSPARENT,
            sections: Color32::TRANSPARENT,
            pages: Color32::TRANSPARENT,
            pages_sel: Color32::TRANSPARENT,
            sections_sel: Color32::TRANSPARENT,
            action: Color32::TRANSPARENT,
        })
    }
    fn dark() -> Pal {
        Pal::skinned(Pal {
            dark: true,
            t: 1.0,
            accent: accent_for(true),
            on_accent: Color32::WHITE,
            window: Color32::from_rgb(0x1E, 0x1E, 0x20),
            page: Color32::from_rgb(0x1E, 0x1E, 0x20),
            page_text: Color32::from_rgb(0xEC, 0xEC, 0xEE),
            sidebar: Color32::from_rgb(0x2A, 0x2A, 0x2D),
            glass_border: rgba(255, 255, 255, 30),
            popover: Color32::from_rgb(0x30, 0x30, 0x33),
            label: Color32::from_rgb(0xF2, 0xF2, 0xF7),
            secondary: Color32::from_rgb(0x98, 0x98, 0x9F),
            tertiary: Color32::from_rgb(0x63, 0x63, 0x68),
            separator: Color32::from_rgb(0x38, 0x38, 0x3B),
            hover: rgba(255, 255, 255, 22),
            press: rgba(255, 255, 255, 40),
            selection: rgba(255, 255, 255, 34),
            control: Color32::from_rgb(0x48, 0x48, 0x4C),
            control_border: rgba(255, 255, 255, 28),
            field: rgba(118, 118, 128, 92),
            group: rgba(255, 255, 255, 16),
            thumb: Color32::from_rgb(0x63, 0x63, 0x68),
            track_off: rgba(120, 120, 128, 110),
            destructive: Color32::from_rgb(0xFF, 0x45, 0x3A),
            shadow: rgba(0, 0, 0, 110),
            titlebar: Color32::TRANSPARENT,
            ribbon: Color32::TRANSPARENT,
            rail: Color32::TRANSPARENT,
            sections: Color32::TRANSPARENT,
            pages: Color32::TRANSPARENT,
            pages_sel: Color32::TRANSPARENT,
            sections_sel: Color32::TRANSPARENT,
            action: Color32::TRANSPARENT,
        })
    }
    /// Füllt die Zusatzfarben mit den bestehenden Flächen und legt dann den aktiven Skin darüber.
    fn skinned(mut p: Pal) -> Pal {
        p.titlebar = p.window;
        p.ribbon = p.window;
        p.rail = p.sidebar;
        p.sections = p.sidebar;
        p.pages = p.window;
        p.pages_sel = p.selection;
        p.sections_sel = p.selection;
        p.action = p.accent;
        for (name, c) in crate::skin::overrides(p.dark) {
            p.set(name, c);
        }
        p
    }
    fn set(&mut self, name: &str, c: Color32) {
        match name {
            "accent" => self.accent = c,
            "on_accent" => self.on_accent = c,
            "window" => self.window = c,
            "page" => self.page = c,
            "page_text" => self.page_text = c,
            "sidebar" => self.sidebar = c,
            "glass_border" => self.glass_border = c,
            "popover" => self.popover = c,
            "label" => self.label = c,
            "secondary" => self.secondary = c,
            "tertiary" => self.tertiary = c,
            "separator" => self.separator = c,
            "hover" => self.hover = c,
            "press" => self.press = c,
            "selection" => self.selection = c,
            "control" => self.control = c,
            "control_border" => self.control_border = c,
            "field" => self.field = c,
            "group" => self.group = c,
            "thumb" => self.thumb = c,
            "track_off" => self.track_off = c,
            "destructive" => self.destructive = c,
            "shadow" => self.shadow = c,
            "titlebar" => self.titlebar = c,
            "ribbon" => self.ribbon = c,
            "rail" => self.rail = c,
            "sections" => self.sections = c,
            "pages" => self.pages = c,
            "pages_sel" => self.pages_sel = c,
            "sections_sel" => self.sections_sel = c,
            "action" => self.action = c,
            _ => {}
        }
    }
    /// "Increase Contrast": text further from the background, lines and control edges clearly visible.
    fn stronger(mut self) -> Pal {
        let ink = if self.dark { Color32::WHITE } else { Color32::BLACK };
        self.secondary = mix(self.secondary, ink, 0.55);
        self.tertiary = mix(self.tertiary, ink, 0.5);
        self.separator = mix(self.separator, ink, 0.45);
        self.glass_border = mix(self.glass_border, ink, 0.5);
        self.control_border = mix(self.control_border, ink, 0.5);
        self
    }
    fn lerp(a: Pal, b: Pal, t: f32) -> Pal {
        let m = |x: Color32, y: Color32| mix(x, y, t);
        Pal {
            dark: t > 0.5,
            t,
            accent: m(a.accent, b.accent),
            on_accent: m(a.on_accent, b.on_accent),
            window: m(a.window, b.window),
            page: m(a.page, b.page),
            page_text: m(a.page_text, b.page_text),
            sidebar: m(a.sidebar, b.sidebar),
            glass_border: m(a.glass_border, b.glass_border),
            popover: m(a.popover, b.popover),
            label: m(a.label, b.label),
            secondary: m(a.secondary, b.secondary),
            tertiary: m(a.tertiary, b.tertiary),
            separator: m(a.separator, b.separator),
            hover: m(a.hover, b.hover),
            press: m(a.press, b.press),
            selection: m(a.selection, b.selection),
            control: m(a.control, b.control),
            control_border: m(a.control_border, b.control_border),
            field: m(a.field, b.field),
            group: m(a.group, b.group),
            thumb: m(a.thumb, b.thumb),
            track_off: m(a.track_off, b.track_off),
            destructive: m(a.destructive, b.destructive),
            shadow: m(a.shadow, b.shadow),
            titlebar: m(a.titlebar, b.titlebar),
            ribbon: m(a.ribbon, b.ribbon),
            rail: m(a.rail, b.rail),
            sections: m(a.sections, b.sections),
            pages: m(a.pages, b.pages),
            pages_sel: m(a.pages_sel, b.pages_sel),
            sections_sel: m(a.sections_sel, b.sections_sel),
            action: m(a.action, b.action),
        }
    }
}

/// The current palette (follows the animated light/dark mix).
pub fn pal() -> Pal {
    let t = theme_mix();
    let p = if t <= 0.0 {
        Pal::light()
    } else if t >= 1.0 {
        Pal::dark()
    } else {
        Pal::lerp(Pal::light(), Pal::dark(), t)
    };
    if increase_contrast() {
        p.stronger()
    } else {
        p
    }
}

pub fn accent() -> Color32 {
    pal().accent
}

// ------------------------------------------------------------------ fonts & style

pub fn ui_semibold() -> FontFamily {
    FontFamily::Name("ui_semibold".into())
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size * crate::skin::font_scale(), ui_semibold())
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size * crate::skin::font_scale())
}

/// egui style for the current palette: macOS metrics, overlay scroll bars, soft shadows.
pub fn apply_style(ctx: &egui::Context) {
    let p = pal();
    let sk = crate::skin::metrics();
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.window;
    v.window_fill = p.popover;
    v.window_stroke = Stroke::new(sk.hairline, p.glass_border);
    v.window_rounding = Rounding::same(sk.radius_window);
    v.menu_rounding = Rounding::same((sk.radius_window * 0.7).round());
    v.window_shadow = Shadow { offset: vec2(0.0, 12.0), blur: 40.0, spread: 0.0, color: p.shadow };
    v.popup_shadow = Shadow { offset: vec2(0.0, 6.0), blur: 22.0, spread: 0.0, color: p.shadow.gamma_multiply(0.8) };
    v.window_highlight_topmost = false;
    v.faint_bg_color = p.group;
    v.extreme_bg_color = if p.dark { Color32::from_rgb(0x26, 0x26, 0x29) } else { Color32::WHITE };
    v.code_bg_color = p.group;
    v.hyperlink_color = p.accent;
    v.warn_fg_color = Color32::from_rgb(0xFF, 0x9F, 0x0A);
    v.error_fg_color = p.destructive;
    v.selection.bg_fill = mix(p.page, p.accent, if p.dark { 0.45 } else { 0.28 });
    v.selection.stroke = Stroke::new(1.0_f32, p.label);
    v.text_cursor.stroke = Stroke::new(2.0_f32, p.accent);
    v.striped = false;
    v.indent_has_left_vline = false;
    v.collapsing_header_frame = false;
    v.interact_cursor = None;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.slider_trailing_fill = true;
    v.override_text_color = None;

    let r = Rounding::same(sk.radius_control);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.window;
    w.noninteractive.weak_bg_fill = p.window;
    w.noninteractive.bg_stroke = Stroke::new(sk.hairline, p.separator);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.label);
    w.noninteractive.rounding = r;

    w.inactive.bg_fill = p.track_off;
    w.inactive.weak_bg_fill = p.control;
    w.inactive.bg_stroke = Stroke::new(0.5_f32, p.control_border);
    w.inactive.fg_stroke = Stroke::new(1.2_f32, p.label);
    w.inactive.rounding = r;
    w.inactive.expansion = 0.0;

    w.hovered.bg_fill = p.track_off;
    w.hovered.weak_bg_fill = mix(p.control, p.label, 0.06);
    w.hovered.bg_stroke = Stroke::new(0.5_f32, p.control_border);
    w.hovered.fg_stroke = Stroke::new(1.4_f32, p.label);
    w.hovered.rounding = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.accent;
    w.active.weak_bg_fill = mix(p.control, p.label, 0.12);
    w.active.bg_stroke = Stroke::new(0.5_f32, p.control_border);
    w.active.fg_stroke = Stroke::new(1.4_f32, p.label);
    w.active.rounding = r;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.track_off;
    w.open.weak_bg_fill = mix(p.control, p.label, 0.08);
    w.open.bg_stroke = Stroke::new(0.5_f32, p.control_border);
    w.open.fg_stroke = Stroke::new(1.2_f32, p.label);
    w.open.rounding = r;

    ctx.style_mut(|st| {
        st.visuals = v;
        st.animation_time = dur(0.2);
        st.spacing.item_spacing = vec2(8.0, 5.0) * sk.spacing;
        st.spacing.button_padding = vec2(10.0, 4.0) * sk.spacing;
        st.spacing.interact_size = vec2(32.0, 24.0);
        st.spacing.menu_margin = Margin::same(6.0);
        st.spacing.window_margin = Margin::same(18.0);
        st.spacing.icon_width = 15.0;
        st.spacing.icon_width_inner = 9.0;
        st.spacing.icon_spacing = 6.0;
        st.spacing.combo_height = 320.0;
        st.spacing.scroll = egui::style::ScrollStyle::floating();
        st.spacing.scroll.bar_width = 7.0;
        st.spacing.scroll.floating_width = 3.0;
        st.spacing.scroll.bar_outer_margin = 2.0;
        st.interaction.tooltip_delay = 0.6;
        st.interaction.show_tooltips_only_when_still = true;
        use egui::TextStyle as T;
        // font() und semibold() tragen den Schriftfaktor des Skins schon in sich.
        st.text_styles.insert(T::Small, font(11.0));
        st.text_styles.insert(T::Body, font(13.0));
        st.text_styles.insert(T::Button, font(13.0));
        st.text_styles.insert(T::Heading, semibold(17.0));
        st.text_styles.insert(T::Monospace, FontId::monospace(12.0 * sk.font_scale));
    });
}

// ------------------------------------------------------------------ containers

/// A floating "glass" panel (sidebar, inspector): rounded, hairline border, soft shadow.
pub fn glass_frame(outer: Margin, inner: Margin) -> egui::Frame {
    let p = pal();
    egui::Frame::none()
        .fill(p.sidebar)
        .rounding(crate::skin::metrics().radius_panel)
        .stroke(Stroke::new(crate::skin::metrics().hairline, p.glass_border))
        .shadow(Shadow { offset: vec2(0.0, 2.0), blur: 14.0, spread: 0.0, color: p.shadow.gamma_multiply(0.45) })
        .outer_margin(outer)
        .inner_margin(inner)
}

/// A side panel that slides and fades in/out instead of popping. Content keeps its full width while
/// the panel animates, so nothing re-wraps.
#[allow(clippy::too_many_arguments)]
pub fn side_panel(
    ctx: &egui::Context,
    left: bool,
    id: &str,
    open: bool,
    default_w: f32,
    range: (f32, f32),
    frame: egui::Frame,
    separator: bool,
    add: impl FnOnce(&mut Ui),
) -> Option<Rect> {
    let base = Id::new(id);
    let t = anim(ctx, base.with("open"), open, 0.32);
    if t <= 0.0 {
        return None;
    }
    let wkey = base.with("w");
    let w = ctx.data(|d| d.get_temp::<f32>(wkey)).unwrap_or(default_w);
    let resting = t >= 1.0;
    let pid = if resting { id.to_string() } else { format!("{id}#anim") };
    let mut panel = if left { egui::SidePanel::left(pid) } else { egui::SidePanel::right(pid) };
    panel = panel.frame(frame).show_separator_line(separator && resting);
    panel = if resting {
        panel.resizable(true).default_width(w).width_range(range.0..=range.1)
    } else {
        panel.resizable(false).exact_width((w * t).max(1.0))
    };
    let margins = frame.inner_margin.sum().x + frame.outer_margin.sum().x;
    let r = panel.show(ctx, |ui| {
        if resting {
            add(ui);
        } else {
            let maxr = ui.max_rect();
            let inner_w = (w - margins).max(10.0);
            let full = if left {
                Rect::from_min_size(pos2(maxr.right() - inner_w, maxr.top()), vec2(inner_w, maxr.height()))
            } else {
                Rect::from_min_size(maxr.min, vec2(inner_w, maxr.height()))
            };
            ui.multiply_opacity(t);
            let clip = ui.clip_rect().intersect(maxr.expand(frame.inner_margin.left));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(full), |ui| {
                ui.set_clip_rect(clip);
                add(ui);
            });
        }
    });
    if resting {
        ctx.data_mut(|d| d.insert_temp(wkey, r.response.rect.width()));
    }
    Some(r.response.rect)
}

// ------------------------------------------------------------------ icons

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Sidebar,
    Plus,
    Close,
    Search,
    Undo,
    Redo,
    Expand,
    Collapse,
    Sort,
    Trash,
    Tag,
    Clock,
    Back,
    Forward,
    Star,
    Check,
}

pub fn paint_icon(painter: &Painter, c: egui::Pos2, icon: Icon, color: Color32) {
    let s = Stroke::new(1.5_f32, color);
    let line = |a: Vec2, b: Vec2| painter.line_segment([c + a, c + b], s);
    match icon {
        Icon::Sidebar => {
            let r = Rect::from_center_size(c, vec2(17.0, 13.0));
            painter.rect_stroke(r, 3.0, s);
            painter.line_segment([pos2(r.left() + 6.0, r.top()), pos2(r.left() + 6.0, r.bottom())], s);
            for i in 0..3 {
                let y = r.top() + 3.5 + i as f32 * 2.5;
                painter.line_segment([pos2(r.left() + 2.2, y), pos2(r.left() + 4.0, y)], Stroke::new(1.0_f32, color));
            }
        }
        Icon::Plus => {
            line(vec2(-6.0, 0.0), vec2(6.0, 0.0));
            line(vec2(0.0, -6.0), vec2(0.0, 6.0));
        }
        Icon::Close => {
            line(vec2(-4.0, -4.0), vec2(4.0, 4.0));
            line(vec2(-4.0, 4.0), vec2(4.0, -4.0));
        }
        Icon::Search => {
            painter.circle_stroke(c + vec2(-1.5, -1.5), 4.6, s);
            line(vec2(1.9, 1.9), vec2(5.5, 5.5));
        }
        Icon::Undo | Icon::Redo => {
            let flip = if icon == Icon::Redo { -1.0 } else { 1.0 };
            let center = c + vec2(1.0 * flip, 1.5);
            let pts: Vec<egui::Pos2> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 16.0 * 1.0);
                    center + vec2(a.cos() * 5.5 * flip, a.sin() * 5.0)
                })
                .collect();
            let tip = pts[0];
            painter.add(Shape::line(pts, s));
            painter.add(Shape::line(vec![tip + vec2(-3.0 * flip, -3.0), tip, tip + vec2(3.0 * flip, -2.5)], s));
        }
        Icon::Expand | Icon::Collapse => {
            let (o, i) = if icon == Icon::Expand { (6.5, 2.0) } else { (2.0, 6.5) };
            for (sx, sy) in [(1.0f32, -1.0f32), (-1.0, 1.0)] {
                let tip = c + vec2(sx * o, sy * o);
                line(vec2(sx * i, sy * i), vec2(sx * o, sy * o));
                let back = if icon == Icon::Expand { -3.5 } else { 3.5 };
                painter.line_segment([tip, tip + vec2(sx * back, 0.0)], s);
                painter.line_segment([tip, tip + vec2(0.0, sy * back)], s);
            }
        }
        Icon::Sort => {
            for (i, w) in [12.0f32, 8.5, 5.0].iter().enumerate() {
                let y = -4.0 + i as f32 * 4.0;
                line(vec2(-6.0, y), vec2(-6.0 + w, y));
            }
        }
        Icon::Trash => {
            let r = Rect::from_min_max(c + vec2(-4.5, -3.5), c + vec2(4.5, 6.5));
            painter.rect_stroke(r, 2.0, s);
            line(vec2(-6.5, -4.5), vec2(6.5, -4.5));
            line(vec2(-2.0, -6.5), vec2(2.0, -6.5));
            line(vec2(-1.5, -1.0), vec2(-1.5, 4.0));
            line(vec2(1.5, -1.0), vec2(1.5, 4.0));
        }
        Icon::Tag => {
            let pts = vec![c + vec2(-6.0, -6.0), c + vec2(0.5, -6.0), c + vec2(6.5, 0.0), c + vec2(0.0, 6.5), c + vec2(-6.0, 0.5)];
            painter.add(Shape::closed_line(pts, s));
            painter.circle_filled(c + vec2(-2.8, -2.8), 1.3, color);
        }
        Icon::Check => {
            painter.rect_stroke(egui::Rect::from_center_size(c, vec2(13.0, 13.0)), 3.0, s);
            line(vec2(-3.0, 0.2), vec2(-0.8, 2.6));
            line(vec2(-0.8, 2.6), vec2(3.4, -2.6));
        }
        Icon::Back | Icon::Forward => {
            let d = if icon == Icon::Back { 1.0 } else { -1.0 };
            line(vec2(2.5 * d, -5.0), vec2(-2.5 * d, 0.0));
            line(vec2(-2.5 * d, 0.0), vec2(2.5 * d, 5.0));
        }
        Icon::Star => {
            let pts: Vec<egui::Pos2> = (0..10)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
                    let r = if i % 2 == 0 { 7.0 } else { 3.0 };
                    c + vec2(a.cos() * r, a.sin() * r)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, s));
        }
        Icon::Clock => {
            painter.circle_stroke(c, 6.8, s);
            line(vec2(0.0, 0.3), vec2(0.0, -4.0));
            line(vec2(0.0, 0.3), vec2(3.0, 1.8));
        }
    }
}

/// A chevron that rotates from › (closed) to ⌄ (open).
/// Up/down chevron for pop-up buttons, as on macOS, instead of egui's filled triangle.
pub fn combo_icon(ui: &Ui, rect: Rect, _v: &egui::style::WidgetVisuals, _open: bool, _dir: egui::AboveOrBelow) {
    let c = rect.center();
    let col = pal().secondary;
    let s = Stroke::new(1.4_f32, col);
    ui.painter().add(egui::Shape::line(vec![c + vec2(-3.0, -1.5), c + vec2(0.0, -4.5), c + vec2(3.0, -1.5)], s));
    ui.painter().add(egui::Shape::line(vec![c + vec2(-3.0, 1.5), c + vec2(0.0, 4.5), c + vec2(3.0, 1.5)], s));
}

pub fn chevron(painter: &Painter, c: egui::Pos2, openness: f32, color: Color32) {
    let a = openness * std::f32::consts::FRAC_PI_2;
    let rot = |v: Vec2| vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos());
    let pts = vec![c + rot(vec2(-1.8, -4.0)), c + rot(vec2(2.2, 0.0)), c + rot(vec2(-1.8, 4.0))];
    painter.add(Shape::line(pts, Stroke::new(1.6_f32, color)));
}

// ------------------------------------------------------------------ controls

/// Tooltip and spoken name (VoiceOver) in one.
pub fn hint(resp: Response, tip: &str) -> Response {
    let label = crate::lang::tr(tip);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone()));
    resp.on_hover_text(label)
}

/// Keyboard focus (Tab) shows a soft ring around the control; with the pointer there is none.
/// The areas of the window in the order Tab walks through them: sidebar, page list, toolbar and ribbon, the page, the inspector, the status bar.
const TAB_ORDER: [&str; 6] = ["side", "pages", "top", "canvas", "inspector", "status"];

/// Widgets made from here on belong to this area (see `tab_redirect`).
pub fn tab_group(ctx: &egui::Context, name: &'static str) {
    ctx.data_mut(|d| d.insert_temp(Id::new("tab_marker"), name));
}

/// Remembers the first and the last focusable widget of each area in this pass.
fn tab_note(ctx: &egui::Context, id: Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let Some(name) = d.get_temp::<&'static str>(Id::new("tab_marker")) else { return };
        let key = Id::new(("tab_area", name));
        let cur = d.get_temp::<(u64, Id, Id)>(key);
        let new = match cur {
            Some((p, first, _)) if p == pass => (pass, first, id),
            _ => (pass, id, id),
        };
        d.insert_temp(key, new);
    });
}

/// Tab at the end of an area goes to the start of the next one (and Shift+Tab back), so the page list follows the sidebar
/// instead of coming after the whole ribbon. Inside an area egui's own order stays.
pub fn tab_redirect(ctx: &egui::Context, raw: &mut egui::RawInput) {
    let Some(at) = raw.events.iter().position(|e| matches!(e, egui::Event::Key { key: egui::Key::Tab, pressed: true, modifiers, .. } if !modifiers.command && !modifiers.alt && !modifiers.ctrl)) else { return };
    let shift = matches!(&raw.events[at], egui::Event::Key { modifiers, .. } if modifiers.shift);
    let Some(cur) = ctx.memory(|m| m.focused()) else { return };
    let now = ctx.cumulative_pass_nr();
    let areas: Vec<(Id, Id)> = ctx.data(|d| {
        TAB_ORDER
            .iter()
            .filter_map(|n| d.get_temp::<(u64, Id, Id)>(Id::new(("tab_area", *n))))
            .filter(|(p, _, _)| p + 3 >= now)
            .map(|(_, f, l)| (f, l))
            .collect()
    });
    let Some(g) = areas.iter().position(|(f, l)| if shift { *f == cur } else { *l == cur }) else { return };
    if areas.len() < 2 {
        return;
    }
    let target = if shift { areas[(g + areas.len() - 1) % areas.len()].1 } else { areas[(g + 1) % areas.len()].0 };
    raw.events.remove(at);
    ctx.memory_mut(|m| m.request_focus(target));
    ctx.data_mut(|d| d.insert_temp(Id::new("kbd_nav"), true));
    ctx.request_repaint();
}

pub fn focus_ring(ui: &Ui, resp: &Response, rect: Rect) {
    tab_note(ui.ctx(), resp.id);
    if resp.has_focus() && ui.ctx().data(|d| d.get_temp::<bool>(Id::new("kbd_nav"))).unwrap_or(false) {
        // On the top layer, inside the rectangle: neither the fill of a selected row nor the edge of a panel hides it.
        let top = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("focus_ring"))).with_clip_rect(ui.clip_rect().expand(2.0));
        top.rect_stroke(rect.shrink(1.0), 7.0, Stroke::new(2.0_f32, pal().accent));
    }
}

/// Borderless toolbar button: hover and selection fade in, a soft press state.
/// A small button at a fixed place; true when it was clicked.
pub fn tool_button_at(ui: &mut Ui, rect: Rect, label: &str, tip: &str) -> bool {
    let resp = ui.interact(rect, Id::new(("tool_at", label, rect.min.x as i32)), Sense::click());
    let p = pal();
    let hv = anim(ui.ctx(), resp.id.with("hv"), resp.hovered(), 0.14);
    ui.painter().rect_filled(rect, 7.0, p.hover.gamma_multiply(0.4 + 0.6 * hv));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(14.0), p.secondary);
    resp.on_hover_text(tip).clicked()
}

pub fn tool_button(ui: &mut Ui, text: impl Into<WidgetText>, selected: bool) -> Response {
    let text: WidgetText = text.into();
    let galley = text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Button);
    let size = vec2((galley.size().x + 16.0).max(28.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    focus_ring(ui, &resp, rect);
    if ui.is_rect_visible(rect) {
        let p = pal();
        let ctx = ui.ctx();
        let hv = anim(ctx, resp.id.with("hv"), resp.hovered(), 0.14);
        let sel = anim(ctx, resp.id.with("sel"), selected, 0.2);
        let down = anim(ctx, resp.id.with("down"), resp.is_pointer_button_down_on(), 0.08);
        let painter = ui.painter();
        let r = rect.shrink(down * 0.8);
        if hv > 0.0 {
            painter.rect_filled(r, 7.0, p.hover.gamma_multiply(hv));
        }
        if sel > 0.0 {
            painter.rect_filled(r, 7.0, p.accent.gamma_multiply(0.16 * sel));
        }
        if down > 0.0 {
            painter.rect_filled(r, 7.0, p.press.gamma_multiply(down));
        }
        let fallback = mix(p.label, p.accent, sel);
        painter.galley(rect.center() - galley.size() / 2.0, galley, fallback);
    }
    resp
}

/// Round icon-only button (toolbar / headers).
pub fn icon_button(ui: &mut Ui, icon: Icon, selected: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    focus_ring(ui, &resp, rect);
    if ui.is_rect_visible(rect) {
        let p = pal();
        let ctx = ui.ctx();
        let hv = anim(ctx, resp.id.with("hv"), resp.hovered(), 0.14);
        let sel = anim(ctx, resp.id.with("sel"), selected, 0.2);
        let down = anim(ctx, resp.id.with("down"), resp.is_pointer_button_down_on(), 0.08);
        let r = rect.shrink(down * 0.8);
        ui.painter().rect_filled(r, 7.0, p.hover.gamma_multiply(hv));
        if sel > 0.0 {
            ui.painter().rect_filled(r, 7.0, p.accent.gamma_multiply(0.16 * sel));
        }
        if down > 0.0 {
            ui.painter().rect_filled(r, 7.0, p.press.gamma_multiply(down));
        }
        let col = if ui.is_enabled() { mix(p.secondary, p.label, hv.max(sel * 0.0)) } else { p.tertiary };
        let col = mix(col, p.accent, sel);
        paint_icon(ui.painter(), rect.center(), icon, col);
    }
    resp
}

/// Filled push button (default = accent, destructive = red).
pub fn push_button(ui: &mut Ui, text: &str, kind: ButtonKind) -> Response {
    let p = pal();
    let text = &crate::lang::tr(text);
    let galley = WidgetText::from(egui::RichText::new(text).font(if kind == ButtonKind::Normal { font(13.0) } else { semibold(13.0) }))
        .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Button);
    let size = vec2((galley.size().x + 28.0).max(84.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    focus_ring(ui, &resp, rect);
    if ui.is_rect_visible(rect) {
        let hv = anim(ui.ctx(), resp.id.with("hv"), resp.hovered(), 0.14);
        let down = anim(ui.ctx(), resp.id.with("down"), resp.is_pointer_button_down_on(), 0.08);
        let (fill, text_col, stroke) = match kind {
            ButtonKind::Primary => (p.accent, Color32::WHITE, Stroke::NONE),
            ButtonKind::Destructive => (p.destructive, Color32::WHITE, Stroke::NONE),
            ButtonKind::Normal => (p.control, p.label, Stroke::new(0.5_f32, p.control_border)),
        };
        let fill = mix(fill, if p.dark { Color32::WHITE } else { Color32::BLACK }, hv * 0.05 + down * 0.1);
        let r = rect.shrink(down * 0.6);
        ui.painter().add(Shadow { offset: vec2(0.0, 1.0), blur: 3.0, spread: 0.0, color: p.shadow.gamma_multiply(0.35) }.as_shape(r, 7.0));
        ui.painter().rect(r, 7.0, fill, stroke);
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, text_col);
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Normal,
    Primary,
    Destructive,
}

/// macOS switch with an optional label to its left. Returns true when toggled.
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> bool {
    let p = pal();
    let label = &crate::lang::tr(label);
    let galley = WidgetText::from(label).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Body);
    let track = vec2(30.0, 18.0);
    let gap = if label.is_empty() { 0.0 } else { 8.0 };
    let size = vec2(galley.size().x + gap + track.x, 24.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    focus_ring(ui, &resp, rect);
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = anim(ui.ctx(), resp.id.with("sw"), *on, 0.22);
        let painter = ui.painter();
        painter.galley(pos2(rect.left(), rect.center().y - galley.size().y / 2.0), galley, p.label);
        let tr = Rect::from_min_size(pos2(rect.right() - track.x, rect.center().y - track.y / 2.0), track);
        painter.rect_filled(tr, track.y / 2.0, mix(p.track_off, p.accent, t));
        let knob_r = track.y / 2.0 - 1.5;
        let x = egui::lerp(tr.left() + track.y / 2.0..=tr.right() - track.y / 2.0, t);
        let kc = pos2(x, tr.center().y);
        painter.add(Shadow { offset: vec2(0.0, 1.0), blur: 3.0, spread: 0.0, color: Color32::from_black_alpha(60) }.as_shape(
            Rect::from_center_size(kc, Vec2::splat(knob_r * 2.0)),
            knob_r,
        ));
        painter.circle_filled(kc, knob_r, Color32::WHITE);
    }
    resp.changed()
}

/// Segmented control with a sliding, shadowed thumb. Returns the newly picked index.
/// True once if the segment that was already chosen was clicked again.
pub fn clicked_again(ui: &Ui, id: Id) -> bool {
    ui.ctx().data_mut(|d| d.remove_temp::<bool>(id.with("again"))).unwrap_or(false)
}

pub fn segmented(ui: &mut Ui, id: Id, labels: &[&str], current: usize, height: f32) -> Option<usize> {
    let p = pal();
    let shown: Vec<String> = labels.iter().map(|l| crate::lang::tr(l)).collect();
    let labels: Vec<&str> = shown.iter().map(|s| s.as_str()).collect();
    let labels = &labels[..];
    let galleys: Vec<_> = labels
        .iter()
        .map(|l| WidgetText::from(egui::RichText::new(*l).font(font(13.0))).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, TextStyle::Button))
        .collect();
    let seg_w: Vec<f32> = galleys.iter().map(|g| g.size().x + 26.0).collect();
    let total: f32 = seg_w.iter().sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, height), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, height / 2.0, p.field);
    let mut x = rect.left() + 2.0;
    let mut picked = None;
    let mut rects = vec![];
    for (i, w) in seg_w.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(*w, height - 4.0));
        let resp = ui.interact(r, id.with(i), Sense::click());
        focus_ring(ui, &resp, r);
        if resp.clicked() && i == current {
            // Clicking the shown segment again: read by the caller with `clicked_again`.
            ui.ctx().data_mut(|d| d.insert_temp(id.with("again"), true));
        }
        if resp.clicked() && i != current {
            picked = Some(i);
        }
        let hv = anim(ui.ctx(), id.with(("hv", i)), resp.hovered() && i != current, 0.14);
        if hv > 0.0 {
            painter.rect_filled(r, (height - 4.0) / 2.0, p.hover.gamma_multiply(hv));
        }
        rects.push(r);
        x += w;
    }
    // `current` past the end means nothing is chosen: the thumb fades out.
    let shown = anim(ui.ctx(), id.with("shown"), current < rects.len(), 0.2);
    let target = rects[current.min(rects.len() - 1)];
    let l = anim_snap(ui.ctx(), id.with("l"), target.left() - rect.left(), 0.2);
    let rr = anim_snap(ui.ctx(), id.with("r"), target.right() - rect.left(), 0.2);
    let thumb = Rect::from_min_max(pos2(rect.left() + l, target.top()), pos2(rect.left() + rr, target.bottom()));
    painter.add(Shadow { offset: vec2(0.0, 1.0), blur: 4.0, spread: 0.0, color: p.shadow.gamma_multiply(0.6 * shown) }.as_shape(thumb, thumb.height() / 2.0));
    painter.rect_filled(thumb, thumb.height() / 2.0, p.thumb.gamma_multiply(shown));
    for (i, g) in galleys.into_iter().enumerate() {
        let r = rects[i];
        // Text of the segment under the thumb gets full contrast, the rest is secondary.
        let cover = ((thumb.right().min(r.right()) - thumb.left().max(r.left())) / r.width()).clamp(0.0, 1.0) * shown;
        let col = mix(p.secondary, p.label, cover);
        painter.galley(r.center() - g.size() / 2.0, g, col);
    }
    picked
}

/// Rounded search field with magnifier, clear button and an animated focus ring.
pub fn search_field(ui: &mut Ui, text: &mut String, hint: &str, width: f32, id: Id) -> Response {
    let p = pal();
    let h = 28.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let f = anim(ui.ctx(), id.with("focus"), focused, 0.2);
    let painter = ui.painter().clone();
    if f > 0.0 {
        painter.rect_stroke(rect.expand(2.0), 10.0, Stroke::new(3.0_f32, p.accent.gamma_multiply(0.45 * f)));
    }
    painter.rect_filled(rect, 8.0, p.field);
    paint_icon(&painter, pos2(rect.left() + 15.0, rect.center().y), Icon::Search, p.secondary);
    let right_pad = if text.is_empty() { 8.0 } else { 26.0 };
    let inner = Rect::from_min_max(pos2(rect.left() + 28.0, rect.top()), pos2(rect.right() - right_pad, rect.bottom()));
    // A child ui keeps the text edit from moving the parent's cursor (matters in right-to-left toolbars).
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(
        inner.size(),
        egui::TextEdit::singleline(text)
            .id(id)
            .frame(false)
            .hint_text(egui::RichText::new(hint).color(p.secondary))
            .margin(Margin::symmetric(0.0, 6.0))
            .vertical_align(egui::Align::Center)
            .desired_width(inner.width()),
    );
    if !text.is_empty() {
        let c = pos2(rect.right() - 14.0, rect.center().y);
        let cr = Rect::from_center_size(c, vec2(16.0, 16.0));
        let x = ui.interact(cr, id.with("clear"), Sense::click());
        painter.circle_filled(c, 7.0, if x.hovered() { p.secondary } else { p.tertiary });
        let s = Stroke::new(1.4_f32, p.window);
        painter.line_segment([c + vec2(-2.6, -2.6), c + vec2(2.6, 2.6)], s);
        painter.line_segment([c + vec2(-2.6, 2.6), c + vec2(2.6, -2.6)], s);
        if x.clicked() {
            text.clear();
        }
    }
    resp
}

/// Small bold caption above a sidebar section ("Notizbücher").
pub fn section_header(ui: &mut Ui, text: &str) {
    ui.add_space(2.0);
    ui.label(egui::RichText::new(crate::lang::tr(text)).font(semibold(11.0)).color(pal().secondary));
}

/// Paints the hover background of a list row with a fade.
pub fn row_hover(ui: &Ui, resp: &Response, rect: Rect, selected: bool) {
    focus_ring(ui, resp, rect);
    let hv = anim(ui.ctx(), resp.id.with("hv"), resp.hovered() && !selected, 0.12);
    if hv > 0.0 {
        ui.painter().rect_filled(rect, 7.0, pal().hover.gamma_multiply(hv));
    }
}

/// A selection "pill" that glides between rows. Reserve its slot with `ui.painter().add(Shape::Noop)`
/// before painting the rows, then call this with the selected row (relative to `origin`).
pub fn sliding_pill(ui: &Ui, slot: egui::layers::ShapeIdx, id: Id, origin: egui::Pos2, target: Option<Rect>, fill: Color32) {
    let ctx = ui.ctx();
    let vis = anim(ctx, id.with("vis"), target.is_some(), 0.18);
    let key = id.with("last");
    let target = match target {
        Some(t) => {
            let rel = t.translate(-origin.to_vec2());
            ctx.data_mut(|d| d.insert_temp(key, rel));
            rel
        }
        None => match ctx.data(|d| d.get_temp::<Rect>(key)) {
            Some(r) => r,
            None => return,
        },
    };
    let top = anim_snap(ctx, id.with("top"), target.top(), 0.2);
    let bottom = anim_snap(ctx, id.with("bot"), target.bottom(), 0.2);
    let left = anim_snap(ctx, id.with("left"), target.left(), 0.2);
    let rect = Rect::from_min_max(pos2(left, top), pos2(target.right(), bottom)).translate(origin.to_vec2());
    if vis > 0.0 {
        ui.painter().set(slot, Shape::rect_filled(rect, 7.0, fill.gamma_multiply(vis)));
    }
}

/// Paints text with a cross-faded colour, left-aligned and vertically centred in `rect`.
pub fn text_in(painter: &Painter, rect: Rect, x: f32, text: &str, font: FontId, color: Color32) -> Rect {
    painter.with_clip_rect(rect).text(pos2(rect.left() + x, rect.center().y), Align2::LEFT_CENTER, text, font, color)
}

pub fn mix_col(a: Color32, b: Color32, t: f32) -> Color32 {
    mix(a, b, t)
}


/// Moves the window's traffic lights so they sit inside the floating sidebar and line up with the
/// toolbar's centre line, like the unified toolbars of current macOS. Cheap to call every frame:
/// it only touches AppKit when the layout actually differs (AppKit resets it on resize/fullscreen).
#[cfg(target_os = "macos")]
pub fn place_traffic_lights(frame: &eframe::Frame, x: f64, center_y: f64) {
    use objc2_app_kit::{NSView, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::AppKit(ak) = handle.as_raw() else { return };
    // SAFETY: the handle belongs to the live eframe window and we are on the main thread.
    let view: &NSView = unsafe { ak.ns_view.cast::<NSView>().as_ref() };
    let Some(win) = view.window() else { return };
    let buttons = [NSWindowButton::NSWindowCloseButton, NSWindowButton::NSWindowMiniaturizeButton, NSWindowButton::NSWindowZoomButton];
    let Some(close) = win.standardWindowButton(buttons[0]) else { return };
    unsafe {
        let Some(container) = close.superview().and_then(|v| v.superview()) else { return };
        // The buttons keep a fixed distance to the container's bottom edge; size the container so
        // their centre lands on `center_y` (measured from the window top).
        let cf = close.frame();
        let from_bottom = cf.origin.y + cf.size.height / 2.0;
        let height = (center_y + from_bottom).round();
        let mut r = container.frame();
        let wh = win.frame().size.height;
        if (r.size.height - height).abs() > 0.5 || (r.origin.y - (wh - height)).abs() > 0.5 {
            r.size.height = height;
            r.origin.y = wh - height;
            container.setFrame(r);
        }
        for (i, b) in buttons.iter().enumerate() {
            if let Some(btn) = win.standardWindowButton(*b) {
                let mut o = btn.frame().origin;
                let want = x + i as f64 * 20.0;
                if (o.x - want).abs() > 0.5 {
                    o.x = want;
                    btn.setFrameOrigin(o);
                }
            }
        }
    }
}

/// Lässt macOS Lage und Größe des Fensters merken und stellt sie wieder her. AppKit rechnet dabei
/// selbst mit mehreren Bildschirmen, Skalierung und Menüleiste und speichert bei jedem Verschieben.
#[cfg(target_os = "macos")]
pub fn remember_window_frame(frame: &eframe::Frame) {
    use objc2::runtime::AnyObject;
    use objc2_app_kit::NSView;
    use objc2_foundation::NSString;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::AppKit(ak) = handle.as_raw() else { return };
    // SAFETY: the handle belongs to the live eframe window and we are on the main thread.
    let view: &NSView = unsafe { ak.ns_view.cast::<NSView>().as_ref() };
    let Some(win) = view.window() else { return };
    let win: &AnyObject = win.as_ref();
    let name = NSString::from_str("NotizbuchHauptfenster");
    // Erst wiederherstellen, dann den Namen setzen: sonst überschriebe der neue Stand den alten.
    let _: bool = unsafe { objc2::msg_send![win, setFrameUsingName: &*name] };
    let _: bool = unsafe { objc2::msg_send![win, setFrameAutosaveName: &*name] };
}

// ------------------------------------------------------------------ SF Symbols

/// An SF Symbol as a texture, `pt` points high (rendered once, then remembered).
fn symbol_texture(ctx: &egui::Context, name: &str, pt: f32) -> Option<egui::TextureHandle> {
    let id = Id::new(("sf", name, (pt * 10.0) as i32));
    if let Some(t) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return t;
    }
    let tex = crate::macos::symbol(name, pt as f64).map(|img| ctx.load_texture(name, img, egui::TextureOptions::LINEAR));
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

/// Ersatz für SF Symbols auf Windows und Linux: ein kurzes Zeichen, das die Standardschrift kann.
fn fallback_glyph(name: &str) -> Option<&'static str> {
    Some(match name {
        "bold" => "B",
        "italic" => "I",
        "underline" => "U",
        "strikethrough" => "S",
        "textformat" => "Aa",
        "textformat.size.larger" => "A+",
        "textformat.size.smaller" => "A-",
        "textformat.subscript" => "x₂",
        "textformat.superscript" => "x²",
        "character" => "A",
        "character.textbox" => "T",
        "text.alignleft" => "☰",
        "text.aligncenter" => "≡",
        "text.alignright" => "☰",
        "list.bullet" => "• ≡",
        "list.number" => "1.",
        "increase.indent" => "⇥",
        "decrease.indent" => "⇤",
        "link" => "🔗",
        "tag" => "🏷",
        "tag.fill" => "🔖",
        "checkmark.square" => "☑",
        "tablecells" => "▦",
        "photo" => "🖼",
        "paperclip" => "📎",
        "doc.on.doc" => "⧉",
        "doc.richtext" => "📄",
        "square.and.arrow.down" => "⤓",
        "calendar" => "📅",
        "calendar.badge.clock" | "clock" => "🕒",
        "chart.xyaxis.line" => "📈",
        "function" => "ƒ",
        "x.squareroot" => "√",
        "angle" => "∠",
        "ruler" => "📏",
        "pencil" | "pencil.tip" => "✏",
        "paintbrush" => "🖌",
        "highlighter" => "🖍",
        "eraser" => "⌫",
        "lasso" => "◌",
        "cursorarrow" => "↖",
        "play.circle" => "▶",
        "rotate.right" => "↻",
        "arrow.up.and.down" => "↕",
        "smallcircle.filled.circle" => "◉",
        "minus" => "−",
        "trash" => "🗑",
        "text.viewfinder" => "⌗",
        _ => return None,
    })
}

fn paint_symbol(ui: &Ui, center: egui::Pos2, name: &str, pt: f32, color: Color32) {
    if symbol_texture(ui.ctx(), name, pt).is_none() {
        if let Some(g) = fallback_glyph(name) {
            let size = (pt * 0.95).clamp(11.0, 17.0);
            let galley = ui.painter().layout_no_wrap(g.to_string(), egui::FontId::proportional(size), color);
            let pos = center - galley.size() / 2.0;
            let w = galley.size().x;
            ui.painter().galley(pos, galley, color);
            let y = center.y + size * 0.5;
            if name == "underline" {
                ui.painter().line_segment([pos2(center.x - w / 2.0, y), pos2(center.x + w / 2.0, y)], egui::Stroke::new(1.2, color));
            }
            if name == "strikethrough" {
                ui.painter().line_segment([pos2(center.x - w / 2.0, center.y), pos2(center.x + w / 2.0, center.y)], egui::Stroke::new(1.2, color));
            }
        }
        return;
    }
    if let Some(t) = symbol_texture(ui.ctx(), name, pt) {
        let size = t.size_vec2() / 2.0;
        let min = center - size / 2.0;
        // Whole half points keep the edges sharp on Retina displays.
        let min = pos2((min.x * 2.0).round() / 2.0, (min.y * 2.0).round() / 2.0);
        ui.painter().image(t.id(), Rect::from_min_size(min, size), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), color);
    }
}

fn button_back(ui: &Ui, rect: Rect, resp: &Response, selected: bool) -> Color32 {
    let p = pal();
    let ctx = ui.ctx();
    let hv = anim(ctx, resp.id.with("hv"), resp.hovered(), 0.14);
    let sel = anim(ctx, resp.id.with("sel"), selected, 0.2);
    let down = anim(ctx, resp.id.with("down"), resp.is_pointer_button_down_on(), 0.08);
    let r = rect.shrink(down * 0.8);
    if hv > 0.0 {
        ui.painter().rect_filled(r, 7.0, p.hover.gamma_multiply(hv));
    }
    if sel > 0.0 {
        ui.painter().rect_filled(r, 7.0, p.accent.gamma_multiply(0.16 * sel));
    }
    if down > 0.0 {
        ui.painter().rect_filled(r, 7.0, p.press.gamma_multiply(down));
    }
    mix(p.label, p.accent, sel)
}

/// A square toolbar button showing only a symbol; `tint` colours the symbol.
pub fn sym_button(ui: &mut Ui, name: &str, selected: bool, tint: Option<Color32>) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::click());
    focus_ring(ui, &resp, rect);
    if ui.is_rect_visible(rect) {
        let col = button_back(ui, rect, &resp, selected);
        paint_symbol(ui, rect.center(), name, 15.0, tint.unwrap_or(col));
    }
    resp
}

/// A large button: symbol above its name.
pub fn big_button(ui: &mut Ui, name: &str, label: &str, selected: bool, labels: bool) -> Response {
    let label = &crate::lang::tr(label);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font(11.0), Color32::PLACEHOLDER);
    let size = if labels { vec2((galley.size().x + 14.0).max(52.0), 56.0) } else { vec2(40.0, 40.0) };
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    focus_ring(ui, &resp, rect);
    if ui.is_rect_visible(rect) {
        let col = button_back(ui, rect, &resp, selected);
        let tint = if selected { col } else { accent() };
        if labels {
            paint_symbol(ui, pos2(rect.center().x, rect.top() + 21.0), name, 20.0, tint);
            ui.painter().galley(pos2(rect.center().x - galley.size().x / 2.0, rect.bottom() - 17.0), galley, col);
        } else {
            paint_symbol(ui, rect.center(), name, 20.0, tint);
        }
    }
    resp
}

#[cfg(test)]
mod contrast_tests {
    use super::*;

    fn luma(c: Color32) -> f32 {
        0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32
    }

    #[test]
    fn increased_contrast_moves_text_away_from_the_background() {
        let l = Pal::light();
        let s = Pal::light().stronger();
        assert!((luma(l.page) - luma(s.secondary)).abs() > (luma(l.page) - luma(l.secondary)).abs());
        let d = Pal::dark();
        let s = Pal::dark().stronger();
        assert!((luma(d.page) - luma(s.secondary)).abs() > (luma(d.page) - luma(d.secondary)).abs());
        assert!((luma(d.page) - luma(s.separator)).abs() > (luma(d.page) - luma(d.separator)).abs());
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;

    fn tab() -> egui::RawInput {
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
        raw
    }

    /// Tab walks through our own buttons, also inside a scroll area like the ribbon.
    #[test]
    fn tab_reaches_buttons() {
        let ctx = egui::Context::default();
        let mut ids = vec![];
        let mut ui_fn = |ctx: &egui::Context, ids: &mut Vec<egui::Id>| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ids.push(icon_button(ui, Icon::Plus, false).id);
                    egui::ScrollArea::horizontal().id_salt("s").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ids.push(tool_button(ui, "A", false).id);
                            ids.push(sym_button(ui, "bold", false, None).id);
                            ids.push(big_button(ui, "bold", "Fett", false, true).id);
                        });
                    });
                });
            });
        };
        let _ = ctx.run(egui::RawInput::default(), |c| { ids.clear(); ui_fn(c, &mut ids) });
        let mut seen = vec![];
        for _ in 0..4 {
            let _ = ctx.run(tab(), |c| { ids.clear(); ui_fn(c, &mut ids) });
            let f = ctx.memory(|m| m.focused());
            seen.push(ids.iter().position(|i| Some(*i) == f));
        }
        assert_eq!(seen, vec![Some(0), Some(1), Some(2), Some(3)], "Tab-Reihenfolge: {seen:?}");
    }

    /// The page list comes right after the sidebar, although it is made after the toolbar.
    #[test]
    fn tab_goes_from_the_sidebar_to_the_pages_before_the_toolbar() {
        let ctx = egui::Context::default();
        let mut ids: Vec<(&'static str, egui::Id)> = vec![];
        let mut ui_fn = |ctx: &egui::Context, ids: &mut Vec<(&'static str, egui::Id)>| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for (group, names) in [("side", ["s1", "s2"]), ("top", ["t1", "t2"]), ("pages", ["p1", "p2"])] {
                    tab_group(ctx, group);
                    for n in names {
                        ids.push((n, tool_button(ui, n, false).id));
                    }
                }
            });
        };
        let step = |ctx: &egui::Context, ids: &mut Vec<(&'static str, egui::Id)>, ui_fn: &mut dyn FnMut(&egui::Context, &mut Vec<(&'static str, egui::Id)>), shift: bool| {
            let mut raw = tab();
            if shift {
                if let Some(egui::Event::Key { modifiers, .. }) = raw.events.first_mut() {
                    modifiers.shift = true;
                }
            }
            tab_redirect(ctx, &mut raw);
            let _ = ctx.run(raw, |c| {
                ids.clear();
                ui_fn(c, ids)
            });
            let f = ctx.memory(|m| m.focused());
            ids.iter().find(|(_, i)| Some(*i) == f).map(|(n, _)| *n)
        };
        let _ = ctx.run(egui::RawInput::default(), |c| {
            ids.clear();
            ui_fn(c, &mut ids)
        });
        let mut seen = vec![];
        for _ in 0..7 {
            seen.push(step(&ctx, &mut ids, &mut ui_fn, false));
        }
        assert_eq!(seen, vec![Some("s1"), Some("s2"), Some("p1"), Some("p2"), Some("t1"), Some("t2"), Some("s1")], "vorwärts: {seen:?}");
        let back = step(&ctx, &mut ids, &mut ui_fn, true);
        assert_eq!(back, Some("t2"), "rückwärts von s1 zum letzten Bereich");
    }
}
