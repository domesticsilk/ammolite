use std::f32::consts::FRAC_PI_2;

use chrono::NaiveDate;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Key, Label, Layout, Margin, Pos2,
    Rect, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2,
    WidgetInfo,
};

use crate::app::{App, EditKind, Focus};
use crate::model::Task;
use crate::motion;
use crate::schedule;
use crate::tags;
use crate::theme::{font, mono, Palette, Weight};
use crate::timer::fmt_total;
use crate::today;
use crate::ui::widgets;

const TOOLTIP: &str = "Stop the timer to change tasks";
const ROW_HEIGHT: f32 = 48.0;
const HEADER_HEIGHT: f32 = 44.0;
const TODAY_SUMMARY_HEIGHT: f32 = 44.0;
const TODAY_SUMMARY_PAD_X: f32 = 8.0;
const COMPOSER_HEIGHT: f32 = 48.0;
const SEARCH_HEIGHT: f32 = 48.0;
const PLUS_WIDTH: f32 = 44.0;
const ADD_WIDTH: f32 = 64.0;
const GLYPH_WIDTH: f32 = 44.0;
const DELETE_WIDTH: f32 = 44.0;
const HEADER_GAP: f32 = 8.0;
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

fn glyph_rect_before_delete(row_rect: Rect) -> Rect {
    let del = delete_rect(row_rect);
    Rect::from_min_size(
        Pos2::new(del.left() - GLYPH_WIDTH, row_rect.center().y - 22.0),
        Vec2::new(GLYPH_WIDTH, GLYPH_WIDTH),
    )
}

fn header_search_rect(header_rect: Rect, count_width: f32) -> Rect {
    let right = header_rect.right() - count_width - HEADER_GAP;
    Rect::from_min_size(
        Pos2::new(
            right - GLYPH_WIDTH,
            header_rect.center().y - GLYPH_WIDTH / 2.0,
        ),
        Vec2::new(GLYPH_WIDTH, GLYPH_WIDTH),
    )
}

fn done_reveal_height(count: usize, reveal: f32) -> f32 {
    count as f32 * ROW_HEIGHT * reveal.clamp(0.0, 1.0)
}

fn meta_parts(task: &Task, today: NaiveDate, p: &Palette) -> Vec<(String, Color32)> {
    let mut parts = Vec::new();
    if !task.tags.is_empty() {
        parts.push((tags::hashtags(&task.tags), p.ink_muted));
    }
    if let Some(due) = task.due.as_deref() {
        let (label, emphasis) = schedule::due_label(due, today);
        if !label.is_empty() {
            parts.push((label, if emphasis { p.ink } else { p.ink_muted }));
        }
    }
    if let Some(repeat) = task.repeat {
        parts.push((schedule::repeat_label(repeat).to_owned(), p.ink_muted));
    }
    if task.due.is_some() {
        if let Some(mins) = task.remind_mins {
            parts.push((schedule::fmt_remind(mins), p.ink_muted));
        }
    }
    if !task.notes.trim().is_empty() {
        parts.push(("notes".to_owned(), p.ink_muted));
    }
    if !task.checklist.is_empty() {
        let done = task.checklist.iter().filter(|item| item.done).count();
        parts.push((
            format!("checklist {done}/{}", task.checklist.len()),
            p.ink_muted,
        ));
    }
    parts
}

fn meta_job(task: &Task, today: NaiveDate, width: f32, p: &Palette) -> Option<LayoutJob> {
    let parts = meta_parts(task, today, p);
    if parts.is_empty() {
        return None;
    }
    let font_id = font(Weight::Medium, 12.5);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width.max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    for (index, (text, color)) in parts.iter().enumerate() {
        if index > 0 {
            job.append(
                " \u{b7} ",
                0.0,
                TextFormat {
                    font_id: font_id.clone(),
                    color: p.ink_muted,
                    ..Default::default()
                },
            );
        }
        job.append(
            text,
            0.0,
            TextFormat {
                font_id: font_id.clone(),
                color: *color,
                ..Default::default()
            },
        );
    }
    Some(job)
}

struct DoneFoldLayout {
    swatch: Rect,
    label_x: f32,
    chevron_center: Pos2,
}

fn done_fold_layout(rect: Rect) -> DoneFoldLayout {
    let swatch = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.center().y - 5.0),
        Vec2::splat(10.0),
    );
    DoneFoldLayout {
        swatch,
        label_x: swatch.right() + 8.0,
        chevron_center: Pos2::new(rect.right() - 16.0, rect.center().y),
    }
}

fn paint_move_glyph(painter: &egui::Painter, rect: Rect, up: bool, color: Color32) {
    let center = rect.center();
    let dir = if up { -1.0 } else { 1.0 };
    let tip_y = center.y + dir * 2.0;
    let tail_y = tip_y - dir * 8.0;
    let head_y = tip_y - dir * 4.0;
    let stroke = Stroke::new(1.5, color);
    painter.line_segment(
        [Pos2::new(center.x, tail_y), Pos2::new(center.x, tip_y)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x - 4.0, head_y),
            Pos2::new(center.x, tip_y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(center.x + 4.0, head_y),
            Pos2::new(center.x, tip_y),
        ],
        stroke,
    );
    let tray_y = center.y + 7.0;
    painter.line_segment(
        [
            Pos2::new(center.x - 6.0, tray_y),
            Pos2::new(center.x + 6.0, tray_y),
        ],
        stroke,
    );
}

pub fn ledger(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let width = ui.available_width().max(0.0);
    if width <= 0.0 {
        return;
    }

    let open_count = app.state.tasks.iter().filter(|t| !t.done).count();
    tasks_header(ui, app, now, open_count, width, p);
    ui.add_space(8.0);

    quick_add(ui, app, now, width, p);
    ui.add_space(12.0);

    if app.search_open {
        search_field(ui, app, width, p);
        ui.add_space(12.0);
    }

    today_summary_row(ui, app, now, width, p);

    let open_ids = app.visible_open();
    let done_ids = app.visible_done();
    let archived_ids = app.visible_archived();
    let filtering = app.search_filtering();
    if filtering && open_ids.is_empty() && done_ids.is_empty() && archived_ids.is_empty() {
        no_matches_state(ui, p);
    } else if app.state.tasks.is_empty() {
        empty_state(ui, p);
    }

    let open: Vec<Task> = open_ids
        .iter()
        .filter_map(|id| app.state.tasks.iter().find(|t| t.id == *id).cloned())
        .collect();
    for task in &open {
        open_row(ui, app, task, now, width, p);
    }

    let done_count = done_ids.len();
    if done_count > 0 {
        done_fold(ui, app, done_count, width, p);
        let done: Vec<Task> = done_ids
            .iter()
            .filter_map(|id| app.state.tasks.iter().find(|t| t.id == *id).cloned())
            .collect();
        let reduced = motion::reduced(ui.ctx());
        let reveal = motion::expand(
            ui.ctx(),
            Id::unique("ammolite_done_fold_reveal"),
            app.done_open,
            motion::FADE,
            reduced,
        );
        let reveal_height = done_reveal_height(done.len(), reveal);
        if reveal_height > 0.0 {
            let (area_rect, _) =
                ui.allocate_exact_size(Vec2::new(width, reveal_height), Sense::hover());
            let visible_clip = ui.clip_rect().intersect(area_rect);
            let mut rows_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(
                        area_rect.min,
                        Vec2::new(width, done.len() as f32 * ROW_HEIGHT),
                    ))
                    .layout(Layout::top_down(Align::Min)),
            );
            rows_ui.set_clip_rect(visible_clip);
            rows_ui.multiply_opacity(reveal);
            for task in &done {
                done_row(&mut rows_ui, app, task, now, width, p);
            }
        }
    }

    let archived_count = archived_ids.len();
    if archived_count > 0 {
        archive_fold(ui, app, archived_count, width, p);
        let archived_open = app.archive_fold_open();
        let reduced = motion::reduced(ui.ctx());
        let reveal = motion::expand(
            ui.ctx(),
            Id::unique("ammolite_archive_fold_reveal"),
            archived_open,
            motion::FADE,
            reduced,
        );
        let reveal_height = done_reveal_height(archived_count, reveal);
        if reveal_height > 0.0 {
            let archived: Vec<Task> = archived_ids
                .iter()
                .filter_map(|id| app.state.tasks.iter().find(|t| t.id == *id).cloned())
                .collect();
            let (area_rect, _) =
                ui.allocate_exact_size(Vec2::new(width, reveal_height), Sense::hover());
            let visible_clip = ui.clip_rect().intersect(area_rect);
            let mut rows_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(
                        area_rect.min,
                        Vec2::new(width, archived.len() as f32 * ROW_HEIGHT),
                    ))
                    .layout(Layout::top_down(Align::Min)),
            );
            rows_ui.set_clip_rect(visible_clip);
            rows_ui.multiply_opacity(reveal);
            for task in &archived {
                archived_row(&mut rows_ui, app, task, now, width, p);
            }
        }
    }

    ui.add_space(16.0);
    ui.add(
        Label::new(
            RichText::new("A add · Enter start · E edit · N details · Del delete · / search")
                .font(font(Weight::Medium, 12.0))
                .color(p.ink_muted),
        )
        .wrap(),
    );
}

fn tasks_header(ui: &mut Ui, app: &mut App, now: i64, open_count: usize, width: f32, p: &Palette) {
    let ctx = ui.ctx().clone();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, HEADER_HEIGHT), Sense::hover());
    let search_rect = {
        let painter = ui.painter();
        let tasks = painter.layout_no_wrap("Tasks".to_owned(), font(Weight::Semibold, 16.0), p.ink);
        painter.galley(
            Pos2::new(rect.left(), rect.center().y - tasks.size().y / 2.0),
            tasks,
            p.ink,
        );
        let count = painter.layout_no_wrap(
            format!("{open_count} open"),
            mono(Weight::Medium, 12.5),
            p.ink_muted,
        );
        let count_width = count.size().x;
        painter.galley(
            Pos2::new(
                rect.right() - count_width,
                rect.center().y - count.size().y / 2.0,
            ),
            count,
            p.ink_muted,
        );
        header_search_rect(rect, count_width)
    };
    let resp = ui.interact(
        search_rect,
        ui.scope_id().with("tasks_search_button"),
        Sense::click(),
    );
    let (hover_t, press_t) = widgets::state_times(
        &ctx,
        resp.id,
        resp.hovered(),
        resp.is_pointer_button_down_on(),
    );
    let fill_t = hover_t.max(press_t);
    if app.search_open || fill_t > 0.0 {
        let fill = if app.search_open {
            p.surface
        } else {
            widgets::overlay(p.surface, fill_t)
        };
        ui.painter()
            .rect_filled(search_rect, CornerRadius::same(widgets::CORNER), fill);
        if app.search_open {
            ui.painter().rect_stroke(
                search_rect.shrink(0.5),
                CornerRadius::same(widgets::CORNER),
                Stroke::new(1.0, p.line),
                StrokeKind::Inside,
            );
        }
    }
    let icon_color = if app.search_open {
        p.ink
    } else {
        motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t)
    };
    let center = search_rect.center();
    let lens = Pos2::new(center.x - 1.5, center.y - 1.5);
    ui.painter()
        .circle_stroke(lens, 5.5, Stroke::new(1.5, icon_color));
    ui.painter().line_segment(
        [
            Pos2::new(lens.x + 4.0, lens.y + 4.0),
            Pos2::new(center.x + 7.0, center.y + 7.0),
        ],
        Stroke::new(1.5, icon_color),
    );
    let search_label = if app.search_open {
        "Close search"
    } else {
        "Search tasks"
    };
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, search_label));
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.commit_edit(now);
        let opening = !app.search_open;
        app.toggle_search();
        app.reveal_pending = opening;
    }
}

fn today_summary_row(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let ctx = ui.ctx().clone();
    let today = schedule::local_date(now);
    let summary = today::summarize(&app.state.tasks, today);
    let main_text = today::summary_main_text(summary);
    let overdue_text = today::summary_overdue_text(summary);

    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(width, TODAY_SUMMARY_HEIGHT), Sense::click());
    let (hover_t, press_t) = widgets::state_times(
        &ctx,
        resp.id,
        resp.hovered(),
        resp.is_pointer_button_down_on(),
    );
    let fill_t = hover_t.max(press_t);
    let painter = ui.painter();
    if fill_t > 0.0 {
        painter.rect_filled(
            rect,
            CornerRadius::same(widgets::CORNER),
            widgets::overlay(p.surface, fill_t),
        );
    }
    let y = rect.bottom() - 0.5;
    painter.line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(1.0, p.line),
    );
    if app.focus == Focus::TodaySummary {
        painter.rect_stroke(
            rect,
            CornerRadius::same(widgets::CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
        app.reveal_focus(ui, rect);
    }

    let plan_color = motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t);
    let plan_galley =
        painter.layout_no_wrap("Plan".to_owned(), font(Weight::Medium, 12.5), plan_color);
    let plan_x = rect.right() - TODAY_SUMMARY_PAD_X - plan_galley.size().x;
    painter.galley(
        Pos2::new(plan_x, rect.center().y - plan_galley.size().y / 2.0),
        plan_galley,
        plan_color,
    );

    let mut job = LayoutJob::default();
    job.append(
        &main_text,
        0.0,
        TextFormat {
            font_id: font(Weight::Medium, 12.5),
            color: p.ink_muted,
            ..Default::default()
        },
    );
    if let Some(overdue) = overdue_text {
        job.append(
            " · ",
            0.0,
            TextFormat {
                font_id: font(Weight::Medium, 12.5),
                color: p.ink_muted,
                ..Default::default()
            },
        );
        job.append(
            &overdue,
            0.0,
            TextFormat {
                font_id: font(Weight::Medium, 12.5),
                color: p.accent,
                ..Default::default()
            },
        );
    }
    let left_x = rect.left() + TODAY_SUMMARY_PAD_X;
    let left_clip = ui.clip_rect().intersect(Rect::from_min_max(
        Pos2::new(left_x, rect.top()),
        Pos2::new((plan_x - 8.0).max(left_x), rect.bottom()),
    ));
    let left_galley = painter.layout_job(job);
    painter.with_clip_rect(left_clip).galley(
        Pos2::new(left_x, rect.center().y - left_galley.size().y / 2.0),
        left_galley,
        p.ink_muted,
    );

    resp.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, today::summary_access_label(summary))
    });
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.open_plan_today(now);
    }
}

fn search_field(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let ctx = ui.ctx().clone();
    let id = crate::app::search_id();
    let (track_rect, track_resp) =
        ui.allocate_exact_size(Vec2::new(width, SEARCH_HEIGHT), Sense::hover());
    let hovered = ui.rect_contains_pointer(track_rect);
    let reduced = motion::reduced(&ctx);
    let hover_t = motion::ease(
        &ctx,
        track_resp.id.with("hover"),
        hovered,
        motion::FAST,
        reduced,
    );
    let active = app.focus == Focus::Search;
    let radius = CornerRadius::same(widgets::CORNER);
    let border = if active {
        p.ink_muted
    } else {
        widgets::mix(p.line, p.ink_muted, hover_t)
    };
    ui.painter().rect_filled(track_rect, radius, p.surface);
    ui.painter().rect_stroke(
        track_rect,
        radius,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let field_rect = track_rect.shrink(2.0);
    let output = {
        let mut field_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(field_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        TextEdit::singleline(&mut app.search_query)
            .id(id)
            .hint_text(
                RichText::new("Search tasks")
                    .font(font(Weight::Medium, 15.0))
                    .color(p.ink_muted),
            )
            .font(font(Weight::Medium, 15.0))
            .text_color(p.ink)
            .frame(Frame::NONE.inner_margin(Margin::symmetric(10, 11)))
            .desired_width(field_rect.width())
            .min_size(Vec2::new(field_rect.width(), 44.0))
            .show(&mut field_ui)
    };
    let response = output.response.response;
    if response.clicked() || response.gained_focus() {
        app.focus = Focus::Search;
    }
    if app.focus == Focus::Search {
        if !response.has_focus() {
            response.request_focus();
        }
        app.reveal_focus(ui, track_rect);
    }
    if response.changed() {
        app.normalize_filtered_selection();
    }
}

fn no_matches_state(ui: &mut Ui, p: &Palette) {
    ui.add_space(12.0);
    empty_heading(ui, "No tasks match.", p);
    ui.add_space(8.0);
}

fn empty_state(ui: &mut Ui, p: &Palette) {
    ui.add_space(12.0);
    empty_heading(ui, "No tasks yet.", p);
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

fn empty_heading(ui: &mut Ui, text: &str, p: &Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        widgets::hatch_tile(ui, 16.0, p);
        ui.add(
            Label::new(
                RichText::new(text)
                    .font(font(Weight::Medium, 15.0))
                    .color(p.ink),
            )
            .wrap(),
        );
    });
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
    let radius = CornerRadius::same(widgets::CORNER);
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
            .frame(Frame::NONE.inner_margin(Margin::symmetric(6, 11)))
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

    let add_radius = CornerRadius::same(widgets::CORNER);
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
    let add_shift = if enabled { add_press_t } else { 0.0 };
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

fn task_label(task: &Task, now: i64, include_schedule: bool) -> String {
    let label = tags::labeled(&task.title, &task.tags);
    let label = match task.estimate_mins {
        Some(mins) => format!("{label}, estimated {}", fmt_total(mins as u64 * 60)),
        None => label,
    };
    if include_schedule {
        if let Some(summary) = schedule::schedule_summary(task, schedule::local_date(now)) {
            return format!("{label}, {summary}");
        }
    }
    label
}

fn open_row(ui: &mut Ui, app: &mut App, task: &Task, now: i64, width: f32, p: &Palette) {
    let active = app.timer_active();
    let bound = active && app.state.timer.task_id == Some(task.id);
    let selected = app.selected == Some(task.id);
    let editing_this = app.editing.as_ref().is_some_and(|e| e.task_id == task.id);
    let today = schedule::local_date(now);
    let label = task_label(task, now, true);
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
    let active_t = motion::ease(
        ui.ctx(),
        row_resp.id.with("active"),
        active,
        motion::FAST,
        reduced,
    );
    let bound_t = motion::ease(
        ui.ctx(),
        row_resp.id.with("bound"),
        bound,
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
    let details_rect = glyph_rect_before_delete(row_rect);
    let del_rect = delete_rect(row_rect);
    let time_right = details_rect.left() - 6.0;
    let time_galley = time_meta(task)
        .map(|meta| painter.layout_no_wrap(meta, mono(Weight::Medium, 12.5), p.ink_muted));
    let time_left = time_galley
        .as_ref()
        .map(|g| time_right - g.size().x)
        .unwrap_or(time_right);

    let title_x = cb_rect.right() + 2.0;
    let title_text_x = title_x + 10.0 * bound_t;
    let title_max_w = (time_left - 8.0 - title_text_x).max(20.0);
    let title_rect = Rect::from_min_max(
        Pos2::new(title_x, row_rect.top() + 2.0),
        Pos2::new(
            (time_left - 4.0).max(title_x + 20.0),
            row_rect.bottom() - 2.0,
        ),
    );

    let title_color = widgets::mix(p.ink, widgets::mix(p.ink, p.bg, 0.38), active_t);

    if bound_t > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(title_x + 1.0, row_rect.center().y - 2.0),
                Vec2::splat(4.0),
            ),
            CornerRadius::ZERO,
            widgets::overlay(p.accent, bound_t),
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
        let meta_galley =
            meta_job(task, today, title_max_w, p).map(|job| ui.painter().layout_job(job));
        if let Some(meta_galley) = meta_galley {
            let (title_top, meta_top) = stacked_line_tops(
                row_rect,
                title_galley.size().y,
                meta_galley.size().y,
                TAG_GAP,
            );
            ui.painter()
                .galley(Pos2::new(title_text_x, title_top), title_galley, color);
            ui.painter()
                .galley(Pos2::new(title_text_x, meta_top), meta_galley, p.ink_muted);
        } else {
            let pos = Pos2::new(
                title_text_x,
                row_rect.center().y - title_galley.size().y / 2.0,
            );
            ui.painter().galley(pos, title_galley, color);
        }
    }

    let delete_target = !active && (row_hovered || selected);
    let delete_t = motion::ease(
        ui.ctx(),
        ui.scope_id().with(("row_delete_show", task.id)),
        delete_target,
        motion::FAST,
        reduced,
    );
    if delete_t > 0.0 {
        let resp = delete_target.then(|| {
            ui.interact(
                del_rect,
                ui.scope_id().with(("row_delete", task.id)),
                Sense::click(),
            )
        });
        let hover_t = resp.as_ref().map_or(0.0, |resp| {
            motion::ease(
                ui.ctx(),
                resp.id.with("hover"),
                resp.hovered(),
                motion::FAST,
                reduced,
            )
        });
        let color = widgets::overlay(widgets::mix(p.ink_muted, p.danger, hover_t), delete_t);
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
        let box_t = hover_t * delete_t;
        if box_t > 0.0 {
            ui.painter().rect_stroke(
                del_rect.shrink(4.0),
                CornerRadius::same(2),
                Stroke::new(1.0, widgets::overlay(p.danger, box_t)),
                StrokeKind::Inside,
            );
        }
        if let Some(resp) = resp {
            resp.widget_info(|| {
                WidgetInfo::labeled(Role::Button, true, format!("Delete {}", task.title))
            });
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.delete_task(task.id, now);
                app.focus = Focus::Row;
            }
        }
    }

    let details_resp = ui.interact(
        details_rect,
        ui.scope_id().with(("row_details", task.id)),
        Sense::click(),
    );
    let details_hover = motion::ease(
        ui.ctx(),
        details_resp.id.with("hover"),
        details_resp.hovered(),
        motion::FAST,
        reduced,
    );
    let details_color = widgets::mix(p.ink_muted, p.ink, details_hover);
    let center = details_rect.center();
    let stroke = Stroke::new(1.5, details_color);
    for offset in [-6.0, 0.0, 6.0] {
        ui.painter().circle_filled(
            Pos2::new(center.x - 7.0, center.y + offset),
            1.2,
            details_color,
        );
        ui.painter().line_segment(
            [
                Pos2::new(center.x - 3.5, center.y + offset),
                Pos2::new(center.x + 8.0, center.y + offset),
            ],
            stroke,
        );
    }
    details_resp.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            format!("Open notes and checklist for {}", task.title),
        )
    });
    if details_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
    {
        app.selected = Some(task.id);
        app.open_task_details(now);
        app.focus = Focus::DetailsBack;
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
            .align(Align2::LEFT_CENTER)
            .frame(
                Frame::NONE
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(2)
                    .inner_margin(Margin::symmetric(8, 11)),
            )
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
            CornerRadius::same(widgets::CORNER),
            widgets::overlay(p.surface, fill_t),
        );
    }
    let label_color = motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t);
    let reduced = motion::reduced(ui.ctx());
    let open_t = motion::expand(
        ui.ctx(),
        Id::unique("ammolite_done_fold_chevron"),
        app.done_open,
        motion::FADE,
        reduced,
    );
    let layout = done_fold_layout(rect);
    widgets::hatch_swatch(ui.painter(), layout.swatch, p);
    let mut job = LayoutJob::default();
    let label_font = font(Weight::Medium, 13.5);
    job.append(
        "Done (",
        0.0,
        TextFormat {
            font_id: label_font.clone(),
            color: label_color,
            ..Default::default()
        },
    );
    job.append(
        &done_count.to_string(),
        0.0,
        TextFormat {
            font_id: mono(Weight::Medium, 12.5),
            color: label_color,
            ..Default::default()
        },
    );
    job.append(
        ")",
        0.0,
        TextFormat {
            font_id: label_font,
            color: label_color,
            ..Default::default()
        },
    );
    let label_galley = ui.painter().layout_job(job);
    ui.painter().galley(
        Pos2::new(
            layout.label_x,
            rect.center().y - label_galley.size().y / 2.0,
        ),
        label_galley,
        label_color,
    );
    let center = layout.chevron_center;
    let (sin, cos) = (FRAC_PI_2 * open_t).sin_cos();
    let points: Vec<Pos2> = [
        Pos2::new(-2.0, -3.5),
        Pos2::new(3.0, 0.0),
        Pos2::new(-2.0, 3.5),
    ]
    .into_iter()
    .map(|offset| {
        Pos2::new(
            center.x + offset.x * cos - offset.y * sin,
            center.y + offset.x * sin + offset.y * cos,
        )
    })
    .collect();
    ui.painter()
        .add(Shape::convex_polygon(points, label_color, Stroke::NONE));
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

fn archive_fold(ui: &mut Ui, app: &mut App, archived_count: usize, width: f32, p: &Palette) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ROW_HEIGHT), Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), resp.id, hovered, pressed);
    let fill_t = hover_t.max(press_t);
    if fill_t > 0.0 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(widgets::CORNER),
            widgets::overlay(p.surface, fill_t),
        );
    }
    let label_color = motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t);
    let reduced = motion::reduced(ui.ctx());
    let open = app.archive_fold_open();
    let open_t = motion::expand(
        ui.ctx(),
        Id::unique("ammolite_archive_fold_chevron"),
        open,
        motion::FADE,
        reduced,
    );
    let layout = done_fold_layout(rect);
    widgets::hatch_swatch(ui.painter(), layout.swatch, p);
    let mut job = LayoutJob::default();
    let label_font = font(Weight::Medium, 13.5);
    job.append(
        "Archived (",
        0.0,
        TextFormat {
            font_id: label_font.clone(),
            color: label_color,
            ..Default::default()
        },
    );
    job.append(
        &archived_count.to_string(),
        0.0,
        TextFormat {
            font_id: mono(Weight::Medium, 12.5),
            color: label_color,
            ..Default::default()
        },
    );
    job.append(
        ")",
        0.0,
        TextFormat {
            font_id: label_font,
            color: label_color,
            ..Default::default()
        },
    );
    let label_galley = ui.painter().layout_job(job);
    ui.painter().galley(
        Pos2::new(
            layout.label_x,
            rect.center().y - label_galley.size().y / 2.0,
        ),
        label_galley,
        label_color,
    );
    let center = layout.chevron_center;
    let (sin, cos) = (FRAC_PI_2 * open_t).sin_cos();
    let points: Vec<Pos2> = [
        Pos2::new(-2.0, -3.5),
        Pos2::new(3.0, 0.0),
        Pos2::new(-2.0, 3.5),
    ]
    .into_iter()
    .map(|offset| {
        Pos2::new(
            center.x + offset.x * cos - offset.y * sin,
            center.y + offset.x * sin + offset.y * cos,
        )
    })
    .collect();
    ui.painter()
        .add(Shape::convex_polygon(points, label_color, Stroke::NONE));
    if app.focus == Focus::ArchiveFold {
        app.reveal_focus(ui, rect);
    }
    let state = if open { "expanded" } else { "collapsed" };
    let label = format!("Archived ({archived_count}), {state}");
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label.clone()));
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.toggle_archive_fold();
        app.focus = Focus::ArchiveFold;
    }
}

fn done_row(ui: &mut Ui, app: &mut App, task: &Task, now: i64, width: f32, p: &Palette) {
    let active = app.timer_active();
    let focused = !active && app.focus == Focus::DoneRow && app.done_selected == Some(task.id);
    let label = task_label(task, now, false);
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
    let archive_rect = glyph_rect_before_delete(row_rect);
    let time_right = archive_rect.left() - 6.0;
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
        && row_resp.interact_pointer_pos().is_some_and(|pos| {
            !cb_rect.contains(pos) && !archive_rect.contains(pos) && !del_rect.contains(pos)
        });
    row_resp.widget_info(|| WidgetInfo::selected(Role::Button, !active, focused, label.clone()));
    if active {
        row_resp.on_disabled_hover_text(TOOLTIP);
    }
    if row_clicked {
        app.notice = None;
        app.done_selected = Some(task.id);
        app.focus = Focus::DoneRow;
    }

    let archive_resp = ui.interact(
        archive_rect,
        ui.scope_id().with(("done_archive", task.id)),
        if active {
            Sense::hover()
        } else {
            Sense::click()
        },
    );
    let archive_hover = motion::ease(
        ui.ctx(),
        archive_resp.id.with("hover"),
        !active && archive_resp.hovered(),
        motion::FAST,
        reduced,
    );
    let archive_color = if active {
        p.ink_muted
    } else {
        widgets::mix(p.ink_muted, p.ink, archive_hover)
    };
    paint_move_glyph(ui.painter(), archive_rect, false, archive_color);
    if archive_hover > 0.0 {
        ui.painter().rect_stroke(
            archive_rect.shrink(4.0),
            CornerRadius::same(2),
            Stroke::new(1.0, widgets::overlay(p.line, archive_hover)),
            StrokeKind::Inside,
        );
    }
    archive_resp.widget_info(|| {
        WidgetInfo::labeled(Role::Button, !active, format!("Archive {}", task.title))
    });
    if active {
        archive_resp.on_disabled_hover_text(TOOLTIP);
    } else if archive_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
    {
        app.archive_task(task.id);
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

fn archived_row(ui: &mut Ui, app: &mut App, task: &Task, now: i64, width: f32, p: &Palette) {
    let active = app.timer_active();
    let focused =
        !active && app.focus == Focus::ArchiveRow && app.archive_selected == Some(task.id);
    let label = task_label(task, now, false);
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
        painter.rect_stroke(
            row_rect.shrink(0.5),
            radius,
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
    } else if hover_t > 0.0 {
        let radius = CornerRadius::same(2);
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
        app.reveal_focus(ui, row_rect);
    }

    let cb_rect = Rect::from_min_size(
        Pos2::new(row_rect.left(), row_rect.center().y - 22.0),
        Vec2::new(44.0, 44.0),
    );
    let restore_rect = glyph_rect_before_delete(row_rect);
    let del_rect = delete_rect(row_rect);
    let title_x = cb_rect.right() + 2.0;
    let title_max_w = (restore_rect.left() - 6.0 - 8.0 - title_x).max(20.0);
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
    let _ = widgets::checkbox(&mut cb_ui, true, false, p, &label);

    let restore_resp = ui.interact(
        restore_rect,
        ui.scope_id().with(("archive_restore", task.id)),
        if active {
            Sense::hover()
        } else {
            Sense::click()
        },
    );
    let restore_hover = motion::ease(
        ui.ctx(),
        restore_resp.id.with("hover"),
        !active && restore_resp.hovered(),
        motion::FAST,
        reduced,
    );
    let restore_color = if active {
        p.ink_muted
    } else {
        widgets::mix(p.ink_muted, p.ink, restore_hover)
    };
    paint_move_glyph(ui.painter(), restore_rect, true, restore_color);
    if restore_hover > 0.0 {
        ui.painter().rect_stroke(
            restore_rect.shrink(4.0),
            CornerRadius::same(2),
            Stroke::new(1.0, widgets::overlay(p.line, restore_hover)),
            StrokeKind::Inside,
        );
    }
    restore_resp.widget_info(|| {
        WidgetInfo::labeled(Role::Button, !active, format!("Restore {}", task.title))
    });
    if active {
        restore_resp.on_disabled_hover_text(TOOLTIP);
    } else if restore_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
        && app.restore_task(task.id)
    {
        app.done_selected = Some(task.id);
        app.focus = if app.done_open {
            Focus::DoneRow
        } else {
            Focus::DoneFold
        };
    }

    let del_resp = ui.interact(
        del_rect,
        ui.scope_id().with(("archive_delete", task.id)),
        if active {
            Sense::hover()
        } else {
            Sense::click()
        },
    );
    let del_hover = motion::ease(
        ui.ctx(),
        del_resp.id.with("hover"),
        !active && del_resp.hovered(),
        motion::FAST,
        reduced,
    );
    let del_color = if active {
        p.ink_muted
    } else {
        widgets::mix(p.ink_muted, p.danger, del_hover)
    };
    let center = del_rect.center();
    let arm = 5.0;
    let stroke = Stroke::new(1.5, del_color);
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
    if del_hover > 0.0 {
        ui.painter().rect_stroke(
            del_rect.shrink(4.0),
            CornerRadius::same(2),
            Stroke::new(1.0, widgets::overlay(p.danger, del_hover)),
            StrokeKind::Inside,
        );
    }
    del_resp.widget_info(|| {
        WidgetInfo::labeled(Role::Button, !active, format!("Delete {}", task.title))
    });
    if active {
        del_resp.on_disabled_hover_text(TOOLTIP);
    } else if del_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        app.delete_task(task.id, now);
    }

    let row_clicked = !active
        && row_resp.clicked()
        && row_resp
            .interact_pointer_pos()
            .is_some_and(|pos| !restore_rect.contains(pos) && !del_rect.contains(pos));
    row_resp.widget_info(|| WidgetInfo::selected(Role::Button, !active, focused, label.clone()));
    if active {
        row_resp.on_disabled_hover_text(TOOLTIP);
    }
    if row_clicked {
        app.notice = None;
        app.archive_selected = Some(task.id);
        app.focus = Focus::ArchiveRow;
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
    fn done_reveal_height_scales_and_clamps() {
        assert_eq!(done_reveal_height(0, 0.5), 0.0);
        assert_eq!(done_reveal_height(3, 0.0), 0.0);
        assert_eq!(done_reveal_height(3, 1.0), 3.0 * ROW_HEIGHT);
        assert_eq!(done_reveal_height(3, 2.0), 3.0 * ROW_HEIGHT);
        assert!((done_reveal_height(2, 0.5) - ROW_HEIGHT).abs() < 0.001);
    }

    #[test]
    fn done_fold_layout_keeps_label_and_chevron_separate() {
        let row = Rect::from_min_size(Pos2::new(20.0, 100.0), Vec2::new(300.0, ROW_HEIGHT));
        let layout = done_fold_layout(row);
        assert_eq!(
            layout.swatch,
            Rect::from_min_size(Pos2::new(30.0, 119.0), Vec2::splat(10.0))
        );
        assert_eq!(layout.label_x, 48.0);
        assert_eq!(layout.chevron_center.x, 304.0);
        assert!(layout.chevron_center.x - 4.0 > layout.label_x + 80.0);
        assert_eq!(layout.chevron_center.y, row.center().y);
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

    #[test]
    fn header_search_button_is_44px_and_fits_at_360() {
        assert_eq!(HEADER_HEIGHT, 44.0);
        assert_eq!(SEARCH_HEIGHT, 48.0);
        let header = Rect::from_min_size(Pos2::ZERO, Vec2::new(360.0, HEADER_HEIGHT));
        let search = header_search_rect(header, 64.0);
        assert_eq!(search.size(), Vec2::splat(44.0));
        assert_eq!(search.center().y, header.center().y);
        assert_eq!(search.right(), 360.0 - 64.0 - HEADER_GAP);
        assert_eq!(search.left(), 360.0 - 64.0 - HEADER_GAP - GLYPH_WIDTH);
        assert!(search.left() > 0.0);
    }

    #[test]
    fn row_glyph_before_delete_keeps_44px_targets_and_title_room_at_narrow_width() {
        for width in [296.0, 360.0, 390.0] {
            let row = Rect::from_min_size(Pos2::new(20.0, 100.0), Vec2::new(width, ROW_HEIGHT));
            let del = delete_rect(row);
            let glyph = glyph_rect_before_delete(row);
            assert_eq!(glyph.size(), Vec2::splat(44.0));
            assert_eq!(glyph.right(), del.left());
            assert_eq!(glyph.center().y, row.center().y);
            assert_eq!(del.right(), row.right());
            let title_x = row.left() + 44.0 + 2.0;
            let time_right = glyph.left() - 6.0;
            let time_left = time_right;
            let title_max_w = (time_left - 8.0 - title_x).max(20.0);
            assert!(title_max_w >= 80.0, "width {width} left {title_max_w}");
            assert!(glyph.left() >= title_x);
        }
    }

    #[test]
    fn archive_row_keeps_restore_and_delete_targets_at_360_and_reuses_fold_layout() {
        let row = Rect::from_min_size(Pos2::new(20.0, 100.0), Vec2::new(360.0, ROW_HEIGHT));
        let restore = glyph_rect_before_delete(row);
        let del = delete_rect(row);
        assert_eq!(restore.size(), Vec2::splat(44.0));
        assert_eq!(del.size(), Vec2::splat(44.0));
        assert_eq!(restore.right(), del.left());
        assert_eq!(del.right(), row.right());
        let title_x = row.left() + 44.0 + 2.0;
        let title_max_w = restore.left() - 6.0 - 8.0 - title_x;
        assert!(title_max_w >= 150.0, "title room {title_max_w}");
        let fold = Rect::from_min_size(Pos2::new(20.0, 180.0), Vec2::new(360.0, ROW_HEIGHT));
        let layout = done_fold_layout(fold);
        assert_eq!(
            layout.swatch,
            Rect::from_min_size(Pos2::new(30.0, 199.0), Vec2::splat(10.0))
        );
        assert_eq!(layout.label_x, 48.0);
        assert_eq!(layout.chevron_center, Pos2::new(364.0, 204.0));
    }

    #[test]
    fn open_row_schedule_line_truncates_within_title_column_and_keeps_time_meta() {
        let root = std::env::temp_dir().join(format!(
            "ammolite-test-ledger-schedule-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let mut app = App::new(crate::model::Store::from_dir(root.clone()), 1_700_000_000);
        let today = schedule::local_date(1_700_000_000);
        let yesterday = today - chrono::Duration::days(1);
        app.add_text = format!(
            "A very long task title that has to truncate #work #home #urgent t1h @{} ~weekdays !09:00",
            yesterday.format("%Y-%m-%d")
        );
        app.add_task(1_700_000_000);
        let texts = render_ledger_texts(&mut app, 1_700_000_000, 296.0);
        let schedule = texts
            .iter()
            .find(|t| t.0.contains("overdue") && t.0.contains("weekdays"))
            .unwrap();
        let meta = texts.iter().find(|t| t.0 == "est 1h 00m").unwrap();
        assert_eq!(schedule.3, 1);
        assert_eq!(meta.3, 1);
        assert!(schedule.1.x + schedule.2.x <= meta.1.x - 4.0);
        assert!(meta.1.x + meta.2.x <= 20.0 + 296.0 - 88.0);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn schedule_meta_wraps_once_truncates_and_emphasizes_due_dates() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let mut task = Task {
            id: 1,
            title: "T".into(),
            done: false,
            created_at: 0,
            logged_secs: 0,
            pomodoros: 0,
            tags: vec!["work".into()],
            estimate_mins: None,
            due: Some("2026-12-20".into()),
            repeat: Some(crate::model::Repeat::Daily),
            remind_mins: Some(9 * 60),
            done_at: None,
            archived: false,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        };
        let p = crate::theme::palette(crate::model::Theme::Light);
        let job = meta_job(&task, today, 120.0, &p).unwrap();
        assert_eq!(job.text, "#work · due today · daily · 09:00");
        assert_eq!(job.wrap.max_rows, 1);
        let due = job
            .sections
            .iter()
            .find(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0] == "due today")
            .unwrap();
        assert_eq!(due.format.color, p.ink);
        let repeat = job
            .sections
            .iter()
            .find(|s| job.text[s.byte_range.start.0..s.byte_range.end.0].contains("daily"))
            .unwrap();
        assert_eq!(repeat.format.color, p.ink_muted);
        let remind = job
            .sections
            .iter()
            .find(|s| job.text[s.byte_range.start.0..s.byte_range.end.0].contains("09:00"))
            .unwrap();
        assert_eq!(remind.format.color, p.ink_muted);

        task.due = Some("2026-12-21".into());
        let job = meta_job(&task, today, 120.0, &p).unwrap();
        let due = job
            .sections
            .iter()
            .find(|s| job.text[s.byte_range.start.0..s.byte_range.end.0].contains("due tomorrow"))
            .unwrap();
        assert_eq!(due.format.color, p.ink_muted);
        task.due = Some("2026-12-19".into());
        let job = meta_job(&task, today, 120.0, &p).unwrap();
        let due = job
            .sections
            .iter()
            .find(|s| job.text[s.byte_range.start.0..s.byte_range.end.0].contains("overdue Dec 19"))
            .unwrap();
        assert_eq!(due.format.color, p.ink);

        task.due = None;
        task.repeat = Some(crate::model::Repeat::Weekly);
        task.remind_mins = Some(9 * 60);
        let job = meta_job(&task, today, 120.0, &p).unwrap();
        assert_eq!(job.text, "#work · weekly");
        task.tags.clear();
        task.repeat = None;
        assert!(meta_job(&task, today, 120.0, &p).is_none());

        let mut task = Task {
            tags: vec!["work".into()],
            due: Some("2026-12-20".into()),
            repeat: Some(crate::model::Repeat::Daily),
            remind_mins: Some(9 * 60),
            ..task
        };
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        task.due = Some("2026-12-20".into());
        let job = meta_job(&task, today, 48.0, &p).unwrap();
        let mut laid_out = None;
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            laid_out = Some(ctx.fonts_mut(|f| f.layout_job(job.clone())));
        });
        output.drop_without_applying_deltas();
        let galley = laid_out.unwrap();
        assert_eq!(galley.rows.len(), 1);
        assert!(galley.size().x <= 48.5);
    }

    #[test]
    fn task_label_includes_schedule_only_for_open_rows() {
        let store = crate::model::Store::from_dir(
            std::env::temp_dir().join(format!("ammolite-test-ledger-label-{}", std::process::id())),
        );
        let _ = std::fs::remove_dir_all(&store.dir);
        let mut app = App::new(store, 1_700_000_000);
        let today = schedule::local_date(1_700_000_000);
        let due = today.format("%Y-%m-%d").to_string();
        app.add_text = format!("Spec #work t1h @{due} ~daily !09:00");
        app.add_task(1_700_000_000);
        let task = &app.state.tasks[0];
        let open = task_label(task, 1_700_000_000, true);
        assert!(open.contains("Spec #work"));
        assert!(open.contains("due today"));
        assert!(open.contains("daily"));
        assert!(open.contains("09:00"));
        let finished = task_label(task, 1_700_000_000, false);
        assert!(finished.contains("Spec #work"));
        assert!(!finished.contains("due"));
        assert!(!finished.contains("daily"));
        assert!(!finished.contains("09:00"));
        let _ = std::fs::remove_dir_all(app.store.dir.clone());
    }

    fn render_ledger_texts(
        app: &mut App,
        now: i64,
        width: f32,
    ) -> Vec<(String, Pos2, Vec2, usize)> {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        crate::motion::set_reduced(&ctx, true);
        let p = crate::theme::palette(app.state.settings.theme);
        let mut texts = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(width + 40.0, 900.0),
                )),
                events: vec![egui::Event::PointerMoved(Pos2::new(-1000.0, -1000.0))],
                ..Default::default()
            };
            let output = ctx.run_pass(input, |ctx| {
                egui::Area::new(Id::unique("ledger-test"))
                    .fixed_pos(Pos2::new(10.0, 10.0))
                    .show(ctx, |ui| {
                        ui.set_width(width);
                        ledger(ui, app, now, &p);
                    });
            });
            texts.clear();
            collect_ledger_texts(&output.shapes, &mut texts);
            output.drop_without_applying_deltas();
        }
        texts
    }

    fn collect_ledger_texts(
        shapes: &[egui::epaint::ClippedShape],
        out: &mut Vec<(String, Pos2, Vec2, usize)>,
    ) {
        fn visit(shape: &egui::Shape, out: &mut Vec<(String, Pos2, Vec2, usize)>) {
            match shape {
                egui::Shape::Vec(children) => {
                    for child in children {
                        visit(child, out);
                    }
                }
                egui::Shape::Text(text) => out.push((
                    text.galley.text().to_owned(),
                    text.pos,
                    text.galley.size(),
                    text.galley.rows.len(),
                )),
                _ => {}
            }
        }
        for clipped in shapes {
            visit(&clipped.shape, out);
        }
    }

    #[test]
    fn ledger_renders_filtered_empty_schedule_archive_and_done_states_at_360() {
        let root = std::env::temp_dir().join(format!(
            "ammolite-test-ledger-render-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let mut app = App::new(crate::model::Store::from_dir(root.clone()), 1_700_000_000);
        let today = schedule::local_date(1_700_000_000);
        let tomorrow = today + chrono::Duration::days(1);
        for text in [
            format!("Spec #work @{} ~daily !09:00", tomorrow.format("%Y-%m-%d")),
            "Finished".to_owned(),
            "Old".to_owned(),
        ] {
            app.add_text = text;
            app.add_task(1_700_000_000);
        }
        for task in &mut app.state.tasks {
            task.logged_secs = if task.title == "Finished" { 5400 } else { 3600 };
        }
        app.toggle_done(2, 1_700_000_000);
        app.toggle_done(3, 1_700_000_000);
        assert!(app.archive_task(3));
        app.search_open = true;
        app.search_query = "zzz".to_owned();
        let texts = render_ledger_texts(&mut app, 1_700_000_000, 360.0);
        assert!(texts.iter().any(|t| t.0 == "Tasks"));
        assert!(texts.iter().any(|t| t.0 == "1 open"));
        assert!(texts.iter().any(|t| t.0 == "No tasks match."));
        assert!(!texts.iter().any(|t| t.0 == "Finished" || t.0 == "Old"));
        assert!(!texts.iter().any(|t| t.0.starts_with("Archived (")));

        app.search_query = "Old".to_owned();
        let texts = render_ledger_texts(&mut app, 1_700_000_000, 360.0);
        assert!(texts.iter().any(|t| t.0 == "Archived (1)"));
        assert!(texts.iter().any(|t| t.0 == "Old"));
        assert!(!texts.iter().any(|t| t.0.contains("1h")));
        assert!(!texts.iter().any(|t| t.0 == "No tasks match."));
        assert!(!texts.iter().any(|t| t.0 == "Spec" || t.0 == "Finished"));

        app.done_open = true;
        app.search_query = "Finished".to_owned();
        let texts = render_ledger_texts(&mut app, 1_700_000_000, 360.0);
        assert!(texts.iter().any(|t| t.0 == "Done (1)"));
        assert!(texts.iter().any(|t| t.0 == "Finished"));
        assert!(texts.iter().any(|t| t.0 == "1h 30m"));
        assert!(!texts.iter().any(|t| t.0.starts_with("Archived (")));

        app.search_query.clear();
        let texts = render_ledger_texts(&mut app, 1_700_000_000, 360.0);
        assert!(texts.iter().any(|t| t.0 == "Done (1)"));
        assert!(texts.iter().any(|t| t.0 == "Archived (1)"));
        assert!(!texts.iter().any(|t| t.0 == "Old"));
        assert!(texts
            .iter()
            .any(|t| t.0 == "#work · due tomorrow · daily · 09:00"));
        assert!(!texts.iter().any(|t| t.0.contains("No tasks match.")));
        let _ = std::fs::remove_dir_all(root);
    }
}
