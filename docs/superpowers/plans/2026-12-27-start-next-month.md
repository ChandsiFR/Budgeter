# Start Next Month Early Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a top-bar **Start next month** action with a confirmation dialog that closes the open month early and opens the next calendar month using the existing carry-over rules, translated in all 12 languages.

**Architecture:** Pure helpers in `src/lifecycle.rs` reuse the rollover builder for an early start, guarded by "the open month is the real calendar month". `BudgetUi` gains `start_next_open: bool` and `start_next_month(today, lang) -> bool`, sharing `enter_new_month` with automatic rollover. The dashboard top bar shows the button when allowed; a new `src/views/start_next_dialog.rs` renders the confirmation and calls the `BudgetUi` method. Six new i18n keys carry the copy.

**Tech Stack:** Rust 2024, eframe/egui 0.38.1, chrono, serde. Unit tests in modules plus headless egui UI-flow tests in `tests/ui_flow.rs`.

**Spec:** `docs/superpowers/specs/2026-12-27-manual-next-month-design.md`

## Global Constraints

- Dates shown as **DD/MM/YYYY**; amounts French-style (`1 850,50 €`), default currency `€`; money stays integer cents with no floating point.
- Data schema version unchanged (`CURRENT_VERSION = 1`); existing saved files keep loading; no change to `Settings` or stored fields.
- All app-owned text goes through `i18n::t` / `i18n::tf`; the six new keys must exist in all 12 languages with the same `{placeholders}` as English.
- Never translate, trim or alter user-typed labels.
- Only the latest month in `months` is open; closed months are never mutated.
- No new dependencies.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` must pass.
- Never point QA at the real `%APPDATA%\Budgeter\data\budget.json`; use `BUDGETER_DATA` with a temp path.
- `dist\Budgeter.exe` must match `target\release\budgeter.exe`.

## Review Focus

1. **Double activation** (double-click, Enter on a focused Start button): confirming twice or clicking again must add at most one month; after starting, the latest month is ahead of the calendar so the action is refused and hidden.
2. **Year boundary and upper bound**: `2026-12` → `2027-01`, `2027-12` → `2028-01`; `9999-12` returns `None`, adds nothing and does not panic.
3. **Early-opened month meets the real calendar**: opening January on 28 December, then passing 1 January, changes nothing; 1 February rolls January into February as usual; reopening on 28 December after the early start adds no month.
4. **Data integrity of the carried month**: strictly increasing keys, fresh row ids, `next_id` above every id, repeating bills unpaid with `paid_on: None`, one-off bills and purchases dropped, savings rate and targets copied; `data.validate()` passes.
5. **Visibility and cancel**: the button appears only while viewing the open month and the open month is the calendar month; hidden on history and once ahead; Cancel/Esc/backdrop leave data, banners and `needs_save` untouched.

---

### Task 1: Lifecycle helpers for starting the next month

**Files:**
- Modify: `src/lifecycle.rs`

**Interfaces:**
- Consumes: existing `parse_month_key`, `format_month_key`, `current_month_key`, `Month`, `Bill`, `IncomeLine`, `BudgetData::alloc_id`, `BudgetData::months`.
- Produces:
  - `pub fn next_month_key(key: &str) -> Option<String>`
  - `pub fn can_start_next_month(data: &BudgetData, today: NaiveDate) -> bool`
  - `pub fn start_next_month(data: &mut BudgetData) -> Option<String>`
  - `ensure_open_month` keeps its exact signature and behaviour.

- [ ] **Step 1: Write the failing tests** (append inside the existing `mod tests` in `src/lifecycle.rs`)

```rust
#[test]
fn next_month_key_handles_rollover_and_upper_bound() {
    assert_eq!(next_month_key("2026-01").as_deref(), Some("2026-02"));
    assert_eq!(next_month_key("2026-11").as_deref(), Some("2026-12"));
    assert_eq!(next_month_key("2026-12").as_deref(), Some("2027-01"));
    assert_eq!(next_month_key("2027-12").as_deref(), Some("2028-01"));
    assert_eq!(next_month_key("9999-12"), None);
    assert_eq!(next_month_key("bad"), None);
    assert_eq!(next_month_key("2026-13"), None);
}

#[test]
fn can_start_next_month_only_while_open_month_is_the_calendar_month() {
    let mut data = fresh_at(date(2026, 12, 27));
    assert!(can_start_next_month(&data, date(2026, 12, 27)));
    assert!(can_start_next_month(&data, date(2026, 12, 1)));
    assert!(!can_start_next_month(&data, date(2027, 1, 1)));
    assert_eq!(start_next_month(&mut data).as_deref(), Some("2027-01"));
    assert!(!can_start_next_month(&data, date(2026, 12, 31)));
    assert!(can_start_next_month(&data, date(2027, 1, 1)));
    assert!(can_start_next_month(&data, date(2027, 1, 31)));
    assert!(!can_start_next_month(&data, date(2027, 2, 1)));
    let behind = fresh_at(date(2026, 11, 30));
    assert!(!can_start_next_month(&behind, date(2026, 12, 1)));
}

#[test]
fn start_next_month_copies_carry_over_and_closes_previous() {
    let mut data = fresh_at(date(2026, 12, 10));
    let state_help_id = data.open_month().income[1].id;
    data.open_month_mut().remove_income(state_help_id).unwrap();
    let salary_id = data.open_month().income[0].id;
    data.open_month_mut()
        .set_income_amount(salary_id, 190000)
        .unwrap();
    let other_id = data.alloc_id();
    data.open_month_mut()
        .add_income(other_id, "Other income")
        .unwrap();
    data.open_month_mut()
        .set_income_amount(other_id, 2500)
        .unwrap();

    let rent_id = data.alloc_id();
    data.open_month_mut()
        .add_bill(rent_id, "Rent", 65000, Some(1), true)
        .unwrap();
    data.open_month_mut()
        .set_bill_paid(rent_id, true, date(2026, 12, 3))
        .unwrap();
    let power_id = data.alloc_id();
    data.open_month_mut()
        .add_bill(power_id, "Electricity", 7000, Some(5), true)
        .unwrap();
    let dentist_id = data.alloc_id();
    data.open_month_mut()
        .add_bill(dentist_id, "Dentist", 8000, None, false)
        .unwrap();
    let purchase_id = data.alloc_id();
    data.open_month_mut()
        .add_purchase(purchase_id, "Lamp", 4000, date(2026, 12, 10))
        .unwrap();
    data.open_month_mut().set_savings_rate(15).unwrap();
    data.open_month_mut().set_targets(40, 25).unwrap();
    let dec_before = data.open_month().clone();

    assert_eq!(start_next_month(&mut data).as_deref(), Some("2027-01"));
    assert_eq!(data.months.len(), 2);
    assert_eq!(data.months[0], dec_before);
    assert!(!data.is_open(0));
    assert!(data.is_open(1));

    let jan = data.open_month();
    assert_eq!(jan.key, "2027-01");
    let income: Vec<(&str, i64)> = jan
        .income
        .iter()
        .map(|line| (line.label.as_str(), line.amount_cents))
        .collect();
    assert_eq!(income, vec![("Salary", 190000), ("Other income", 2500)]);
    assert!(
        jan.income
            .iter()
            .all(|line| line.id != salary_id && line.id != other_id)
    );
    let bills: Vec<(&str, i64, Option<u8>, bool)> = jan
        .bills
        .iter()
        .map(|bill| {
            (
                bill.name.as_str(),
                bill.amount_cents,
                bill.due_day,
                bill.repeats,
            )
        })
        .collect();
    assert_eq!(
        bills,
        vec![
            ("Rent", 65000, Some(1), true),
            ("Electricity", 7000, Some(5), true)
        ]
    );
    assert!(
        jan.bills
            .iter()
            .all(|bill| !bill.paid && bill.paid_on.is_none())
    );
    assert!(
        jan.bills
            .iter()
            .all(|bill| bill.id != rent_id && bill.id != power_id)
    );
    assert!(jan.bills.iter().all(|bill| bill.name != "Dentist"));
    assert!(jan.purchases.is_empty());
    assert_eq!(jan.savings_rate_pct, 15);
    assert_eq!(jan.bills_target_pct, 40);
    assert_eq!(jan.savings_target_pct, 25);
    data.validate().expect("started month keeps the data valid");
}

#[test]
fn automatic_rollover_after_early_start_is_noop_then_rolls_on_time() {
    let mut data = fresh_at(date(2026, 12, 27));
    assert_eq!(start_next_month(&mut data).as_deref(), Some("2027-01"));
    let jan = data.open_month().clone();

    // Still December: reopening the app must not add or change anything.
    assert_eq!(
        ensure_open_month(&mut data, date(2026, 12, 28)),
        MonthChange::None
    );
    assert_eq!(data.months.len(), 2);
    assert_eq!(data.months[1], jan);

    // 1 January: already open, nothing changes.
    assert_eq!(
        ensure_open_month(&mut data, date(2027, 1, 1)),
        MonthChange::None
    );
    assert_eq!(
        ensure_open_month(&mut data, date(2027, 1, 31)),
        MonthChange::None
    );
    assert_eq!(data.months.len(), 2);
    assert_eq!(data.months[1], jan);

    // 1 February: normal automatic rollover out of January.
    assert_eq!(
        ensure_open_month(&mut data, date(2027, 2, 1)),
        MonthChange::RolledOver {
            new_key: "2027-02".to_string()
        }
    );
    assert_eq!(data.months.len(), 3);
    assert_eq!(data.months[0].key, "2026-12");
    assert_eq!(data.months[1], jan, "January stays unchanged");
    assert!(!data.is_open(1));
    assert!(data.is_open(2));
    data.validate().expect("rollover keeps the data valid");
}

#[test]
fn start_next_month_refuses_beyond_year_9999() {
    let mut data = fresh_at(date(9999, 12, 15));
    let before = data.clone();
    assert_eq!(start_next_month(&mut data), None);
    assert_eq!(data, before);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test lifecycle`
Expected: compile errors for missing `next_month_key`, `can_start_next_month`, `start_next_month`.

- [ ] **Step 3: Implement in `src/lifecycle.rs`**

Extract a private helper shared by both rollovers:

```rust
fn build_rolled_month(data: &mut BudgetData, new_key: String) -> Month
```

It clones the current last month as the source, then builds the new `Month` with `key: new_key`, income lines copied with `data.alloc_id()` (same labels and amounts), only `repeats` bills copied with new ids, `paid: false`, `paid_on: None`, purchases empty, and `savings_rate_pct` / `bills_target_pct` / `savings_target_pct` copied. `ensure_open_month` keeps its empty/same-or-past guards and uses this helper for `today_key` (returning `MonthChange::RolledOver { new_key: today_key.clone() }`).

Public functions:

```rust
/// The `YYYY-MM` key of the month after `key`; `None` for invalid keys or
/// after December 9999.
pub fn next_month_key(key: &str) -> Option<String> {
    let (year, month) = parse_month_key(key)?;
    if month == 12 {
        if year >= 9999 {
            return None;
        }
        Some(format_month_key(year + 1, 1))
    } else {
        Some(format_month_key(year, month + 1))
    }
}

/// True only while the latest (open) month is the real local calendar month,
/// i.e. it is safe to close it early and open the following month.
pub fn can_start_next_month(data: &BudgetData, today: NaiveDate) -> bool {
    data.months
        .last()
        .is_some_and(|month| month.key == current_month_key(today))
}

/// Close the latest month early and append the following calendar month using
/// the same carry-over rules as automatic rollover. Callers must check
/// `can_start_next_month` first; returns the new key, or `None` (no change)
/// if there is no month or the key would pass December 9999.
pub fn start_next_month(data: &mut BudgetData) -> Option<String> {
    let latest_key = data.months.last()?.key.clone();
    let new_key = next_month_key(&latest_key)?;
    let month = build_rolled_month(data, new_key.clone());
    data.months.push(month);
    Some(new_key)
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test lifecycle`
Expected: all lifecycle tests pass.

- [ ] **Step 5: Commit**

```powershell
git add src/lifecycle.rs
git commit -m "feat: add lifecycle helpers for starting the next month early"
```

---

### Task 2: Translate the six new strings

**Files:**
- Modify: `src/i18n.rs` (`KEYS`, after `"month.closed"`)
- Modify: `src/i18n_data.rs` (all 12 `fn <lang>(key)` tables)

**Interfaces:**
- Produces keys: `month.start_next`, `month.start_next_tooltip`, `start_next.title`, `start_next.body`, `start_next.confirm`, `banner.started`.
- Placeholders: `month.start_next_tooltip` = `{current}`, `{next}`; `start_next.title` = `{month}`; `start_next.body` = `{current}`, `{month}`; `start_next.confirm` = `{month}`; `banner.started` = `{month}`. `month.start_next` has none.

- [ ] **Step 1: Add the keys to `KEYS` in `src/i18n.rs`** after `"month.closed"`:

```rust
"month.start_next",
"month.start_next_tooltip",
"start_next.title",
"start_next.body",
"start_next.confirm",
"banner.started",
```

- [ ] **Step 2: Run the i18n tests to verify they fail**

Run: `cargo test i18n`
Expected: `every_language_has_every_key` panics with `missing translation: English / month.start_next`.

- [ ] **Step 3: Add these exact arms at the top of each language's `match key {` in `src/i18n_data.rs`** (right after `match key {`, before `"settings.appearance"`):

**en**
```rust
"month.start_next" => Some("Start next month"),
"month.start_next_tooltip" => Some("Close {current} and start {next}"),
"start_next.title" => Some("Start {month}?"),
"start_next.body" => Some(
    "{current} will be closed and become read-only. Your income lines, repeating bills (all unpaid), savings rate and targets carry over to {month}. One-off bills and recorded purchases stay in {current}.",
),
"start_next.confirm" => Some("Start {month}"),
"banner.started" => Some("{month} is now open."),
```

**fr**
```rust
"month.start_next" => Some("Commencer le mois suivant"),
"month.start_next_tooltip" => Some("Clôturer {current} et commencer {next}"),
"start_next.title" => Some("Commencer {month} ?"),
"start_next.body" => Some(
    "{current} sera clôturé et passera en lecture seule. Vos revenus, factures récurrentes (toutes impayées), taux d'épargne et objectifs sont reportés sur {month}. Les factures ponctuelles et achats enregistrés restent dans {current}.",
),
"start_next.confirm" => Some("Commencer {month}"),
"banner.started" => Some("{month} est maintenant ouvert."),
```

**es**
```rust
"month.start_next" => Some("Empezar el mes siguiente"),
"month.start_next_tooltip" => Some("Cerrar {current} y empezar {next}"),
"start_next.title" => Some("¿Empezar {month}?"),
"start_next.body" => Some(
    "{current} se cerrará y quedará en solo lectura. Tus ingresos, facturas recurrentes (todas sin pagar), tasa de ahorro y objetivos pasan a {month}. Las facturas puntuales y compras registradas se quedan en {current}.",
),
"start_next.confirm" => Some("Empezar {month}"),
"banner.started" => Some("{month} ya está abierto."),
```

**de**
```rust
"month.start_next" => Some("Nächsten Monat starten"),
"month.start_next_tooltip" => Some("{current} abschließen und {next} starten"),
"start_next.title" => Some("{month} starten?"),
"start_next.body" => Some(
    "{current} wird geschlossen und ist danach schreibgeschützt. Dein Einkommen, deine wiederkehrenden Rechnungen (alle offen), deine Sparquote und Ziele werden in {month} übernommen. Einmalige Rechnungen und erfasste Ausgaben bleiben in {current}.",
),
"start_next.confirm" => Some("{month} starten"),
"banner.started" => Some("{month} ist jetzt geöffnet."),
```

**zh**
```rust
"month.start_next" => Some("开始下个月"),
"month.start_next_tooltip" => Some("关闭 {current} 并开始 {next}"),
"start_next.title" => Some("开始 {month}？"),
"start_next.body" => Some(
    "{current} 将被关闭并变为只读。你的收入、固定账单（全部重置为未付）、储蓄比例和目标会带入 {month}。一次性账单和已记录消费留在 {current}。",
),
"start_next.confirm" => Some("开始 {month}"),
"banner.started" => Some("{month} 现已开始。"),
```

**ja**
```rust
"month.start_next" => Some("次の月を始める"),
"month.start_next_tooltip" => Some("{current} を閉じて {next} を始める"),
"start_next.title" => Some("{month} を始めますか？"),
"start_next.body" => Some(
    "{current} は閉じられ、閲覧のみになります。収入、毎月の請求書（すべて未払いにリセット）、貯蓄率、目標は {month} に引き継がれます。単発の請求書と記録した購入は {current} に残ります。",
),
"start_next.confirm" => Some("{month} を始める"),
"banner.started" => Some("{month} が開かれました。"),
```

**ko**
```rust
"month.start_next" => Some("다음 달 시작"),
"month.start_next_tooltip" => Some("{current} 닫고 {next} 시작"),
"start_next.title" => Some("{month} 시작할까요?"),
"start_next.body" => Some(
    "이 달({current})이 닫히고 읽기 전용이 돼요. 수입, 반복 청구서(모두 미납으로 초기화), 저축률, 목표는 {month}에 그대로 이어져요. 일회성 청구서와 기록한 구매는 이 달({current})에 남아요.",
),
"start_next.confirm" => Some("{month} 시작"),
"banner.started" => Some("{month} 예산이 열렸어요."),
```

**ar**
```rust
"month.start_next" => Some("بدء الشهر التالي"),
"month.start_next_tooltip" => Some("إغلاق {current} وبدء {next}"),
"start_next.title" => Some("بدء {month}؟"),
"start_next.body" => Some(
    "سيُغلق {current} ويصبح للقراءة فقط. ستنتقل دخلك وفواتيرك المتكررة (جميعها غير مدفوعة) ونسبة ادخارك وأهدافك إلى {month}. أما الفواتير لمرة واحدة والمشتريات المسجلة فتبقى في {current}.",
),
"start_next.confirm" => Some("بدء {month}"),
"banner.started" => Some("{month} مفتوح الآن."),
```

**hi**
```rust
"month.start_next" => Some("अगला महीना शुरू करें"),
"month.start_next_tooltip" => Some("{current} बंद करें और {next} शुरू करें"),
"start_next.title" => Some("{month} शुरू करें?"),
"start_next.body" => Some(
    "{current} बंद हो जाएगा और केवल पढ़ने के लिए रहेगा। आपकी आय, आवर्ती बिल (सभी का भुगतान बाकी), बचत दर और लक्ष्य {month} में चले जाएँगे। एक बार वाले बिल और दर्ज खरीदारी {current} में रहेंगी।",
),
"start_next.confirm" => Some("{month} शुरू करें"),
"banner.started" => Some("{month} अब खुला है।"),
```

**id**
```rust
"month.start_next" => Some("Mulai bulan berikutnya"),
"month.start_next_tooltip" => Some("Tutup {current} dan mulai {next}"),
"start_next.title" => Some("Mulai {month}?"),
"start_next.body" => Some(
    "{current} akan ditutup dan menjadi hanya-baca. Pemasukan, tagihan berulang (semua belum dibayar), tingkat tabungan, dan target Anda dibawa ke {month}. Tagihan sekali dan pembelian tercatat tetap di {current}.",
),
"start_next.confirm" => Some("Mulai {month}"),
"banner.started" => Some("{month} sekarang terbuka."),
```

**ru**
```rust
"month.start_next" => Some("Начать следующий месяц"),
"month.start_next_tooltip" => Some("Закрыть {current} и начать {next}"),
"start_next.title" => Some("Начать {month}?"),
"start_next.body" => Some(
    "{current} будет закрыт и станет доступен только для чтения. Ваши доходы, регулярные счета (все неоплаченные), норма сбережений и цели переносятся в {month}. Разовые счета и учтённые покупки остаются в {current}.",
),
"start_next.confirm" => Some("Начать {month}"),
"banner.started" => Some("{month} теперь открыт."),
```

**pt**
```rust
"month.start_next" => Some("Iniciar o próximo mês"),
"month.start_next_tooltip" => Some("Fechar {current} e iniciar {next}"),
"start_next.title" => Some("Iniciar {month}?"),
"start_next.body" => Some(
    "{current} será fechado e ficará somente para leitura. Sua renda, contas recorrentes (todas não pagas), taxa de poupança e metas passam para {month}. Contas pontuais e compras registradas ficam em {current}.",
),
"start_next.confirm" => Some("Iniciar {month}"),
"banner.started" => Some("{month} agora está aberto."),
```

- [ ] **Step 4: Run i18n tests to verify they pass**

Run: `cargo test i18n`
Expected: `every_language_has_every_key` and `placeholders_match_english` pass.

- [ ] **Step 5: Commit**

```powershell
git add src/i18n.rs src/i18n_data.rs
git commit -m "feat: translate start-next-month copy into all 12 languages"
```

---

### Task 3: App state, confirmation dialog, top-bar button, docs

**Files:**
- Modify: `src/app.rs`
- Modify: `src/views/mod.rs`
- Modify: `src/views/dashboard.rs`
- Create: `src/views/start_next_dialog.rs`
- Modify: `tests/ui_flow.rs`
- Modify: `README.md`

**Interfaces:**
- Consumes: Task 1 `next_month_key`, `can_start_next_month`, `start_next_month`; Task 2 keys.
- Produces:
  - `BudgetUi { pub start_next_open: bool, .. }`
  - `BudgetUi::start_next_month(&mut self, today: NaiveDate, lang: Lang) -> bool`
  - `views::start_next_dialog::show(ctx: &Context, state: &mut BudgetUi, today: NaiveDate)`
  - `views::start_next_dialog::cancel_button_id() -> Id`, `confirm_button_id() -> Id`
  - `views::dashboard::start_button_id() -> Id` (explicit id for the top-bar button).

- [ ] **Step 1: Write the failing headless UI test** in `tests/ui_flow.rs`

Add this helper next to `click`:

```rust
fn center_of(ctx: &Context, id: egui::Id) -> (f32, f32) {
    let rect = ctx
        .read_response(id)
        .expect("widget should exist in the last frame")
        .rect;
    (rect.center().x, rect.center().y)
}
```

Add this test at the end of the file:

```rust
#[test]
fn start_next_month_button_confirms_and_closes_previous_month() {
    use budgeter::i18n::Lang;

    let (ctx, mut state) = ready_state();
    let dentist = state.data.alloc_id();
    state
        .data
        .open_month_mut()
        .add_bill(dentist, "Dentist", 8000, None, false)
        .unwrap();
    let lamp = state.data.alloc_id();
    state
        .data
        .open_month_mut()
        .add_purchase(lamp, "Lamp", 4000, today())
        .unwrap();
    run_frame(&ctx, &mut state, Vec::new());
    let (bx, by) = center_of(&ctx, views::dashboard::start_button_id());

    // Button opens the confirmation, Cancel is focused: Enter keeps December open.
    click(&ctx, &mut state, bx, by);
    assert!(state.start_next_open, "Start next month opens the confirmation");
    press_key(&ctx, &mut state, Key::Enter);
    assert!(!state.start_next_open);
    assert_eq!(state.data.months.len(), 1);
    assert_eq!(state.data.open_month().key, "2026-12");
    assert!(!state.needs_save);
    assert!(state.banners.is_empty());

    // Escape also cancels.
    click(&ctx, &mut state, bx, by);
    assert!(state.start_next_open);
    press_key(&ctx, &mut state, Key::Escape);
    assert!(!state.start_next_open);
    assert_eq!(state.data.months.len(), 1);
    assert!(!state.needs_save);
    assert!(state.banners.is_empty());

    // Confirm with the keyboard: Cancel is focused, Tab moves to Start, Enter activates.
    click(&ctx, &mut state, bx, by);
    press_key(&ctx, &mut state, Key::Tab);
    press_key(&ctx, &mut state, Key::Enter);
    assert!(!state.start_next_open);
    assert_eq!(state.data.months.len(), 2);
    assert_eq!(state.data.open_month().key, "2027-01");
    assert_eq!(state.selected_idx, 1);
    assert!(!state.data.is_open(0), "December is closed");
    assert!(state.needs_save);
    assert_eq!(state.banners.len(), 1);
    assert!(state.banners[0].text.contains("January 2027"));

    // Carry-over rules.
    let dec = &state.data.months[0];
    let jan = state.data.open_month();
    assert_eq!(jan.savings_rate_pct, dec.savings_rate_pct);
    assert_eq!(jan.bills_target_pct, dec.bills_target_pct);
    assert_eq!(jan.savings_target_pct, dec.savings_target_pct);
    let dec_income: Vec<(&str, i64)> = dec
        .income
        .iter()
        .map(|line| (line.label.as_str(), line.amount_cents))
        .collect();
    let jan_income: Vec<(&str, i64)> = jan
        .income
        .iter()
        .map(|line| (line.label.as_str(), line.amount_cents))
        .collect();
    assert_eq!(jan_income, dec_income);
    assert!(
        jan.income
            .iter()
            .all(|line| dec.income.iter().all(|d| d.id != line.id))
    );
    assert_eq!(jan.bills.len(), 5, "the one-off Dentist bill stays behind");
    assert!(
        jan.bills
            .iter()
            .all(|bill| bill.repeats && !bill.paid && bill.paid_on.is_none())
    );
    assert!(jan.bills.iter().all(|bill| bill.name != "Dentist"));
    assert!(
        jan.bills
            .iter()
            .all(|bill| dec.bills.iter().all(|d| d.id != bill.id))
    );
    assert!(jan.purchases.is_empty());
    assert_eq!(
        dec.bills.iter().filter(|bill| bill.name == "Dentist").count(),
        1
    );
    state.data.validate().unwrap();

    // Already one month ahead: the button is hidden and clicking its old spot does nothing.
    run_frame(&ctx, &mut state, Vec::new());
    assert!(
        ctx.read_response(views::dashboard::start_button_id()).is_none(),
        "button hidden once ahead"
    );
    click(&ctx, &mut state, bx, by);
    assert!(!state.start_next_open);
    assert_eq!(state.data.months.len(), 2);

    // Direct guard refuses a second early month (double activation protection).
    assert!(!state.start_next_month(today(), Lang::English));
    assert_eq!(state.data.months.len(), 2);

    // Hidden while viewing a closed month.
    state.selected_idx = 0;
    run_frame(&ctx, &mut state, Vec::new());
    assert!(ctx.read_response(views::dashboard::start_button_id()).is_none());
    state.selected_idx = state.open_idx();

    // Automatic rollover: 1 January is a no-op (already open); 1 February rolls January forward.
    assert!(!state.check_month(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(), Lang::English));
    assert_eq!(state.data.months.len(), 2);
    assert_eq!(state.data.open_month().key, "2027-01");
    assert!(state.check_month(NaiveDate::from_ymd_opt(2027, 2, 1).unwrap(), Lang::English));
    assert_eq!(state.data.months.len(), 3);
    assert_eq!(state.data.open_month().key, "2027-02");
    assert_eq!(state.selected_idx, 2);
    assert!(!state.data.is_open(1));
    assert_eq!(state.data.months[1].key, "2027-01");
    assert!(state.banners.iter().any(|b| b.text.contains("February 2027")));
    state.data.validate().unwrap();
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test --test ui_flow start_next_month_button`
Expected: compile errors for missing `start_next_open`, `start_button_id`, `start_next_dialog`.

- [ ] **Step 3: Update `BudgetUi` in `src/app.rs`**

- Add `pub start_next_open: bool` to `BudgetUi`; initialise `start_next_open: false` in both constructors in `BudgeterApp::new` (`Fresh` and `Loaded`).
- Add the shared helper and the new method, and route `check_month` through the helper:

```rust
pub fn check_month(&mut self, today: NaiveDate, lang: Lang) -> bool {
    match ensure_open_month(&mut self.data, today) {
        MonthChange::RolledOver { new_key } => {
            self.enter_new_month(&new_key, lang, "banner.rollover");
            true
        }
        MonthChange::Initialized | MonthChange::None => false,
    }
}

/// Close the open month early and open the next calendar month. Allowed only
/// while the open month is the real current month; returns true if a month
/// was created.
pub fn start_next_month(&mut self, today: NaiveDate, lang: Lang) -> bool {
    self.start_next_open = false;
    if !can_start_next_month(&self.data, today) {
        return false;
    }
    let Some(new_key) = crate::lifecycle::start_next_month(&mut self.data) else {
        return false;
    };
    self.enter_new_month(&new_key, lang, "banner.started");
    true
}

fn enter_new_month(&mut self, new_key: &str, lang: Lang, banner_key: &'static str) {
    self.selected_idx = self.open_idx();
    let label = i18n::month_label(lang, new_key);
    self.banners.push(Banner {
        kind: BannerKind::Info,
        text: i18n::tf(lang, banner_key, &[("month", &label)]),
    });
    self.needs_save = true;
    self.settings_dialog = None;
    self.bill_dialog = None;
    self.delete_bill = None;
    self.start_next_open = false;
    self.check_label.clear();
    self.check_amount_cents = 0;
}
```

Import `can_start_next_month` alongside `ensure_open_month` from `crate::lifecycle`. In `BudgeterApp::ui` (Budget screen), after `views::settings_dialog::show(&ctx, state, today);` add:

```rust
views::start_next_dialog::show(&ctx, state, today);
```

- [ ] **Step 4: Create `src/views/start_next_dialog.rs`** and add `pub mod start_next_dialog;` to `src/views/mod.rs`

```rust
//! Confirmation dialog for starting the next calendar month early.

use crate::app::BudgetUi;
use crate::i18n;
use crate::lifecycle::{can_start_next_month, next_month_key};
use crate::theme::{display, palette, ui_font};
use crate::widgets::{ButtonKind, button_with_id, modal_shell};
use chrono::NaiveDate;
use eframe::egui::{Align, Context, Id, Label, Layout, RichText};

pub fn cancel_button_id() -> Id {
    Id::unique("start_next_cancel")
}

pub fn confirm_button_id() -> Id {
    Id::unique("start_next_confirm")
}

/// Render the confirmation when `state.start_next_open` is set.
pub fn show(ctx: &Context, state: &mut BudgetUi, today: NaiveDate) {
    if !state.start_next_open {
        return;
    }
    let lang = state.data.settings.language;
    if !can_start_next_month(&state.data, today) {
        state.start_next_open = false;
        return;
    }
    let current_key = state.data.open_month().key.clone();
    let Some(next_key) = next_month_key(&current_key) else {
        state.start_next_open = false;
        return;
    };
    let current_label = i18n::month_label(lang, &current_key);
    let next_label = i18n::month_label(lang, &next_key);

    let cancel = cancel_button_id();
    let confirm = confirm_button_id();
    if !ctx.memory(|m| m.has_focus(cancel) || m.has_focus(confirm)) {
        ctx.memory_mut(|m| m.request_focus(cancel));
    }

    let title = i18n::tf(lang, "start_next.title", &[("month", &next_label)]);
    let body = i18n::tf(
        lang,
        "start_next.body",
        &[("current", &current_label), ("month", &next_label)],
    );
    let confirm_label = i18n::tf(lang, "start_next.confirm", &[("month", &next_label)]);
    let cancel_label = i18n::t(lang, "common.cancel");

    let mut cancel_clicked = false;
    let mut confirm_clicked = false;
    let shell = modal_shell(ctx, Id::unique("start_next_modal"), 480.0, |ui| {
        ui.label(
            RichText::new(&title)
                .font(display(28.0))
                .color(palette().ink),
        );
        ui.add_space(10.0);
        ui.add(
            Label::new(
                RichText::new(&body)
                    .font(ui_font(14.5))
                    .color(palette().ink),
            )
            .wrap(),
        );
        ui.add_space(20.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button_with_id(ui, confirm, &confirm_label, ButtonKind::Primary, true).clicked() {
                confirm_clicked = true;
            }
            if button_with_id(ui, cancel, cancel_label, ButtonKind::Ghost, true).clicked() {
                cancel_clicked = true;
            }
        });
    });

    if shell.dismissed || cancel_clicked {
        state.start_next_open = false;
        return;
    }
    if confirm_clicked {
        state.start_next_month(today, lang);
        state.start_next_open = false;
    }
}
```

`button_with_id`'s `id` parameter gives the buttons stable ids and default keyboard focus behaves like the delete confirmation.

- [ ] **Step 5: Update the top bar in `src/views/dashboard.rs`**

- Add `pub fn start_button_id() -> Id { Id::unique("start_next_button") }`.
- Imports: add `button_with_id` to the `widgets` import; add `can_start_next_month, next_month_key` to the `lifecycle` import.
- Change `show` to call `top_bar(ui, state, today)` and the signature to `fn top_bar(ui: &mut Ui, state: &mut BudgetUi, today: NaiveDate)`.
- Inside `top_bar`, after computing `is_closed`:
  - `let on_open_month = state.data.is_open(idx);`
  - `let show_start_next = on_open_month && can_start_next_month(&state.data, today);`
  - `let start_label = i18n::t(lang, "month.start_next");`
  - `let start_tooltip = if show_start_next { let open_key = &state.data.open_month().key; let current_label = i18n::month_label(lang, open_key); let next_label = next_month_key(open_key).map(|key| i18n::month_label(lang, &key)).unwrap_or_default(); i18n::tf(lang, "month.start_next_tooltip", &[("current", &current_label), ("next", &next_label)]) } else { String::new() };`
  - `let start_width = if show_start_next { (ui.painter().layout_no_wrap(start_label.to_string(), medium(14.0), palette().ink).size().x + 32.0).max(48.0) } else { 0.0 };` (matches `widgets::paint_button` width: text + 16 px padding each side, minimum 48).
- Extend `nav_width` by `if show_start_next { gap + start_width } else { 0.0 }` so the centered group includes the button.
- Inside the centered `scope_builder` closure, after the next-month `icon_button` and the closed pill:
  ```rust
  if show_start_next {
      let response = button_with_id(ui, start_button_id(), start_label, ButtonKind::Soft, true);
      if response.clicked() {
          open_start_next = true;
      }
      if !start_tooltip.is_empty() {
          response.on_hover_text(&start_tooltip);
      }
  }
  ```
  (`let mut open_start_next = false;` next to `go_prev`/`go_next`; after the scope: `if open_start_next { state.start_next_open = true; }`.) Keep the existing `settings_rect` right-aligned cluster unchanged.
- The glowing nav group now includes the Start button, so existing left-chevron click tests shift.

- [ ] **Step 6: Update the headless harness in `tests/ui_flow.rs`**

- Add `start_next_open: false,` to the `BudgetUi` literals in `demo_ui()` and `history_ui()`.
- In `run_frame`, after `views::settings_dialog::show(&ctx_for_modals, state, today());`, add:
  ```rust
  views::start_next_dialog::show(&ctx_for_modals, state, today());
  ```
- In `closed_month_navigation_is_read_only_and_back_link_returns`, update the left-chevron click from `(484.0, 37.0)` to about `(410.0, 37.0)`. The centred nav group grows left by `(start_button_width + 8.0) / 2` (the English "Start next month" button is roughly 139 px wide, so the chevron moves left by about 70 px); confirm the exact x by reading `center_of(&ctx, views::dashboard::start_button_id())` and deriving the chevron, or by running the test and checking `selected_idx == 0`. The y stays `37.0`.

- [ ] **Step 7: Update `README.md`**

- In the **Months** bullet, append: on payday you can start the next month early with **Start next month** in the top bar; it asks for confirmation, then closes the current month immediately as read-only and opens the next month with the same carry-over rules; Cancel is the default; the button only appears while the open month is the real calendar month, so you can never move more than one month ahead; without clicking, the date-based rollover on the 1st is unchanged.
- In **Not included (yet)**, replace `planning future months` with `planning more than one month ahead`.
- In the tests paragraph of **Development**, mention manual start-next-month carry-over/guards and its interaction with automatic rollover.

- [ ] **Step 8: Run the tests, formatter and linter**

Run:
```powershell
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```
Expected: all unit tests and all headless UI tests pass (including `start_next_month_button_confirms_and_closes_previous_month` and the updated closed-month navigation test), clippy exit 0.

- [ ] **Step 9: Commit**

```powershell
git add src/app.rs src/views/mod.rs src/views/dashboard.rs src/views/start_next_dialog.rs tests/ui_flow.rs README.md
git commit -m "feat: start next month early from the top bar"
```

---

### Task 4: Verify, build, visually check and ship

**Files:**
- Modify: `dist/Budgeter.exe` (binary, git-ignored)
- Release: merge branch into `main`

- [ ] **Step 1: Full clean checks**

Run:
```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
Expected: exit 0 for all three; 78+ unit tests and 11+ UI-flow tests pass.

- [ ] **Step 2: Visual check with temp data (never the live file)**

```powershell
cargo build --release --bin budgeter
cargo run --release --example seed_demo -- "$env:LOCALAPPDATA\Temp\opencode\budgeter-nextmonth\budget.json"
$env:BUDGETER_DATA = "$env:LOCALAPPDATA\Temp\opencode\budgeter-nextmonth\budget.json"
Start-Process "target\release\budgeter.exe"
```
Capture the window with PrintWindow; verify the **Start next month** button sits cleanly after the month chevrons without overlapping the month label or Settings. Click it (Win32 pointer or live test with a temp data file) and capture the confirmation dialog: title, body, Cancel focused, Start primary, no clipping. Also check French (edit `settings.language` in the temp JSON to `"fr"`, relaunch) for the longer label. Kill the QA instance; clear `BUDGETER_DATA`.

- [ ] **Step 3: Replace and relaunch the real app**

- Build release (already built after the final tree; rebuild if anything changed).
- Gracefully close the running `dist\Budgeter.exe` (`CloseMainWindow`, wait, only then kill), copy `target\release\budgeter.exe` to `dist\Budgeter.exe`, verify SHA-256 hashes match, and launch `dist\Budgeter.exe`.
- Confirm the new process is responding and the live data file was only read/saved by the app itself (never touched by QA).

- [ ] **Step 4: Merge locally**

- Mark the spec `Status: Approved` and the plan done; commit docs.
- After the branch review passes, on `main`: `git merge --no-ff feature/start-next-month`, rerun `cargo fmt --check`, clippy and tests on `main`, delete the feature branch.

- [ ] **Step 5: Report to the user**

Tell them: where the button is, that it closes the current month immediately after confirmation, that it disappears until the new month becomes the calendar month, that automatic rollover still works, and that the new build is open on their data.
