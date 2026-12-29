# Budgeter

A small, fast, local-first Windows desktop app for one person who wants a straight answer to two questions:

1. **At the start of the month:** after my salary, state help and recurring bills, how much can I freely spend?
2. **Before buying something:** can I pay for this — and what would I have left?

Built in Rust with [`eframe`/`egui`](https://github.com/emilk/egui), with a hand-built warm interface (Instrument Serif + Barlow), its own app icon (a cream **B** and a gold coin on a forest-green tile) and no browser engine, no account and no network access.

## Quick start

Run the release build:

```powershell
dist\Budgeter.exe
```

`dist\Budgeter.exe` is a copy of `target\release\budgeter.exe`; either works. The app opens on the current calendar month. The release build shows no console window.

### Install on this PC (easiest day-to-day)

From the repository folder (this needs the Rust toolchain described under [Development](#development)):

```powershell
.\install.ps1
```

(If PowerShell blocks scripts: `powershell -ExecutionPolicy Bypass -File .\install.ps1`.)

It builds the latest release and installs it for your user only — no admin rights and no PATH changes:

- the app at `%LOCALAPPDATA%\Programs\Budgeter\Budgeter.exe`
- a **Budgeter** shortcut on the Desktop and in the Start Menu (app icon included)
- the `budgeter` command in `%USERPROFILE%\.cargo\bin` (rustup adds this folder to your PATH by default; the script warns if it is missing)
- the phone companion server at `%LOCALAPPDATA%\Programs\Budgeter\budgeter-server.exe`, started from a Startup shortcut and published on your tailnet at `/budgeter` (see [Phone companion](#phone-companion-tailscale))

Then double-click the Desktop icon, search “Budgeter” in the Start Menu, or press Win+R and type `budgeter`. Re-run `install.ps1` after code changes to refresh the installed copies, command, shortcuts and server. Your budget data stays in `%APPDATA%\Budgeter\data\budget.json`.

To remove the app later, close Budgeter, delete the `Budgeter.exe` and `budgeter-server.exe` copies under `%LOCALAPPDATA%\Programs\Budgeter`, the `%USERPROFILE%\.cargo\bin\budgeter.exe` command, the two Budgeter shortcuts and the `Budgeter Server` shortcut in your Startup folder. To stop publishing the phone page, remove the `/budgeter` handler from Tailscale Serve (`tailscale serve status` shows it). Your budget data is separate and stays where it is.

### Download

Grab the standalone `Budgeter.exe` from the [latest release](https://github.com/ChandsiFR/Budgeter/releases/latest). It is unsigned, so Windows SmartScreen may ask first: choose **More info -> Run anyway**.

### Phone companion (Tailscale)

Budgeter can appear on your phone while your PC is on and connected to Tailscale. The phone page is only a window onto your PC: it reads and writes the same `%APPDATA%\Budgeter\data\budget.json` as the desktop app, so there is no second copy of your budget.

**One-time setup:** run `.\install.ps1` (it needs Rust, Tailscale on the PC, and the Tailscale app installed and connected on your phone). The installer adds the server, starts it from a Startup shortcut, and publishes it privately on your tailnet at:

```
https://<your-pc>.<your-tailnet>.ts.net/budgeter/
```

The installer prints that address; `tailscale serve status` also shows it. Only devices on your own tailnet can open it — nothing is exposed to the public internet. Open it on your phone with Tailscale connected, and use your browser's **Add to Home Screen** to get an app icon.

**What you can do on the phone:**
- see this month at a glance (free to spend, caption, split bar, guide pills, totals);
- **Can I pay this?** check a price, then record the purchase; remove a recorded purchase;
- mark bills paid or unpaid, add, edit and delete bills;
- edit income labels and amounts, add or remove income lines.

Settings, browsing past months and **Start next month** stay on the desktop for now.

**How the data stays in sync:** the phone page never stores your budget. Every phone action loads the latest `budget.json`, saves atomically and the desktop app reloads the file within about a second. Desktop saves hold a lock and three-way merge unrelated phone edits first, so a phone purchase made while a desktop dialog is open is kept. Only editing the exact same row at the exact same moment on both sides falls back to the desktop value (last writer wins).

**Troubleshooting:** the server listens only on `127.0.0.1:3917`; `http://127.0.0.1:3917/budgeter/` works locally on the PC, and `http://127.0.0.1:3917/healthz` answers `ok`. Server start-up and error notes go to `%LOCALAPPDATA%\Budgeter\server.log`. If the phone page does not load, check that the PC is awake, Tailscale is connected on both devices, and `tailscale serve status` lists `/budgeter -> http://127.0.0.1:3917`.

## Your data

- Saved automatically after every change to `%APPDATA%\Budgeter\data\budget.json` (for example `C:\Users\<you>\AppData\Roaming\Budgeter\data\budget.json`).
- `budget.json.bak` holds the previous good save. Saves are atomic (write temp file, flush, rename).
- If the main file is missing or damaged and a valid backup exists, Budgeter restores the backup and tells you. If neither copy can be read, it shows a recovery screen with the file path and buttons to open the data folder or quit — it never overwrites unreadable files or silently starts empty. Files saved by a newer version are refused untouched.
- No telemetry, no network calls, no auto-update.

## What it does

- **Money in** — editable income lines (`Salary`, `State help`, extras), added and removed in place. Totals update as you type.
- **Bills** — add, edit and delete monthly bills, mark them paid when they happen, and mark whether each bill repeats every month or exists only in this month. A due day is optional (1–31, clamped to the month's length, e.g. day 31 in February shows the 28th/29th).
- **Savings rate** — a percentage of income set aside each month (editable with − / + or by typing). Default 20%.
- **Your split** — a live visual split of income into bills, savings, recorded purchases and free money, with each bill's share of income.
- **Guide targets** — bills target (default at or under 50% of income) and savings target (default 20%), editable in Settings. Changing them applies to the open month and future months; past months keep their own copy. This is a deliberately simple starting point, not a strict 50/30/20 calculator.
- **Can I pay this?** — type an amount and get a live Yes/No verdict with what remains or how much you are short. No button to press. “Record purchase” keeps the free number honest after you buy; recorded purchases can be removed again.
- **Months** — only the latest calendar month is open and editable. When a new month starts, Budgeter creates it from your income lines as they stand, your repeating bills (reset to unpaid), your savings rate and your targets. One-off bills and recorded purchases stay behind. Earlier months are read-only snapshots with their own closed-month notice and a link back to the current month. On payday you can also start the next month early with **Start next month** in the top bar: it asks for confirmation (Cancel is the default), then closes the current month immediately as read-only and opens the next calendar month with the same carry-over rules. The button only appears while the open month is the real calendar month, so you can never move more than one month ahead. If you don't start it early, the date-based rollover on the 1st still happens as usual.
- **Appearance** — **Light**, **Dark** or **Auto** (follows the Windows theme), remembered between launches. The dark theme is its own warm palette — deep green-charcoal paper, cream text, brighter sage buttons, clay bills and honey-gold free money — not inverted colours.
- **Languages** — English, Français, Español, Deutsch, 简体中文, 日本語, 한국어, العربية, हिन्दी, Bahasa Indonesia, Русский and Português. Changing the language in Settings translates the app's text, month names and errors, and switches the **Quick add** income chips and the **Common bills** chips in the bill dialog to natural budget labels for that language (e.g. Salaire / Aides sociales / Loyer / Électricité). Your already-typed names like `Salary` or `CAF` are never changed automatically — suggestions only fill in a label when you click them.
- **Settings** — appearance, language, currency symbol (1–3 characters, default `€`) and guide targets, plus the path to your data file.

Dates are always shown as **DD/MM/YYYY** (e.g. `05/12/2026`). Amounts use French-style formatting (`1 850,50 €`). The interface follows the language chosen in Settings (English by default).

## How the maths works

```
income          = sum of income lines
bills           = sum of all bills for the month (paid or not)
savings         = round_half_up(income × savings rate % / 100)
free before     = income − bills − savings
free remaining  = free before − recorded purchases
```

- Marking a bill paid only tracks what is still to go out; it never changes free-to-spend.
- “Can I pay this?” checks the amount against **free remaining** and never touches savings:
  - amount ≤ free remaining → Yes, with what is left afterwards;
  - amount > free remaining → No, with the shortfall (and whether the month was already over before this purchase).
- Guide status compares whole-percent shares with your targets: bills are “within target” when their rounded share is at or under the bills target; savings are “on target” when their rounded share is at or above the savings target. Otherwise you get a gentle “N pts over/below target” pill.
- Money is stored as integer cents everywhere; totals use integer maths; no floating point is involved in money.

## Not included (yet)

- The “paste a shop link and calculate fees” feature. It is parked for later: it depends on shops exposing price and payment terms in a form that can be read reliably, so when revisited it will likely confirm the price and let you enter/confirm the fee plan.
- Bank connections, statement imports, multi-user/cloud sync, mobile, macOS/Linux packaging, non-monthly bill intervals, planning more than one month ahead, auto-translating free text you type (only the built-in suggestions are translated). The rare file-recovery screen stays in English so technical file errors are never mistranslated.

## Development

Requirements: Rust stable (MSVC toolchain; developed with 1.99.1, crate requires 1.95+), Windows 10/11 x64.

```powershell
cargo test                               # unit tests + headless UI-flow tests
cargo run                                # debug run
cargo run --release                      # release run
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo build --release                    # target\release\budgeter.exe
powershell -ExecutionPolicy Bypass -File tests\install_smoke.ps1   # runs install.ps1 end to end (installs, checks shortcuts/command, uses temp data)
```

Tests cover money/percent/date parsing and formatting, model validation and invariants, language and theme defaults/backward compatibility, translation completeness and placeholder safety across all 12 languages, light/dark/auto resolution and runtime theme switching, budget maths and rounding, month rollover (automatic and the manual early start next month, including its guards and carry-over) and due-date clamping, atomic storage with backup/refusal/recovery cases (including unique temp files, the cross-process lock and stamps), three-way merge of concurrent desktop/phone edits, split-bar widths, bill-due parsing, the check-card verdict/copy rules, the phone companion routes/actions/escaping/CSRF guard and HTTP loop, desktop live-reload and merge-before-save, and headless egui flows (add bill via keyboard, due-day error handling, paid toggle, edit/Esc, delete confirmation defaulting to Cancel, recording purchases from Yes and No, closed-month read-only navigation).

### Dev tools

- `cargo run --example gallery` — the visual style guide (palette, fonts, widgets, modals).
- `cargo run --example seed_demo -- <output-path>` — writes the standard demo month to a temp file. Add `--with-history` for a closed previous month plus the current month.
- `BUDGETER_DATA=<path>` overrides where the app reads/writes for development and QA. Use a temp path (for example under `%LOCALAPPDATA%\Temp\opencode\...`); never point QA at the real `%APPDATA%\Budgeter\data\budget.json`.
- `cargo run --bin budgeter-server -- --port 39170` — run the phone companion server against `BUDGETER_DATA` (and `BUDGETER_PORT`, `BUDGETER_SERVER_LOG` if set) on a test port; open `http://127.0.0.1:39170/budgeter/`.

Example:

```powershell
cargo run --example seed_demo -- "$env:LOCALAPPDATA\Temp\opencode\budgeter-demo\budget.json" --with-history
$env:BUDGETER_DATA = "$env:LOCALAPPDATA\Temp\opencode\budgeter-demo\budget.json"
cargo run --release
```

### Project layout

- `src/model.rs`, `budget.rs`, `lifecycle.rs`, `format.rs`, `storage.rs`, `sync.rs` — pure domain, formatting, persistence and three-way merge (no UI).
- `src/theme.rs`, `icons.rs`, `widgets.rs` — light/dark palettes, theme resolution, custom look and hand-built controls.
- `src/i18n.rs`, `src/i18n_data.rs` — languages, translation lookup/templates and the 12-language budget-label suggestions.
- `src/app.rs`, `src/views/*` — shell, dashboard, settings, bill dialogs and purchase check.
- `src/web/*`, `src/bin/budgeter_server.rs` — phone companion handler, HTML/CSS/JS, tiny_http server loop and binary (`budgeter-server`).
- `assets/icon.ico`, `assets/icon.png`, `build.rs` — the app icon: multi-size `.ico` embedded in the Windows executable (plus version metadata) and the 256×256 `.png` used for the window and taskbar icon.
- `examples/` — style gallery and demo seeder.
- `install.ps1`, `tests/install_smoke.ps1` — one-command local install (Desktop/Start Menu shortcuts and the `budgeter` command) and its PowerShell smoke check.
- `tests/ui_flow.rs` — headless egui UI-flow smoke tests.
- `docs/superpowers/specs/` and `docs/superpowers/plans/` — approved design and implementation plan.

## Fonts and licences

Bundled in `assets/fonts/` under the SIL Open Font License 1.1, fetched from the Google Fonts repository:

- **Instrument Serif** Regular (`OFL-InstrumentSerif.txt`)
- **Barlow** Regular, Medium, SemiBold, Bold (`OFL-Barlow.txt`)

The fonts are embedded in the executable via `include_bytes!`; no font download happens at runtime.
