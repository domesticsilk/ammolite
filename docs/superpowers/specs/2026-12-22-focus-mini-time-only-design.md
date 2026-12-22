# Ammolite: time-only Focus view and mini mode

Date: 2026-12-22
Status: approved and implemented

## Why

Focus view and mini mode are timer presentations, but both still carry a top header, a state sentence, task text, and other small copy around the clock. Focus view keeps the whole top strip (wordmark, daily focus, four nav tabs, three window buttons), a state line, a bound task line, an idle task picker, a hint line, and the Flowtime prompt. Mini mode keeps a 44 px header with state, drag area, and `Exit mini`, plus a task title line. The time competes with chrome and reading material.

The goal is one focal point per view: the big clock, with only the controls needed to run the timer. No persistent header, state line, task title, task picker, footer, or explanation text.

## Approaches considered

- **Time plus essential controls (chosen):** remove all persistent text other than button labels, center the clock and the control row, and leave task choice to Main. A hidden-until-needed exit affordance keeps both views usable with a pointer. Smallest complete change that meets the goal.
- **Keep a one-line state cue:** retain `Ready`, `Focus`, `Paused`, `Break` in small type under the clock. Rejected because it keeps the exact tiny secondary text this pass removes; control labels already carry the actionable state.
- **Keep the Focus task picker:** preserve task switching without leaving Focus, but duplicate Main's selection UI and keep a list of small rows in the one place meant for time only. Rejected.

## Design

### Shared rules

- The clock is the only visual focal point and the only large text. Persistent copy is limited to control labels. No heading, state sentence, task title, picker, footer, shortcut legend, or explanatory prompt appears.
- The clock keeps its current value rules (`clock_text`: Flowtime focus elapsed while active, remaining phase time otherwise), Spline Sans Mono Medium tabular digits, ink color, and no digit animation.
- Focus clock size: grows linearly with the centered column from 128 px at 390 px width to 208 px at 560 px, capped at 34% of the available view height, and shrinks to fit the column width with a 36 px floor. Mini clock size: 64 px maximum, shrinking to fit the inner width with a 30 px floor.
- Accessibility labels stay equivalent to today's: the clock exposes `{clock}. {state}` even though the state sentence is no longer painted; buttons expose role, label, and enabled state. Removed text and controls leave the layout, hit-testing, focus cycles, and AccessKit tree. New controls get 44 x 44 px targets and labels.
- No new palette tokens, fonts, theme changes, motion presets, or persisted state. Banners in Focus remain transient system messages, not chrome.
- Local only: no push, tag, release, workflow dispatch, or deploy. Leave user-owned `docs/screenshots/` changes untouched and keep `U+2014` out of changed files.

### Focus view

- **No top strip.** `View::FocusMode` renders without `top_strip`: no wordmark, `Focus today`, `Main`/`Stats`/`Focus`/`Settings` tabs, or Minimize/Maximize/Close buttons. Resize edges and view entry motion stay. Banners still render at the top only when present (recovery, save error, undo, idle pause, reminder); otherwise the top edge is empty.
- **Layout.** The clock and control block are centered horizontally and vertically in the available area, with 20 px minimum side and vertical padding, and a 28 px gap between clock and controls. If transient banners or an unusually short area prevent centering, the block top-aligns with the same padding and scrolls with the hidden scrollbar.
- **Controls.** A centered row with a 12 px gap:
  - Primary 44 px button: `Start`, `Pause`, `Resume`, or `Start break` when an idle Pomodoro break is ready.
  - Secondary 44 px button while a timer is active or an idle Pomodoro break is ready: `Stop` during focus phases, `Skip break` during a break or idle Pomodoro break ready.
  - `Take a break` secondary 44 px button appears on its own centered row 8 px above the primary row only while Flowtime focus is running and the break cue is due. The `You have been at it 25m.` sentence is removed; the button label carries the cue. It logs the session and starts the 5 minute break, as today.
  - `Start` is disabled when idle with no selected open task and no idle break ready, with hover tooltip `Select a task in Main`. When Focus opens idle with open tasks and no valid selected task, it selects the first open task (the existing entry fallback) and focuses primary so Start is available; task selection and switching otherwise happen only in Main. Primary, secondary, and break actions keep their current timer semantics.
- **State cues.** Primary label carries idle/running/paused and idle break ready. Secondary label carries focus vs break and idle break ready. The optional `Take a break` button carries Flowtime break due. Completion notices are no longer painted in Focus; they remain on Main, and the tray snapshot is unchanged.
- **No persistent text.** Remove the state line, bound task title line, idle task picker and its empty message, Flowtime due sentence, and `Esc returns to the timer.` footer. No task title appears while active.
- **Exit.** `Esc` still closes to Main and focuses the top-strip `Focus` button. Because the strip and window buttons are gone, a 44 x 44 exit target sits flush in the top-right corner: a painted 1.5 px `×` in `ink_muted`, hidden at rest, shown when the corner target is hovered (surface hover fill) or keyboard-focused (2 px `accent` ring). It remains in AccessKit as `Exit Focus view` with tooltip `Exit Focus view`, and clicking it uses the same close path as `Esc`. It does not use the danger color because it leaves the view, not the app.
- **Window drag.** Pressing and dragging the primary pointer anywhere outside buttons, banners, and the exit target, including over the clock area, sends `ViewportCommand::StartDrag`. No double-click maximize is added in Focus. Background clicks still clear keyboard focus through the existing rule.
- **Focus cycle.** Visual order, wrapping: optional `Take a break` (`FocusModeBreak`) -> primary (`FocusModePrimary`) -> secondary (`FocusModeSecondary`, when active or idle break ready) -> exit (`FocusModeExit`). `FocusModeTask` and the task picker paths are removed. Shift+Tab reverses. Keys: Enter/Space activates the focused control; `Take a break` starts the break and focuses primary; secondary stops or skips and focuses primary; exit closes Focus; `Esc` closes from any focus. Main global shortcuts stay inactive.

### Mini mode

- **Same window contract.** Fixed 340 x 220, non-resizable, always on top, with 14 px side, 10 px top, and 12 px bottom margins. Replaces the top strip, banners, and resize edges; exiting restores the previous view, focus, window size, and maximized state. No new double-click action because the window cannot resize or maximize.
- **No header or task title.** Remove the 44 px header, state line, left drag region, `Exit mini` text button, and task title line. The clock is centered over the controls as one vertically centered group with a 14 px clock-to-controls gap.
- **Controls.** Same labels, enabled rules, tooltip (`Select a task in Main` when disabled), and timer behavior as Focus: primary plus secondary in a centered 12 px-gap row, and optional `Take a break` on its own row 8 px above while Flowtime focus is running and the break cue is due. The fixed height fits the 64 px clock and both rows.
- **Close.** `Esc` and `M` still exit from any mini focus, and `S`/`B` keep their current actions. The same 44 x 44 hidden-until-hover-or-focus `×` target sits flush top-right: painted `×` in `ink_muted`, surface fill on hover, 2 px `accent` ring on keyboard focus, AccessKit label and tooltip `Exit mini mode`; clicking or activating it calls `exit_mini`.
- **Window drag.** Pressing and dragging the primary pointer anywhere outside the buttons and exit target sends `StartDrag`; the whole background is the drag region. Background clicks still clear focus through the existing rule.
- **Mini cycle.** Visual order, wrapping: optional `Take a break` (`MiniBreak`, when due) -> primary (`MiniPrimary`) -> secondary (`MiniSecondary`, when active or idle break ready) -> exit (`MiniExit`). Shift+Tab reverses; Left/Right cycles; Enter/Space activates the focused control; `S` stops or skips the break and focuses primary; `B` takes a Flowtime break when due and focuses primary. `MiniExit` is now visually hidden until focused or hovered but stays in the cycle and AccessKit.

## Verification and documentation

- Unit tests: Focus clock cap and fit at default, wide, and minimum sizes; mini clock fit and group height with and without the break row; view frame omits the strip only for Focus; focus cycle and normalization after removing `FocusModeTask` and adding `FocusModeExit`/`MiniBreak`; Enter/Space on break and exit controls; opening Focus selects the first open task and never enters a picker focus; tooltips and labels for disabled Start and exit targets; Esc/M/click exit paths; state line remains available for clock accessibility labels.
- Format, `cargo test --locked`, `cargo clippy --all-targets -- -D warnings`, `git diff --check`, and a `U+2014` grep. No new dependencies.
- Local Xvfb visual checks in light and dark, default and minimum sizes, for Focus idle, running, paused, Flowtime break due, idle Pomodoro break ready, and no open task; mini idle, running, break due, hovered exit, and keyboard-focused exit. Real window drag, AlwaysOnTop, and restore remain window-manager checks under Xvfb limitations.
- Update `DESIGN.md` (Focus view, mini mode, typography, composition/chrome, keyboard map, accessibility notes, copy tone), `docs/reference.md` (Focus/mini behavior, focus cycles, keys, screenshot index wording), README Focus/mini captions and alt text, and site Focus/mini captions and alt text if their screenshots are refreshed. Regenerate tracked README/site images for the changed views without touching `docs/screenshots/`. Record checks in `docs/verification.md`.
- Out of scope: Main console behavior, timer rules and persistence, tray labels and actions, theme picker, installer, Stats, Settings, Task details, and new features such as task switching or state text inside Focus/mini.
