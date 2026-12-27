//! Write a deterministic demo budget to a given path (never the real APPDATA
//! file unless you explicitly pass it).
//! Usage: cargo run --example seed_demo -- <output-path> [--with-history]

use budgeter::lifecycle::ensure_open_month;
use budgeter::model::BudgetData;
use budgeter::storage;
use chrono::{Datelike, Local, NaiveDate};
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let output = args
        .next()
        .map(PathBuf::from)
        .expect("usage: seed_demo <output-path> [--with-history]");
    let with_history = args.any(|arg| arg == "--with-history");
    let today = Local::now().date_naive();

    let mut data = BudgetData::new_empty();
    if with_history {
        let previous_month = first_of_previous_month(today);
        ensure_open_month(&mut data, previous_month);
        fill_closed_month(&mut data, previous_month);
        ensure_open_month(&mut data, today);
    } else {
        ensure_open_month(&mut data, today);
    }
    fill_current_month(&mut data, today);

    storage::save(&output, &data).expect("save demo budget");
    println!("{}", output.display());
}

fn first_of_previous_month(today: NaiveDate) -> NaiveDate {
    let (year, month) = if today.month() == 1 {
        (today.year() - 1, 12)
    } else {
        (today.year(), today.month() - 1)
    };
    NaiveDate::from_ymd_opt(year, month, 1).expect("valid first of previous month")
}

fn fill_closed_month(data: &mut BudgetData, day: NaiveDate) {
    let (salary_id, help_id) = {
        let month = data.open_month();
        (month.income[0].id, month.income[1].id)
    };
    data.open_month_mut()
        .set_income_amount(salary_id, 180000)
        .expect("salary");
    data.open_month_mut()
        .set_income_amount(help_id, 14000)
        .expect("state help");

    let ids: Vec<u64> = (0..3).map(|_| data.alloc_id()).collect();
    {
        let month = data.open_month_mut();
        month
            .add_bill(ids[0], "Rent", 65000, Some(1), true)
            .expect("rent");
        month
            .add_bill(ids[1], "Electricity", 7000, Some(5), true)
            .expect("electricity");
        month
            .add_bill(ids[2], "Dentist", 8000, None, false)
            .expect("dentist");
        month.set_bill_paid(ids[0], true, day).expect("rent paid");
        month
            .set_bill_paid(ids[1], true, day)
            .expect("electricity paid");
    }
    let purchase_id = data.alloc_id();
    data.open_month_mut()
        .add_purchase(purchase_id, "Groceries", 12000, day)
        .expect("groceries");
}

fn fill_current_month(data: &mut BudgetData, today: NaiveDate) {
    let (salary_id, help_id) = {
        let month = data.open_month();
        (month.income[0].id, month.income[1].id)
    };
    data.open_month_mut()
        .set_income_amount(salary_id, 185000)
        .expect("salary");
    data.open_month_mut()
        .set_income_amount(help_id, 14000)
        .expect("state help");

    let existing_bills = data.open_month().bills.clone();
    let electricity_id = existing_bills
        .iter()
        .find(|bill| bill.name == "Electricity")
        .map(|bill| bill.id);

    if existing_bills.is_empty() {
        let rent_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(rent_id, "Rent", 65000, Some(1), true)
            .expect("rent");
        let power_id = data.alloc_id();
        data.open_month_mut()
            .add_bill(power_id, "Electricity", 7000, Some(5), true)
            .expect("electricity");
        data.open_month_mut()
            .set_bill_paid(power_id, true, today)
            .expect("paid electricity");
    } else if let Some(power_id) = electricity_id {
        data.open_month_mut()
            .set_bill_paid(power_id, true, today)
            .expect("paid electricity");
    }

    let ids: Vec<u64> = (0..3).map(|_| data.alloc_id()).collect();
    {
        let month = data.open_month_mut();
        month
            .add_bill(ids[0], "Internet", 3500, Some(12), true)
            .expect("internet");
        month
            .add_bill(ids[1], "Phone", 1500, Some(18), true)
            .expect("phone");
        month
            .add_bill(ids[2], "Insurance", 4500, Some(28), true)
            .expect("insurance");
    }
}
