# Ammolite UI refresh: design

Date: 2026-12-18
Status: awaiting approval
Scope: quick-add redesign, typography and fonts, active-timer mode switcher, motion, settings view, borderless window chrome.

## Intent and why

The core app works, but the owner reviewed it and asked for a UI/UX pass before expanding it further:

1. The task typing area does not feel designed.
2. Typography and fonts need more character.
3. The mode switcher should fade away while a task timer is active.
4. Animations should feel better.
5. A Settings section should exist, minimal now and easy to expand later.
6. The window should be borderless with in-app window controls.

All six land together because they share the title strip, the motion rules, the typography system, and the focus model. The goal is still the same quiet, tactile desk instrument on warm paper, now more crafted in its details.

The owner chose font option B (new UI family plus tabular mono numerals) and accepted the proposed Settings scope and the rest of the plan.

## Goals

1. Quick-add: turn the plain text box into a clear task composer with a visible Add action.
2. Typography: replace Archivo with Instrument Sans for UI text and Spline Sans Mono for instrument numerals, with a tuned type scale.
3. Mode switcher: fade and collapse the Pomodoro / Flowtime / Countdown track while the timer is not idle; restore it on stop; keep it out of focus and keyboard navigation while hidden.
4. Motion: add short, functional transitions (MOTION 2) with a Reduced motion setting; no decorative loops.
5. Settings: an in-window Settings view with Appearance (Light/Dark), Motion (Full/Reduced), and Data (save location plus Copy path); persist settings with backward-compatible schema loading.
6. Window chrome: borderless window with a custom draggable title bar, double-click maximize/restore, in-app Minimize / Maximize-Restore / Close buttons, and invisible resize edges.

## Non-goals

- No settings beyond the three sections above; no timer-length editors, sound, idle detection, tray, accounts, sync, projects, tags, notes, or import/export.
- No transparency, blur, rounded window corners, custom window shadows, or window icon. The window stays square and opaque; no shadows per DESIGN.md.
- No animated crossfade of Light/Dark theme colors. Mid-blend colors would drop text contrast below AA; theme switching stays instant.
- No looping or ambient animation. No animated timer digit roll.
- No system theme detection; Light and Dark are explicit choices.
- No new runtime dependencies. Font subsetting/instancing happens at development time only.
- No full screen-reader pass and no Windows runtime test (Windows stays compile-checked).

## Anti-goals

- A decorative dashboard, floating cards, gradient chrome, or glass title bar.
- Over-animating content so the timer or tasks move without a state reason.
- Hidden controls that still accept focus or clicks.
- Losing or resetting existing saved data when new settings fields are introduced.

## Constraints

- Stack stays Rust, egui / eframe 0.37, glow renderer, pure-Rust single binary; Linux primary, Windows compile check.
- UI copy stays English, sentence case, plain and specific; no em dashes anywhere in copy, docs, or comments.
- Warm-paper palette and hairlines stay as defined in DESIGN.md; all normal text keeps contrast at or above 4.5:1 in both themes.
- 44 px minimum targets for all pointer and touch controls, including the new Add button, window controls, Settings controls, and segmented switches.
- Keyboard model stays complete: every app control reachable by keyboard, visible 2 px accent focus ring, Escape backs out.
- `antislop` DURING mode and the Delivery Gate apply; DESIGN.md is updated with the new direction (MOTION 2, new fonts, new chrome).
- Existing state files written by the core app (`version: 1`) must load. `STATE_VERSION` stays 1; the new `reduced_motion` field uses serde default so older files load as `false` without recovery.

## Approaches considered

### Typography

- Option A: keep Archivo and add an editorial serif for display moments. Preserves the existing look, less visible change.
- Option B (owner choice): Instrument Sans for UI and Spline Sans Mono for the clock, time metadata, and numeric values. Gives the UI a cleaner contemporary grotesque voice and gives the clock a true tabular instrument numeral, distinct from a default system font. Chosen.

### Quick-add

- Restyle the existing TextEdit only. Cheap, but it still reads as a lone input with no action.
- Composer row with a leading plus mark, inline field, and an in-track Add button that enables when text exists. Keeps one compact control and makes the action visible. Chosen.

### Mode switcher while active

- Keep disabled segments visible in place (current): wastes space and reads as a missed control.
- Hide instantly: abrupt layout jump.
- Fade and collapse in 180 ms, non-interactive, removed from focus and AccessKit while hidden; mode name stays in the context line. Chosen.

### Settings

- Modal overlay: blocks the timer view and adds z-order/focus-trap complexity.
- Separate window: breaks the single-window model and adds viewport state.
- In-window view replacing the main content, with the title strip and banners kept; Back button and Escape return to the timer. Chosen. It is the simplest to extend section by section and simplest for keyboard focus.

### Motion

- Full custom tween state machine in App: more state and manual repaint scheduling.
- egui's animation manager (`animate_bool_with_time_and_easing`, `animate_bool_with_time`) plus a tiny motion helper for duration, easing, and reduced motion. Less state, repaints handled by egui, durations become zero under Reduced motion. Chosen.

### Window chrome

- Keep native decorations: rejects requirement 6.
- Platform-specific OS chrome (Windows custom frame APIs, GTK/Wayland decorations): two code paths, more platform risk.
- `with_decorations(false)` with egui-painted title bar, drag, maximize toggle, window buttons, and invisible resize edge hit zones using `ViewportCommand` (`StartDrag`, `Minimized`, `Maximized`, `Close`, `BeginResize`). One code path for Linux and Windows. Risk: behavior depends on the window manager (maximize/minimize/drag/resize); verify under Xvfb where possible and document untested real-WM and Windows runtime behavior. Chosen.

## Typography and fonts

Fonts, all OFL, embedded with their license files in `assets/fonts/`:

- **Instrument Sans** (UI): static instances Regular 400, Medium 500, SemiBold 600, Bold 700, produced at width 100 from the upstream variable TTF. License file `OFL-InstrumentSans.txt`.
- **Spline Sans Mono** (instrument numerals): static instances Medium 500, SemiBold 600, Bold 700 from the upstream variable TTF. License file `OFL-SplineSansMono.txt`.
- Archivo files and license are removed after replacing all usages; README and DESIGN.md credits updated.

Families in egui:

- Proportional: instrument-sans regular with default fallback fonts for glyph coverage.
- Named sans families: `medium`, `semibold`, `bold` via `theme::font(Weight, size)`.
- Monospace: spline-sans-mono medium plus fallbacks; named mono families `mono-medium`, `mono-semibold`, `mono-bold` via `theme::mono(Weight, size)`.

Type scale (logical px):

| Role | Face | Size | Weight | Color |
| :--- | :--- | :--- | :--- | :--- |
| Wordmark | Instrument Sans | 17 | SemiBold | ink |
| Dial clock | Spline Sans Mono | 72 start, auto-shrinks to fit | Bold | ink |
| Console task title | Instrument Sans | 22 | SemiBold | ink |
| Settings page title | Instrument Sans | 24 | SemiBold | ink |
| Section heading (`Tasks`, settings sections) | Instrument Sans | 16 | SemiBold | ink |
| Task title, row edit | Instrument Sans | 15 | Medium | ink |
| Composer text and hint | Instrument Sans | 15 | Medium | ink / ink_muted |
| Row label, settings row label | Instrument Sans | 15 | Medium | ink |
| Mode segment, segmented settings | Instrument Sans | 13.5 | SemiBold active, Medium inactive | per state |
| Button label | Instrument Sans | 14 | SemiBold | per state |
| Metadata, hints, descriptions | Instrument Sans | 12.5 | Medium | ink_muted |
| Shortcut legend, footer hint | Instrument Sans | 12 | Medium | ink_muted |
| Dial state line | Instrument Sans | 12.5 | Medium | ink_muted / rest |
| Logged task time, focus-today duration, countdown value | Spline Sans Mono | 12.5 (countdown value 14) | Medium / SemiBold | ink_muted / ink |
| Save path | Spline Sans Mono | 12.5 | Medium | ink |

Rules: no uppercase tracked labels; clock and standalone numeric time readouts use the mono family so digits stay fixed-width. Mono applies to the dial clock, task logged time, the duration in the `Focus today` line, the whole countdown value (`25 min`), and the save path. Prose lines that happen to contain numbers (`1 of 4 work sessions · next long break 15m`, flowtime hints, `You have been at it 25m.`) stay entirely in Instrument Sans. This avoids mixed-font sentences and keeps widths predictable. Body line heights stay egui defaults with spacing adjusted per block; contrast ratios are rechecked for every new text pairing in both themes.

## Quick-add composer

Location: top of the ledger, below the `Tasks` heading.

- Full-width outer track, 48 px tall, radius 6, 1 px `line` border, `surface` fill. Hover (when enabled) moves the border toward `ink_muted`; focus paints a 2 px `accent` focus ring around the track with the existing offset style.
- Left 44 px hit area holds a painted plus mark (two 1.5 px strokes, 12 px long, `ink_muted`, shifting to `ink` on hover). Clicking it focuses the text field.
- Center: borderless `TextEdit::singleline` with hint `Add a task…` at 15 px Medium `ink_muted` and typed text at 15 px Medium `ink`; selection uses `accent`. The composer remains enabled while a timer is active.
- Right: inline `Add` button, 44 px tall, 64 px wide, inset 2 px, radius 4. When trimmed text is empty it is disabled (`surface` fill, `line` border, `ink_muted` text). When text exists it is enabled (`accent` fill, `on_accent` text) with the same hover/pressed color mixes as the primary button. It shows a pointing-hand cursor only when enabled.
- Behavior: Enter in the field and clicking Add both call the same add path (trim, ignore blank, 120-char cap, clear, keep focus in the field for the next entry). Escape clears and leaves the field. Clicking the field commits any pending inline row edit first, matching current behavior.
- Keyboard and accessibility: the field stays the Tab stop and `Focus::Add` shows the ring around the whole composer; Enter is the keyboard add path. The Add button registers `Role::Button`, label `Add task`, and its enabled state for AccessKit and pointer users; it is not a separate Tab stop.
- Empty-state copy below the composer stays as is.

## Mode switcher fade and collapse

- Target visibility: the three-segment mode track is visible only while `timer.status == Idle`.
- While not idle, the track collapses smoothly to zero height and fades out over 180 ms (cubic-out), including its 8 px gaps above and below; the mode row and controls shift up in the same animation. When the timer returns to idle the track expands and fades back in 180 ms. Reduced motion makes both instant.
- During collapse and while hidden the track is non-interactive: no hover, no pointing cursor, no click, no focus ring, no AccessKit radio entries once collapsed.
- Focus model: `Focus::Mode` is only in the focus cycle while idle; when the timer leaves idle, focus normalizes to `Primary`. Tab skips the hidden track. The active mode name remains visible in the console context line (`Pomodoro · Focus`).
- The mode-specific row (cycle squares, countdown value, flowtime hint or break-due prompt) stays visible; it carries state independent of switching modes.
- Keyboard shortcuts `1`, `2`, `3` remain ignored by timer logic while a timer is active.

## Motion system

New `src/motion.rs` helper:

- Durations: `FAST = 0.12 s` for hover color changes, `PRESS = 0.08 s` for press color changes, `STANDARD = 0.18 s` for the mode track and block fills, `FADE = 0.16 s` for done rows, `SLOW = 0.22 s` for phase color and settings entry. These constants are authoritative; no inline durations elsewhere.
- `duration(app, secs)` returns 0.0 when `settings.reduced_motion` is true, otherwise the given duration.
- Wrapper functions around `animate_bool_with_time_and_easing` / `animate_bool_with_time` using cubic-out for expansion/fade and ease-in-out for color changes.
- `theme::apply` takes the reduced-motion flag and sets egui's `style.animation_time` to 0.0 when reduced, so built-in egui animations also become instant.

Animated behaviors:

1. **Mode track**: fade and collapse, 180 ms, described above.
2. **Widget state changes**: hover and press color interpolations (120 ms hover, 80 ms press) on primary and secondary buttons, text buttons, segments, checkboxes, stepper buttons, task rows, done rows, done fold, composer Add button, settings segmented controls, and window controls. Primary and secondary buttons and window control glyphs shift their painted content down 1 px while pressed; layout and hit rects do not move. All text endpoints and sampled interpolation midpoints between rest, hover, and pressed states keep AA contrast in both themes.
3. **Dial phase and fill**:
   - Ring fill color crossfades between `accent` and `rest` over 220 ms when the phase changes.
   - A newly filled block fades in from its empty `line` outline color to the filled color over 180 ms. When the ring clears or resets (stop, phase change, target change), previously filled blocks fade out toward the background over 180 ms. Transition state is a small UI-memory record of previous filled count, fade count, and start time. The clock digits themselves do not animate.
4. **Settings entry**: when the Settings view opens, its content fades in and slides 10 px from the right over 220 ms. Closing returns to the main view immediately; no animation plays on initial launch. Reduced motion makes entry instant.
5. **Done rows**: opening the done fold fades the done rows in over 160 ms; closing is immediate.

Interaction and accessibility rules:

- Animation never blocks input; controls are clickable while a transition runs.
- Reduced motion makes every custom duration zero and zeroes egui's animation time; nothing loops in either mode.
- No theme color crossfade; theme switching stays instant for contrast.
- Animations only repaint while active; the existing 200 ms timer repaint while running stays.

## Settings view

State and persistence:

- `Settings` gains `reduced_motion: bool` (default `false`). `#[serde(default)]` on `Settings` means existing state files without the field load normally; `STATE_VERSION` stays 1.
- `App` gains a non-persisted `view: View` with `Main` (default) and `Settings`.
- Screen layout: the title strip and banners stay as they are. When the view is Settings, the central area renders a single scrollable settings column instead of console and ledger; at the existing 780 px content breakpoint and wider the column is capped at 560 px and centered, below 780 px it uses the full width. The 600 px title-strip breakpoint is independent.
- Header row: `Settings` title (24 px SemiBold) on the left and a `Back` text button (44 px target) on the right, hairline rule below.
- Sections, separated by hairline rules, each using a small `section` helper so future rows are easy to add:
  1. **Appearance**: label `Theme`, description `Warm paper for daylight, dim room for night.`, and a two-segment recessed track `Light` / `Dark` (44 px cells, same visual language as the mode track). Selecting applies the theme immediately and saves.
  2. **Motion**: label `Motion`, description `Short transitions that explain state changes. Reduced switches instantly.`, and a two-segment track `Full` / `Reduced`. Selecting applies immediately, saves, and updates egui animation time.
  3. **Data**: label `Save location`, description `Tasks, timer and settings are saved in state.json in this folder.`, the directory path in a `surface` box with 1 px `line` border and monospace wrap-anywhere text, and a `Copy path` secondary button. Clicking or activating copies the directory path to the clipboard and shows `Copied` feedback for about 1.5 seconds, then returns to `Copy path` (no clipboard dependency beyond egui).
- Footer hint: `Esc returns to the timer.` in 12 px muted text.
- The timer keeps running and saving while Settings is open; notices still appear on the main view after returning. The top-strip title bar stays visible and usable (drag, window buttons).

Navigation, focus, and keyboard:

- The top strip theme toggle is replaced by a `Settings` text button (44 px target). Keyboard shortcut `T` still toggles Light/Dark on the main view.
- Opening Settings commits any pending inline task edit, sets `view = Settings`, and focuses `Back`. Clicking an inline field or control sets focus to that control.
- Settings focus cycle: `Back` → `Theme` → `Motion` → `Copy path` → wrap; Shift+Tab reverses. Each focused control paints the standard 2 px accent ring.
- Keys on focused controls: `Enter`/`Space` activates Back, Copy path, and toggles Theme or Motion; `Left`/`Right` on Theme selects Light/Dark explicitly; Left/Right on Motion selects Full/Reduced explicitly. `Escape` closes Settings and returns focus to the top-strip `Settings` button.
- Global timer and task shortcuts (`A`, `E`, `S`, `B`, `T`, `1/2/3`, arrows, Enter start) are inactive while Settings is open.
- Pointer clicks on empty Settings background clear focus to None as elsewhere; Tab from None enters at `Back`.

## Borderless window chrome

Window setup in `main.rs`:

- `ViewportBuilder::with_decorations(false)` plus the existing title, default 430×760 inner size, minimum 360×520, and resizable flag. No transparency, no window shadow, square corners.

Title strip layout:

- Height 88 px for window widths below 600 px: row 1 is a 44 px title bar with wordmark and window buttons; row 2 is a 44 px utility row with `Focus today` and the Settings button. Height 44 px at 600 px and wider: wordmark and `Focus today` on the left, Settings button and window buttons on the right. A 1 px bottom hairline stays. The old 420 px one-row threshold is replaced by 600 px.
- Wordmark `Ammolite` in 17 px SemiBold. `Focus today` uses muted sans label plus monospace duration.
- Drag area: all title-strip space not covered by the Settings button or a window button, across both rows in the two-row layout and across the single row otherwise. That includes the wordmark and the `Focus today` text. Dragging calls `ViewportCommand::StartDrag`; double-clicking toggles `ViewportCommand::Maximized`. Cursor stays default. Dragging does not trigger task/focus actions beyond the standard click-clears-focus behavior.
- Window buttons on the right: Minimize, Maximize/Restore, Close, each 44×44 px, flush to the right edge with square corners. Glyphs are painted geometric marks: 10 px horizontal line for minimize; 10 px square outline for maximize and overlapping squares when maximized; 1.5 px diagonal cross for close. Rest and hover: glyph `ink`, hover fill `surface`; Close hover fills `danger` with `on_accent` glyph. Pressed mixes darker like other controls and shifts the glyph 1 px down. Each registers `Role::Button` with labels `Minimize`, `Maximize` or `Restore`, and `Close window`; buttons show a pointing-hand cursor. They are pointer and AccessKit controls and are not in the app Tab ring; keyboard users use the operating system's window shortcuts.
- Commands: Minimize sends `ViewportCommand::Minimized(true)`, Maximize/Restore sends `ViewportCommand::Maximized(!maximized)` using the viewport's current maximized state, Close sends `ViewportCommand::Close`. All state is already saved on change, so closing needs no extra prompt.
- Resize edges: 5 px invisible hit strips along all four window edges and 10 px corner squares, placed above content so they win pointer hits, with matching resize cursors (`ResizeHorizontal`, `ResizeVertical`, `ResizeNwSe`, `ResizeNeSw`). Pressing the primary button on a strip sends `ViewportCommand::BeginResize(direction)`. Edge hit zones are disabled while the window is maximized. No visible resize grip is added to keep the surface quiet.
- Settings button: 44 px tall text button labeled `Settings`, right-aligned before the window buttons in the single-row strip or at the right of the utility row in the two-row strip, focused when `Focus::Settings`. No theme text button remains in the strip.

## Focus model changes

- `Focus` drops `Theme` and adds `Settings`, `SettingsBack`, `SettingsTheme`, `SettingsMotion`, `SettingsCopy`.
- Main focus cycle: `Add` → `Row` (if open task) → `DoneFold` (if done task) → `DoneRow` (if fold open and idle) → `Mode` (only if idle) → `Stepper` (only if idle Countdown) → `Primary` → `Secondary` (if active) → `Settings`. Wraps.
- Settings focus cycle: `SettingsBack` → `SettingsTheme` → `SettingsMotion` → `SettingsCopy`, wraps.
- Normalization moves invalid focus to the next valid control in the current view; when the timer starts while `Mode` is focused, focus moves to `Primary`; when leaving Settings for any reason, focus moves to `Settings` on the main view.
- Existing shortcuts, done-row behavior, inline edit behavior, notice clearing, and save semantics remain unchanged except where this document changes them.

## Files and structure

- `src/theme.rs`: font embedding and families, new type helpers, `mono` helper, `apply` motion time, palette unchanged.
- `src/motion.rs` (new): durations, reduced-motion duration helper, easing wrappers, small ring transition helper if pure logic is worth testing.
- `src/model.rs`: `Settings.reduced_motion` with serde default; tests for old-file load.
- `src/main.rs`: borderless viewport setup.
- `src/app.rs`: `View`, new focus variants, settings actions (`open_settings`, `close_settings`, `set_theme`, `set_reduced_motion`), settings key routing, focus-cycle updates, copy-path support state, tests.
- `src/ui/mod.rs`: view dispatch (Main vs Settings), settings entry animation, banners unchanged, layout constants.
- `src/ui/top_strip.rs`: borderless title bar, drag/maximize, window buttons, utility row, Settings button, focus-today typography, new 600 px one-row threshold.
- `src/ui/window.rs` (new, optional): resize edge overlay and window button painting if not kept in top_strip.
- `src/ui/ledger.rs`: composer widget, typography, hover/press transitions, done-row fade.
- `src/ui/console.rs`: mode track fade/collapse and focus gating, typography, hover/press transitions.
- `src/ui/dial.rs`: mono clock, phase color crossfade, block fill/clear transitions.
- `src/ui/settings.rs` (new): Settings view, rows, segmented settings control, copy feedback.
- `src/ui/widgets.rs`: shared stateful hover/press helpers, segmented control reuse, contrast tests including interpolated midpoints.
- `assets/fonts/`: new Instrument Sans and Spline Sans Mono TTFs plus OFL license files; remove Archivo files and license.
- `DESIGN.md`, `README.md`, `docs/verification.md`: update typography, MOTION 2, chrome, settings, shortcuts, click-through tables, screenshots list, antislop Delivery Gate recheck.

## Verification

- Unit tests: settings migration (old JSON without `reduced_motion` loads and saves), settings actions persist, focus cycles and normalization for main and settings views, hidden mode track skipped while active, reduced-motion durations are zero, animation helper endpoints, composer semantics (blank ignored, button and Enter share path), top-strip height threshold, contrast checks for rest/hover/pressed and sampled hue mixes in both themes, ring transition helper.
- Existing 63 tests keep passing; update ones referencing `Focus::Theme`, top-strip threshold, or theme apply signature.
- Manual/live under Xvfb with isolated `AMMOLITE_DATA_DIR`: screenshots of composer idle/hover/focused/typing/Add enabled, active timer with collapsed mode track, settings view both themes, reduced motion, narrow and wide layouts, and window buttons. Borderless confirmed by running without OS decorations and exercising buttons where the Xvfb window manager allows; note that Xvfb has no window manager, so real drag/maximize/resize behavior needs a desktop check.
- Commands: `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release`, `cargo check --target x86_64-pc-windows-gnu`; grep to confirm no em dash in README, DESIGN.md, docs, src.
- Refresh the changed screenshots in `docs/screenshots/` and add a Settings screenshot; update `docs/verification.md` click-through tables and the Antislop Delivery Gate report before delivery.

## Builder check resolutions (author calls)

A fresh builder review raised five ambiguities. All were minor and settled here without changing the agreed direction:

1. Motion constants are authoritative: `FAST` 0.12 for hover, `PRESS` 0.08 for press, `STANDARD` 0.18 for mode track and block fills, `FADE` 0.16 for done rows, `SLOW` 0.22 for phase color and settings entry. Tests use these values.
2. The composer plus hit area is 44 px, matching the 44 px minimum target rule. The field loses 4 px of width to it.
3. Mono is used for standalone instrument readouts only: dial clock, logged task time, the duration in `Focus today`, the whole countdown value, and the save path. Prose lines with numbers stay fully in Instrument Sans, so no mixed-font sentences.
4. Settings uses the existing 780 px content breakpoint for the 560 px centered cap; the 600 px title-strip breakpoint is separate. Between 600 and 779 px the settings column is full width.
5. The whole title strip is draggable except the Settings button and the window buttons, across both rows when the strip has two rows. This includes the wordmark and the `Focus today` text.

## What is left to the builder

- Exact font instance file names and fontTools instancing commands; verify rasterization, fallback coverage for `…`, `·`, `−`, `×`, and clock digit width inside the ring at all diameters.
- Exact resize-edge implementation details (overlay layer or top-level interaction) that work with egui 0.37 panelling, scroll areas, and Xvfb; keep hit strips from blocking first/last rows.
- Whether to extract window painting into `src/ui/window.rs` or keep it in `top_strip.rs`; keep functions small.
- Exact placement of section rules, spacing in Settings, and composer inner paddings within the tokens above.
- Settings action test seam for clipboard copy (egui `copy_text` cannot be asserted headlessly; test the copy string and feedback timer state, verify clipboard live if the Xvfb clipboard allows).
- Updating any docs/tests affected by the focus enum rename (`Theme` → `Settings` family).
