use chrono::{Datelike, NaiveDate};
use egui::scroll_area::ScrollBarVisibility;
use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Label, Layout, Margin, Painter,
    Pos2, Rect, RichText, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui,
    UiBuilder, Vec2, WidgetInfo,
};

use crate::app::{App, Focus, SESSION_LOG_CAP};
use crate::model::{today_key, FocusSession};
use crate::motion;
use crate::plan;
use crate::stats::{
    self, past_year_heatmap, stack_heights, weekly_towers, Heatmap, StatsRange, StatsSummary,
    TagBucket, TowerDay, WeeklyTowers, HEATMAP_WEEKS,
};
use crate::theme::{font, mono, Palette, Weight};
use crate::timer::{self, Mode};
use crate::ui::{column_layout, view_entry, widgets};
use std::collections::HashMap;

const TOP_TASK_LIMIT: usize = 5;
const TOP_TASK_TITLE_CHARS: usize = 28;

const TOWER_CHART_HEIGHT: f32 = 132.0;
const TOWER_BLOCK_HEIGHT: f32 = 156.0;
const TOWER_LABEL_MIN_HEIGHT: f32 = 13.0;
const WEEKDAY_PLOT_HEIGHT: f32 = 96.0;
const WEEKDAY_BASELINE_GAP: f32 = 7.0;
const WEEKDAY_LABEL_GAP: f32 = 2.0;
const PLAN_PLOT_HEIGHT: f32 = 84.0;
const PLAN_TICK_HEIGHT: f32 = 52.0;
const PLAN_TODAY_BAR_HEIGHT: f32 = 18.0;
const PLAN_BASELINE_GAP: f32 = 7.0;
const PLAN_LABEL_GAP: f32 = 2.0;
const PLAN_LEGEND_SWATCH: f32 = 10.0;
const PLAN_ALL_TIME_STRIP_DAYS: usize = 30;
const PLAN_MIN_VISIBLE_HEIGHT: f32 = 2.0;
const TOWER_COLOR_COUNT: usize = 6;
const TOWER_LEGEND_CHARS: usize = 24;
const HEAT_GAP_WIDE: f32 = 2.0;
const HEAT_GAP_NARROW: f32 = 1.0;
const HEAT_WEEKDAY_WIDTH: f32 = 30.0;
const HEAT_CAPTION_HEIGHT: f32 = 16.0;
const HEAT_MONTH_HEIGHT: f32 = 12.0;
const HEAT_MONTH_GAP: f32 = 3.0;
const LOG_ROW_HEIGHT: f32 = 48.0;
const LOG_DELETE_WIDTH: f32 = 44.0;
const LOG_LINE_GAP: f32 = 2.0;
const MIX_RING_SIZE: f32 = 104.0;
const MIX_RING_COMPACT: f32 = 88.0;
const MIX_RING_THICKNESS: f32 = 10.0;
const SESSION_HEADER_HEIGHT: f32 = 18.0;
const SESSION_STRIP_HEIGHT: f32 = 16.0;
const SESSION_ROW_HEIGHT: f32 = 34.0;
const SESSION_ROW_GAP: f32 = 10.0;
const SESSION_TICK_HEIGHT: f32 = 4.0;
const SESSION_AXIS_LABEL_HEIGHT: f32 = 14.0;
const SESSION_AXIS_HEIGHT: f32 = 19.0;

pub(crate) fn session_span_x(secs: u64, axis_max_secs: u64, left: f32, width: f32) -> f32 {
    if axis_max_secs == 0 {
        return left;
    }
    left + width * (secs as f64 / axis_max_secs as f64).clamp(0.0, 1.0) as f32
}

pub(crate) fn session_axis_center_fits(
    left_width: f32,
    center_width: f32,
    right_width: f32,
    width: f32,
) -> bool {
    (width - center_width) / 2.0 >= left_width + 8.0
        && (width + center_width) / 2.0 <= width - right_width - 8.0
}

pub(crate) fn session_row_a11y(row: &stats::SessionLengthRow) -> String {
    format!(
        "{}, {}, median {}, range {} to {}",
        crate::ui::console::mode_label(row.mode),
        session_count_label(row.count),
        timer::fmt_total(row.median_secs),
        timer::fmt_total(row.min_secs),
        timer::fmt_total(row.max_secs)
    )
}

pub(crate) fn session_count_label(n: usize) -> String {
    if n == 1 {
        "1 session".to_owned()
    } else {
        format!("{n} sessions")
    }
}

pub(crate) fn bucket_label(bucket: &TagBucket) -> String {
    match bucket {
        TagBucket::Tag(tag) => format!("#{tag}"),
        TagBucket::Untagged => "Untagged".to_owned(),
    }
}

pub(crate) fn notes(summary: &StatsSummary) -> Vec<&'static str> {
    let mut lines = Vec::new();
    if summary.rows.is_empty() {
        lines.push("No tag rows in this range yet.");
    }
    if summary.overlap {
        lines.push(
            "Sessions with more than one tag count under each tag, so the rows can add up to more than the total.",
        );
    }
    if summary.legacy {
        lines.push("Older focus time stays in the total and has no tag rows.");
    }
    lines
}

pub fn stats_view(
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
    let progress = view_entry(&ctx, "stats");
    crate::ui::view_entry_transform(ui, progress, |ui| {
        stats_scroll(ui, app, now, window_width, p, progress)
    });
}

fn stats_scroll(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    window_width: f32,
    p: &Palette,
    progress: f32,
) {
    ScrollArea::vertical()
        .id_salt("stats_scroll")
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
                        content(ui, app, now, column_width, p, progress);
                    });
                });
            } else {
                ui.set_width(column_width);
                content(ui, app, now, column_width, p, progress);
            }
        });
}

fn content(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette, entry: f32) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let summary = stats::summarize(&app.state, app.stats_range, now);
    let highlights = stats::highlights(&app.state, app.stats_range, now);
    let focus_mix = stats::mode_mix(&app.state, app.stats_range, now);
    let session_lengths = stats::session_lengths(&app.state, app.stats_range, now);
    let weekday = stats::weekday_rhythm(&app.state);
    let today = local_today(now);
    let reveal = range_reveal(ui.ctx(), app.stats_range);

    header(ui, app, now, width, p);
    rule(ui, width, p);
    ui.add_space(16.0);
    range_track(ui, app, now, width, p);
    ui.add_space(20.0);
    general_block(ui, &summary, width, p);
    if app.state.settings.daily_goal_mins > 0 {
        ui.add_space(20.0);
        goal_block(ui, app, now, width, p);
    }
    ui.add_space(20.0);
    with_reveal(ui, reveal, |ui| {
        highlights_block(
            ui,
            app.stats_range,
            summary.general_secs,
            &highlights,
            today,
            width,
            p,
        );
        ui.add_space(20.0);
        focus_mix_block(ui, &focus_mix, width, entry, p);
        ui.add_space(20.0);
        session_lengths_block(ui, &session_lengths, width, p);
    });
    ui.add_space(20.0);
    let towers = weekly_towers(&app.state, now);
    tower_block(ui, app, &towers, now, width, entry, p);
    ui.add_space(20.0);
    let plan_actual = stats::plan_vs_actual(&app.state, app.stats_range, now);
    with_reveal(ui, reveal, |ui| {
        plan_actual_block(ui, &plan_actual, app.stats_range, now, width, entry, p);
    });
    ui.add_space(20.0);
    weekday_rhythm_block(ui, &weekday, now, width, entry, p);
    ui.add_space(20.0);
    let heatmap = past_year_heatmap(&app.state, now);
    heatmap_block(ui, &heatmap, width, entry, p);
    ui.add_space(20.0);
    rule(ui, width, p);
    ui.add_space(20.0);
    with_reveal(ui, reveal, |ui| tag_block(ui, &summary, width, p));
    if summary.session_count > 0 {
        let top = stats::top_tasks(&app.state, app.stats_range, now, TOP_TASK_LIMIT);
        ui.add_space(20.0);
        rule(ui, width, p);
        ui.add_space(20.0);
        with_reveal(ui, reveal, |ui| top_tasks_block(ui, &top, width, p));
    }
    if app.session_log_total(now) > 0 {
        ui.add_space(20.0);
        rule(ui, width, p);
        ui.add_space(20.0);
        with_reveal(ui, reveal, |ui| focus_log_block(ui, app, now, width, p));
    }
    if let Some(accuracy) = stats::estimate_accuracy(&app.state) {
        ui.add_space(20.0);
        rule(ui, width, p);
        ui.add_space(20.0);
        accuracy_block(ui, &accuracy, width, p);
    }

    ui.add_space(20.0);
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

fn header(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let focused = app.focus == Focus::StatsBack;
    let mut back_rect = None;
    let mut back_clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(width, 48.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(Label::new(
                RichText::new("Stats")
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
        app.commit_session_edit(now);
        app.close_stats();
    }
}

fn rule(ui: &mut Ui, width: f32, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.line);
}

fn range_track(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let focused = app.focus == Focus::StatsRange;
    let options = StatsRange::ALL.map(|range| (range.label(), app.stats_range == range));
    let (rect, chosen) = widgets::segmented_track(ui, width, &options, p);
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.commit_session_edit(now);
        app.set_stats_range(StatsRange::ALL[index], now);
        app.focus = Focus::StatsRange;
    }
}

fn general_block(ui: &mut Ui, summary: &StatsSummary, width: f32, p: &Palette) {
    ui.add(Label::new(
        RichText::new("Focus time")
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
    ));
    ui.add_space(2.0);
    let total = timer::fmt_total(summary.general_secs);
    let size = widgets::fit_mono_size(ui, &total, Weight::Semibold, 36.0, 24.0, width);
    ui.add(Label::new(
        RichText::new(total)
            .font(mono(Weight::Semibold, size))
            .color(p.ink),
    ));
    ui.add_space(2.0);
    ui.add(Label::new(
        RichText::new(session_count_label(summary.session_count))
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
    ));
}

fn goal_cell_fill(fraction: f32, index: usize) -> f32 {
    (fraction * 12.0 - index as f32).clamp(0.0, 1.0)
}

fn goal_cell_rect(track: Rect, index: usize) -> Rect {
    let cell_width = ((track.width() - 22.0) / 12.0).max(0.0);
    let left = track.left() + index as f32 * (cell_width + 2.0);
    Rect::from_min_size(Pos2::new(left, track.top()), Vec2::new(cell_width, 8.0))
}

fn goal_a11y_label(reached: bool, today_secs: u64, goal_secs: u64, percent: u32) -> String {
    if reached {
        format!(
            "Daily goal reached, {} of {}",
            timer::fmt_total(today_secs),
            timer::fmt_total(goal_secs)
        )
    } else {
        format!(
            "Daily goal, {} of {}, {percent}%, {} to go",
            timer::fmt_total(today_secs),
            timer::fmt_total(goal_secs),
            timer::fmt_total(goal_secs - today_secs)
        )
    }
}

fn goal_block(ui: &mut Ui, app: &App, now: i64, width: f32, p: &Palette) {
    let goal_secs = app.state.settings.daily_goal_mins as u64 * 60;
    let today_secs = app.state.day_log.get(&today_key(now)).copied().unwrap_or(0);
    let reached = today_secs >= goal_secs;
    let fraction = (today_secs as f32 / goal_secs as f32).clamp(0.0, 1.0);
    let percent = (fraction * 100.0).round() as u32;

    let (head_rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(head_rect.left(), head_rect.center().y),
        Align2::LEFT_CENTER,
        "Daily goal",
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    if reached {
        painter.text(
            Pos2::new(head_rect.right(), head_rect.center().y),
            Align2::RIGHT_CENTER,
            "Goal reached",
            font(Weight::Semibold, 12.5),
            p.rest,
        );
    } else {
        painter.text(
            Pos2::new(head_rect.right(), head_rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{percent}%"),
            mono(Weight::Medium, 12.5),
            p.ink_muted,
        );
    }

    ui.add_space(8.0);
    let (track, track_response) = ui.allocate_exact_size(Vec2::new(width, 8.0), Sense::hover());
    let painter = ui.painter();
    for index in 0..12 {
        let cell = goal_cell_rect(track, index);
        painter.rect_filled(cell, 1.0, p.line);
        let fill = goal_cell_fill(fraction, index);
        if fill > 0.0 {
            let filled = Rect::from_min_size(cell.min, Vec2::new(cell.width() * fill, 8.0));
            painter.rect_filled(filled, 1.0, if reached { p.rest } else { p.accent });
        }
    }
    let a11y = goal_a11y_label(reached, today_secs, goal_secs, percent);
    track_response.widget_info(|| WidgetInfo::labeled(Role::Label, true, a11y.clone()));

    ui.add_space(8.0);
    let (foot_rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let left_text = format!(
        "{} of {}",
        timer::fmt_total(today_secs),
        timer::fmt_total(goal_secs)
    );
    let right_text = if reached {
        if today_secs > goal_secs {
            format!("+{} over", timer::fmt_total(today_secs - goal_secs))
        } else {
            "On target".to_owned()
        }
    } else {
        format!("{} to go", timer::fmt_total(goal_secs - today_secs))
    };
    let left_galley =
        ui.painter()
            .layout_no_wrap(left_text, font(Weight::Medium, 12.5), p.ink_muted);
    let right_galley = ui.painter().layout_no_wrap(
        right_text,
        font(Weight::Medium, 12.5),
        if reached { p.rest } else { p.ink },
    );
    let painter = ui.painter();
    if left_galley.size().x + right_galley.size().x + 8.0 <= foot_rect.width() {
        painter.galley(
            Pos2::new(
                foot_rect.left(),
                foot_rect.center().y - left_galley.size().y / 2.0,
            ),
            left_galley,
            p.ink_muted,
        );
        painter.galley(
            Pos2::new(
                foot_rect.right() - right_galley.size().x,
                foot_rect.center().y - right_galley.size().y / 2.0,
            ),
            right_galley,
            if reached { p.rest } else { p.ink },
        );
    } else {
        let compact = format!(
            "{} of {} · {}",
            timer::fmt_total(today_secs),
            timer::fmt_total(goal_secs),
            if reached {
                "reached".to_owned()
            } else {
                format!("{} to go", timer::fmt_total(goal_secs - today_secs))
            }
        );
        painter.text(
            Pos2::new(foot_rect.left(), foot_rect.center().y),
            Align2::LEFT_CENTER,
            compact,
            font(Weight::Medium, 12.5),
            if reached { p.rest } else { p.ink_muted },
        );
    }
}

pub(crate) fn reset_motion(ctx: &egui::Context) {
    ctx.data_mut(|data| {
        data.remove::<(StatsRange, f64)>(Id::unique("ammolite_stats_range_reveal"));
        data.remove::<HashMap<String, motion::Tween>>(Id::unique("ammolite_stats_top_task_tweens"));
    });
}

fn local_today(now: i64) -> NaiveDate {
    chrono::DateTime::<chrono::Utc>::from_timestamp(now, 0)
        .map(|dt| dt.with_timezone(&chrono::Local).date_naive())
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid fallback date"))
}

fn range_reveal(ctx: &egui::Context, range: StatsRange) -> f32 {
    let reduced = motion::reduced(ctx);
    let now = ctx.input(|i| i.time);
    let reveal = range_reveal_at(ctx, range, now, reduced);
    if reveal < 1.0 {
        ctx.request_repaint();
    }
    reveal
}

fn range_reveal_at(ctx: &egui::Context, range: StatsRange, now: f64, reduced: bool) -> f32 {
    let id = Id::unique("ammolite_stats_range_reveal");
    let stored = ctx.data(|data| data.get_temp::<(StatsRange, f64)>(id));
    let start = match stored {
        Some((previous, start)) if previous == range => start,
        Some(_) => {
            ctx.data_mut(|data| data.insert_temp(id, (range, now)));
            now
        }
        None => {
            ctx.data_mut(|data| data.insert_temp(id, (range, now)));
            return 1.0;
        }
    };
    motion::progress(start, now, motion::FADE, reduced)
}

fn with_reveal(ui: &mut Ui, reveal: f32, add: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        if reveal < 1.0 {
            ui.multiply_opacity(reveal);
        }
        add(ui);
    });
}

fn comparison_label(range: StatsRange) -> Option<&'static str> {
    match range {
        StatsRange::Today => Some("vs yesterday"),
        StatsRange::SevenDays => Some("vs previous 7 days"),
        StatsRange::ThirtyDays => Some("vs previous 30 days"),
        StatsRange::AllTime => None,
    }
}

fn comparison_value(current: u64, previous: u64) -> (String, bool) {
    if previous == 0 {
        return if current == 0 {
            ("None yet".to_owned(), true)
        } else {
            ("No previous focus".to_owned(), true)
        };
    }
    let percent = (((current as f64 - previous as f64) / previous as f64) * 100.0).round() as i64;
    if percent == 0 {
        ("0%".to_owned(), false)
    } else {
        (format!("{percent:+}%"), false)
    }
}

fn day_count(days: usize) -> String {
    if days == 1 {
        "1 day".to_owned()
    } else {
        format!("{days} days")
    }
}

fn streak_value(current: usize, longest: usize) -> (String, bool) {
    if longest == 0 {
        return ("None yet".to_owned(), true);
    }
    (
        format!("{} \u{b7} best {}", day_count(current), day_count(longest)),
        false,
    )
}

fn best_day_value(best: Option<&stats::DayBar>, today: NaiveDate) -> (String, bool) {
    match best {
        None => ("None yet".to_owned(), true),
        Some(bar) => (
            format!(
                "{} \u{b7} {}",
                session_date_label(&bar.day, today),
                timer::fmt_total(bar.secs)
            ),
            false,
        ),
    }
}

fn top_task_fraction(secs: u64, max_secs: u64) -> f32 {
    if max_secs == 0 {
        return 0.0;
    }
    (secs as f32 / max_secs as f32).clamp(0.0, 1.0)
}

fn highlights_use_grid(width: f32, value_widths: &[f32; 4]) -> bool {
    width >= 360.0
        && value_widths
            .iter()
            .all(|&value| value <= (width - 16.0) / 2.0 - 8.0)
}

fn highlights_block(
    ui: &mut Ui,
    range: StatsRange,
    current_secs: u64,
    highlights: &stats::Highlights,
    today: NaiveDate,
    width: f32,
    p: &Palette,
) {
    ui.add(Label::new(
        RichText::new("Highlights")
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    if let (Some(label), Some(previous)) = (comparison_label(range), highlights.previous_secs) {
        let (value, muted) = comparison_value(current_secs, previous);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 64.0), Sense::hover());
        let painter = ui.painter();
        painter.text(
            Pos2::new(rect.left(), rect.top() + 10.0),
            Align2::LEFT_CENTER,
            label,
            font(Weight::Medium, 12.5),
            p.ink_muted,
        );
        let (value_font, value_color) = if muted {
            (font(Weight::Medium, 12.5), p.ink_muted)
        } else {
            (mono(Weight::Semibold, 24.0), p.ink)
        };
        painter.text(
            Pos2::new(rect.left(), rect.top() + 40.0),
            Align2::LEFT_CENTER,
            &value,
            value_font,
            value_color,
        );
        painter.line_segment(
            [
                Pos2::new(rect.left(), rect.bottom() - 0.5),
                Pos2::new(rect.right(), rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, p.line),
        );
        response
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{label}, {value}")));
    }
    let value_style = |muted: bool, mono_value: bool, larger: bool| {
        let value_font = if mono_value && !muted {
            mono(Weight::Medium, 12.5)
        } else {
            font(Weight::Medium, if larger && !muted { 13.5 } else { 12.5 })
        };
        (value_font, if muted { p.ink_muted } else { p.ink })
    };
    let (best, best_muted) = best_day_value(highlights.best_day.as_ref(), today);
    let (average, average_muted, average_mono) = if highlights.active_days > 0 {
        (timer::fmt_total(highlights.average_secs), false, true)
    } else {
        ("None yet".to_owned(), true, false)
    };
    let (streak, streak_muted) = streak_value(highlights.current_streak, highlights.longest_streak);
    // (label, value, muted, mono, larger)
    let metrics: [(&'static str, String, bool, bool, bool); 4] = [
        ("Best day", best, best_muted, false, !best_muted),
        ("Daily average", average, average_muted, average_mono, false),
        ("Streak", streak, streak_muted, false, !streak_muted),
        (
            "Pomodoros",
            highlights.pomodoros.to_string(),
            false,
            true,
            false,
        ),
    ];
    let widths: [f32; 4] = std::array::from_fn(|i| {
        let (_, value, muted, mono_value, larger) = &metrics[i];
        let (value_font, value_color) = value_style(*muted, *mono_value, *larger);
        ui.painter()
            .layout_no_wrap(value.clone(), value_font, value_color)
            .size()
            .x
    });
    if highlights_use_grid(width, &widths) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 96.0), Sense::hover());
        let cell_width = (width - 16.0) / 2.0;
        for (i, (label, value, muted, mono_value, larger)) in metrics.iter().enumerate() {
            let col = i % 2;
            let row = i / 2;
            let row_top = rect.top() + row as f32 * 48.0;
            let content_x = if col == 0 {
                rect.left() + 4.0
            } else {
                rect.left() + cell_width + 16.0 + 4.0
            };
            let (value_font, value_color) = value_style(*muted, *mono_value, *larger);
            let painter = ui.painter();
            painter.text(
                Pos2::new(content_x, row_top + 13.0),
                Align2::LEFT_CENTER,
                *label,
                font(Weight::Medium, 12.5),
                p.ink_muted,
            );
            painter.text(
                Pos2::new(content_x, row_top + 31.0),
                Align2::LEFT_CENTER,
                value.as_str(),
                value_font,
                value_color,
            );
            let cell_rect = if col == 0 {
                Rect::from_min_max(
                    Pos2::new(rect.left(), row_top),
                    Pos2::new(rect.left() + cell_width, row_top + 48.0),
                )
            } else {
                Rect::from_min_max(
                    Pos2::new(rect.left() + cell_width + 16.0, row_top),
                    Pos2::new(rect.right(), row_top + 48.0),
                )
            };
            let response = ui.interact(
                cell_rect,
                ui.scope_id().with(("highlights-grid-cell", i)),
                Sense::hover(),
            );
            response.widget_info(|| {
                WidgetInfo::labeled(Role::Label, true, format!("{label}, {value}"))
            });
        }
        let painter = ui.painter();
        painter.line_segment(
            [
                Pos2::new(rect.left() + cell_width + 8.0, rect.top()),
                Pos2::new(rect.left() + cell_width + 8.0, rect.bottom()),
            ],
            Stroke::new(1.0, p.line),
        );
        for y in [rect.top() + 47.5, rect.top() + 95.5] {
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0, p.line),
            );
        }
        return;
    }
    for (label, value, muted, mono_value, larger) in metrics {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
        let painter = ui.painter();
        painter.text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            label,
            font(Weight::Medium, 12.5),
            p.ink_muted,
        );
        let (value_font, value_color) = value_style(muted, mono_value, larger);
        painter.text(
            Pos2::new(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            &value,
            value_font,
            value_color,
        );
        painter.line_segment(
            [
                Pos2::new(rect.left(), rect.bottom() - 0.5),
                Pos2::new(rect.right(), rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, p.line),
        );
        response
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{label}, {value}")));
    }
}

fn top_task_fractions(ctx: &egui::Context, rows: &[stats::TopTaskRow]) -> Vec<f32> {
    if rows.is_empty() {
        return Vec::new();
    }
    let id = Id::unique("ammolite_stats_top_task_tweens");
    let now = ctx.input(|i| i.time);
    let reduced = motion::reduced(ctx);
    let previous: HashMap<String, motion::Tween> =
        ctx.data(|data| data.get_temp(id)).unwrap_or_default();
    let max_secs = rows[0].secs;
    let mut next: HashMap<String, motion::Tween> = HashMap::with_capacity(rows.len());
    let mut fractions = Vec::with_capacity(rows.len());
    let mut animating = false;
    for row in rows {
        let target = top_task_fraction(row.secs, max_secs);
        let tween = motion::update_tween(
            previous.get(&row.label).copied(),
            target,
            now,
            motion::STANDARD,
            reduced,
        );
        let value = motion::tween_sample(tween, now, motion::STANDARD, reduced);
        if (value - target).abs() > 1e-4 {
            animating = true;
        }
        fractions.push(value);
        next.insert(row.label.clone(), tween);
    }
    ctx.data_mut(|data| data.insert_temp(id, next));
    if animating {
        ctx.request_repaint();
    }
    fractions
}

fn top_tasks_block(ui: &mut Ui, rows: &[stats::TopTaskRow], width: f32, p: &Palette) {
    ui.add(Label::new(
        RichText::new("Top tasks")
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    let fractions = top_task_fractions(ui.ctx(), rows);
    for (row, fraction) in rows.iter().zip(fractions) {
        let duration = timer::fmt_total(row.secs);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::hover());
        let painter = ui.painter();
        let title: String = if row.label.chars().count() > TOP_TASK_TITLE_CHARS {
            row.label
                .chars()
                .take(TOP_TASK_TITLE_CHARS - 1)
                .collect::<String>()
                + "\u{2026}"
        } else {
            row.label.clone()
        };
        let text_y = rect.top() + 17.0;
        painter.text(
            Pos2::new(rect.left(), text_y),
            Align2::LEFT_CENTER,
            &title,
            font(Weight::Medium, 15.0),
            p.ink,
        );
        painter.text(
            Pos2::new(rect.right(), text_y),
            Align2::RIGHT_CENTER,
            &duration,
            mono(Weight::Medium, 12.5),
            p.ink_muted,
        );
        let bar_y = rect.bottom() - 12.0;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(rect.left(), bar_y), Vec2::new(width, 3.0)),
            0.0,
            p.line,
        );
        if fraction > 0.0 {
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.left(), bar_y),
                    Vec2::new(width * fraction, 3.0),
                ),
                0.0,
                p.ink_muted,
            );
        }
        painter.line_segment(
            [
                Pos2::new(rect.left(), rect.bottom() - 0.5),
                Pos2::new(rect.right(), rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, p.line),
        );
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Label, true, format!("{}, {duration}", row.label))
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct MixLayout {
    ring: f32,
    side_by_side: bool,
}

fn mix_layout(width: f32, widest_legend: f32) -> MixLayout {
    if width >= MIX_RING_SIZE + 16.0 + widest_legend {
        MixLayout {
            ring: MIX_RING_SIZE,
            side_by_side: true,
        }
    } else if width >= MIX_RING_COMPACT + 16.0 + widest_legend {
        MixLayout {
            ring: MIX_RING_COMPACT,
            side_by_side: true,
        }
    } else if width >= MIX_RING_SIZE {
        MixLayout {
            ring: MIX_RING_SIZE,
            side_by_side: false,
        }
    } else {
        MixLayout {
            ring: MIX_RING_COMPACT.min(width.max(0.0)),
            side_by_side: false,
        }
    }
}

fn mix_percent(secs: u64, total: u64) -> u32 {
    if total == 0 {
        return 0;
    }
    (((secs as f64 / total as f64) * 100.0).round() as u32).min(100)
}

fn mix_slice_label(kind: stats::ModeMixKind) -> &'static str {
    match kind {
        stats::ModeMixKind::Pomodoro => crate::ui::console::mode_label(Mode::Pomodoro),
        stats::ModeMixKind::Flowtime => crate::ui::console::mode_label(Mode::Flowtime),
        stats::ModeMixKind::Countdown => crate::ui::console::mode_label(Mode::Countdown),
        stats::ModeMixKind::OlderFocus => stats::OLDER_FOCUS_LABEL,
    }
}

fn mix_entries(mix: &stats::ModeMix) -> Vec<String> {
    mix.slices
        .iter()
        .map(|slice| {
            format!(
                "{} {} {}%",
                mix_slice_label(slice.kind),
                timer::fmt_total(slice.secs),
                mix_percent(slice.secs, mix.total_secs)
            )
        })
        .collect()
}

fn mix_tooltip(mix: &stats::ModeMix) -> String {
    mix_entries(mix).join("\n")
}

fn mix_a11y_label(mix: &stats::ModeMix) -> String {
    format!("Focus mix, {}", mix_entries(mix).join(", "))
}

fn mix_tick_style(kind: stats::ModeMixKind, p: &Palette) -> (Color32, bool) {
    match kind {
        stats::ModeMixKind::Pomodoro => (p.accent, false),
        stats::ModeMixKind::Flowtime => (p.ink, false),
        stats::ModeMixKind::Countdown => (p.ink_muted, false),
        stats::ModeMixKind::OlderFocus => (p.line, true),
    }
}

fn mix_tick_polygon(center: Pos2, ring: f32, index: u32) -> [Pos2; 4] {
    let r_mid = ring / 2.0 - MIX_RING_THICKNESS / 2.0;
    let pitch = std::f32::consts::TAU * r_mid / stats::MIX_TICKS as f32;
    let half_tangent = (pitch - 1.0).max(1.0) / 2.0;
    let angle = -std::f32::consts::FRAC_PI_2
        + index as f32 * std::f32::consts::TAU / stats::MIX_TICKS as f32;
    let (sin, cos) = angle.sin_cos();
    let radial = Vec2::new(cos, sin);
    let tangent = Vec2::new(-sin, cos);
    let inner = ring / 2.0 - MIX_RING_THICKNESS;
    let outer = ring / 2.0;
    let corner = |radius: f32, offset: f32| center + radial * radius + tangent * offset;
    [
        corner(inner, -half_tangent),
        corner(outer, -half_tangent),
        corner(outer, half_tangent),
        corner(inner, half_tangent),
    ]
}

// Clips a diagonal segment to a convex tick quad using per-edge half-planes.
fn mix_hatch_clip(start: Pos2, end: Pos2, quad: &[Pos2; 4]) -> Option<[Pos2; 2]> {
    let centroid = Pos2::new(
        quad.iter().map(|corner| corner.x).sum::<f32>() / quad.len() as f32,
        quad.iter().map(|corner| corner.y).sum::<f32>() / quad.len() as f32,
    );
    let mut t_min = 0.0f32;
    let mut t_max = 1.0f32;
    for edge in 0..quad.len() {
        let a = quad[edge];
        let b = quad[(edge + 1) % quad.len()];
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let side = |point: Pos2| dx * (point.y - a.y) - dy * (point.x - a.x);
        let center_side = side(centroid);
        if center_side == 0.0 {
            continue;
        }
        let inside = center_side.signum();
        let f0 = inside * side(start);
        let f1 = inside * side(end);
        if f0 < 0.0 && f1 < 0.0 {
            return None;
        }
        if (f0 < 0.0) != (f1 < 0.0) {
            let t = f0 / (f0 - f1);
            if f0 < 0.0 {
                t_min = t_min.max(t);
            } else {
                t_max = t_max.min(t);
            }
            if t_min > t_max {
                return None;
            }
        }
    }
    let at = |t: f32| {
        Pos2::new(
            start.x + (end.x - start.x) * t,
            start.y + (end.y - start.y) * t,
        )
    };
    Some([at(t_min), at(t_max)])
}

fn paint_mix_hatch(painter: &Painter, quad: &[Pos2; 4], color: Color32) {
    const SPACING: f32 = 5.0;
    let min_x = quad
        .iter()
        .map(|corner| corner.x)
        .fold(f32::INFINITY, f32::min);
    let max_x = quad
        .iter()
        .map(|corner| corner.x)
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = quad
        .iter()
        .map(|corner| corner.y)
        .fold(f32::INFINITY, f32::min);
    let max_y = quad
        .iter()
        .map(|corner| corner.y)
        .fold(f32::NEG_INFINITY, f32::max);
    let step = SPACING;
    let mut c = ((min_x + min_y) / step).ceil() * step;
    let c_max = max_x + max_y;
    while c <= c_max {
        let start = Pos2::new(min_x - SPACING, c - (min_x - SPACING));
        let end = Pos2::new(max_x + SPACING, c - (max_x + SPACING));
        if let Some([from, to]) = mix_hatch_clip(start, end, quad) {
            painter.line_segment([from, to], Stroke::new(1.0, color));
        }
        c += step;
    }
}

fn focus_mix_block(ui: &mut Ui, mix: &stats::ModeMix, width: f32, entry: f32, p: &Palette) {
    let entry = entry.clamp(0.0, 1.0);
    let (caption_rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(caption_rect.left(), caption_rect.center().y),
        Align2::LEFT_CENTER,
        "Focus mix",
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    painter.text(
        Pos2::new(caption_rect.right(), caption_rect.center().y),
        Align2::RIGHT_CENTER,
        "By timer mode",
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    ui.add_space(8.0);
    if mix.slices.is_empty() {
        empty_note(ui, "No focus mix in this range yet.", p);
        return;
    }

    let slice_secs: Vec<u64> = mix.slices.iter().map(|slice| slice.secs).collect();
    let counts = stats::apportion_mix_ticks(&slice_secs, stats::MIX_TICKS);
    let mut tick_kinds: Vec<stats::ModeMixKind> = Vec::with_capacity(stats::MIX_TICKS as usize);
    for (slice, &count) in mix.slices.iter().zip(counts.iter()) {
        for _ in 0..count {
            tick_kinds.push(slice.kind);
        }
    }

    let mut legend_items = Vec::with_capacity(mix.slices.len());
    let mut widest_legend = 0.0f32;
    for slice in &mix.slices {
        let (final_fill, hatched) = mix_tick_style(slice.kind, p);
        let label_galley = ui.painter().layout_no_wrap(
            mix_slice_label(slice.kind).to_owned(),
            font(Weight::Medium, 12.5),
            p.ink,
        );
        let share_text = format!(
            "{} \u{b7} {}%",
            timer::fmt_total(slice.secs),
            mix_percent(slice.secs, mix.total_secs)
        );
        let share_galley =
            ui.painter()
                .layout_no_wrap(share_text, mono(Weight::Medium, 11.5), p.ink_muted);
        let item_width = 10.0 + 6.0 + label_galley.size().x + 4.0 + share_galley.size().x;
        widest_legend = widest_legend.max(item_width);
        legend_items.push((final_fill, hatched, label_galley, share_galley, item_width));
    }

    let layout = mix_layout(width, widest_legend);
    let legend_width = if layout.side_by_side {
        width - layout.ring - 16.0
    } else {
        width
    };
    let mut rows = 1usize;
    let mut pen = 0.0f32;
    for item in &legend_items {
        if pen > 0.0 && pen + item.4 > legend_width {
            rows += 1;
            pen = 0.0;
        }
        pen += item.4 + 8.0;
    }
    let legend_height = rows as f32 * 20.0 + (rows - 1) as f32 * 6.0;
    let block_height = if layout.side_by_side {
        layout.ring.max(legend_height)
    } else {
        layout.ring + 12.0 + legend_height
    };
    let (block_rect, response) =
        ui.allocate_exact_size(Vec2::new(width, block_height), Sense::hover());

    let (ring_center, legend_left, legend_top) = if layout.side_by_side {
        (
            Pos2::new(block_rect.left() + layout.ring / 2.0, block_rect.center().y),
            block_rect.left() + layout.ring + 16.0,
            block_rect.center().y - legend_height / 2.0,
        )
    } else {
        (
            Pos2::new(block_rect.center().x, block_rect.top() + layout.ring / 2.0),
            block_rect.left(),
            block_rect.top() + layout.ring + 12.0,
        )
    };

    let painter = ui.painter();
    painter.circle_filled(ring_center, layout.ring / 2.0, p.bg);
    for (index, &kind) in tick_kinds.iter().enumerate() {
        let (final_fill, hatched) = mix_tick_style(kind, p);
        let fill = widgets::mix(p.line, final_fill, entry);
        let polygon = mix_tick_polygon(ring_center, layout.ring, index as u32);
        painter.add(Shape::convex_polygon(polygon.to_vec(), fill, Stroke::NONE));
        if hatched {
            let hatch = widgets::mix(p.line, p.ink_muted, entry);
            paint_mix_hatch(painter, &polygon, hatch);
        }
    }

    if let Some(top) = mix.top_slice() {
        let percent_galley = painter.layout_no_wrap(
            format!("{}%", mix_percent(top.secs, mix.total_secs)),
            mono(Weight::Semibold, 20.0),
            p.ink,
        );
        let label_galley = painter.layout_no_wrap(
            mix_slice_label(top.kind).to_owned(),
            font(Weight::Medium, 11.0),
            p.ink_muted,
        );
        let total_height = percent_galley.size().y + 2.0 + label_galley.size().y;
        let top_y = ring_center.y - total_height / 2.0;
        let percent_x = ring_center.x - percent_galley.size().x / 2.0;
        let label_y = top_y + percent_galley.size().y + 2.0;
        let label_x = ring_center.x - label_galley.size().x / 2.0;
        painter.galley(Pos2::new(percent_x, top_y), percent_galley, p.ink);
        painter.galley(Pos2::new(label_x, label_y), label_galley, p.ink_muted);
    }

    let mut row = 0usize;
    let mut pen = 0.0f32;
    for (final_fill, hatched, label_galley, share_galley, item_width) in legend_items {
        if pen > 0.0 && pen + item_width > legend_width {
            row += 1;
            pen = 0.0;
        }
        let item_left = legend_left + pen;
        let item_top = legend_top + row as f32 * (20.0 + 6.0);
        let swatch_rect =
            Rect::from_min_size(Pos2::new(item_left, item_top + 5.0), Vec2::splat(10.0));
        if hatched {
            widgets::hatch_swatch(painter, swatch_rect, p);
        } else {
            painter.rect_filled(swatch_rect, CornerRadius::same(2), final_fill);
        }
        let text_x = swatch_rect.right() + 6.0;
        let label_width = label_galley.size().x;
        let label_height = label_galley.size().y;
        let share_height = share_galley.size().y;
        painter.galley(
            Pos2::new(text_x, item_top + (20.0 - label_height) / 2.0),
            label_galley,
            p.ink,
        );
        painter.galley(
            Pos2::new(
                text_x + label_width + 4.0,
                item_top + (20.0 - share_height) / 2.0,
            ),
            share_galley,
            p.ink_muted,
        );
        pen += item_width + 8.0;
    }

    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, mix_a11y_label(mix)));
    let _ = response.on_hover_text(mix_tooltip(mix));
}

fn session_lengths_block(ui: &mut Ui, lengths: &stats::SessionLengths, width: f32, p: &Palette) {
    let (caption_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, SESSION_HEADER_HEIGHT), Sense::hover());
    let total = session_count_label(lengths.rows.iter().map(|row| row.count).sum());
    let painter = ui.painter();
    painter.text(
        Pos2::new(caption_rect.left(), caption_rect.center().y),
        Align2::LEFT_CENTER,
        "Session lengths",
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    painter.text(
        Pos2::new(caption_rect.right(), caption_rect.center().y),
        Align2::RIGHT_CENTER,
        total,
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    ui.add_space(8.0);
    if lengths.rows.is_empty() {
        empty_note(ui, "No sessions in this range yet.", p);
        return;
    }

    for (index, row) in lengths.rows.iter().enumerate() {
        if index > 0 {
            ui.add_space(SESSION_ROW_GAP);
        }
        let (row_rect, response) =
            ui.allocate_exact_size(Vec2::new(width, SESSION_ROW_HEIGHT), Sense::hover());
        let painter = ui.painter();
        let header_center = row_rect.top() + SESSION_HEADER_HEIGHT / 2.0;
        painter.text(
            Pos2::new(row_rect.left(), header_center),
            Align2::LEFT_CENTER,
            crate::ui::console::mode_label(row.mode),
            font(Weight::Medium, 12.5),
            p.ink,
        );
        painter.text(
            Pos2::new(row_rect.right(), header_center),
            Align2::RIGHT_CENTER,
            format!(
                "{} \u{b7} median {}",
                session_count_label(row.count),
                timer::fmt_total(row.median_secs)
            ),
            font(Weight::Medium, 12.5),
            p.ink_muted,
        );

        let strip_top = row_rect.bottom() - SESSION_STRIP_HEIGHT;
        let center_y = strip_top + SESSION_STRIP_HEIGHT / 2.0;
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(row_rect.left(), center_y),
                Vec2::new(row_rect.width(), 1.0),
            ),
            0.0,
            p.line,
        );
        let min_x = session_span_x(row.min_secs, lengths.axis_max_secs, row_rect.left(), width);
        let median_x = session_span_x(
            row.median_secs,
            lengths.axis_max_secs,
            row_rect.left(),
            width,
        );
        let max_x = session_span_x(row.max_secs, lengths.axis_max_secs, row_rect.left(), width);
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(min_x, center_y - 1.0),
                Pos2::new(max_x, center_y + 1.0),
            ),
            0.0,
            p.ink_muted,
        );
        for cap_x in [min_x, max_x] {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(cap_x - 0.5, center_y - 4.0),
                    Pos2::new(cap_x + 0.5, center_y + 4.0),
                ),
                0.0,
                p.ink_muted,
            );
        }
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(median_x - 1.5, center_y - 7.0),
                Pos2::new(median_x + 1.5, center_y + 7.0),
            ),
            0.0,
            p.accent,
        );

        let label = session_row_a11y(row);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, label.clone()));
        let _ = response.on_hover_text(&label);
    }

    ui.add_space(SESSION_ROW_GAP);
    let (axis_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, SESSION_AXIS_HEIGHT), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        Rect::from_min_size(axis_rect.min, Vec2::new(width, 1.0)),
        0.0,
        p.line,
    );
    for tick_x in [
        axis_rect.left(),
        axis_rect.center().x - 0.5,
        axis_rect.right() - 1.0,
    ] {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(tick_x, axis_rect.top()),
                Vec2::new(1.0, SESSION_TICK_HEIGHT),
            ),
            0.0,
            p.line,
        );
    }
    let axis_font = mono(Weight::Medium, 10.5);
    let left_galley = painter.layout_no_wrap("0m".to_owned(), axis_font.clone(), p.ink_muted);
    let center_galley = painter.layout_no_wrap(
        timer::fmt_total(lengths.axis_max_secs / 2),
        axis_font.clone(),
        p.ink_muted,
    );
    let right_galley = painter.layout_no_wrap(
        timer::fmt_total(lengths.axis_max_secs),
        axis_font,
        p.ink_muted,
    );
    let left_width = left_galley.size().x;
    let center_width = center_galley.size().x;
    let right_width = right_galley.size().x;
    let label_top = axis_rect.top() + SESSION_AXIS_HEIGHT - SESSION_AXIS_LABEL_HEIGHT;
    let label_y =
        |galley_height: f32| label_top + (SESSION_AXIS_LABEL_HEIGHT - galley_height) / 2.0;
    if session_axis_center_fits(left_width, center_width, right_width, width) {
        let center_height = center_galley.size().y;
        painter.galley(
            Pos2::new(
                axis_rect.center().x - center_width / 2.0,
                label_y(center_height),
            ),
            center_galley,
            p.ink_muted,
        );
    }
    let left_height = left_galley.size().y;
    painter.galley(
        Pos2::new(axis_rect.left(), label_y(left_height)),
        left_galley,
        p.ink_muted,
    );
    let right_height = right_galley.size().y;
    painter.galley(
        Pos2::new(axis_rect.right() - right_width, label_y(right_height)),
        right_galley,
        p.ink_muted,
    );
}

fn tower_width_for(slot_width: f32) -> f32 {
    (slot_width * 0.62).clamp(28.0, 46.0)
}

fn tower_color(index: usize, p: &Palette) -> (Color32, Color32) {
    match index % TOWER_COLOR_COUNT {
        0 => (p.accent, p.on_accent),
        1 => (p.rest, p.on_rest),
        2 => (p.ink, p.bg),
        3 => (p.ink_muted, p.bg),
        4 => (p.accent.lerp_to_gamma(p.rest, 0.5), p.bg),
        _ => (p.rest.lerp_to_gamma(p.ink, 0.5), p.bg),
    }
}

fn tower_label_fits(label_width: f32, tower_width: f32, segment_height: f32) -> bool {
    segment_height >= TOWER_LABEL_MIN_HEIGHT && label_width <= tower_width - 4.0
}

fn truncate_legend_label(label: &str) -> String {
    if label.chars().count() > TOWER_LEGEND_CHARS {
        let mut truncated: String = label.chars().take(TOWER_LEGEND_CHARS).collect();
        truncated.push('…');
        truncated
    } else {
        label.to_owned()
    }
}

fn tower_plot_height(day_total: u64, max_total: u64) -> f32 {
    if day_total == 0 || max_total == 0 {
        return 0.0;
    }
    (TOWER_CHART_HEIGHT * day_total as f32 / max_total as f32)
        .max(3.0)
        .round()
}

fn tower_day_entries(day: &TowerDay) -> Vec<String> {
    let mut entries = vec![format!(
        "{} · {}",
        day.day,
        timer::fmt_total(day.total_secs)
    )];
    for segment in &day.segments {
        entries.push(format!(
            "{} {}",
            segment.label,
            timer::fmt_total(segment.secs)
        ));
    }
    entries
}

fn tower_day_tooltip(day: &TowerDay) -> String {
    tower_day_entries(day).join("\n")
}

fn tower_day_a11y_label(day: &TowerDay) -> String {
    tower_day_entries(day).join(" · ")
}

fn empty_week_note(towers: &WeeklyTowers) -> Option<&'static str> {
    if towers.days.iter().all(|day| day.total_secs == 0) {
        Some("No focus time in the last 7 days.")
    } else {
        None
    }
}

fn tower_block(
    ui: &mut Ui,
    app: &mut App,
    towers: &WeeklyTowers,
    now: i64,
    width: f32,
    entry: f32,
    p: &Palette,
) {
    let entry = entry.clamp(0.0, 1.0);
    ui.add(Label::new(
        RichText::new("Weekly towers")
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
    ));
    ui.add_space(8.0);

    let max_total = towers
        .days
        .iter()
        .map(|day| day.total_secs)
        .max()
        .unwrap_or(0);
    let today = today_key(now);
    let column_width = width / 7.0;

    let mut styles: Vec<(Color32, Color32)> = Vec::with_capacity(towers.totals.len());
    let mut color_index = 0usize;
    for total in &towers.totals {
        if total.older {
            styles.push((p.line, p.ink));
        } else {
            styles.push(tower_color(color_index, p));
            color_index += 1;
        }
    }

    let (row_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, TOWER_BLOCK_HEIGHT), Sense::hover());
    let baseline_y = row_rect.top() + TOWER_CHART_HEIGHT;
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(row_rect.left(), baseline_y),
            Vec2::new(width, 1.0),
        ),
        0.0,
        p.line,
    );

    for (index, day) in towers.days.iter().enumerate() {
        let column_rect = Rect::from_min_size(
            Pos2::new(
                row_rect.left() + column_width * index as f32,
                row_rect.top(),
            ),
            Vec2::new(column_width, TOWER_BLOCK_HEIGHT),
        );
        if day.total_secs > 0 {
            let tower_width = tower_width_for(column_width);
            let center_x = column_rect.center().x;
            let left = center_x - tower_width / 2.0;
            let right = center_x + tower_width / 2.0;
            let plot_height = tower_plot_height(day.total_secs, max_total);
            let secs: Vec<u64> = day.segments.iter().map(|segment| segment.secs).collect();
            let heights = stack_heights(&secs, plot_height);
            let mut bottom = baseline_y;
            for (segment_index, segment) in day.segments.iter().enumerate() {
                let segment_height = heights.get(segment_index).copied().unwrap_or(0.0) * entry;
                let top = bottom - segment_height;
                let segment_rect =
                    Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom));
                bottom = top;
                if segment_height <= 0.0 {
                    continue;
                }
                let (fill, text_color) = if segment.older {
                    (p.line, p.ink)
                } else {
                    towers
                        .totals
                        .iter()
                        .position(|total| !total.older && total.label == segment.label)
                        .and_then(|position| styles.get(position).copied())
                        .unwrap_or((p.accent, p.on_accent))
                };
                let painter = ui.painter();
                painter.rect_filled(segment_rect, 0.0, fill);
                if segment.older {
                    widgets::paint_hatch(painter, segment_rect, p);
                }
                let duration = timer::fmt_total(segment.secs);
                let galley =
                    painter.layout_no_wrap(duration, mono(Weight::Medium, 10.5), text_color);
                if tower_label_fits(galley.size().x, tower_width, segment_height) {
                    painter.galley(
                        segment_rect.center() - galley.size() / 2.0,
                        galley,
                        text_color,
                    );
                }
            }
        }
        let day_number = day.day.get(8..).unwrap_or("");
        ui.painter().text(
            Pos2::new(column_rect.center().x, baseline_y + 7.0),
            Align2::CENTER_TOP,
            day_number,
            mono(Weight::Medium, 12.0),
            if day.day == today { p.ink } else { p.ink_muted },
        );
        let response = ui.interact(
            column_rect,
            ui.scope_id().with(("stats_tower_column", index)),
            Sense::hover(),
        );
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, tower_day_a11y_label(day)));
        let _ = response.on_hover_text(tower_day_tooltip(day));
    }

    if let Some(note) = empty_week_note(towers) {
        ui.add_space(8.0);
        empty_note(ui, note, p);
        tower_tag_toggles(ui, app, now, width, p);
        return;
    }

    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
        for (total, &(fill, _)) in towers.totals.iter().zip(styles.iter()) {
            let label = truncate_legend_label(&total.label);
            let duration = timer::fmt_total(total.secs);
            let label_galley =
                ui.painter()
                    .layout_no_wrap(label, font(Weight::Medium, 12.5), p.ink);
            let duration_galley = ui.painter().layout_no_wrap(
                duration.clone(),
                mono(Weight::Medium, 11.5),
                p.ink_muted,
            );
            let label_width = label_galley.size().x;
            let label_height = label_galley.size().y;
            let duration_width = duration_galley.size().x;
            let duration_height = duration_galley.size().y;
            let item_width = 10.0 + 6.0 + label_width + 4.0 + duration_width;
            let height = 20.0_f32.max(label_height).max(duration_height);
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(item_width, height), Sense::hover());
            let painter = ui.painter();
            let swatch_rect = Rect::from_min_size(
                Pos2::new(rect.left(), rect.center().y - 5.0),
                Vec2::splat(10.0),
            );
            if total.older {
                widgets::hatch_swatch(painter, swatch_rect, p);
            } else {
                painter.rect_filled(swatch_rect, CornerRadius::same(widgets::CORNER), fill);
            }
            let text_x = swatch_rect.right() + 6.0;
            painter.galley(
                Pos2::new(text_x, rect.center().y - label_height / 2.0),
                label_galley,
                p.ink,
            );
            painter.galley(
                Pos2::new(
                    text_x + label_width + 4.0,
                    rect.center().y - duration_height / 2.0,
                ),
                duration_galley,
                p.ink_muted,
            );
            let hover = format!("{} · {}", total.label, duration);
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &hover));
            let _ = response.on_hover_text(&hover);
        }
    });
    tower_tag_toggles(ui, app, now, width, p);
}

/// Checkbox rows choosing which tags segment Weekly towers. Checked means
/// the tag can segment; unchecking `#main` and `#extra` leaves subject
/// tags. Keyboard: Tab to the list, arrows move, Enter or Space toggles.
fn tower_tag_toggles(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let tags = stats::tower_tags(&app.state, now);
    if tags.is_empty() {
        return;
    }
    if app.tower_tag_selected >= tags.len() {
        app.tower_tag_selected = tags.len() - 1;
    }
    ui.add_space(16.0);
    ui.add(Label::new(
        RichText::new("Tags in towers")
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
    ));
    ui.add_space(2.0);
    ui.add(
        Label::new(
            RichText::new("Uncheck a tag to leave it out of the towers.")
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(8.0);
    let focused = app.focus == Focus::StatsTowerTags;
    let mut toggle: Option<String> = None;
    for (index, tag) in tags.iter().enumerate() {
        if index > 0 {
            rule(ui, width, p);
        }
        let shown = !app.state.settings.hidden_tower_tags.contains(tag);
        let selected = focused && index == app.tower_tag_selected;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
        if selected {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(widgets::CORNER), p.surface);
            ui.painter().rect_stroke(
                rect.shrink(1.0),
                CornerRadius::same(widgets::CORNER),
                Stroke::new(2.0, p.accent),
                StrokeKind::Inside,
            );
            app.reveal_focus(ui, rect);
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(widgets::CORNER), p.surface);
        }
        let box_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 22.0, rect.center().y),
            Vec2::splat(18.0),
        );
        let painter = ui.painter();
        if shown {
            painter.rect_filled(box_rect, CornerRadius::same(widgets::CORNER), p.accent);
            let stroke = Stroke::new(2.0, p.on_accent);
            let a = Pos2::new(box_rect.left() + 4.5, box_rect.center().y);
            let b = Pos2::new(box_rect.left() + 7.8, box_rect.bottom() - 4.5);
            let c = Pos2::new(box_rect.right() - 4.0, box_rect.top() + 4.8);
            painter.line_segment([a, b], stroke);
            painter.line_segment([b, c], stroke);
        } else {
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(widgets::CORNER),
                Stroke::new(1.5, p.ink_muted),
                StrokeKind::Inside,
            );
        }
        let label = format!("#{tag}");
        let state_label = if shown { "Shown" } else { "Hidden" };
        let label_galley = painter.layout_no_wrap(
            label.clone(),
            font(Weight::Medium, 15.0),
            if shown { p.ink } else { p.ink_muted },
        );
        painter.galley(
            Pos2::new(
                rect.left() + 44.0,
                rect.center().y - label_galley.size().y / 2.0,
            ),
            label_galley,
            if shown { p.ink } else { p.ink_muted },
        );
        let state_galley = painter.layout_no_wrap(
            state_label.to_owned(),
            font(Weight::Medium, 12.5),
            p.ink_muted,
        );
        painter.galley(
            Pos2::new(
                rect.right() - state_galley.size().x,
                rect.center().y - state_galley.size().y / 2.0,
            ),
            state_galley,
            p.ink_muted,
        );
        let a11y = format!("Show {label} in Weekly towers");
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, shown, &a11y));
        if response.clicked() {
            app.tower_tag_selected = index;
            app.focus = Focus::StatsTowerTags;
            toggle = Some(tag.clone());
        }
        let _ = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    if let Some(tag) = toggle {
        app.toggle_tower_tag(&tag);
    }
}

fn weekday_bar_height(secs: u64, max_secs: u64, entry: f32) -> f32 {
    if secs == 0 || max_secs == 0 {
        return 0.0;
    }
    (WEEKDAY_PLOT_HEIGHT * secs as f32 / max_secs as f32)
        .round()
        .max(4.0)
        * entry.clamp(0.0, 1.0)
}

fn weekday_column_width(slot: f32) -> f32 {
    (slot * 0.34).clamp(8.0, 18.0)
}

fn weekday_leading_index(rhythm: &stats::WeekdayRhythm) -> Option<usize> {
    let mut best: Option<(usize, u64)> = None;
    for (index, day) in rhythm.days.iter().enumerate() {
        if day.secs > 0 && best.is_none_or(|(_, secs)| day.secs > secs) {
            best = Some((index, day.secs));
        }
    }
    best.map(|(index, _)| index)
}

fn weekday_duration_fits(label_width: f32, slot: f32) -> bool {
    label_width <= slot - 4.0
}

fn weekday_a11y_label(day: &stats::WeekdayBar) -> String {
    format!(
        "{} \u{b7} {} \u{b7} {}",
        day.long_label,
        timer::fmt_total(day.secs),
        active_days_phrase(day.active_days)
    )
}

fn plan_day_planned_secs(day: &stats::PlanActualDay) -> Option<u64> {
    day.planned
        .as_ref()
        .map(|planned| u64::from(planned.planned_mins).saturating_mul(60))
}

fn plan_max_secs(days: &[&stats::PlanActualDay]) -> u64 {
    days.iter()
        .map(|day| plan_day_planned_secs(day).unwrap_or(0).max(day.actual_secs))
        .max()
        .unwrap_or(0)
}

fn plan_bar_height(secs: u64, max_secs: u64, plot_height: f32, entry: f32) -> f32 {
    if secs == 0 || max_secs == 0 || plot_height <= 0.0 || entry <= 0.0 {
        return 0.0;
    }
    let ratio = (secs as f32 / max_secs as f32).clamp(0.0, 1.0);
    let raw = (ratio * plot_height).clamp(PLAN_MIN_VISIBLE_HEIGHT.min(plot_height), plot_height);
    raw * entry.clamp(0.0, 1.0)
}

fn plan_bar_width(secs: u64, max_secs: u64, track_width: f32, entry: f32) -> f32 {
    if secs == 0 || max_secs == 0 || track_width <= 0.0 || entry <= 0.0 {
        return 0.0;
    }
    let ratio = (secs as f32 / max_secs as f32).clamp(0.0, 1.0);
    (ratio * track_width).min(track_width) * entry.clamp(0.0, 1.0)
}

fn plan_column_width(slot: f32) -> f32 {
    (slot * 0.46).clamp(10.0, 24.0)
}

fn plan_actual_column_width(planned_width: f32) -> f32 {
    (planned_width - 4.0).max(4.0)
}

fn plan_actual_duration_fits(label_width: f32, slot: f32) -> bool {
    label_width <= slot - 4.0
}

fn plan_strip_slice<T>(items: &[T], cap: usize) -> &[T] {
    if items.len() > cap {
        &items[items.len() - cap..]
    } else {
        items
    }
}

fn plan_day_a11y(day: &stats::PlanActualDay) -> String {
    let date = day.date.format("%a %b %-d");
    let done = timer::fmt_total(day.actual_secs);
    match &day.planned {
        Some(planned) => format!(
            "{date} \u{b7} planned {} \u{b7} done {done}",
            plan::fmt_mins(planned.planned_mins)
        ),
        None => format!("{date} \u{b7} planned not recorded \u{b7} done {done}"),
    }
}

fn plan_actual_a11y_summary(pa: &stats::PlanActual) -> String {
    let mut parts = vec![
        "Plan vs actual".to_owned(),
        format!("{} planned", plan::fmt_mins(pa.planned_mins)),
        format!("{} done", timer::fmt_total(pa.actual_secs)),
    ];
    if let Some(pct) = pa.adherence_percent {
        parts.push(format!("{pct}%"));
    }
    parts.join(" \u{b7} ")
}

fn plan_actual_summary_job(pa: &stats::PlanActual, p: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let num_fmt = egui::TextFormat {
        font_id: mono(Weight::Medium, 12.0),
        color: p.ink_muted,
        ..Default::default()
    };
    let text_fmt = egui::TextFormat {
        font_id: font(Weight::Medium, 12.0),
        color: p.ink_muted,
        ..Default::default()
    };
    job.append(&plan::fmt_mins(pa.planned_mins), 0.0, num_fmt.clone());
    job.append(" planned \u{b7} ", 0.0, text_fmt.clone());
    job.append(&timer::fmt_total(pa.actual_secs), 0.0, num_fmt.clone());
    job.append(" done", 0.0, text_fmt.clone());
    if let Some(pct) = pa.adherence_percent {
        job.append(" \u{b7} ", 0.0, text_fmt);
        job.append(&format!("{pct}%"), 0.0, num_fmt);
    }
    job
}

fn plan_actual_notes(pa: &stats::PlanActual, range: StatsRange, today: NaiveDate) -> Vec<String> {
    let mut notes = Vec::new();
    if pa.planned_mins == 0 && pa.actual_secs > 0 {
        notes.push("No planned time recorded.".to_owned());
    }
    if range != StatsRange::AllTime && pa.recorded_days < pa.window_days {
        notes.push(format!(
            "Planned recorded for {} of {} days.",
            pa.recorded_days, pa.window_days
        ));
    }
    if pa.without_estimate > 0 {
        if pa.without_estimate == 1 {
            notes.push("1 task without estimate.".to_owned());
        } else {
            notes.push(format!("{} tasks without estimate.", pa.without_estimate));
        }
    }
    let has_past_recorded = pa
        .days
        .iter()
        .any(|day| day.planned.is_some() && day.date < today);
    if has_past_recorded {
        notes.push("Past days show the plan as last saved that day.".to_owned());
    }
    notes
}

fn plan_actual_legend(ui: &mut Ui, width: f32, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 16.0), Sense::hover());
    let painter = ui.painter();
    let cy = rect.center().y;
    let swatch_y = cy - PLAN_LEGEND_SWATCH / 2.0;

    let planned_swatch = Rect::from_min_size(
        Pos2::new(rect.left(), swatch_y),
        Vec2::splat(PLAN_LEGEND_SWATCH),
    );
    painter.rect_filled(planned_swatch, CornerRadius::same(1), p.surface);
    painter.rect_stroke(
        planned_swatch,
        CornerRadius::same(1),
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );
    let planned_galley = painter.layout_no_wrap(
        "Planned".to_owned(),
        font(Weight::Medium, 11.5),
        p.ink_muted,
    );
    let planned_text_x = planned_swatch.right() + 5.0;
    let planned_text_right = planned_text_x + planned_galley.size().x;
    painter.galley(
        Pos2::new(planned_text_x, cy - planned_galley.size().y / 2.0),
        planned_galley,
        p.ink_muted,
    );

    let done_swatch = Rect::from_min_size(
        Pos2::new(planned_text_right + 14.0, swatch_y),
        Vec2::splat(PLAN_LEGEND_SWATCH),
    );
    painter.rect_filled(done_swatch, CornerRadius::same(1), p.ink_muted);
    let done_galley =
        painter.layout_no_wrap("Done".to_owned(), font(Weight::Medium, 11.5), p.ink_muted);
    painter.galley(
        Pos2::new(done_swatch.right() + 5.0, cy - done_galley.size().y / 2.0),
        done_galley,
        p.ink_muted,
    );
}

fn plan_actual_today_bar(
    ui: &mut Ui,
    day: &stats::PlanActualDay,
    width: f32,
    entry: f32,
    p: &Palette,
) {
    let planned_secs = plan_day_planned_secs(day);
    let max_secs = planned_secs.unwrap_or(0).max(day.actual_secs);

    let (bar_rect, bar_resp) =
        ui.allocate_exact_size(Vec2::new(width, PLAN_TODAY_BAR_HEIGHT), Sense::hover());
    let painter = ui.painter();
    let planned_w = planned_secs
        .map(|secs| plan_bar_width(secs, max_secs, width, entry))
        .unwrap_or(0.0);
    let planned_rect = (planned_w > 0.0)
        .then(|| Rect::from_min_size(bar_rect.min, Vec2::new(planned_w, PLAN_TODAY_BAR_HEIGHT)));
    if let Some(rect) = planned_rect {
        painter.rect_filled(rect, CornerRadius::same(2), p.surface);
    }

    let actual_w = plan_bar_width(day.actual_secs, max_secs, width, entry);
    if actual_w > 0.0 {
        let inset_y = if planned_rect.is_some() { 3.0 } else { 2.0 };
        let actual_rect = Rect::from_min_size(
            Pos2::new(bar_rect.left(), bar_rect.top() + inset_y),
            Vec2::new(actual_w, PLAN_TODAY_BAR_HEIGHT - inset_y * 2.0),
        );
        painter.rect_filled(actual_rect, CornerRadius::same(1), p.accent);
    }

    if let Some(rect) = planned_rect {
        painter.rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
    }

    let a11y = plan_day_a11y(day);
    bar_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, a11y.clone()));
    let _ = bar_resp.on_hover_text(&a11y);

    ui.add_space(6.0);
    let mut left_job = LayoutJob::default();
    let label_fmt = egui::TextFormat {
        font_id: font(Weight::Medium, 12.0),
        color: p.ink_muted,
        ..Default::default()
    };
    let val_fmt = egui::TextFormat {
        font_id: mono(Weight::Medium, 12.0),
        color: p.ink,
        ..Default::default()
    };
    match &day.planned {
        Some(planned) => {
            left_job.append("Planned ", 0.0, label_fmt.clone());
            left_job.append(&plan::fmt_mins(planned.planned_mins), 0.0, val_fmt.clone());
        }
        None => {
            left_job.append("Planned not recorded", 0.0, label_fmt.clone());
        }
    }
    let mut right_job = LayoutJob::default();
    right_job.append("Done ", 0.0, label_fmt);
    right_job.append(&timer::fmt_total(day.actual_secs), 0.0, val_fmt);

    let left_galley = ui.painter().layout_job(left_job);
    let right_galley = ui.painter().layout_job(right_job);
    let row_h = left_galley.size().y.max(right_galley.size().y).max(16.0);
    let (label_rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
    let painter = ui.painter();
    painter.galley(
        Pos2::new(
            label_rect.left(),
            label_rect.center().y - left_galley.size().y / 2.0,
        ),
        left_galley,
        p.ink,
    );
    painter.galley(
        Pos2::new(
            label_rect.right() - right_galley.size().x,
            label_rect.center().y - right_galley.size().y / 2.0,
        ),
        right_galley,
        p.ink,
    );
}

fn plan_actual_seven_days(
    ui: &mut Ui,
    days: &[stats::PlanActualDay],
    today: NaiveDate,
    width: f32,
    entry: f32,
    p: &Palette,
) {
    if days.is_empty() {
        return;
    }
    let refs: Vec<&stats::PlanActualDay> = days.iter().collect();
    let max_secs = plan_max_secs(&refs);

    let painter = ui.painter();
    let day_galley =
        painter.layout_no_wrap("Mon".to_owned(), font(Weight::Medium, 12.0), p.ink_muted);
    let duration_galley =
        painter.layout_no_wrap("0m".to_owned(), mono(Weight::Medium, 10.5), p.ink_muted);
    let day_height = day_galley.size().y;
    let duration_height = duration_galley.size().y;
    let row_height =
        PLAN_PLOT_HEIGHT + PLAN_BASELINE_GAP + day_height + PLAN_LABEL_GAP + duration_height;
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, row_height), Sense::hover());
    let baseline_y = row_rect.top() + PLAN_PLOT_HEIGHT;
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(row_rect.left(), baseline_y),
            Vec2::new(width, 1.0),
        ),
        0.0,
        p.line,
    );

    let slot = width / days.len() as f32;
    let col_w = plan_column_width(slot);
    let actual_w = plan_actual_column_width(col_w);
    let day_top = baseline_y + PLAN_BASELINE_GAP;
    let duration_top = day_top + day_height + PLAN_LABEL_GAP;

    for (index, day) in days.iter().enumerate() {
        let slot_left = row_rect.left() + slot * index as f32;
        let center_x = slot_left + slot / 2.0;
        let is_today = day.date == today;
        let planned_secs = plan_day_planned_secs(day);
        let planned_h = planned_secs
            .map(|secs| plan_bar_height(secs, max_secs, PLAN_PLOT_HEIGHT, entry))
            .unwrap_or(0.0);
        let planned_rect = (planned_h > 0.0).then(|| {
            Rect::from_min_max(
                Pos2::new(center_x - col_w / 2.0, baseline_y - planned_h),
                Pos2::new(center_x + col_w / 2.0, baseline_y),
            )
        });

        let painter = ui.painter();
        if let Some(rect) = planned_rect {
            painter.rect_filled(rect, CornerRadius::same(1), p.surface);
        }

        let actual_h = plan_bar_height(day.actual_secs, max_secs, PLAN_PLOT_HEIGHT, entry);
        if actual_h > 0.0 {
            let actual_rect = Rect::from_min_max(
                Pos2::new(center_x - actual_w / 2.0, baseline_y - actual_h),
                Pos2::new(center_x + actual_w / 2.0, baseline_y),
            );
            let fill = if is_today { p.accent } else { p.ink_muted };
            painter.rect_filled(actual_rect, 0.0, fill);
        }

        if let Some(rect) = planned_rect {
            painter.rect_stroke(
                rect,
                CornerRadius::same(1),
                Stroke::new(1.0, p.line),
                StrokeKind::Inside,
            );
        }

        let weekday_label = day.date.format("%a").to_string();
        painter.text(
            Pos2::new(center_x, day_top),
            Align2::CENTER_TOP,
            weekday_label,
            font(Weight::Medium, 12.0),
            if is_today { p.ink } else { p.ink_muted },
        );
        let duration_galley = painter.layout_no_wrap(
            timer::fmt_total(day.actual_secs),
            mono(Weight::Medium, 10.5),
            p.ink_muted,
        );
        let duration_width = duration_galley.size().x;
        if plan_actual_duration_fits(duration_width, slot) {
            painter.galley(
                Pos2::new(center_x - duration_width / 2.0, duration_top),
                duration_galley,
                p.ink_muted,
            );
        }

        let slot_rect = Rect::from_min_size(
            Pos2::new(slot_left, row_rect.top()),
            Vec2::new(slot, row_height),
        );
        let response = ui.interact(
            slot_rect,
            ui.scope_id().with(("stats_plan_actual_day", index)),
            Sense::hover(),
        );
        let a11y = plan_day_a11y(day);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, a11y.clone()));
        let _ = response.on_hover_text(&a11y);
    }
}

fn plan_actual_tick_strip(
    ui: &mut Ui,
    days: &[&stats::PlanActualDay],
    today: NaiveDate,
    width: f32,
    entry: f32,
    p: &Palette,
) {
    if days.is_empty() {
        return;
    }
    let max_secs = plan_max_secs(days);
    let first_label = days[0].date.format("%b %-d").to_string();
    let last_label = days[days.len() - 1].date.format("%b %-d").to_string();
    let first_galley =
        ui.painter()
            .layout_no_wrap(first_label, mono(Weight::Medium, 10.5), p.ink_muted);
    let last_galley =
        ui.painter()
            .layout_no_wrap(last_label, mono(Weight::Medium, 10.5), p.ink_muted);
    let axis_height = first_galley.size().y.max(last_galley.size().y);
    let row_height = PLAN_TICK_HEIGHT + PLAN_BASELINE_GAP + axis_height;
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, row_height), Sense::hover());
    let baseline_y = row_rect.top() + PLAN_TICK_HEIGHT;

    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(row_rect.left(), baseline_y),
            Vec2::new(width, 1.0),
        ),
        0.0,
        p.line,
    );

    let count = days.len();
    let slot = width / count as f32;
    let tick_w = if count == 1 {
        (slot * 0.4).clamp(6.0, 24.0)
    } else {
        (slot - 2.0).clamp(3.0, 12.0)
    };
    let actual_w = if tick_w >= 6.0 { tick_w - 2.0 } else { tick_w };

    for (index, day) in days.iter().enumerate() {
        let slot_left = row_rect.left() + slot * index as f32;
        let center_x = slot_left + slot / 2.0;
        let is_today = day.date == today;
        let planned_secs = plan_day_planned_secs(day);
        let planned_h = planned_secs
            .map(|secs| plan_bar_height(secs, max_secs, PLAN_TICK_HEIGHT, entry))
            .unwrap_or(0.0);
        let planned_rect = (planned_h > 0.0).then(|| {
            Rect::from_min_max(
                Pos2::new(center_x - tick_w / 2.0, baseline_y - planned_h),
                Pos2::new(center_x + tick_w / 2.0, baseline_y),
            )
        });

        let painter = ui.painter();
        if let Some(rect) = planned_rect {
            painter.rect_filled(rect, 0.0, p.surface);
        }

        let actual_h = plan_bar_height(day.actual_secs, max_secs, PLAN_TICK_HEIGHT, entry);
        if actual_h > 0.0 {
            let actual_rect = Rect::from_min_max(
                Pos2::new(center_x - actual_w / 2.0, baseline_y - actual_h),
                Pos2::new(center_x + actual_w / 2.0, baseline_y),
            );
            let fill = if is_today { p.accent } else { p.ink_muted };
            painter.rect_filled(actual_rect, 0.0, fill);
        }

        if let Some(rect) = planned_rect {
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
        }

        let slot_rect = Rect::from_min_size(
            Pos2::new(slot_left, row_rect.top()),
            Vec2::new(slot, PLAN_TICK_HEIGHT),
        );
        let response = ui.interact(
            slot_rect,
            ui.scope_id().with(("stats_plan_actual_tick", index)),
            Sense::hover(),
        );
        let a11y = plan_day_a11y(day);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, a11y.clone()));
        let _ = response.on_hover_text(&a11y);
    }

    let axis_y = baseline_y + PLAN_BASELINE_GAP;
    let show_last = count > 1 && first_galley.size().x + 8.0 + last_galley.size().x <= width;
    let painter = ui.painter();
    painter.galley(
        Pos2::new(row_rect.left(), axis_y),
        first_galley,
        p.ink_muted,
    );
    if show_last {
        painter.galley(
            Pos2::new(row_rect.right() - last_galley.size().x, axis_y),
            last_galley,
            p.ink_muted,
        );
    }
}

fn plan_actual_block(
    ui: &mut Ui,
    pa: &stats::PlanActual,
    range: StatsRange,
    now: i64,
    width: f32,
    entry: f32,
    p: &Palette,
) {
    let today = local_today(now);
    let is_empty = pa.recorded_days <= 1 && pa.planned_mins == 0 && pa.actual_secs == 0;
    let title_galley = ui.painter().layout_no_wrap(
        "Plan vs actual".to_owned(),
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    if is_empty {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
        ui.painter().galley(
            Pos2::new(rect.left(), rect.center().y - title_galley.size().y / 2.0),
            title_galley,
            p.ink_muted,
        );
        ui.add_space(8.0);
        empty_note(
            ui,
            "No plan recorded yet. Plan today in Plan and it will appear here.",
            p,
        );
        return;
    }

    let summary_galley = ui.painter().layout_job(plan_actual_summary_job(pa, p));
    let stack = width < 420.0 || title_galley.size().x + 12.0 + summary_galley.size().x > width;
    let summary_a11y = plan_actual_a11y_summary(pa);
    if stack {
        let (title_rect, title_resp) = ui.allocate_exact_size(
            Vec2::new(width, title_galley.size().y.max(16.0)),
            Sense::hover(),
        );
        ui.painter().galley(
            Pos2::new(
                title_rect.left(),
                title_rect.center().y - title_galley.size().y / 2.0,
            ),
            title_galley,
            p.ink_muted,
        );
        title_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, summary_a11y.clone()));
        ui.add_space(2.0);
        let (sum_rect, _) = ui.allocate_exact_size(
            Vec2::new(width, summary_galley.size().y.max(16.0)),
            Sense::hover(),
        );
        ui.painter().galley(
            Pos2::new(
                sum_rect.left(),
                sum_rect.center().y - summary_galley.size().y / 2.0,
            ),
            summary_galley,
            p.ink_muted,
        );
    } else {
        let height = title_galley.size().y.max(summary_galley.size().y).max(18.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let painter = ui.painter();
        painter.galley(
            Pos2::new(rect.left(), rect.center().y - title_galley.size().y / 2.0),
            title_galley,
            p.ink_muted,
        );
        painter.galley(
            Pos2::new(
                rect.right() - summary_galley.size().x,
                rect.center().y - summary_galley.size().y / 2.0,
            ),
            summary_galley,
            p.ink_muted,
        );
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, summary_a11y.clone()));
    }

    ui.add_space(8.0);
    match range {
        StatsRange::Today => {
            if let Some(day) = pa.days.last() {
                plan_actual_today_bar(ui, day, width, entry, p);
            }
        }
        StatsRange::SevenDays => {
            plan_actual_seven_days(ui, &pa.days, today, width, entry, p);
            ui.add_space(8.0);
            plan_actual_legend(ui, width, p);
        }
        StatsRange::ThirtyDays => {
            let refs: Vec<&stats::PlanActualDay> = pa.days.iter().collect();
            plan_actual_tick_strip(ui, &refs, today, width, entry, p);
            ui.add_space(8.0);
            plan_actual_legend(ui, width, p);
        }
        StatsRange::AllTime => {
            let recorded: Vec<&stats::PlanActualDay> = pa
                .days
                .iter()
                .filter(|day| day.planned.is_some() || day.actual_secs > 0)
                .collect();
            let truncated = recorded.len() > PLAN_ALL_TIME_STRIP_DAYS;
            let shown = plan_strip_slice(&recorded, PLAN_ALL_TIME_STRIP_DAYS);
            if !shown.is_empty() {
                plan_actual_tick_strip(ui, shown, today, width, entry, p);
                ui.add_space(8.0);
                plan_actual_legend(ui, width, p);
            }
            let mut meta = Vec::new();
            if truncated {
                meta.push("Last 30 recorded days".to_owned());
            }
            if let Some(first) = pa.first_recorded {
                meta.push(format!("Recording since {}", first.format("%b %-d, %Y")));
            }
            if !meta.is_empty() {
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(meta.join(" \u{b7} "))
                            .font(font(Weight::Medium, 12.0))
                            .color(p.ink_muted),
                    )
                    .wrap(),
                );
            }
        }
    }

    let notes = plan_actual_notes(pa, range, today);
    if !notes.is_empty() {
        ui.add_space(6.0);
        ui.add(
            Label::new(
                RichText::new(notes.join(" \u{b7} "))
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
    }
}

fn weekday_rhythm_block(
    ui: &mut Ui,
    rhythm: &stats::WeekdayRhythm,
    now: i64,
    width: f32,
    entry: f32,
    p: &Palette,
) {
    let (caption_rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let summary = active_days_label(rhythm.active_days, rhythm.total_secs);
    let painter = ui.painter();
    painter.text(
        Pos2::new(caption_rect.left(), caption_rect.center().y),
        Align2::LEFT_CENTER,
        "Weekday rhythm",
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    painter.text(
        Pos2::new(caption_rect.right(), caption_rect.center().y),
        Align2::RIGHT_CENTER,
        summary,
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    ui.add_space(8.0);
    if rhythm.total_secs == 0 {
        empty_note(ui, "No focus by weekday yet.", p);
        return;
    }

    let painter = ui.painter();
    let day_galley =
        painter.layout_no_wrap("Mon".to_owned(), font(Weight::Medium, 12.0), p.ink_muted);
    let duration_galley =
        painter.layout_no_wrap("0m".to_owned(), mono(Weight::Medium, 10.5), p.ink_muted);
    let day_height = day_galley.size().y;
    let duration_height = duration_galley.size().y;
    let row_height = WEEKDAY_PLOT_HEIGHT
        + WEEKDAY_BASELINE_GAP
        + day_height
        + WEEKDAY_LABEL_GAP
        + duration_height;
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, row_height), Sense::hover());
    let baseline_y = row_rect.top() + WEEKDAY_PLOT_HEIGHT;
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(row_rect.left(), baseline_y),
            Vec2::new(width, 1.0),
        ),
        0.0,
        p.line,
    );

    let slot = width / 7.0;
    let today_index = local_today(now).weekday().num_days_from_monday() as usize;
    let leading = weekday_leading_index(rhythm);
    let day_top = baseline_y + WEEKDAY_BASELINE_GAP;
    let duration_top = day_top + day_height + WEEKDAY_LABEL_GAP;
    for (index, day) in rhythm.days.iter().enumerate() {
        let slot_left = row_rect.left() + slot * index as f32;
        let center_x = slot_left + slot / 2.0;
        if day.secs > 0 {
            let bar_width = weekday_column_width(slot);
            let height = weekday_bar_height(day.secs, rhythm.max_secs, entry);
            let bar_rect = Rect::from_min_max(
                Pos2::new(center_x - bar_width / 2.0, baseline_y - height),
                Pos2::new(center_x + bar_width / 2.0, baseline_y),
            );
            let fill = if leading == Some(index) {
                p.accent
            } else {
                p.ink_muted
            };
            ui.painter().rect_filled(bar_rect, 0.0, fill);
        }
        let painter = ui.painter();
        painter.text(
            Pos2::new(center_x, day_top),
            Align2::CENTER_TOP,
            day.label,
            font(Weight::Medium, 12.0),
            if index == today_index {
                p.ink
            } else {
                p.ink_muted
            },
        );
        let duration_galley = painter.layout_no_wrap(
            timer::fmt_total(day.secs),
            mono(Weight::Medium, 10.5),
            p.ink_muted,
        );
        let duration_width = duration_galley.size().x;
        if weekday_duration_fits(duration_width, slot) {
            painter.galley(
                Pos2::new(center_x - duration_width / 2.0, duration_top),
                duration_galley,
                p.ink_muted,
            );
        }
        let slot_rect = Rect::from_min_size(
            Pos2::new(slot_left, row_rect.top()),
            Vec2::new(slot, row_height),
        );
        let response = ui.interact(
            slot_rect,
            ui.scope_id().with(("stats_weekday_column", index)),
            Sense::hover(),
        );
        let a11y = weekday_a11y_label(day);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, a11y.clone()));
        let _ = response.on_hover_text(&a11y);
    }
}

#[derive(Clone, Copy, Debug)]
struct HeatLayout {
    show_weekdays: bool,
    grid_left: f32,
    grid_width: f32,
    gap: f32,
    cell: f32,
}

fn heat_layout(width: f32) -> HeatLayout {
    let show_weekdays = width >= 360.0;
    let grid_left = if show_weekdays {
        HEAT_WEEKDAY_WIDTH
    } else {
        0.0
    };
    let grid_width = width - grid_left;
    let gap = if width >= 480.0 {
        HEAT_GAP_WIDE
    } else {
        HEAT_GAP_NARROW
    };
    let cell = (grid_width - gap * (HEATMAP_WEEKS - 1) as f32) / HEATMAP_WEEKS as f32;
    HeatLayout {
        show_weekdays,
        grid_left,
        grid_width,
        gap,
        cell,
    }
}

fn heat_fill(level: u8, p: &Palette) -> Color32 {
    match level {
        0 => p.line,
        1 => p.bg.lerp_to_gamma(p.accent, 0.28),
        2 => p.bg.lerp_to_gamma(p.accent, 0.50),
        3 => p.bg.lerp_to_gamma(p.accent, 0.74),
        _ => p.accent,
    }
}

fn active_days_phrase(active_days: usize) -> String {
    if active_days == 1 {
        "1 active day".to_owned()
    } else {
        format!("{active_days} active days")
    }
}

fn active_days_label(active_days: usize, total_secs: u64) -> String {
    format!(
        "{} · {}",
        timer::fmt_total(total_secs),
        active_days_phrase(active_days)
    )
}

fn heatmap_a11y_label(active_days: usize, total_secs: u64) -> String {
    format!(
        "Past year focus heatmap, {}, {} total",
        active_days_phrase(active_days),
        timer::fmt_total(total_secs)
    )
}

fn heat_cell_at(
    pos: Pos2,
    grid_left: f32,
    grid_top: f32,
    layout: &HeatLayout,
    heatmap: &Heatmap,
) -> Option<(String, u64)> {
    let pitch = layout.cell + layout.gap;
    if layout.cell <= 0.0 || pitch <= 0.0 {
        return None;
    }
    let col_pos = ((pos.x - grid_left) / pitch).floor();
    let row_pos = ((pos.y - grid_top) / pitch).floor();
    if !col_pos.is_finite()
        || !row_pos.is_finite()
        || col_pos < 0.0
        || row_pos < 0.0
        || col_pos >= heatmap.weeks.len() as f32
        || row_pos >= 7.0
    {
        return None;
    }
    let col = col_pos as usize;
    let row = row_pos as usize;
    let col_left = grid_left + col as f32 * pitch;
    let row_top = grid_top + row as f32 * pitch;
    if pos.x > col_left + layout.cell || pos.y > row_top + layout.cell {
        return None;
    }
    heatmap
        .weeks
        .get(col)
        .and_then(|week| week.get(row))
        .map(|cell| (cell.day.clone(), cell.secs))
}

fn next_month_label_x(
    column_x: f32,
    label_width: f32,
    grid_left: f32,
    grid_right: f32,
    previous_right: Option<f32>,
) -> Option<f32> {
    let min_x = previous_right.map_or(grid_left, |right| right + HEAT_MONTH_GAP);
    let desired = column_x.max(min_x).min(grid_right - label_width);
    (desired >= min_x && desired >= grid_left && desired + label_width <= grid_right + 0.01)
        .then_some(desired)
}

fn heatmap_block(ui: &mut Ui, heatmap: &Heatmap, width: f32, entry: f32, p: &Palette) {
    let entry = entry.clamp(0.0, 1.0);
    let layout = heat_layout(width);
    let pitch = layout.cell + layout.gap;
    let summary = active_days_label(heatmap.active_days, heatmap.total_secs);

    let (title_rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let painter = ui.painter();
    painter.text(
        Pos2::new(title_rect.left(), title_rect.center().y),
        Align2::LEFT_CENTER,
        "Past year",
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );
    painter.text(
        Pos2::new(title_rect.right(), title_rect.center().y),
        Align2::RIGHT_CENTER,
        summary,
        font(Weight::Medium, 12.5),
        p.ink_muted,
    );

    let (month_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, HEAT_MONTH_HEIGHT), Sense::hover());
    ui.add_space(4.0);
    let grid_height = layout.cell * 7.0 + layout.gap * 6.0;
    let (grid_row_rect, _) = ui.allocate_exact_size(Vec2::new(width, grid_height), Sense::hover());
    let grid_left = grid_row_rect.left() + layout.grid_left;
    let grid_top = grid_row_rect.top();
    let grid_right = grid_left + layout.grid_width;
    let grid_rect = Rect::from_min_size(
        Pos2::new(grid_left, grid_top),
        Vec2::new(layout.grid_width, grid_height),
    );

    let painter = ui.painter();
    let mut previous_right: Option<f32> = None;
    for &(column, abbrev) in &heatmap.month_labels {
        let galley =
            painter.layout_no_wrap(abbrev.to_owned(), font(Weight::Medium, 10.0), p.ink_muted);
        let label_width = galley.size().x;
        let column_x = grid_left + column as f32 * pitch;
        if let Some(x) =
            next_month_label_x(column_x, label_width, grid_left, grid_right, previous_right)
        {
            let y = month_rect.bottom() - galley.size().y;
            painter.galley(Pos2::new(x, y), galley, p.ink_muted);
            previous_right = Some(x + label_width);
        }
    }
    if layout.show_weekdays {
        for (row, label) in [(0usize, "Mon"), (2, "Wed"), (4, "Fri")] {
            let y = grid_top + row as f32 * pitch + layout.cell / 2.0;
            painter.text(
                Pos2::new(grid_left - 6.0, y),
                Align2::RIGHT_CENTER,
                label,
                font(Weight::Medium, 9.5),
                p.ink_muted,
            );
        }
    }
    for (column, week) in heatmap.weeks.iter().enumerate() {
        for (row, cell) in week.iter().enumerate() {
            let cell_rect = Rect::from_min_size(
                Pos2::new(
                    grid_left + column as f32 * pitch,
                    grid_top + row as f32 * pitch,
                ),
                Vec2::splat(layout.cell),
            );
            let fill = if entry >= 1.0 {
                heat_fill(cell.level, p)
            } else {
                widgets::mix(p.line, heat_fill(cell.level, p), entry)
            };
            painter.rect_filled(cell_rect, CornerRadius::same(2), fill);
        }
    }

    let response = ui.interact(
        grid_rect,
        ui.scope_id().with("stats_heat_grid"),
        Sense::hover(),
    );
    response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Label,
            true,
            heatmap_a11y_label(heatmap.active_days, heatmap.total_secs),
        )
    });
    let hovered = response
        .hover_pos()
        .and_then(|pos| heat_cell_at(pos, grid_left, grid_top, &layout, heatmap));

    ui.add_space(8.0);
    let (caption_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, HEAT_CAPTION_HEIGHT), Sense::hover());
    let painter = ui.painter();
    let y = caption_rect.center().y;
    let legend_font = font(Weight::Medium, 11.0);
    let less_width = painter
        .layout_no_wrap("Less".to_owned(), legend_font.clone(), p.ink_muted)
        .size()
        .x;
    let mut x = caption_rect.left();
    painter.text(
        Pos2::new(x, y),
        Align2::LEFT_CENTER,
        "Less",
        legend_font.clone(),
        p.ink_muted,
    );
    x += less_width + 4.0;
    for level in 0..=4u8 {
        let swatch = Rect::from_min_size(Pos2::new(x, y - 4.0), Vec2::splat(8.0));
        painter.rect_filled(swatch, CornerRadius::same(2), heat_fill(level, p));
        x += 8.0;
        if level < 4 {
            x += 2.0;
        }
    }
    x += 4.0;
    painter.text(
        Pos2::new(x, y),
        Align2::LEFT_CENTER,
        "More",
        legend_font,
        p.ink_muted,
    );
    if let Some((day, secs)) = hovered {
        painter.text(
            Pos2::new(caption_rect.right(), y),
            Align2::RIGHT_CENTER,
            format!("{} · {}", day, timer::fmt_total(secs)),
            mono(Weight::Medium, 11.0),
            p.ink,
        );
    }
}

fn accuracy_block(ui: &mut Ui, accuracy: &stats::EstimateAccuracy, width: f32, p: &Palette) {
    ui.add(Label::new(
        RichText::new("Estimate accuracy")
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    if accuracy.done_count == 0 {
        ui.add(
            Label::new(
                RichText::new("Finish a task with an estimate to see how close you land.")
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
        return;
    }
    let verdict = if accuracy.ratio > 1.1 {
        "estimates run optimistic"
    } else if accuracy.ratio < 0.9 {
        "estimates run pessimistic"
    } else {
        "estimates land close"
    };
    let mut summary = format!(
        "{} done · logged {:.2}\u{00d7} the estimate · median {:.2}\u{00d7} · {}",
        accuracy.done_count, accuracy.ratio, accuracy.median_ratio, verdict
    );
    if accuracy.open_over > 0 {
        summary.push_str(&format!(" · {} open over estimate", accuracy.open_over));
    }
    ui.add(
        Label::new(
            RichText::new(summary)
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(6.0);
    for row in accuracy.rows.iter().take(5) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
        let painter = ui.painter();
        let title: String = if row.title.chars().count() > 28 {
            row.title.chars().take(27).collect::<String>() + "\u{2026}"
        } else {
            row.title.clone()
        };
        painter.text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            &title,
            font(Weight::Medium, 15.0),
            p.ink,
        );
        painter.text(
            Pos2::new(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            format!(
                "{} / est {} · {:.2}\u{00d7}",
                timer::fmt_total(row.logged_secs),
                timer::fmt_total(row.estimate_secs),
                row.ratio
            ),
            mono(Weight::Medium, 12.5),
            p.ink_muted,
        );
        painter.line_segment(
            [Pos2::new(rect.left(), rect.bottom()), rect.right_bottom()],
            Stroke::new(1.0, p.line),
        );
    }
}

fn tag_block(ui: &mut Ui, summary: &StatsSummary, width: f32, p: &Palette) {
    ui.add(Label::new(
        RichText::new("Tags")
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    for row in &summary.rows {
        let label = bucket_label(&row.bucket);
        let label_color = match &row.bucket {
            TagBucket::Tag(_) => p.ink,
            TagBucket::Untagged => p.ink_muted,
        };
        let duration = timer::fmt_total(row.secs);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
        let painter = ui.painter();
        painter.text(
            Pos2::new(rect.left(), rect.center().y),
            Align2::LEFT_CENTER,
            &label,
            font(Weight::Medium, 15.0),
            label_color,
        );
        painter.text(
            Pos2::new(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            &duration,
            mono(Weight::Medium, 12.5),
            p.ink_muted,
        );
        painter.line_segment(
            [
                Pos2::new(rect.left(), rect.bottom() - 0.5),
                Pos2::new(rect.right(), rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, p.line),
        );
        response
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{label} {duration}")));
    }

    let lines = notes(summary);
    if !summary.rows.is_empty() && !lines.is_empty() {
        ui.add_space(8.0);
    }
    let empty_tags = summary.rows.is_empty();
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            ui.add_space(8.0);
        }
        if index == 0 && empty_tags {
            empty_note(ui, line, p);
        } else {
            ui.add(
                Label::new(
                    RichText::new(*line)
                        .font(font(Weight::Medium, 12.5))
                        .color(p.ink_muted),
                )
                .wrap(),
            );
        }
    }
}

fn empty_note(ui: &mut Ui, text: &str, p: &Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        widgets::hatch_tile(ui, 12.0, p);
        ui.add(
            Label::new(
                RichText::new(text)
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
    });
}

fn month_abbrev(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS[(month.clamp(1, 12) - 1) as usize]
}

pub(crate) fn session_date_label(day: &str, today: NaiveDate) -> String {
    let Ok(date) = NaiveDate::parse_from_str(day, "%Y-%m-%d") else {
        return day.to_owned();
    };
    let base = format!("{} {}", month_abbrev(date.month()), date.day());
    if date.year() == today.year() {
        base
    } else {
        format!("{base} {}", date.year())
    }
}

pub(crate) fn session_meta_label(
    session: &FocusSession,
    range: StatsRange,
    today: NaiveDate,
) -> String {
    let mut parts = Vec::new();
    if !session.tags.is_empty() {
        let tags: Vec<String> = session.tags.iter().map(|tag| format!("#{tag}")).collect();
        parts.push(tags.join(" "));
    }
    parts.push(crate::ui::console::mode_label(session.mode).to_owned());
    if range != StatsRange::Today {
        parts.push(session_date_label(&session.day, today));
    }
    parts.join(" \u{b7} ")
}

pub(crate) fn session_log_note(total: usize) -> Option<String> {
    (total > SESSION_LOG_CAP)
        .then(|| format!("Showing the latest {SESSION_LOG_CAP} of {total} sessions in this range."))
}

pub(crate) fn session_row_label(title: &str, secs: u64, meta: &str) -> String {
    format!("{title}, {}, {meta}", timer::fmt_total(secs))
}

fn focus_log_block(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let sessions = app.visible_session_log(now);
    if sessions.is_empty() {
        return;
    }
    let total = app.session_log_total(now);
    ui.add(Label::new(
        RichText::new("Focus log")
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    for session in &sessions {
        session_row(ui, app, session, now, width, p);
    }
    if let Some(note) = session_log_note(total) {
        ui.add_space(8.0);
        ui.add(
            Label::new(
                RichText::new(note)
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
    }
}

fn log_delete_rect(row_rect: Rect) -> Rect {
    Rect::from_min_size(
        Pos2::new(
            row_rect.right() - LOG_DELETE_WIDTH,
            row_rect.center().y - 22.0,
        ),
        Vec2::new(LOG_DELETE_WIDTH, 44.0),
    )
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

fn session_row(
    ui: &mut Ui,
    app: &mut App,
    session: &FocusSession,
    now: i64,
    width: f32,
    p: &Palette,
) {
    let selected = app.stats_log_selected == Some(session.id);
    let focused = app.focus == Focus::StatsLog && selected;
    let editing_this = app
        .session_edit
        .as_ref()
        .is_some_and(|edit| edit.session_id == session.id);
    let title = app.session_task_label(session.task_id);
    let today = crate::schedule::local_date(now);
    let meta = session_meta_label(session, app.stats_range, today);
    let duration = timer::fmt_total(session.secs);
    let a11y = session_row_label(&title, session.secs, &meta);

    let (row_rect, row_resp) =
        ui.allocate_exact_size(Vec2::new(width, LOG_ROW_HEIGHT), Sense::click());
    let row_hovered = ui.rect_contains_pointer(row_rect);
    let reduced = motion::reduced(ui.ctx());
    let hover_t = motion::ease(
        ui.ctx(),
        row_resp.id.with("hover"),
        row_hovered && !editing_this,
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
    if focused && !editing_this {
        app.reveal_focus(ui, row_rect);
    }
    painter.line_segment(
        [
            Pos2::new(row_rect.left(), row_rect.bottom() - 0.5),
            Pos2::new(row_rect.right(), row_rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, p.line),
    );

    let del_rect = log_delete_rect(row_rect);
    let time_right = del_rect.left() - 6.0;
    let time_galley =
        ui.painter()
            .layout_no_wrap(duration, mono(Weight::Medium, 12.5), p.ink_muted);
    let time_left = time_right - time_galley.size().x;
    let time_pos = Pos2::new(time_left, row_rect.center().y - time_galley.size().y / 2.0);
    ui.painter().galley(time_pos, time_galley, p.ink_muted);

    let title_x = row_rect.left() + 8.0;
    let title_max_w = (time_left - 8.0 - title_x).max(20.0);
    let title_rect = Rect::from_min_max(
        Pos2::new(title_x, row_rect.top() + 2.0),
        Pos2::new(
            (time_left - 4.0).max(title_x + 20.0),
            row_rect.bottom() - 2.0,
        ),
    );
    let pointer = row_resp.interact_pointer_pos();
    let on_delete = pointer.is_some_and(|pos| del_rect.contains(pos));
    if !editing_this {
        if row_resp.double_clicked() && pointer.is_some_and(|pos| title_rect.contains(pos)) {
            app.commit_session_edit(now);
            app.stats_log_selected = Some(session.id);
            app.focus = Focus::StatsLog;
            app.start_session_edit(session.id);
        } else if row_resp.clicked() && !on_delete {
            app.commit_session_edit(now);
            app.stats_log_selected = Some(session.id);
            app.focus = Focus::StatsLog;
        }
    }
    row_resp.widget_info(|| WidgetInfo::selected(Role::Button, true, focused, a11y.clone()));

    let still_editing = app
        .session_edit
        .as_ref()
        .is_some_and(|edit| edit.session_id == session.id);
    if still_editing {
        let edit_rect = Rect::from_min_size(
            Pos2::new(title_x, row_rect.center().y - 22.0),
            Vec2::new(title_max_w.min(280.0), 44.0),
        );
        inline_session_edit(ui, app, now, edit_rect, p);
    } else {
        let title_galley = truncated(ui, &title, font(Weight::Medium, 15.0), p.ink, title_max_w);
        let meta_galley = truncated(
            ui,
            &meta,
            font(Weight::Medium, 12.5),
            p.ink_muted,
            title_max_w,
        );
        let total_h = title_galley.size().y + LOG_LINE_GAP + meta_galley.size().y;
        let title_top = row_rect.center().y - total_h / 2.0;
        let meta_top = title_top + title_galley.size().y + LOG_LINE_GAP;
        ui.painter()
            .galley(Pos2::new(title_x, title_top), title_galley, p.ink);
        ui.painter()
            .galley(Pos2::new(title_x, meta_top), meta_galley, p.ink_muted);
    }

    let delete_target = row_hovered || selected;
    let delete_t = motion::ease(
        ui.ctx(),
        ui.scope_id().with(("session_log_delete_show", session.id)),
        delete_target,
        motion::FAST,
        reduced,
    );
    if delete_t > 0.0 {
        let resp = delete_target.then(|| {
            ui.interact(
                del_rect,
                ui.scope_id().with(("session_log_delete", session.id)),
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
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    format!("Delete session {}", timer::fmt_total(session.secs)),
                )
            });
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                app.commit_session_edit(now);
                app.delete_session(session.id, now);
                app.focus = Focus::StatsLog;
            }
        }
    }
}

fn inline_session_edit(ui: &mut Ui, app: &mut App, now: i64, rect: Rect, p: &Palette) {
    let pending = app
        .session_edit
        .as_ref()
        .is_some_and(|edit| edit.focus_pending);
    let session_id = match app.session_edit.as_ref() {
        Some(edit) => edit.session_id,
        None => return,
    };
    let edit_id = Id::unique(("ammolite_session_log_edit", session_id));
    let response = {
        let Some(edit) = app.session_edit.as_mut() else {
            return;
        };
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        TextEdit::singleline(&mut edit.text)
            .id(edit_id)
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
            .show(&mut child)
            .response
    };
    if pending {
        response.request_focus();
        if let Some(edit) = app.session_edit.as_mut() {
            edit.focus_pending = false;
        }
        app.reveal_focus(ui, rect);
    }
    if response.lost_focus() && app.session_edit.is_some() {
        app.commit_session_edit(now);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        active_days_label, best_day_value, bucket_label, comparison_label, comparison_value,
        empty_week_note, goal_a11y_label, goal_cell_fill, goal_cell_rect, heat_cell_at, heat_fill,
        heat_layout, heatmap_a11y_label, highlights_use_grid, local_today, mix_a11y_label,
        mix_layout, mix_percent, mix_tick_style, mix_tooltip, next_month_label_x, notes,
        plan_actual_column_width, plan_actual_duration_fits, plan_actual_notes, plan_bar_height,
        plan_bar_width, plan_column_width, plan_day_a11y, plan_strip_slice, range_reveal_at,
        session_axis_center_fits, session_count_label, session_row_a11y, session_span_x,
        streak_value, top_task_fraction, tower_color, tower_day_a11y_label, tower_day_tooltip,
        tower_label_fits, tower_plot_height, tower_width_for, truncate_legend_label,
        weekday_a11y_label, weekday_bar_height, weekday_column_width, weekday_duration_fits,
        weekday_leading_index, MixLayout,
    };
    use crate::app::App;
    use crate::model::{FocusSession, StateFile, Store, Theme};
    use crate::motion;
    use crate::stats::{
        self, past_year_heatmap, StatsRange, StatsSummary, TagBucket, TagRow, TowerDay,
        TowerSegment, WeeklyTowers,
    };
    use crate::theme::{contrast, palette};
    use crate::timer::Mode;
    use chrono::NaiveDate;
    use egui::{Pos2, Rect, Vec2};

    fn summary(rows: Vec<TagRow>, overlap: bool, legacy: bool) -> StatsSummary {
        StatsSummary {
            general_secs: 0,
            session_count: 0,
            session_secs: 0,
            legacy_secs: if legacy { 1 } else { 0 },
            rows,
            overlap,
            legacy,
        }
    }

    fn row(bucket: TagBucket, secs: u64) -> TagRow {
        TagRow { bucket, secs }
    }

    #[test]
    fn session_count_label_pluralizes() {
        assert_eq!(session_count_label(0), "0 sessions");
        assert_eq!(session_count_label(1), "1 session");
        assert_eq!(session_count_label(3), "3 sessions");
    }

    #[test]
    fn bucket_label_distinguishes_untagged_tag_from_untagged_bucket() {
        assert_eq!(
            bucket_label(&TagBucket::Tag("untagged".to_owned())),
            "#untagged"
        );
        assert_eq!(bucket_label(&TagBucket::Untagged), "Untagged");
    }

    #[test]
    fn notes_lists_empty_overlap_and_legacy_reasons_in_order() {
        let empty = summary(Vec::new(), false, false);
        assert_eq!(notes(&empty), vec!["No tag rows in this range yet."]);

        let overlap_and_legacy = summary(Vec::new(), true, true);
        assert_eq!(
            notes(&overlap_and_legacy),
            vec![
                "No tag rows in this range yet.",
                "Sessions with more than one tag count under each tag, so the rows can add up to more than the total.",
                "Older focus time stays in the total and has no tag rows.",
            ]
        );

        let rows_and_flags = summary(vec![row(TagBucket::Tag("work".to_owned()), 60)], true, true);
        assert_eq!(
            notes(&rows_and_flags),
            vec![
                "Sessions with more than one tag count under each tag, so the rows can add up to more than the total.",
                "Older focus time stays in the total and has no tag rows.",
            ]
        );
    }

    fn segment(label: &str, secs: u64, older: bool) -> TowerSegment {
        TowerSegment {
            label: label.to_owned(),
            secs,
            older,
        }
    }

    fn tower_day(day: &str, total_secs: u64) -> TowerDay {
        TowerDay {
            day: day.to_owned(),
            total_secs,
            segments: Vec::new(),
        }
    }

    #[test]
    fn tower_color_cycle_pairs_meet_aa_and_fills_stay_distinct() {
        for theme in Theme::ALL {
            let p = palette(theme);
            let colors: Vec<_> = (0..6).map(|index| tower_color(index, &p)).collect();
            for (index, &(fill, text)) in colors.iter().enumerate() {
                let ratio = contrast(text, fill);
                assert!(ratio >= 4.5, "{theme:?} tower color {index}: {ratio:.2}");
            }
            for i in 0..colors.len() {
                for j in (i + 1)..colors.len() {
                    assert_ne!(colors[i].0, colors[j].0, "{theme:?} fills {i}/{j}");
                }
            }
            assert_eq!(tower_color(6, &p), tower_color(0, &p));
        }
    }

    #[test]
    fn tower_width_clamps_to_slot_fraction() {
        let approx =
            |actual: f32, expected: f32| assert!((actual - expected).abs() < 1e-3, "{actual}");
        approx(tower_width_for(320.0 / 7.0), 28.342);
        approx(tower_width_for(390.0 / 7.0), 34.543);
        approx(tower_width_for(80.0), 46.0);
        approx(tower_width_for(10.0), 28.0);
    }

    #[test]
    fn tower_label_fits_requires_height_and_own_tower_width() {
        let tower_width = 34.0;
        let slot_width = 55.0;
        assert!(tower_label_fits(tower_width - 4.0, tower_width, 13.0));
        assert!(!tower_label_fits(tower_width - 4.0, tower_width, 12.9));
        assert!(!tower_label_fits(tower_width - 3.9, tower_width, 20.0));
        assert!(!tower_label_fits(slot_width - 4.0, tower_width, 20.0));
    }

    #[test]
    fn truncate_legend_label_keeps_24_chars_then_ellipsis() {
        let exact = "a".repeat(24);
        assert_eq!(truncate_legend_label(&exact), exact);
        let long = "b".repeat(25);
        assert_eq!(truncate_legend_label(&long), format!("{}…", "b".repeat(24)));
        let unicode = "é".repeat(25);
        assert_eq!(
            truncate_legend_label(&unicode),
            format!("{}…", "é".repeat(24))
        );
        assert_eq!(truncate_legend_label(&unicode).chars().count(), 25);
    }

    #[test]
    fn tower_tooltip_and_a11y_join_day_and_segments() {
        let day = TowerDay {
            day: "2026-01-03".into(),
            total_secs: 3900,
            segments: vec![
                segment("Review PR", 1800, false),
                segment("Write spec", 900, false),
                segment("Older focus", 1200, true),
            ],
        };
        assert_eq!(
            tower_day_tooltip(&day),
            "2026-01-03 · 1h 05m\nReview PR 30m\nWrite spec 15m\nOlder focus 20m"
        );
        assert_eq!(
            tower_day_a11y_label(&day),
            "2026-01-03 · 1h 05m · Review PR 30m · Write spec 15m · Older focus 20m"
        );
        let zero = tower_day("2026-01-02", 0);
        assert_eq!(tower_day_tooltip(&zero), "2026-01-02 · 0m");
        assert_eq!(tower_day_a11y_label(&zero), "2026-01-02 · 0m");
    }

    #[test]
    fn empty_week_note_only_when_all_days_zero() {
        let empty = WeeklyTowers {
            days: (0..7)
                .map(|index| tower_day(&format!("2026-01-0{}", index + 1), 0))
                .collect(),
            totals: Vec::new(),
        };
        assert_eq!(
            empty_week_note(&empty),
            Some("No focus time in the last 7 days.")
        );
        let mut some = empty.clone();
        some.days[0].total_secs = 1;
        assert_eq!(empty_week_note(&some), None);
    }

    #[test]
    fn tower_plot_height_scales_rounds_and_floors_at_3() {
        assert_eq!(tower_plot_height(0, 100), 0.0);
        assert_eq!(tower_plot_height(100, 100), 132.0);
        assert_eq!(tower_plot_height(50, 100), 66.0);
        assert_eq!(tower_plot_height(1, 1000), 3.0);
        assert_eq!(tower_plot_height(1, 7), 19.0);
        assert_eq!(tower_plot_height(10, 0), 0.0);
    }

    fn local_ts(y: i32, m: u32, d: u32) -> i64 {
        use chrono::{Local, TimeZone};
        Local
            .with_ymd_and_hms(y, m, d, 12, 0, 0)
            .earliest()
            .expect("valid local time")
            .timestamp()
    }

    #[test]
    fn heat_layout_fits_53_weeks_at_320_390_560() {
        let w320 = heat_layout(320.0);
        assert!(!w320.show_weekdays);
        assert_eq!(w320.grid_left, 0.0);
        assert_eq!(w320.grid_width, 320.0);
        assert_eq!(w320.gap, 1.0);
        assert!((w320.cell - 5.0566).abs() < 1e-3, "{}", w320.cell);

        let w390 = heat_layout(390.0);
        assert!(w390.show_weekdays);
        assert_eq!(w390.grid_left, 30.0);
        assert_eq!(w390.grid_width, 360.0);
        assert_eq!(w390.gap, 1.0);
        assert!((w390.cell - 5.8113).abs() < 1e-3, "{}", w390.cell);

        let w560 = heat_layout(560.0);
        assert!(w560.show_weekdays);
        assert_eq!(w560.grid_left, 30.0);
        assert_eq!(w560.grid_width, 530.0);
        assert_eq!(w560.gap, 2.0);
        assert!((w560.cell - 8.0377).abs() < 1e-3, "{}", w560.cell);

        assert!(!heat_layout(359.9).show_weekdays);
        assert!(heat_layout(360.0).show_weekdays);
        for layout in [w320, w390, w560] {
            let width = 53.0 * layout.cell + 52.0 * layout.gap;
            assert!((width - layout.grid_width).abs() < 0.01, "{width}");
        }
    }

    #[test]
    fn heat_fill_levels_are_distinct_in_both_themes() {
        for theme in Theme::ALL {
            let p = palette(theme);
            let fills: Vec<_> = (0..=4).map(|level| heat_fill(level, &p)).collect();
            for i in 0..fills.len() {
                for j in (i + 1)..fills.len() {
                    assert_ne!(fills[i], fills[j], "{theme:?} levels {i}/{j}");
                }
            }
            assert_eq!(fills[0], p.line);
            assert_eq!(fills[4], p.accent);
            assert_eq!(heat_fill(9, &p), p.accent);
        }
    }

    #[test]
    fn active_days_label_pluralizes_days_and_formats_total() {
        assert_eq!(active_days_label(0, 0), "0m · 0 active days");
        assert_eq!(active_days_label(1, 60), "1m · 1 active day");
        assert_eq!(active_days_label(12, 5760), "1h 36m · 12 active days");
    }

    #[test]
    fn heatmap_a11y_label_pluralizes_days() {
        assert_eq!(
            heatmap_a11y_label(1, 60),
            "Past year focus heatmap, 1 active day, 1m total"
        );
        assert_eq!(
            heatmap_a11y_label(12, 5760),
            "Past year focus heatmap, 12 active days, 1h 36m total"
        );
        assert_eq!(
            heatmap_a11y_label(0, 0),
            "Past year focus heatmap, 0 active days, 0m total"
        );
    }

    #[test]
    fn month_labels_shift_to_avoid_overlap_and_stay_inside_grid() {
        let grid_left = 50.0;
        let grid_right = 440.0;
        let dec = next_month_label_x(50.0, 20.0, grid_left, grid_right, None);
        assert_eq!(dec, Some(50.0));
        let previous_right = dec.map(|x| x + 20.0);
        let jan = next_month_label_x(63.62, 12.0, grid_left, grid_right, previous_right);
        assert_eq!(jan, Some(73.0));
        let feb = next_month_label_x(90.87, 16.0, grid_left, grid_right, jan.map(|x| x + 12.0));
        assert_eq!(feb, Some(90.87));
        let last = next_month_label_x(430.0, 25.0, grid_left, grid_right, None);
        assert_eq!(last, Some(415.0));
        assert_eq!(
            next_month_label_x(430.0, 25.0, grid_left, grid_right, Some(420.0)),
            None
        );
        assert_eq!(
            next_month_label_x(50.0, 500.0, grid_left, grid_right, None),
            None
        );
    }

    #[test]
    fn focus_log_note_appears_only_past_the_cap() {
        assert_eq!(super::session_log_note(0), None);
        assert_eq!(super::session_log_note(20), None);
        assert_eq!(
            super::session_log_note(21).as_deref(),
            Some("Showing the latest 20 of 21 sessions in this range.")
        );
    }

    #[test]
    fn focus_log_meta_joins_tags_mode_and_range_appropriate_date() {
        use crate::model::FocusSession;
        use crate::stats::StatsRange;
        use crate::timer::Mode;
        use chrono::NaiveDate;
        let session = FocusSession {
            id: 1,
            day: "2026-12-20".to_owned(),
            secs: 1500,
            task_id: Some(1),
            tags: vec!["work".to_owned(), "deep".to_owned()],
            mode: Mode::Flowtime,
            counted_pomodoro: false,
            repeat_closed: false,
        };
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        assert_eq!(
            super::session_meta_label(&session, StatsRange::Today, today),
            "#work #deep · Flowtime"
        );
        assert_eq!(
            super::session_meta_label(&session, StatsRange::SevenDays, today),
            "#work #deep · Flowtime · Dec 20"
        );
        assert_eq!(
            super::session_meta_label(&session, StatsRange::AllTime, today),
            "#work #deep · Flowtime · Dec 20"
        );
        let untagged = FocusSession {
            id: 2,
            day: "2025-01-05".to_owned(),
            secs: 60,
            task_id: None,
            tags: Vec::new(),
            mode: Mode::Countdown,
            counted_pomodoro: false,
            repeat_closed: false,
        };
        assert_eq!(
            super::session_meta_label(&untagged, StatsRange::AllTime, today),
            "Countdown · Jan 5 2025"
        );
        assert_eq!(super::session_date_label("2025-01-05", today), "Jan 5 2025");
        assert_eq!(super::session_date_label("2026-12-20", today), "Dec 20");
        assert_eq!(
            super::session_row_label("Live", 1500, "#work · Pomodoro"),
            "Live, 25m, #work · Pomodoro"
        );
    }

    #[test]
    fn heat_cell_at_resolves_present_cells_only() {
        let heatmap = past_year_heatmap(&StateFile::default(), local_ts(2026, 1, 3));
        let layout = heat_layout(560.0);
        let grid_left = 30.0;
        let grid_top = 0.0;
        let pitch = layout.cell + layout.gap;
        let center = |col: usize, row: usize| {
            Pos2::new(
                grid_left + col as f32 * pitch + layout.cell / 2.0,
                grid_top + row as f32 * pitch + layout.cell / 2.0,
            )
        };
        assert_eq!(
            heat_cell_at(center(0, 0), grid_left, grid_top, &layout, &heatmap),
            Some(("2024-12-30".to_owned(), 0))
        );
        assert_eq!(
            heat_cell_at(center(52, 5), grid_left, grid_top, &layout, &heatmap),
            Some(("2026-01-03".to_owned(), 0))
        );
        assert_eq!(
            heat_cell_at(center(52, 6), grid_left, grid_top, &layout, &heatmap),
            None
        );
        let gap = Pos2::new(
            grid_left + layout.cell + layout.gap / 2.0,
            grid_top + layout.cell / 2.0,
        );
        assert_eq!(
            heat_cell_at(gap, grid_left, grid_top, &layout, &heatmap),
            None
        );
        assert_eq!(
            heat_cell_at(
                Pos2::new(-1.0, 10.0),
                grid_left,
                grid_top,
                &layout,
                &heatmap
            ),
            None
        );
        assert_eq!(
            heat_cell_at(
                Pos2::new(grid_left + layout.grid_width + 5.0, 10.0),
                grid_left,
                grid_top,
                &layout,
                &heatmap
            ),
            None
        );
    }

    #[test]
    fn comparison_label_and_value_format_previous_period() {
        assert_eq!(comparison_label(StatsRange::Today), Some("vs yesterday"));
        assert_eq!(
            comparison_label(StatsRange::SevenDays),
            Some("vs previous 7 days")
        );
        assert_eq!(
            comparison_label(StatsRange::ThirtyDays),
            Some("vs previous 30 days")
        );
        assert_eq!(comparison_label(StatsRange::AllTime), None);
        assert_eq!(comparison_value(120, 100), ("+20%".to_owned(), false));
        assert_eq!(comparison_value(80, 100), ("-20%".to_owned(), false));
        assert_eq!(comparison_value(100, 100), ("0%".to_owned(), false));
        assert_eq!(comparison_value(1, 3), ("-67%".to_owned(), false));
        assert_eq!(
            comparison_value(60, 0),
            ("No previous focus".to_owned(), true)
        );
        assert_eq!(comparison_value(0, 0), ("None yet".to_owned(), true));
    }

    #[test]
    fn streak_and_best_day_values_format_plurals_and_missing() {
        assert_eq!(streak_value(0, 0), ("None yet".to_owned(), true));
        assert_eq!(
            streak_value(1, 1),
            ("1 day \u{b7} best 1 day".to_owned(), false)
        );
        assert_eq!(
            streak_value(3, 9),
            ("3 days \u{b7} best 9 days".to_owned(), false)
        );
        assert_eq!(
            streak_value(0, 5),
            ("0 days \u{b7} best 5 days".to_owned(), false)
        );
        let today = NaiveDate::from_ymd_opt(2026, 1, 3).expect("valid date");
        assert_eq!(best_day_value(None, today), ("None yet".to_owned(), true));
        let best = stats::DayBar {
            day: "2026-01-02".into(),
            secs: 400,
        };
        assert_eq!(
            best_day_value(Some(&best), today),
            ("Jan 2 \u{b7} 6m".to_owned(), false)
        );
        let older = stats::DayBar {
            day: "2025-12-31".into(),
            secs: 30,
        };
        assert_eq!(
            best_day_value(Some(&older), today),
            ("Dec 31 2025 \u{b7} <1m".to_owned(), false)
        );
    }

    #[test]
    fn range_reveal_skips_first_entry_and_animates_changes() {
        let ctx = egui::Context::default();
        assert_eq!(range_reveal_at(&ctx, StatsRange::Today, 1.0, false), 1.0);
        assert_eq!(
            range_reveal_at(&ctx, StatsRange::SevenDays, 2.0, false),
            0.0
        );
        let mid = range_reveal_at(
            &ctx,
            StatsRange::SevenDays,
            2.0 + motion::FADE as f64 / 2.0,
            false,
        );
        assert!(mid > 0.0 && mid < 1.0, "mid {mid}");
        assert_eq!(
            range_reveal_at(
                &ctx,
                StatsRange::SevenDays,
                2.0 + motion::FADE as f64,
                false
            ),
            1.0
        );
        assert_eq!(
            range_reveal_at(&ctx, StatsRange::ThirtyDays, 5.0, true),
            1.0
        );
    }

    #[test]
    fn top_task_fraction_scales_against_first_row() {
        assert_eq!(top_task_fraction(50, 200), 0.25);
        assert_eq!(top_task_fraction(200, 200), 1.0);
        assert_eq!(top_task_fraction(0, 200), 0.0);
        assert_eq!(top_task_fraction(10, 0), 0.0);
    }

    fn focus_session(id: u64, day: &str, secs: u64, mode: Mode) -> FocusSession {
        FocusSession {
            id,
            day: day.to_owned(),
            secs,
            task_id: None,
            tags: Vec::new(),
            mode,
            counted_pomodoro: false,
            repeat_closed: false,
        }
    }

    fn text_app(name: &str, now: i64) -> (App, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "ammolite-test-ui-stats-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        (App::new(Store::from_dir(root.clone()), now), root)
    }

    fn render_stats_texts(app: &mut App, now: i64, width: f32) -> Vec<String> {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        motion::set_reduced(&ctx, true);
        let p = palette(app.state.settings.theme);
        let mut texts = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                egui::Area::new(egui::Id::unique("stats-content-test")).show(ctx, |ui| {
                    ui.set_width(width);
                    super::content(ui, app, now, width, &p, 1.0);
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
        texts
    }

    fn render_weekday_texts(rhythm: &stats::WeekdayRhythm, now: i64, width: f32) -> Vec<String> {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        motion::set_reduced(&ctx, true);
        let p = palette(Theme::Light);
        let mut texts = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                egui::Area::new(egui::Id::unique("weekday-rhythm-test")).show(ctx, |ui| {
                    ui.set_width(width);
                    super::weekday_rhythm_block(ui, rhythm, now, width, 1.0, &p);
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
        texts
    }

    #[test]
    fn weekday_duration_labels_fit_their_own_galley_at_narrow_widths() {
        let now = local_ts(2026, 1, 5);
        let mut state = StateFile::default();
        state.day_log.insert("2026-01-05".into(), 3_600_000);
        state.day_log.insert("2026-01-06".into(), 60);
        let rhythm = stats::weekday_rhythm(&state);
        for width in [320.0, 390.0] {
            let texts = render_weekday_texts(&rhythm, now, width);
            assert!(
                !texts.iter().any(|text| text == "1000h 00m"),
                "{width}: {texts:?}"
            );
            assert!(texts.iter().any(|text| text == "1m"), "{width}: {texts:?}");
        }
        let a11y = weekday_a11y_label(&rhythm.days[0]);
        assert!(a11y.contains("1000h 00m"), "{a11y}");
    }

    #[test]
    fn focus_mix_helpers_format_percent_labels_and_layout() {
        let mix = stats::ModeMix {
            slices: vec![
                stats::ModeMixSlice {
                    kind: stats::ModeMixKind::Pomodoro,
                    secs: 1800,
                },
                stats::ModeMixSlice {
                    kind: stats::ModeMixKind::Flowtime,
                    secs: 600,
                },
                stats::ModeMixSlice {
                    kind: stats::ModeMixKind::OlderFocus,
                    secs: 1200,
                },
            ],
            total_secs: 3600,
        };
        assert_eq!(mix_percent(1800, 3600), 50);
        assert_eq!(mix_percent(1, 3), 33);
        assert_eq!(mix_percent(2, 3), 67);
        assert_eq!(mix_percent(5, 0), 0);
        assert_eq!(mix_percent(3700, 3600), 100);
        assert_eq!(
            mix_tooltip(&mix),
            "Pomodoro 30m 50%\nFlowtime 10m 17%\nOlder focus 20m 33%"
        );
        assert_eq!(
            mix_a11y_label(&mix),
            "Focus mix, Pomodoro 30m 50%, Flowtime 10m 17%, Older focus 20m 33%"
        );
        assert_eq!(
            mix_layout(560.0, 180.0),
            MixLayout {
                ring: 104.0,
                side_by_side: true
            }
        );
        assert_eq!(
            mix_layout(320.0, 200.0),
            MixLayout {
                ring: 104.0,
                side_by_side: true
            }
        );
        assert_eq!(
            mix_layout(320.0, 201.0),
            MixLayout {
                ring: 88.0,
                side_by_side: true
            }
        );
        assert_eq!(
            mix_layout(390.0, 200.0),
            MixLayout {
                ring: 104.0,
                side_by_side: true
            }
        );
        assert_eq!(
            mix_layout(320.0, 220.0),
            MixLayout {
                ring: 104.0,
                side_by_side: false
            }
        );
        assert_eq!(
            mix_layout(90.0, 0.0),
            MixLayout {
                ring: 88.0,
                side_by_side: false
            }
        );
    }

    #[test]
    fn focus_mix_uses_theme_tokens_without_rest() {
        for theme in Theme::ALL {
            let p = palette(theme);
            for kind in stats::ModeMixKind::ALL {
                let (fill, hatched) = mix_tick_style(kind, &p);
                assert_ne!(fill, p.rest, "{theme:?} {kind:?} uses rest");
                if kind == stats::ModeMixKind::OlderFocus {
                    assert_eq!(fill, p.line);
                    assert!(hatched);
                } else {
                    assert!(!hatched);
                }
            }
        }
    }

    #[test]
    fn focus_mix_renders_legend_center_and_empty_state() {
        let now = local_ts(2026, 1, 3);
        let (mut app, root) = text_app("focus-mix", now);
        let empty = render_stats_texts(&mut app, now, 390.0);
        for expected in [
            "Focus mix",
            "By timer mode",
            "No focus mix in this range yet.",
        ] {
            assert!(
                empty.iter().any(|text| text == expected),
                "missing {expected:?} in {empty:?}"
            );
        }
        app.state.day_log.insert("2026-01-03".into(), 3600);
        app.state
            .sessions
            .push(focus_session(1, "2026-01-03", 3600, Mode::Pomodoro));
        let full = render_stats_texts(&mut app, now, 390.0);
        for expected in ["Focus mix", "Pomodoro", "1h 00m \u{b7} 100%", "100%"] {
            assert!(
                full.iter().any(|text| text == expected),
                "missing {expected:?} in {full:?}"
            );
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn session_length_helpers_map_span_fit_axis_and_a11y() {
        assert_eq!(session_span_x(0, 3600, 10.0, 320.0), 10.0);
        assert_eq!(session_span_x(1800, 3600, 10.0, 320.0), 170.0);
        assert_eq!(session_span_x(3600, 3600, 10.0, 320.0), 330.0);
        assert_eq!(session_span_x(3600, 0, 10.0, 320.0), 10.0);
        assert!(session_axis_center_fits(14.0, 36.0, 36.0, 320.0));
        assert!(!session_axis_center_fits(100.0, 120.0, 100.0, 300.0));
        let row = stats::SessionLengthRow {
            mode: Mode::Pomodoro,
            count: 14,
            min_secs: 300,
            median_secs: 1500,
            max_secs: 2700,
        };
        assert_eq!(
            session_row_a11y(&row),
            "Pomodoro, 14 sessions, median 25m, range 5m to 45m"
        );
        let one = stats::SessionLengthRow {
            mode: Mode::Flowtime,
            count: 1,
            min_secs: 600,
            median_secs: 600,
            max_secs: 600,
        };
        assert_eq!(
            session_row_a11y(&one),
            "Flowtime, 1 session, median 10m, range 10m to 10m"
        );
    }

    #[test]
    fn stats_replaces_last_seven_days_and_updates_session_lengths_on_range() {
        let now = local_ts(2026, 1, 3);
        let (mut app, root) = text_app("session-lengths", now);
        let empty = render_stats_texts(&mut app, now, 390.0);
        for expected in [
            "Focus mix",
            "Session lengths",
            "No focus mix in this range yet.",
            "No sessions in this range yet.",
        ] {
            assert!(
                empty.iter().any(|text| text == expected),
                "missing {expected:?} in {empty:?}"
            );
        }
        assert_eq!(
            empty
                .iter()
                .filter(|text| text.as_str() == "0 sessions")
                .count(),
            2
        );
        assert!(!empty.iter().any(|text| text == "Last 7 days"));

        app.state
            .sessions
            .push(focus_session(1, "2026-01-03", 1500, Mode::Pomodoro));
        app.state.day_log.insert("2026-01-03".into(), 1500);
        let today = render_stats_texts(&mut app, now, 390.0);
        assert!(
            today
                .iter()
                .any(|text| text.contains("1 session \u{b7} median 25m")),
            "{today:?}"
        );

        app.state
            .sessions
            .push(focus_session(2, "2026-01-02", 2700, Mode::Pomodoro));
        app.state.day_log.insert("2026-01-02".into(), 2700);
        app.set_stats_range(StatsRange::SevenDays, now);
        let seven = render_stats_texts(&mut app, now, 390.0);
        assert!(
            seven
                .iter()
                .any(|text| text.contains("2 sessions \u{b7} median 35m")),
            "{seven:?}"
        );
        assert_eq!(
            seven
                .iter()
                .filter(|text| text.as_str() == "2 sessions")
                .count(),
            2
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn plan_actual_helpers_scale_cap_slice_and_notes() {
        assert_eq!(plan_bar_height(0, 100, 84.0, 1.0), 0.0);
        assert_eq!(plan_bar_height(100, 0, 84.0, 1.0), 0.0);
        assert_eq!(plan_bar_height(100, 100, 84.0, 1.0), 84.0);
        assert_eq!(plan_bar_height(50, 100, 84.0, 1.0), 42.0);
        assert_eq!(plan_bar_height(150, 100, 84.0, 1.0), 84.0);
        assert_eq!(plan_bar_height(1, 10_000, 84.0, 1.0), 2.0);
        assert_eq!(plan_bar_height(100, 100, 84.0, 0.5), 42.0);

        assert_eq!(plan_bar_width(0, 100, 200.0, 1.0), 0.0);
        assert_eq!(plan_bar_width(100, 0, 200.0, 1.0), 0.0);
        assert_eq!(plan_bar_width(50, 100, 200.0, 1.0), 100.0);
        assert_eq!(plan_bar_width(180, 100, 200.0, 1.0), 200.0);
        assert_eq!(plan_bar_width(100, 100, 200.0, 0.5), 100.0);

        let slot = 320.0 / 7.0;
        assert!((plan_column_width(slot) - (slot * 0.46)).abs() < 1e-4);
        assert_eq!(plan_column_width(12.0), 10.0);
        assert_eq!(plan_column_width(80.0), 24.0);
        assert_eq!(plan_actual_column_width(20.0), 16.0);
        assert_eq!(plan_actual_column_width(6.0), 4.0);
        assert!(plan_actual_duration_fits(slot - 4.0, slot));
        assert!(!plan_actual_duration_fits(slot - 3.9, slot));

        let nums: Vec<usize> = (0..35).collect();
        assert_eq!(plan_strip_slice(&nums[..12], 30).len(), 12);
        assert_eq!(plan_strip_slice(&nums, 30), &nums[5..]);

        let today = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let yesterday = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        let recorded_day = stats::PlanActualDay {
            date: today,
            planned: Some(crate::model::PlannedDay {
                planned_mins: 195,
                without_estimate: 1,
            }),
            actual_secs: 9000,
        };
        let unrecorded_day = stats::PlanActualDay {
            date: yesterday,
            planned: None,
            actual_secs: 2700,
        };
        assert_eq!(
            plan_day_a11y(&recorded_day),
            "Thu Dec 31 \u{b7} planned 3h 15m \u{b7} done 2h 30m"
        );
        assert_eq!(
            plan_day_a11y(&unrecorded_day),
            "Wed Dec 30 \u{b7} planned not recorded \u{b7} done 45m"
        );

        let pa = stats::PlanActual {
            days: vec![
                stats::PlanActualDay {
                    date: yesterday,
                    planned: Some(crate::model::PlannedDay {
                        planned_mins: 60,
                        without_estimate: 0,
                    }),
                    actual_secs: 1800,
                },
                recorded_day,
            ],
            planned_mins: 255,
            actual_secs: 10800,
            recorded_days: 2,
            window_days: 7,
            without_estimate: 1,
            adherence_percent: Some(71),
            first_recorded: Some(yesterday),
        };
        assert_eq!(
            plan_actual_notes(&pa, StatsRange::SevenDays, today),
            vec![
                "Planned recorded for 2 of 7 days.",
                "1 task without estimate.",
                "Past days show the plan as last saved that day.",
            ]
        );
        assert_eq!(
            plan_actual_notes(&pa, StatsRange::AllTime, today),
            vec![
                "1 task without estimate.",
                "Past days show the plan as last saved that day.",
            ]
        );

        let zero_planned = stats::PlanActual {
            days: vec![unrecorded_day],
            planned_mins: 0,
            actual_secs: 2700,
            recorded_days: 1,
            window_days: 1,
            without_estimate: 2,
            adherence_percent: None,
            first_recorded: Some(today),
        };
        assert_eq!(
            plan_actual_notes(&zero_planned, StatsRange::Today, today),
            vec!["No planned time recorded.", "2 tasks without estimate."]
        );
    }

    #[test]
    fn weekday_rhythm_helpers_scale_leading_fit_and_format() {
        assert_eq!(weekday_bar_height(0, 100, 1.0), 0.0);
        assert_eq!(weekday_bar_height(100, 100, 1.0), 96.0);
        assert_eq!(weekday_bar_height(50, 100, 1.0), 48.0);
        assert_eq!(weekday_bar_height(1, 1000, 1.0), 4.0);
        assert_eq!(weekday_bar_height(100, 100, 0.5), 48.0);
        assert_eq!(weekday_bar_height(10, 0, 1.0), 0.0);
        let slot = 320.0 / 7.0;
        assert!((weekday_column_width(slot) - (slot * 0.34)).abs() < 1e-4);
        assert_eq!(weekday_column_width(20.0), 8.0);
        assert_eq!(weekday_column_width(100.0), 18.0);
        assert!(weekday_duration_fits(slot - 4.0, slot));
        assert!(!weekday_duration_fits(slot - 3.9, slot));

        let mut rhythm = stats::weekday_rhythm(&StateFile::default());
        assert_eq!(weekday_leading_index(&rhythm), None);
        rhythm.days[0].secs = 100;
        rhythm.days[1].secs = 100;
        rhythm.days[2].secs = 100;
        assert_eq!(weekday_leading_index(&rhythm), Some(0));
        let day = stats::WeekdayBar {
            label: "Mon",
            long_label: "Monday",
            secs: 15600,
            active_days: 12,
        };
        assert_eq!(
            weekday_a11y_label(&day),
            "Monday \u{b7} 4h 20m \u{b7} 12 active days"
        );
        let one = stats::WeekdayBar {
            secs: 3600,
            active_days: 1,
            ..day
        };
        assert_eq!(
            weekday_a11y_label(&one),
            "Monday \u{b7} 1h 00m \u{b7} 1 active day"
        );
        let zero = stats::WeekdayBar {
            label: "Tue",
            long_label: "Tuesday",
            secs: 0,
            active_days: 0,
        };
        assert_eq!(
            weekday_a11y_label(&zero),
            "Tuesday \u{b7} 0m \u{b7} 0 active days"
        );
    }

    #[test]
    fn weekday_rhythm_renders_columns_and_empty_note() {
        let now = local_ts(2026, 1, 5);
        let (mut app, root) = text_app("weekday", now);
        let empty = render_stats_texts(&mut app, now, 390.0);
        for expected in [
            "Weekday rhythm",
            "0m \u{b7} 0 active days",
            "No focus by weekday yet.",
        ] {
            assert!(
                empty.iter().any(|text| text == expected),
                "missing {expected:?} in {empty:?}"
            );
        }
        app.state.day_log.insert("2026-01-05".into(), 3600);
        let full = render_stats_texts(&mut app, now, 390.0);
        for expected in [
            "Weekday rhythm",
            "Mon",
            "Tue",
            "Wed",
            "Thu",
            "Fri",
            "Sat",
            "Sun",
            "1h 00m \u{b7} 1 active day",
            "1h 00m",
        ] {
            assert!(
                full.iter().any(|text| text == expected),
                "missing {expected:?} in {full:?}"
            );
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn goal_cells_graduate_and_preserve_accessibility_text() {
        assert_eq!(
            (0..12)
                .map(|index| goal_cell_fill(0.0, index))
                .collect::<Vec<_>>(),
            vec![0.0; 12]
        );
        assert_eq!(
            (0..12)
                .map(|index| goal_cell_fill(0.5, index))
                .collect::<Vec<_>>(),
            vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        );
        let tiny = goal_cell_fill(0.5 / 12.0, 0);
        assert!((tiny - 0.5).abs() < 1e-6, "{tiny}");
        assert_eq!(goal_cell_fill(1.0, 11), 1.0);
        assert_eq!(goal_cell_fill(1.2, 0), 1.0);
        assert_eq!(goal_cell_fill(0.5, 12), 0.0);
        assert_eq!(
            goal_a11y_label(false, 1800, 3600, 50),
            "Daily goal, 30m of 1h 00m, 50%, 30m to go"
        );
        assert_eq!(
            goal_a11y_label(true, 3600, 3600, 100),
            "Daily goal reached, 1h 00m of 1h 00m"
        );
        for width in [320.0, 390.0, 560.0] {
            let track = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 8.0));
            let cell_width = (width - 22.0) / 12.0;
            for index in 0..12 {
                let cell = goal_cell_rect(track, index);
                assert!((cell.width() - cell_width).abs() < 1e-4);
                assert!((cell.left() - index as f32 * (cell_width + 2.0)).abs() < 1e-4);
                assert_eq!(cell.height(), 8.0);
            }
            assert!((goal_cell_rect(track, 11).right() - width).abs() < 1e-4);
        }
    }

    #[test]
    fn goal_block_draws_twelve_cells_and_preserves_copy() {
        let now = local_ts(2026, 1, 3);
        let (mut app, root) = text_app("goal", now);
        app.state.settings.daily_goal_mins = 60;
        let key = crate::model::today_key(now);
        app.state.day_log.insert(key.clone(), 1800);
        let p = palette(app.state.settings.theme);
        let cell_width = (320.0 - 22.0) / 12.0;
        let render = |app: &App| {
            let ctx = egui::Context::default();
            crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
            let mut shapes = Vec::new();
            for _ in 0..2 {
                let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                    egui::Area::new(egui::Id::unique("goal-test"))
                        .fade_in(false)
                        .show(ctx, |ui| {
                            ui.set_width(320.0);
                            super::goal_block(ui, app, now, 320.0, &p);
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
        };
        let shapes = render(&app);
        let texts: Vec<_> = shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(_) => None,
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        for expected in ["Daily goal", "50%", "30m of 1h 00m", "30m to go"] {
            assert!(
                texts.iter().any(|text| text == expected),
                "missing {expected:?} in {texts:?}"
            );
        }
        let count_cells = |fill: egui::Color32, shapes: &[egui::Shape]| {
            shapes
                .iter()
                .filter(|shape| match shape {
                    egui::Shape::Rect(rect) => {
                        rect.fill == fill
                            && (rect.rect.width() - cell_width).abs() < 1e-3
                            && (rect.rect.height() - 8.0).abs() < 1e-4
                    }
                    _ => false,
                })
                .count()
        };
        assert_eq!(count_cells(p.line, &shapes), 12);
        assert_eq!(count_cells(p.accent, &shapes), 6);
        assert_eq!(count_cells(p.rest, &shapes), 0);

        app.state.day_log.insert(key, 3600);
        let reached = render(&app);
        let texts: Vec<_> = reached
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        for expected in ["Goal reached", "On target", "1h 00m of 1h 00m"] {
            assert!(
                texts.iter().any(|text| text == expected),
                "missing {expected:?} in {texts:?}"
            );
        }
        assert_eq!(count_cells(p.rest, &reached), 12);
        assert_eq!(count_cells(p.accent, &reached), 0);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn highlights_grid_requires_width_and_fitting_values() {
        assert!(!highlights_use_grid(359.9, &[50.0; 4]));
        assert!(highlights_use_grid(360.0, &[50.0; 4]));
        assert!(highlights_use_grid(360.0, &[164.0; 4]));
        assert!(!highlights_use_grid(360.0, &[164.1, 0.0, 0.0, 0.0]));
        assert!(highlights_use_grid(560.0, &[264.0; 4]));
        assert!(!highlights_use_grid(560.0, &[264.1, 0.0, 0.0, 0.0]));
    }

    #[test]
    fn highlights_block_uses_grid_at_390_and_rows_at_320() {
        let now = local_ts(2026, 1, 3);
        let (mut app, root) = text_app("highlights-layout", now);
        app.state.day_log.insert("2026-01-03".into(), 3600);
        app.state.day_log.insert("2026-01-02".into(), 3000);
        let render = |width: f32| {
            let ctx = egui::Context::default();
            crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
            motion::set_reduced(&ctx, true);
            let p = palette(app.state.settings.theme);
            let summary = stats::summarize(&app.state, StatsRange::Today, now);
            let highlights = stats::highlights(&app.state, StatsRange::Today, now);
            let mut texts = Vec::new();
            for _ in 0..2 {
                let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                    egui::Area::new(egui::Id::unique("highlights-test")).show(ctx, |ui| {
                        ui.set_width(width);
                        super::highlights_block(
                            ui,
                            StatsRange::Today,
                            summary.general_secs,
                            &highlights,
                            local_today(now),
                            width,
                            &p,
                        );
                    });
                });
                texts = output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
                        _ => None,
                    })
                    .collect();
                output.drop_without_applying_deltas();
            }
            texts
        };
        let grid = render(390.0);
        let best = grid.iter().find(|(text, _)| text == "Best day").unwrap().1;
        let average = grid
            .iter()
            .find(|(text, _)| text == "Daily average")
            .unwrap()
            .1;
        assert!((best.y - average.y).abs() < 0.01, "{best:?} {average:?}");
        assert!(average.x > best.x + 100.0, "{best:?} {average:?}");

        let rows = render(320.0);
        let best = rows.iter().find(|(text, _)| text == "Best day").unwrap().1;
        let average = rows
            .iter()
            .find(|(text, _)| text == "Daily average")
            .unwrap()
            .1;
        assert!(average.y > best.y, "{best:?} {average:?}");
        assert!((average.x - best.x).abs() < 0.01, "{best:?} {average:?}");
        let _ = std::fs::remove_dir_all(root);
    }
}
