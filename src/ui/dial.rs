use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{
    Align2, Color32, CornerRadius, Id, Pos2, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo,
};

use crate::model::{StateFile, TimerDesign};
use crate::motion;
use crate::theme::{font, Palette, Weight};
use crate::timer::{fmt_clock, Mode, Phase, Status, Timer, FLOW_BREAK_CUE, FLOW_RING};
use crate::ui::widgets;

pub(crate) const PREVIEW_NOW: i64 = 1_000;
const COMPACT_THRESHOLD: f32 = 120.0;

pub(crate) fn preview_timer() -> Timer {
    Timer {
        mode: Mode::Pomodoro,
        phase: Phase::Focus,
        status: Status::Running,
        task_id: None,
        target_secs: crate::timer::POMODORO_WORK,
        elapsed_secs: 448,
        run_started_at: None,
        cycle_done: 1,
    }
}

fn is_open_flowtime(timer: &Timer) -> bool {
    timer.mode == Mode::Flowtime && timer.phase == Phase::Focus
}

fn is_draining_countdown(timer: &Timer) -> bool {
    timer.mode == Mode::Countdown && timer.phase == Phase::Focus
}

fn phase_fill_color(t: f32, p: &Palette) -> Color32 {
    widgets::mix(p.accent, p.rest, t)
}

pub fn ring_diameter(column_width: f32) -> f32 {
    (column_width - 136.0).clamp(200.0, 280.0)
}

/// Progress fraction displayed by the face geometry.
/// Countdown focus drains from 1.0 (full at idle) toward 0.0;
/// all other modes and phases fill from 0.0 (empty at idle) toward 1.0.
pub fn face_fraction(timer: &Timer, now: i64) -> f32 {
    if is_draining_countdown(timer) {
        if timer.status == Status::Idle {
            return 1.0;
        }
        return (1.0 - timer.ring_fraction(now)).clamp(0.0, 1.0);
    }
    timer.ring_fraction(now).clamp(0.0, 1.0)
}

pub fn filled_blocks(timer: &Timer, now: i64) -> usize {
    (face_fraction(timer, now) * 60.0).round().clamp(0.0, 60.0) as usize
}

pub fn arc_sweep_radians(fraction: f32) -> f32 {
    fraction.clamp(0.0, 1.0) * TAU
}

pub fn linear_segment_bounds(
    left: f32,
    width: f32,
    index: usize,
    count: usize,
    gap: f32,
    blocks_per_chunk: Option<usize>,
    boundary_trim: f32,
) -> (f32, f32) {
    if count == 0 || width <= 0.0 {
        return (left, left);
    }
    let pitch = width / count as f32;
    let half_gap = gap.max(0.0) * 0.5;
    let mut x0 = left + index as f32 * pitch + half_gap;
    let mut x1 = left + (index + 1) as f32 * pitch - half_gap;
    if let Some(per_chunk) = blocks_per_chunk {
        if per_chunk > 0 {
            if index > 0 && index.is_multiple_of(per_chunk) {
                x0 += boundary_trim;
            }
            if index + 1 < count && (index + 1).is_multiple_of(per_chunk) {
                x1 -= boundary_trim;
            }
        }
    }
    if x1 < x0 {
        let mid = (x0 + x1) * 0.5;
        return (mid, mid);
    }
    (x0, x1)
}

pub fn rule_marker_fractions(timer: &Timer) -> Vec<f32> {
    if let Some(scale) = ring_scale(timer) {
        return (1..scale.chunks)
            .map(|chunk| chunk as f32 / scale.chunks as f32)
            .collect();
    }
    if is_open_flowtime(timer) {
        return vec![FLOW_BREAK_CUE as f32 / FLOW_RING as f32];
    }
    Vec::new()
}

pub fn editorial_fill_width(track_width: f32, fraction: f32) -> f32 {
    track_width.max(0.0) * fraction.clamp(0.0, 1.0)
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

struct FaceCtx<'a> {
    slot: Rect,
    timer: &'a Timer,
    #[allow(dead_code)]
    now: i64,
    elapsed: u64,
    filled: usize,
    filled_color: Color32,
    head_fraction: f32,
    seconds_fraction: f32,
    transition: motion::RingTransition,
    fade_t: f32,
    growing: bool,
    shrinking: bool,
    reduced: bool,
    animated: bool,
    compact: bool,
    anim_now: f64,
    line: &'a str,
    line_color: Color32,
    clock: &'a str,
    p: &'a Palette,
}

impl<'a> FaceCtx<'a> {
    fn reach_t(&self, ui: &Ui, key: u64, reached: bool) -> f32 {
        if !self.animated {
            return if reached { 1.0 } else { 0.0 };
        }
        motion::ease(
            ui.ctx(),
            Id::unique((
                "ammolite_dial_reach",
                self.timer.mode as u8,
                self.timer.phase as u8,
                key,
            )),
            reached,
            motion::FAST,
            self.reduced,
        )
    }

    fn paint_milestone_ripple(&self, ui: &Ui, center: Pos2, radius: f32, scale: Option<RingScale>) {
        if !self.animated || self.compact {
            return;
        }
        let milestone_scale = scale.or_else(|| {
            is_open_flowtime(self.timer).then_some(RingScale {
                total_secs: FLOW_RING,
                chunk_secs: FLOW_BREAK_CUE,
                chunks: 2,
            })
        });
        let Some(scale) = milestone_scale else {
            return;
        };
        let milestone_id = Id::unique("ammolite_dial_milestone");
        let signature = (self.timer.mode, self.timer.phase, scale.total_secs);
        let chunk_index = self.elapsed / scale.chunk_secs;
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
                if self.timer.status == Status::Running
                    && chunk_index == prev.chunk_index + 1
                    && self.elapsed > 0
                {
                    milestone.start = self.anim_now;
                }
            }
        }
        ui.ctx()
            .data_mut(|data| data.insert_temp(milestone_id, milestone));
        let ripple_t = ((self.anim_now - milestone.start) / 0.6).clamp(0.0, 1.0) as f32;
        if !self.reduced && ripple_t < 1.0 && milestone.start.is_finite() {
            ui.painter().circle_stroke(
                center,
                radius + 4.0 + 10.0 * ripple_t,
                Stroke::new(2.0, widgets::mix(self.filled_color, self.p.bg, ripple_t)),
            );
            ui.ctx().request_repaint();
        }
    }

    fn block_color(
        &self,
        index: usize,
        count: usize,
        gradient_from: Color32,
        gradient_to: Color32,
    ) -> Color32 {
        let filled_count = if count == 60 {
            self.filled
        } else {
            (self.head_fraction * count as f32).round() as usize
        };
        if filled_count > 0 {
            let t = (index + 1) as f32 / filled_count as f32;
            widgets::mix(gradient_from, gradient_to, t.min(1.0))
        } else {
            self.filled_color
        }
    }

    fn block_paint(
        &self,
        index: usize,
        block_color: Color32,
        empty_stroke: Stroke,
    ) -> (Color32, Stroke) {
        if index < self.filled {
            if self.growing && index >= self.transition.prev_filled {
                if self.fade_t <= 0.001 {
                    (Color32::TRANSPARENT, empty_stroke)
                } else {
                    (
                        widgets::mix(self.p.line, block_color, self.fade_t),
                        Stroke::NONE,
                    )
                }
            } else {
                (block_color, Stroke::NONE)
            }
        } else if self.shrinking && index < self.transition.prev_filled {
            (
                widgets::mix(block_color, self.p.bg, self.fade_t),
                Stroke::NONE,
            )
        } else {
            (Color32::TRANSPARENT, empty_stroke)
        }
    }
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
    let spoken = paint_face(
        ui,
        slot,
        state.settings.timer_design,
        &state.timer,
        now,
        line_override,
        true,
        p,
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, spoken.clone()));
    response
}

pub(crate) fn preview_face(
    ui: &Ui,
    slot: Rect,
    design: TimerDesign,
    timer: &Timer,
    now: i64,
    p: &Palette,
) {
    let _ = paint_face(ui, slot, design, timer, now, None, false, p);
}

#[allow(clippy::too_many_arguments)]
fn paint_face(
    ui: &Ui,
    slot: Rect,
    design: TimerDesign,
    timer: &Timer,
    now: i64,
    line_override: Option<(&str, Color32)>,
    animated: bool,
    p: &Palette,
) -> String {
    let elapsed = timer.now_elapsed(now);
    let filled = filled_blocks(timer, now);
    let compact = slot.height() < COMPACT_THRESHOLD || slot.width() < COMPACT_THRESHOLD;
    let reduced = !animated || motion::reduced(ui.ctx());
    let anim_now = if animated { ui.input(|i| i.time) } else { 0.0 };

    let break_t = if animated {
        motion::ease(
            ui.ctx(),
            Id::unique("ammolite_dial_phase_break"),
            timer.phase == Phase::Break,
            motion::SLOW,
            reduced,
        )
    } else if timer.phase == Phase::Break {
        1.0
    } else {
        0.0
    };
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

    let (transition, fade_t, growing, shrinking, ring_fraction, seconds_fraction) = if animated {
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
        let (ring_fraction, seconds_fraction, tick_p) =
            motion::tick_sample(tick, anim_now, reduced);
        if tick_p < 1.0 {
            ui.ctx().request_repaint();
        }
        (
            transition,
            fade_t,
            growing,
            shrinking,
            ring_fraction,
            seconds_fraction,
        )
    } else {
        (
            motion::RingTransition {
                last_filled: filled,
                prev_filled: filled,
                fade_count: 0,
                start: 0.0,
            },
            1.0,
            false,
            false,
            timer.ring_fraction(now),
            (elapsed % 60) as f32 / 60.0,
        )
    };

    let head_fraction = if is_draining_countdown(timer) {
        if timer.status == Status::Idle {
            1.0
        } else {
            (1.0 - ring_fraction).clamp(0.0, 1.0)
        }
    } else {
        ring_fraction.clamp(0.0, 1.0)
    };

    let clock_secs = if is_open_flowtime(timer) {
        elapsed
    } else {
        timer.remaining(now)
    };
    let clock = fmt_clock(clock_secs);
    let (line, line_color) = match line_override {
        Some((text, color)) => (text.to_owned(), color),
        None => default_line(timer, now, p),
    };

    let fc = FaceCtx {
        slot,
        timer,
        now,
        elapsed,
        filled,
        filled_color,
        head_fraction,
        seconds_fraction,
        transition,
        fade_t,
        growing,
        shrinking,
        reduced,
        animated,
        compact,
        anim_now,
        line: &line,
        line_color,
        clock: &clock,
        p,
    };

    match design {
        TimerDesign::Segmented => paint_segmented(ui, &fc),
        TimerDesign::HairlineArc => paint_hairline_arc(ui, &fc),
        TimerDesign::LinearScale => paint_linear_scale(ui, &fc),
        TimerDesign::EditorialRule => paint_editorial_rule(ui, &fc),
    }

    if line.is_empty() {
        format!("{clock}, Ready")
    } else {
        format!("{clock}, {line}")
    }
}

fn paint_circular_scale_labels(
    ui: &Ui,
    fc: &FaceCtx<'_>,
    center: Pos2,
    radius_outer: f32,
    scale: Option<RingScale>,
) {
    if fc.compact {
        return;
    }
    let painter = ui.painter();
    if let Some(scale) = scale {
        let draining = is_draining_countdown(fc.timer);
        for chunk in 0..=scale.chunks {
            let at_secs = chunk * scale.chunk_secs;
            let (label_secs, reached) = if draining {
                if chunk == scale.chunks {
                    continue;
                }
                (
                    scale.total_secs - at_secs,
                    fc.timer.status != Status::Idle && at_secs > 0 && fc.elapsed >= at_secs,
                )
            } else {
                if chunk == 0 {
                    continue;
                }
                (
                    at_secs,
                    fc.timer.status != Status::Idle && fc.elapsed >= at_secs,
                )
            };
            let angle = -FRAC_PI_2 + (at_secs as f32 / scale.total_secs as f32) * TAU;
            let dir = Vec2::new(angle.cos(), angle.sin());
            let reach_t = fc.reach_t(ui, chunk, reached);
            let color = widgets::mix(fc.p.ink_muted, fc.p.rest, reach_t);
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

    if is_open_flowtime(fc.timer) {
        for (index, (at_secs, label)) in [(FLOW_BREAK_CUE, "25"), (FLOW_RING, "60")]
            .into_iter()
            .enumerate()
        {
            let angle = -FRAC_PI_2 + (at_secs as f32 / FLOW_RING as f32) * TAU;
            let dir = Vec2::new(angle.cos(), angle.sin());
            let reached = fc.timer.status != Status::Idle && fc.elapsed >= at_secs;
            let reach_t = fc.reach_t(ui, index as u64, reached);
            let color = widgets::mix(fc.p.ink_muted, fc.p.rest, reach_t);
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
}

fn paint_segmented(ui: &Ui, fc: &FaceCtx<'_>) {
    let diameter = fc.slot.width().min(fc.slot.height());
    let rect = Rect::from_center_size(fc.slot.center(), Vec2::new(diameter, diameter));
    let painter = ui.painter();
    let center = rect.center();
    let margin = if fc.compact { 3.0 } else { 22.0 };
    let radius_outer = (diameter / 2.0 - margin).max(8.0);
    let thickness = if fc.compact {
        (diameter * 0.11).clamp(4.0, 6.0)
    } else {
        (diameter * 0.07).clamp(10.0, 17.0)
    };
    let radius_inner = (radius_outer - thickness).max(4.0);
    let scale = ring_scale(fc.timer);
    let slot_angle = TAU / 60.0;
    let block_angle = 4.4_f32.to_radians();
    let blocks_per_chunk = scale.map(|s| 60 / s.chunks as usize);
    let boundary_trim = if fc.compact { 0.5_f32 } else { 0.9_f32 }.to_radians();
    let empty_stroke = Stroke::new(if fc.compact { 0.6 } else { 1.0 }, fc.p.line);
    let gradient_from = widgets::mix(fc.filled_color, fc.p.ink, 0.14);
    let gradient_to = widgets::mix(fc.filled_color, fc.p.on_accent, 0.22);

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
        let block_color = fc.block_color(index, 60, gradient_from, gradient_to);
        let (fill, stroke) = fc.block_paint(index, block_color, empty_stroke);
        painter.add(Shape::convex_polygon(points, fill, stroke));
    }

    paint_circular_scale_labels(ui, fc, center, radius_outer, scale);
    fc.paint_milestone_ripple(ui, center, radius_outer, scale);

    if fc.timer.status != Status::Idle && fc.head_fraction > 0.0 && fc.head_fraction < 1.0 {
        let angle = -FRAC_PI_2 + fc.head_fraction * TAU;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let head = center + dir * (radius_outer - thickness / 2.0);
        let dot_r = if fc.compact {
            thickness * 0.45
        } else {
            thickness * 0.36
        };
        painter.circle_filled(head, dot_r + if fc.compact { 1.0 } else { 2.0 }, fc.p.bg);
        painter.circle_filled(head, dot_r, gradient_to);
    }

    if !fc.compact && fc.timer.status != Status::Idle {
        let seconds_radius = radius_inner - 5.0;
        painter.circle_stroke(
            center,
            seconds_radius,
            Stroke::new(1.5, widgets::mix(fc.p.line, fc.p.bg, 0.4)),
        );
        if fc.seconds_fraction > 0.0 {
            let steps = 72;
            let points: Vec<Pos2> = (0..=steps)
                .map(|step| {
                    let angle =
                        -FRAC_PI_2 + fc.seconds_fraction * TAU * (step as f32 / steps as f32);
                    center + Vec2::new(angle.cos(), angle.sin()) * seconds_radius
                })
                .collect();
            painter.add(Shape::line(
                points,
                Stroke::new(2.0, widgets::mix(fc.filled_color, fc.p.bg, 0.35)),
            ));
        }
    }

    let (start_size, min_size, max_text_width) = if fc.compact {
        (10.0, 7.0, (2.0 * (radius_inner - 2.0)).max(16.0))
    } else {
        (72.0, 20.0, (2.0 * (radius_inner - 19.0)).max(24.0))
    };
    let size = widgets::fit_clock_size(ui, fc.clock, start_size, min_size, max_text_width);
    let clock_layout = widgets::TabularClock::layout(painter, fc.clock, size, fc.p.ink);
    let show_line = !fc.compact && !fc.line.is_empty();
    let digit_center = Pos2::new(center.x, center.y - if show_line { 10.0 } else { 0.0 });
    let digit_rect = Align2::CENTER_CENTER.anchor_size(digit_center, clock_layout.size);
    clock_layout.paint(painter, digit_rect.min, fc.p.ink);

    if show_line {
        painter.text(
            Pos2::new(center.x, center.y + 28.0),
            Align2::CENTER_CENTER,
            fc.line,
            font(Weight::Medium, 12.0),
            fc.line_color,
        );
    }
}

fn paint_hairline_arc(ui: &Ui, fc: &FaceCtx<'_>) {
    let diameter = fc.slot.width().min(fc.slot.height());
    let rect = Rect::from_center_size(fc.slot.center(), Vec2::new(diameter, diameter));
    let painter = ui.painter();
    let center = rect.center();
    let margin = if fc.compact { 3.0 } else { 22.0 };
    let radius_outer = (diameter / 2.0 - margin).max(8.0);
    let scale = ring_scale(fc.timer);
    let blocks_per_chunk = scale.map(|s| 60 / s.chunks as usize);

    // Engraved minute ticks around the outer perimeter.
    let tick_count = if fc.compact { 12 } else { 60 };
    let major_len = if fc.compact {
        3.5
    } else {
        (diameter * 0.048).clamp(9.0, 12.0)
    };
    let minor_len = if fc.compact {
        2.0
    } else {
        (diameter * 0.025).clamp(5.0, 7.0)
    };
    for index in 0..tick_count {
        let angle = -FRAC_PI_2 + (index as f32 / tick_count as f32) * TAU;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let is_major = if fc.compact {
            index % 3 == 0
        } else if let Some(per_chunk) = blocks_per_chunk {
            index % per_chunk == 0
        } else if is_open_flowtime(fc.timer) {
            index == 0 || index == 25
        } else {
            index % 5 == 0
        };
        let len = if is_major { major_len } else { minor_len };
        let tick_frac = index as f32 / tick_count as f32;
        let inside_progress = if fc.compact {
            tick_frac <= fc.head_fraction
        } else {
            index < fc.filled
        };
        let color = if inside_progress {
            widgets::mix(
                fc.p.ink_muted,
                fc.filled_color,
                if is_major { 0.72 } else { 0.5 },
            )
        } else if is_major {
            fc.p.ink_muted
        } else {
            fc.p.line
        };
        let stroke_w = if fc.compact {
            if is_major {
                1.0
            } else {
                0.7
            }
        } else if is_major {
            1.5
        } else {
            1.0
        };
        painter.line_segment(
            [
                center + dir * radius_outer,
                center + dir * (radius_outer - len),
            ],
            Stroke::new(stroke_w, color),
        );
    }

    let arc_radius = (radius_outer - major_len - if fc.compact { 3.0 } else { 7.0 }).max(6.0);
    let track_w = if fc.compact { 1.2 } else { 1.5 };
    let arc_w = if fc.compact { 2.4 } else { 3.5 };
    painter.circle_stroke(center, arc_radius, Stroke::new(track_w, fc.p.line));

    let sweep = arc_sweep_radians(fc.head_fraction);
    if fc.head_fraction >= 1.0 {
        painter.circle_stroke(center, arc_radius, Stroke::new(arc_w, fc.filled_color));
    } else if sweep > 0.001 {
        let steps = ((fc.head_fraction * 120.0).ceil() as usize).max(2);
        let points: Vec<Pos2> = (0..=steps)
            .map(|step| {
                let angle = -FRAC_PI_2 + sweep * (step as f32 / steps as f32);
                center + Vec2::new(angle.cos(), angle.sin()) * arc_radius
            })
            .collect();
        painter.add(Shape::line(points, Stroke::new(arc_w, fc.filled_color)));
    }

    paint_circular_scale_labels(ui, fc, center, radius_outer, scale);
    fc.paint_milestone_ripple(ui, center, radius_outer, scale);

    if fc.timer.status != Status::Idle && fc.head_fraction > 0.0 && fc.head_fraction < 1.0 {
        let angle = -FRAC_PI_2 + sweep;
        let head = center + Vec2::new(angle.cos(), angle.sin()) * arc_radius;
        let dot_r = if fc.compact { 2.2 } else { 4.2 };
        painter.circle_filled(head, dot_r + if fc.compact { 0.8 } else { 2.0 }, fc.p.bg);
        painter.circle_filled(head, dot_r, fc.filled_color);
    }

    if !fc.compact && fc.timer.status != Status::Idle {
        let seconds_radius = arc_radius - 9.0;
        painter.circle_stroke(
            center,
            seconds_radius,
            Stroke::new(1.0, widgets::mix(fc.p.line, fc.p.bg, 0.45)),
        );
        if fc.seconds_fraction > 0.0 {
            let steps = 72;
            let points: Vec<Pos2> = (0..=steps)
                .map(|step| {
                    let angle =
                        -FRAC_PI_2 + fc.seconds_fraction * TAU * (step as f32 / steps as f32);
                    center + Vec2::new(angle.cos(), angle.sin()) * seconds_radius
                })
                .collect();
            painter.add(Shape::line(
                points,
                Stroke::new(1.5, widgets::mix(fc.filled_color, fc.p.bg, 0.35)),
            ));
        }
    }

    let (start_size, min_size, max_text_width) = if fc.compact {
        (9.0, 6.5, (2.0 * (arc_radius - 2.0)).max(14.0))
    } else {
        (72.0, 20.0, (2.0 * (arc_radius - 20.0)).max(24.0))
    };
    let size = widgets::fit_clock_size(ui, fc.clock, start_size, min_size, max_text_width);
    let clock_layout = widgets::TabularClock::layout(painter, fc.clock, size, fc.p.ink);
    let show_line = !fc.compact && !fc.line.is_empty();
    let digit_center = Pos2::new(center.x, center.y - if show_line { 10.0 } else { 0.0 });
    let digit_rect = Align2::CENTER_CENTER.anchor_size(digit_center, clock_layout.size);
    clock_layout.paint(painter, digit_rect.min, fc.p.ink);

    if show_line {
        painter.text(
            Pos2::new(center.x, center.y + 28.0),
            Align2::CENTER_CENTER,
            fc.line,
            font(Weight::Medium, 12.0),
            fc.line_color,
        );
    }
}

fn paint_linear_scale(ui: &Ui, fc: &FaceCtx<'_>) {
    let painter = ui.painter();
    let center = fc.slot.center();
    let diameter = fc.slot.height();
    let scale = ring_scale(fc.timer);

    if fc.compact {
        let bar_w = (fc.slot.width() - 10.0).max(20.0);
        let bar_left = center.x - bar_w * 0.5;
        let size = widgets::fit_clock_size(ui, fc.clock, 15.0, 9.0, bar_w);
        let clock_layout = widgets::TabularClock::layout(painter, fc.clock, size, fc.p.ink);
        let digit_center = Pos2::new(center.x, center.y - 7.0);
        let digit_rect = Align2::CENTER_CENTER.anchor_size(digit_center, clock_layout.size);
        clock_layout.paint(painter, digit_rect.min, fc.p.ink);

        let bar_top = center.y + 7.0;
        let bar_h = 8.0;
        let count = 20;
        let filled_preview = (fc.head_fraction * count as f32)
            .round()
            .clamp(0.0, count as f32) as usize;
        for index in 0..count {
            let (x0, x1) = linear_segment_bounds(bar_left, bar_w, index, count, 1.0, None, 0.0);
            let seg = Rect::from_min_max(Pos2::new(x0, bar_top), Pos2::new(x1, bar_top + bar_h));
            if index < filled_preview {
                painter.rect_filled(seg, CornerRadius::same(1), fc.filled_color);
            } else {
                painter.rect_stroke(
                    seg,
                    CornerRadius::same(1),
                    Stroke::new(0.8, fc.p.line),
                    StrokeKind::Inside,
                );
            }
        }
        return;
    }

    let bar_w = (diameter * 1.15).min(fc.slot.width()).max(180.0);
    let bar_left = center.x - bar_w * 0.5;
    let bar_right = bar_left + bar_w;
    let show_line = !fc.line.is_empty();

    let clock_center_y = center.y - if show_line { 32.0 } else { 22.0 };
    let size = widgets::fit_clock_size(ui, fc.clock, 76.0, 24.0, (bar_w - 8.0).max(24.0));
    let clock_layout = widgets::TabularClock::layout(painter, fc.clock, size, fc.p.ink);
    let digit_rect =
        Align2::CENTER_CENTER.anchor_size(Pos2::new(center.x, clock_center_y), clock_layout.size);
    clock_layout.paint(painter, digit_rect.min, fc.p.ink);

    if show_line {
        painter.text(
            Pos2::new(center.x, center.y + 12.0),
            Align2::CENTER_CENTER,
            fc.line,
            font(Weight::Medium, 12.0),
            fc.line_color,
        );
    }

    let bar_top = center.y + 30.0;
    let bar_h = 14.0;
    let blocks_per_chunk = scale.map(|s| 60 / s.chunks as usize);
    let gap = (bar_w / 220.0).clamp(1.0, 1.5);
    let boundary_trim = (bar_w / 320.0).clamp(0.7, 1.0);
    let empty_stroke = Stroke::new(1.0, fc.p.line);
    let gradient_from = widgets::mix(fc.filled_color, fc.p.ink, 0.14);
    let gradient_to = widgets::mix(fc.filled_color, fc.p.on_accent, 0.22);

    for index in 0..60 {
        let (x0, x1) = linear_segment_bounds(
            bar_left,
            bar_w,
            index,
            60,
            gap,
            blocks_per_chunk,
            boundary_trim,
        );
        let seg = Rect::from_min_max(Pos2::new(x0, bar_top), Pos2::new(x1, bar_top + bar_h));
        let block_color = fc.block_color(index, 60, gradient_from, gradient_to);
        let (fill, stroke) = fc.block_paint(index, block_color, empty_stroke);
        if fill != Color32::TRANSPARENT {
            painter.rect_filled(seg, CornerRadius::same(1), fill);
        }
        if stroke != Stroke::NONE {
            painter.rect_stroke(seg, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
    }

    if fc.timer.status != Status::Idle && fc.head_fraction > 0.0 && fc.head_fraction < 1.0 {
        let hx = bar_left + bar_w * fc.head_fraction;
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(hx - 1.0, bar_top - 4.0),
                Vec2::new(2.0, bar_h + 8.0),
            ),
            0.0,
            gradient_to,
        );
    }

    if fc.timer.status != Status::Idle {
        let sec_y = bar_top + bar_h + 4.0;
        painter.line_segment(
            [Pos2::new(bar_left, sec_y), Pos2::new(bar_right, sec_y)],
            Stroke::new(1.5, widgets::mix(fc.p.line, fc.p.bg, 0.4)),
        );
        if fc.seconds_fraction > 0.0 {
            let sec_end = bar_left + editorial_fill_width(bar_w, fc.seconds_fraction);
            painter.line_segment(
                [Pos2::new(bar_left, sec_y), Pos2::new(sec_end, sec_y)],
                Stroke::new(2.0, widgets::mix(fc.filled_color, fc.p.bg, 0.35)),
            );
        }
    }

    let label_y = bar_top + bar_h + 17.0;
    if let Some(scale) = scale {
        let draining = is_draining_countdown(fc.timer);
        for chunk in 0..=scale.chunks {
            let at_secs = chunk * scale.chunk_secs;
            let frac = at_secs as f32 / scale.total_secs as f32;
            let x = bar_left + bar_w * frac;
            let align = if chunk == 0 {
                Align2::LEFT_CENTER
            } else if chunk == scale.chunks {
                Align2::RIGHT_CENTER
            } else {
                Align2::CENTER_CENTER
            };
            let (label_secs, reached) = if draining {
                (
                    scale.total_secs - at_secs,
                    fc.timer.status != Status::Idle && at_secs > 0 && fc.elapsed >= at_secs,
                )
            } else {
                (
                    at_secs,
                    fc.timer.status != Status::Idle && at_secs > 0 && fc.elapsed >= at_secs,
                )
            };
            let reach_t = fc.reach_t(ui, chunk, reached);
            let color = widgets::mix(fc.p.ink_muted, fc.p.rest, reach_t);
            painter.text(
                Pos2::new(x, label_y),
                align,
                format!("{}", label_secs / 60),
                font(Weight::Medium, 10.5),
                color,
            );
        }
    } else if is_open_flowtime(fc.timer) {
        painter.text(
            Pos2::new(bar_left, label_y),
            Align2::LEFT_CENTER,
            "0",
            font(Weight::Medium, 10.5),
            fc.p.ink_muted,
        );
        for (index, (at_secs, label)) in [(FLOW_BREAK_CUE, "25"), (FLOW_RING, "60")]
            .into_iter()
            .enumerate()
        {
            let frac = at_secs as f32 / FLOW_RING as f32;
            let x = bar_left + bar_w * frac;
            let reached = fc.timer.status != Status::Idle && fc.elapsed >= at_secs;
            let reach_t = fc.reach_t(ui, index as u64, reached);
            let color = widgets::mix(fc.p.ink_muted, fc.p.rest, reach_t);
            if at_secs == FLOW_BREAK_CUE {
                painter.line_segment(
                    [
                        Pos2::new(x, bar_top - 3.0),
                        Pos2::new(x, bar_top + bar_h + 2.0),
                    ],
                    Stroke::new(1.0, color),
                );
            }
            let align = if at_secs == FLOW_RING {
                Align2::RIGHT_CENTER
            } else {
                Align2::CENTER_CENTER
            };
            painter.text(
                Pos2::new(x, label_y),
                align,
                label,
                font(Weight::Medium, 10.5),
                color,
            );
        }
    }
}

fn paint_editorial_rule(ui: &Ui, fc: &FaceCtx<'_>) {
    let painter = ui.painter();
    let center = fc.slot.center();
    let diameter = fc.slot.height();

    if fc.compact {
        let rule_w = (fc.slot.width() - 10.0).max(20.0);
        let rule_left = center.x - rule_w * 0.5;
        let rule_right = rule_left + rule_w;
        let size = widgets::fit_clock_size(ui, fc.clock, 16.0, 9.0, rule_w);
        let clock_layout = widgets::TabularClock::layout(painter, fc.clock, size, fc.p.ink);
        let digit_center = Pos2::new(center.x, center.y - 6.0);
        let digit_rect = Align2::CENTER_CENTER.anchor_size(digit_center, clock_layout.size);
        clock_layout.paint(painter, digit_rect.min, fc.p.ink);

        let rule_y = center.y + 10.0;
        painter.line_segment(
            [Pos2::new(rule_left, rule_y), Pos2::new(rule_right, rule_y)],
            Stroke::new(1.0, fc.p.line),
        );
        for x in [rule_left, rule_right] {
            painter.line_segment(
                [Pos2::new(x, rule_y - 3.0), Pos2::new(x, rule_y + 3.0)],
                Stroke::new(1.0, fc.p.ink_muted),
            );
        }
        let fill_end = rule_left + editorial_fill_width(rule_w, fc.head_fraction);
        if fill_end > rule_left {
            painter.line_segment(
                [Pos2::new(rule_left, rule_y), Pos2::new(fill_end, rule_y)],
                Stroke::new(2.5, fc.filled_color),
            );
        }
        return;
    }

    let rule_w = (diameter * 1.15).min(fc.slot.width()).max(180.0);
    let rule_left = center.x - rule_w * 0.5;
    let rule_right = rule_left + rule_w;
    let show_line = !fc.line.is_empty();

    let clock_center_y = center.y - if show_line { 24.0 } else { 14.0 };
    let size = widgets::fit_clock_size(ui, fc.clock, 92.0, 28.0, rule_w.max(24.0));
    let clock_layout = widgets::TabularClock::layout(painter, fc.clock, size, fc.p.ink);
    let digit_rect =
        Align2::CENTER_CENTER.anchor_size(Pos2::new(center.x, clock_center_y), clock_layout.size);
    clock_layout.paint(painter, digit_rect.min, fc.p.ink);

    let rule_y = center.y + 24.0;
    painter.line_segment(
        [Pos2::new(rule_left, rule_y), Pos2::new(rule_right, rule_y)],
        Stroke::new(1.5, fc.p.line),
    );
    for x in [rule_left, rule_right] {
        painter.line_segment(
            [Pos2::new(x, rule_y - 4.0), Pos2::new(x, rule_y + 4.0)],
            Stroke::new(1.0, fc.p.ink_muted),
        );
    }

    let markers = rule_marker_fractions(fc.timer);
    for (index, frac) in markers.iter().copied().enumerate() {
        let x = rule_left + rule_w * frac;
        let reached = if is_open_flowtime(fc.timer) {
            fc.timer.status != Status::Idle && fc.elapsed >= FLOW_BREAK_CUE
        } else {
            let at_secs = (fc.timer.target_secs as f32 * frac).round() as u64;
            fc.timer.status != Status::Idle && fc.elapsed >= at_secs
        };
        let reach_t = fc.reach_t(ui, index as u64, reached);
        let color = widgets::mix(fc.p.ink_muted, fc.p.rest, reach_t);
        painter.line_segment(
            [Pos2::new(x, rule_y - 3.5), Pos2::new(x, rule_y + 3.5)],
            Stroke::new(1.0, color),
        );
    }

    let fill_end = rule_left + editorial_fill_width(rule_w, fc.head_fraction);
    if fill_end > rule_left {
        painter.line_segment(
            [Pos2::new(rule_left, rule_y), Pos2::new(fill_end, rule_y)],
            Stroke::new(3.0, fc.filled_color),
        );
    }

    if fc.timer.status != Status::Idle && fc.head_fraction > 0.0 && fc.head_fraction < 1.0 {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(fill_end - 1.0, rule_y - 5.0),
                Vec2::new(2.0, 10.0),
            ),
            0.0,
            fc.filled_color,
        );
    }

    if fc.timer.status != Status::Idle {
        let sec_y = rule_y + 7.0;
        painter.line_segment(
            [Pos2::new(rule_left, sec_y), Pos2::new(rule_right, sec_y)],
            Stroke::new(1.0, widgets::mix(fc.p.line, fc.p.bg, 0.5)),
        );
        if fc.seconds_fraction > 0.0 {
            let sec_end = rule_left + editorial_fill_width(rule_w, fc.seconds_fraction);
            painter.line_segment(
                [Pos2::new(rule_left, sec_y), Pos2::new(sec_end, sec_y)],
                Stroke::new(1.5, widgets::mix(fc.filled_color, fc.p.bg, 0.4)),
            );
        }
    }

    let label_y = rule_y + 19.0;
    if is_open_flowtime(fc.timer) {
        let cue_x = rule_left + rule_w * (FLOW_BREAK_CUE as f32 / FLOW_RING as f32);
        let cue_reached = fc.timer.status != Status::Idle && fc.elapsed >= FLOW_BREAK_CUE;
        let cue_t = fc.reach_t(ui, 0, cue_reached);
        painter.text(
            Pos2::new(rule_left, label_y),
            Align2::LEFT_CENTER,
            "0",
            font(Weight::Medium, 10.5),
            fc.p.ink_muted,
        );
        painter.text(
            Pos2::new(cue_x, label_y),
            Align2::CENTER_CENTER,
            "25",
            font(Weight::Medium, 10.5),
            widgets::mix(fc.p.ink_muted, fc.p.rest, cue_t),
        );
        let hour_reached = fc.timer.status != Status::Idle && fc.elapsed >= FLOW_RING;
        let hour_t = fc.reach_t(ui, 1, hour_reached);
        painter.text(
            Pos2::new(rule_right, label_y),
            Align2::RIGHT_CENTER,
            "60",
            font(Weight::Medium, 10.5),
            widgets::mix(fc.p.ink_muted, fc.p.rest, hour_t),
        );
    } else if fc.timer.target_secs > 0 {
        let total_mins = fc.timer.target_secs / 60;
        let (left_label, right_label) = if is_draining_countdown(fc.timer) {
            (format!("{total_mins}"), "0".to_owned())
        } else {
            ("0".to_owned(), format!("{total_mins}"))
        };
        painter.text(
            Pos2::new(rule_left, label_y),
            Align2::LEFT_CENTER,
            left_label,
            font(Weight::Medium, 10.5),
            fc.p.ink_muted,
        );
        let end_reached = fc.timer.status != Status::Idle && fc.elapsed >= fc.timer.target_secs;
        let end_t = fc.reach_t(ui, 99, end_reached);
        painter.text(
            Pos2::new(rule_right, label_y),
            Align2::RIGHT_CENTER,
            right_label,
            font(Weight::Medium, 10.5),
            widgets::mix(fc.p.ink_muted, fc.p.rest, end_t),
        );
    }

    if show_line {
        painter.text(
            Pos2::new(center.x, rule_y + 39.0),
            Align2::CENTER_CENTER,
            fc.line,
            font(Weight::Medium, 12.0),
            fc.line_color,
        );
    }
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
    if is_open_flowtime(timer) {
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
            if is_open_flowtime(timer) {
                let cue_in = FLOW_BREAK_CUE.saturating_sub(elapsed);
                return (format!("break cue in {}", fmt_short(cue_in)), color);
            }
            if is_draining_countdown(timer) {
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
            let next_at = next_at.min(scale.total_secs);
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
    fn face_fraction_handles_fill_drain_and_flowtime_cap() {
        let idle_pomo = Timer::for_mode(Mode::Pomodoro, 1500);
        assert_eq!(face_fraction(&idle_pomo, 1_000), 0.0);

        let idle_count = Timer::for_mode(Mode::Countdown, 1500);
        assert_eq!(face_fraction(&idle_count, 1_000), 1.0);

        let mut s = state_with_task();
        s.settings.mode = Mode::Countdown;
        s.timer = Timer::for_mode(Mode::Countdown, 1200);
        assert!(timer::start(&mut s, Some(1), 1_000));
        let target = s.timer.target_secs;
        assert!(target >= 4);
        let quarter = target / 4;
        let expected_quarter = (target - quarter) as f32 / target as f32;
        assert!((face_fraction(&s.timer, 1_000 + quarter as i64) - expected_quarter).abs() < 1e-4);
        assert_eq!(face_fraction(&s.timer, 1_000 + target as i64), 0.0);

        let mut flow = state_with_task();
        flow.settings.mode = Mode::Flowtime;
        flow.timer = Timer::for_mode(Mode::Flowtime, 1500);
        assert!(timer::start(&mut flow, Some(1), 1_000));
        assert!((face_fraction(&flow.timer, 1_000 + 1_800) - 0.5).abs() < 1e-4);
        assert_eq!(face_fraction(&flow.timer, 1_000 + 7_200), 1.0);
    }

    #[test]
    fn arc_sweep_and_editorial_width_clamp_cleanly() {
        assert_eq!(arc_sweep_radians(-0.2), 0.0);
        assert_eq!(arc_sweep_radians(0.0), 0.0);
        assert!((arc_sweep_radians(0.5) - std::f32::consts::PI).abs() < 1e-5);
        assert!((arc_sweep_radians(1.0) - TAU).abs() < 1e-5);
        assert!((arc_sweep_radians(1.8) - TAU).abs() < 1e-5);

        assert_eq!(editorial_fill_width(240.0, -0.5), 0.0);
        assert_eq!(editorial_fill_width(240.0, 0.25), 60.0);
        assert_eq!(editorial_fill_width(240.0, 1.5), 240.0);
        assert_eq!(editorial_fill_width(-10.0, 0.5), 0.0);
    }

    #[test]
    fn linear_segment_bounds_stay_ordered_with_wider_chunk_gaps() {
        assert_eq!(
            linear_segment_bounds(10.0, 200.0, 0, 0, 1.0, None, 0.0),
            (10.0, 10.0)
        );
        let segs: Vec<(f32, f32)> = (0..60)
            .map(|i| linear_segment_bounds(0.0, 200.0, i, 60, 1.0, Some(12), 0.8))
            .collect();
        for (idx, (x0, x1)) in segs.iter().enumerate() {
            assert!(x1 > x0, "segment {idx} collapsed");
            assert!(*x0 >= 0.0 && *x1 <= 200.0);
            if idx > 0 {
                assert!(*x0 >= segs[idx - 1].1, "segment {idx} overlaps previous");
            }
        }
        let interior_gap = segs[1].0 - segs[0].1;
        let boundary_gap = segs[12].0 - segs[11].1;
        assert!(boundary_gap > interior_gap);
    }

    #[test]
    fn rule_marker_fractions_reflect_scale_and_flowtime_cue() {
        let pomo = Timer::for_mode(Mode::Pomodoro, 1500);
        let pomo_marks = rule_marker_fractions(&pomo);
        assert_eq!(pomo_marks.len(), 4);
        assert!((pomo_marks[0] - 0.2).abs() < 1e-5);
        assert!((pomo_marks[3] - 0.8).abs() < 1e-5);

        let count = Timer::for_mode(Mode::Countdown, 1200);
        assert_eq!(rule_marker_fractions(&count), vec![0.25, 0.5, 0.75]);

        let flow = Timer::for_mode(Mode::Flowtime, 0);
        let flow_marks = rule_marker_fractions(&flow);
        assert_eq!(flow_marks.len(), 1);
        assert!((flow_marks[0] - FLOW_BREAK_CUE as f32 / FLOW_RING as f32).abs() < 1e-5);
    }

    #[test]
    fn preview_timer_is_fixed_partial_pomodoro() {
        let preview = preview_timer();
        assert_eq!(preview.mode, Mode::Pomodoro);
        assert_eq!(preview.phase, Phase::Focus);
        assert_eq!(preview.status, Status::Running);
        assert_eq!(fmt_clock(preview.remaining(PREVIEW_NOW)), "17:32");
        assert_eq!(filled_blocks(&preview, PREVIEW_NOW), 18);
        let frac = face_fraction(&preview, PREVIEW_NOW);
        assert!(frac > 0.25 && frac < 0.35);
    }

    #[test]
    fn paused_line_wins_over_break_and_due_states() {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let mut flow = state_with_task();
        flow.settings.mode = Mode::Flowtime;
        flow.timer = Timer::for_mode(Mode::Flowtime, 1500);
        assert!(timer::start(&mut flow, Some(1), 1_000));
        let due_at = 1_000 + FLOW_BREAK_CUE as i64 + 60;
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
        assert_eq!(scale(Mode::Pomodoro, 1500), Some((1500, 300, 5)));
        assert_eq!(scale(Mode::Pomodoro, 300), Some((300, 60, 5)));
        assert_eq!(scale(Mode::Pomodoro, 900), Some((900, 180, 5)));
        assert_eq!(scale(Mode::Countdown, 600), Some((600, 120, 5)));
        assert_eq!(scale(Mode::Countdown, 1200), Some((1200, 300, 4)));
        assert_eq!(scale(Mode::Countdown, 3600), Some((3600, 600, 6)));
        assert_eq!(scale(Mode::Countdown, 10800), Some((10800, 1800, 6)));
        assert_eq!(scale(Mode::Flowtime, 0), None);
    }

    #[test]
    fn running_line_counts_to_the_next_chunk() {
        let p = crate::theme::palette(crate::model::Theme::Light);
        let mut s = state_with_task();
        assert!(timer::start(&mut s, Some(1), 1_000));
        assert_eq!(
            default_line(&s.timer, 1_000 + 448, &p).0,
            "7:28 done · next 10 in 2:32"
        );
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
