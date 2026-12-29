#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Budgeter phone companion server: serves the mobile web page on loopback
//! (127.0.0.1:3917 by default) so Tailscale Serve can publish it privately on
//! the user's tailnet. Data stays in the desktop app's budget.json.

use budgeter::storage;
use budgeter::web::DEFAULT_PORT;
use budgeter::web::server::{log_line, serve};
use std::path::PathBuf;

fn default_log_path() -> Option<PathBuf> {
    if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(local).join("Budgeter").join("server.log"));
    }
    Some(std::env::temp_dir().join("budgeter-server.log"))
}

fn parse_port() -> Result<u16, String> {
    let mut args = std::env::args().skip(1);
    let mut port_text: Option<String> = std::env::var("BUDGETER_PORT")
        .ok()
        .filter(|value| !value.trim().is_empty());
    while let Some(arg) = args.next() {
        if arg == "--port" {
            let Some(value) = args.next() else {
                return Err("--port needs a number between 1 and 65535".to_string());
            };
            port_text = Some(value);
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
    }
    match port_text {
        None => Ok(DEFAULT_PORT),
        Some(text) => {
            let port = text
                .trim()
                .parse::<u16>()
                .map_err(|_| format!("invalid port: {text}"))?;
            if port == 0 {
                return Err("port must be between 1 and 65535".to_string());
            }
            Ok(port)
        }
    }
}

fn main() {
    let log_path = std::env::var_os("BUDGETER_SERVER_LOG")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(default_log_path);
    let port = match parse_port() {
        Ok(port) => port,
        Err(message) => {
            log_line(log_path.as_deref(), &message);
            std::process::exit(2);
        }
    };
    let data_path = std::env::var_os("BUDGETER_DATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(storage::data_file_path);
    if let Err(message) = serve(port, data_path, log_path.clone()) {
        log_line(log_path.as_deref(), &format!("server stopped: {message}"));
        std::process::exit(1);
    }
}
