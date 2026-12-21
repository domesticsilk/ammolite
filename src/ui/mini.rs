use egui::{
    Align, Frame, Layout, Margin, PointerButton, Pos2, Rect, Role, Sense, Ui, UiBuilder, Vec2,
    ViewportCommand, WidgetInfo,
};

use crate::app::{App, Focus};
use crate::theme::{font, Palette, Weight};
use crate::timer::{Phase, Status};
use crate::ui::{focus, widgets};

const ROW_HEIGHT: f32 = 44.0;

pub fn mini(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let ctx = ui.ctx().clone();
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(p.bg).inner_margin(Margin {
            left: 14,
            right: 14,
            top: 10,
            bottom: 12,
        }))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            header(ui, app, now, &ctx, p);
            ui.add_space(2.0);
            clock_and_title(ui, app, now, p);
            ui.add_space(8.0);
            controls(ui, app, now, p);
        });
}

fn header(ui: &mut Ui, app: &mut App, now: i64, ctx: &egui::Context, p: &Palette) {
    let width = ui.available_width();
    let state = focus::state_line(app, now);
    let exit_width = widgets::text_button_width(ui, "Exit mini");
    let left_width = (width - exit_width).max(1.0);
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, ROW_HEIGHT), Sense::hover());
    let mut row_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(row_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    row_ui.spacing_mut().item_spacing.x = 0.0;

    let (left_rect, left_response) =
        row_ui.allocate_exact_size(Vec2::new(left_width, ROW_HEIGHT), Sense::hover());
    let state_color = if state.rest { p.rest } else { p.ink_muted };
    let galley = focus::truncated_galley(
        &row_ui,
        &state.text,
        font(Weight::Medium, 12.5),
        state_color,
        (left_width - 8.0).max(1.0),
    );
    row_ui.painter().galley(
        Pos2::new(
            left_rect.left(),
            left_rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        state_color,
    );
    left_response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &state.text));
    let drag = row_ui.interact(
        left_rect,
        ui.scope_id().with("mini_drag"),
        Sense::CLICK | Sense::DRAG,
    );
    if drag.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let focused = app.focus == Focus::MiniExit;
    let exit = widgets::text_button(&mut row_ui, "Exit mini", p.ink, true, p);
    let exit_rect = exit.rect;
    let clicked = exit.clicked();
    if focused {
        app.reveal_focus(ui, exit_rect);
    }
    if clicked {
        app.exit_mini(ctx);
    }
}

fn clock_and_title(ui: &mut Ui, app: &App, now: i64, p: &Palette) {
    let width = ui.available_width();
    let clock = focus::clock_text(app, now);
    let state = focus::state_line(app, now);
    let clock_size = widgets::fit_clock_size(ui, &clock, 46.0, 30.0, width);
    let clock_layout = widgets::TabularClock::layout(ui.painter(), &clock, clock_size, p.ink);
    let (clock_rect, clock_response) =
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
    clock_response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &a11y));

    ui.add_space(2.0);
    let active = app.timer_active();
    let task = if active {
        app.state
            .timer
            .task_id
            .and_then(|id| app.state.tasks.iter().find(|task| task.id == id))
    } else {
        app.selected
            .and_then(|id| app.state.tasks.iter().find(|task| task.id == id))
    };
    let (title, color) = match task {
        Some(task) => (task.title.as_str(), p.ink),
        None => ("No task selected", p.ink_muted),
    };
    let galley = focus::truncated_galley(ui, title, font(Weight::Medium, 12.5), color, width);
    let (title_rect, title_response) =
        ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
    ui.painter().galley(
        Pos2::new(
            title_rect.center().x - galley.size().x / 2.0,
            title_rect.top(),
        ),
        galley,
        color,
    );
    title_response.widget_info(|| WidgetInfo::labeled(Role::Label, true, title));
}

fn controls(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let status = app.state.timer.status;
    let busy = status != Status::Idle;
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
    let mut row_width = widgets::button_width(ui, primary_label, widgets::Kind::Primary);
    if let Some(label) = secondary_label {
        row_width += 12.0 + widgets::button_width(ui, label, widgets::Kind::Secondary);
    }
    let primary_focused = app.focus == Focus::MiniPrimary;
    let secondary_focused = app.focus == Focus::MiniSecondary;
    let mut primary_clicked = false;
    let mut secondary_clicked = false;
    let mut primary_rect = Rect::NOTHING;
    let mut secondary_rect = Rect::NOTHING;
    ui.vertical_centered(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(row_width, ROW_HEIGHT),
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
        app.focus = Focus::MiniPrimary;
    }
    if primary_focused {
        app.reveal_focus(ui, primary_rect);
    }
    if secondary_clicked {
        app.stop_timer(now);
        app.focus = Focus::MiniPrimary;
    }
    if secondary_focused {
        app.reveal_focus(ui, secondary_rect);
    }
}
