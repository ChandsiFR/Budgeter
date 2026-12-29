//! Three-way merge of the budget file when it changed on disk while the
//! desktop app was editing (e.g. the phone companion saved a change).

use crate::model::{Bill, BudgetData, Id, IncomeLine, Month, Purchase};
use std::collections::{BTreeMap, BTreeSet, HashSet};

trait MergeRow: Clone + PartialEq {
    fn row_id(&self) -> Id;
    fn set_row_id(&mut self, id: Id);
}

impl MergeRow for IncomeLine {
    fn row_id(&self) -> Id {
        self.id
    }
    fn set_row_id(&mut self, id: Id) {
        self.id = id;
    }
}

impl MergeRow for Bill {
    fn row_id(&self) -> Id {
        self.id
    }
    fn set_row_id(&mut self, id: Id) {
        self.id = id;
    }
}

impl MergeRow for Purchase {
    fn row_id(&self) -> Id {
        self.id
    }
    fn set_row_id(&mut self, id: Id) {
        self.id = id;
    }
}

fn index_rows<T: MergeRow>(rows: &[T]) -> BTreeMap<Id, &T> {
    rows.iter().map(|row| (row.row_id(), row)).collect()
}

fn months_by_key(data: &BudgetData) -> BTreeMap<&str, &Month> {
    data.months
        .iter()
        .map(|month| (month.key.as_str(), month))
        .collect()
}

fn merge_rows<T: MergeRow>(base: &[T], disk: &[T], local: &[T]) -> Vec<T> {
    let base_map = index_rows(base);
    let disk_map = index_rows(disk);
    let local_map = index_rows(local);
    let mut ids: BTreeSet<Id> = BTreeSet::new();
    ids.extend(base_map.keys().copied());
    ids.extend(disk_map.keys().copied());
    ids.extend(local_map.keys().copied());

    let mut out = Vec::new();
    for id in ids {
        let b = base_map.get(&id).copied();
        let d = disk_map.get(&id).copied();
        let l = local_map.get(&id).copied();
        if b.is_none() {
            // New on at least one side. Both sides adding a row with the same
            // id (concurrent allocation) keeps both; dedupe_ids renumbers one.
            match (d, l) {
                (Some(dv), Some(lv)) => {
                    out.push(lv.clone());
                    if dv != lv {
                        out.push(dv.clone());
                    }
                }
                (Some(v), None) | (None, Some(v)) => out.push(v.clone()),
                (None, None) => {}
            }
            continue;
        }
        // If local did not touch the row, take the disk state (including
        // deletions); otherwise local wins, even when both sides changed it.
        let chosen = if l == b { d } else { l };
        if let Some(row) = chosen {
            out.push(row.clone());
        }
    }
    out
}

fn merge_month(base: &Month, disk: &Month, local: &Month) -> Month {
    Month {
        key: local.key.clone(),
        income: merge_rows(&base.income, &disk.income, &local.income),
        bills: merge_rows(&base.bills, &disk.bills, &local.bills),
        purchases: merge_rows(&base.purchases, &disk.purchases, &local.purchases),
        savings_rate_pct: if local.savings_rate_pct != base.savings_rate_pct {
            local.savings_rate_pct
        } else {
            disk.savings_rate_pct
        },
        bills_target_pct: if local.bills_target_pct != base.bills_target_pct {
            local.bills_target_pct
        } else {
            disk.bills_target_pct
        },
        savings_target_pct: if local.savings_target_pct != base.savings_target_pct {
            local.savings_target_pct
        } else {
            disk.savings_target_pct
        },
    }
}

fn dedupe_ids<T: MergeRow>(rows: &mut [T], used: &mut HashSet<Id>, next_id: &mut Id) {
    for row in rows {
        let original = row.row_id();
        if !used.insert(original) {
            let mut fresh = *next_id;
            while used.contains(&fresh) {
                fresh = fresh.saturating_add(1);
            }
            row.set_row_id(fresh);
            used.insert(fresh);
            *next_id = fresh.saturating_add(1);
        }
    }
}

/// True when `candidate` is exactly what automatic rollover would create from
/// `previous` (same income labels/amounts, repeating bills unpaid, same rate
/// and targets, no purchases), ignoring freshly allocated row ids.
fn is_pristine_carry(candidate: &Month, previous: &Month) -> bool {
    if candidate.savings_rate_pct != previous.savings_rate_pct
        || candidate.bills_target_pct != previous.bills_target_pct
        || candidate.savings_target_pct != previous.savings_target_pct
        || !candidate.purchases.is_empty()
    {
        return false;
    }
    let income_matches = candidate.income.len() == previous.income.len()
        && candidate
            .income
            .iter()
            .zip(previous.income.iter())
            .all(|(c, p)| c.label == p.label && c.amount_cents == p.amount_cents);
    let previous_bills: Vec<&Bill> = previous.bills.iter().filter(|bill| bill.repeats).collect();
    let bills_match = candidate.bills.len() == previous_bills.len()
        && candidate
            .bills
            .iter()
            .zip(previous_bills.iter())
            .all(|(c, p)| {
                c.name == p.name
                    && c.amount_cents == p.amount_cents
                    && c.due_day == p.due_day
                    && c.repeats
                    && !c.paid
                    && c.paid_on.is_none()
            });
    income_matches && bills_match
}

/// Merge `local` (the desktop's in-memory edit) with `disk` (what the phone or
/// server wrote) relative to `base` (the last data both sides agreed on).
pub fn merge(base: &BudgetData, disk: &BudgetData, local: &BudgetData) -> BudgetData {
    let base_months = months_by_key(base);
    let disk_months = months_by_key(disk);
    let local_months = months_by_key(local);
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    keys.extend(base_months.keys().copied());
    keys.extend(disk_months.keys().copied());
    keys.extend(local_months.keys().copied());

    let mut months = Vec::new();
    for key in keys {
        let b = base_months.get(key).copied();
        let d = disk_months.get(key).copied();
        let l = local_months.get(key).copied();
        let merged = match (b, d, l) {
            (Some(b), Some(d), Some(l)) => merge_month(b, d, l),
            (Some(_), Some(d), None) => d.clone(),
            (Some(_), None, Some(l)) => l.clone(),
            (None, Some(d), Some(l)) => {
                // Both sides created the same new month independently (e.g.
                // the 1st of the month). If one side is just a pristine
                // rollover, the other side's copy (which may already contain
                // edits made in the new month) wins.
                match base.months.last() {
                    Some(previous) if is_pristine_carry(l, previous) => d.clone(),
                    Some(previous) if is_pristine_carry(d, previous) => l.clone(),
                    _ => l.clone(),
                }
            }
            (None, Some(d), None) => d.clone(),
            (None, None, Some(l)) => l.clone(),
            (Some(_), None, None) | (None, None, None) => continue,
        };
        months.push(merged);
    }

    let max_id = months
        .iter()
        .flat_map(|month| {
            month
                .income
                .iter()
                .map(|row| row.id)
                .chain(month.bills.iter().map(|row| row.id))
                .chain(month.purchases.iter().map(|row| row.id))
        })
        .max()
        .unwrap_or(0);
    let mut next_id = local
        .next_id
        .max(disk.next_id)
        .max(max_id.saturating_add(1));
    let mut used = HashSet::new();
    for month in &mut months {
        dedupe_ids(&mut month.income, &mut used, &mut next_id);
        dedupe_ids(&mut month.bills, &mut used, &mut next_id);
        dedupe_ids(&mut month.purchases, &mut used, &mut next_id);
    }

    let merged = BudgetData {
        version: local.version,
        settings: local.settings.clone(),
        next_id,
        months,
    };
    debug_assert!(
        merged.validate().is_ok(),
        "merge produced invalid budget: {:?}",
        merged.validate()
    );
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::summarize;
    use crate::lifecycle::ensure_open_month;
    use crate::model::{BudgetData, Id, Month};
    use chrono::NaiveDate;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn base_data() -> BudgetData {
        let mut data = BudgetData::new_empty();
        ensure_open_month(&mut data, date(2026, 12, 27));
        let salary = data.open_month().income[0].id;
        data.open_month_mut()
            .set_income_amount(salary, 185000)
            .unwrap();
        let help = data.open_month().income[1].id;
        data.open_month_mut()
            .set_income_amount(help, 14000)
            .unwrap();
        let rent = data.alloc_id();
        data.open_month_mut()
            .add_bill(rent, "Rent", 65000, Some(1), true)
            .unwrap();
        let elec = data.alloc_id();
        data.open_month_mut()
            .add_bill(elec, "Electricity", 7000, Some(5), true)
            .unwrap();
        data
    }

    fn bill_id(data: &BudgetData, name: &str) -> Id {
        data.open_month()
            .bills
            .iter()
            .find(|bill| bill.name == name)
            .map(|bill| bill.id)
            .expect("bill present")
    }

    fn month<'a>(data: &'a BudgetData, key: &str) -> &'a Month {
        data.months.iter().find(|m| m.key == key).expect("month")
    }

    #[test]
    fn unrelated_changes_both_survive() {
        let base = base_data();
        let rent = bill_id(&base, "Rent");

        let mut disk = base.clone();
        let lamp = disk.alloc_id();
        disk.open_month_mut()
            .add_purchase(lamp, "Lamp", 4000, date(2026, 12, 27))
            .unwrap();
        disk.open_month_mut()
            .set_bill_paid(rent, true, date(2026, 12, 27))
            .unwrap();

        let mut local = base.clone();
        let salary = local.open_month().income[0].id;
        local
            .open_month_mut()
            .set_income_amount(salary, 190000)
            .unwrap();

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let dec = merged.open_month();
        assert_eq!(dec.income[0].amount_cents, 190000);
        let rent_after = dec.bills.iter().find(|b| b.id == rent).unwrap();
        assert!(rent_after.paid);
        assert_eq!(rent_after.paid_on, Some(date(2026, 12, 27)));
        assert_eq!(dec.purchases.len(), 1);
        assert_eq!(dec.purchases[0].label, "Lamp");
    }

    #[test]
    fn same_row_conflict_prefers_local_and_other_disk_edits_keep() {
        let base = base_data();
        let rent = bill_id(&base, "Rent");
        let elec = bill_id(&base, "Electricity");

        let mut disk = base.clone();
        disk.open_month_mut()
            .update_bill(rent, "Rent", 70000, Some(1), true)
            .unwrap();
        disk.open_month_mut()
            .update_bill(elec, "Electricity", 7500, Some(5), true)
            .unwrap();

        let mut local = base.clone();
        local
            .open_month_mut()
            .update_bill(rent, "Rent", 66000, Some(1), true)
            .unwrap();

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let dec = merged.open_month();
        assert_eq!(
            dec.bills
                .iter()
                .find(|b| b.id == rent)
                .unwrap()
                .amount_cents,
            66000
        );
        assert_eq!(
            dec.bills
                .iter()
                .find(|b| b.id == elec)
                .unwrap()
                .amount_cents,
            7500
        );
    }

    #[test]
    fn adds_and_deletes_merge_by_id() {
        let mut base = base_data();
        let old_purchase = base.alloc_id();
        base.open_month_mut()
            .add_purchase(old_purchase, "Coffee", 300, date(2026, 12, 20))
            .unwrap();
        let help = base.open_month().income[1].id;
        let elec = bill_id(&base, "Electricity");

        // Phone/disk: adds a purchase, deletes State help, deletes Electricity.
        let mut disk = base.clone();
        let disk_purchase = disk.alloc_id();
        disk.open_month_mut()
            .add_purchase(disk_purchase, "Bus", 200, date(2026, 12, 27))
            .unwrap();
        disk.open_month_mut().remove_income(help).unwrap();
        disk.open_month_mut().delete_bill(elec).unwrap();

        // Desktop/local: removes the old purchase, edits Electricity, adds income.
        let mut local = base.clone();
        let local_income = local.alloc_id();
        let local_bill = local.alloc_id();
        local
            .open_month_mut()
            .remove_purchase(old_purchase)
            .unwrap();
        local
            .open_month_mut()
            .update_bill(elec, "Electricity", 7200, Some(5), true)
            .unwrap();
        local
            .open_month_mut()
            .add_income(local_income, "Bonus")
            .unwrap();
        local
            .open_month_mut()
            .add_bill(local_bill, "Gym", 3000, None, true)
            .unwrap();

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let dec = merged.open_month();

        let income_labels: Vec<&str> = dec.income.iter().map(|l| l.label.as_str()).collect();
        assert!(
            !income_labels.contains(&"State help"),
            "disk deletion applied"
        );
        assert!(income_labels.contains(&"Bonus"), "local addition kept");
        assert_eq!(income_labels.len(), 2);

        assert!(
            dec.purchases.iter().all(|p| p.id != old_purchase),
            "local purchase deletion kept"
        );
        assert!(
            dec.purchases.iter().any(|p| p.label == "Bus"),
            "disk purchase kept"
        );

        let elec_after = dec
            .bills
            .iter()
            .find(|b| b.name == "Electricity")
            .expect("locally edited row survives a disk delete");
        assert_eq!(elec_after.amount_cents, 7200);
        assert!(dec.bills.iter().any(|b| b.name == "Gym"));
    }

    #[test]
    fn both_added_rows_with_clashing_ids_are_both_kept() {
        let base = base_data();
        let mut disk = base.clone();
        let disk_purchase = disk.alloc_id();
        disk.open_month_mut()
            .add_purchase(disk_purchase, "Phone snack", 500, date(2026, 12, 27))
            .unwrap();
        let disk_income = disk.alloc_id();
        disk.open_month_mut()
            .add_income(disk_income, "Gift")
            .unwrap();

        let mut local = base.clone();
        let local_purchase = local.alloc_id(); // same id as disk's purchase
        local
            .open_month_mut()
            .add_purchase(local_purchase, "Desk lamp", 4500, date(2026, 12, 27))
            .unwrap();
        let local_bill = local.alloc_id(); // same id as disk's income line
        local
            .open_month_mut()
            .add_bill(local_bill, "Parking", 2000, None, false)
            .unwrap();

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let dec = merged.open_month();
        let labels: Vec<&str> = dec.purchases.iter().map(|p| p.label.as_str()).collect();
        assert!(labels.contains(&"Phone snack"));
        assert!(labels.contains(&"Desk lamp"));
        assert!(dec.income.iter().any(|l| l.label == "Gift"));
        assert!(dec.bills.iter().any(|b| b.name == "Parking"));
        let max_id = dec
            .income
            .iter()
            .map(|row| row.id)
            .chain(dec.bills.iter().map(|row| row.id))
            .chain(dec.purchases.iter().map(|row| row.id))
            .max()
            .unwrap();
        assert!(merged.next_id > max_id);
    }

    #[test]
    fn rollover_on_disk_only_is_kept_with_local_edits_to_old_month() {
        let base = base_data();
        let mut disk = base.clone();
        assert!(matches!(
            ensure_open_month(&mut disk, date(2027, 1, 2)),
            crate::lifecycle::MonthChange::RolledOver { .. }
        ));
        let jan = disk.alloc_id();
        disk.open_month_mut()
            .add_purchase(jan, "January lunch", 1500, date(2027, 1, 2))
            .unwrap();

        let mut local = base.clone();
        let salary = local.open_month().income[0].id;
        local
            .open_month_mut()
            .set_income_amount(salary, 190000)
            .unwrap();

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let keys: Vec<&str> = merged.months.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, vec!["2026-12", "2027-01"]);
        assert_eq!(month(&merged, "2026-12").income[0].amount_cents, 190000);
        assert_eq!(month(&merged, "2027-01").purchases.len(), 1);
    }

    #[test]
    fn settings_follow_local_and_next_id_is_raised() {
        let base = base_data();
        let mut disk = base.clone();
        disk.settings.default_bills_target_pct = 40;
        let mut local = base.clone();
        local.settings.currency_symbol = "£".to_string();
        local.set_language(crate::i18n::Lang::French);

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        assert_eq!(merged.settings.currency_symbol, "£");
        assert_eq!(merged.settings.default_bills_target_pct, 50);
        assert_eq!(merged.settings.language, crate::i18n::Lang::French);

        // next_id of the larger side wins even without new rows.
        let mut disk2 = base.clone();
        disk2.next_id = 50;
        let merged2 = merge(&base, &disk2, &base);
        assert_eq!(merged2.next_id, 50);
    }

    #[test]
    fn identical_changes_and_unchanged_data() {
        let base = base_data();
        let mut changed = base.clone();
        let salary = changed.open_month().income[0].id;
        changed
            .open_month_mut()
            .set_income_amount(salary, 190000)
            .unwrap();
        let both = merge(&base, &changed, &changed);
        assert_eq!(both, changed);
        assert_eq!(merge(&base, &base, &base), base);

        // Summaries agree after merging unrelated changes.
        let mut disk = base.clone();
        let lamp = disk.alloc_id();
        disk.open_month_mut()
            .add_purchase(lamp, "Lamp", 4000, date(2026, 12, 27))
            .unwrap();
        let merged = merge(&base, &disk, &base);
        assert_eq!(summarize(merged.open_month()).purchases_total, 4000);
    }

    #[test]
    fn both_sides_rolled_prefers_disk_when_local_is_pristine_carry() {
        let base = base_data();
        let mut disk = base.clone();
        assert!(matches!(
            ensure_open_month(&mut disk, date(2027, 1, 2)),
            crate::lifecycle::MonthChange::RolledOver { .. }
        ));
        let lamp = disk.alloc_id();
        disk.open_month_mut()
            .add_purchase(lamp, "Phone lamp", 3000, date(2027, 1, 2))
            .unwrap();
        let rent = bill_id(&disk, "Rent");
        disk.open_month_mut()
            .set_bill_paid(rent, true, date(2027, 1, 2))
            .unwrap();

        // Desktop rolled over on its own (pristine carry-over with its own ids).
        let mut local = base.clone();
        assert!(matches!(
            ensure_open_month(&mut local, date(2027, 1, 2)),
            crate::lifecycle::MonthChange::RolledOver { .. }
        ));

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let jan = month(&merged, "2027-01");
        assert_eq!(jan.purchases.len(), 1);
        assert_eq!(jan.purchases[0].label, "Phone lamp");
        assert!(
            jan.bills
                .iter()
                .any(|bill| bill.name == "Rent" && bill.paid)
        );
    }

    #[test]
    fn both_sides_rolled_prefers_local_when_local_was_edited_and_disk_is_pristine() {
        let base = base_data();
        let mut disk = base.clone();
        assert!(matches!(
            ensure_open_month(&mut disk, date(2027, 1, 2)),
            crate::lifecycle::MonthChange::RolledOver { .. }
        ));

        let mut local = base.clone();
        assert!(matches!(
            ensure_open_month(&mut local, date(2027, 1, 2)),
            crate::lifecycle::MonthChange::RolledOver { .. }
        ));
        let salary = local.open_month().income[0].id;
        local
            .open_month_mut()
            .set_income_amount(salary, 195000)
            .unwrap();

        let merged = merge(&base, &disk, &local);
        merged.validate().unwrap();
        let jan = month(&merged, "2027-01");
        assert_eq!(jan.income[0].amount_cents, 195000);
        assert!(jan.purchases.is_empty());
    }
}
