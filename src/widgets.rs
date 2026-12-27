//! Custom-painted controls for Budgeter's "quiet money desk" look.

use crate::format::{MoneyError, format_money_plain, parse_money_cents, parse_percent};
use crate::i18n;
use crate::icons::{Icon, paint_icon};
use crate::model::Cents;
use crate::theme::{is_dark, medium, mix, palette, semibold, ui_font, with_alpha};
use eframe::egui::{
    self, Align2, Color32, Context, CornerRadius, CursorIcon, Frame, Id, InnerResponse, Label,
    Layout, Margin, Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2,
};

const ERR_AMOUNT_EMPTY: &str = "err.amount_empty";
const ERR_AMOUNT_ZERO: &str = "err.amount_zero";
const ERR_AMOUNT_DECIMALS: &str = "err.amount_decimals";
const ERR_AMOUNT_LARGE: &str = "err.amount_large";
const ERR_AMOUNT_INVALID: &str = "err.amount_invalid";
const ERR_PERCENT_INVALID: &str = "err.percent_invalid";

const BUTTON_HEIGHT: f32 = 40.0;
const ICON_BUTTON_SIZE: f32 = 34.0;
const FIELD_HEIGHT: f32 = 40.0;
const CARD_RADIUS: u8 = 16;
const CONTROL_RADIUS: u8 = 10;

// ---------------------------------------------------------------------------
// Split bar maths
// ---------------------------------------------------------------------------

/// Widths for a split bar. Only positive amounts are active; active segments
/// divide `total_width - gap * (active - 1)` in proportion to `denominator`;
/// the last active segment absorbs floating-point rounding so the bar fills
/// exactly. Degenerate inputs return all zeros.
pub fn split_widths(amounts: &[Cents], denominator: Cents, total_width: f32, gap: f32) -> Vec<f32> {
    let mut widths = vec![0.0_f32; amounts.len()];
    if amounts.is_empty() || denominator <= 0 || !total_width.is_finite() {
        return widths;
    }
    let active: Vec<usize> = amounts
        .iter()
        .enumerate()
        .filter_map(|(index, amount)| (*amount > 0).then_some(index))
        .collect();
    if active.is_empty() {
        return widths;
    }
    let gap = gap.max(0.0);
    let usable = total_width - gap * (active.len().saturating_sub(1)) as f32;
    if usable <= 0.0 {
        return widths;
    }

    let denominator = denominator as f32;
    let mut used = 0.0_f32;
    for (position, &index) in active.iter().enumerate() {
        let width = if position + 1 == active.len() {
            (usable - used).max(0.0)
        } else {
            (amounts[index] as f32 / denominator * usable).max(0.0)
        };
        widths[index] = width;
        used += width;
    }
    widths
}

// ---------------------------------------------------------------------------
// Cards
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Card {
    fill: Color32,
    stroke: Stroke,
    radius: u8,
    padding: i8,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    /// Surface fill, 1 px hairline, 16 px corners, 24 px padding.
    pub fn new() -> Self {
        Self {
            fill: palette().surface,
            stroke: Stroke::new(1.0, palette().line),
            radius: CARD_RADIUS,
            padding: 24,
        }
    }

    pub fn fill(mut self, fill: Color32) -> Self {
        self.fill = fill;
        self
    }

    pub fn stroke(mut self, stroke: impl Into<Stroke>) -> Self {
        self.stroke = stroke.into();
        self
    }

    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = radius;
        self
    }

    pub fn padding(mut self, padding: i8) -> Self {
        self.padding = padding;
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        Frame::new()
            .fill(self.fill)
            .stroke(self.stroke)
            .corner_radius(CornerRadius::same(self.radius))
            .inner_margin(Margin::same(self.padding))
            .show(ui, |ui| {
                let available = ui.available_width();
                if available.is_finite() && available > 0.0 {
                    ui.set_min_width(available);
                }
                add(ui)
            })
    }
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Soft,
    Ghost,
    Secondary,
    Danger,
}

struct ButtonColors {
    fill: Color32,
    hover: Color32,
    pressed: Color32,
    text: Color32,
    stroke: Stroke,
    font: eframe::egui::FontId,
}

fn button_colors(kind: ButtonKind, enabled: bool) -> ButtonColors {
    let p = palette();
    let transparent = Stroke::new(1.0, Color32::TRANSPARENT);
    if !enabled {
        return ButtonColors {
            fill: if kind == ButtonKind::Ghost {
                Color32::TRANSPARENT
            } else {
                p.well
            },
            hover: Color32::TRANSPARENT,
            pressed: Color32::TRANSPARENT,
            text: with_alpha(p.muted, 150),
            stroke: if kind == ButtonKind::Secondary {
                Stroke::new(1.0, p.line)
            } else {
                transparent
            },
            font: medium(14.0),
        };
    }
    match kind {
        ButtonKind::Primary => ButtonColors {
            fill: p.primary,
            hover: p.primary_hover,
            pressed: mix(p.primary_hover, Color32::BLACK, 0.12),
            text: p.on_primary,
            stroke: transparent,
            font: semibold(14.0),
        },
        ButtonKind::Soft => ButtonColors {
            fill: p.primary_soft,
            hover: mix(p.primary_soft, p.primary, 0.15),
            pressed: mix(p.primary_soft, p.primary, 0.28),
            text: p.primary,
            stroke: transparent,
            font: semibold(14.0),
        },
        ButtonKind::Ghost => ButtonColors {
            fill: Color32::TRANSPARENT,
            hover: mix(p.surface, p.primary, 0.10),
            pressed: mix(p.surface, p.primary, 0.20),
            text: p.primary,
            stroke: transparent,
            font: medium(14.0),
        },
        ButtonKind::Secondary => ButtonColors {
            fill: p.surface,
            hover: mix(p.surface, p.ink, 0.07),
            pressed: mix(p.surface, p.ink, 0.14),
            text: p.ink,
            stroke: Stroke::new(1.0, p.line),
            font: medium(14.0),
        },
        ButtonKind::Danger => {
            let toward = if is_dark() {
                Color32::WHITE
            } else {
                Color32::BLACK
            };
            ButtonColors {
                fill: p.danger_fill,
                hover: mix(p.danger_fill, toward, 0.10),
                pressed: mix(p.danger_fill, toward, 0.20),
                text: p.on_danger,
                stroke: transparent,
                font: semibold(14.0),
            }
        }
    }
}

fn focus_stroke() -> Stroke {
    Stroke::new(2.0, palette().primary)
}

fn paint_focus_ring(ui: &Ui, rect: egui::Rect, radius: u8) {
    ui.painter().rect_stroke(
        rect.expand(1.0),
        CornerRadius::same(radius.saturating_add(1)),
        focus_stroke(),
        StrokeKind::Inside,
    );
}

fn paint_button(
    ui: &mut Ui,
    label: &str,
    leading: Option<Icon>,
    trailing: Option<Icon>,
    kind: ButtonKind,
    enabled: bool,
    forced_id: Option<Id>,
) -> Response {
    let colors = button_colors(kind, enabled);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), colors.font.clone(), colors.text);
    let icon_size = 16.0;
    let icon_gap = 8.0;
    let icon_count = usize::from(leading.is_some()) + usize::from(trailing.is_some());
    let horizontal_padding = 16.0;
    let width =
        (galley.size().x + horizontal_padding * 2.0 + icon_count as f32 * (icon_size + icon_gap))
            .max(48.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = match forced_id {
        Some(id) => {
            let (_auto, rect) = ui.allocate_space(vec2(width, BUTTON_HEIGHT));
            (rect, ui.interact(rect, id, sense))
        }
        None => ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), sense),
    };

    let mut response = response;
    if enabled && response.clicked() {
        response.request_focus();
    }

    let (fill, stroke) = if !enabled {
        (colors.fill, colors.stroke)
    } else if response.is_pointer_button_down_on() {
        (colors.pressed, colors.stroke)
    } else if response.hovered() || response.has_focus() {
        (colors.hover, colors.stroke)
    } else {
        (colors.fill, colors.stroke)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), fill);
    if stroke.width > 0.0 && stroke.color != Color32::TRANSPARENT {
        painter.rect_stroke(rect, CornerRadius::same(10), stroke, StrokeKind::Inside);
    }

    let content_width = galley.size().x + icon_count as f32 * (icon_size + icon_gap);
    let mut x = rect.center().x - content_width / 2.0;
    if let Some(icon) = leading {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(x + icon_size / 2.0, rect.center().y),
            vec2(icon_size, icon_size),
        );
        paint_icon(painter, icon, icon_rect, colors.text, 1.8);
        x += icon_size + icon_gap;
    }
    let text_pos = egui::pos2(x, rect.center().y);
    let text_rect = painter.text(
        text_pos,
        Align2::LEFT_CENTER,
        label,
        colors.font.clone(),
        colors.text,
    );
    let _ = text_rect;
    if let Some(icon) = trailing {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(
                x + galley.size().x + icon_gap + icon_size / 2.0,
                rect.center().y,
            ),
            vec2(icon_size, icon_size),
        );
        paint_icon(painter, icon, icon_rect, colors.text, 1.8);
    }

    if enabled && response.has_focus() {
        paint_focus_ring(ui, rect, 10);
    }

    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    response
}

pub fn button(ui: &mut Ui, label: &str, kind: ButtonKind, enabled: bool) -> Response {
    paint_button(ui, label, None, None, kind, enabled, None)
}

/// Button with a caller-chosen widget id, so a dialog can put initial focus on
/// a specific action (e.g. Cancel on a destructive confirmation).
pub fn button_with_id(
    ui: &mut Ui,
    id: Id,
    label: &str,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    paint_button(ui, label, None, None, kind, enabled, Some(id))
}

pub fn button_with_icon(
    ui: &mut Ui,
    label: &str,
    icon: Icon,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    paint_button(ui, label, Some(icon), None, kind, enabled, None)
}

/// Compact pill button for suggestions and language choices. `selected`
/// switches it to the filled primary style.
pub fn chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let font = medium(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), palette().ink);
    let width = (galley.size().x + 24.0).max(44.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    if response.clicked() {
        response.request_focus();
    }
    let hovered = response.hovered() || response.has_focus();
    let pressed = response.is_pointer_button_down_on();
    let (fill, stroke, text_color) = if selected {
        (
            if pressed {
                mix(palette().primary_hover, Color32::BLACK, 0.12)
            } else if response.hovered() {
                palette().primary_hover
            } else {
                palette().primary
            },
            Stroke::new(1.0, palette().primary),
            palette().on_primary,
        )
    } else if pressed {
        (
            mix(palette().primary_soft, palette().primary, 0.28),
            Stroke::new(1.0, palette().primary),
            palette().ink,
        )
    } else if hovered {
        (
            palette().primary_soft,
            Stroke::new(1.0, palette().primary),
            palette().ink,
        )
    } else {
        (
            palette().surface,
            Stroke::new(1.0, palette().line),
            palette().ink,
        )
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(15), fill);
    painter.rect_stroke(rect, CornerRadius::same(15), stroke, StrokeKind::Inside);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    if response.has_focus() {
        paint_focus_ring(ui, rect, 15);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn icon_button(ui: &mut Ui, icon: Icon, tooltip: &str, enabled: bool, dark: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ICON_BUTTON_SIZE, ICON_BUTTON_SIZE), sense);
    let mut response = response;
    if enabled && response.clicked() {
        response.request_focus();
    }

    let base_color = if dark {
        palette().hero_ink
    } else {
        palette().primary
    };
    let idle_color = if enabled {
        base_color
    } else if dark {
        with_alpha(palette().hero_ink, 90)
    } else {
        with_alpha(palette().muted, 130)
    };
    let base_fill = if dark && enabled {
        with_alpha(palette().hero_ink, 20)
    } else {
        Color32::TRANSPARENT
    };
    let hover_fill = if dark {
        with_alpha(palette().hero_ink, 44)
    } else if enabled {
        mix(palette().surface, palette().primary, 0.10)
    } else {
        Color32::TRANSPARENT
    };
    let press_fill = if dark {
        with_alpha(palette().hero_ink, 66)
    } else {
        mix(palette().surface, palette().primary, 0.20)
    };

    let painter = ui.painter();
    if enabled {
        let fill = if response.is_pointer_button_down_on() {
            press_fill
        } else if response.hovered() || response.has_focus() {
            hover_fill
        } else {
            base_fill
        };
        if fill != Color32::TRANSPARENT {
            painter.circle_filled(rect.center(), rect.width() / 2.0, fill);
        }
    }
    let icon_color = if enabled && (response.hovered() || response.has_focus()) {
        base_color
    } else {
        idle_color
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
    paint_icon(painter, icon, icon_rect, icon_color, 1.9);

    if enabled && response.has_focus() {
        let ring_color = if dark {
            palette().hero_sage
        } else {
            palette().primary
        };
        ui.painter().circle_stroke(
            rect.center(),
            rect.width() / 2.0,
            Stroke::new(2.0, ring_color),
        );
    }

    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
        response.on_hover_text(tooltip)
    } else {
        response.on_disabled_hover_text(tooltip)
    }
}

// ---------------------------------------------------------------------------
// Text, money and percent fields
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct FieldDraft {
    text: String,
    last_value: i64,
    error: Option<&'static str>,
}

fn draft_key(id: Id) -> Id {
    id.with("budgeter_field_draft")
}

fn canonical_money(cents: Cents) -> String {
    if cents == 0 {
        String::new()
    } else {
        format_money_plain(cents)
    }
}

struct FieldLook {
    fill: Color32,
    text: Color32,
    hint: Color32,
    symbol: Color32,
    error: Color32,
    base_border: Color32,
    focus_border: Color32,
}

fn field_look(dark: bool) -> FieldLook {
    if dark {
        FieldLook {
            fill: Color32::from_rgba_unmultiplied(0xFF, 0xF8, 0xEC, 22),
            text: palette().hero_ink,
            hint: Color32::from_rgba_unmultiplied(0xBF, 0xD5, 0xC9, 170),
            symbol: palette().hero_muted,
            error: palette().on_hero_danger,
            base_border: Color32::from_rgba_unmultiplied(0xFF, 0xF8, 0xEC, 45),
            focus_border: palette().hero_sage,
        }
    } else {
        FieldLook {
            fill: palette().well,
            text: palette().ink,
            hint: palette().muted,
            symbol: palette().muted,
            error: palette().danger_ink,
            base_border: palette().line,
            focus_border: palette().primary,
        }
    }
}

fn paint_field_focus(ui: &Ui, rect: egui::Rect, color: Color32) {
    ui.painter().rect_stroke(
        rect.expand(1.0),
        CornerRadius::same(CONTROL_RADIUS + 1),
        Stroke::new(2.0, color),
        StrokeKind::Inside,
    );
}

fn field_content_width(width: f32) -> f32 {
    (width - 26.0).max(40.0)
}

/// Single-line styled text input (full available width unless the parent
/// constrains it). Callers own the string and any error message.
pub fn text_field(ui: &mut Ui, id: Id, text: &mut String, hint: &str, dark: bool) -> Response {
    let look = field_look(dark);
    let focused_before = ui.memory(|m| m.has_focus(id));
    let border = if focused_before {
        look.focus_border
    } else {
        look.base_border
    };
    let available = ui.available_width();
    let width = if available.is_finite() && available > 0.0 {
        available
    } else {
        240.0
    };
    let content_width = field_content_width(width);

    let frame = Frame::new()
        .fill(look.fill)
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .stroke(Stroke::new(1.0, border))
        .inner_margin(Margin::symmetric(12, 0))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                vec2(content_width, FIELD_HEIGHT),
                Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add(
                        TextEdit::singleline(text)
                            .id(id)
                            .frame(Frame::NONE)
                            .font(ui_font(15.0))
                            .text_color(look.text)
                            .hint_text(RichText::new(hint).font(ui_font(15.0)).color(look.hint))
                            .desired_width(f32::INFINITY)
                            .min_size(vec2(content_width, FIELD_HEIGHT))
                            .align(Align2::LEFT_CENTER),
                    )
                },
            )
            .inner
        });
    let response = frame.inner;
    if response.has_focus() {
        paint_field_focus(ui, frame.response.rect, look.focus_border);
    }
    response
}

/// Memory-backed money input. Valid keystrokes commit to `*cents` at once;
/// invalid drafts show an inline message and leave the stored value alone.
/// Blurring reverts invalid drafts and canonicalises valid ones.
pub fn money_field(
    ui: &mut Ui,
    id: Id,
    cents: &mut Cents,
    symbol: &str,
    allow_zero: bool,
    width: f32,
    dark: bool,
) -> Response {
    let key = draft_key(id);
    let width = width.max(96.0);
    let look = field_look(dark);
    let mut draft = ui
        .memory(|m| m.data.get_temp::<FieldDraft>(key))
        .unwrap_or_else(|| FieldDraft {
            text: canonical_money(*cents),
            last_value: *cents,
            error: None,
        });
    if draft.last_value != *cents {
        draft.last_value = *cents;
        draft.text = canonical_money(*cents);
        draft.error = None;
    }
    let focused_before = ui.memory(|m| m.has_focus(id));
    let border = if draft.error.is_some() {
        look.error
    } else if focused_before {
        look.focus_border
    } else {
        look.base_border
    };
    let content_width = field_content_width(width);
    let symbol_galley_width = if symbol.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(symbol.to_string(), medium(14.0), look.symbol)
            .size()
            .x
    };
    let symbol_space = if symbol.is_empty() {
        0.0
    } else {
        symbol_galley_width + 6.0
    };
    let edit_width = (content_width - symbol_space).max(20.0);

    let block_height = FIELD_HEIGHT + if draft.error.is_some() { 22.0 } else { 0.0 };
    let block = ui.allocate_ui_with_layout(
        vec2(width, block_height),
        Layout::top_down(egui::Align::Min),
        |ui| {
            let frame = Frame::new()
                .fill(look.fill)
                .corner_radius(CornerRadius::same(CONTROL_RADIUS))
                .stroke(Stroke::new(1.0, border))
                .inner_margin(Margin::symmetric(12, 0))
                .show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        vec2(content_width, FIELD_HEIGHT),
                        Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let response = ui.add(
                                TextEdit::singleline(&mut draft.text)
                                    .id(id)
                                    .frame(Frame::NONE)
                                    .font(ui_font(15.0))
                                    .text_color(look.text)
                                    .hint_text(
                                        RichText::new("0,00").font(ui_font(15.0)).color(look.hint),
                                    )
                                    .desired_width(edit_width)
                                    .min_size(vec2(edit_width, FIELD_HEIGHT))
                                    .align(Align2::LEFT_CENTER),
                            );
                            if !symbol.is_empty() {
                                ui.add(
                                    Label::new(
                                        RichText::new(symbol).font(medium(14.0)).color(look.symbol),
                                    )
                                    .selectable(false),
                                );
                            }
                            response
                        },
                    )
                    .inner
                });
            let mut response = frame.inner;

            if response.changed() {
                let trimmed = draft.text.trim();
                if trimmed.is_empty() {
                    if allow_zero {
                        *cents = 0;
                        draft.last_value = 0;
                        draft.error = None;
                    } else {
                        draft.error = Some(ERR_AMOUNT_EMPTY);
                    }
                } else {
                    match parse_money_cents(&draft.text) {
                        Ok(value) if value == 0 && !allow_zero => {
                            draft.error = Some(ERR_AMOUNT_ZERO);
                        }
                        Ok(value) => {
                            *cents = value;
                            draft.last_value = value;
                            draft.error = None;
                        }
                        Err(MoneyError::Empty) => draft.error = Some("Enter an amount."),
                        Err(MoneyError::TooManyDecimals) => draft.error = Some(ERR_AMOUNT_DECIMALS),
                        Err(MoneyError::TooLarge) => draft.error = Some(ERR_AMOUNT_LARGE),
                        Err(MoneyError::Invalid) => draft.error = Some(ERR_AMOUNT_INVALID),
                    }
                }
            }
            if response.lost_focus() {
                draft.text = canonical_money(*cents);
                draft.last_value = *cents;
                draft.error = None;
            }

            if let Some(error) = draft.error {
                let message = i18n::t(i18n::current(ui.ctx()), error);
                ui.add(
                    Label::new(RichText::new(message).font(ui_font(13.0)).color(look.error)).wrap(),
                );
            } else if response.has_focus() {
                paint_field_focus(ui, frame.response.rect, look.focus_border);
            }
            response = response.on_hover_cursor(CursorIcon::Text);
            response
        },
    );

    let response = block.inner;
    ui.memory_mut(|m| m.data.insert_temp(key, draft));
    response
}

/// Memory-backed whole-percent input (0–100), same draft/error rules as
/// [`money_field`].
pub fn percent_field(ui: &mut Ui, id: Id, value: &mut u8, width: f32, dark: bool) -> Response {
    let key = draft_key(id);
    let width = width.max(56.0);
    let look = field_look(dark);
    let current = i64::from(*value);
    let mut draft = ui
        .memory(|m| m.data.get_temp::<FieldDraft>(key))
        .unwrap_or_else(|| FieldDraft {
            text: value.to_string(),
            last_value: current,
            error: None,
        });
    if draft.last_value != current {
        draft.last_value = current;
        draft.text = value.to_string();
        draft.error = None;
    }
    let focused_before = ui.memory(|m| m.has_focus(id));
    let border = if draft.error.is_some() {
        look.error
    } else if focused_before {
        look.focus_border
    } else {
        look.base_border
    };
    let content_width = field_content_width(width);

    let block_height = FIELD_HEIGHT + if draft.error.is_some() { 22.0 } else { 0.0 };
    let block = ui.allocate_ui_with_layout(
        vec2(width, block_height),
        Layout::top_down(egui::Align::Min),
        |ui| {
            let frame = Frame::new()
                .fill(look.fill)
                .corner_radius(CornerRadius::same(CONTROL_RADIUS))
                .stroke(Stroke::new(1.0, border))
                .inner_margin(Margin::symmetric(12, 0))
                .show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        vec2(content_width, FIELD_HEIGHT),
                        Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                TextEdit::singleline(&mut draft.text)
                                    .id(id)
                                    .frame(Frame::NONE)
                                    .font(ui_font(15.0))
                                    .text_color(look.text)
                                    .desired_width(f32::INFINITY)
                                    .min_size(vec2(content_width, FIELD_HEIGHT))
                                    .align(Align2::CENTER_CENTER),
                            )
                        },
                    )
                    .inner
                });
            let mut response = frame.inner;

            if response.changed() {
                match parse_percent(&draft.text) {
                    Ok(parsed) => {
                        *value = parsed;
                        draft.last_value = i64::from(parsed);
                        draft.error = None;
                    }
                    Err(_) => {
                        draft.error = Some(ERR_PERCENT_INVALID);
                    }
                }
            }
            if response.lost_focus() {
                draft.text = value.to_string();
                draft.last_value = i64::from(*value);
                draft.error = None;
            }

            if let Some(error) = draft.error {
                let message = i18n::t(i18n::current(ui.ctx()), error);
                ui.add(
                    Label::new(RichText::new(message).font(ui_font(13.0)).color(look.error)).wrap(),
                );
            } else if response.has_focus() {
                paint_field_focus(ui, frame.response.rect, look.focus_border);
            }
            response = response.on_hover_cursor(CursorIcon::Text);
            response
        },
    );

    let response = block.inner;
    ui.memory_mut(|m| m.data.insert_temp(key, draft));
    response
}

/// Forget a field's draft and error so the next frame shows the stored value.
pub fn reset_field(ctx: &Context, id: Id) {
    let key = draft_key(id);
    ctx.memory_mut(|m| m.data.remove::<FieldDraft>(key));
}

/// True while a money/percent field is showing an invalid-draft error.
pub fn field_has_error(ctx: &Context, id: Id) -> bool {
    let key = draft_key(id);
    ctx.memory(|m| {
        m.data
            .get_temp::<FieldDraft>(key)
            .is_some_and(|draft| draft.error.is_some())
    })
}

// ---------------------------------------------------------------------------
// Check circle and pills
// ---------------------------------------------------------------------------

pub fn check_circle(ui: &mut Ui, checked: bool, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(36.0, 36.0), sense);
    let mut response = response;
    if enabled && response.clicked() {
        response.request_focus();
    }
    let center = rect.center();
    let radius = 11.0;
    let painter = ui.painter();

    if checked {
        let fill = if enabled {
            palette().primary
        } else {
            with_alpha(palette().primary, 150)
        };
        painter.circle_filled(center, radius, fill);
        paint_icon(
            painter,
            Icon::Check,
            egui::Rect::from_center_size(center, vec2(15.0, 15.0)),
            palette().on_primary,
            2.0,
        );
    } else {
        if enabled && response.hovered() {
            painter.circle_filled(center, radius - 2.0, with_alpha(palette().primary, 20));
        }
        let ring = if !enabled {
            palette().line
        } else if response.hovered() {
            palette().primary
        } else {
            mix(palette().line, palette().muted, 0.55)
        };
        painter.circle_stroke(center, radius, Stroke::new(1.6, ring));
    }
    if enabled && response.has_focus() {
        painter.circle_stroke(center, radius + 4.0, Stroke::new(2.0, palette().primary));
    }
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    response
}

/// Pill switch plus clickable label. Clicking anywhere on the row (or
/// Space/Enter while focused) flips `*value` and marks the response changed.
pub fn toggle(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    let font = medium(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), palette().ink);
    let switch_width = 42.0;
    let switch_height = 24.0;
    let gap = 10.0;
    let width = switch_width + gap + galley.size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    let mut response = response;
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
        response.request_focus();
    }
    let on = *value;
    let switch_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - switch_height / 2.0),
        vec2(switch_width, switch_height),
    );
    let hovered = response.hovered() || response.has_focus();
    let track = if on {
        if response.is_pointer_button_down_on() {
            mix(palette().primary_hover, Color32::BLACK, 0.12)
        } else if hovered {
            palette().primary_hover
        } else {
            palette().primary
        }
    } else if response.is_pointer_button_down_on() {
        palette().line
    } else {
        palette().well
    };
    let painter = ui.painter();
    painter.rect_filled(switch_rect, CornerRadius::same(12), track);
    if !on {
        painter.rect_stroke(
            switch_rect,
            CornerRadius::same(12),
            Stroke::new(1.0, palette().line),
            StrokeKind::Inside,
        );
    }
    let knob_x = if on {
        switch_rect.right() - 12.0
    } else {
        switch_rect.left() + 12.0
    };
    let knob_color = if on {
        palette().on_primary
    } else if is_dark() {
        palette().ink
    } else {
        palette().surface
    };
    painter.circle_filled(egui::pos2(knob_x, switch_rect.center().y), 8.5, knob_color);
    if !on {
        painter.circle_stroke(
            egui::pos2(knob_x, switch_rect.center().y),
            8.5,
            Stroke::new(1.0, palette().line),
        );
    }
    painter.galley(
        egui::pos2(
            switch_rect.right() + gap,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        palette().ink,
    );
    if response.has_focus() {
        painter.rect_stroke(
            switch_rect.expand(3.0),
            CornerRadius::same(14),
            Stroke::new(2.0, palette().primary),
            StrokeKind::Inside,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillKind {
    Neutral,
    Good,
    Warn,
    Danger,
    HeroGood,
    HeroBad,
}

/// Compact rounded label; good/warn/danger variants carry a small leading dot
/// so meaning never depends on colour alone.
pub fn pill(ui: &mut Ui, text: &str, kind: PillKind) -> Response {
    let (bg, fg, dot) = match kind {
        PillKind::Neutral => (palette().well, palette().muted, None),
        PillKind::Good => (
            palette().success_bg,
            palette().success_ink,
            Some(palette().success_ink),
        ),
        PillKind::Warn => (
            palette().amber_bg,
            palette().amber_ink,
            Some(palette().amber_ink),
        ),
        PillKind::Danger => (
            palette().danger_bg,
            palette().danger_ink,
            Some(palette().danger_ink),
        ),
        PillKind::HeroGood => (
            Color32::from_rgba_unmultiplied(0xFF, 0xF8, 0xEC, 26),
            palette().hero_ink,
            Some(palette().hero_sage),
        ),
        PillKind::HeroBad => (
            Color32::from_rgba_unmultiplied(0xFF, 0xF8, 0xEC, 26),
            palette().hero_ink,
            Some(palette().hero_gold),
        ),
    };
    let font = medium(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), fg);
    let dot_space = if dot.is_some() { 12.0 } else { 0.0 };
    let width = galley.size().x + dot_space + 20.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(13), bg);
    let mut x = rect.left() + 10.0;
    if let Some(color) = dot {
        painter.circle_filled(egui::pos2(x + 3.0, rect.center().y), 3.0, color);
        x += 12.0;
    }
    painter.text(
        egui::pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        fg,
    );
    response
}

// ---------------------------------------------------------------------------
// Banners
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Info,
    Amber,
    Danger,
}

/// Full-width soft banner. Returns true on the frame its dismiss `×` is
/// clicked (always false when `dismissible` is false).
pub fn banner(ui: &mut Ui, kind: BannerKind, text: &str, dismissible: bool) -> bool {
    let (bg, fg) = match kind {
        BannerKind::Info => (palette().primary_soft, palette().ink),
        BannerKind::Amber => (palette().amber_bg, palette().amber_ink),
        BannerKind::Danger => (palette().danger_bg, palette().danger_ink),
    };
    let available = ui.available_width();
    let width = if available.is_finite() && available > 0.0 {
        available
    } else {
        320.0
    };
    let pad_x = 16.0;
    let pad_y = 10.0;
    let close_size = 26.0;
    let close_gap = 8.0;
    let text_width = (width
        - pad_x * 2.0
        - if dismissible {
            close_size + close_gap
        } else {
            0.0
        })
    .max(80.0);
    let galley = ui
        .painter()
        .layout(text.to_string(), ui_font(13.5), fg, text_width);
    let text_height = galley.size().y;
    let height = (text_height + pad_y * 2.0).max(close_size + 12.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
    ui.painter().galley(
        egui::pos2(rect.left() + pad_x, rect.center().y - text_height / 2.0),
        galley,
        fg,
    );

    let mut dismissed = false;
    if dismissible {
        let close_rect = egui::Rect::from_center_size(
            egui::pos2(rect.right() - pad_x - close_size / 2.0, rect.center().y),
            vec2(close_size, close_size),
        );
        let id = ui.scope_id().with(("banner_close", kind as u8, text));
        let response = ui.interact(close_rect, id, Sense::click());
        if response.hovered() {
            ui.painter()
                .circle_filled(close_rect.center(), 12.0, with_alpha(palette().ink, 28));
        }
        paint_icon(
            ui.painter(),
            Icon::Close,
            egui::Rect::from_center_size(close_rect.center(), vec2(13.0, 13.0)),
            fg,
            1.8,
        );
        if response.has_focus() {
            ui.painter()
                .circle_stroke(close_rect.center(), 13.0, Stroke::new(2.0, fg));
        }
        if response.clicked() {
            dismissed = true;
        }
        let _ = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    dismissed
}

// ---------------------------------------------------------------------------
// Split bar
// ---------------------------------------------------------------------------

/// Thin rounded multi-segment bar for the dark hero card. The track is a
/// translucent cream so it sits quietly on the forest background.
pub fn split_bar(ui: &mut Ui, segments: &[(Color32, Cents)], denominator: Cents) -> Response {
    let available = ui.available_width();
    let width = if available.is_finite() && available > 0.0 {
        available
    } else {
        200.0
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, 10.0), Sense::hover());
    let painter = ui.painter();
    let radius = CornerRadius::same(5);
    painter.rect_filled(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(0xFF, 0xF8, 0xEC, 38),
    );
    let amounts: Vec<Cents> = segments.iter().map(|(_, amount)| *amount).collect();
    let gap = 2.0;
    let widths = split_widths(&amounts, denominator, rect.width(), gap);
    let mut x = rect.left();
    for ((color, _), width) in segments.iter().zip(widths) {
        if width > 0.0 {
            let segment =
                egui::Rect::from_min_size(egui::pos2(x, rect.top()), vec2(width, rect.height()));
            painter.rect_filled(segment, radius, *color);
            x += width + gap;
        }
    }
    response
}

// ---------------------------------------------------------------------------
// Modal shell
// ---------------------------------------------------------------------------

pub struct ModalShell<R> {
    pub inner: R,
    pub dismissed: bool,
}

/// Centred surface card over a dimmed backdrop. Closes on Escape or a
/// backdrop click (`dismissed == true`). Use width ~500 for forms and ~420
/// for confirmations.
pub fn modal_shell<R>(
    ctx: &Context,
    id: Id,
    width: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> ModalShell<R> {
    let frame = Frame::new()
        .fill(palette().surface)
        .stroke(Stroke::new(1.0, palette().line))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::same(28));
    let inner_width = (width - 56.0).max(200.0);
    let backdrop_alpha = if is_dark() { 170 } else { 115 };
    let response = egui::Modal::new(id)
        .backdrop_color(Color32::from_rgba_unmultiplied(
            0x0B,
            0x10,
            0x0D,
            backdrop_alpha,
        ))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(inner_width);
            add(ui)
        });
    let dismissed = response.should_close();
    ModalShell {
        inner: response.inner,
        dismissed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &[f32], expected: &[f32]) {
        assert_eq!(actual.len(), expected.len());
        for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
            assert!(
                (a - e).abs() < 1e-3,
                "index {i}: expected {expected:?}, got {actual:?}"
            );
        }
    }

    #[test]
    fn split_widths_gives_proportional_usable_width() {
        let widths = split_widths(&[100, 200, 300], 600, 306.0, 3.0);
        assert_close(&widths, &[50.0, 100.0, 150.0]);
        let sum: f32 = widths.iter().sum();
        assert!((sum - 300.0).abs() < 1e-3);
    }

    #[test]
    fn split_widths_skips_non_positive_segments() {
        // Two active segments (100 and 50 of 150) with one 1px gap in 201px:
        // usable = 200px -> 133.333 and 66.667; the negative segment gets 0.
        let widths = split_widths(&[100, -20, 50], 150, 201.0, 1.0);
        assert_close(&widths, &[133.333, 0.0, 66.667]);
        assert_eq!(widths[1], 0.0);
        let sum: f32 = widths.iter().sum();
        assert!((sum - 200.0).abs() < 1e-3);
    }

    #[test]
    fn split_widths_degenerate_inputs_are_zero() {
        assert_close(&split_widths(&[0, -5], 100, 200.0, 2.0), &[0.0, 0.0]);
        assert_close(&split_widths(&[100], 0, 200.0, 2.0), &[0.0]);
        assert_close(&split_widths(&[10, 20], 30, 4.0, 5.0), &[0.0, 0.0]);
        assert!(split_widths(&[], 100, 200.0, 2.0).is_empty());
    }

    #[test]
    fn split_widths_last_segment_takes_remainder() {
        let widths = split_widths(&[100, 50, 50], 333, 300.0, 3.0);
        assert_eq!(widths.len(), 3);
        assert!((widths[0] - 88.288).abs() < 1e-3, "got {widths:?}");
        assert!((widths[1] - 44.144).abs() < 1e-3, "got {widths:?}");
        let sum: f32 = widths.iter().sum();
        assert!((sum - 294.0).abs() < 1e-3, "got {sum}");
        assert!((widths[0] + widths[1] + widths[2] - 294.0).abs() < 1e-3);
    }
}
