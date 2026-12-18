# Ammolite Core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship the core of Ammolite: a small Rust/egui desktop app with tasks, Pomodoro/Flowtime/Countdown timers bound to tasks, local JSON persistence, and the warm-paper/Braun-dial visual direction, in a phone-like default window that resizes into a desktop layout.

**Architecture:** One binary plus a library crate. Pure logic (`model.rs`, `timer.rs`) has no egui dependency and is unit-tested; `app.rs` holds all mutations and persistence triggers and is headless-tested; `ui/` paints everything with egui and `theme.rs` owns tokens and fonts. Timer math is driven by unix seconds and a pure `advance()` so running timers survive restarts and catch up.

**Tech Stack:** Rust 1.100, `egui`/`eframe` 0.37 (glow renderer, wayland, x11, accesskit, clipboard, default_fonts, system_fonts), `serde`/`serde_json`, `directories`, `chrono`, embedded Archivo static TTFs (OFL).

**Spec:** `docs/superpowers/specs/2026-12-18-ammolite-core-design.md` and `DESIGN.md` (both in `/home/cecropia/projects/ammolite`).

## Global Constraints

- Dependencies limited to: `eframe` 0.37, `egui` 0.37, `serde` 1, `serde_json` 1, `directories` 6, `chrono` 0.4 (`clock`, `std`). No dev-dependencies.
- No em dash character (U+2014) in UI copy, docs, or comments.
- All UI copy is English. Name is `Ammolite`. Data dir is `ammolite`; env override `AMMOLITE_DATA_DIR`.
- Design tokens, typography (Archivo Regular/Medium/SemiBold/Bold), sizes, and copy come from `DESIGN.md` and the spec; `antislop` DURING mode applies to every UI change.
- Default window 430×760, min 360×520, resizable; breakpoint for the desktop two-column layout is inner width ≥ 780 px. Interactive targets ≥ 44 px tall.
- Timer constants: Pomodoro 1500/300/900 s, cycle 4; Flowtime cue 1500 s, break 300 s, ring 3600 s; Countdown default 1500 s, step 300 s, min 300 s, max 10800 s; advance loop cap 64.
- Accessibility: every custom painted control registers `widget_info` (label + role); 2 px `accent` focus ring on the focused control; text contrast ≥ 4.5:1 (≥ 3:1 for ≥ 24 px glyphs) in both themes.
- Every mutation is persisted with an atomic write (tmp file + rename); a corrupt or unreadable state file is moved to `state.json.bak` and the app starts fresh with a dismissible banner.

## Review Focus

Inputs and failure modes the spec implies but does not spell out; each has a test in the task listed:

1. System clock jumps backwards (or `run_started_at` lies in the future) while running: elapsed must clamp at zero and never panic or run away. (Task 2)
2. App closed for hours across work, break, and next phases: catch-up resolves phases in timestamp order, credits each to its own completion day, and stops at the 64-iteration cap without hanging. (Tasks 2, 3)
3. A state file whose `timer.task_id` points at a deleted task: focus time still lands in `day_log`, no panic, binding cleared. (Task 2)
4. Long or non-ASCII task titles (200 Persian/emoji chars, whitespace-only): truncated to 120 chars by character count, blank ignored, never sliced mid-codepoint. (Task 4)
5. Unwritable data directory (save fails) and structurally wrong files (JSON array, wrong `version`, truncated file): save error is surfaced without killing the app; bad files are backed up and replaced by fresh state. (Task 3)

---

## File structure

```
ammolite/
  Cargo.toml
  .gitignore
  DESIGN.md
  README.md
  assets/fonts/Archivo-{Regular,Medium,SemiBold,Bold}.ttf, OFL.txt
  src/
    lib.rs          module list
    main.rs         eframe entry, viewport options, font install
    model.rs        Task, Theme, Settings, StateFile, Store, load/save, day log keys
    timer.rs        Mode/Phase/Status/Timer, Notice, transitions, advance, formatting, constants
    app.rs          App struct, actions, save triggers, Focus/Edit state, eframe::App impl, key routing
    theme.rs        palette tokens (light/dark), font families, Visuals apply, contrast helper
    ui/mod.rs       frame layout, banners, shortcut dispatch glue
    ui/widgets.rs   painted button/checkbox/segmented option/focus ring
    ui/dial.rs      painted 60-block dial + center readout
    ui/top_strip.rs wordmark, Focus today, theme toggle
    ui/ledger.rs    add input, task rows, inline edit, done fold, empty state, legend
    ui/console.rs   task context, dial, mode switch, mode rows, controls, notice line
  docs/superpowers/{specs,plans}/...
  design/refs/      pins.json + contact sheets (downloads/ ignored)
```

---

### Task 1: Scaffold crate, fonts, design tokens

**Files:** Create `Cargo.toml`, `.gitignore`, `src/lib.rs`, `src/main.rs`, `src/theme.rs`, `assets/fonts/*`, `README.md` stub.

**Interfaces:**
- Produces: `ammolite::theme::{Theme-palette fn, Palette, install_fonts, apply}`, `ammolite::model::Theme` placeholder is created in Task 2 (in Task 1 put `Theme` in `theme.rs` as `pub enum Theme { Light, Dark }` and re-export from `model` in Task 2, or simply define `Theme` in `model.rs` now with serde derive; prefer defining `Theme` in `model.rs` in this task with `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")]`).

- [ ] **Step 1: Create `Cargo.toml`** (package `ammolite`, edition 2021, `[lib] path = "src/lib.rs"`, `[[bin]] name = "ammolite" path = "src/main.rs"`, dependencies per Global Constraints; copy eframe feature list from `/home/cecropia/projects/cerium/Cargo.toml` minus cerium-only features, keeping glow/x11/wayland/accesskit/clipboard/default_fonts/system_fonts; `[profile.release]` lto = "thin", codegen-units = 1, strip = true).
- [ ] **Step 2:** `.gitignore`: `/target`, `/design/refs/downloads/`, `/state.json.bak`.
- [ ] **Step 3:** Download fonts from `https://raw.githubusercontent.com/Omnibus-Type/Archivo/master/fonts/ttf/Archivo-{Regular,Medium,SemiBold,Bold}.ttf` into `assets/fonts/`; download `OFL.txt` from the same repo (or `google/fonts/main/ofl/archivo/OFL.txt`). Verify each file is a non-empty TTF (starts with `\x00\x01\x00\x00` or `OTTO`).
- [ ] **Step 4:** Write `theme.rs` with `Palette` (fields `bg, surface, ink, ink_muted, line, accent, on_accent, rest, on_rest, danger`), `pub fn palette(theme: Theme) -> Palette` using exact hex values from `DESIGN.md`, `pub fn install_fonts(ctx: &egui::Context)`, `pub fn apply(ctx, theme)`, font family helpers for Regular (`FontFamily::Proportional`), Medium/SemiBold/Bold (named families `"medium"`, `"semibold"`, `"bold"`), and `pub fn font(weight, size) -> FontId`.
- [ ] **Step 5:** Write failing contrast tests in `theme.rs` (helper `contrast(a: Color32, b: Color32) -> f32` using WCAG relative luminance): pairs `ink` on `bg`, `ink` on `surface`, `ink_muted` on `bg`, `ink_muted` on `surface`, `on_accent` on `accent`, `on_rest` on `rest`, `danger` on `bg`, and the same for dark (`ink`, `ink_muted` on `bg`/`surface`, `on_accent` on `accent`, `on_rest` on `rest`, `danger` on `bg`) must be ≥ 4.5. Run `cargo test`, expect failure (missing code), implement until pass. If a dark `on_rest` on `#8FA487` or `danger` pair fails, darken/lighten only within the hue family and update `DESIGN.md` tokens to the measured values.
- [ ] **Step 6:** Minimal `main.rs` opening an empty 430×760 resizable window titled `Ammolite` (min 360×520, title `Ammolite`, `renderer: Glow`) plus `pub mod model;` containing only `Theme`. `cargo build` and `cargo test` pass.
- [ ] **Step 7:** `git add` and commit `feat: scaffold ammolite with archivo fonts and theme tokens`.

---

### Task 2: Timer engine and data model

**Files:** Create `src/timer.rs`, extend `src/model.rs`; tests in both modules.

**Interfaces:**
- Produces (in `timer.rs`):
  - constants listed in Global Constraints, plus `POMODORO_WORK`, `POMODORO_SHORT_BREAK`, `POMODORO_LONG_BREAK`, `POMODORO_CYCLE`, `FLOW_BREAK_CUE`, `FLOW_BREAK`, `FLOW_RING`, `COUNTDOWN_DEFAULT`, `COUNTDOWN_STEP`, `COUNTDOWN_MIN`, `COUNTDOWN_MAX`, `ADVANCE_CAP`.
  - `pub enum Mode { Pomodoro, Flowtime, Countdown }` and `pub enum Phase { Focus, Break }`, `pub enum Status { Idle, Running, Paused }` (serde `rename_all = "lowercase"`).
  - `pub struct Timer { mode, phase, status, task_id: Option<u64>, target_secs: u64, elapsed_secs: u64, run_started_at: Option<i64>, cycle_done: u32 }` with `Timer::for_mode(mode, countdown_secs)`, `now_elapsed(&self, now: i64) -> u64`, `remaining(&self, now: i64) -> u64`, `ring_fraction(&self, now: i64) -> f32` (0 when Idle; Flowtime Focus: `min(1, elapsed/FLOW_RING)`; all other phases: `(elapsed / target).min(1.0)` with target > 0), `break_due(&self, now: i64) -> bool`.
  - `pub enum Notice { WorkFinished, BreakOver, CountdownFinished }`.
  - `pub fn start(&mut StateFile, selected_task: Option<u64>, now: i64) -> bool`, `pause(&mut StateFile, now: i64) -> bool`, `resume(&mut StateFile, now: i64) -> bool`, `stop(&mut StateFile, now: i64) -> bool`, `take_break(&mut StateFile, now: i64) -> bool`, `set_mode(&mut StateFile, mode: Mode) -> bool`, `step_countdown(&mut StateFile, dir: i32) -> bool`, `advance(&mut StateFile, now: i64) -> Vec<Notice>`.
  - `pub fn fmt_clock(secs: u64) -> String` (`mm:ss` under 3600, `h:mm:ss` at/above) and `pub fn fmt_total(secs: u64) -> String` (`0m`, `<1m` for 1..59, `18m`, `1h 05m`).
- Produces (in `model.rs`): `pub struct Task { id, title, done, created_at, logged_secs, pomodoros }`, `pub struct Settings { theme: Theme, mode: Mode, countdown_secs: u64 }` (default Light/Pomodoro/1500), `pub struct StateFile { version: 1, next_id, tasks, timer, settings, day_log: BTreeMap<String,u64> }` with `Default`, `pub fn today_key(ts: i64) -> String` (chrono `Local`, `YYYY-MM-DD`), `pub fn credit_day_log(&mut BTreeMap<String,u64>, ts: i64, secs: u64)`.

Behavior (pinned by tests):
- `now_elapsed` = `elapsed_secs + max(0, now - run_started_at)` when Running with a timestamp, else `elapsed_secs`.
- `start`: Idle or Paused only. Idle requires a selected open task (exists in `tasks`, `!done`); if task missing or done, return false. Binds `task_id`, sets target (Pomodoro focus 1500, Countdown `settings.countdown_secs` clamped, Flowtime 0) and starts Running at `now`. Paused ignores the parameter and resumes from `elapsed_secs`.
- `pause`: Running → fold elapsed into `elapsed_secs`, clear `run_started_at`, Paused.
- `stop`: Running/Paused only. Focus: log `floor(elapsed)` (if ≥ 1 s) to task and `day_log[today_key(now)]`, no pomodoro increment, return Idle Focus with ready target (Pomodoro 1500, Countdown `settings.countdown_secs`, Flowtime 0), clear `task_id`; Flowtime behaves the same. Break: skip (no log), end break (reset `cycle_done` to 0 when `cycle_done >= POMODORO_CYCLE`).
- `take_break`: only Flowtime, Focus, Running or Paused, `now_elapsed >= FLOW_BREAK_CUE`; logs elapsed to task/day at `now`, enters Break target `FLOW_BREAK` Running from `now`.
- `set_mode`: only Idle; updates `settings.mode`, rebuilds timer via `Timer::for_mode(mode, settings.countdown_secs)`; returns false if unchanged or not Idle.
- `step_countdown`: only Idle and Countdown; `settings.countdown_secs = clamp(countdown + dir*300, 300, 10800)`; updates `timer.target_secs`; returns whether value changed.
- `advance(state, now)`: while Running, loop up to `ADVANCE_CAP`:
  - Flowtime Focus never completes; break.
  - Natural completion time for a timed phase is `started + (target - elapsed_before_run)` (i.e. the exact second remaining hit zero). Log focus seconds equal to the phase target at that completion timestamp (date key from the completion timestamp, not `now`). Task increments: Pomodoro work completion adds 1 to that task's `pomodoros`; if the task is gone from `tasks`, still credit day_log and clear `task_id` without panic.
  - Pomodoro work completion: `cycle_done = (cycle_done + 1).min(4)`; next break target = 900 if `cycle_done == 4` else 300; enter Break, Running from completion timestamp, `elapsed_secs = 0`, push `Notice::WorkFinished`. Break completion (Pomodoro or Flowtime): Idle Focus (Pomodoro target 1500), reset `cycle_done` if it was ≥ 4, push `Notice::BreakOver` (for Flowtime only BreakOver).
  - Countdown completion: log target at completion timestamp, Idle Focus at same target, push `Notice::CountdownFinished`.
  - If the cap is hit while still Running: reset to Idle Focus with ready target and no log (absurd clock jump guard).
  - Running with `run_started_at = None` is treated as started at `now` (elapsed = `elapsed_secs`).

- [ ] **Step 1:** Write the failing tests in `timer.rs` covering: start requires open task; pause/resume folds elapsed; stop logs partial and resets; stop on break skips without log and resets cycle after long break; pomodoro full cycle (4 work sessions → breaks 300,300,300,900 auto-started; digits/remaining; task pomodoros = 4); countdown finish + early stop partial; flowtime cue at 1500, take_break before cue rejected, take_break logs and starts 300 s running break; countdown step clamps at 300/10800; set_mode rejected unless Idle; `fmt_clock` (59 → `00:59`, 1500 → `25:00`, 3600 → `1:00:00`, 3725 → `1:02:05`), `fmt_total`; clock-backwards clamps to zero; catch-up across work→short break ending (returns Idle, day_log credited at completion dates); long closure (> 3 h) ends Idle with summed focus only for actual work phases; missing `task_id` target credits only day_log; midnight-crossing work credits the completion day (`today_key(completion_ts)`); 64-cap absurd jump ends Idle Focus.
- [ ] **Step 2:** Run `cargo test` and confirm compile/tests fail (unimplemented).
- [ ] **Step 3:** Implement `model.rs` structs and `timer.rs` until all tests pass. Use `run_started_at + (target - elapsed_secs_before_run)` for completion timestamps; iterate catch-up with absolute timestamps, not `now`.
- [ ] **Step 4:** `cargo test` all green; commit `feat: add timer engine and state model with tests`.

---

### Task 3: Persistence Store with corrupt-file recovery

**Files:** Modify `src/model.rs`.

**Interfaces:**
- Produces: `pub struct Store { pub dir: PathBuf, pub path: PathBuf, pub backup_path: PathBuf }` with `Store::new()` (env `AMMOLITE_DATA_DIR`, else `directories::ProjectDirs::from("", "", "ammolite")` data dir), `Store::from_dir(dir: PathBuf)`, `Store::load(&self) -> LoadOutcome`, `Store::save(&self, state: &StateFile) -> Result<(), String>`; `pub enum LoadOutcome { Fresh(StateFile), Loaded(StateFile), Recovered { state: StateFile, message: String } }`.
- Recovery message copy: `Saved data could not be read, so Ammolite started fresh. The old file is kept as state.json.bak.`

Behavior: missing file → `Fresh(default)`; valid JSON with `version == 1` → `Loaded`; invalid JSON, wrong version, non-object, or unreadable → rename to `backup_path` (replacing any old backup), return `Recovered` with fresh state and the message; if the rename itself fails, still return `Recovered`. `save` creates the dir, serializes pretty JSON into `state.json.tmp`, renames over `state.json`; failures return `Err(display string)` and leave any old `state.json` intact.

- [ ] **Step 1:** Failing tests: roundtrip fresh save/load; missing file → Fresh; corrupt JSON → Recovered + backup exists and holds the bad bytes + later save writes a fresh valid file; wrong version and JSON array → Recovered; unwritable path (make `dir` a regular file so `save` fails) returns Err; `from_dir` paths.
- [ ] **Step 2:** `cargo test` fails; implement; `cargo test` passes. Use `std::env::temp_dir().join(format!("ammolite-test-{}-{n}", std::process::id()))` dirs removed at test end.
- [ ] **Step 3:** Commit `feat: persist state atomically with corrupt-file recovery`.

---

### Task 4: App state and headless actions

**Files:** Create `src/app.rs`; extend `src/lib.rs`.

**Interfaces:**
- Produces:
  - `pub enum Focus { None, Add, Row, DoneFold, Mode, Stepper, Primary, Secondary, Theme }`, `pub struct Edit { pub task_id: u64, pub text: String }`.
  - `pub struct App { pub state: StateFile, pub store: Store, pub selected: Option<u64>, pub add_text: String, pub focus: Focus, pub editing: Option<Edit>, pub done_open: bool, pub banner: Option<String>, pub save_error: Option<String>, pub notice: Option<Notice>, pub edit_focus_pending: bool, last_title: String }`.
  - `App::new(store: Store, now: i64) -> App`: loads (banner set on Recovered), clears `save_error`, runs `timer::advance(&mut state, now)` and sets notice if any; selects bound task if visible, else first open task, else None.
  - `App::save(&mut self)`; `timer_active(&self) -> bool`; `add_task(&mut self, now: i64)`; `toggle_done(&mut self, id: u64, now: i64)`; `delete_task(&mut self, id: u64, now: i64)`; `select_task(&mut self, id: u64)`; `start_edit(&mut self, id: u64)`; `commit_edit(&mut self, now: i64)`; `cancel_edit(&mut self)`; `toggle_primary(&mut self, now: i64)`; `stop_timer(&mut self, now: i64)`; `take_break(&mut self, now: i64)`; `set_mode(&mut self, mode: Mode)`; `step_countdown(&mut self, dir: i32)`; `toggle_theme(&mut self)`; `tick(&mut self, now: i64)`.
- Actions:
  - `add_task`: trim; ignore empty; truncate to 120 chars via `chars().take(120)`; prepend `Task { id: next_id, created_at: now, done: false, logged_secs: 0, pomodoros: 0 }`; `next_id += 1`; clear `add_text`; select the new task if `selected.is_none()`; save.
  - `toggle_done`: ignored while `timer_active()`. Flips `done`; completing the selected task clears selection (picks next open or None); un-completing leaves it unselected; save.
  - `delete_task`: if the timer is bound to it and active, reset timer to Idle without logging (replace with `Timer::for_mode(settings.mode, settings.countdown_secs)` keeping `settings`); remove task; adjust selection to first open task or None if it was selected; close editing if it targeted the task; save.
  - `select_task`: only when `!timer_active()`, task exists and is not done; sets `selected`.
  - `start_edit` / `commit_edit` / `cancel_edit`: edit only when `!timer_active()`; commit trims, empty reverts, sets title, saves; cancel clears.
  - Selection change, completion, edit, delete are rejected while `timer_active()`; add always works.
  - `toggle_primary`: Idle → `timer::start(&mut state, selected, now)`; Running → `timer::pause`; Paused → `timer::resume`; save when true; clear notice.
  - `stop_timer`: `timer::stop`; clear notice; save. `take_break`: `timer::take_break`; clear notice; save.
  - `set_mode` / `step_countdown`: delegate; on change save. `toggle_theme`: flip theme; save.
  - `tick(now)`: if Running, `advance`; on notices: save, set `notice` to the last notice, and if the bound task disappeared clear selection; always clamp `selected` to an existing open task (or bound task while active).
  - `save`: `store.save(&state)`; Err sets `save_error = Some(err)`, Ok clears it.

- [ ] **Step 1:** Failing tests in `app.rs` (no egui): add trims/ignores blank/truncates 200 Persian+emoji chars to 120 and keeps valid UTF-8; add selects first task, second add does not replace selection; toggle done blocked while active; delete active task while running stops timer without adding time and leaves state Idle; edit commit/cancel; start without selection does nothing; full start→pause→resume→stop logs partial to task and saves; set_mode blocked while running; tick catch-up saves and clears selection of missing task; theme toggle persists across `App::new` reload; recovery banner set from `Store::load`; save error sets `save_error` while app state remains usable and next successful save clears it.
- [ ] **Step 2:** `cargo test` fails; implement; green. Commit `feat: add headless app state and actions`.

---

### Task 5: UI foundation (theme apply, widgets, dial painter) + main entry

**Files:** Create `src/ui/mod.rs`, `src/ui/widgets.rs`, `src/ui/dial.rs`; modify `src/theme.rs`, `src/main.rs`, `src/lib.rs`.

**Interfaces:**
- `theme::apply(ctx, theme)`: set `Visuals` from palette (panel fill `bg`, window fill `bg`, extreme_bg `surface`, override_text_color `ink`, weak_text_color `ink_muted`, selection bg accent, selection stroke accent, widget inactive/hovered/active states with transparent fills and `line`/`ink` strokes, zero shadows, corner radii 2-6 px); set `TextStyle` defaults (Body 15, Button 14, Small 12.5) with Archivo families.
- `widgets.rs`:
  - `pub enum Kind { Primary, Secondary }`
  - `pub fn button(ui: &mut Ui, label: &str, kind: Kind, focused: bool, enabled: bool, p: &Palette) -> Response` (≥ 44 px tall; Primary = `accent` fill + `on_accent` 14px semibold, radius 6; Secondary = transparent + 1 px `line` stroke + `ink`; hover/pressed tone shifts; disabled muted; focus ring drawn when `focused`; `widget_info(Role::Button, enabled, label)`; cursor pointing hand when enabled).
  - `pub fn checkbox(ui: &mut Ui, checked: bool, focused: bool, enabled: bool, p: &Palette, label: &str) -> Response` (18 px square, 1.5 px `line` stroke; checked = `accent` fill with cream tick drawn by two lines; 44 px hit target; focus ring; `widget_info(Role::Checkbox, enabled, label)` with selected state).
  - `pub fn segment(ui: &mut Ui, label: &str, active: bool, focused: bool, enabled: bool, p: &Palette) -> Response` (≥ 44 px tall, recessed track handled by caller; active = `ink` fill + `bg` text semibold; inactive transparent + `ink_muted` medium; focus ring; `widget_info(Role::RadioButton/Button, enabled, label)`).
  - `pub fn focus_ring(painter: &Painter, rect: Rect, radius: u8, p: &Palette)` (2 px `accent`, outside).
  - `pub fn text_button(ui: &mut Ui, label: &str, color: Color32, focused: bool, enabled: bool) -> Response` (plain 12.5 px semibold text label with 44 px hit target in the given color, hover underline or brighten, focus ring, `widget_info(Role::Button, enabled, label)`; used for `Take a break`).
- `dial.rs`: `pub fn ring_diameter(column_width: f32) -> f32` = `(column_width - 136.0).clamp(200.0, 280.0)`; `pub fn filled_blocks(timer: &Timer, now: i64) -> usize` = `(timer.ring_fraction(now) * 60.0).round() as usize`, clamped 0..=60 (0 when Idle); `pub fn dial(ui: &mut Ui, diameter: f32, state: &StateFile, now: i64, p: &Palette) -> Response`:
  - Allocate `diameter × diameter` centered; draw 60 trapezoid quads (outer R = diameter/2 - 1, thickness `(diameter * 0.075).clamp(10.0, 18.0)`, each block spans 4.4° of its 6° slot starting at 12 o'clock clockwise). Blocks `< filled` filled `accent` (Focus) or `rest` (Break); others transparent with 1 px `line` stroke. No gradients/glows.
  - Digits text: `fmt_clock` of remaining (Pomodoro/Countdown) or elapsed (Flowtime); Idle shows ready target (Flowtime `00:00`). Font bold family, start 72 px and shrink by 4 until the laid-out width fits `2 * (R - thickness - 12)`; min 20. Draw centered slightly above middle (center.y - 8) in `ink`.
  - State line under digits (inside ring, y = center + 26, 12.5 px medium, `ink_muted`; moss for break; accent for "Break is due"): one of `Focus`, `Paused`, `Break`, `Break is due`, or the notice (`Countdown finished`, `Break over`, `Work finished`). Hover only; `widget_info(Role::Label, true, "25:00, Focus")` for the readout.
- `main.rs`: `Store::new()`, `App::new(store, unix_now())`, `install_fonts(&cc.egui_ctx)` before the first frame. `ViewportBuilder` with title `Ammolite`, inner size 430×760, min 360×520, resizable, renderer Glow. `theme::apply(ctx, theme)` is called from `App::update` whenever the current theme differs from the last applied one (initialized to `None`).

- [ ] **Step 1:** Failing geometry tests in `dial.rs`: `ring_diameter(320)=200`, `ring_diameter(390)=254`, `ring_diameter(520)=280`; `filled_blocks` at Idle = 0, half-done countdown = 30, flowtime at 30 min = 30, at 90 min = 60, zero-elapsed running = 0. Run `cargo test`, fail.
- [ ] **Step 2:** Implement widgets, dial, theme apply, main entry. `cargo test` green; `cargo build`.
- [ ] **Step 3:** Commit `feat: add themed widgets and segmented timer dial`.

---

### Task 6: Frame shell, top strip, banners, responsive layout, window sync

**Files:** Create `src/ui/top_strip.rs`, `src/ui/mod.rs`; modify `src/app.rs` (`impl eframe::App`).

**Interfaces:**
- `ui::frame(app: &mut App, ctx: &Context, now: i64)`:
  - Top panel (`TopBottomPanel::top`, 48 px tall, `bg`, 1 px `line` bottom border via custom painter): wordmark `Ammolite` (16 px semibold), `Focus today {fmt_total(today_secs)}` (12.5 px medium muted; today = `state.day_log.get(&today_key(now))`), right-aligned theme toggle control (44 px target; label shows the action: `Dark` when light, `Light` when dark; click → `app.toggle_theme()`; `Focus::Theme` ring; `widget_info`). Under 420 px strip width, wrap the focus-today text under the wordmark instead of clipping (fixed 48 px only when it fits, otherwise two-row strip).
  - Central panel (`bg`, 20 px horizontal margins): render banners (data recovery from `app.banner`, save error from `app.save_error`), each a `surface` strip with 1 px `line`, text 12.5 px, and a `Dismiss` button (sets field None).
  - Available inner width `w`: `w >= 780.0` → desktop two columns (left ledger 42%, right console 58%, 28 px gutter, each in its own vertical `ScrollArea` filling remaining height); else single vertical `ScrollArea` with console first, a 1 px hairline divider, then ledger. Pass `column_width` to console for dial sizing; in narrow layout the console column width is `w - 40`.
- `app.rs` `impl eframe::App for App::update`: `now = unix_now()`; `tick(now)`; `theme::apply(ctx, state.settings.theme)` when theme changed; `ui::frame(...)`; if `state.timer.status == Running` request repaint every 200 ms; window title: `Ammolite` idle, else `{fmt_clock(display_time)} · Ammolite` (Flowtime elapsed up, others remaining) via `ViewportCommand::Title` only when changed.

- [ ] **Step 1:** Implement; `cargo build`. Run app (`cargo run` on the session display) and verify: opens 430×760 phone-like, top strip correct, no clipping at 360 wide, resizing past 780 switches to two columns; toggle theme persists.
- [ ] **Step 2:** Commit `feat: add window shell, top strip, banners and responsive layout`.

---

### Task 7: Task ledger UI

**Files:** Create `src/ui/ledger.rs`; wire into `ui::frame`.

**Interfaces:** `pub fn ledger(ui: &mut Ui, app: &mut App, now: i64, p: &Palette)`.

Copy: heading `Tasks` + `{n} open`; input hint `Add a task…`; empty state `No tasks yet.` / `Write down the first thing you want to finish.`; done fold `Done ({n})`; legend `A add · Enter start · E edit · Del delete`; active hint on rows `Stop the timer to change tasks` tooltip.

- [ ] **Step 1:** Implement:
  - Quick-add `TextEdit` (surface fill, 1 px line border, 44 px min height, radius 2, 15 px medium): Enter (`lost_focus` or key while focused) calls `app.add_task(now)` and refocuses; Esc clears and sets `Focus::None`; clicking gives `Focus::Add`.
  - Open rows (order = `state.tasks` filtered `!done`), 44 px min height, hairline separators: checkbox (click → `toggle_done`), title (15 px medium; wraps/truncates to column width without overflow; double-click → `start_edit`), right-aligned logged time when > 0 (`fmt_total`), delete `×` (32 px hit area inside 44 px row, visible on hover or when row selected, `danger` on hover; click → `delete_task`). Selected row: `surface` fill + 1 px `line` border + `Focus::Row` ring when keyboard focus on rows. Timer-bound row: 4×4 px `accent` square before title. While `timer_active()`: clicks on checkbox/title/delete are ignored with the tooltip; row dimmed slightly.
  - Inline edit: when `editing.task_id == task.id`, render a `TextEdit` in place with autofocus on first frame (`edit_focus_pending`), Enter → `commit_edit(now)`, Esc → `cancel_edit()`.
  - Done fold: toggle line `Done ({n})` (chevron drawn as a small triangle), expanded rows muted with strikethrough title, checkbox un-completes, delete available; Enter/click toggles `app.done_open`.
  - Empty state when no tasks. Legend muted 12 px at the bottom of the ledger.
  - Every painted interactive element registers `widget_info` with an accessible label; clicks call the App methods from Task 4.
- [ ] **Step 2:** `cargo build`; run and verify: add several tasks (including a long Unicode title), select, edit inline, toggle done, unfold done, delete, empty state; layout holds at 360 px width with no horizontal overflow.
- [ ] **Step 3:** Commit `feat: add task ledger with inline edit, done fold and delete`.

---

### Task 8: Focus console UI

**Files:** Create `src/ui/console.rs`; wire into `ui::frame`.

**Interfaces:** `pub fn console(ui: &mut Ui, app: &mut App, now: i64, column_width: f32, p: &Palette)`.

Copy: `No task selected`; mode labels `Pomodoro`, `Flowtime`, `Countdown`; cycle row `{n} of 4 work sessions · next long break 15m` (after 4th done during long break: `4 of 4 work sessions · long break 15m`); stepper `− {m} min +`; idle flow hint `25 minutes of focus suggests a break`; break-due line `You have been at it 25m.` + text button `Take a break`; primary `Start` / `Pause` / `Resume`; secondary `Stop` / `Skip break`; idle no-task hint `Select a task to begin`; tooltip on disabled Start `Select a task first`.

- [ ] **Step 1:** Implement:
  - Context line: bound task title (20 px semibold) for active timer, else selected task title, else `No task selected` muted; below while active a muted mode/phase line (`Pomodoro · Focus`, `Flowtime · Break`, ...).
  - Dial centered via `dial::dial(ui, ring_diameter(column_width), &app.state, now, p)`.
  - Mode segmented track: 1 px `line` outline, radius 6, three `segment` cells in one row; clicking (or active-key path) calls `app.set_mode(mode)`; track draws a continuous focus ring when `Focus::Mode`.
  - Mode row under track: Pomodoro → four 8 px squares (filled `ink` for completed, `accent` outline for in-progress 4th, `line` outline for rest) + cycle text; Countdown → stepper buttons (`−`, value, `+`) enabled only Idle; Flowtime → idle hint or (when `break_due(now)`) the moss due line with `Take a break` text button → `app.take_break(now)`.
  - Controls row: primary button → `app.toggle_primary(now)` (disabled when Idle and no selected task, tooltip); secondary button shown when Running or Paused → `app.stop_timer(now)` (label `Skip break` in Break phase). 44 px tall, spacing 12.
  - State line inside dial already shows notice; also under the controls when `app.notice` is Some show a muted line (`Countdown finished.`, `Work finished. Break started.`, `Break over.`) plus nothing clickable; cleared on next action.
- [ ] **Step 2:** `cargo build`; run and verify each mode: countdown start/pause/resume/stop logs time to the task and updates header; pomodoro work→auto break with moss ring after long-break cadence; flowtime counts up and break-due appears after 25 min (temporarily test by shortening via state file or waiting); countdown stepper min/max; disabling states.
- [ ] **Step 3:** Commit `feat: add focus console with mode switch, dial and controls`.

---

### Task 9: Keyboard focus model and shortcuts

**Files:** Modify `src/app.rs` (`Focus`, key handling), `src/ui/*` to pass focus flags (already present from Tasks 6–8).

**Interfaces:** `App::handle_keys(&mut self, ctx: &Context, now: i64)` and `App::apply_focus(&mut self, ctx: &Context)` called from `eframe::App::update` before `ui::frame`; `Focus` cycle `Add → Row → DoneFold (only if done tasks exist) → Mode → Stepper (only when Idle + Countdown) → Primary → Secondary (only when shown) → Theme → (wrap)`.

- [ ] **Step 1:** Implement key routing in `handle_keys` (called from `update` before rendering):
  - If a text field is active (`app.editing.is_some()` or `app.focus == Focus::Add`): only text-field keys apply (leave Enter/Esc to the TextEdit handlers; Tab may leave the field: set focus to next control).
  - Otherwise: `Tab` / `Shift+Tab` advance/retreat the focus cycle; if focus is `None`, Tab enters at `Add`. `Esc` sets focus `None` (and no other effect). Keys on the focused control: `Enter`/`Space` activate it (Row: toggle done when Idle; DoneFold: toggle open; Mode: `Left`/`Right` move the active segment and apply it while Idle; Stepper: `Left`/`Right` step; Primary/Secondary/Theme: click action). Row extras: `Up`/`Down` change selection, `E` start edit, `Delete` delete selected, `D` toggle done.
  - Focus `None` global shortcuts: `A` → Focus::Add, `Up`/`Down` selection, `Enter`/`Space` toggle primary, `E` edit, `D` toggle done, `S` stop, `B` take break, `1`/`2`/`3` set mode, `T` toggle theme, `Delete` delete selected. Shortcuts that need Idle are ignored while active (except S/B/T). Consume the keys you handle so egui does not double-process Tab.
  - Pointer clicks also set `app.focus` to the clicked control (row click → `Focus::Row`, etc.); clicking empty background sets `Focus::None`.
  - Mouse hover and keyboard focus both show the 2 px `accent` ring via the `focused` flags already wired in widgets.
- [ ] **Step 2:** `cargo build`; run and verify by keyboard only: Tab through every control in visual order, arrows, Enter/Space activation, Esc, global shortcuts, typing in add/edit fields does not trigger shortcuts. Confirm focus ring visible on every stop.
- [ ] **Step 3:** Commit `feat: add complete keyboard focus model and shortcuts`.

---

### Task 10: Verification, polish, delivery gate

**Files:** Modify as findings require; create `README.md`.

- [ ] **Step 1:** Run `cargo test` (all green) and `cargo build --release`; fix warnings.
- [ ] **Step 2:** Visual click-through on the real display with screenshots (use available desktop tooling; `spectacle -b -n -o <file>` or the agent-desktop tools if available):
  - Default 430×760 light, empty state.
  - Add tasks incl. long Unicode title; select, edit, complete, delete; done fold.
  - Start/pause/resume/stop in Pomodoro; break auto-start (temporarily shorten via a test state file, then restore); countdown finish; flowtime with break-due using a crafted state file with `run_started_at` 26 min in the past.
  - Dark theme in each key state; contrast spot check.
  - Resize to wide desktop two-column (≥ 780) and minimum 360×520; check no overflow, clipping, or overlapping text.
  - Corrupt `state.json` launch → recovery banner + backup file; dismiss button works. Unwritable dir → save error banner.
  - Quit with running timer, reopen → timer continues and window title shows time; quit past completion, reopen → catch-up state correct.
- [ ] **Step 3:** Confirm every interactive element actually does something (R-26/R-35) and record the click-through list with observed results.
- [ ] **Step 4:** Write `README.md`: what Ammolite is, build/run commands, data location + `AMMOLITE_DATA_DIR`, shortcuts table, known limits (single instance, English-only UI, session day attribution).
- [ ] **Step 5:** Run the `antislop` Delivery Gate checklist (Hard Gate, Purpose-Gate, Liveliness, Craftsmanship) against the built UI and record PASS/FAIL with evidence; fix any FAIL before committing.
- [ ] **Step 6:** Commit `docs: add readme and verification notes` and all fixes; summarize in Persian for the user with what works, how to run, and what was skipped.
