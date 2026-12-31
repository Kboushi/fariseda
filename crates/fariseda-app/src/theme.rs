//! Theme, palette and canvas colours for FarisEDA (cream + burgundy + gold).

use eframe::egui::{
    self, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Margin, Rounding, Shadow,
    Stroke, TextStyle, Vec2, Visuals,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
    pub fn from_str(s: &str) -> Self {
        match s {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub window: Color32,
    pub field: Color32,
    pub btn_bg: Color32,
    pub btn_hover: Color32,
    pub btn_pressed: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub gold: Color32,
    pub danger: Color32,
    pub menu_bg: Color32,
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl Palette {
    pub fn light() -> Self {
        Palette {
            dark: false,
            window: rgb(0xf3, 0xef, 0xe6),
            field: rgb(0xff, 0xfd, 0xf8),
            btn_bg: rgb(0xfb, 0xf8, 0xf1),
            btn_hover: rgb(0xef, 0xe9, 0xdd),
            btn_pressed: rgb(0xe3, 0xdb, 0xcb),
            border: rgb(0xd9, 0xd1, 0xc2),
            border_strong: rgb(0xc4, 0xb9, 0xa5),
            text: rgb(0x1e, 0x1b, 0x18),
            secondary: rgb(0x7a, 0x71, 0x66),
            accent: rgb(0x7a, 0x16, 0x26),
            accent_hover: rgb(0x8e, 0x1f, 0x31),
            accent_pressed: rgb(0x5e, 0x0f, 0x1c),
            gold: rgb(0x8a, 0x6a, 0x2a),
            danger: rgb(0xc8, 0x10, 0x2e),
            menu_bg: rgb(0xec, 0xe7, 0xdc),
        }
    }

    pub fn dark() -> Self {
        Palette {
            dark: true,
            window: rgb(0x17, 0x15, 0x13),
            field: rgb(0x10, 0x0e, 0x0c),
            btn_bg: rgb(0x2a, 0x25, 0x20),
            btn_hover: rgb(0x34, 0x2e, 0x28),
            btn_pressed: rgb(0x3e, 0x37, 0x2f),
            border: rgb(0x38, 0x32, 0x2a),
            border_strong: rgb(0x4a, 0x42, 0x37),
            text: rgb(0xf4, 0xee, 0xe4),
            secondary: rgb(0xa7, 0x9c, 0x8b),
            accent: rgb(0x8e, 0x21, 0x31),
            accent_hover: rgb(0xa3, 0x2b, 0x3d),
            accent_pressed: rgb(0x6f, 0x15, 0x23),
            gold: rgb(0xc9, 0xa5, 0x5c),
            danger: rgb(0xd9, 0x30, 0x3f),
            menu_bg: rgb(0x26, 0x22, 0x20),
        }
    }
}

// ------------------------------------------------------------ canvas colours
pub const CANVAS_BG: Color32 = Color32::from_rgb(0x0e, 0x11, 0x16);
pub const BOARD_FILL: Color32 = Color32::from_rgb(0x11, 0x36, 0x2a);
pub const GRID_MINOR: Color32 = Color32::from_rgba_premultiplied(16, 16, 16, 16);
pub const GRID_AXIS: Color32 = Color32::from_rgba_premultiplied(44, 44, 44, 44);
pub const F_CU: Color32 = Color32::from_rgb(0xff, 0x5a, 0x52);
pub const B_CU: Color32 = Color32::from_rgb(0x4c, 0x8d, 0xff);
pub const F_SILK: Color32 = Color32::from_rgb(0xe3, 0xe7, 0xec);
pub const EDGE_CUTS: Color32 = Color32::from_rgb(0xf0, 0xc9, 0x4a);
pub const PAD_COLOR: Color32 = Color32::from_rgb(0xd9, 0xa4, 0x41);
pub const PAD_COLOR_BOTTOM: Color32 = Color32::from_rgb(0xb0, 0x83, 0x2f);
pub const PAD_OUTLINE: Color32 = Color32::from_rgb(0xf6, 0xcf, 0x7c);
pub const HOLE_COLOR: Color32 = CANVAS_BG;
pub const VIA_COLOR: Color32 = Color32::from_rgb(0xb9, 0xc2, 0xcc);
pub const VIA_OUTLINE: Color32 = Color32::from_rgb(0xe8, 0xee, 0xf4);
pub const SELECT_COLOR: Color32 = Color32::from_rgb(0x59, 0xa7, 0xff);
pub const HIGHLIGHT: Color32 = Color32::from_rgba_premultiplied(165, 165, 165, 165);
pub const RATSNEST: Color32 = Color32::from_rgba_premultiplied(49, 90, 95, 105);
pub const RATSNEST_ACTIVE: Color32 = Color32::from_rgba_premultiplied(119, 216, 230, 235);
pub const DRC_ERROR: Color32 = Color32::from_rgb(0xff, 0x4d, 0x4f);
pub const DRC_WARN: Color32 = Color32::from_rgb(0xf5, 0xa6, 0x23);
pub const TEXT_COLOR: Color32 = Color32::from_rgb(0xcf, 0xd6, 0xde);
pub const PREVIEW_TEXT: Color32 = Color32::from_rgb(0xe9, 0xee, 0xf4);
pub const MEASURE_COLOR: Color32 = Color32::from_rgb(0x7f, 0xe3, 0xf0);

pub const GRID_STEPS: [f64; 10] = [0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 25.0, 50.0];

/// Qt's QColor::lighter(): scales HSV value up.
pub fn lighten(c: Color32, t: f32) -> Color32 {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let l = |x: f32| -> u8 {
        let v = x + (1.0 - x) * t;
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    if t <= 0.0 {
        c
    } else {
        rgb(l(r), l(g), l(b))
    }
}

pub fn layer_color(layer: &str) -> Color32 {
    match layer {
        "F.Cu" => F_CU,
        "B.Cu" => B_CU,
        "F.Silk" => F_SILK,
        "Edge.Cuts" => EDGE_CUTS,
        _ => TEXT_COLOR,
    }
}

pub fn fmt_g(v: f64) -> String {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() {
        "0".to_string()
    } else {
        s.to_string()
    }
}

pub fn system_dark() -> bool {
    std::process::Command::new("defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .map(|o| {
            o.status.success()
                && String::from_utf8_lossy(&o.stdout)
                    .trim()
                    .eq_ignore_ascii_case("dark")
        })
        .unwrap_or(false)
}

/// Find a Hiragino Kaku Gothic file (the macOS file names use NFD kana).
fn japanese_font_path() -> Option<std::path::PathBuf> {
    let dir = std::fs::read_dir("/System/Library/Fonts").ok()?;
    for entry in dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.contains("W3.ttc") && name.contains('角') {
            return Some(entry.path());
        }
    }
    None
}

/// Install UI fonts. Language-specific fonts are placed right after SF so that
/// han characters use the Japanese face in ja and the Simplified Chinese face in zh,
/// and shaped Arabic presentation forms resolve to an Arabic face.
pub fn install_fonts(ctx: &Context, lang: crate::i18n::Lang) {
    use crate::i18n::Lang;
    let mut fonts = FontDefinitions::default();
    let mut prop: Vec<String> = Vec::new();
    let mut mono: Vec<String> = Vec::new();

    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        fonts
            .font_data
            .insert("SF".to_owned(), FontData::from_owned(bytes));
        prop.insert(0, "SF".to_owned());
    }
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNSMono.ttf") {
        fonts
            .font_data
            .insert("SFMono".to_owned(), FontData::from_owned(bytes));
        mono.insert(0, "SFMono".to_owned());
    }

    let zh_candidates = [
        ("HiraginoSansGB", "/System/Library/Fonts/Hiragino Sans GB.ttc".to_string()),
    ];
    let ja_candidates = [
        ("HiraginoKaku", japanese_font_path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc".to_string())),
    ];
    let ar_candidates = [
        ("SFArabic", "/System/Library/Fonts/SFArabic.ttf".to_string()),
        ("GeezaPro", "/System/Library/Fonts/GeezaPro.ttc".to_string()),
    ];
    let last_resort = ("ArialUnicode", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf".to_string());

    let mut order: Vec<(&str, &str)> = Vec::new();
    let zh = zh_candidates.iter().map(|(n, p)| (*n, p.as_str())).collect::<Vec<_>>();
    let ja = ja_candidates.iter().map(|(n, p)| (*n, p.as_str())).collect::<Vec<_>>();
    let ar = ar_candidates.iter().map(|(n, p)| (*n, p.as_str())).collect::<Vec<_>>();
    match lang {
        Lang::Zh => {
            order.extend(zh.iter().copied());
            order.extend(ja.iter().copied());
            order.extend(ar.iter().copied());
        }
        Lang::Ja => {
            order.extend(ja.iter().copied());
            order.extend(zh.iter().copied());
            order.extend(ar.iter().copied());
        }
        Lang::Ar => {
            order.extend(ar.iter().copied());
            order.extend(zh.iter().copied());
            order.extend(ja.iter().copied());
        }
        _ => {
            order.extend(zh.iter().copied());
            order.extend(ja.iter().copied());
            order.extend(ar.iter().copied());
        }
    }
    order.push((last_resort.0, last_resort.1.as_str()));

    for (name, path) in order {
        if prop.iter().any(|n| n == name) {
            continue;
        }
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), FontData::from_owned(bytes));
            prop.push(name.to_owned());
            mono.push(name.to_owned());
        }
    }

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .splice(0..0, prop);
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .splice(0..0, mono);
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &Context, dark: bool) {
    let p = if dark { Palette::dark() } else { Palette::light() };
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.dark_mode = dark;
    v.override_text_color = Some(p.text);
    v.panel_fill = p.window;
    v.window_fill = p.window;
    v.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.window_rounding = Rounding::same(10.0);
    v.menu_rounding = Rounding::same(8.0);
    v.window_shadow = Shadow {
        offset: Vec2::new(0.0, 10.0),
        blur: 28.0,
        spread: 0.0,
        color: Color32::from_black_alpha(90),
    };
    v.popup_shadow = Shadow {
        offset: Vec2::new(0.0, 6.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_black_alpha(70),
    };
    v.faint_bg_color = p.btn_bg;
    v.extreme_bg_color = p.field;
    v.code_bg_color = p.field;
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.gold;
    v.error_fg_color = p.danger;
    v.selection = egui::style::Selection {
        bg_fill: Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 64),
        stroke: Stroke::new(1.0_f32, p.accent),
    };
    let r = Rounding::same(6.0);
    let mk = |bg: Color32, weak: Color32, border: Color32, fg: Color32| egui::style::WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: weak,
        bg_stroke: Stroke::new(1.0_f32, border),
        rounding: r,
        fg_stroke: Stroke::new(1.0_f32, fg),
        expansion: 0.0,
    };
    v.widgets.noninteractive = mk(p.window, p.field, p.border, p.text);
    v.widgets.inactive = mk(p.field, p.btn_bg, p.border, p.text);
    v.widgets.hovered = mk(p.btn_hover, p.btn_hover, p.border_strong, p.text);
    v.widgets.active = mk(p.btn_pressed, p.btn_pressed, p.accent, p.text);
    v.widgets.open = mk(p.btn_hover, p.btn_hover, p.border_strong, p.text);
    v.striped = false;

    let mut style = (*ctx.style()).clone();
    style.visuals = v;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(9.0, 4.0);
    style.spacing.interact_size = Vec2::new(36.0, 24.0);
    style.spacing.window_margin = Margin::same(14.0);
    style.spacing.menu_margin = Margin::same(6.0);
    style.spacing.combo_width = 110.0;
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::new(17.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::new(13.5, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::new(11.5, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace));
    ctx.set_style(style);
}
