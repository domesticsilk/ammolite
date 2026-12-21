use egui::emath::easing::{cubic_in_out, cubic_out};
use egui::{Color32, Context, Id};

use crate::ui::widgets::mix;

pub const FAST: f32 = 0.12;
pub const PRESS: f32 = 0.08;
pub const STANDARD: f32 = 0.18;
pub const FADE: f32 = 0.16;
pub const SLOW: f32 = 0.22;

fn reduced_id() -> Id {
    Id::unique("ammolite_reduced_motion")
}

pub fn duration(reduced: bool, secs: f32) -> f32 {
    if reduced {
        0.0
    } else {
        secs
    }
}

pub fn expand(ctx: &Context, id: Id, target: bool, secs: f32, reduced: bool) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, target, duration(reduced, secs), cubic_out)
}

pub fn ease(ctx: &Context, id: Id, target: bool, secs: f32, reduced: bool) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, target, duration(reduced, secs), cubic_in_out)
}

pub fn progress(start: f64, now: f64, secs: f32, reduced: bool) -> f32 {
    if reduced {
        return 1.0;
    }
    if secs <= 0.0 {
        return 1.0;
    }
    let t = ((now - start) / secs as f64).clamp(0.0, 1.0) as f32;
    cubic_out(t)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub from: f32,
    pub to: f32,
    pub start: f64,
}

pub fn update_tween(prev: Option<Tween>, target: f32, now: f64, secs: f32, reduced: bool) -> Tween {
    if reduced {
        return Tween {
            from: target,
            to: target,
            start: now,
        };
    }
    match prev {
        None => Tween {
            from: target,
            to: target,
            start: now,
        },
        Some(prev) if prev.to == target => prev,
        Some(prev) => Tween {
            from: tween_sample(prev, now, secs, reduced),
            to: target,
            start: now,
        },
    }
}

pub fn tween_sample(tween: Tween, now: f64, secs: f32, reduced: bool) -> f32 {
    if reduced || tween.from == tween.to {
        return tween.to;
    }
    tween.from + (tween.to - tween.from) * progress(tween.start, now, secs, false)
}

pub fn mix_state(
    rest: Color32,
    hover: Color32,
    press: Color32,
    hover_t: f32,
    press_t: f32,
) -> Color32 {
    mix(mix(rest, hover, hover_t), press, press_t)
}

pub fn set_reduced(ctx: &Context, reduced: bool) {
    ctx.data_mut(|data| data.insert_temp(reduced_id(), reduced));
}

pub fn reduced(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp(reduced_id()).unwrap_or(false))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RingTransition {
    pub last_filled: usize,
    pub prev_filled: usize,
    pub fade_count: usize,
    pub start: f64,
}

pub fn update_ring(prev: Option<RingTransition>, filled: usize, now: f64) -> RingTransition {
    let Some(prev) = prev else {
        return RingTransition {
            last_filled: filled,
            prev_filled: filled,
            fade_count: 0,
            start: now,
        };
    };
    if filled == prev.last_filled {
        return prev;
    }
    RingTransition {
        last_filled: filled,
        prev_filled: prev.last_filled,
        fade_count: prev.last_filled.abs_diff(filled),
        start: now,
    }
}

pub fn ring_progress(transition: RingTransition, now: f64, reduced: bool) -> f32 {
    progress(transition.start, now, STANDARD, reduced)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickTransition {
    pub signature: u64,
    pub tick: u64,
    pub from_ring: f32,
    pub to_ring: f32,
    pub from_seconds: f32,
    pub to_seconds: f32,
    pub start: f64,
}

fn snap_tick(signature: u64, tick: u64, ring: f32, seconds: f32) -> TickTransition {
    TickTransition {
        signature,
        tick,
        from_ring: ring,
        to_ring: ring,
        from_seconds: seconds,
        to_seconds: seconds,
        start: f64::NEG_INFINITY,
    }
}

pub fn update_tick(
    prev: Option<TickTransition>,
    signature: u64,
    tick: u64,
    ring: f32,
    seconds: f32,
    now: f64,
) -> TickTransition {
    let Some(prev) = prev else {
        return snap_tick(signature, tick, ring, seconds);
    };
    if prev.signature == signature && prev.tick == tick {
        return prev;
    }
    if prev.signature == signature && prev.tick.checked_add(1) == Some(tick) {
        return TickTransition {
            signature,
            tick,
            from_ring: prev.to_ring,
            to_ring: ring,
            from_seconds: prev.to_seconds,
            to_seconds: seconds,
            start: now,
        };
    }
    snap_tick(signature, tick, ring, seconds)
}

pub fn tick_sample(transition: TickTransition, now: f64, reduced: bool) -> (f32, f32, f32) {
    let p = if reduced || !transition.start.is_finite() {
        1.0
    } else {
        cubic_in_out(((now - transition.start) / STANDARD as f64).clamp(0.0, 1.0) as f32)
    };
    let ring = transition.from_ring + (transition.to_ring - transition.from_ring) * p;
    let seconds = transition.from_seconds + (transition.to_seconds - transition.from_seconds) * p;
    (ring, seconds, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authoritative_durations_and_reduced_motion() {
        assert_eq!(
            (FAST, PRESS, STANDARD, FADE, SLOW),
            (0.12, 0.08, 0.18, 0.16, 0.22)
        );
        assert_eq!(duration(true, SLOW), 0.0);
        assert_eq!(duration(false, SLOW), SLOW);
        for secs in [FAST, PRESS, STANDARD, FADE, SLOW] {
            assert_eq!(duration(true, secs), 0.0);
            assert_eq!(duration(false, secs), secs);
        }
    }

    #[test]
    fn progress_reaches_endpoints_and_reduced_is_instant() {
        let start = 10.0;
        assert_eq!(progress(start, start, SLOW, false), 0.0);
        assert_eq!(progress(start, start + SLOW as f64, SLOW, false), 1.0);
        assert_eq!(progress(start, start + 10.0, SLOW, false), 1.0);
        assert_eq!(progress(start, start, SLOW, true), 1.0);
        assert_eq!(progress(start, start, 0.0, false), 1.0);
    }

    #[test]
    fn mix_state_hits_rest_hover_and_press_endpoints() {
        let rest = Color32::from_rgb(10, 20, 30);
        let hover = Color32::from_rgb(100, 110, 120);
        let press = Color32::from_rgb(200, 210, 220);
        assert_eq!(mix_state(rest, hover, press, 0.0, 0.0), rest);
        assert_eq!(mix_state(rest, hover, press, 1.0, 0.0), hover);
        assert_eq!(mix_state(rest, hover, press, 1.0, 1.0), press);
        let mid = mix_state(rest, hover, press, 0.5, 0.5);
        assert!(mid != rest && mid != hover && mid != press);
    }

    #[test]
    fn ring_transition_tracks_growth_shrink_and_steady_state() {
        let first = update_ring(None, 10, 1.0);
        assert_eq!(first.last_filled, 10);
        assert_eq!(first.prev_filled, 10);
        assert_eq!(first.fade_count, 0);
        assert_eq!(first.start, 1.0);
        assert_eq!(update_ring(Some(first), 10, 2.0), first);

        let grown = update_ring(Some(first), 15, 2.0);
        assert_eq!(grown.last_filled, 15);
        assert_eq!(grown.prev_filled, 10);
        assert_eq!(grown.fade_count, 5);
        assert_eq!(grown.start, 2.0);

        let cleared = update_ring(Some(grown), 0, 3.0);
        assert_eq!(cleared.last_filled, 0);
        assert_eq!(cleared.prev_filled, 15);
        assert_eq!(cleared.fade_count, 15);
        assert_eq!(cleared.start, 3.0);

        assert_eq!(ring_progress(grown, 2.0, false), 0.0);
        assert_eq!(ring_progress(grown, 2.0 + STANDARD as f64, false), 1.0);
        assert_eq!(ring_progress(grown, 2.0, true), 1.0);
    }

    #[test]
    fn tick_transition_snaps_first_and_same_tick() {
        let first = update_tick(None, 7, 100, 0.1, 0.2, 10.0);
        assert_eq!(first.signature, 7);
        assert_eq!(first.tick, 100);
        assert_eq!(first.start, f64::NEG_INFINITY);
        assert_eq!(tick_sample(first, 10.0, false), (0.1, 0.2, 1.0));

        let same = update_tick(Some(first), 7, 100, 0.5, 0.6, 50.0);
        assert_eq!(same, first);
    }

    #[test]
    fn tick_transition_interpolates_consecutive_ticks() {
        let first = update_tick(None, 7, 100, 0.1, 0.2, 10.0);
        let next = update_tick(Some(first), 7, 101, 0.2, 0.3, 11.0);
        assert_eq!(next.from_ring, 0.1);
        assert_eq!(next.to_ring, 0.2);
        assert_eq!(next.from_seconds, 0.2);
        assert_eq!(next.to_seconds, 0.3);
        assert_eq!(next.start, 11.0);

        let start_sample = tick_sample(next, 11.0, false);
        assert!((start_sample.0 - 0.1).abs() < 1e-6);
        assert!((start_sample.1 - 0.2).abs() < 1e-6);
        assert_eq!(start_sample.2, 0.0);

        let end_sample = tick_sample(next, 11.0 + STANDARD as f64, false);
        assert!((end_sample.0 - 0.2).abs() < 1e-6);
        assert!((end_sample.1 - 0.3).abs() < 1e-6);
        assert_eq!(end_sample.2, 1.0);

        let reduced_sample = tick_sample(next, 11.0, true);
        assert!((reduced_sample.0 - 0.2).abs() < 1e-6);
        assert!((reduced_sample.1 - 0.3).abs() < 1e-6);
        assert_eq!(reduced_sample.2, 1.0);
    }

    #[test]
    fn tick_transition_snaps_jumps_backwards_and_signature_changes() {
        let first = update_tick(None, 7, 100, 0.1, 0.2, 10.0);

        let jumped = update_tick(Some(first), 7, 105, 0.9, 0.8, 12.0);
        assert_eq!(jumped.start, f64::NEG_INFINITY);
        assert_eq!(tick_sample(jumped, 12.0, false), (0.9, 0.8, 1.0));

        let back = update_tick(Some(first), 7, 99, 0.3, 0.4, 13.0);
        assert_eq!(back.start, f64::NEG_INFINITY);
        assert_eq!(tick_sample(back, 13.0, false), (0.3, 0.4, 1.0));

        let changed = update_tick(Some(first), 8, 101, 0.5, 0.6, 14.0);
        assert_eq!(changed.start, f64::NEG_INFINITY);
        assert_eq!(tick_sample(changed, 14.0, false), (0.5, 0.6, 1.0));
    }

    #[test]
    fn tween_snaps_first_target_and_interpolates_changes() {
        let first = update_tween(None, 4.0, 1.0, STANDARD, false);
        assert_eq!(
            first,
            Tween {
                from: 4.0,
                to: 4.0,
                start: 1.0
            }
        );
        assert_eq!(tween_sample(first, 1.0, STANDARD, false), 4.0);

        let moved = update_tween(Some(first), 10.0, 2.0, STANDARD, false);
        assert_eq!(moved.from, 4.0);
        assert_eq!(moved.to, 10.0);
        assert_eq!(moved.start, 2.0);
        assert_eq!(tween_sample(moved, 2.0, STANDARD, false), 4.0);
        assert_eq!(
            tween_sample(moved, 2.0 + STANDARD as f64, STANDARD, false),
            10.0
        );
        let mid = tween_sample(moved, 2.0 + STANDARD as f64 / 2.0, STANDARD, false);
        assert!(mid > 7.0 && mid < 10.0, "mid {mid}");
    }

    #[test]
    fn tween_retargets_from_current_value_without_jump() {
        let first = update_tween(None, 0.0, 5.0, STANDARD, false);
        let moving = update_tween(Some(first), 10.0, 5.0, STANDARD, false);
        let mid_t = 5.0 + STANDARD as f64 / 2.0;
        let current = tween_sample(moving, mid_t, STANDARD, false);
        let retarget = update_tween(Some(moving), 0.0, mid_t, STANDARD, false);
        assert_eq!(retarget.to, 0.0);
        assert_eq!(retarget.start, mid_t);
        assert!((retarget.from - current).abs() < 1e-5);
        assert!((tween_sample(retarget, mid_t, STANDARD, false) - current).abs() < 1e-5);
        assert_eq!(
            tween_sample(retarget, mid_t + STANDARD as f64, STANDARD, false),
            0.0
        );
    }

    #[test]
    fn tween_reduced_and_repeated_targets_are_exact() {
        let first = update_tween(None, 4.0, 1.0, STANDARD, false);
        assert_eq!(update_tween(Some(first), 4.0, 9.0, STANDARD, false), first);
        let reduced = update_tween(Some(first), 10.0, 2.0, STANDARD, true);
        assert_eq!(
            reduced,
            Tween {
                from: 10.0,
                to: 10.0,
                start: 2.0
            }
        );
        let moved = update_tween(Some(first), 10.0, 2.0, STANDARD, false);
        assert_eq!(tween_sample(moved, 2.0, STANDARD, true), 10.0);
        assert_eq!(
            tween_sample(moved, 2.0 + STANDARD as f64, STANDARD, false),
            10.0
        );
    }

    #[test]
    fn tick_glide_eases_in_and_out() {
        let first = update_tick(None, 7, 100, 0.1, 0.2, 10.0);
        let next = update_tick(Some(first), 7, 101, 0.2, 0.3, 11.0);
        let mid = tick_sample(next, 11.0 + STANDARD as f64 / 2.0, false);
        assert!((mid.0 - 0.15).abs() < 1e-5, "ring {}", mid.0);
        assert!((mid.1 - 0.25).abs() < 1e-5, "seconds {}", mid.1);
        assert!((mid.2 - 0.5).abs() < 1e-5, "progress {}", mid.2);
    }
}
