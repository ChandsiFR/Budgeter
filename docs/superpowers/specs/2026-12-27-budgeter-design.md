# Budgeter — Design

**Date:** 27/12/2026
**Status:** Draft for approval
**Working name:** Budgeter

## 1. Intent and why

Budgeter is a small, fast, local-first Windows desktop app for one person who is new to budgeting. It answers two questions:

1. **At the start of the month:** after my salary, state help and recurring bills, how much can I freely spend, and how does that split compare with a sensible target?
2. **During the month, before buying something:** can I pay for this — a coffee, a dishwasher — and what would I have left?

The person using it does not want accounting software, bank connections or a course in budgeting. They want a clear number and a straight yes or no, with the maths visible enough to trust it. They care that the app is quick, private, and **not ugly**: calm, intentional and pleasant to open.

The user's original words that shape the product:

- "recurring payement selection, when the payement happens, input for my salary (and state help) for the month, so i can calculate what i can pay freely during the month"
- "input something akin to 'can i pay this ?' and the app calculate and tell me if i can or not"
- "i could put a link, and it calculate the fees with that link, but that would be a feature to add later"
- Percentages as a guide, not a rigid plan (option A chosen after research).
- Dates in French format, **DD/MM/YYYY**.
- "it would be nice if it wasn't fucking ugly boy."

## 2. What the research says, and how it shapes the app

Sources checked: Bank of America's "Your guide to creating a budget plan", Wikipedia's "Personal budget" overview, and CNBC's piece on the 80/20 rule.

- **50/30/20:** 50% of take-home income for needs (rent, utilities, groceries), 30% for wants, 20% for savings. Guidance is explicit that the percentages should be bent to fit real life: high rent pushes needs above 50%, a big savings goal pushes savings above 20%.
- **80/20 (pay yourself first):** set aside 20% first, then live on the other 80% without tracking every expense.
- **Envelope / zero-based:** assign actual amounts to categories until every euro has a job.

**Conclusion:** percentages are a guide; real euro amounts are the source of truth. Budgeter shows the live split and compares it with a target the user controls, but the "Can I pay this?" verdict only ever uses real amounts: income − bills − savings − recorded purchases.

The default guide is deliberately simpler than 50/30/20: **bills at or under 50% of income, savings target 20%, free to spend = the rest**. Groceries, transport and fun all live in "free to spend", so the app does not claim to reproduce 50/30/20 exactly. Both targets are editable, and the help copy calls them a starting point, not a rule.

## 3. Goals, non-goals, anti-goals

### Goals (v1)

- Enter monthly income (salary, state help, any extra lines) and see the whole month's plan on one dashboard.
- Maintain monthly bills: add, edit, delete, optionally repeating; mark a bill paid when it happens; record the payment date.
- Set a savings rate as a percentage; default 20%, editable per month. See the savings amount in euros.
- Show the percentage split (bills, savings, recorded purchases, free remaining), each bill's share of income, and a gentle guide against the bills/savings targets.
- "Can I pay this?" check with a clear Yes/No, what would remain, or how much short it is. Record the purchase so the remaining number stays honest.
- Single native `.exe`, quick start, immediate updates while typing, no network, no account.
- Data saved automatically on the PC. Clean, intentional visual design; no default-looking widgets, no spreadsheet feel.

### Non-goals (v1)

- Bank syncing, importing statements, receipt scanning, investment/tax/credit advice.
- Tracking every daily transaction. Recording purchases is optional; the app never forces a full expense log.
- Multi-user, cloud sync, mobile, macOS/Linux packaging (code may stay portable, but Windows is the target).
- Weekly, yearly or custom-interval bills; only monthly and one-off bills in v1.
- Planning future months ahead of time; only the current calendar month is open, earlier months are history.
- The link fee-checker. Parked for later (see section 12).
- Languages other than English UI; installer/auto-update.

### Anti-goals

- **Never ugly.** No raw egui defaults, no walls of grey, no cramped rows, no cryptic labels.
- **Never a spreadsheet.** One screen, clear sections, plain-language copy.
- **Never a scold.** Over-budget states are warm and factual, not red alarm screens.
- **Never magic.** Every verdict can be traced: income, bills, savings, purchases, remaining.
- **Never pretend savings are spendable.** The yes/no check leaves the savings amount untouched.
- **Never lose data.** Atomic writes, a backup of the previous good file, and no silent reset on a corrupt file.

## 4. Constraints and build approach

### Technical choices (my calls, per the user's "free range")

- **Language/UI:** Rust (stable, MSVC toolchain, currently 1.99.1) with **eframe/egui 0.38** (`eframe = "0.38.1"`). Pure Rust, one native window, no webview, no JS, no server.
- **Platform:** Windows 10/11 x64; `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` so release builds open no console.
- **Dependencies kept small:** `eframe` (includes `egui`), `serde` (derive), `serde_json`, `chrono` (clock + serde), `directories` (data dir). Dev-only: `tempfile`. No async runtime, no HTTP client, no database.
- **Money:** integer cents (`i64`) everywhere in the domain. Percentages, totals and savings round with half-up in integer maths using `i128` intermediates. Floats are never used for money.
- **Fonts:** bundle OFL fonts in the binary via `include_bytes!`: **Instrument Serif Regular** (display headings and the hero number) and **Barlow Regular / Medium / SemiBold / Bold** (UI). License files are copied next to them. Sources are the Google Fonts repository (`ofl/instrumentserif`, `ofl/barlow`). No runtime font download.
- **Persistence:** a single JSON file at `%APPDATA%\Budgeter\data\budget.json`; no database. See section 9.
- **Tests:** pure domain/format/storage tests with `cargo test`; release build; manual visual pass with a real window.

### Approaches considered

1. **egui + eframe — chosen.** Pure Rust, native window, instant startup, live redraws suit a dashboard with numbers updating as you type. Trade-off: a plain default look, so this design invests in a custom theme, bundled fonts and purpose-built widgets.
2. **iced.** Also pure Rust and native, more structured Elm-style architecture, nicer defaults. Rejected: more ceremony and heavier machinery than this single-screen tool needs.
3. **Tauri 2.** Web front end in the system WebView; easiest route to a website look. Rejected: adds Node, a JS codebase and a webview; not pure Rust, more moving parts, slower start.
4. **Win32/WinUI via `windows-rs`.** Most native, but many times the code for ordinary forms and Windows-only. Rejected on effort for no visible gain.

## 5. Product rules

### 5.1 One open month; the rest is history

- `BudgetData.months` holds snapshots in ascending order. **The latest month is the open, editable month. Every earlier month is closed and read-only.** This is an invariant, not a separate flag.
- On first launch, the current calendar month is created with:
  - income lines `Salary` and `State help`, both `0,00 €`;
  - savings rate 20%; guide targets: bills max 50%, savings 20%;
  - no bills, no purchases.
- On launch and on a periodic check (about once a minute while running), the app compares the local calendar month with the latest stored month:
  - **same month:** nothing to do;
  - **later month:** the old latest month becomes history, and a new open month is created for the current calendar month;
  - **earlier month (clock moved back):** do nothing; never delete or duplicate months; the latest stored month stays open.
- Creating a new month copies from the previous open month:
  - income lines: the open month's lines as they stand, with the same labels and amounts (additions, edits and removals carry forward; see 5.3);
  - every bill with `repeats = true`, reset to unpaid and `paid_on = None`;
  - the savings rate and both guide targets.
  It does **not** copy one-off bills or recorded purchases. IDs for copied rows are freshly allocated so each month owns its rows.
  If several calendar months were skipped, only the new current month is created; no synthetic months are invented. A dismissible banner announces the new month.
- "Recurring bills" are not a separate list. A bill is recurring exactly when `repeats = true` in the open month. Editing, unchecking "Repeats every month" or deleting it there changes what future months receive; closed months keep their snapshot forever.
- Closed months show the same dashboard read-only: no add/edit/delete controls, no check card. A note says the month is closed and offers a link back to the current month. Header chevrons move between recorded months; the right chevron is disabled on the open month.

### 5.2 Bills and marking paid

- Each bill: `name` (1–40 characters, trimmed), `amount_cents` (> 0), optional `due_day` (1–31), `repeats` (bool), `paid` (bool), `paid_on` (optional date).
- **Paid state is workflow only.** Free-to-spend always subtracts *all* bills for the month, paid or not. Marking rent paid does not make money free again: the cash left in the account falls while the remaining bills fall by the same amount. The Bills card says this in one helper line so nobody has to guess.
- Clicking the check circle on an unpaid bill sets `paid = true` and `paid_on = today` (local date). Clicking a paid bill sets both back. Paid rows keep full legibility (muted surface, filled primary check), not strikethrough.
- Due display uses the bill's month and clamps the day to the month length: `due_day = 31` in February 2026 shows `28/02/2026`. A paid bill with a due day shows `Paid 05/12/2026`; an unpaid bill with a due day shows `Due 05/12/2026`. A paid bill without a due day shows `Paid`; an unpaid one shows `No due date`.
- Footer: `Left to pay` (sum of unpaid bills) and `Bills total` (all bills).
- Add/edit bill dialog fields: Name, Amount, Due day (optional; blank allowed; anything other than an integer 1–31 is an inline error), and a "Repeats every month" toggle (default on for new bills). Helper copy:
  - repeating: "Copied into each new month. Changes apply here and become the default for future months."
  - one-off: "Only in this month."
- Saving an edit to a repeating bill changes the open month and therefore what future months copy; closed months do not change. Unchecking "Repeats every month" keeps the bill this month but stops future copies. Checking it on a one-off bill adds it to future months.
- Deleting a bill opens a small confirmation modal. Repeating: "Delete 'Rent'? It will be removed from this month and won't appear in future months. Past months keep their copy." One-off: "Delete 'Dentist' from this month?" Purchases and income lines are removed immediately without confirmation (cheap to re-enter).

### 5.3 Income lines

- A month starts with `Salary` and `State help` rows. Each row has an editable label (1–40 chars, trimmed) and an amount (≥ 0). `+ Add income` appends a row ("Other income", 0) and focuses its label.
- At least one income line always exists; the remove icon is hidden when only one row remains. Any other row, including Salary or State help, can be removed. Adding, editing or removing a line changes the open month and is exactly what the next month copies; closed months keep their snapshot. There is no hidden "bring it back next month" list.
- Total income is the sum of line amounts. A blank amount means 0 and displays as an empty field with placeholder `0,00`; stored cents are 0.

### 5.4 Savings rate and guide targets

- `savings_rate_pct` belongs to each month (whole number 0–100), set inline in the guide or hero area with a compact stepper/field. Savings amount = `round_half_up(income × savings_rate_pct / 100)`.
- Changing the rate changes the savings amount and free-to-spend immediately. Lowering it below the savings target is allowed; the guide then says savings are below target. The verdict uses the rate actually chosen.
- Guide targets live in each month as snapshots: `bills_target_pct` (max bills share of income, default 50) and `savings_target_pct` (default 20). Settings edits them for the open month and for future months (they become the defaults); closed months keep their snapshot. Currency symbol is global.
- Guide status when income > 0, compared on the whole-percent shares the user sees:
  - Bills: `actual = round_half_up(bills_total × 100 / income)`. If `actual ≤ bills_target_pct` → `within target`; otherwise `over target` by `actual − bills_target_pct` points.
  - Savings: `actual = round_half_up(savings_cents × 100 / income)`. If `actual ≥ savings_target_pct` → `on target`; otherwise `below target` by `savings_target_pct − actual` points.
  - When income = 0, no guide status is shown.
- Settings validation: each target 0–100; `bills_target_pct + savings_target_pct ≤ 100`. If the sum exceeds 100, show an inline error and disable Save.

### 5.5 Purchases and "Can I pay this?"

- "Can I pay this?" checks a hypothetical amount against **free remaining** = income − bills total − savings amount − recorded purchases total. It never touches savings.
- Inputs: optional label ("What is it?", placeholder `Dishwasher`, max 40 chars) and Amount (money input). The verdict updates live on every valid keystroke; there is no Check button.
- Verdict rules, in order:
  1. amount empty or 0 → neutral prompt: "Type an amount to check it against what's left this month."
  2. amount invalid → inline field error; neutral prompt remains.
  3. income total = 0 → info state: "Add this month's income first, then I can tell you."
  4. amount ≤ free remaining → **Yes** (soft green panel): "Yes, you can pay this." + "After 520,00 €, you'd still have 257,00 € free this month."
  5. amount > free remaining and free remaining ≥ 0 → **No** (soft clay panel): "Not this month." + "You're 120,00 € short. 400,00 € is free and this costs 520,00 €."
  6. free remaining < 0 → **No** (soft clay panel): "Not right now." + "You're already 100,00 € over after bills and savings. This would put you 620,00 € short." (shortfall = amount − free remaining).
- **Record purchase** button: shown only when the amount is valid and > 0 **and** the verdict is Yes or No — never in the `NeedsIncome` info state or the neutral/invalid states. It works on both Yes and No (the user may buy anyway). Clicking it appends `Purchase { label: trimmed label or "Purchase", amount_cents, added_on: today }` to the open month and clears the check form. Free remaining drops by the amount; if that makes it negative, the hero and verdict reflect it. Recorded purchases are listed in a "Recorded purchases" card (label, `added_on` as DD/MM/YYYY, amount, remove icon; remove is immediate). Purchases do not change bills or savings.
- The check form is UI state and is not persisted. Recording a purchase is persisted.

### 5.6 Money input and display

- Display: French-style grouping and decimal comma, symbol after a narrow no-break space: `1 850,50 €` (thousands separator U+202F, minus sign U+2212, e.g. `−100,00 €`). A zero amount inside a plain display (hero, totals, lists) shows `0,00 €`. Inside editable amount fields, zero displays as an empty field with placeholder `0,00`, so typing is easy.
- Currency symbol comes from Settings (default `€`, 1–3 characters, trimmed, non-empty). Number format does not change with the symbol.
- Input parsing accepts: `1850`, `1850,5`, `1850.50`, `1 850,50`, `1.850,50`, `1,850.50`, `1.850.000`. Testable rule:
  1. Trim, then remove spaces (U+0020, U+00A0, U+202F) and apostrophes (U+0027, U+2019). The remainder must be non-empty and contain only digits, `.` and `,`, with at least one digit. Empty input is an `Empty` error from the parser; inline income fields map empty/whitespace to 0 before parsing, while bills, purchases and the check field require a parsed amount > 0.
  2. If both `.` and `,` occur, the rightmost one is the decimal separator and the other is grouping. The integer part may be ungrouped or grouped (first group 1–3 digits, then groups of exactly 3); there must be 1–2 digits after the decimal separator.
  3. If only one kind of separator occurs: once means it is the decimal separator (1–2 digits after it; no grouping validation on the integer part); two or more times means they are all grouping separators (valid groups, no decimals).
  4. Reject negative signs, letters, currency symbols, other punctuation, more than two decimal digits, malformed grouping, and values above `999 999 999,99`. Examples: `1,850` and `1.850` are rejected (three digits after a lone separator); `1.850.000` is 1 850 000,00.
- Editable money fields use a draft string. While focused, the user's text stays; every keystroke is parsed and, if valid, immediately updates the domain value (and totals). Invalid drafts show an inline error and do not change the stored value. On blur, valid drafts are canonicalised to `1 850,00` (no symbol, symbol drawn as a trailing adornment); invalid drafts revert to the last valid value and the error clears. Switching months/forms discards drafts.
- Percent fields accept whole numbers only, 0–100, and show an inline error otherwise.
- Dates are stored as ISO dates (`YYYY-MM-DD`) and always displayed **DD/MM/YYYY** (e.g., `05/12/2026`) in chips, purchase rows and anywhere else a date appears. Month headings read `December 2026` (English UI). There is no US-style `MM/DD/YYYY` anywhere.

### 5.7 Validation and limits

- Each amount is capped at `99_999_999_999` cents (999 999 999,99). Totals and intermediate products use `i128` and are checked before display/serialization; the UI prevents inputs that could overflow.
- Labels/names: trimmed, 1–40 characters; blank is rejected in modal forms (inline error) and on blur in inline rows (revert to previous non-empty value).
- Domain constructors/mutators return typed errors; UI maps errors to field messages. No `unwrap`/`expect` on user data or file I/O in normal paths.
- JSON load validates invariants (version, ascending unique month keys, non-negative amounts, percent ranges, target sum ≤ 100, non-empty at least one month, `paid_on` present iff paid). Violations count as corrupt data.

## 6. Data model

Rust shapes (names indicative; the plan may refine without changing behaviour):

```rust
type Cents = i64;

struct BudgetData {
    version: u32,              // 1
    settings: Settings,
    next_id: u64,
    months: Vec<Month>,        // ascending by key, never empty after first run
}

struct Settings {
    currency_symbol: String,   // default "€"
    default_bills_target_pct: u8,    // 50
    default_savings_target_pct: u8,  // 20
    default_savings_rate_pct: u8,    // 20 (first month only)
}

struct Month {
    key: String,               // "YYYY-MM"
    income: Vec<IncomeLine>,
    bills: Vec<Bill>,
    purchases: Vec<Purchase>,
    savings_rate_pct: u8,
    bills_target_pct: u8,
    savings_target_pct: u8,
}

struct IncomeLine { id: u64, label: String, amount_cents: Cents }
struct Bill {
    id: u64, name: String, amount_cents: Cents, due_day: Option<u8>,
    repeats: bool, paid: bool, paid_on: Option<NaiveDate>,
}
struct Purchase { id: u64, label: String, amount_cents: Cents, added_on: NaiveDate }
```

- File format is pretty-printed JSON with `version: 1`, stored under `%APPDATA%\Budgeter\data\budget.json`. Dates serialize as `YYYY-MM-DD`; month keys as `YYYY-MM`.
- The file is human-readable and backed up. Unknown newer `version` is refused with a clear message, not overwritten.
- IDs are opaque `u64` from `next_id`; they are never reused after a rollover copy.

## 7. Calculations (pure domain layer)

All functions are free of egui and of the system clock; `today`/month keys are passed in. Summary type exposes amounts already needed by the UI:

```rust
struct MonthSummary {
    income_total: Cents,
    bills_total: Cents,
    paid_bills_total: Cents,
    unpaid_bills_total: Cents,
    savings_cents: Cents,
    purchases_total: Cents,
    free_before_purchases: Cents,  // income - bills - savings
    free_remaining: Cents,         // free_before_purchases - purchases
    bill_shares: Vec<Option<u8>>,  // each bill's % of income, None if income = 0
    buckets: Vec<BucketShare>,     // bills, savings, purchases (if > 0), free remaining (if >= 0)
    guide: Option<GuideStatus>,    // None if income = 0
}
```

- `savings_cents = round_half_up(income_total × savings_rate_pct / 100)`; half-up on non-negative values via `(income × pct + 50) / 100` in `i128`.
- Percent shares are rounded half-up to whole percent for display: `(part × 100 + whole / 2) / whole`, `None` when `whole == 0`. Bill percentages use the bill amount.
- Split bar widths use each bucket's amount divided by `max(income_total, bills+savings+purchases)`, so a negative free remainder produces no free segment and an over-budget month fills the bar without drawing outside it. The 4th bucket "purchases" appears in the legend only when purchases > 0. "Free" in the legend is free remaining; if negative, it is omitted from the legend and an "Over by …" indicator is shown instead.
- `GuideStatus { bills: TargetState, savings: TargetState }` with `Within`, `On`, `Over { points: u8 }`, `Below { points: u8 }`. Points compare rounded actual share to the target: `actual_pct = round_half_up(amount × 100 / income)`, then `Over/On` for bills if `actual_pct ≤ target`, `On/Below` for savings if `actual_pct ≥ target`; the difference is at least 1. (Comparing rounded whole percentages matches what the user sees and avoids cent-rounding surprises.)
- `Affordability`:
  ```rust
  enum Affordability {
      NeedsIncome,                              // income_total == 0
      Yes { remaining_after: Cents },           // amount <= free_remaining
      No { free_remaining: Cents, shortfall: Cents }, // otherwise
  }
  ```
  `shortfall = amount - free_remaining`; when `free_remaining < 0`, the UI knows the month was already over before this purchase and uses copy rule 6.
- Invariant: recording a purchase of `a` when `free_remaining = r` changes `free_remaining` to `r - a`; bills, savings and guide are unchanged.
- Worked example used in tests: income 1 850,00 + 140,00 = 1 990,00; bills 650 + 70 + 35 + 15 + 45 = 815,00; savings 20% = 398,00; free before purchases = 777,00; bills share 41% (within 50% target); savings 20% (on target); rent share 33%; check 520,00 → Yes, 257,00 remains.

## 8. Architecture and code layout

Single binary crate named `budgeter`, with domain logic testable without a window:

```
Budgeter/
  Cargo.toml
  README.md
  assets/fonts/            InstrumentSerif-Regular.ttf, Barlow-{Regular,Medium,SemiBold,Bold}.ttf + OFL licenses
  src/
    main.rs                eframe bootstrap, window options, fonts, app icon
    model.rs               BudgetData, Month, Bill, ..., validation, ID allocation, constructors/mutators
    budget.rs              MonthSummary, GuideStatus, Affordability, rounding, percent helpers
    lifecycle.rs           ensure_open_month / rollover, due-date clamping, date helpers
    format.rs              parse_money_cents, format_money, parse_percent, format_date (DD/MM/YYYY)
    storage.rs             data_path, load/backup recovery, atomic save (path injectable for tests)
    theme.rs               palette, font installation, text styles, spacing, Visuals
    widgets.rs             Card, PrimaryButton, SecondaryButton, GhostButton, MoneyField, TextField,
                           CheckCircle, Pill, SplitBar, ModalShell, IconButton, drawn icons
    app.rs                 BudgeterApp: UI state, drafts, update loop, top bar, banners, modal routing
    views/
      mod.rs
      dashboard.rs         hero, guide, income card, bills card, purchases card, check card
      bill_dialog.rs       add/edit bill modal, delete confirmation
      settings_dialog.rs   currency, targets, data path
  tests/                   optional integration tests for storage/rollover using the public modules
  docs/superpowers/specs/2026-12-27-budgeter-design.md
```

- `model.rs`, `budget.rs`, `lifecycle.rs`, `format.rs`, `storage.rs` never import `eframe`/`egui`. UI calls them and maps errors to field messages.
- `BudgeterApp` owns `data: BudgetData`, `selected_month_idx`, UI-only form/draft state, storage path, and error/banner state. `selected_month_idx` defaults to the open (latest) month. Every domain mutation goes through model methods, then `mark_dirty`; the app saves at the end of the frame and on exit. Atomic saves are cheap enough for this data size; if typing causes noticeable disk churn, debounce saves by ~300 ms without delaying `on_exit` saves.
- Window/input/UI state (drafts, open modal, scroll position) is not in `budget.json`. No eframe storage feature is required.
- Clock access is isolated: `app.rs` calls `Local::now()`; tests pass fixed dates/keys to domain functions. `chrono` handles local dates only; no time zones beyond the local date.
- Startup sequence: resolve data path → load or recover → call `ensure_open_month` with today (may roll over and produce a banner) → build app. If storage is unreadable, show a dedicated recovery screen (error text, data path, "Open folder" and "Quit" buttons) and do not write anything. All later save failures show a persistent top banner ("Couldn't save your latest changes: …") and keep the app usable; the next successful save clears it.

## 9. Persistence and data safety

- **Path:** `directories::ProjectDirs::from("", "", "Budgeter").data_dir()` + `budget.json`. On Windows `data_dir()` includes the app's `data` subfolder, so the file lives at `C:\Users\<you>\AppData\Roaming\Budgeter\data\budget.json`. Tests pass a temporary path instead.
- **Save (atomic with backup):**
  1. Serialise to pretty JSON (`serde_json::to_vec_pretty`), validate before writing.
  2. Create the directory if missing. If `budget.json` exists, copy it to `budget.json.bak` (replacing an older backup only after the copy succeeds).
  3. Write to `budget.json.tmp` in the same directory, flush and `sync_all`.
  4. Rename `budget.json.tmp` over `budget.json` (replace existing). Remove stale `.tmp` on failure.
  A crash or power cut leaves either the old complete file or the new complete file, plus a backup.
- **Load decision tree** (`budget.json` is the primary, `budget.json.bak` the backup):
  1. **Primary valid v1** → `Loaded(data)`; a stale `.tmp` is cleaned up. The backup is not consulted.
  2. **Primary is valid JSON with `version` > 1** → `UnsupportedVersion { found, path }`: recovery screen ("This budget was saved by a newer version of Budgeter. Nothing has been changed."), **no writes of any kind**, backup not restored over it.
  3. **Primary missing, or present but corrupt/invalid v1**, and backup is valid v1 → `RecoveredFromBackup(data)`: atomically restore `budget.json` from the backup and show the one-time notice "Your latest save was missing or unreadable, so I restored the previous copy." This applies even when the primary is missing; a backup is never ignored in favour of a fresh start.
  4. **Primary and backup are both absent** → `Fresh`: create default data for the current month and save on launch.
  5. **Anything else** (backup valid JSON with `version` > 1, primary corrupt with no backup, primary missing with a corrupt/invalid backup, primary with non-integer/unsupported version) → `Unreadable { message, path }`: recovery screen, **no writes**, all existing files left exactly as they are.
- **Not silently reset:** an unreadable or newer-version file is never replaced by an empty budget, and a surviving backup is never overwritten by a fresh start. The recovery screen offers "Open data folder" (Windows Explorer via `explorer.exe`, best effort) and "Quit"; the user can move or rename the files there to start over deliberately.
- Saving happens after every mutation at end of frame and in `on_exit`; save errors are surfaced, never swallowed.
- No telemetry, no network calls, no auto-update.

## 10. Visual design

The user's bar is "not ugly". This is the bar: a warm, editorial, calm dashboard someone would be happy to open — not a themed form. Effort goes into typography, spacing, colour and custom-painted controls rather than egui's stock look.

### 10.1 Direction

"Quiet money desk": warm oat paper background, cream cards, near-black green ink, forest-green primary, clay for bills, honey-gold for free money. Large editorial serif for the hero number and modal titles; clean geometric sans for everything else. Soft 16 px corners, hairline borders, generous padding, no heavy drop shadows, no gradients, no emoji. Money is the loudest thing on the page, labels are quiet.

### 10.2 Tokens

| Token | Hex | Use |
|---|---|---|
| canvas | `#F4EFE6` | window background |
| surface | `#FFFCF7` | cards, modal background |
| well | `#F1EADF` | input fills, ghost hover, neutral tracks |
| ink | `#1E2A25` | primary text |
| muted | `#66706A` | secondary text, captions |
| line | `#E4DBCB` | 1 px card/input borders, dividers |
| primary | `#1F5B4A` | primary buttons, paid checks, focus ring, savings |
| primary_hover | `#184638` | primary hover/press |
| primary_soft | `#DCEAE3` | selected/soft green fills, badges |
| hero_bg | `#1E4A3F` | hero card background |
| hero_ink | `#FFF8EC` | text and big number on hero |
| hero_muted | `#BFD5C9` | captions/legend on hero |
| bills (clay) | `#BF6B4B` | bills segment, bill accents |
| free (gold) | `#E0A63B` | free segment/dot |
| hero bar clay / sage / gold | `#D98A6A` / `#A9D3BE` / `#F0C36A` | split bar on the dark hero |
| success bg / ink | `#E2EFE7` / `#1B5E45` | Yes verdict, within-target pills |
| danger bg / ink | `#F8E5DE` / `#A8402B` | No verdict, over-budget / field errors |
| amber bg / ink | `#FBF0D7` / `#84570F` | soft warnings (savings below target, recovery notice) |

- Text contrast meets WCAG AA for body sizes (ink on canvas/surface, hero_ink on hero_bg, success/danger/amber ink on their backgrounds). Clay and gold dots are never the only signal; labels and words carry meaning.
- Never rely on colour alone for paid/over states: text ("Paid", "Over by …", "short") and icons accompany it.

### 10.3 Typography and spacing

- Bundled families: `Instrument Serif` Regular for hero number (60 px), modal titles (28 px) and optionally the wordmark; `Barlow` Regular (14–15 px body, 13 px captions), Medium (labels, buttons), SemiBold (section titles 18 px, totals, emphasis), Bold (rare).
- Section kickers (e.g., "MONEY IN", "BILLS THIS MONTH") are 11–12 px Barlow SemiBold, uppercase, slight letter-spacing, muted. The hero kicker uses hero_muted.
- Spacing grid: 4/8/12/16/24/32. Card padding 24 px; gap between cards 20–24 px; outer margin 32 px; top bar height 72 px. Controls 40 px tall; icon buttons 32–36 px hit area; check circle 24 px with 36 px hit area.
- Cards: `surface`, 16 px corner radius, 1 px `line` border, 24 px inner padding, no or barely-there shadow. Plain section cards do not nest inside each other; rows are separated by 1 px hairlines.
- Modal: backdrop `rgba(20, 28, 24, 0.45)`, card 460–500 px wide (bill/settings), 20 px radius, 28 px padding, title in Instrument Serif, buttons right-aligned at the bottom.
- Layout default window **1180 × 820**, minimum **980 × 700**, resizable and centred. Top bar fixed; content scrolls vertically. Two columns: left ~55% (income, bills, purchases), right ~45% (hero + guide, check card). Columns align at the top; 24 px gutter. At minimum width the rows inside cards truncate gracefully; no horizontal scrolling.
- Light theme only in v1. Respect egui pixels-per-point and Windows display scaling; test at 100% and 125%.

### 10.4 Layout sketch (open month)

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│  ● Budgeter                 ‹   December 2026   ›                    ⚙ Settings  │
├───────────────────────────────────────────────────┬──────────────────────────────┤
│  MONEY IN                               + Add line│  ┌────────────────────────┐  │
│  ┌─────────────────────────────────────────────┐  │  │ FREE TO SPEND THIS MONTH│ │
│  │ Salary        [       1 850,00 € ]      ×   │  │  │                        │  │
│  │ State help    [         140,00 € ]      ×   │  │  │  777,00 €   (serif 60) │  │
│  │ ─────────────────────────────────────────── │  │  │  after 815,00 € bills  │  │
│  │ Total in                          1 990,00 €│  │  │  and 398,00 € set aside│  │
│  └─────────────────────────────────────────────┘  │  │ ██████ bills ▓▓ saved  │  │
│                                                   │  │ ▒▒▒▒▒▒ free             │  │
│  BILLS THIS MONTH                     + Add bill  │  │ Bills 41% · Saved 20%  │  │
│  ┌─────────────────────────────────────────────┐  │  │ Free 39%               │  │
│  │ ○  Rent              Due 01/12/2026  650,00 €│  │  │ [within 50%] [on 20%]  │  │
│  │    33% of income                            │  │  └────────────────────────┘  │
│  │ ●  Electricity       Paid 05/12/2026  70,00 €│  │                              │
│  │    4% of income                             │  │  CAN I PAY THIS?             │
│  │ ○  Internet          Due 12/12/2026   35,00 €│  │  ┌────────────────────────┐  │
│  │    ...                                      │  │  │ What is it? (optional) │  │
│  │ ─────────────────────────────────────────── │  │  │ [ Dishwasher         ] │  │
│  │ Left to pay                        745,00 € │  │  │ Amount                 │  │
│  │ Bills total                        815,00 € │  │  │ [ 520,00          € ]  │  │
│  │ Marking a bill paid only tracks what's left │  │  │ ┌────────────────────┐ │  │
│  │ to go out; it doesn't change free-to-spend. │  │  │ │ Yes, you can pay   │ │  │
│  └─────────────────────────────────────────────┘  │  │ │ this.              │ │  │
│                                                   │  │ │ After 520,00 €,    │ │  │
│  RECORDED PURCHASES                               │  │ │ 257,00 € stays free│ │  │
│  ┌─────────────────────────────────────────────┐  │  │ └────────────────────┘ │  │
│  │ (empty: "Nothing recorded yet. When you buy │  │  │ [ Record purchase ]    │  │
│  │  something, record it here to keep the      │  │  └────────────────────────┘  │
│  │  free number honest.")                      │  │                              │
│  └─────────────────────────────────────────────┘  │                              │
└───────────────────────────────────────────────────┴──────────────────────────────┘
```

The sketch is schematic; the builder should make the real thing breathe: consistent baselines, right-aligned amounts, aligned columns (name + meta on the left; amount and actions on the right), and no ragged text.

### 10.5 Top bar

- Left: drawn mark (16–20 px coin/leaf in primary) + wordmark "Budgeter" in Instrument Serif 26 px.
- Centre: circular ghost icon button `‹`, month label in Instrument Serif 30 px (`December 2026`), circular ghost icon button `›`. Disabled chevrons fade to 35% and show a not-allowed cursor/tooltip. A small "Closed" pill sits after the month label when viewing history.
- Right: ghost "Settings" button with a drawn gear icon, 14 px Medium.
- Top bar sits on the canvas, with a 1 px hairline bottom border or simply spacing; content begins 24 px below.

### 10.6 Hero card and guide

- Deep forest card, 20 px corner radius, 28 px padding, full width of the right column.
- Content order: kicker "FREE TO SPEND THIS MONTH" (hero_muted, caps); the number in Instrument Serif 60 px hero_ink (`777,00 €`, or negative with a proper minus and light-clay `#F4B39E` when free < 0); caption in hero_muted 14 px:
  - income > 0: "after 815,00 € in bills and 398,00 € set aside" + (if purchases > 0) ", and 120,00 € in recorded purchases". If over: append a pill/inline "Over by 100,00 €" in light clay.
  - income = 0: "Enter your income below to see what's free to spend."
- Split bar: 10 px tall, fully rounded track in translucent cream (15% opacity), segments with 2 px gaps, rounded ends. Segment order: Bills (hero clay), Savings (hero sage), Purchases (hero gold at 75% or cream at 60%), Free (hero gold). With purchases = 0: three segments. Only non-zero segments are drawn. If income = 0 and outflows = 0, just the empty track. A tiny 150 ms eased width animation on change is a nice-to-have, not required.
- Legend under the bar as inline dot + label pairs in hero_muted 13 px Medium: "Bills 41%", "Savings 20%", (if > 0) "Purchases 5%", (if ≥ 0) "Free 34%". If free < 0, show "Over by 100,00 €" in light clay instead of a Free percentage.
- Guide row under the legend (hidden when income = 0): two translucent pills, e.g. `● Bills within 50% target`, `● Savings on 20% target`, or `● Bills 6 pts over 50% target`, `● Savings 5 pts below 20% target`. Pills use cream 10% fill, hero_ink text, 12 px Medium text, 8 px radius; the dot is sage when good and gold/clay when off target. Include a small `?` hover tooltip: "A starting point, not a rule: keep bills at or under 50% of income and save 20%. Free-to-spend covers food, transport, fun and other purchases. Change the targets in Settings."
- Savings rate control: place it in the guide area as a compact inline control, visible only for the open month. To keep the dark card calm, a third row appears only when the user clicks an "Adjust" ghost link, or a small line below the guide row: "Set aside [ 20 % ] of income" with a compact well-styled field/stepper on the dark card. This is the one place the rate is edited. It must be clearly interactive and keyboard accessible. For closed months, show read-only "Set aside 20% of income".
- The hero shows free remaining (after purchases). Do not show a second large number that competes with it; totals live in small rows.

### 10.7 Check card ("Can I pay this?")

- White card, 16 px radius, title `CAN I PAY THIS?` + a one-line subtitle "Test a purchase against what's left this month." in muted 13 px.
- Fields stacked with small Medium labels above: "What is it? (optional)" (text input, placeholder `Dishwasher`) and "Amount" (money field, placeholder `0,00`, currency adornment). Inputs use well fill, 10 px radius, 1 px transparent border that becomes `line` on hover and primary 2 px focus ring when focused.
- Verdict panel (full card width, 14–16 px radius, 18 px padding) appears below the fields:
  - Yes: success bg, success ink; headline "Yes, you can pay this." in Barlow SemiBold 17 px; second line with remaining after purchase.
  - No: danger bg, danger ink; headline "Not this month." or "Not right now."; explanation with shortfall and free amount.
  - Info/neutral: well fill, muted/ink; guidance copy.
- "Record purchase" primary button (forest, cream label) is right-aligned or full-width at the bottom of the card only when the amount is valid and > 0 and income > 0 (Yes/No states); style it secondary (soft surface/primary text) when the verdict is No. In the `NeedsIncome`, neutral and invalid states, hide it (do not show a dead grey button).
- For closed months the whole check card is absent; the right column ends with the hero/guide card and a small read-only note.

### 10.8 Income, bills, purchases cards

- Card headers: kicker title in caps on the left; text button or pill button on the right (`+ Add income`, `+ Add bill`). Primary add buttons use soft primary fill with primary text and a plus icon, 36 px tall, 10 px radius; hover darkens fill slightly.
- Income row: label text field (borderless-on-well style) flexes left; money field fixed ~170 px with the currency symbol inside on the right; remove `×` ghost icon appears at the far right (always visible for discoverability at 60% muted, full opacity on hover; hidden when only one line). Hairline divider between rows. Total row at the bottom: "Total in" muted left, amount Barlow SemiBold 18 px right.
- Bill row: check circle, then a vertical name + 13 px muted meta (`33% of income · Due 05/12/2026` or `· Paid 05/12/2026 · Monthly/One-off`), amount right-aligned Barlow SemiBold 16 px, then ghost edit (pencil) and delete (trash) icon buttons, visible on the open month (muted at rest, ink on hover). The whole row is not a click target except the check circle. Paid rows use a faint `well` background band and keep ink text; the check is filled primary with a cream tick. Unpaid check is a 20 px ring in `line` darkening on hover. Overdue bills are not coloured red in v1 (no due-date nagging); the due date is information.
- Empty bills state: a soft well-filled panel with "No bills yet." (Medium ink) and "Add rent, electricity, phone — anything that comes round each month." (muted 13 px), plus the `+ Add bill` button remains in the header. No clip-art.
- Bills footer: divider, then two compact rows: "Left to pay" muted / amount; "Bills total" medium / amount (16 px). Helper line at the very bottom in 12 px muted: "Marking a bill paid only tracks what's left to go out. It doesn't change your free-to-spend." Wrap cleanly across two lines.
- Purchases card: rows show label + 13 px muted date `DD/MM/YYYY`, amount right-aligned, remove `×` ghost icon. Total spent row when non-empty. Empty state: "Nothing recorded yet. When you buy something, record it here to keep the free number honest."
- The open month has editing controls; closed months hide add/edit/delete, check circles are read-only (show filled or hollow, not clickable), and no remove icons appear.

### 10.9 Dialogs, banners, feedback

- Bill dialog (add/edit) and Settings dialog use the modal shell in 10.3. Field labels above inputs, helper text below where useful. Error text in danger ink 13 px with a small alert dot. Modal appears with no gimmicky animation (a 120 ms fade is optional).
- Delete-bill confirmation: compact modal (420 px), title "Delete bill?", body copy from 5.2, buttons `Cancel` (ghost) and `Delete` (brick-filled primary, cream text).
- Top banners inside content width: recovery notice / rollover / save error. Rollover uses soft primary background with ink text and a dismiss `×`; save error uses danger bg and persists until a save succeeds; backup recovery uses amber bg. Banners have 12 px radius and 12/16 px padding.
- No toast library. Actions are visible in place. Keyboard: Enter submits valid dialogs, Esc closes dialogs, Tab order follows visual order, focus ring always visible. Do not steal focus while typing in dashboard fields; when a dialog opens, focus its first field; after adding a bill via the header button, focus the Name field.

## 11. Testing and verification

### Automated (`cargo test`)

- **Budget maths:** worked example; Yes/No boundaries (amount equals free remaining → Yes with 0 left); amount just over; negative free remaining before and after a purchase; purchases reduce free only; savings rate 0%, 100%; half-up rounding (e.g. income 0,03 at 20% → 0,01; income 0,01 at 20% → 0,00); no income → `NeedsIncome`, no division by zero in percentages; guide within/over/below thresholds; bill shares.
- **Formatting/parsing:** all accepted money forms (section 5.6); rejected forms; max cap; French grouping/decimal/symbol output including negative sign; percent parsing; dates always `DD/MM/YYYY`; due-day clamping for 28/29/31-day months and leap years.
- **Lifecycle/rollover:** first run defaults; same-month no-op; next-month copy rules (income lines with current labels/amounts, including an added or removed line; recurring bills reset unpaid with fresh IDs; one-off bills dropped; purchases dropped; savings rate/targets copied); multi-month gap creates only the current month; backward clock does nothing; earlier months are read-only by derivation.
- **Storage (temp dirs):** both files absent → Fresh; roundtrip equality; atomic save leaves no `.tmp` and writes `.bak` with the previous good content; corrupt primary + valid backup → recovered and primary restored; primary missing + valid backup → recovered, not Fresh; newer-version primary + valid v1 backup → UnsupportedVersion, no files written; newer-version backup + missing primary → Unreadable, no files written; corrupt primary with no backup → Unreadable, file untouched; missing primary + corrupt backup → Unreadable, backup untouched; stale `.tmp` cleaned only in the Loaded path; invariant violations in primary treated as corrupt and recoverable from backup.
- **Model validation:** labels/names trimmed length 1–40; amount > 0 for bills/purchases, ≥ 0 for income; due day 1–31; target sum ≤ 100; delete-last-income-line prevented; ID allocation monotonic.

### Build checks

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- `cargo build --release` and launch `target/release/budgeter.exe` (no console window).

### Manual / visual QA (required before calling it done)

- Launch the real release app and capture screenshots (or inspect on screen) at 1180×820 and at the 980×700 minimum, and at Windows 125% scaling if feasible. Check: hero number fits, nothing overlaps or clips, amounts align right, fonts loaded, modal focus/validation works, hover/focus/disabled states are visible, empty state looks composed rather than broken.
- Walk through: first run → enter income → add rent (repeating) and a one-off bill → mark paid → check a Yes purchase → record it → check a No purchase → remove purchase → change savings rate → edit targets → delete a bill (confirm) → quit and reopen (data intact).
- Rollover is covered by tests; additionally verify the banner/read-only rendering by pre-seeding a test data file (with a backup first) or via a temporary test-only fixture, then restore normal data. Do not ship test data in the user's real `%APPDATA%` folder.
- Validate the example from section 7 visually: 1 990,00 income, 815,00 bills, 20% savings, 777,00 free, 520,00 check → Yes with 257,00 left.

## 12. Later: the link fee-checker

Not in v1, explicitly "a feature to add later". When revisited: a pasted product link would need the shop page to expose price and payment/instalment terms. Many shops do not publish fees in a form that can be read reliably from a link, and some block automated fetching, so the realistic version probably parses what it can (price) and asks the user to confirm or enter the fee/instalment plan before Budgeter shows the true monthly cost and tests it against free-to-spend. Nothing in v1 depends on this; no URL field or HTTP dependency ships now.

## 13. Calls I made (check these while reading)

1. **Look:** warm editorial palette, Instrument Serif + Barlow (bundled OFL fonts), custom-drawn controls, forest hero card. No default egui styling.
2. **Dates:** every displayed date is `DD/MM/YYYY`; stored as ISO. UI copy is English; month heading is "December 2026". Currency defaults to `€` with French-style amount formatting (`1 850,50 €`), symbol editable in Settings.
3. **Guide:** defaults are bills ≤ 50% and savings target 20% (editable, sum ≤ 100); savings rate 20% editable per month; free = remainder. It is a deliberately simple guide, not a strict 50/30/20 calculator.
4. **Months:** only the latest calendar month is open; earlier months are read-only snapshots. New months copy income lines and amounts, recurring bills, savings rate and targets; purchases and one-off bills do not carry over.
5. **Bills:** managed directly in the open month; "Repeats every month" is the recurrence switch. No separate template screen. Paid status never changes free-to-spend.
6. **Purchases:** recording a purchase from the check card (or removing it) is the only spending log; no daily transaction tracking.
7. **No link feature, no bank sync, no installer in v1.**

## 14. Left to the builder

- Exact egui 0.38 API usage and custom widget drawing; how focus/selection is handled inside money fields; modal focus trapping details.
- Module/file split and helper naming within the boundaries in section 8; test organisation.
- Fine visual tuning (pixel spacing, hover transitions, exact icon strokes) that keeps the tokens and layout intent.
- README wording, release profile tweaks (`lto = "thin"`, `codegen-units = 1`, `strip = true` are fine), and how the release exe is handed over.
- Anything not specified here that does not change user-visible behaviour or the data model.




