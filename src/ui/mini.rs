use egui::{Align, Frame, Layout, Margin, Pos2, Rect, Role, Sense, Ui, Vec2, WidgetInfo};

use crate::app::{App, Focus};
use crate::theme::Palette;
use crate::ui::{focus, widgets, window};

const MINI_CLOCK_MIN: f32 = 30.0;
const MINI_CLOCK_MAX: f32 = 96.0;
const MINI_CLOCK_BASE: f32 = 64.0;
const MINI_CLOCK_AT_MIN_WIDTH: f32 = 48.0;
const MINI_CLOCK_BASE_WIDTH: f32 = 312.0;
const MINI_CLOCK_NARROW_WIDTH: f32 = 232.0;
const MINI_CLOCK_WIDE_WIDTH: f32 = 560.0;
const CLOCK_LINE_HEIGHT: f32 = 1.2;
const MINI_GAP: f32 = 14.0;
const MINI_BREAK_GAP: f32 = 8.0;
const ROW_HEIGHT: f32 = 44.0;
const ROW_GAP: f32 = 12.0;

fn mini_clock_cap(width: f32, viewport_height: f32, take_break: bool) -> f32 {
    let width_cap = if width >= MINI_CLOCK_BASE_WIDTH {
        let grow = ((width - MINI_CLOCK_BASE_WIDTH)
            / (MINI_CLOCK_WIDE_WIDTH - MINI_CLOCK_BASE_WIDTH))
            .clamp(0.0, 1.0);
        MINI_CLOCK_BASE + (MINI_CLOCK_MAX - MINI_CLOCK_BASE) * grow
    } else {
        let grow = ((width - MINI_CLOCK_NARROW_WIDTH)
            / (MINI_CLOCK_BASE_WIDTH - MINI_CLOCK_NARROW_WIDTH))
            .clamp(0.0, 1.0);
        MINI_CLOCK_AT_MIN_WIDTH + (MINI_CLOCK_BASE - MINI_CLOCK_AT_MIN_WIDTH) * grow
    };
    let mut reserved = MINI_GAP + ROW_HEIGHT;
    if take_break {
        reserved += ROW_HEIGHT + MINI_BREAK_GAP;
    }
    let height_cap = (viewport_height - reserved) / CLOCK_LINE_HEIGHT;
    width_cap.min(height_cap).max(MINI_CLOCK_MIN)
}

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
            let clock_cap = mini_clock_cap(width, viewport_height, ctrl.take_break);
            let clock_size = widgets::fit_clock_size(ui, &clock, clock_cap, MINI_CLOCK_MIN, width);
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
    fn mini_clock_scales_and_fits_window_sizes() {
        use super::mini_clock_cap;

        assert_eq!(mini_clock_cap(312.0, 198.0, false), 64.0);
        assert_eq!(mini_clock_cap(312.0, 198.0, true), 64.0);
        assert_eq!(mini_clock_cap(232.0, 158.0, false), 48.0);
        assert!((mini_clock_cap(232.0, 158.0, true) - 40.0).abs() < 0.01);
        assert_eq!(mini_clock_cap(560.0, 400.0, true), 96.0);
        assert_eq!(mini_clock_cap(900.0, 900.0, false), 96.0);
        assert_eq!(mini_clock_cap(232.0, 120.0, true), 30.0);

        let ctx = egui::Context::default();
        theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            egui::Area::new(egui::Id::unique("mini-clock-test")).show(ctx, |ui| {
                let cap = mini_clock_cap(232.0, 158.0, true);
                let fitted = widgets::fit_clock_size(ui, "25:00", cap, MINI_CLOCK_MIN, 232.0);
                let layout = widgets::TabularClock::layout(
                    ui.painter(),
                    "25:00",
                    fitted,
                    egui::Color32::WHITE,
                );
                assert!(layout.size.x <= 232.0);
                assert!(
                    layout.size.y + MINI_GAP + ROW_HEIGHT + MINI_BREAK_GAP + ROW_HEIGHT <= 158.0,
                    "clock height {} at fitted size {}",
                    layout.size.y,
                    fitted
                );
            });
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn mini_resize_edges_emit_begin_resize() {
        use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, ViewportCommand};

        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(340.0, 220.0));
        let dir =
            std::env::temp_dir().join(format!("ammolite-mini-resize-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let run = |frames: Vec<Vec<Event>>| {
            let ctx = egui::Context::default();
            theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
            let mut app = App::new(crate::model::Store::from_dir(dir.clone()), 1_700_000_000);
            app.mini = true;
            app.focus = Focus::MiniPrimary;
            let mut all = vec![Vec::new()];
            all.extend(frames);
            let mut commands = Vec::new();
            for events in all {
                let input = RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                };
                let output = ctx.run_ui(input, |ui| {
                    crate::ui::frame(ui, &mut app, 1_700_000_000);
                });
                if let Some(viewport) = output.viewport_output.get(&egui::ViewportId::ROOT) {
                    commands.extend(viewport.commands.iter().cloned());
                }
                output.drop_without_applying_deltas();
            }
            commands
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let drag_frames = |from: Pos2, to: Pos2| {
            vec![
                vec![Event::PointerMoved(from)],
                vec![button(from, true)],
                vec![Event::PointerMoved(from.lerp(to, 0.5))],
                vec![Event::PointerMoved(to)],
                vec![button(to, false)],
            ]
        };

        let resize = run(drag_frames(
            Pos2::new(338.0, 218.0),
            Pos2::new(300.0, 200.0),
        ));
        assert!(
            resize.contains(&ViewportCommand::BeginResize(
                egui::ResizeDirection::SouthEast
            )),
            "{resize:?}"
        );
        assert!(!resize.contains(&ViewportCommand::StartDrag), "{resize:?}");

        let background = run(drag_frames(Pos2::new(30.0, 100.0), Pos2::new(70.0, 130.0)));
        assert!(
            background.contains(&ViewportCommand::StartDrag),
            "{background:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
