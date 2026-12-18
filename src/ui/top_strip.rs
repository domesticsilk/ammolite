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
const SETTINGS_GAP: f32 = 8.0;

pub fn height(window_width: f32) -> f32 {
    if window_width < STRIP_WIDTH_FOR_ONE_ROW {
        ROW_HEIGHT * 2.0
    } else {
        ROW_HEIGHT
    }
}

fn focus_line(ui: &Ui, today_secs: u64, p: &Palette) -> std::sync::Arc<Galley> {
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
    job.append(
        &fmt_total(today_secs),
        0.0,
        TextFormat {
            font_id: mono(Weight::Medium, 12.5),
            color: p.ink_muted,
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
    let two_row = width < STRIP_WIDTH_FOR_ONE_ROW;
    let h = height(width);
    let today_secs = app.state.day_log.get(&today_key(now)).copied().unwrap_or(0);
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));

    egui::Panel::top("ammolite_top_strip")
        .exact_size(h)
        .frame(egui::Frame::NONE.fill(p.bg))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let left = rect.left() + SIDE_INSET;
            let buttons_left = rect.right() - window::BUTTONS_WIDTH;
            let settings_width = widgets::text_button_width(ui, "Settings");
            let settings_rect = if two_row {
                Rect::from_min_size(
                    Pos2::new(
                        rect.right() - SIDE_INSET - settings_width,
                        rect.top() + ROW_HEIGHT,
                    ),
                    Vec2::new(settings_width, ROW_HEIGHT),
                )
            } else {
                Rect::from_min_size(
                    Pos2::new(buttons_left - SETTINGS_GAP - settings_width, rect.top()),
                    Vec2::new(settings_width, ROW_HEIGHT),
                )
            };

            let painter = ui.painter().clone();
            let wordmark =
                painter.layout_no_wrap("Ammolite".to_owned(), font(Weight::Semibold, 17.0), p.ink);
            let focus = focus_line(ui, today_secs, p);
            let (wordmark_center, focus_left, focus_y) = if two_row {
                (
                    Pos2::new(left, rect.top() + ROW_HEIGHT * 0.5),
                    left,
                    rect.top() + ROW_HEIGHT * 1.5,
                )
            } else {
                (
                    Pos2::new(left, rect.center().y),
                    left + wordmark.size().x + FOCUS_GAP,
                    rect.center().y,
                )
            };
            let wordmark_rect = Align2::LEFT_CENTER.anchor_size(wordmark_center, wordmark.size());
            painter.galley(wordmark_rect.min, wordmark, p.ink);
            let focus_rect =
                Align2::LEFT_CENTER.anchor_size(Pos2::new(focus_left, focus_y), focus.size());
            painter.galley(focus_rect.min, focus, p.ink_muted);

            let mut button_ui = ui.new_child(
                UiBuilder::new()
                    .id_salt("top_strip_settings")
                    .max_rect(settings_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let focused = app.focus == Focus::Settings;
            let response =
                widgets::text_button(&mut button_ui, "Settings", p.ink, focused, true, p);
            if response.clicked() {
                if app.view == View::Settings {
                    app.focus = Focus::SettingsBack;
                    app.reveal_pending = true;
                } else {
                    app.open_settings(now);
                }
            }

            let buttons_row = Rect::from_min_size(rect.min, Vec2::new(rect.width(), ROW_HEIGHT));
            window::window_buttons(ui, buttons_row, p);

            ui.painter().line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom() - 0.5),
                    Pos2::new(rect.right(), rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, p.line),
            );

            if two_row {
                let row1 = Rect::from_min_max(
                    rect.left_top(),
                    Pos2::new(rect.right(), rect.top() + ROW_HEIGHT),
                );
                drag(
                    ui,
                    Rect::from_min_max(row1.min, Pos2::new(buttons_left, row1.bottom())),
                    0,
                    maximized,
                );
                let row2 = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + ROW_HEIGHT),
                    rect.right_bottom(),
                );
                drag(
                    ui,
                    Rect::from_min_max(row2.min, Pos2::new(settings_rect.left(), row2.bottom())),
                    1,
                    maximized,
                );
                drag(
                    ui,
                    Rect::from_min_max(Pos2::new(settings_rect.right(), row2.top()), row2.max),
                    2,
                    maximized,
                );
            } else {
                drag(
                    ui,
                    Rect::from_min_max(rect.min, Pos2::new(settings_rect.left(), rect.bottom())),
                    0,
                    maximized,
                );
                drag(
                    ui,
                    Rect::from_min_max(
                        Pos2::new(settings_rect.right(), rect.top()),
                        Pos2::new(buttons_left, rect.bottom()),
                    ),
                    1,
                    maximized,
                );
            }
        });
}

#[cfg(test)]
mod tests {
    use super::height;

    #[test]
    fn strip_height_switches_at_six_hundred_pixels() {
        assert_eq!(height(599.0), 88.0);
        assert_eq!(height(600.0), 44.0);
        assert_eq!(height(430.0), 88.0);
        assert_eq!(height(1200.0), 44.0);
    }
}
