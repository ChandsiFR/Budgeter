//! "Can I pay this?" check and recorded purchases.

use crate::app::BudgetUi;
use crate::budget::{
    Affordability, MonthSummary, check_purchase, record_purchase_available, summarize,
};
use crate::format::{format_date_fr, format_money};
use crate::i18n::{self, Lang};
use crate::icons::Icon;
use crate::model::Cents;
use crate::theme::{medium, palette, semibold, ui_font};
use crate::widgets::{
    ButtonKind, Card, button, field_has_error, icon_button, money_field, reset_field, text_field,
};
use chrono::NaiveDate;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Id, Label, Layout, Margin, RichText, Ui,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    Neutral,
    NeedsIncome,
    Yes {
        remaining_after: Cents,
    },
    No {
        free_remaining: Cents,
        shortfall: Cents,
        already_over: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictTone {
    Info,
    Yes,
    No,
}

pub fn amount_field_id() -> Id {
    Id::unique(("check", "amount"))
}

pub fn label_field_id() -> Id {
    Id::unique(("check", "label"))
}

/// Live verdict for the amount currently in the check field.
pub fn check_outcome(amount_cents: Cents, summary: &MonthSummary) -> CheckOutcome {
    if amount_cents <= 0 {
        return CheckOutcome::Neutral;
    }
    match check_purchase(amount_cents, summary) {
        Affordability::NeedsIncome => CheckOutcome::NeedsIncome,
        Affordability::Yes { remaining_after } => CheckOutcome::Yes { remaining_after },
        Affordability::No {
            free_remaining,
            shortfall,
        } => CheckOutcome::No {
            free_remaining,
            shortfall,
            already_over: free_remaining < 0,
        },
    }
}

/// The Record button is only offered when a Yes/No verdict can exist.
pub fn record_button_visible(amount_cents: Cents, summary: &MonthSummary) -> bool {
    record_purchase_available(summary.income_total, amount_cents)
}

/// Trimmed label, defaulting to the localised "Purchase" and capped at 40
/// characters.
pub fn purchase_label(raw: &str, lang: Lang) -> String {
    let trimmed = raw.trim();
    let text = if trimmed.is_empty() {
        i18n::t(lang, "purchase.default")
    } else {
        trimmed
    };
    text.chars().take(40).collect()
}

/// Headline, body and tone for a verdict. `None` means the neutral prompt.
pub fn verdict_copy(
    outcome: &CheckOutcome,
    amount_cents: Cents,
    lang: Lang,
    symbol: &str,
) -> Option<(VerdictTone, &'static str, String)> {
    let amount = format_money(amount_cents, symbol);
    match outcome {
        CheckOutcome::Neutral => None,
        CheckOutcome::NeedsIncome => Some((
            VerdictTone::Info,
            i18n::t(lang, "check.needs_income_headline"),
            i18n::t(lang, "check.needs_income_body").to_string(),
        )),
        CheckOutcome::Yes { remaining_after } => Some((
            VerdictTone::Yes,
            i18n::t(lang, "check.yes_headline"),
            i18n::tf(
                lang,
                "check.yes_body",
                &[
                    ("amount", &amount),
                    ("remaining", &format_money(*remaining_after, symbol)),
                ],
            ),
        )),
        CheckOutcome::No {
            free_remaining,
            shortfall,
            already_over: false,
        } => Some((
            VerdictTone::No,
            i18n::t(lang, "check.no_headline"),
            i18n::tf(
                lang,
                "check.no_body",
                &[
                    ("shortfall", &format_money(*shortfall, symbol)),
                    ("free", &format_money(*free_remaining, symbol)),
                    ("amount", &amount),
                ],
            ),
        )),
        CheckOutcome::No {
            free_remaining,
            shortfall,
            already_over: true,
        } => Some((
            VerdictTone::No,
            i18n::t(lang, "check.over_headline"),
            i18n::tf(
                lang,
                "check.over_body",
                &[
                    ("over", &format_money(-*free_remaining, symbol)),
                    ("shortfall", &format_money(*shortfall, symbol)),
                ],
            ),
        )),
    }
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(medium(13.0)).color(palette().ink));
    ui.add_space(4.0);
}

fn verdict_panel(ui: &mut Ui, bg: Color32, fg: Color32, headline: &str, body: &str) {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16))
        .show(ui, |ui| {
            let available = ui.available_width();
            if available.is_finite() && available > 0.0 {
                ui.set_min_width(available);
            }
            ui.label(RichText::new(headline).font(semibold(17.0)).color(fg));
            ui.add_space(4.0);
            ui.add(Label::new(RichText::new(body).font(ui_font(14.0)).color(fg)).wrap());
        });
}

/// "Can I pay this?" card (open month only).
pub fn show_check(ui: &mut Ui, state: &mut BudgetUi, today: NaiveDate) {
    let lang = state.data.settings.language;
    let symbol = state.data.settings.currency_symbol.clone();
    let summary = summarize(state.data.open_month());
    let amount_id = amount_field_id();
    let label_id = label_field_id();

    Card::new().show(ui, |ui| {
        ui.label(
            RichText::new(i18n::t(lang, "check.kicker"))
                .font(semibold(11.5))
                .color(palette().muted),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(i18n::t(lang, "check.subtitle"))
                .font(ui_font(13.0))
                .color(palette().muted),
        );
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "check.what"));
        let _ = text_field(
            ui,
            label_id,
            &mut state.check_label,
            i18n::t(lang, "check.hint"),
            false,
        );
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "common.amount"));
        let _ = money_field(
            ui,
            amount_id,
            &mut state.check_amount_cents,
            &symbol,
            true,
            180.0,
            false,
        );
        ui.add_space(12.0);

        let invalid_draft = field_has_error(ui.ctx(), amount_id);
        let outcome = if invalid_draft {
            CheckOutcome::Neutral
        } else {
            check_outcome(state.check_amount_cents, &summary)
        };

        match verdict_copy(&outcome, state.check_amount_cents, lang, &symbol) {
            None => {
                verdict_panel(
                    ui,
                    palette().well,
                    palette().muted,
                    i18n::t(lang, "check.neutral_headline"),
                    i18n::t(lang, "check.neutral_prompt"),
                );
            }
            Some((tone, headline, body)) => {
                let (bg, fg) = match tone {
                    VerdictTone::Info => (palette().well, palette().ink),
                    VerdictTone::Yes => (palette().success_bg, palette().success_ink),
                    VerdictTone::No => (palette().danger_bg, palette().danger_ink),
                };
                verdict_panel(ui, bg, fg, headline, &body);
            }
        }

        let mut record_error: Option<String> = None;
        if !invalid_draft && record_button_visible(state.check_amount_cents, &summary) {
            ui.add_space(12.0);
            let kind = match outcome {
                CheckOutcome::No { .. } => ButtonKind::Secondary,
                _ => ButtonKind::Primary,
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, i18n::t(lang, "check.record"), kind, true).clicked() {
                    let label = purchase_label(&state.check_label, lang);
                    let id = state.data.alloc_id();
                    match state.data.open_month_mut().add_purchase(
                        id,
                        &label,
                        state.check_amount_cents,
                        today,
                    ) {
                        Ok(()) => {
                            state.check_label.clear();
                            state.check_amount_cents = 0;
                            reset_field(ui.ctx(), amount_id);
                            state.mark_dirty();
                        }
                        Err(error) => record_error = Some(error.to_string()),
                    }
                }
            });
        }
        if let Some(error) = &record_error {
            ui.add_space(6.0);
            ui.add(
                Label::new(
                    RichText::new(error)
                        .font(ui_font(13.0))
                        .color(palette().danger_ink),
                )
                .wrap(),
            );
        }
    });
}

fn total_row(ui: &mut Ui, label: &str, cents: Cents, symbol: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).font(medium(13.5)).color(palette().ink));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format_money(cents, symbol))
                    .font(semibold(15.5))
                    .color(palette().ink),
            );
        });
    });
}

/// Recorded purchases card; remove buttons appear only in the open month.
pub fn show_purchases(
    ui: &mut Ui,
    state: &mut BudgetUi,
    idx: usize,
    summary: &MonthSummary,
    symbol: &str,
    is_open: bool,
) {
    let lang = state.data.settings.language;
    let purchases = state.data.months[idx].purchases.clone();
    let mut remove_id: Option<u64> = None;

    Card::new().show(ui, |ui| {
        ui.label(
            RichText::new(i18n::t(lang, "purchases.title"))
                .font(semibold(11.5))
                .color(palette().muted),
        );
        ui.add_space(10.0);
        if purchases.is_empty() {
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
                        RichText::new(i18n::t(lang, "purchases.empty_title"))
                            .font(medium(14.0))
                            .color(palette().ink),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        Label::new(
                            RichText::new(i18n::t(lang, "purchases.empty_body"))
                                .font(ui_font(13.0))
                                .color(palette().muted),
                        )
                        .wrap(),
                    );
                });
        } else {
            for (index, purchase) in purchases.iter().enumerate() {
                if index > 0 {
                    ui.add_space(6.0);
                }
                let amount_text = format_money(purchase.amount_cents, symbol);
                let amount_width = ui
                    .painter()
                    .layout_no_wrap(amount_text.clone(), semibold(15.5), palette().ink)
                    .size()
                    .x;
                let remove_width = if is_open { 34.0 + 8.0 } else { 0.0 };
                let label_width =
                    (ui.available_width() - amount_width - remove_width - 14.0).max(80.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.allocate_ui_with_layout(
                        egui::vec2(label_width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let label = Label::new(
                                RichText::new(&purchase.label)
                                    .font(semibold(14.5))
                                    .color(palette().ink),
                            )
                            .truncate();
                            ui.add(label).on_hover_text(&purchase.label);
                            ui.label(
                                RichText::new(format_date_fr(purchase.added_on))
                                    .font(ui_font(12.5))
                                    .color(palette().muted),
                            );
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_open {
                            if icon_button(
                                ui,
                                Icon::Close,
                                i18n::t(lang, "tooltip.remove_purchase"),
                                true,
                                false,
                            )
                            .clicked()
                            {
                                remove_id = Some(purchase.id);
                            }
                            ui.add_space(2.0);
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
            }
            ui.add_space(12.0);
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(0), palette().line);
            ui.add_space(10.0);
            total_row(
                ui,
                i18n::t(lang, "purchases.total"),
                summary.purchases_total,
                symbol,
            );
        }
    });

    if let Some(id) = remove_id
        && state.data.months[idx].remove_purchase(id).is_ok()
    {
        state.mark_dirty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::summarize;
    use crate::model::Month;
    use chrono::NaiveDate;

    fn month_with(
        income: &[i64],
        bills: &[(&str, i64)],
        savings_rate: u8,
        bills_target: u8,
        savings_target: u8,
    ) -> Month {
        let mut month = Month {
            key: "2026-12".to_string(),
            income: Vec::new(),
            bills: Vec::new(),
            purchases: Vec::new(),
            savings_rate_pct: savings_rate,
            bills_target_pct: bills_target,
            savings_target_pct: savings_target,
        };
        for (i, cents) in income.iter().enumerate() {
            let id = 1 + i as u64;
            month.add_income(id, &format!("Income {}", i + 1)).unwrap();
            month.set_income_amount(id, *cents).unwrap();
        }
        for (i, (name, cents)) in bills.iter().enumerate() {
            let id = 1000 + i as u64;
            month.add_bill(id, name, *cents, Some(1), true).unwrap();
        }
        month
    }

    fn push_purchase(month: &mut Month, label: &str, cents: Cents) {
        let id = 5000 + month.purchases.len() as u64;
        let date = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        month.add_purchase(id, label, cents, date).unwrap();
    }

    fn worked_summary() -> MonthSummary {
        summarize(&month_with(
            &[185000, 14000],
            &[
                ("Rent", 65000),
                ("Electricity", 7000),
                ("Internet", 3500),
                ("Phone", 1500),
                ("Insurance", 4500),
            ],
            20,
            50,
            20,
        ))
    }

    #[test]
    fn neutral_and_info() {
        let worked = worked_summary();
        assert_eq!(check_outcome(0, &worked), CheckOutcome::Neutral);
        assert!(!record_button_visible(0, &worked));
        assert_eq!(
            verdict_copy(&CheckOutcome::Neutral, 52000, Lang::English, "€"),
            None
        );

        let no_income = summarize(&month_with(&[0], &[("Rent", 50000)], 20, 50, 20));
        assert_eq!(check_outcome(52000, &no_income), CheckOutcome::NeedsIncome);
        assert!(!record_button_visible(52000, &no_income));
        assert_eq!(
            verdict_copy(&CheckOutcome::NeedsIncome, 52000, Lang::English, "€"),
            Some((
                VerdictTone::Info,
                "Add your income first",
                "Add this month's income first, then I can tell you.".to_string()
            ))
        );
    }

    #[test]
    fn yes_and_no_copy() {
        let worked = worked_summary();
        let yes = check_outcome(52000, &worked);
        assert_eq!(
            yes,
            CheckOutcome::Yes {
                remaining_after: 25700
            }
        );
        assert_eq!(
            verdict_copy(&yes, 52000, Lang::English, "€"),
            Some((
                VerdictTone::Yes,
                "Yes, you can pay this.",
                format!(
                    "After {}, you'd still have {} free this month.",
                    format_money(52000, "€"),
                    format_money(25700, "€")
                )
            ))
        );

        assert_eq!(
            check_outcome(77700, &worked),
            CheckOutcome::Yes { remaining_after: 0 }
        );
        assert_eq!(
            check_outcome(77701, &worked),
            CheckOutcome::No {
                free_remaining: 77700,
                shortfall: 1,
                already_over: false
            }
        );

        let free_400 = summarize(&month_with(&[100000], &[("Rent", 60000)], 0, 50, 20));
        let no = check_outcome(52000, &free_400);
        assert_eq!(
            no,
            CheckOutcome::No {
                free_remaining: 40000,
                shortfall: 12000,
                already_over: false
            }
        );
        assert_eq!(
            verdict_copy(&no, 52000, Lang::English, "€"),
            Some((
                VerdictTone::No,
                "Not this month.",
                format!(
                    "You're {} short. {} is free and this costs {}.",
                    format_money(12000, "€"),
                    format_money(40000, "€"),
                    format_money(52000, "€")
                )
            ))
        );
    }

    #[test]
    fn already_over_copy() {
        let over = summarize(&month_with(&[100000], &[("Rent", 120000)], 0, 50, 20));
        let outcome = check_outcome(5000, &over);
        assert_eq!(
            outcome,
            CheckOutcome::No {
                free_remaining: -20000,
                shortfall: 25000,
                already_over: true
            }
        );
        assert_eq!(
            verdict_copy(&outcome, 5000, Lang::English, "€"),
            Some((
                VerdictTone::No,
                "Not right now.",
                format!(
                    "You're already {} over after bills and savings. This would put you {} short.",
                    format_money(20000, "€"),
                    format_money(25000, "€")
                )
            ))
        );
        assert!(record_button_visible(5000, &over));
    }

    #[test]
    fn exact_remainder_purchase_leaves_zero_free() {
        let mut month = month_with(&[100000], &[("Rent", 50000)], 20, 50, 20);
        let summary = summarize(&month);
        assert_eq!(summary.free_remaining, 30000);
        assert_eq!(
            check_outcome(30000, &summary),
            CheckOutcome::Yes { remaining_after: 0 }
        );

        push_purchase(&mut month, "Dishwasher", 30000);
        let after = summarize(&month);
        assert_eq!(after.free_remaining, 0);
        assert_eq!(
            check_outcome(1, &after),
            CheckOutcome::No {
                free_remaining: 0,
                shortfall: 1,
                already_over: false
            }
        );
    }

    #[test]
    fn purchase_label_rules() {
        assert_eq!(purchase_label("   ", Lang::English), "Purchase");
        assert_eq!(purchase_label(" Dishwasher ", Lang::English), "Dishwasher");
        let fifty = "a".repeat(50);
        assert_eq!(purchase_label(&fifty, Lang::English), "a".repeat(40));
        let unicode = "é".repeat(45);
        assert_eq!(purchase_label(&unicode, Lang::English).chars().count(), 40);
    }

    #[test]
    fn record_button_visibility() {
        let worked = worked_summary();
        assert!(!record_button_visible(0, &worked));
        assert!(record_button_visible(52000, &worked));
        assert!(record_button_visible(90000, &worked));

        let no_income = summarize(&month_with(&[0], &[("Rent", 50000)], 20, 50, 20));
        assert!(!record_button_visible(52000, &no_income));
    }
}
