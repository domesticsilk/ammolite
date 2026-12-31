use std::sync::Arc;

use egui::scroll_area::ScrollBarVisibility;
use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, Context, CornerRadius, CursorIcon, Frame, Galley, Label, Layout,
    Margin, Order, Painter, Pos2, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo,
};

use crate::app::{count_label, App, Focus, PomodoroSetting, TransferStatus};
use crate::model::{
    today_key, AppFont, Theme, ThemeFilter, TimerDesign, UI_SCALE_DEFAULT_PERCENT,
    UI_SCALE_MAX_PERCENT, UI_SCALE_MIN_PERCENT,
};
use crate::theme::{font, mono, preview_font, Palette, Weight};
use crate::timer::fmt_total;
use crate::ui::{column_layout, dial, view_entry, widgets};
use crate::update::{self, UpdateState};

pub fn settings(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    available_width: f32,
    window_width: f32,
    p: &Palette,
) {
    if available_width <= 0.0 {
        return;
    }
    let ctx = ui.ctx().clone();
    let progress = view_entry(&ctx, "settings");

    crate::ui::view_entry_transform(ui, progress, |ui| {
        settings_scroll(ui, app, now, window_width, p, progress)
    });
}

fn settings_scroll(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    window_width: f32,
    p: &Palette,
    progress: f32,
) {
    ScrollArea::vertical()
        .id_salt("settings_scroll")
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if progress < 1.0 {
                ui.multiply_opacity(progress);
            }
            let (column_width, left_pad) = column_layout(ui.available_width(), window_width);
            if left_pad > 0.0 {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(left_pad);
                    ui.vertical(|ui| {
                        ui.set_width(column_width);
                        content(ui, app, now, column_width, p);
                    });
                });
            } else {
                ui.set_width(column_width);
                content(ui, app, now, column_width, p);
            }
        });
}

fn content(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    ui.spacing_mut().item_spacing.y = 0.0;
    header(ui, app, width, p);
    rule(ui, width, p);
    section(ui, "Appearance", p, |ui| {
        field(ui, "Theme", "124 palettes, light and dark.", p);
        appearance_picker(ui, app, width, p);
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Interface scale",
            "Ctrl + and Ctrl - work anywhere. Ctrl 0 resets.",
            p,
            |ui, control_w| scale_stepper(ui, app, control_w, p),
        );
        row_sep(ui, width, p);
        field(
            ui,
            "App font",
            "Labels and task titles. Clocks and numbers stay Spline Sans Mono.",
            p,
        );
        font_picker(ui, app, width, p);
        row_sep(ui, width, p);
        field(ui, "Timer design", "Clock face on the Main console.", p);
        timer_design_picker(ui, app, width, p);
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Motion",
            "Reduced switches instantly.",
            p,
            |ui, control_w| motion_track(ui, app, control_w, p),
        );
    });
    rule(ui, width, p);
    section(ui, "Timer", p, |ui| {
        field(
            ui,
            "Daily goal",
            "Half-hour steps, or pick a preset. Off hides it everywhere.",
            p,
        );
        goal_stepper(ui, app, now, p);
        row_sep(ui, width, p);
        field(
            ui,
            "Intervals",
            "Applies to idle timers and the next phase.",
            p,
        );
        pomodoro_rows(ui, app, p);
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Auto-start breaks",
            "When a work session finishes.",
            p,
            |ui, control_w| {
                toggle_track(
                    ui,
                    app,
                    app.state.settings.auto_start_breaks,
                    Focus::SettingsAutoBreaks,
                    control_w,
                    p,
                    App::set_auto_start_breaks,
                )
            },
        );
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Auto-start focus",
            "When a break finishes, if the task is still open.",
            p,
            |ui, control_w| {
                toggle_track(
                    ui,
                    app,
                    app.state.settings.auto_start_focus,
                    Focus::SettingsAutoFocus,
                    control_w,
                    p,
                    App::set_auto_start_focus,
                )
            },
        );
    });
    rule(ui, width, p);
    section(ui, "Alerts", p, |ui| {
        row(
            ui,
            width,
            "Sound",
            "A short chime when a phase ends.",
            p,
            |ui, control_w| sound_track(ui, app, control_w, p),
        );
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Notifications",
            "System notification when a phase ends.",
            p,
            |ui, control_w| notifications_track(ui, app, control_w, p),
        );
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Idle pause",
            "After 5 minutes without input. Idle time is not logged.",
            p,
            |ui, control_w| idle_track(ui, app, control_w, p),
        );
    });
    rule(ui, width, p);
    section(ui, "System", p, |ui| {
        row(
            ui,
            width,
            "Close to tray",
            "Timer and reminders keep running.",
            p,
            |ui, control_w| {
                toggle_track(
                    ui,
                    app,
                    app.state.settings.close_to_tray,
                    Focus::SettingsCloseToTray,
                    control_w,
                    p,
                    App::set_close_to_tray,
                )
            },
        );
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Launch at login",
            "Start in the background when you sign in.",
            p,
            |ui, control_w| {
                toggle_track(
                    ui,
                    app,
                    app.state.settings.launch_at_login,
                    Focus::SettingsAutostart,
                    control_w,
                    p,
                    App::set_launch_at_login,
                )
            },
        );
        if let Some(err) = app.autostart_error.clone() {
            ui.add_space(8.0);
            ui.add(
                Label::new(
                    RichText::new(err)
                        .font(font(Weight::Medium, 12.5))
                        .color(p.danger),
                )
                .wrap(),
            );
        }
        row_sep(ui, width, p);
        row(
            ui,
            width,
            "Automatic updates",
            "Download new releases in the background.",
            p,
            |ui, control_w| {
                toggle_track(
                    ui,
                    app,
                    app.state.settings.auto_check_updates,
                    Focus::SettingsAutoUpdate,
                    control_w,
                    p,
                    App::set_auto_check_updates,
                )
            },
        );
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.add(Label::new(
                RichText::new(format!("Version {}", update::CURRENT_VERSION))
                    .font(mono(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            ));
            let busy = app.update.is_busy() || matches!(app.update, UpdateState::Ready { .. });
            let check_focused = app.focus == Focus::SettingsCheckNow;
            let response = widgets::button(ui, "Check now", widgets::Kind::Secondary, !busy, p);
            let check_rect = response.rect;
            let check_clicked = response.clicked();
            if check_focused {
                app.reveal_focus(ui, check_rect);
            }
            if check_clicked {
                app.check_now(ui.ctx());
                app.focus = Focus::SettingsCheckNow;
            }
        });
        ui.add_space(8.0);
        let status = app.update.status_text();
        let status_color = match &app.update {
            UpdateState::Error(_) => p.danger,
            UpdateState::Ready { .. } => p.ink,
            _ => p.ink_muted,
        };
        ui.add(
            Label::new(
                RichText::new(status)
                    .font(font(Weight::Medium, 12.5))
                    .color(status_color),
            )
            .wrap(),
        );
        if app.update.ready().is_some() {
            ui.add_space(12.0);
            let restart_focused = app.focus == Focus::SettingsRestartNow;
            let response = widgets::button(ui, "Restart now", widgets::Kind::Primary, true, p);
            let restart_rect = response.rect;
            let restart_clicked = response.clicked();
            if restart_focused {
                app.reveal_focus(ui, restart_rect);
            }
            if restart_clicked {
                app.focus = Focus::SettingsRestartNow;
                app.restart_for_update(ui.ctx());
            }
        }
    });
    rule(ui, width, p);
    section(ui, "Data", p, |ui| {
        field(ui, "Save location", "state.json in this folder.", p);
        save_location(ui, app, now, width, p);
        row_sep(ui, width, p);
        field(
            ui,
            "Export and import",
            "One JSON file. Import backs up current data first and needs the timer stopped.",
            p,
        );
        transfer_controls(ui, app, now, width, p);
    });
    ui.add(
        Label::new(
            RichText::new("Esc returns to the timer.")
                .font(font(Weight::Medium, 12.0))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(20.0);
}

fn header(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let focused = app.focus == Focus::SettingsBack;
    let mut back_rect = None;
    let mut back_clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(width, 48.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(Label::new(
                RichText::new("Settings")
                    .font(font(Weight::Semibold, 24.0))
                    .color(p.ink),
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let response = widgets::text_button(ui, "Back", p.ink, true, p);
                back_rect = Some(response.rect);
                back_clicked = response.clicked();
            });
        },
    );
    if focused {
        if let Some(rect) = back_rect {
            app.reveal_focus(ui, rect);
        }
    }
    if back_clicked {
        app.close_settings();
    }
}

fn rule(ui: &mut Ui, width: f32, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.line);
}

fn section(ui: &mut Ui, title: &str, p: &Palette, add_contents: impl FnOnce(&mut Ui)) {
    ui.add_space(24.0);
    ui.add(Label::new(
        RichText::new(title)
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(8.0);
    add_contents(ui);
    ui.add_space(24.0);
}

/// Header for a full-width control (pickers, steppers with presets):
/// label, one muted description line, then the control below.
fn field(ui: &mut Ui, label: &str, description: &str, p: &Palette) {
    ui.add(Label::new(
        RichText::new(label)
            .font(font(Weight::Medium, 15.0))
            .color(p.ink),
    ));
    ui.add_space(2.0);
    ui.add(
        Label::new(
            RichText::new(description)
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(10.0);
}

/// Shared control column width for compact rows, so every track and
/// stepper in Settings aligns on the same right edge.
const CONTROL_WIDTH: f32 = 216.0;
/// Below this content width the label stacks above the control instead
/// of squeezing the description column.
const ROW_STACK_BELOW: f32 = 500.0;

/// One compact settings row: label and description on the left, the
/// control in the shared right column. Stacks at narrow widths.
fn row(
    ui: &mut Ui,
    width: f32,
    label: &str,
    description: &str,
    p: &Palette,
    control: impl FnOnce(&mut Ui, f32),
) {
    if width >= ROW_STACK_BELOW {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let text_w = width - CONTROL_WIDTH - 24.0;
            ui.allocate_ui_with_layout(
                Vec2::new(text_w, 48.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(text_w);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(
                        Label::new(
                            RichText::new(label)
                                .font(font(Weight::Medium, 15.0))
                                .color(p.ink),
                        )
                        .wrap(),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        Label::new(
                            RichText::new(description)
                                .font(font(Weight::Medium, 12.5))
                                .color(p.ink_muted),
                        )
                        .wrap(),
                    );
                },
            );
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.set_width(CONTROL_WIDTH);
                ui.spacing_mut().item_spacing.y = 0.0;
                control(ui, CONTROL_WIDTH);
            });
        });
    } else {
        field(ui, label, description, p);
        control(ui, width);
    }
}

/// Hairline between rows inside a section.
fn row_sep(ui: &mut Ui, width: f32, p: &Palette) {
    ui.add_space(16.0);
    rule(ui, width, p);
    ui.add_space(16.0);
}

const THEME_ROW_HEIGHT: f32 = 44.0;
const THEME_ROW_GAP: f32 = 6.0;
const THEME_POPUP_PAD: f32 = 12.0;
const THEME_POPUP_GAP: f32 = 8.0;
const THEME_POPUP_MAX_ROWS: usize = 6;

fn appearance_picker(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let rect = theme_trigger(ui, app, width, p);
    if app.theme_picker.open {
        theme_popup(ui.ctx(), app, rect, p);
    }
}

fn paint_swatch(painter: &Painter, rect: Rect, palette: &Palette) {
    let radius = CornerRadius::same(widgets::CORNER);
    painter.rect_filled(rect, radius, palette.bg);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, palette.line),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(rect.width() * 0.2);
    let bar_h = (inner.height() * 0.2).clamp(1.5, 3.0);
    let gap = bar_h * 0.7;
    let total = bar_h * 3.0 + gap * 2.0;
    let top = inner.center().y - total / 2.0;
    for (index, color) in [palette.accent, palette.rest, palette.ink]
        .into_iter()
        .enumerate()
    {
        let y = top + index as f32 * (bar_h + gap);
        let bar = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), bar_h));
        painter.rect_filled(bar, CornerRadius::same(1), color);
    }
}

fn single_line(
    ui: &Ui,
    text: &str,
    font_id: egui::FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font_id, color, width.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

fn theme_trigger(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) -> Rect {
    let focused = app.focus == Focus::SettingsTheme;
    let open = app.theme_picker.open;
    let theme = app.state.settings.theme;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let radius = CornerRadius::same(widgets::CORNER);
    painter.rect_filled(rect, radius, p.surface);
    let border_t = if open { 1.0 } else { hover_t.max(press_t) };
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, widgets::mix(p.line, p.ink_muted, border_t)),
        StrokeKind::Inside,
    );

    let swatch = Rect::from_min_size(
        Pos2::new(rect.left() + 12.0, rect.center().y - 14.0),
        Vec2::splat(28.0),
    );
    paint_swatch(painter, swatch, p);

    let text_x = swatch.right() + 10.0;
    let chevron_x = rect.right() - 20.0;
    let text_width = (chevron_x - 14.0 - text_x).max(1.0);
    let galley = single_line(
        ui,
        theme.label(),
        font(Weight::Semibold, 15.0),
        p.ink,
        text_width,
    );
    painter.galley(
        Pos2::new(text_x, rect.center().y - galley.size().y / 2.0),
        galley,
        p.ink,
    );

    let cy = rect.center().y;
    let stroke = Stroke::new(1.5, p.ink_muted);
    let points = if open {
        [
            Pos2::new(chevron_x - 5.0, cy + 2.5),
            Pos2::new(chevron_x, cy - 3.0),
            Pos2::new(chevron_x + 5.0, cy + 2.5),
        ]
    } else {
        [
            Pos2::new(chevron_x - 5.0, cy - 2.5),
            Pos2::new(chevron_x, cy + 3.0),
            Pos2::new(chevron_x + 5.0, cy - 2.5),
        ]
    };
    painter.line_segment([points[0], points[1]], stroke);
    painter.line_segment([points[1], points[2]], stroke);

    let a11y = format!("Theme: {}", theme.label());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &a11y));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let clicked = response.clicked();
    if focused {
        app.reveal_focus(ui, rect);
    }
    if clicked {
        app.focus = Focus::SettingsTheme;
        if open {
            app.close_theme_picker(ui.ctx());
        } else {
            app.open_theme_picker(ui.ctx());
        }
    }
    rect
}

fn filter_button(
    ui: &mut Ui,
    label: &str,
    active: bool,
    width: f32,
    p: &Palette,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, THEME_ROW_HEIGHT), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let radius = CornerRadius::same(widgets::CORNER);
    let text_color = if active {
        let fill = crate::motion::mix_state(
            p.ink,
            widgets::mix(p.ink, p.bg, 0.08),
            widgets::mix(p.ink, p.bg, 0.18),
            hover_t,
            press_t,
        );
        painter.rect_filled(rect, radius, fill);
        p.bg
    } else {
        let t = hover_t.max(press_t);
        if t > 0.0 {
            painter.rect_filled(rect, radius, widgets::mix(p.surface, p.bg, t));
        }
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, widgets::mix(p.line, p.ink_muted, hover_t)),
            StrokeKind::Inside,
        );
        crate::motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t)
    };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font(
            if active {
                Weight::Semibold
            } else {
                Weight::Medium
            },
            13.5,
        ),
        text_color,
    );
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, active, label));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn theme_row(
    ui: &mut Ui,
    theme: Theme,
    current: bool,
    highlighted: bool,
    width: f32,
    p: &Palette,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, THEME_ROW_HEIGHT), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let radius = CornerRadius::same(widgets::CORNER);
    let state_t = hover_t.max(press_t);
    let text_color = if highlighted {
        let fill = crate::motion::mix_state(
            p.ink,
            widgets::mix(p.ink, p.bg, 0.08),
            widgets::mix(p.ink, p.bg, 0.18),
            hover_t,
            press_t,
        );
        painter.rect_filled(rect, radius, fill);
        p.bg
    } else if current {
        painter.rect(
            rect,
            radius,
            p.bg,
            Stroke::new(1.0, widgets::mix(p.line, p.ink_muted, state_t)),
            StrokeKind::Inside,
        );
        let bar = Rect::from_min_size(
            Pos2::new(rect.left() + 3.0, rect.top() + 9.0),
            Vec2::new(2.0, rect.height() - 18.0),
        );
        painter.rect_filled(bar, CornerRadius::same(1), p.accent);
        p.ink
    } else {
        if state_t > 0.0 {
            painter.rect_filled(rect, radius, widgets::mix(p.surface, p.bg, state_t));
            painter.rect_stroke(rect, radius, Stroke::new(1.0, p.line), StrokeKind::Inside);
        }
        p.ink
    };

    let swatch = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, rect.center().y - 10.0),
        Vec2::splat(20.0),
    );
    paint_swatch(painter, swatch, &crate::theme::palette(theme));

    let text_x = swatch.right() + 8.0;
    let text_width = (rect.right() - 18.0 - text_x).max(1.0);
    let weight = if current || highlighted {
        Weight::Semibold
    } else {
        Weight::Medium
    };
    let galley = single_line(
        ui,
        theme.label(),
        font(weight, 13.0),
        text_color,
        text_width,
    );
    painter.galley(
        Pos2::new(text_x, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );

    if current {
        let cx = rect.right() - 12.0;
        let cy = rect.center().y;
        let stroke_color = if highlighted { p.bg } else { p.ink };
        let stroke = Stroke::new(1.5, stroke_color);
        painter.line_segment(
            [Pos2::new(cx - 4.5, cy), Pos2::new(cx - 1.0, cy + 3.5)],
            stroke,
        );
        painter.line_segment(
            [Pos2::new(cx - 1.0, cy + 3.5), Pos2::new(cx + 4.5, cy - 3.5)],
            stroke,
        );
    }
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, current, theme.label()));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn theme_popup(ctx: &Context, app: &mut App, anchor: Rect, p: &Palette) {
    let outer_width = anchor.width();
    let inner_width = (outer_width - THEME_POPUP_PAD * 2.0).max(120.0);
    let content_rect = ctx.content_rect();
    let pos = Pos2::new(anchor.left(), anchor.bottom() + 6.0);
    let available = (content_rect.bottom() - 12.0 - pos.y).max(0.0);
    let chrome = THEME_POPUP_PAD * 2.0
        + THEME_ROW_HEIGHT
        + THEME_POPUP_GAP
        + THEME_ROW_HEIGHT
        + THEME_POPUP_GAP;
    let list_space = (available - chrome).max(THEME_ROW_HEIGHT);
    let max_rows = (((list_space + THEME_ROW_GAP) / (THEME_ROW_HEIGHT + THEME_ROW_GAP)).floor()
        as usize)
        .clamp(1, THEME_POPUP_MAX_ROWS);

    egui::Area::new(egui::Id::unique("ammolite_theme_picker"))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .constrain_to(content_rect)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(p.surface)
                .stroke(Stroke::new(1.0, p.line))
                .corner_radius(widgets::CORNER)
                .inner_margin(Margin::same(THEME_POPUP_PAD as i8))
                .show(ui, |ui| {
                    ui.set_width(inner_width);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    let pending_focus = app.theme_picker.search_focus_pending;
                    let search_output = ui
                        .allocate_ui_with_layout(
                            Vec2::new(inner_width, THEME_ROW_HEIGHT),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                egui::TextEdit::singleline(&mut app.theme_picker.query)
                                    .id(crate::app::theme_search_id())
                                    .hint_text(
                                        RichText::new("Search themes…")
                                            .font(font(Weight::Medium, 14.0))
                                            .color(p.ink_muted),
                                    )
                                    .font(font(Weight::Medium, 14.0))
                                    .text_color(p.ink)
                                    .align(Align2::LEFT_CENTER)
                                    // Tab cycles the theme filter; stop egui focus navigation from taking the search field.
                                    .lock_focus(true)
                                    .frame(
                                        Frame::NONE
                                            .fill(p.bg)
                                            .stroke(Stroke::new(1.0, p.line))
                                            .corner_radius(widgets::CORNER)
                                            .inner_margin(Margin::symmetric(10, 11)),
                                    )
                                    .desired_width(inner_width)
                                    .min_size(Vec2::new(inner_width, THEME_ROW_HEIGHT))
                                    .show(ui)
                            },
                        )
                        .inner;
                    let search_rect = search_output.response.rect;
                    let search_response = search_output.response.response;
                    if search_response.has_focus() {
                        ui.painter().rect_stroke(
                            search_rect,
                            CornerRadius::same(widgets::CORNER),
                            Stroke::new(1.0, p.ink_muted),
                            StrokeKind::Inside,
                        );
                    }
                    if pending_focus {
                        search_response.request_focus();
                        if !ui.is_sizing_pass() || search_response.has_focus() {
                            app.theme_picker.search_focus_pending = false;
                        }
                    }
                    if search_response.changed() {
                        app.theme_picker.sync_highlight(app.state.settings.theme);
                        app.theme_picker.scroll_to_highlight = true;
                    }

                    ui.add_space(THEME_POPUP_GAP);
                    let current_filter = app.theme_picker.filter;
                    let mut chosen_filter = None;
                    ui.allocate_ui_with_layout(
                        Vec2::new(inner_width, THEME_ROW_HEIGHT),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let filter_width = (inner_width - 12.0) / 3.0;
                            for filter in ThemeFilter::ALL {
                                let response = filter_button(
                                    ui,
                                    filter.label(),
                                    filter == current_filter,
                                    filter_width,
                                    p,
                                );
                                if response.clicked() {
                                    chosen_filter = Some(filter);
                                }
                            }
                        },
                    );
                    if let Some(filter) = chosen_filter {
                        app.theme_picker.search_focus_pending = true;
                        app.set_theme_filter(filter);
                    }

                    ui.add_space(THEME_POPUP_GAP);
                    let results = app.theme_picker.results();
                    let total_rows = results.len().div_ceil(2);
                    let visible_rows = total_rows.clamp(1, max_rows);
                    let list_height = if results.is_empty() {
                        THEME_ROW_HEIGHT
                    } else {
                        visible_rows as f32 * THEME_ROW_HEIGHT
                            + visible_rows.saturating_sub(1) as f32 * THEME_ROW_GAP
                    };
                    let scroll_to = app.theme_picker.scroll_to_highlight;
                    let highlight = app.theme_picker.highlight;
                    let selected_theme = app.state.settings.theme;
                    let mut chosen_theme = None;
                    let mut scrolled = false;

                    ui.allocate_ui_with_layout(
                        Vec2::new(inner_width, list_height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("theme_picker_list")
                                .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                                .max_height(list_height)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.set_width(inner_width);
                                    ui.spacing_mut().item_spacing.y = THEME_ROW_GAP;
                                    if results.is_empty() {
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::new(inner_width, THEME_ROW_HEIGHT),
                                            Sense::hover(),
                                        );
                                        ui.painter().text(
                                            Pos2::new(rect.left() + 6.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            "No themes match.",
                                            font(Weight::Medium, 13.5),
                                            p.ink_muted,
                                        );
                                        return;
                                    }
                                    let column_gap = 8.0;
                                    let column_width = (inner_width - column_gap) / 2.0;
                                    for row in 0..total_rows {
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(inner_width, THEME_ROW_HEIGHT),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.spacing_mut().item_spacing.x = column_gap;
                                                for column in 0..2 {
                                                    let Some(theme) =
                                                        results.get(row * 2 + column).copied()
                                                    else {
                                                        continue;
                                                    };
                                                    let response = theme_row(
                                                        ui,
                                                        theme,
                                                        theme == selected_theme,
                                                        highlight == Some(theme),
                                                        column_width,
                                                        p,
                                                    );
                                                    if response.clicked() {
                                                        chosen_theme = Some(theme);
                                                    }
                                                    if highlight == Some(theme) && scroll_to {
                                                        response.scroll_to_me(Some(Align::Center));
                                                        scrolled = true;
                                                    }
                                                }
                                            },
                                        );
                                    }
                                });
                        },
                    );

                    if let Some(theme) = chosen_theme {
                        app.theme_picker.highlight = Some(theme);
                        app.theme_picker.search_focus_pending = true;
                        app.set_theme(theme);
                    }
                    if scroll_to && (scrolled || results.is_empty() || highlight.is_none()) {
                        app.theme_picker.scroll_to_highlight = false;
                    }
                });
        });
}

fn scale_stepper(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let percent = app.state.settings.ui_scale_percent;
    let focused = app.focus == Focus::SettingsScale;
    let height = 48.0;
    let cell = 52.0;
    // allocate_space, not a hover-sense allocation: a registered hover rect
    // over the whole stepper would win hit-testing over the cell interacts.
    let (_, rect) = ui.allocate_space(Vec2::new(width, height));
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );
    let minus_rect = Rect::from_min_size(rect.min, Vec2::new(cell, height));
    let plus_rect = Rect::from_min_size(
        Pos2::new(rect.right() - cell, rect.top()),
        Vec2::new(cell, height),
    );
    for divider_x in [minus_rect.right(), plus_rect.left()] {
        painter.line_segment(
            [
                Pos2::new(divider_x, rect.top()),
                Pos2::new(divider_x, rect.bottom()),
            ],
            Stroke::new(1.0, p.line),
        );
    }
    let mut step = None;
    for (cell_rect, glyph, enabled, delta, label) in [
        (
            minus_rect,
            "−",
            percent > UI_SCALE_MIN_PERCENT,
            -1,
            "Decrease interface scale",
        ),
        (
            plus_rect,
            "+",
            percent < UI_SCALE_MAX_PERCENT,
            1,
            "Increase interface scale",
        ),
    ] {
        let response = ui.interact(
            cell_rect,
            ui.scope_id().with(label),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if enabled && response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            painter.rect_filled(cell_rect.shrink(1.0), CornerRadius::same(1), p.surface);
        }
        painter.text(
            cell_rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            font(Weight::Semibold, 17.0),
            if enabled { p.ink } else { p.ink_muted },
        );
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
        if enabled && response.clicked() {
            step = Some(delta);
        }
    }
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("{percent}%"),
        mono(Weight::Semibold, 15.0),
        p.ink,
    );
    if focused {
        app.reveal_focus(ui, rect);
        painter.rect_stroke(
            rect,
            CornerRadius::same(widgets::CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
    }
    if let Some(delta) = step {
        app.step_ui_scale(delta);
        app.focus = Focus::SettingsScale;
    }
    if percent != UI_SCALE_DEFAULT_PERCENT {
        ui.add_space(4.0);
        let (reset_rect, response) =
            ui.allocate_exact_size(Vec2::new(160.0_f32.min(width), 44.0), Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().text(
            Pos2::new(reset_rect.left(), reset_rect.center().y),
            Align2::LEFT_CENTER,
            "Reset to 100%",
            font(Weight::Semibold, 13.5),
            p.accent,
        );
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Button, true, "Reset interface scale to 100%")
        });
        if response.clicked() {
            app.reset_ui_scale();
            app.focus = Focus::SettingsScale;
        }
    }
}

fn font_picker(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let current = app.state.settings.app_font;
    let focused = app.focus == Focus::SettingsFont;
    let pad_x = 12.0_f32;
    let pad_y = 10.0_f32;
    let check_slot = 24.0_f32;
    let text_w = (width - pad_x * 2.0 - check_slot).max(60.0);
    let sample = "Deep work, one task at a time.";

    let mut chosen = None;
    let start_pos = ui.cursor().min;
    let mut y = start_pos.y;
    for (index, candidate) in AppFont::ALL.into_iter().enumerate() {
        let selected = candidate == current;
        let label_galley = ui.painter().layout(
            candidate.label().to_owned(),
            preview_font(candidate, Weight::Semibold, 16.0),
            p.ink,
            text_w,
        );
        let sample_galley = ui.painter().layout(
            sample.to_owned(),
            preview_font(candidate, Weight::Regular, 13.0),
            p.ink_muted,
            text_w,
        );
        let desc_galley = ui.painter().layout(
            candidate.description().to_owned(),
            font(Weight::Medium, 12.5),
            p.ink_muted,
            text_w,
        );
        let text_h =
            label_galley.size().y + 2.0 + sample_galley.size().y + 2.0 + desc_galley.size().y;
        let row_h = (text_h + pad_y * 2.0).max(72.0);
        let (row_rect, response) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let painter = ui.painter();
        let bg_fill = if selected {
            p.surface
        } else if response.hovered() {
            widgets::mix(p.bg, p.surface, 0.7)
        } else {
            p.bg
        };
        painter.rect_filled(row_rect, 0.0, bg_fill);
        if index > 0 {
            painter.line_segment(
                [
                    Pos2::new(row_rect.left(), row_rect.top()),
                    Pos2::new(row_rect.right(), row_rect.top()),
                ],
                Stroke::new(1.0, p.line),
            );
        }
        if selected {
            let bar_h = (row_h - 20.0).max(20.0);
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(row_rect.left() + 1.0, row_rect.center().y - bar_h * 0.5),
                    Vec2::new(2.0, bar_h),
                ),
                0.0,
                p.accent,
            );
        }
        let text_x = row_rect.left() + pad_x;
        let mut text_y = row_rect.center().y - text_h * 0.5;
        painter.galley(Pos2::new(text_x, text_y), label_galley.clone(), p.ink);
        text_y += label_galley.size().y + 2.0;
        painter.galley(
            Pos2::new(text_x, text_y),
            sample_galley.clone(),
            p.ink_muted,
        );
        text_y += sample_galley.size().y + 2.0;
        painter.galley(Pos2::new(text_x, text_y), desc_galley, p.ink_muted);

        if selected {
            let check = Pos2::new(row_rect.right() - 18.0, row_rect.center().y);
            let stroke = Stroke::new(1.8, p.ink);
            painter.line_segment(
                [
                    Pos2::new(check.x - 4.5, check.y + 0.2),
                    Pos2::new(check.x - 1.2, check.y + 3.5),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(check.x - 1.2, check.y + 3.5),
                    Pos2::new(check.x + 4.8, check.y - 3.5),
                ],
                stroke,
            );
        }
        let spoken = format!("{}, {}", candidate.label(), candidate.description());
        response.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, true, selected, spoken.clone())
        });
        if response.clicked() {
            chosen = Some(candidate);
        }
        y = row_rect.bottom();
    }

    let picker_rect = Rect::from_min_max(start_pos, Pos2::new(start_pos.x + width, y));
    ui.painter().rect_stroke(
        picker_rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );
    if focused {
        app.reveal_focus(ui, picker_rect);
        ui.painter().rect_stroke(
            picker_rect,
            CornerRadius::same(widgets::CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
    }
    if let Some(candidate) = chosen {
        app.set_app_font(candidate);
        app.focus = Focus::SettingsFont;
    }
}

fn motion_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let reduced = app.state.settings.reduced_motion;
    let focused = app.focus == Focus::SettingsMotion;
    let (rect, chosen) =
        widgets::segmented_track(ui, width, &[("Full", !reduced), ("Reduced", reduced)], p);
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_reduced_motion(index == 1);
        app.focus = Focus::SettingsMotion;
    }
}

fn timer_design_picker(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let current = app.state.settings.timer_design;
    let focused = app.focus == Focus::SettingsTimerDesign;
    let preview = dial::preview_timer();
    let preview_w = 76.0_f32;
    let preview_h = 52.0_f32;
    let pad_x = 12.0_f32;
    let pad_y = 10.0_f32;
    let gap_x = 12.0_f32;
    let check_slot = 24.0_f32;
    let text_w = (width - pad_x * 2.0 - preview_w - gap_x - check_slot).max(60.0);

    let mut chosen = None;
    let start_pos = ui.cursor().min;
    let mut y = start_pos.y;
    for (index, design) in TimerDesign::ALL.into_iter().enumerate() {
        let selected = design == current;
        let label_weight = if selected {
            Weight::Semibold
        } else {
            Weight::Medium
        };
        let label_galley = ui.painter().layout(
            design.label().to_owned(),
            font(label_weight, 15.0),
            p.ink,
            text_w,
        );
        let desc_galley = ui.painter().layout(
            design.description().to_owned(),
            font(Weight::Medium, 12.5),
            p.ink_muted,
            text_w,
        );
        let text_h = label_galley.size().y + 2.0 + desc_galley.size().y;
        let row_h = (text_h.max(preview_h) + pad_y * 2.0).max(68.0);
        let (row_rect, response) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let painter = ui.painter();
        let bg_fill = if selected {
            p.surface
        } else if response.hovered() {
            widgets::mix(p.bg, p.surface, 0.7)
        } else {
            p.bg
        };
        painter.rect_filled(row_rect, 0.0, bg_fill);
        if index > 0 {
            painter.line_segment(
                [
                    Pos2::new(row_rect.left(), row_rect.top()),
                    Pos2::new(row_rect.right(), row_rect.top()),
                ],
                Stroke::new(1.0, p.line),
            );
        }
        if selected {
            let bar_h = (row_h - 20.0).max(20.0);
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(row_rect.left() + 1.0, row_rect.center().y - bar_h * 0.5),
                    Vec2::new(2.0, bar_h),
                ),
                0.0,
                p.accent,
            );
        }

        let preview_rect = Rect::from_min_size(
            Pos2::new(
                row_rect.left() + pad_x,
                row_rect.center().y - preview_h * 0.5,
            ),
            Vec2::new(preview_w, preview_h),
        );
        painter.rect_filled(preview_rect, CornerRadius::same(2), p.bg);
        painter.rect_stroke(
            preview_rect,
            CornerRadius::same(2),
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
        dial::preview_face(ui, preview_rect, design, &preview, dial::PREVIEW_NOW, p);

        let text_x = preview_rect.right() + gap_x;
        let text_top = row_rect.center().y - text_h * 0.5;
        painter.galley(Pos2::new(text_x, text_top), label_galley.clone(), p.ink);
        painter.galley(
            Pos2::new(text_x, text_top + label_galley.size().y + 2.0),
            desc_galley,
            p.ink_muted,
        );

        if selected {
            let check = Pos2::new(row_rect.right() - 18.0, row_rect.center().y);
            let stroke = Stroke::new(1.8, p.ink);
            painter.line_segment(
                [
                    Pos2::new(check.x - 4.5, check.y + 0.2),
                    Pos2::new(check.x - 1.2, check.y + 3.5),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(check.x - 1.2, check.y + 3.5),
                    Pos2::new(check.x + 4.8, check.y - 3.5),
                ],
                stroke,
            );
        }

        let spoken = format!("{}, {}", design.label(), design.description());
        response.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, true, selected, spoken.clone())
        });
        if response.clicked() {
            chosen = Some(design);
        }
        y = row_rect.bottom();
    }

    let picker_rect = Rect::from_min_max(start_pos, Pos2::new(start_pos.x + width, y));
    ui.painter().rect_stroke(
        picker_rect,
        CornerRadius::same(2),
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );
    if focused {
        app.reveal_focus(ui, picker_rect);
        ui.painter().rect_stroke(
            picker_rect,
            CornerRadius::same(2),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
    }
    if let Some(design) = chosen {
        app.set_timer_design(design);
        app.focus = Focus::SettingsTimerDesign;
    }
}

fn sound_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let sound = app.state.settings.sound;
    let focused = app.focus == Focus::SettingsSound;
    let (rect, chosen) = widgets::segmented_track(ui, width, &[("On", sound), ("Off", !sound)], p);
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_sound(index == 0);
        app.focus = Focus::SettingsSound;
    }
}

fn notifications_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let notifications = app.state.settings.notifications;
    let focused = app.focus == Focus::SettingsNotifications;
    let (rect, chosen) = widgets::segmented_track(
        ui,
        width,
        &[("On", notifications), ("Off", !notifications)],
        p,
    );
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_notifications(index == 0);
        app.focus = Focus::SettingsNotifications;
    }
}

fn idle_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let idle = app.state.settings.idle_pause;
    let focused = app.focus == Focus::SettingsIdle;
    let (rect, chosen) = widgets::segmented_track(ui, width, &[("On", idle), ("Off", !idle)], p);
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_idle_pause(index == 0);
        app.focus = Focus::SettingsIdle;
    }
}

fn toggle_track(
    ui: &mut Ui,
    app: &mut App,
    value: bool,
    focus: Focus,
    width: f32,
    p: &Palette,
    apply: fn(&mut App, bool),
) {
    let (rect, chosen) = widgets::segmented_track(ui, width, &[("On", value), ("Off", !value)], p);
    if app.focus == focus {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        apply(app, index == 0);
        app.focus = focus;
    }
}

fn pomodoro_rows(ui: &mut Ui, app: &mut App, p: &Palette) {
    use crate::timer::{
        POMODORO_CYCLE_MAX, POMODORO_CYCLE_MIN, POMODORO_LONG_MAX_MINS, POMODORO_LONG_MIN_MINS,
        POMODORO_SHORT_MAX_MINS, POMODORO_SHORT_MIN_MINS, POMODORO_WORK_MAX_MINS,
        POMODORO_WORK_MIN_MINS,
    };
    let rows = [
        (
            "Work",
            PomodoroSetting::Work,
            Focus::SettingsWork,
            app.state.settings.pomodoro_work_mins,
            POMODORO_WORK_MIN_MINS,
            POMODORO_WORK_MAX_MINS,
            "min",
        ),
        (
            "Short break",
            PomodoroSetting::ShortBreak,
            Focus::SettingsShortBreak,
            app.state.settings.pomodoro_short_break_mins,
            POMODORO_SHORT_MIN_MINS,
            POMODORO_SHORT_MAX_MINS,
            "min",
        ),
        (
            "Long break",
            PomodoroSetting::LongBreak,
            Focus::SettingsLongBreak,
            app.state.settings.pomodoro_long_break_mins,
            POMODORO_LONG_MIN_MINS,
            POMODORO_LONG_MAX_MINS,
            "min",
        ),
        (
            "Cycle",
            PomodoroSetting::Cycle,
            Focus::SettingsCycle,
            app.state.settings.pomodoro_cycle,
            POMODORO_CYCLE_MIN,
            POMODORO_CYCLE_MAX,
            "sessions",
        ),
    ];
    for (index, (label, field, focus, value, min, max, unit)) in rows.into_iter().enumerate() {
        if index > 0 {
            ui.add_space(8.0);
        }
        let top = ui.cursor().top();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let label_width = (ui.available_width() - 44.0 - 96.0 - 44.0 - 24.0).max(60.0);
            ui.allocate_ui_with_layout(
                Vec2::new(label_width, 44.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(
                        Label::new(
                            RichText::new(label)
                                .font(font(Weight::Medium, 14.0))
                                .color(p.ink),
                        )
                        .wrap(),
                    );
                },
            );
            let minus = widgets::button(ui, "−", widgets::Kind::Secondary, value > min, p);
            let (value_rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 44.0), Sense::hover());
            ui.painter().text(
                value_rect.center(),
                Align2::CENTER_CENTER,
                format!("{value} {unit}"),
                mono(Weight::Semibold, if unit == "min" { 14.0 } else { 11.5 }),
                p.ink,
            );
            let plus = widgets::button(ui, "+", widgets::Kind::Secondary, value < max, p);
            if minus.clicked() && value > min {
                app.step_pomodoro(field, -1);
                app.focus = focus;
            }
            if plus.clicked() && value < max {
                app.step_pomodoro(field, 1);
                app.focus = focus;
            }
        });
        if app.focus == focus {
            let group = Rect::from_min_max(
                Pos2::new(ui.max_rect().left(), top),
                Pos2::new(ui.max_rect().right(), ui.cursor().bottom() - 8.0),
            );
            app.reveal_focus(ui, group);
        }
    }
}

fn goal_stepper(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let goal = app.state.settings.daily_goal_mins;
    let top = ui.cursor().top();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let minus = widgets::button(ui, "−", widgets::Kind::Secondary, goal > 0, p);
        let (value_rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 44.0), Sense::hover());
        let label = if goal == 0 {
            "Off".to_owned()
        } else {
            crate::timer::fmt_total(goal as u64 * 60)
        };
        ui.painter().text(
            value_rect.center(),
            Align2::CENTER_CENTER,
            label,
            mono(Weight::Semibold, 14.0),
            p.ink,
        );
        let plus = widgets::button(ui, "+", widgets::Kind::Secondary, goal < 720, p);
        if minus.clicked() && goal > 0 {
            app.step_daily_goal(-1);
            app.focus = Focus::SettingsGoal;
        }
        if plus.clicked() && goal < 720 {
            app.step_daily_goal(1);
            app.focus = Focus::SettingsGoal;
        }
    });
    ui.add_space(10.0);
    let goal = app.state.settings.daily_goal_mins;
    let mut chosen_preset = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (label, mins) in [
            ("Off", 0),
            ("1h", 60),
            ("2h", 120),
            ("4h", 240),
            ("6h", 360),
            ("8h", 480),
        ] {
            if goal_preset(ui, label, goal == mins, p).clicked() {
                chosen_preset = Some(mins);
            }
        }
    });
    if let Some(mins) = chosen_preset {
        app.set_daily_goal(mins);
        app.focus = Focus::SettingsGoal;
    }
    ui.add_space(8.0);
    let goal = app.state.settings.daily_goal_mins;
    let summary = if goal == 0 {
        "Off: no daily target is tracked.".to_owned()
    } else {
        let today = app.state.day_log.get(&today_key(now)).copied().unwrap_or(0);
        format!(
            "Today {} of {}",
            fmt_total(today),
            fmt_total(goal as u64 * 60)
        )
    };
    let summary_response = ui.add(
        Label::new(
            RichText::new(summary)
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    if app.focus == Focus::SettingsGoal {
        let group = Rect::from_min_max(
            Pos2::new(ui.max_rect().left(), top),
            Pos2::new(ui.max_rect().right(), summary_response.rect.bottom()),
        );
        app.reveal_focus(ui, group);
    }
}

fn goal_preset(ui: &mut Ui, label: &str, active: bool, p: &Palette) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        font(Weight::Semibold, 14.0),
        Color32::PLACEHOLDER,
    );
    let width = (galley.size().x + 24.0).max(44.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let radius = egui::CornerRadius::same(widgets::CORNER);
    if active {
        painter.rect_filled(rect, radius, p.ink);
    } else {
        let t = hover_t.max(press_t);
        if t > 0.0 {
            painter.rect_filled(rect, radius, widgets::overlay(p.surface, t));
        }
        let border = widgets::mix(p.line, p.ink_muted, hover_t);
        painter.rect_stroke(rect, radius, Stroke::new(1.0, border), StrokeKind::Inside);
    }
    let color = if active { p.bg } else { p.ink };
    painter.text(
        rect.center() + Vec2::new(0.0, press_t),
        Align2::CENTER_CENTER,
        label,
        font(Weight::Semibold, 14.0),
        color,
    );
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, true, active, label.to_owned()));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

fn save_location(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let path = app.save_path();
    Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width((width - 24.0).max(0.0));
            let mut job = LayoutJob::simple(path, mono(Weight::Medium, 12.5), p.ink, f32::INFINITY);
            job.wrap.break_anywhere = true;
            ui.add(Label::new(job).wrap());
        });
    ui.add_space(12.0);
    let focused = app.focus == Focus::SettingsCopy;
    let label = if app.copy_feedback(now) {
        "Copied"
    } else {
        "Copy path"
    };
    let button_width = {
        let galley = ui.painter().layout_no_wrap(
            "Copy path".to_owned(),
            font(Weight::Semibold, 14.0),
            p.ink,
        );
        (galley.size().x + 36.0).max(88.0)
    };
    let mut button_rect = Rect::NOTHING;
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(button_width, 44.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            let response = widgets::button(ui, label, widgets::Kind::Secondary, true, p);
            button_rect = response.rect;
            clicked = response.clicked();
        },
    );
    if focused {
        app.reveal_focus(ui, button_rect);
    }
    if clicked {
        app.copy_path(ui.ctx(), now);
        app.focus = Focus::SettingsCopy;
    }
}

fn transfer_controls(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let import_enabled = !app.timer_active();
    let export_focused = app.focus == Focus::SettingsExport;
    let import_focused = app.focus == Focus::SettingsImport;
    let mut export_rect = Rect::NOTHING;
    let mut import_rect = Rect::NOTHING;
    let mut export_clicked = false;
    let mut import_clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(width, 44.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let response = widgets::button(ui, "Export", widgets::Kind::Secondary, true, p);
            export_rect = response.rect;
            export_clicked = response.clicked();
            let response =
                widgets::button(ui, "Import", widgets::Kind::Secondary, import_enabled, p);
            import_rect = response.rect;
            import_clicked = response.clicked();
        },
    );
    if export_focused {
        app.reveal_focus(ui, export_rect);
    }
    if import_focused {
        app.reveal_focus(ui, import_rect);
    }
    if export_clicked {
        app.focus = Focus::SettingsExport;
        app.export_dialog(now);
    }
    if import_clicked {
        app.focus = Focus::SettingsImport;
        app.import_dialog();
    }

    if let Some(pending) = app.pending_import.clone() {
        ui.add_space(12.0);
        pending_import_box(ui, app, now, width, &pending, p);
    }

    if let Some(status) = &app.transfer_status {
        let (text, color) = match status {
            TransferStatus::Ok(text) => (text, p.ink_muted),
            TransferStatus::Err(text) => (text, p.danger),
        };
        ui.add_space(12.0);
        ui.add(
            Label::new(
                RichText::new(text)
                    .font(font(Weight::Medium, 12.5))
                    .color(color),
            )
            .wrap(),
        );
    }
}

fn pending_import_box(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    width: f32,
    pending: &crate::app::PendingImport,
    p: &Palette,
) {
    let file_name = pending
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| pending.path.display().to_string());
    let summary = pending.summary;
    let confirm_focused = app.focus == Focus::SettingsImportConfirm;
    let cancel_focused = app.focus == Focus::SettingsImportCancel;
    let mut confirm_rect = Rect::NOTHING;
    let mut cancel_rect = Rect::NOTHING;
    let mut confirm_clicked = false;
    let mut cancel_clicked = false;

    Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 12))
        .show(ui, |ui| {
            ui.set_width((width - 24.0).max(0.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add(
                Label::new(
                    RichText::new(format!("Replace current data with {file_name}?"))
                        .font(font(Weight::Semibold, 15.0))
                        .color(p.ink),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.add(
                Label::new(
                    RichText::new(format!(
                        "{} ({} open), {} and {} of focus. The current data is backed up in the save folder first.",
                        count_label(summary.tasks, "task"),
                        summary.open_tasks,
                        count_label(summary.sessions, "session"),
                        fmt_total(summary.focus_secs),
                    ))
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
                )
                .wrap(),
            );
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(
                Vec2::new((width - 24.0).max(0.0), 44.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let response = widgets::button(
                        ui,
                        "Replace data",
                        widgets::Kind::Primary,
                        true,
                        p,
                    );
                    confirm_rect = response.rect;
                    confirm_clicked = response.clicked();
                    let response = widgets::button(
                        ui,
                        "Cancel",
                        widgets::Kind::Secondary,
                        true,
                        p,
                    );
                    cancel_rect = response.rect;
                    cancel_clicked = response.clicked();
                },
            );
        });

    if confirm_focused {
        app.reveal_focus(ui, confirm_rect);
    }
    if cancel_focused {
        app.reveal_focus(ui, cancel_rect);
    }
    if confirm_clicked {
        app.confirm_import(now);
    }
    if cancel_clicked {
        app.cancel_import();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{PendingImport, TransferStatus};
    use crate::model::{StateFile, Store};
    use crate::transfer::ImportSummary;

    #[test]
    fn theme_row_cursor_and_current_states_use_distinct_tokens() {
        let ctx = Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        let p = crate::theme::palette(crate::model::Theme::Light);

        let current = render_theme_row(&ctx, crate::model::Theme::Light, true, false);
        let rects = shapes_by(&current, |shape| match shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        });
        assert!(rects.iter().any(|rect| {
            rect.fill == p.bg
                && rect.stroke.color == p.line
                && rect.stroke.width == 1.0
                && rect.corner_radius == CornerRadius::same(widgets::CORNER)
        }));
        let accent_bars: Vec<_> = rects
            .iter()
            .filter(|rect| {
                rect.fill == p.accent && rect.rect.width() == 2.0 && rect.rect.height() == 26.0
            })
            .collect();
        assert_eq!(accent_bars.len(), 1);
        assert_eq!(accent_bars[0].corner_radius, CornerRadius::same(1));
        let texts = shapes_by(&current, text_shape);
        assert!(texts.iter().any(|text| text.fallback_color == p.ink));

        let highlighted = render_theme_row(&ctx, crate::model::Theme::Dark, false, true);
        let rects = shapes_by(&highlighted, |shape| match shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        });
        assert!(rects.iter().any(|rect| {
            rect.fill == p.ink
                && rect.stroke == Stroke::NONE
                && rect.corner_radius == CornerRadius::same(widgets::CORNER)
        }));
        assert!(!has_accent_bar(&rects, p.accent));
        let texts = shapes_by(&highlighted, text_shape);
        assert!(texts.iter().any(|text| text.fallback_color == p.bg));

        let both = render_theme_row(&ctx, crate::model::Theme::Light, true, true);
        let rects = shapes_by(&both, |shape| match shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        });
        assert!(!has_accent_bar(&rects, p.accent));
        let check_strokes = shapes_by(&both, |shape| match shape {
            egui::Shape::LineSegment { stroke, .. } if stroke.color == p.bg => Some(*stroke),
            _ => None,
        });
        assert_eq!(check_strokes.len(), 2);
        let texts = shapes_by(&both, text_shape);
        assert!(texts.iter().any(|text| text.fallback_color == p.bg));
    }

    fn text_shape(shape: &egui::Shape) -> Option<egui::epaint::TextShape> {
        match shape {
            egui::Shape::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    fn has_accent_bar(rects: &[egui::epaint::RectShape], accent: egui::Color32) -> bool {
        rects.iter().any(|rect| {
            rect.fill == accent && rect.rect.width() == 2.0 && rect.rect.height() == 26.0
        })
    }

    fn render_theme_row(
        ctx: &Context,
        theme: crate::model::Theme,
        current: bool,
        highlighted: bool,
    ) -> Vec<egui::Shape> {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
                events: vec![egui::Event::PointerMoved(Pos2::new(-1000.0, -1000.0))],
                ..Default::default()
            };
            let output = ctx.run_pass(input, |ctx| {
                egui::Area::new(egui::Id::unique("theme-row-test"))
                    .fade_in(false)
                    .show(ctx, |ui| {
                        ui.set_width(200.0);
                        theme_row(ui, theme, current, highlighted, 180.0, &p);
                    });
            });
            shapes = output
                .shapes
                .iter()
                .map(|clipped| clipped.shape.clone())
                .collect();
            output.drop_without_applying_deltas();
        }
        shapes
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
    fn data_section_renders_export_import_and_confirmation_at_narrow_width() {
        let dir =
            std::env::temp_dir().join(format!("ammolite-test-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = App::new(Store::from_dir(dir.clone()), 1_700_000_000);
        app.open_settings(1_700_000_000);
        app.pending_import = Some(PendingImport {
            path: dir.join("ammolite-export-2026-12-19.json"),
            state: StateFile::default(),
            summary: ImportSummary {
                tasks: 3,
                open_tasks: 2,
                sessions: 5,
                focus_secs: 5400,
            },
        });
        app.focus = Focus::SettingsImportCancel;
        app.transfer_status = Some(TransferStatus::Err("Example failure.".to_owned()));

        let ctx = Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        let p = crate::theme::palette(app.state.settings.theme);
        // The first pass sizes the area; shapes land on the second.
        let mut texts: Vec<String> = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                egui::Area::new(egui::Id::unique("settings-test")).show(ctx, |ui| {
                    ui.set_width(320.0);
                    content(ui, &mut app, 1_700_000_000, 320.0, &p);
                });
            });
            texts = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect();
            output.drop_without_applying_deltas();
        }
        for expected in [
            "Export and import",
            "Export",
            "Import",
            "Replace data",
            "Cancel",
            "Example failure.",
        ] {
            assert!(
                texts.iter().any(|text| text == expected),
                "missing {expected:?} in {texts:?}"
            );
        }
        assert!(
            texts
                .iter()
                .any(|text| text.contains("Replace current data with")),
            "{texts:?}"
        );
        assert!(
            texts.iter().any(|text| text.contains("3 tasks (2 open)")),
            "{texts:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn settings_texts(ctx: &Context, app: &mut App, p: &Palette) -> Vec<String> {
        let mut texts = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                egui::Area::new(egui::Id::unique("settings-update-test")).show(ctx, |ui| {
                    ui.set_width(320.0);
                    content(ui, app, 1_700_000_000, 320.0, p);
                });
            });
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
        texts
    }

    #[test]
    fn update_settings_renders_each_state_and_restart_only_when_ready() {
        let dir = std::env::temp_dir().join(format!(
            "ammolite-test-settings-update-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = App::new(Store::from_dir(dir.clone()), 1_700_000_000);
        app.open_settings(1_700_000_000);
        let ctx = Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        let p = crate::theme::palette(app.state.settings.theme);
        let states = [
            (crate::update::UpdateState::Idle, "Not checked yet.", false),
            (crate::update::UpdateState::Checking, "Checking...", false),
            (crate::update::UpdateState::UpToDate, "Up to date", false),
            (
                crate::update::UpdateState::Downloading {
                    version: "0.6.0".to_owned(),
                    downloaded: 45,
                    total: Some(100),
                },
                "Downloading Ammolite 0.6.0... 45%",
                false,
            ),
            (
                crate::update::UpdateState::Ready {
                    version: "0.6.0".to_owned(),
                    path: dir.join("staged"),
                },
                "Ammolite 0.6.0 is ready to install.",
                true,
            ),
            (
                crate::update::UpdateState::Error("Network unavailable.".to_owned()),
                "Network unavailable.",
                false,
            ),
        ];
        for (state, status, ready) in states {
            app.update = state;
            let texts = settings_texts(&ctx, &mut app, &p);
            for expected in [
                "Automatic updates",
                "Check now",
                &format!("Version {}", crate::update::CURRENT_VERSION),
                status,
            ] {
                assert!(
                    texts.iter().any(|text| text == expected),
                    "missing {expected:?} in {texts:?}"
                );
            }
            assert!(
                texts
                    .iter()
                    .any(|text| text.contains("Download new releases")),
                "{texts:?}"
            );
            assert_eq!(
                texts.iter().any(|text| text == "Restart now"),
                ready,
                "unexpected Restart now for {status:?}: {texts:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
