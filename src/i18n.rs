//! Tiny localisation layer: a language enum, keyed lookup, templates, month
//! names and common-label suggestions.

use crate::lifecycle::parse_month_key;
use eframe::egui::{Context, Id};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    English,
    French,
    Spanish,
    German,
    Chinese,
    Japanese,
    Korean,
    Arabic,
    Hindi,
    Indonesian,
    Russian,
    Portuguese,
}

pub const ALL_LANGS: [Lang; 12] = [
    Lang::English,
    Lang::French,
    Lang::Spanish,
    Lang::German,
    Lang::Chinese,
    Lang::Japanese,
    Lang::Korean,
    Lang::Arabic,
    Lang::Hindi,
    Lang::Indonesian,
    Lang::Russian,
    Lang::Portuguese,
];

pub const MONTH_KEYS: [&str; 12] = [
    "month.jan",
    "month.feb",
    "month.mar",
    "month.apr",
    "month.may",
    "month.jun",
    "month.jul",
    "month.aug",
    "month.sep",
    "month.oct",
    "month.nov",
    "month.dec",
];

pub const KEYS: &[&str] = &[
    "app.settings",
    "month.jan",
    "month.feb",
    "month.mar",
    "month.apr",
    "month.may",
    "month.jun",
    "month.jul",
    "month.aug",
    "month.sep",
    "month.oct",
    "month.nov",
    "month.dec",
    "month.closed",
    "month.start_next",
    "month.start_next_tooltip",
    "start_next.title",
    "start_next.body",
    "start_next.confirm",
    "banner.started",
    "web.mark_paid",
    "web.mark_unpaid",
    "web.back",
    "tooltip.prev_month",
    "tooltip.next_month",
    "money.title",
    "money.add",
    "money.total",
    "income.label",
    "income.other",
    "income.remove",
    "money.quick",
    "bills.title",
    "bills.add",
    "bills.empty_title",
    "bills.empty_body",
    "bills.left_to_pay",
    "bills.total",
    "bills.paid_helper",
    "bills.share",
    "bills.due",
    "bills.paid",
    "bills.paid_on",
    "bills.no_due",
    "bills.monthly",
    "bills.oneoff",
    "tooltip.edit_bill",
    "tooltip.delete_bill",
    "purchases.title",
    "purchases.empty_title",
    "purchases.empty_body",
    "purchases.total",
    "tooltip.remove_purchase",
    "hero.kicker",
    "hero.empty_caption",
    "hero.caption",
    "hero.caption_purchases",
    "hero.over",
    "legend.bills",
    "legend.savings",
    "legend.purchases",
    "legend.free",
    "guide.bills_within",
    "guide.bills_over",
    "guide.savings_on",
    "guide.savings_below",
    "guide.tooltip",
    "hero.set_aside",
    "hero.of_income",
    "hero.set_aside_readonly",
    "tooltip.decrease_rate",
    "tooltip.increase_rate",
    "closed.notice",
    "closed.back",
    "check.kicker",
    "check.subtitle",
    "check.what",
    "check.hint",
    "check.amount",
    "check.neutral_headline",
    "check.neutral_prompt",
    "check.needs_income_headline",
    "check.needs_income_body",
    "check.yes_headline",
    "check.yes_body",
    "check.no_headline",
    "check.no_body",
    "check.over_headline",
    "check.over_body",
    "check.record",
    "purchase.default",
    "settings.title",
    "settings.currency",
    "settings.currency_help",
    "settings.currency_error",
    "settings.language",
    "settings.language_help",
    "settings.appearance",
    "settings.appearance_help",
    "theme.light",
    "theme.dark",
    "theme.auto",
    "settings.bills_target",
    "settings.savings_target",
    "settings.targets_help",
    "settings.guide_help",
    "settings.targets_error",
    "settings.data_at",
    "common.cancel",
    "common.save",
    "common.delete",
    "common.amount",
    "bill.add_title",
    "bill.edit_title",
    "bill.name",
    "bill.name_hint",
    "bill.due",
    "bill.due_hint",
    "bill.repeats",
    "bill.repeats_help",
    "bill.oneoff_help",
    "bill.name_error",
    "bill.due_error",
    "bill.common_bills",
    "delete.title",
    "delete.repeat_body",
    "delete.oneoff_body",
    "banner.rollover",
    "banner.recovered",
    "banner.save_error",
    "err.amount_empty",
    "err.amount_zero",
    "err.amount_decimals",
    "err.amount_large",
    "err.amount_invalid",
    "err.percent_invalid",
    "err.income_label",
];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::English => "en",
            Lang::French => "fr",
            Lang::Spanish => "es",
            Lang::German => "de",
            Lang::Chinese => "zh",
            Lang::Japanese => "ja",
            Lang::Korean => "ko",
            Lang::Arabic => "ar",
            Lang::Hindi => "hi",
            Lang::Indonesian => "id",
            Lang::Russian => "ru",
            Lang::Portuguese => "pt",
        }
    }

    /// Endonym shown in the Settings language picker.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::French => "Français",
            Lang::Spanish => "Español",
            Lang::German => "Deutsch",
            Lang::Chinese => "简体中文",
            Lang::Japanese => "日本語",
            Lang::Korean => "한국어",
            Lang::Arabic => "العربية",
            Lang::Hindi => "हिन्दी",
            Lang::Indonesian => "Bahasa Indonesia",
            Lang::Russian => "Русский",
            Lang::Portuguese => "Português",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        ALL_LANGS.into_iter().find(|lang| lang.code() == code)
    }
}

fn lang_slot() -> Id {
    Id::unique("budgeter_language")
}

/// Store the language used by widgets for the current frame.
pub fn set_lang(ctx: &Context, lang: Lang) {
    ctx.memory_mut(|m| m.data.insert_temp(lang_slot(), lang));
}

/// Language for the current UI frame (falls back to English in headless tests).
pub fn current(ctx: &Context) -> Lang {
    ctx.memory(|m| m.data.get_temp::<Lang>(lang_slot()).unwrap_or_default())
}

/// Raw lookup without fallback.
pub fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    crate::i18n_data::lookup(lang, key)
}

/// Translate a key. Falls back to English, then to the key itself, so a
/// missing translation can never blank out the interface.
pub fn t(lang: Lang, key: &'static str) -> &'static str {
    lookup(lang, key)
        .or_else(|| lookup(Lang::English, key))
        .unwrap_or(key)
}

/// Translate a template containing `{placeholders}` and fill them in.
pub fn tf(lang: Lang, key: &'static str, args: &[(&str, &str)]) -> String {
    let mut out = t(lang, key).to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Localised month name (1–12); English fallback for invalid months.
pub fn month_name(lang: Lang, month: u8) -> &'static str {
    let index = usize::from(month.saturating_sub(1));
    match MONTH_KEYS.get(index) {
        Some(key) => t(lang, key),
        None => "",
    }
}

/// `"December 2026"` / `"décembre 2026"`; invalid keys are returned unchanged.
pub fn month_label(lang: Lang, key: &str) -> String {
    match parse_month_key(key) {
        Some((year, month)) => format!("{} {year}", month_name(lang, month)),
        None => key.to_string(),
    }
}

/// Fixed set of common income labels for the chosen language.
pub fn income_suggestions(lang: Lang) -> &'static [&'static str] {
    crate::i18n_data::income_suggestions(lang)
}

/// Fixed set of common bill labels for the chosen language.
pub fn bill_suggestions(lang: Lang) -> &'static [&'static str] {
    crate::i18n_data::bill_suggestions(lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            rest = &rest[start + 1..];
            if let Some(end) = rest.find('}') {
                found.push(rest[..end].to_string());
                rest = &rest[end + 1..];
            } else {
                break;
            }
        }
        found.sort();
        found
    }

    #[test]
    fn every_language_has_every_key() {
        for lang in ALL_LANGS {
            for key in KEYS {
                let value = lookup(lang, key)
                    .unwrap_or_else(|| panic!("missing translation: {lang:?} / {key}"));
                assert!(
                    !value.trim().is_empty(),
                    "empty translation: {lang:?} / {key}"
                );
            }
        }
    }

    #[test]
    fn placeholders_match_english() {
        for lang in ALL_LANGS {
            for key in KEYS {
                assert_eq!(
                    placeholders(t(lang, key)),
                    placeholders(t(Lang::English, key)),
                    "placeholder mismatch for {lang:?} / {key}: {:?}",
                    t(lang, key)
                );
            }
        }
    }

    #[test]
    fn templates_fill_their_arguments() {
        let filled = tf(
            Lang::English,
            "hero.caption",
            &[("bills", "815,00 €"), ("savings", "398,00 €")],
        );
        assert_eq!(filled, "after 815,00 € in bills and 398,00 € set aside");
        for lang in ALL_LANGS {
            let text = tf(lang, "hero.caption", &[("bills", "X"), ("savings", "Y")]);
            assert!(!text.contains('{'), "{lang:?}: {text}");
            assert!(text.contains('X') && text.contains('Y'), "{lang:?}: {text}");
        }
    }

    #[test]
    fn month_names_are_localised() {
        assert_eq!(month_label(Lang::English, "2026-12"), "December 2026");
        for lang in ALL_LANGS {
            let label = month_label(lang, "2026-12");
            assert!(label.contains("2026"), "{lang:?}: {label}");
            assert!(!label.is_empty());
        }
        assert_eq!(month_label(Lang::English, "nope"), "nope");
    }

    #[test]
    fn language_codes_round_trip() {
        for lang in ALL_LANGS {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
            assert!(!lang.native_name().is_empty());
        }
        assert_eq!(Lang::from_code("xx"), None);
    }

    #[test]
    fn suggestion_sets_have_the_expected_shape() {
        for lang in ALL_LANGS {
            let income = income_suggestions(lang);
            let bills = bill_suggestions(lang);
            assert_eq!(income.len(), 6, "{lang:?}");
            assert_eq!(bills.len(), 12, "{lang:?}");
            assert!(income.iter().all(|label| !label.trim().is_empty()));
            assert!(bills.iter().all(|label| !label.trim().is_empty()));
            let mut unique_bills = bills.to_vec();
            unique_bills.sort_unstable();
            unique_bills.dedup();
            assert_eq!(
                unique_bills.len(),
                bills.len(),
                "duplicate bill suggestion in {lang:?}"
            );
        }
    }
}
