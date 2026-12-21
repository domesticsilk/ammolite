# Stats Expansion and Motion Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a 30-day range, Highlights, and Top tasks to Stats, smooth Stats chart entry and range changes, and soften the dial tick ease.

**Architecture:** Pure aggregation (`StatsRange::ThirtyDays`, `Highlights`, `TopTaskRow`, `top_tasks`) goes in `src/stats.rs`; a shared `Tween` and the tick-glide easing change go in `src/motion.rs`; rendering and transient reveal/tween state stay in `src/ui/stats.rs`. No saved-state changes.

**Tech Stack:** Rust, egui / eframe 0.37, existing `crate::motion` helpers, egui `Context` temp data for transient animation state.

**Spec:** `docs/superpowers/specs/2026-12-21-ammolite-stats-motion-expansion-design.md`

## Global Constraints

- Durations stay exactly `FAST = 0.12`, `PRESS = 0.08`, `STANDARD = 0.18`, `FADE = 0.16`, `SLOW = 0.22`.
- `Reduced` makes every new animation render its endpoint instantly.
- No saved-state schema, timer, session, task, or settings field changes; `stats_range` stays transient with `Today` default.
- No new palette tokens, fonts, dependencies, shadows, glows, gradients, loops, bounce, digit rolls, counters, or theme crossfades.
- No em dash (U+2014) in source, docs, or copy. No changes to hit targets, focus order, or breakpoints.
- Do not commit. The working tree already has owner changes and screenshots; never touch `docs/screenshots/`, `docs/superpowers/specs/2026-12-20-*`, or `docs/superpowers/plans/2026-12-20-*`.

## Review Focus

- `day_log` keys that are malformed or non-canonical in `highlights`/`top_tasks`: ignore invalid keys for streak and best-day parsing; never panic or underflow on empty/legacy state or extreme u64 totals.
- Streak across a month/year boundary and when today has no focus yet but yesterday does: use local calendar dates, not string adjacency.
- Retargeting a `Tween` mid-flight: the new tween must start from the current sampled value, never jump or overshoot.
- Range reveal must not replay on first Stats entry, and must not block Focus log interaction while fading; Top tasks bars must settle at exact final proportions.
- Dial tick glide under `Reduced` and on jumps/signature changes must snap as before; only consecutive ticks glide.

---

### Task 1: 30-day Stats range

**Files:**
- Modify: `src/stats.rs` (`StatsRange`, tests)
- Modify: `src/app.rs` (stats key tests)

**Interfaces:**
- Produces: `StatsRange::ThirtyDays`, `StatsRange::ALL = [Today, SevenDays, ThirtyDays, AllTime]`, `label() -> "30 days"`, `range_days(StatsRange::ThirtyDays, now)` = 30 local day keys ending today.

- [ ] **Step 1: Write failing assertions**
  - `range_labels_and_adjacent_wrap`: labels `["Today", "7 days", "30 days", "All time"]`; wraps Today -1 -> AllTime, Today +1 -> SevenDays, SevenDays +1 -> ThirtyDays, ThirtyDays +1 -> AllTime, AllTime +1 -> Today, and reverse.
  - `range_days_resolves_local_calendar_days`: ThirtyDays yields 30 keys including today and 29 days back, excluding 30 days back.
  - `stats_keys_cycle_ranges_and_close` in `src/app.rs`: ArrowRight moves Today -> SevenDays -> ThirtyDays -> AllTime -> Today; ArrowLeft reverses; Enter/Space advance through all four.
- [ ] **Step 2: Run `cargo test` and confirm failures.**
- [ ] **Step 3: Implement `StatsRange::ThirtyDays`** in `StatsRange::ALL`, `label`, `range_days` (`30`), and `adjacent` (`ALL.len() as i32`). No change to `#[default] Today`.
- [ ] **Step 4: Run `cargo test` and confirm all range tests pass.**

### Task 2: Highlights and Top tasks aggregation

**Files:**
- Modify: `src/stats.rs`

**Interfaces:**
- Produces:
  - `pub struct Highlights { pub previous_secs: Option<u64>, pub best_day: Option<DayBar>, pub active_days: usize, pub average_secs: u64, pub current_streak: usize, pub longest_streak: usize, pub pomodoros: usize }`
  - `pub fn highlights(state: &StateFile, range: StatsRange, now: i64) -> Highlights`
  - `pub struct TopTaskRow { pub label: String, pub secs: u64 }`
  - `pub fn top_tasks(state: &StateFile, range: StatsRange, now: i64, limit: usize) -> Vec<TopTaskRow>`

- [ ] **Step 1: Write failing tests in `src/stats.rs`**
  - `highlights_compares_previous_equal_window_per_range`: Today compares yesterday; SevenDays compares the 7 days before those 7; ThirtyDays compares the 30 days before those 30; AllTime has `previous_secs == None`. Use `local_ts` helper and keys from dates.
  - `highlights_best_day_ties_average_and_active_days`: empty state returns zeroes/None; best day picks max and on a tie picks the more recent date; average is `general_secs / active_days` floor division; active days count only non-zero in-range `day_log` days.
  - `highlights_streaks_cross_month_boundaries`: days Dec 30, Dec 31, Jan 1 give current 3 and longest 3; a gap resets; today active counts; today empty with yesterday active keeps current ending yesterday; today and yesterday empty yields current 0; invalid day keys ignored.
  - `highlights_counts_pomodoros_in_range`: only sessions in range with `counted_pomodoro` true; legacy-only state gives 0; other ranges differ.
  - `top_tasks_groups_orders_limits_and_labels`: sessions in range grouped by `task_id`; current title for existing (including done/archived) tasks, `Deleted task` for missing ids, `No task` for `None`; sorted secs desc then label asc; `limit` respected; zero-second sessions ignored; range filtering respected; legacy `day_log` does not create rows.
- [ ] **Step 2: Run `cargo test` and confirm failures (missing items).**
- [ ] **Step 3: Implement helpers in `src/stats.rs`**
  - Internal `in_range_keys(range, now) -> Option<BTreeSet<String>>` via `range_days`, and `previous_days(range, now) -> Option<BTreeSet<String>>` with ranges: Today = 1 day back; SevenDays = 7..=13 days back; ThirtyDays = 30..=59 days back; AllTime = `None`.
  - `highlights`: sum `day_log` entries in previous keys with saturating add; iterate all `day_log` entries parsing keys with `NaiveDate::parse_from_str` for streaks (valid keys with secs > 0 form a `BTreeSet<NaiveDate>`); current streak starts at today if active else yesterday if active and counts backwards; longest streak walks sorted dates; BEST DAY iterates in-range `day_log` with secs > 0 choosing higher secs then later parsed date; `active_days` counts in-range non-zero `day_log` entries with valid keys; `average_secs = general / active_days` when active_days > 0; `pomodoros` counts in-range `state.sessions` with `counted_pomodoro`.
  - `top_tasks`: filter sessions with in-range day and `secs > 0`; map label via `state.tasks.iter().find(|t| t.id == id)` title, `DELETED_TASK_LABEL`, or `NO_TASK_LABEL`; accumulate with saturating add in a `BTreeMap<String, u64>`; sort by secs desc then label asc; truncate to `limit`.
- [ ] **Step 4: Run `cargo test` and confirm new tests pass.**

### Task 3: Tween helper and dial tick glide

**Files:**
- Modify: `src/motion.rs`
- Modify: `src/ui/dial.rs` only if `tick_sample` call sites need no change (signature unchanged)

**Interfaces:**
- Produces:
  - `pub struct Tween { pub from: f32, pub to: f32, pub start: f64 }` (derives `Clone, Copy, Debug, PartialEq`)
  - `pub fn update_tween(prev: Option<Tween>, target: f32, now: f64, secs: f32, reduced: bool) -> Tween`
  - `pub fn tween_sample(tween: Tween, now: f64, secs: f32, reduced: bool) -> f32`
- Consumes: existing `progress`, `STANDARD`, `cubic_in_out`.

- [ ] **Step 1: Write failing tests in `src/motion.rs`**
  - `tween_snaps_first_target_and_interpolates_changes`: first update returns from == to == target and samples exact target; retarget 0 -> 10 at t=5 returns from=0, to=10, start=5; samples 0 at 5, 10 at 5+STANDARD, and at midpoint between 0 and 10 (cubic-out, so > 5, < 10).
  - `tween_retargets_from_current_value_without_jump`: start 0 -> 10 at t=5; at t=5+STANDARD/2 retarget to 0; new `from` equals previous sample at that time; sample at retarget time equals that same value.
  - `tween_reduced_and_repeated_targets_are_exact`: reduced first/retarget returns from == to == target; same target returns previous struct unchanged; settled sample returns exact `to`.
  - `tick_glide_eases_in_and_out`: consecutive tick transition sampled at `start + STANDARD/2` has progress `0.5` and interpolated ring/seconds at the midpoint of from/to (within 1e-5); endpoints and reduced behavior from existing tests still hold.
- [ ] **Step 2: Run `cargo test motion` and confirm failures.**
- [ ] **Step 3: Implement**
  - `Tween`/`update_tween`/`tween_sample` as specified: reduced returns settled `{from: target, to: target, start: now}`; `None` prev snaps settled; equal `prev.to == target` returns `prev`; otherwise `from = tween_sample(prev, now, secs, reduced)`. `tween_sample` returns `to` when `from == to`; otherwise `from + (to - from) * progress(start, now, secs, reduced)`.
  - In `tick_sample`, replace `motion::progress`-based easing with cubic-in-out over the same `STANDARD`: compute `t = ((now - start) / STANDARD as f64).clamp(0.0, 1.0) as f32`; under `reduced` or non-finite `start` use `p = 1.0`; else `p = cubic_in_out(t)`.
- [ ] **Step 4: Run `cargo test motion` and confirm all motion tests pass.**

### Task 4: Stats UI blocks and motion

**Files:**
- Modify: `src/ui/stats.rs`

**Interfaces:**
- Consumes: `StatsRange::ThirtyDays`, `highlights`, `top_tasks`, `TopTaskRow`, `Highlights`, `motion::Tween`, `update_tween`, `tween_sample`, `view_entry` progress.
- Produces (private helpers): `highlights_block`, `top_tasks_block`, `comparison_label`, `comparison_value`, `streak_value`, `range_reveal_at`, `top_task_fraction`; pure copy/format helpers unit-tested in `src/ui/stats.rs`.

- [ ] **Step 1: Write failing UI tests in `src/ui/stats.rs`**
  - `comparison_label_and_value_format_previous_period`: labels Today `vs yesterday`, SevenDays `vs previous 7 days`, ThirtyDays `vs previous 30 days`, AllTime none; `comparison_value(120, Some(100))` -> `("+20%", false)`, `(80, Some(100))` -> `("-20%", false)`, `(100, Some(100))` -> `("0%", false)`, `(60, Some(0))` -> `("No previous focus", true)`, `(0, Some(0))` -> `("None yet", true)`.
  - `streak_and_best_day_values_format_plurals_and_missing`: `streak_value(0, 0)` -> `("None yet", true)`, `(1, 1)` -> `("1 day · best 1 day", false)`, `(3, 9)` -> `("3 days · best 9 days", false)`; best day value uses `session_date_label` and `fmt_total`, missing shows muted `None yet`.
  - `range_reveal_skips_first_entry_and_animates_changes`: with `egui::Context::default()`, first call returns 1.0; changing range at t=FADE+1 returns 0.0; at t plus FADE/2 returns between 0 and 1; at t plus FADE returns 1.0; under reduced it returns 1.0 immediately. (Implement `range_reveal_at(ctx, range, now, reduced)` reading/writing temp `(StatsRange, f64)` and requesting repaint from the wrapper while `< 1.0`.)
  - `top_task_fraction_scales_against_first_row`: `top_task_fraction(&rows)` returns `row.secs / rows[0].secs` and 0 for empty.
- [ ] **Step 2: Run `cargo test` and confirm failures.**
- [ ] **Step 3: Implement `Highlights` block**
  - Thread view-entry progress into `content(ui, app, now, width, p, entry)`.
  - After goal block (20 px spacing) add `highlights_block(ui, &highlights, todays_date, width, p)` before `week_block`, wrapped in the range-reveal scope.
  - `highlights_block`: heading `Highlights` 16 SemiBold `ink`, 6 px gap, rows 36 px with bottom hairline at `bottom() - 0.5`. Left label 12.5 Medium `ink_muted`; right value right-aligned. Value fonts: comparison percent, Daily average, and Pomodoros in `mono(Weight::Medium, 12.5)` `ink`; Best day and Streak in `font(Weight::Medium, 13.5)` `ink`; muted states in `font(Weight::Medium, 12.5)` `ink_muted`. Register `WidgetInfo::labeled(Role::Label, true, format!("{label}, {value}"))` per row.
  - Row order: comparison (omit for AllTime), `Best day`, `Daily average`, `Streak`, `Pomodoros`. Today's date from `chrono::Local`/`local_date` equivalent helper already available (`today_key` or parsing `chrono::DateTime::<Utc>::from_timestamp(now, 0)` converted to Local; reuse `session_date_label(&day, today)`).
- [ ] **Step 4: Implement `Top tasks` block**
  - In `content`, after `tag_block`, if `summary.session_count > 0`: 20 px space, `rule`, 20 px space, then `top_tasks_block` wrapped in the range-reveal scope; before the Focus log section. `Top tasks` heading 16 SemiBold `ink`, 6 px gap, up to 5 rows from `stats::top_tasks(&app.state, app.stats_range, now, 5)`.
  - Each row: 48 px rect; title 15 Medium `ink` (truncate at 28 chars with `…`) at top-left; duration mono 12.5 `ink_muted` top-right; 3 px `line` track spanning `width` at `bottom - 18` (or bottom padding 10, bar 3 px) with `ink_muted` fill width `width * fraction` (fraction from `top_task_fractions` using per-label `Tween` over `STANDARD` stored in ctx temp `HashMap<String, Tween>`, pruned to current labels; request repaint while any tween is in flight); hairline bottom; `WidgetInfo` label `{label}, {duration}`, Role::Label.
- [ ] **Step 5: Implement Stats motion**
  - `stats_scroll` keeps passing `progress`; `content` receives `entry: f32`. `week_block`: bar height multiplied by `entry`. `tower_block`: allocate full plot geometry and baseline/day numbers as today, but scale each computed segment height (and stack from baseline) by `entry` so towers rise from the baseline; tooltip/AccessKit unchanged. `heatmap_block`: cell fill = `widgets::mix(p.line, heat_fill(level, p), entry)` for present cells (level 0 stays `p.line`); legend and hover caption unchanged.
  - Range reveal: `content` computes `let reveal = range_reveal(ui.ctx(), app.stats_range);` (first entry returns 1.0); wrap Highlights, Tags, Top tasks, and Focus log blocks in `ui.scope` applying `ui.multiply_opacity(reveal)` when `reveal < 1.0`. Rules, headings outside those scopes, the general total, and daily goal stay immediate.
  - Keep all existing Focus log keys, hit rects, inline edit behavior, and focus cycle unchanged.
- [ ] **Step 6: Run `cargo test` and confirm all tests pass; run `cargo fmt --all`.**

### Task 5: Docs and verification

**Files:**
- Modify: `DESIGN.md`, `README.md`, `CHANGELOG.md`, `docs/verification.md`

- [ ] **Step 1:** Update `DESIGN.md` Stats view (four ranges, the old "Focus ring around the track" wording if stale, Highlights block rows/fonts/states, Top tasks block rows/bars/order, motion item 6 to describe entry chart growth, range fade/morph, and dial tick ease-in-out).
- [ ] **Step 2:** Update `README.md` Stats bullets (30 days, Highlights, Top tasks) and Motion paragraph (Stats entry/range motion, tick ease).
- [ ] **Step 3:** Add concise 0.4.0 `CHANGELOG.md` entries for the Stats expansion and motion polish.
- [ ] **Step 4:** Append a verification round to `docs/verification.md` with commands, results, live Xvfb checks, and not-verified items.
- [ ] **Step 5: Final checks:** `cargo fmt --all -- --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo check --target x86_64-pc-windows-gnu`, `git diff --check`, grep for U+2014 in touched files. Live Xvfb screenshots at 360 x 520, 430 x 760, 600 x 900, 1000 x 760 in light, dark, Reduced: Stats entry, range switches, empty state, wrapped details of Highlights/Top tasks; check bars settle and no clipping. Leave `docs/screenshots/` untouched.
