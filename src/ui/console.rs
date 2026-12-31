use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Id, Label, Layout, Pos2, Rect, Response,
    RichText, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
};

use crate::app::{App, Focus};
use crate::model::Task;
use crate::motion;
use crate::theme::{font, mono, Palette, Weight};
use crate::timer::{Mode, Notice, Phase, Status, COUNTDOWN_MAX, COUNTDOWN_MIN, FLOW_BREAK_CUE};
use crate::today;
use crate::ui::{dial, widgets};

const ROW_HEIGHT: f32 = 44.0;
const MODE_TRACK_HEIGHT: f32 = 48.0;
const STEPPER_VALUE_WIDTH: f32 = 76.0;
const MODE_TRACK_GAP: f32 = 8.0;
const FOCUS_VIEW_LABEL: &str = "Focus view";
const CONTEXT_HEADER_GAP: f32 = 8.0;
const CONTEXT_TITLE_TOP_WRAP: f32 = 8.0;
const PROGRESS_SLOT_HEIGHT: f32 = 20.0;
const PHASE_SLOT_HEIGHT: f32 = 18.0;
const PROGRESS_BLOCK_MAX_W: f32 = 8.0;
const PROGRESS_BLOCK_H: f32 = 8.0;
const PROGRESS_BLOCK_GAP: f32 = 2.0;
const PROGRESS_TEXT_GAP: f32 = 8.0;

pub(crate) fn mode_track_target(status: Status) -> bool {
    status == Status::Idle
}

pub(crate) fn mode_track_visible_height(t: f32) -> f32 {
    (MODE_TRACK_HEIGHT + MODE_TRACK_GAP * 2.0) * t.clamp(0.0, 1.0)
}

pub(crate) fn mode_track_content_ready(t: f32) -> bool {
    MODE_TRACK_HEIGHT * t.clamp(0.0, 1.0) >= ROW_HEIGHT
}

pub fn console(ui: &mut Ui, app: &mut App, now: i64, column_width: f32, p: &Palette) {
    if column_width <= 0.0 {
        return;
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        console_body(ui, app, now, column_width, p);
    });
}

fn console_body(ui: &mut Ui, app: &mut App, now: i64, column_width: f32, p: &Palette) {
    context_line(ui, app, now, column_width, p);
    ui.add_space(8.0);

    let diameter = dial::ring_diameter(column_width);
    dial::dial_with_line(ui, diameter, &app.state, now, dial_line(app, now, p), p);

    mode_track(ui, app, column_width, p);
    mode_row(ui, app, now, column_width, p);
    ui.add_space(8.0);
    controls(ui, app, now, column_width, p);
    if let Some(notice) = app.notice {
        ui.add_space(8.0);
        ui.add(
            Label::new(
                RichText::new(notice_sentence(notice))
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
    }
    suggestion_or_up_next(ui, app, now, column_width, p);
}

fn context_line(ui: &mut Ui, app: &mut App, now: i64, column_width: f32, p: &Palette) {
    let active = app.timer_active();
    let task = if active {
        app.state
            .timer
            .task_id
            .and_then(|id| app.state.tasks.iter().find(|t| t.id == id))
            .cloned()
    } else {
        app.selected
            .and_then(|id| app.state.tasks.iter().find(|t| t.id == id))
            .cloned()
    };
    let (title, color) = match task.as_ref() {
        Some(task) => (task.title.clone(), p.ink),
        None => ("No task selected".to_owned(), p.ink_muted),
    };
    let button_width = widgets::text_button_width(ui, FOCUS_VIEW_LABEL).min(column_width);
    let title_width = (column_width - button_width - CONTEXT_HEADER_GAP).max(0.0);
    let title_galley = ui.painter().layout(
        title.clone(),
        font(Weight::Semibold, 22.0),
        color,
        title_width,
    );
    let title_height = title_galley.size().y;
    let title_offset = if title_height <= ROW_HEIGHT {
        (ROW_HEIGHT - title_height) * 0.5
    } else {
        CONTEXT_TITLE_TOP_WRAP
    };
    let row_height = (title_offset + title_height).max(ROW_HEIGHT);
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(column_width, row_height), Sense::hover());

    if title_width > 0.0 {
        let title_rect = Rect::from_min_size(
            Pos2::new(row_rect.left(), row_rect.top() + title_offset),
            Vec2::new(title_width, title_height + 2.0),
        );
        let mut title_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(title_rect)
                .layout(Layout::top_down(Align::LEFT)),
        );
        title_ui.add(
            Label::new(
                RichText::new(title)
                    .font(font(Weight::Semibold, 22.0))
                    .color(color),
            )
            .wrap(),
        );
    }

    let button_rect = Rect::from_min_size(
        Pos2::new(row_rect.right() - button_width, row_rect.top()),
        Vec2::new(button_width, ROW_HEIGHT),
    );
    let mut button_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("console_focus_view")
            .max_rect(button_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let response = widgets::text_button(&mut button_ui, FOCUS_VIEW_LABEL, p.ink_muted, true, p);
    if response.clicked() {
        app.open_focus_view(now);
    }
    if app.focus == Focus::FocusView {
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::same(widgets::CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
        app.reveal_focus(ui, response.rect);
    }

    ui.add_space(2.0);
    progress_slot(ui, task.as_ref(), column_width, p);
    ui.add_space(2.0);
    let (phase_rect, _) =
        ui.allocate_exact_size(Vec2::new(column_width, PHASE_SLOT_HEIGHT), Sense::hover());
    if active {
        let line = format!(
            "{} · {}",
            mode_label(app.state.timer.mode),
            phase_label(app.state.timer.phase)
        );
        ui.painter().text(
            Pos2::new(phase_rect.left(), phase_rect.center().y),
            Align2::LEFT_CENTER,
            line,
            font(Weight::Medium, 12.5),
            p.ink_muted,
        );
    }
}

fn progress_block_width(available: f32, total_blocks: usize) -> f32 {
    if total_blocks == 0 {
        return 0.0;
    }
    let gaps = PROGRESS_BLOCK_GAP * (total_blocks.saturating_sub(1) as f32);
    ((available - gaps) / total_blocks as f32).clamp(3.0, PROGRESS_BLOCK_MAX_W)
}

fn progress_slot(ui: &mut Ui, task: Option<&Task>, width: f32, p: &Palette) {
    let (slot_rect, response) =
        ui.allocate_exact_size(Vec2::new(width, PROGRESS_SLOT_HEIGHT), Sense::hover());
    let Some(task) = task else {
        return;
    };
    let progress = today::task_progress(task);
    let readout = today::progress_readout(&progress);
    let checklist_text = progress
        .checklist
        .map(|(done, total)| format!("{done}/{total}"));
    let access = match progress.checklist {
        Some((done, total)) => format!("Progress: {readout}. Checklist {done} of {total}."),
        None => format!("Progress: {readout}."),
    };
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &access));

    let painter = ui.painter().with_clip_rect(slot_rect);
    let readout_galley = painter.layout_no_wrap(readout, mono(Weight::Medium, 12.0), p.ink_muted);
    let checklist_galley = checklist_text
        .map(|text| painter.layout_no_wrap(text, mono(Weight::Regular, 12.0), p.ink_muted));
    let text_w = readout_galley.size().x
        + checklist_galley
            .as_ref()
            .map_or(0.0, |g| PROGRESS_TEXT_GAP + g.size().x);

    let mut x = slot_rect.left();
    let cy = slot_rect.center().y;
    if let Some(blocks) = progress.blocks {
        let total = today::PROGRESS_BLOCKS + blocks.over;
        let min_w = total as f32 * 3.0 + total.saturating_sub(1) as f32 * PROGRESS_BLOCK_GAP;
        let avail = (width - text_w - PROGRESS_TEXT_GAP).max(0.0);
        if avail >= min_w {
            let bw = progress_block_width(avail, total);
            let radius = CornerRadius::same(1);
            let block_top = cy - PROGRESS_BLOCK_H * 0.5;
            for i in 0..total {
                let rect =
                    Rect::from_min_size(Pos2::new(x, block_top), Vec2::new(bw, PROGRESS_BLOCK_H));
                if i < blocks.filled {
                    painter.rect_filled(rect, radius, p.ink);
                } else if i < today::PROGRESS_BLOCKS {
                    painter.rect_stroke(rect, radius, Stroke::new(1.0, p.line), StrokeKind::Inside);
                } else {
                    painter.rect_filled(rect, radius, p.accent);
                }
                x += bw + PROGRESS_BLOCK_GAP;
            }
            x += PROGRESS_TEXT_GAP - PROGRESS_BLOCK_GAP;
        }
    }
    let readout_w = readout_galley.size().x;
    painter.galley(
        Pos2::new(x, cy - readout_galley.size().y * 0.5),
        readout_galley,
        p.ink_muted,
    );
    if let Some(g) = checklist_galley {
        painter.galley(
            Pos2::new(x + readout_w + PROGRESS_TEXT_GAP, cy - g.size().y * 0.5),
            g,
            p.ink_muted,
        );
    }
}

fn mode_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let idle = mode_track_target(app.state.timer.status);
    let reduced = motion::reduced(ui.ctx());
    let t = motion::ease(
        ui.ctx(),
        Id::unique("ammolite_mode_track_visible"),
        idle,
        motion::STANDARD,
        reduced,
    );
    let content_ready = idle && mode_track_content_ready(t);
    let content_t = motion::expand(
        ui.ctx(),
        Id::unique("ammolite_mode_track_content"),
        content_ready,
        motion::FAST,
        reduced,
    );
    let visible_height = mode_track_visible_height(t);
    if visible_height <= 0.001 {
        return;
    }
    let (block_rect, _) = ui.allocate_exact_size(Vec2::new(width, visible_height), Sense::hover());
    let top_gap = MODE_TRACK_GAP * t;
    let track_rect = Rect::from_min_size(
        Pos2::new(block_rect.left(), block_rect.top() + top_gap),
        Vec2::new(width, MODE_TRACK_HEIGHT * t),
    );
    let mut track_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(track_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    track_ui.multiply_opacity(content_t);
    track_ui.shrink_clip_rect(track_rect);
    {
        let painter = track_ui.painter();
        painter.rect_stroke(
            track_rect,
            CornerRadius::same(widgets::CORNER),
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
    }
    let inner = track_rect.shrink(2.0);
    let cell_width = inner.width() / 3.0;
    for (index, (mode, label)) in [
        (Mode::Pomodoro, "Pomodoro"),
        (Mode::Flowtime, "Flowtime"),
        (Mode::Countdown, "Countdown"),
    ]
    .into_iter()
    .enumerate()
    {
        let cell_center = Pos2::new(
            inner.left() + cell_width * (index as f32 + 0.5),
            track_rect.center().y,
        );
        let cell_rect = Rect::from_center_size(cell_center, Vec2::new(cell_width, ROW_HEIGHT));
        let mut cell_ui = track_ui.new_child(
            UiBuilder::new()
                .max_rect(cell_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let active = app.state.timer.mode == mode;
        let response = widgets::segment_sized(&mut cell_ui, label, cell_width, active, idle, p);
        if idle && response.clicked() {
            app.set_mode(mode);
            app.focus = Focus::Mode;
        }
    }
    if idle && app.focus == Focus::Mode {
        app.reveal_focus(ui, track_rect);
    }
}

fn mode_row(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, ROW_HEIGHT), Sense::hover());
    let mut row_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(row_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    match app.state.timer.mode {
        Mode::Pomodoro => pomodoro_row(&mut row_ui, app, p),
        Mode::Countdown => countdown_row(&mut row_ui, app, p),
        Mode::Flowtime => flowtime_row(&mut row_ui, app, now, p),
    }
}

fn pomodoro_row(ui: &mut Ui, app: &App, p: &Palette) {
    let cycle = app.state.settings.pomodoro_cycle;
    let done = app.state.timer.cycle_done.min(cycle);
    ui.spacing_mut().item_spacing.x = 6.0;
    for index in 0..cycle {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
        let radius = CornerRadius::same(1);
        if index < done {
            ui.painter().rect_filled(rect, radius, p.ink);
        } else if index == done {
            ui.painter().rect_stroke(
                rect.shrink(0.5),
                radius,
                Stroke::new(1.5, p.accent),
                StrokeKind::Inside,
            );
        } else {
            ui.painter().rect_stroke(
                rect.shrink(0.5),
                radius,
                Stroke::new(1.0, p.line),
                StrokeKind::Inside,
            );
        }
    }
    ui.spacing_mut().item_spacing.x = 10.0;
    ui.add(
        Label::new(
            RichText::new(cycle_text(
                done,
                cycle,
                app.state.settings.pomodoro_long_break_mins,
            ))
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
        )
        .wrap(),
    );
}

fn countdown_row(ui: &mut Ui, app: &mut App, p: &Palette) {
    let idle = app.state.timer.status == Status::Idle;
    let target = app
        .state
        .timer
        .target_secs
        .clamp(COUNTDOWN_MIN, COUNTDOWN_MAX);
    let can_decrease = idle && target > COUNTDOWN_MIN;
    let can_increase = idle && target < COUNTDOWN_MAX;
    ui.spacing_mut().item_spacing.x = 8.0;

    let minus = step_button(ui, "−", can_decrease, "Decrease countdown", p);
    let (value_rect, _) =
        ui.allocate_exact_size(Vec2::new(STEPPER_VALUE_WIDTH, ROW_HEIGHT), Sense::hover());
    let value_color = if idle { p.ink } else { p.ink_muted };
    ui.painter().text(
        value_rect.center(),
        Align2::CENTER_CENTER,
        format!("{} min", target / 60),
        mono(Weight::Semibold, 14.0),
        value_color,
    );
    let plus = step_button(ui, "+", can_increase, "Increase countdown", p);

    if app.focus == Focus::Stepper {
        let group = Rect::from_min_max(minus.rect.left_top(), plus.rect.right_bottom());
        app.reveal_focus(ui, group);
    }
    if minus.clicked() && can_decrease {
        app.step_countdown(-1);
        app.focus = Focus::Stepper;
    }
    if plus.clicked() && can_increase {
        app.step_countdown(1);
        app.focus = Focus::Stepper;
    }
}

fn step_button(ui: &mut Ui, glyph: &str, enabled: bool, label: &str, p: &Palette) -> Response {
    let sense = Sense::click();
    let (rect, response) = widgets::allocate(ui, Vec2::splat(ROW_HEIGHT), sense, enabled);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let radius = CornerRadius::same(widgets::CORNER);
    let stroke_color = if enabled {
        motion::mix_state(p.line, p.ink_muted, p.ink, hover_t, press_t)
    } else {
        p.line
    };
    if enabled {
        let t = hover_t.max(press_t);
        if t > 0.0 {
            painter.rect_filled(rect, radius, widgets::overlay(p.surface, t));
        }
    }
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, stroke_color),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        font(Weight::Semibold, 16.0),
        if enabled { p.ink } else { p.ink_muted },
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

fn flowtime_row(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    if app.state.timer.status == Status::Idle {
        ui.add(
            Label::new(
                RichText::new(flow_hint())
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
        return;
    }
    if app.state.timer.break_due(now) {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add(
            Label::new(
                RichText::new(flow_due_text())
                    .font(font(Weight::Medium, 12.5))
                    .color(p.rest),
            )
            .wrap(),
        );
        let response = widgets::text_button(ui, "Take a break", p.rest, true, p);
        if response.clicked() {
            app.take_break(now);
        }
    }
}

fn dial_line(app: &App, now: i64, p: &Palette) -> Option<(&'static str, Color32)> {
    if let Some(notice) = app.notice {
        Some((notice_dial(notice), p.ink_muted))
    } else if app.idle_pomodoro_break() {
        Some(("Break ready", p.rest))
    } else if app.state.timer.status == Status::Idle && !has_selected_open_task(app) {
        if app.idle_suggestion_id(now).is_some() {
            None
        } else {
            Some(("Select a task to begin", p.ink_muted))
        }
    } else {
        None
    }
}

fn has_selected_open_task(app: &App) -> bool {
    app.selected
        .is_some_and(|id| app.state.tasks.iter().any(|t| t.id == id && !t.done))
}

fn controls(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let status = app.state.timer.status;
    let busy = status != Status::Idle;
    let idle_break = app.idle_pomodoro_break();
    let has_task = has_selected_open_task(app);
    let primary_enabled = busy || has_task || idle_break;
    let primary_label = match status {
        Status::Idle if idle_break => "Start break",
        Status::Idle => "Start",
        Status::Running => "Pause",
        Status::Paused => "Resume",
    };
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, ROW_HEIGHT), Sense::hover());
    let mut row_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(row_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    row_ui.spacing_mut().item_spacing.x = 12.0;

    let primary = widgets::button(
        &mut row_ui,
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
    let primary_rect = primary.rect;
    if primary.clicked() {
        app.toggle_primary(now);
        app.focus = Focus::Primary;
    }
    if busy || idle_break {
        let label = if app.state.timer.phase == Phase::Break {
            "Skip break"
        } else {
            "Stop"
        };
        let secondary = widgets::button(&mut row_ui, label, widgets::Kind::Secondary, true, p);
        let secondary_rect = secondary.rect;
        if secondary.clicked() {
            app.stop_timer(now);
            app.focus = Focus::Primary;
        }
        if app.focus == Focus::Secondary {
            app.reveal_focus(ui, secondary_rect);
        }
    }
    if app.focus == Focus::Primary {
        app.reveal_focus(ui, primary_rect);
    }
}

fn suggestion_or_up_next(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    if let Some(id) = app.idle_suggestion_id(now) {
        if let Some(title) = app
            .state
            .tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.title.clone())
        {
            ui.add_space(12.0);
            start_with_button(ui, app, now, width, &title, p);
        }
        return;
    }
    if let Some(id) = app.up_next_id(now) {
        if let Some(title) = app
            .state
            .tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.title.clone())
        {
            ui.add_space(12.0);
            up_next_row(ui, app, id, width, &title, p);
        }
    }
}

fn start_with_button(ui: &mut Ui, app: &mut App, now: i64, width: f32, title: &str, p: &Palette) {
    let label = format!("Start with {title}");
    let (rect, response) =
        widgets::allocate(ui, Vec2::new(width, ROW_HEIGHT), Sense::click(), true);
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let radius = CornerRadius::same(widgets::CORNER);
    let t = hover_t.max(press_t);
    if t > 0.0 {
        ui.painter()
            .rect_filled(rect, radius, widgets::overlay(p.surface, t));
    }
    let focused = app.focus == Focus::StartWith;
    let stroke_color = if focused {
        p.accent
    } else {
        motion::mix_state(p.line, p.ink_muted, p.ink, hover_t, press_t)
    };
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(if focused { 2.0 } else { 1.0 }, stroke_color),
        StrokeKind::Inside,
    );
    let mut text_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(14.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    text_ui.add(
        Label::new(
            RichText::new(&label)
                .font(font(Weight::Semibold, 13.5))
                .color(p.ink),
        )
        .truncate()
        .selectable(false),
    );
    if focused {
        app.reveal_focus(ui, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.start_with_suggestion(now);
    }
}

fn up_next_row(ui: &mut Ui, app: &mut App, next_id: u64, width: f32, title: &str, p: &Palette) {
    let enabled = !app.timer_active();
    let is_break = app.idle_pomodoro_break() || app.state.timer.phase == Phase::Break;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = widgets::allocate(ui, Vec2::new(width, ROW_HEIGHT), sense, enabled);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let t = hover_t.max(press_t);
    if enabled && t > 0.0 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(widgets::CORNER),
            widgets::overlay(p.surface, t),
        );
    }
    ui.painter().line_segment(
        [
            Pos2::new(rect.left(), rect.top()),
            Pos2::new(rect.right(), rect.top()),
        ],
        Stroke::new(1.0, p.line),
    );
    if enabled && app.focus == Focus::UpNext {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(widgets::CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
        app.reveal_focus(ui, rect);
    }

    let prefix_color = if is_break && enabled {
        p.rest
    } else {
        p.ink_muted
    };
    let title_color = if enabled { p.ink } else { p.ink_muted };
    let inner = rect.shrink2(Vec2::new(4.0, 0.0));
    let prefix = ui.painter().layout_no_wrap(
        "Up next".to_owned(),
        font(Weight::Medium, 12.5),
        prefix_color,
    );
    let prefix_w = prefix.size().x;
    let prefix_pos = Pos2::new(inner.left(), inner.center().y - prefix.size().y * 0.5);
    ui.painter().galley(prefix_pos, prefix, prefix_color);

    let gap = 8.0;
    let title_left = inner.left() + prefix_w + gap;
    let title_galley =
        ui.painter()
            .layout_no_wrap(title.to_owned(), font(Weight::Medium, 13.5), title_color);
    let title_pos = Pos2::new(title_left, inner.center().y - title_galley.size().y * 0.5);
    let mut title_clip = inner;
    title_clip.min.x = title_left.min(inner.right());
    ui.painter()
        .with_clip_rect(title_clip)
        .galley(title_pos, title_galley, title_color);

    response
        .widget_info(|| WidgetInfo::labeled(Role::Button, enabled, format!("Up next: {title}")));

    if enabled && response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.select_task(next_id);
        app.focus = Focus::UpNext;
    }
}

pub(crate) fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Pomodoro => "Pomodoro",
        Mode::Flowtime => "Flowtime",
        Mode::Countdown => "Countdown",
    }
}

fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Focus => "Focus",
        Phase::Break => "Break",
    }
}

fn cycle_text(done: u32, cycle: u32, long_break_mins: u32) -> String {
    let done = done.min(cycle);
    if done >= cycle {
        format!("{done} of {cycle} work sessions · long break {long_break_mins}m")
    } else {
        format!("{done} of {cycle} work sessions · next long break {long_break_mins}m")
    }
}

fn flow_hint() -> String {
    format!("{} minutes of focus suggests a break", FLOW_BREAK_CUE / 60)
}

pub(crate) fn flow_due_text() -> String {
    format!("You have been at it {}m.", FLOW_BREAK_CUE / 60)
}

fn notice_dial(notice: Notice) -> &'static str {
    match notice {
        Notice::WorkFinished => "Work finished",
        Notice::BreakOver => "Break over",
        Notice::CountdownFinished => "Countdown finished",
    }
}

pub(crate) fn notice_sentence(notice: Notice) -> &'static str {
    match notice {
        Notice::WorkFinished => "Work finished. Break started.",
        Notice::BreakOver => "Break over.",
        Notice::CountdownFinished => "Countdown finished.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_copy_switches_during_long_break() {
        assert_eq!(
            cycle_text(0, 4, 15),
            "0 of 4 work sessions · next long break 15m"
        );
        assert_eq!(
            cycle_text(2, 4, 15),
            "2 of 4 work sessions · next long break 15m"
        );
        assert_eq!(
            cycle_text(3, 4, 15),
            "3 of 4 work sessions · next long break 15m"
        );
        assert_eq!(
            cycle_text(4, 4, 15),
            "4 of 4 work sessions · long break 15m"
        );
        assert_eq!(
            cycle_text(9, 4, 15),
            "4 of 4 work sessions · long break 15m"
        );
        assert_eq!(
            cycle_text(1, 2, 30),
            "1 of 2 work sessions · next long break 30m"
        );
    }

    #[test]
    fn notice_copy_matches_console_lines() {
        assert_eq!(notice_dial(Notice::CountdownFinished), "Countdown finished");
        assert_eq!(notice_dial(Notice::WorkFinished), "Work finished");
        assert_eq!(notice_dial(Notice::BreakOver), "Break over");
        assert_eq!(
            notice_sentence(Notice::CountdownFinished),
            "Countdown finished."
        );
        assert_eq!(
            notice_sentence(Notice::WorkFinished),
            "Work finished. Break started."
        );
        assert_eq!(notice_sentence(Notice::BreakOver), "Break over.");
    }

    #[test]
    fn flow_and_phase_copy() {
        assert_eq!(flow_hint(), "25 minutes of focus suggests a break");
        assert_eq!(flow_due_text(), "You have been at it 25m.");
        assert_eq!(mode_label(Mode::Pomodoro), "Pomodoro");
        assert_eq!(mode_label(Mode::Flowtime), "Flowtime");
        assert_eq!(mode_label(Mode::Countdown), "Countdown");
        assert_eq!(phase_label(Phase::Focus), "Focus");
        assert_eq!(phase_label(Phase::Break), "Break");
    }

    #[test]
    fn mode_track_collapses_only_for_idle_status() {
        assert!(mode_track_target(Status::Idle));
        assert!(!mode_track_target(Status::Running));
        assert!(!mode_track_target(Status::Paused));
        assert_eq!(mode_track_visible_height(0.0), 0.0);
        assert_eq!(mode_track_visible_height(1.0), 64.0);
        assert!((mode_track_visible_height(0.5) - 32.0).abs() < 0.001);
        assert_eq!(mode_track_visible_height(2.0), 64.0);
        assert_eq!(mode_track_visible_height(-1.0), 0.0);
    }

    #[test]
    fn mode_track_content_waits_for_full_row_height() {
        assert!(!mode_track_content_ready(0.0));
        assert!(!mode_track_content_ready(0.5));
        assert!(!mode_track_content_ready(0.9));
        assert!(mode_track_content_ready(0.95));
        assert!(mode_track_content_ready(1.0));
    }

    #[test]
    fn idle_dial_line_prompts_only_without_selected_task() {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let dir =
            std::env::temp_dir().join(format!("ammolite-console-test-{}", std::process::id()));
        let store = crate::model::Store::from_dir(dir.clone());
        let mut app = App::new(store, 1_700_000_000);
        assert_eq!(
            dial_line(&app, 1_700_000_000, &p).map(|(text, _)| text),
            Some("Select a task to begin")
        );
        app.add_text = "Task".to_owned();
        app.add_task(1_700_000_000);
        app.selected = Some(app.state.tasks[0].id);
        assert_eq!(dial_line(&app, 1_700_000_000, &p), None);
        app.notice = Some(Notice::CountdownFinished);
        assert_eq!(
            dial_line(&app, 1_700_000_000, &p).map(|(text, _)| text),
            Some("Countdown finished")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
