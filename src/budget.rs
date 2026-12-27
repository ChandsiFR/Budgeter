//! Pure budget maths: totals, percentage guide and affordability.

use crate::model::{Cents, Month};

/// Whole-percent value. `u64` keeps extreme ratios (tiny income, huge bill)
/// from overflowing while still being cheap to format.
pub type Pct = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetState {
    Within,
    OnTarget,
    Over { points: Pct },
    Below { points: Pct },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideStatus {
    pub bills: TargetState,
    pub savings: TargetState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSummary {
    pub income_total: Cents,
    pub bills_total: Cents,
    pub paid_bills_total: Cents,
    pub unpaid_bills_total: Cents,
    pub savings_cents: Cents,
    pub purchases_total: Cents,
    pub free_before_purchases: Cents,
    pub free_remaining: Cents,
    pub bill_shares: Vec<Option<Pct>>,
    pub bills_share: Option<Pct>,
    pub savings_share: Option<Pct>,
    pub purchases_share: Option<Pct>,
    pub free_share: Option<Pct>,
    pub guide: Option<GuideStatus>,
    pub bar_denominator: Cents,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Affordability {
    NeedsIncome,
    Yes {
        remaining_after: Cents,
    },
    No {
        free_remaining: Cents,
        shortfall: Cents,
    },
}

fn clamp_cents(value: i128) -> Cents {
    value.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as Cents
}

/// Whole-percent share, rounded half-up. Returns `None` when `whole <= 0` or
/// `part < 0`, so callers never divide by zero or show nonsense.
pub fn share_pct(part: Cents, whole: Cents) -> Option<Pct> {
    if whole <= 0 || part < 0 {
        return None;
    }
    let part = i128::from(part);
    let whole = i128::from(whole);
    let pct = (part * 100 + whole / 2) / whole;
    Some(u64::try_from(pct).unwrap_or(u64::MAX))
}

/// Savings amount for a month: half-up rounding, integer maths only.
pub fn savings_for(income_total: Cents, rate_pct: u8) -> Cents {
    if income_total <= 0 || rate_pct == 0 {
        return 0;
    }
    let income = i128::from(income_total);
    let rate = i128::from(rate_pct);
    clamp_cents((income * rate + 50) / 100)
}

fn guide_for(
    income_total: Cents,
    bills_share: Option<Pct>,
    savings_share: Option<Pct>,
    bills_target_pct: u8,
    savings_target_pct: u8,
) -> Option<GuideStatus> {
    if income_total <= 0 {
        return None;
    }
    let bills_actual = bills_share.unwrap_or(0);
    let bills_target = u64::from(bills_target_pct);
    let bills = if bills_actual <= bills_target {
        TargetState::Within
    } else {
        TargetState::Over {
            points: bills_actual - bills_target,
        }
    };

    let savings_actual = savings_share.unwrap_or(0);
    let savings_target = u64::from(savings_target_pct);
    let savings = if savings_actual >= savings_target {
        TargetState::OnTarget
    } else {
        TargetState::Below {
            points: savings_target - savings_actual,
        }
    };

    Some(GuideStatus { bills, savings })
}

/// Summarise one month into every number the dashboard needs.
pub fn summarize(month: &Month) -> MonthSummary {
    let income_total = clamp_cents(
        month
            .income
            .iter()
            .map(|line| i128::from(line.amount_cents))
            .sum(),
    );
    let bills_total = clamp_cents(
        month
            .bills
            .iter()
            .map(|bill| i128::from(bill.amount_cents))
            .sum(),
    );
    let paid_bills_total = clamp_cents(
        month
            .bills
            .iter()
            .filter(|bill| bill.paid)
            .map(|bill| i128::from(bill.amount_cents))
            .sum(),
    );
    let unpaid_bills_total = bills_total.saturating_sub(paid_bills_total);
    let savings_cents = savings_for(income_total, month.savings_rate_pct);
    let purchases_total = clamp_cents(
        month
            .purchases
            .iter()
            .map(|purchase| i128::from(purchase.amount_cents))
            .sum(),
    );

    let free_before_purchases =
        clamp_cents(i128::from(income_total) - i128::from(bills_total) - i128::from(savings_cents));
    let free_remaining =
        clamp_cents(i128::from(free_before_purchases) - i128::from(purchases_total));

    let income_positive = income_total > 0;
    let bill_shares = month
        .bills
        .iter()
        .map(|bill| {
            if income_positive {
                share_pct(bill.amount_cents, income_total)
            } else {
                None
            }
        })
        .collect();

    let (bills_share, savings_share, purchases_share, free_share) = if income_positive {
        (
            share_pct(bills_total, income_total),
            share_pct(savings_cents, income_total),
            share_pct(purchases_total, income_total),
            if free_remaining >= 0 {
                share_pct(free_remaining, income_total)
            } else {
                None
            },
        )
    } else {
        (None, None, None, None)
    };

    let guide = guide_for(
        income_total,
        bills_share,
        savings_share,
        month.bills_target_pct,
        month.savings_target_pct,
    );

    let outflows =
        i128::from(bills_total) + i128::from(savings_cents) + i128::from(purchases_total);
    let bar_denominator = clamp_cents(i128::from(income_total).max(outflows).max(0));

    MonthSummary {
        income_total,
        bills_total,
        paid_bills_total,
        unpaid_bills_total,
        savings_cents,
        purchases_total,
        free_before_purchases,
        free_remaining,
        bill_shares,
        bills_share,
        savings_share,
        purchases_share,
        free_share,
        guide,
        bar_denominator,
    }
}

/// Decide whether a positive purchase amount fits in the free remainder.
/// Savings are never touched.
pub fn check_purchase(amount_cents: Cents, summary: &MonthSummary) -> Affordability {
    if summary.income_total == 0 {
        return Affordability::NeedsIncome;
    }
    if amount_cents <= summary.free_remaining {
        Affordability::Yes {
            remaining_after: clamp_cents(
                i128::from(summary.free_remaining) - i128::from(amount_cents),
            ),
        }
    } else {
        Affordability::No {
            free_remaining: summary.free_remaining,
            shortfall: clamp_cents(i128::from(amount_cents) - i128::from(summary.free_remaining)),
        }
    }
}

/// Whether the "Record purchase" button may be offered (spec §5.5).
pub fn record_purchase_available(income_total: Cents, amount_cents: Cents) -> bool {
    income_total > 0 && amount_cents > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::MAX_AMOUNT_CENTS;
    use crate::model::Month;
    use chrono::NaiveDate;

    fn month_with(
        income: &[i64],
        bills: &[(&str, i64, bool)],
        savings_rate: u8,
        bills_target: u8,
        savings_target: u8,
    ) -> Month {
        let mut month = Month {
            key: "2026-12".to_string(),
            income: Vec::new(),
            bills: Vec::new(),
            purchases: Vec::new(),
            savings_rate_pct: savings_rate,
            bills_target_pct: bills_target,
            savings_target_pct: savings_target,
        };
        for (i, cents) in income.iter().enumerate() {
            let id = 1 + i as u64;
            month.add_income(id, &format!("Income {}", i + 1)).unwrap();
            month.set_income_amount(id, *cents).unwrap();
        }
        for (i, (name, cents, repeats)) in bills.iter().enumerate() {
            let id = 1000 + i as u64;
            month.add_bill(id, name, *cents, None, *repeats).unwrap();
        }
        month
    }

    fn push_purchase(month: &mut Month, label: &str, cents: Cents) {
        let id = 5000 + month.purchases.len() as u64;
        let date = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        month.add_purchase(id, label, cents, date).unwrap();
    }

    fn worked_month() -> Month {
        month_with(
            &[185000, 14000],
            &[
                ("Rent", 65000, true),
                ("Electricity", 7000, true),
                ("Internet", 3500, true),
                ("Phone", 1500, true),
                ("Insurance", 4500, true),
            ],
            20,
            50,
            20,
        )
    }

    #[test]
    fn worked_example() {
        let summary = summarize(&worked_month());
        assert_eq!(summary.income_total, 199000);
        assert_eq!(summary.bills_total, 81500);
        assert_eq!(summary.paid_bills_total, 0);
        assert_eq!(summary.unpaid_bills_total, 81500);
        assert_eq!(summary.savings_cents, 39800);
        assert_eq!(summary.purchases_total, 0);
        assert_eq!(summary.free_before_purchases, 77700);
        assert_eq!(summary.free_remaining, 77700);
        assert_eq!(
            summary.bill_shares,
            vec![Some(33), Some(4), Some(2), Some(1), Some(2)]
        );
        assert_eq!(summary.bills_share, Some(41));
        assert_eq!(summary.savings_share, Some(20));
        assert_eq!(summary.purchases_share, Some(0));
        assert_eq!(summary.free_share, Some(39));
        let guide = summary.guide.clone().expect("guide with income");
        assert_eq!(guide.bills, TargetState::Within);
        assert_eq!(guide.savings, TargetState::OnTarget);
        assert_eq!(summary.bar_denominator, 199000);
        assert_eq!(
            check_purchase(52000, &summary),
            Affordability::Yes {
                remaining_after: 25700
            }
        );
    }

    #[test]
    fn no_answers_and_exact_boundary() {
        let summary = summarize(&worked_month());
        assert_eq!(
            check_purchase(77700, &summary),
            Affordability::Yes { remaining_after: 0 }
        );
        assert_eq!(
            check_purchase(77701, &summary),
            Affordability::No {
                free_remaining: 77700,
                shortfall: 1
            }
        );
    }

    #[test]
    fn purchases_reduce_only_free() {
        let mut month = worked_month();
        push_purchase(&mut month, "Dishwasher", 50000);
        push_purchase(&mut month, "Lunch", 2000);
        let summary = summarize(&month);
        assert_eq!(summary.purchases_total, 52000);
        assert_eq!(summary.free_before_purchases, 77700);
        assert_eq!(summary.free_remaining, 25700);
        assert_eq!(summary.bills_total, 81500);
        assert_eq!(summary.savings_cents, 39800);
        assert_eq!(summary.purchases_share, Some(26));
        assert_eq!(summary.free_share, Some(13));
        assert_eq!(
            check_purchase(30000, &summary),
            Affordability::No {
                free_remaining: 25700,
                shortfall: 4300
            }
        );
        assert!(record_purchase_available(199000, 52000));
        assert!(!record_purchase_available(0, 52000));
        assert!(!record_purchase_available(199000, 0));
    }

    #[test]
    fn over_budget_states() {
        let summary = summarize(&month_with(&[100000], &[("Rent", 120000, true)], 0, 50, 20));
        assert_eq!(summary.savings_cents, 0);
        assert_eq!(summary.free_before_purchases, -20000);
        assert_eq!(summary.free_remaining, -20000);
        assert_eq!(summary.free_share, None);
        assert_eq!(summary.bills_share, Some(120));
        assert_eq!(summary.savings_share, Some(0));
        let guide = summary.guide.clone().expect("guide with income");
        assert_eq!(guide.bills, TargetState::Over { points: 70 });
        assert_eq!(guide.savings, TargetState::Below { points: 20 });
        assert_eq!(
            check_purchase(5000, &summary),
            Affordability::No {
                free_remaining: -20000,
                shortfall: 25000
            }
        );
        assert_eq!(summary.bar_denominator, 120000);
    }

    #[test]
    fn rounding_is_half_up() {
        assert_eq!(savings_for(3, 20), 1);
        assert_eq!(savings_for(1, 20), 0);
        assert_eq!(savings_for(5, 10), 1);
        assert_eq!(savings_for(100100, 20), 20020);
        assert_eq!(share_pct(1, 3), Some(33));
        assert_eq!(share_pct(1, 200), Some(1));
        assert_eq!(share_pct(5, 0), None);
        assert_eq!(share_pct(-1, 100), None);
        assert_eq!(share_pct(0, 100), Some(0));
    }

    #[test]
    fn zero_income() {
        let summary = summarize(&month_with(&[0], &[("Rent", 50000, true)], 20, 50, 20));
        assert_eq!(summary.income_total, 0);
        assert_eq!(summary.bills_share, None);
        assert_eq!(summary.savings_share, None);
        assert_eq!(summary.purchases_share, None);
        assert_eq!(summary.free_share, None);
        assert_eq!(summary.bill_shares, vec![None]);
        assert_eq!(summary.guide, None);
        assert_eq!(summary.savings_cents, 0);
        assert_eq!(savings_for(0, 20), 0);
        assert_eq!(summary.bar_denominator, 50000);
        assert_eq!(check_purchase(100, &summary), Affordability::NeedsIncome);
    }

    #[test]
    fn guide_thresholds() {
        let at = summarize(&month_with(&[100000], &[("Rent", 50000, true)], 0, 50, 0));
        let guide = at.guide.clone().unwrap();
        assert_eq!(guide.bills, TargetState::Within);
        assert_eq!(guide.savings, TargetState::OnTarget);

        let over = summarize(&month_with(&[100000], &[("Rent", 51000, true)], 0, 50, 0));
        assert_eq!(over.guide.unwrap().bills, TargetState::Over { points: 1 });

        let below_month = month_with(&[100000], &[], 19, 50, 20);
        let below = summarize(&below_month);
        assert_eq!(below.savings_cents, 19000);
        assert_eq!(below.savings_share, Some(19));
        assert_eq!(below.free_before_purchases, 81000);
        let guide = below.guide.unwrap();
        assert_eq!(guide.bills, TargetState::Within);
        assert_eq!(guide.savings, TargetState::Below { points: 1 });

        let zero_rate = summarize(&month_with(&[100000], &[], 0, 50, 20));
        assert_eq!(zero_rate.savings_cents, 0);
        assert_eq!(
            zero_rate.guide.unwrap().savings,
            TargetState::Below { points: 20 }
        );
    }

    #[test]
    fn extreme_ratio_no_overflow() {
        let summary = summarize(&month_with(
            &[1],
            &[("Rent", MAX_AMOUNT_CENTS, true)],
            0,
            50,
            20,
        ));
        let actual = share_pct(MAX_AMOUNT_CENTS, 1).expect("positive income");
        assert_eq!(actual, 9_999_999_999_900);
        assert_eq!(summary.bills_share, Some(actual));
        let guide = summary.guide.expect("guide with income");
        assert_eq!(
            guide.bills,
            TargetState::Over {
                points: actual - 50
            }
        );
        assert_eq!(summary.free_remaining, 1 - MAX_AMOUNT_CENTS);
        assert_eq!(summary.bar_denominator, MAX_AMOUNT_CENTS);
    }
}
