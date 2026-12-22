use egui::emath::vec2;
use egui::{
    Color32, CornerRadius, CursorIcon, Painter, PointerButton, Pos2, Rect, ResizeDirection, Role,
    Sense, Stroke, StrokeKind, Ui, Vec2, ViewportCommand, WidgetInfo,
};

use crate::motion;
use crate::theme::{contrast, Palette};
use crate::ui::widgets;

pub const BUTTON_SIZE: f32 = 44.0;
pub const BUTTONS_WIDTH: f32 = BUTTON_SIZE * 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAction {
    Minimize,
    Maximize,
    Close,
}

pub fn window_command(action: WindowAction, maximized: bool) -> ViewportCommand {
    match action {
        WindowAction::Minimize => ViewportCommand::Minimized(true),
        WindowAction::Maximize => ViewportCommand::Maximized(!maximized),
        WindowAction::Close => ViewportCommand::Close,
    }
}

fn fill_states(action: WindowAction, p: &Palette) -> (Color32, Color32, Color32) {
    match action {
        WindowAction::Close => (p.bg, p.danger, widgets::mix(p.danger, p.ink, 0.18)),
        WindowAction::Minimize | WindowAction::Maximize => {
            (p.bg, p.surface, widgets::mix(p.surface, p.ink, 0.18))
        }
    }
}

pub(crate) fn effective_fill(
    action: WindowAction,
    hover_t: f32,
    press_t: f32,
    p: &Palette,
) -> Color32 {
    let (rest, hover, press) = fill_states(action, p);
    motion::mix_state(rest, hover, press, hover_t, press_t)
}

pub(crate) fn glyph_color(
    action: WindowAction,
    hover_t: f32,
    press_t: f32,
    p: &Palette,
) -> Color32 {
    let fill = effective_fill(action, hover_t, press_t, p);
    if action == WindowAction::Close && contrast(p.on_accent, fill) > contrast(p.ink, fill) {
        p.on_accent
    } else {
        p.ink
    }
}

fn label(action: WindowAction, maximized: bool) -> &'static str {
    match action {
        WindowAction::Minimize => "Minimize",
        WindowAction::Maximize if maximized => "Restore",
        WindowAction::Maximize => "Maximize",
        WindowAction::Close => "Close window",
    }
}

fn paint_glyph(
    painter: &Painter,
    action: WindowAction,
    maximized: bool,
    center: Pos2,
    color: Color32,
    fill: Color32,
) {
    let stroke = Stroke::new(1.5, color);
    match action {
        WindowAction::Minimize => {
            painter.line_segment([center + vec2(-5.0, 0.0), center + vec2(5.0, 0.0)], stroke);
        }
        WindowAction::Maximize if !maximized => {
            let rect = Rect::from_center_size(center, Vec2::splat(10.0));
            painter.rect_stroke(rect, CornerRadius::ZERO, stroke, StrokeKind::Inside);
        }
        WindowAction::Maximize => {
            let back = Rect::from_center_size(center + vec2(1.5, -1.5), Vec2::splat(8.0));
            let front = Rect::from_center_size(center + vec2(-1.5, 1.5), Vec2::splat(8.0));
            painter.rect_stroke(back, CornerRadius::ZERO, stroke, StrokeKind::Inside);
            painter.rect_filled(front, CornerRadius::ZERO, fill);
            painter.rect_stroke(front, CornerRadius::ZERO, stroke, StrokeKind::Inside);
        }
        WindowAction::Close => {
            painter.line_segment([center + vec2(-5.0, -5.0), center + vec2(5.0, 5.0)], stroke);
            painter.line_segment([center + vec2(5.0, -5.0), center + vec2(-5.0, 5.0)], stroke);
        }
    }
}

fn button(ui: &mut Ui, rect: Rect, index: u8, action: WindowAction, maximized: bool, p: &Palette) {
    let id = ui.scope_id().with(("window_button", index));
    let response = ui.interact(rect, id, Sense::CLICK);
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let (hover_t, press_t) = widgets::state_times(ui.ctx(), response.id, hovered, pressed);
    let fill = effective_fill(action, hover_t, press_t, p);
    let glyph = glyph_color(action, hover_t, press_t, p);
    let shift = press_t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, fill);
    paint_glyph(
        painter,
        action,
        maximized,
        rect.center() + vec2(0.0, shift),
        glyph,
        fill,
    );
    let text = label(action, maximized);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        ui.ctx()
            .send_viewport_cmd(window_command(action, maximized));
    }
}

/// Paints the three window controls flush to the right edge of `area`.
/// `area` is the 44 px title row; buttons are pointer/AccessKit targets only.
pub fn window_buttons(ui: &mut Ui, area: Rect, p: &Palette) {
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    let actions = [
        WindowAction::Minimize,
        WindowAction::Maximize,
        WindowAction::Close,
    ];
    for (index, action) in actions.into_iter().enumerate() {
        let x = area.right() - BUTTON_SIZE * (3.0 - index as f32);
        let rect = Rect::from_min_size(Pos2::new(x, area.top()), Vec2::splat(BUTTON_SIZE));
        button(ui, rect, index as u8, action, maximized, p);
    }
}

pub fn drag_background(ui: &mut Ui, rect: Rect, id: egui::Id) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let response = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
    if response.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// Invisible hit strips on the window edges and corners. Registered last on the
/// root layer so they win pointer hits without blocking clicks beyond their rects.
pub fn resize_edges(ui: &mut Ui, _p: &Palette) {
    let ctx = ui.ctx().clone();
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let rect = ctx.content_rect();
    const EDGE: f32 = 5.0;
    const CORNER: f32 = 10.0;
    let zones: [(Rect, ResizeDirection, CursorIcon); 8] = [
        (
            Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + EDGE)),
            ResizeDirection::North,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - EDGE),
                rect.right_bottom(),
            ),
            ResizeDirection::South,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                rect.left_top(),
                Pos2::new(rect.left() + EDGE, rect.bottom()),
            ),
            ResizeDirection::West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(
                Pos2::new(rect.right() - EDGE, rect.top()),
                rect.right_bottom(),
            ),
            ResizeDirection::East,
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(
                rect.left_top(),
                Pos2::new(rect.left() + CORNER, rect.top() + CORNER),
            ),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(
                Pos2::new(rect.right() - CORNER, rect.top()),
                Pos2::new(rect.right(), rect.top() + CORNER),
            ),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - CORNER),
                Pos2::new(rect.left() + CORNER, rect.bottom()),
            ),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(
                Pos2::new(rect.right() - CORNER, rect.bottom() - CORNER),
                rect.right_bottom(),
            ),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeNwSe,
        ),
    ];
    for (index, (zone, direction, cursor)) in zones.into_iter().enumerate() {
        let response = ui.interact(
            zone,
            ui.scope_id().with(("resize_edge", index)),
            Sense::DRAG,
        );
        let response = response.on_hover_cursor(cursor);
        if response.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Theme;
    use crate::theme::palette;

    const SAMPLES: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

    #[test]
    fn window_command_maps_actions_and_maximized_state() {
        assert_eq!(
            window_command(WindowAction::Minimize, false),
            ViewportCommand::Minimized(true)
        );
        assert_eq!(
            window_command(WindowAction::Minimize, true),
            ViewportCommand::Minimized(true)
        );
        assert_eq!(
            window_command(WindowAction::Maximize, false),
            ViewportCommand::Maximized(true)
        );
        assert_eq!(
            window_command(WindowAction::Maximize, true),
            ViewportCommand::Maximized(false)
        );
        assert_eq!(
            window_command(WindowAction::Close, false),
            ViewportCommand::Close
        );
        assert_eq!(
            window_command(WindowAction::Close, true),
            ViewportCommand::Close
        );
    }

    #[test]
    fn window_glyphs_keep_contrast_across_interpolated_states() {
        for theme in Theme::ALL {
            let p = palette(theme);
            for hover_t in SAMPLES {
                for press_t in SAMPLES {
                    for action in [
                        WindowAction::Minimize,
                        WindowAction::Maximize,
                        WindowAction::Close,
                    ] {
                        let bg = effective_fill(action, hover_t, press_t, &p);
                        let glyph = glyph_color(action, hover_t, press_t, &p);
                        let ratio = contrast(glyph, bg);
                        assert!(
                            ratio >= 3.0,
                            "{theme:?} {action:?} {hover_t}/{press_t}: {ratio:.2}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn drag_background_starts_window_drag_but_not_click() {
        use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, ViewportId};

        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(340.0, 220.0));
        let run = |frames: Vec<Vec<Event>>| {
            let ctx = egui::Context::default();
            let mut commands = Vec::new();
            for events in frames {
                let input = RawInput {
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                };
                let output = ctx.run_ui(input, |ui| {
                    drag_background(ui, rect, ui.scope_id().with("drag-bg"));
                });
                if let Some(viewport) = output.viewport_output.get(&ViewportId::ROOT) {
                    commands.extend(viewport.commands.iter().cloned());
                }
                output.drop_without_applying_deltas();
            }
            commands
        };
        let from = Pos2::new(100.0, 100.0);
        let to = Pos2::new(140.0, 100.0);
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let click = run(vec![
            vec![Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![button(from, false)],
        ]);
        assert!(!click.contains(&ViewportCommand::StartDrag));
        let drag = run(vec![
            vec![Event::PointerMoved(from)],
            vec![button(from, true)],
            vec![Event::PointerMoved(from.lerp(to, 0.5))],
            vec![Event::PointerMoved(to)],
            vec![button(to, false)],
        ]);
        assert!(drag.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn drag_on_focus_or_mini_button_does_not_start_window_drag() {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;

        use egui::{
            Event, Frame, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, ViewportId,
        };

        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(340.0, 220.0));
        let p = palette(Theme::Light);
        let run = |enabled: bool, frames: Vec<Vec<Event>>| {
            let ctx = egui::Context::default();
            let clicked = Rc::new(Cell::new(false));
            let button_rect = Rc::new(RefCell::new(Rect::NOTHING));
            let mut commands = Vec::new();
            let mut all_frames: Vec<Vec<Event>> = vec![Vec::new()];
            all_frames.extend(frames);
            for events in all_frames {
                let input = RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                };
                let clicked_frame = Rc::clone(&clicked);
                let rect_frame = Rc::clone(&button_rect);
                let output = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(Frame::NONE)
                        .show(ui, |ui| {
                            drag_background(ui, screen, ui.make_persistent_id("drag-bg"));
                            let response =
                                widgets::button(ui, "Pause", widgets::Kind::Primary, enabled, &p);
                            *rect_frame.borrow_mut() = response.rect;
                            if response.clicked() {
                                clicked_frame.set(true);
                            }
                        });
                });
                if let Some(viewport) = output.viewport_output.get(&ViewportId::ROOT) {
                    commands.extend(viewport.commands.iter().cloned());
                }
                output.drop_without_applying_deltas();
            }
            let rect = *button_rect.borrow();
            assert!(rect.width() > 0.0, "button was not laid out");
            (commands, clicked.get(), rect)
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let click_frames = |from: Pos2| {
            vec![
                vec![Event::PointerMoved(from)],
                vec![button(from, true)],
                vec![button(from, false)],
            ]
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

        let warm = run(true, Vec::new());
        let center = warm.2.center();
        let drag_to = Pos2::new(center.x + 40.0, center.y);

        let (click_cmds, clicked, _) = run(true, click_frames(center));
        assert!(clicked, "enabled button click should still work");
        assert!(!click_cmds.contains(&ViewportCommand::StartDrag));

        let (button_drag_cmds, _, _) = run(true, drag_frames(center, drag_to));
        assert!(!button_drag_cmds.contains(&ViewportCommand::StartDrag));

        let (disabled_click_cmds, disabled_clicked, _) = run(false, click_frames(center));
        assert!(!disabled_clicked, "disabled button must not click");
        assert!(!disabled_click_cmds.contains(&ViewportCommand::StartDrag));

        let (disabled_drag_cmds, _, _) = run(false, drag_frames(center, drag_to));
        assert!(!disabled_drag_cmds.contains(&ViewportCommand::StartDrag));

        let bg_from = Pos2::new(300.0, 180.0);
        let (bg_drag_cmds, _, _) = run(true, drag_frames(bg_from, Pos2::new(260.0, 180.0)));
        assert!(bg_drag_cmds.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn window_glyph_endpoints_meet_text_contrast() {
        for theme in Theme::ALL {
            let p = palette(theme);
            for (label, fg, bg) in [
                ("minimize rest", p.ink, p.bg),
                ("maximize rest", p.ink, p.bg),
                ("minimize hover", p.ink, p.surface),
                ("maximize hover", p.ink, p.surface),
                ("close rest", p.ink, p.bg),
                ("close hover", p.on_accent, p.danger),
            ] {
                let ratio = contrast(fg, bg);
                assert!(ratio >= 4.5, "{theme:?} {label}: {ratio:.2}");
            }
            assert_eq!(glyph_color(WindowAction::Close, 0.0, 0.0, &p), p.ink);
            assert_eq!(glyph_color(WindowAction::Close, 1.0, 0.0, &p), p.on_accent);
        }
    }
}
