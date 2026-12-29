//! Form parsing and domain actions for the phone companion.

use crate::budget::{Affordability, MonthSummary, check_purchase, record_purchase_available};
use crate::format::{MoneyError, parse_money_cents};
use crate::i18n::{self, Lang};
use crate::model::{BudgetData, Cents, Id, ModelError};
use crate::views::bill_dialog::parse_due_day;
use chrono::NaiveDate;
use std::collections::HashMap;

pub const MAX_BODY_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckVerdict {
    NeedsIncome,
    Yes {
        remaining_after: Cents,
    },
    No {
        free_remaining: Cents,
        shortfall: Cents,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutcome {
    pub label: String,
    pub amount_cents: Cents,
    pub verdict: CheckVerdict,
    pub recordable: bool,
}

pub fn parse_form(body: &[u8]) -> Result<HashMap<String, String>, ()> {
    serde_urlencoded::from_bytes::<Vec<(String, String)>>(body)
        .map(|pairs| pairs.into_iter().collect())
        .map_err(|_| ())
}

pub fn field<'a>(form: &'a HashMap<String, String>, key: &str) -> &'a str {
    form.get(key).map(String::as_str).unwrap_or("")
}

pub fn money_error_key(error: MoneyError) -> &'static str {
    match error {
        MoneyError::Empty => "err.amount_empty",
        MoneyError::Invalid => "err.amount_invalid",
        MoneyError::TooManyDecimals => "err.amount_decimals",
        MoneyError::TooLarge => "err.amount_large",
    }
}

/// Any amount for an income line; blank means zero.
pub fn parse_optional_amount(raw: &str) -> Result<Cents, &'static str> {
    if raw.trim().is_empty() {
        return Ok(0);
    }
    parse_money_cents(raw).map_err(money_error_key)
}

/// A positive amount for a bill, purchase or check.
pub fn parse_positive_amount(raw: &str) -> Result<Cents, &'static str> {
    let cents = parse_money_cents(raw).map_err(money_error_key)?;
    if cents <= 0 {
        return Err("err.amount_zero");
    }
    Ok(cents)
}

pub fn bill_error_key(error: ModelError) -> &'static str {
    match error {
        ModelError::NameLength => "bill.name_error",
        ModelError::DueDayRange => "bill.due_error",
        ModelError::AmountZero | ModelError::AmountNegative => "err.amount_zero",
        ModelError::AmountTooLarge => "err.amount_large",
        _ => "err.amount_invalid",
    }
}

pub fn income_error_key(error: ModelError) -> &'static str {
    match error {
        ModelError::LabelLength => "err.income_label",
        ModelError::AmountZero | ModelError::AmountNegative => "err.amount_zero",
        ModelError::AmountTooLarge => "err.amount_large",
        _ => "err.amount_invalid",
    }
}

/// Plain editable amount text such as `1850,00` (accepted by the parser).
pub fn amount_value(cents: Cents) -> String {
    let units = cents / 100;
    let frac = (cents % 100).abs();
    format!("{units},{frac:02}")
}

pub fn build_check(
    form: &HashMap<String, String>,
    summary: &MonthSummary,
    lang: Lang,
) -> Result<CheckOutcome, &'static str> {
    let amount_cents = parse_positive_amount(field(form, "amount"))?;
    let raw_label = field(form, "label").trim();
    let label = if raw_label.is_empty() {
        i18n::t(lang, "purchase.default").to_string()
    } else {
        raw_label.chars().take(40).collect()
    };
    let verdict = match check_purchase(amount_cents, summary) {
        Affordability::NeedsIncome => CheckVerdict::NeedsIncome,
        Affordability::Yes { remaining_after } => CheckVerdict::Yes { remaining_after },
        Affordability::No {
            free_remaining,
            shortfall,
        } => CheckVerdict::No {
            free_remaining,
            shortfall,
        },
    };
    let recordable = record_purchase_available(summary.income_total, amount_cents);
    Ok(CheckOutcome {
        label,
        amount_cents,
        verdict,
        recordable,
    })
}

pub fn add_purchase_from_form(
    data: &mut BudgetData,
    form: &HashMap<String, String>,
    lang: Lang,
    today: NaiveDate,
) -> Result<(), &'static str> {
    let amount_cents = parse_positive_amount(field(form, "amount"))?;
    let raw_label = field(form, "label").trim();
    let label = if raw_label.is_empty() {
        i18n::t(lang, "purchase.default").to_string()
    } else {
        raw_label.to_string()
    };
    let id = data.alloc_id();
    data.open_month_mut()
        .add_purchase(id, &label, amount_cents, today)
        .map_err(income_error_key)
}

pub fn add_bill_from_form(
    data: &mut BudgetData,
    form: &HashMap<String, String>,
) -> Result<(), &'static str> {
    let name = field(form, "name").trim().to_string();
    let amount_cents = parse_positive_amount(field(form, "amount"))?;
    let due_day = parse_due_day(field(form, "due_day")).map_err(|_| "bill.due_error")?;
    let repeats = matches!(field(form, "repeats"), "on" | "true" | "1" | "yes");
    let id = data.alloc_id();
    data.open_month_mut()
        .add_bill(id, &name, amount_cents, due_day, repeats)
        .map_err(bill_error_key)
}

pub fn update_bill_from_form(
    data: &mut BudgetData,
    id: Id,
    form: &HashMap<String, String>,
) -> Result<(), &'static str> {
    let name = field(form, "name").trim().to_string();
    let amount_cents = parse_positive_amount(field(form, "amount"))?;
    let due_day = parse_due_day(field(form, "due_day")).map_err(|_| "bill.due_error")?;
    let repeats = matches!(field(form, "repeats"), "on" | "true" | "1" | "yes");
    data.open_month_mut()
        .update_bill(id, &name, amount_cents, due_day, repeats)
        .map_err(bill_error_key)
}

pub fn add_income_from_form(
    data: &mut BudgetData,
    form: &HashMap<String, String>,
    lang: Lang,
) -> Result<(), &'static str> {
    let raw_label = field(form, "label").trim();
    let label = if raw_label.is_empty() {
        i18n::t(lang, "income.other").to_string()
    } else {
        raw_label.to_string()
    };
    let amount_cents = parse_optional_amount(field(form, "amount"))?;
    let id = data.alloc_id();
    let month = data.open_month_mut();
    month.add_income(id, &label).map_err(income_error_key)?;
    month
        .set_income_amount(id, amount_cents)
        .map_err(income_error_key)
}

pub fn update_income_from_form(
    data: &mut BudgetData,
    id: Id,
    form: &HashMap<String, String>,
) -> Result<(), &'static str> {
    let label = field(form, "label");
    let amount_cents = parse_optional_amount(field(form, "amount"))?;
    let month = data.open_month_mut();
    month
        .update_income_label(id, label)
        .map_err(income_error_key)?;
    month
        .set_income_amount(id, amount_cents)
        .map_err(income_error_key)
}
