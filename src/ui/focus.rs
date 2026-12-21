use egui::scroll_area::ScrollBarVisibility;
use egui::text::LayoutJob;
use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Galley, Label, Layout, Pos2, Rect, RichText,
    Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};

use crate::app::{App, Focus};
use crate::motion;
use crate::theme::{font, Palette, Weight};
use crate::timer::{self, Mode, Phase, Status};
use crate::ui::{column_layout, console, view_entry, widgets};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StateLine {
    pub text: String,
    pub rest: bool,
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

pub(crate) fn state_line(app: &App, now: i64) -> StateLine {
    let t = &app.state.timer;
    if let Some(notice) = app.notice {
        return StateLine {
            text: console::notice_sentence(notice).to_owned(),
            rest: false,
        };
    }
    let mode = console::mode_label(t.mode);
    let (text, rest) = match t.status {
        Status::Paused => ("Paused".to_owned(), false),
        Status::Running if t.break_due(now) => ("Break is due".to_owned(), true),
        Status::Running if t.phase == Phase::Break => ("Break".to_owned(), true),
        Status::Running => (format!("{mode} · Focus"), false),
        Status::Idle if app.idle_pomodoro_break() => ("Break ready".to_owned(), true),
        Status::Idle => (format!("{mode} · Ready"), false),
    };
    StateLine { text, rest }
}

pub(crate) fn picker_visible(status: Status, phase: Phase) -> bool {
    status == Status::Idle && phase != Phase::Break
}

const TOP_GAP: f32 = 28.0;
const BOTTOM_GAP: f32 = 20.0;
const PICKER_EMPTY: &str = "No open tasks. Add one in the timer view.";
const FOOTER_HINT: &str = "Esc returns to the timer.";
const CLOCK_BASE: f32 = 112.0;
const CLOCK_MAX: f32 = 184.0;
const CLOCK_BASE_WIDTH: f32 = 390.0;
const CLOCK_MAX_WIDTH: f32 = 560.0;
const CLOCK_MAX_VIEWPORT_SHARE: f32 = 0.28;

/// The clock grows with the column from 112 px at the default 390 px width to
/// 184 px on wider windows, capped at 28% of the view viewport height so it
/// never takes over the page on short windows.
fn focus_clock_cap(width: f32, viewport_height: f32) -> f32 {
    let grow = ((width - CLOCK_BASE_WIDTH) / (CLOCK_MAX_WIDTH - CLOCK_BASE_WIDTH)).clamp(0.0, 1.0);
    let target = CLOCK_BASE + (CLOCK_MAX - CLOCK_BASE) * grow;
    target.min((viewport_height * CLOCK_MAX_VIEWPORT_SHARE).max(36.0))
}

/// Returns the `(top, bottom)` spacing around the Focus body. When the body
/// fits with at least two minimum gaps it is centered vertically; otherwise it
/// keeps the top gap and trailing scroll space.
fn focus_vertical_gaps(viewport_height: f32, content_height: f32) -> (f32, f32) {
    let spare = viewport_height - content_height;
    if spare >= TOP_GAP * 2.0 {
        (spare / 2.0, 0.0)
    } else {
        (TOP_GAP, BOTTOM_GAP)
    }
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
    let progress = view_entry(ui.ctx(), "focus");
    crate::ui::view_entry_transform(ui, progress, |ui| {
        focus_scroll(ui, app, now, window_width, viewport_height, p, progress)
    });
}

fn focus_scroll(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    window_width: f32,
    viewport_height: f32,
    p: &Palette,
    progress: f32,
) {
    ScrollArea::vertical()
        .id_salt("focus_scroll")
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
                        focus_content(ui, app, now, column_width, viewport_height, p);
                    });
                });
            } else {
                ui.set_width(column_width);
                focus_content(ui, app, now, column_width, viewport_height, p);
            }
        });
}

pub(crate) fn truncated_galley(
    ui: &Ui,
    text: &str,
    font_id: FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font_id, color, width.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

fn focus_content(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    width: f32,
    viewport_height: f32,
    p: &Palette,
) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let clock = clock_text(app, now);
    let state = state_line(app, now);
    let status = app.state.timer.status;
    let busy = status != Status::Idle;
    let bound_title = if busy {
        app.state
            .timer
            .task_id
            .and_then(|id| app.state.tasks.iter().find(|t| t.id == id))
            .map(|t| t.title.clone())
    } else {
        None
    };
    let break_prompt = app.state.timer.break_prompt_due(now);
    let picker = picker_visible(status, app.state.timer.phase);
    let open: Vec<(u64, String)> = if picker {
        app.state
            .tasks
            .iter()
            .filter(|task| !task.done)
            .map(|task| (task.id, task.title.clone()))
            .collect()
    } else {
        Vec::new()
    };
    let idle_break = app.idle_pomodoro_break();
    let primary_enabled = busy || app.selected_open().is_some() || idle_break;
    let primary_label = match status {
        Status::Idle if idle_break => "Start break",
        Status::Idle => "Start",
        Status::Running => "Pause",
        Status::Paused => "Resume",
    };
    let secondary_label = if busy || idle_break {
        Some(if app.state.timer.phase == Phase::Break {
            "Skip break"
        } else {
            "Stop"
        })
    } else {
        None
    };

    let clock_cap = focus_clock_cap(width, viewport_height);
    let clock_size = widgets::fit_clock_size(ui, &clock, clock_cap, 36.0, width);
    let clock_layout = widgets::TabularClock::layout(ui.painter(), &clock, clock_size, p.ink);
    let state_color = if state.rest { p.rest } else { p.ink_muted };
    let state_height = ui
        .painter()
        .layout(
            state.text.clone(),
            font(Weight::Medium, 13.0),
            state_color,
            width,
        )
        .size()
        .y;
    let task_galley = bound_title
        .as_deref()
        .map(|title| truncated_galley(ui, title, font(Weight::Medium, 12.5), p.ink_muted, width));
    let picker_label_height = if picker {
        ui.painter()
            .layout_no_wrap(
                "Choose a task".to_owned(),
                font(Weight::Medium, 12.5),
                p.ink_muted,
            )
            .size()
            .y
    } else {
        0.0
    };
    let picker_empty_height = if picker && open.is_empty() {
        ui.painter()
            .layout(
                PICKER_EMPTY.to_owned(),
                font(Weight::Medium, 12.5),
                p.ink_muted,
                width,
            )
            .size()
            .y
    } else {
        0.0
    };
    let footer_height = ui
        .painter()
        .layout_no_wrap(
            FOOTER_HINT.to_owned(),
            font(Weight::Medium, 12.0),
            p.ink_muted,
        )
        .size()
        .y;

    let mut body_height = clock_layout.size.y + 4.0 + state_height;
    if let Some(galley) = &task_galley {
        body_height += 8.0 + galley.size().y;
    }
    if break_prompt {
        body_height += 12.0 + 44.0;
    }
    body_height += 20.0 + 44.0;
    if picker {
        body_height += 24.0 + picker_label_height + 6.0;
        body_height += if open.is_empty() {
            picker_empty_height
        } else {
            open.len() as f32 * 44.0
        };
    }
    body_height += 24.0 + footer_height;
    let (top_gap, bottom_gap) = focus_vertical_gaps(viewport_height, body_height);
    ui.add_space(top_gap);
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
    let a11y = format!("{clock}. {}", state.text);
    clock_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &a11y));

    ui.add_space(4.0);
    let state_text = state.text.clone();
    ui.vertical_centered(|ui| {
        ui.add(
            Label::new(
                RichText::new(&state_text)
                    .font(font(Weight::Medium, 13.0))
                    .color(state_color),
            )
            .wrap()
            .halign(Align::Center),
        );
    });

    if let Some(galley) = task_galley {
        ui.add_space(8.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
        ui.painter().galley(
            Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top()),
            galley,
            p.ink_muted,
        );
    }

    if break_prompt {
        ui.add_space(12.0);
        let due_text = console::flow_due_text();
        let text_galley =
            ui.painter()
                .layout_no_wrap(due_text.clone(), font(Weight::Medium, 12.5), p.rest);
        let button_width = widgets::text_button_width(ui, "Take a break");
        let row_width = text_galley.size().x + 8.0 + button_width;
        let focused = app.focus == Focus::FocusModeBreak;
        let mut clicked = false;
        let mut button_rect = Rect::NOTHING;
        ui.vertical_centered(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(row_width, 44.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add(Label::new(
                        RichText::new(&due_text)
                            .font(font(Weight::Medium, 12.5))
                            .color(p.rest),
                    ));
                    let resp = widgets::text_button(ui, "Take a break", p.rest, true, p);
                    button_rect = resp.rect;
                    clicked = resp.clicked();
                },
            );
        });
        if clicked {
            app.take_break(now);
            app.focus = Focus::FocusModePrimary;
        }
        if focused {
            app.reveal_focus(ui, button_rect);
        }
    }

    ui.add_space(20.0);
    let mut row_width = widgets::button_width(ui, primary_label, widgets::Kind::Primary);
    if let Some(label) = secondary_label {
        row_width += 12.0 + widgets::button_width(ui, label, widgets::Kind::Secondary);
    }
    let primary_focused = app.focus == Focus::FocusModePrimary;
    let secondary_focused = app.focus == Focus::FocusModeSecondary;
    let mut primary_clicked = false;
    let mut secondary_clicked = false;
    let mut primary_rect = Rect::NOTHING;
    let mut secondary_rect = Rect::NOTHING;
    ui.vertical_centered(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(row_width, 44.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let primary = widgets::button(
                    ui,
                    primary_label,
                    widgets::Kind::Primary,
                    primary_enabled,
                    p,
                );
                let primary = if primary_enabled {
                    primary
                } else {
                    primary.on_disabled_hover_text("Select a task first")
                };
                primary_rect = primary.rect;
                primary_clicked = primary.clicked();
                if let Some(label) = secondary_label {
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

    if picker {
        ui.add_space(24.0);
        ui.add(Label::new(
            RichText::new("Choose a task")
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        ));
        ui.add_space(6.0);
        if open.is_empty() {
            ui.add(
                Label::new(
                    RichText::new(PICKER_EMPTY)
                        .font(font(Weight::Medium, 12.5))
                        .color(p.ink_muted),
                )
                .wrap(),
            );
        } else {
            for (id, title) in &open {
                picker_row(ui, app, *id, title, width, p);
            }
        }
    }

    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.add(Label::new(
            RichText::new(FOOTER_HINT)
                .font(font(Weight::Medium, 12.0))
                .color(p.ink_muted),
        ));
    });
    ui.add_space(bottom_gap);
}

fn picker_row(ui: &mut Ui, app: &mut App, id: u64, title: &str, width: f32, p: &Palette) {
    let (row_rect, row_resp) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
    let selected = app.selected == Some(id);
    let focused = app.focus == Focus::FocusModeTask && selected;
    let hovered = row_resp.hovered();
    let reduced = motion::reduced(ui.ctx());
    let hover_t = motion::ease(
        ui.ctx(),
        row_resp.id.with("hover"),
        hovered,
        motion::FAST,
        reduced,
    );
    let painter = ui.painter();
    let radius = CornerRadius::same(2);
    if selected {
        painter.rect_filled(row_rect, radius, p.surface);
        painter.rect_stroke(
            row_rect.shrink(0.5),
            radius,
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
    } else if hover_t > 0.0 {
        painter.rect_filled(row_rect, radius, widgets::overlay(p.surface, hover_t));
    }
    let separator_y = row_rect.bottom() - 0.5;
    painter.line_segment(
        [
            Pos2::new(row_rect.left(), separator_y),
            Pos2::new(row_rect.right(), separator_y),
        ],
        Stroke::new(1.0, p.line),
    );
    let galley = truncated_galley(ui, title, font(Weight::Medium, 15.0), p.ink, width - 24.0);
    ui.painter().galley(
        Pos2::new(
            row_rect.left() + 12.0,
            row_rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        p.ink,
    );
    row_resp.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, title.to_owned()));
    if focused {
        app.reveal_focus(ui, row_rect);
    }
    let row_resp = row_resp.on_hover_cursor(CursorIcon::PointingHand);
    if row_resp.clicked() {
        app.select_task(id);
        app.focus = Focus::FocusModeTask;
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{
        clock_text, focus_clock_cap, focus_vertical_gaps, picker_visible, state_line, StateLine,
        BOTTOM_GAP, TOP_GAP,
    };
    use crate::app::App;
    use crate::model::Store;
    use crate::timer::{Mode, Notice, Phase, Status, FLOW_BREAK_CUE, POMODORO_WORK};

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
    fn state_line_orders_notice_pause_break_due_break_focus_and_ready() {
        let (mut app, dir) = temp_app("state");
        app.set_mode(Mode::Flowtime);
        assert_eq!(
            state_line(&app, T0),
            StateLine {
                text: "Flowtime · Ready".to_owned(),
                rest: false,
            }
        );
        add_task(&mut app);
        app.toggle_primary(T0);
        assert_eq!(
            state_line(&app, T0 + 10),
            StateLine {
                text: "Flowtime · Focus".to_owned(),
                rest: false,
            }
        );
        let due = T0 + FLOW_BREAK_CUE as i64;
        assert_eq!(
            state_line(&app, due),
            StateLine {
                text: "Break is due".to_owned(),
                rest: true,
            }
        );
        app.toggle_primary(due);
        assert_eq!(app.state.timer.status, Status::Paused);
        assert_eq!(
            state_line(&app, due + 10),
            StateLine {
                text: "Paused".to_owned(),
                rest: false,
            }
        );
        app.notice = Some(Notice::WorkFinished);
        assert_eq!(
            state_line(&app, due + 10),
            StateLine {
                text: "Work finished. Break started.".to_owned(),
                rest: false,
            }
        );
        let _ = std::fs::remove_dir_all(dir);

        let (mut pomo, dir) = temp_app("state-pomo");
        add_task(&mut pomo);
        pomo.toggle_primary(T0);
        assert_eq!(
            state_line(&pomo, T0 + 5),
            StateLine {
                text: "Pomodoro · Focus".to_owned(),
                rest: false,
            }
        );
        let work_end = T0 + POMODORO_WORK as i64;
        pomo.tick(work_end + 1);
        assert_eq!(pomo.state.timer.status, Status::Running);
        assert_eq!(pomo.state.timer.phase, Phase::Break);
        pomo.notice = None;
        assert_eq!(
            state_line(&pomo, work_end + 2),
            StateLine {
                text: "Break".to_owned(),
                rest: true,
            }
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn picker_is_visible_only_while_idle() {
        assert!(picker_visible(Status::Idle, Phase::Focus));
        assert!(!picker_visible(Status::Idle, Phase::Break));
        assert!(!picker_visible(Status::Running, Phase::Focus));
        assert!(!picker_visible(Status::Paused, Phase::Focus));
    }

    #[test]
    fn focus_body_centers_when_there_is_room_and_keeps_top_gap_when_tight() {
        assert_eq!(focus_vertical_gaps(760.0, 500.0), (130.0, 0.0));
        assert_eq!(focus_vertical_gaps(500.0, 444.0), (TOP_GAP, 0.0));
        assert_eq!(focus_vertical_gaps(400.0, 500.0), (TOP_GAP, BOTTOM_GAP));
    }

    #[test]
    fn focus_clock_grows_with_width_and_caps_on_viewport_height() {
        assert_eq!(focus_clock_cap(390.0, 648.0), 112.0);
        assert_eq!(focus_clock_cap(320.0, 408.0), 112.0);
        assert_eq!(focus_clock_cap(475.0, 648.0), 148.0);
        assert_eq!(focus_clock_cap(560.0, 692.0), 184.0);
        assert_eq!(focus_clock_cap(740.0, 900.0), 184.0);
        assert!((focus_clock_cap(560.0, 300.0) - 84.0).abs() < 0.01);
        assert_eq!(focus_clock_cap(560.0, 100.0), 36.0);
    }
}
