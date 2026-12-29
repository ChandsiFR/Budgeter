//! Application shell: startup, recovery screen, month tick and save loop.

use crate::i18n::{self, Lang};
use crate::lifecycle::{MonthChange, can_start_next_month, current_month_key, ensure_open_month};
use crate::model::{BudgetData, Cents};
use crate::storage::{self, LoadNotice, LoadOutcome};
use crate::theme::{ThemePref, display, install_fonts, medium, palette, semibold, sync, ui_font};
use crate::views;
use crate::views::bill_dialog::{BillDialog, DeleteBill};
use crate::views::settings_dialog::SettingsDraft;
use crate::widgets::{BannerKind, ButtonKind, Card, button};
use chrono::{Local, NaiveDate};
use eframe::egui::{
    self, CentralPanel, FontId, Frame, Label, Layout, Margin, RichText, Ui, ViewportCommand, vec2,
};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MONTH_CHECK_INTERVAL: Duration = Duration::from_secs(60);
const DISK_POLL_INTERVAL: Duration = Duration::from_millis(500);

pub struct Banner {
    pub kind: BannerKind,
    pub text: String,
}

pub struct BudgetUi {
    pub data: BudgetData,
    pub selected_idx: usize,
    pub storage_path: PathBuf,
    pub needs_save: bool,
    pub save_error: Option<String>,
    pub banners: Vec<Banner>,
    pub last_month_check: Instant,
    pub settings_dialog: Option<SettingsDraft>,
    pub bill_dialog: Option<BillDialog>,
    pub delete_bill: Option<DeleteBill>,
    pub start_next_open: bool,
    pub check_label: String,
    pub check_amount_cents: Cents,
    /// Last known stamp of the budget file on disk (desktop + phone edits).
    pub known_file_stamp: Option<storage::FileStamp>,
    pub last_disk_check: Instant,
    /// Last data known to be on disk, used as the merge base for saves.
    pub last_synced: BudgetData,
}

impl BudgetUi {
    pub fn mark_dirty(&mut self) {
        self.needs_save = true;
    }

    pub fn open_idx(&self) -> usize {
        self.data.months.len().saturating_sub(1)
    }

    pub fn selected_is_open(&self) -> bool {
        self.data.is_open(self.selected_idx)
    }

    /// Roll the budget forward when the local calendar month has advanced.
    /// Returns true when a new month was created (locally or adopted from the
    /// phone companion's already-rolled file).
    pub fn check_month(&mut self, today: NaiveDate, lang: Lang) -> bool {
        let today_key = current_month_key(today);
        let needs_rollover = self
            .data
            .months
            .last()
            .is_none_or(|month| today_key > month.key);
        if needs_rollover && self.adopt_phone_rollover(&today_key, lang) {
            return true;
        }
        match ensure_open_month(&mut self.data, today) {
            MonthChange::RolledOver { new_key } => {
                self.enter_new_month(&new_key, lang, "banner.rollover");
                true
            }
            MonthChange::Initialized | MonthChange::None => false,
        }
    }

    /// On a month boundary, if the phone companion has already rolled the file
    /// into `today_key`, adopt that copy instead of creating our own new month
    /// (which would later overwrite the phone's edits in the new month).
    /// Dialogs are stale across a rollover and are discarded, so this is safe
    /// even when a dialog was open.
    fn adopt_phone_rollover(&mut self, today_key: &str, lang: Lang) -> bool {
        let Some(disk) = storage::read_primary(&self.storage_path) else {
            return false;
        };
        if !disk
            .months
            .last()
            .is_some_and(|month| month.key == today_key)
        {
            return false;
        }
        let was_open = self.selected_is_open();
        let selected_key = self.selected_month_key();
        self.data = disk;
        self.last_synced = self.data.clone();
        self.reselect_after_data_change(was_open, selected_key);
        self.known_file_stamp = storage::file_stamp(&self.storage_path);
        let label = i18n::month_label(lang, today_key);
        self.banners.push(Banner {
            kind: BannerKind::Info,
            text: i18n::tf(lang, "banner.rollover", &[("month", &label)]),
        });
        self.settings_dialog = None;
        self.bill_dialog = None;
        self.delete_bill = None;
        self.start_next_open = false;
        self.check_label.clear();
        self.check_amount_cents = 0;
        true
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

    fn selected_month_key(&self) -> Option<String> {
        let idx = self
            .selected_idx
            .min(self.data.months.len().saturating_sub(1));
        self.data.months.get(idx).map(|month| month.key.clone())
    }

    fn reselect_after_data_change(&mut self, was_open: bool, selected_key: Option<String>) {
        self.selected_idx = if was_open {
            self.open_idx()
        } else {
            selected_key
                .and_then(|key| self.data.months.iter().position(|month| month.key == key))
                .unwrap_or_else(|| self.open_idx())
        };
    }

    /// Poll the budget file at most twice a second and reload it when the
    /// phone companion (or anything else) changed it and the UI is idle.
    pub fn poll_disk(&mut self, ctx: &egui::Context) {
        if self.last_disk_check.elapsed() < DISK_POLL_INTERVAL {
            return;
        }
        self.last_disk_check = Instant::now();
        let _ = self.reload_if_safe(ctx);
    }

    /// Reload the primary file if its stamp changed and it is safe to do so
    /// (no pending save, no open dialog, no focused text field). Returns true
    /// when the in-memory data was replaced.
    pub fn reload_if_safe(&mut self, ctx: &egui::Context) -> bool {
        if self.needs_save
            || self.save_error.is_some()
            || self.settings_dialog.is_some()
            || self.bill_dialog.is_some()
            || self.delete_bill.is_some()
            || self.start_next_open
            || ctx.memory(|memory| memory.focused().is_some())
        {
            return false;
        }
        let stamp = storage::file_stamp(&self.storage_path);
        if stamp == self.known_file_stamp {
            return false;
        }
        let Some(disk) = storage::read_primary(&self.storage_path) else {
            return false;
        };
        let was_open = self.selected_is_open();
        let selected_key = self.selected_month_key();
        self.data = disk;
        self.last_synced = self.data.clone();
        self.reselect_after_data_change(was_open, selected_key);
        self.known_file_stamp = stamp;
        true
    }

    /// Save the open month, merging unrelated phone edits first. Holds the
    /// cross-process file lock, so the server cannot interleave its own
    /// load-modify-save while the desktop is writing.
    pub fn persist(&mut self) -> Result<(), storage::StorageError> {
        let _lock = storage::lock_exclusive(&self.storage_path)?;
        let stamp = storage::file_stamp(&self.storage_path);
        if stamp != self.known_file_stamp
            && let Some(disk) = storage::read_primary(&self.storage_path)
            && disk != self.last_synced
        {
            let merged = crate::sync::merge(&self.last_synced, &disk, &self.data);
            if merged.validate().is_ok() {
                let was_open = self.selected_is_open();
                let selected_key = self.selected_month_key();
                self.data = merged;
                self.reselect_after_data_change(was_open, selected_key);
            }
        }
        storage::save(&self.storage_path, &self.data)?;
        self.last_synced = self.data.clone();
        self.known_file_stamp = storage::file_stamp(&self.storage_path);
        Ok(())
    }
}

struct RecoveryScreen {
    title: String,
    message: String,
    path: PathBuf,
}

enum Screen {
    Budget(Box<BudgetUi>),
    Recovery(RecoveryScreen),
}

pub struct BudgeterApp {
    screen: Screen,
}

impl BudgeterApp {
    pub fn new(cc: &eframe::CreationContext<'_>, path: PathBuf) -> Self {
        install_fonts(&cc.egui_ctx);
        let today = Local::now().date_naive();

        let screen = match storage::load(&path) {
            LoadOutcome::Fresh => {
                let mut data = BudgetData::new_empty();
                ensure_open_month(&mut data, today);
                let selected_idx = data.months.len().saturating_sub(1);
                let known_file_stamp = storage::file_stamp(&path);
                Screen::Budget(Box::new(BudgetUi {
                    last_synced: data.clone(),
                    data,
                    selected_idx,
                    storage_path: path,
                    needs_save: true,
                    save_error: None,
                    banners: Vec::new(),
                    last_month_check: Instant::now(),
                    settings_dialog: None,
                    bill_dialog: None,
                    delete_bill: None,
                    start_next_open: false,
                    check_label: String::new(),
                    check_amount_cents: 0,
                    known_file_stamp,
                    last_disk_check: Instant::now(),
                }))
            }
            LoadOutcome::Loaded { data, notice } => {
                let lang = data.settings.language;
                i18n::set_lang(&cc.egui_ctx, lang);
                let selected_idx = data.months.len().saturating_sub(1);
                let known_file_stamp = storage::file_stamp(&path);
                let mut state = BudgetUi {
                    last_synced: data.clone(),
                    data,
                    selected_idx,
                    storage_path: path,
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
                    known_file_stamp,
                    last_disk_check: Instant::now(),
                };
                if notice == Some(LoadNotice::RecoveredFromBackup) {
                    state.banners.push(Banner {
                        kind: BannerKind::Amber,
                        text: i18n::t(lang, "banner.recovered").to_string(),
                    });
                }
                state.check_month(today, lang);
                Screen::Budget(Box::new(state))
            }
            LoadOutcome::UnsupportedVersion {
                found,
                path: bad_path,
            } => Screen::Recovery(RecoveryScreen {
                title: "This budget was saved by a newer version of Budgeter.".to_string(),
                message: format!(
                    "Found version {found}; this app understands version 1. Nothing has been changed."
                ),
                path: bad_path,
            }),
            LoadOutcome::Unreadable {
                message,
                path: bad_path,
            } => Screen::Recovery(RecoveryScreen {
                title: "Budgeter couldn't open your budget".to_string(),
                message,
                path: bad_path,
            }),
        };

        Self { screen }
    }

    fn recovery_ui(ui: &mut Ui, recovery: &RecoveryScreen) {
        let height = ui.available_height();
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), height),
            Layout::top_down(egui::Align::Center),
            |ui| {
                ui.add_space((height * 0.14).clamp(32.0, 120.0));
                ui.allocate_ui_with_layout(
                    vec2(640.0, 0.0),
                    Layout::top_down(egui::Align::Min),
                    |ui| {
                        Card::new().show(ui, |ui| {
                            ui.label(
                                RichText::new("BUDGETER")
                                    .font(semibold(11.5))
                                    .color(palette().muted),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(&recovery.title)
                                    .font(display(34.0))
                                    .color(palette().ink),
                            );
                            ui.add_space(10.0);
                            ui.add(
                                Label::new(
                                    RichText::new(&recovery.message)
                                        .font(ui_font(14.5))
                                        .color(palette().ink),
                                )
                                .wrap(),
                            );
                            ui.add_space(18.0);
                            ui.label(
                                RichText::new("Your data file")
                                    .font(medium(12.5))
                                    .color(palette().muted),
                            );
                            ui.add_space(4.0);
                            Frame::new()
                                .fill(palette().well)
                                .corner_radius(egui::CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(12, 10))
                                .show(ui, |ui| {
                                    let available = ui.available_width();
                                    if available.is_finite() && available > 0.0 {
                                        ui.set_min_width(available);
                                    }
                                    ui.add(
                                        Label::new(
                                            RichText::new(recovery.path.display().to_string())
                                                .font(FontId::monospace(12.5))
                                                .color(palette().ink),
                                        )
                                        .wrap(),
                                    );
                                });
                            ui.add_space(20.0);
                            let mut open_folder = false;
                            let mut quit = false;
                            ui.horizontal(|ui| {
                                if button(ui, "Open data folder", ButtonKind::Secondary, true)
                                    .clicked()
                                {
                                    open_folder = true;
                                }
                                if button(ui, "Quit", ButtonKind::Primary, true).clicked() {
                                    quit = true;
                                }
                            });
                            if open_folder {
                                open_folder_best_effort(&recovery.path);
                            }
                            if quit {
                                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                            }
                        });
                    },
                );
            },
        );
    }
}

fn open_folder_best_effort(path: &Path) {
    let folder = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer.exe")
            .arg(folder)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = folder;
    }
}

impl eframe::App for BudgeterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let theme_pref = match &self.screen {
            Screen::Budget(state) => state.data.settings.theme,
            Screen::Recovery(_) => ThemePref::Auto,
        };
        sync(ui.ctx(), theme_pref);
        CentralPanel::default()
            .frame(Frame::NONE.fill(palette().canvas))
            .show(ui, |ui| match &mut self.screen {
                Screen::Recovery(recovery) => Self::recovery_ui(ui, recovery),
                Screen::Budget(state) => {
                    let today = Local::now().date_naive();
                    let lang = state.data.settings.language;
                    i18n::set_lang(ui.ctx(), lang);
                    if state.last_month_check.elapsed() >= MONTH_CHECK_INTERVAL {
                        state.last_month_check = Instant::now();
                        state.check_month(today, lang);
                    }

                    // Keep polling the file so phone edits appear without input.
                    ui.ctx().request_repaint_after(DISK_POLL_INTERVAL);
                    state.poll_disk(ui.ctx());

                    views::dashboard::show(ui, state, today);
                    let ctx = ui.ctx().clone();
                    views::bill_dialog::show(&ctx, state, today);
                    views::settings_dialog::show(&ctx, state, today);
                    views::start_next_dialog::show(&ctx, state, today);

                    if state.needs_save {
                        state.needs_save = false;
                        match state.persist() {
                            Ok(()) => {
                                state.save_error = None;
                            }
                            Err(error) => {
                                state.save_error = Some(error.to_string());
                            }
                        }
                    }
                }
            });
    }

    fn on_exit(&mut self) {
        if let Screen::Budget(state) = &mut self.screen
            && (state.needs_save || state.save_error.is_some())
        {
            let _ = state.persist();
        }
    }
}

/// Resolve the budget file: `BUDGETER_DATA` override (dev/QA) or `%APPDATA%`.
fn resolve_data_path() -> PathBuf {
    std::env::var_os("BUDGETER_DATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(storage::data_file_path)
}

pub fn run() -> eframe::Result {
    run_with_path(resolve_data_path())
}

/// Decode the bundled 256×256 icon for the window title bar and taskbar.
pub fn app_icon() -> Option<egui::IconData> {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!("../assets/icon.png")));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        _ => return None,
    };
    Some(egui::IconData {
        rgba,
        width: info.width,
        height: info.height,
    })
}

pub fn run_with_path(path: PathBuf) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1180.0, 820.0])
        .with_min_inner_size([980.0, 700.0])
        .with_title("Budgeter");
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Budgeter",
        options,
        Box::new(move |cc| Ok(Box::new(BudgeterApp::new(cc, path)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_window_icon_decodes_to_rgba() {
        let icon = app_icon().expect("icon.png should decode");
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        // The rounded tile corners are transparent while the centre is opaque.
        assert_eq!(&icon.rgba[..4], &[0, 0, 0, 0]);
        let center = (128 * 256 + 128) * 4;
        assert_eq!(icon.rgba[center + 3], 255);
    }
}
