# Phone Web Companion over Tailscale Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A tailnet-only phone web companion for Budgeter served by a background `budgeter-server.exe` on the PC, reading/writing the same `budget.json` as the desktop app, with desktop live-reload and lossless three-way merge on concurrent edits.

**Architecture:** New `sync` (pure three-way merge), `web` (tiny_http + server-rendered HTML forms, handler testable without sockets), and `budgeter-server` binary modules reuse the existing domain/storage/i18n code. `storage` gains unique temp names, an exclusive OS file lock, file stamps and `read_primary`. Desktop `BudgetUi` polls the file, reloads when idle and merges before saving over external changes. `install.ps1` installs/starts the server from a Startup shortcut and configures Tailscale Serve at `/budgeter` with `--set-path` (leaving the existing `/` handler untouched).

**Tech Stack:** Rust 2024, tiny_http 0.12.2, serde_urlencoded 0.7.1 (no async runtime, no template engine), PowerShell 5.1 installer, Tailscale Serve CLI.

**Spec:** `docs/superpowers/specs/2026-12-29-phone-web-companion-design.md`

## Global Constraints

- Server binds `127.0.0.1:3917` only; data stays in `%APPDATA%\Budgeter\data\budget.json` (`BUDGETER_DATA` override for tests); never expose publicly, never change the existing Tailscale Serve `/` handler (`--set-path /budgeter` only).
- Phone never stores budget data; every request loads fresh from disk under `storage::lock_exclusive`.
- No schema change; existing data files load unchanged; formats/DD/MM/YYYY/€/integer cents unchanged; reuse existing domain methods (`Month::*`, `budget::*`, `lifecycle::*`, `storage::*`, `i18n::*`).
- No admin rights, registry edits or PATH edits in `install.ps1`.
- Public-repo hygiene: no personal account names, third-party shell names, secrets, or tool/model identifiers in any file or commit.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `tests/install_smoke.ps1` must pass.
- All dynamic output in HTML is escaped; error query values only rendered from a whitelist.
- QA/live checks never mutate the real budget file (tests use temp `BUDGETER_DATA`; live QA is read-only GET plus health).

## Review Focus

1. **Stale desktop must not wipe phone edits:** phone adds a purchase/toggles a bill while the desktop has a dialog open or a field focused, then the desktop saves. Desktop save holds the lock, sees the stamp changed, three-way merges (base = last synced, disk = phone, local = desktop) and both unrelated changes survive; same-row conflict prefers local. Covered by Task 2 `sync` tests + Task 6 headless save-merge test.
2. **Interleaved writes stay valid:** two threads/processes saving at once must never share a temp file or produce corrupt primary; the lock serializes read-modify-write. Covered by Task 1 concurrent-save and lock tests.
3. **CSRF / origin guard:** a cross-origin browser POST to `127.0.0.1:3917` returns 403 and changes nothing; same-origin `Origin` (tailnet host) and header-less curl/tests succeed; GET routes remain safe. Covered by Task 4/5 handler + HTTP tests.
4. **Escaping and error reflection:** labels/names with `<script>`, `"`, `'`, `&` render escaped on dashboard and edit pages; `?error=` values outside the whitelist are ignored; confirm text lives in an escaped `data-confirm` attribute with script in an external `app.js`. Covered by Task 4 tests.
5. **Rollover + sync on the boundary:** a phone request on the 1st creates/saves the new month; a desktop whose last selection was the open month follows to the new open month after reload/merge, while a closed-month selection stays on that month; corrupt/older primary makes the server return a technical 503 without writing, and the desktop ignores invalid external files (retries later). Covered by Task 4, Task 2 and Task 6 tests.

---

### Task 1: Storage hardening (unique temps, lock, stamps, read_primary)

**Files:**
- Modify: `src/storage.rs`

**Interfaces (produced):**
- `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct FileStamp { pub len: u64, pub modified: SystemTime }`
- `pub fn file_stamp(path: &Path) -> Option<FileStamp>`
- `pub fn read_primary(path: &Path) -> Option<BudgetData>` — read + `parse_budget_bytes` → `Valid(data)` only; never writes or recovers.
- `pub struct FileLock { file: fs::File }`
- `pub fn lock_exclusive(path: &Path) -> Result<FileLock, StorageError>` — opens/creates `append_suffix(path, ".lock")` with `OpenOptions::new().create(true).read(true).write(true)` and calls `file.lock()` (Rust std file lock, auto-released on drop).
- `save(path, data)` keeps its signature; `write_atomic` and the backup copy use unique temp paths.

- [ ] **Step 1: Write failing tests** in `storage::tests` (keep existing tests passing):
  - `file_stamp_and_read_primary_roundtrip`: after `save`, `file_stamp` is `Some`; after a second save it differs; `read_primary` equals the data; missing/corrupt/newer-version primary → `read_primary` is `None` and the file bytes are unchanged (no `.bak` created for corrupt/newer).
  - `concurrent_saves_leave_a_valid_primary`: two threads each save their own valid `BudgetData` (e.g. `budget_a()`/`budget_b()`) to the same temp path 30 times; after joining, `read_primary` is valid and equals one of the two complete states; no `*.tmp*` files remain in the directory; `budget.json.bak` (if present) is valid.
  - `lock_exclusive_serializes_read_modify_write`: two threads each loop 25 times: `let _g = lock_exclusive(&target).unwrap();` read integer from `counter.txt` (0 if missing), sleep 1 ms, write n+1; final value is 50.
  - Keep/adjust `stale_tmp_removed_only_on_loaded` for the legacy `budget.json.tmp` cleanup (load still removes that legacy path on valid primary).
- [ ] **Step 2: Run `cargo test storage`** → fails to compile (missing items).
- [ ] **Step 3: Implement in `src/storage.rs`**
  - `unique_tmp(path, tag)` = `append_suffix(path, &format!(".{tag}.tmp-{}-{n}", std::process::id()))` with a `static NEXT_TMP: AtomicU64`; `write_atomic` uses it; backup step copies primary to a unique backup temp then renames to `.bak`; on error only its own temp is removed. Keep `tmp_path()` for legacy cleanup in `load`.
  - `file_stamp`: `fs::metadata(path).ok().map(|m| FileStamp { len: m.len(), modified: m.modified().ok()? })` (return `None` if modified unavailable).
  - `read_primary`: `fs::read(path).ok()` → `parse_budget_bytes` → `Valid(data)` → `Some(data)`.
  - `lock_exclusive`: create parent dirs if needed, open lock file, `file.lock().map_err(io)`.
- [ ] **Step 4: Run `cargo test storage`** → pass; run `cargo test` → all pass.
- [ ] **Step 5: Commit** `feat: harden storage with unique temp files, lock, stamps and primary read`.

---

### Task 2: Three-way merge (`src/sync.rs`)

**Files:**
- Create: `src/sync.rs`; Modify: `src/lib.rs` (add `pub mod sync;`)

**Interfaces (produced):**
- `pub fn merge(base: &BudgetData, disk: &BudgetData, local: &BudgetData) -> BudgetData`

**Rules:** months keyed by `key` in sorted key order (union; month only on one side taken as-is; brand-new key on both sides keeps `local`). `settings` and `version` from `local`. For an existing month: scalars (`savings_rate_pct`, `bills_target_pct`, `savings_target_pct`) take the side that differs from base, preferring local on conflict. Row lists (`income`, `bills`, `purchases`) merged by id over the union sorted by id: a row present on one side with the other side unchanged from base takes the changed side (adds/deletes included); if only base differs… standard three-way: compute `local_changed = local_row != base_row`, `disk_changed = disk_row != base_row` (absent rows compare as `None`); if `!local_changed` → disk row; else if `!disk_changed` → local row; else if equal → it; else → local row. `next_id = max(local.next_id, disk.next_id, max row id + 1)`. `invoices` carry all fields (ids/paid states copied from chosen row). Result must validate.

- [ ] **Step 1: Write failing tests** in `sync::tests` (`base`/`disk`/`local` built with `BudgetData::new_empty()` + `ensure_open_month(&mut d, date(2026,12,27))` and helpers):
  - `unrelated_changes_both_survive`: base has Salary 1850, one repeating bill Rent 650; disk adds purchase "Lamp" 40 and marks Rent paid (paid_on Dec 27); local changes Salary to 1900; merged: Salary 1900, Rent paid with disk paid_on, purchase Lamp present; validate.
  - `same_row_conflict_prefers_local`: base/disk/local each set Rent amount 650/700/660; merged Rent 660; a disk-only edit to another bill survives.
  - `adds_and_deletes_merge_by_id`: disk adds purchase A and deletes bill B; local adds income line, deletes purchase C; disk edits bill D (local unchanged) → D edit kept; local add and disk add both present sorted by id; local deletion of an unchanged-by-disk row stays deleted; disk deletion of a local-edited row? (both changed → local row resurrected).
  - `rollover_on_disk_only_is_kept`: base Dec; disk = Dec rolled into Jan (new month, Jan purchase); local still Dec with Salary change; merged has Dec with local Salary change and disk's Dec state + Jan from disk; open month is Jan; validate. Also base Dec, disk = Jan, local = Jan (same key not in base) → local Jan kept.
  - `settings_and_next_id`: local changes currency symbol, disk changes default targets; merged settings from local; next_id > every id; validate.
  - `identical_changes_collapse`: both set Salary 1900 → one row; `base == disk == local` → equal data.
- [ ] **Step 2: Run `cargo test sync`** → compile fail; implement `src/sync.rs` and export; run → pass; run full `cargo test`.
- [ ] **Step 3: Commit** `feat: add three-way merge for concurrent desktop and phone edits`.

---

### Task 3: i18n keys for the phone page

**Files:** Modify `src/i18n.rs` (`KEYS`), `src/i18n_data.rs` (12 languages).

- [ ] **Step 1:** Add to `KEYS`: `"web.mark_paid"`, `"web.mark_unpaid"`, `"web.back"`. Run `cargo test i18n` → fails missing `English / web.mark_paid`.
- [ ] **Step 2:** Add arms at the top of each `fn <lang>(key)` (before `"month.start_next"`):
  - en: "Mark paid" / "Mark unpaid" / "Back to this month"
  - fr: "Marquer payée" / "Marquer impayée" / "Retour à ce mois"
  - es: "Marcar como pagada" / "Marcar como no pagada" / "Volver a este mes"
  - de: "Als bezahlt markieren" / "Als unbezahlt markieren" / "Zurück zu diesem Monat"
  - zh: "标记为已付" / "标记为未付" / "返回本月"
  - ja: "支払い済みにする" / "未払いに戻す" / "今月に戻る"
  - ko: "납부 완료로 표시" / "미납으로 되돌리기" / "이번 달로 돌아가기"
  - ar: "تحديد كمدفوع" / "تحديد كغير مدفوع" / "العودة إلى هذا الشهر"
  - hi: "भुगतान हो गया चिह्नित करें" / "भुगतान बाकी चिह्नित करें" / "इस महीने पर वापस जाएँ"
  - id: "Tandai sudah dibayar" / "Tandai belum dibayar" / "Kembali ke bulan ini"
  - ru: "Отметить оплаченным" / "Отметить неоплаченным" / "Вернуться к этому месяцу"
  - pt: "Marcar como paga" / "Marcar como não paga" / "Voltar para este mês"
- [ ] **Step 3:** `cargo test i18n` → pass. Commit `feat: translate phone page helper strings into all 12 languages`.

---

### Task 4: Web core — routes, actions, HTML/CSS (handler level)

**Files:**
- Modify: `Cargo.toml` (add `serde_urlencoded = "0.7.1"`), `src/lib.rs` (`pub mod web;`)
- Create: `src/web/mod.rs`, `src/web/actions.rs`, `src/web/render.rs`, `src/web/style.css`, `src/web/app.js`, `src/web/tests.rs`

**Interfaces (produced):**
- `pub const BASE_PATH: &str = "/budgeter"; pub const DEFAULT_PORT: u16 = 3917;`
- `pub struct RequestMeta<'a> { pub method: &'a str, pub target: &'a str, pub host: Option<&'a str>, pub origin: Option<&'a str>, pub fetch_site: Option<&'a str> }`
- `pub struct Response { pub status: u16, pub content_type: &'static str, pub headers: Vec<(&'static str, String)>, pub body: Vec<u8> }` with `Response::html`, `Response::redirect`, `Response::text`, `Response::not_found`, `Response::method_not_allowed`, `Response::forbidden`, `Response::payload_too_large`.
- `pub fn handle(meta: &RequestMeta, body: &[u8], data_path: &Path, today: NaiveDate) -> Response` — complete request handling for tests and the HTTP loop.
- Static asset accessors in `render.rs`: `app_js()`, `style_css()`, `manifest_json()`, `icon_png()`.

**Behaviour:**
- Path normalization: split `target` at `?`; if path is exactly `/budgeter` or starts `/budgeter/`, strip that prefix; `/` serves the dashboard (also `/budgeter/`). Query parsed with `serde_urlencoded` into pairs.
- Origin guard for `POST`: if `origin` present, its authority (`scheme://host[:port]` → `host[:port]`) must equal `host` case-insensitively; if `fetch_site` present it must be `same-origin` or `none`; otherwise 403 plain text.
- Data routes acquire `storage::lock_exclusive(data_path)` and then `load_state`: `storage::load` → `Loaded` (notice ignored) / `Fresh` (`BudgetData::new_empty()` + ensure, dirty) / `UnsupportedVersion`/`Unreadable` → 503 HTML technical page (English, no writes). Then `ensure_open_month(&mut data, today)` (dirty if not `None`). Mutations via `Month`/`BudgetData` methods; validation failure → 303 redirect with `?error=<key>` (whitelisted) + anchor and no save; success/rollover → `storage::save` (errors → 500 technical page) → 303 to `/budgeter/` (or `#anchor`) / 200 render. Static and `/healthz` routes skip data/lock.
- Routes and forms (field names in parentheses):
  - `GET /` — dashboard (`?error=` optional banner). Renders hero (`hero.*` copy: kicker, free remaining via `format_money`, empty caption or caption + caption_purchases + over pill), split bar segments (bills clay, savings sage, purchases gold-ish, free gold when >0; widths from `*_share`), legend, guide pills via `TargetState` (`guide.*`), check card form (`POST /budgeter/check`, `label`, `amount`, button `check.neutral_headline`), money-in list (`POST /budgeter/income/{id}/update` label/amount inputs + Save + remove button; add form `POST /budgeter/income/add` label optional/amount optional; total `money.total`), bills list (toggle form `POST /budgeter/bills/{id}/toggle` button label `web.mark_unpaid` when paid else `web.mark_paid`; name, amount, due date or `bills.no_due`, monthly/oneoff badge, `bills.paid_on`; edit link to `/budgeter/bills/{id}/edit` with text `tooltip.edit_bill`; delete form `POST /budgeter/bills/{id}/delete` with `data-confirm` = `delete.title`; totals `bills.total`/`bills.left_to_pay`; add form `POST /budgeter/bills/add` fields name/amount/due_day/repeats checked default, heading `bills.add`), purchases list (label, `format_date_fr` date, amount, remove form `POST /budgeter/purchases/{id}/remove`; totals `purchases.total`; empty states).
  - `POST /budgeter/check` (`label`, `amount`): parse amount (`parse_money_cents`); empty/invalid → 303 `?error=<key>#check`; else 200 dashboard with verdict block using `check_purchase` + desktop copy keys (`check.yes_*`, `check.no_*` / `check.over_*` when `free_remaining < 0`, `check.needs_income_*`); if `record_purchase_available(income_total, amount)` show Record form (`POST /budgeter/purchases`, hidden `label` = trimmed label or empty, hidden `amount` = amount cents as plain decimal, button `check.record`).
  - `POST /budgeter/purchases` (`label`, `amount`): amount must parse and be > 0; blank label → translated `purchase.default`; `alloc_id` + `add_purchase(..., today)`; redirect `/#purchases` or `?error=#check`/purchases anchor.
  - `POST /budgeter/purchases/{id}/remove` → `remove_purchase`; redirect `/#purchases`.
  - `POST /budgeter/bills/add` (`name`, `amount`, `due_day`, `repeats`) → `add_bill`; errors `?error=<key>#add-bill`; success `/#bills`.
  - `GET /budgeter/bills/{id}/edit` — edit page (`bill.edit_title`, form posting to same path, prefilled values, repeats checked per bill, Save `common.save`, Cancel link `/budgeter/` text `common.cancel`, `?error=` banner); unknown id → 303 `/?error=#bills`.
  - `POST /budgeter/bills/{id}/edit` — `update_bill`; errors back to edit page `?error=`; success `/#bills`.
  - `POST /budgeter/bills/{id}/delete` — `delete_bill`; `/#bills`.
  - `POST /budgeter/bills/{id}/toggle` — look up bill paid in open month, `set_bill_paid(id, !paid, today)`; `/#bills`.
  - `POST /budgeter/income/add` (`label`, `amount`): blank label → translated `income.other`; blank amount → 0; `alloc_id`, `add_income`, `set_income_amount`; errors `?error=<key>#income`.
  - `POST /budgeter/income/{id}/update` (`label`, `amount`): `update_income_label` + `set_income_amount`; errors `?error=#income`.
  - `POST /budgeter/income/{id}/remove` — `remove_income`; `LastIncomeLine`/`NotFound` → `?error=#income`, success `/#income`.
  - `GET /budgeter/bills/{id}/edit` ids are `u64` (`parse::<u64>()`, non-numeric → 404/redirect).
  - Static: `GET /style.css` (text/css), `/app.js` (application/javascript; attaches `submit` listeners honouring `data-confirm`), `/icon.png` and `/apple-touch-icon.png` (image/png, `include_bytes!("../../assets/icon.png")`), `/manifest.webmanifest` (application/manifest+json with start_url/scope `/budgeter/`, standalone, theme `#1E4A3F`, background `#F4EFE6`, 256 icon).
  - `GET /healthz` → 200 text `ok`.
  - Unknown path → 404; known path wrong method → 405.
- Error mapping: `MoneyError::{Empty→err.amount_empty, Invalid→err.amount_invalid, TooManyDecimals→err.amount_decimals, TooLarge→err.amount_large}`; `parse_due_day` error → `bill.due_error`; `ModelError::{NameLength→bill.name_error, LabelLength→err.income_label, DueDayRange→bill.due_error, AmountZero|AmountNegative→err.amount_zero, AmountTooLarge→err.amount_large}`. `LastIncomeLine`/`NotFound` on income remove (the remove button is hidden when only one line exists) → 303 to `/#income` with no error parameter. Flash whitelist: `err.amount_empty, err.amount_zero, err.amount_decimals, err.amount_large, err.amount_invalid, err.income_label, bill.name_error, bill.due_error, err.bill_due`; unknown keys are ignored.
- Helpers: `fn amount_edit_value(cents: Cents) -> String` (e.g. `"1850,00"`, blank/`0` for zero income fields is fine) used as input `value`; `fn amount_cents_value(cents) -> String` same format for hidden fields, both accepted by `parse_money_cents`.
- HTML: `<html lang="{code}" dir="{rtl for Arabic}">`, viewport meta, theme-color, manifest link, apple-touch-icon, stylesheet `/budgeter/style.css`, deferred script `/budgeter/app.js`; all links/forms absolute `/budgeter/...`; every dynamic string via `escape_html` (`& < > " '`), amounts/plain inputs via `escape_html`; title `Budgeter — {month label}`.
- CSS (`style.css`): palette variables mirroring desktop light/dark (`@media (prefers-color-scheme: dark)`), single column max-width 560px, cards, 16px inputs, 44px touch buttons, hero card, split bar segments, pills, bill row/paid circle, RTL-safe flex layout, no external assets.
- `web/tests.rs` (handler-level tests with `tempfile::tempdir`, seeded data via helper, `today = 2026-12-27`):
  - `healthz_and_prefix_forms`: `/healthz` and `/budgeter/healthz` 200 "ok"; `/` and `/budgeter/` render dashboard; unknown 404; `POST /healthz` 405.
  - `static_assets_and_manifest`: CSS/JS/icon/apple-touch-icon/manifest status and content types; manifest contains `/budgeter/` start_url.
  - `origin_guard_blocks_cross_site_posts`: POST `/check` with `Origin: https://evil.example` + `Host: 127.0.0.1:3917` → 403 and file unchanged; `Sec-Fetch-Site: cross-site` → 403; same-origin `Origin: https://desktop.example.ts.net` + matching Host → passes; no headers → passes.
  - `dashboard_renders_money_copy_in_language`: English data body contains formatted free remaining, `MONEY IN`/`BILLS THIS MONTH`; French (`set_language(Lang::French)`) contains `ARGENT ENTRANT`; Arabic has `dir="rtl"`.
  - `dashboard_escapes_user_text`: bill/income/purchase labels `<script>alert("x")</script> & 'q'` → raw `<script>` absent, escaped entities present; same on edit page; `?error=<script>` ignored.
  - `check_verdicts_and_record_button`: 520 with income 1990 → yes body + Record form; over-free → No copy (`check.no_headline`); already-over month → `check.over_headline`; zero income → `check.needs_income_headline` no Record; invalid/empty amount → 303 `?error=err.amount_empty#check`.
  - `purchases_add_default_label_and_remove`: blank label → `Purchase`, persisted, redirect `/#purchases`; amount `0`/garbage → error redirect, no purchase; remove deletes and saves.
  - `bills_add_edit_toggle_delete`: add valid bill (due 5, repeats) persists; invalid name/due/amount redirect with `bill.name_error`/`bill.due_error`/`err.amount_zero` and no bill; edit page prefilled; edit updates; toggle sets paid + `paid_on = today`, second toggle clears; delete removes.
  - `income_add_update_remove`: add with blank label/amount uses translated "Other income"/0; update label/amount persisted; invalid label → `err.income_label`; remove works; removing the only line redirects with error and keeps it.
  - `server_rollover_saves_new_month`: data in Nov, `today` in Dec → GET dashboard triggers rollover, file now has Dec open with carried income/repeating bills; POST purchase in Dec lands in Dec.
  - `corrupt_or_newer_file_returns_503_without_writing`: corrupt bytes and version 2 file → 503 HTML, bytes unchanged, no `.bak` written; `Fresh` (missing file) creates/saves a valid month.
  - `error_query_whitelist`: known key rendered translated; unknown key not rendered.
- [ ] Steps: write `web/tests.rs` first (red compile), implement modules until `cargo test web` passes, run `cargo test`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`. Commit `feat: add phone web companion handler, actions and responsive pages`.

---

### Task 5: `budgeter-server` binary and HTTP loop

**Files:**
- Modify: `Cargo.toml` (`tiny_http = "0.12.2"`; `[[bin]] name = "budgeter-server" path = "src/bin/budgeter_server.rs"`), `src/web/mod.rs` (`pub mod server;`), new `src/web/server.rs`, `src/bin/budgeter_server.rs`.

**Interfaces (produced):**
- `pub fn serve(port: u16, data_path: PathBuf, log_path: Option<PathBuf>) -> Result<(), String>`
- `fn log_line(log_path: Option<&Path>, message: &str)` (append `[YYYY-MM-DD HH:MM:SS] message`; create parent; failures ignored).

**Behaviour:**
- `serve`: bind `tiny_http::Server::http(("127.0.0.1", port))` (error → log + `Err`), log `listening on 127.0.0.1:{port} (data: <path>)`, then for each incoming request: read method, url, Host/Origin/Sec-Fetch-Site headers; read body via `request.as_reader().take(16385)`; >16384 → 413; call `crate::web::handle(&RequestMeta{...}, &body, &data_path, Local::now().date_naive())`; respond with status, Content-Type, response headers plus `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Content-Security-Policy: default-src 'none'; style-src 'self' 'unsafe-inline'; img-src 'self'; script-src 'self'; form-action 'self'; base-uri 'none'`, `X-Frame-Options: DENY`, `Cache-Control: no-store` for HTML/redirects. Handle request read errors by logging and continuing.
- `src/bin/budgeter_server.rs`: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`; port from `--port N` or `BUDGETER_PORT` else 3917 (invalid → log + exit 1); data path = `BUDGETER_DATA` if set else `storage::data_file_path()`; log path = `BUDGETER_SERVER_LOG` if set else `%LOCALAPPDATA%\Budgeter\server.log` (fallback temp dir); call `budgeter::web::server::serve`, on Err log and `std::process::exit(1)`.
- Tests in `server.rs` (or `web/tests.rs`):
  - `http_roundtrip_over_raw_tcp`: bind `Server::http("127.0.0.1:0")`, handle two requests on a thread using the same conversion helper as `serve` (extract `fn handle_tiny(request, data_path, today, log)`), connect with `std::net::TcpStream`, send `GET /healthz HTTP/1.1` → response contains `200` and `ok`; send `POST /budgeter/purchases` form with `Origin` mismatching/exact/absent as appropriate → expect 403/303/303 and persistence check via `read_primary`.
- [ ] Build/test: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release --bin budgeter-server`. Commit `feat: add budgeter-server HTTP companion binary`.

---

### Task 6: Desktop sync — live reload + merge-before-save

**Files:** Modify `src/app.rs`, `tests/ui_flow.rs`.

**Interfaces (produced):**
- `BudgetUi` fields: `pub known_file_stamp: Option<storage::FileStamp>`, `pub last_disk_check: Instant`, `pub last_synced: BudgetData`.
- `BudgetUi::poll_disk(&mut self, ctx: &egui::Context)` (checks `last_disk_check.elapsed() >= 500ms`, resets it, calls `reload_if_safe`); `pub fn reload_if_safe(&mut self, ctx: &egui::Context) -> bool` (ignores throttle; tests call directly or set `last_disk_check` back).
- `BudgetUi::persist(&mut self) -> Result<(), storage::StorageError>` (lock → stamp/read/merge → save → update `last_synced`/`known_file_stamp`).

**Behaviour:**
- Constructors (`BudgeterApp::new`): Fresh → `known_file_stamp: storage::file_stamp(&path)` (usually None), `last_synced: data.clone()`, `last_disk_check: Instant::now()`. Loaded → same with `file_stamp` after load; keep existing notice/rollover flow.
- In `BudgeterApp::ui` Budget screen, at start of frame: `ui.ctx().request_repaint_after(Duration::from_millis(500)); state.poll_disk(ui.ctx());` before `dashboard::show`. Save block: `if state.needs_save { state.needs_save = false; match state.persist() { Ok(()) => state.save_error = None, Err(e) => state.save_error = Some(e.to_string()) } }`; `on_exit` uses `persist()` too (ignore error).
- `reload_if_safe`: return false if `needs_save || save_error.is_some() || settings_dialog.is_some() || bill_dialog.is_some() || delete_bill.is_some() || start_next_open || ctx.memory(|m| m.focused().is_some())`. Read `stamp = storage::file_stamp(path)`; if `stamp == known_file_stamp` → false. `let Some(disk) = storage::read_primary(path) else { return false }`. Remember `was_open = selected_is_open()`, selected key; swap `data = disk`, `last_synced = data.clone()`, update selection (new open idx if `was_open`, else same key if present, else open idx), set `known_file_stamp = stamp`; return true.
- `persist`: `let _lock = storage::lock_exclusive(path)?;` if `file_stamp(path) != known_file_stamp` and `read_primary(path)` returns `Some(disk)` with `disk != last_synced`, compute `merged = sync::merge(&last_synced, &disk, &data)`; if `merged.validate().is_ok()` replace `data` with merged and adjust selection as in reload. Then `storage::save(path, &data)?`, set `last_synced = data.clone()`, `known_file_stamp = file_stamp(path)`.
- Update `tests/ui_flow.rs` `demo_ui()`/`history_ui()` literals with the new fields (`known_file_stamp: None`, `last_disk_check: Instant::now()`, `last_synced: data.clone()` before moving `data`).
- Failing tests first (new temp-file based helper `ui_with_temp_data(data) -> (TempDir, BudgetUi)` saved with `storage::save`, `known_file_stamp = file_stamp`, `last_synced = data.clone()`):
  - `external_save_is_reloaded_on_poll`: phone-simulated `storage::save` adds a purchase / changes salary; call `state.reload_if_safe(&ctx)` → true and `state.data` equals on-disk data; `reload_if_safe` again → false; with disk renamed to a next month (ensure_open_month Jan on disk) and desktop previously on open Dec → after reload `selected_idx == open_idx` (new month); with `selected_idx = 0` (closed) → stays 0 after an unrelated reload.
  - `reload_deferred_while_dialog_open`: set `state.bill_dialog = Some(BillDialog::add())`; external save; `reload_if_safe` → false and data unchanged; clear dialog → true and updated. Also focused field: trigger via `ctx.memory_mut(|m| m.request_focus(views::check_card::amount_field_id()))` and run a frame so focus exists, external save, `reload_if_safe` → false; drop focus → true.
  - `save_merges_external_changes_into_local_save`: temp file; external save adds phone purchase + toggles a bill; local edits salary in memory and `needs_save = true`; run frame (or call `persist()`); on-disk data via `read_primary` contains BOTH local salary change and phone purchase/toggle; `save_error` none; `last_synced` updated.
  - `invalid_external_file_is_ignored`: overwrite file with garbage; `reload_if_safe` → false, in-memory data unchanged.
  - Keep all existing UI tests passing.
- [ ] Run `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`. Commit `feat: keep desktop in sync with the phone companion via reload and merge`.

---

### Task 7: Installer, smoke test, README

**Files:** Modify `install.ps1`, `tests/install_smoke.ps1`, `README.md`.

**`install.ps1`:**
- Build: `& cargo build --release --locked --bin budgeter --bin budgeter-server` (same EAP-safe pipe); verify both `target\release\budgeter.exe` and `target\release\budgeter-server.exe` exist.
- After build succeeds: stop running `budgeter-server` (`Get-Process -Name budgeter-server -ErrorAction SilentlyContinue | Stop-Process -Force`), copy server exe to `%LOCALAPPDATA%\Programs\Budgeter\budgeter-server.exe` (desktop copies unchanged).
- Validate `[Environment]::GetFolderPath('Startup')` up front with the other folders; create Startup shortcut `Budgeter Server.lnk` via `New-Shortcut` (extend function with optional `-WindowStyle` and description parameter; target server exe, working dir install dir, description "Budgeter phone companion server", WindowStyle 7).
- Start server hidden (`Start-Process -FilePath $serverExe -WindowStyle Hidden`); poll `http://127.0.0.1:3917/healthz` (`Invoke-WebRequest -UseBasicParsing -TimeoutSec 2`) up to 5 s; warn with log path on failure.
- Tailscale: if `Get-Command tailscale` exists, run `& tailscale serve --bg --set-path /budgeter http://127.0.0.1:3917` (EAP-safe); on `$LASTEXITCODE -ne 0` warn with the manual command; on success read `(& tailscale status --json | ConvertFrom-Json).Self.DNSName.TrimEnd('.')` and build `$phoneUrl = "https://$dns/budgeter/"` (guard null/empty). Do not reset or modify other handlers.
- Summary adds lines: Server path, Startup shortcut, Phone URL (or "run tailscale serve --bg --set-path /budgeter http://127.0.0.1:3917").
- `tests/install_smoke.ps1`: add `$serverExe = "$installDir\budgeter-server.exe"`, `$startup = [Environment]::GetFolderPath('Startup')`, `$startupLink = "$startup\Budgeter Server.lnk"`; include both in `Get-ArtifactSnapshot`; after first install assert server exe exists, startup link exists/target/server/description, install dir has exactly `Budgeter.exe` and `budgeter-server.exe`, `GET http://127.0.0.1:3917/healthz` status 200 body `ok`, `GET http://127.0.0.1:3917/budgeter/` status 200 body matches `Budgeter`; update the "install folder holds only Budgeter.exe" assertion to the two-exe set; after the second install assert healthz still 200 and startup shortcut still targets server exe; missing-cargo/failed-build/stubborn snapshots include server exe/startup link; optional conditional tailscale check: if `Get-Command tailscale` and `tailscale serve status` exits 0 → output matches `/budgeter` and `127.0.0.1:3917` (else print skip). Keep all existing assertions passing.
- `README.md`: add "Phone companion (Tailscale)" section (what it does, one-time `.\install.ps1` needs Rust + Tailscale + PC on; URL `https://<your-pc>.<tailnet>.ts.net/budgeter/` printed by installer / find with `tailscale serve status`; Tailscale app on phone must be connected; Add to Home Screen; dashboard + Can I pay this? + purchases + bills + income on phone; settings/past months/Start next month desktop-only; same `budget.json`, desktop updates within ~1s, unrelated edits merged, don't edit the same row simultaneously on both; tailnet only private; local URL `http://127.0.0.1:3917/budgeter/`; troubleshooting `%LOCALAPPDATA%\Budgeter\server.log`). Update Project layout (sync/web modules, `budgeter-server` binary, `src/web/style.css`, `src/web/app.js`), Development dev tools (`cargo run --bin budgeter-server`; `--port`; `BUDGETER_DATA`), tests paragraph (merge/storage/CSRF/web/installer), removal note (server exe, Startup shortcut, remove the `/budgeter` Tailscale Serve handler).
- [ ] Run `install_smoke.ps1` and `cargo test`; commit `feat: install and autostart the Budgeter phone companion with Tailscale Serve`.

---

### Task 8: Verify, review, live QA and ship

- [ ] **Step 1:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `powershell -ExecutionPolicy Bypass -File tests\install_smoke.ps1` all green on the branch.
- [ ] **Step 2:** Scrub check: new commits contain no personal identifiers/tool names/secrets (`git log origin/main..HEAD -p` check; patterns kept out of public files).
- [ ] **Step 3:** Fresh read-only reviewer subagent with the branch diff, plan, spec, Review Focus list verbatim and rulings; Critical/Important get one TDD fix pass; Minor deferred/reported.
- [ ] **Step 4:** Merge `feature/phone-web` into `main` (`--no-ff`), delete branch; run `install.ps1` on `main` (builds both bins, installs, restarts server, configures Tailscale Serve).
- [ ] **Step 5:** Live QA (read-only against real data):
  - `tailscale serve status` shows the pre-existing `/` → `http://127.0.0.1:7742` unchanged and `/budgeter` → `http://127.0.0.1:3917`.
  - `Get-Process budgeter-server` running from `%LOCALAPPDATA%\Programs\Budgeter\budgeter-server.exe`; `GET http://127.0.0.1:3917/healthz` 200 `ok`; `GET https://<pc>.<tailnet>.ts.net/budgeter/` (Invoke-WebRequest on this PC) returns 200 with the phone dashboard HTML (French labels from live settings, no mutation).
  - Capture the phone page visually (e.g. temporary headless Edge/Chrome screenshot if available, or inspect HTML) and verify single-column layout/CSS loads via `/budgeter/style.css`.
  - `cargo test` still green on `main`; push `main`; relaunch desktop app from the Desktop shortcut and confirm it runs on live data; leave server + app running.
  - Temp QA files removed; no live budget mutations from QA (only healthz/GET).
- [ ] **Step 6:** Report to the user: phone URL, what works on the phone, desktop-only features, Tailscale on phone + PC on, `install.ps1` refresh, any deferred minors/rulings.
