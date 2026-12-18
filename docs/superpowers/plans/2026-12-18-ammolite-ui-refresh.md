# Ammolite UI Refresh Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship the six approved UI/UX upgrades: a real quick-add composer, Instrument Sans and Spline Sans Mono typography, a fading mode switcher while a timer is active, MOTION 2 transitions with a Reduced motion setting, a Settings view, and borderless custom window chrome.

**Architecture:** Keep all mutations and navigation in `App` (`src/app.rs`) so they stay headless-testable. Add `src/motion.rs` for authoritative durations, reduced-motion handling, easing wrappers, color-state mixing, and pure ring-transition state. Extend `theme.rs` with font embedding and monospace families. Paint new chrome in `src/ui/top_strip.rs` and `src/ui/window.rs`, the Settings view in `src/ui/settings.rs`, and animate existing widgets, composer, mode track, dial, ledger rows, and window controls through shared helpers.

**Tech Stack:** Rust 1.100, egui/eframe 0.37 (glow, x11, wayland, accesskit, clipboard), serde/serde_json, embedded Instrument Sans and Spline Sans Mono static TTFs (OFL), no new runtime dependencies.

**Spec:** `docs/superpowers/specs/2026-12-18-ammolite-ui-refresh-design.md` is the binding authority, including the Builder check resolutions.

## Global Constraints

- UI copy is English, sentence case; no em dash (U+2014) in UI copy, docs, or comments.
- Palette tokens stay exactly as in `DESIGN.md`; normal text keeps WCAG AA contrast (>= 4.5:1) in both themes.
- All tap/click targets are at least 44 px, including composer Add, Settings controls, and window buttons.
- Authoritative durations: hover `FAST = 0.12`, press `PRESS = 0.08`, mode track and block fills `STANDARD = 0.18`, done rows `FADE = 0.16`, phase color and settings entry `SLOW = 0.22`. No inline durations elsewhere. Reduced motion makes every custom duration 0 and sets egui `style.animation_time = 0.0`.
- `STATE_VERSION` stays 1. `Settings.reduced_motion` defaults false through `#[serde(default)]`; old state files load as `Loaded`, not `Recovered`.
- No transparency, shadows, gradients, rounded window corners, loops, theme color crossfade, or new runtime dependencies.
- Existing shortcuts, save triggers, inline edit semantics, recovery banners, and 63 existing tests stay green; update tests only where the spec changes behavior or names.
- Keyboard focus is custom (`App::focus`), cycles are view-specific, and every focused control paints the 2 px accent ring.

## Review Focus

Inputs and failure modes beyond the happy path, each covered by a test or live check in the task listed:

1. A `version: 1` state file written before this refresh (no `reduced_motion` key) loads cleanly and saves the new field without resetting tasks or timer. (Task 1)
2. Reduced motion zeroes both custom durations and egui's `animation_time`, while Full restores the egui default. (Tasks 1, 2)
3. Starting a timer while `Focus::Mode` normalizes focus to `Primary`; the hidden mode track is skipped by Tab and renders no interactive controls. (Tasks 2, 5)
4. Settings opened by pointer, keyboard, or shortcut commits inline edits; global shortcuts stay inert; Escape closes to the top-strip Settings button; clipboard copy feedback expires and never leaves stale state. (Task 2)
5. Composer ignores blank/whitespace text, Enter and Add use one add path, Add is Role::Button "Add task" and not a Tab stop, and focus returns to the field. (Task 4)
6. Contrast at rest, hover, pressed, and sampled interpolation midpoints passes in both themes for text and controls; Close hover glyph stays readable across the fill transition. (Task 3 and Task 7)
7. Foreground resize hit strips win pointer hits at edges and corners, disable when maximized, and do not swallow clicks away from the 5 px edges and 10 px corners. (Task 7 live check)
8. Xvfb has no window manager: drag, maximize/minimize, and resize commands are verified as far as possible and the real-WM and Windows runtime limits are documented, not claimed. (Task 8)

---

## File structure

```
src/
  lib.rs          add `pub mod motion;`
  motion.rs       new: durations, reduced-motion helpers, mix_state, ring transition
  model.rs        Settings.reduced_motion with serde default
  theme.rs        new font assets, mono families, mono(), apply(ctx, theme, reduced)
  main.rs         borderless viewport
  app.rs          View, Focus changes, Settings actions, copy state, key routing
  ui/mod.rs       view dispatch, style sync, settings entry cleanup, resize overlay call
  ui/widgets.rs   animated hover/press colors, contrast sampling tests
  ui/ledger.rs    composer, mono logged time, row/fold fade
  ui/console.rs   mode collapse/fade, mono countdown value, print scale
  ui/dial.rs      mono clock, phase crossfade, block fill/clear transitions
  ui/top_strip.rs 88/44 px strip, drag/maximize, Settings button, window buttons
  ui/window.rs    new: window buttons, resize edge overlay, command helpers
  ui/settings.rs  new: Settings view, segments, path box, copy feedback
assets/fonts/     InstrumentSans-*.ttf, SplineSansMono-*.ttf, OFL-*.txt
DESIGN.md, README.md, docs/verification.md, docs/screenshots/
```

---

### Task 1: Fonts, motion primitives, and settings migration

**Files:** `assets/fonts/*`, `src/lib.rs`, `src/theme.rs`, `src/motion.rs` (new), `src/model.rs`, `src/app.rs`, `src/ui/mod.rs`.

**Interfaces:**
- `theme::font(weight, size)` stays for Instrument Sans; add `theme::mono(weight, size) -> FontId` for Spline Sans Mono.
- `theme::install_fonts(ctx)` embeds `InstrumentSans-{Regular,Medium,SemiBold,Bold}.ttf` and `SplineSansMono-{Medium,SemiBold,Bold}.ttf`; families: Proportional plus `medium`, `semibold`, `bold`, Monospace plus `mono-medium`, `mono-semibold`, `mono-bold`.
- `theme::apply(ctx, theme, reduced_motion)` sets `style.animation_time = 0.0` when reduced and `egui::Style::default().animation_time` otherwise.
- `Settings { theme, mode, countdown_secs, reduced_motion }`; `Settings::default().reduced_motion == false`; `#[serde(default)]` retained.
- `motion::{FAST, PRESS, STANDARD, FADE, SLOW}` constants, `duration(reduced, secs)`, `ease(ctx, id, target, secs, reduced)`, `expand(ctx, id, target, secs, reduced)`, `ease_in(ctx, id, target, secs, reduced)`, `progress(start, now, secs, reduced)`, `mix_state(rest, hover, press, hover_t, press_t)`, and `RingTransition { last_filled, prev_filled, fade_count, start }` with `update_ring(prev, filled, now)` and `ring_progress(transition, now, reduced)`.

**Steps:**
- [ ] Replace `assets/fonts/` with the seven instanced TTFs and two OFL files from `/tmp/opencode/fonts/`; delete Archivo files and `OFL.txt`.
- [ ] In `model.rs`, add `reduced_motion: bool` to `Settings` (default false).
- [ ] Add tests: old JSON without `reduced_motion` loads via `Store::load()` as `Loaded` with `reduced_motion == false`; saving then loading keeps the field and version 1.
- [ ] Add `motion.rs` with constants and pure helpers. Tests assert exact constants, `duration(true, SLOW) == 0.0`, `duration(false, SLOW) == 0.22`, `progress(start, start, ...) == 0.0`, `progress(start, start + secs, ...) == 1.0`, reduced progress is 1.0, `mix_state` endpoints, and ring transition growth/shrink/steady behavior.
- [ ] Rewrite `theme.rs` font constants/install and add `mono`. Update `theme::apply` signature and `ui/mod.rs` `sync_theme` (rename or extend) to call it with `app.state.settings.reduced_motion`, tracking both theme and reduced flag in `App`.
- [ ] Run `cargo test`; expected: new migration and motion tests pass, existing tests pass.

**Commit:** `feat: add instrument and spline fonts, motion primitives, settings migration`

---

### Task 2: View state, Settings actions, focus cycles, and key routing

**Files:** `src/app.rs`, `src/ui/mod.rs` (compile call sites), `src/ui/top_strip.rs` (temporary Focus::Settings arm only if needed).

**Interfaces:**
- `pub enum View { Main, Settings }` with `Default = Main`.
- `Focus` drops `Theme`; adds `Settings`, `SettingsBack`, `SettingsTheme`, `SettingsMotion`, `SettingsCopy`.
- `App` adds non-persisted `view: View`, `copied_until: Option<i64>`, `last_reduced_motion: Option<bool>`.
- Actions: `open_settings(now)`, `close_settings()`, `set_theme(theme)`, `toggle_theme()`, `set_reduced_motion(bool)`, `copy_path(ctx, now)`, `save_path() -> String`, `copy_feedback(now) -> bool`.
- Main focus cycle: `Add`, optional `Row`, optional `DoneFold`, optional `DoneRow` (open fold and idle), optional `Mode` (idle only), optional `Stepper` (idle Countdown only), `Primary`, optional `Secondary` (active), `Settings`.
- Settings focus cycle: `SettingsBack`, `SettingsTheme`, `SettingsMotion`, `SettingsCopy`.
- Settings keys: `Tab`/`Shift+Tab` cycle; `Enter`/`Space` activate (Back closes, Theme and Motion toggle, Copy path copies); Left/Right on Theme picks Light/Dark and on Motion picks Full/Reduced; `Escape` closes to main with focus `Settings`. Global shortcuts are consumed/ignored while Settings is open. `T` still toggles theme on main.
- `open_settings` commits a pending inline edit, sets `view = Settings`, focuses `SettingsBack`, sets reveal pending; `close_settings` sets `view = Main`, focuses `Settings`, clears copy feedback timer.
- `copy_path` calls `ctx.copy_text(self.save_path())` and sets `copied_until = Some(now + 2)` (about 1.5 s at one-second clock resolution); `logic` requests a 200 ms repaint while feedback is active and clears it after expiry.
- Update existing tests that referenced `Focus::Theme` to the new Settings flow.

**Steps:**
- [ ] Write failing app tests first for: settings cycle wrap and reverse; Tab from `Focus::None` in Settings enters Back; Escape closes to main focus Settings; Enter/Space/Left/Right behavior for Theme, Motion, Back, Copy; global keys (`A`, `T`, `Enter`, `1`) inactive in Settings; timer running while Settings open keeps saving/ticking; opening Settings commits inline edit; `Mode` focus normalizes to `Primary` when timer starts; main cycle excludes Mode while active; copy feedback active then expires; settings mutations persist.
- [ ] Run `cargo test`; expected: new tests fail, existing tests referencing `Focus::Theme` fail to compile. Capture RED output.
- [ ] Implement `View`, `Focus` changes, fields, actions, cycles, key routing, normalization, and repaint in `logic`. Adjust existing tests to the new focus names and cycle order.
- [ ] Run `cargo test`; expected: all tests pass.

**Commit:** `feat: add settings view state, focus model, and key routing`

---

### Task 3: Animated shared widgets and contrast sampling

**Files:** `src/ui/widgets.rs`.

**Interfaces:**
- Widgets read reduced motion from `ui.ctx().data` or pass it? Use `crate::motion::is_reduced(ui)`? Define `motion::reduced(ctx, id)`? Simpler: `motion` helpers accept `reduced: bool`; widgets obtain it from `ui.ctx().data(|d| d.get_temp::<bool>(Id::new("ammolite_reduced_motion")).unwrap_or(false))` through a `pub fn reduced(ui: &Ui) -> bool` helper stored by `ui::frame` each frame. `ui::frame` inserts `reduced` into ctx data before painting. Tests can call pure helpers with explicit bools.
- `button`: primary/secondary fill/stroke hover (`FAST`) and press (`PRESS`) use `motion::mix_state`; primary text stays `on_accent`; secondary text stays `ink`; enabled primary/secondary text shifts down 1 px while pressed.
- `checkbox`, `segment_sized`, `text_button`: hover/press color transitions via `motion::mix_state`; text button label uses 14 px SemiBold and underline fades in over `FAST`.
- Keep existing public signatures (`allocate`, `button`, `checkbox`, `segment`, `segment_sized`, `text_button`, `text_button_width`, `focus_ring`, `Kind`, `mix`).

**Steps:**
- [ ] Add failing tests in `widgets.rs`: for both themes, every sampled `mix_state` combination (t = 0, 0.25, 0.5, 0.75, 1) for primary fill/text, secondary fill/stroke/text over `bg`, segment active fill/text, segment inactive fill/text, checkbox checked fill/check and disabled states meets AA (>= 4.5:1) for text pairs. Expected RED: missing helpers or contrast failure.
- [ ] Implement animations through `motion` constants, add text vertical shift when pressed on buttons, adjust text_button font to 14, and keep focus rings.
- [ ] Run `cargo test`; expected: all widget contrast and existing tests pass.

**Commit:** `feat: animate widget hover and press states with contrast checks`

---

### Task 4: Quick-add composer and ledger typography

**Files:** `src/ui/ledger.rs`.

**Interfaces:**
- Pure helper `pub(crate) fn can_add(text: &str) -> bool { !text.trim().is_empty() }` drives Add enabled state.
- Composer row: 48 px track, radius 6, 1 px `line` border animating to `ink_muted` on hover, `surface` fill; left 44 px plus hit area focusing the field; borderless 15 px Medium TextEdit with `Add a task…` hint; inline 64x44 Add button inset 2 px, radius 4, disabled when `!can_add`, enabled accent/on_accent with primary hover/press mixes, pressed content down 1 px.
- Enter in the field and clicking Add both call `app.add_task(now)`, keep/return focus to the field, set `Focus::Add`, and reveal the composer. Blank text is ignored. Escape clears and leaves the field. Clicking the field or plus commits pending inline edit first.
- Add button registers `WidgetInfo::labeled(Role::Button, enabled, "Add task")`, pointing-hand cursor only when enabled, is not a Tab stop.
- Composer focus ring (`Focus::Add` or field focus) surrounds the whole track with the 2 px accent offset ring.
- Logged task time in open and done rows uses `mono(Weight::Medium, 12.5)`; row titles/edit stay 15 px Medium Instrument Sans.

**Steps:**
- [ ] Add failing unit tests for `can_add`: empty, spaces/tabs false; `"a"`, `"  a  "`, unicode true; existing add-task trim/cap/clear behavior remains.
- [ ] Run `cargo test`; expected RED (missing `can_add` and composer changes not compiled yet).
- [ ] Implement composer and mono logged time in `ledger.rs`. Keep row hover/cursor/delete/fold behavior; add hover and done-row fade via `motion::ease` with `FAST`/`FADE` (done rows fade in on open, close immediate) and press color interpolation on Add; animate row/fold surface fills with `FAST`.
- [ ] Run `cargo test`; expected all pass.

**Commit:** `feat: build task composer and animate ledger rows`

---

### Task 5: Mode switcher collapse and dial motion

**Files:** `src/ui/console.rs`, `src/ui/dial.rs`, `src/motion.rs` (ring helpers if adjusted).

**Interfaces:**
- Mode track visibility `t = motion::expand(ctx, Id::new("ammolite_mode_track_visible"), idle, STANDARD, reduced)`.
- When `t > 0.001`: render the 48 px track scaled to `48.0 * t` height, clip to the collapsed rect, multiply opacity by `t`; include top and bottom 8 px gaps scaled by `t` so the mode row moves up in the same animation. When `t <= 0.001`, allocate nothing and draw no mode controls or AccessKit radios.
- Interactive/radio behavior only when `idle`; while not idle or collapsing the track segments are disabled, non-clickable, no hand cursor, no focus ring, no hover; active mode styling still paints during fade. `Focus::Mode` ring only when idle.
- Mode row stays visible; controls live in the same column as before.
- Console context title 22 px SemiBold; countdown value `mono(Weight::Semibold, 14.0)`; all other console prose stays Instrument Sans at existing sizes.
- Dial clock uses `mono(Weight::Bold, 72.0)` with auto-shrink; phase fill crossfades `accent` <-> `rest` over `SLOW` via `motion::ease_in`; block transitions via `motion::update_ring` stored in `ctx.data` under a stable id, progress over `STANDARD` with cubic-out; newly filled blocks fade from `line` to filled color, cleared blocks fade from filled color to `bg`; reduced motion is instant. Mode segment focus and AccessKit are gated as above.

**Steps:**
- [ ] Add failing tests: `motion::update_ring` growth/shrink/steady and `ring_progress` endpoints/reduced; a pure `mode_track_visible_height(t) -> f32`/`mode_track_gate(idle)` helper if extracted; verify mode track target visibility is false when status Running/Paused; existing console tests pass.
- [ ] Run `cargo test`; expected RED for new helper tests.
- [ ] Implement `console.rs` and `dial.rs` changes with animation state and typography. Ensure pressing Start/Pause/Resume while Mode focus moves focus via Task 2 normalization.
- [ ] Run `cargo test`; expected all pass.

**Commit:** `feat: collapse mode switcher and animate dial fill and phase`

---

### Task 6: Settings view

**Files:** `src/ui/settings.rs` (new), `src/ui/mod.rs`.

**Interfaces:**
- `pub fn column_layout(available: f32, window_width: f32) -> (f32, f32)` returns `(column_width, left_pad)`: below 780 px window width uses full `available` with 0 pad; at/above 780 px caps at 560 px and centers.
- `pub fn settings(ui: &mut Ui, app: &mut App, now: i64, available_width: f32, window_width: f32, p: &Palette)`.
- `ui::frame` renders top strip, banners, then either main (wide >= 780, narrow < 780) or Settings; background clicks clear focus through existing `handle_keys` behavior. For Settings, removes the entry-animation memory marker when not open; when open, header stats includes title `Settings` 24 px SemiBold, `Back` text button (`Focus::SettingsBack`), hairline rules, sections Appearance / Motion / Data, exact copy from spec, segmented tracks 44 px cells (48 px track, 2 px inset), path box with wrap-anywhere mono 12.5 path and secondary button `Copy path`/`Copied`, footer `Esc returns to the timer.` in 12 px Medium muted.
- Entry animation: on first Settings frame record `ui.input(|i| i.time)` in ctx data; progress over `SLOW` with cubic-out; fade via `ui.multiply_opacity` and slide `10 px` from right via `ui.with_visual_transform(TSTransform::from_translation(...))`; request repaint while progress < 1; reduced motion progress 1 immediately. Closing returns main immediately.
- Settings controls set their focus on click and reveal focus; focus ring around the whole track for Theme/Motion when their focus is set.

**Steps:**
- [ ] Add failing tests for `column_layout`: available 400/window 779 -> (400, 0); available 700/window 780 -> (560, 70); available 400/window 780 -> (400, 0); available 900/window 1000 -> (560, 170). Expected RED.
- [ ] Run `cargo test`; expected RED.
- [ ] Implement `settings.rs`, wire view dispatch and entry cleanup in `ui/mod.rs`, call `app.reveal_focus` for focused controls, call `app.copy_path` on click, and ensure top strip stays across both views.
- [ ] Run `cargo test`; expected all pass.

**Commit:** `feat: add in-window settings view`

---

### Task 7: Borderless chrome, title strip, window buttons, resize edges

**Files:** `src/main.rs`, `src/ui/top_strip.rs`, `src/ui/window.rs` (new), `src/ui/mod.rs`.

**Interfaces:**
- `main.rs`: `ViewportBuilder::with_decorations(false)` keeping title, 430x760, min 360x520, resizable.
- `top_strip`: `pub const STRIP_WIDTH_FOR_ONE_ROW: f32 = 600.0`; `height(width)` = 88 below 600, 44 at/above 600. Wordmark 17 px SemiBold; Focus today label Instrument Sans 12.5 Medium muted + duration `mono(Medium, 12.5)`. Single row at >=600: wordmark + focus line left, Settings text button near right before 3 window buttons flush right. Two rows below 600: row 1 wordmark left and window buttons right; row 2 focus line left and Settings button right (20 px inset). 1 px bottom hairline. `Settings` button 44 px target; focus ring when `Focus::Settings` on main; clicking opens Settings (`app.open_settings(now)`), while already in Settings it only focuses Back; no theme text button remains.
- Drag area excludes Settings and window buttons across both rows; primary drag calls `ViewportCommand::StartDrag`; double-click on drag area toggles `ViewportCommand::Maximized(!current)`; cursor stays default. Drag never starts on buttons.
- `window.rs`: `window_buttons(ui, area, p)` draws 3x44 px buttons flush right; glyphs: 10 px line minimize, 10 px square outline maximize / overlapping squares restore, 1.5 px diagonal cross close; hover fill animates to `surface` (Close to `danger`), press mixes toward ink and shifts glyph 1 px down; Close glyph picks the higher-contrast of `ink`/`on_accent` against animated fill; rest/hover/pressed samples keep >= 3:1 for glyphs (and documented text endpoints >= 4.5:1). AccessKit Role::Button labels `Minimize`, `Maximize`/`Restore`, `Close window`; pointing hand cursor; not in Tab ring. Click sends `Minimized(true)`, `Maximized(!maximized)`, `Close`; pure `window_command` helper testable.
- `resize_edges(ctx, p)`: foreground Area over `ctx.content_rect()`, skipped when viewport maximized; 5 px edge strips (N/S/E/W) and 10 px corner squares (NW/NE/SW/SE) placed last/on top at corners; matching cursors (`ResizeVertical`, `ResizeHorizontal`, `ResizeNwSe`, `ResizeNeSw`); primary press sends `BeginResize(direction)` once. Hit strips invisible and non-blocking beyond their rects. Called at end of `ui::frame` so it paints above content.

**Steps:**
- [ ] Add failing tests: `top_strip::height(599) == 88`, `height(600) == 44`, `height(430) == 88`, `height(1200) == 44`; `window_command` maps Minimize, Maximize/Restore (both current maximized states), Close; close glyph contrast samples >= 3:1 for both themes across fill/hover/press interpolation.
- [ ] Run `cargo test`; expected RED/compile failure.
- [ ] Implement `window.rs`, rewrite `top_strip.rs`, set borderless in `main.rs`, wire modules and `resize_edges` in `ui/mod.rs`.
- [ ] Run `cargo test`; expected all pass. Then run clippy/fmt as needed.

**Commit:** `feat: add borderless window chrome, window controls, and resize edges`

---

### Task 8: Documentation, live verification, screenshots, and delivery gate

**Files:** `DESIGN.md`, `README.md`, `docs/verification.md`, `docs/screenshots/*`, `docs/superpowers/specs/2026-12-18-ammolite-ui-refresh-design.md` (status only).

**Steps:**
- [ ] Update `DESIGN.md`: MOTION 2 direction with authoritative durations and reduced motion, Instrument Sans / Spline Sans Mono roles and OFL credits, composer, settings, borderless chrome, Settings focus/keyboard map.
- [ ] Update `README.md`: fonts, composer, active-timer mode collapse, Settings (Appearance/Motion/Data), reduced motion, borderless title strip/window controls, shortcuts, screenshots, credits.
- [ ] Run `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release`, `cargo check --target x86_64-pc-windows-gnu`, and `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` (must be empty).
- [ ] Live Xvfb `:99` run with isolated `AMMOLITE_DATA_DIR` for: composer idle/hover/focused/typing/Add enabled, active timer collapsed mode, Settings view both themes and reduced motion, narrow and wide layouts, window buttons and borderless frame. Capture refreshed screenshots into `docs/screenshots/` and record click-through tables, clipboard path check, and Xvfb no-WM limitation (real drag/maximize/resize needs desktop WM; Windows compile-only).
- [ ] Update `docs/verification.md` with command results, test counts, click-through tables, screenshot list, limitations, and the Antislop Delivery Gate PASS/FAIL table for each item.
- [ ] Check spec status update to implemented if appropriate; do not alter binding decisions.

**Commit:** `docs: document and verify the UI refresh`

---

## Final verification and review

- After Task 8, run the full command gate once more from the final commit.
- Dispatch one fresh-context whole-branch reviewer with the diff, spec, plan, and verification notes. Fix Critical/Important findings with RED-GREEN tests in one pass; record Minor findings in the ledger or fix only if trivial and safe.
- Re-run the gate, then finish the branch.
