# Ammolite: Main-page motion polish

Date: 2026-12-20
Status: proposed for owner approval
Branch: `feat/maia-themes` (current v0.2.0 checkout with uncommitted bugfixes)

## Intent and why

The owner asked to improve the animations, especially on the Main page. The current motion direction (`MOTION 2`) is already calm and functional: hover colors ease, dial blocks fade, phase colors crossfade, and Settings/Stats/Focus enter with a short fade and slide. The rough spots are the remaining abrupt changes and one clipped collapse. This pass completes those transitions without turning the instrument into a showcase.

## Goals

- Make pointer press feedback eased instead of snapping: the existing 1 px content shift follows `press_t`.
- Keep mode-track text from clipping while the track collapses; separate content fade from height collapse.
- Ease the dial head dot and inner seconds arc between consecutive one-second ticks, and fade dial scale markers/labels when a chunk is reached.
- Reveal and collapse the Done fold smoothly with a rotating chevron, while keeping rows actionable.
- Fade row affordances that currently pop: the delete target and the bound-task marker, including its title inset.
- Give the Main view the same short entry transition as Settings/Stats/Focus when returning from a subview, without animating first launch.

## Non-goals

- No change to timer logic, session recording, task ordering, shortcuts, `STATE_VERSION`, or saved state.
- No new palette tokens, dependencies, fonts, shadows, glows, gradients, or transparency layers beyond existing token blends.
- No animated clock digits, chart entrances, theme crossfades, looping motion, or idle decoration.
- No change to hit-target sizes, focus order, hover/selection semantics, AccessKit labels, or layout breakpoints.
- No Windows executable; Windows stays a compile check only.

## Anti-goals

- An overshoot, bounce, spring, pulse, or ripple that loops.
- Text visibly clipped while the mode track or Done fold animates.
- Motion that remains active under Reduced.
- Uppercase copy, em dashes (U+2014), or new decorative elements.

## Constraints

- The five authoritative durations stay unchanged: `FAST` 0.12 s, `PRESS` 0.08 s, `STANDARD` 0.18 s, `FADE` 0.16 s, `SLOW` 0.22 s. Reduced makes every duration zero and every endpoint instant.
- Easing stays cubic-out for expansion/fades and ease-in-out for color changes, except the mode-track height uses ease-in-out so its content can fade before geometry becomes shorter than a row; this is recorded in `DESIGN.md`.
- The 200 ms running-timer repaint remains the baseline. The dial tick glide requests frames only during its active `STANDARD` window and stops once settled.
- All endpoints use existing palette tokens and keep the verified contrast pairs. Mid-transition frames use blends of those tokens.
- Layout and target geometry remain unchanged at 360, 430, 600, and 1000 px widths in light and dark themes.

## Approaches considered

- **A. Motion polish (owner selected):** ease the remaining abrupt state changes, add a short dial tick glide and scale fades, fix the mode-track clip, smooth Done and row affordances, and align Main return entry with the other views. Keeps the quiet instrument character and the existing motion constants.
- **B. Small fixes only:** ease press feedback, fix mode-track clipping, and smooth Done reveal; leave the dial tick jump and row affordances alone. Smaller diff, but leaves the main focal dial feeling stepwise.
- **C. More expressive motion:** add task add/remove row animations and a more continuous dial, relaxing the 200 ms repaint and decorative-motion limits. Rejected because it trades away the `MOTION 2` discipline for little functional gain.

## Design

### 1. Eased press offset

In `src/ui/widgets.rs` (`button`), `src/ui/ledger.rs` (`quick_add` Add button), and `src/ui/window.rs` (window control glyphs), replace the raw `if pressed { 1.0 } else { 0.0 }` glyph/label offset with the already computed `press_t`. Reduced gives the same instant endpoints as today.

### 2. Mode track: fade content before clipping

`mode_track` in `src/ui/console.rs` keeps `STANDARD` for the allocated visible height but eases it with cubic-in-out. Content opacity uses a separate `FAST` cubic-out animation toward idle. On collapse the text fades quickly while height eases closed; on open the height leads and content waits until the track can hold a full row before fading in. The existing idle-only interaction guard, `mode_track_visible_height`, and 44 px cells stay unchanged.

### 3. Dial tick glide and scale fades

- Add a `TickTransition` helper in `src/motion.rs`: it stores a signature of `(mode, phase, status, target_secs)`, the last elapsed second, the previous/current ring and seconds fractions, and the UI start time. A consecutive `+1` elapsed second under the same signature animates from the previous fractions to the current ones over `STANDARD` cubic-out. Initial frames, jumps larger than one second, mode/phase/status/target changes, and clock rollback snap to the current values.
- `src/ui/dial.rs` uses the interpolated ring fraction for the head-dot position and the interpolated seconds fraction for the inner arc. Filled block counts and clock digits continue to use exact integer state, so no digit rolls and no progress is invented. While the glide is active the dial requests repaint; once settled the app's 200 ms cadence resumes.
- Chunk scale dots/labels and Flowtime cue markers fade from `ink_muted` to `rest` over `FAST` ease-in-out when reached, keyed per chunk. Reset/phase changes fade them back.

### 4. Done fold reveal and chevron

- `done_fold` in `src/ui/ledger.rs` rotates its chevron from right to down over `FADE` cubic-out using the existing `motion::expand` state.
- Done rows render in a clipped child area whose height is `done_count * ROW_HEIGHT * reveal`; reveal uses `FADE` cubic-out. The child layout has full row height so rows keep their real 44 px geometry, and `ui.multiply_opacity(reveal)` fades them. Closing keeps the rows painted while the height and opacity return to zero.
- Under Reduced the fold is instant, matching today.

### 5. Row affordances

- The delete target stays painted while its hover/selected visibility eases over `FAST`; it is clickable only while its row is hovered or selected, so a fading-out target cannot swallow a click.
- The bound-task marker fades with `FAST` and the title inset eases from 0 to 10 px; title color transitions between active and inactive states over `FAST`. Text contrast endpoints stay the verified token pairs.

### 6. Main view entry

- `src/ui/mod.rs` gives Main the same `SLOW` cubic-out 10 px slide-plus-fade as Settings/Stats/Focus when returning from a subview. A one-time context flag makes the first launch frame instant, so there is no decorative startup animation.
- `clear_view_entry` continues clearing inactive view keys; Main gains a `"main"` key.

### Documentation

`DESIGN.md` records the new uses of the five durations, the mode-track easing exception, the dial tick glide, and the Main return entry.

## Verification

- Unit tests: `TickTransition` init, consecutive tick interpolation endpoints, multi-second jump snap, signature change snap, reduced instant, and signature independence. Existing motion/widget/console/ledger/dial tests remain.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --quiet`, `cargo check --target x86_64-pc-windows-gnu`, `cargo build --release`.
- Xvfb harness: capture before/during/after frames for mode-track collapse, dial tick and chunk crossing, Done open/close, row hover/delete/bound transitions, and Main return; check light/dark and Reduced, plus the existing 360/430/600/1000 px layouts and contrast tests. Existing screenshot files in `docs/screenshots/` are left untouched.
- Not verified: real Windows runtime, native title-bar window manager behavior, and a physical display refresh claim.
