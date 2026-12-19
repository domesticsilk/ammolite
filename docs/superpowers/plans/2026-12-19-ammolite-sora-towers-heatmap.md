# Ammolite Sora Timer Clock, Weekly Towers, and Past-Year Heatmap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the timer clock face with Sora SemiBold, add a seven-column per-task weekly tower chart and a GitHub-style past-year heatmap to Stats, verify them live, document them, and merge the branch locally into `feat/ui-refresh`.

**Architecture:** Keep the existing module split. `src/stats.rs` stays the pure aggregation layer: add `past_year_heatmap`, `weekly_towers`, `stack_heights`, and their data types next to `summarize` and `last_seven_days`. `src/ui/stats.rs` stays the painting layer: add two blocks between the compact `Last 7 days` chart and the Tags rule, using existing palette tokens only. `src/theme.rs` swaps only the embedded clock asset to Sora SemiBold; `TabularClock` and fixed-width digit cells remain untouched. No schema, timer, focus-routing, or dependency changes.

**Tech Stack:** Rust, egui / eframe 0.37 (glow), serde / serde_json, chrono, single binary; Linux runtime, Windows compile check only.

**Spec:** `docs/superpowers/specs/2026-12-19-ammolite-sora-towers-heatmap-design.md`

## Global Constraints

- Stack stays Rust, egui / eframe 0.37, glow, single binary; no new dependency; Linux primary and Windows compile check (`cargo check --target x86_64-pc-windows-gnu`) only, never claim a Windows build or exe.
- UI copy is English, sentence case, plain and specific; no em dash (U+2014) anywhere in UI copy, docs, README, DESIGN, plan, spec, or source comments. Use the existing middle dot `·` where the spec shows it.
- Palette stays the existing token set (`bg`, `surface`, `ink`, `ink_muted`, `line`, `accent`, `on_accent`, `rest`, `on_rest`, `danger`); no new palette token, gradient, glow, shadow, or chart animation.
- Text contrast at least 4.5:1 in both themes. Non-text UI indicators and boundaries (controls, focus rings, chart baselines, hatch lines) at least 3:1. Data fills (heatmap cells, tower segments) must be visually distinct in both themes and are not held to 3:1 against `bg`; they are backed by inline times, hover, legend, and AccessKit labels.
- Every pointer or touch control stays at least 44 px. New charts are hover-only surfaces and add no Tab stops: Stats Tab cycle stays `StatsBack` -> `StatsRange`, with `Esc` back to Main focusing `StatsNav`.
- Fonts are OFL with license files in `assets/fonts/`. Sora SemiBold applies only to the Main dial clock and Focus view big clock, on the existing fixed-width digit cells; Spline Sans Mono stays on all other numeric readouts; Instrument Sans stays on prose, labels, buttons, and chart captions.
- `STATE_VERSION` stays 1; no changes to `Task`, `FocusSession`, `StateFile`, timer logic, session recording, tags, or view/focus routing.
- Content widths to design for: 320 px, 390 px, and 560 px. Tower windows are the fixed last 7 local calendar days; the heatmap is the fixed trailing 53 Monday-first calendar weeks ending in the current week; both are independent of the Today / 7 days / All time range tabs. The existing compact `Last 7 days` chart stays.
- Tower segments show durations only, never task names or words inside the tower. Inline labels must fit inside the tower width minus 4 px and segment height at least 13 px.
- Load `antislop`, `antislop-code`, and `antislop-copywriting` before implementing; report the Antislop Delivery Gate PASS/FAIL per item in `docs/verification.md` and the final reply.
- On every commit in this repo use `git -c user.name="Ammolite Dev" -c user.email="dev@ammolite.local" commit ...`.

## Review Focus

1. Sessions exceeding or trailing `day_log` on a day: the tower must show all session seconds and add only the non-negative `day_log` remainder as `Older focus`, never dropping or double-counting time; pinned by `weekly_towers` tests in Task 2.
2. Narrow widths and long durations: tower labels must stay inside their own segment's fill and heatmap month labels must stay inside the grid; weekday labels hide below 360 px and cells stay square at 320, 390, and 560 px; pinned by `tower_label_fits` (Task 3) and `heat_layout` / `heat_cell_at` (Task 4) tests.
3. Empty and sparse data: zero-second sessions create no tower labels; an empty week shows baseline, day numbers, the note, and no legend; an empty year shows all level-0 cells, `0m · 0 active days`, and the legend; pinned by tower, `stack_heights`, heatmap, and `empty_week_note` tests in Tasks 2-4.
4. Duplicate, missing, and no-task labels plus more than six labels: same display labels merge, missing task ids merge under `Deleted task`, no-task under `No task`, fallback labels sort and consume color slots like task titles, `Older focus` sorts last, and colors repeat after six; pinned by Task 2 and Task 3 tests.
5. Hover and accessibility boundaries: zero-day tower columns expose `YYYY-MM-DD · 0m`, heatmap hover over gaps or future cells resolves to nothing, and charts add no Tab stops; pinned by `tower_day_tooltip`, `tower_day_a11y_label`, `heat_cell_at`, and `heatmap_a11y_label` tests in Tasks 3-4, with the Tab cycle rechecked live in Task 5.

---

### Task 1: Sora SemiBold timer clock font

**Files:**
- Create: `assets/fonts/Sora-SemiBold.ttf`, `assets/fonts/OFL-Sora.txt`
- Delete: `assets/fonts/Inter-SemiBold.ttf`, `assets/fonts/OFL-Inter.txt`
- Modify: `src/theme.rs`, `docs/superpowers/specs/2026-12-18-ammolite-tags-stats-focus-design.md`

**Interfaces:**
- Consumes: existing `theme::clock`, `TabularClock`, `fit_clock_size`; no signature changes.
- Produces: embedded `CLOCK` bytes from `assets/fonts/Sora-SemiBold.ttf`; registered font data key `"clock-semibold"` and family `"clock"` unchanged.

- [ ] **Step 1: Add the Sora asset and license, remove Inter**

```bash
cp /tmp/opencode/fontcheck/Sora.ttf assets/fonts/Sora-SemiBold.ttf
curl -fsSL https://raw.githubusercontent.com/google/fonts/main/ofl/sora/OFL.txt -o assets/fonts/OFL-Sora.txt
git rm assets/fonts/Inter-SemiBold.ttf assets/fonts/OFL-Inter.txt
fc-scan --format '%{family} | %{style}\n' assets/fonts/Sora-SemiBold.ttf
```

Expected font identity: `Sora,Sora SemiBold | SemiBold,Regular`; license starts with `Copyright 2019 The Sora Project Authors` and contains `SIL Open Font License, Version 1.1`.

- [ ] **Step 2: Point `CLOCK` at Sora and update the 2026-12-18 spec amendment**

In `src/theme.rs`, change only `const CLOCK: &[u8] = include_bytes!("../assets/fonts/Sora-SemiBold.ttf");`. Do not change `clock`, `install_fonts`, `TabularClock`, or any other font. In `docs/superpowers/specs/2026-12-18-ammolite-tags-stats-focus-design.md`, replace the clock-face amendment paragraph so it records Sora SemiBold (static 600, SIL OFL 1.1, `assets/fonts/OFL-Sora.txt`) as the owner-selected clock face after review replaced Inter; Sora's digits are proportional and use the existing fixed-width digit cells; Inter and `OFL-Inter.txt` are removed; the scope (only the Main dial and Focus big clock) and all other typography rules are unchanged.

- [ ] **Step 3: Run the focused and full test suites**

Run: `cargo test theme::tests ui::widgets::tests::tabular_clock_cells_keep_clock_width_stable`
Expected: PASS, including the clock cell width stability assertions.

Run: `cargo test`
Expected: all existing tests pass with Sora embedded.

- [ ] **Step 4: Commit**

```bash
git add assets/fonts src/theme.rs docs/superpowers/specs/2026-12-18-ammolite-tags-stats-focus-design.md
git commit -m "feat: set timer clocks in Sora SemiBold"
```

---

### Task 2: Pure weekly tower and past-year heatmap aggregation

**Files:**
- Modify: `src/stats.rs`
- Test: unit tests inside `src/stats.rs`

**Interfaces:**
- Produces in `src/stats.rs`:

```rust
pub const HEATMAP_WEEKS: usize = 53;
pub const OLDER_FOCUS_LABEL: &str = "Older focus";
pub const NO_TASK_LABEL: &str = "No task";
pub const DELETED_TASK_LABEL: &str = "Deleted task";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeatCell { pub day: String, pub secs: u64, pub level: u8 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heatmap {
    pub weeks: Vec<Vec<HeatCell>>, // 53 columns, Monday-first rows; final column ends at today
    pub month_labels: Vec<(usize, &'static str)>,
    pub total_secs: u64,
    pub active_days: usize,
}
pub fn heat_level(secs: u64, max_secs: u64) -> u8;
pub fn past_year_heatmap(state: &StateFile, now: i64) -> Heatmap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerSegment { pub label: String, pub secs: u64, pub older: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerDay { pub day: String, pub total_secs: u64, pub segments: Vec<TowerSegment> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerTotal { pub label: String, pub secs: u64, pub older: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeeklyTowers { pub days: Vec<TowerDay>, pub totals: Vec<TowerTotal> }
pub fn weekly_towers(state: &StateFile, now: i64) -> WeeklyTowers;
pub fn stack_heights(secs: &[u64], total_px: f32) -> Vec<f32>;
```

- Rules for `heat_level` and `past_year_heatmap`:
  - `heat_level`: 0 seconds or `max_secs == 0` -> 0; ratio `secs / max_secs` <= 0.25 -> 1, <= 0.50 -> 2, <= 0.75 -> 3, else 4. Use f64 ratio.
  - Local date of `now` via existing `local_date`; weekday via `chrono::Datelike`. Current Monday = today minus `weekday.num_days_from_monday()` days. First Monday = current Monday minus 52 weeks (`Duration::weeks(52)`). Columns `0..53` run Monday through Sunday; append only cells with date <= today, so the final column is truncated at today. Day key format `YYYY-MM-DD`.
  - Seconds per cell come from `state.day_log` only (no sessions, tags, or cutoff of old days). `total_secs` and `active_days` aggregate only cells present in the window. `max_secs` is the largest cell secs in the window; then set each cell's `level` with `heat_level`.
  - Month abbreviations: `Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec`. Column 0 label is the month abbreviation of its Monday's month. For every later column containing a present day with day-of-month 1, use that day's month abbreviation, skipping if it equals the last emitted label. Labels are ordered by column index. A 53-week window can omit the month that appears only as a day 1 inside column 0; keep this exact rule.
- Rules for `weekly_towers`:
  - Same seven-day window as `last_seven_days` (oldest to today, always 7 entries), using local calendar dates.
  - For each day, ignore sessions with `secs == 0`. Map each session to a display label: `None` -> `No task`; `Some(id)` matching a task in `state.tasks` -> that task's current `title`; `Some(id)` with no matching task -> `Deleted task`. Sum session seconds by label per day and overall per label (saturating). Same display labels merge, including duplicate titles and fallback labels.
  - Sort stack labels by weekly total seconds descending, then label text ascending (case-sensitive string ordering). Fallback labels are first-class in this order and consume color slots. For each day, segments are the sorted labels with a positive day sum, bottom-up, followed by `Older focus` last when that day's remainder is positive: `remainder = day_log.get(day).unwrap_or(0).saturating_sub(day_session_sum)`. `total_secs` is the sum of that day's segments (so sessions exceeding `day_log` are shown honestly and remainder is zero).
  - `totals` is the sorted non-older labels with their weekly sums, then `TowerTotal { label: "Older focus", secs: sum_of_daily_remainders, older: true }` last when that sum is positive.
  - An empty state or week with no focus gives 7 days with empty segments, `total_secs: 0`, and empty `totals`.
- Rules for `stack_heights`:
  - Inputs are segment seconds in bottom-up order and a target height in px. Round `total_px.max(0.0)` to whole pixels; if empty, non-positive, or all secs zero, return zeros.
  - Apportion by cumulative fractions of total seconds with rounded cumulative edges so heights sum exactly to the rounded target (for example `[10, 20, 30]` at 100 px -> `[17, 33, 50]`). Zero-second segments get 0.
  - When target px >= number of positive segments, every positive segment gets at least 1 px: move pixels from the currently tallest segment(s) (ties keep lower index first) until each deficit is filled, preserving the exact total. When target px < number of positive segments, give 1 px to the largest `total_px` segments by seconds (ties lower index first) and 0 to the rest.

- [ ] **Step 1: Write failing Stats aggregation tests**

Add to the `src/stats.rs` test module (extend imports to include `Task`; add `tower_session(day, secs, task_id)` setting `tags: vec![]`, `mode: Mode::Pomodoro`, and `task(id, title)` with `done: false, created_at: 0, logged_secs: 0, pomodoros: 0, tags: vec![]`):

```rust
// heat_level
assert_eq!((heat_level(0, 100), heat_level(25, 100), heat_level(26, 100)), (0, 1, 2));
assert_eq!((heat_level(50, 100), heat_level(51, 100), heat_level(75, 100)), (2, 3, 3));
assert_eq!((heat_level(76, 100), heat_level(100, 100), heat_level(5, 0)), (4, 4, 0));

// past_year_heatmap at local_ts(2026, 1, 3)
// seed day_log: 2026-01-03=400, 2025-12-31=120, 2025-12-30=50, 2025-01-01=200,
// 2025-06-01=300, out-of-window 2024-12-29=999, future 2026-01-04=999
assert_eq!(heat.weeks.len(), 53);
assert_eq!(heat.weeks[0].len(), 7);
assert_eq!(heat.weeks[0][0].day, "2024-12-30");
assert_eq!(heat.weeks[52].iter().map(|c| c.day.as_str()).collect::<Vec<_>>(), vec!["2025-12-29", "2025-12-30", "2025-12-31", "2026-01-01", "2026-01-02", "2026-01-03"]);
assert_eq!(heat.weeks.iter().map(Vec::len).sum::<usize>(), 370);
assert_eq!(heat.total_secs, 1070);
assert_eq!(heat.active_days, 5);
assert_eq!(heat.month_labels, vec![(0, "Dec"), (4, "Feb"), (8, "Mar"), (13, "Apr"), (17, "May"), (21, "Jun"), (26, "Jul"), (30, "Aug"), (35, "Sep"), (39, "Oct"), (43, "Nov"), (48, "Dec"), (52, "Jan")]);
// cells: 2026-01-03 level 4, 2025-06-01 level 3, 2025-01-01 level 2, 2025-12-31 level 2, 2025-12-30 level 1, missing day level 0
// empty state: 53 weeks, 370 cells at local_ts(2026, 1, 3), all level 0, total_secs 0, active_days 0

// weekly_towers at local_ts(2026, 1, 3)
// tasks: (1, "Write spec"), (2, "Review PR")
// sessions: Jan 3: task 1 x60, task 1 x30, task 2 x30, None x20, Some(99) x10, task 1 x0;
// Jan 2: task 1 x120, None x15; Jan 1: task 2 x300
// day_log: Jan 3=100, Jan 2=200, Jan 1=300, Dec 31=120
// days keys are 2025-12-28..=2026-01-03; day totals [0, 0, 0, 120, 300, 200, 150]
// totals = [Review PR 330, Write spec 210, No task 35, Deleted task 10, Older focus 185 older=true]
// Dec 31 segments = [Older focus 120 older=true]; Jan 2 segments = [Write spec 120, No task 15, Older focus 65 older=true];
// Jan 3 segments = [Review PR 30, Write spec 90, No task 20, Deleted task 10] (excess over day_log kept, no older)
// tie test: two labels with equal weekly seconds sort by label ascending (for example "Zeta" before "alpha")
// empty state: 7 days, all total_secs 0, segments empty, totals empty

// stack_heights
assert_eq!(stack_heights(&[], 100.0), Vec::<f32>::new());
assert_eq!(stack_heights(&[10, 20, 30], 100.0), vec![17.0, 33.0, 50.0]);
assert_eq!(stack_heights(&[1000, 1, 1], 100.0), vec![98.0, 1.0, 1.0]);
assert_eq!(stack_heights(&[1, 10, 5], 2.0), vec![0.0, 1.0, 1.0]);
assert_eq!(stack_heights(&[10, 0], 10.0), vec![10.0, 0.0]);
assert_eq!(stack_heights(&[5, 5], 0.0), vec![0.0, 0.0]);
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test stats::`
Expected: compile failure because the new constants, types, and functions do not exist.

- [ ] **Step 3: Implement aggregation in `src/stats.rs`**

Add the types, constants, and functions with the rules above. Add `Datelike` to the chrono import. Keep existing `summarize`, `last_seven_days`, and their tests unchanged. Use saturating arithmetic for totals. Keep `stack_heights` pure and f64-based for cumulative fractions so large u64 seconds do not overflow.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test stats:: && cargo test`
Expected: all Stats tests and the full suite pass.

- [ ] **Step 5: Commit**

```bash
git add src/stats.rs
git commit -m "feat: aggregate weekly towers and past-year heatmap"
```

---

### Task 3: Weekly towers block in Stats UI

**Files:**
- Modify: `src/ui/stats.rs`
- Test: unit tests inside `src/ui/stats.rs`

**Interfaces:**
- Consumes: `stats::{weekly_towers, stack_heights, WeeklyTowers, TowerDay, TowerSegment}` from Task 2; `timer::fmt_total`; `theme::{font, mono, palette, contrast, Weight}`; existing `ui::{column_layout, view_entry, widgets}`.
- Produces in `src/ui/stats.rs` (private or `pub(crate)` helpers, exact names):
  - Constants: `TOWER_CHART_HEIGHT: f32 = 132.0`, `TOWER_BLOCK_HEIGHT: f32 = 156.0`, `TOWER_LABEL_MIN_HEIGHT: f32 = 13.0`, `TOWER_COLOR_COUNT: usize = 6`, `TOWER_LEGEND_CHARS: usize = 24`.
  - `fn tower_width_for(slot_width: f32) -> f32` = `(slot_width * 0.62).clamp(28.0, 46.0)`.
  - `fn tower_color(index: usize, p: &Palette) -> (Color32, Color32)` returning `(fill, text)` for `index % 6`: 0 `(accent, on_accent)`, 1 `(rest, on_rest)`, 2 `(ink, bg)`, 3 `(ink_muted, bg)`, 4 `(accent.lerp_to_gamma(rest, 0.5), bg)`, 5 `(rest.lerp_to_gamma(ink, 0.5), bg)`.
  - `fn tower_label_fits(label_width: f32, tower_width: f32, segment_height: f32) -> bool` = `segment_height >= TOWER_LABEL_MIN_HEIGHT && label_width <= tower_width - 4.0`.
  - `fn truncate_legend_label(label: &str) -> String`: if more than 24 chars, first 24 chars plus `…`; otherwise unchanged.
  - `fn tower_plot_height(day_total: u64, max_total: u64) -> f32`: 0 for zero total or max zero; otherwise `(TOWER_CHART_HEIGHT * day_total as f32 / max_total as f32).max(3.0).round()`.
  - `fn tower_day_tooltip(day: &TowerDay) -> String`: first line `"{day} · {fmt_total(total_secs)}"`, then one line per segment `"{label} {fmt_total(secs)}"` (task labels or `Older focus`), joined by `\n`. Zero day is just the first line with `0m`.
  - `fn tower_day_a11y_label(day: &TowerDay) -> String`: the same first line and segment entries joined by ` · `.
  - `fn empty_week_note(towers: &WeeklyTowers) -> Option<&'static str>`: `Some("No focus time in the last 7 days.")` when all 7 `total_secs` are zero, else `None`.
  - `fn tower_block(ui: &mut Ui, towers: &WeeklyTowers, now: i64, width: f32, p: &Palette)`.
- Painting and interaction rules:
  - In `content`, load `let towers = stats::weekly_towers(&app.state, now);` after the compact week chart, add 20 px space, call `tower_block(ui, &towers, now, width, p)`, and keep a 20 px space before the next block (Task 4 inserts the heatmap before the Tags rule).
  - Caption `Weekly towers` in Instrument Sans Medium 12.5 `ink_muted`, 8 px below it a plot region of height `TOWER_BLOCK_HEIGHT` (132 px plot above the baseline, day numbers below). 7 equal slots of width `width / 7`. Baseline is a 1 px `line` rule across the full width at `top + TOWER_CHART_HEIGHT`.
  - Each non-zero day tower is centered in its slot with width `tower_width_for(slot)`, height `tower_plot_height(day.total_secs, max_total)`, bottom on the baseline. Segment heights come from `stats::stack_heights(&secs, plot_height)`; stack bottom-up contiguously with square corners. Non-older segments use `tower_color(label_color_index % 6)` where the index is the label's position among non-older `towers.totals`; `Older focus` uses `line` fill with clipped diagonal 1 px `ink_muted` hatch lines (spacing 5 px) and `ink` text.
  - Inline label: duration only (`timer::fmt_total(seg.secs)`), Spline Sans Mono Medium 10.5 in the paired text color, centered in the segment. Measure galley width; draw only when `tower_label_fits(label_width, tower_width, seg_height)` is true, so text never leaves its own fill.
  - Day numbers: two-digit day-of-month from `day[8..]`, mono Medium 12 at baseline + 7 px under each slot center, `ink` for today (`today_key(now)`) and `ink_muted` otherwise.
  - Each of the 7 column rects spans the full plot block height and gets `Sense::hover()`; not a Tab stop. Hover text is `tower_day_tooltip(day)`; AccessKit is `WidgetInfo::labeled(Role::Label, true, tower_day_a11y_label(day))`. Zero days show no tower but still expose `YYYY-MM-DD · 0m`.
  - If `empty_week_note(&towers)` is Some, show it 8 px below the plot block as one wrapped Instrument Sans Medium 12.5 `ink_muted` line and skip the legend. Otherwise add an 8 px gap and a wrapped legend: iterate `towers.totals` in order; each item has a 10 x 10 px rounded-2 swatch (tower fill, or `line` with the same hatch for `Older focus`), 6 px gap, title truncated by `truncate_legend_label` in Instrument Sans Medium 12.5 `ink`, 4 px gap, weekly total in mono Medium 11.5 `ink_muted`; horizontal gap 8 px, vertical gap 6 px. Each legend item is hover-only, exposes full (untruncated) title plus duration in hover text and AccessKit, and adds no Tab stop.

- [ ] **Step 1: Write failing tower UI helper tests**

Add tests in `src/ui/stats.rs` covering:
- `tower_color_cycle_pairs_meet_aa_and_fills_stay_distinct`: for both themes, each of the 6 `(fill, text)` pairs has `theme::contrast(text, fill) >= 4.5`; all 6 fills are pairwise distinct; `tower_color(6, &p) == tower_color(0, &p)`.
- `tower_width_clamps_to_slot_fraction`: approx equal checks: `tower_width_for(320.0 / 7.0)` about 28.34, `tower_width_for(390.0 / 7.0)` about 34.54, `tower_width_for(80.0) == 46.0`, `tower_width_for(10.0) == 28.0` (tolerance 1e-3).
- `tower_label_fits_requires_height_and_own_tower_width`: fits at height 13.0 and width `tower_width - 4.0`; rejects height 12.9; rejects width `tower_width - 3.9`; proves the gate uses tower width, not slot width.
- `truncate_legend_label_keeps_24_chars_then_ellipsis`: 24-char input unchanged; 25-char input is first 24 + `…`; multi-byte chars count by chars.
- `tower_tooltip_and_a11y_join_day_and_segments`: construct `TowerDay` for `2026-01-03` total 3900 secs with segments `Review PR 1800`, `Write spec 900`, `Older focus 1200`; assert tooltip `"2026-01-03 · 1h 05m\nReview PR 30m\nWrite spec 15m\nOlder focus 20m"` and a11y the same entries joined with ` · `; zero day produces `"2026-01-02 · 0m"` for both.
- `empty_week_note_only_when_all_days_zero`: all-zero `WeeklyTowers` (7 days) returns `Some("No focus time in the last 7 days.")`; one non-zero day returns `None`.
- `tower_plot_height_scales_rounds_and_floors_at_3`: `(0, 100) == 0.0`, `(100, 100) == 132.0`, `(50, 100) == 66.0`, `(1, 1000) == 3.0`, `(1, 7) == 19.0`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test ui::stats::tests`
Expected: compile failure because the tower helpers and block do not exist.

- [ ] **Step 3: Implement the Weekly towers block**

Add the helpers and `tower_block` in `src/ui/stats.rs`, call it from `content` as specified, and keep all existing components and range behavior unchanged. Use `Color32::lerp_to_gamma` for the two blended fills. Use `ui.painter().with_clip_rect(segment_rect)` for hatching. Use existing painting patterns from `week_block` and `tag_block` for labels, interaction, AccessKit, and hairline rules.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test ui::stats::tests && cargo test`
Expected: all Stats UI tests and the full suite pass.

- [ ] **Step 5: Commit**

```bash
git add src/ui/stats.rs
git commit -m "feat: add weekly task towers to stats view"
```

---

### Task 4: Past-year heatmap block in Stats UI

**Files:**
- Modify: `src/ui/stats.rs`
- Test: unit tests inside `src/ui/stats.rs`

**Interfaces:**
- Consumes: `stats::{past_year_heatmap, Heatmap, HEATMAP_WEEKS}` from Task 2; existing theme/widget helpers; `timer::fmt_total`.
- Produces in `src/ui/stats.rs`:
  - Constants: `HEAT_GAP_WIDE: f32 = 2.0`, `HEAT_GAP_NARROW: f32 = 1.0`, `HEAT_WEEKDAY_WIDTH: f32 = 30.0` (24 px label column + 6 px gap), `HEAT_CAPTION_HEIGHT: f32 = 16.0`, `HEAT_MONTH_HEIGHT: f32 = 12.0`.
  - `struct HeatLayout { show_weekdays: bool, grid_left: f32, grid_width: f32, gap: f32, cell: f32 }` (derive `Clone, Copy, Debug`).
  - `fn heat_layout(width: f32) -> HeatLayout`: `show_weekdays = width >= 360.0`; `grid_left = if show_weekdays { 30.0 } else { 0.0 }`; `grid_width = width - grid_left`; `gap = if width >= 480.0 { 2.0 } else { 1.0 }`; `cell = (grid_width - gap * 52.0) / 53.0`.
  - `fn heat_fill(level: u8, p: &Palette) -> Color32`: 0 -> `p.line`; 1..=4 -> `p.bg.lerp_to_gamma(p.accent, t)` with `t = 0.28, 0.50, 0.74, 1.0` (level 4 is `p.accent`; clamp >4 to level 4).
  - `fn active_days_label(active_days: usize, total_secs: u64) -> String`: `format!("{} · {}", fmt_total(total_secs), if active_days == 1 { "1 active day".to_owned() } else { format!("{active_days} active days") })`.
  - `fn heatmap_a11y_label(active_days: usize, total_secs: u64) -> String`: `"Past year focus heatmap, {day phrase}, {fmt_total(total)} total"` where the day phrase uses the same `1 active day` / `{n} active days` pluralization.
  - `fn heat_cell_at(pos: Pos2, grid_left: f32, grid_top: f32, layout: &HeatLayout, heatmap: &Heatmap) -> Option<(String, u64)>`: returns the present cell under `pos` or `None` for gaps, out-of-range columns/rows, and future/absent cells. Column = `floor((pos.x - grid_left) / (cell + gap))`, reject if negative, `>= 53`, or `pos.x > col_x + cell`; row = `floor((pos.y - grid_top) / (cell + gap))`, reject if negative, `>= 7`, or `pos.y > row_y + cell`; lookup `heatmap.weeks[col].get(row)` and return `(day, secs)`.
  - `fn heatmap_block(ui: &mut Ui, heatmap: &Heatmap, width: f32, p: &Palette)`.
- Painting and interaction rules:
  - In `content`, load `let heatmap = stats::past_year_heatmap(&app.state, now);`; after `tower_block` add 20 px space, call `heatmap_block(ui, &heatmap, width, p)`, then add 20 px space before the existing hairline rule and Tags block.
  - Title row across `width`: left `Past year` in Instrument Sans Medium 12.5 `ink_muted`; right `active_days_label(heatmap.active_days, heatmap.total_secs)` in Instrument Sans Medium 12.5 `ink_muted`.
  - Reserve `HEAT_MONTH_HEIGHT` above the grid, then 4 px, then the 7-row grid. Using `heat_layout(width)`: month labels in Instrument Sans Medium 10 `ink_muted` at each `(col, abbrev)`, left-aligned at column x and clamped so label right edge stays within grid right edge; weekday labels `Mon`, `Wed`, `Fri` on rows 0, 2, 4 in Instrument Sans Medium 9.5 `ink_muted`, right-aligned at x = grid left - 6 px and vertically centered on those rows, only when `show_weekdays`.
  - Cells: draw every present cell in `heatmap.weeks` as a square rounded-2 rect at `(grid_left_abs + col * (cell + gap), grid_top + row * (cell + gap))` filled with `heat_fill(cell.level, p)`. The grid includes its gaps and any absent final-week positions for the hover hit rect.
  - One hover-only interaction rect over the whole 53 x 7 grid area (width `grid_width`, height `7 * cell + 6 * gap`), not a Tab stop. Set `WidgetInfo::labeled(Role::Label, true, heatmap_a11y_label(...))`. Resolve hover with `response.hover_pos()` through `heat_cell_at`; only present cells resolve, nothing for gaps/future/outside.
  - 8 px below the grid, a 16 px caption row: left `Less` in Instrument Sans Medium 11 `ink_muted`, five 8 x 8 px rounded-2 swatches for levels 0..=4 using `heat_fill`, 2 px gaps, then `More` in the same text style; right shows `"{day} · {fmt_total(secs)}"` in mono Medium 11 `ink` when a cell is hovered, otherwise nothing.
  - Empty year: all level-0 cells, summary `0m · 0 active days`, legend still drawn, no extra note.

- [ ] **Step 1: Write failing heatmap UI helper tests**

Add tests in `src/ui/stats.rs` covering:
- `heat_layout_fits_53_weeks_at_320_390_560`: for width 320.0: `show_weekdays == false`, `grid_left == 0.0`, `gap == 1.0`, cell about 5.0566; width 390.0: `show_weekdays == true`, `grid_left == 30.0`, `grid_width == 360.0`, `gap == 1.0`, cell about 5.8113; width 560.0: `show_weekdays == true`, `gap == 2.0`, `grid_width == 530.0`, cell about 8.0377; verify 359.9 hides labels and 360.0 shows them; verify `53 * cell + 52 * gap` equals `grid_width` at each width within 0.01.
- `heat_fill_levels_are_distinct_in_both_themes`: for both themes, the 5 fills for levels 0..=4 are pairwise distinct; level 0 equals `p.line`; level 4 equals `p.accent`; `heat_fill(9, &p) == p.accent`.
- `active_days_label_pluralizes_days_and_formats_total`: `active_days_label(0, 0) == "0m · 0 active days"`; `(1, 60) == "1m · 1 active day"`; `(12, 5760) == "1h 36m · 12 active days"`.
- `heatmap_a11y_label_pluralizes_days`: `(1, 60) == "Past year focus heatmap, 1 active day, 1m total"`; `(12, 5760) == "Past year focus heatmap, 12 active days, 1h 36m total"`; `(0, 0) == "Past year focus heatmap, 0 active days, 0m total"`.
- `heat_cell_at_resolves_present_cells_only`: build a heatmap with `stats::past_year_heatmap(&StateFile::default(), ts)` where `ts` is local noon on 2026-01-03 (add a small test-local timestamp helper if needed); with `heat_layout(560.0)`, grid_left 30, grid_top 0: center of column 0 row 0 returns `Some(("2024-12-30", 0))`; center of column 52 row 6 (future Sunday) returns `None`; a point in the gap between columns 0 and 1 returns `None`; negative/outside positions return `None`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test ui::stats::tests`
Expected: compile failure because the heatmap helpers and block do not exist.

- [ ] **Step 3: Implement the Past year heatmap block**

Add the layout, fill, label, hover-resolution helpers and `heatmap_block` in `src/ui/stats.rs`; wire it into `content` between the towers block and the Tags rule. Use manual painting inside allocated rects to keep geometry exact and hover hit-testing predictable. Ensure the module stays free of em dashes.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test ui::stats::tests && cargo test`
Expected: all Stats UI tests and the full suite pass.

- [ ] **Step 5: Commit**

```bash
git add src/ui/stats.rs
git commit -m "feat: add past-year heatmap to stats view"
```

---

### Task 5: Live verification, screenshots, docs, and Antislop gate

**Files:**
- Modify: `DESIGN.md`, `README.md`, `docs/verification.md`
- Create/refresh: `docs/screenshots/*.png`
- Create/update: `.superpowers/sdd/2026-12-19-ammolite-sora-towers-heatmap/progress.md` (ledger, gitignored)

**Interfaces:**
- Consumes: all prior tasks; existing `/tmp/opencode/verify10/` live harness approach (XTest pointer/keyboard, isolated `AMMOLITE_DATA_DIR`, release binary, ffmpeg x11grab screenshots) and prior Xvfb `:99` setup.
- Produces: verification evidence, refreshed/new screenshots, updated docs, and the recorded gate report.

- [ ] **Step 1: Run static checks**

Run:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo check --target x86_64-pc-windows-gnu
git grep -n $'\xe2\x80\x94' -- README.md DESIGN.md docs src
```

Expected: fmt clean; all tests pass (record exact count); clippy no warnings; release binary builds; Windows target compiles (compile check only, never claim a Windows exe); em dash grep exits 1 with no output.

- [ ] **Step 2: Live checks under Xvfb**

Run the release binary under Xvfb `:99` (1400x900x24, no window manager) with an isolated seeded `AMMOLITE_DATA_DIR` per scenario, drive with XTest, and capture screenshots. Use `/tmp/opencode/verify10/` scripts as the base and add scenarios for:
- Sora clock: Main dial and Focus big clock render Sora SemiBold; `25:00` / `04:47` keep stable digit cell widths as seconds tick; existing timer state and views unchanged.
- Weekly towers: seed the last 7 days with multiple tasks, no-task sessions, a deleted task id, a task with duplicate label, legacy `day_log` remainder, a zero-second session, and (separately) more than 6 labels; verify stacks in weekly order, `Older focus` hatched on top only when remainder > 0, inline durations only and inside towers, legend order/swatches/weekly totals, hover tooltip per column, zero-day tooltip `YYYY-MM-DD · 0m`, empty-week note with baseline/day numbers and no legend.
- Past year heatmap: seed `day_log` across the 53-week window including legacy-only days, a day at each level, an out-of-window day, and today; verify 53 Monday-first columns, today present, future cells absent, five distinct level fills, month labels with no duplicates, weekday labels shown at 430/1000 window widths and hidden at 360, hover caption only over present cells (`YYYY-MM-DD · duration`), hover in gaps/future shows nothing, empty-year `0m · 0 active days` state.
- Layout/theme/regression: 360 x 520, 430 x 760, 600 and 1000 widths; light and dark; Stats range tabs still change only the total/session/tag sections while towers/heatmap stay fixed; compact `Last 7 days` chart still present; Tab cycle `StatsBack` <-> `StatsRange` unchanged and `Esc` returns to Main focusing `StatsNav`; top strip and Focus view behaviors from the prior round still pass.
- Record declined-to-judge limits: live Xvfb/XTest runs, real screen reader, Windows runtime, screenshot pixel fidelity.

- [ ] **Step 3: Refresh and add screenshots**

Refresh existing screenshots that show the timer clock, Focus view clock, and Stats blocks; add new numbered captures for towers (light, dark, narrow 360, wide 1000, legacy hatch, hover tooltip, empty week) and heatmap (light, dark, 390, 320/360 narrow, hover caption, empty year, legacy days). Store under `docs/screenshots/` with sequential numbering and update the screenshot table in `docs/verification.md`.

- [ ] **Step 4: Update docs**

Update `DESIGN.md`: replace Inter with Sora (font list, license path, clock table rows, behavior lines), remove Inter references, document the two new Stats blocks (layout order, tower geometry/data/labels/legend/hover, heatmap window/levels/geometry/hover), add the new copy list entries (`Weekly towers`, `Older focus`, `Deleted task`, `No task`, `No focus time in the last 7 days.`, `Past year`, `Less`, `More`, `{total} · {n} active day(s)`), and keep no em dashes. Update `README.md`: font/license section with Sora, Stats feature description and known limits, screenshot list. Update `docs/verification.md`: setup, automated evidence with exact test counts, live click-through tables with geometry/screenshots, contrast confirmation (tower text pairings >= 4.5:1, data fills distinct, indicators >= 3:1), known limits, and the Antislop Delivery Gate PASS/FAIL per item for this round. Update the SDD ledger with task commits, test counts, live checks, and any deferred findings.

- [ ] **Step 5: Run the Antislop Delivery Gate and final checks**

Load `antislop`, `antislop-code`, and `antislop-copywriting`; check every delivery gate item against the actual diff and docs; fix failures and rerun `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release`, `cargo check --target x86_64-pc-windows-gnu`, and the em dash grep. Record each PASS/FAIL item in `docs/verification.md` and prepare the final Persian reply with gate results, deferred minors/limits, and the Ponytail closing note (what was skipped/not checked plus risk).

- [ ] **Step 6: Commit docs and verification**

```bash
git add DESIGN.md README.md docs/verification.md docs/screenshots
git commit -m "docs: verify Sora clock, weekly towers, and past-year heatmap"
```

---

### Task 6: Fresh review and local merge into `feat/ui-refresh`

**Files:**
- No source changes unless review finds issues; re-run docs/gate after any fix.

- [ ] **Step 1: Fresh-context review**

Dispatch a fresh general-purpose subagent to review the post-review commits `8e1f023..HEAD` against `docs/superpowers/specs/2026-12-19-ammolite-sora-towers-heatmap-design.md`, plus integration with the already-reviewed prior branch (`118adf9..8d010b9`). Ask for Critical / Important / Minor findings and a Ready-to-merge verdict. Fix Critical and Important findings, rerun the static gate and any affected live checks, update `docs/verification.md` and the ledger, and commit fixes.

- [ ] **Step 2: Merge locally into `feat/ui-refresh`**

Verify the main repo `/home/cecropia/projects/ammolite` is clean and on `feat/ui-refresh`, then merge `feat/tags-stats-focus` with the repo identity, for example `git merge --no-ff feat/tags-stats-focus -m "Merge branch 'feat/tags-stats-focus' into feat/ui-refresh"` (use the repo commit identity). Run `cargo test`, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings` on the merged `feat/ui-refresh` tree. Remove the temporary worktree and branch only if the merged checks pass and the user's branch state is preserved; do not push to any remote.

- [ ] **Step 3: Final report**

Report the merge commit, test/clippy results, screenshot/doc paths, the Antislop Delivery Gate PASS/FAIL report, deferred minor findings/known limits, and the Ponytail closing note in Persian.

---

## Self-review notes

- Spec coverage: Sora font swap and license (Task 1); pure heatmap window/levels/months/totals and towers aggregation/ordering/`Older focus`/`stack_heights` (Task 2); weekly towers geometry, colors, hatching, time-only inline labels with tower-width fit, legend, hover, AccessKit, empty week and insertion in Stats (Task 3); heatmap title summary, 53-week grid, month/weekday labels, five fills, geometry, hover caption, AccessKit, empty year and insertion order (Task 4); static/live verification, screenshots, DESIGN/README/verification docs, Antislop gate, ledger (Task 5); fresh review and local merge (Task 6).
- Builder-owned points left open: exact helper privacy (`fn` vs `pub(crate)` where not needed by other modules), internal loop structure, legend swatch/text inner alignment, caption spacing constants within the stated ranges, screenshot numbering after inspecting the existing set, and live harness file names under `/tmp/opencode`.
- Type consistency: `HeatCell`, `Heatmap`, `heat_level`, `past_year_heatmap`, `HEATMAP_WEEKS`, `TowerSegment`, `TowerDay`, `TowerTotal`, `WeeklyTowers`, `weekly_towers`, `stack_heights`, `OLDER_FOCUS_LABEL`, `NO_TASK_LABEL`, `DELETED_TASK_LABEL`, `HeatLayout`, `heat_layout`, `heat_fill`, `heat_cell_at`, `active_days_label`, `heatmap_a11y_label`, and all tower helper names each have one definition and are consumed with the same signatures in later tasks.
