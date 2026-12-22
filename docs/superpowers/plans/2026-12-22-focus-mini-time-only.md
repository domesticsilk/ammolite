# Time-only Focus View and Mini Mode Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make Focus view and mini mode show only the large clock and essential timer controls, with no header, state line, task title, picker, footer, or tiny explanatory copy.

**Architecture:** Remove the Focus top strip and picker paths in `src/ui/focus.rs`, `src/ui/mod.rs`, and `src/app.rs` around a shared control model. Reuse the same model, hidden exit overlay, and background drag helper for a headerless mini window. Keep `state_line` text for the clock's AccessKit label and tray behavior.

**Tech Stack:** Rust 2021, egui/eframe 0.37, existing unit tests, local Xvfb checks.

**Spec:** `docs/superpowers/specs/2026-12-22-focus-mini-time-only-design.md`

## Global Constraints

- No persistent text other than button labels. Clock sizes: Focus 128 to 208 px, 34% viewport-height cap, 36 px floor; mini 64 px max, 30 px floor. Focus/mini controls: 44 px targets, 12 px row gap, 8 px before the optional break row, 14 px mini clock gap, 28 px Focus clock gap.
- Exact copy: `Take a break`, `Select a task in Main`, `Exit Focus view`, `Exit mini mode`. No `Choose a task`, `Exit mini`, task title, state line, Flowtime due sentence, or `Esc returns to the timer.` in these views.
- Local only: no push, tag, release, workflow dispatch, or deploy. Never touch user-owned `docs/screenshots/`. No `U+2014` in changed files.
- Preserve timer semantics, `Esc`/`M`/`S`/`B` behavior, view entry motion, resize edges, Focus banners, mini window size/AlwaysOnTop/restore, 124 themes, and Reduced motion.

## Review Focus

- Flowtime break cue while paused: `Take a break` and its focus target must disappear; `Stop` stays, and Focus/mini cycles normalize without stale break focus. Covered by `controls` tests and focus/mini cycle tests.
- Focus entry with no tasks or an invalid selection: select the first visible open task or keep Start disabled with the Main tooltip; never enter a picker focus. Covered by `open_focus_view_picks_initial_focus_from_idle_selection` and control-model tests.
- Focus banners vs top-right exit: reserve a 44 px banner gutter in Focus so the exit target never covers `Dismiss`, `Undo`, or `Snooze 10m`. Covered by geometry/gutter tests and an Xvfb banner click check.
- Mini at maximum clock with the optional break row: clock plus both rows must fit the 198 px inner height. Covered by the mini fit test.
- Background drag vs controls: dragging on empty Focus/mini background sends `StartDrag`, while clicks and drags on controls/exit do not. Covered by the `drag_background` egui test and Xvfb control clicks; real window drag needs a desktop WM.

---

### Task 1: Time-only Focus view

**Files:**
- Modify: `src/app.rs` (`Focus` enum, `open_focus_view`, `route_keys`, `route_focus_keys`, `focus_cycle`, `normalize_focus`, tests)
- Modify: `src/ui/focus.rs` (view layout, controls model, tests)
- Modify: `src/ui/mod.rs` (hide strip, Focus banner gutter, tests)
- Modify: `src/ui/widgets.rs` (`overlay_exit`, `overlay_exit_rect`, tests)
- Modify: `src/ui/window.rs` (`drag_background`, tests)

**Interfaces:**
- Produce: `focus::Controls { primary_label: &'static str, primary_enabled: bool, secondary_label: Option<&'static str>, take_break: bool }`, `focus::controls(app: &App, now: i64) -> Controls`, `focus::DISABLED_TOOLTIP: &str = "Select a task in Main"`, `focus::clock_label(app: &App, now: i64) -> String`.
- Produce: `widgets::overlay_exit(ui: &mut Ui, rect: Rect, label: &str, focused: bool, p: &Palette) -> Response`, `widgets::overlay_exit_rect(area: Rect) -> Rect`.
- Produce: `window::drag_background(ui: &mut Ui, rect: Rect, id: egui::Id)`.
- `Focus` enum: remove `FocusModeTask`, add `FocusModeExit`.

- [ ] **Step 1: Write failing Focus routing, control, layout, and helper tests**

In `src/app.rs`, update `open_focus_view_picks_initial_focus_from_idle_selection`: every open expects `Focus::FocusModePrimary`; invalid selected id `999` becomes `Some(3)`; selected done id 2 becomes `Some(3)`; running selection-cleared stays primary; empty app has `selected == None` and primary. Replace `focus_view_picker_keys_start_pause_stop_and_cycle` with a test asserting idle cycle `[Primary, Exit]`, active cycle `[Primary, Secondary, Exit]`, Tab/Shift+Tab wrap, Space starts/pauses/stops, no arrow/picker behavior, and Enter on `FocusModeExit` returns to `View::Main` with `Focus::FocusNav`. In `focus_view_flowtime_break_and_countdown_finish_stay_in_view`, expect the due cycle to put `FocusModeBreak` before primary, Space on it to start the break and focus primary, and the countdown-finish idle cycle to end at `FocusModeExit` instead of `FocusModeTask`.

In `src/ui/focus.rs` tests, replace the picker/gap/clock tests with:

```rust
#[test]
fn controls_track_labels_enabled_state_and_break_cue() {
    let (mut app, dir) = temp_app("controls");
    let idle = controls(&app, T0);
    assert_eq!((idle.primary_label, idle.primary_enabled), ("Start", false));
    assert_eq!((idle.secondary_label, idle.take_break), (None, false));
    assert_eq!(DISABLED_TOOLTIP, "Select a task in Main");
    add_task(&mut app);
    let ready = controls(&app, T0);
    assert_eq!((ready.primary_label, ready.primary_enabled), ("Start", true));
    app.set_mode(Mode::Flowtime);
    app.toggle_primary(T0);
    let due = T0 + FLOW_BREAK_CUE as i64;
    let running = controls(&app, due);
    assert_eq!(running.primary_label, "Pause");
    assert_eq!(running.secondary_label, Some("Stop"));
    assert!(running.take_break);
    app.toggle_primary(due);
    let paused = controls(&app, due + 10);
    assert_eq!(paused.primary_label, "Resume");
    assert!(!paused.take_break);
    let _ = std::fs::remove_dir_all(dir);
    let (mut break_app, dir) = temp_app("controls-break");
    break_app.state.timer = Timer {
        mode: Mode::Pomodoro, phase: Phase::Break, status: Status::Idle,
        task_id: None, target_secs: 300, elapsed_secs: 0, run_started_at: None, cycle_done: 1,
    };
    let brk = controls(&break_app, T0);
    assert_eq!(brk.primary_label, "Start break");
    assert_eq!(brk.secondary_label, Some("Skip break"));
    assert!(!brk.take_break);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn clock_label_keeps_state_for_accessibility() {
    let (mut app, dir) = temp_app("clock-label");
    assert_eq!(clock_label(&app, T0), "25:00. Pomodoro · Ready");
    add_task(&mut app);
    app.toggle_primary(T0);
    assert_eq!(clock_label(&app, T0 + 5), "24:55. Pomodoro · Focus");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn focus_clock_cap_and_top_padding_follow_time_only_sizes() {
    assert_eq!(focus_clock_cap(390.0, 648.0), 128.0);
    assert_eq!(focus_clock_cap(320.0, 408.0), 128.0);
    assert_eq!(focus_clock_cap(475.0, 648.0), 168.0);
    assert_eq!(focus_clock_cap(560.0, 692.0), 208.0);
    assert_eq!(focus_clock_cap(740.0, 900.0), 208.0);
    assert!((focus_clock_cap(560.0, 300.0) - 102.0).abs() < 0.01);
    assert_eq!(focus_clock_cap(560.0, 100.0), 36.0);
    assert_eq!(focus_top_padding(760.0, 500.0), 130.0);
    assert_eq!(focus_top_padding(600.0, 200.0), 200.0);
    assert_eq!(focus_top_padding(500.0, 460.0), 20.0);
    assert_eq!(focus_top_padding(400.0, 500.0), 20.0);
}
```

In `src/ui/mod.rs` tests, add `focus_hides_top_strip_and_reserves_banner_gutter` asserting `!top_strip_visible(View::FocusMode)`, all other views true, `banner_right_gutter(View::FocusMode) == 44.0`, and zero for other views. At window widths 360 and 430, assert `overlay_exit_rect(window).width() == 44.0`, height 44, and `exit.left() >= width - 20.0 - 44.0` so banners cannot overlap.

In `src/ui/widgets.rs` tests, assert `overlay_exit_rect` returns a 44 px square at the plan's top-right edge for 340 x 220 and 430 x 760. In `src/ui/window.rs` tests, drive `drag_background` with egui pointer events: a primary press plus drag emits a `ViewportCommand::StartDrag`; a press/release click without movement does not.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --locked focus_ controls_ overlay_exit drag_background`
Expected: FAIL to compile on missing `FocusModeExit`, `Controls`, `overlay_exit`, `drag_background`, and removed test helpers.

- [ ] **Step 3: Implement Focus routing and entry**

In `src/app.rs`, remove `FocusModeTask`, add `FocusModeExit`, and update `route_keys`/`normalize_focus` match lists and order (`[FocusModeBreak, FocusModePrimary, FocusModeSecondary, FocusModeExit]`). `open_focus_view` keeps the idle open-task fallback but always ends with `self.focus = Focus::FocusModePrimary`. Focus cycle: active `[Break when due, Primary, Secondary, Exit]`; idle `[Primary, Secondary when idle break ready, Exit]`. Remove picker key handling; `FocusModeExit` activate calls `close_focus_view`; `FocusModeBreak`, primary, and secondary keep their existing actions.

- [ ] **Step 4: Implement Focus view UI and helpers**

In `src/ui/focus.rs`, add the `Controls` model and `clock_label`, adopt the 128/208/34% clock cap and `focus_top_padding = ((viewport - content) / 2).max(20)`, and remove picker/footer/state/task/due-sentence painting. Render clock, 28 px gap, optional `Take a break` secondary button 8 px above the centered primary+secondary row; use `DISABLED_TOOLTIP` for disabled Start. Keep the AccessKit clock label via `clock_label`. Keep `truncated_galley` and `StateLine.rest` temporarily because old mini still uses them.

In `src/ui/mod.rs`, skip `top_strip` when `!top_strip_visible(app.view)` and inset Focus banners by `banner_right_gutter`. In `src/ui/widgets.rs`, paint the 44 px hidden-until-hover/focus exit cross with surface hover fill, 2 px accent ring on focus, tooltip label, and `Role::Button`. In `src/ui/window.rs`, send `StartDrag` on primary drag start from `drag_background`. In `src/ui/focus.rs`, register background drag on the available panel below banners before content, set the scroll source drag to `DragScroll::Never` while keeping wheel scroll, and draw the exit overlay last against `ctx.content_rect()` using label `Exit Focus view`; clicking it calls `close_focus_view`.

- [ ] **Step 5: Run targeted and full tests**

Run: `cargo test --locked focus_ controls_ overlay_exit drag_background` then `cargo test --locked --lib` and `cargo test --locked --bins`.
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add src/app.rs src/ui/focus.rs src/ui/mod.rs src/ui/widgets.rs src/ui/window.rs
git commit -m "feat(focus): reduce Focus view to clock and controls"
```

---

### Task 2: Time-only mini mode

**Files:**
- Modify: `src/app.rs` (`Focus::MiniBreak`, mini routing/cycle/normalize, tests)
- Modify: `src/ui/mini.rs` (headerless layout, overlay exit, drag, tests)
- Modify: `src/ui/focus.rs` (remove old mini-only helpers; simplify state text)

**Interfaces:**
- Consume Task 1 `focus::Controls`, `focus::controls`, `focus::DISABLED_TOOLTIP`, `focus::clock_label`, `widgets::overlay_exit`, `widgets::overlay_exit_rect`, `window::drag_background`.
- Produce: `focus::state_text(app: &App, now: i64) -> String` replacing `state_line`/`StateLine` after mini stops reading `rest`.
- `Focus` enum adds `MiniBreak`; mini cycle `[MiniBreak when due, MiniPrimary, MiniSecondary when active or idle break, MiniExit]`.

- [ ] **Step 1: Write failing mini cycle/control/fit tests**

In `src/app.rs`, update existing mini cycle expectations and add `mini_break_control_exit_and_keys`:

```rust
#[test]
fn mini_break_control_exit_and_keys() {
    let (mut app, root) = app_with_task("mini-break");
    app.set_mode(Mode::Flowtime);
    app.toggle_primary(T0);
    let due = T0 + FLOW_BREAK_CUE as i64;
    app.tick(due);
    let ctx = Context::default();
    app.enter_mini(&ctx, due);
    assert_eq!(app.focus_cycle(due), vec![Focus::MiniBreak, Focus::MiniPrimary, Focus::MiniSecondary, Focus::MiniExit]);
    press_tab(&mut app, true);
    assert_eq!(app.focus, Focus::MiniBreak);
    key(&mut app, Key::Space, due);
    assert_eq!(app.state.timer.phase, Phase::Break);
    assert_eq!(app.focus, Focus::MiniPrimary);
    assert_eq!(app.focus_cycle(due), vec![Focus::MiniPrimary, Focus::MiniSecondary, Focus::MiniExit]);
    app.focus = Focus::MiniExit;
    key(&mut app, Key::Enter, due + 10);
    assert!(!app.mini);
    app.stop_timer(due + 20);
    cleanup(&root);
}
```

Add a second Flowtime mini case: `key(Key::B)` while focused on secondary starts the break and moves focus to `MiniPrimary`; `key(Key::S)` from primary stops or skips and normalizes.

In `src/ui/mini.rs`, add `mini_clock_and_break_row_fit_fixed_window` using `theme::install_fonts`, `fit_clock_size(ui, "25:00", MINI_CLOCK_MAX, MINI_CLOCK_MIN, 340.0 - 28.0)` and `TabularClock::layout`: assert fitted size is `64.0` and `layout.size.y + MINI_GAP + 44.0 + MINI_BREAK_GAP + 44.0 <= 220.0 - 10.0 - 12.0`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --locked mini_break_control mini_clock_and_break_row`
Expected: FAIL to compile on missing `MiniBreak`, `MINI_CLOCK_MAX`, and mini test helpers.

- [ ] **Step 3: Implement mini routing**

In `src/app.rs`, add `MiniBreak`; include it in match/order lists (`[MiniBreak, MiniPrimary, MiniSecondary, MiniExit]`). Mini cycle includes `MiniBreak` only while `break_prompt_due(now)`. `route_mini_keys`: keep Esc/M, S, B; on activate, `MiniSecondary` stops/skips and focuses primary, `MiniExit` calls `exit_mini`, `MiniBreak` calls `take_break` and focuses primary, default toggles primary. `enter_mini`/`exit_mini` behavior unchanged. Remove `FocusModeTask` references from any remaining test expectations.

- [ ] **Step 4: Implement headerless mini UI and cleanup**

Rewrite `src/ui/mini.rs` without the header, state/title labels, task lookup, or `Exit mini` text. Keep the 340 x 220 CentralPanel margins (14/10/12), use a 64/30 px clock with 14 px gap, optional `Take a break` row 8 px above primary+secondary, shared `focus::controls` labels and `DISABLED_TOOLTIP`, vertical centering, background drag on the full content rect, and a last-drawn top-right exit overlay labelled `Exit mini mode`. Clicking or activating exit calls `exit_mini`; clock label uses `focus::clock_label`.

In `src/ui/focus.rs`, remove `truncated_galley` and the `StateLine` struct after mini stops using them; convert state text to `state_text(app, now) -> String` and update tests/`clock_label` to exact string expectations.

- [ ] **Step 5: Run targeted and full tests**

Run: `cargo test --locked mini_` then `cargo test --locked`.
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add src/app.rs src/ui/mini.rs src/ui/focus.rs
git commit -m "feat(mini): reduce mini mode to clock and controls"
```

---

### Task 3: Visual verification, docs, and tracked screenshots

**Files:**
- Modify: `DESIGN.md`, `docs/reference.md`, `README.md`, `site/index.html`, `docs/verification.md`, `docs/superpowers/specs/2026-12-22-focus-mini-time-only-design.md`
- Replace tracked images only: `docs/readme/focus-light.png`, `docs/readme/mini-dark.png`, `site/assets/screenshots/focus-light.png`, `site/assets/screenshots/mini-dark.png`
- Do not modify or stage `docs/screenshots/`.

**Interfaces:**
- Consume the shipped UI and controls from Tasks 1 and 2.

- [ ] **Step 1: Run static checks**

Run: `cargo fmt --all -- --check`, `cargo test --locked`, `cargo clippy --all-targets -- -D warnings`, `git diff --check`, and a `U+2014` search over changed files.
Expected: all pass, no em dash.

- [ ] **Step 2: Capture local Xvfb checks**

Using an isolated `AMMOLITE_DATA_DIR` and the debug/release build, inspect Focus at 430 x 760 and 360 x 520 in light and dark for idle, running, paused, Flowtime break due, idle Pomodoro break ready, and no-open-task; inspect mini at 340 x 220 for idle, running, paused, break due, hovered exit, and keyboard-focused exit. Exercise banner click-through in Focus and click controls in both views; confirm no overlap/clipping. Capture fresh 430 x 760 Focus light and 340 x 220 mini dark images for the tracked README/site assets. Record Xvfb limits: real WM drag, AlwaysOnTop, and maximize restore are not verified there.

- [ ] **Step 3: Update documentation and copy**

Update `DESIGN.md` Focus view, mini profile, typography rows (new clock sizes; remove Focus state line/task/footer roles), composition/chrome, Focus and keyboard maps, accessibility notes, and copy tone. Update `docs/reference.md` Focus/mini behavior, focus cycles, keys, and screenshot index wording. Update README and site Focus/mini captions and alt text to remove task picker/title/state/Exit mini claims; refresh the four tracked images from Step 2, keeping original pixel dimensions. Set the design spec status to approved and implemented and append the verification round to `docs/verification.md`.

- [ ] **Step 4: Re-run checks and commit**

Run: `cargo test --locked`, `python3 scripts/check_site.py`, `git diff --check`, and the em dash search.
Expected: PASS. Confirm `git status --short docs/screenshots` still shows only the pre-existing user-owned changes and none are staged.

```bash
git add DESIGN.md docs/reference.md README.md site/index.html docs/verification.md docs/superpowers/specs/2026-12-22-focus-mini-time-only-design.md docs/readme/focus-light.png docs/readme/mini-dark.png site/assets/screenshots/focus-light.png site/assets/screenshots/mini-dark.png docs/superpowers/plans/2026-12-22-focus-mini-time-only.md
git commit -m "docs: document and verify time-only Focus and mini"
```
