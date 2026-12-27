# Budgeter - Start next month early (short design)

**Date:** 27/12/2026
**Status:** Draft for approval
**Size:** Small change

## Intent and why

The user gets paid for the next month during the previous one. Budgeter only
rolls into a new month when the PC's calendar date changes, and the latest
month is the only one that can be edited. So on payday they cannot start
setting up next month's budget (early salary, next month's bills) without
waiting for the 1st or changing the Windows clock.

They chose: **December ends at payday.** When they start January early,
December is closed immediately and becomes read-only. Spending after payday
belongs to the new month.

## Goals

- A clear **Start next month** action that opens the next calendar month from
  the current open month, using the same carry-over rules as the automatic
  rollover.
- Hard to trigger by accident: a confirmation dialog in the user's language,
  naming both months and stating that the current month will close.
- Never more than one month ahead. Automatic date-based rollover keeps
  working exactly as it does today.
- Works in all 12 languages; existing data files keep loading unchanged.

## Non-goals / anti-goals

- Not two simultaneously editable months; the previous month closes on confirm.
- Not opening months further than the immediately next one, and not editing
  closed months.
- No changes to the automatic rollover rules, the schema, or stored data.

## Approaches considered

1. **Top-bar button + confirmation dialog (chosen).** Visible on payday,
   explains what closes/carries over, Cancel is the default.
2. Next-chevron becomes "open next month" on the latest month. Rejected:
   chevrons mean browsing; a mis-click would lock the month silently.
3. Action buried in Settings or at the bottom of the dashboard. Rejected:
   a monthly action should be where the month is shown.

## Design

### Domain (`src/lifecycle.rs`)

- Extract the body of `ensure_open_month`'s rollover into one shared helper
  that builds the next month from the previous latest month:
  - income lines copied (same labels and amounts, new ids);
  - only `repeats` bills copied, all with `paid = false`, `paid_on = None`,
    new ids;
  - `savings_rate_pct` and both targets copied;
  - purchases empty; key = the new month.
- `ensure_open_month` keeps its current behaviour and uses the helper.
- New `can_start_next_month(data, today) -> bool`: true only when the latest
  month's key equals the local current month key. (After starting January in
  December the latest is ahead, so this is false until 1 January; a latest
  month behind today is left to the automatic rollover.)
- New `start_next_month(data) -> Option<String>`: appends the month after the
  latest one (working across the year boundary, e.g. `2026-12` → `2027-01`)
  using the helper, and returns the new key. Does not check the calendar; the
  UI only offers it when `can_start_next_month` is true. Document as
  "callers must check first"; returns `None` if the year would exceed 9999.

### UI (`src/views/dashboard.rs`, new `src/views/start_next_dialog.rs`)

- Top bar, inside the centred month-navigation group immediately after the
  next-month chevron: a soft button labelled **Start next month**
  (`month.start_next`). It is shown only when the selected month is the open
  month and `can_start_next_month(data, today)` is true. Tooltip:
  `month.start_next_tooltip` = "Close {current} and start {next}".
  (Originally drafted beside Settings; at the 980 px minimum width with long
  translations that cluster would collide with the centred month label, while
  the nav group has room on both sides.)
- Clicking it opens a modal in the existing `modal_shell` style:
  - Title: `start_next.title` — "Start {month}?" (`{month}` = next month).
  - Body: `start_next.body` — "{current} will be closed and become read-only.
    Your income lines, repeating bills (all unpaid), savings rate and targets
    carry over to {month}. One-off bills and recorded purchases stay in
    {current}."
  - Buttons: **Cancel** (ghost, focused by default) and **Start {month}**
    (primary). Esc or clicking outside cancels, like the delete confirmation.
- State: `BudgetUi.start_next_open: bool`. Opening the dialog closes nothing
  else; confirming clears the other dialogs and the check-card draft, then:
  - calls `start_next_month`; if it returns a key:
    - `selected_idx = open_idx()`, push an Info banner `banner.started`
      ("{month} is now open."), `mark_dirty()` (normal save loop persists it).
- Headless UI test helper renders the new dialog alongside the existing ones.

### Translations (`src/i18n.rs`, `src/i18n_data.rs`)

Six new keys, translated in all 12 languages with placeholders preserved:
`month.start_next`, `month.start_next_tooltip`, `start_next.title`,
`start_next.body`, `start_next.confirm`, `banner.started`.

### Docs and build

- README: update the **Months** bullet (manual start ahead of payday; previous
  month closes immediately; still at most one open month; auto-rollover
  unchanged), settings copy mentions nothing new, and the "Not included" list
  no longer claims you cannot start next month early.
- Rebuild release and replace `dist\Budgeter.exe` (ask before closing the
  running app if it is still open).

## Edge cases

- Start January on 28 December → January open, December closed read-only.
  1 January passes: nothing happens (January is already open). 1 February:
  automatic rollover closes January and opens February as usual.
- Button is hidden once the latest month is ahead of today's calendar month;
  it reappears when that month becomes the calendar month.
- Year boundary handled (`2026-12` → `2027-01`).
- Keyboard: Cancel focused on open; Tab reaches Start; Enter/Space activates
  the focused button; Esc cancels.
- Closed-month browsing keeps working; the button is hidden while viewing
  history because the selected month is not the open month.

## Tests

- `lifecycle`: `start_next_month` carry-over rules (income labels/amounts, new
  ids, repeating bills unpaid, one-offs and purchases dropped, rate/targets
  copied), year boundary, valid data after starting; `can_start_next_month`
  current month true, already ahead false, behind false.
- `app`/rollover: starting next month then `check_month` on the 1st is a
  no-op for that month and later rolls forward normally; reopening the same
  day never duplicates a month; banner/selection/dirty flag set.
- `i18n` completeness and placeholder tests cover the six new keys in all
  languages.
- Headless UI flow: button opens the dialog; Cancel keeps the current month;
  Tab to Start + Space opens the next month; previous month is read-only with
  its closed notice; button disappears on the new open month.

## My calls (flag if you disagree)

- Button text is "Start next month" (the dialog names the actual month),
  placed right after the next-month chevron (see above), rather than a long
  month-specific label or a right-hand cluster beside Settings.
- Confirmation body explicitly says the current month will close immediately.
- After confirming, the new month opens on the same screen, with an info
  banner; nothing else about the dashboard changes.
