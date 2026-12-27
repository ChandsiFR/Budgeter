//! The one-screen monthly dashboard: top bar, hero, income, bills, purchases.

use crate::app::BudgetUi;
use crate::budget::{MonthSummary, TargetState, summarize};
use crate::format::{format_date_fr, format_money};
use crate::i18n::{self, Lang};
use crate::icons::{Icon, paint_icon};
use crate::lifecycle::{can_start_next_month, due_date, next_month_key};
use crate::model::Bill;
use crate::theme::{display, medium, palette, semibold, ui_font};
use crate::views::bill_dialog::{self, BillDialog, DeleteBill};
use crate::views::check_card;
use crate::views::settings_dialog::{self, SettingsDraft};
use crate::widgets::{
    BannerKind, ButtonKind, Card, PillKind, banner, button_with_icon, button_with_id, check_circle,
    chip, icon_button, money_field, percent_field, pill, reset_field, split_bar, text_field,
};
use chrono::NaiveDate;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Id, Label, Layout, Margin, RichText, ScrollArea,
    Sense, Stroke, Ui, UiBuilder, vec2,
};

pub const INCOME_LABEL_ERROR: &str = "err.income_label";

/// Stable id for the top-bar "Start next month" button (also used by UI tests).
pub fn start_button_id() -> Id {
    Id::unique("start_next_button")
}

/// Trim an income label and require 1–40 characters. The error is a
/// translation key, rendered by the caller in the current language.
pub fn commit_income_label(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if (1..=40).contains(&len) {
        Ok(trimmed.to_string())
    } else {
        Err(INCOME_LABEL_ERROR)
    }
}

pub fn show(ui: &mut Ui, state: &mut BudgetUi, today: NaiveDate) {
    // Moving to another month discards whatever was typed in the check card.
    let month_marker = Id::unique("dashboard_selected_month");
    let previous = ui.memory(|m| m.data.get_temp::<usize>(month_marker));
    if previous != Some(state.selected_idx) {
        state.check_label.clear();
        state.check_amount_cents = 0;
        reset_field(ui.ctx(), check_card::amount_field_id());
        ui.memory_mut(|m| m.data.insert_temp(month_marker, state.selected_idx));
    }

    top_bar(ui, state, today);

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::NONE
                .inner_margin(Margin::symmetric(32, 20))
                .show(ui, |ui| {
                    let available = ui.available_width();
                    let content_width = available.min(1280.0);
                    let extra = ((available - content_width) / 2.0).max(0.0);
                    ui.horizontal(|ui| {
                        if extra > 0.0 {
                            ui.add_space(extra);
                        }
                        ui.vertical(|ui| {
                            ui.set_width(content_width);
                            banners(ui, state);
                            closed_notice(ui, state);
                            columns(ui, state, today);
                        });
                    });
                });
        });
}

fn top_bar(ui: &mut Ui, state: &mut BudgetUi, today: NaiveDate) {
    let lang = state.data.settings.language;
    let mut open_settings = false;
    let bar = Frame::NONE
        .inner_margin(Margin::symmetric(32, 14))
        .show(ui, |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());

            let month_count = state.data.months.len();
            let idx = state.selected_idx.min(month_count.saturating_sub(1));
            let label_text = i18n::month_label(lang, &state.data.months[idx].key);
            let closed_text = i18n::t(lang, "month.closed");
            let is_closed = !state.data.is_open(idx);
            let has_prev = idx > 0;
            let has_next = idx + 1 < month_count;
            let show_start_next = !is_closed && can_start_next_month(&state.data, today);
            let start_label = i18n::t(lang, "month.start_next");
            let start_width = if show_start_next {
                (ui.painter()
                    .layout_no_wrap(start_label.to_string(), medium(14.0), palette().ink)
                    .size()
                    .x
                    + 32.0)
                    .max(48.0)
            } else {
                0.0
            };
            let start_tooltip = if show_start_next {
                let open_key = &state.data.open_month().key;
                let current_label = i18n::month_label(lang, open_key);
                let next_label = next_month_key(open_key)
                    .map(|key| i18n::month_label(lang, &key))
                    .unwrap_or_default();
                i18n::tf(
                    lang,
                    "month.start_next_tooltip",
                    &[("current", &current_label), ("next", &next_label)],
                )
            } else {
                String::new()
            };

            let gap = 8.0;
            let button_size = 34.0;
            let label_width = ui
                .painter()
                .layout_no_wrap(label_text.clone(), display(30.0), palette().ink)
                .size()
                .x;
            let closed_width = if is_closed {
                ui.painter()
                    .layout_no_wrap(closed_text.to_string(), medium(12.0), palette().muted)
                    .size()
                    .x
                    + 20.0
            } else {
                0.0
            };
            let nav_width = button_size
                + gap
                + label_width
                + if is_closed { gap + closed_width } else { 0.0 }
                + gap
                + button_size
                + if show_start_next {
                    gap + start_width
                } else {
                    0.0
                };
            let nav_rect = egui::Rect::from_center_size(
                egui::pos2(rect.center().x, rect.center().y),
                vec2(nav_width, rect.height()),
            );

            // Wordmark: coin mark + serif name.
            let mark_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 11.0, rect.center().y),
                vec2(22.0, 22.0),
            );
            paint_icon(ui.painter(), Icon::Mark, mark_rect, palette().primary, 1.9);
            let word_galley =
                ui.painter()
                    .layout_no_wrap("Budgeter".to_string(), display(26.0), palette().ink);
            let word_pos = egui::pos2(
                rect.left() + 30.0,
                rect.center().y - word_galley.size().y / 2.0,
            );
            ui.painter().galley(word_pos, word_galley, palette().ink);

            let mut go_prev = false;
            let mut go_next = false;
            let mut open_start_next = false;
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(nav_rect)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                    if icon_button(
                        ui,
                        Icon::ChevronLeft,
                        i18n::t(lang, "tooltip.prev_month"),
                        has_prev,
                        false,
                    )
                    .clicked()
                    {
                        go_prev = true;
                    }
                    ui.label(
                        RichText::new(&label_text)
                            .font(display(30.0))
                            .color(palette().ink),
                    );
                    if icon_button(
                        ui,
                        Icon::ChevronRight,
                        i18n::t(lang, "tooltip.next_month"),
                        has_next,
                        false,
                    )
                    .clicked()
                    {
                        go_next = true;
                    }
                    if is_closed {
                        pill(ui, closed_text, PillKind::Neutral);
                    }
                    if show_start_next {
                        let response = button_with_id(
                            ui,
                            start_button_id(),
                            start_label,
                            ButtonKind::Soft,
                            true,
                        );
                        if response.clicked() {
                            open_start_next = true;
                        }
                        if !start_tooltip.is_empty() {
                            let _ = response.on_hover_text(&start_tooltip);
                        }
                    }
                },
            );

            if go_prev && has_prev {
                state.selected_idx = idx - 1;
            }
            if go_next && has_next {
                state.selected_idx = idx + 1;
            }
            if open_start_next {
                state.start_next_open = true;
            }

            let settings_rect = egui::Rect::from_min_max(
                egui::pos2(rect.right() - 190.0, rect.top()),
                rect.right_bottom(),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(settings_rect)
                    .layout(Layout::right_to_left(Align::Center)),
                |ui| {
                    if button_with_icon(
                        ui,
                        i18n::t(lang, "app.settings"),
                        Icon::Gear,
                        ButtonKind::Ghost,
                        true,
                    )
                    .clicked()
                    {
                        open_settings = true;
                    }
                },
            );
        });
    ui.painter().hline(
        bar.response.rect.x_range(),
        bar.response.rect.bottom(),
        Stroke::new(1.0, palette().line),
    );

    if open_settings {
        let ctx = ui.ctx().clone();
        reset_field(&ctx, settings_dialog::currency_field_id());
        reset_field(&ctx, settings_dialog::bills_target_field_id());
        reset_field(&ctx, settings_dialog::savings_target_field_id());
        let draft = SettingsDraft::from_ui(state);
        state.settings_dialog = Some(draft);
    }
}

fn banners(ui: &mut Ui, state: &mut BudgetUi) {
    let mut dismissed: Option<usize> = None;
    for (index, item) in state.banners.iter().enumerate() {
        if banner(ui, item.kind, &item.text, true) {
            dismissed = Some(index);
        }
        ui.add_space(8.0);
    }
    if let Some(index) = dismissed {
        state.banners.remove(index);
    }
    if let Some(error) = state.save_error.clone() {
        let lang = state.data.settings.language;
        let text = i18n::tf(lang, "banner.save_error", &[("error", &error)]);
        banner(ui, BannerKind::Danger, &text, false);
        ui.add_space(8.0);
    }
}

fn closed_notice(ui: &mut Ui, state: &mut BudgetUi) {
    if state.selected_is_open() {
        return;
    }
    let lang = state.data.settings.language;
    let open_label = i18n::month_label(lang, &state.data.open_month().key);
    let back_text = i18n::tf(lang, "closed.back", &[("month", &open_label)]);
    let mut go_current = false;
    Frame::new()
        .fill(palette().well)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 8))
        .show(ui, |ui| {
            let available = ui.available_width();
            if available.is_finite() && available > 0.0 {
                ui.set_min_width(available);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let link = egui::Link::new(
                    RichText::new(&back_text)
                        .font(medium(13.5))
                        .color(palette().primary),
                );
                if ui.add(link).clicked() {
                    go_current = true;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.label(
                        RichText::new(i18n::t(lang, "closed.notice"))
                            .font(ui_font(13.5))
                            .color(palette().ink),
                    );
                });
            });
        });
    if go_current {
        state.selected_idx = state.open_idx();
    }
    ui.add_space(12.0);
}

fn columns(ui: &mut Ui, state: &mut BudgetUi, today: NaiveDate) {
    let idx = state
        .selected_idx
        .min(state.data.months.len().saturating_sub(1));
    let is_open = state.data.is_open(idx);
    let summary = summarize(&state.data.months[idx]);
    let symbol = state.data.settings.currency_symbol.clone();

    let width = ui.available_width();
    let gutter = 24.0;
    let left_width = ((width - gutter) * 0.55).floor();
    let right_width = width - gutter - left_width;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.allocate_ui_with_layout(vec2(left_width, 0.0), Layout::top_down(Align::Min), |ui| {
            money_in_card(ui, state, idx, &summary, &symbol, is_open);
            ui.add_space(20.0);
            bills_card(ui, state, idx, &summary, &symbol, is_open, today);
            ui.add_space(20.0);
            check_card::show_purchases(ui, state, idx, &summary, &symbol, is_open);
        });
        ui.add_space(gutter);
        ui.allocate_ui_with_layout(vec2(right_width, 0.0), Layout::top_down(Align::Min), |ui| {
            hero_card(ui, state, idx, &summary, &symbol, is_open, today);
            if is_open {
                ui.add_space(20.0);
                check_card::show_check(ui, state, today);
            }
        });
    });
}

fn kicker(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(semibold(11.5))
            .color(palette().muted),
    );
}

fn kicker_dark(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(semibold(11.5))
            .color(palette().hero_muted),
    );
}

fn hairline(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(0), palette().line);
}

fn empty_panel(ui: &mut Ui, title: &str, body: &str) {
    Frame::new()
        .fill(palette().well)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            let available = ui.available_width();
            if available.is_finite() && available > 0.0 {
                ui.set_min_width(available);
            }
            ui.label(RichText::new(title).font(medium(14.0)).color(palette().ink));
            ui.add_space(2.0);
            ui.add(
                Label::new(
                    RichText::new(body)
                        .font(ui_font(13.0))
                        .color(palette().muted),
                )
                .wrap(),
            );
        });
}

fn total_row(ui: &mut Ui, label: &str, cents: i64, symbol: &str, strong: bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(if strong { medium(13.5) } else { ui_font(13.5) })
                .color(if strong {
                    palette().ink
                } else {
                    palette().muted
                }),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format_money(cents, symbol))
                    .font(semibold(15.5))
                    .color(palette().ink),
            );
        });
    });
}

#[derive(Clone)]
struct LabelDraft {
    text: String,
    last_value: String,
    error: Option<&'static str>,
}

fn label_draft_key(id: Id) -> Id {
    id.with("budgeter_label_draft")
}

fn money_in_card(
    ui: &mut Ui,
    state: &mut BudgetUi,
    idx: usize,
    summary: &MonthSummary,
    symbol: &str,
    is_open: bool,
) {
    let lang = state.data.settings.language;
    let month_key = state.data.months[idx].key.clone();
    let mut rows = state.data.months[idx].income.clone();
    let row_count = rows.len();
    let existing_labels: Vec<String> = rows
        .iter()
        .map(|line| line.label.trim().to_lowercase())
        .collect();
    let mut add_clicked = false;
    let mut suggestion_clicked: Option<&'static str> = None;
    let mut remove_id: Option<u64> = None;
    let mut any_changed = false;

    Card::new().show(ui, |ui| {
        ui.horizontal(|ui| {
            kicker(ui, i18n::t(lang, "money.title"));
            if is_open {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button_with_icon(
                        ui,
                        i18n::t(lang, "money.add"),
                        Icon::Plus,
                        ButtonKind::Soft,
                        true,
                    )
                    .clicked()
                    {
                        add_clicked = true;
                    }
                });
            }
        });
        ui.add_space(12.0);

        if is_open {
            for (index, line) in rows.iter_mut().enumerate() {
                if index > 0 {
                    ui.add_space(8.0);
                }
                let remove_shown = row_count > 1;
                let field_id = Id::unique(("income_label", month_key.as_str(), line.id));
                let amount_id = Id::unique(("income_amount", month_key.as_str(), line.id));
                let draft_key = label_draft_key(field_id);
                let mut draft = ui
                    .memory(|m| m.data.get_temp::<LabelDraft>(draft_key))
                    .unwrap_or_else(|| LabelDraft {
                        text: line.label.clone(),
                        last_value: line.label.clone(),
                        error: None,
                    });
                if draft.last_value != line.label {
                    draft.last_value = line.label.clone();
                    draft.text = line.label.clone();
                    draft.error = None;
                }

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let spacing = 8.0;
                    let amount_width = 170.0;
                    let remove_width = if remove_shown { 34.0 + spacing } else { 0.0 };
                    let label_width =
                        (ui.available_width() - amount_width - remove_width - spacing).max(80.0);
                    ui.allocate_ui_with_layout(
                        vec2(label_width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            let response = text_field(
                                ui,
                                field_id,
                                &mut draft.text,
                                i18n::t(lang, "income.label"),
                                false,
                            );
                            if response.changed() {
                                match commit_income_label(&draft.text) {
                                    Ok(clean) => {
                                        line.label = clean.clone();
                                        draft.last_value = clean;
                                        draft.error = None;
                                        any_changed = true;
                                    }
                                    Err(message) => draft.error = Some(message),
                                }
                            }
                            if response.lost_focus() {
                                draft.text = line.label.clone();
                                draft.last_value = line.label.clone();
                                draft.error = None;
                            }
                            if let Some(message) = draft.error {
                                ui.add_space(2.0);
                                ui.add(
                                    Label::new(
                                        RichText::new(i18n::t(lang, message))
                                            .font(ui_font(13.0))
                                            .color(palette().danger_ink),
                                    )
                                    .wrap(),
                                );
                            }
                        },
                    );
                    let amount_response = money_field(
                        ui,
                        amount_id,
                        &mut line.amount_cents,
                        symbol,
                        true,
                        amount_width,
                        false,
                    );
                    if amount_response.changed() {
                        any_changed = true;
                    }
                    if remove_shown {
                        ui.vertical(|ui| {
                            ui.add_space(3.0);
                            if icon_button(
                                ui,
                                Icon::Close,
                                i18n::t(lang, "income.remove"),
                                true,
                                false,
                            )
                            .clicked()
                            {
                                remove_id = Some(line.id);
                            }
                        });
                    }
                });
                ui.memory_mut(|m| m.data.insert_temp(draft_key, draft));
            }

            let suggestions: Vec<&'static str> = i18n::income_suggestions(lang)
                .iter()
                .copied()
                .filter(|suggestion| {
                    !existing_labels
                        .iter()
                        .any(|label| label == &suggestion.trim().to_lowercase())
                })
                .collect();
            if !suggestions.is_empty() {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(i18n::t(lang, "money.quick"))
                        .font(ui_font(12.0))
                        .color(palette().muted),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for suggestion in suggestions {
                        if chip(ui, suggestion, false).clicked() {
                            suggestion_clicked = Some(suggestion);
                        }
                    }
                });
            }
        } else {
            for (index, line) in rows.iter().enumerate() {
                if index > 0 {
                    ui.add_space(6.0);
                }
                ui.horizontal(|ui| {
                    let color = if line.amount_cents == 0 {
                        palette().muted
                    } else {
                        palette().ink
                    };
                    ui.label(RichText::new(&line.label).font(ui_font(14.5)).color(color));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_money(line.amount_cents, symbol))
                                .font(semibold(15.0))
                                .color(color),
                        );
                    });
                });
            }
        }

        ui.add_space(12.0);
        hairline(ui);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(i18n::t(lang, "money.total"))
                    .font(ui_font(13.5))
                    .color(palette().muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format_money(summary.income_total, symbol))
                        .font(semibold(18.0))
                        .color(palette().ink),
                );
            });
        });
    });

    if add_clicked || suggestion_clicked.is_some() {
        let label = suggestion_clicked.unwrap_or_else(|| i18n::t(lang, "income.other"));
        let id = state.data.alloc_id();
        if state.data.months[idx].add_income(id, label).is_ok() {
            state.mark_dirty();
        }
    }
    if any_changed {
        let month = &mut state.data.months[idx];
        for row in &rows {
            let existing = month
                .income
                .iter()
                .find(|line| line.id == row.id)
                .map(|line| (line.label.clone(), line.amount_cents));
            if let Some((label, amount_cents)) = existing {
                if label != row.label {
                    let _ = month.update_income_label(row.id, &row.label);
                }
                if amount_cents != row.amount_cents {
                    let _ = month.set_income_amount(row.id, row.amount_cents);
                }
            }
        }
        state.mark_dirty();
    }
    if let Some(id) = remove_id
        && state.data.months[idx].remove_income(id).is_ok()
    {
        state.mark_dirty();
    }
}

fn bill_meta(month_key: &str, bill: &Bill, share: Option<u64>, lang: Lang) -> String {
    let share_text = match share {
        Some(pct) => i18n::tf(lang, "bills.share", &[("share", &format!("{pct}%"))]),
        None => "—".to_string(),
    };
    let timing = if bill.paid {
        match bill.paid_on {
            Some(date) => i18n::tf(lang, "bills.paid_on", &[("date", &format_date_fr(date))]),
            None => i18n::t(lang, "bills.paid").to_string(),
        }
    } else {
        match bill.due_day.and_then(|day| due_date(month_key, day)) {
            Some(date) => i18n::tf(lang, "bills.due", &[("date", &format_date_fr(date))]),
            None => i18n::t(lang, "bills.no_due").to_string(),
        }
    };
    let repeat = if bill.repeats {
        i18n::t(lang, "bills.monthly")
    } else {
        i18n::t(lang, "bills.oneoff")
    };
    format!("{share_text} · {timing} · {repeat}")
}

fn bills_card(
    ui: &mut Ui,
    state: &mut BudgetUi,
    idx: usize,
    summary: &MonthSummary,
    symbol: &str,
    is_open: bool,
    today: NaiveDate,
) {
    let lang = state.data.settings.language;
    let month_key = state.data.months[idx].key.clone();
    let bills = state.data.months[idx].bills.clone();
    let shares = summary.bill_shares.clone();
    let mut add_clicked = false;
    let mut edit_bill: Option<u64> = None;
    let mut delete_target: Option<DeleteBill> = None;
    let mut toggle_paid: Option<(u64, bool)> = None;

    Card::new().show(ui, |ui| {
        ui.horizontal(|ui| {
            kicker(ui, i18n::t(lang, "bills.title"));
            if is_open {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button_with_icon(
                        ui,
                        i18n::t(lang, "bills.add"),
                        Icon::Plus,
                        ButtonKind::Soft,
                        true,
                    )
                    .clicked()
                    {
                        add_clicked = true;
                    }
                });
            }
        });
        ui.add_space(10.0);

        if bills.is_empty() {
            let empty_title = i18n::t(lang, "bills.empty_title");
            let empty_copy = i18n::t(lang, "bills.empty_body");
            if is_open {
                Frame::new()
                    .fill(palette().well)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        let available = ui.available_width();
                        if available.is_finite() && available > 0.0 {
                            ui.set_min_width(available);
                        }
                        ui.label(
                            RichText::new(empty_title)
                                .font(medium(14.0))
                                .color(palette().ink),
                        );
                        ui.add_space(2.0);
                        ui.add(
                            Label::new(
                                RichText::new(empty_copy)
                                    .font(ui_font(13.0))
                                    .color(palette().muted),
                            )
                            .wrap(),
                        );
                        ui.add_space(10.0);
                        if button_with_icon(
                            ui,
                            i18n::t(lang, "bills.add"),
                            Icon::Plus,
                            ButtonKind::Secondary,
                            true,
                        )
                        .clicked()
                        {
                            add_clicked = true;
                        }
                    });
            } else {
                empty_panel(ui, empty_title, empty_copy);
            }
        } else {
            for (index, bill) in bills.iter().enumerate() {
                if index > 0 {
                    ui.add_space(2.0);
                }
                let paid = bill.paid;
                Frame::new()
                    .fill(if paid {
                        palette().well
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        let available = ui.available_width();
                        if available.is_finite() && available > 0.0 {
                            ui.set_min_width(available);
                        }
                        let amount_text = format_money(bill.amount_cents, symbol);
                        let amount_width = ui
                            .painter()
                            .layout_no_wrap(amount_text.clone(), semibold(15.5), palette().ink)
                            .size()
                            .x;
                        let icons_width = if is_open {
                            34.0 + 2.0 + 34.0 + 4.0
                        } else {
                            0.0
                        };
                        let name_width =
                            (available - 36.0 - 2.0 - 2.0 - amount_width - icons_width - 10.0)
                                .max(80.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if check_circle(ui, paid, is_open).clicked() {
                                toggle_paid = Some((bill.id, !paid));
                            }
                            ui.add_space(2.0);
                            ui.allocate_ui_with_layout(
                                vec2(name_width, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    let name = Label::new(
                                        RichText::new(&bill.name)
                                            .font(semibold(15.0))
                                            .color(palette().ink),
                                    )
                                    .truncate();
                                    ui.add(name).on_hover_text(&bill.name);
                                    let share = shares.get(index).copied().flatten();
                                    ui.add(
                                        Label::new(
                                            RichText::new(bill_meta(&month_key, bill, share, lang))
                                                .font(ui_font(12.5))
                                                .color(palette().muted),
                                        )
                                        .wrap(),
                                    );
                                },
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if is_open {
                                    if icon_button(
                                        ui,
                                        Icon::Trash,
                                        i18n::t(lang, "tooltip.delete_bill"),
                                        true,
                                        false,
                                    )
                                    .clicked()
                                    {
                                        delete_target = Some(DeleteBill {
                                            id: bill.id,
                                            name: bill.name.clone(),
                                            repeats: bill.repeats,
                                        });
                                    }
                                    ui.add_space(2.0);
                                    if icon_button(
                                        ui,
                                        Icon::Pencil,
                                        i18n::t(lang, "tooltip.edit_bill"),
                                        true,
                                        false,
                                    )
                                    .clicked()
                                    {
                                        edit_bill = Some(bill.id);
                                    }
                                    ui.add_space(4.0);
                                }
                                ui.add(
                                    Label::new(
                                        RichText::new(amount_text)
                                            .font(semibold(15.5))
                                            .color(palette().ink),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    });
            }
        }

        ui.add_space(12.0);
        hairline(ui);
        ui.add_space(10.0);
        total_row(
            ui,
            i18n::t(lang, "bills.left_to_pay"),
            summary.unpaid_bills_total,
            symbol,
            false,
        );
        ui.add_space(6.0);
        total_row(
            ui,
            i18n::t(lang, "bills.total"),
            summary.bills_total,
            symbol,
            true,
        );
        ui.add_space(10.0);
        ui.add(
            Label::new(
                RichText::new(i18n::t(lang, "bills.paid_helper"))
                    .font(ui_font(12.0))
                    .color(palette().muted),
            )
            .wrap(),
        );
    });

    let ctx = ui.ctx().clone();
    if add_clicked {
        reset_field(&ctx, bill_dialog::amount_field_id());
        reset_field(&ctx, bill_dialog::due_field_id());
        bill_dialog::request_name_focus(&ctx);
        state.bill_dialog = Some(BillDialog::add());
    }
    if let Some(target) = delete_target {
        state.delete_bill = Some(target);
    }
    if let Some((id, paid)) = toggle_paid
        && state.data.months[idx]
            .set_bill_paid(id, paid, today)
            .is_ok()
    {
        state.mark_dirty();
    }
    if let Some(id) = edit_bill {
        let dialog = state.data.months[idx]
            .bills
            .iter()
            .find(|bill| bill.id == id)
            .map(BillDialog::edit);
        if let Some(dialog) = dialog {
            reset_field(&ctx, bill_dialog::amount_field_id());
            reset_field(&ctx, bill_dialog::due_field_id());
            bill_dialog::request_name_focus(&ctx);
            state.bill_dialog = Some(dialog);
        }
    }
}

/// Base 60 px hero size, shrunk proportionally so large amounts still fit the
/// card's inner width (never below 24 px; `Label::truncate` is the last resort).
fn hero_number_size(ui: &Ui, text: &str, max_width: f32) -> f32 {
    const BASE: f32 = 60.0;
    const MIN: f32 = 24.0;
    if !max_width.is_finite() || max_width <= 0.0 {
        return BASE;
    }
    let natural = ui
        .painter()
        .layout_no_wrap(text.to_string(), display(BASE), palette().hero_ink)
        .size()
        .x;
    if natural <= max_width || natural <= 0.0 {
        BASE
    } else {
        (BASE * max_width / natural).clamp(MIN, BASE)
    }
}

fn pct_text(share: Option<u64>) -> String {
    match share {
        Some(pct) => format!("{pct}%"),
        None => "—".to_string(),
    }
}

fn legend_item(ui: &mut Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        ui.label(
            RichText::new(text)
                .font(medium(13.0))
                .color(palette().hero_muted),
        );
    });
}

fn hero_over_pill(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(0xFF, 0xF8, 0xEC, 26))
        .corner_radius(CornerRadius::same(13))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .font(medium(12.0))
                    .color(palette().on_hero_danger),
            );
        });
}

fn hero_card(
    ui: &mut Ui,
    state: &mut BudgetUi,
    idx: usize,
    summary: &MonthSummary,
    symbol: &str,
    is_open: bool,
    _today: NaiveDate,
) {
    let lang = state.data.settings.language;
    let month_key = state.data.months[idx].key.clone();
    let bills_target_pct = state.data.months[idx].bills_target_pct;
    let savings_target_pct = state.data.months[idx].savings_target_pct;
    let mut rate = state.data.months[idx].savings_rate_pct;
    let mut rate_changed = false;

    Card::new()
        .fill(palette().hero_bg)
        .stroke(Stroke::new(1.0, palette().hero_bg))
        .radius(20)
        .padding(28)
        .show(ui, |ui| {
            kicker_dark(ui, i18n::t(lang, "hero.kicker"));
            ui.add_space(10.0);
            let has_income = summary.income_total > 0;
            let negative = has_income && summary.free_remaining < 0;
            let hero_text = format_money(summary.free_remaining, symbol);
            let hero_size = hero_number_size(ui, &hero_text, ui.available_width());
            ui.add(
                Label::new(
                    RichText::new(hero_text)
                        .font(display(hero_size))
                        .color(if negative {
                            palette().on_hero_danger
                        } else {
                            palette().hero_ink
                        }),
                )
                .truncate(),
            );

            if !has_income {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(i18n::t(lang, "hero.empty_caption"))
                        .font(ui_font(14.0))
                        .color(palette().hero_muted),
                );
                ui.add_space(18.0);
                split_bar(ui, &[], 0);
            } else {
                let bills_text = format_money(summary.bills_total, symbol);
                let savings_text = format_money(summary.savings_cents, symbol);
                let mut caption = i18n::tf(
                    lang,
                    "hero.caption",
                    &[("bills", &bills_text), ("savings", &savings_text)],
                );
                if summary.purchases_total > 0 {
                    let purchases_text = format_money(summary.purchases_total, symbol);
                    caption.push_str(&i18n::tf(
                        lang,
                        "hero.caption_purchases",
                        &[("purchases", &purchases_text)],
                    ));
                }
                ui.label(
                    RichText::new(caption)
                        .font(ui_font(14.0))
                        .color(palette().hero_muted),
                );
                if negative {
                    ui.add_space(8.0);
                    let over_text = format_money(summary.free_remaining.saturating_abs(), symbol);
                    hero_over_pill(ui, &i18n::tf(lang, "hero.over", &[("amount", &over_text)]));
                }

                ui.add_space(18.0);
                let purchases_color = Color32::from_rgba_unmultiplied(0xF0, 0xC3, 0x6A, 190);
                let mut segments: Vec<(Color32, i64)> = vec![
                    (palette().hero_clay, summary.bills_total),
                    (palette().hero_sage, summary.savings_cents),
                ];
                if summary.purchases_total > 0 {
                    segments.push((purchases_color, summary.purchases_total));
                }
                if summary.free_remaining > 0 {
                    segments.push((palette().hero_gold, summary.free_remaining));
                }
                split_bar(ui, &segments, summary.bar_denominator);

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(14.0, 6.0);
                    let bills_pct = pct_text(summary.bills_share);
                    legend_item(
                        ui,
                        palette().hero_clay,
                        &i18n::tf(lang, "legend.bills", &[("pct", &bills_pct)]),
                    );
                    let savings_pct = pct_text(summary.savings_share);
                    legend_item(
                        ui,
                        palette().hero_sage,
                        &i18n::tf(lang, "legend.savings", &[("pct", &savings_pct)]),
                    );
                    if summary.purchases_total > 0 {
                        let purchases_pct = pct_text(summary.purchases_share);
                        legend_item(
                            ui,
                            purchases_color,
                            &i18n::tf(lang, "legend.purchases", &[("pct", &purchases_pct)]),
                        );
                    }
                    if summary.free_remaining >= 0 {
                        let free_pct = pct_text(summary.free_share);
                        legend_item(
                            ui,
                            palette().hero_gold,
                            &i18n::tf(lang, "legend.free", &[("pct", &free_pct)]),
                        );
                    }
                });

                if let Some(guide) = &summary.guide {
                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        let tooltip = i18n::t(lang, "guide.tooltip");
                        let bills_target = bills_target_pct.to_string();
                        let savings_target = savings_target_pct.to_string();
                        match &guide.bills {
                            TargetState::Within => {
                                let text = i18n::tf(
                                    lang,
                                    "guide.bills_within",
                                    &[("target", &bills_target)],
                                );
                                pill(ui, &text, PillKind::HeroGood).on_hover_text(tooltip);
                            }
                            TargetState::Over { points } => {
                                let points_text = points.to_string();
                                let text = i18n::tf(
                                    lang,
                                    "guide.bills_over",
                                    &[("points", &points_text), ("target", &bills_target)],
                                );
                                pill(ui, &text, PillKind::HeroBad).on_hover_text(tooltip);
                            }
                            _ => {}
                        }
                        match &guide.savings {
                            TargetState::OnTarget => {
                                let text = i18n::tf(
                                    lang,
                                    "guide.savings_on",
                                    &[("target", &savings_target)],
                                );
                                pill(ui, &text, PillKind::HeroGood).on_hover_text(tooltip);
                            }
                            TargetState::Below { points } => {
                                let points_text = points.to_string();
                                let text = i18n::tf(
                                    lang,
                                    "guide.savings_below",
                                    &[("points", &points_text), ("target", &savings_target)],
                                );
                                pill(ui, &text, PillKind::HeroBad).on_hover_text(tooltip);
                            }
                            _ => {}
                        }
                    });
                }
            }

            ui.add_space(12.0);
            if is_open {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 40.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                        ui.label(
                            RichText::new(i18n::t(lang, "hero.set_aside"))
                                .font(medium(13.0))
                                .color(palette().hero_muted),
                        );
                        ui.add_space(4.0);
                        if icon_button(
                            ui,
                            Icon::Minus,
                            i18n::t(lang, "tooltip.decrease_rate"),
                            rate > 0,
                            true,
                        )
                        .clicked()
                            && rate > 0
                        {
                            rate -= 1;
                            rate_changed = true;
                        }
                        let rate_id = Id::unique(("savings_rate", month_key.as_str()));
                        let response = percent_field(ui, rate_id, &mut rate, 58.0, true);
                        if response.changed() {
                            rate_changed = true;
                        }
                        ui.label(
                            RichText::new("%")
                                .font(medium(13.0))
                                .color(palette().hero_ink),
                        );
                        ui.add_space(4.0);
                        if icon_button(
                            ui,
                            Icon::Plus,
                            i18n::t(lang, "tooltip.increase_rate"),
                            rate < 100,
                            true,
                        )
                        .clicked()
                            && rate < 100
                        {
                            rate += 1;
                            rate_changed = true;
                        }
                        ui.label(
                            RichText::new(i18n::t(lang, "hero.of_income"))
                                .font(medium(13.0))
                                .color(palette().hero_muted),
                        );
                    },
                );
            } else {
                let rate_text = rate.to_string();
                ui.label(
                    RichText::new(i18n::tf(
                        lang,
                        "hero.set_aside_readonly",
                        &[("rate", &rate_text)],
                    ))
                    .font(medium(13.0))
                    .color(palette().hero_muted),
                );
            }
        });

    if rate_changed && state.data.months[idx].set_savings_rate(rate).is_ok() {
        state.mark_dirty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_income_label_trims_and_limits() {
        assert_eq!(commit_income_label(" Salary "), Ok("Salary".to_string()));
        assert_eq!(commit_income_label(""), Err(INCOME_LABEL_ERROR));
        assert_eq!(commit_income_label("   "), Err(INCOME_LABEL_ERROR));
        let forty = "x".repeat(40);
        assert_eq!(commit_income_label(&forty), Ok(forty.clone()));
        let forty_one = "x".repeat(41);
        assert_eq!(commit_income_label(&forty_one), Err(INCOME_LABEL_ERROR));
    }

    fn measure_hero(text: &str, max_width: f32) -> (f32, f32) {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        crate::theme::apply_theme(&ctx, false);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
            )),
            ..Default::default()
        };
        let mut measured = None;
        let mut output = ctx.run_ui(input, |ui| {
            let size = hero_number_size(ui, text, max_width);
            let width = ui
                .painter()
                .layout_no_wrap(text.to_string(), display(size), palette().hero_ink)
                .size()
                .x;
            measured = Some((size, width));
        });
        output.textures_delta.clear();
        measured.expect("hero measurement ran")
    }

    #[test]
    fn hero_number_shrinks_to_fit_narrow_cards() {
        let (base_size, base_width) = measure_hero("777,00 €", 345.0);
        assert_eq!(base_size, 60.0);
        assert!(base_width <= 345.0, "base width {base_width}");

        let (big_size, big_width) = measure_hero("1 234 567,89 €", 260.0);
        assert!(big_size < 60.0, "expected shrink, got {big_size}");
        assert!(
            big_width <= 260.5,
            "7-figure number should fit 260px, got {big_width} at {big_size}px"
        );
        assert!(big_size >= 24.0);

        let (huge_size, huge_width) = measure_hero("999 999 999,99 €", 250.0);
        assert!(huge_size >= 24.0);
        assert!(
            huge_width <= 250.5,
            "9-figure number should fit 250px, got {huge_width} at {huge_size}px"
        );
    }
}
