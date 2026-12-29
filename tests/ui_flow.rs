//! Headless egui smoke tests: drive the real views with synthetic pointer input.

use budgeter::app::BudgetUi;
use budgeter::budget::summarize;
use budgeter::lifecycle::ensure_open_month;
use budgeter::model::BudgetData;
use budgeter::theme::{install_fonts, palette, sync};
use budgeter::views;
use budgeter::views::bill_dialog::{BillDialogMode, DUE_ERROR};
use chrono::NaiveDate;
use eframe::egui::{
    self, CentralPanel, Context, Event, Frame, Key, Modifiers, PointerButton, Pos2, RawInput, Rect,
    vec2,
};
use std::path::PathBuf;
use std::time::Instant;

// Taller than the real default window so the check card's Record button is
// inside the viewport without scrolling; the top-anchored layout coordinates
// used by the tests are unchanged.
const SCREEN: [f32; 2] = [1180.0, 1100.0];

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()
}

fn demo_ui() -> BudgetUi {
    let mut data = BudgetData::new_empty();
    ensure_open_month(&mut data, today());
    let (salary_id, help_id) = {
        let month = data.open_month();
        (month.income[0].id, month.income[1].id)
    };
    data.open_month_mut()
        .set_income_amount(salary_id, 185000)
        .unwrap();
    data.open_month_mut()
        .set_income_amount(help_id, 14000)
        .unwrap();
    let ids: Vec<u64> = (0..5).map(|_| data.alloc_id()).collect();
    {
        let month = data.open_month_mut();
        month
            .add_bill(ids[0], "Rent", 65000, Some(1), true)
            .unwrap();
        month
            .add_bill(ids[1], "Electricity", 7000, Some(5), true)
            .unwrap();
        month
            .add_bill(ids[2], "Internet", 3500, Some(12), true)
            .unwrap();
        month
            .add_bill(ids[3], "Phone", 1500, Some(18), true)
            .unwrap();
        month
            .add_bill(ids[4], "Insurance", 4500, Some(28), true)
            .unwrap();
        month.set_bill_paid(ids[1], true, today()).unwrap();
    }
    BudgetUi {
        last_synced: data.clone(),
        data,
        selected_idx: 0,
        storage_path: PathBuf::from("unused.json"),
        needs_save: false,
        save_error: None,
        banners: Vec::new(),
        last_month_check: Instant::now(),
        settings_dialog: None,
        bill_dialog: None,
        delete_bill: None,
        start_next_open: false,
        check_label: String::new(),
        check_amount_cents: 0,
        known_file_stamp: None,
        last_disk_check: Instant::now(),
    }
}

/// Two months: closed November (with a one-off bill and a purchase) and the
/// open December demo. Starts on the open month.
fn history_ui() -> BudgetUi {
    let previous_day = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
    let mut data = BudgetData::new_empty();
    ensure_open_month(&mut data, previous_day);
    {
        let month = data.open_month_mut();
        let salary_id = month.income[0].id;
        let help_id = month.income[1].id;
        month.set_income_amount(salary_id, 180000).unwrap();
        month.set_income_amount(help_id, 14000).unwrap();
    }
    let ids: Vec<u64> = (0..3).map(|_| data.alloc_id()).collect();
    {
        let month = data.open_month_mut();
        month
            .add_bill(ids[0], "Rent", 65000, Some(1), true)
            .unwrap();
        month
            .add_bill(ids[1], "Electricity", 7000, Some(5), true)
            .unwrap();
        month
            .add_bill(ids[2], "Dentist", 8000, None, false)
            .unwrap();
        month.set_bill_paid(ids[0], true, previous_day).unwrap();
    }
    let purchase_id = data.alloc_id();
    data.open_month_mut()
        .add_purchase(purchase_id, "Groceries", 12000, previous_day)
        .unwrap();

    assert!(matches!(
        ensure_open_month(&mut data, today()),
        budgeter::lifecycle::MonthChange::RolledOver { .. }
    ));
    {
        let month = data.open_month_mut();
        let salary_id = month.income[0].id;
        let help_id = month.income[1].id;
        month.set_income_amount(salary_id, 185000).unwrap();
        month.set_income_amount(help_id, 14000).unwrap();
    }
    let ids: Vec<u64> = (0..3).map(|_| data.alloc_id()).collect();
    {
        let month = data.open_month_mut();
        month
            .add_bill(ids[0], "Internet", 3500, Some(12), true)
            .unwrap();
        month
            .add_bill(ids[1], "Phone", 1500, Some(18), true)
            .unwrap();
        month
            .add_bill(ids[2], "Insurance", 4500, Some(28), true)
            .unwrap();
    }
    BudgetUi {
        last_synced: data.clone(),
        data,
        selected_idx: 1,
        storage_path: PathBuf::from("unused.json"),
        needs_save: false,
        save_error: None,
        banners: Vec::new(),
        last_month_check: Instant::now(),
        settings_dialog: None,
        bill_dialog: None,
        delete_bill: None,
        start_next_open: false,
        check_label: String::new(),
        check_amount_cents: 0,
        known_file_stamp: None,
        last_disk_check: Instant::now(),
    }
}

fn ready_history_state() -> (Context, BudgetUi) {
    let ctx = setup();
    let mut state = history_ui();
    for _ in 0..3 {
        run_frame(&ctx, &mut state, Vec::new());
    }
    (ctx, state)
}

fn run_frame(ctx: &Context, state: &mut BudgetUi, events: Vec<Event>) {
    sync(ctx, state.data.settings.theme);
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SCREEN[0], SCREEN[1]))),
        events,
        ..Default::default()
    };
    let ctx_for_modals = ctx.clone();
    let mut output = ctx.run_ui(input, |ui| {
        CentralPanel::default()
            .frame(Frame::NONE.fill(palette().canvas))
            .show(ui, |ui| {
                views::dashboard::show(ui, state, today());
                views::bill_dialog::show(&ctx_for_modals, state, today());
                views::settings_dialog::show(&ctx_for_modals, state, today());
                views::start_next_dialog::show(&ctx_for_modals, state, today());
            });
    });
    output.textures_delta.clear();
}

fn click(ctx: &Context, state: &mut BudgetUi, x: f32, y: f32) {
    let pos = egui::pos2(x, y);
    run_frame(ctx, state, vec![Event::PointerMoved(pos)]);
    run_frame(
        ctx,
        state,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    run_frame(
        ctx,
        state,
        vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    run_frame(ctx, state, Vec::new());
}

fn center_of(ctx: &Context, id: egui::Id) -> (f32, f32) {
    let rect = ctx
        .read_response(id)
        .expect("widget should exist in the last frame")
        .rect;
    (rect.center().x, rect.center().y)
}

fn key_event(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn type_text(ctx: &Context, state: &mut BudgetUi, text: &str) {
    run_frame(ctx, state, vec![Event::Text(text.to_string())]);
}

fn press_key(ctx: &Context, state: &mut BudgetUi, key: Key) {
    run_frame(
        ctx,
        state,
        vec![key_event(key, true), key_event(key, false)],
    );
}

fn ready_state() -> (Context, BudgetUi) {
    let ctx = setup();
    let mut state = demo_ui();
    for _ in 0..3 {
        run_frame(&ctx, &mut state, Vec::new());
    }
    (ctx, state)
}

fn setup() -> Context {
    let ctx = Context::default();
    install_fonts(&ctx);
    ctx
}

#[test]
fn quick_add_chip_adds_a_common_income_line() {
    let (ctx, mut state) = ready_state();
    // First unused English suggestion ("Pension") in the Quick add row.
    click(&ctx, &mut state, 93.0, 322.0);
    let month = state.data.open_month();
    assert_eq!(month.income.len(), 3);
    assert_eq!(month.income[2].label, "Pension");
    assert_eq!(month.income[2].amount_cents, 0);
    assert!(state.needs_save);
}

#[test]
fn add_bill_button_opens_the_dialog_headlessly() {
    let (ctx, mut state) = ready_state();
    // Client coordinates of the "Add bill" button (screenshot local minus
    // the 8px border / 31px title bar).
    click(&ctx, &mut state, 563.0, 500.0);
    assert!(
        state.bill_dialog.is_some(),
        "Add bill should open the bill dialog"
    );
}

#[test]
fn add_bill_via_keyboard_saves_a_new_bill() {
    let (ctx, mut state) = ready_state();
    click(&ctx, &mut state, 563.0, 500.0);
    assert!(matches!(
        state.bill_dialog.as_ref().map(|d| d.mode),
        Some(BillDialogMode::Add)
    ));

    // Name is focused on open; Tab moves to Amount.
    type_text(&ctx, &mut state, "Dentist");
    assert_eq!(state.bill_dialog.as_ref().unwrap().name, "Dentist");
    press_key(&ctx, &mut state, Key::Tab);
    type_text(&ctx, &mut state, "80");
    assert_eq!(state.bill_dialog.as_ref().unwrap().amount_cents, 8000);
    press_key(&ctx, &mut state, Key::Enter);

    assert!(state.bill_dialog.is_none(), "Enter should save and close");
    let month = state.data.open_month();
    assert_eq!(month.bills.len(), 6);
    let bill = month.bills.last().unwrap();
    assert_eq!(bill.name, "Dentist");
    assert_eq!(bill.amount_cents, 8000);
    assert_eq!(bill.due_day, None);
    assert!(bill.repeats);
    assert!(!bill.paid);
}

#[test]
fn invalid_due_day_keeps_the_dialog_open_and_adds_nothing() {
    let (ctx, mut state) = ready_state();
    click(&ctx, &mut state, 563.0, 500.0);
    type_text(&ctx, &mut state, "Dentist");
    press_key(&ctx, &mut state, Key::Tab);
    type_text(&ctx, &mut state, "80");
    press_key(&ctx, &mut state, Key::Tab);
    type_text(&ctx, &mut state, "32");
    press_key(&ctx, &mut state, Key::Enter);

    let dialog = state
        .bill_dialog
        .as_ref()
        .expect("dialog stays open on error");
    assert_eq!(dialog.due_error, Some(DUE_ERROR));
    assert_eq!(state.data.open_month().bills.len(), 5);

    // Fixing it and pressing Enter saves.
    press_key(&ctx, &mut state, Key::Backspace);
    press_key(&ctx, &mut state, Key::Backspace);
    type_text(&ctx, &mut state, "12");
    press_key(&ctx, &mut state, Key::Enter);
    assert!(state.bill_dialog.is_none());
    let bill = state.data.open_month().bills.last().unwrap();
    assert_eq!(bill.name, "Dentist");
    assert_eq!(bill.due_day, Some(12));
}

#[test]
fn record_purchase_button_adds_purchase_and_clears_the_form() {
    let (ctx, mut state) = ready_state();
    state.check_label = "Dishwasher".to_string();
    state.check_amount_cents = 52000;
    for _ in 0..3 {
        run_frame(&ctx, &mut state, Vec::new());
    }

    click(&ctx, &mut state, 1045.0, 830.0);

    assert_eq!(
        state.data.open_month().purchases.len(),
        1,
        "clicking Record purchase should add the purchase"
    );
    let purchase = &state.data.open_month().purchases[0];
    assert_eq!(purchase.label, "Dishwasher");
    assert_eq!(purchase.amount_cents, 52000);
    assert_eq!(purchase.added_on, today());
    assert!(state.check_label.is_empty());
    assert_eq!(state.check_amount_cents, 0);
    assert_eq!(summarize(state.data.open_month()).free_remaining, 25700);
    assert!(state.needs_save);
}

#[test]
fn record_purchase_from_a_no_verdict_with_blank_label_uses_purchase() {
    let (ctx, mut state) = ready_state();
    state.check_label = "   ".to_string();
    state.check_amount_cents = 90000; // 900,00 € against 777,00 € free -> No
    for _ in 0..3 {
        run_frame(&ctx, &mut state, Vec::new());
    }

    click(&ctx, &mut state, 1045.0, 830.0);

    let purchases = &state.data.open_month().purchases;
    assert_eq!(purchases.len(), 1);
    assert_eq!(purchases[0].label, "Purchase");
    assert_eq!(purchases[0].amount_cents, 90000);
    assert_eq!(summarize(state.data.open_month()).free_remaining, -12300);
}

#[test]
fn closed_month_navigation_is_read_only_and_back_link_returns() {
    let (ctx, mut state) = ready_history_state();
    assert_eq!(state.selected_idx, 1);
    assert_eq!(state.data.months.len(), 2);

    // Left chevron → closed November (the centred month group includes Start next month).
    click(&ctx, &mut state, 414.0, 36.0);
    assert_eq!(state.selected_idx, 0, "left chevron should open November");

    let paid_before: Vec<bool> = state.data.months[0].bills.iter().map(|b| b.paid).collect();
    let grocer_before = state.data.months[0].purchases.clone();

    // Controls from the open month must do nothing here.
    click(&ctx, &mut state, 563.0, 500.0);
    assert!(state.bill_dialog.is_none(), "closed month has no Add bill");
    click(&ctx, &mut state, 82.0, 556.0);
    let paid_after: Vec<bool> = state.data.months[0].bills.iter().map(|b| b.paid).collect();
    assert_eq!(paid_before, paid_after, "check circles are read-only");
    click(&ctx, &mut state, 1045.0, 830.0);
    assert_eq!(state.data.months[0].purchases, grocer_before);

    // "Back to December 2026" link in the closed-month notice.
    click(&ctx, &mut state, 1055.0, 112.0);
    assert_eq!(state.selected_idx, 1, "back link should return to December");
}

#[test]
fn check_circle_toggles_paid_without_changing_free_to_spend() {
    let (ctx, mut state) = ready_state();
    let free_before = summarize(state.data.open_month()).free_remaining;
    assert!(!state.data.open_month().bills[0].paid);

    click(&ctx, &mut state, 82.0, 556.0);
    let rent = &state.data.open_month().bills[0];
    assert_eq!(rent.name, "Rent");
    assert!(rent.paid);
    assert_eq!(rent.paid_on, Some(today()));
    assert_eq!(
        summarize(state.data.open_month()).free_remaining,
        free_before
    );

    click(&ctx, &mut state, 82.0, 556.0);
    let rent = &state.data.open_month().bills[0];
    assert!(!rent.paid);
    assert_eq!(rent.paid_on, None);
}

#[test]
fn edit_icon_opens_prefilled_bill_dialog_and_escape_cancels() {
    let (ctx, mut state) = ready_state();
    click(&ctx, &mut state, 552.0, 556.0);
    let dialog = state.bill_dialog.as_ref().expect("edit dialog opens");
    assert_eq!(dialog.mode, BillDialogMode::Edit(3));
    assert_eq!(dialog.name, "Rent");
    assert_eq!(dialog.amount_cents, 65000);
    assert_eq!(dialog.due_day_text, "1");
    assert!(dialog.repeats);

    press_key(&ctx, &mut state, Key::Escape);
    assert!(state.bill_dialog.is_none());
    assert_eq!(state.data.open_month().bills[0].amount_cents, 65000);
}

#[test]
fn delete_confirm_defaults_to_cancel_and_deletes_after_tab() {
    let (ctx, mut state) = ready_state();
    click(&ctx, &mut state, 587.0, 556.0);
    let target = state.delete_bill.as_ref().expect("delete confirm opens");
    assert_eq!(target.name, "Rent");
    assert!(target.repeats);

    // Enter on the initial focus (Cancel) must not delete.
    press_key(&ctx, &mut state, Key::Enter);
    assert!(state.delete_bill.is_none());
    assert_eq!(state.data.open_month().bills.len(), 5);

    click(&ctx, &mut state, 587.0, 556.0);
    press_key(&ctx, &mut state, Key::Tab);
    press_key(&ctx, &mut state, Key::Enter);
    assert!(state.delete_bill.is_none());
    let names: Vec<&str> = state
        .data
        .open_month()
        .bills
        .iter()
        .map(|bill| bill.name.as_str())
        .collect();
    assert_eq!(names, vec!["Electricity", "Internet", "Phone", "Insurance"]);
    assert!(state.needs_save);
}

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
    assert!(
        state.start_next_open,
        "Start next month opens the confirmation"
    );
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
        dec.bills
            .iter()
            .filter(|bill| bill.name == "Dentist")
            .count(),
        1
    );
    state.data.validate().unwrap();

    // Already one month ahead: the button is hidden and clicking its old spot does nothing.
    run_frame(&ctx, &mut state, Vec::new());
    run_frame(&ctx, &mut state, Vec::new());
    assert!(
        ctx.read_response(views::dashboard::start_button_id())
            .is_none(),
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
    run_frame(&ctx, &mut state, Vec::new());
    assert!(
        ctx.read_response(views::dashboard::start_button_id())
            .is_none()
    );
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
    assert!(
        state
            .banners
            .iter()
            .any(|b| b.text.contains("February 2027"))
    );
    state.data.validate().unwrap();
}

fn ui_with_temp_data(data: BudgetData) -> (tempfile::TempDir, BudgetUi) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("budget.json");
    budgeter::storage::save(&path, &data).unwrap();
    let known_file_stamp = budgeter::storage::file_stamp(&path);
    let mut ui = demo_ui();
    ui.data = data.clone();
    ui.last_synced = data;
    ui.storage_path = path;
    ui.needs_save = false;
    ui.save_error = None;
    ui.known_file_stamp = known_file_stamp;
    ui.selected_idx = ui.open_idx();
    ui.last_disk_check = Instant::now() - std::time::Duration::from_secs(5);
    (dir, ui)
}

fn force_poll(state: &mut BudgetUi, ctx: &Context) {
    state.last_disk_check = Instant::now() - std::time::Duration::from_secs(5);
    state.poll_disk(ctx);
}

#[test]
fn external_save_is_reloaded_on_poll() {
    let ctx = setup();
    let base = demo_ui().data;
    let (_dir, mut state) = ui_with_temp_data(base.clone());

    // Phone/companion adds a purchase and changes a salary in the file.
    let mut phone = base.clone();
    let lamp = phone.alloc_id();
    phone
        .open_month_mut()
        .add_purchase(lamp, "Phone lamp", 4200, today())
        .unwrap();
    let salary = phone.open_month().income[0].id;
    phone
        .open_month_mut()
        .set_income_amount(salary, 190000)
        .unwrap();
    budgeter::storage::save(&state.storage_path, &phone).unwrap();
    force_poll(&mut state, &ctx);
    assert_eq!(state.data, phone);
    assert_eq!(state.data.open_month().income[0].amount_cents, 190000);
    assert!(
        state
            .data
            .open_month()
            .purchases
            .iter()
            .any(|purchase| purchase.label == "Phone lamp")
    );
    assert!(
        !state.reload_if_safe(&ctx),
        "second poll without changes is a no-op"
    );

    // A phone-triggered rollover makes the desktop follow to the new open month.
    let mut rolled = state.data.clone();
    assert!(matches!(
        ensure_open_month(&mut rolled, NaiveDate::from_ymd_opt(2027, 1, 2).unwrap()),
        budgeter::lifecycle::MonthChange::RolledOver { .. }
    ));
    budgeter::storage::save(&state.storage_path, &rolled).unwrap();
    force_poll(&mut state, &ctx);
    assert_eq!(state.data, rolled);
    assert_eq!(state.data.months.len(), 2);
    assert_eq!(state.selected_idx, state.open_idx());

    // Viewing a closed month preserves that month across a reload.
    state.selected_idx = 0;
    let mut changed = state.data.clone();
    let salary = changed.open_month().income[0].id;
    changed
        .open_month_mut()
        .set_income_amount(salary, 188000)
        .unwrap();
    budgeter::storage::save(&state.storage_path, &changed).unwrap();
    force_poll(&mut state, &ctx);
    assert_eq!(state.data, changed);
    assert_eq!(state.selected_idx, 0, "closed-month selection stays put");
}

#[test]
fn reload_deferred_while_dialog_open_or_field_focused() {
    let ctx = setup();
    let base = demo_ui().data;
    let (_dir, mut state) = ui_with_temp_data(base.clone());

    let mut phone = base.clone();
    let snack = phone.alloc_id();
    phone
        .open_month_mut()
        .add_purchase(snack, "Phone snack", 300, today())
        .unwrap();
    budgeter::storage::save(&state.storage_path, &phone).unwrap();

    state.bill_dialog = Some(budgeter::views::bill_dialog::BillDialog::add());
    assert!(!state.reload_if_safe(&ctx), "dialog defers reload");
    assert_eq!(state.data, base);
    state.bill_dialog = None;
    assert!(state.reload_if_safe(&ctx));
    assert_eq!(state.data, phone);

    // Focus on a text field also defers until focus is released.
    let mut phone2 = state.data.clone();
    let coffee = phone2.alloc_id();
    phone2
        .open_month_mut()
        .add_purchase(coffee, "Phone coffee", 200, today())
        .unwrap();
    budgeter::storage::save(&state.storage_path, &phone2).unwrap();
    let field = views::check_card::amount_field_id();
    ctx.memory_mut(|memory| memory.request_focus(field));
    for _ in 0..2 {
        run_frame(&ctx, &mut state, Vec::new());
    }
    assert!(ctx.memory(|memory| memory.focused().is_some()));
    assert!(!state.reload_if_safe(&ctx), "focused field defers reload");
    assert_eq!(state.data, phone);
    ctx.memory_mut(|memory| memory.surrender_focus(field));
    for _ in 0..2 {
        run_frame(&ctx, &mut state, Vec::new());
    }
    assert!(ctx.memory(|memory| memory.focused().is_none()));
    assert!(state.reload_if_safe(&ctx));
    assert_eq!(state.data, phone2);
}

#[test]
fn save_merges_external_changes_into_local_save() {
    let base = demo_ui().data;
    let (_dir, mut state) = ui_with_temp_data(base.clone());

    // Phone edits the file while the desktop still holds the old copy.
    let mut phone = base.clone();
    let lamp = phone.alloc_id();
    phone
        .open_month_mut()
        .add_purchase(lamp, "Phone lamp", 4200, today())
        .unwrap();
    let rent = phone.open_month().bills[0].id;
    phone
        .open_month_mut()
        .set_bill_paid(rent, true, today())
        .unwrap();
    budgeter::storage::save(&state.storage_path, &phone).unwrap();

    // Desktop makes an unrelated edit and saves.
    let salary = state.data.open_month().income[0].id;
    state
        .data
        .open_month_mut()
        .set_income_amount(salary, 195000)
        .unwrap();
    state.needs_save = true;
    state.persist().expect("save should succeed");

    let disk = budgeter::storage::read_primary(&state.storage_path).expect("valid file");
    let dec = disk.open_month();
    assert_eq!(dec.income[0].amount_cents, 195000, "desktop edit kept");
    assert!(
        dec.purchases
            .iter()
            .any(|purchase| purchase.label == "Phone lamp"),
        "phone purchase merged into the desktop save"
    );
    assert!(
        dec.bills.iter().find(|bill| bill.id == rent).unwrap().paid,
        "phone paid toggle merged into the desktop save"
    );
    assert_eq!(state.data, disk);
    assert_eq!(state.last_synced, disk);
}

#[test]
fn invalid_external_file_is_ignored() {
    let ctx = setup();
    let base = demo_ui().data;
    let (_dir, mut state) = ui_with_temp_data(base.clone());
    std::fs::write(&state.storage_path, "{ broken").unwrap();
    assert!(!state.reload_if_safe(&ctx));
    assert_eq!(state.data, base);
    force_poll(&mut state, &ctx);
    assert_eq!(state.data, base);
}

#[test]
fn check_month_adopts_phone_rollover_even_with_dialog_open() {
    let ctx = setup();
    let base = demo_ui().data;
    let (_dir, mut state) = ui_with_temp_data(base.clone());
    let jan_day = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();

    // Phone rolled the file into January and recorded a purchase there.
    let mut phone = base.clone();
    ensure_open_month(&mut phone, jan_day);
    let lamp = phone.alloc_id();
    phone
        .open_month_mut()
        .add_purchase(lamp, "Phone new-year lamp", 4200, jan_day)
        .unwrap();
    budgeter::storage::save(&state.storage_path, &phone).unwrap();

    // Desktop has a dialog open when its own month tick fires.
    state.bill_dialog = Some(budgeter::views::bill_dialog::BillDialog::add());
    assert!(state.data.open_month().key == "2026-12");
    let moved = state.check_month(jan_day, budgeter::i18n::Lang::English);
    assert!(moved, "desktop adopts the phone's rolled month");
    assert_eq!(state.data, phone);
    assert_eq!(state.data.open_month().key, "2027-01");
    assert_eq!(state.selected_idx, state.open_idx());
    assert!(state.bill_dialog.is_none(), "stale dialog is discarded");
    assert!(
        state
            .data
            .open_month()
            .purchases
            .iter()
            .any(|purchase| purchase.label == "Phone new-year lamp"),
        "phone purchase in the new month survives"
    );
    assert!(!state.needs_save, "adopted data already matches disk");
    let _ = ctx;
}

#[test]
fn persist_keeps_phone_edits_when_both_sides_rolled() {
    let base = demo_ui().data;
    let (_dir, mut state) = ui_with_temp_data(base.clone());
    let jan_day = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();

    // Desktop's own rollover runs before the phone's save lands.
    assert!(state.check_month(jan_day, budgeter::i18n::Lang::English));
    assert_eq!(state.data.open_month().key, "2027-01");
    assert!(state.needs_save);

    let mut phone = base.clone();
    ensure_open_month(&mut phone, jan_day);
    let coffee = phone.alloc_id();
    phone
        .open_month_mut()
        .add_purchase(coffee, "Phone January coffee", 250, jan_day)
        .unwrap();
    budgeter::storage::save(&state.storage_path, &phone).unwrap();

    state.needs_save = false;
    state.persist().expect("merged save succeeds");
    let disk = budgeter::storage::read_primary(&state.storage_path).expect("valid file");
    assert_eq!(disk.open_month().key, "2027-01");
    assert!(
        disk.open_month()
            .purchases
            .iter()
            .any(|purchase| purchase.label == "Phone January coffee"),
        "phone purchase from the same rollover survives the desktop save"
    );
    assert_eq!(state.data, disk);
}
