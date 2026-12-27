//! Write a deterministic demo budget to a given path (never the real APPDATA
//! file unless you explicitly pass it).
//! Usage: cargo run --example seed_demo -- <output-path>

use budgeter::lifecycle::ensure_open_month;
use budgeter::model::BudgetData;
use budgeter::storage;
use chrono::Local;
use std::path::PathBuf;

fn main() {
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .expect("usage: seed_demo <output-path>");
    let today = Local::now().date_naive();

    let mut data = BudgetData::new_empty();
    ensure_open_month(&mut data, today);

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

    let ids: Vec<u64> = (0..5).map(|_| data.alloc_id()).collect();
    {
        let month = data.open_month_mut();
        month
            .add_bill(ids[0], "Rent", 65000, Some(1), true)
            .expect("rent");
        month
            .add_bill(ids[1], "Electricity", 7000, Some(5), true)
            .expect("electricity");
        month
            .add_bill(ids[2], "Internet", 3500, Some(12), true)
            .expect("internet");
        month
            .add_bill(ids[3], "Phone", 1500, Some(18), true)
            .expect("phone");
        month
            .add_bill(ids[4], "Insurance", 4500, Some(28), true)
            .expect("insurance");
        month
            .set_bill_paid(ids[1], true, today)
            .expect("paid electricity");
    }

    storage::save(&output, &data).expect("save demo budget");
    println!("{}", output.display());
}
