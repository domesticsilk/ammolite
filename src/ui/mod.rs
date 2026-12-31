pub mod console;
pub mod details;
pub mod dial;
pub mod focus;
pub mod ledger;
pub mod mini;
pub mod plan;
pub mod settings;
pub mod stats;
pub mod top_strip;
pub mod widgets;
pub mod window;

use egui::emath::TSTransform;
use egui::scroll_area::ScrollBarVisibility;
use egui::{Align, Context, Frame, Id, Margin, ScrollArea, Sense, Ui, Vec2};

use crate::app::{App, View};
use crate::model::today_key;
use crate::motion;
use crate::theme::{self, Palette};
use crate::ui::top_strip::top_strip;

const BREAKPOINT: f32 = 780.0;
const COLUMN_MAX_WIDTH: f32 = 560.0;

pub(crate) fn column_layout(available: f32, window_width: f32) -> (f32, f32) {
    if window_width < BREAKPOINT {
        (available, 0.0)
    } else {
        let column = available.min(COLUMN_MAX_WIDTH);
        let pad = ((available - column) * 0.5).max(0.0);
        (column, pad)
    }
}

fn view_entry_id(key: &'static str) -> Id {
    Id::unique(("ammolite_view_entry", key))
}

pub(crate) fn view_entry(ctx: &Context, key: &'static str) -> f32 {
    let reduced = motion::reduced(ctx);
    if reduced {
        return 1.0;
    }
    let time = ctx.input(|i| i.time);
    let id = view_entry_id(key);
    let start = ctx
        .data(|data| data.get_temp::<f64>(id))
        .unwrap_or_else(|| {
            ctx.data_mut(|data| data.insert_temp(id, time));
            time
        });
    let progress = motion::progress(start, time, motion::SLOW, reduced);
    if progress < 1.0 {
        ctx.request_repaint();
    }
    progress
}

pub(crate) fn clear_view_entry(ctx: &Context, key: &'static str) {
    ctx.data_mut(|data| data.remove::<f64>(view_entry_id(key)));
}

fn main_view_entry(ctx: &Context) -> f32 {
    let booted = Id::unique("ammolite_main_booted");
    if ctx.data(|data| data.get_temp::<bool>(booted)).is_none() {
        let past = ctx.input(|i| i.time) - f64::from(motion::SLOW);
        ctx.data_mut(|data| {
            data.insert_temp(booted, true);
            data.insert_temp(view_entry_id("main"), past);
        });
    }
    view_entry(ctx, "main")
}

pub fn frame(ui: &mut Ui, app: &mut App, now: i64) {
    let ctx = ui.ctx().clone();
    sync_style(&ctx, app);
    let p = theme::palette(app.state.settings.theme);
    if app.mini {
        crate::ui::mini::mini(ui, app, now, &p);
        window::resize_edges(ui, &p);
        return;
    }
    let window_width = ui.available_width();

    for (view, key) in [
        (View::Plan, "plan"),
        (View::Settings, "settings"),
        (View::Stats, "stats"),
        (View::FocusMode, "focus"),
        (View::TaskDetails, "details"),
        (View::Main, "main"),
    ] {
        if app.view != view {
            clear_view_entry(&ctx, key);
            if view == View::Stats {
                stats::reset_motion(&ctx);
            }
        }
    }

    if top_strip_visible(app.view) {
        top_strip(ui, app, now, &p);
    }

    let margin = Margin {
        left: 20,
        right: 20,
        top: 12,
        bottom: 12,
    };
    let gutter = banner_right_gutter(app.view);
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(p.bg).inner_margin(margin))
        .show(ui, |ui| {
            banners(ui, app, now, &p, gutter);
            let w = ui.available_width();
            match app.view {
                View::Plan => plan::plan_view(ui, app, now, w, window_width, &p),
                View::Settings => settings::settings(ui, app, now, w, window_width, &p),
                View::Stats => stats::stats_view(ui, app, now, w, window_width, &p),
                View::FocusMode => focus::focus_view(ui, app, now, w, window_width, &p),
                View::TaskDetails => details::details_view(ui, app, now, w, window_width, &p),
                View::Main => main_view(ui, app, now, w, window_width, &p),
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
    let app_font = app.state.settings.app_font;
    if app.last_app_font != Some(app_font) {
        theme::install_fonts(ctx, app_font);
        app.last_app_font = Some(app_font);
    }
    // The persisted scale setting is the single source of truth, so egui's
    // built-in keyboard zoom stays off and Ctrl + / - / 0 route through
    // App::route_zoom_shortcuts instead. Mini mode shares the same zoom.
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    let scale_percent = app.state.settings.ui_scale_percent;
    if app.last_ui_scale_percent != Some(scale_percent) {
        ctx.set_zoom_factor(scale_percent as f32 / 100.0);
        app.last_ui_scale_percent = Some(scale_percent);
    }
}

fn banners(ui: &mut Ui, app: &mut App, now: i64, p: &Palette, gutter: f32) {
    let recovery = app.banner.clone();
    let save_error = app.save_error.clone();
    let deleted = app.undo_banner_text();
    let idle_pause = app.idle_banner.clone();
    let reminder_banners = app.reminders.clone();
    let update_version = if app.update_banner_visible() {
        app.update.ready().map(|(version, _)| version.to_owned())
    } else {
        None
    };
    let mut dismiss_banner = false;
    let mut dismiss_error = false;
    let mut dismiss_idle = false;
    let mut dismiss_reminders = Vec::new();
    let mut snooze_reminders = Vec::new();
    let mut restart_update = false;
    let mut dismiss_update = false;
    let mut undo = false;
    if let Some(text) = recovery {
        banner_row(ui, &text, "Dismiss", p, &mut dismiss_banner, gutter);
    }
    if let Some(text) = save_error {
        banner_row(ui, &text, "Dismiss", p, &mut dismiss_error, gutter);
    }
    if let Some(text) = deleted {
        banner_row(ui, &text, "Undo", p, &mut undo, gutter);
    }
    if let Some(text) = idle_pause {
        banner_row(ui, &text, "Dismiss", p, &mut dismiss_idle, gutter);
    }
    for reminder in &reminder_banners {
        let mut snoozed = false;
        let mut dismissed = false;
        reminder_banner(ui, &reminder.text, p, &mut snoozed, &mut dismissed, gutter);
        if snoozed {
            snooze_reminders.push(reminder.task_id);
        }
        if dismissed {
            dismiss_reminders.push(reminder.task_id);
        }
    }
    if let Some(version) = update_version.as_deref() {
        update_banner(
            ui,
            version,
            p,
            &mut restart_update,
            &mut dismiss_update,
            gutter,
        );
    }
    if restart_update {
        app.restart_for_update(ui.ctx());
    }
    if dismiss_update {
        app.dismiss_update_banner();
    }
    if dismiss_banner {
        app.banner = None;
    }
    if dismiss_error {
        app.save_error = None;
    }
    if dismiss_idle {
        app.idle_banner = None;
    }
    for task_id in dismiss_reminders {
        app.dismiss_reminder(task_id);
    }
    for task_id in snooze_reminders {
        app.snooze_reminder(task_id, now);
    }
    if undo {
        app.undo_last();
    }
    if dismiss_banner || dismiss_error {
        ui.add_space(12.0);
    }
}

fn banner_row(
    ui: &mut Ui,
    text: &str,
    action: &str,
    p: &Palette,
    dismissed: &mut bool,
    gutter: f32,
) {
    Frame::NONE
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - gutter).max(0.0));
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
                if widgets::text_button(ui, action, p.accent, true, p).clicked() {
                    *dismissed = true;
                }
            });
        });
    ui.add_space(8.0);
}

fn update_banner(
    ui: &mut Ui,
    version: &str,
    p: &Palette,
    restart: &mut bool,
    dismissed: &mut bool,
    gutter: f32,
) {
    Frame::NONE
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - gutter).max(0.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let restart_width = widgets::text_button_width(ui, "Restart now");
                let later_width = widgets::text_button_width(ui, "Later");
                let text_width =
                    (ui.available_width() - restart_width - later_width - 24.0).max(60.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_width, 44.0),
                    egui::Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "Ammolite {version} is ready to install."
                                ))
                                .font(theme::font(theme::Weight::Medium, 12.5))
                                .color(p.ink),
                            )
                            .wrap(),
                        );
                    },
                );
                if widgets::text_button(ui, "Restart now", p.accent, true, p).clicked() {
                    *restart = true;
                }
                if widgets::text_button(ui, "Later", p.accent, true, p).clicked() {
                    *dismissed = true;
                }
            });
        });
    ui.add_space(8.0);
}

fn reminder_banner(
    ui: &mut Ui,
    text: &str,
    p: &Palette,
    snoozed: &mut bool,
    dismissed: &mut bool,
    gutter: f32,
) {
    Frame::NONE
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.set_width((ui.available_width() - gutter).max(0.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let snooze_width = widgets::text_button_width(ui, "Snooze 10m");
                let dismiss_width = widgets::text_button_width(ui, "Dismiss");
                let text_width =
                    (ui.available_width() - snooze_width - dismiss_width - 24.0).max(60.0);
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
                if widgets::text_button(ui, "Snooze 10m", p.accent, true, p).clicked() {
                    *snoozed = true;
                }
                if widgets::text_button(ui, "Dismiss", p.accent, true, p).clicked() {
                    *dismissed = true;
                }
            });
        });
    ui.add_space(8.0);
}

fn top_strip_visible(view: View) -> bool {
    view != View::FocusMode
}

fn banner_right_gutter(view: View) -> f32 {
    if view == View::FocusMode {
        widgets::OVERLAY_EXIT_SIZE
    } else {
        0.0
    }
}

pub(crate) fn view_entry_transform(ui: &mut Ui, progress: f32, add_contents: impl FnOnce(&mut Ui)) {
    let offset = (1.0 - progress) * 10.0;
    ui.with_visual_transform(
        TSTransform::from_translation(Vec2::new(offset, 0.0)),
        add_contents,
    );
}

fn main_view(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    content_width: f32,
    window_width: f32,
    p: &Palette,
) {
    let progress = main_view_entry(ui.ctx());
    view_entry_transform(ui, progress, |ui| {
        main_content(ui, app, now, content_width, window_width, p, progress)
    });
}

fn main_content(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    content_width: f32,
    window_width: f32,
    p: &Palette,
    progress: f32,
) {
    if window_width >= BREAKPOINT {
        wide(ui, app, now, content_width, p, progress);
    } else {
        narrow(ui, app, now, p, progress);
    }
}

fn wide(ui: &mut Ui, app: &mut App, now: i64, content_width: f32, p: &Palette, progress: f32) {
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
                        if progress < 1.0 {
                            ui.multiply_opacity(progress);
                        }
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
                        if progress < 1.0 {
                            ui.multiply_opacity(progress);
                        }
                        console::console(ui, app, now, width, p);
                    });
            },
        );
    });
}

fn narrow(ui: &mut Ui, app: &mut App, now: i64, p: &Palette, progress: f32) {
    ScrollArea::vertical()
        .id_salt("main_scroll")
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let column_width = ui.available_width();
            ui.set_width(column_width);
            if progress < 1.0 {
                ui.multiply_opacity(progress);
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_entry_transform_keeps_child_ids_stable_across_progress() {
        let ctx = Context::default();
        let mut ids = Vec::new();
        for progress in [0.0, 0.5, 1.0] {
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    view_entry_transform(ui, progress, |ui| {
                        ids.push(ui.make_persistent_id("scroll"));
                    });
                });
            });
            output.drop_without_applying_deltas();
        }
        assert_eq!(ids[0], ids[1]);
        assert_eq!(ids[1], ids[2]);
    }

    #[test]
    fn main_entry_skips_first_launch_then_animates_after_clear() {
        let ctx = Context::default();
        assert_eq!(main_view_entry(&ctx), 1.0);
        assert_eq!(main_view_entry(&ctx), 1.0);
        clear_view_entry(&ctx, "main");
        let returned = main_view_entry(&ctx);
        assert!(returned < 1.0);
    }

    #[test]
    fn column_layout_centers_capped_column_at_breakpoint_and_above() {
        assert_eq!(column_layout(400.0, 779.0), (400.0, 0.0));
        assert_eq!(column_layout(700.0, 780.0), (560.0, 70.0));
        assert_eq!(column_layout(400.0, 780.0), (400.0, 0.0));
        assert_eq!(column_layout(900.0, 1000.0), (560.0, 170.0));
    }

    fn rendered_banner_texts(view: View, mini: bool) -> Vec<String> {
        let dir = std::env::temp_dir().join(format!(
            "ammolite-test-update-banner-{}-{view:?}-{mini}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = App::new(crate::model::Store::from_dir(dir.clone()), 1_700_000_000);
        app.view = view;
        app.mini = mini;
        app.update = crate::update::UpdateState::Ready {
            version: "0.6.0".to_owned(),
            path: dir.join("staged"),
        };
        let ctx = Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        let p = crate::theme::palette(app.state.settings.theme);
        let mut texts = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(430.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::Area::new(egui::Id::unique("update-banner-test")).show(ctx, |ui| {
                        ui.set_width(430.0);
                        banners(ui, &mut app, 1_700_000_000, &p, 0.0);
                    });
                },
            );
            let shapes: Vec<egui::Shape> = output
                .shapes
                .iter()
                .map(|clipped| clipped.shape.clone())
                .collect();
            texts = shapes_by(&shapes, |shape| match shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            });
            output.drop_without_applying_deltas();
        }
        let _ = std::fs::remove_dir_all(&dir);
        texts
    }

    fn shapes_by<T>(
        shapes: &[egui::Shape],
        mut pick: impl FnMut(&egui::Shape) -> Option<T>,
    ) -> Vec<T> {
        fn visit<T>(
            shape: &egui::Shape,
            pick: &mut impl FnMut(&egui::Shape) -> Option<T>,
            out: &mut Vec<T>,
        ) {
            match shape {
                egui::Shape::Vec(children) => {
                    for child in children {
                        visit(child, pick, out);
                    }
                }
                other => {
                    if let Some(value) = pick(other) {
                        out.push(value);
                    }
                }
            }
        }
        let mut out = Vec::new();
        for shape in shapes {
            visit(shape, &mut pick, &mut out);
        }
        out
    }

    #[test]
    fn update_banner_shows_in_regular_views_but_not_focus_or_mini() {
        for view in [
            View::Main,
            View::Plan,
            View::TaskDetails,
            View::Stats,
            View::Settings,
        ] {
            let texts = rendered_banner_texts(view, false);
            for expected in [
                "Ammolite 0.6.0 is ready to install.",
                "Restart now",
                "Later",
            ] {
                assert!(
                    texts.iter().any(|text| text == expected),
                    "missing {expected:?} for {view:?} in {texts:?}"
                );
            }
        }
        for texts in [
            rendered_banner_texts(View::FocusMode, false),
            rendered_banner_texts(View::Main, true),
        ] {
            assert!(
                !texts.iter().any(|text| text.contains("ready to install")),
                "{texts:?}"
            );
        }
    }

    #[test]
    fn focus_hides_top_strip_and_reserves_banner_gutter() {
        assert!(!top_strip_visible(View::FocusMode));
        assert_eq!(banner_right_gutter(View::FocusMode), 44.0);
        for view in [
            View::Main,
            View::Plan,
            View::Stats,
            View::Settings,
            View::TaskDetails,
        ] {
            assert!(top_strip_visible(view));
            assert_eq!(banner_right_gutter(view), 0.0);
        }
        for width in [360.0, 430.0] {
            let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(width, 760.0));
            let exit = widgets::overlay_exit_rect(window);
            assert_eq!(exit.width(), 44.0);
            assert_eq!(exit.height(), 44.0);
            assert!(exit.left() >= width - 20.0 - 44.0);
            assert_eq!(exit.right(), width);
            assert_eq!(exit.top(), 0.0);
        }
    }
}
