# Ammolite: Focus control auto-hide and resizable mini mode

Date: 2026-12-25
Status: approved

## Why

Focus view and mini mode are time-only, but Focus still keeps its controls visible forever and mini mode is locked to 340 x 220. Letting Focus fade to just the clock removes the last visual distraction while keeping an easy way out, and resizing mini lets the player fit the desk space and clock size a person wants.

## Goals

- In Focus view, auto-hide the control rows and the top-right exit target after 3 seconds without pointer or keyboard activity, leaving only the clock and any transient banners.
- Any pointer movement, pointer press, scroll, or key press reveals the controls and restarts the 3 second countdown. `Esc` still exits Focus from any state.
- Keep controls visible while the pointer is over the control rows or the exit target.
- Make mini mode resizable from the window edges and corners, keep it always on top, and keep the default size 340 x 220.
- Scale the mini clock with the window between 30 px and 96 px while keeping the 44 px control targets centered.
- Restore the previous main window size and maximized state when leaving mini. Remember the last mini size for later entries during the same app run.
- Preserve existing timer semantics, focus cycles, keyboard shortcuts, AccessKit labels and roles, 44 px targets, reduced-motion behavior, and theme tokens.

## Non-goals

- No auto-hide in mini mode.
- No new setting, button, label, or persisted state for auto-hide or mini size.
- No changes to Main, Stats, Settings, Task details, tray labels, or installer.
- No screenshots or copy rewrite unless existing docs need the new behavior described.

## Approaches considered

- **Auto-hide controls (chosen):** fade the existing control rows and exit target after 3 seconds of no pointer or keyboard activity, counting any input event or pointer hover over controls as activity. Alternative of hiding them even while hovered was rejected because clicking a vanishing button is unreliable. Alternative of a persistent auto-hide toggle was rejected as extra chrome and settings for a small behavior.
- **Mini resize (chosen):** reuse the existing borderless resize strips and native resizable window, with minimum 260 x 180 and a clock that scales to fit both width and height. Alternative of keeping the clock fixed at 64 px was rejected because larger windows would only gain empty space. Alternative of a freely shrinking window with no minimum was rejected because the control rows would clip.

## Design

### Focus auto-hide

- New behavior is local to `View::FocusMode` and starts over on every Focus entry; it is not written to state.
- Activity is any `PointerMoved`, pressed `PointerButton`, `MouseWheel`, pressed `Key`, or `Text` event, or the pointer resting inside the previous frame's control rows or the 44 x 44 exit target. Activity sets the last-activity time to the current egui time and makes controls visible again.
- Controls are visible when `time - last_activity < 3.0` or the pointer is over controls or the exit target. Visibility drives the existing `motion::ease` fade (`motion::FADE`, instant when reduced motion is on) applied only to the button rows and exit target, never to the clock.
- A repaint is scheduled for the remaining time to the 3 second deadline so an idle window fades without depending on the timer repaint. The fade animation uses egui's animation repaint.
- Layout height does not change when controls fade, so the clock stays in the same position when controls disappear and reappear. Controls stay in the focus cycle and AccessKit tree.
- Exit target painting uses the same controls opacity so it appears with controls and still responds to hover and keyboard focus once shown. `Esc` closes Focus even while controls are hidden.
- Transient banners remain visible and unchanged.

### Mini resize and scaling

- Mini enters with `MinInnerSize(260 x 180)`, `MaxInnerSize(INFINITY)`, `Resizable(true)`, and `InnerSize` of the remembered mini size or 340 x 220, while still setting always-on-top and focus.
- Each mini frame updates the remembered mini size from the viewport inner rect when it is at least the minimum size. Leaving mini restores the previous main size and maximized state as today and keeps the remembered mini size for the next entry.
- Mini uses the shared edge and corner resize strips from `window::resize_edges`, registered after mini rendering on the root layer so they work with the borderless window; the exit target stays in the foreground layer.
- Clock cap grows with inner width from 64 px at the default 312 px inner width to 96 px at 560 px inner width, then is clamped by available height after subtracting margins and the control rows (including the 8 px break gap and second 44 px row when `Take a break` is shown), with a 30 px floor. Clock width still fits through `fit_clock_size`.
- Mini keeps its 14 px side, 10 px top, and 12 px bottom margins, 14 px clock-to-controls gap, 8 px break gap, and 44 px control rows. The clock and controls stay centered at every size.

## Verification

- Unit tests for event activity classification, the 3 second visible boundary, hover keeping controls visible, reset on Focus entry, and input events including consumed keys updating activity.
- Unit tests for mini clock cap at default, wide, and minimum sizes with and without the break row, including the 30 px floor and 96 px cap.
- App tests for mini viewport commands: resizable with minimum 260 x 180, remembered mini size clamped to minimum, main size and maximize restore on exit, and next entry using the remembered size.
- UI test that dragging a mini edge sends `BeginResize` while a background drag sends `StartDrag` and controls still click.
- `cargo fmt --all -- --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `python3 scripts/check_site.py`, `git diff --check`, and a no em dash grep on changed files.
- Local Xvfb checks for Focus controls visible, hidden after 3 seconds, revealed by mouse movement and key press, and exiting with Esc; mini at default, minimum, and enlarged sizes with the clock and controls fitting. Real window-manager resize, drag, and always-on-top remain not verified under Xvfb.
- Update `DESIGN.md`, `docs/reference.md`, and `docs/verification.md` for the new behavior and record checks.

## Constraints

- Local only for now: leave user-owned `docs/screenshots/` changes untouched and never stage or commit them.
- No `U+2014` em dash in changed files.
- No new dependencies.
