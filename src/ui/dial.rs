use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{
    Align2, Color32, Id, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo,
};

use crate::model::StateFile;
use crate::motion;
use crate::theme::{font, mono, Palette, Weight};
use crate::timer::{fmt_clock, Mode, Phase, Status, Timer};
use crate::ui::widgets;

fn phase_fill_color(t: f32, p: &Palette) -> Color32 {
    widgets::mix(p.accent, p.rest, t)
}

pub fn ring_diameter(column_width: f32) -> f32 {
    (column_width - 136.0).clamp(200.0, 280.0)
}

pub fn filled_blocks(timer: &Timer, now: i64) -> usize {
    ((timer.ring_fraction(now) * 60.0).round() as usize).min(60)
}

pub fn dial(ui: &mut Ui, diameter: f32, state: &StateFile, now: i64, p: &Palette) -> Response {
    dial_with_line(ui, diameter, state, now, None, p)
}

pub(crate) fn dial_with_line(
    ui: &mut Ui,
    diameter: f32,
    state: &StateFile,
    now: i64,
    line_override: Option<(&str, Color32)>,
    p: &Palette,
) -> Response {
    let width = ui.available_width().max(diameter);
    let (slot, response) = ui.allocate_exact_size(Vec2::new(width, diameter), Sense::hover());
    let rect = Rect::from_center_size(slot.center(), Vec2::new(diameter, diameter));
    let painter = ui.painter();
    let center = rect.center();
    let radius_outer = diameter / 2.0 - 1.0;
    let thickness = (diameter * 0.075).clamp(10.0, 18.0);
    let radius_inner = radius_outer - thickness;
    let filled = filled_blocks(&state.timer, now);
    let reduced = motion::reduced(ui.ctx());
    let break_t = motion::ease(
        ui.ctx(),
        Id::unique("ammolite_dial_phase_break"),
        state.timer.phase == Phase::Break,
        motion::SLOW,
        reduced,
    );
    let filled_color = phase_fill_color(break_t, p);
    let anim_now = ui.input(|i| i.time);
    let ring_id = Id::unique("ammolite_dial_ring_transition");
    let prev = ui
        .ctx()
        .data(|data| data.get_temp::<motion::RingTransition>(ring_id));
    let transition = motion::update_ring(prev, filled, anim_now);
    ui.ctx()
        .data_mut(|data| data.insert_temp(ring_id, transition));
    let fade_t = motion::ring_progress(transition, anim_now, reduced);
    let fading = transition.fade_count > 0 && fade_t < 1.0;
    if fading {
        ui.ctx().request_repaint();
    }
    let growing = fading && filled > transition.prev_filled;
    let shrinking = fading && filled < transition.prev_filled;
    let slot_angle = TAU / 60.0;
    let block_angle = 4.4_f32.to_radians();
    let empty_stroke = Stroke::new(1.0, p.line);
    for index in 0..60 {
        let mid = -FRAC_PI_2 + index as f32 * slot_angle;
        let a0 = mid - block_angle / 2.0;
        let a1 = mid + block_angle / 2.0;
        let dir0 = Vec2::new(a0.cos(), a0.sin());
        let dir1 = Vec2::new(a1.cos(), a1.sin());
        let points = vec![
            center + dir0 * radius_outer,
            center + dir1 * radius_outer,
            center + dir1 * radius_inner,
            center + dir0 * radius_inner,
        ];
        let (fill, stroke) = if index < filled {
            if growing && index >= transition.prev_filled {
                if fade_t <= 0.001 {
                    (Color32::TRANSPARENT, empty_stroke)
                } else {
                    (widgets::mix(p.line, filled_color, fade_t), Stroke::NONE)
                }
            } else {
                (filled_color, Stroke::NONE)
            }
        } else if shrinking && index < transition.prev_filled {
            (widgets::mix(filled_color, p.bg, fade_t), Stroke::NONE)
        } else {
            (Color32::TRANSPARENT, empty_stroke)
        };
        painter.add(Shape::convex_polygon(points, fill, stroke));
    }

    let timer = &state.timer;
    let clock_secs = if timer.mode == Mode::Flowtime && timer.phase == Phase::Focus {
        timer.now_elapsed(now)
    } else {
        timer.remaining(now)
    };
    let clock = fmt_clock(clock_secs);
    let max_text_width = (2.0 * (radius_outer - thickness - 12.0)).max(24.0);
    let mut size = 72.0_f32;
    let mut galley = painter.layout_no_wrap(clock.clone(), mono(Weight::Bold, size), p.ink);
    while galley.size().x > max_text_width && size > 20.0 {
        size = (size - 4.0).max(20.0);
        galley = painter.layout_no_wrap(clock.clone(), mono(Weight::Bold, size), p.ink);
    }
    let digit_center = Pos2::new(center.x, center.y - 8.0);
    let digit_rect = Align2::CENTER_CENTER.anchor_size(digit_center, galley.size());
    painter.galley(digit_rect.min, galley, p.ink);

    let (line, line_color) = match line_override {
        Some(over) => over,
        None => default_line(timer, now, p),
    };
    if !line.is_empty() {
        painter.text(
            Pos2::new(center.x, center.y + 26.0),
            Align2::CENTER_CENTER,
            line,
            font(Weight::Medium, 12.5),
            line_color,
        );
    }
    let spoken = if line.is_empty() {
        format!("{clock}, Ready")
    } else {
        format!("{clock}, {line}")
    };
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, spoken.clone()));
    response
}

fn default_line(timer: &Timer, now: i64, p: &Palette) -> (&'static str, Color32) {
    match timer.status {
        Status::Paused => ("Paused", p.ink_muted),
        Status::Idle => ("", p.ink_muted),
        Status::Running if timer.break_due(now) => ("Break is due", p.rest),
        Status::Running if timer.phase == Phase::Break => ("Break", p.rest),
        Status::Running => ("Focus", p.ink_muted),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{StateFile, Task};
    use crate::timer::{self, Mode, Timer};

    fn state_with_task() -> StateFile {
        let mut s = StateFile::default();
        s.tasks.push(Task {
            id: 1,
            title: "Focus".to_owned(),
            done: false,
            created_at: 1_700_000_000,
            logged_secs: 0,
            pomodoros: 0,
            tags: Vec::new(),
        });
        s.next_id = 2;
        s
    }

    #[test]
    fn phase_fill_crossfades_between_accent_and_rest() {
        for theme in [crate::model::Theme::Light, crate::model::Theme::Dark] {
            let p = crate::theme::palette(theme);
            assert_eq!(phase_fill_color(0.0, &p), p.accent);
            assert_eq!(phase_fill_color(1.0, &p), p.rest);
            let mid = phase_fill_color(0.5, &p);
            assert_ne!(mid, p.accent);
            assert_ne!(mid, p.rest);
        }
    }

    #[test]
    fn ring_diameter_scales_with_column_width() {
        assert_eq!(ring_diameter(320.0), 200.0);
        assert_eq!(ring_diameter(390.0), 254.0);
        assert_eq!(ring_diameter(520.0), 280.0);
        assert_eq!(ring_diameter(0.0), 200.0);
        assert_eq!(ring_diameter(2000.0), 280.0);
    }

    #[test]
    fn filled_blocks_tracks_ring_fraction() {
        let idle = StateFile::default();
        assert_eq!(filled_blocks(&idle.timer, 1_000), 0);
        assert_eq!(filled_blocks(&idle.timer, 999_999), 0);

        let mut s = state_with_task();
        s.settings.mode = Mode::Countdown;
        s.timer = Timer::for_mode(Mode::Countdown, 1500);
        assert!(timer::start(&mut s, Some(1), 1_000));
        assert_eq!(filled_blocks(&s.timer, 1_000), 0);
        assert_eq!(filled_blocks(&s.timer, 1_750), 30);
        assert_eq!(filled_blocks(&s.timer, 1_750 + 749), 60);

        let mut s = state_with_task();
        s.settings.mode = Mode::Flowtime;
        s.timer = Timer::for_mode(Mode::Flowtime, 1500);
        assert!(timer::start(&mut s, Some(1), 1_000));
        assert_eq!(filled_blocks(&s.timer, 1_000), 0);
        assert_eq!(filled_blocks(&s.timer, 1_000 + 1_800), 30);
        assert_eq!(filled_blocks(&s.timer, 1_000 + 5_400), 60);
        assert!(timer::pause(&mut s, 1_000 + 1_800));
        assert_eq!(filled_blocks(&s.timer, 1_000 + 50_000), 30);
    }

    #[test]
    fn paused_line_wins_over_break_and_due_states() {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let mut flow = state_with_task();
        flow.settings.mode = Mode::Flowtime;
        flow.timer = Timer::for_mode(Mode::Flowtime, 1500);
        assert!(timer::start(&mut flow, Some(1), 1_000));
        let due_at = 1_000 + crate::timer::FLOW_BREAK_CUE as i64 + 60;
        assert!(timer::pause(&mut flow, due_at));
        assert_eq!(default_line(&flow.timer, due_at, &p).0, "Paused");
        assert!(timer::resume(&mut flow, due_at + 1));
        assert_eq!(default_line(&flow.timer, due_at + 1, &p).0, "Break is due");

        let mut pomo = state_with_task();
        assert!(timer::start(&mut pomo, Some(1), 1_000));
        let break_at = 1_000 + crate::timer::POMODORO_WORK as i64 + 10;
        timer::advance(&mut pomo, break_at);
        assert_eq!(pomo.timer.phase, Phase::Break);
        assert_eq!(pomo.timer.status, Status::Running);
        assert_eq!(default_line(&pomo.timer, break_at, &p).0, "Break");
        assert!(timer::pause(&mut pomo, break_at + 2));
        assert_eq!(default_line(&pomo.timer, break_at + 2, &p).0, "Paused");
    }
}
