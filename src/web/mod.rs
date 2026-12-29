//! Phone web companion: the HTTP handler shared by the server binary and the
//! handler-level tests. Server-rendered HTML forms, no phone-side storage.

mod actions;
mod render;
#[cfg(test)]
mod tests;

use crate::budget::summarize;
use crate::lifecycle::{MonthChange, ensure_open_month};
use crate::model::{Bill, BudgetData, Id};
use crate::storage::{self, LoadOutcome};
use chrono::NaiveDate;
use std::path::Path;

pub const BASE_PATH: &str = "/budgeter";
pub const DEFAULT_PORT: u16 = 3917;

/// Request line + headers the handler needs.
#[derive(Debug, Clone, Copy)]
pub struct RequestMeta<'a> {
    pub method: &'a str,
    pub target: &'a str,
    pub host: Option<&'a str>,
    pub origin: Option<&'a str>,
    pub fetch_site: Option<&'a str>,
}

/// Transport-independent response.
#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Response {
    fn new(
        status: u16,
        content_type: &'static str,
        body: impl Into<Vec<u8>>,
        headers: Vec<(&'static str, String)>,
    ) -> Self {
        Self {
            status,
            content_type,
            headers,
            body: body.into(),
        }
    }

    pub fn html(status: u16, html: String) -> Self {
        Self::new(
            status,
            "text/html; charset=utf-8",
            html,
            vec![("Cache-Control", "no-store".to_string())],
        )
    }

    pub fn redirect(location: String) -> Self {
        Self::new(
            303,
            "text/plain; charset=utf-8",
            "Redirecting…",
            vec![
                ("Location", location),
                ("Cache-Control", "no-store".to_string()),
            ],
        )
    }

    pub fn text(status: u16, content_type: &'static str, body: &str) -> Self {
        Self::new(status, content_type, body.as_bytes().to_vec(), Vec::new())
    }

    pub fn error(status: u16, title: &str, message: &str) -> Self {
        Self::html(status, render::error_page(title, message))
    }

    pub fn not_found() -> Self {
        Self::text(404, "text/plain; charset=utf-8", "Not found")
    }

    pub fn method_not_allowed() -> Self {
        Self::text(405, "text/plain; charset=utf-8", "Method not allowed")
    }

    pub fn forbidden() -> Self {
        Self::text(403, "text/plain; charset=utf-8", "Forbidden")
    }

    pub fn payload_too_large() -> Self {
        Self::text(413, "text/plain; charset=utf-8", "Payload too large")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Dashboard,
    Check,
    PurchaseAdd,
    PurchaseRemove(Id),
    BillAdd,
    BillEditPage(Id),
    BillEdit(Id),
    BillDelete(Id),
    BillToggle(Id),
    IncomeAdd,
    IncomeUpdate(Id),
    IncomeRemove(Id),
}

fn normalize_path(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix(BASE_PATH) {
        if rest.is_empty() || rest == "/" {
            return "/".to_string();
        }
        if rest.starts_with('/') {
            return rest.to_string();
        }
    }
    if raw.is_empty() {
        "/".to_string()
    } else {
        raw.to_string()
    }
}

fn segments(path: &str) -> Vec<&str> {
    path.trim_matches('/')
        .split('/')
        .filter(|part| !part.is_empty())
        .collect()
}

fn parse_route(method: &str, path: &str) -> Option<Action> {
    let parts = segments(path);
    match (method, parts.as_slice()) {
        ("GET", []) => Some(Action::Dashboard),
        ("POST", ["check"]) => Some(Action::Check),
        ("POST", ["purchases"]) => Some(Action::PurchaseAdd),
        ("POST", ["purchases", id, "remove"]) => id.parse().ok().map(Action::PurchaseRemove),
        ("POST", ["bills", "add"]) => Some(Action::BillAdd),
        ("GET", ["bills", id, "edit"]) => id.parse().ok().map(Action::BillEditPage),
        ("POST", ["bills", id, "edit"]) => id.parse().ok().map(Action::BillEdit),
        ("POST", ["bills", id, "delete"]) => id.parse().ok().map(Action::BillDelete),
        ("POST", ["bills", id, "toggle"]) => id.parse().ok().map(Action::BillToggle),
        ("POST", ["income", "add"]) => Some(Action::IncomeAdd),
        ("POST", ["income", id, "update"]) => id.parse().ok().map(Action::IncomeUpdate),
        ("POST", ["income", id, "remove"]) => id.parse().ok().map(Action::IncomeRemove),
        _ => None,
    }
}

fn path_exists(path: &str) -> bool {
    let parts = segments(path);
    match parts.as_slice() {
        [] | ["check"] | ["purchases"] | ["bills", "add"] | ["income", "add"] => true,
        ["purchases", id, "remove"]
        | ["bills", id, "edit"]
        | ["bills", id, "delete"]
        | ["bills", id, "toggle"]
        | ["income", id, "update"]
        | ["income", id, "remove"] => id.parse::<Id>().is_ok(),
        _ => false,
    }
}

fn is_static_path(path: &str) -> bool {
    matches!(
        path,
        "/healthz"
            | "/style.css"
            | "/app.js"
            | "/icon.png"
            | "/apple-touch-icon.png"
            | "/manifest.webmanifest"
    )
}

fn static_response(path: &str) -> Option<Response> {
    match path {
        "/healthz" => Some(Response::text(200, "text/plain; charset=utf-8", "ok")),
        "/style.css" => Some(Response::text(
            200,
            "text/css; charset=utf-8",
            render::STYLE_CSS,
        )),
        "/app.js" => Some(Response::text(
            200,
            "application/javascript; charset=utf-8",
            render::APP_JS,
        )),
        "/manifest.webmanifest" => Some(Response::text(
            200,
            "application/manifest+json; charset=utf-8",
            render::MANIFEST_JSON,
        )),
        "/icon.png" | "/apple-touch-icon.png" => Some(Response::new(
            200,
            "image/png",
            render::ICON_PNG.to_vec(),
            Vec::new(),
        )),
        _ => None,
    }
}

/// Same-origin guard for browser POSTs. Requests without `Origin` /
/// `Sec-Fetch-Site` (curl, tests) are allowed; cross-site browser requests are
/// rejected so a random web page on the PC cannot drive the loopback server.
fn origin_allowed(meta: &RequestMeta) -> bool {
    if let Some(site) = meta.fetch_site.map(str::trim)
        && !(site.eq_ignore_ascii_case("same-origin") || site.eq_ignore_ascii_case("none"))
    {
        return false;
    }
    let Some(origin) = meta.origin.map(str::trim).filter(|value| !value.is_empty()) else {
        return true;
    };
    let Some(host) = meta.host.map(str::trim).filter(|value| !value.is_empty()) else {
        return false;
    };
    let Some((_, authority)) = origin.split_once("://") else {
        return false;
    };
    authority.trim_end_matches('/').eq_ignore_ascii_case(host)
}

fn redirect_home(anchor: &str) -> Response {
    Response::redirect(format!("{BASE_PATH}/#{anchor}"))
}

fn redirect_error(key: &str, anchor: &str) -> Response {
    Response::redirect(format!("{BASE_PATH}/?error={key}#{anchor}"))
}

fn load_state(data_path: &Path, today: NaiveDate) -> Result<(BudgetData, bool), Response> {
    let mut data = match storage::load(data_path) {
        LoadOutcome::Loaded { data, .. } => data,
        LoadOutcome::Fresh => BudgetData::new_empty(),
        LoadOutcome::UnsupportedVersion { found, .. } => {
            return Err(Response::error(
                503,
                "Budgeter is unavailable",
                &format!(
                    "The budget file was saved by a newer version of Budgeter ({found}). Nothing has been changed."
                ),
            ));
        }
        LoadOutcome::Unreadable { message, .. } => {
            return Err(Response::error(503, "Budgeter is unavailable", &message));
        }
    };
    let rolled = ensure_open_month(&mut data, today) != MonthChange::None;
    Ok((data, rolled))
}

fn save_if_dirty(data_path: &Path, data: &BudgetData, dirty: bool) -> Result<(), Response> {
    if !dirty {
        return Ok(());
    }
    storage::save(data_path, data)
        .map_err(|error| Response::error(500, "Could not save your budget", &error.to_string()))
}

fn parse_body(
    body: &[u8],
    anchor: &str,
) -> Result<std::collections::HashMap<String, String>, Response> {
    actions::parse_form(body).map_err(|_| redirect_error("err.amount_invalid", anchor))
}

fn open_bill(data: &BudgetData, id: Id) -> Option<Bill> {
    data.open_month()
        .bills
        .iter()
        .find(|bill| bill.id == id)
        .cloned()
}

/// Handle one request completely. `data_path` is the budget JSON file and
/// `today` is the local date (injectable for tests).
pub fn handle(meta: &RequestMeta, body: &[u8], data_path: &Path, today: NaiveDate) -> Response {
    let (raw_path, query) = meta.target.split_once('?').unwrap_or((meta.target, ""));
    let path = normalize_path(raw_path);
    let query_pairs: Vec<(String, String)> = serde_urlencoded::from_str(query).unwrap_or_default();
    let error_key = query_pairs
        .iter()
        .find(|(key, _)| key == "error")
        .map(|(_, value)| value.as_str())
        .filter(|key| render::is_known_error_key(key));
    let method = meta.method.to_ascii_uppercase();

    if method == "GET" {
        if let Some(response) = static_response(&path) {
            return response;
        }
    } else if is_static_path(&path) {
        return Response::method_not_allowed();
    }
    if method != "GET" && method != "POST" {
        return Response::method_not_allowed();
    }
    if method == "POST" && !origin_allowed(meta) {
        return Response::forbidden();
    }
    let Some(action) = parse_route(&method, &path) else {
        return if path_exists(&path) {
            Response::method_not_allowed()
        } else {
            Response::not_found()
        };
    };
    if body.len() > actions::MAX_BODY_BYTES {
        return Response::payload_too_large();
    }

    let _lock = match storage::lock_exclusive(data_path) {
        Ok(lock) => lock,
        Err(error) => {
            return Response::error(503, "Budgeter is unavailable", &error.to_string());
        }
    };
    let (mut data, mut dirty) = match load_state(data_path, today) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let lang = data.settings.language;

    match action {
        Action::Dashboard => {
            if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                return response;
            }
            Response::html(200, render::dashboard(&data, None, error_key))
        }
        Action::Check => {
            let form = match parse_body(body, "check") {
                Ok(form) => form,
                Err(response) => return response,
            };
            let summary = summarize(data.open_month());
            let outcome = match actions::build_check(&form, &summary, lang) {
                Ok(outcome) => outcome,
                Err(key) => return redirect_error(key, "check"),
            };
            if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                return response;
            }
            Response::html(200, render::dashboard(&data, Some(&outcome), error_key))
        }
        Action::PurchaseAdd => {
            let form = match parse_body(body, "check") {
                Ok(form) => form,
                Err(response) => return response,
            };
            match actions::add_purchase_from_form(&mut data, &form, lang, today) {
                Ok(()) => {
                    dirty = true;
                    if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                        return response;
                    }
                    redirect_home("purchases")
                }
                Err(key) => redirect_error(key, "check"),
            }
        }
        Action::PurchaseRemove(id) => {
            if data.open_month_mut().remove_purchase(id).is_ok() {
                dirty = true;
                if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                    return response;
                }
            }
            redirect_home("purchases")
        }
        Action::BillAdd => {
            let form = match parse_body(body, "add-bill") {
                Ok(form) => form,
                Err(response) => return response,
            };
            match actions::add_bill_from_form(&mut data, &form) {
                Ok(()) => {
                    dirty = true;
                    if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                        return response;
                    }
                    redirect_home("bills")
                }
                Err(key) => redirect_error(key, "add-bill"),
            }
        }
        Action::BillEditPage(id) => {
            let Some(bill) = open_bill(&data, id) else {
                if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                    return response;
                }
                return redirect_home("bills");
            };
            if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                return response;
            }
            Response::html(200, render::edit_bill(&data, &bill, error_key))
        }
        Action::BillEdit(id) => {
            let form = match parse_body(body, "edit-bill") {
                Ok(form) => form,
                Err(response) => return response,
            };
            match actions::update_bill_from_form(&mut data, id, &form) {
                Ok(()) => {
                    dirty = true;
                    if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                        return response;
                    }
                    redirect_home("bills")
                }
                Err(key) => Response::redirect(format!("{BASE_PATH}/bills/{id}/edit?error={key}")),
            }
        }
        Action::BillDelete(id) => {
            if data.open_month_mut().delete_bill(id).is_ok() {
                dirty = true;
                if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                    return response;
                }
            }
            redirect_home("bills")
        }
        Action::BillToggle(id) => {
            let Some(paid) = data
                .open_month()
                .bills
                .iter()
                .find(|bill| bill.id == id)
                .map(|bill| bill.paid)
            else {
                return redirect_home("bills");
            };
            if data
                .open_month_mut()
                .set_bill_paid(id, !paid, today)
                .is_ok()
            {
                dirty = true;
                if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                    return response;
                }
            }
            redirect_home("bills")
        }
        Action::IncomeAdd => {
            let form = match parse_body(body, "income") {
                Ok(form) => form,
                Err(response) => return response,
            };
            match actions::add_income_from_form(&mut data, &form, lang) {
                Ok(()) => {
                    dirty = true;
                    if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                        return response;
                    }
                    redirect_home("income")
                }
                Err(key) => redirect_error(key, "income"),
            }
        }
        Action::IncomeUpdate(id) => {
            let form = match parse_body(body, "income") {
                Ok(form) => form,
                Err(response) => return response,
            };
            match actions::update_income_from_form(&mut data, id, &form) {
                Ok(()) => {
                    dirty = true;
                    if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                        return response;
                    }
                    redirect_home("income")
                }
                Err(key) => redirect_error(key, "income"),
            }
        }
        Action::IncomeRemove(id) => {
            if data.open_month_mut().remove_income(id).is_ok() {
                dirty = true;
                if let Err(response) = save_if_dirty(data_path, &data, dirty) {
                    return response;
                }
            }
            redirect_home("income")
        }
    }
}
