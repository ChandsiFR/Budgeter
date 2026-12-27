//! Settings dialog: language, currency symbol and guide targets.

use crate::app::BudgetUi;
use crate::i18n::{self, ALL_LANGS, Lang};
use crate::model::ModelError;
use crate::theme::{ThemePref, display, medium, palette, ui_font};
use crate::widgets::{
    ButtonKind, button, chip, field_has_error, modal_shell, percent_field, text_field,
};
use chrono::NaiveDate;
use eframe::egui::{
    self, Align, Context, CornerRadius, FontId, Frame, Id, Key, Label, Layout, Margin, RichText, Ui,
};

pub fn currency_field_id() -> Id {
    Id::unique("settings_currency")
}

pub fn bills_target_field_id() -> Id {
    Id::unique("settings_bills_target")
}

pub fn savings_target_field_id() -> Id {
    Id::unique("settings_savings_target")
}

const CURRENCY_ERROR: &str = "settings.currency_error";
const TARGETS_ERROR: &str = "settings.targets_error";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsDraft {
    pub language: Lang,
    pub theme: ThemePref,
    pub currency_symbol: String,
    pub bills_target_pct: u8,
    pub savings_target_pct: u8,
    pub currency_error: Option<&'static str>,
    pub targets_error: Option<&'static str>,
}

impl SettingsDraft {
    /// Open the dialog with the current language, currency and open-month targets.
    pub fn from_ui(state: &BudgetUi) -> Self {
        let open = state.data.open_month();
        Self {
            language: state.data.settings.language,
            theme: state.data.settings.theme,
            currency_symbol: state.data.settings.currency_symbol.clone(),
            bills_target_pct: open.bills_target_pct,
            savings_target_pct: open.savings_target_pct,
            currency_error: None,
            targets_error: None,
        }
    }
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

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(medium(13.0)).color(palette().ink));
    ui.add_space(4.0);
}

/// Render the Settings dialog when `state.settings_dialog` is open.
pub fn show(ctx: &Context, state: &mut BudgetUi, _today: NaiveDate) {
    let Some(mut draft) = state.settings_dialog.take() else {
        return;
    };
    let lang = state.data.settings.language;

    let data_path = state.storage_path.display().to_string();
    let mut save_clicked = false;
    let mut cancel_clicked = false;

    let shell = modal_shell(ctx, Id::unique("settings_modal"), 500.0, |ui| {
        ui.label(
            RichText::new(i18n::t(lang, "settings.title"))
                .font(display(28.0))
                .color(palette().ink),
        );
        ui.add_space(16.0);

        field_label(ui, i18n::t(lang, "settings.language"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for choice in ALL_LANGS {
                if chip(ui, choice.native_name(), draft.language == choice).clicked() {
                    draft.language = choice;
                }
            }
        });
        ui.add_space(6.0);
        helper(ui, i18n::t(lang, "settings.language_help"));
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "settings.appearance"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for pref in ThemePref::ALL {
                if chip(ui, i18n::t(lang, pref.key()), draft.theme == pref).clicked() {
                    draft.theme = pref;
                }
            }
        });
        ui.add_space(6.0);
        helper(ui, i18n::t(lang, "settings.appearance_help"));
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "settings.currency"));
        text_field(
            ui,
            currency_field_id(),
            &mut draft.currency_symbol,
            "€",
            false,
        );
        ui.add_space(4.0);
        helper(ui, i18n::t(lang, "settings.currency_help"));
        let currency_clean = draft.currency_symbol.trim().to_string();
        let currency_len = currency_clean.chars().count();
        let currency_valid = (1..=3).contains(&currency_len);
        draft.currency_error = if currency_valid {
            None
        } else {
            Some(CURRENCY_ERROR)
        };
        if let Some(error) = draft.currency_error {
            error_line(ui, i18n::t(lang, error));
        }
        ui.add_space(14.0);

        let half = ((ui.available_width() - 16.0) / 2.0).max(120.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.allocate_ui_with_layout(egui::vec2(half, 0.0), Layout::top_down(Align::Min), |ui| {
                field_label(ui, i18n::t(lang, "settings.bills_target"));
                percent_field(
                    ui,
                    bills_target_field_id(),
                    &mut draft.bills_target_pct,
                    half,
                    false,
                );
            });
            ui.allocate_ui_with_layout(egui::vec2(half, 0.0), Layout::top_down(Align::Min), |ui| {
                field_label(ui, i18n::t(lang, "settings.savings_target"));
                percent_field(
                    ui,
                    savings_target_field_id(),
                    &mut draft.savings_target_pct,
                    half,
                    false,
                );
            });
        });
        ui.add_space(8.0);
        helper(ui, i18n::t(lang, "settings.targets_help"));
        ui.add_space(4.0);
        helper(ui, i18n::t(lang, "settings.guide_help"));

        let percent_fields_valid = !field_has_error(ctx, bills_target_field_id())
            && !field_has_error(ctx, savings_target_field_id());
        let targets_sum_valid =
            u16::from(draft.bills_target_pct) + u16::from(draft.savings_target_pct) <= 100;
        draft.targets_error = if targets_sum_valid {
            None
        } else {
            Some(TARGETS_ERROR)
        };
        if let Some(error) = draft.targets_error {
            error_line(ui, i18n::t(lang, error));
        }
        ui.add_space(14.0);

        field_label(ui, i18n::t(lang, "settings.data_at"));
        Frame::new()
            .fill(palette().well)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                let available = ui.available_width();
                if available.is_finite() && available > 0.0 {
                    ui.set_min_width(available);
                }
                ui.add(
                    Label::new(
                        RichText::new(&data_path)
                            .font(FontId::monospace(12.5))
                            .color(palette().ink),
                    )
                    .wrap(),
                );
            });

        ui.add_space(20.0);
        let form_valid = currency_valid && targets_sum_valid && percent_fields_valid;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(
                ui,
                i18n::t(lang, "common.save"),
                ButtonKind::Primary,
                form_valid,
            )
            .clicked()
            {
                save_clicked = true;
            }
            if button(ui, i18n::t(lang, "common.cancel"), ButtonKind::Ghost, true).clicked() {
                cancel_clicked = true;
            }
        });
    });

    if shell.dismissed || cancel_clicked {
        state.settings_dialog = None;
        return;
    }

    let enter_pressed = ctx.input(|input| input.key_pressed(Key::Enter));
    let currency_valid = (1..=3).contains(&draft.currency_symbol.trim().chars().count());
    let percent_fields_valid = !field_has_error(ctx, bills_target_field_id())
        && !field_has_error(ctx, savings_target_field_id());
    let form_valid = currency_valid
        && percent_fields_valid
        && draft.currency_error.is_none()
        && draft.targets_error.is_none();

    if (save_clicked || enter_pressed) && form_valid {
        match state.data.update_settings(
            draft.currency_symbol.trim(),
            draft.bills_target_pct,
            draft.savings_target_pct,
        ) {
            Ok(()) => {
                state.data.set_language(draft.language);
                state.data.set_theme(draft.theme);
                state.mark_dirty();
                state.settings_dialog = None;
            }
            Err(ModelError::CurrencyLength) => {
                draft.currency_error = Some(CURRENCY_ERROR);
                state.settings_dialog = Some(draft);
            }
            Err(ModelError::TargetsSum) | Err(ModelError::PercentRange) => {
                draft.targets_error = Some(TARGETS_ERROR);
                state.settings_dialog = Some(draft);
            }
            Err(_) => {
                state.settings_dialog = Some(draft);
            }
        }
    } else {
        state.settings_dialog = Some(draft);
    }
}
