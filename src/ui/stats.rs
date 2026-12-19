use egui::emath::TSTransform;
use egui::scroll_area::ScrollBarVisibility;
use egui::{
    Align, Align2, Color32, CornerRadius, Label, Layout, Painter, Pos2, Rect, RichText, Role,
    ScrollArea, Sense, Stroke, Ui, Vec2, WidgetInfo,
};

use crate::app::{App, Focus};
use crate::model::today_key;
use crate::stats::{
    self, past_year_heatmap, stack_heights, weekly_towers, Heatmap, StatsRange, StatsSummary,
    TagBucket, TowerDay, WeeklyTowers, HEATMAP_WEEKS,
};
use crate::theme::{font, mono, Palette, Weight};
use crate::timer;
use crate::ui::{column_layout, view_entry, widgets};

const WEEK_CHART_HEIGHT: f32 = 28.0;
const WEEK_COLUMN_HEIGHT: f32 = 52.0;
const TOWER_CHART_HEIGHT: f32 = 132.0;
const TOWER_BLOCK_HEIGHT: f32 = 156.0;
const TOWER_LABEL_MIN_HEIGHT: f32 = 13.0;
const TOWER_COLOR_COUNT: usize = 6;
const TOWER_LEGEND_CHARS: usize = 24;
const HEAT_GAP_WIDE: f32 = 2.0;
const HEAT_GAP_NARROW: f32 = 1.0;
const HEAT_WEEKDAY_WIDTH: f32 = 30.0;
const HEAT_CAPTION_HEIGHT: f32 = 16.0;
const HEAT_MONTH_HEIGHT: f32 = 12.0;
const HEAT_MONTH_GAP: f32 = 3.0;

pub(crate) fn bar_height(secs: u64, max_secs: u64) -> f32 {
    if secs == 0 || max_secs == 0 {
        return 0.0;
    }
    let ratio = (secs as f32 / max_secs as f32).min(1.0);
    4.0 + 24.0 * ratio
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
    if progress < 1.0 {
        let offset = (1.0 - progress) * 10.0;
        ui.with_visual_transform(
            TSTransform::from_translation(Vec2::new(offset, 0.0)),
            |ui| stats_scroll(ui, app, now, window_width, p, progress),
        );
    } else {
        stats_scroll(ui, app, now, window_width, p, progress);
    }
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
    let summary = stats::summarize(&app.state, app.stats_range, now);
    let week = stats::last_seven_days(&app.state, now);

    header(ui, app, width, p);
    rule(ui, width, p);
    ui.add_space(16.0);
    range_track(ui, app, width, p);
    ui.add_space(20.0);
    general_block(ui, &summary, width, p);
    if app.state.settings.daily_goal_mins > 0 {
        ui.add_space(20.0);
        goal_block(ui, app, now, width, p);
    }
    ui.add_space(20.0);
    week_block(ui, &week, now, width, p);
    ui.add_space(20.0);
    let towers = weekly_towers(&app.state, now);
    tower_block(ui, &towers, now, width, p);
    ui.add_space(20.0);
    let heatmap = past_year_heatmap(&app.state, now);
    heatmap_block(ui, &heatmap, width, p);
    ui.add_space(20.0);
    rule(ui, width, p);
    ui.add_space(20.0);
    tag_block(ui, &summary, width, p);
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

fn header(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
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
        app.close_stats();
    }
}

fn rule(ui: &mut Ui, width: f32, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.line);
}

fn range_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let focused = app.focus == Focus::StatsRange;
    let options = StatsRange::ALL.map(|range| (range.label(), app.stats_range == range));
    let (rect, chosen) = widgets::segmented_track(ui, width, &options, p);
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_stats_range(StatsRange::ALL[index]);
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

fn goal_block(ui: &mut Ui, app: &App, now: i64, width: f32, p: &Palette) {
    let goal_secs = app.state.settings.daily_goal_mins as u64 * 60;
    let today_secs = app.state.day_log.get(&today_key(now)).copied().unwrap_or(0);
    let fraction = (today_secs as f32 / goal_secs as f32).clamp(0.0, 1.0);
    let reached = today_secs >= goal_secs;
    ui.add(Label::new(
        RichText::new("Daily goal")
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
    ));
    ui.add_space(8.0);
    let (track, _) = ui.allocate_exact_size(Vec2::new(width, 8.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(track, 4.0, p.line);
    if fraction > 0.0 {
        let fill = Rect::from_min_size(track.min, Vec2::new(track.width() * fraction, 8.0));
        painter.rect_filled(fill, 4.0, if reached { p.rest } else { p.accent });
    }
    ui.add_space(6.0);
    let text = if reached {
        format!(
            "Goal reached · {} of {}",
            timer::fmt_total(today_secs),
            timer::fmt_total(goal_secs)
        )
    } else {
        format!(
            "{} of {} · {}%",
            timer::fmt_total(today_secs),
            timer::fmt_total(goal_secs),
            (fraction * 100.0).round() as u32
        )
    };
    ui.add(Label::new(
        RichText::new(text)
            .font(font(Weight::Medium, 12.5))
            .color(if reached { p.rest } else { p.ink_muted }),
    ));
}

fn week_block(ui: &mut Ui, week: &[stats::DayBar], now: i64, width: f32, p: &Palette) {
    ui.add(Label::new(
        RichText::new("Last 7 days")
            .font(font(Weight::Medium, 12.5))
            .color(p.ink_muted),
    ));
    ui.add_space(8.0);
    let max_secs = week.iter().map(|bar| bar.secs).max().unwrap_or(0);
    let today = today_key(now);
    let column_width = width / 7.0;
    let (row_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, WEEK_COLUMN_HEIGHT), Sense::hover());
    for (index, bar) in week.iter().enumerate() {
        let column_rect = Rect::from_min_size(
            Pos2::new(
                row_rect.left() + column_width * index as f32,
                row_rect.top(),
            ),
            Vec2::new(column_width, WEEK_COLUMN_HEIGHT),
        );
        let is_today = bar.day == today;
        let painter = ui.painter();
        let baseline_y = column_rect.top() + WEEK_CHART_HEIGHT;
        let height = bar_height(bar.secs, max_secs);
        if height > 0.0 {
            let bar_rect = Rect::from_min_max(
                Pos2::new(column_rect.center().x - 4.0, baseline_y - height),
                Pos2::new(column_rect.center().x + 4.0, baseline_y),
            );
            painter.rect_filled(bar_rect, 0.0, if is_today { p.ink } else { p.ink_muted });
        }
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(column_rect.left(), baseline_y),
                Vec2::new(column_rect.width(), 1.0),
            ),
            0.0,
            p.line,
        );
        let day_number = bar.day.get(8..).unwrap_or("");
        painter.text(
            Pos2::new(column_rect.center().x, baseline_y + 7.0),
            Align2::CENTER_TOP,
            day_number,
            mono(Weight::Medium, 12.0),
            if is_today { p.ink } else { p.ink_muted },
        );
        let response = ui.interact(
            column_rect,
            ui.scope_id().with(("stats_week_column", index)),
            Sense::hover(),
        );
        let label = format!("{} · {}", bar.day, timer::fmt_total(bar.secs));
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));
        let _ = response.on_hover_text(&label);
    }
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

fn paint_hatch(painter: &Painter, rect: Rect, p: &Palette) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let clip = painter.with_clip_rect(rect);
    let stroke = Stroke::new(1.0, p.ink_muted);
    let height = rect.height();
    let mut offset = -height;
    while offset < rect.width() {
        clip.line_segment(
            [
                Pos2::new(rect.left() + offset, rect.bottom()),
                Pos2::new(rect.left() + offset + height, rect.top()),
            ],
            stroke,
        );
        offset += 5.0;
    }
}

fn tower_block(ui: &mut Ui, towers: &WeeklyTowers, now: i64, width: f32, p: &Palette) {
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
                let segment_height = heights.get(segment_index).copied().unwrap_or(0.0);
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
                    paint_hatch(painter, segment_rect, p);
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
        ui.add(
            Label::new(
                RichText::new(note)
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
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
            painter.rect_filled(swatch_rect, CornerRadius::same(2), fill);
            if total.older {
                paint_hatch(painter, swatch_rect, p);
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

fn heatmap_block(ui: &mut Ui, heatmap: &Heatmap, width: f32, p: &Palette) {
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
            painter.rect_filled(cell_rect, CornerRadius::same(2), heat_fill(cell.level, p));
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
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            ui.add_space(8.0);
        }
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

#[cfg(test)]
mod tests {
    use super::{
        active_days_label, bar_height, bucket_label, empty_week_note, heat_cell_at, heat_fill,
        heat_layout, heatmap_a11y_label, next_month_label_x, notes, session_count_label,
        tower_color, tower_day_a11y_label, tower_day_tooltip, tower_label_fits, tower_plot_height,
        tower_width_for, truncate_legend_label,
    };
    use crate::model::{StateFile, Theme};
    use crate::stats::{
        past_year_heatmap, StatsSummary, TagBucket, TagRow, TowerDay, TowerSegment, WeeklyTowers,
    };
    use crate::theme::{contrast, palette};
    use egui::Pos2;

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
    fn bar_height_scales_zero_to_twenty_eight_with_four_px_floor() {
        assert_eq!(bar_height(0, 100), 0.0);
        assert_eq!(bar_height(100, 100), 28.0);
        assert_eq!(bar_height(50, 100), 16.0);
        let tiny = bar_height(1, 1000);
        assert!((4.0..=4.2).contains(&tiny), "{tiny}");
        assert_eq!(bar_height(10, 0), 0.0);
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
}
