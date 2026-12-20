# Main-Page Motion Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the Main page's existing transitions feel deliberate and continuous without changing Ammolite's quiet instrument style or its five motion durations.

**Architecture:** Add one pure tick-transition helper to `src/motion.rs`; integrate it and scale-marker fades in `src/ui/dial.rs`; fix mode-track clipping and press offsets in `src/ui/console.rs`, `src/ui/widgets.rs`, `src/ui/ledger.rs`, and `src/ui/window.rs`; add a clipped Done reveal and eased row affordances in `src/ui/ledger.rs`; give Main the existing view-entry treatment in `src/ui/mod.rs`. Update `DESIGN.md` with the new uses of existing durations. Reduced motion remains instant everywhere.

**Tech Stack:** Rust, egui / eframe 0.37, existing `crate::motion` helpers, Xvfb + Python harness under `/tmp/opencode/verify10` for live checks.

**Spec:** `docs/superpowers/specs/2026-12-20-ammolite-motion-polish-design.md`

## Global Constraints

- Durations stay exactly `FAST = 0.12`, `PRESS = 0.08`, `STANDARD = 0.18`, `FADE = 0.16`, `SLOW = 0.22`.
- Reduced motion makes every new animation and endpoint instant.
- No new dependencies, palette tokens, fonts, shadows, glows, gradients, digit rolls, chart animation, theme crossfade, or looping motion.
- No timer/state/export/schema changes. No text copy changes except `DESIGN.md`.
- Keep 44 px targets, focus order, AccessKit labels, hit-test behavior, and the 360/430/600/1000 px layout behavior.
- Do not commit. The working tree already contains owner bugfixes and screenshot changes; do not revert or overwrite them.
- No em dash (U+2014) in source, docs, or copy.

## Review Focus

- Clock jumps, mode/phase/status/target changes, and Added/removed rows must snap or stay coherent rather than sweep across stale geometry.
- Dial digits and filled block counts must remain exact integer state; only the head dot and inner seconds arc interpolate.
- Mode-track collapse must never show visibly clipped text, and its controls must not remain clickable once running.
- Done-fold rows must remain clipped and clickable only in their visible area, including mid-reveal and while closing.
- First launch of Main must not animate; returning from a subview must, under both light and dark themes and Reduced.

---

### Task 1: Tick transition helper

**Files:**
- Modify: `src/motion.rs`

**Interfaces:**
- Consumes: existing `progress`, `STANDARD`, `cubic_out`.
- Produces: `pub struct TickTransition { pub signature: u64, pub tick: u64, pub from_ring: f32, pub to_ring: f32, pub from_seconds: f32, pub to_seconds: f32, pub start: f64 }`, `pub fn update_tick(prev: Option<TickTransition>, signature: u64, tick: u64, ring: f32, seconds: f32, now: f64) -> TickTransition`, `pub fn tick_sample(transition: TickTransition, now: f64, reduced: bool) -> (f32, f32, f32)` returning `(ring, seconds, progress)`.

- [ ] **Step 1: Write failing tests in `src/motion.rs`**

Add tests that pin:
- `update_tick(None, 7, 100, 0.1, 0.2, 10.0)` sampled at `10.0` returns `(0.1, 0.2, 1.0)`.
- Same signature and `tick + 1` from that state returns `from_ring == 0.1`, `to_ring == 0.2`, `from_seconds == 0.2`, `to_seconds == 0.3`, `start == 11.0`; sampling at `11.0` is `(0.1, 0.2, 0.0)`, at `11.0 + STANDARD as f64` is `(0.2, 0.3, 1.0)`, and under `reduced = true` is `(0.2, 0.3, 1.0)` at `11.0`.
- Same signature and same tick returns the previous struct unchanged even with a later `now`.
- A jump from tick 100 to 105, a backwards tick, and a changed signature snap to the new values with progress `1.0`.

- [ ] **Step 2: Run the test to verify failure**

Run: `cargo test motion::tests::tick_transition -q`
Expected: compile failure for the missing `TickTransition` / `update_tick` / `tick_sample` API.

- [ ] **Step 3: Implement the helper**

Use a private `snap_tick(signature, tick, ring, seconds) -> TickTransition` with `start = f64::NEG_INFINITY` so progress starts at 1. `update_tick` rules:
- `prev == None` -> snap.
- same signature and same tick -> return `prev`.
- same signature and `prev.tick.checked_add(1) == Some(tick)` -> animate from `prev.to_ring` / `prev.to_seconds` to the current values with `start = now`.
- everything else -> snap.

`tick_sample` computes `p = progress(transition.start, now, STANDARD, reduced)` and linearly interpolates each from/to pair by `p`, returning `(ring, seconds, p)`.

- [ ] **Step 4: Run the motion tests**

Run: `cargo test motion::tests -q`
Expected: all pass, including the existing ring-transition and duration tests.

---

### Task 2: Dial tick glide and scale-marker fades

**Files:**
- Modify: `src/ui/dial.rs`

**Interfaces:**
- Consumes: Task 1 `TickTransition`, `update_tick`, `tick_sample`, existing `motion::ease` / `FAST` / `reduced`.
- Produces: private `dial_signature(timer: &Timer) -> u64`; internal dial state under `Id::unique("ammolite_dial_tick_transition")`; no public API change.

- [ ] **Step 1: Add failing test for the signature**

In `src/ui/dial.rs` tests, assert `dial_signature` differs when mode, phase, status, or target changes, and that `dial_signature` is stable for identical timers.

- [ ] **Step 2: Integrate the tick transition**

- Compute `signature = dial_signature(timer)`, read the previous `TickTransition` from `ctx.data` under `Id::unique("ammolite_dial_tick_transition")`, call `update_tick` with `elapsed` (the integer `timer.now_elapsed(now)`), raw ring fraction, and `(elapsed % 60) as f32 / 60.0`, then store it back.
- Compute `(ring_fraction, seconds_fraction, tick_p) = motion::tick_sample(tick, anim_now, reduced)`. If `tick_p < 1.0`, call `ui.ctx().request_repaint()`.
- Use `ring_fraction` for the head-dot fraction: Countdown keeps `1.0 - ring_fraction`, others use `ring_fraction`. Keep `filled_blocks(timer, now)` and the clock digits on raw integer state.
- Replace the inner seconds arc's `(elapsed % 60)` fraction with `seconds_fraction`. Keep the faint 1.5 px track circle and 2 px arc stroke.

- [ ] **Step 3: Fade reached scale markers and labels**

- For each scale chunk dot/label and each Flowtime cue marker, compute `reach_t = motion::ease(ctx, Id::unique(("ammolite_dial_reach", mode_tag, phase_tag, chunk_index)), reached, motion::FAST, reduced)`.
- Paint the dot and label with `widgets::mix(p.ink_muted, p.rest, reach_t)`. Keep the same positions, text, and AccessKit label.

- [ ] **Step 4: Run dial and motion tests**

Run: `cargo test ui::dial::tests motion::tests -q`
Expected: all pass.

---

### Task 3: Eased press offsets, mode-track content fade

**Files:**
- Modify: `src/ui/widgets.rs` (`button`)
- Modify: `src/ui/ledger.rs` (`quick_add` Add button shift)
- Modify: `src/ui/window.rs` (`button` glyph shift)
- Modify: `src/ui/console.rs` (`mode_track`)

**Interfaces:**
- Consumes: existing `state_times`, `press_t`, `motion::ease`, `motion::expand`, `mode_track_visible_height`.
- Produces: no public API change; remove the unused raw `pressed`-based shift variables where `press_t` replaces them.

- [ ] **Step 1: Update three press offsets**

- `widgets::button`: `let shift = press_t;`
- `ledger::quick_add`: `let add_shift = if enabled { add_press_t } else { 0.0 };`
- `window::button`: `let shift = press_t;`

- [ ] **Step 2: Separate mode-track height and content opacity**

In `mode_track`:
- Keep `let visible_height = mode_track_visible_height(t);` but compute `t = motion::ease(ctx, Id::unique("ammolite_mode_track_visible"), idle, motion::STANDARD, reduced)` so height uses cubic-in-out.
- Compute `let content_t = motion::expand(ctx, Id::unique("ammolite_mode_track_content"), idle, motion::FAST, reduced);`.
- Keep allocation and geometry using `t`; use `track_ui.multiply_opacity(content_t)` instead of `t`. Keep `let idle = mode_track_target(...)` and the `if idle && response.clicked()` guard unchanged.

- [ ] **Step 3: Run UI tests**

Run: `cargo test ui::console::tests ui::widgets::tests ui::window::tests ui::ledger::tests -q`
Expected: all existing tests pass.

---

### Task 4: Done fold reveal and rotating chevron

**Files:**
- Modify: `src/ui/ledger.rs`

**Interfaces:**
- Consumes: `motion::expand`, `motion::FADE`, `motion::reduced`, `motion::ease`, `motion::FAST`, existing `ROW_HEIGHT`, `done_row`, `done_fold`.
- Produces: private `done_reveal_height(count: usize, reveal: f32) -> f32`.

- [ ] **Step 1: Write failing helper test**

```rust
#[test]
fn done_reveal_height_scales_and_clamps() {
    assert_eq!(done_reveal_height(0, 0.5), 0.0);
    assert_eq!(done_reveal_height(3, 0.0), 0.0);
    assert_eq!(done_reveal_height(3, 1.0), 3.0 * ROW_HEIGHT);
    assert_eq!(done_reveal_height(3, 2.0), 3.0 * ROW_HEIGHT);
    assert!((done_reveal_height(2, 0.5) - ROW_HEIGHT).abs() < 0.001);
}
```

- [ ] **Step 2: Run the test to verify failure**

Run: `cargo test ui::ledger::tests::done_reveal_height -q`
Expected: compile failure for the missing helper.

- [ ] **Step 3: Implement the clipped reveal and chevron rotation**

- Add `done_reveal_height(count, reveal) = count as f32 * ROW_HEIGHT * reveal.clamp(0.0, 1.0)`.
- Replace the old per-row fade loop with one `let reveal = motion::expand(ctx, Id::unique("ammolite_done_fold_reveal"), app.done_open, motion::FADE, reduced);`.
- When `done_reveal_height(done.len(), reveal) > 0.0`: allocate that height and width; build a child `Ui` at the clip rect's top-left with full size `width x (done.len() * ROW_HEIGHT)` and top-down layout; set its clip rect to the intersection of the visible allocation and parent clip rect; call `rows_ui.multiply_opacity(reveal)`; render every `done_row` in order into it. Keep closing frames painting while `reveal > 0.0`.
- In `done_fold`, compute `open_t = motion::expand(ctx, Id::unique("ammolite_done_fold_chevron"), app.done_open, motion::FADE, reduced)` and rotate the existing right-pointing triangle clockwise by `FRAC_PI_2 * open_t` around its center. Keep the same label, state text, and click toggle.

- [ ] **Step 4: Run ledger tests**

Run: `cargo test ui::ledger::tests -q`
Expected: all pass.

---

### Task 5: Row affordances fade

**Files:**
- Modify: `src/ui/ledger.rs` (`open_row`)

**Interfaces:**
- Consumes: `motion::ease`, `motion::FAST`, `motion::reduced`, `widgets::overlay`, existing `delete_rect`, `row_hovered`, `selected`, `bound`, `active`.
- Produces: no public API change; animation ids `row_delete_show`, `bound`, and `active`.

- [ ] **Step 1: Ease active title color and bound marker**

- Compute `active_t = motion::ease(ctx, row_resp.id.with("active"), active, motion::FAST, reduced)` and `bound_t = motion::ease(ctx, row_resp.id.with("bound"), bound, motion::FAST, reduced)`.
- Set `title_text_x = title_x + 10.0 * bound_t`.
- Paint the bound marker only when `bound_t > 0.0`, using `widgets::overlay(p.accent, bound_t)`.
- Mix the inactive title color from `p.ink` toward `mix(p.ink, p.bg, 0.38)` by `active_t`.

- [ ] **Step 2: Ease delete affordance in and out**

- Compute `delete_target = !active && (row_hovered || selected)` and `delete_t = motion::ease(ctx, ui.scope_id().with(("row_delete_show", task.id)), delete_target, motion::FAST, reduced)`.
- When `delete_t > 0.0`, draw the fading affordance. Interact over `del_rect` only while `delete_target` is true; during fade-out paint only, so a target that is disappearing cannot intercept a click. Fade the X strokes using `widgets::overlay(base_color, delete_t)`, fade the hover box with `hover_t * delete_t`, and report AccessKit / handle click only when `delete_target`.

- [ ] **Step 3: Run ledger tests**

Run: `cargo test ui::ledger::tests -q`
Expected: all pass.

---

### Task 6: Main return entry

**Files:**
- Modify: `src/ui/mod.rs`

**Interfaces:**
- Consumes: `view_entry`, `clear_view_entry`, `motion::SLOW`, `TSTransform`.
- Produces: private `main_view_entry(ctx: &Context) -> f32`, `main_view(...)`, `main_content(...)`; `wide` and `narrow` gain a `progress: f32` argument.

- [ ] **Step 1: Write failing test**

In `src/ui/mod.rs` tests:
```rust
#[test]
fn main_entry_skips_first_launch_then_animates_after_clear() {
    let ctx = Context::default();
    assert_eq!(main_view_entry(&ctx), 1.0);
    let returned = main_view_entry(&ctx);
    assert!(returned < 1.0);
    clear_view_entry(&ctx, "main");
    let again = main_view_entry(&ctx);
    assert!(again < 1.0);
}
```

- [ ] **Step 2: Run the test to verify failure**

Run: `cargo test ui::tests::main_entry -q`
Expected: compile failure for missing `main_view_entry`.

- [ ] **Step 3: Implement Main entry and apply opacity inside scrolls**

- `main_view_entry`: use `Id::unique("ammolite_main_booted")`; if absent, insert `true` and return `1.0`; otherwise return `view_entry(ctx, "main")`.
- Add `(View::Main, "main")` to the `clear_view_entry` loop.
- Main branch: call `main_view(...)`. If `progress < 1.0`, wrap `main_content` in `ui.with_visual_transform(TSTransform::from_translation(Vec2::new((1.0 - progress) * 10.0, 0.0)), ...)`.
- Pass `progress` into `wide` and `narrow`. Inside each `ScrollArea` closure, after `ui.set_width(width)`, call `ui.multiply_opacity(progress)` when `progress < 1.0` before rendering console/ledger. Keep all layout math and scroll ids unchanged.

- [ ] **Step 4: Run ui tests**

Run: `cargo test ui::tests ui::dial::tests ui::console::tests ui::ledger::tests -q`
Expected: all pass.

---

### Task 7: Documentation and full verification

**Files:**
- Modify: `DESIGN.md`

- [ ] **Step 1: Update `DESIGN.md` motion section**

Update the duration table uses: `FAST` includes reached dial scale markers, row delete/bound/title fades; `STANDARD` includes mode-track collapse, dial block transitions, and the one-second tick glide; `FADE` includes Done fold reveal, chevron rotation, and done-row fade; `SLOW` includes dial phase crossfade, Settings/Stats/Focus entry, and Main return entry. Record that mode-track height uses cubic-in-out so content (FAST cubic-out) fades before the track is shorter than its 44 px row, that dial tick frames are requested only while the glide is active before returning to the 200 ms baseline, and that press offsets follow `press_t`. Remove the stale blanket claim that the running timer never requests extra frames during active transitions if it conflicts; keep the 200 ms baseline statement clear.

- [ ] **Step 2: Run formatting, lint, tests, compile checks**

Run:
```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --quiet
cargo check --target x86_64-pc-windows-gnu
cargo build --release
```
Expected: all pass; test count at least the previous 177 plus new motion/dial/ledger/ui tests. No source warning in clippy.

- [ ] **Step 3: Live Xvfb checks**

Use `DISPLAY=:99` and `/tmp/opencode/verify10/harness.py` / `seed.py` with the rebuilt binary:
- First launch Main: first captured frame is final state (no slide/fade).
- Start timer: capture mode-track collapse mid-frames (text fades before clip), Stop button appears, bound marker/title inset ease, dial tick moves the head/seconds arc and holds after settling.
- Cross a dial chunk boundary (use a short Flowtime/Pomodoro fixture or elapsed state) and check marker/label fade to moss, block fade, and no loop.
- Done fold: open and close; rows reveal/collapse smoothly, stay clipped, and a done row click still works once open.
- Row hover/selected delete X fades in/out; leaving row does not let a fading target swallow a click.
- Return from Settings/Stats/Focus to Main: entry fades/slides; reduced motion makes every check instant; test light and dark at 360x520, 430x760, 600x900, and 1000x900.
- Leave existing `docs/screenshots/` files untouched; write temporary captures under `/tmp/opencode/`.

- [ ] **Step 4: Record verification result**

Report commands and live observations in the final response. Do not claim Windows runtime verification.
