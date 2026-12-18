use egui::emath::TSTransform;
use egui::scroll_area::ScrollBarVisibility;
use egui::text::LayoutJob;
use egui::{
    Align, Context, CornerRadius, Frame, Id, Label, Layout, Margin, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};

use crate::app::{App, Focus};
use crate::model::Theme;
use crate::motion;
use crate::theme::{font, mono, Palette, Weight};
use crate::ui::widgets;

const SETTINGS_MAX_WIDTH: f32 = 560.0;
const TRACK_HEIGHT: f32 = 48.0;
const CELL_HEIGHT: f32 = 44.0;

pub fn column_layout(available: f32, window_width: f32) -> (f32, f32) {
    if window_width < super::BREAKPOINT {
        (available, 0.0)
    } else {
        let column = available.min(SETTINGS_MAX_WIDTH);
        let pad = ((available - column) * 0.5).max(0.0);
        (column, pad)
    }
}

fn entry_id() -> Id {
    Id::unique("ammolite_settings_entry")
}

pub(crate) fn clear_entry(ctx: &Context) {
    ctx.data_mut(|data| data.remove::<f64>(entry_id()));
}

pub fn settings(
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
    let reduced = motion::reduced(&ctx);
    let time = ctx.input(|i| i.time);
    let progress = if reduced {
        1.0
    } else {
        let id = entry_id();
        let start = ctx
            .data(|data| data.get_temp::<f64>(id))
            .unwrap_or_else(|| {
                ctx.data_mut(|data| data.insert_temp(id, time));
                time
            });
        motion::progress(start, time, motion::SLOW, reduced)
    };
    if progress < 1.0 {
        ctx.request_repaint();
    }

    if progress < 1.0 {
        let offset = (1.0 - progress) * 10.0;
        ui.with_visual_transform(
            TSTransform::from_translation(Vec2::new(offset, 0.0)),
            |ui| settings_scroll(ui, app, now, window_width, p, progress),
        );
    } else {
        settings_scroll(ui, app, now, window_width, p, progress);
    }
}

fn settings_scroll(
    ui: &mut Ui,
    app: &mut App,
    now: i64,
    window_width: f32,
    p: &Palette,
    progress: f32,
) {
    ScrollArea::vertical()
        .id_salt("settings_scroll")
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
    header(ui, app, width, p);
    rule(ui, width, p);
    section(ui, "Appearance", p, |ui| {
        field(
            ui,
            "Theme",
            "Warm paper for daylight, dim room for night.",
            p,
        );
        appearance_track(ui, app, width, p);
    });
    rule(ui, width, p);
    section(ui, "Motion", p, |ui| {
        field(
            ui,
            "Motion",
            "Short transitions that explain state changes. Reduced switches instantly.",
            p,
        );
        motion_track(ui, app, width, p);
    });
    rule(ui, width, p);
    section(ui, "Data", p, |ui| {
        field(
            ui,
            "Save location",
            "Tasks, timer and settings are saved in state.json in this folder.",
            p,
        );
        save_location(ui, app, now, width, p);
    });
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
    let focused = app.focus == Focus::SettingsBack;
    let mut back_rect = None;
    let mut back_clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(width, 48.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(Label::new(
                RichText::new("Settings")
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
        app.close_settings();
    }
}

fn rule(ui: &mut Ui, width: f32, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.line);
}

fn section(ui: &mut Ui, title: &str, p: &Palette, add_contents: impl FnOnce(&mut Ui)) {
    ui.add_space(20.0);
    ui.add(Label::new(
        RichText::new(title)
            .font(font(Weight::Semibold, 16.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    add_contents(ui);
    ui.add_space(20.0);
}

fn field(ui: &mut Ui, label: &str, description: &str, p: &Palette) {
    ui.add(Label::new(
        RichText::new(label)
            .font(font(Weight::Medium, 15.0))
            .color(p.ink),
    ));
    ui.add_space(2.0);
    ui.add(
        Label::new(
            RichText::new(description)
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(12.0);
}

fn segmented_track(
    ui: &mut Ui,
    width: f32,
    options: [(&str, bool); 2],
    focused: bool,
    p: &Palette,
) -> (Rect, Option<usize>) {
    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(width, TRACK_HEIGHT), Sense::hover());
    let painter = ui.painter();
    let radius = CornerRadius::same(6);
    painter.rect_stroke(
        track_rect,
        radius,
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );
    if focused {
        widgets::focus_ring(painter, track_rect, 6, p);
    }
    let cells = Rect::from_min_size(
        Pos2::new(track_rect.left() + 2.0, track_rect.top() + 2.0),
        Vec2::new(track_rect.width() - 4.0, CELL_HEIGHT),
    );
    let cell_width = cells.width() / 2.0;
    let mut chosen = None;
    for (index, (label, active)) in options.into_iter().enumerate() {
        let cell_rect = Rect::from_min_size(
            Pos2::new(cells.left() + cell_width * index as f32, cells.top()),
            Vec2::new(cell_width, CELL_HEIGHT),
        );
        let mut cell_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(cell_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let response =
            widgets::segment_sized(&mut cell_ui, label, cell_width, active, false, true, p);
        if response.clicked() {
            chosen = Some(index);
        }
    }
    (track_rect, chosen)
}

fn appearance_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let focused = app.focus == Focus::SettingsTheme;
    let (rect, chosen) = segmented_track(
        ui,
        width,
        [
            ("Light", app.state.settings.theme == Theme::Light),
            ("Dark", app.state.settings.theme == Theme::Dark),
        ],
        focused,
        p,
    );
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_theme(if index == 0 {
            Theme::Light
        } else {
            Theme::Dark
        });
        app.focus = Focus::SettingsTheme;
    }
}

fn motion_track(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let reduced = app.state.settings.reduced_motion;
    let focused = app.focus == Focus::SettingsMotion;
    let (rect, chosen) = segmented_track(
        ui,
        width,
        [("Full", !reduced), ("Reduced", reduced)],
        focused,
        p,
    );
    if focused {
        app.reveal_focus(ui, rect);
    }
    if let Some(index) = chosen {
        app.set_reduced_motion(index == 1);
        app.focus = Focus::SettingsMotion;
    }
}

fn save_location(ui: &mut Ui, app: &mut App, now: i64, width: f32, p: &Palette) {
    let path = app.save_path();
    Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width((width - 24.0).max(0.0));
            let mut job = LayoutJob::simple(path, mono(Weight::Medium, 12.5), p.ink, f32::INFINITY);
            job.wrap.break_anywhere = true;
            ui.add(Label::new(job).wrap());
        });
    ui.add_space(12.0);
    let focused = app.focus == Focus::SettingsCopy;
    let label = if app.copy_feedback(now) {
        "Copied"
    } else {
        "Copy path"
    };
    let button_width = {
        let galley = ui.painter().layout_no_wrap(
            "Copy path".to_owned(),
            font(Weight::Semibold, 14.0),
            p.ink,
        );
        (galley.size().x + 36.0).max(88.0)
    };
    let mut button_rect = Rect::NOTHING;
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(button_width, 44.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            let response = widgets::button(ui, label, widgets::Kind::Secondary, focused, true, p);
            button_rect = response.rect;
            clicked = response.clicked();
        },
    );
    if focused {
        app.reveal_focus(ui, button_rect);
    }
    if clicked {
        app.copy_path(ui.ctx(), now);
        app.focus = Focus::SettingsCopy;
    }
}

#[cfg(test)]
mod tests {
    use super::column_layout;

    #[test]
    fn column_layout_centers_capped_column_at_breakpoint_and_above() {
        assert_eq!(column_layout(400.0, 779.0), (400.0, 0.0));
        assert_eq!(column_layout(700.0, 780.0), (560.0, 70.0));
        assert_eq!(column_layout(400.0, 780.0), (400.0, 0.0));
        assert_eq!(column_layout(900.0, 1000.0), (560.0, 170.0));
    }
}
