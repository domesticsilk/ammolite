use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{
    Align2, Color32, Id, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo,
};

use crate::model::StateFile;
use crate::motion;
use crate::theme::{font, Palette, Weight};
use crate::timer::{fmt_clock, Mode, Phase, Status, Timer};
use crate::ui::widgets;

fn phase_fill_color(t: f32, p: &Palette) -> Color32 {
    widgets::mix(p.accent, p.rest, t)
}

pub fn ring_diameter(column_width: f32) -> f32 {
    (column_width - 136.0).clamp(200.0, 280.0)
}

pub fn filled_blocks(timer: &Timer, now: i64) -> usize {
    if timer.mode == Mode::Countdown && timer.phase == Phase::Focus {
        if timer.status == Status::Idle {
            return 60;
        }
        return ((1.0 - timer.ring_fraction(now)) * 60.0)
            .round()
            .clamp(0.0, 60.0) as usize;
    }
    ((timer.ring_fraction(now) * 60.0).round() as usize).min(60)
}

fn dial_signature(timer: &Timer) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (
        timer.mode as u8,
        timer.phase as u8,
        timer.status as u8,
        timer.target_secs,
    )
        .hash(&mut hasher);
    hasher.finish()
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
    // Leave a margin outside the blocks for the scale labels.
    let radius_outer = diameter / 2.0 - 22.0;
    let thickness = (diameter * 0.07).clamp(10.0, 17.0);
    let radius_inner = radius_outer - thickness;
    let timer = &state.timer;
    let scale = ring_scale(timer);
    let elapsed = timer.now_elapsed(now);
    let filled = filled_blocks(timer, now);
    let reduced = motion::reduced(ui.ctx());
    let break_t = motion::ease(
        ui.ctx(),
        Id::unique("ammolite_dial_phase_break"),
        timer.phase == Phase::Break,
        motion::SLOW,
        reduced,
    );
    let mut filled_color = phase_fill_color(break_t, p);
    // In the last minute of focus the fill drifts toward the rest colour,
    // so the end of the session is visible without reading the clock.
    if timer.phase == Phase::Focus && timer.status != Status::Idle {
        let remaining = timer.remaining(now);
        if timer.target_secs > 0 && remaining <= 60 {
            let t = 0.5 * (1.0 - remaining as f32 / 60.0);
            filled_color = widgets::mix(filled_color, p.rest, t);
        }
    }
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
    let tick_id = Id::unique("ammolite_dial_tick_transition");
    let prev_tick = ui
        .ctx()
        .data(|data| data.get_temp::<motion::TickTransition>(tick_id));
    let tick = motion::update_tick(
        prev_tick,
        dial_signature(timer),
        elapsed,
        timer.ring_fraction(now),
        (elapsed % 60) as f32 / 60.0,
        anim_now,
    );
    ui.ctx().data_mut(|data| data.insert_temp(tick_id, tick));
    let (ring_fraction, seconds_fraction, tick_p) = motion::tick_sample(tick, anim_now, reduced);
    if tick_p < 1.0 {
        ui.ctx().request_repaint();
    }
    // Blocks beside a chunk boundary are trimmed a little more, so the ring
    // reads as a handful of chunks instead of sixty identical blocks.
    let blocks_per_chunk = scale.map(|scale| 60 / scale.chunks as usize);
    let boundary_trim = 0.9_f32.to_radians();
    let empty_stroke = Stroke::new(1.0, p.line);
    let gradient_from = widgets::mix(filled_color, p.ink, 0.14);
    let gradient_to = widgets::mix(filled_color, p.on_accent, 0.22);
    for index in 0..60 {
        let mid = -FRAC_PI_2 + index as f32 * slot_angle;
        let mut a0 = mid - block_angle / 2.0;
        let mut a1 = mid + block_angle / 2.0;
        if let Some(per_chunk) = blocks_per_chunk {
            if index % per_chunk == 0 {
                a0 += boundary_trim;
            }
            if (index + 1) % per_chunk == 0 {
                a1 -= boundary_trim;
            }
        }
        let dir0 = Vec2::new(a0.cos(), a0.sin());
        let dir1 = Vec2::new(a1.cos(), a1.sin());
        let points = vec![
            center + dir0 * radius_outer,
            center + dir1 * radius_outer,
            center + dir1 * radius_inner,
            center + dir0 * radius_inner,
        ];
        let block_color = if filled > 0 {
            let t = (index + 1) as f32 / filled as f32;
            widgets::mix(gradient_from, gradient_to, t.min(1.0))
        } else {
            filled_color
        };
        let (fill, stroke) = if index < filled {
            if growing && index >= transition.prev_filled {
                if fade_t <= 0.001 {
                    (Color32::TRANSPARENT, empty_stroke)
                } else {
                    (widgets::mix(p.line, block_color, fade_t), Stroke::NONE)
                }
            } else {
                (block_color, Stroke::NONE)
            }
        } else if shrinking && index < transition.prev_filled {
            (widgets::mix(block_color, p.bg, fade_t), Stroke::NONE)
        } else {
            (Color32::TRANSPARENT, empty_stroke)
        };
        painter.add(Shape::convex_polygon(points, fill, stroke));
    }

    // Scale labels at each chunk boundary. Pomodoro labels count elapsed
    // minutes up to the total at the top; countdown labels count the minutes
    // left, starting from the total at the top, because its ring drains.
    if let Some(scale) = scale {
        let draining = timer.mode == Mode::Countdown && timer.phase == Phase::Focus;
        for chunk in 0..=scale.chunks {
            let at_secs = chunk * scale.chunk_secs;
            let (label_secs, reached) = if draining {
                if chunk == scale.chunks {
                    continue;
                }
                (
                    scale.total_secs - at_secs,
                    timer.status != Status::Idle && at_secs > 0 && elapsed >= at_secs,
                )
            } else {
                if chunk == 0 {
                    continue;
                }
                (at_secs, timer.status != Status::Idle && elapsed >= at_secs)
            };
            let angle = -FRAC_PI_2 + (at_secs as f32 / scale.total_secs as f32) * TAU;
            let dir = Vec2::new(angle.cos(), angle.sin());
            let reach_t = motion::ease(
                ui.ctx(),
                Id::unique((
                    "ammolite_dial_reach",
                    timer.mode as u8,
                    timer.phase as u8,
                    chunk,
                )),
                reached,
                motion::FAST,
                reduced,
            );
            let color = widgets::mix(p.ink_muted, p.rest, reach_t);
            painter.circle_filled(center + dir * (radius_outer + 6.0), 2.2, color);
            painter.text(
                center + dir * (radius_outer + 15.0),
                Align2::CENTER_CENTER,
                format!("{}", label_secs / 60),
                font(Weight::Medium, 10.5),
                color,
            );
        }
    }

    // Flowtime has no finish line, so no chunk scale: only the break-cue
    // marker at 25 minutes and the hour at the top.
    if timer.mode == Mode::Flowtime && timer.phase == Phase::Focus {
        for (index, (at_secs, label)) in [
            (crate::timer::FLOW_BREAK_CUE, "25"),
            (crate::timer::FLOW_RING, "60"),
        ]
        .into_iter()
        .enumerate()
        {
            let angle = -FRAC_PI_2 + (at_secs as f32 / crate::timer::FLOW_RING as f32) * TAU;
            let dir = Vec2::new(angle.cos(), angle.sin());
            let reached = timer.status != Status::Idle && elapsed >= at_secs;
            let reach_t = motion::ease(
                ui.ctx(),
                Id::unique((
                    "ammolite_dial_reach",
                    timer.mode as u8,
                    timer.phase as u8,
                    index as u64,
                )),
                reached,
                motion::FAST,
                reduced,
            );
            let color = widgets::mix(p.ink_muted, p.rest, reach_t);
            painter.circle_filled(center + dir * (radius_outer + 6.0), 2.2, color);
            painter.text(
                center + dir * (radius_outer + 15.0),
                Align2::CENTER_CENTER,
                label,
                font(Weight::Medium, 10.5),
                color,
            );
        }
    }

    // A quiet ripple when a chunk boundary is crossed while running.
    let milestone_scale = scale.or_else(|| {
        (timer.mode == Mode::Flowtime && timer.phase == Phase::Focus).then_some(RingScale {
            total_secs: crate::timer::FLOW_RING,
            chunk_secs: crate::timer::FLOW_BREAK_CUE,
            chunks: 2,
        })
    });
    if let Some(scale) = milestone_scale {
        let milestone_id = Id::unique("ammolite_dial_milestone");
        let signature = (timer.mode, timer.phase, scale.total_secs);
        let chunk_index = elapsed / scale.chunk_secs;
        let prev = ui
            .ctx()
            .data(|data| data.get_temp::<Milestone>(milestone_id));
        let mut milestone = Milestone {
            signature,
            chunk_index,
            start: f64::NEG_INFINITY,
        };
        if let Some(prev) = prev {
            if prev.signature == signature {
                milestone.start = prev.start;
                if timer.status == Status::Running
                    && chunk_index == prev.chunk_index + 1
                    && elapsed > 0
                {
                    milestone.start = anim_now;
                }
            }
        }
        ui.ctx()
            .data_mut(|data| data.insert_temp(milestone_id, milestone));
        let ripple_t = ((anim_now - milestone.start) / 0.6).clamp(0.0, 1.0) as f32;
        if !reduced && ripple_t < 1.0 && milestone.start.is_finite() {
            painter.circle_stroke(
                center,
                radius_outer + 4.0 + 10.0 * ripple_t,
                Stroke::new(2.0, widgets::mix(filled_color, p.bg, ripple_t)),
            );
            ui.ctx().request_repaint();
        }
    }

    // Head dot on the leading edge, so progress can be found at a glance.
    let head_fraction = if timer.mode == Mode::Countdown && timer.phase == Phase::Focus {
        1.0 - ring_fraction
    } else {
        ring_fraction
    };
    if timer.status != Status::Idle && head_fraction > 0.0 && head_fraction < 1.0 {
        let angle = -FRAC_PI_2 + head_fraction * TAU;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let head = center + dir * (radius_outer - thickness / 2.0);
        painter.circle_filled(head, thickness * 0.36 + 2.0, p.bg);
        painter.circle_filled(head, thickness * 0.36, gradient_to);
    }

    // Inner seconds arc: one revolution per minute, so something is always
    // moving even though a block only fills every few seconds.
    if timer.status != Status::Idle {
        let seconds_radius = radius_inner - 5.0;
        painter.circle_stroke(
            center,
            seconds_radius,
            Stroke::new(1.5, widgets::mix(p.line, p.bg, 0.4)),
        );
        if seconds_fraction > 0.0 {
            let steps = 72;
            let points: Vec<Pos2> = (0..=steps)
                .map(|step| {
                    let angle = -FRAC_PI_2 + seconds_fraction * TAU * (step as f32 / steps as f32);
                    center + Vec2::new(angle.cos(), angle.sin()) * seconds_radius
                })
                .collect();
            painter.add(Shape::line(
                points,
                Stroke::new(2.0, widgets::mix(filled_color, p.bg, 0.35)),
            ));
        }
    }

    let clock_secs = if timer.mode == Mode::Flowtime && timer.phase == Phase::Focus {
        elapsed
    } else {
        timer.remaining(now)
    };
    let clock = fmt_clock(clock_secs);
    let max_text_width = (2.0 * (radius_inner - 19.0)).max(24.0);
    let size = widgets::fit_clock_size(ui, &clock, 72.0, 20.0, max_text_width);
    let clock_layout = widgets::TabularClock::layout(painter, &clock, size, p.ink);

    let (line, line_color) = match line_override {
        Some((text, color)) => (text.to_owned(), color),
        None => default_line(timer, now, p),
    };
    let digit_center = Pos2::new(
        center.x,
        center.y - if line.is_empty() { 0.0 } else { 10.0 },
    );
    let digit_rect = Align2::CENTER_CENTER.anchor_size(digit_center, clock_layout.size);
    clock_layout.paint(painter, digit_rect.min, p.ink);

    if !line.is_empty() {
        painter.text(
            Pos2::new(center.x, center.y + 28.0),
            Align2::CENTER_CENTER,
            &line,
            font(Weight::Medium, 12.0),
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

/// How the ring is scaled: the total it represents and the chunk size the
/// labels and gaps use. Chunks are chosen so there are three to six of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RingScale {
    total_secs: u64,
    chunk_secs: u64,
    chunks: u64,
}

fn ring_scale(timer: &Timer) -> Option<RingScale> {
    if timer.mode == Mode::Flowtime && timer.phase == Phase::Focus {
        return None;
    }
    let total_secs = timer.target_secs;
    if total_secs == 0 {
        return None;
    }
    let chunk_secs = [60, 120, 180, 300, 600, 900, 1800]
        .into_iter()
        .find(|chunk| {
            total_secs.is_multiple_of(*chunk) && (3..=6).contains(&(total_secs / chunk))
        })?;
    Some(RingScale {
        total_secs,
        chunk_secs,
        chunks: total_secs / chunk_secs,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Milestone {
    signature: (Mode, Phase, u64),
    chunk_index: u64,
    start: f64,
}

/// `7:28` instead of `07:28`: the center line stays short enough to clear
/// the seconds arc on both sides.
fn fmt_short(secs: u64) -> String {
    if secs >= 3600 {
        fmt_clock(secs)
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    }
}

fn default_line(timer: &Timer, now: i64, p: &Palette) -> (String, Color32) {
    match timer.status {
        Status::Paused => ("Paused".to_owned(), p.ink_muted),
        Status::Idle => (String::new(), p.ink_muted),
        Status::Running if timer.break_due(now) => ("Break is due".to_owned(), p.rest),
        Status::Running => {
            let elapsed = timer.now_elapsed(now);
            let color = if timer.phase == Phase::Break {
                p.rest
            } else {
                p.ink_muted
            };
            if timer.mode == Mode::Flowtime && timer.phase == Phase::Focus {
                let cue_in = crate::timer::FLOW_BREAK_CUE.saturating_sub(elapsed);
                return (format!("break cue in {}", fmt_short(cue_in)), color);
            }
            if timer.mode == Mode::Countdown && timer.phase == Phase::Focus {
                return (
                    format!(
                        "{} done · of {} total",
                        fmt_short(elapsed),
                        fmt_short(timer.target_secs)
                    ),
                    color,
                );
            }
            let Some(scale) = ring_scale(timer) else {
                return ("Focus".to_owned(), color);
            };
            let next_at = ((elapsed / scale.chunk_secs) + 1) * scale.chunk_secs;
            let next_at = if timer.mode == Mode::Flowtime && timer.phase == Phase::Focus {
                next_at
            } else {
                next_at.min(scale.total_secs)
            };
            let to_next = next_at.saturating_sub(elapsed);
            (
                format!(
                    "{} done · next {} in {}",
                    fmt_short(elapsed),
                    next_at / 60,
                    fmt_short(to_next)
                ),
                color,
            )
        }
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
            estimate_mins: None,
            due: None,
            repeat: None,
            remind_mins: None,
            done_at: None,
            archived: false,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        });
        s.next_id = 2;
        s
    }

    #[test]
    fn phase_fill_crossfades_between_accent_and_rest() {
        for theme in crate::model::Theme::ALL {
            let p = crate::theme::palette(theme);
            assert_eq!(phase_fill_color(0.0, &p), p.accent);
            assert_eq!(phase_fill_color(1.0, &p), p.rest);
            let mid = phase_fill_color(0.5, &p);
            assert_ne!(mid, p.accent);
            assert_ne!(mid, p.rest);
        }
    }

    #[test]
    fn dial_signature_tracks_mode_phase_status_and_target() {
        let base = Timer::for_mode(Mode::Pomodoro, 1500);
        let same = Timer::for_mode(Mode::Pomodoro, 1500);
        assert_eq!(dial_signature(&base), dial_signature(&same));

        let mut mode = base.clone();
        mode.mode = Mode::Flowtime;
        assert_ne!(dial_signature(&base), dial_signature(&mode));

        let mut phase = base.clone();
        phase.phase = Phase::Break;
        assert_ne!(dial_signature(&base), dial_signature(&phase));

        let mut status = base.clone();
        status.status = Status::Running;
        assert_ne!(dial_signature(&base), dial_signature(&status));

        let mut target = base.clone();
        target.target_secs += 300;
        assert_ne!(dial_signature(&base), dial_signature(&target));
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
        assert_eq!(filled_blocks(&s.timer, 1_000), 60);
        assert!(timer::start(&mut s, Some(1), 1_000));
        assert_eq!(filled_blocks(&s.timer, 1_000), 60);
        assert_eq!(filled_blocks(&s.timer, 1_750), 30);
        assert_eq!(filled_blocks(&s.timer, 1_750 + 749), 0);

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
        assert_eq!(
            default_line(&pomo.timer, break_at, &p).0,
            "0:10 done · next 1 in 0:50"
        );
        assert!(timer::pause(&mut pomo, break_at + 2));
        assert_eq!(default_line(&pomo.timer, break_at + 2, &p).0, "Paused");
    }
    #[test]
    fn ring_scale_picks_three_to_six_chunks() {
        let scale = |mode, target| {
            let mut timer = Timer::for_mode(mode, target);
            timer.target_secs = target;
            ring_scale(&timer).map(|s| (s.total_secs, s.chunk_secs, s.chunks))
        };
        // Pomodoro work, short break, long break.
        assert_eq!(scale(Mode::Pomodoro, 1500), Some((1500, 300, 5)));
        assert_eq!(scale(Mode::Pomodoro, 300), Some((300, 60, 5)));
        assert_eq!(scale(Mode::Pomodoro, 900), Some((900, 180, 5)));
        // Countdown lengths across the adjustable range.
        assert_eq!(scale(Mode::Countdown, 600), Some((600, 120, 5)));
        assert_eq!(scale(Mode::Countdown, 1200), Some((1200, 300, 4)));
        assert_eq!(scale(Mode::Countdown, 3600), Some((3600, 600, 6)));
        assert_eq!(scale(Mode::Countdown, 10800), Some((10800, 1800, 6)));
        // Flowtime focus is open-ended and carries no chunk scale.
        assert_eq!(scale(Mode::Flowtime, 0), None);
    }

    #[test]
    fn running_line_counts_to_the_next_chunk() {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let mut s = state_with_task();
        assert!(timer::start(&mut s, Some(1), 1_000));
        // 7:28 into a pomodoro: next label is 10, in 2:32.
        assert_eq!(
            default_line(&s.timer, 1_000 + 448, &p).0,
            "7:28 done · next 10 in 2:32"
        );
        // In the last chunk the next label is the end itself.
        assert_eq!(
            default_line(&s.timer, 1_000 + 1_440, &p).0,
            "24:00 done · next 25 in 1:00"
        );
    }
    #[test]
    fn flowtime_and_countdown_lines_speak_their_own_language() {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let mut flow = state_with_task();
        flow.settings.mode = Mode::Flowtime;
        flow.timer = Timer::for_mode(Mode::Flowtime, 1500);
        assert!(timer::start(&mut flow, Some(1), 1_000));
        assert_eq!(
            default_line(&flow.timer, 1_000 + 448, &p).0,
            "break cue in 17:32"
        );

        let mut count = state_with_task();
        count.settings.mode = Mode::Countdown;
        count.timer = Timer::for_mode(Mode::Countdown, 1500);
        assert!(timer::start(&mut count, Some(1), 1_000));
        assert_eq!(
            default_line(&count.timer, 1_000 + 448, &p).0,
            "7:28 done · of 25:00 total"
        );
    }
}
