//! Add/edit bill dialog and delete confirmation.

use crate::app::BudgetUi;
use crate::i18n::{self, Lang};
use crate::model::{Bill, Cents, Id as RowId, ModelError};
use crate::theme::{display, medium, palette, ui_font};
use crate::widgets::{
    ButtonKind, button, button_with_id, chip, field_has_error, modal_shell, money_field,
    text_field, toggle,
};
use chrono::NaiveDate;
use eframe::egui::{Align, Context, Id, Key, Label, Layout, RichText, Ui, vec2};

pub const DUE_ERROR: &str = "err.bill_due";
const NAME_ERROR: &str = "err.bill_name";
const AMOUNT_ZERO_ERROR: &str = "err.amount_zero";
const AMOUNT_TOO_LARGE_ERROR: &str = "err.amount_large";

pub fn name_field_id() -> Id {
    Id::unique("bill_dialog_name")
}

pub fn amount_field_id() -> Id {
    Id::unique("bill_dialog_amount")
}

pub fn due_field_id() -> Id {
    Id::unique("bill_dialog_due")
}

fn autofocus_key() -> Id {
    Id::unique("bill_dialog_autofocus")
}

/// Ask the next bill-dialog frame to put keyboard focus on the Name field.
pub fn request_name_focus(ctx: &Context) {
    ctx.memory_mut(|m| m.data.insert_temp(autofocus_key(), true));
}

fn delete_cancel_id() -> Id {
    Id::unique("delete_bill_cancel")
}

fn delete_confirm_id() -> Id {
    Id::unique("delete_bill_confirm")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BillDialogMode {
    Add,
    Edit(RowId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillDialog {
    pub mode: BillDialogMode,
    pub name: String,
    pub amount_cents: Cents,
    pub due_day_text: String,
    pub repeats: bool,
    pub name_error: Option<&'static str>,
    pub due_error: Option<&'static str>,
    pub amount_error: Option<&'static str>,
}

impl BillDialog {
    pub fn add() -> Self {
        Self {
            mode: BillDialogMode::Add,
            name: String::new(),
            amount_cents: 0,
            due_day_text: String::new(),
            repeats: true,
            name_error: None,
            due_error: None,
            amount_error: None,
        }
    }

    pub fn edit(bill: &Bill) -> Self {
        Self {
            mode: BillDialogMode::Edit(bill.id),
            name: bill.name.clone(),
            amount_cents: bill.amount_cents,
            due_day_text: bill.due_day.map(|day| day.to_string()).unwrap_or_default(),
            repeats: bill.repeats,
            name_error: None,
            due_error: None,
            amount_error: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteBill {
    pub id: RowId,
    pub name: String,
    pub repeats: bool,
}

/// Blank → `None`; digits 1–31 → `Some(day)`; anything else is an error.
pub fn parse_due_day(text: &str) -> Result<Option<u8>, &'static str> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(DUE_ERROR);
    }
    let value: u32 = trimmed.parse().map_err(|_| DUE_ERROR)?;
    if (1..=31).contains(&value) {
        Ok(Some(value as u8))
    } else {
        Err(DUE_ERROR)
    }
}

fn valid_name(raw: &str) -> bool {
    let trimmed = raw.trim();
    (1..=40).contains(&trimmed.chars().count())
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(medium(13.0)).color(palette().ink));
    ui.add_space(4.0);
}

fn helper(ui: &mut Ui, text: &str) {
    ui.add(
        Label::new(
            RichText::new(text)
                .font(ui_font(13.0))
                .color(palette().muted),
        )
        .wrap(),
    );
}

fn error_line(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.add(
        Label::new(
            RichText::new(text)
                .font(ui_font(13.0))
                .color(palette().danger_ink),
        )
        .wrap(),
    );
}

/// Render whichever bill modal is open (form or delete confirmation).
pub fn show(ctx: &Context, state: &mut BudgetUi, _today: NaiveDate) {
    let lang = state.data.settings.language;
    show_delete_confirm(ctx, state, lang);
    show_bill_form(ctx, state, lang);
}

fn show_delete_confirm(ctx: &Context, state: &mut BudgetUi, lang: Lang) {
    let Some(target) = state.delete_bill.take() else {
        return;
    };
    let cancel_id = delete_cancel_id();
    let confirm_id = delete_confirm_id();
    if !ctx.memory(|m| m.has_focus(cancel_id) || m.has_focus(confirm_id)) {
        ctx.memory_mut(|m| m.request_focus(cancel_id));
    }

    let copy = if target.repeats {
        i18n::tf(lang, "delete.repeat_body", &[("name", &target.name)])
    } else {
        i18n::tf(lang, "delete.oneoff_body", &[("name", &target.name)])
    };

    let mut cancel_clicked = false;
    let mut confirm_clicked = false;
    let shell = modal_shell(ctx, Id::unique("delete_bill_modal"), 420.0, |ui| {
        ui.label(
            RichText::new(i18n::t(lang, "delete.title"))
                .font(display(28.0))
                .color(palette().ink),
        );
        ui.add_space(10.0);
        ui.add(
            Label::new(
                RichText::new(&copy)
                    .font(ui_font(14.5))
                    .color(palette().ink),
            )
            .wrap(),
        );
        ui.add_space(20.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button_with_id(
                ui,
                confirm_id,
                i18n::t(lang, "common.delete"),
                ButtonKind::Danger,
                true,
            )
            .clicked()
            {
                confirm_clicked = true;
            }
            if button_with_id(
                ui,
                cancel_id,
                i18n::t(lang, "common.cancel"),
                ButtonKind::Ghost,
                true,
            )
            .clicked()
            {
                cancel_clicked = true;
            }
        });
    });

    if shell.dismissed || cancel_clicked {
        // Dropping `target` closes the confirmation.
        return;
    }
    if confirm_clicked {
        if state.data.open_month_mut().delete_bill(target.id).is_ok() {
            state.mark_dirty();
        }
        // Bill already gone or deleted: keep it closed either way.
        state.delete_bill = None;
    } else {
        state.delete_bill = Some(target);
    }
}

fn show_bill_form(ctx: &Context, state: &mut BudgetUi, lang: Lang) {
    let Some(mut dialog) = state.bill_dialog.take() else {
        return;
    };
    let symbol = state.data.settings.currency_symbol.clone();
    let amount_id = amount_field_id();
    let due_id = due_field_id();

    let title = match dialog.mode {
        BillDialogMode::Add => i18n::t(lang, "bill.add_title"),
        BillDialogMode::Edit(_) => i18n::t(lang, "bill.edit_title"),
    };
    let save_label = match dialog.mode {
        BillDialogMode::Add => i18n::t(lang, "bill.add_title"),
        BillDialogMode::Edit(_) => i18n::t(lang, "common.save"),
    };

    if ctx.memory(|m| m.data.get_temp::<bool>(autofocus_key()).unwrap_or(false)) {
        ctx.memory_mut(|m| m.request_focus(name_field_id()));
    }

    let mut save_clicked = false;
    let mut cancel_clicked = false;
    let mut name_focused = false;

    let shell = modal_shell(ctx, Id::unique("bill_modal"), 500.0, |ui| {
        ui.label(
            RichText::new(title)
                .font(display(28.0))
                .color(palette().ink),
        );
        ui.add_space(16.0);

        field_label(ui, i18n::t(lang, "bill.name"));
        let name_response = text_field(
            ui,
            name_field_id(),
            &mut dialog.name,
            i18n::t(lang, "bill.name_hint"),
            false,
        );
        if name_response.has_focus() {
            name_focused = true;
        }
        if name_response.changed() && dialog.name_error.is_some() && valid_name(&dialog.name) {
            dialog.name_error = None;
        }
        if let Some(error) = dialog.name_error {
            error_line(ui, i18n::t(lang, error));
        }
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "common.amount"));
        let amount_error_before = field_has_error(ctx, amount_id);
        let amount_response = money_field(
            ui,
            amount_id,
            &mut dialog.amount_cents,
            &symbol,
            false,
            220.0,
            false,
        );
        if amount_response.changed() && dialog.amount_cents > 0 && !field_has_error(ctx, amount_id)
        {
            dialog.amount_error = None;
        }
        if !amount_error_before
            && !field_has_error(ctx, amount_id)
            && let Some(error) = dialog.amount_error
        {
            error_line(ui, i18n::t(lang, error));
        }
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "bill.due"));
        let due_response = text_field(
            ui,
            due_id,
            &mut dialog.due_day_text,
            i18n::t(lang, "bill.due_hint"),
            false,
        );
        if due_response.changed()
            && dialog.due_error.is_some()
            && parse_due_day(&dialog.due_day_text).is_ok()
        {
            dialog.due_error = None;
        }
        if let Some(error) = dialog.due_error {
            error_line(ui, i18n::t(lang, error));
        }
        ui.add_space(14.0);

        let _ = toggle(ui, &mut dialog.repeats, i18n::t(lang, "bill.repeats"));
        ui.add_space(6.0);
        helper(
            ui,
            if dialog.repeats {
                i18n::t(lang, "bill.repeats_help")
            } else {
                i18n::t(lang, "bill.oneoff_help")
            },
        );

        ui.add_space(14.0);
        ui.label(
            RichText::new(i18n::t(lang, "bill.common_bills"))
                .font(ui_font(12.0))
                .color(palette().muted),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for suggestion in i18n::bill_suggestions(lang) {
                if chip(ui, suggestion, false).clicked() {
                    dialog.name = (*suggestion).to_string();
                    dialog.name_error = None;
                    ctx.memory_mut(|m| m.request_focus(amount_id));
                }
            }
        });

        ui.add_space(20.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, save_label, ButtonKind::Primary, true).clicked() {
                save_clicked = true;
            }
            if button(ui, i18n::t(lang, "common.cancel"), ButtonKind::Ghost, true).clicked() {
                cancel_clicked = true;
            }
        });
    });

    if name_focused {
        ctx.memory_mut(|m| m.data.insert_temp(autofocus_key(), false));
    }

    if shell.dismissed || cancel_clicked {
        ctx.memory_mut(|m| m.data.insert_temp(autofocus_key(), false));
        state.bill_dialog = None;
        return;
    }

    let enter_pressed = ctx.input(|input| input.key_pressed(Key::Enter));
    if save_clicked || enter_pressed {
        let amount_draft_error = field_has_error(ctx, amount_id);
        let amount_ok = !amount_draft_error && dialog.amount_cents > 0;

        let name_trim = dialog.name.trim().to_string();
        let name_ok = (1..=40).contains(&name_trim.chars().count());
        dialog.name_error = if name_ok { None } else { Some(NAME_ERROR) };

        let due_result = parse_due_day(&dialog.due_day_text);
        dialog.due_error = due_result.as_ref().err().copied();

        if amount_ok || amount_draft_error {
            dialog.amount_error = None;
        } else {
            dialog.amount_error = Some(AMOUNT_ZERO_ERROR);
        }

        if amount_ok && name_ok && dialog.due_error.is_none() {
            let due_day = due_result.ok().flatten();
            let repeats = dialog.repeats;
            let result = match dialog.mode {
                BillDialogMode::Add => {
                    let id = state.data.alloc_id();
                    state.data.open_month_mut().add_bill(
                        id,
                        &name_trim,
                        dialog.amount_cents,
                        due_day,
                        repeats,
                    )
                }
                BillDialogMode::Edit(id) => state.data.open_month_mut().update_bill(
                    id,
                    &name_trim,
                    dialog.amount_cents,
                    due_day,
                    repeats,
                ),
            };
            match result {
                Ok(()) => {
                    ctx.memory_mut(|m| m.data.insert_temp(autofocus_key(), false));
                    state.mark_dirty();
                    state.bill_dialog = None;
                    return;
                }
                Err(ModelError::NameLength) => dialog.name_error = Some(NAME_ERROR),
                Err(ModelError::AmountZero | ModelError::AmountNegative) => {
                    dialog.amount_error = Some(AMOUNT_ZERO_ERROR);
                }
                Err(ModelError::AmountTooLarge) => {
                    dialog.amount_error = Some(AMOUNT_TOO_LARGE_ERROR);
                }
                Err(ModelError::DueDayRange) => dialog.due_error = Some(DUE_ERROR),
                Err(ModelError::NotFound) => {
                    state.bill_dialog = None;
                    return;
                }
                Err(_) => {
                    state.bill_dialog = None;
                    return;
                }
            }
        }

        // First invalid field keeps focus.
        if dialog.name_error.is_some() {
            ctx.memory_mut(|m| m.request_focus(name_field_id()));
        } else if !amount_ok && !amount_draft_error {
            ctx.memory_mut(|m| m.request_focus(amount_id));
        } else if dialog.due_error.is_some() {
            ctx.memory_mut(|m| m.request_focus(due_id));
        }
        state.bill_dialog = Some(dialog);
    } else {
        state.bill_dialog = Some(dialog);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_due_day_accepts_blank_or_one_to_thirty_one() {
        assert_eq!(parse_due_day(""), Ok(None));
        assert_eq!(parse_due_day("   "), Ok(None));
        assert_eq!(parse_due_day("5"), Ok(Some(5)));
        assert_eq!(parse_due_day(" 31 "), Ok(Some(31)));
        assert_eq!(parse_due_day("1"), Ok(Some(1)));
    }

    #[test]
    fn parse_due_day_rejects_everything_else() {
        for bad in ["0", "32", "-1", "5.5", "abc", "999", "1 2", "+5"] {
            assert_eq!(parse_due_day(bad), Err(DUE_ERROR), "input: {bad:?}");
        }
    }
}
