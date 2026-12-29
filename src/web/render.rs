//! Server-rendered HTML for the phone companion (no template engine, no JS
//! framework). Every dynamic value goes through `escape_html`.

use super::actions::{CheckOutcome, CheckVerdict, amount_value};
use crate::budget::{MonthSummary, TargetState};
use crate::format::{format_date_fr, format_money};
use crate::i18n::{self, Lang};
use crate::lifecycle::due_date;
use crate::model::{Bill, BudgetData, Cents, Month};
use std::fmt::Write as _;

pub const STYLE_CSS: &str = include_str!("style.css");
pub const APP_JS: &str = include_str!("app.js");
pub const ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");
pub const MANIFEST_JSON: &str = r##"{"name":"Budgeter","short_name":"Budgeter","start_url":"/budgeter/","scope":"/budgeter/","display":"standalone","background_color":"#F4EFE6","theme_color":"#1E4A3F","icons":[{"src":"/budgeter/icon.png","sizes":"256x256","type":"image/png"}]}"##;

/// Whitelisted flash-error keys; returns a `'static` key safe for `i18n::t`.
pub fn static_error_key(key: &str) -> Option<&'static str> {
    match key {
        "err.amount_empty" => Some("err.amount_empty"),
        "err.amount_zero" => Some("err.amount_zero"),
        "err.amount_decimals" => Some("err.amount_decimals"),
        "err.amount_large" => Some("err.amount_large"),
        "err.amount_invalid" => Some("err.amount_invalid"),
        "err.income_label" => Some("err.income_label"),
        "bill.name_error" => Some("bill.name_error"),
        "bill.due_error" => Some("bill.due_error"),
        _ => None,
    }
}

pub fn is_known_error_key(key: &str) -> bool {
    static_error_key(key).is_some()
}

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn esc(value: &str) -> String {
    escape_html(value)
}

fn dir_for(lang: Lang) -> &'static str {
    if matches!(lang, Lang::Arabic) {
        "rtl"
    } else {
        "ltr"
    }
}

fn page_shell(lang: Lang, month_label: &str, body: &str) -> String {
    let title = format!("Budgeter — {month_label}");
    format!(
        "<!doctype html>\n<html lang=\"{code}\" dir=\"{dir}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\">\n<meta name=\"theme-color\" content=\"#1E4A3F\">\n<title>{title}</title>\n<link rel=\"manifest\" href=\"/budgeter/manifest.webmanifest\">\n<link rel=\"apple-touch-icon\" href=\"/budgeter/apple-touch-icon.png\">\n<link rel=\"stylesheet\" href=\"/budgeter/style.css\">\n<script defer src=\"/budgeter/app.js\"></script>\n</head>\n<body>\n<main class=\"shell\">\n{body}\n</main>\n</body>\n</html>\n",
        code = lang.code(),
        dir = dir_for(lang),
        title = esc(&title),
    )
}

fn top_bar(month_label: &str) -> String {
    format!(
        "<header class=\"top\">\n<img class=\"logo\" src=\"/budgeter/icon.png\" alt=\"\" width=\"32\" height=\"32\">\n<span class=\"wordmark\">Budgeter</span>\n<span class=\"month\">{}</span>\n</header>\n",
        esc(month_label)
    )
}

fn banner(lang: Lang, error_key: Option<&str>) -> String {
    match error_key.and_then(static_error_key) {
        Some(key) => format!(
            "<div class=\"banner error\" role=\"alert\">{}</div>\n",
            esc(i18n::t(lang, key))
        ),
        None => String::new(),
    }
}

pub fn error_page(title: &str, message: &str) -> String {
    let body = format!(
        "<div class=\"card\">\n<h1>{}</h1>\n<p>{}</p>\n</div>\n",
        esc(title),
        esc(message)
    );
    format!(
        "<!doctype html>\n<html lang=\"en\" dir=\"ltr\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<link rel=\"stylesheet\" href=\"/budgeter/style.css\">\n</head>\n<body>\n<main class=\"shell\">\n{}\n</main>\n</body>\n</html>\n",
        esc(title),
        body
    )
}

fn pct_text(share: Option<u64>) -> String {
    format!("{}%", share.unwrap_or(0))
}

fn basis_points_width(amount: Cents, denominator: Cents) -> String {
    if denominator <= 0 || amount <= 0 {
        return "0.00%".to_string();
    }
    let bp = (i128::from(amount) * 10_000 / i128::from(denominator)).max(1) as i64;
    format!("{}.{:02}%", bp / 100, bp % 100)
}

pub fn dashboard(
    data: &BudgetData,
    check: Option<&CheckOutcome>,
    error_key: Option<&str>,
) -> String {
    let lang = data.settings.language;
    let symbol = &data.settings.currency_symbol;
    let month = data.open_month();
    let summary = crate::budget::summarize(month);
    let month_label = i18n::month_label(lang, &month.key);

    let mut body = String::new();
    body.push_str(&top_bar(&month_label));
    body.push_str(&banner(lang, error_key));
    push_hero(&mut body, lang, month, &summary, symbol);
    push_check(&mut body, lang, symbol, check);
    push_income(&mut body, lang, month, &summary, symbol);
    push_bills(&mut body, lang, month, &summary, symbol);
    push_purchases(&mut body, lang, month, &summary, symbol);
    page_shell(lang, &month_label, &body)
}

fn push_hero(out: &mut String, lang: Lang, month: &Month, summary: &MonthSummary, symbol: &str) {
    let has_income = summary.income_total > 0;
    let negative = has_income && summary.free_remaining < 0;
    let _ = write!(
        out,
        "<section class=\"card hero\">\n<p class=\"kicker\">{}</p>\n<p class=\"hero-amount{}\">{}</p>\n",
        esc(i18n::t(lang, "hero.kicker")),
        if negative { " negative" } else { "" },
        esc(&format_money(summary.free_remaining, symbol)),
    );
    if !has_income {
        let _ = writeln!(
            out,
            "<p class=\"caption\">{}</p>\n</section>",
            esc(i18n::t(lang, "hero.empty_caption"))
        );
        return;
    }

    let bills_text = format_money(summary.bills_total, symbol);
    let savings_text = format_money(summary.savings_cents, symbol);
    let mut caption = i18n::tf(
        lang,
        "hero.caption",
        &[("bills", &bills_text), ("savings", &savings_text)],
    );
    if summary.purchases_total > 0 {
        let purchases_text = format_money(summary.purchases_total, symbol);
        caption.push_str(&i18n::tf(
            lang,
            "hero.caption_purchases",
            &[("purchases", &purchases_text)],
        ));
    }
    let _ = writeln!(out, "<p class=\"caption\">{}</p>", esc(&caption));
    if negative {
        let over_text = format_money(summary.free_remaining.saturating_abs(), symbol);
        let _ = writeln!(
            out,
            "<p class=\"over\">{}</p>",
            esc(&i18n::tf(lang, "hero.over", &[("amount", &over_text)]))
        );
    }

    // Split bar: bills, savings, purchases (>0), free (>0).
    let denominator = summary.bar_denominator;
    let mut segments: Vec<(&str, Cents)> = vec![
        ("bills", summary.bills_total),
        ("savings", summary.savings_cents),
    ];
    if summary.purchases_total > 0 {
        segments.push(("purchases", summary.purchases_total));
    }
    if summary.free_remaining > 0 {
        segments.push(("free", summary.free_remaining));
    }
    segments.retain(|(_, amount)| *amount > 0);
    if !segments.is_empty() && denominator > 0 {
        out.push_str("<div class=\"bar\" aria-hidden=\"true\">\n");
        for (class, amount) in &segments {
            let _ = writeln!(
                out,
                "<span class=\"seg {class}\" style=\"width:{}\"></span>",
                basis_points_width(*amount, denominator)
            );
        }
        out.push_str("</div>\n");
    }

    out.push_str("<ul class=\"legend\">\n");
    let _ = writeln!(
        out,
        "<li><span class=\"dot bills\"></span>{}</li>",
        esc(&i18n::tf(
            lang,
            "legend.bills",
            &[("pct", &pct_text(summary.bills_share))]
        ))
    );
    let _ = writeln!(
        out,
        "<li><span class=\"dot savings\"></span>{}</li>",
        esc(&i18n::tf(
            lang,
            "legend.savings",
            &[("pct", &pct_text(summary.savings_share))]
        ))
    );
    if summary.purchases_total > 0 {
        let _ = writeln!(
            out,
            "<li><span class=\"dot purchases\"></span>{}</li>",
            esc(&i18n::tf(
                lang,
                "legend.purchases",
                &[("pct", &pct_text(summary.purchases_share))]
            ))
        );
    }
    if summary.free_remaining >= 0 {
        let _ = writeln!(
            out,
            "<li><span class=\"dot free\"></span>{}</li>",
            esc(&i18n::tf(
                lang,
                "legend.free",
                &[("pct", &pct_text(summary.free_share))]
            ))
        );
    }
    out.push_str("</ul>\n");

    if let Some(guide) = &summary.guide {
        let bills_target = month.bills_target_pct.to_string();
        let savings_target = month.savings_target_pct.to_string();
        out.push_str("<ul class=\"pills\">\n");
        match &guide.bills {
            TargetState::Within => {
                let text = i18n::tf(lang, "guide.bills_within", &[("target", &bills_target)]);
                let _ = writeln!(out, "<li class=\"pill\">{}</li>", esc(&text));
            }
            TargetState::Over { points } => {
                let points_text = points.to_string();
                let text = i18n::tf(
                    lang,
                    "guide.bills_over",
                    &[("points", &points_text), ("target", &bills_target)],
                );
                let _ = writeln!(out, "<li class=\"pill bad\">{}</li>", esc(&text));
            }
            _ => {}
        }
        match &guide.savings {
            TargetState::OnTarget => {
                let text = i18n::tf(lang, "guide.savings_on", &[("target", &savings_target)]);
                let _ = writeln!(out, "<li class=\"pill\">{}</li>", esc(&text));
            }
            TargetState::Below { points } => {
                let points_text = points.to_string();
                let text = i18n::tf(
                    lang,
                    "guide.savings_below",
                    &[("points", &points_text), ("target", &savings_target)],
                );
                let _ = writeln!(out, "<li class=\"pill bad\">{}</li>", esc(&text));
            }
            _ => {}
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</section>\n");
}

fn push_check(out: &mut String, lang: Lang, symbol: &str, check: Option<&CheckOutcome>) {
    let _ = write!(
        out,
        "<section class=\"card\" id=\"check\">\n<p class=\"kicker\">{}</p>\n<p class=\"sub\">{}</p>\n",
        esc(i18n::t(lang, "check.kicker")),
        esc(i18n::t(lang, "check.subtitle"))
    );
    if let Some(outcome) = check {
        let amount_text = format_money(outcome.amount_cents, symbol);
        let (class, headline, body_text) = match &outcome.verdict {
            CheckVerdict::NeedsIncome => (
                "neutral",
                i18n::t(lang, "check.needs_income_headline").to_string(),
                i18n::t(lang, "check.needs_income_body").to_string(),
            ),
            CheckVerdict::Yes { remaining_after } => (
                "yes",
                i18n::t(lang, "check.yes_headline").to_string(),
                i18n::tf(
                    lang,
                    "check.yes_body",
                    &[
                        ("amount", &amount_text),
                        ("remaining", &format_money(*remaining_after, symbol)),
                    ],
                ),
            ),
            CheckVerdict::No {
                free_remaining,
                shortfall,
            } if *free_remaining < 0 => (
                "bad",
                i18n::t(lang, "check.over_headline").to_string(),
                i18n::tf(
                    lang,
                    "check.over_body",
                    &[
                        (
                            "over",
                            &format_money(free_remaining.saturating_abs(), symbol),
                        ),
                        ("shortfall", &format_money(*shortfall, symbol)),
                    ],
                ),
            ),
            CheckVerdict::No {
                free_remaining,
                shortfall,
            } => (
                "bad",
                i18n::t(lang, "check.no_headline").to_string(),
                i18n::tf(
                    lang,
                    "check.no_body",
                    &[
                        ("shortfall", &format_money(*shortfall, symbol)),
                        ("free", &format_money(*free_remaining, symbol)),
                        ("amount", &amount_text),
                    ],
                ),
            ),
        };
        let _ = write!(
            out,
            "<div class=\"verdict {class}\">\n<h2>{}</h2>\n<p>{}</p>\n</div>\n",
            esc(&headline),
            esc(&body_text)
        );
        if outcome.recordable {
            let _ = write!(
                out,
                "<form method=\"post\" action=\"/budgeter/purchases\">\n<input type=\"hidden\" name=\"label\" value=\"{}\">\n<input type=\"hidden\" name=\"amount\" value=\"{}\">\n<button class=\"primary\" type=\"submit\">{}</button>\n</form>\n<div class=\"subhead\"></div>\n",
                esc(&outcome.label),
                esc(&amount_value(outcome.amount_cents)),
                esc(i18n::t(lang, "check.record")),
            );
        }
    }
    let _ = write!(
        out,
        "<form method=\"post\" action=\"/budgeter/check\" class=\"stack\">\n<label class=\"field\">{}<input type=\"text\" name=\"label\" placeholder=\"{}\" maxlength=\"40\" autocomplete=\"off\"></label>\n<label class=\"field\">{}<input type=\"text\" name=\"amount\" inputmode=\"decimal\" autocomplete=\"off\" placeholder=\"0,00\" required></label>\n<button class=\"secondary\" type=\"submit\">{}</button>\n</form>\n</section>\n",
        esc(i18n::t(lang, "check.what")),
        esc(i18n::t(lang, "check.hint")),
        esc(i18n::t(lang, "check.amount")),
        esc(i18n::t(lang, "check.neutral_headline")),
    );
}

fn push_income(out: &mut String, lang: Lang, month: &Month, summary: &MonthSummary, symbol: &str) {
    let _ = write!(
        out,
        "<section class=\"card\" id=\"income\">\n<p class=\"kicker\">{}</p>\n<div class=\"list\">\n",
        esc(i18n::t(lang, "money.title"))
    );
    for line in &month.income {
        let id = line.id;
        let label = esc(&line.label);
        let amount = esc(&amount_value(line.amount_cents));
        let _ = write!(
            out,
            "<div class=\"income-row\">\n<form class=\"update\" method=\"post\" action=\"/budgeter/income/{id}/update\">\n<input type=\"text\" name=\"label\" value=\"{label}\" maxlength=\"40\" aria-label=\"{}\" autocomplete=\"off\" required>\n<input type=\"text\" name=\"amount\" value=\"{amount}\" inputmode=\"decimal\" aria-label=\"{}\" autocomplete=\"off\">\n<button class=\"small\" type=\"submit\">{}</button>\n</form>\n",
            esc(i18n::t(lang, "income.label")),
            esc(i18n::t(lang, "common.amount")),
            esc(i18n::t(lang, "common.save")),
        );
        if month.income.len() > 1 {
            let _ = write!(
                out,
                "<form method=\"post\" action=\"/budgeter/income/{id}/remove\">\n<button class=\"icon-btn\" type=\"submit\" aria-label=\"{}\" title=\"{}\">×</button>\n</form>\n",
                esc(i18n::t(lang, "income.remove")),
                esc(i18n::t(lang, "income.remove")),
            );
        }
        out.push_str("</div>\n");
    }
    let _ = write!(
        out,
        "</div>\n<form class=\"row add-form\" method=\"post\" action=\"/budgeter/income/add\" style=\"margin-top:12px\">\n<label class=\"field\">{}<input type=\"text\" name=\"label\" placeholder=\"{}\" maxlength=\"40\" autocomplete=\"off\"></label>\n<label class=\"field\">{}<input type=\"text\" name=\"amount\" inputmode=\"decimal\" placeholder=\"0,00\" autocomplete=\"off\"></label>\n<button class=\"secondary\" type=\"submit\">+ {}</button>\n</form>\n<div class=\"total-row\"><span>{}</span><strong>{}</strong></div>\n</section>\n",
        esc(i18n::t(lang, "income.label")),
        esc(i18n::t(lang, "income.other")),
        esc(i18n::t(lang, "common.amount")),
        esc(i18n::t(lang, "money.add")),
        esc(i18n::t(lang, "money.total")),
        esc(&format_money(summary.income_total, symbol)),
    );
}

fn due_text(lang: Lang, month: &Month, bill: &Bill) -> String {
    match bill.due_day.and_then(|day| due_date(&month.key, day)) {
        Some(date) => i18n::tf(lang, "bills.due", &[("date", &format_date_fr(date))]),
        None => i18n::t(lang, "bills.no_due").to_string(),
    }
}

fn push_bills(out: &mut String, lang: Lang, month: &Month, summary: &MonthSummary, symbol: &str) {
    let _ = write!(
        out,
        "<section class=\"card\" id=\"bills\">\n<p class=\"kicker\">{}</p>\n",
        esc(i18n::t(lang, "bills.title"))
    );
    if month.bills.is_empty() {
        let _ = writeln!(
            out,
            "<p class=\"empty\">{}</p>",
            esc(i18n::t(lang, "bills.empty_title"))
        );
    } else {
        out.push_str("<ul class=\"list\">\n");
        for bill in &month.bills {
            let id = bill.id;
            let paid = bill.paid;
            let toggle_label = if paid {
                i18n::t(lang, "web.mark_unpaid")
            } else {
                i18n::t(lang, "web.mark_paid")
            };
            let mut meta = due_text(lang, month, bill);
            meta.push_str(" · ");
            meta.push_str(i18n::t(
                lang,
                if bill.repeats {
                    "bills.monthly"
                } else {
                    "bills.oneoff"
                },
            ));
            if paid && let Some(paid_on) = bill.paid_on {
                meta.push_str(" · ");
                meta.push_str(&i18n::tf(
                    lang,
                    "bills.paid_on",
                    &[("date", &format_date_fr(paid_on))],
                ));
            }
            let _ = write!(
                out,
                "<li class=\"bill{}\">\n<form class=\"toggle-form\" method=\"post\" action=\"/budgeter/bills/{id}/toggle\">\n<button class=\"check{}\" type=\"submit\" aria-label=\"{}\" title=\"{}\">{}</button>\n</form>\n<div class=\"bill-info\">\n<div class=\"bill-main\"><span class=\"name\">{}</span><span class=\"amount\">{}</span></div>\n<div class=\"meta\">{}</div>\n<div class=\"bill-actions\">\n<a class=\"link\" href=\"/budgeter/bills/{id}/edit\">{}</a>\n<form method=\"post\" action=\"/budgeter/bills/{id}/delete\" data-confirm=\"{}\">\n<button class=\"link danger\" type=\"submit\">{}</button>\n</form>\n</div>\n</div>\n</li>\n",
                if paid { " paid" } else { "" },
                if paid { " on" } else { "" },
                esc(toggle_label),
                esc(toggle_label),
                if paid { "✓" } else { "" },
                esc(&bill.name),
                esc(&format_money(bill.amount_cents, symbol)),
                esc(&meta),
                esc(i18n::t(lang, "tooltip.edit_bill")),
                esc(i18n::t(lang, "delete.title")),
                esc(i18n::t(lang, "common.delete")),
            );
        }
        out.push_str("</ul>\n");
        let _ = writeln!(
            out,
            "<div class=\"total-row\"><span>{} · {} {}</span><strong>{}</strong></div>",
            esc(i18n::t(lang, "bills.total")),
            esc(i18n::t(lang, "bills.left_to_pay")),
            esc(&format_money(summary.unpaid_bills_total, symbol)),
            esc(&format_money(summary.bills_total, symbol)),
        );
    }
    let _ = write!(
        out,
        "<form class=\"stack inner\" id=\"add-bill\" method=\"post\" action=\"/budgeter/bills/add\">\n<p class=\"kicker\">{}</p>\n<label class=\"field\">{}<input type=\"text\" name=\"name\" placeholder=\"{}\" maxlength=\"40\" autocomplete=\"off\" required></label>\n<label class=\"field\">{}<input type=\"text\" name=\"amount\" inputmode=\"decimal\" placeholder=\"0,00\" autocomplete=\"off\" required></label>\n<label class=\"field\">{}<input type=\"text\" name=\"due_day\" inputmode=\"numeric\" placeholder=\"{}\" autocomplete=\"off\"></label>\n<label class=\"inline-check\"><input type=\"checkbox\" name=\"repeats\" checked> {}</label>\n<button class=\"secondary\" type=\"submit\">+ {}</button>\n</form>\n</section>\n",
        esc(i18n::t(lang, "bills.add")),
        esc(i18n::t(lang, "bill.name")),
        esc(i18n::t(lang, "bill.name_hint")),
        esc(i18n::t(lang, "common.amount")),
        esc(i18n::t(lang, "bill.due")),
        esc(i18n::t(lang, "bill.due_hint")),
        esc(i18n::t(lang, "bill.repeats")),
        esc(i18n::t(lang, "bills.add")),
    );
}

fn push_purchases(
    out: &mut String,
    lang: Lang,
    month: &Month,
    summary: &MonthSummary,
    symbol: &str,
) {
    let _ = write!(
        out,
        "<section class=\"card\" id=\"purchases\">\n<p class=\"kicker\">{}</p>\n",
        esc(i18n::t(lang, "purchases.title"))
    );
    if month.purchases.is_empty() {
        let _ = writeln!(
            out,
            "<p class=\"empty\">{}</p>",
            esc(i18n::t(lang, "purchases.empty_title"))
        );
    } else {
        out.push_str("<ul class=\"list\">\n");
        for purchase in &month.purchases {
            let id = purchase.id;
            let _ = write!(
                out,
                "<li class=\"purchase-row\">\n<div class=\"info\"><div class=\"name\">{}</div><div class=\"meta\">{}</div></div>\n<span class=\"amount\">{}</span>\n<form method=\"post\" action=\"/budgeter/purchases/{id}/remove\">\n<button class=\"icon-btn\" type=\"submit\" aria-label=\"{}\" title=\"{}\">×</button>\n</form>\n</li>\n",
                esc(&purchase.label),
                esc(&format_date_fr(purchase.added_on)),
                esc(&format_money(purchase.amount_cents, symbol)),
                esc(i18n::t(lang, "tooltip.remove_purchase")),
                esc(i18n::t(lang, "tooltip.remove_purchase")),
            );
        }
        out.push_str("</ul>\n");
        let _ = writeln!(
            out,
            "<div class=\"total-row\"><span>{}</span><strong>{}</strong></div>",
            esc(i18n::t(lang, "purchases.total")),
            esc(&format_money(summary.purchases_total, symbol)),
        );
    }
    out.push_str("</section>\n");
}

pub fn edit_bill(data: &BudgetData, bill: &Bill, error_key: Option<&str>) -> String {
    let lang = data.settings.language;
    let month = data.open_month();
    let month_label = i18n::month_label(lang, &month.key);
    let mut body = String::new();
    body.push_str(&top_bar(&month_label));
    let _ = writeln!(
        body,
        "<a class=\"back\" href=\"/budgeter/\">← {}</a>",
        esc(i18n::t(lang, "web.back"))
    );
    body.push_str(&banner(lang, error_key));
    let due_value = bill.due_day.map(|day| day.to_string()).unwrap_or_default();
    let _ = writeln!(
        body,
        "<section class=\"card\">\n<form class=\"stack\" method=\"post\" action=\"/budgeter/bills/{id}/edit\">\n<p class=\"kicker\">{}</p>\n<label class=\"field\">{}<input type=\"text\" name=\"name\" value=\"{}\" maxlength=\"40\" autocomplete=\"off\" required></label>\n<label class=\"field\">{}<input type=\"text\" name=\"amount\" value=\"{}\" inputmode=\"decimal\" autocomplete=\"off\" required></label>\n<label class=\"field\">{}<input type=\"text\" name=\"due_day\" value=\"{}\" inputmode=\"numeric\" placeholder=\"{}\" autocomplete=\"off\"></label>\n<label class=\"inline-check\"><input type=\"checkbox\" name=\"repeats\"{}> {}</label>\n<span class=\"hint\">{}</span>\n<div class=\"actions\">\n<button class=\"primary\" type=\"submit\">{}</button>\n<a class=\"link\" href=\"/budgeter/\">{}</a>\n</div>\n</form>\n</section>",
        esc(i18n::t(lang, "bill.edit_title")),
        esc(i18n::t(lang, "bill.name")),
        esc(&bill.name),
        esc(i18n::t(lang, "common.amount")),
        esc(&amount_value(bill.amount_cents)),
        esc(i18n::t(lang, "bill.due")),
        esc(&due_value),
        esc(i18n::t(lang, "bill.due_hint")),
        if bill.repeats { " checked" } else { "" },
        esc(i18n::t(lang, "bill.repeats")),
        esc(i18n::t(lang, "bill.repeats_help")),
        esc(i18n::t(lang, "common.save")),
        esc(i18n::t(lang, "common.cancel")),
        id = bill.id,
    );
    page_shell(lang, &month_label, &body)
}
