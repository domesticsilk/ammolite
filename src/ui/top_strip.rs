use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Align2, Galley, Layout, PointerButton, Pos2, Rect, Sense, Stroke, Ui, UiBuilder, Vec2,
    ViewportCommand,
};

use crate::app::{App, Focus, View};
use crate::model::today_key;
use crate::theme::{font, mono, Palette, Weight};
use crate::timer::fmt_total;
use crate::ui::{widgets, window};

pub const STRIP_WIDTH_FOR_ONE_ROW: f32 = 600.0;
const ROW_HEIGHT: f32 = 44.0;
const SIDE_INSET: f32 = 20.0;
const FOCUS_GAP: f32 = 16.0;
const NAV_GAP: f32 = 4.0;
const WINDOW_GAP: f32 = 8.0;
const TWO_ROW_FOCUS_GUARD: f32 = 8.0;
const ONE_ROW_FOCUS_GUARD: f32 = 12.0;
const NAV_LABELS: [&str; 4] = ["Main", "Plan", "Stats", "Settings"];

#[derive(Clone, Debug, PartialEq)]
struct StripLayout {
    two_row: bool,
    wordmark_rect: Rect,
    focus_rect: Option<Rect>,
    nav: [Rect; 4],
    window_row: Rect,
    drag_regions: Vec<Rect>,
}

pub fn height(window_width: f32) -> f32 {
    if window_width < STRIP_WIDTH_FOR_ONE_ROW {
        ROW_HEIGHT * 2.0
    } else {
        ROW_HEIGHT
    }
}

fn active_nav_index(view: View) -> Option<usize> {
    match view {
        View::Main => Some(0),
        View::Plan => Some(1),
        View::Stats => Some(2),
        View::Settings => Some(3),
        View::FocusMode | View::TaskDetails => None,
    }
}

fn push_drag(regions: &mut Vec<Rect>, x0: f32, x1: f32, y0: f32, y1: f32) {
    if x1 > x0 && y1 > y0 {
        regions.push(Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1)));
    }
}

fn strip_layout(rect: Rect, wordmark: Vec2, focus: Vec2, nav_widths: [f32; 4]) -> StripLayout {
    let two_row = rect.width() < STRIP_WIDTH_FOR_ONE_ROW;
    let left = rect.left() + SIDE_INSET;
    let window_row = Rect::from_min_size(rect.min, Vec2::new(rect.width(), ROW_HEIGHT));
    let buttons_left = rect.right() - window::BUTTONS_WIDTH;
    let (nav_y, nav_right) = if two_row {
        (rect.top() + ROW_HEIGHT, rect.right() - SIDE_INSET)
    } else {
        (rect.top(), buttons_left - WINDOW_GAP)
    };
    let settings_left = nav_right - nav_widths[3];
    let stats_left = settings_left - NAV_GAP - nav_widths[2];
    let plan_left = stats_left - NAV_GAP - nav_widths[1];
    let main_left = plan_left - NAV_GAP - nav_widths[0];
    let nav = [
        Rect::from_min_size(
            Pos2::new(main_left, nav_y),
            Vec2::new(nav_widths[0], ROW_HEIGHT),
        ),
        Rect::from_min_size(
            Pos2::new(plan_left, nav_y),
            Vec2::new(nav_widths[1], ROW_HEIGHT),
        ),
        Rect::from_min_size(
            Pos2::new(stats_left, nav_y),
            Vec2::new(nav_widths[2], ROW_HEIGHT),
        ),
        Rect::from_min_size(
            Pos2::new(settings_left, nav_y),
            Vec2::new(nav_widths[3], ROW_HEIGHT),
        ),
    ];

    let (wordmark_center, focus_left, focus_center_y) = if two_row {
        (
            Pos2::new(left, rect.top() + ROW_HEIGHT * 0.5),
            left,
            rect.top() + ROW_HEIGHT * 1.5,
        )
    } else {
        (
            Pos2::new(left, rect.center().y),
            left + wordmark.x + FOCUS_GAP,
            rect.center().y,
        )
    };
    let wordmark_rect = Align2::LEFT_CENTER.anchor_size(wordmark_center, wordmark);
    let focus_candidate =
        Align2::LEFT_CENTER.anchor_size(Pos2::new(focus_left, focus_center_y), focus);
    let focus_guard = if two_row {
        TWO_ROW_FOCUS_GUARD
    } else {
        ONE_ROW_FOCUS_GUARD
    };
    let focus_rect =
        (focus_candidate.right() + focus_guard <= nav[0].left()).then_some(focus_candidate);

    let mut drag_regions = Vec::new();
    if two_row {
        let row1_bottom = rect.top() + ROW_HEIGHT;
        push_drag(
            &mut drag_regions,
            rect.left(),
            buttons_left,
            rect.top(),
            row1_bottom,
        );
        let row2_top = row1_bottom;
        let mut x = rect.left();
        for &button in &nav {
            push_drag(&mut drag_regions, x, button.left(), row2_top, rect.bottom());
            x = button.right();
        }
        push_drag(&mut drag_regions, x, rect.right(), row2_top, rect.bottom());
    } else {
        let mut x = rect.left();
        for &button in &nav {
            push_drag(
                &mut drag_regions,
                x,
                button.left(),
                rect.top(),
                rect.bottom(),
            );
            x = button.right();
        }
        push_drag(
            &mut drag_regions,
            x,
            buttons_left,
            rect.top(),
            rect.bottom(),
        );
    }

    StripLayout {
        two_row,
        wordmark_rect,
        focus_rect,
        nav,
        window_row,
        drag_regions,
    }
}

fn focus_line(ui: &Ui, today_secs: u64, goal_mins: u32, p: &Palette) -> std::sync::Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(
        "Focus today ",
        0.0,
        TextFormat {
            font_id: font(Weight::Medium, 12.5),
            color: p.ink_muted,
            ..Default::default()
        },
    );
    let value = if goal_mins > 0 {
        format!(
            "{} / {}",
            fmt_total(today_secs),
            fmt_total(goal_mins as u64 * 60)
        )
    } else {
        fmt_total(today_secs)
    };
    let reached = goal_mins > 0 && today_secs >= u64::from(goal_mins) * 60;
    let value_color = if reached {
        p.rest
    } else if goal_mins > 0 {
        p.ink
    } else {
        p.ink_muted
    };
    job.append(
        &value,
        0.0,
        TextFormat {
            font_id: mono(Weight::Medium, 12.5),
            color: value_color,
            ..Default::default()
        },
    );
    ui.painter().layout_job(job)
}

fn drag(ui: &Ui, rect: Rect, index: usize, maximized: bool) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let response = ui.interact(
        rect,
        ui.scope_id().with(("title_drag", index)),
        Sense::CLICK | Sense::DRAG,
    );
    if response.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if response.double_clicked() {
        ui.ctx().send_viewport_cmd(window::window_command(
            window::WindowAction::Maximize,
            maximized,
        ));
    }
}

pub fn top_strip(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let width = ui.available_width();
    let h = height(width);
    let today_secs = app.state.day_log.get(&today_key(now)).copied().unwrap_or(0);
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));

    egui::Panel::top("ammolite_top_strip")
        .exact_size(h)
        .frame(egui::Frame::NONE.fill(p.bg))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter().clone();
            let wordmark =
                painter.layout_no_wrap("Ammolite".to_owned(), font(Weight::Semibold, 17.0), p.ink);
            let mark_size = 14.0;
            let mark_gap = 7.0;
            let wordmark_block = Vec2::new(
                mark_size + mark_gap + wordmark.size().x,
                wordmark.size().y.max(mark_size),
            );
            let focus = focus_line(ui, today_secs, app.state.settings.daily_goal_mins, p);
            let nav_widths = NAV_LABELS.map(|label| widgets::text_button_width(ui, label));
            let layout = strip_layout(rect, wordmark_block, focus.size(), nav_widths);
            let mark_rect = Rect::from_center_size(
                Pos2::new(
                    layout.wordmark_rect.left() + mark_size / 2.0,
                    layout.wordmark_rect.center().y,
                ),
                Vec2::splat(mark_size),
            );
            widgets::hatch_swatch(&painter, mark_rect, p);
            painter.galley(
                Pos2::new(
                    layout.wordmark_rect.left() + mark_size + mark_gap,
                    layout.wordmark_rect.center().y - wordmark.size().y / 2.0,
                ),
                wordmark,
                p.ink,
            );
            if let Some(focus_rect) = layout.focus_rect {
                painter.galley(focus_rect.min, focus, p.ink_muted);
            }

            for index in 0..NAV_LABELS.len() {
                let label = NAV_LABELS[index];
                let mut button_ui = ui.new_child(
                    UiBuilder::new()
                        .id_salt(("top_strip_nav", index))
                        .max_rect(layout.nav[index])
                        .layout(Layout::left_to_right(Align::Center)),
                );
                let response = widgets::text_button(&mut button_ui, label, p.ink, true, p);
                if response.clicked() {
                    match index {
                        0 => {
                            if app.view == View::Main {
                                app.focus = Focus::MainNav;
                                app.reveal_pending = true;
                            } else {
                                app.open_main(now);
                            }
                        }
                        1 => {
                            if app.view == View::Plan {
                                app.focus = Focus::PlanToday;
                                app.reveal_pending = true;
                            } else {
                                app.open_plan(now);
                            }
                        }
                        2 => {
                            if app.view == View::Stats {
                                app.focus = Focus::StatsBack;
                                app.reveal_pending = true;
                            } else {
                                app.open_stats(now);
                            }
                        }
                        _ => {
                            if app.view == View::Settings {
                                app.focus = Focus::SettingsBack;
                                app.reveal_pending = true;
                            } else {
                                app.open_settings(now);
                            }
                        }
                    }
                }
            }

            if let Some(index) = active_nav_index(app.view) {
                let r = layout.nav[index];
                let y = r.bottom() - 6.0;
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(r.left() + 6.0, y - 2.0),
                        Pos2::new(r.right() - 6.0, y),
                    ),
                    0.0,
                    p.accent,
                );
            }

            window::window_buttons(ui, layout.window_row, p);

            ui.painter().line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom() - 0.5),
                    Pos2::new(rect.right(), rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, p.line),
            );

            for (index, region) in layout.drag_regions.iter().enumerate() {
                drag(ui, *region, index, maximized);
            }
        });
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, Rect, Vec2};

    use super::{active_nav_index, height, strip_layout, StripLayout, ROW_HEIGHT, SIDE_INSET};
    use crate::app::View;
    use crate::ui::window;

    const WORDMARK: Vec2 = Vec2::new(80.0, 20.0);
    const FOCUS: Vec2 = Vec2::new(96.0, 16.0);
    const NAV_WIDTHS: [f32; 4] = [48.0, 44.0, 46.0, 68.0];

    fn layout_at(width: f32, focus: Vec2) -> (Rect, StripLayout) {
        let strip = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height(width)));
        let layout = strip_layout(strip, WORDMARK, focus, NAV_WIDTHS);
        (strip, layout)
    }

    fn window_buttons_rect(strip: Rect) -> Rect {
        Rect::from_min_size(
            Pos2::new(strip.right() - window::BUTTONS_WIDTH, strip.top()),
            Vec2::new(window::BUTTONS_WIDTH, ROW_HEIGHT),
        )
    }

    fn positive_overlap(a: Rect, b: Rect) -> bool {
        a.left() < b.right() && b.left() < a.right() && a.top() < b.bottom() && b.top() < a.bottom()
    }

    fn area(rect: Rect) -> f32 {
        rect.width() * rect.height()
    }

    fn inside(outer: Rect, inner: Rect) -> bool {
        inner.left() >= outer.left()
            && inner.top() >= outer.top()
            && inner.right() <= outer.right()
            && inner.bottom() <= outer.bottom()
    }

    fn assert_rects_inside(strip: Rect, layout: &StripLayout) {
        assert!(inside(strip, layout.wordmark_rect));
        if let Some(focus) = layout.focus_rect {
            assert!(inside(strip, focus));
        }
        for nav in layout.nav.iter().copied() {
            assert!(inside(strip, nav));
        }
        assert!(inside(strip, layout.window_row));
        for region in &layout.drag_regions {
            assert!(inside(strip, *region));
        }
    }

    fn assert_nav_geometry(strip: Rect, layout: &StripLayout) {
        let buttons = window_buttons_rect(strip);
        for (index, nav) in layout.nav.iter().copied().enumerate() {
            assert!(nav.width() >= 44.0);
            assert_eq!(nav.height(), ROW_HEIGHT);
            assert!(!positive_overlap(nav, buttons));
            for other in layout.nav.iter().copied().skip(index + 1) {
                assert!(!positive_overlap(nav, other));
            }
            if let Some(next) = layout.nav.get(index + 1) {
                assert!((next.left() - nav.right() - 4.0).abs() < 0.01);
            }
        }
    }

    fn assert_drag_excludes_controls(strip: Rect, layout: &StripLayout) {
        let buttons = window_buttons_rect(strip);
        let mut total = 0.0;
        for region in &layout.drag_regions {
            assert!(inside(strip, *region));
            assert!(!positive_overlap(*region, buttons));
            for nav in layout.nav.iter().copied() {
                assert!(!positive_overlap(*region, nav));
            }
            for other in &layout.drag_regions {
                if !std::ptr::eq(region, other) {
                    assert!(!positive_overlap(*region, *other));
                }
            }
            total += area(*region);
        }
        let nav_area: f32 = layout.nav.iter().map(|nav| area(*nav)).sum();
        let expected = area(strip) - area(buttons) - nav_area;
        assert!(
            (total - expected).abs() < 0.01,
            "drag area {total} vs expected {expected}"
        );
    }

    #[test]
    fn strip_height_switches_at_six_hundred_pixels() {
        assert_eq!(height(599.0), 88.0);
        assert_eq!(height(600.0), 44.0);
        assert_eq!(height(430.0), 88.0);
        assert_eq!(height(640.0), 44.0);
        assert_eq!(height(780.0), 44.0);
        assert_eq!(height(1200.0), 44.0);
    }

    #[test]
    fn active_nav_index_maps_views_to_four_tabs() {
        assert_eq!(active_nav_index(View::Main), Some(0));
        assert_eq!(active_nav_index(View::Plan), Some(1));
        assert_eq!(active_nav_index(View::Stats), Some(2));
        assert_eq!(active_nav_index(View::Settings), Some(3));
        assert_eq!(active_nav_index(View::FocusMode), None);
        assert_eq!(active_nav_index(View::TaskDetails), None);
    }

    #[test]
    fn two_row_strip_places_nav_and_guards_focus_at_360() {
        let (strip, layout) = layout_at(360.0, FOCUS);
        assert!(layout.two_row);
        assert_eq!(layout.nav[3].right(), 360.0 - SIDE_INSET);
        for &nav in &layout.nav {
            assert_eq!(nav.top(), ROW_HEIGHT);
            assert_eq!(nav.bottom(), ROW_HEIGHT * 2.0);
        }
        assert_nav_geometry(strip, &layout);
        assert_rects_inside(strip, &layout);
        assert_eq!(layout.window_row.top(), 0.0);
        assert_eq!(layout.window_row.height(), ROW_HEIGHT);
        assert!(layout.focus_rect.is_none());
        assert_drag_excludes_controls(strip, &layout);

        let (short_strip, short) = layout_at(360.0, Vec2::new(30.0, 16.0));
        let focus = short.focus_rect.expect("short focus line fits");
        assert!(focus.right() + 8.0 <= short.nav[0].left());
        assert_drag_excludes_controls(short_strip, &short);

        let (wide_strip, too_wide) = layout_at(360.0, Vec2::new(200.0, 16.0));
        assert!(too_wide.focus_rect.is_none());
        assert_drag_excludes_controls(wide_strip, &too_wide);
    }

    #[test]
    fn two_row_strip_keeps_focus_and_drag_clear_at_430_and_599() {
        for width in [430.0, 599.0] {
            let (strip, layout) = layout_at(width, FOCUS);
            assert!(layout.two_row);
            assert_eq!(layout.nav[3].right(), width - SIDE_INSET);
            for &nav in &layout.nav {
                assert_eq!(nav.top(), ROW_HEIGHT);
            }
            assert_nav_geometry(strip, &layout);
            assert_rects_inside(strip, &layout);
            let focus = layout.focus_rect.expect("focus line fits");
            assert!(focus.right() + 8.0 <= layout.nav[0].left());
            assert_drag_excludes_controls(strip, &layout);
        }
    }

    #[test]
    fn one_row_strip_at_600_640_and_780_places_nav_before_window_gap() {
        for width in [600.0, 640.0, 780.0] {
            let (strip, layout) = layout_at(width, FOCUS);
            assert!(!layout.two_row);
            assert_eq!(layout.nav[3].right(), width - window::BUTTONS_WIDTH - 8.0);
            for &nav in &layout.nav {
                assert_eq!(nav.top(), 0.0);
                assert_eq!(nav.bottom(), ROW_HEIGHT);
            }
            assert_nav_geometry(strip, &layout);
            assert_rects_inside(strip, &layout);
            let focus = layout.focus_rect.expect("focus line fits");
            assert_eq!(focus.left(), layout.wordmark_rect.right() + 16.0);
            assert!(focus.right() + 12.0 <= layout.nav[0].left());
            assert_drag_excludes_controls(strip, &layout);
        }

        let (wide_strip, too_wide) = layout_at(600.0, Vec2::new(200.0, 16.0));
        assert!(too_wide.focus_rect.is_none());
        assert_drag_excludes_controls(wide_strip, &too_wide);
    }

    #[test]
    fn one_row_strip_at_1000_keeps_focus_and_spans_drag() {
        let (strip, layout) = layout_at(1000.0, FOCUS);
        assert!(!layout.two_row);
        assert_nav_geometry(strip, &layout);
        assert_rects_inside(strip, &layout);
        let focus = layout.focus_rect.expect("focus line visible");
        assert!(focus.right() + 12.0 <= layout.nav[0].left());
        let buttons = window_buttons_rect(strip);
        assert!(inside(strip, buttons));
        assert_drag_excludes_controls(strip, &layout);
        assert!(layout
            .drag_regions
            .iter()
            .any(|region| positive_overlap(*region, layout.wordmark_rect)));
        assert!(layout
            .drag_regions
            .iter()
            .any(|region| positive_overlap(*region, focus)));
    }
}
