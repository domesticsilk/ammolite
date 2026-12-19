use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Key, Label, Layout, Margin, Pos2,
    Rect, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2,
    WidgetInfo,
};

use crate::app::{App, EditKind, Focus};
use crate::model::Task;
use crate::motion;
use crate::tags;
use crate::theme::{font, mono, Palette, Weight};
use crate::timer::fmt_total;
use crate::ui::widgets;

const TOOLTIP: &str = "Stop the timer to change tasks";
const ROW_HEIGHT: f32 = 48.0;
const COMPOSER_HEIGHT: f32 = 48.0;
const PLUS_WIDTH: f32 = 44.0;
const ADD_WIDTH: f32 = 64.0;
const DELETE_WIDTH: f32 = 44.0;
const TAG_GAP: f32 = 2.0;

fn stacked_line_tops(row_rect: Rect, title_h: f32, tags_h: f32, gap: f32) -> (f32, f32) {
    let total = title_h + gap + tags_h;
    let title_top = row_rect.center().y - total / 2.0;
    (title_top, title_top + title_h + gap)
}

fn delete_rect(row_rect: Rect) -> Rect {
    Rect::from_min_size(
        Pos2::new(row_rect.right() - DELETE_WIDTH, row_rect.center().y - 22.0),
        Vec2::new(DELETE_WIDTH, 44.0),
    )
}

pub fn ledger(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let width = ui.available_width().max(0.0);
    if width <= 0.0 {
        return;
    }

    let open_count = app.state.tasks.iter().filter(|t| !t.done).count();
    let done_count = app.state.tasks.iter().filter(|t| t.done).count();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(
            RichText::new("Tasks")
                .font(font(Weight::Semibold, 16.0))
                .color(p.ink),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{open_count} open"))
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            );
        });
    });
    ui.add_space(8.0);

    quick_add(ui, app, now, width, p);
    ui.add_space(12.0);

    if app.state.tasks.is_empty() {
        empty_state(ui, p);
    }

    let open: Vec<Task> = app
        .state
        .tasks
        .iter()
        .filter(|t| !t.done)
        .cloned()
        .collect();
    for task in &open {
        open_row(ui, app, task, now, width, p);
    }

    if done_count > 0 {
        done_fold(ui, app, done_count, width, p);
        let done: Vec<Task> = app.state.tasks.iter().filter(|t| t.done).cloned().collect();
        let reduced = motion::reduced(ui.ctx());
        for task in &done {
            let _ = motion::expand(
                ui.ctx(),
                Id::unique(("ammolite_done_row_fade", task.id)),
                app.done_open,
                motion::FADE,
                reduced,
            );
        }
        if app.done_open {
            for task in &done {
                let fade = motion::expand(
                    ui.ctx(),
                    Id::unique(("ammolite_done_row_fade", task.id)),
                    true,
                    motion::FADE,
                    reduced,
                );
                ui.scope(|ui| {
                    ui.multiply_opacity(fade);
                    done_row(ui, app, task, now, width, p);
                });
            }
        }
    }

    ui.add_space(16.0);
    ui.add(
        Label::new(
            RichText::new("A add · Enter start · E edit · Del delete")
                .font(font(Weight::Medium, 12.0))
                .color(p.ink_muted),
        )
        .wrap(),
    );
}

fn empty_state(ui: &mut Ui, p: &Palette) {
    ui.add_space(12.0);
    ui.label(
        RichText::new("No tasks yet.")
            .font(font(Weight::Medium, 15.0))
            .color(p.ink),
    );
    ui.add_space(2.0);
    ui.add(
        Label::new(
            RichText::new("Write down the first thing you want to finish.")
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(8.0);
}

pub(crate) fn can_add(text: &str) -> bool {
    !tags::parse(text).title.is_empty()
}

fn quick_add(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let id = crate::app::quick_add_id();
    let ctx = ui.ctx().clone();
    let reduced = motion::reduced(&ctx);
    let (track_rect, track_resp) =
        ui.allocate_exact_size(Vec2::new(width, COMPOSER_HEIGHT), Sense::hover());
    let hovered = ui.rect_contains_pointer(track_rect);
    let border_t = motion::ease(
        &ctx,
        track_resp.id.with("hover"),
        hovered,
        motion::FAST,
        reduced,
    );
    let radius = CornerRadius::same(6);
    let painter = ui.painter();
    painter.rect_filled(track_rect, radius, p.surface);
    painter.rect_stroke(
        track_rect,
        radius,
        Stroke::new(1.0, widgets::mix(p.line, p.ink_muted, border_t)),
        StrokeKind::Inside,
    );

    let plus_rect = Rect::from_min_size(track_rect.min, Vec2::new(PLUS_WIDTH, COMPOSER_HEIGHT));
    let add_rect = Rect::from_min_size(
        Pos2::new(track_rect.right() - 2.0 - ADD_WIDTH, track_rect.top() + 2.0),
        Vec2::new(ADD_WIDTH, 44.0),
    );
    let field_rect = Rect::from_min_max(
        Pos2::new(plus_rect.right() + 4.0, track_rect.top() + 2.0),
        Pos2::new(add_rect.left() - 6.0, track_rect.bottom() - 2.0),
    );

    let plus_resp = ui.interact(
        plus_rect,
        ui.scope_id().with("composer_plus"),
        Sense::click(),
    );
    let plus_t = motion::ease(
        &ctx,
        plus_resp.id.with("hover"),
        plus_resp.hovered(),
        motion::FAST,
        reduced,
    );
    let plus_clicked = plus_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked();

    let had_focus = ui.memory(|m| m.has_focus(id));
    let enabled = can_add(&app.add_text);
    let output = {
        let mut field_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(field_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        TextEdit::singleline(&mut app.add_text)
            .id(id)
            .hint_text(
                RichText::new("Add a task… #tag t1.5h")
                    .font(font(Weight::Medium, 15.0))
                    .color(p.ink_muted),
            )
            .font(font(Weight::Medium, 15.0))
            .text_color(p.ink)
            .align(Align2::LEFT_CENTER)
            .frame(Frame::NONE)
            .margin(Margin::symmetric(6, 11))
            .desired_width(field_rect.width())
            .min_size(Vec2::new(field_rect.width(), 44.0))
            .show(&mut field_ui)
    };
    let response = output.response.response;

    let add_resp = ui.interact(add_rect, ui.scope_id().with("composer_add"), Sense::click());
    let add_hovered = enabled && add_resp.hovered();
    let add_pressed = enabled && add_resp.is_pointer_button_down_on();
    let (add_hover_t, add_press_t) =
        widgets::state_times(&ctx, add_resp.id, add_hovered, add_pressed);
    let add_clicked = enabled && add_resp.clicked();
    add_resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, "Add task"));
    let _ = if enabled {
        add_resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        add_resp
    };

    let plus_center = plus_rect.center();
    let arm = 6.0;
    let plus_color = widgets::mix(p.ink_muted, p.ink, plus_t);
    let plus_stroke = Stroke::new(1.5, plus_color);
    ui.painter().line_segment(
        [
            Pos2::new(plus_center.x - arm, plus_center.y),
            Pos2::new(plus_center.x + arm, plus_center.y),
        ],
        plus_stroke,
    );
    ui.painter().line_segment(
        [
            Pos2::new(plus_center.x, plus_center.y - arm),
            Pos2::new(plus_center.x, plus_center.y + arm),
        ],
        plus_stroke,
    );

    let add_radius = CornerRadius::same(4);
    let (add_fill, add_text) = if enabled {
        widgets::primary_colors(add_hover_t, add_press_t, p)
    } else {
        (p.surface, p.ink_muted)
    };
    ui.painter().rect_filled(add_rect, add_radius, add_fill);
    if !enabled {
        ui.painter().rect_stroke(
            add_rect,
            add_radius,
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
    }
    let add_shift = if enabled && add_pressed { 1.0 } else { 0.0 };
    ui.painter().text(
        add_rect.center() + Vec2::new(0.0, add_shift),
        Align2::CENTER_CENTER,
        "Add",
        font(Weight::Semibold, 14.0),
        add_text,
    );

    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    let escape = ui.input(|i| i.key_pressed(Key::Escape));
    if response.clicked() {
        app.commit_edit(now);
        app.focus = Focus::Add;
    } else if response.has_focus() && app.editing.is_some() {
        app.commit_edit(now);
    }
    if plus_clicked {
        app.commit_edit(now);
        app.focus = Focus::Add;
        ui.memory_mut(|m| m.request_focus(id));
    }
    if (had_focus || response.has_focus()) && app.editing.is_none() {
        if escape {
            app.add_text.clear();
            response.surrender_focus();
            app.focus = Focus::None;
        } else if enter || add_clicked {
            app.add_task(now);
            ui.memory_mut(|m| m.request_focus(id));
            app.focus = Focus::Add;
        }
    } else if add_clicked {
        app.commit_edit(now);
        app.add_task(now);
        ui.memory_mut(|m| m.request_focus(id));
        app.focus = Focus::Add;
    }
    if app.focus == Focus::Add || response.has_focus() {
        app.reveal_focus(ui, track_rect);
    }
}

/// Right-hand time readout: logged time, the `t1.5h` estimate, or both as
/// `logged / estimate` so progress against the plan is visible at a glance.
fn time_meta(task: &Task) -> Option<String> {
    match (task.logged_secs, task.estimate_mins) {
        (0, None) => None,
        (logged, None) => Some(fmt_total(logged)),
        (0, Some(mins)) => Some(format!("est {}", fmt_total(mins as u64 * 60))),
        (logged, Some(mins)) => Some(format!(
            "{} / {}",
            fmt_total(logged),
            fmt_total(mins as u64 * 60)
        )),
    }
}

fn task_label(task: &Task) -> String {
    let label = tags::labeled(&task.title, &task.tags);
    match task.estimate_mins {
        Some(mins) => format!("{label}, estimated {}", fmt_total(mins as u64 * 60)),
        None => label,
    }
}

fn open_row(ui: &mut Ui, app: &mut App, task: &Task, now: i64, width: f32, p: &Palette) {
    let active = app.timer_active();
    let bound = active && app.state.timer.task_id == Some(task.id);
    let selected = app.selected == Some(task.id);
    let editing_this = app.editing.as_ref().is_some_and(|e| e.task_id == task.id);
    let label = task_label(task);
    let sense = Sense::click();
    let (row_rect, row_resp) = widgets::allocate(ui, Vec2::new(width, ROW_HEIGHT), sense, !active);
    let row_resp = if !active && !editing_this {
        row_resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        row_resp
    };
    let row_hovered = ui.rect_contains_pointer(row_rect);
    let reduced = motion::reduced(ui.ctx());
    let hover_t = motion::ease(
        ui.ctx(),
        row_resp.id.with("hover"),
        row_hovered && !active && !editing_this,
        motion::FAST,
        reduced,
    );
    let painter = ui.painter();

    if selected || hover_t > 0.0 {
        let radius = CornerRadius::same(2);
        if selected {
            painter.rect_filled(row_rect, radius, p.surface);
            painter.rect_stroke(
                row_rect.shrink(0.5),
                radius,
                Stroke::new(1.0, p.line),
                StrokeKind::Inside,
            );
        } else {
            painter.rect_filled(row_rect, radius, widgets::overlay(p.surface, hover_t));
        }
    }
    if selected && app.focus == Focus::Row && !editing_this {
        app.reveal_focus(ui, row_rect);
    }
    let separator_y = row_rect.bottom() - 0.5;
    painter.line_segment(
        [
            Pos2::new(row_rect.left(), separator_y),
            Pos2::new(row_rect.right(), separator_y),
        ],
        Stroke::new(1.0, p.line),
    );

    let cb_rect = Rect::from_min_size(
        Pos2::new(row_rect.left(), row_rect.center().y - 22.0),
        Vec2::new(44.0, 44.0),
    );
    let del_rect = delete_rect(row_rect);
    let time_right = del_rect.left() - 6.0;
    let time_galley = time_meta(task)
        .map(|meta| painter.layout_no_wrap(meta, mono(Weight::Medium, 12.5), p.ink_muted));
    let time_left = time_galley
        .as_ref()
        .map(|g| time_right - g.size().x)
        .unwrap_or(time_right);

    let title_x = cb_rect.right() + 2.0;
    let title_text_x = title_x + if bound { 10.0 } else { 0.0 };
    let title_max_w = (time_left - 8.0 - title_text_x).max(20.0);
    let title_rect = Rect::from_min_max(
        Pos2::new(title_x, row_rect.top() + 2.0),
        Pos2::new(
            (time_left - 4.0).max(title_x + 20.0),
            row_rect.bottom() - 2.0,
        ),
    );

    let title_color = if active {
        widgets::mix(p.ink, p.bg, 0.38)
    } else {
        p.ink
    };

    if bound {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(title_x + 1.0, row_rect.center().y - 2.0),
                Vec2::splat(4.0),
            ),
            CornerRadius::ZERO,
            p.accent,
        );
    }

    if let Some(galley) = time_galley {
        let pos = Pos2::new(
            time_right - galley.size().x,
            row_rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, p.ink_muted);
    }

    // Checkbox cell.
    let mut cb_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(cb_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let cb_resp = widgets::checkbox(&mut cb_ui, task.done, !active, p, &label);
    if cb_resp.clicked() && !active {
        app.toggle_done(task.id, now);
        app.focus = Focus::Row;
    }
    if active {
        cb_resp.on_disabled_hover_text(TOOLTIP);
    }

    if !active {
        let pointer_in_title = row_resp
            .interact_pointer_pos()
            .is_some_and(|pos| title_rect.contains(pos));
        if row_resp.double_clicked() && !editing_this && pointer_in_title {
            app.selected = Some(task.id);
            app.focus = Focus::Row;
            app.start_edit(task.id);
        } else if row_resp.clicked() && !editing_this {
            app.selected = Some(task.id);
            app.focus = Focus::Row;
        }
    }
    row_resp.widget_info(|| WidgetInfo::selected(Role::Button, !active, selected, label.clone()));
    if active {
        row_resp.on_disabled_hover_text(TOOLTIP);
    }

    if editing_this {
        let edit_rect = Rect::from_min_size(
            Pos2::new(title_x, row_rect.center().y - 22.0),
            Vec2::new(title_rect.width(), 44.0),
        );
        inline_edit(ui, app, now, edit_rect, p);
    } else {
        let color = title_color;
        let title_galley = truncated(
            ui,
            &task.title,
            font(Weight::Medium, 15.0),
            color,
            title_max_w,
        );
        if task.tags.is_empty() {
            let pos = Pos2::new(
                title_text_x,
                row_rect.center().y - title_galley.size().y / 2.0,
            );
            ui.painter().galley(pos, title_galley, color);
        } else {
            let tags_galley = truncated(
                ui,
                &tags::hashtags(&task.tags),
                font(Weight::Medium, 12.5),
                p.ink_muted,
                title_max_w,
            );
            let (title_top, tags_top) = stacked_line_tops(
                row_rect,
                title_galley.size().y,
                tags_galley.size().y,
                TAG_GAP,
            );
            ui.painter()
                .galley(Pos2::new(title_text_x, title_top), title_galley, color);
            ui.painter()
                .galley(Pos2::new(title_text_x, tags_top), tags_galley, p.ink_muted);
        }
    }

    if !active && (row_hovered || selected) {
        let resp = ui.interact(
            del_rect,
            ui.scope_id().with(("row_delete", task.id)),
            Sense::click(),
        );
        let hover_t = motion::ease(
            ui.ctx(),
            resp.id.with("hover"),
            resp.hovered(),
            motion::FAST,
            reduced,
        );
        let color = widgets::mix(p.ink_muted, p.danger, hover_t);
        let center = del_rect.center();
        let arm = 5.0;
        let stroke = Stroke::new(1.5, color);
        ui.painter().line_segment(
            [
                Pos2::new(center.x - arm, center.y - arm),
                Pos2::new(center.x + arm, center.y + arm),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                Pos2::new(center.x + arm, center.y - arm),
                Pos2::new(center.x - arm, center.y + arm),
            ],
            stroke,
        );
        if hover_t > 0.0 {
            ui.painter().rect_stroke(
                del_rect.shrink(4.0),
                CornerRadius::same(2),
                Stroke::new(1.0, widgets::overlay(p.danger, hover_t)),
                StrokeKind::Inside,
            );
        }
        resp.widget_info(|| {
            WidgetInfo::labeled(Role::Button, true, format!("Delete {}", task.title))
        });
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            app.delete_task(task.id, now);
            app.focus = Focus::Row;
        }
    }
}

fn inline_edit(ui: &mut Ui, app: &mut App, now: i64, rect: Rect, p: &Palette) {
    let pending = app.edit_focus_pending;
    let task_id = app.editing.as_ref().map(|e| e.task_id).unwrap_or(0);
    let edit_id = Id::unique(("ammolite_inline_edit", task_id));
    let (enter, escape, response) = {
        let Some(edit) = app.editing.as_mut() else {
            return;
        };
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let hint = if edit.kind == EditKind::Log {
            "Log time\u{2026} 25m, 1h30m"
        } else {
            ""
        };
        let output = TextEdit::singleline(&mut edit.text)
            .id(edit_id)
            .hint_text(hint)
            .font(font(Weight::Medium, 15.0))
            .text_color(p.ink)
            .frame(
                Frame::NONE
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(2),
            )
            .margin(Margin::symmetric(8, 11))
            .desired_width(rect.width())
            .min_size(Vec2::new(rect.width(), 44.0))
            .show(&mut child);
        if pending {
            output.response.request_focus();
        }
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        let escape = ui.input(|i| i.key_pressed(Key::Escape));
        (enter, escape, output.response.response)
    };
    if pending {
        app.edit_focus_pending = false;
        app.reveal_focus(ui, rect);
    }
    if escape {
        app.cancel_edit();
    } else if enter || response.lost_focus() {
        app.commit_edit(now);
    }
}

fn done_fold(ui: &mut Ui, app: &mut App, done_count: usize, width: f32, p: &Palette) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ROW_HEIGHT), Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), resp.id, hovered, pressed);
    let fill_t = hover_t.max(press_t);
    if fill_t > 0.0 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(2),
            widgets::overlay(p.surface, fill_t),
        );
    }
    let label_color = motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t);
    let center = Pos2::new(rect.left() + 18.0, rect.center().y);
    let points = if app.done_open {
        vec![
            Pos2::new(center.x - 3.5, center.y - 2.0),
            Pos2::new(center.x + 3.5, center.y - 2.0),
            Pos2::new(center.x, center.y + 3.0),
        ]
    } else {
        vec![
            Pos2::new(center.x - 2.0, center.y - 3.5),
            Pos2::new(center.x + 3.0, center.y),
            Pos2::new(center.x - 2.0, center.y + 3.5),
        ]
    };
    ui.painter()
        .add(Shape::convex_polygon(points, label_color, Stroke::NONE));
    ui.painter().text(
        Pos2::new(rect.left() + 32.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("Done ({done_count})"),
        font(Weight::Medium, 13.5),
        label_color,
    );
    if app.focus == Focus::DoneFold {
        app.reveal_focus(ui, rect);
    }
    let state = if app.done_open {
        "expanded"
    } else {
        "collapsed"
    };
    let label = format!("Done ({done_count}), {state}");
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label.clone()));
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        app.done_open = !app.done_open;
        app.focus = Focus::DoneFold;
    }
}

fn done_row(ui: &mut Ui, app: &mut App, task: &Task, now: i64, width: f32, p: &Palette) {
    let active = app.timer_active();
    let focused = !active && app.focus == Focus::DoneRow && app.done_selected == Some(task.id);
    let label = task_label(task);
    let (row_rect, row_resp) =
        widgets::allocate(ui, Vec2::new(width, ROW_HEIGHT), Sense::click(), !active);
    let row_resp = if !active {
        row_resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        row_resp
    };
    let row_hovered = !active && ui.rect_contains_pointer(row_rect);
    let reduced = motion::reduced(ui.ctx());
    let hover_t = motion::ease(
        ui.ctx(),
        row_resp.id.with("hover"),
        row_hovered,
        motion::FAST,
        reduced,
    );
    let painter = ui.painter();
    if focused {
        let radius = CornerRadius::same(2);
        painter.rect_filled(row_rect, radius, p.surface);
    } else if hover_t > 0.0 {
        let radius = CornerRadius::same(2);
        painter.rect_filled(row_rect, radius, widgets::overlay(p.surface, hover_t));
    }
    if focused {
        let radius = CornerRadius::same(2);
        painter.rect_stroke(
            row_rect.shrink(0.5),
            radius,
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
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
        app.reveal_focus(ui, row_rect);
    }

    let cb_rect = Rect::from_min_size(
        Pos2::new(row_rect.left(), row_rect.center().y - 22.0),
        Vec2::new(44.0, 44.0),
    );
    let del_rect = delete_rect(row_rect);
    let time_right = del_rect.left() - 6.0;
    let time_galley = time_meta(task)
        .map(|meta| painter.layout_no_wrap(meta, mono(Weight::Medium, 12.5), p.ink_muted));
    let time_left = time_galley
        .as_ref()
        .map(|g| time_right - g.size().x)
        .unwrap_or(time_right);
    if let Some(galley) = time_galley {
        let pos = Pos2::new(
            time_right - galley.size().x,
            row_rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, p.ink_muted);
    }

    let title_x = cb_rect.right() + 2.0;
    let title_max_w = (time_left - 8.0 - title_x).max(20.0);
    let title_color = p.ink_muted;
    let title_galley = truncated(
        ui,
        &task.title,
        font(Weight::Medium, 15.0),
        title_color,
        title_max_w,
    );
    let tags_galley = if task.tags.is_empty() {
        None
    } else {
        Some(truncated(
            ui,
            &tags::hashtags(&task.tags),
            font(Weight::Medium, 12.5),
            p.ink_muted,
            title_max_w,
        ))
    };
    let (title_pos, tags_pos) = if let Some(tags_galley) = &tags_galley {
        let (title_top, tags_top) = stacked_line_tops(
            row_rect,
            title_galley.size().y,
            tags_galley.size().y,
            TAG_GAP,
        );
        (
            Pos2::new(title_x, title_top),
            Some(Pos2::new(title_x, tags_top)),
        )
    } else {
        (
            Pos2::new(title_x, row_rect.center().y - title_galley.size().y / 2.0),
            None,
        )
    };
    let size = title_galley.size();
    ui.painter().galley(title_pos, title_galley, title_color);
    if let (Some(tags_galley), Some(tags_pos)) = (tags_galley, tags_pos) {
        ui.painter().galley(tags_pos, tags_galley, p.ink_muted);
    }
    if task.title.chars().count() > 0 {
        let strike_y = title_pos.y + size.y / 2.0 + 1.0;
        ui.painter().line_segment(
            [
                Pos2::new(title_pos.x, strike_y),
                Pos2::new(title_pos.x + size.x, strike_y),
            ],
            Stroke::new(1.0, p.ink_muted),
        );
    }

    let mut cb_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(cb_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let cb_resp = widgets::checkbox(&mut cb_ui, true, !active, p, &label);
    if cb_resp.clicked() && !active {
        app.toggle_done(task.id, now);
    }
    if active {
        cb_resp.on_disabled_hover_text(TOOLTIP);
    }

    let row_clicked = !active
        && row_resp.clicked()
        && row_resp
            .interact_pointer_pos()
            .is_some_and(|pos| !cb_rect.contains(pos) && !del_rect.contains(pos));
    row_resp.widget_info(|| WidgetInfo::selected(Role::Button, !active, focused, label.clone()));
    if active {
        row_resp.on_disabled_hover_text(TOOLTIP);
    }
    if row_clicked {
        app.notice = None;
        app.done_selected = Some(task.id);
        app.focus = Focus::DoneRow;
    }

    if !active {
        let resp = ui.interact(
            del_rect,
            ui.scope_id().with(("done_delete", task.id)),
            Sense::click(),
        );
        let hover_t = motion::ease(
            ui.ctx(),
            resp.id.with("hover"),
            resp.hovered(),
            motion::FAST,
            reduced,
        );
        let color = widgets::mix(p.ink_muted, p.danger, hover_t);
        let center = del_rect.center();
        let arm = 5.0;
        let stroke = Stroke::new(1.5, color);
        ui.painter().line_segment(
            [
                Pos2::new(center.x - arm, center.y - arm),
                Pos2::new(center.x + arm, center.y + arm),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                Pos2::new(center.x + arm, center.y - arm),
                Pos2::new(center.x - arm, center.y + arm),
            ],
            stroke,
        );
        if hover_t > 0.0 {
            ui.painter().rect_stroke(
                del_rect.shrink(4.0),
                CornerRadius::same(2),
                Stroke::new(1.0, widgets::overlay(p.danger, hover_t)),
                StrokeKind::Inside,
            );
        }
        resp.widget_info(|| {
            WidgetInfo::labeled(Role::Button, true, format!("Delete {}", task.title))
        });
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            app.delete_task(task.id, now);
        }
    }
}

fn truncated(
    ui: &Ui,
    text: &str,
    font_id: egui::FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font_id, color, width.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_enabled_only_for_non_blank_text() {
        assert!(!can_add(""));
        assert!(!can_add("   "));
        assert!(!can_add(" \t\n "));
        assert!(!can_add("#tag"));
        assert!(!can_add(" #one #two "));
        assert!(can_add("a"));
        assert!(can_add("  a  "));
        assert!(can_add("a #tag"));
        assert!(can_add("س"));
        assert!(can_add("س #کار"));
        assert!(can_add("🦀"));
    }

    #[test]
    fn row_delete_target_is_at_least_44_px_square_and_flush_right() {
        let row = Rect::from_min_size(Pos2::new(20.0, 100.0), Vec2::new(390.0, ROW_HEIGHT));
        let del = delete_rect(row);
        assert_eq!(del.width(), 44.0);
        assert_eq!(del.height(), 44.0);
        assert_eq!(del.right(), row.right());
        assert_eq!(del.center().y, row.center().y);
    }

    #[test]
    fn stacked_row_lines_fit_centered_without_overlap() {
        let row = Rect::from_min_size(Pos2::new(20.0, 100.0), Vec2::new(390.0, ROW_HEIGHT));
        let title_h = 18.0;
        let tags_h = 15.0;
        let (title_top, tags_top) = stacked_line_tops(row, title_h, tags_h, TAG_GAP);
        assert!(title_top >= row.top());
        assert!(title_top + title_h <= tags_top);
        assert!(tags_top + tags_h <= row.bottom());
        let top_space = title_top - row.top();
        let bottom_space = row.bottom() - (tags_top + tags_h);
        assert!((top_space - bottom_space).abs() < 0.01);
    }
}
