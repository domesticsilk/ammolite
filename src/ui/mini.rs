use egui::{Align, Frame, Layout, Margin, Pos2, Rect, Role, Sense, Ui, Vec2, WidgetInfo};

use crate::app::{App, Focus};
use crate::theme::Palette;
use crate::ui::{focus, widgets, window};

const MINI_CLOCK_MAX: f32 = 64.0;
const MINI_CLOCK_MIN: f32 = 30.0;
const MINI_GAP: f32 = 14.0;
const MINI_BREAK_GAP: f32 = 8.0;
const ROW_HEIGHT: f32 = 44.0;
const ROW_GAP: f32 = 12.0;

pub fn mini(ui: &mut Ui, app: &mut App, now: i64, p: &Palette) {
    let ctx = ui.ctx().clone();
    window::drag_background(ui, ctx.content_rect(), ui.make_persistent_id("mini_drag"));
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(p.bg).inner_margin(Margin {
            left: 14,
            right: 14,
            top: 10,
            bottom: 12,
        }))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = ui.available_width();
            let viewport_height = ui.available_height();
            let clock = focus::clock_text(app, now);
            let label = focus::clock_label(app, now);
            let ctrl = focus::controls(app, now);
            let clock_size =
                widgets::fit_clock_size(ui, &clock, MINI_CLOCK_MAX, MINI_CLOCK_MIN, width);
            let clock_layout =
                widgets::TabularClock::layout(ui.painter(), &clock, clock_size, p.ink);
            let mut content_height = clock_layout.size.y + MINI_GAP + ROW_HEIGHT;
            if ctrl.take_break {
                content_height += ROW_HEIGHT + MINI_BREAK_GAP;
            }
            ui.add_space(((viewport_height - content_height) * 0.5).max(0.0));

            let (clock_rect, clock_resp) =
                ui.allocate_exact_size(Vec2::new(width, clock_layout.size.y), Sense::hover());
            clock_layout.paint(
                ui.painter(),
                Pos2::new(
                    clock_rect.center().x - clock_layout.size.x / 2.0,
                    clock_rect.top(),
                ),
                p.ink,
            );
            clock_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));

            ui.add_space(MINI_GAP);

            if ctrl.take_break {
                let focused = app.focus == Focus::MiniBreak;
                let break_width =
                    widgets::button_width(ui, "Take a break", widgets::Kind::Secondary);
                let mut clicked = false;
                let mut button_rect = Rect::NOTHING;
                ui.vertical_centered(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(break_width, ROW_HEIGHT),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            let response = widgets::button(
                                ui,
                                "Take a break",
                                widgets::Kind::Secondary,
                                true,
                                p,
                            );
                            button_rect = response.rect;
                            clicked = response.clicked();
                        },
                    );
                });
                if clicked {
                    app.take_break(now);
                    app.focus = Focus::MiniPrimary;
                }
                if focused {
                    app.reveal_focus(ui, button_rect);
                }
                ui.add_space(MINI_BREAK_GAP);
            }

            let mut row_width =
                widgets::button_width(ui, ctrl.primary_label, widgets::Kind::Primary);
            if let Some(label) = ctrl.secondary_label {
                row_width += ROW_GAP + widgets::button_width(ui, label, widgets::Kind::Secondary);
            }
            let primary_focused = app.focus == Focus::MiniPrimary;
            let secondary_focused = app.focus == Focus::MiniSecondary;
            let mut primary_clicked = false;
            let mut secondary_clicked = false;
            let mut primary_rect = Rect::NOTHING;
            let mut secondary_rect = Rect::NOTHING;
            ui.vertical_centered(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(row_width, ROW_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = ROW_GAP;
                        let primary = widgets::button(
                            ui,
                            ctrl.primary_label,
                            widgets::Kind::Primary,
                            ctrl.primary_enabled,
                            p,
                        );
                        let primary = if ctrl.primary_enabled {
                            primary
                        } else {
                            primary.on_disabled_hover_text(focus::DISABLED_TOOLTIP)
                        };
                        primary_rect = primary.rect;
                        primary_clicked = primary.clicked();
                        if let Some(label) = ctrl.secondary_label {
                            let secondary =
                                widgets::button(ui, label, widgets::Kind::Secondary, true, p);
                            secondary_rect = secondary.rect;
                            secondary_clicked = secondary.clicked();
                        }
                    },
                );
            });
            if primary_clicked {
                app.toggle_primary(now);
                app.focus = Focus::MiniPrimary;
            }
            if primary_focused {
                app.reveal_focus(ui, primary_rect);
            }
            if secondary_clicked {
                app.stop_timer(now);
                app.focus = Focus::MiniPrimary;
            }
            if secondary_focused {
                app.reveal_focus(ui, secondary_rect);
            }
        });

    let exit_rect = widgets::overlay_exit_rect(ctx.content_rect());
    let exit_focused = app.focus == Focus::MiniExit;
    let mut exit_clicked = false;
    egui::Area::new(egui::Id::unique("mini_exit"))
        .order(egui::Order::Foreground)
        .fixed_pos(exit_rect.min)
        .show(&ctx, |ui| {
            exit_clicked =
                widgets::overlay_exit(ui, exit_rect, "Exit mini mode", exit_focused, p).clicked();
        });
    if exit_clicked {
        app.exit_mini(&ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    #[test]
    fn mini_clock_and_break_row_fit_fixed_window() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            egui::Area::new(egui::Id::unique("mini-clock-test")).show(ctx, |ui| {
                let fitted = widgets::fit_clock_size(
                    ui,
                    "25:00",
                    MINI_CLOCK_MAX,
                    MINI_CLOCK_MIN,
                    340.0 - 28.0,
                );
                assert_eq!(fitted, 64.0);
                let layout = widgets::TabularClock::layout(
                    ui.painter(),
                    "25:00",
                    fitted,
                    egui::Color32::WHITE,
                );
                assert!(
                    layout.size.y + MINI_GAP + 44.0 + MINI_BREAK_GAP + 44.0 <= 220.0 - 10.0 - 12.0
                );
            });
        });
        output.drop_without_applying_deltas();
    }
}
