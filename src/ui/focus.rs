use egui::scroll_area::{DragScroll, ScrollBarVisibility, ScrollSource};
use egui::{Align, Event, Id, Layout, Pos2, Rect, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo};

use crate::app::{App, Focus};
use crate::motion;
use crate::theme::Palette;
use crate::timer::{self, Mode, Phase, Status};
use crate::ui::{column_layout, console, view_entry, widgets, window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Controls {
    pub primary_label: &'static str,
    pub primary_enabled: bool,
    pub secondary_label: Option<&'static str>,
    pub take_break: bool,
}

pub(crate) const DISABLED_TOOLTIP: &str = "Select a task in Main";
pub(crate) const AUTO_HIDE_DELAY: f64 = 3.0;
const CLOCK_GAP: f32 = 28.0;
const ROW_GAP: f32 = 12.0;
const BREAK_GAP: f32 = 8.0;
const BUTTON_HEIGHT: f32 = 44.0;
const MIN_VERTICAL_PADDING: f32 = 20.0;
const CLOCK_BASE: f32 = 128.0;
const CLOCK_MAX: f32 = 208.0;
const CLOCK_BASE_WIDTH: f32 = 390.0;
const CLOCK_MAX_WIDTH: f32 = 560.0;
const CLOCK_MAX_VIEWPORT_SHARE: f32 = 0.34;

pub(crate) fn activity_event(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerMoved(_)
            | Event::PointerButton { pressed: true, .. }
            | Event::MouseWheel { .. }
            | Event::Key { pressed: true, .. }
            | Event::Text(_)
    )
}

pub(crate) fn controls_visible(last_activity: f64, time: f64, hovered: bool) -> bool {
    hovered || time - last_activity < AUTO_HIDE_DELAY
}

pub(crate) fn clock_text(app: &App, now: i64) -> String {
    let t = &app.state.timer;
    let secs = if t.status != Status::Idle && t.mode == Mode::Flowtime && t.phase == Phase::Focus {
        t.now_elapsed(now)
    } else {
        t.remaining(now)
    };
    timer::fmt_clock(secs)
}

pub(crate) fn state_text(app: &App, now: i64) -> String {
    let t = &app.state.timer;
    if let Some(notice) = app.notice {
        return console::notice_sentence(notice).to_owned();
    }
    let mode = console::mode_label(t.mode);
    let text = match t.status {
        Status::Paused => "Paused".to_owned(),
        Status::Running if t.break_due(now) => "Break is due".to_owned(),
        Status::Running if t.phase == Phase::Break => "Break".to_owned(),
        Status::Running => format!("{mode} · Focus"),
        Status::Idle if app.idle_pomodoro_break() => "Break ready".to_owned(),
        Status::Idle => format!("{mode} · Ready"),
    };
    text
}

pub(crate) fn clock_label(app: &App, now: i64) -> String {
    format!("{}. {}", clock_text(app, now), state_text(app, now))
}

pub(crate) fn controls(app: &App, now: i64) -> Controls {
    let timer = &app.state.timer;
    let status = timer.status;
    let busy = status != Status::Idle;
    let idle_break = app.idle_pomodoro_break();
    Controls {
        primary_label: match status {
            Status::Idle if idle_break => "Start break",
            Status::Idle => "Start",
            Status::Running => "Pause",
            Status::Paused => "Resume",
        },
        primary_enabled: busy || app.selected_open().is_some() || idle_break,
        secondary_label: (busy || idle_break).then(|| {
            if timer.phase == Phase::Break {
                "Skip break"
            } else {
                "Stop"
            }
        }),
        take_break: timer.break_prompt_due(now),
    }
}

/// The clock grows with the column from 128 px at the default 390 px width to
/// 208 px on wider windows, capped at 34% of the view viewport height so it
/// never takes over the page on short windows.
fn focus_clock_cap(width: f32, viewport_height: f32) -> f32 {
    let grow = ((width - CLOCK_BASE_WIDTH) / (CLOCK_MAX_WIDTH - CLOCK_BASE_WIDTH)).clamp(0.0, 1.0);
    let target = CLOCK_BASE + (CLOCK_MAX - CLOCK_BASE) * grow;
    target.min((viewport_height * CLOCK_MAX_VIEWPORT_SHARE).max(36.0))
}

fn focus_top_padding(viewport_height: f32, content_height: f32) -> f32 {
    ((viewport_height - content_height) / 2.0).max(MIN_VERTICAL_PADDING)
}

pub fn focus_view(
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
    let viewport_height = ui.available_height();
    let drag_rect = ui.available_rect_before_wrap();
    window::drag_background(ui, drag_rect, ui.make_persistent_id("focus_drag"));
    let time = ui.input(|i| i.time);
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let exit_rect = widgets::overlay_exit_rect(ui.ctx().content_rect());
    let hovered = pointer_pos
        .is_some_and(|pos| app.focus_controls_bounds.contains(pos) || exit_rect.contains(pos));
    if hovered {
        app.focus_last_activity = Some(time);
    }
    let last_activity = *app.focus_last_activity.get_or_insert(time);
    let show_controls = controls_visible(last_activity, time, hovered);
    let controls_opacity = motion::ease(
        ui.ctx(),
        Id::unique("ammolite_focus_controls"),
        show_controls,
        motion::FADE,
        motion::reduced(ui.ctx()),
    );
    let progress = view_entry(ui.ctx(), "focus");
    crate::ui::view_entry_transform(ui, progress, |ui| {
        focus_scroll(
            ui,
            app,
            now,
            window_width,
            viewport_height,
            p,
            progress,
            controls_opacity,
        )
    });
    let exit_focused = app.focus == Focus::FocusModeExit;
    let mut exit_clicked = false;
    egui::Area::new(egui::Id::unique("focus_exit"))
        .order(egui::Order::Foreground)
        .fixed_pos(exit_rect.min)
        .show(ui.ctx(), |ui| {
            ui.multiply_opacity(controls_opacity);
            exit_clicked =
                widgets::overlay_exit(ui, exit_rect, "Exit Focus view", exit_focused, p).clicked();
        });
    if exit_clicked {
        app.close_focus_view();
    }
}

fn focus_scroll(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    window_width: f32,
    viewport_height: f32,
    p: &Palette,
    progress: f32,
    controls_opacity: f32,
) {
    ScrollArea::vertical()
        .id_salt("focus_scroll")
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .scroll_source(ScrollSource {
            drag: DragScroll::Never,
            ..Default::default()
        })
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
                        focus_content(
                            ui,
                            app,
                            now,
                            column_width,
                            viewport_height,
                            p,
                            controls_opacity,
                        );
                    });
                });
            } else {
                ui.set_width(column_width);
                focus_content(
                    ui,
                    app,
                    now,
                    column_width,
                    viewport_height,
                    p,
                    controls_opacity,
                );
            }
        });
}

fn focus_content(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    width: f32,
    viewport_height: f32,
    p: &Palette,
    controls_opacity: f32,
) {
    let mut controls_bounds = Rect::NOTHING;
    ui.spacing_mut().item_spacing.y = 0.0;
    let clock = clock_text(app, now);
    let label = clock_label(app, now);
    let ctrl = controls(app, now);
    let clock_cap = focus_clock_cap(width, viewport_height);
    let clock_size = widgets::fit_clock_size(ui, &clock, clock_cap, 36.0, width);
    let clock_layout = widgets::TabularClock::layout(ui.painter(), &clock, clock_size, p.ink);
    let mut content_height = clock_layout.size.y + CLOCK_GAP + BUTTON_HEIGHT;
    if ctrl.take_break {
        content_height += BUTTON_HEIGHT + BREAK_GAP;
    }
    ui.add_space(focus_top_padding(viewport_height, content_height));

    let (clock_rect, clock_resp) =
        ui.allocate_exact_size(Vec2::new(width, clock_layout.size.y), Sense::hover());
    clock_layout.paint(
        ui.painter(),
        Pos2::new(
            clock_rect.center().x - clock_layout.size.x / 2.0,
            clock_rect.top(),
        ),
        p.ink,
    );
    clock_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));

    ui.add_space(CLOCK_GAP);

    if ctrl.take_break {
        let focused = app.focus == Focus::FocusModeBreak;
        let break_width = widgets::button_width(ui, "Take a break", widgets::Kind::Secondary);
        let mut clicked = false;
        let mut button_rect = Rect::NOTHING;
        ui.vertical_centered(|ui| {
            ui.multiply_opacity(controls_opacity);
            ui.allocate_ui_with_layout(
                Vec2::new(break_width, BUTTON_HEIGHT),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let response =
                        widgets::button(ui, "Take a break", widgets::Kind::Secondary, true, p);
                    button_rect = response.rect;
                    clicked = response.clicked();
                },
            );
        });
        controls_bounds = controls_bounds.union(button_rect);
        if clicked {
            app.take_break(now);
            app.focus = Focus::FocusModePrimary;
        }
        if focused {
            app.reveal_focus(ui, button_rect);
        }
        ui.add_space(BREAK_GAP);
    }

    let mut row_width = widgets::button_width(ui, ctrl.primary_label, widgets::Kind::Primary);
    if let Some(label) = ctrl.secondary_label {
        row_width += ROW_GAP + widgets::button_width(ui, label, widgets::Kind::Secondary);
    }
    let primary_focused = app.focus == Focus::FocusModePrimary;
    let secondary_focused = app.focus == Focus::FocusModeSecondary;
    let mut primary_clicked = false;
    let mut secondary_clicked = false;
    let mut primary_rect = Rect::NOTHING;
    let mut secondary_rect = Rect::NOTHING;
    ui.vertical_centered(|ui| {
        ui.multiply_opacity(controls_opacity);
        ui.allocate_ui_with_layout(
            Vec2::new(row_width, BUTTON_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = ROW_GAP;
                let primary = widgets::button(
                    ui,
                    ctrl.primary_label,
                    widgets::Kind::Primary,
                    ctrl.primary_enabled,
                    p,
                );
                let primary = if ctrl.primary_enabled {
                    primary
                } else {
                    primary.on_disabled_hover_text(DISABLED_TOOLTIP)
                };
                primary_rect = primary.rect;
                primary_clicked = primary.clicked();
                if let Some(label) = ctrl.secondary_label {
                    let secondary = widgets::button(ui, label, widgets::Kind::Secondary, true, p);
                    secondary_rect = secondary.rect;
                    secondary_clicked = secondary.clicked();
                }
            },
        );
    });
    if primary_clicked {
        app.toggle_primary(now);
        app.focus = Focus::FocusModePrimary;
    }
    if primary_focused {
        app.reveal_focus(ui, primary_rect);
    }
    if secondary_clicked {
        app.stop_timer(now);
        app.focus = Focus::FocusModePrimary;
    }
    if secondary_focused {
        app.reveal_focus(ui, secondary_rect);
    }
    controls_bounds = controls_bounds.union(primary_rect).union(secondary_rect);
    app.focus_controls_bounds = controls_bounds;
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{
        activity_event, clock_label, clock_text, controls, controls_visible, focus_clock_cap,
        focus_top_padding, state_text, AUTO_HIDE_DELAY, DISABLED_TOOLTIP,
    };
    use crate::app::App;
    use crate::model::Store;
    use crate::timer::{Mode, Notice, Phase, Status, Timer, FLOW_BREAK_CUE, POMODORO_WORK};

    const T0: i64 = 1_700_000_000;

    fn temp_app(name: &str) -> (App, PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("ammolite-focus-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        (App::new(Store::from_dir(dir.clone()), T0), dir)
    }

    fn add_task(app: &mut App) {
        app.add_text = "Task".to_owned();
        app.add_task(T0);
    }

    #[test]
    fn clock_text_matches_dial_ready_elapsed_and_remaining_values() {
        let (mut app, dir) = temp_app("clock");
        assert_eq!(clock_text(&app, T0), "25:00");

        app.set_mode(Mode::Countdown);
        app.step_countdown(1);
        assert_eq!(clock_text(&app, T0), "30:00");

        app.set_mode(Mode::Flowtime);
        assert_eq!(clock_text(&app, T0), "00:00");
        add_task(&mut app);
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(clock_text(&app, T0 + 65), "01:05");
        let _ = std::fs::remove_dir_all(dir);

        let (mut pomo, dir) = temp_app("clock-pomo");
        add_task(&mut pomo);
        pomo.toggle_primary(T0);
        assert_eq!(pomo.state.timer.status, Status::Running);
        assert_eq!(clock_text(&pomo, T0 + 5), "24:55");
        pomo.toggle_primary(T0 + 5);
        assert_eq!(pomo.state.timer.status, Status::Paused);
        assert_eq!(clock_text(&pomo, T0 + 100), "24:55");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn state_text_orders_notice_pause_break_due_break_focus_and_ready() {
        let (mut app, dir) = temp_app("state");
        app.set_mode(Mode::Flowtime);
        assert_eq!(state_text(&app, T0), "Flowtime · Ready");
        add_task(&mut app);
        app.toggle_primary(T0);
        assert_eq!(state_text(&app, T0 + 10), "Flowtime · Focus");
        let due = T0 + FLOW_BREAK_CUE as i64;
        assert_eq!(state_text(&app, due), "Break is due");
        app.toggle_primary(due);
        assert_eq!(app.state.timer.status, Status::Paused);
        assert_eq!(state_text(&app, due + 10), "Paused");
        app.notice = Some(Notice::WorkFinished);
        assert_eq!(state_text(&app, due + 10), "Work finished. Break started.");
        let _ = std::fs::remove_dir_all(dir);

        let (mut pomo, dir) = temp_app("state-pomo");
        add_task(&mut pomo);
        pomo.toggle_primary(T0);
        assert_eq!(state_text(&pomo, T0 + 5), "Pomodoro · Focus");
        let work_end = T0 + POMODORO_WORK as i64;
        pomo.tick(work_end + 1);
        assert_eq!(pomo.state.timer.status, Status::Running);
        assert_eq!(pomo.state.timer.phase, Phase::Break);
        pomo.notice = None;
        assert_eq!(state_text(&pomo, work_end + 2), "Break");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn controls_track_labels_enabled_state_and_break_cue() {
        let (mut app, dir) = temp_app("controls");
        let idle = controls(&app, T0);
        assert_eq!((idle.primary_label, idle.primary_enabled), ("Start", false));
        assert_eq!((idle.secondary_label, idle.take_break), (None, false));
        assert_eq!(DISABLED_TOOLTIP, "Select a task in Main");
        add_task(&mut app);
        let ready = controls(&app, T0);
        assert_eq!(
            (ready.primary_label, ready.primary_enabled),
            ("Start", true)
        );
        app.set_mode(Mode::Flowtime);
        app.toggle_primary(T0);
        let due = T0 + FLOW_BREAK_CUE as i64;
        let running = controls(&app, due);
        assert_eq!(running.primary_label, "Pause");
        assert_eq!(running.secondary_label, Some("Stop"));
        assert!(running.take_break);
        app.toggle_primary(due);
        let paused = controls(&app, due + 10);
        assert_eq!(paused.primary_label, "Resume");
        assert!(!paused.take_break);
        let _ = std::fs::remove_dir_all(dir);
        let (mut break_app, dir) = temp_app("controls-break");
        break_app.state.timer = Timer {
            mode: Mode::Pomodoro,
            phase: Phase::Break,
            status: Status::Idle,
            task_id: None,
            target_secs: 300,
            elapsed_secs: 0,
            run_started_at: None,
            cycle_done: 1,
        };
        let brk = controls(&break_app, T0);
        assert_eq!(brk.primary_label, "Start break");
        assert_eq!(brk.secondary_label, Some("Skip break"));
        assert!(!brk.take_break);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn clock_label_keeps_state_for_accessibility() {
        let (mut app, dir) = temp_app("clock-label");
        assert_eq!(clock_label(&app, T0), "25:00. Pomodoro · Ready");
        add_task(&mut app);
        app.toggle_primary(T0);
        assert_eq!(clock_label(&app, T0 + 5), "24:55. Pomodoro · Focus");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn focus_clock_cap_and_top_padding_follow_time_only_sizes() {
        assert_eq!(focus_clock_cap(390.0, 648.0), 128.0);
        assert_eq!(focus_clock_cap(320.0, 408.0), 128.0);
        assert_eq!(focus_clock_cap(475.0, 648.0), 168.0);
        assert_eq!(focus_clock_cap(560.0, 692.0), 208.0);
        assert_eq!(focus_clock_cap(740.0, 900.0), 208.0);
        assert!((focus_clock_cap(560.0, 300.0) - 102.0).abs() < 0.01);
        assert_eq!(focus_clock_cap(560.0, 100.0), 36.0);
        assert_eq!(focus_top_padding(760.0, 500.0), 130.0);
        assert_eq!(focus_top_padding(600.0, 200.0), 200.0);
        assert_eq!(focus_top_padding(500.0, 460.0), 20.0);
        assert_eq!(focus_top_padding(400.0, 500.0), 20.0);
    }

    #[test]
    fn focus_auto_hide_activity_and_visibility_bounds() {
        use egui::{Event, Modifiers, PointerButton, Pos2};
        assert_eq!(AUTO_HIDE_DELAY, 3.0);
        assert!(activity_event(&Event::PointerMoved(Pos2::ZERO)));
        assert!(activity_event(&Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::Vec2::new(0.0, 1.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        }));
        assert!(activity_event(&Event::PointerButton {
            pos: Pos2::ZERO,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }));
        assert!(!activity_event(&Event::PointerButton {
            pos: Pos2::ZERO,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }));
        assert!(activity_event(&Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }));
        assert!(!activity_event(&Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        }));
        assert!(activity_event(&Event::Text("a".to_owned())));
        assert!(controls_visible(10.0, 12.999, false));
        assert!(!controls_visible(10.0, 13.0, false));
        assert!(controls_visible(10.0, 20.0, true));
    }
}
