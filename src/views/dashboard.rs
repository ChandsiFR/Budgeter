//! The one-screen monthly dashboard: top bar, hero, income, bills, purchases.

use crate::app::BudgetUi;
use crate::budget::{MonthSummary, TargetState, summarize};
use crate::format::{format_date_fr, format_money};
use crate::icons::{Icon, paint_icon};
use crate::lifecycle::{due_date, format_month_label};
use crate::model::{Bill, Month};
use crate::theme::{PALETTE, display, medium, semibold, ui_font};
use crate::widgets::{
    BannerKind, Card, PillKind, banner, check_circle, icon_button, pill, split_bar,
};
use chrono::NaiveDate;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Label, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, Ui, UiBuilder, vec2,
};

const GUIDE_TOOLTIP: &str = "A starting point, not a rule: keep bills at or under 50% of income and save 20%. Free-to-spend covers food, transport, fun and other purchases. Change the targets in Settings.";

pub fn show(ui: &mut Ui, state: &mut BudgetUi, today: NaiveDate) {
    top_bar(ui, state);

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

fn top_bar(ui: &mut Ui, state: &mut BudgetUi) {
    let bar = Frame::NONE
        .inner_margin(Margin::symmetric(32, 14))
        .show(ui, |ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());

            let month_count = state.data.months.len();
            let idx = state.selected_idx.min(month_count.saturating_sub(1));
            let label_text = format_month_label(&state.data.months[idx].key);
            let is_closed = !state.data.is_open(idx);
            let has_prev = idx > 0;
            let has_next = idx + 1 < month_count;

            let gap = 8.0;
            let button_size = 34.0;
            let label_width = ui
                .painter()
                .layout_no_wrap(label_text.clone(), display(30.0), PALETTE.ink)
                .size()
                .x;
            let closed_width = if is_closed {
                ui.painter()
                    .layout_no_wrap("Closed".to_string(), medium(12.0), PALETTE.muted)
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
                + button_size;
            let nav_rect = egui::Rect::from_center_size(
                egui::pos2(rect.center().x, rect.center().y),
                vec2(nav_width, rect.height()),
            );

            // Wordmark: coin mark + serif name.
            let mark_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 11.0, rect.center().y),
                vec2(22.0, 22.0),
            );
            paint_icon(ui.painter(), Icon::Mark, mark_rect, PALETTE.primary, 1.9);
            let word_galley =
                ui.painter()
                    .layout_no_wrap("Budgeter".to_string(), display(26.0), PALETTE.ink);
            let word_pos = egui::pos2(
                rect.left() + 30.0,
                rect.center().y - word_galley.size().y / 2.0,
            );
            ui.painter().galley(word_pos, word_galley, PALETTE.ink);

            let mut go_prev = false;
            let mut go_next = false;
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(nav_rect)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                    if icon_button(ui, Icon::ChevronLeft, "Previous month", has_prev, false)
                        .clicked()
                    {
                        go_prev = true;
                    }
                    ui.label(
                        RichText::new(&label_text)
                            .font(display(30.0))
                            .color(PALETTE.ink),
                    );
                    if icon_button(ui, Icon::ChevronRight, "Next month", has_next, false).clicked()
                    {
                        go_next = true;
                    }
                    if is_closed {
                        pill(ui, "Closed", PillKind::Neutral);
                    }
                },
            );

            if go_prev && has_prev {
                state.selected_idx = idx - 1;
            }
            if go_next && has_next {
                state.selected_idx = idx + 1;
            }
        });
    ui.painter().hline(
        bar.response.rect.x_range(),
        bar.response.rect.bottom(),
        Stroke::new(1.0, PALETTE.line),
    );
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
        banner(
            ui,
            BannerKind::Danger,
            &format!("Couldn't save your latest changes: {error}"),
            false,
        );
        ui.add_space(8.0);
    }
}

fn closed_notice(ui: &mut Ui, state: &mut BudgetUi) {
    if state.selected_is_open() {
        return;
    }
    let open_label = format_month_label(&state.data.open_month().key);
    let mut go_current = false;
    Frame::new()
        .fill(PALETTE.well)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 8))
        .show(ui, |ui| {
            let available = ui.available_width();
            if available.is_finite() && available > 0.0 {
                ui.set_min_width(available);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let link = egui::Link::new(
                    RichText::new(format!("Back to {open_label}"))
                        .font(medium(13.5))
                        .color(PALETTE.primary),
                );
                if ui.add(link).clicked() {
                    go_current = true;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.label(
                        RichText::new("This month is closed and read-only.")
                            .font(ui_font(13.5))
                            .color(PALETTE.ink),
                    );
                });
            });
        });
    if go_current {
        state.selected_idx = state.open_idx();
    }
    ui.add_space(12.0);
}

fn columns(ui: &mut Ui, state: &BudgetUi, today: NaiveDate) {
    let idx = state
        .selected_idx
        .min(state.data.months.len().saturating_sub(1));
    let is_open = state.data.is_open(idx);
    let month = &state.data.months[idx];
    let summary = summarize(month);
    let symbol = state.data.settings.currency_symbol.clone();

    let width = ui.available_width();
    let gutter = 24.0;
    let left_width = ((width - gutter) * 0.55).floor();
    let right_width = width - gutter - left_width;

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.allocate_ui_with_layout(vec2(left_width, 0.0), Layout::top_down(Align::Min), |ui| {
            money_in_card(ui, month, &summary, &symbol);
            ui.add_space(20.0);
            bills_card(ui, month, &summary, &symbol, is_open);
            ui.add_space(20.0);
            purchases_card(ui, month, &summary, &symbol, is_open);
        });
        ui.add_space(gutter);
        ui.allocate_ui_with_layout(vec2(right_width, 0.0), Layout::top_down(Align::Min), |ui| {
            hero_card(ui, month, &summary, &symbol, is_open, today);
        });
    });
}

fn kicker(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(semibold(11.5))
            .color(PALETTE.muted),
    );
}

fn kicker_dark(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(semibold(11.5))
            .color(PALETTE.hero_muted),
    );
}

fn hairline(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(0), PALETTE.line);
}

fn empty_panel(ui: &mut Ui, title: &str, body: &str) {
    Frame::new()
        .fill(PALETTE.well)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            let available = ui.available_width();
            if available.is_finite() && available > 0.0 {
                ui.set_min_width(available);
            }
            ui.label(RichText::new(title).font(medium(14.0)).color(PALETTE.ink));
            ui.add_space(2.0);
            ui.add(Label::new(RichText::new(body).font(ui_font(13.0)).color(PALETTE.muted)).wrap());
        });
}

fn total_row(ui: &mut Ui, label: &str, cents: i64, symbol: &str, strong: bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(if strong { medium(13.5) } else { ui_font(13.5) })
                .color(if strong { PALETTE.ink } else { PALETTE.muted }),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format_money(cents, symbol))
                    .font(semibold(15.5))
                    .color(PALETTE.ink),
            );
        });
    });
}

fn money_in_card(ui: &mut Ui, month: &Month, summary: &MonthSummary, symbol: &str) {
    Card::new().show(ui, |ui| {
        kicker(ui, "MONEY IN");
        ui.add_space(12.0);
        for (index, line) in month.income.iter().enumerate() {
            if index > 0 {
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                let color = if line.amount_cents == 0 {
                    PALETTE.muted
                } else {
                    PALETTE.ink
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
        ui.add_space(12.0);
        hairline(ui);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Total in")
                    .font(ui_font(13.5))
                    .color(PALETTE.muted),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format_money(summary.income_total, symbol))
                        .font(semibold(18.0))
                        .color(PALETTE.ink),
                );
            });
        });
    });
}

fn bill_meta(month: &Month, bill: &Bill, share: Option<u64>) -> String {
    let share_text = match share {
        Some(pct) => format!("{pct}% of income"),
        None => "—".to_string(),
    };
    let timing = if bill.paid {
        match bill.paid_on {
            Some(date) => format!("Paid {}", format_date_fr(date)),
            None => "Paid".to_string(),
        }
    } else {
        match bill.due_day.and_then(|day| due_date(&month.key, day)) {
            Some(date) => format!("Due {}", format_date_fr(date)),
            None => "No due date".to_string(),
        }
    };
    let repeat = if bill.repeats { "Monthly" } else { "One-off" };
    format!("{share_text} · {timing} · {repeat}")
}

fn bills_card(ui: &mut Ui, month: &Month, summary: &MonthSummary, symbol: &str, _is_open: bool) {
    Card::new().show(ui, |ui| {
        kicker(ui, "BILLS THIS MONTH");
        ui.add_space(10.0);
        if month.bills.is_empty() {
            empty_panel(
                ui,
                "No bills yet.",
                "Add rent, electricity, phone — anything that comes round each month.",
            );
        } else {
            for (index, bill) in month.bills.iter().enumerate() {
                if index > 0 {
                    ui.add_space(2.0);
                }
                let paid = bill.paid;
                Frame::new()
                    .fill(if paid {
                        PALETTE.well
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
                        ui.horizontal(|ui| {
                            check_circle(ui, paid, false);
                            ui.add_space(2.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    RichText::new(&bill.name)
                                        .font(semibold(15.0))
                                        .color(PALETTE.ink),
                                );
                                let share = summary.bill_shares.get(index).copied().flatten();
                                ui.label(
                                    RichText::new(bill_meta(month, bill, share))
                                        .font(ui_font(12.5))
                                        .color(PALETTE.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format_money(bill.amount_cents, symbol))
                                        .font(semibold(15.5))
                                        .color(PALETTE.ink),
                                );
                            });
                        });
                    });
            }
        }
        ui.add_space(12.0);
        hairline(ui);
        ui.add_space(10.0);
        total_row(ui, "Left to pay", summary.unpaid_bills_total, symbol, false);
        ui.add_space(6.0);
        total_row(ui, "Bills total", summary.bills_total, symbol, true);
        ui.add_space(10.0);
        ui.add(
            Label::new(
                RichText::new(
                    "Marking a bill paid only tracks what's left to go out. It doesn't change your free-to-spend.",
                )
                .font(ui_font(12.0))
                .color(PALETTE.muted),
            )
            .wrap(),
        );
    });
}

fn purchases_card(
    ui: &mut Ui,
    month: &Month,
    summary: &MonthSummary,
    symbol: &str,
    _is_open: bool,
) {
    Card::new().show(ui, |ui| {
        kicker(ui, "RECORDED PURCHASES");
        ui.add_space(10.0);
        if month.purchases.is_empty() {
            empty_panel(
                ui,
                "Nothing recorded yet.",
                "When you buy something, record it here to keep the free number honest.",
            );
        } else {
            for (index, purchase) in month.purchases.iter().enumerate() {
                if index > 0 {
                    ui.add_space(6.0);
                }
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new(&purchase.label)
                                .font(semibold(14.5))
                                .color(PALETTE.ink),
                        );
                        ui.label(
                            RichText::new(format_date_fr(purchase.added_on))
                                .font(ui_font(12.5))
                                .color(PALETTE.muted),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format_money(purchase.amount_cents, symbol))
                                .font(semibold(15.5))
                                .color(PALETTE.ink),
                        );
                    });
                });
            }
            ui.add_space(12.0);
            hairline(ui);
            ui.add_space(10.0);
            total_row(ui, "Recorded total", summary.purchases_total, symbol, true);
        }
    });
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
                .color(PALETTE.hero_muted),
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
                    .color(PALETTE.on_hero_danger),
            );
        });
}

fn hero_card(
    ui: &mut Ui,
    month: &Month,
    summary: &MonthSummary,
    symbol: &str,
    _is_open: bool,
    _today: NaiveDate,
) {
    Card::new()
        .fill(PALETTE.hero_bg)
        .stroke(Stroke::new(1.0, PALETTE.hero_bg))
        .radius(20)
        .padding(28)
        .show(ui, |ui| {
            kicker_dark(ui, "FREE TO SPEND THIS MONTH");
            ui.add_space(10.0);
            let has_income = summary.income_total > 0;
            let negative = has_income && summary.free_remaining < 0;
            ui.label(
                RichText::new(format_money(summary.free_remaining, symbol))
                    .font(display(60.0))
                    .color(if negative {
                        PALETTE.on_hero_danger
                    } else {
                        PALETTE.hero_ink
                    }),
            );

            if !has_income {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Enter your income below to see what's free to spend.")
                        .font(ui_font(14.0))
                        .color(PALETTE.hero_muted),
                );
                ui.add_space(18.0);
                split_bar(ui, &[], 0);
            } else {
                let mut caption = format!(
                    "after {} in bills and {} set aside",
                    format_money(summary.bills_total, symbol),
                    format_money(summary.savings_cents, symbol)
                );
                if summary.purchases_total > 0 {
                    caption.push_str(&format!(
                        ", and {} in recorded purchases",
                        format_money(summary.purchases_total, symbol)
                    ));
                }
                ui.label(
                    RichText::new(caption)
                        .font(ui_font(14.0))
                        .color(PALETTE.hero_muted),
                );
                if negative {
                    ui.add_space(8.0);
                    hero_over_pill(
                        ui,
                        &format!(
                            "Over by {}",
                            format_money(summary.free_remaining.saturating_abs(), symbol)
                        ),
                    );
                }

                ui.add_space(18.0);
                let purchases_color = Color32::from_rgba_unmultiplied(0xF0, 0xC3, 0x6A, 190);
                let mut segments: Vec<(Color32, i64)> = vec![
                    (PALETTE.hero_clay, summary.bills_total),
                    (PALETTE.hero_sage, summary.savings_cents),
                ];
                if summary.purchases_total > 0 {
                    segments.push((purchases_color, summary.purchases_total));
                }
                if summary.free_remaining > 0 {
                    segments.push((PALETTE.hero_gold, summary.free_remaining));
                }
                split_bar(ui, &segments, summary.bar_denominator);

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(14.0, 6.0);
                    legend_item(
                        ui,
                        PALETTE.hero_clay,
                        &format!("Bills {}", pct_text(summary.bills_share)),
                    );
                    legend_item(
                        ui,
                        PALETTE.hero_sage,
                        &format!("Savings {}", pct_text(summary.savings_share)),
                    );
                    if summary.purchases_total > 0 {
                        legend_item(
                            ui,
                            purchases_color,
                            &format!("Purchases {}", pct_text(summary.purchases_share)),
                        );
                    }
                    if summary.free_remaining >= 0 {
                        legend_item(
                            ui,
                            PALETTE.hero_gold,
                            &format!("Free {}", pct_text(summary.free_share)),
                        );
                    }
                });

                if let Some(guide) = &summary.guide {
                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        match &guide.bills {
                            TargetState::Within => {
                                pill(
                                    ui,
                                    &format!("Bills within {}% target", month.bills_target_pct),
                                    PillKind::HeroGood,
                                )
                                .on_hover_text(GUIDE_TOOLTIP);
                            }
                            TargetState::Over { points } => {
                                pill(
                                    ui,
                                    &format!(
                                        "Bills {points} pts over {}% target",
                                        month.bills_target_pct
                                    ),
                                    PillKind::HeroBad,
                                )
                                .on_hover_text(GUIDE_TOOLTIP);
                            }
                            _ => {}
                        }
                        match &guide.savings {
                            TargetState::OnTarget => {
                                pill(
                                    ui,
                                    &format!("Savings on {}% target", month.savings_target_pct),
                                    PillKind::HeroGood,
                                )
                                .on_hover_text(GUIDE_TOOLTIP);
                            }
                            TargetState::Below { points } => {
                                pill(
                                    ui,
                                    &format!(
                                        "Savings {points} pts below {}% target",
                                        month.savings_target_pct
                                    ),
                                    PillKind::HeroBad,
                                )
                                .on_hover_text(GUIDE_TOOLTIP);
                            }
                            _ => {}
                        }
                    });
                }
            }

            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("Set aside {}% of income", month.savings_rate_pct))
                    .font(medium(13.0))
                    .color(PALETTE.hero_muted),
            );
        });
}
