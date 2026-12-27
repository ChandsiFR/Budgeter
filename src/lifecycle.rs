//! Month keys, rollover and due-date helpers.

use crate::model::{Bill, BudgetData, IncomeLine, Month};
use chrono::{Datelike, NaiveDate};

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Strict `YYYY-MM` parser (year 1000–9999, month 1–12).
pub fn parse_month_key(key: &str) -> Option<(i32, u8)> {
    let bytes = key.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return None;
    }
    if !bytes[..4].iter().all(|b| b.is_ascii_digit())
        || !bytes[5..].iter().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let year = key[..4].parse::<i32>().ok()?;
    let month = key[5..].parse::<u8>().ok()?;
    if !(1000..=9999).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    Some((year, month))
}

pub fn format_month_key(year: i32, month: u8) -> String {
    format!("{year:04}-{month:02}")
}

pub fn current_month_key(date: NaiveDate) -> String {
    let month = u8::try_from(date.month()).unwrap_or(1);
    format_month_key(date.year(), month)
}

/// `"December 2026"`; invalid keys are returned unchanged.
pub fn format_month_label(key: &str) -> String {
    match parse_month_key(key) {
        Some((year, month)) => {
            let name = MONTH_NAMES
                .get(usize::from(month.saturating_sub(1)))
                .copied()
                .unwrap_or("");
            format!("{name} {year}")
        }
        None => key.to_string(),
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Number of days in a month; 0 for an invalid month number.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// The date a bill due on `due_day` falls inside `month_key`, clamped to the
/// length of that month (day 31 in February becomes the 28th/29th).
pub fn due_date(month_key: &str, due_day: u8) -> Option<NaiveDate> {
    let (year, month) = parse_month_key(month_key)?;
    if !(1..=31).contains(&due_day) {
        return None;
    }
    let day = due_day.min(days_in_month(year, month));
    NaiveDate::from_ymd_opt(year, u32::from(month), u32::from(day))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MonthChange {
    None,
    Initialized,
    RolledOver { new_key: String },
}

/// Build the month that follows the latest one. It carries over income lines
/// (same labels and amounts), repeating bills (reset to unpaid), the savings
/// rate and the targets; one-off bills and purchases stay behind.
fn build_rolled_month(data: &mut BudgetData, new_key: String) -> Month {
    let previous = data
        .months
        .last()
        .cloned()
        .expect("rollover requires an existing month");
    let mut month = Month {
        key: new_key,
        income: Vec::with_capacity(previous.income.len()),
        bills: Vec::new(),
        purchases: Vec::new(),
        savings_rate_pct: previous.savings_rate_pct,
        bills_target_pct: previous.bills_target_pct,
        savings_target_pct: previous.savings_target_pct,
    };

    for line in &previous.income {
        month.income.push(IncomeLine {
            id: data.alloc_id(),
            label: line.label.clone(),
            amount_cents: line.amount_cents,
        });
    }
    for bill in previous.bills.iter().filter(|bill| bill.repeats) {
        month.bills.push(Bill {
            id: data.alloc_id(),
            name: bill.name.clone(),
            amount_cents: bill.amount_cents,
            due_day: bill.due_day,
            repeats: true,
            paid: false,
            paid_on: None,
        });
    }
    month
}

/// The `YYYY-MM` key of the month after `key`; `None` for invalid keys or
/// after December 9999.
pub fn next_month_key(key: &str) -> Option<String> {
    let (year, month) = parse_month_key(key)?;
    if month == 12 {
        if year >= 9999 {
            return None;
        }
        Some(format_month_key(year + 1, 1))
    } else {
        Some(format_month_key(year, month + 1))
    }
}

/// True only while the latest (open) month is the real local calendar month,
/// i.e. it is safe to close it early and open the following month.
pub fn can_start_next_month(data: &BudgetData, today: NaiveDate) -> bool {
    data.months
        .last()
        .is_some_and(|month| month.key == current_month_key(today))
}

/// Close the latest month early and append the following calendar month using
/// the same carry-over rules as automatic rollover. Callers must check
/// `can_start_next_month` first; returns the new key, or `None` (no change)
/// if there is no month or the key would pass December 9999.
pub fn start_next_month(data: &mut BudgetData) -> Option<String> {
    let latest_key = data.months.last()?.key.clone();
    let new_key = next_month_key(&latest_key)?;
    let month = build_rolled_month(data, new_key.clone());
    data.months.push(month);
    Some(new_key)
}

/// Keep the latest budget month in step with the local calendar month.
///
/// First run creates the current month with defaults. A later month rolls the
/// previous open month into history and creates the new open month from the
/// income lines as they stand, repeating bills (reset to unpaid), savings rate
/// and targets. Going back in time or staying in the same month never changes
/// anything.
pub fn ensure_open_month(data: &mut BudgetData, today: NaiveDate) -> MonthChange {
    let today_key = current_month_key(today);

    let Some(latest) = data.months.last() else {
        let settings = data.settings.clone();
        let salary_id = data.alloc_id();
        let state_help_id = data.alloc_id();
        let month = Month {
            key: today_key,
            income: vec![
                IncomeLine {
                    id: salary_id,
                    label: "Salary".to_string(),
                    amount_cents: 0,
                },
                IncomeLine {
                    id: state_help_id,
                    label: "State help".to_string(),
                    amount_cents: 0,
                },
            ],
            bills: Vec::new(),
            purchases: Vec::new(),
            savings_rate_pct: settings.default_savings_rate_pct,
            bills_target_pct: settings.default_bills_target_pct,
            savings_target_pct: settings.default_savings_target_pct,
        };
        data.months.push(month);
        return MonthChange::Initialized;
    };

    if today_key <= latest.key {
        return MonthChange::None;
    }

    let month = build_rolled_month(data, today_key.clone());
    data.months.push(month);
    MonthChange::RolledOver { new_key: today_key }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BudgetData;
    use chrono::NaiveDate;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("valid test date")
    }

    fn fresh_at(d: NaiveDate) -> BudgetData {
        let mut data = BudgetData::new_empty();
        assert_eq!(ensure_open_month(&mut data, d), MonthChange::Initialized);
        data
    }

    #[test]
    fn month_keys_and_labels() {
        assert_eq!(parse_month_key("2026-12"), Some((2026, 12)));
        for bad in [
            "2026-13", "26-12", "2026-1", "2026-00", "abcd-12", "2026/12", " 2026-12", "",
        ] {
            assert_eq!(parse_month_key(bad), None, "input: {bad:?}");
        }
        assert_eq!(format_month_key(2027, 1), "2027-01");
        assert_eq!(format_month_key(2026, 12), "2026-12");
        assert_eq!(current_month_key(date(2026, 12, 27)), "2026-12");
        assert_eq!(format_month_label("2026-12"), "December 2026");
        assert_eq!(format_month_label("2027-01"), "January 2027");
        assert_eq!(format_month_label("2026-03"), "March 2026");
        assert_eq!(format_month_label("2026-08"), "August 2026");
        assert_eq!(format_month_label("nope"), "nope");
        assert_eq!(format_month_label("2026-13"), "2026-13");
    }

    #[test]
    fn due_dates_clamp() {
        assert_eq!(due_date("2026-02", 31), Some(date(2026, 2, 28)));
        assert_eq!(due_date("2028-02", 31), Some(date(2028, 2, 29)));
        assert_eq!(due_date("2026-04", 31), Some(date(2026, 4, 30)));
        assert_eq!(due_date("2026-12", 31), Some(date(2026, 12, 31)));
        assert_eq!(due_date("2026-02", 5), Some(date(2026, 2, 5)));
        assert_eq!(due_date("2026-02", 0), None);
        assert_eq!(due_date("2026-02", 32), None);
        assert_eq!(due_date("bad", 5), None);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2028, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 12), 31);
    }

    #[test]
    fn fresh_month_defaults() {
        let data = fresh_at(date(2026, 12, 27));
        assert_eq!(data.months.len(), 1);
        let month = &data.months[0];
        assert_eq!(month.key, "2026-12");
        let labels: Vec<&str> = month
            .income
            .iter()
            .map(|line| line.label.as_str())
            .collect();
        assert_eq!(labels, vec!["Salary", "State help"]);
        assert!(month.income.iter().all(|line| line.amount_cents == 0));
        assert_ne!(month.income[0].id, month.income[1].id);
        assert_eq!(month.savings_rate_pct, 20);
        assert_eq!(month.bills_target_pct, 50);
        assert_eq!(month.savings_target_pct, 20);
        assert!(month.bills.is_empty());
        assert!(month.purchases.is_empty());
        data.validate().expect("fresh month validates");
    }

    #[test]
    fn same_month_is_noop() {
        let mut data = fresh_at(date(2026, 12, 1));
        let before = data.clone();
        assert_eq!(
            ensure_open_month(&mut data, date(2026, 12, 27)),
            MonthChange::None
        );
        assert_eq!(data, before);
    }

    #[test]
    fn backward_clock_is_noop() {
        let mut data = fresh_at(date(2026, 12, 1));
        let before = data.clone();
        assert_eq!(
            ensure_open_month(&mut data, date(2026, 11, 30)),
            MonthChange::None
        );
        assert_eq!(data, before);
    }

    #[test]
    fn rollover_copies_the_right_things() {
        // Closed November + open December.
        let mut data = fresh_at(date(2026, 11, 10));
        assert!(matches!(
            ensure_open_month(&mut data, date(2026, 12, 2)),
            MonthChange::RolledOver { .. }
        ));
        assert_eq!(data.months.len(), 2);
        let closed_before = data.months[0].clone();

        // December: remove State help, set Salary, add Other income.
        let state_help_id = data.open_month().income[1].id;
        data.open_month_mut().remove_income(state_help_id).unwrap();
        let salary_id = data.open_month().income[0].id;
        data.open_month_mut()
            .set_income_amount(salary_id, 190000)
            .unwrap();
        let other_id = data.alloc_id();
        data.open_month_mut()
            .add_income(other_id, "Other income")
            .unwrap();
        data.open_month_mut()
            .set_income_amount(other_id, 2500)
            .unwrap();

        // Bills: two recurring (one paid), one one-off.
        let rent_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(rent_id, "Rent", 65000, Some(1), true)
            .unwrap();
        data.open_month_mut()
            .set_bill_paid(rent_id, true, date(2026, 12, 3))
            .unwrap();
        let power_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(power_id, "Electricity", 7000, Some(5), true)
            .unwrap();
        let dentist_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(dentist_id, "Dentist", 8000, None, false)
            .unwrap();

        let purchase_id = data.alloc_id();
        data.open_month_mut()
            .add_purchase(purchase_id, "Lamp", 4000, date(2026, 12, 10))
            .unwrap();
        data.open_month_mut().set_savings_rate(15).unwrap();
        data.open_month_mut().set_targets(40, 25).unwrap();
        let dec_before = data.open_month().clone();

        let outcome = ensure_open_month(&mut data, date(2027, 1, 4));
        assert_eq!(
            outcome,
            MonthChange::RolledOver {
                new_key: "2027-01".to_string()
            }
        );
        assert_eq!(data.months.len(), 3);
        assert_eq!(data.months[0], closed_before);
        assert_eq!(data.months[1], dec_before);
        assert!(!data.is_open(1));
        assert!(data.is_open(2));

        let jan = data.open_month();
        assert_eq!(jan.key, "2027-01");
        let income: Vec<(&str, i64)> = jan
            .income
            .iter()
            .map(|line| (line.label.as_str(), line.amount_cents))
            .collect();
        assert_eq!(income, vec![("Salary", 190000), ("Other income", 2500)]);
        assert!(
            jan.income
                .iter()
                .all(|line| line.id != salary_id && line.id != other_id)
        );

        let bills: Vec<(&str, i64, Option<u8>, bool)> = jan
            .bills
            .iter()
            .map(|bill| {
                (
                    bill.name.as_str(),
                    bill.amount_cents,
                    bill.due_day,
                    bill.repeats,
                )
            })
            .collect();
        assert_eq!(
            bills,
            vec![
                ("Rent", 65000, Some(1), true),
                ("Electricity", 7000, Some(5), true)
            ]
        );
        assert!(
            jan.bills
                .iter()
                .all(|bill| !bill.paid && bill.paid_on.is_none())
        );
        assert!(
            jan.bills
                .iter()
                .all(|bill| bill.id != rent_id && bill.id != power_id)
        );
        assert!(jan.bills.iter().all(|bill| bill.name != "Dentist"));
        assert!(jan.purchases.is_empty());
        assert_eq!(jan.savings_rate_pct, 15);
        assert_eq!(jan.bills_target_pct, 40);
        assert_eq!(jan.savings_target_pct, 25);
        data.validate().expect("rollover keeps the data valid");
    }

    #[test]
    fn year_rollover() {
        let mut data = fresh_at(date(2026, 12, 15));
        assert_eq!(
            ensure_open_month(&mut data, date(2027, 1, 5)),
            MonthChange::RolledOver {
                new_key: "2027-01".to_string()
            }
        );
        let keys: Vec<&str> = data.months.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, vec!["2026-12", "2027-01"]);
        assert_eq!(
            format_month_label(data.open_month().key.as_str()),
            "January 2027"
        );
    }

    #[test]
    fn gap_creates_only_current_and_repeats_are_noop() {
        let mut data = fresh_at(date(2026, 12, 15));
        assert_eq!(
            ensure_open_month(&mut data, date(2027, 3, 2)),
            MonthChange::RolledOver {
                new_key: "2027-03".to_string()
            }
        );
        let keys: Vec<&str> = data.months.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, vec!["2026-12", "2027-03"]);

        let before = data.clone();
        assert_eq!(
            ensure_open_month(&mut data, date(2027, 3, 20)),
            MonthChange::None
        );
        assert_eq!(data, before);
    }

    #[test]
    fn next_month_key_handles_rollover_and_upper_bound() {
        assert_eq!(next_month_key("2026-01").as_deref(), Some("2026-02"));
        assert_eq!(next_month_key("2026-11").as_deref(), Some("2026-12"));
        assert_eq!(next_month_key("2026-12").as_deref(), Some("2027-01"));
        assert_eq!(next_month_key("2027-12").as_deref(), Some("2028-01"));
        assert_eq!(next_month_key("9999-12"), None);
        assert_eq!(next_month_key("bad"), None);
        assert_eq!(next_month_key("2026-13"), None);
    }

    #[test]
    fn can_start_next_month_only_while_open_month_is_the_calendar_month() {
        let mut data = fresh_at(date(2026, 12, 27));
        assert!(can_start_next_month(&data, date(2026, 12, 27)));
        assert!(can_start_next_month(&data, date(2026, 12, 1)));
        assert!(!can_start_next_month(&data, date(2027, 1, 1)));
        assert_eq!(start_next_month(&mut data).as_deref(), Some("2027-01"));
        assert!(!can_start_next_month(&data, date(2026, 12, 31)));
        assert!(can_start_next_month(&data, date(2027, 1, 1)));
        assert!(can_start_next_month(&data, date(2027, 1, 31)));
        assert!(!can_start_next_month(&data, date(2027, 2, 1)));
        let behind = fresh_at(date(2026, 11, 30));
        assert!(!can_start_next_month(&behind, date(2026, 12, 1)));
    }

    #[test]
    fn start_next_month_copies_carry_over_and_closes_previous() {
        let mut data = fresh_at(date(2026, 12, 10));
        let state_help_id = data.open_month().income[1].id;
        data.open_month_mut().remove_income(state_help_id).unwrap();
        let salary_id = data.open_month().income[0].id;
        data.open_month_mut()
            .set_income_amount(salary_id, 190000)
            .unwrap();
        let other_id = data.alloc_id();
        data.open_month_mut()
            .add_income(other_id, "Other income")
            .unwrap();
        data.open_month_mut()
            .set_income_amount(other_id, 2500)
            .unwrap();

        let rent_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(rent_id, "Rent", 65000, Some(1), true)
            .unwrap();
        data.open_month_mut()
            .set_bill_paid(rent_id, true, date(2026, 12, 3))
            .unwrap();
        let power_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(power_id, "Electricity", 7000, Some(5), true)
            .unwrap();
        let dentist_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(dentist_id, "Dentist", 8000, None, false)
            .unwrap();
        let purchase_id = data.alloc_id();
        data.open_month_mut()
            .add_purchase(purchase_id, "Lamp", 4000, date(2026, 12, 10))
            .unwrap();
        data.open_month_mut().set_savings_rate(15).unwrap();
        data.open_month_mut().set_targets(40, 25).unwrap();
        let dec_before = data.open_month().clone();

        assert_eq!(start_next_month(&mut data).as_deref(), Some("2027-01"));
        assert_eq!(data.months.len(), 2);
        assert_eq!(data.months[0], dec_before);
        assert!(!data.is_open(0));
        assert!(data.is_open(1));

        let jan = data.open_month();
        assert_eq!(jan.key, "2027-01");
        let income: Vec<(&str, i64)> = jan
            .income
            .iter()
            .map(|line| (line.label.as_str(), line.amount_cents))
            .collect();
        assert_eq!(income, vec![("Salary", 190000), ("Other income", 2500)]);
        assert!(
            jan.income
                .iter()
                .all(|line| line.id != salary_id && line.id != other_id)
        );
        let bills: Vec<(&str, i64, Option<u8>, bool)> = jan
            .bills
            .iter()
            .map(|bill| {
                (
                    bill.name.as_str(),
                    bill.amount_cents,
                    bill.due_day,
                    bill.repeats,
                )
            })
            .collect();
        assert_eq!(
            bills,
            vec![
                ("Rent", 65000, Some(1), true),
                ("Electricity", 7000, Some(5), true)
            ]
        );
        assert!(
            jan.bills
                .iter()
                .all(|bill| !bill.paid && bill.paid_on.is_none())
        );
        assert!(
            jan.bills
                .iter()
                .all(|bill| bill.id != rent_id && bill.id != power_id)
        );
        assert!(jan.bills.iter().all(|bill| bill.name != "Dentist"));
        assert!(jan.purchases.is_empty());
        assert_eq!(jan.savings_rate_pct, 15);
        assert_eq!(jan.bills_target_pct, 40);
        assert_eq!(jan.savings_target_pct, 25);
        data.validate().expect("started month keeps the data valid");
    }

    #[test]
    fn automatic_rollover_after_early_start_is_noop_then_rolls_on_time() {
        let mut data = fresh_at(date(2026, 12, 27));
        assert_eq!(start_next_month(&mut data).as_deref(), Some("2027-01"));
        let jan = data.open_month().clone();

        // Still December: reopening the app must not add or change anything.
        assert_eq!(
            ensure_open_month(&mut data, date(2026, 12, 28)),
            MonthChange::None
        );
        assert_eq!(data.months.len(), 2);
        assert_eq!(data.months[1], jan);

        // 1 January: already open, nothing changes.
        assert_eq!(
            ensure_open_month(&mut data, date(2027, 1, 1)),
            MonthChange::None
        );
        assert_eq!(
            ensure_open_month(&mut data, date(2027, 1, 31)),
            MonthChange::None
        );
        assert_eq!(data.months.len(), 2);
        assert_eq!(data.months[1], jan);

        // 1 February: normal automatic rollover out of January.
        assert_eq!(
            ensure_open_month(&mut data, date(2027, 2, 1)),
            MonthChange::RolledOver {
                new_key: "2027-02".to_string()
            }
        );
        assert_eq!(data.months.len(), 3);
        assert_eq!(data.months[0].key, "2026-12");
        assert_eq!(data.months[1], jan, "January stays unchanged");
        assert!(!data.is_open(1));
        assert!(data.is_open(2));
        data.validate().expect("rollover keeps the data valid");
    }

    #[test]
    fn start_next_month_refuses_beyond_year_9999() {
        let mut data = fresh_at(date(9999, 12, 15));
        let before = data.clone();
        assert_eq!(start_next_month(&mut data), None);
        assert_eq!(data, before);
    }
}
