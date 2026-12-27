//! Domain model, validation and mutators for Budgeter.

use crate::format::MAX_AMOUNT_CENTS;
use crate::i18n::Lang;
use crate::theme::ThemePref;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

pub type Cents = i64;
pub type Id = u64;

const MAX_LABEL_CHARS: usize = 40;
const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetData {
    pub version: u32,
    pub settings: Settings,
    pub next_id: Id,
    pub months: Vec<Month>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub currency_symbol: String,
    pub default_bills_target_pct: u8,
    pub default_savings_target_pct: u8,
    pub default_savings_rate_pct: u8,
    #[serde(default)]
    pub language: Lang,
    #[serde(default)]
    pub theme: ThemePref,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            currency_symbol: "€".to_string(),
            default_bills_target_pct: 50,
            default_savings_target_pct: 20,
            default_savings_rate_pct: 20,
            language: Lang::English,
            theme: ThemePref::Auto,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Month {
    pub key: String,
    pub income: Vec<IncomeLine>,
    pub bills: Vec<Bill>,
    pub purchases: Vec<Purchase>,
    pub savings_rate_pct: u8,
    pub bills_target_pct: u8,
    pub savings_target_pct: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncomeLine {
    pub id: Id,
    pub label: String,
    pub amount_cents: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bill {
    pub id: Id,
    pub name: String,
    pub amount_cents: Cents,
    pub due_day: Option<u8>,
    pub repeats: bool,
    pub paid: bool,
    pub paid_on: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purchase {
    pub id: Id,
    pub label: String,
    pub amount_cents: Cents,
    pub added_on: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    LabelLength,
    NameLength,
    AmountNegative,
    AmountZero,
    AmountTooLarge,
    DueDayRange,
    PercentRange,
    TargetsSum,
    CurrencyLength,
    LastIncomeLine,
    NotFound,
    InvalidData(&'static str),
    UnsupportedVersion(u32),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelError::LabelLength => write!(f, "use 1–40 characters"),
            ModelError::NameLength => write!(f, "use 1–40 characters"),
            ModelError::AmountNegative => write!(f, "amount can't be negative"),
            ModelError::AmountZero => write!(f, "amount must be above 0"),
            ModelError::AmountTooLarge => write!(f, "amount is too large"),
            ModelError::DueDayRange => write!(f, "due day must be between 1 and 31"),
            ModelError::PercentRange => write!(f, "percentage must be between 0 and 100"),
            ModelError::TargetsSum => write!(f, "targets can't add up to more than 100%"),
            ModelError::CurrencyLength => write!(f, "currency symbol must be 1–3 characters"),
            ModelError::LastIncomeLine => write!(f, "at least one income line is required"),
            ModelError::NotFound => write!(f, "item not found"),
            ModelError::InvalidData(reason) => write!(f, "invalid budget data: {reason}"),
            ModelError::UnsupportedVersion(v) => write!(f, "unsupported budget version {v}"),
        }
    }
}

impl std::error::Error for ModelError {}

fn clean_label(raw: &str, error: ModelError) -> Result<String, ModelError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 || len > MAX_LABEL_CHARS {
        Err(error)
    } else {
        Ok(trimmed.to_string())
    }
}

fn validate_stored_label(stored: &str, error: ModelError) -> Result<(), ModelError> {
    let len = stored.chars().count();
    if stored.trim() != stored || len == 0 || len > MAX_LABEL_CHARS {
        Err(error)
    } else {
        Ok(())
    }
}

fn clean_currency(raw: &str) -> Result<String, ModelError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 || len > 3 {
        Err(ModelError::CurrencyLength)
    } else {
        Ok(trimmed.to_string())
    }
}

fn validate_targets(bills_pct: u8, savings_pct: u8) -> Result<(), ModelError> {
    if bills_pct > 100 || savings_pct > 100 {
        return Err(ModelError::PercentRange);
    }
    if u16::from(bills_pct) + u16::from(savings_pct) > 100 {
        return Err(ModelError::TargetsSum);
    }
    Ok(())
}

fn validate_rate(rate_pct: u8) -> Result<(), ModelError> {
    if rate_pct > 100 {
        Err(ModelError::PercentRange)
    } else {
        Ok(())
    }
}

fn validate_non_negative(cents: Cents) -> Result<(), ModelError> {
    if cents < 0 {
        Err(ModelError::AmountNegative)
    } else if cents > MAX_AMOUNT_CENTS {
        Err(ModelError::AmountTooLarge)
    } else {
        Ok(())
    }
}

fn validate_positive(cents: Cents) -> Result<(), ModelError> {
    if cents < 0 {
        Err(ModelError::AmountNegative)
    } else if cents == 0 {
        Err(ModelError::AmountZero)
    } else if cents > MAX_AMOUNT_CENTS {
        Err(ModelError::AmountTooLarge)
    } else {
        Ok(())
    }
}

fn validate_bill_fields(
    name: &str,
    cents: Cents,
    due_day: Option<u8>,
) -> Result<String, ModelError> {
    let name = clean_label(name, ModelError::NameLength)?;
    validate_positive(cents)?;
    if let Some(day) = due_day
        && !(1..=31).contains(&day)
    {
        return Err(ModelError::DueDayRange);
    }
    Ok(name)
}

fn valid_month_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return false;
    }
    let year_part = &key[..4];
    let month_part = &key[5..];
    if !year_part.bytes().all(|b| b.is_ascii_digit())
        || !month_part.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let Ok(year) = year_part.parse::<i32>() else {
        return false;
    };
    let Ok(month) = month_part.parse::<u8>() else {
        return false;
    };
    (1000..=9999).contains(&year) && (1..=12).contains(&month)
}

impl Settings {
    fn validate(&self) -> Result<(), ModelError> {
        let symbol = clean_currency(&self.currency_symbol)?;
        if symbol != self.currency_symbol {
            return Err(ModelError::CurrencyLength);
        }
        validate_rate(self.default_savings_rate_pct)?;
        validate_targets(
            self.default_bills_target_pct,
            self.default_savings_target_pct,
        )
    }
}

impl BudgetData {
    /// Transient empty state used before the first month exists. Not valid for
    /// saving until a month has been added.
    pub fn new_empty() -> Self {
        Self {
            version: CURRENT_VERSION,
            settings: Settings::default(),
            next_id: 1,
            months: Vec::new(),
        }
    }

    pub fn alloc_id(&mut self) -> Id {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    pub fn is_open(&self, idx: usize) -> bool {
        !self.months.is_empty() && idx == self.months.len() - 1
    }

    pub fn open_month(&self) -> &Month {
        self.months
            .last()
            .expect("budget data always has an open month after initialisation")
    }

    pub fn open_month_mut(&mut self) -> &mut Month {
        self.months
            .last_mut()
            .expect("budget data always has an open month after initialisation")
    }

    /// Validate the whole document; any error means the file is not a usable
    /// v1 budget. Enforces the cross-row invariants from the design.
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.version != CURRENT_VERSION {
            return Err(ModelError::UnsupportedVersion(self.version));
        }
        self.settings.validate()?;
        if self.months.is_empty() {
            return Err(ModelError::InvalidData("months"));
        }

        let mut seen_ids: HashSet<Id> = HashSet::new();
        let mut previous_key: Option<&str> = None;
        let mut max_id: Id = 0;

        for month in &self.months {
            if !valid_month_key(&month.key) {
                return Err(ModelError::InvalidData("month key"));
            }
            if let Some(prev) = previous_key
                && month.key.as_str() <= prev
            {
                return Err(ModelError::InvalidData("month order"));
            }
            previous_key = Some(month.key.as_str());

            month.validate()?;

            for id in month
                .income
                .iter()
                .map(|line| line.id)
                .chain(month.bills.iter().map(|bill| bill.id))
                .chain(month.purchases.iter().map(|purchase| purchase.id))
            {
                if !seen_ids.insert(id) {
                    return Err(ModelError::InvalidData("duplicate id"));
                }
                max_id = max_id.max(id);
            }
        }

        if self.next_id <= max_id {
            return Err(ModelError::InvalidData("next_id"));
        }
        Ok(())
    }

    /// Change the interface/suggestion language. Existing typed labels are
    /// untouched; only the app's own text and suggestions change.
    pub fn set_language(&mut self, language: Lang) {
        self.settings.language = language;
    }

    /// Change Light / Dark / Auto. The UI resolves and applies it next frame.
    pub fn set_theme(&mut self, theme: ThemePref) {
        self.settings.theme = theme;
    }

    /// Update global currency and target defaults and apply the new targets to
    /// the open month. Closed months keep their snapshot.
    pub fn update_settings(
        &mut self,
        currency_symbol: &str,
        bills_target_pct: u8,
        savings_target_pct: u8,
    ) -> Result<(), ModelError> {
        let symbol = clean_currency(currency_symbol)?;
        validate_targets(bills_target_pct, savings_target_pct)?;

        self.settings.currency_symbol = symbol;
        self.settings.default_bills_target_pct = bills_target_pct;
        self.settings.default_savings_target_pct = savings_target_pct;

        if let Some(open) = self.months.last_mut() {
            open.bills_target_pct = bills_target_pct;
            open.savings_target_pct = savings_target_pct;
        }
        Ok(())
    }
}

impl Month {
    pub fn validate(&self) -> Result<(), ModelError> {
        if !valid_month_key(&self.key) {
            return Err(ModelError::InvalidData("month key"));
        }
        if self.income.is_empty() {
            return Err(ModelError::InvalidData("income"));
        }
        for line in &self.income {
            validate_stored_label(&line.label, ModelError::LabelLength)?;
            validate_non_negative(line.amount_cents)?;
        }
        for bill in &self.bills {
            validate_stored_label(&bill.name, ModelError::NameLength)?;
            validate_positive(bill.amount_cents)?;
            if let Some(day) = bill.due_day
                && !(1..=31).contains(&day)
            {
                return Err(ModelError::DueDayRange);
            }
            if bill.paid != bill.paid_on.is_some() {
                return Err(ModelError::InvalidData("paid_on"));
            }
        }
        for purchase in &self.purchases {
            validate_stored_label(&purchase.label, ModelError::LabelLength)?;
            validate_positive(purchase.amount_cents)?;
        }
        validate_rate(self.savings_rate_pct)?;
        validate_targets(self.bills_target_pct, self.savings_target_pct)?;
        Ok(())
    }

    pub fn add_income(&mut self, id: Id, label: &str) -> Result<(), ModelError> {
        let label = clean_label(label, ModelError::LabelLength)?;
        self.income.push(IncomeLine {
            id,
            label,
            amount_cents: 0,
        });
        Ok(())
    }

    pub fn update_income_label(&mut self, id: Id, label: &str) -> Result<(), ModelError> {
        let label = clean_label(label, ModelError::LabelLength)?;
        let line = self
            .income
            .iter_mut()
            .find(|line| line.id == id)
            .ok_or(ModelError::NotFound)?;
        line.label = label;
        Ok(())
    }

    pub fn set_income_amount(&mut self, id: Id, cents: Cents) -> Result<(), ModelError> {
        validate_non_negative(cents)?;
        let line = self
            .income
            .iter_mut()
            .find(|line| line.id == id)
            .ok_or(ModelError::NotFound)?;
        line.amount_cents = cents;
        Ok(())
    }

    pub fn remove_income(&mut self, id: Id) -> Result<(), ModelError> {
        let position = self
            .income
            .iter()
            .position(|line| line.id == id)
            .ok_or(ModelError::NotFound)?;
        if self.income.len() <= 1 {
            return Err(ModelError::LastIncomeLine);
        }
        self.income.remove(position);
        Ok(())
    }

    pub fn add_bill(
        &mut self,
        id: Id,
        name: &str,
        cents: Cents,
        due_day: Option<u8>,
        repeats: bool,
    ) -> Result<(), ModelError> {
        let name = validate_bill_fields(name, cents, due_day)?;
        self.bills.push(Bill {
            id,
            name,
            amount_cents: cents,
            due_day,
            repeats,
            paid: false,
            paid_on: None,
        });
        Ok(())
    }

    /// Edit a bill's definition while preserving `paid` / `paid_on`.
    pub fn update_bill(
        &mut self,
        id: Id,
        name: &str,
        cents: Cents,
        due_day: Option<u8>,
        repeats: bool,
    ) -> Result<(), ModelError> {
        let name = validate_bill_fields(name, cents, due_day)?;
        let bill = self
            .bills
            .iter_mut()
            .find(|bill| bill.id == id)
            .ok_or(ModelError::NotFound)?;
        bill.name = name;
        bill.amount_cents = cents;
        bill.due_day = due_day;
        bill.repeats = repeats;
        Ok(())
    }

    pub fn delete_bill(&mut self, id: Id) -> Result<(), ModelError> {
        let position = self
            .bills
            .iter()
            .position(|bill| bill.id == id)
            .ok_or(ModelError::NotFound)?;
        self.bills.remove(position);
        Ok(())
    }

    pub fn set_bill_paid(
        &mut self,
        id: Id,
        paid: bool,
        today: NaiveDate,
    ) -> Result<(), ModelError> {
        let bill = self
            .bills
            .iter_mut()
            .find(|bill| bill.id == id)
            .ok_or(ModelError::NotFound)?;
        bill.paid = paid;
        bill.paid_on = if paid { Some(today) } else { None };
        Ok(())
    }

    pub fn add_purchase(
        &mut self,
        id: Id,
        label: &str,
        cents: Cents,
        on: NaiveDate,
    ) -> Result<(), ModelError> {
        let label = clean_label(label, ModelError::LabelLength)?;
        validate_positive(cents)?;
        self.purchases.push(Purchase {
            id,
            label,
            amount_cents: cents,
            added_on: on,
        });
        Ok(())
    }

    pub fn remove_purchase(&mut self, id: Id) -> Result<(), ModelError> {
        let position = self
            .purchases
            .iter()
            .position(|purchase| purchase.id == id)
            .ok_or(ModelError::NotFound)?;
        self.purchases.remove(position);
        Ok(())
    }

    pub fn set_savings_rate(&mut self, pct: u8) -> Result<(), ModelError> {
        validate_rate(pct)?;
        self.savings_rate_pct = pct;
        Ok(())
    }

    pub fn set_targets(&mut self, bills_pct: u8, savings_pct: u8) -> Result<(), ModelError> {
        validate_targets(bills_pct, savings_pct)?;
        self.bills_target_pct = bills_pct;
        self.savings_target_pct = savings_pct;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("valid test date")
    }

    fn empty_month(key: &str) -> Month {
        Month {
            key: key.to_string(),
            income: Vec::new(),
            bills: Vec::new(),
            purchases: Vec::new(),
            savings_rate_pct: 20,
            bills_target_pct: 50,
            savings_target_pct: 20,
        }
    }

    /// Two months (closed November, open December) built through the public API.
    fn valid_data() -> BudgetData {
        let mut data = BudgetData::new_empty();

        let mut nov = empty_month("2026-11");
        let id = data.alloc_id();
        nov.add_income(id, "Salary").unwrap();
        nov.set_income_amount(id, 185000).unwrap();
        let id = data.alloc_id();
        nov.add_income(id, "State help").unwrap();
        nov.set_income_amount(id, 14000).unwrap();
        let id = data.alloc_id();
        nov.add_bill(id, "Rent", 65000, Some(1), true).unwrap();
        nov.set_bill_paid(id, true, date(2026, 11, 2)).unwrap();
        data.months.push(nov);

        let mut dec = empty_month("2026-12");
        let id = data.alloc_id();
        dec.add_income(id, "Salary").unwrap();
        dec.set_income_amount(id, 185000).unwrap();
        let id = data.alloc_id();
        dec.add_income(id, "State help").unwrap();
        dec.set_income_amount(id, 14000).unwrap();
        let id = data.alloc_id();
        dec.add_bill(id, "Rent", 65000, Some(1), true).unwrap();
        let id = data.alloc_id();
        dec.add_bill(id, "Electricity", 7000, Some(5), true)
            .unwrap();
        let id = data.alloc_id();
        dec.add_purchase(id, "Dishwasher", 52000, date(2026, 12, 27))
            .unwrap();
        data.months.push(dec);

        data
    }

    #[test]
    fn defaults_ids_and_open_month() {
        let settings = Settings::default();
        assert_eq!(settings.currency_symbol, "€");
        assert_eq!(settings.default_bills_target_pct, 50);
        assert_eq!(settings.default_savings_target_pct, 20);
        assert_eq!(settings.default_savings_rate_pct, 20);

        let mut data = BudgetData::new_empty();
        assert_eq!(data.version, 1);
        assert!(data.months.is_empty());
        assert_eq!(data.alloc_id(), 1);
        assert_eq!(data.alloc_id(), 2);
        assert_eq!(data.alloc_id(), 3);

        let data = valid_data();
        assert!(!data.is_open(0));
        assert!(data.is_open(1));
        assert!(!data.is_open(2));
        assert_eq!(data.open_month().key, "2026-12");
        data.validate().expect("valid fixture");
    }

    #[test]
    fn language_round_trips_and_old_settings_default_to_english() {
        let mut data = BudgetData::new_empty();
        assert_eq!(data.settings.language, Lang::English);
        data.set_language(Lang::French);
        assert_eq!(data.settings.language, Lang::French);
        assert_eq!(data.settings.theme, ThemePref::Auto);
        data.set_theme(ThemePref::Dark);
        assert_eq!(data.settings.theme, ThemePref::Dark);

        let old_settings = r#"{
            "currency_symbol": "€",
            "default_bills_target_pct": 50,
            "default_savings_target_pct": 20,
            "default_savings_rate_pct": 20
        }"#;
        let parsed: Settings = serde_json::from_str(old_settings).unwrap();
        assert_eq!(parsed.language, Lang::English);
        assert_eq!(parsed.theme, ThemePref::Auto);
    }

    #[test]
    fn labels_are_trimmed_and_limited() {
        let mut m = empty_month("2026-12");
        m.add_income(1, "  Salary  ").unwrap();
        assert_eq!(m.income[0].label, "Salary");
        assert_eq!(m.income[0].amount_cents, 0);

        assert_eq!(m.add_income(2, ""), Err(ModelError::LabelLength));
        assert_eq!(m.add_income(2, "   "), Err(ModelError::LabelLength));
        assert_eq!(m.update_income_label(1, "  "), Err(ModelError::LabelLength));
        assert_eq!(m.income[0].label, "Salary");

        let forty = "x".repeat(40);
        m.update_income_label(1, &forty).unwrap();
        assert_eq!(m.income[0].label, forty);

        let forty_one = "x".repeat(41);
        assert_eq!(
            m.update_income_label(1, &forty_one),
            Err(ModelError::LabelLength)
        );
        assert_eq!(m.income[0].label, forty);

        assert_eq!(
            m.add_bill(3, "  ", 1000, None, true),
            Err(ModelError::NameLength)
        );
        assert_eq!(
            m.add_bill(3, &forty_one, 1000, None, true),
            Err(ModelError::NameLength)
        );
        assert!(m.add_bill(3, &forty, 1000, None, true).is_ok());
        assert_eq!(m.bills[0].name, forty);

        assert_eq!(
            m.add_purchase(4, "  ", 500, date(2026, 12, 1)),
            Err(ModelError::LabelLength)
        );
        assert_eq!(
            m.add_purchase(4, &forty_one, 500, date(2026, 12, 1)),
            Err(ModelError::LabelLength)
        );
    }

    #[test]
    fn income_add_update_remove_and_last_line_guard() {
        let mut m = empty_month("2026-12");
        m.add_income(1, "Salary").unwrap();
        m.set_income_amount(1, 185000).unwrap();
        assert_eq!(m.income[0].amount_cents, 185000);
        m.update_income_label(1, "Pay").unwrap();
        assert_eq!(m.income[0].label, "Pay");

        assert_eq!(m.remove_income(1), Err(ModelError::LastIncomeLine));
        m.add_income(2, "State help").unwrap();
        m.remove_income(1).unwrap();
        assert_eq!(m.income.len(), 1);
        assert_eq!(m.income[0].id, 2);

        assert_eq!(m.set_income_amount(99, 100), Err(ModelError::NotFound));
        assert_eq!(m.set_income_amount(2, -1), Err(ModelError::AmountNegative));
        assert_eq!(
            m.set_income_amount(2, MAX_AMOUNT_CENTS + 1),
            Err(ModelError::AmountTooLarge)
        );
        assert_eq!(m.set_income_amount(2, 0), Ok(()));
        assert_eq!(m.update_income_label(99, "X"), Err(ModelError::NotFound));
        assert_eq!(m.remove_income(99), Err(ModelError::NotFound));
    }

    #[test]
    fn bill_lifecycle_and_paid_dates() {
        let mut m = empty_month("2026-12");
        m.add_bill(1, " Rent ", 65000, Some(1), true).unwrap();
        m.add_bill(2, "Dentist", 8000, None, false).unwrap();
        assert_eq!(m.bills[0].name, "Rent");
        assert!(!m.bills[0].paid);
        assert_eq!(m.bills[0].paid_on, None);
        assert_eq!(m.bills[1].due_day, None);
        assert!(!m.bills[1].repeats);

        assert_eq!(
            m.add_bill(3, "X", 0, None, true),
            Err(ModelError::AmountZero)
        );
        assert_eq!(
            m.add_bill(3, "X", -5, None, true),
            Err(ModelError::AmountNegative)
        );
        assert_eq!(
            m.add_bill(3, "X", MAX_AMOUNT_CENTS + 1, None, true),
            Err(ModelError::AmountTooLarge)
        );
        assert_eq!(
            m.add_bill(3, "X", 100, Some(0), true),
            Err(ModelError::DueDayRange)
        );
        assert_eq!(
            m.add_bill(3, "X", 100, Some(32), true),
            Err(ModelError::DueDayRange)
        );
        assert!(m.add_bill(3, "X", 100, Some(31), true).is_ok());

        m.set_bill_paid(1, true, date(2026, 12, 5)).unwrap();
        assert!(m.bills[0].paid);
        assert_eq!(m.bills[0].paid_on, Some(date(2026, 12, 5)));

        // Editing a paid bill keeps its paid state and date.
        m.update_bill(1, "Rent", 70000, Some(2), true).unwrap();
        assert_eq!(m.bills[0].amount_cents, 70000);
        assert!(m.bills[0].paid);
        assert_eq!(m.bills[0].paid_on, Some(date(2026, 12, 5)));

        m.set_bill_paid(1, false, date(2026, 12, 6)).unwrap();
        assert!(!m.bills[0].paid);
        assert_eq!(m.bills[0].paid_on, None);

        assert_eq!(
            m.set_bill_paid(99, true, date(2026, 12, 5)),
            Err(ModelError::NotFound)
        );
        assert_eq!(
            m.update_bill(99, "X", 100, None, true),
            Err(ModelError::NotFound)
        );
        m.delete_bill(2).unwrap();
        assert_eq!(m.bills.len(), 2);
        assert_eq!(m.delete_bill(2), Err(ModelError::NotFound));
    }

    #[test]
    fn purchase_validation_add_and_remove() {
        let mut m = empty_month("2026-12");
        m.add_purchase(1, " Dishwasher ", 52000, date(2026, 12, 27))
            .unwrap();
        assert_eq!(m.purchases[0].label, "Dishwasher");
        assert_eq!(m.purchases[0].amount_cents, 52000);
        assert_eq!(m.purchases[0].added_on, date(2026, 12, 27));

        assert_eq!(
            m.add_purchase(2, "X", 0, date(2026, 12, 27)),
            Err(ModelError::AmountZero)
        );
        assert_eq!(
            m.add_purchase(2, "X", -1, date(2026, 12, 27)),
            Err(ModelError::AmountNegative)
        );
        assert_eq!(
            m.add_purchase(2, "X", MAX_AMOUNT_CENTS + 1, date(2026, 12, 27)),
            Err(ModelError::AmountTooLarge)
        );

        m.remove_purchase(1).unwrap();
        assert!(m.purchases.is_empty());
        assert_eq!(m.remove_purchase(1), Err(ModelError::NotFound));
        assert_eq!(m.remove_purchase(99), Err(ModelError::NotFound));
    }

    #[test]
    fn savings_rate_and_targets() {
        let mut m = empty_month("2026-12");
        m.set_savings_rate(0).unwrap();
        assert_eq!(m.savings_rate_pct, 0);
        m.set_savings_rate(100).unwrap();
        assert_eq!(m.savings_rate_pct, 100);
        assert_eq!(m.set_savings_rate(101), Err(ModelError::PercentRange));
        assert_eq!(m.savings_rate_pct, 100);

        m.set_targets(50, 50).unwrap();
        assert_eq!((m.bills_target_pct, m.savings_target_pct), (50, 50));
        assert_eq!(m.set_targets(60, 50), Err(ModelError::TargetsSum));
        assert_eq!(m.set_targets(101, 0), Err(ModelError::PercentRange));
        assert_eq!(m.set_targets(0, 101), Err(ModelError::PercentRange));
        assert_eq!((m.bills_target_pct, m.savings_target_pct), (50, 50));
    }

    #[test]
    fn settings_update_applies_to_open_month_only() {
        let mut data = valid_data();
        data.update_settings(" £ ", 40, 25).unwrap();
        assert_eq!(data.settings.currency_symbol, "£");
        assert_eq!(data.settings.default_bills_target_pct, 40);
        assert_eq!(data.settings.default_savings_target_pct, 25);
        assert_eq!(
            (
                data.months[1].bills_target_pct,
                data.months[1].savings_target_pct
            ),
            (40, 25)
        );
        assert_eq!(
            (
                data.months[0].bills_target_pct,
                data.months[0].savings_target_pct
            ),
            (50, 20)
        );
        data.validate().unwrap();

        for bad in ["", "   ", "EURO", "€€€€"] {
            assert_eq!(
                data.update_settings(bad, 40, 25),
                Err(ModelError::CurrencyLength)
            );
        }
        assert_eq!(
            data.update_settings("€", 60, 50),
            Err(ModelError::TargetsSum)
        );
        assert_eq!(data.settings.currency_symbol, "£");
    }

    #[test]
    fn validate_accepts_good_data_and_rejects_broken_invariants() {
        assert!(valid_data().validate().is_ok());

        let mut data = valid_data();
        data.version = 2;
        assert_eq!(data.validate(), Err(ModelError::UnsupportedVersion(2)));

        let mut data = valid_data();
        data.months.clear();
        assert_eq!(data.validate(), Err(ModelError::InvalidData("months")));

        let mut data = valid_data();
        data.months[1].key = "2026-11".to_string();
        assert_eq!(data.validate(), Err(ModelError::InvalidData("month order")));

        let mut data = valid_data();
        data.months[0].key = "2027-01".to_string();
        data.months[1].key = "2026-12".to_string();
        assert_eq!(data.validate(), Err(ModelError::InvalidData("month order")));

        let mut data = valid_data();
        data.months[1].key = "2026-13".to_string();
        assert_eq!(data.validate(), Err(ModelError::InvalidData("month key")));

        let mut data = valid_data();
        let closed_income_id = data.months[0].income[0].id;
        data.months[1].income[0].id = closed_income_id;
        assert_eq!(
            data.validate(),
            Err(ModelError::InvalidData("duplicate id"))
        );

        let mut data = valid_data();
        data.next_id = 1;
        assert_eq!(data.validate(), Err(ModelError::InvalidData("next_id")));

        let mut data = valid_data();
        data.months[1].bills[0].paid = true;
        data.months[1].bills[0].paid_on = None;
        assert_eq!(data.validate(), Err(ModelError::InvalidData("paid_on")));

        let mut data = valid_data();
        data.months[1].bills[0].paid = false;
        data.months[1].bills[0].paid_on = Some(date(2026, 12, 1));
        assert_eq!(data.validate(), Err(ModelError::InvalidData("paid_on")));

        let mut data = valid_data();
        data.months[0].income.clear();
        assert_eq!(data.validate(), Err(ModelError::InvalidData("income")));

        let mut data = valid_data();
        data.months[1].bills_target_pct = 60;
        data.months[1].savings_target_pct = 50;
        assert_eq!(data.validate(), Err(ModelError::TargetsSum));

        let mut data = valid_data();
        data.months[1].savings_target_pct = 101;
        assert_eq!(data.validate(), Err(ModelError::PercentRange));

        let mut data = valid_data();
        data.months[1].income[0].label = " Salary ".to_string();
        assert_eq!(data.validate(), Err(ModelError::LabelLength));

        let mut data = valid_data();
        data.months[1].income[0].amount_cents = -1;
        assert_eq!(data.validate(), Err(ModelError::AmountNegative));

        let mut data = valid_data();
        data.months[1].bills[0].amount_cents = 0;
        assert_eq!(data.validate(), Err(ModelError::AmountZero));

        let mut data = valid_data();
        data.months[1].bills[0].due_day = Some(32);
        assert_eq!(data.validate(), Err(ModelError::DueDayRange));

        let mut data = valid_data();
        data.settings.currency_symbol = "".to_string();
        assert_eq!(data.validate(), Err(ModelError::CurrencyLength));
    }
}
