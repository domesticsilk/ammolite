use egui::emath::TSTransform;
use egui::scroll_area::ScrollBarVisibility;
use egui::{
    Align, Align2, Label, Layout, Pos2, Rect, RichText, Role, ScrollArea, Sense, Stroke, Ui, Vec2,
    WidgetInfo,
};

use crate::app::{App, Focus};
use crate::model::today_key;
use crate::stats::{self, StatsRange, StatsSummary, TagBucket};
use crate::theme::{font, mono, Palette, Weight};
use crate::timer;
use crate::ui::{column_layout, view_entry, widgets};

const WEEK_CHART_HEIGHT: f32 = 28.0;
const WEEK_COLUMN_HEIGHT: f32 = 52.0;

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
    ui.add_space(20.0);
    week_block(ui, &week, now, width, p);
    ui.add_space(20.0);
    rule(ui, width, p);
    ui.add_space(20.0);
    tag_block(ui, &summary, width, p);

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
                let response = widgets::text_button(ui, "Back", p.ink, focused, true, p);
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
    let (rect, chosen) = widgets::segmented_track(ui, width, &options, focused, p);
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
    use super::{bar_height, bucket_label, notes, session_count_label};
    use crate::stats::{StatsSummary, TagBucket, TagRow};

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
}
