use egui::emath::TSTransform;
use egui::scroll_area::ScrollBarVisibility;
use egui::text::LayoutJob;
use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Galley, Label, Layout, Pos2, Rect, RichText,
    Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};

use crate::app::{App, Focus};
use crate::motion;
use crate::theme::{font, mono, Palette, Weight};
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
        Status::Idle => (format!("{mode} · Ready"), false),
    };
    StateLine { text, rest }
}

pub(crate) fn picker_visible(status: Status) -> bool {
    status == Status::Idle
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
    let progress = view_entry(ui.ctx(), "focus");
    if progress < 1.0 {
        let offset = (1.0 - progress) * 10.0;
        ui.with_visual_transform(
            TSTransform::from_translation(Vec2::new(offset, 0.0)),
            |ui| focus_scroll(ui, app, now, window_width, p, progress),
        );
    } else {
        focus_scroll(ui, app, now, window_width, p, progress);
    }
}

fn focus_scroll(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    window_width: f32,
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
                        focus_content(ui, app, now, column_width, p);
                    });
                });
            } else {
                ui.set_width(column_width);
                focus_content(ui, app, now, column_width, p);
            }
        });
}

fn truncated_galley(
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

fn focus_content(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let clock = clock_text(app, now);
    let state = state_line(app, now);

    ui.add_space(28.0);
    let clock_size = widgets::fit_mono_size(ui, &clock, Weight::Bold, 112.0, 36.0, width);
    let galley = ui
        .painter()
        .layout_no_wrap(clock.clone(), mono(Weight::Bold, clock_size), p.ink);
    let (clock_rect, clock_resp) =
        ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
    ui.painter().galley(
        Pos2::new(
            clock_rect.center().x - galley.size().x / 2.0,
            clock_rect.top(),
        ),
        galley,
        p.ink,
    );
    let a11y = format!("{clock}. {}", state.text);
    clock_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &a11y));

    ui.add_space(4.0);
    let state_color = if state.rest { p.rest } else { p.ink_muted };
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

    if app.state.timer.status != Status::Idle {
        if let Some(title) = app
            .state
            .timer
            .task_id
            .and_then(|id| app.state.tasks.iter().find(|t| t.id == id))
            .map(|t| t.title.as_str())
        {
            ui.add_space(8.0);
            let galley =
                truncated_galley(ui, title, font(Weight::Medium, 12.5), p.ink_muted, width);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
            ui.painter().galley(
                Pos2::new(rect.center().x - galley.size().x / 2.0, rect.top()),
                galley,
                p.ink_muted,
            );
        }
    }

    if app.state.timer.break_prompt_due(now) {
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
                    let resp = widgets::text_button(ui, "Take a break", p.rest, focused, true, p);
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
    let status = app.state.timer.status;
    let busy = status != Status::Idle;
    let primary_enabled = busy || app.selected_open().is_some();
    let primary_label = match status {
        Status::Idle => "Start",
        Status::Running => "Pause",
        Status::Paused => "Resume",
    };
    let secondary_label = if busy {
        Some(if app.state.timer.phase == Phase::Break {
            "Skip break"
        } else {
            "Stop"
        })
    } else {
        None
    };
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
                    primary_focused,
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
                    let secondary = widgets::button(
                        ui,
                        label,
                        widgets::Kind::Secondary,
                        secondary_focused,
                        true,
                        p,
                    );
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

    if picker_visible(status) {
        ui.add_space(24.0);
        ui.add(Label::new(
            RichText::new("Choose a task")
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        ));
        ui.add_space(6.0);
        let open: Vec<(u64, String)> = app
            .state
            .tasks
            .iter()
            .filter(|task| !task.done)
            .map(|task| (task.id, task.title.clone()))
            .collect();
        if open.is_empty() {
            ui.add(
                Label::new(
                    RichText::new("No open tasks. Add one in the timer view.")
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
            RichText::new("Esc returns to the timer.")
                .font(font(Weight::Medium, 12.0))
                .color(p.ink_muted),
        ));
    });
    ui.add_space(20.0);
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
    if focused {
        widgets::focus_ring(painter, row_rect.shrink(1.0), 2, p);
    }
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

    use super::{clock_text, picker_visible, state_line, StateLine};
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
        assert!(picker_visible(Status::Idle));
        assert!(!picker_visible(Status::Running));
        assert!(!picker_visible(Status::Paused));
    }
}
