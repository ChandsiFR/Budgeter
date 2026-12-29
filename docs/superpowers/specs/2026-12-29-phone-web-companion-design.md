# Budgeter - Phone web companion over Tailscale (design)

**Date:** 29/12/2026
**Status:** Approved
**Size:** Project

## Intent and why

The user wants Budgeter on their phone while away from the PC, with **one
linked copy of the data**: adding something on the phone must show up in the
desktop app on the PC, and PC edits must show up on the phone. There is no
separate budget on the phone.

Tailscale is already installed and logged in on the PC and phones, and one
Tailscale Serve root handler already exists on this PC for another app — it
must not be disturbed. The phone reaches the PC only through the tailnet;
nothing is exposed publicly.

## Goals

- Phone-friendly web page served by a small companion server on the PC, over
  Tailscale Serve at a `/budgeter` path (HTTPS, tailnet only).
- Phone actions read and write the same `%APPDATA%\Budgeter\data\budget.json`
  as the desktop app (atomic saves + backup through `storage`), so the data is
  shared, never copied.
- Desktop picks up phone edits within about a second (file-stamp polling +
  reload while safe), and the server reads fresh data on every request so PC
  edits show on the next phone action/refresh.
- Companion server runs in the background from login (installed by
  `install.ps1`), so the phone works even when the desktop window is closed
  (PC on and connected to Tailscale).
- Phone page follows the desktop's saved language (all 12 languages, incl.
  RTL for Arabic) and currency symbol; single-column, touch-sized, looks like
  Budgeter (warm cream/dark palette), can be added to the home screen.

### Phone features (first version)

1. This month at a glance: free-to-spend hero, caption, split bar, legend,
   guide pills, income/bills/purchases totals.
2. **Can I pay this?**: amount + optional label -> verdict copy identical to
   the desktop rules, with **Record purchase** when the desktop would allow
   it; recorded purchases list with remove.
3. Bills: mark paid / unpaid, add (name, amount, due day, repeats), edit,
   delete (with confirmation).
4. Income: edit label and amount per line, add a line, remove a line (not the
   last one).
5. Automatic month rollover happens on the server too (`ensure_open_month`);
   the phone shows only the current open month.

### Desktop-only in this version

Settings, browsing past months, Start next month early, recovery screens and
backup notices. The phone never edits settings; it follows them.

## Non-goals / anti-goals

- No offline use when the PC is off or Tailscale is disconnected; no phone
  storage of budget data, no push/sync queue.
- No public exposure (no Tailscale Funnel), no user accounts or login beyond
  the tailnet itself.
- No change to the desktop UI layout, storage schema, or domain rules.
- No new data file, no second copy of `budget.json`.
- Do not change or remove the existing Tailscale Serve `/` handler.

## Approaches considered

1. **Background companion server + `budgeter-server.exe` at login (chosen).**
   Works with the desktop window closed; single extra process; data stays in
   the one JSON file.
2. Server hosted inside the desktop app. Rejected: phone locked out whenever
   the desktop window is closed.
3. Same egui app compiled to WASM. Rejected: desktop-width UI is poor on a
   phone and still needs a sync backend.
4. Remote desktop over Tailscale. Rejected: full features but cramped on a
   phone.

## Architecture

### Binary and modules

- New binary target `budgeter-server` (`src/bin/budgeter_server.rs`, Windows
  GUI subsystem in release so no console window) inside the same crate, so it
  reuses `model`, `budget`, `format`, `lifecycle`, `storage`, `i18n`.
- New library module `src/web/`:
  - `mod.rs` — tiny_http server loop, request body/limit, optional prefix
    stripping, route dispatch, response helpers, `handle()` for tests.
  - `actions.rs` — form parsing and domain mutations on a loaded
    `BudgetData`; maps `ModelError`/`MoneyError` to existing i18n error keys.
  - `render.rs` — HTML pages + CSS (`src/web/style.css`, `include_str!`),
    manifest and icon responses; `escape_html` for every dynamic value.
- New library module `src/sync.rs`: pure three-way merge
  `pub fn merge(base: &BudgetData, disk: &BudgetData, local: &BudgetData) -> BudgetData`
  used by the desktop before saving over a file that changed externally.
- Dependencies: `tiny_http` (sync, small) and `serde_urlencoded` for form
  bodies. No async runtime, no template engine, no JS framework. A tiny inline
  script only handles `data-confirm` forms.

### Process, port and paths

- Listens on `127.0.0.1:3917` (`--port N` argument or `BUDGETER_PORT`
  override for tests). Never binds a non-loopback interface.
- Data file: `storage::data_file_path()` (same as desktop); `BUDGETER_DATA`
  overrides it for tests/dev, as elsewhere.
- Startup/error log: `%LOCALAPPDATA%\Budgeter\server.log` (append; override
  with `BUDGETER_SERVER_LOG`); no logging of budget contents.
- URL base path `/budgeter`. Tailscale Serve strips the prefix before
  forwarding, so server routes accept both `/budgeter/...` and unprefixed
  `/...` (strip an optional prefix); `/` and `/budgeter/` serve the dashboard.
  HTML links and redirects always use `/budgeter/...`.
- `GET /healthz` (and `/budgeter/healthz`) returns `ok` with 200 and touches
  no data.

### Data access rules (server)

Every HTTP request is self-contained; nothing is cached between requests.

1. Load via `storage::load(path)`: `Loaded` uses the data; `Fresh` starts from
   `BudgetData::new_empty()`; `UnsupportedVersion`/`Unreadable` returns a 503
   plain technical error page and writes nothing.
2. Run `ensure_open_month(&mut data, today)`; a rollover/initialisation marks
   the data dirty (saved even for a plain GET).
3. Apply the action through the existing `Month` methods; validation errors
   change nothing and redirect back with `?error=<known key>` (whitelisted
   keys only, mapped to the current language) plus an anchor.
4. If dirty, `storage::save(path, &data)` (atomic + backup); save failure
   returns a 500 technical error page.
5. Every request that reads-modifies-saves takes the storage's cross-process
   exclusive lock (`storage::lock_exclusive`) around the load/apply/save
   sequence. Requests are also handled sequentially (single accept loop).

Purchases and paid dates use the local calendar date (`Local::now()`), passed
in as `today` by handlers so tests can pin it.

### Cross-process write safety (`storage.rs`)

- Atomic writes use unique per-write temp names (PID + process-wide counter)
  for both the primary (`budget.json.*.tmp`) and the backup temp, so two
  processes saving at once can never truncate or rename each other's temp
  file. Cleanup on failure removes that write's own temp files only; loading a
  valid primary still removes a legacy `budget.json.tmp`.
- `pub struct FileLock { .. }` and `pub fn lock_exclusive(path: &Path) ->
  Result<FileLock, StorageError>` take an OS-level exclusive lock on
  `budget.json.lock` using `std::fs::File::lock()` (released automatically on
  drop / process exit; the empty lock file stays). Both the server's
  read-modify-save and the desktop's save path hold it. The lock is
  re-entrant-free and blocking; critical sections are a single tiny
  file read/write.
- `pub struct FileStamp { pub len: u64, pub modified: SystemTime }` (Copy,
  Eq), `pub fn file_stamp(path: &Path) -> Option<FileStamp>`, and
  `pub fn read_primary(path: &Path) -> Option<BudgetData>` (parses and
  validates the primary only; never recovers or writes).

### Desktop sync (file watching + three-way merge)

- `BudgetUi` gains `known_file_stamp: Option<FileStamp>`,
  `last_disk_check: Instant`, and `last_synced: BudgetData` (the last data
  known to be on disk: set after startup load, after every reload, and after
  every successful save; for a brand-new unsaved file it starts as the
  loaded/empty data and is refreshed after the first save).
- **Live reload.** In the Budget screen every frame:
  `ctx.request_repaint_after(500ms)` so polling continues without input. At
  most every 500 ms, read `file_stamp(path)`. If it differs from
  `known_file_stamp` and reload is safe — `!needs_save`, no `save_error`, no
  open dialogs (`settings_dialog`, `bill_dialog`, `delete_bill`,
  `start_next_open`), and no focused text field
  (`ctx.memory(|m| m.focused().is_none())`) — then:
  - read `read_primary(path)`; if valid, replace `state.data` and
    `last_synced`, remember the selected month key and whether the previous
    selection was the open month, then select the new open month if it was
    (so a phone-triggered rollover lands on the new month) or the same key if
    still present otherwise; update `known_file_stamp`.
  - Invalid/missing primary leaves the desktop data untouched and retries on a
    later tick.
- **Safe save (no lost phone edits).** Desktop saves hold the exclusive lock,
  read the disk stamp, and if it differs from `known_file_stamp` try
  `read_primary`. When a valid disk copy exists and differs from
  `last_synced`, compute `sync::merge(&last_synced, &disk, &state.data)`,
  replace `state.data` with the merged result, and save it; then update
  `last_synced` and `known_file_stamp`. With no external change the save is
  the plain `storage::save`. If the disk primary is invalid, save the local
  data as before (never read/recover from backup here).
- **Merge rules** (`sync::merge`, pure):
  - Months keyed by `key`, ordered by key (union of base, disk, local; a month
    present on only one side is taken as-is; a brand-new month created on
    both sides keeps the local copy).
  - Settings and the version are taken from local (the phone cannot change
    them).
  - Within an existing month, the scalar fields (`savings_rate_pct`,
    `bills_target_pct`, `savings_target_pct`) take the side that changed from
    base (local if both changed).
  - Row lists (`income`, `bills`, `purchases`) are merged by row `id` in
    ascending id order: if only the local side changed a row (including
    adding or deleting it relative to base), take local; if only disk changed
    it, take disk; if both changed the same row differently, local wins;
    identical changes collapse to one row. Rows added on both sides with
    different ids are both kept.
  - `next_id` becomes `max(local.next_id, disk.next_id, max row id + 1)`; the
    result is validated (debug assertion/`expect` on merge invariants; caller
    falls back to plain save if merge validation fails).
- A same-instant race remains last-writer-wins **only for the same row/value
  edited on both sides**; unrelated edits on the other side are preserved.

### Request origin guard (CSRF)

- `POST` handlers require same-origin browser requests: if an `Origin` header
  is present, its authority (host[:port]) must match the request's `Host`
  header (case-insensitive); if `Sec-Fetch-Site` is present it must be
  `same-origin` or `none`. Requests with neither header (curl, tests, older
  clients) are allowed. Mismatches return 403 and change nothing. This stops
  a random web page in the PC's browser from posting to `127.0.0.1:3917`
  while keeping the Tailscale-served page (`Host`/`Origin` =
  `<pc>.<tailnet>.ts.net`) and local page working.

### Routes and actions

All mutation routes are POST form submissions (PRG: 303 redirect to
`/budgeter/` + anchor); reads are GET. Body limit 16 KB.

- `GET /budgeter/` — dashboard. Query `?error=<key>` shows a translated error
  banner. `POST /budgeter/check` (fields `label`, `amount`) renders the same
  dashboard (200) with the verdict block:
  - invalid amount -> redirect `/?error=<amount key>#check`;
  - verdict via `budget::check_purchase` and the desktop copy keys
    (`check.yes_*`, `check.no_*`, `check.over_*`, `check.needs_income_*`);
  - when `record_purchase_available(income_total, amount)` holds, show a
    **Record purchase** form (hidden label/amount) posting to
    `/budgeter/purchases`.
- `POST /budgeter/purchases` (`label`, `amount`) — add purchase (blank label ->
  `purchase.default`, amount must be > 0); redirect `/#purchases`.
- `POST /budgeter/purchases/{id}/remove`; redirect `/#purchases`.
- `POST /budgeter/bills/add` (`name`, `amount`, `due_day` optional, `repeats`
  checkbox) -> add_bill; errors redirect `/?error=<key>#add-bill`; success
  `/#bills`.
- `GET /budgeter/bills/{id}/edit` — edit page with prefilled form; unknown id
  redirects `/?error=...#bills`.
- `POST /budgeter/bills/{id}/edit` — update; errors back to the edit page with
  `?error=`; success `/#bills`.
- `POST /budgeter/bills/{id}/delete` — delete; `/#bills`. Dashboard delete
  buttons and edit page use `data-confirm` (translated `delete.title`).
- `POST /budgeter/bills/{id}/toggle` — `set_bill_paid(id, !paid, today)`;
  `/#bills`.
- `POST /budgeter/income/add` (`label` optional -> blank becomes translated
  `income.other`, `amount` optional -> 0); `/#income`.
- `POST /budgeter/income/{id}/update` (`label`, `amount`); errors
  `/?error=<key>#income`.
- `POST /budgeter/income/{id}/remove` — model refuses the last line; errors
  redirect with banner.
- `GET /budgeter/style.css`, `/budgeter/icon.png` (bundled 256px app icon),
  `/budgeter/apple-touch-icon.png` (same bytes),
  `/budgeter/manifest.webmanifest` (name/short_name `Budgeter`, standalone,
  `start_url` and `scope` `/budgeter/`, theme `#1E4A3F`, background
  `#F4EFE6`, 256px icon).
- Unknown path -> 404; wrong method -> 405.

Validation mapping: `MoneyError` variants -> `err.amount_empty` /
`err.amount_zero` / `err.amount_decimals` / `err.amount_large` /
`err.amount_invalid`; bill due parse reuses `views::bill_dialog::parse_due_day`
and `err.bill_due`; `ModelError::NameLength` for bills -> `bill.name_error`;
`LabelLength` -> `err.income_label`; `DueDayRange` -> `bill.due_error`;
`AmountZero`/`Negative` -> `err.amount_zero`; `AmountTooLarge` ->
`err.amount_large`; `NotFound` on mutating an unseen id redirects with the
generic error or ignores for delete/remove.

### Phone page look and copy

- HTML5, `viewport` meta, language from `data.settings.language`, `dir="rtl"`
  for Arabic, `<title>Budgeter — {month}</title>`. System font stack; warm
  palette via CSS variables mirroring the desktop light/dark tokens and
  `prefers-color-scheme: dark`.
- Layout: max-width ~560 px single column, cards with generous padding,
  inputs font-size >= 16 px, buttons/links >= 44 px tall, sticky-free simple
  flow; hero card in forest green (or dark equivalent) with big free number;
  split bar with four coloured segments computed from `summarize` shares;
  guide pills using the same rules as the desktop hero; bill rows with a big
  round paid toggle; amounts formatted with `format::format_money` and symbol;
  dates with `format::format_date_fr` (DD/MM/YYYY).
- Reuses existing i18n keys wherever possible. Three new keys, translated in
  all 12 languages: `web.mark_paid`, `web.mark_unpaid`, `web.back`.
- Every user-typed string and every dynamic value is HTML-escaped; attribute
  values are quote-escaped; no user text goes into scripts.
- Errors from the query string are only rendered if the key is in a small
  whitelist of known `err.*`/`bill.*` keys.

### Installer, startup and Tailscale Serve

`install.ps1` gains a companion-server section (still no admin, no registry,
no PATH edits):

1. Validate folders + cargo, then close the running desktop app gracefully (as
   now). Build both binaries: `cargo build --release --locked --bin budgeter
   --bin budgeter-server`.
2. Stop any running `budgeter-server` (force is safe: it has no unsaved
   memory state; saves are atomic per request) only after the build succeeds.
3. Copy `budgeter.exe` to `dist\`, `%LOCALAPPDATA%\Programs\Budgeter\Budgeter.exe`
   and `%USERPROFILE%\.cargo\bin\budgeter.exe` (unchanged); copy
   `budgeter-server.exe` to `%LOCALAPPDATA%\Programs\Budgeter\budgeter-server.exe`.
4. Shortcuts unchanged for desktop app, plus a Startup shortcut:
   `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Budgeter Server.lnk`
   -> installed `budgeter-server.exe`, working dir install folder, window
   style minimized, description "Budgeter phone companion server".
5. Start the new server (hidden), poll `http://127.0.0.1:3917/healthz` for up
   to 5 s; warn with the log path if it does not answer.
6. If `tailscale` is on PATH: run
   `tailscale serve --bg --set-path /budgeter http://127.0.0.1:3917` (adds a
   path handler; existing `/` handler stays). On failure print a warning with
   the exact command to run manually. On success read
   `tailscale status --json` (`Self.DNSName`, trim trailing dot) and print the
   phone URL `https://<dns>/budgeter/`.
7. Summary adds server path, Startup shortcut and phone URL (or the manual
   hint).

### README

- New "Phone companion (Tailscale)" section: what it does, one-time
  `.\install.ps1`, opening `https://<your-pc>.<tailnet>.ts.net/budgeter/` on the
  phone with Tailscale connected, Add to Home Screen, what can be done on the
  phone vs desktop-only, data-sync note (same file, updates within ~1 s; avoid
  editing the exact same thing simultaneously), private tailnet only, local
  check `http://127.0.0.1:3917/budgeter/`, server log path.
- Update project layout, Development dev tools (`cargo run --bin
  budgeter-server`; `--port`/`BUDGETER_DATA`) and removal note (server exe,
  Startup shortcut, remove the `/budgeter` serve handler).

## Tests

- `web` unit tests (route handler against temp data files, pinned `today`):
  - `GET /healthz` and prefix handling (`/budgeter/...` and unprefixed `/...`,
    `/` serves the dashboard because Tailscale strips the prefix); static
    CSS/icon/manifest responses.
  - Origin guard: POST with a foreign `Origin` or cross-site `Sec-Fetch-Site`
    returns 403 and changes nothing; same-origin `Origin` and header-less
    requests (curl/tests) succeed.
  - Dashboard renders free-to-spend, totals, split/guide copy in English and
    French; RTL `dir` for Arabic; HTML escaping of a bill/income/purchase
    label containing `<script>` and quotes.
  - `POST /check` verdicts (Yes, No, over, needs-income) and record button
    availability; invalid amount redirects with an error key.
  - Purchases: add (default label, validation), remove, persisted to disk.
  - Bills: add valid/invalid (name, amount, due day), edit page prefilled,
    update, delete, toggle paid/unpaid sets `paid_on` to today / clears it.
  - Income: add (blank label -> translated default), update label/amount,
    remove, last-line removal refused with error banner.
  - Rollover on the server: accessing with a next-month `today` creates and
    saves the new month; purchases land in it.
  - Unknown path 404, wrong method 405, corrupt file -> 503 technical page
    without writing.
  - One HTTP-level test binding `127.0.0.1:0` with tiny_http and reading a
    response over a raw TCP socket.
- `storage` tests: `file_stamp` changes after save; `read_primary` returns
  data for a valid file and `None` for missing/corrupt/newer files without
  writing; concurrent saves from two threads leave a valid primary equal to
  one complete write (unique temp names); `lock_exclusive` serializes two
  threads doing read-increment-save through a shared counter file.
- `sync` tests: unrelated edits on disk and local both survive; same-row
  conflict prefers local; deletions vs unchanged/edited rows; added rows on
  both sides; settings/scalars; month rollover created on disk while local
  had none; merged result validates.
- Headless UI tests (`tests/ui_flow.rs`): external save is picked up after a
  forced check tick (data changes, open-month selection follows a server
  rollover, closed-month selection preserved), reload is deferred while a
  dialog is open or a field is focused, an invalid external file is ignored,
  and a local save over an externally changed file merges disk changes (a
  phone purchase survives a desktop edit made while a dialog was open).
- `i18n` completeness/placeholder tests cover the three new keys.
- `install_smoke.ps1` additions: server exe installed, Startup shortcut
  created/targeted, `GET /healthz` returns 200, `GET /budgeter/` returns 200
  and contains "Budgeter" (read-only against the live data file), snapshots
  include server exe and Startup shortcut on missing-cargo/failed-build/
  stubborn cases, install folder contains both exes; reinstall restarts the
  server and it still answers.
- Manual/live QA: `install.ps1` on main; `tailscale serve status` shows the
  existing `/` handler unchanged plus `/budgeter` -> `127.0.0.1:3917`; the
  tailnet HTTPS URL `https://<pc>.<tailnet>.ts.net/budgeter/` returns the
  dashboard (read-only GET); phone page checked visually (mobile-width
  screenshot via headless browser or curl HTML inspection); desktop app
  reopened from shortcut shows live data; server process running from startup
  path.

## My calls (flag if you disagree)

- Tailscale Serve is mounted at `/budgeter` with `--set-path` so the existing
  root handler on this PC is untouched; URL is `https://<pc>.<tailnet>.ts.net/budgeter/`.
- Dedicated `budgeter-server.exe` started from a Startup-folder shortcut;
  install.ps1 starts it and configures Tailscale Serve idempotently.
- Server renders plain HTML forms (PRG) with the app's existing translations
  plus three new keys; no JS framework and no offline cache.
- `record_purchase_available` from `budget.rs` decides whether the phone
  offers "Record purchase" after a check, matching the desktop.
- The phone edits the open month only; history/settings/early start remain
  desktop features for now.
- The desktop merges unrelated phone edits into its next save (three-way
  merge against the last synced copy) instead of overwriting them; only the
  exact same row changed differently on both sides is last-writer-wins
  (desktop wins).
- Atomic saves use unique temp file names, and a cross-process OS file lock
  (`budget.json.lock`) serializes server requests and desktop saves.
- POSTs reject cross-origin browser requests (Origin / Sec-Fetch-Site check)
  so a random web page on the PC cannot drive the loopback server, while
  curl/tests without those headers still work.
- Tailscale strips the `/budgeter` prefix before forwarding, so the server
  treats `/` and `/budgeter/` as the same routes; generated links use
  `/budgeter/...`.
