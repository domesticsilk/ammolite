pub mod console;
pub mod dial;
pub mod ledger;
pub mod settings;
pub mod top_strip;
pub mod widgets;
pub mod window;

use egui::scroll_area::ScrollBarVisibility;
use egui::{Align, Context, Frame, Margin, ScrollArea, Sense, Ui, Vec2};

use crate::app::{App, View};
use crate::model::today_key;
use crate::motion;
use crate::theme::{self, Palette};
use crate::ui::top_strip::top_strip;

const BREAKPOINT: f32 = 780.0;

pub fn frame(ui: &mut Ui, app: &mut App, now: i64) {
    let ctx = ui.ctx().clone();
    sync_style(&ctx, app);
    let p = theme::palette(app.state.settings.theme);
    let window_width = ui.available_width();

    if app.view != View::Settings {
        settings::clear_entry(&ctx);
    }

    top_strip(ui, app, now, &p);

    let margin = Margin {
        left: 20,
        right: 20,
        top: 12,
        bottom: 12,
    };
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(p.bg).inner_margin(margin))
        .show(ui, |ui| {
            banners(ui, app, &p);
            let w = ui.available_width();
            if app.view == View::Settings {
                settings::settings(ui, app, now, w, window_width, &p);
            } else if window_width >= BREAKPOINT {
                wide(ui, app, now, w, &p);
            } else {
                narrow(ui, app, now, &p);
            }
        });

    window::resize_edges(ui, &p);
}

fn sync_style(ctx: &Context, app: &mut App) {
    let theme = app.state.settings.theme;
    let reduced = app.state.settings.reduced_motion;
    motion::set_reduced(ctx, reduced);
    if app.last_theme != Some(theme) || app.last_reduced_motion != Some(reduced) {
        theme::apply(ctx, theme, reduced);
        app.last_theme = Some(theme);
        app.last_reduced_motion = Some(reduced);
    }
}

fn banners(ui: &mut Ui, app: &mut App, p: &Palette) {
    let recovery = app.banner.clone();
    let save_error = app.save_error.clone();
    let mut dismiss_banner = false;
    let mut dismiss_error = false;
    if let Some(text) = recovery {
        banner_row(ui, &text, p, &mut dismiss_banner);
    }
    if let Some(text) = save_error {
        banner_row(ui, &text, p, &mut dismiss_error);
    }
    if dismiss_banner {
        app.banner = None;
    }
    if dismiss_error {
        app.save_error = None;
    }
    if dismiss_banner || dismiss_error {
        ui.add_space(12.0);
    }
}

fn banner_row(ui: &mut Ui, text: &str, p: &Palette, dismissed: &mut bool) {
    Frame::NONE
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let text_width = (ui.available_width() - 68.0).max(60.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_width, 44.0),
                    egui::Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(text)
                                    .font(theme::font(theme::Weight::Medium, 12.5))
                                    .color(p.ink),
                            )
                            .wrap(),
                        );
                    },
                );
                if widgets::text_button(ui, "Dismiss", p.accent, false, true, p).clicked() {
                    *dismissed = true;
                }
            });
        });
    ui.add_space(8.0);
}

fn wide(ui: &mut Ui, app: &mut App, now: i64, content_width: f32, p: &Palette) {
    let gutter = 28.0;
    let ledger_width = ((content_width - gutter) * 0.42).floor();
    let console_width = content_width - gutter - ledger_width;
    let avail_height = ui.available_height().max(0.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(
            Vec2::new(ledger_width, avail_height),
            egui::Layout::top_down(Align::LEFT),
            |ui| {
                ScrollArea::vertical()
                    .id_salt("ledger_scroll")
                    .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let width = ui.available_width();
                        ui.set_width(width);
                        ledger::ledger(ui, app, now, p);
                    });
            },
        );
        ui.add_space(gutter);
        ui.allocate_ui_with_layout(
            Vec2::new(console_width, avail_height),
            egui::Layout::top_down(Align::LEFT),
            |ui| {
                ScrollArea::vertical()
                    .id_salt("console_scroll")
                    .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let width = ui.available_width();
                        ui.set_width(width);
                        console::console(ui, app, now, width, p);
                    });
            },
        );
    });
}

fn narrow(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    ScrollArea::vertical()
        .id_salt("main_scroll")
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let column_width = ui.available_width();
            ui.set_width(column_width);
            console::console(ui, app, now, column_width, p);
            ui.add_space(20.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(column_width, 1.0), Sense::hover());
            ui.painter().rect_filled(rect, 0.0, p.line);
            ui.add_space(20.0);
            ledger::ledger(ui, app, now, p);
            ui.add_space(16.0);
        });
}

#[allow(dead_code)]
fn today_secs(app: &App, now: i64) -> u64 {
    app.state.day_log.get(&today_key(now)).copied().unwrap_or(0)
}
