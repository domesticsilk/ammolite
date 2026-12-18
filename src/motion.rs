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
}
