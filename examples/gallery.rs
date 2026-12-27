//! Visual style guide for Budgeter's custom theme and widgets.
//! Run with: cargo run --example gallery

use budgeter::icons::Icon;
use budgeter::theme::{
    apply_theme, bold, display, install_fonts, medium, palette, semibold, ui_font,
};
use budgeter::widgets::{
    BannerKind, ButtonKind, Card, PillKind, banner, button, button_with_icon, check_circle,
    icon_button, modal_shell, money_field, percent_field, pill, split_bar, text_field, toggle,
};
use eframe::egui::{self, Frame, Id, Margin, RichText, ScrollArea, Stroke};

struct Gallery {
    name: String,
    cents: i64,
    percent: u8,
    repeats: bool,
    show_modal: bool,
}

impl Gallery {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx, false);
        Self {
            name: "Dishwasher".to_string(),
            cents: 52000,
            percent: 20,
            repeats: true,
            show_modal: false,
        }
    }

    fn fields_card(&mut self, ui: &mut egui::Ui) {
        Card::new().show(ui, |ui| {
            ui.label(
                RichText::new("FIELDS & CONTROLS")
                    .font(semibold(11.5))
                    .color(palette().muted),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new("What is it?")
                    .font(medium(13.0))
                    .color(palette().ink),
            );
            ui.add_space(4.0);
            text_field(
                ui,
                Id::unique("gallery_name"),
                &mut self.name,
                "Dishwasher",
                false,
            );
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Amount")
                            .font(medium(13.0))
                            .color(palette().ink),
                    );
                    ui.add_space(4.0);
                    money_field(
                        ui,
                        Id::unique("gallery_money"),
                        &mut self.cents,
                        "€",
                        false,
                        220.0,
                        false,
                    );
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Savings rate")
                            .font(medium(13.0))
                            .color(palette().ink),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        percent_field(
                            ui,
                            Id::unique("gallery_pct"),
                            &mut self.percent,
                            76.0,
                            false,
                        );
                        ui.label(
                            RichText::new("% of income")
                                .font(ui_font(13.0))
                                .color(palette().muted),
                        );
                    });
                });
            });
            ui.add_space(16.0);

            ui.label(
                RichText::new("Check circles")
                    .font(medium(13.0))
                    .color(palette().ink),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                check_circle(ui, false, true);
                ui.label(RichText::new("Unpaid").font(ui_font(14.0)));
                ui.add_space(8.0);
                check_circle(ui, true, true);
                ui.label(RichText::new("Paid").font(ui_font(14.0)));
                ui.add_space(8.0);
                check_circle(ui, false, false);
                ui.label(
                    RichText::new("Read-only")
                        .font(ui_font(14.0))
                        .color(palette().muted),
                );
            });
            ui.add_space(14.0);

            ui.label(
                RichText::new("Toggle")
                    .font(medium(13.0))
                    .color(palette().ink),
            );
            ui.add_space(4.0);
            toggle(ui, &mut self.repeats, "Repeats every month");

            ui.add_space(12.0);
            ui.label(
                RichText::new("Pills")
                    .font(medium(13.0))
                    .color(palette().ink),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                pill(ui, "Closed", PillKind::Neutral);
                pill(ui, "Within target", PillKind::Good);
                pill(ui, "Below target", PillKind::Warn);
                pill(ui, "Over by 43,00 €", PillKind::Danger);
            });
        });
    }

    fn hero_card(&self, ui: &mut egui::Ui) {
        Card::new()
            .fill(palette().hero_bg)
            .stroke(Stroke::new(1.0, palette().hero_bg))
            .radius(20)
            .padding(28)
            .show(ui, |ui| {
                ui.label(
                    RichText::new("FREE TO SPEND THIS MONTH")
                        .font(semibold(11.5))
                        .color(palette().hero_muted),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new("777,00 €")
                        .font(display(60.0))
                        .color(palette().hero_ink),
                );
                ui.label(
                    RichText::new("after 815,00 € in bills and 398,00 € set aside")
                        .font(ui_font(14.0))
                        .color(palette().hero_muted),
                );
                ui.add_space(20.0);
                split_bar(
                    ui,
                    &[
                        (palette().hero_clay, 81500),
                        (palette().hero_sage, 39800),
                        (palette().hero_gold, 77700),
                    ],
                    199000,
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Bills 41%  ·  Savings 20%  ·  Free 39%")
                        .font(medium(13.0))
                        .color(palette().hero_muted),
                );
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    pill(ui, "Bills within 50% target", PillKind::HeroGood);
                    pill(ui, "Savings 5 pts below 20% target", PillKind::HeroBad);
                });
            });
    }

    fn buttons_card(&mut self, ui: &mut egui::Ui) {
        Card::new().show(ui, |ui| {
            ui.label(
                RichText::new("BUTTONS & ICONS")
                    .font(semibold(11.5))
                    .color(palette().muted),
            );
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                button(ui, "Record purchase", ButtonKind::Primary, true);
                button(ui, "Add bill", ButtonKind::Soft, true);
                button(ui, "Cancel", ButtonKind::Secondary, true);
                button(ui, "Ghost", ButtonKind::Ghost, true);
                button(ui, "Delete", ButtonKind::Danger, true);
                button(ui, "Disabled", ButtonKind::Primary, false);
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                button_with_icon(ui, "Add income", Icon::Plus, ButtonKind::Soft, true);
                button_with_icon(ui, "Save changes", Icon::Check, ButtonKind::Primary, true);
                button_with_icon(ui, "Add bill", Icon::Plus, ButtonKind::Soft, false);
                if button(ui, "Preview modal", ButtonKind::Ghost, true).clicked() {
                    self.show_modal = true;
                }
            });
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                for (icon, tooltip) in [
                    (Icon::ChevronLeft, "Previous month"),
                    (Icon::ChevronRight, "Next month"),
                    (Icon::Gear, "Settings"),
                    (Icon::Minus, "Decrease"),
                    (Icon::Plus, "Increase"),
                    (Icon::Pencil, "Edit bill"),
                    (Icon::Trash, "Delete bill"),
                    (Icon::Close, "Remove"),
                    (Icon::Info, "About"),
                ] {
                    icon_button(ui, icon, tooltip, true, false);
                }
                icon_button(ui, Icon::Plus, "Disabled", false, false);
            });
        });
    }

    fn type_card(&self, ui: &mut egui::Ui) {
        Card::new().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Budgeter")
                        .font(display(34.0))
                        .color(palette().ink),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Instrument Serif · Barlow")
                        .font(ui_font(13.0))
                        .color(palette().muted),
                );
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new("Money in")
                    .font(semibold(18.0))
                    .color(palette().ink),
            );
            ui.label(
                RichText::new(
                    "You enter real income and bills; savings is a percentage you choose; the verdict uses real amounts.",
                )
                .font(ui_font(14.5))
                .color(palette().ink),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("1 990,00 €  ·  815,00 €  ·  398,00 €  ·  520,50 €  ·  −43,00 €")
                    .font(semibold(18.0))
                    .color(palette().ink),
            );
            ui.label(
                RichText::new("BOLD 14  /  Medium 13  /  Small caption 12")
                    .font(bold(14.0))
                    .color(palette().muted),
            );
        });
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(palette().canvas))
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    Frame::NONE.inner_margin(Margin::same(32)).show(ui, |ui| {
                        ui.label(
                            RichText::new("Budgeter · Style gallery")
                                .font(display(40.0))
                                .color(palette().ink),
                        );
                        ui.label(
                            RichText::new("Quiet money desk — warm canvas, serif voice, forest hero, hand-built controls.")
                                .font(ui_font(14.5))
                                .color(palette().muted),
                        );
                        ui.add_space(20.0);

                        ui.columns(2, |columns| {
                            columns[0].vertical(|ui| {
                                ui.set_width(ui.available_width());
                                self.hero_card(ui);
                                ui.add_space(20.0);
                                self.type_card(ui);
                                ui.add_space(20.0);
                                self.buttons_card(ui);
                            });
                            columns[1].vertical(|ui| {
                                ui.set_width(ui.available_width());
                                self.fields_card(ui);
                                ui.add_space(20.0);
                                Card::new().show(ui, |ui| {
                                    ui.label(
                                        RichText::new("BANNERS")
                                            .font(semibold(11.5))
                                            .color(palette().muted),
                                    );
                                    ui.add_space(10.0);
                                    banner(ui, BannerKind::Info, "A new month has started. I've copied your income and recurring bills into December 2026.", true);
                                    ui.add_space(8.0);
                                    banner(ui, BannerKind::Amber, "Your latest save was missing or unreadable, so I restored the previous copy.", true);
                                    ui.add_space(8.0);
                                    banner(ui, BannerKind::Danger, "Couldn't save your latest changes: access denied.", false);
                                });
                            });
                        });
                        ui.add_space(24.0);
                        ui.label(
                            RichText::new(format!("Checked amount: {}  ·  savings rate {}%", budgeter::format::format_money(self.cents, "€"), self.percent))
                                .font(ui_font(13.0))
                                .color(palette().muted),
                        );
                    });
                });
            });

        if self.show_modal {
            let ctx = ui.ctx().clone();
            let shell = modal_shell(&ctx, Id::unique("gallery_modal"), 500.0, |ui| {
                let mut close = false;
                ui.label(
                    RichText::new("Settings")
                        .font(display(28.0))
                        .color(palette().ink),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new("This is the modal shell used for bills and settings.")
                        .font(ui_font(14.5))
                        .color(palette().ink),
                );
                ui.add_space(20.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if button(ui, "Save changes", ButtonKind::Primary, true).clicked() {
                        close = true;
                    }
                    if button(ui, "Cancel", ButtonKind::Ghost, true).clicked() {
                        close = true;
                    }
                });
                close
            });
            if shell.dismissed || shell.inner {
                self.show_modal = false;
            }
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 920.0])
            .with_min_inner_size([980.0, 700.0])
            .with_title("Budgeter — Style gallery"),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Budgeter Style Gallery",
        options,
        Box::new(|cc| Ok(Box::new(Gallery::new(cc)))),
    )
}
