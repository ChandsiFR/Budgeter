use super::*;
use crate::format::format_money;
use crate::i18n::{self, Lang};
use crate::lifecycle::ensure_open_month;
use crate::model::BudgetData;
use chrono::NaiveDate;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{TempDir, tempdir};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn today() -> NaiveDate {
    date(2026, 12, 27)
}

fn meta<'a>(method: &'a str, target: &'a str) -> RequestMeta<'a> {
    RequestMeta {
        method,
        target,
        host: Some("127.0.0.1:3917"),
        origin: None,
        fetch_site: None,
    }
}

fn body_str(response: &Response) -> String {
    String::from_utf8_lossy(&response.body).to_string()
}

fn location(response: &Response) -> String {
    response
        .headers
        .iter()
        .find(|(name, _)| *name == "Location")
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

fn encode_component(input: &str) -> String {
    let mut out = String::new();
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn form(pairs: &[(&str, &str)]) -> Vec<u8> {
    pairs
        .iter()
        .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
        .collect::<Vec<_>>()
        .join("&")
        .into_bytes()
}

fn seed() -> BudgetData {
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

fn setup(data: &BudgetData) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("budget.json");
    storage::save(&path, data).unwrap();
    (dir, path)
}

fn get(path: &Path, target: &str, day: NaiveDate) -> Response {
    handle(&meta("GET", target), b"", path, day)
}

fn post(path: &Path, target: &str, body: &[u8], day: NaiveDate) -> Response {
    handle(&meta("POST", target), body, path, day)
}

fn disk(path: &Path) -> BudgetData {
    storage::read_primary(path).expect("valid budget on disk")
}

#[test]
fn healthz_and_prefix_forms() {
    let (_dir, path) = setup(&seed());
    for target in ["/healthz", "/budgeter/healthz"] {
        let response = get(&path, target, today());
        assert_eq!(response.status, 200);
        assert_eq!(body_str(&response), "ok");
    }
    let prefixed = get(&path, "/budgeter/", today());
    let bare = get(&path, "/", today());
    assert_eq!(prefixed.status, 200);
    assert_eq!(bare.status, 200);
    assert!(body_str(&prefixed).contains("<!doctype html>"));
    assert_eq!(body_str(&prefixed), body_str(&bare));

    assert_eq!(post(&path, "/healthz", b"", today()).status, 405);
    assert_eq!(get(&path, "/check", today()).status, 405);
    assert_eq!(get(&path, "/nope", today()).status, 404);
    assert_eq!(post(&path, "/nope", b"", today()).status, 404);
    assert_eq!(
        handle(&meta("PUT", "/budgeter/"), b"", &path, today()).status,
        405
    );
}

#[test]
fn static_assets_and_manifest() {
    let (_dir, path) = setup(&seed());
    let css = get(&path, "/budgeter/style.css", today());
    assert_eq!(css.status, 200);
    assert_eq!(css.content_type, "text/css; charset=utf-8");
    assert!(body_str(&css).contains("--hero-bg"));

    let js = get(&path, "/budgeter/app.js", today());
    assert_eq!(js.status, 200);
    assert!(body_str(&js).contains("data-confirm"));

    let manifest = get(&path, "/budgeter/manifest.webmanifest", today());
    assert_eq!(manifest.status, 200);
    let manifest_body = body_str(&manifest);
    assert!(manifest_body.contains("/budgeter/"));
    assert!(manifest_body.contains("standalone"));

    for icon in ["/budgeter/icon.png", "/budgeter/apple-touch-icon.png"] {
        let response = get(&path, icon, today());
        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "image/png");
        assert!(response.body.len() > 1000);
    }
}

#[test]
fn origin_guard_blocks_cross_site_posts() {
    let (_dir, path) = setup(&seed());
    let before = fs::read(&path).unwrap();
    let body = form(&[("label", "Snack"), ("amount", "5,00")]);

    let cross = RequestMeta {
        method: "POST",
        target: "/budgeter/purchases",
        host: Some("127.0.0.1:3917"),
        origin: Some("https://evil.example"),
        fetch_site: Some("cross-site"),
    };
    assert_eq!(handle(&cross, &body, &path, today()).status, 403);
    assert_eq!(fs::read(&path).unwrap(), before, "403 must not write");

    let cross_site_only = RequestMeta {
        origin: None,
        fetch_site: Some("cross-site"),
        ..cross
    };
    assert_eq!(handle(&cross_site_only, &body, &path, today()).status, 403);
    assert_eq!(fs::read(&path).unwrap(), before);

    let null_origin = RequestMeta {
        origin: Some("null"),
        fetch_site: None,
        ..cross
    };
    assert_eq!(handle(&null_origin, &body, &path, today()).status, 403);

    let same_origin = RequestMeta {
        method: "POST",
        target: "/budgeter/check",
        host: Some("pc.example.ts.net"),
        origin: Some("https://pc.example.ts.net"),
        fetch_site: Some("same-origin"),
    };
    let ok = handle(&same_origin, &form(&[("amount", "10")]), &path, today());
    assert_eq!(ok.status, 200);

    // Header-less clients (curl, tests) are allowed.
    let ok = post(&path, "/check", &form(&[("amount", "10")]), today());
    assert_eq!(ok.status, 200);
}

#[test]
fn dashboard_renders_money_copy_in_each_language() {
    let (_dir, path) = setup(&seed());
    let body = body_str(&get(&path, "/budgeter/", today()));
    // Income 1990, bills 720, savings 398 -> free 872,00 €
    let free = format_money(87200, "€");
    assert!(body.contains(&free), "free amount missing");
    assert!(body.contains(i18n::t(Lang::English, "money.title")));
    assert!(body.contains(i18n::t(Lang::English, "bills.title")));
    assert!(body.contains("Bills within 50% target"));
    assert!(body.contains("Savings on 20% target"));
    assert!(body.contains("/budgeter/style.css"));
    assert!(body.contains("Rent"));
    assert!(body.contains(&format_money(65000, "€")));

    let mut french = seed();
    french.set_language(Lang::French);
    let (_dir_fr, path_fr) = setup(&french);
    let body_fr = body_str(&get(&path_fr, "/budgeter/", today()));
    assert!(body_fr.contains(i18n::t(Lang::French, "money.title")));
    assert!(body_fr.contains(i18n::t(Lang::French, "bills.title")));
    assert!(body_fr.contains("Marquer payée"));

    let mut arabic = seed();
    arabic.set_language(Lang::Arabic);
    let (_dir_ar, path_ar) = setup(&arabic);
    let body_ar = body_str(&get(&path_ar, "/budgeter/", today()));
    assert!(body_ar.contains("dir=\"rtl\""));
    assert!(body_ar.contains("lang=\"ar\""));
}

#[test]
fn dashboard_and_edit_page_escape_user_text() {
    let mut data = seed();
    let evil = "<script>alert(\"x\")</script> & 'q'";
    let rent = data.open_month().bills[0].id;
    data.open_month_mut()
        .update_bill(rent, evil, 65000, Some(1), true)
        .unwrap();
    let salary = data.open_month().income[0].id;
    data.open_month_mut()
        .update_income_label(salary, evil)
        .unwrap();
    let lamp = data.alloc_id();
    data.open_month_mut()
        .add_purchase(lamp, "<b>Lamp</b>", 1200, today())
        .unwrap();
    let (_dir, path) = setup(&data);

    let body = body_str(&get(&path, "/budgeter/", today()));
    assert!(!body.contains("<script>alert"));
    assert!(!body.contains("<b>Lamp</b>"));
    assert!(body.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;q&#39;"));
    assert!(body.contains("&lt;b&gt;Lamp&lt;/b&gt;"));
    assert!(body.contains("data-confirm=\""));

    let edit = body_str(&get(
        &path,
        &format!("/budgeter/bills/{rent}/edit"),
        today(),
    ));
    assert!(!edit.contains("<script>alert"));
    assert!(edit.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;q&#39;"));
    assert!(edit.contains(i18n::t(Lang::English, "bill.edit_title")));

    // Unknown error keys are never reflected (the escaped labels above are).
    let unknown = body_str(&get(
        &path,
        "/budgeter/?error=%3Cb%3Ebad_error_key%3C%2Fb%3E",
        today(),
    ));
    assert!(!unknown.contains("bad_error_key"));
    assert!(!unknown.contains("<b>bad_error_key"));
    let known = body_str(&get(&path, "/budgeter/?error=err.amount_zero", today()));
    assert!(known.contains(i18n::t(Lang::English, "err.amount_zero")));
}

#[test]
fn check_verdicts_and_record_button() {
    let (_dir, path) = setup(&seed());

    // Fits: 520 <= 872 free.
    let yes = post(
        &path,
        "/budgeter/check",
        &form(&[("label", "Shoes"), ("amount", "520,00")]),
        today(),
    );
    assert_eq!(yes.status, 200);
    let yes_body = body_str(&yes);
    assert!(yes_body.contains(i18n::t(Lang::English, "check.yes_headline")));
    assert!(yes_body.contains(i18n::t(Lang::English, "check.record")));
    assert!(yes_body.contains("action=\"/budgeter/purchases\""));
    assert!(yes_body.contains("value=\"Shoes\""));
    assert!(yes_body.contains("value=\"520,00\""));

    // Too expensive but income exists: No verdict, still recordable.
    let no = post(
        &path,
        "/budgeter/check",
        &form(&[("amount", "900,00")]),
        today(),
    );
    let no_body = body_str(&no);
    assert!(no_body.contains(i18n::t(Lang::English, "check.no_headline")));
    assert!(no_body.contains(i18n::t(Lang::English, "check.record")));

    // Blank label defaults to Purchase in the hidden value (translated default).
    let unlabeled = post(
        &path,
        "/budgeter/check",
        &form(&[("amount", "10,00")]),
        today(),
    );
    assert!(body_str(&unlabeled).contains("value=\"Purchase\""));

    // Invalid / empty amounts redirect back with whitelisted errors.
    let empty = post(&path, "/budgeter/check", &form(&[("amount", "")]), today());
    assert_eq!(empty.status, 303);
    assert_eq!(location(&empty), "/budgeter/?error=err.amount_empty#check");
    let junk = post(
        &path,
        "/budgeter/check",
        &form(&[("amount", "abc")]),
        today(),
    );
    assert_eq!(location(&junk), "/budgeter/?error=err.amount_invalid#check");
    let zero = post(&path, "/budgeter/check", &form(&[("amount", "0")]), today());
    assert_eq!(location(&zero), "/budgeter/?error=err.amount_zero#check");

    // Already over: over copy.
    let mut over = BudgetData::new_empty();
    ensure_open_month(&mut over, today());
    let salary = over.open_month().income[0].id;
    over.open_month_mut()
        .set_income_amount(salary, 100000)
        .unwrap();
    over.open_month_mut().set_savings_rate(0).unwrap();
    let rent = over.alloc_id();
    over.open_month_mut()
        .add_bill(rent, "Rent", 120000, Some(1), true)
        .unwrap();
    let (_dir_over, path_over) = setup(&over);
    let over_response = post(
        &path_over,
        "/budgeter/check",
        &form(&[("amount", "50,00")]),
        today(),
    );
    let over_body = body_str(&over_response);
    assert!(over_body.contains(i18n::t(Lang::English, "check.over_headline")));

    // No income: needs-income copy and no record form.
    let mut empty_income = BudgetData::new_empty();
    ensure_open_month(&mut empty_income, today());
    let (_dir_empty, path_empty) = setup(&empty_income);
    let needs = post(
        &path_empty,
        "/budgeter/check",
        &form(&[("amount", "10,00")]),
        today(),
    );
    let needs_body = body_str(&needs);
    assert!(needs_body.contains(i18n::t(Lang::English, "check.needs_income_headline")));
    assert!(!needs_body.contains(i18n::t(Lang::English, "check.record")));
}

#[test]
fn purchases_add_default_label_and_remove() {
    let (_dir, path) = setup(&seed());

    let added = post(
        &path,
        "/budgeter/purchases",
        &form(&[("label", ""), ("amount", "12,50")]),
        today(),
    );
    assert_eq!(added.status, 303);
    assert_eq!(location(&added), "/budgeter/#purchases");
    let data = disk(&path);
    let month = data.open_month();
    assert_eq!(month.purchases.len(), 1);
    assert_eq!(month.purchases[0].label, "Purchase");
    assert_eq!(month.purchases[0].amount_cents, 1250);
    assert_eq!(month.purchases[0].added_on, today());
    let purchase_id = month.purchases[0].id;

    let before = fs::read(&path).unwrap();
    for bad_amount in ["0", "", "abc", "1,234"] {
        let bad = post(
            &path,
            "/budgeter/purchases",
            &form(&[("label", "x"), ("amount", bad_amount)]),
            today(),
        );
        assert_eq!(bad.status, 303);
        assert!(location(&bad).starts_with("/budgeter/?error=err.amount_"));
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "invalid purchase must not write"
        );
    }

    let second = post(
        &path,
        "/budgeter/purchases",
        &form(&[("label", "Coffee"), ("amount", "3,20")]),
        today(),
    );
    assert_eq!(second.status, 303);
    let data = disk(&path);
    assert_eq!(data.open_month().purchases.len(), 2);
    assert_eq!(data.open_month().purchases[1].label, "Coffee");
    assert_eq!(data.open_month().purchases[1].amount_cents, 320);

    let removed = post(
        &path,
        &format!("/budgeter/purchases/{purchase_id}/remove"),
        b"",
        today(),
    );
    assert_eq!(removed.status, 303);
    assert_eq!(location(&removed), "/budgeter/#purchases");
    let data = disk(&path);
    assert_eq!(data.open_month().purchases.len(), 1);
    assert_eq!(data.open_month().purchases[0].label, "Coffee");
}

#[test]
fn bills_add_edit_toggle_delete() {
    let (_dir, path) = setup(&seed());
    let original = disk(&path);
    let rent = original.open_month().bills[0].id;

    let added = post(
        &path,
        "/budgeter/bills/add",
        &form(&[
            ("name", "Internet"),
            ("amount", "35,00"),
            ("due_day", "12"),
            ("repeats", "on"),
        ]),
        today(),
    );
    assert_eq!(added.status, 303);
    assert_eq!(location(&added), "/budgeter/#bills");
    let data = disk(&path);
    let internet = data
        .open_month()
        .bills
        .iter()
        .find(|bill| bill.name == "Internet")
        .expect("new bill saved");
    assert_eq!(internet.amount_cents, 3500);
    assert_eq!(internet.due_day, Some(12));
    assert!(internet.repeats);
    let internet_id = internet.id;

    let before = fs::read(&path).unwrap();
    let bad_name = post(
        &path,
        "/budgeter/bills/add",
        &form(&[("name", ""), ("amount", "10,00"), ("repeats", "on")]),
        today(),
    );
    assert!(location(&bad_name).ends_with("#add-bill"));
    assert!(location(&bad_name).contains("error=bill.name_error"));
    let bad_due = post(
        &path,
        "/budgeter/bills/add",
        &form(&[("name", "Gym"), ("amount", "10,00"), ("due_day", "40")]),
        today(),
    );
    assert!(location(&bad_due).contains("error=bill.due_error"));
    let bad_amount = post(
        &path,
        "/budgeter/bills/add",
        &form(&[("name", "Gym"), ("amount", "0")]),
        today(),
    );
    assert!(location(&bad_amount).contains("error=err.amount_zero"));
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "invalid bills must not write"
    );

    let edit_page = get(&path, &format!("/budgeter/bills/{rent}/edit"), today());
    assert_eq!(edit_page.status, 200);
    let edit_html = body_str(&edit_page);
    assert!(edit_html.contains("value=\"Rent\""));
    assert!(edit_html.contains("value=\"650,00\""));
    assert!(edit_html.contains("value=\"1\""));
    assert!(edit_html.contains("checked"));

    let updated = post(
        &path,
        &format!("/budgeter/bills/{rent}/edit"),
        &form(&[("name", "Rent"), ("amount", "660,00"), ("due_day", "")]),
        today(),
    );
    assert_eq!(updated.status, 303);
    assert_eq!(location(&updated), "/budgeter/#bills");
    let data = disk(&path);
    let rent_after = data
        .open_month()
        .bills
        .iter()
        .find(|bill| bill.id == rent)
        .unwrap();
    assert_eq!(rent_after.amount_cents, 66000);
    assert_eq!(rent_after.due_day, None);
    assert!(!rent_after.repeats);

    let bad_edit = post(
        &path,
        &format!("/budgeter/bills/{rent}/edit"),
        &form(&[("name", ""), ("amount", "660,00")]),
        today(),
    );
    assert_eq!(
        location(&bad_edit),
        format!("/budgeter/bills/{rent}/edit?error=bill.name_error")
    );

    let toggled = post(
        &path,
        &format!("/budgeter/bills/{rent}/toggle"),
        b"",
        today(),
    );
    assert_eq!(toggled.status, 303);
    let paid = disk(&path)
        .open_month()
        .bills
        .iter()
        .find(|bill| bill.id == rent)
        .unwrap()
        .clone();
    assert!(paid.paid);
    assert_eq!(paid.paid_on, Some(today()));
    post(
        &path,
        &format!("/budgeter/bills/{rent}/toggle"),
        b"",
        today(),
    );
    let unpaid = disk(&path)
        .open_month()
        .bills
        .iter()
        .find(|bill| bill.id == rent)
        .unwrap()
        .clone();
    assert!(!unpaid.paid);
    assert_eq!(unpaid.paid_on, None);

    let deleted = post(
        &path,
        &format!("/budgeter/bills/{internet_id}/delete"),
        b"",
        today(),
    );
    assert_eq!(deleted.status, 303);
    assert!(
        disk(&path)
            .open_month()
            .bills
            .iter()
            .all(|bill| bill.id != internet_id)
    );

    let missing = get(&path, "/budgeter/bills/999999/edit", today());
    assert_eq!(missing.status, 303);
    assert_eq!(location(&missing), "/budgeter/#bills");
}

#[test]
fn income_add_update_remove() {
    let (_dir, path) = setup(&seed());
    let original = disk(&path);
    let salary = original.open_month().income[0].id;
    let help = original.open_month().income[1].id;

    let added = post(
        &path,
        "/budgeter/income/add",
        &form(&[("label", ""), ("amount", "")]),
        today(),
    );
    assert_eq!(added.status, 303);
    assert_eq!(location(&added), "/budgeter/#income");
    let data = disk(&path);
    assert_eq!(data.open_month().income.len(), 3);
    assert_eq!(data.open_month().income[2].label, "Other income");
    assert_eq!(data.open_month().income[2].amount_cents, 0);
    let other = data.open_month().income[2].id;

    let updated = post(
        &path,
        &format!("/budgeter/income/{salary}/update"),
        &form(&[("label", "Salaire"), ("amount", "1 900,50")]),
        today(),
    );
    assert_eq!(updated.status, 303);
    let data = disk(&path);
    let salary_after = data
        .open_month()
        .income
        .iter()
        .find(|line| line.id == salary)
        .unwrap();
    assert_eq!(salary_after.label, "Salaire");
    assert_eq!(salary_after.amount_cents, 190050);

    let before = fs::read(&path).unwrap();
    let bad_label = post(
        &path,
        &format!("/budgeter/income/{salary}/update"),
        &form(&[("label", ""), ("amount", "10")]),
        today(),
    );
    assert!(location(&bad_label).contains("error=err.income_label"));
    let bad_amount = post(
        &path,
        &format!("/budgeter/income/{salary}/update"),
        &form(&[("label", "Salaire"), ("amount", "oops")]),
        today(),
    );
    assert!(location(&bad_amount).contains("error=err.amount_invalid"));
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "invalid income updates must not write"
    );

    let removed = post(
        &path,
        &format!("/budgeter/income/{help}/remove"),
        b"",
        today(),
    );
    assert_eq!(removed.status, 303);
    assert_eq!(location(&removed), "/budgeter/#income");
    assert_eq!(disk(&path).open_month().income.len(), 2);

    // Remove the added line, then the last remaining one must be refused quietly.
    post(
        &path,
        &format!("/budgeter/income/{other}/remove"),
        b"",
        today(),
    );
    assert_eq!(disk(&path).open_month().income.len(), 1);
    let last = disk(&path).open_month().income[0].id;
    let before = fs::read(&path).unwrap();
    let refused = post(
        &path,
        &format!("/budgeter/income/{last}/remove"),
        b"",
        today(),
    );
    assert_eq!(refused.status, 303);
    assert_eq!(location(&refused), "/budgeter/#income");
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "last income line must stay"
    );
    assert_eq!(disk(&path).open_month().income.len(), 1);
}

#[test]
fn server_rollover_saves_new_month() {
    let mut data = BudgetData::new_empty();
    ensure_open_month(&mut data, date(2026, 11, 10));
    let salary = data.open_month().income[0].id;
    data.open_month_mut()
        .set_income_amount(salary, 150000)
        .unwrap();
    let help = data.open_month().income[1].id;
    data.open_month_mut().remove_income(help).unwrap();
    let rent = data.alloc_id();
    data.open_month_mut()
        .add_bill(rent, "Rent", 50000, Some(1), true)
        .unwrap();
    let dentist = data.alloc_id();
    data.open_month_mut()
        .add_bill(dentist, "Dentist", 8000, None, false)
        .unwrap();
    let (_dir, path) = setup(&data);

    let response = get(&path, "/budgeter/", today());
    assert_eq!(response.status, 200);
    let data = disk(&path);
    let keys: Vec<&str> = data.months.iter().map(|month| month.key.as_str()).collect();
    assert_eq!(keys, vec!["2026-11", "2026-12"]);
    let dec = data.open_month();
    assert_eq!(dec.key, "2026-12");
    assert_eq!(dec.income.len(), 1);
    assert_eq!(dec.income[0].amount_cents, 150000);
    assert_eq!(dec.bills.len(), 1);
    assert_eq!(dec.bills[0].name, "Rent");
    assert!(!dec.bills[0].paid);

    let purchase = post(
        &path,
        "/budgeter/purchases",
        &form(&[("label", "Bread"), ("amount", "2,50")]),
        today(),
    );
    assert_eq!(purchase.status, 303);
    let data = disk(&path);
    assert_eq!(data.open_month().key, "2026-12");
    assert_eq!(data.open_month().purchases.len(), 1);
    assert_eq!(data.open_month().purchases[0].amount_cents, 250);
    assert_eq!(data.months[0].purchases.len(), 0);
}

#[test]
fn corrupt_or_newer_file_returns_503_without_writing() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("budget.json");

    fs::write(&path, "{ broken").unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(get(&path, "/budgeter/", today()).status, 503);
    assert_eq!(
        post(
            &path,
            "/budgeter/purchases",
            &form(&[("amount", "5,00")]),
            today()
        )
        .status,
        503
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("budget.json.bak").exists());

    fs::write(&path, r#"{"version":2}"#).unwrap();
    let before = fs::read(&path).unwrap();
    let response = get(&path, "/budgeter/", today());
    assert_eq!(response.status, 503);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("budget.json.bak").exists());

    // Fresh file: created and saved as a valid current month.
    let fresh_path = dir.path().join("fresh.json");
    let fresh = get(&fresh_path, "/budgeter/", today());
    assert_eq!(fresh.status, 200);
    let created = storage::read_primary(&fresh_path).expect("fresh file saved");
    assert_eq!(created.months.len(), 1);
    assert_eq!(created.open_month().key, "2026-12");
}

#[test]
fn error_query_whitelist_and_bad_body() {
    let (_dir, path) = setup(&seed());
    let known = body_str(&get(&path, "/budgeter/?error=err.amount_zero", today()));
    assert!(known.contains(i18n::t(Lang::English, "err.amount_zero")));
    let unknown = body_str(&get(
        &path,
        "/budgeter/?error=definitely_not_a_key",
        today(),
    ));
    assert!(!unknown.contains("definitely_not_a_key"));

    let huge = vec![b'a'; actions::MAX_BODY_BYTES + 1];
    let too_large = post(&path, "/budgeter/check", &huge, today());
    assert_eq!(too_large.status, 413);

    // Delete/remove of unknown ids is a quiet redirect, never a panic.
    let missing_purchase = post(&path, "/budgeter/purchases/424242/remove", b"", today());
    assert_eq!(missing_purchase.status, 303);
    let missing_bill = post(&path, "/budgeter/bills/424242/toggle", b"", today());
    assert_eq!(missing_bill.status, 303);
    assert_eq!(disk(&path), seed());
}
