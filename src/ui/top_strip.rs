use egui::{Align, Align2, Layout, Pos2, Rect, Stroke, Ui, UiBuilder, Vec2, WidgetInfo, Role};

use crate::app::{App, Focus};
use crate::model::today_key;
use crate::theme::{font, Palette, Weight};
use crate::timer::fmt_total;
use crate::ui::widgets;

pub const STRIP_WIDTH_FOR_ONE_ROW: f32 = 420.0;

pub fn height(window_width: f32) -> f32 {
    if window_width < STRIP_WIDTH_FOR_ONE_ROW {
        80.0
    } else {
        48.0
    }
}

pub fn top_strip(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let width = ui.available_width();
    let two_row = width < STRIP_WIDTH_FOR_ONE_ROW;
    let h = height(width);
    let today_secs = app
        .state
        .day_log
        .get(&today_key(now))
        .copied()
        .unwrap_or(0);
    let focus_label = format!("Focus today {}", fmt_total(today_secs));
    let action = match app.state.settings.theme {
        crate::model::Theme::Light => "Dark",
        crate::model::Theme::Dark => "Light",
    };

    egui::Panel::top("ammolite_top_strip")
        .exact_size(h)
        .frame(egui::Frame::NONE.fill(p.bg))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter();
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom() - 0.5),
                    Pos2::new(rect.right(), rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, p.line),
            );

            let left = rect.left() + 20.0;
            let (wordmark_y, focus_pos) = if two_row {
                (rect.top() + 24.0, Pos2::new(left, rect.top() + 62.0))
            } else {
                let mid = rect.center().y;
                (
                    mid,
                    Pos2::new(
                        left + painter
                            .layout_no_wrap(
                                "Ammolite".to_owned(),
                                font(Weight::Semibold, 16.0),
                                p.ink,
                            )
                            .size()
                            .x
                            + 16.0,
                        mid,
                    ),
                )
            };
            painter.text(
                Pos2::new(left, wordmark_y),
                Align2::LEFT_CENTER,
                "Ammolite",
                font(Weight::Semibold, 16.0),
                p.ink,
            );
            painter.text(
                focus_pos,
                Align2::LEFT_CENTER,
                &focus_label,
                font(Weight::Medium, 12.5),
                p.ink_muted,
            );

            let button_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 20.0 - 44.0, rect.top() + 2.0),
                Vec2::new(44.0, 44.0),
            );
            let mut button_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(button_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let focused = app.focus == Focus::Theme;
            let response = widgets::text_button(
                &mut button_ui,
                action,
                p.ink,
                focused,
                true,
                p,
            );
            if response.clicked() {
                app.toggle_theme();
                app.focus = Focus::Theme;
            }
            response.widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    format!("Switch to {action} theme"),
                )
            });
        });
}
