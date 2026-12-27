//! "Quiet money desk" visual language: palette, bundled fonts, text helpers.

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
    TextStyle, Visuals,
};
use std::collections::BTreeMap;
use std::sync::Arc;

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
    pub amber_bg: Color32,
    pub amber_ink: Color32,
    pub on_hero_danger: Color32,
}

pub const PALETTE: Palette = Palette {
    canvas: Color32::from_rgb(0xF4, 0xEF, 0xE6),
    surface: Color32::from_rgb(0xFF, 0xFC, 0xF7),
    well: Color32::from_rgb(0xF1, 0xEA, 0xDF),
    ink: Color32::from_rgb(0x1E, 0x2A, 0x25),
    muted: Color32::from_rgb(0x66, 0x70, 0x6A),
    line: Color32::from_rgb(0xE4, 0xDB, 0xCB),
    primary: Color32::from_rgb(0x1F, 0x5B, 0x4A),
    primary_hover: Color32::from_rgb(0x18, 0x46, 0x38),
    primary_soft: Color32::from_rgb(0xDC, 0xEA, 0xE3),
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
    amber_bg: Color32::from_rgb(0xFB, 0xF0, 0xD7),
    amber_ink: Color32::from_rgb(0x84, 0x57, 0x0F),
    on_hero_danger: Color32::from_rgb(0xF4, 0xB3, 0x9E),
};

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

fn build_visuals() -> Visuals {
    let mut visuals = Visuals::light();
    visuals.override_text_color = Some(PALETTE.ink);
    visuals.panel_fill = PALETTE.canvas;
    visuals.window_fill = PALETTE.surface;
    visuals.window_stroke = Stroke::new(1.0, PALETTE.line);
    visuals.window_corner_radius = CornerRadius::same(20);
    visuals.extreme_bg_color = PALETTE.well;
    visuals.faint_bg_color = PALETTE.well;
    visuals.hyperlink_color = PALETTE.primary;
    visuals.warn_fg_color = PALETTE.amber_ink;
    visuals.error_fg_color = PALETTE.danger_ink;
    visuals.selection.bg_fill = PALETTE.primary_soft;
    visuals.selection.stroke = Stroke::new(1.0, PALETTE.primary);

    visuals.widgets.noninteractive.bg_fill = PALETTE.surface;
    visuals.widgets.noninteractive.weak_bg_fill = PALETTE.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, PALETTE.line);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, PALETTE.ink);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = PALETTE.well;
    visuals.widgets.inactive.weak_bg_fill = PALETTE.well;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, PALETTE.line);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, PALETTE.ink);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = PALETTE.primary_soft;
    visuals.widgets.hovered.weak_bg_fill = PALETTE.primary_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, PALETTE.primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, PALETTE.ink);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

    visuals.widgets.active.bg_fill = PALETTE.primary_soft;
    visuals.widgets.active.weak_bg_fill = PALETTE.primary_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, PALETTE.primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, PALETTE.ink);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);

    visuals
}

/// Apply Budgeter's light theme, spacing and text styles. No dark mode.
pub fn apply_theme(ctx: &Context) {
    ctx.set_theme(egui::ThemePreference::Light);
    let text_styles = BTreeMap::from([
        (TextStyle::Heading, display(30.0)),
        (TextStyle::Body, ui_font(14.5)),
        (TextStyle::Button, medium(14.0)),
        (TextStyle::Small, ui_font(12.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]);

    ctx.all_styles_mut(|style| {
        style.visuals = build_visuals();
        style.text_styles = text_styles.clone();
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.spacing.interact_size = egui::vec2(40.0, 40.0);
    });
}
