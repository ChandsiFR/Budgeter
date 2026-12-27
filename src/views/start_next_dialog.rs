//! Confirmation dialog for starting the next calendar month early.

use crate::app::BudgetUi;
use crate::i18n;
use crate::lifecycle::{can_start_next_month, next_month_key};
use crate::theme::{display, palette, ui_font};
use crate::widgets::{ButtonKind, button_with_id, modal_shell};
use chrono::NaiveDate;
use eframe::egui::{Align, Context, Id, Label, Layout, RichText};

pub fn cancel_button_id() -> Id {
    Id::unique("start_next_cancel")
}

pub fn confirm_button_id() -> Id {
    Id::unique("start_next_confirm")
}

/// Render the confirmation when `state.start_next_open` is set.
pub fn show(ctx: &Context, state: &mut BudgetUi, today: NaiveDate) {
    if !state.start_next_open {
        return;
    }
    let lang = state.data.settings.language;
    if !can_start_next_month(&state.data, today) {
        state.start_next_open = false;
        return;
    }
    let current_key = state.data.open_month().key.clone();
    let Some(next_key) = next_month_key(&current_key) else {
        state.start_next_open = false;
        return;
    };
    let current_label = i18n::month_label(lang, &current_key);
    let next_label = i18n::month_label(lang, &next_key);

    let cancel = cancel_button_id();
    let confirm = confirm_button_id();
    if !ctx.memory(|m| m.has_focus(cancel) || m.has_focus(confirm)) {
        ctx.memory_mut(|m| m.request_focus(cancel));
    }

    let title = i18n::tf(lang, "start_next.title", &[("month", &next_label)]);
    let body = i18n::tf(
        lang,
        "start_next.body",
        &[("current", &current_label), ("month", &next_label)],
    );
    let confirm_label = i18n::tf(lang, "start_next.confirm", &[("month", &next_label)]);
    let cancel_label = i18n::t(lang, "common.cancel");

    let mut cancel_clicked = false;
    let mut confirm_clicked = false;
    let shell = modal_shell(ctx, Id::unique("start_next_modal"), 480.0, |ui| {
        ui.label(
            RichText::new(&title)
                .font(display(28.0))
                .color(palette().ink),
        );
        ui.add_space(10.0);
        ui.add(
            Label::new(
                RichText::new(&body)
                    .font(ui_font(14.5))
                    .color(palette().ink),
            )
            .wrap(),
        );
        ui.add_space(20.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button_with_id(ui, confirm, &confirm_label, ButtonKind::Primary, true).clicked() {
                confirm_clicked = true;
            }
            if button_with_id(ui, cancel, cancel_label, ButtonKind::Ghost, true).clicked() {
                cancel_clicked = true;
            }
        });
    });

    if shell.dismissed || cancel_clicked {
        state.start_next_open = false;
        return;
    }
    if confirm_clicked {
        state.start_next_month(today, lang);
        state.start_next_open = false;
    }
}
