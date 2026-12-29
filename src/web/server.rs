//! tiny_http transport for the phone companion: binds loopback only, reads
//! request bodies with a limit, adds security headers and logs minimal errors.

use super::actions::MAX_BODY_BYTES;
use super::{RequestMeta, Response, handle};
use chrono::Local;
use std::fs::OpenOptions;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use tiny_http::{Header, Request, Server};

const SECURITY_HEADERS: [(&str, &str); 4] = [
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    (
        "Content-Security-Policy",
        "default-src 'none'; style-src 'self' 'unsafe-inline'; img-src 'self'; script-src 'self'; form-action 'self'; manifest-src 'self'; base-uri 'none'",
    ),
    ("X-Frame-Options", "DENY"),
];

fn header(name: &str, value: &str) -> Option<Header> {
    Header::from_bytes(name.as_bytes().to_vec(), value.as_bytes().to_vec()).ok()
}

/// Append a timestamped line to the server log; failures are ignored.
pub fn log_line(log_path: Option<&Path>, message: &str) {
    let Some(path) = log_path else {
        return;
    };
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }
    let stamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[{stamp}] {message}");
    }
}

fn request_header(request: &Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.as_str().to_string())
}

fn into_tiny(response: Response) -> tiny_http::Response<Cursor<Vec<u8>>> {
    let mut out = tiny_http::Response::from_data(response.body)
        .with_status_code(response.status)
        .with_header(header("Cache-Control", "no-store").expect("valid header"));
    if let Some(content_type) = header("Content-Type", response.content_type) {
        out = out.with_header(content_type);
    }
    for (name, value) in response.headers {
        if let Some(parsed) = header(name, &value) {
            out = out.with_header(parsed);
        }
    }
    for (name, value) in SECURITY_HEADERS {
        if let Some(parsed) = header(name, value) {
            out = out.with_header(parsed);
        }
    }
    out
}

fn handle_tiny_request(
    mut request: Request,
    data_path: &Path,
    today: chrono::NaiveDate,
    log_path: Option<&Path>,
) {
    let method = request.method().as_str().to_string();
    let target = request.url().to_string();
    let host = request_header(&request, "Host");
    let origin = request_header(&request, "Origin");
    let fetch_site = request_header(&request, "Sec-Fetch-Site");

    let mut body = Vec::new();
    let read = request
        .as_reader()
        .take((MAX_BODY_BYTES + 1) as u64)
        .read_to_end(&mut body);
    if let Err(error) = read {
        log_line(log_path, &format!("could not read request body: {error}"));
        let response = Response::text(400, "text/plain; charset=utf-8", "Bad request");
        let _ = request.respond(into_tiny(response));
        return;
    }

    let meta = RequestMeta {
        method: &method,
        target: &target,
        host: host.as_deref(),
        origin: origin.as_deref(),
        fetch_site: fetch_site.as_deref(),
    };
    let response = if body.len() > MAX_BODY_BYTES {
        Response::payload_too_large()
    } else {
        handle(&meta, &body, data_path, today)
    };
    if let Err(error) = request.respond(into_tiny(response)) {
        log_line(log_path, &format!("could not send response: {error}"));
    }
}

/// Bind `127.0.0.1:<port>` and serve requests until the process exits.
pub fn serve(port: u16, data_path: PathBuf, log_path: Option<PathBuf>) -> Result<(), String> {
    let server = Server::http(("127.0.0.1", port)).map_err(|error| {
        let message = format!("could not listen on 127.0.0.1:{port}: {error}");
        log_line(log_path.as_deref(), &message);
        message
    })?;
    log_line(
        log_path.as_deref(),
        &format!(
            "listening on 127.0.0.1:{port} (data: {})",
            data_path.display()
        ),
    );
    for request in server.incoming_requests() {
        handle_tiny_request(
            request,
            &data_path,
            Local::now().date_naive(),
            log_path.as_deref(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::format_money;
    use crate::i18n::{self, Lang};
    use crate::lifecycle::ensure_open_month;
    use crate::model::BudgetData;
    use crate::storage;
    use chrono::NaiveDate;
    use std::net::TcpStream;
    use std::thread;
    use std::time::Duration;
    use tempfile::tempdir;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()
    }

    fn seed() -> BudgetData {
        let mut data = BudgetData::new_empty();
        ensure_open_month(&mut data, today());
        let salary = data.open_month().income[0].id;
        data.open_month_mut()
            .set_income_amount(salary, 185000)
            .unwrap();
        data
    }

    fn raw_request(port: u16, request: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        stream.flush().unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    #[test]
    fn http_roundtrip_over_raw_tcp() {
        let dir = tempdir().unwrap();
        let data_path = dir.path().join("budget.json");
        storage::save(&data_path, &seed()).unwrap();
        let server = Server::http(("127.0.0.1", 0)).expect("bind ephemeral port");
        let port = server.server_addr().to_ip().expect("ip addr").port();
        let handler_data = data_path.clone();
        let handle = thread::spawn(move || {
            for request in server.incoming_requests().take(3) {
                handle_tiny_request(request, &handler_data, today(), None);
            }
        });

        let health = raw_request(
            port,
            "GET /healthz HTTP/1.1\r\nHost: 127.0.0.1:3917\r\nConnection: close\r\n\r\n",
        );
        assert!(
            health.starts_with("HTTP/1.1 200"),
            "health response: {health}"
        );
        assert!(health.contains("ok"));
        assert!(health.contains("X-Content-Type-Options: nosniff"));
        assert!(health.contains("Content-Security-Policy:"));
        assert!(
            health.contains("manifest-src 'self'"),
            "CSP must allow the web manifest: {health}"
        );
        assert!(health.contains("Cache-Control: no-store"));

        let body = "label=Coffee&amount=3,20";
        let before = std::fs::read(&data_path).unwrap();
        let cross = raw_request(
            port,
            &format!(
                "POST /budgeter/purchases HTTP/1.1\r\nHost: 127.0.0.1:3917\r\nOrigin: https://evil.example\r\nSec-Fetch-Site: cross-site\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            ),
        );
        assert!(cross.starts_with("HTTP/1.1 403"), "cross-site: {cross}");
        assert_eq!(std::fs::read(&data_path).unwrap(), before);

        let same = raw_request(
            port,
            &format!(
                "POST /budgeter/purchases HTTP/1.1\r\nHost: 127.0.0.1:3917\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            ),
        );
        assert!(same.starts_with("HTTP/1.1 303"), "post response: {same}");
        assert!(same.contains("Location: /budgeter/#purchases"));
        handle.join().unwrap();

        let saved = storage::read_primary(&data_path).expect("saved budget");
        assert_eq!(saved.open_month().purchases.len(), 1);
        assert_eq!(saved.open_month().purchases[0].label, "Coffee");

        // The rendered page formats money with the app's own helper.
        let page = super::super::handle(
            &RequestMeta {
                method: "GET",
                target: "/budgeter/",
                host: Some("127.0.0.1:3917"),
                origin: None,
                fetch_site: None,
            },
            b"",
            &data_path,
            today(),
        );
        let html = String::from_utf8_lossy(&page.body);
        assert!(html.contains(i18n::t(Lang::English, "money.title")));
        assert!(html.contains(&format_money(185000, "€")));
    }
}
