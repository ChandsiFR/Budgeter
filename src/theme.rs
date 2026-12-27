//! Visual language: light and warm-dark palettes, bundled fonts, text helpers
//! and runtime light/dark/auto switching.

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Id,
    Stroke, TextStyle, Visuals,
};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

/// User preference stored in Settings. `Auto` follows the OS theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    Light,
    #[default]
    Auto,
    Dark,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::Light, ThemePref::Dark, ThemePref::Auto];

    pub fn key(self) -> &'static str {
        match self {
            ThemePref::Light => "theme.light",
            ThemePref::Dark => "theme.dark",
            ThemePref::Auto => "theme.auto",
        }
    }
}

pub struct Palette {
    pub canvas: Color32,
    pub surface: Color32,
    pub well: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_soft: Color32,
    /// Text/icon colour placed on top of `primary` fills.
    pub on_primary: Color32,
    pub hero_bg: Color32,
    pub hero_ink: Color32,
    pub hero_muted: Color32,
    pub clay: Color32,
    pub gold: Color32,
    pub hero_clay: Color32,
    pub hero_sage: Color32,
    pub hero_gold: Color32,
    pub success_bg: Color32,
    pub success_ink: Color32,
    pub danger_bg: Color32,
    pub danger_ink: Color32,
    /// Filled destructive button background and its text colour.
    pub danger_fill: Color32,
    pub on_danger: Color32,
    pub amber_bg: Color32,
    pub amber_ink: Color32,
    pub on_hero_danger: Color32,
}

pub const LIGHT_PALETTE: Palette = Palette {
    canvas: Color32::from_rgb(0xF4, 0xEF, 0xE6),
    surface: Color32::from_rgb(0xFF, 0xFC, 0xF7),
    well: Color32::from_rgb(0xF1, 0xEA, 0xDF),
    ink: Color32::from_rgb(0x1E, 0x2A, 0x25),
    muted: Color32::from_rgb(0x66, 0x70, 0x6A),
    line: Color32::from_rgb(0xE4, 0xDB, 0xCB),
    primary: Color32::from_rgb(0x1F, 0x5B, 0x4A),
    primary_hover: Color32::from_rgb(0x18, 0x46, 0x38),
    primary_soft: Color32::from_rgb(0xDC, 0xEA, 0xE3),
    on_primary: Color32::from_rgb(0xFF, 0xF8, 0xEC),
    hero_bg: Color32::from_rgb(0x1E, 0x4A, 0x3F),
    hero_ink: Color32::from_rgb(0xFF, 0xF8, 0xEC),
    hero_muted: Color32::from_rgb(0xBF, 0xD5, 0xC9),
    clay: Color32::from_rgb(0xBF, 0x6B, 0x4B),
    gold: Color32::from_rgb(0xE0, 0xA6, 0x3B),
    hero_clay: Color32::from_rgb(0xD9, 0x8A, 0x6A),
    hero_sage: Color32::from_rgb(0xA9, 0xD3, 0xBE),
    hero_gold: Color32::from_rgb(0xF0, 0xC3, 0x6A),
    success_bg: Color32::from_rgb(0xE2, 0xEF, 0xE7),
    success_ink: Color32::from_rgb(0x1B, 0x5E, 0x45),
    danger_bg: Color32::from_rgb(0xF8, 0xE5, 0xDE),
    danger_ink: Color32::from_rgb(0xA8, 0x40, 0x2B),
    danger_fill: Color32::from_rgb(0xA8, 0x40, 0x2B),
    on_danger: Color32::from_rgb(0xFF, 0xF8, 0xEC),
    amber_bg: Color32::from_rgb(0xFB, 0xF0, 0xD7),
    amber_ink: Color32::from_rgb(0x84, 0x57, 0x0F),
    on_hero_danger: Color32::from_rgb(0xF4, 0xB3, 0x9E),
};

/// Warm dark theme: deep green-charcoal paper, cream text, brighter sage accent.
pub const DARK_PALETTE: Palette = Palette {
    canvas: Color32::from_rgb(0x12, 0x18, 0x15),
    surface: Color32::from_rgb(0x1A, 0x22, 0x1E),
    well: Color32::from_rgb(0x23, 0x2C, 0x27),
    ink: Color32::from_rgb(0xEC, 0xE7, 0xDC),
    muted: Color32::from_rgb(0x9B, 0xA7, 0x9F),
    line: Color32::from_rgb(0x2F, 0x3A, 0x34),
    primary: Color32::from_rgb(0x7F, 0xC6, 0xA8),
    primary_hover: Color32::from_rgb(0x97, 0xD5, 0xBA),
    primary_soft: Color32::from_rgb(0x26, 0x3B, 0x32),
    on_primary: Color32::from_rgb(0x0F, 0x1B, 0x16),
    hero_bg: Color32::from_rgb(0x1B, 0x3F, 0x35),
    hero_ink: Color32::from_rgb(0xFF, 0xF8, 0xEC),
    hero_muted: Color32::from_rgb(0xBF, 0xD5, 0xC9),
    clay: Color32::from_rgb(0xD9, 0x8A, 0x6A),
    gold: Color32::from_rgb(0xEA, 0xC0, 0x6A),
    hero_clay: Color32::from_rgb(0xD9, 0x8A, 0x6A),
    hero_sage: Color32::from_rgb(0xA9, 0xD3, 0xBE),
    hero_gold: Color32::from_rgb(0xF0, 0xC3, 0x6A),
    success_bg: Color32::from_rgb(0x1D, 0x36, 0x2B),
    success_ink: Color32::from_rgb(0xA6, 0xDE, 0xC0),
    danger_bg: Color32::from_rgb(0x3B, 0x21, 0x1B),
    danger_ink: Color32::from_rgb(0xF4, 0xA8, 0x90),
    danger_fill: Color32::from_rgb(0xB9, 0x4E, 0x38),
    on_danger: Color32::from_rgb(0xFF, 0xF8, 0xEC),
    amber_bg: Color32::from_rgb(0x3A, 0x2F, 0x18),
    amber_ink: Color32::from_rgb(0xF0, 0xC8, 0x79),
    on_hero_danger: Color32::from_rgb(0xF4, 0xB3, 0x9E),
};

thread_local! {
    static DARK_MODE: Cell<bool> = const { Cell::new(false) };
}

pub fn is_dark() -> bool {
    DARK_MODE.with(Cell::get)
}

pub fn set_dark(dark: bool) {
    DARK_MODE.with(|cell| cell.set(dark));
}

/// The palette for the current thread's active theme. Callers simply write
/// `palette().surface` etc.; this keeps every custom widget theme-aware.
pub fn palette() -> &'static Palette {
    if is_dark() {
        &DARK_PALETTE
    } else {
        &LIGHT_PALETTE
    }
}

/// Blend two colours (`t = 0` → `a`, `t = 1` → `b`).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let blend = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(
        blend(a.r(), b.r()),
        blend(a.g(), b.g()),
        blend(a.b(), b.b()),
    )
}

pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// Resolve a preference against the OS theme (`None` counts as light).
pub fn resolve_dark(pref: ThemePref, system_theme: Option<egui::Theme>) -> bool {
    match pref {
        ThemePref::Light => false,
        ThemePref::Dark => true,
        ThemePref::Auto => matches!(system_theme, Some(egui::Theme::Dark)),
    }
}

fn applied_marker() -> Id {
    Id::unique("budgeter_applied_dark_mode")
}

/// Resolve the preference and re-apply egui styles when the active theme
/// changed. Call once per frame before drawing; cheap when unchanged.
pub fn sync(ctx: &Context, pref: ThemePref) {
    let dark = resolve_dark(pref, ctx.system_theme());
    let applied = ctx.memory(|m| m.data.get_temp::<bool>(applied_marker()));
    if applied != Some(dark) {
        apply_theme(ctx, dark);
        ctx.memory_mut(|m| m.data.insert_temp(applied_marker(), dark));
    } else {
        set_dark(dark);
    }
}

pub const DISPLAY_FAMILY: &str = "Display";
pub const MEDIUM_FAMILY: &str = "BarlowMedium";
pub const SEMIBOLD_FAMILY: &str = "BarlowSemiBold";
pub const BOLD_FAMILY: &str = "BarlowBold";

fn named_family(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

pub fn display(size: f32) -> FontId {
    FontId::new(size, named_family(DISPLAY_FAMILY))
}

pub fn ui_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, named_family(MEDIUM_FAMILY))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, named_family(SEMIBOLD_FAMILY))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, named_family(BOLD_FAMILY))
}

fn family_with_fallback(primary: &str, fallbacks: &[String]) -> Vec<String> {
    let mut family = Vec::with_capacity(fallbacks.len() + 1);
    family.push(primary.to_string());
    family.extend(fallbacks.iter().cloned());
    family
}

/// Register the bundled Instrument Serif + Barlow families, keeping egui's
/// default fonts as fallbacks so symbols never render as tofu.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let fallbacks = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let bundled: [(&str, &[u8]); 5] = [
        (
            "InstrumentSerif",
            include_bytes!("../assets/fonts/InstrumentSerif-Regular.ttf"),
        ),
        (
            "BarlowRegular",
            include_bytes!("../assets/fonts/Barlow-Regular.ttf"),
        ),
        (
            "BarlowMedium",
            include_bytes!("../assets/fonts/Barlow-Medium.ttf"),
        ),
        (
            "BarlowSemiBold",
            include_bytes!("../assets/fonts/Barlow-SemiBold.ttf"),
        ),
        (
            "BarlowBold",
            include_bytes!("../assets/fonts/Barlow-Bold.ttf"),
        ),
    ];
    for (name, bytes) in bundled {
        fonts
            .font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    }

    fonts.families.insert(
        FontFamily::Proportional,
        family_with_fallback("BarlowRegular", &fallbacks),
    );
    fonts.families.insert(
        named_family(DISPLAY_FAMILY),
        family_with_fallback("InstrumentSerif", &fallbacks),
    );
    fonts.families.insert(
        named_family(MEDIUM_FAMILY),
        family_with_fallback("BarlowMedium", &fallbacks),
    );
    fonts.families.insert(
        named_family(SEMIBOLD_FAMILY),
        family_with_fallback("BarlowSemiBold", &fallbacks),
    );
    fonts.families.insert(
        named_family(BOLD_FAMILY),
        family_with_fallback("BarlowBold", &fallbacks),
    );

    ctx.set_fonts(fonts);
}

fn build_visuals(palette: &Palette, dark: bool) -> Visuals {
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.override_text_color = Some(palette.ink);
    visuals.panel_fill = palette.canvas;
    visuals.window_fill = palette.surface;
    visuals.window_stroke = Stroke::new(1.0, palette.line);
    visuals.window_corner_radius = CornerRadius::same(20);
    visuals.extreme_bg_color = palette.well;
    visuals.faint_bg_color = palette.well;
    visuals.hyperlink_color = palette.primary;
    visuals.warn_fg_color = palette.amber_ink;
    visuals.error_fg_color = palette.danger_ink;
    visuals.selection.bg_fill = palette.primary_soft;
    visuals.selection.stroke = Stroke::new(1.0, palette.primary);

    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.weak_bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.line);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.ink);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = palette.well;
    visuals.widgets.inactive.weak_bg_fill = palette.well;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.line);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.ink);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = palette.primary_soft;
    visuals.widgets.hovered.weak_bg_fill = palette.primary_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.ink);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

    visuals.widgets.active.bg_fill = palette.primary_soft;
    visuals.widgets.active.weak_bg_fill = palette.primary_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.ink);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);

    visuals
}

/// Apply the light or warm-dark theme, spacing and text styles.
pub fn apply_theme(ctx: &Context, dark: bool) {
    set_dark(dark);
    let palette = palette();
    ctx.set_theme(if dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    let text_styles = BTreeMap::from([
        (TextStyle::Heading, display(30.0)),
        (TextStyle::Body, ui_font(14.5)),
        (TextStyle::Button, medium(14.0)),
        (TextStyle::Small, ui_font(12.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]);

    ctx.all_styles_mut(|style| {
        style.visuals = build_visuals(palette, dark);
        style.text_styles = text_styles.clone();
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.spacing.interact_size = egui::vec2(40.0, 40.0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_resolution_handles_light_dark_and_auto() {
        assert!(!resolve_dark(ThemePref::Light, Some(egui::Theme::Dark)));
        assert!(resolve_dark(ThemePref::Dark, Some(egui::Theme::Light)));
        assert!(resolve_dark(ThemePref::Auto, Some(egui::Theme::Dark)));
        assert!(!resolve_dark(ThemePref::Auto, Some(egui::Theme::Light)));
        assert!(!resolve_dark(ThemePref::Auto, None));
        assert_eq!(ThemePref::default(), ThemePref::Auto);
    }

    #[test]
    fn palette_follows_the_thread_theme_flag() {
        set_dark(false);
        assert_eq!(palette().canvas, LIGHT_PALETTE.canvas);
        assert!(!is_dark());
        set_dark(true);
        assert_eq!(palette().canvas, DARK_PALETTE.canvas);
        assert!(is_dark());
        set_dark(false);
        assert_eq!(palette().canvas, LIGHT_PALETTE.canvas);
    }

    #[test]
    fn sync_switches_dark_and_light_at_runtime() {
        let ctx = Context::default();
        sync(&ctx, ThemePref::Dark);
        assert!(is_dark());
        assert_eq!(ctx.theme(), egui::Theme::Dark);
        assert_eq!(
            ctx.global_style().visuals.panel_fill,
            DARK_PALETTE.canvas,
            "dark sync should paint the dark canvas"
        );

        sync(&ctx, ThemePref::Light);
        assert!(!is_dark());
        assert_eq!(ctx.theme(), egui::Theme::Light);
        assert_eq!(ctx.global_style().visuals.panel_fill, LIGHT_PALETTE.canvas);

        // Auto with no OS theme reported resolves to light.
        sync(&ctx, ThemePref::Auto);
        assert!(!is_dark());
    }

    #[test]
    fn dark_and_light_palettes_have_distinct_core_tokens() {
        for (light, dark) in [
            (LIGHT_PALETTE.canvas, DARK_PALETTE.canvas),
            (LIGHT_PALETTE.surface, DARK_PALETTE.surface),
            (LIGHT_PALETTE.ink, DARK_PALETTE.ink),
            (LIGHT_PALETTE.primary, DARK_PALETTE.primary),
            (LIGHT_PALETTE.on_primary, DARK_PALETTE.on_primary),
        ] {
            assert_ne!(light, dark);
        }
    }
}
