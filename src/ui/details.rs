use std::sync::Arc;

use egui::scroll_area::ScrollBarVisibility;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Align2, Frame, Galley, Label, Layout, Margin, Pos2, RichText, ScrollArea, Sense, Stroke,
    TextEdit, Ui, Vec2,
};

use crate::app::{details_item_id, details_notes_id, App, Focus};
use crate::theme::{font, Palette, Weight};
use crate::ui::{column_layout, view_entry, widgets};

pub fn details_view(
    ui: &mut Ui,
    app: &mut App,
    _now: i64,
    available_width: f32,
    window_width: f32,
    p: &Palette,
) {
    if available_width <= 0.0 {
        return;
    }
    let progress = view_entry(ui.ctx(), "details");
    crate::ui::view_entry_transform(ui, progress, |ui| {
        details_scroll(ui, app, window_width, p, progress)
    });
}

fn details_scroll(ui: &mut Ui, app: &mut App, window_width: f32, p: &Palette, progress: f32) {
    ScrollArea::vertical()
        .id_salt("details_scroll")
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
                        details_content(ui, app, column_width, p);
                    });
                });
            } else {
                ui.set_width(column_width);
                details_content(ui, app, column_width, p);
            }
        });
}

fn details_content(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let Some(task) = app
        .selected_open()
        .and_then(|id| app.state.tasks.iter().find(|task| task.id == id))
        .cloned()
    else {
        header(ui, app, width, p);
        ui.add_space(16.0);
        ui.add(
            Label::new(
                RichText::new("This task is no longer open.")
                    .font(font(Weight::Medium, 14.0))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
        return;
    };
    header(ui, app, width, p);
    ui.add_space(14.0);
    ui.add(
        Label::new(
            RichText::new(&task.title)
                .font(font(Weight::Semibold, 20.0))
                .color(p.ink),
        )
        .wrap(),
    );
    ui.add_space(6.0);
    let progress = if task.checklist.is_empty() {
        "No checklist items yet".to_owned()
    } else {
        let done = task.checklist.iter().filter(|item| item.done).count();
        format!("{done} of {} checklist items done", task.checklist.len())
    };
    ui.add(
        Label::new(
            RichText::new(progress)
                .font(font(Weight::Medium, 12.5))
                .color(p.ink_muted),
        )
        .wrap(),
    );

    let locked = app.timer_active();
    if locked {
        ui.add_space(10.0);
        Frame::NONE
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(2)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width((width - 24.0).max(0.0));
                ui.add(
                    Label::new(
                        RichText::new("Timer running. Stop it to edit notes and the checklist.")
                            .font(font(Weight::Medium, 12.5))
                            .color(p.ink_muted),
                    )
                    .wrap(),
                );
            });
    }

    ui.add_space(18.0);
    let mut notes = task.notes.clone();
    ui.allocate_ui_with_layout(
        Vec2::new(width, 24.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(Label::new(
                RichText::new("Notes")
                    .font(font(Weight::Medium, 15.0))
                    .color(p.ink),
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Label::new(
                    RichText::new(notes_count_label(notes.chars().count()))
                        .font(font(Weight::Medium, 11.5))
                        .color(p.ink_muted),
                ));
            });
        },
    );
    ui.add_space(6.0);
    let notes_response = ui.add_enabled(
        !locked,
        TextEdit::multiline(&mut notes)
            .id(details_notes_id())
            .hint_text("Context, links, next steps...")
            .font(font(Weight::Medium, 15.0))
            .text_color(p.ink)
            .frame(field_frame(p, Margin::symmetric(12, 12)))
            .desired_width(width)
            .desired_rows(5),
    );
    if notes_response.clicked() {
        app.focus = Focus::DetailsNotes;
    }
    if app.focus == Focus::DetailsNotes {
        app.reveal_focus(ui, notes_response.rect);
    }
    if notes_response.changed() && !locked {
        let clamped: String = notes.chars().take(crate::tags::MAX_NOTES_CHARS).collect();
        app.set_task_notes(task.id, clamped);
    }

    ui.add_space(18.0);
    ui.add(Label::new(
        RichText::new("Checklist")
            .font(font(Weight::Medium, 15.0))
            .color(p.ink),
    ));
    ui.add_space(6.0);
    for (index, item) in task.checklist.iter().enumerate() {
        let remove_label = "Remove";
        let remove_width = widgets::text_button_width(ui, remove_label);
        let text_width = (width - 44.0 - 4.0 - remove_width - 8.0).max(40.0);
        let line_height = ui
            .painter()
            .layout_no_wrap("Hg".to_owned(), font(Weight::Medium, 14.0), p.ink)
            .size()
            .y;
        let galley = checklist_item_galley(ui, &item.text, item.done, text_width, p);
        // Long items wrap instead of clipping; the first line stays centered on
        // the 44 px checkbox and Remove control.
        let (top_pad, row_height) = checklist_row_metrics(line_height, galley.size().y);
        let text_color = if item.done { p.ink_muted } else { p.ink };
        let mut toggled = false;
        let mut removed = false;
        ui.allocate_ui_with_layout(
            Vec2::new(width, row_height),
            Layout::left_to_right(Align::TOP),
            |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let cb = widgets::checkbox(ui, item.done, !locked, p, &item.text);
                if cb.clicked() && !locked {
                    toggled = true;
                }
                let (text_rect, _) =
                    ui.allocate_exact_size(Vec2::new(text_width, row_height), Sense::hover());
                ui.painter().galley(
                    Pos2::new(text_rect.left(), text_rect.top() + top_pad),
                    galley,
                    text_color,
                );
                if widgets::text_button(ui, remove_label, p.danger, !locked, p).clicked() && !locked
                {
                    removed = true;
                }
            },
        );
        if toggled {
            app.toggle_checklist_item(task.id, index);
        } else if removed && app.remove_checklist_item(task.id, index) {
            break;
        }
        let (line_rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
        ui.painter().rect_filled(line_rect, 0.0, p.line);
    }
    if task.checklist.len() < crate::tags::MAX_CHECKLIST_ITEMS {
        ui.add_space(8.0);
        let mut add_clicked = false;
        let mut item_rect = egui::Rect::NOTHING;
        let mut input_clicked = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let add_width = widgets::button_width(ui, "Add", widgets::Kind::Secondary);
            let field_width = checklist_add_field_width(ui.available_width(), add_width);
            let response = ui.add_enabled(
                !locked,
                TextEdit::singleline(&mut app.details_input)
                    .id(details_item_id())
                    .hint_text("Add checklist item")
                    .font(font(Weight::Medium, 15.0))
                    .text_color(p.ink)
                    .align(Align2::LEFT_CENTER)
                    .frame(field_frame(p, Margin::symmetric(10, 11)))
                    .desired_width(field_width)
                    .min_size(Vec2::new(field_width, 44.0)),
            );
            item_rect = response.rect;
            input_clicked = response.clicked();
            let enabled = !locked && !app.details_input.trim().is_empty();
            let add = widgets::button(ui, "Add", widgets::Kind::Secondary, enabled, p);
            if app.focus == Focus::DetailsAdd {
                app.reveal_focus(ui, add.rect);
            }
            add_clicked = add.clicked() && enabled;
        });
        if input_clicked {
            app.focus = Focus::DetailsNewItem;
        }
        if app.focus == Focus::DetailsNewItem {
            app.reveal_focus(ui, item_rect);
        }
        if add_clicked {
            let text = std::mem::take(&mut app.details_input);
            if !app.add_checklist_item(task.id, &text) {
                app.details_input = text;
            }
            app.focus = Focus::DetailsAdd;
        }
    } else {
        ui.add_space(8.0);
        ui.add(
            Label::new(
                RichText::new("Checklist is full (20 items).")
                    .font(font(Weight::Medium, 12.5))
                    .color(p.ink_muted),
            )
            .wrap(),
        );
    }

    ui.add_space(20.0);
    ui.add(
        Label::new(
            RichText::new("Esc returns to the tasks. Tab moves between back, notes and checklist.")
                .font(font(Weight::Medium, 12.0))
                .color(p.ink_muted),
        )
        .wrap(),
    );
    ui.add_space(20.0);
}

fn field_frame(p: &Palette, margin: Margin) -> Frame {
    Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(2)
        .inner_margin(margin)
}

fn notes_count_label(chars: usize) -> String {
    format!(
        "{} / {} characters",
        chars.min(crate::tags::MAX_NOTES_CHARS),
        crate::tags::MAX_NOTES_CHARS
    )
}

fn checklist_add_field_width(available: f32, add_width: f32) -> f32 {
    (available - add_width - 8.0).max(80.0)
}

fn checklist_row_metrics(line_height: f32, text_height: f32) -> (f32, f32) {
    let top_pad = ((44.0 - line_height) / 2.0).max(0.0);
    let row_height = (top_pad + text_height + 8.0).max(44.0);
    (top_pad, row_height)
}

fn checklist_item_galley(ui: &Ui, text: &str, done: bool, width: f32, p: &Palette) -> Arc<Galley> {
    let color = if done { p.ink_muted } else { p.ink };
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id: font(Weight::Medium, 14.0),
            color,
            strikethrough: if done {
                Stroke::new(1.0, color)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        },
    );
    job.wrap.max_width = width.max(1.0);
    ui.painter().layout_job(job)
}

fn header(ui: &mut Ui, app: &mut App, width: f32, p: &Palette) {
    let focused = app.focus == Focus::DetailsBack;
    let mut back_rect = None;
    let mut back_clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(width, 48.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(Label::new(
                RichText::new("Task details")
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
        app.close_task_details();
    }
}

#[cfg(test)]
mod tests {
    use super::{checklist_add_field_width, checklist_row_metrics, notes_count_label};

    #[test]
    fn notes_counter_shows_used_and_clamps_at_the_limit() {
        assert_eq!(notes_count_label(0), "0 / 2000 characters");
        assert_eq!(notes_count_label(124), "124 / 2000 characters");
        assert_eq!(notes_count_label(2000), "2000 / 2000 characters");
        assert_eq!(notes_count_label(2400), "2000 / 2000 characters");
    }

    #[test]
    fn checklist_add_field_fills_the_row_minus_the_button_and_gap() {
        for available in [320.0, 390.0, 560.0] {
            let width = checklist_add_field_width(available, 88.0);
            assert!(width > 0.0);
            assert_eq!(available - width - 88.0, 8.0);
        }
        assert_eq!(checklist_add_field_width(100.0, 88.0), 80.0);
    }

    #[test]
    fn checklist_rows_keep_44px_minimum_and_grow_for_wrapped_text() {
        let (pad, single) = checklist_row_metrics(18.0, 18.0);
        assert_eq!(pad, 13.0);
        assert_eq!(single, 44.0);
        let (pad, wrapped) = checklist_row_metrics(18.0, 88.0);
        assert_eq!(pad, 13.0);
        assert_eq!(wrapped, 109.0);
        let (pad, tall_font) = checklist_row_metrics(48.0, 48.0);
        assert_eq!(pad, 0.0);
        assert_eq!(tall_font, 56.0);
    }
}
