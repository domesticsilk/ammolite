# Focus Auto-Hide and Mini Resize Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Auto-hide Focus view controls after 3 seconds of inactivity and make mini mode resizable with a scaling clock.

**Architecture:** Focus activity tracking and auto-hide visibility live in `src/app.rs` and `src/ui/focus.rs`, fading only the control rows and exit target with existing motion helpers. Mini mode stays the existing always-on-top view, gains shared window resize edges and dynamic viewport sizing in `src/app.rs`, and computes a width and height aware clock cap in `src/ui/mini.rs`.

**Tech Stack:** Rust, egui 0.37, eframe, existing Ammolite UI widgets, motion helpers, and unit tests with `egui::Context::run_pass` / `run_ui`.

**Spec:** `docs/superpowers/specs/2026-12-25-focus-auto-hide-mini-resize-design.md`

## Global Constraints

- Work stays local: no push, tag, release, workflow dispatch, or site deploy.
- Never stage or commit user-owned `docs/screenshots/` changes.
- No `U+2014` em dash in changed files.
- No new dependencies or persisted state.
- Preserve existing timer semantics, focus cycles, keyboard shortcuts, AccessKit labels and roles, 44 px targets, reduced-motion behavior, and theme tokens.
- Keep Focus auto-hide scoped to Focus view and mini resize behavior scoped to mini mode.

## Review Focus

- Auto-hiding must fade only the control rows and exit target, never the clock, and must not move the clock or change layout height when controls hide or return.
- Any input must reveal controls and reset the 3 second timer, including keys consumed by Focus routing such as `Tab`, `Enter`, `Space`, and `Esc`; `Esc` must still exit Focus.
- Pointer hover over the control rows or exit target must keep controls visible, and entering Focus must restart the countdown.
- Mini mode at 260 x 180 with the optional `Take a break` row must fit the clock (at least 30 px), both 44 px rows, and exit target without clipping; default 340 x 220 must keep the 64 px clock; large windows cap the clock at 96 px.
- Dragging a mini edge must emit `BeginResize` and never `StartDrag`, background drag must still emit `StartDrag`, leaving mini must restore the main window size and maximized state, and the next mini entry must use the remembered size clamped to the minimum.

---

### Task 1: Focus auto-hide controls

**Files:**
- Modify: `src/ui/focus.rs` (activity helper, visibility helper, fade wiring, control bounds tracking)
- Modify: `src/app.rs` (activity fields, reset on Focus open/close, tracking in `handle_keys`, repaint deadline in `logic`)
- Test: `src/ui/focus.rs` `mod tests` and `src/app.rs` `mod tests`

**Interfaces:**
- Consumes: `App::open_focus_view`, `App::close_focus_view`, `App::handle_keys`, `focus_view`, `focus_scroll`, `focus_content`, `motion::ease`, `motion::reduced`, `motion::FADE`, `widgets::overlay_exit_rect`.
- Produces:
  - `pub(crate) const AUTO_HIDE_DELAY: f64 = 3.0;` in `src/ui/focus.rs`.
  - `pub(crate) fn activity_event(event: &egui::Event) -> bool` in `src/ui/focus.rs`.
  - `pub(crate) fn controls_visible(last_activity: f64, time: f64, hovered: bool) -> bool` in `src/ui/focus.rs`.
  - `pub(crate) focus_last_activity: Option<f64>` and `pub(crate) focus_controls_bounds: egui::Rect` fields on `App`.
  - `fn track_focus_activity(&mut self, ctx: &Context)` on `App`.
  - `focus_scroll` and `focus_content` gain a `controls_opacity: f32` parameter.

- [ ] **Step 1: Write the failing helper tests in `src/ui/focus.rs`**

Add these tests and import `activity_event`, `controls_visible`, `AUTO_HIDE_DELAY` in the test module:

```rust
#[test]
fn focus_auto_hide_activity_and_visibility_bounds() {
    use egui::{Event, Modifiers, PointerButton, Pos2};
    assert_eq!(AUTO_HIDE_DELAY, 3.0);
    assert!(activity_event(&Event::PointerMoved(Pos2::ZERO)));
    assert!(activity_event(&Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: Pos2::new(0.0, 1.0),
        modifiers: Modifiers::NONE,
    }));
    assert!(activity_event(&Event::PointerButton {
        pos: Pos2::ZERO,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }));
    assert!(!activity_event(&Event::PointerButton {
        pos: Pos2::ZERO,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }));
    assert!(activity_event(&Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }));
    assert!(!activity_event(&Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    }));
    assert!(activity_event(&Event::Text("a".to_owned())));
    assert!(controls_visible(10.0, 12.999, false));
    assert!(!controls_visible(10.0, 13.0, false));
    assert!(controls_visible(10.0, 20.0, true));
}
```

- [ ] **Step 2: Run the helper test to verify it fails**

Run: `cargo test --locked ui::focus::tests::focus_auto_hide_activity_and_visibility_bounds`
Expected: FAIL to compile because `activity_event`, `controls_visible`, and `AUTO_HIDE_DELAY` do not exist.

- [ ] **Step 3: Implement the auto-hide helpers and fade in `src/ui/focus.rs`**

Import `Event` and `Id` from `egui`. Add:

```rust
pub(crate) const AUTO_HIDE_DELAY: f64 = 3.0;

pub(crate) fn activity_event(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerMoved(_)
            | Event::PointerButton { pressed: true, .. }
            | Event::MouseWheel { .. }
            | Event::Key { pressed: true, .. }
            | Event::Text(_)
    )
}

pub(crate) fn controls_visible(last_activity: f64, time: f64, hovered: bool) -> bool {
    hovered || time - last_activity < AUTO_HIDE_DELAY
}
```

In `focus_view`:
- Compute `let time = ui.input(|i| i.time);` and `exit_rect` before rendering.
- Treat pointer hover inside `app.focus_controls_bounds` or `exit_rect` as activity by setting `app.focus_last_activity = Some(time)` when hovered.
- Initialize `let last = *app.focus_last_activity.get_or_insert(time);` and compute `let show = controls_visible(last, time, hovered);`.
- Compute `let controls_opacity = motion::ease(ui.ctx(), Id::unique("ammolite_focus_controls"), show, motion::FADE, motion::reduced(ui.ctx()));`.
- Pass `controls_opacity` to `focus_scroll` and `focus_content`; apply `ui.multiply_opacity(controls_opacity)` inside the break row, primary control row, and the `focus_exit` Area closure, never around the clock.
- In `focus_content`, accumulate the union of the break, primary, and secondary button rects in a local `Rect` initialized to `Rect::NOTHING` and assign it to `app.focus_controls_bounds` before returning. Do not change layout spacing or allocated sizes.

- [ ] **Step 4: Run the helper test to verify it passes**

Run: `cargo test --locked ui::focus::tests::focus_auto_hide_activity_and_visibility_bounds`
Expected: PASS (1 passed).

- [ ] **Step 5: Write the failing app activity test in `src/app.rs`**

Add:

```rust
#[test]
fn focus_activity_resets_on_input_and_focus_entry() {
    let (mut app, root) = app_with_task("focus-activity");
    app.open_focus_view(T0);
    assert_eq!(app.focus_last_activity, None);
    let ctx = Context::default();
    let run = |app: &mut App, time: f64, events: Vec<Event>| {
        let input = egui::RawInput {
            time: Some(time),
            events,
            ..Default::default()
        };
        let output = ctx.run_pass(input, |ctx| app.handle_keys(ctx, T0));
        output.drop_without_applying_deltas();
    };

    run(&mut app, 10.0, Vec::new());
    assert_eq!(app.focus_last_activity, Some(10.0));
    run(&mut app, 12.5, Vec::new());
    assert_eq!(app.focus_last_activity, Some(10.0));

    run(&mut app, 13.0, vec![Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(app.focus_last_activity, Some(13.0));
    assert_eq!(app.focus, Focus::FocusModeExit);

    app.focus_controls_bounds = egui::Rect::from_min_size(
        egui::Pos2::new(10.0, 10.0),
        egui::Vec2::new(120.0, 44.0),
    );
    run(&mut app, 14.0, vec![Event::PointerMoved(egui::Pos2::new(20.0, 20.0))]);
    assert_eq!(app.focus_last_activity, Some(14.0));
    run(&mut app, 20.0, Vec::new());
    assert_eq!(app.focus_last_activity, Some(20.0));

    app.close_focus_view();
    assert_eq!(app.focus_last_activity, None);
    cleanup(&root);
}
```

- [ ] **Step 6: Run the app activity test to verify it fails**

Run: `cargo test --locked app::tests::focus_activity_resets_on_input_and_focus_entry`
Expected: FAIL to compile because the `App` fields and tracking do not exist.

- [ ] **Step 7: Implement activity tracking in `src/app.rs`**

- Add `pub(crate) focus_last_activity: Option<f64>` and `pub(crate) focus_controls_bounds: egui::Rect` to `App`, initialized to `None` and `egui::Rect::NOTHING`.
- Reset both fields in `open_focus_view` and `close_focus_view`.
- Add `track_focus_activity` as described in the spec: return unless `self.view == View::FocusMode && !self.mini`; read egui time and events, plus pointer hover inside `focus_controls_bounds` or `widgets::overlay_exit_rect(ctx.content_rect())`; initialize `focus_last_activity` to current time and set it to current time when activity is present.
- Call `self.track_focus_activity(ctx);` at the start of `handle_keys` before any event consumption.
- In `App::logic`, near the existing timer repaint scheduling, when `self.view == View::FocusMode` and `focus_last_activity` is `Some(last)`, compute remaining time to `AUTO_HIDE_DELAY` and call `ctx.request_repaint_after(std::time::Duration::from_secs_f64(remaining))` when remaining is positive.

- [ ] **Step 8: Run the focused tests and full suite**

Run: `cargo test --locked ui::focus::tests::focus_auto_hide_activity_and_visibility_bounds app::tests::focus_activity_resets_on_input_and_focus_entry`
Expected: PASS (2 passed).
Run: `cargo test --locked`
Expected: PASS (all tests, 0 failed).

- [ ] **Step 9: Commit Task 1**

```bash
git add src/ui/focus.rs src/app.rs
git commit -m "feat(focus): auto-hide controls after idle"
```

---

### Task 2: Resizable mini mode and scaling clock

**Files:**
- Modify: `src/app.rs` (mini size constants, remembered size field, viewport commands, tracking)
- Modify: `src/ui/mini.rs` (clock cap helper and layout use)
- Modify: `src/ui/mod.rs` (register resize edges in mini frame)
- Test: `src/app.rs` `mod tests`, `src/ui/mini.rs` `mod tests`

**Interfaces:**
- Consumes: `App::enter_mini`, `App::exit_mini`, `App::track_window_size`, `window::resize_edges`, `widgets::fit_clock_size`, `focus::clock_text`, `focus::clock_label`, `focus::controls`.
- Produces:
  - `const MINI_DEFAULT_SIZE: egui::Vec2 = egui::Vec2::new(340.0, 220.0);` in `src/app.rs`.
  - `const MINI_MIN_SIZE: egui::Vec2 = egui::Vec2::new(260.0, 180.0);` in `src/app.rs`.
  - `fn mini_target_size(last: Option<egui::Vec2>) -> egui::Vec2` in `src/app.rs`.
  - `mini_size: Option<egui::Vec2>` field on `App`.
  - `fn mini_clock_cap(width: f32, viewport_height: f32, take_break: bool) -> f32` in `src/ui/mini.rs`.

- [ ] **Step 1: Write the failing mini clock tests in `src/ui/mini.rs`**

Replace the existing `mini_clock_and_break_row_fit_fixed_window` test with:

```rust
#[test]
fn mini_clock_scales_and_fits_window_sizes() {
    use super::mini_clock_cap;

    assert_eq!(mini_clock_cap(312.0, 198.0, false), 64.0);
    assert_eq!(mini_clock_cap(312.0, 198.0, true), 64.0);
    assert_eq!(mini_clock_cap(232.0, 158.0, false), 48.0);
    assert_eq!(mini_clock_cap(232.0, 158.0, true), 48.0);
    assert_eq!(mini_clock_cap(560.0, 400.0, true), 96.0);
    assert_eq!(mini_clock_cap(900.0, 900.0, false), 96.0);
    assert_eq!(mini_clock_cap(232.0, 120.0, true), 30.0);

    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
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
                layout.size.y + MINI_GAP + ROW_HEIGHT + MINI_BREAK_GAP + ROW_HEIGHT <= 158.0
            );
        });
    });
    output.drop_without_applying_deltas();
}
```

- [ ] **Step 2: Run the mini clock test to verify it fails**

Run: `cargo test --locked ui::mini::tests::mini_clock_scales_and_fits_window_sizes`
Expected: FAIL to compile because `mini_clock_cap` does not exist.

- [ ] **Step 3: Implement mini clock scaling in `src/ui/mini.rs`**

Set constants:

```rust
const MINI_CLOCK_MIN: f32 = 30.0;
const MINI_CLOCK_MAX: f32 = 96.0;
const MINI_CLOCK_BASE: f32 = 64.0;
const MINI_CLOCK_AT_MIN_WIDTH: f32 = 48.0;
const MINI_CLOCK_BASE_WIDTH: f32 = 312.0;
const MINI_CLOCK_NARROW_WIDTH: f32 = 232.0;
const MINI_CLOCK_WIDE_WIDTH: f32 = 560.0;
```

Implement `mini_clock_cap(width, viewport_height, take_break)`:
- For `width >= MINI_CLOCK_BASE_WIDTH`, interpolate from 64 at 312 to 96 at 560, clamped to 0..1.
- For `width < MINI_CLOCK_BASE_WIDTH`, interpolate from 48 at 232 to 64 at 312, clamped to 0..1.
- Compute height cap as `viewport_height - MINI_GAP - ROW_HEIGHT` minus `ROW_HEIGHT + MINI_BREAK_GAP` when `take_break` is true.
- Return `width_cap.min(height_cap).max(MINI_CLOCK_MIN)`.

In `mini`, replace the fixed cap passed to `fit_clock_size` with `mini_clock_cap(width, viewport_height, ctrl.take_break)`. Keep the existing margins and gaps.

- [ ] **Step 4: Run the mini clock test to verify it passes**

Run: `cargo test --locked ui::mini::tests::mini_clock_scales_and_fits_window_sizes`
Expected: PASS (1 passed).

- [ ] **Step 5: Write the failing mini viewport tests in `src/app.rs`**

Add:

```rust
#[test]
fn mini_target_size_defaults_and_clamps_to_minimum() {
    assert_eq!(mini_target_size(None), MINI_DEFAULT_SIZE);
    assert_eq!(
        mini_target_size(Some(egui::Vec2::new(500.0, 320.0))),
        egui::Vec2::new(500.0, 320.0)
    );
    assert_eq!(
        mini_target_size(Some(egui::Vec2::new(100.0, 100.0))),
        MINI_MIN_SIZE
    );
}

#[test]
fn mini_viewport_commands_are_resizable_and_restore_main_window() {
    let (mut app, root) = app_with_task("mini-viewport");
    let ctx = Context::default();
    let run = |app: &mut App, f: &dyn Fn(&mut App, &Context)| {
        let output = ctx.run_ui(egui::RawInput::default(), |_ui| f(app, &ctx));
        let commands = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|viewport| viewport.commands.clone())
            .unwrap_or_default();
        output.drop_without_applying_deltas();
        commands
    };

    let commands = run(&mut app, &|app, ctx| app.enter_mini(ctx, T0));
    assert!(commands.contains(&egui::ViewportCommand::MinInnerSize(MINI_MIN_SIZE)));
    assert!(commands.contains(&egui::ViewportCommand::MaxInnerSize(egui::Vec2::INFINITY)));
    assert!(commands.contains(&egui::ViewportCommand::InnerSize(MINI_DEFAULT_SIZE)));
    assert!(commands.contains(&egui::ViewportCommand::Resizable(true)));
    assert!(commands.contains(&egui::ViewportCommand::WindowLevel(
        egui::WindowLevel::AlwaysOnTop
    )));
    assert!(!commands.contains(&egui::ViewportCommand::Resizable(false)));

    app.mini_restore_size = Some(egui::Vec2::new(430.0, 760.0));
    app.mini_was_maximized = false;
    let commands = run(&mut app, &|app, ctx| app.exit_mini(ctx));
    assert!(commands.contains(&egui::ViewportCommand::MinInnerSize(MIN_WINDOW_SIZE)));
    assert!(commands.contains(&egui::ViewportCommand::MaxInnerSize(egui::Vec2::INFINITY)));
    assert!(commands.contains(&egui::ViewportCommand::Resizable(true)));
    assert!(commands.contains(&egui::ViewportCommand::InnerSize(egui::Vec2::new(
        430.0, 760.0
    ))));

    app.mini_size = Some(egui::Vec2::new(480.0, 300.0));
    app.enter_mini(&ctx, T0);
    let commands = run(&mut app, &|app, ctx| {
        app.mini = false;
        app.enter_mini(ctx, T0);
    });
    assert!(commands.contains(&egui::ViewportCommand::InnerSize(egui::Vec2::new(
        480.0, 300.0
    ))));

    app.mini = false;
    app.mini_size = None;
    run(&mut app, &|app, ctx| app.track_window_size(ctx));
    cleanup(&root);
}
```

If capturing commands through `run_ui` does not expose commands in this egui version, use `ctx.run_pass` / `output.viewport_output` the same way as the existing window drag tests, and keep the same command assertions.

- [ ] **Step 6: Run the mini viewport tests to verify they fail**

Run: `cargo test --locked app::tests::mini_target_size_defaults_and_clamps_to_minimum app::tests::mini_viewport_commands_are_resizable_and_restore_main_window`
Expected: FAIL to compile because the new constants, field, and helper do not exist.

- [ ] **Step 7: Implement mini viewport changes in `src/app.rs` and resize edges in `src/ui/mod.rs`**

- Replace `MINI_WINDOW_SIZE` with `MINI_DEFAULT_SIZE` and `MINI_MIN_SIZE` at the values in the Interfaces block.
- Add `mini_size: Option<egui::Vec2>` to `App`, initialized to `None`.
- Implement `mini_target_size(last)` returning `MINI_DEFAULT_SIZE` when `None` and otherwise componentwise `max` with `MINI_MIN_SIZE`.
- In `track_window_size`, when `self.mini`, update `self.mini_size` from the current inner size only when it is at least `MINI_MIN_SIZE` componentwise, then return.
- In `enter_mini`, send `MinInnerSize(MINI_MIN_SIZE)`, `MaxInnerSize(Vec2::INFINITY)`, `InnerSize(mini_target_size(self.mini_size))`, and `Resizable(true)` in place of the fixed mini size and `Resizable(false)` commands; keep always-on-top and focus.
- Keep `exit_mini` restoring main minimum size, infinite max, resizable true, normal window level, and previous size or maximized state.
- In `ui::frame`, for the mini branch call `window::resize_edges(ui, &p)` after `mini::mini(ui, app, now, &p)` and before returning.
- In `mini.rs`, remove the obsolete fixed-size test constants or update them to the new names used in `mini_clock_scales_and_fits_window_sizes`.

- [ ] **Step 8: Run focused and full checks**

Run: `cargo test --locked app::tests::mini_target_size_defaults_and_clamps_to_minimum app::tests::mini_viewport_commands_are_resizable_and_restore_main_window ui::mini::tests::mini_clock_scales_and_fits_window_sizes`
Expected: PASS (3 passed).
Run: `cargo test --locked`
Expected: PASS (all tests, 0 failed).

- [ ] **Step 9: Write the failing mini resize UI test in `src/ui/mini.rs`**

Add a test that runs `crate::ui::frame` in mini mode at a 340 x 220 screen rect, warms one frame, then sends pointer move, primary press, moves, and release from `Pos2::new(338.0, 218.0)` to `Pos2::new(300.0, 200.0)` and collects `ViewportCommand`s. Assert the frames contain `ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast)` and do not contain `ViewportCommand::StartDrag`. Then run a background drag from `Pos2::new(30.0, 100.0)` to `Pos2::new(70.0, 130.0)` and assert it contains `ViewportCommand::StartDrag`.

- [ ] **Step 10: Run the mini resize UI test to verify it fails**

Run: `cargo test --locked ui::mini::tests::mini_resize_edges_emit_begin_resize`
Expected: FAIL because the mini branch does not register resize edges yet.

- [ ] **Step 11: Make the resize UI test pass and run all checks**

Confirm the `ui::frame` mini branch calls `window::resize_edges` after `mini::mini`, adjust the test coordinates if the exit target or margins overlap, then run:
`cargo test --locked ui::mini::tests::mini_resize_edges_emit_begin_resize`
Expected: PASS.
Run: `cargo test --locked`
Expected: PASS (all tests, 0 failed).

- [ ] **Step 12: Commit Task 2**

```bash
git add src/app.rs src/ui/mini.rs src/ui/mod.rs
git commit -m "feat(mini): make mini mode resizable with scaling clock"
```

---

### Task 3: Docs and verification record

**Files:**
- Modify: `DESIGN.md` (Focus view and mini mode sections)
- Modify: `docs/reference.md` (Focus and mini behavior bullets)
- Modify: `README.md` (mini feature row wording, if it still describes a fixed size)
- Modify: `site/index.html` (mini caption/alt wording, if needed)
- Modify: `docs/verification.md` (append local round record)

- [ ] **Step 1: Update behavior docs**

Document:
- Focus controls and the exit target fade after 3 seconds without pointer or keyboard activity, leaving the clock and banners; any input or pointer hover over controls or exit reveals them; `Esc` always exits; reduced motion is instant; countdown restarts on Focus entry.
- Mini mode is resizable from edges and corners with minimum 260 x 180 and default 340 x 220, remains always-on-top, scales the clock between 30 and 96 px to fit, remembers size for the session, and restores the main window size and maximized state on exit.
- Update README/site only where they claim mini is fixed at 340 x 220; keep the default size in the wording.

- [ ] **Step 2: Run local checks and Xvfb verification**

Run:
- `cargo fmt --all -- --check`
- `cargo test --locked`
- `cargo clippy --locked --all-targets -- -D warnings`
- `python3 scripts/check_site.py`
- `git diff --check`
- `! grep -n $'\xe2\x80\x94' <changed files>`

Under Xvfb with a window manager absent, using the existing `/tmp/opencode/verify_focus_mini.py` harness or a temporary equivalent:
- Focus: capture controls visible, then no input for 3+ seconds to confirm only the clock remains; move the pointer to confirm controls return; press a key to confirm controls return; press `Esc` while hidden to confirm Main opens.
- Mini: capture default 340 x 220, minimum 260 x 180 with `Take a break` due, and an enlarged window to confirm clock and controls fit and scale; record that real window-manager edge resize, always-on-top, and drag remain not verified live under Xvfb.

- [ ] **Step 3: Append the verification round to `docs/verification.md`**

Record the commit range, test count, format/clippy/site/diff/em-dash results, Xvfb observations, and the window-manager limitation. Keep the existing local-only scope statement and do not touch `docs/screenshots/`.

- [ ] **Step 4: Commit Task 3**

```bash
git add DESIGN.md docs/reference.md README.md site/index.html docs/verification.md docs/superpowers/specs/2026-12-25-focus-auto-hide-mini-resize-design.md docs/superpowers/plans/2026-12-25-focus-auto-hide-mini-resize.md
git commit -m "docs: document Focus auto-hide and resizable mini"
```

Adjust the `git add` list to include only files actually changed, never `docs/screenshots/`.
