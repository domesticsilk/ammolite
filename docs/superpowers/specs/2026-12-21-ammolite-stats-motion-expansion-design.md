# Ammolite: Stats expansion and motion polish

Date: 2026-12-21
Status: approved and implemented
Branch: `feat/maia-themes` (current checkout with uncommitted v0.4.0 work)

## Why

The owner is happy with the current UI and asked to expand Stats and make the app's animations better and smoother. Stats already covers the selected-range total, daily goal, last 7 days, weekly towers, past-year heatmap, tags, Focus log, and estimate accuracy, but it lacks a middle range, trend context, and a task-centric view of the selected range. Motion is calm and functional, but Stats charts still appear at final state and the dial tick glide uses a hard cubic-out start.

## Goals

- Add a `30 days` Stats range between `7 days` and `All time`.
- Add a compact `Highlights` block derived from existing state: comparison with the previous equal-length period, best day, active-day average, current and longest streak, and completed pomodoros in range.
- Add a `Top tasks` block ranking up to five tasks by session time in the selected range, with thin proportional bars.
- Smooth Stats chart entry and range changes with a shared value-tween helper, and soften the dial tick ease.
- Keep the warm-paper, hairline, 2 px geometry, one-focal-point identity and full `Reduced` support.

## Non-goals

- No saved-state schema, timer, session, task, or settings field changes.
- No hour-of-day chart: sessions store only a day key, not a start time.
- No mode split, 8-week trend chart, or new stats persistence; `stats_range` stays transient and resets to `Today`.
- No new palettes, tokens, fonts, dependencies, shadows, glows, loops, bounce, digit rolls, or counters.
- No changes to hit-target sizes, focus order, AccessKit roles, or breakpoints, beyond the new range and read-only Stats blocks.
- No crossfade of selected segment colors; active-selection contrast stays exact.

## Stats additions

### Range

`StatsRange::ALL` becomes `[Today, SevenDays, ThirtyDays, AllTime]` with label `30 days`. `range_days` returns the 30 local day keys ending today. The range track renders four cells; Left/Right and Enter/Space wrap through the four in order. Focus log meta shows the date for every range except Today, as today.

### Highlights block

Placed after `general_block` and the optional `goal_block`, before `Last 7 days`, inside the selected-range area. Heading `Highlights` (16 px SemiBold `ink`), 6 px gap, then five 36 px hairline-separated rows: left label in 12.5 px Medium `ink_muted`, right value right-aligned. Duration, percentage, and count values use Spline Sans Mono Medium 12.5 px `ink`; mixed date/word values use Instrument Sans Medium 13.5 px `ink`. Each row registers an AccessKit label `{label}, {value}`.

- `vs yesterday` / `vs previous 7 days` / `vs previous 30 days`: percentage change of the range's `general_secs` against the equal-length window immediately before it, rounded to the nearest integer and prefixed with `+` or `-` (`0%` when equal). When the previous window has zero time and the range has focus, value is muted `No previous focus`; when both are zero, muted `None yet`. The row is omitted for `All time`.
- `Best day`: the in-range `day_log` day with the most focus time (ties pick the more recent day) as `{Mon D} · {duration}` using the existing `session_date_label` relative to today; `None yet` in muted 12.5 px when the range has no focus.
- `Daily average`: `general_secs / active_days` rounded down to whole seconds, where `active_days` counts in-range `day_log` days above zero; `None yet` when zero active days. Value is `fmt_total`.
- `Streak`: `{current} day(s) · best {longest} day(s)` over consecutive local calendar days with non-zero `day_log`. Current streak may end today or yesterday when today has no focus yet, so an active streak is not lost before the day ends. Longest streak is computed across all `day_log` days regardless of range. Integer seconds are ignored for streak presence; malformed day keys are ignored.
- `Pomodoros`: count of in-range sessions with `counted_pomodoro` true, shown as a plain mono integer (`0` allowed).

Pure data lives in `src/stats.rs` as `Highlights` and `highlights(state, range, now)`, with saturating arithmetic and tests for empty state, previous-period windows, ties, streak gaps, today-empty streak, legacy-only state, and pomodoro counts.

### Top tasks block

Shown after the Tags block and before `Focus log` when the selected range contains at least one session, matching the Focus log condition. Heading `Top tasks` (16 px SemiBold `ink`), 6 px gap, then up to five 48 px rows with a bottom hairline. Each row shows the task's display label on the left (current title for existing tasks including done and archived, `Deleted task` for missing ids, `No task` when untagged; truncated at 28 chars with `…`), the range duration right-aligned in Spline Sans Mono Medium 12.5 px `ink_muted`, and below it a 3 px `line` track spanning the row width with an `ink_muted` fill proportional to that task's range seconds against the top task's seconds. Rows sort by seconds descending, then label ascending. Each row registers an AccessKit label `{label}, {duration}`. Session-derived rows can add up to the session total, not `day_log` legacy time; the existing legacy note still explains the difference.

Pure data lives in `src/stats.rs` as `TopTaskRow { label, secs }` and `top_tasks(state, range, now, limit)`, reusing the session-in-range rules.

## Motion polish

- **Shared value tween:** add `Tween { from, to, start }` with `update_tween(prev, target, now)` and `tween_sample(tween, now, secs, reduced)` in `src/motion.rs`. The first sample snaps to the target. A changed target starts from the currently sampled value, so mid-flight retargets never jump. Sampling uses cubic-out progress and returns the target exactly under `Reduced` or once settled. Unit-tested for snap, interpolation endpoints, mid-flight retarget, settle, and Reduced.
- **Stats entry:** while the existing `view_entry("stats")` progress runs (220 ms `SLOW` cubic-out), 7-day bar heights and tower plot heights scale from the baseline and heatmap fills blend from `line` to their final fill. Totals, labels, hover captions, and AccessKit values stay final; no counters or digit rolls. After entry the charts render exact final geometry.
- **Stats range change:** range-dependent sections (Highlights, Tags, Top tasks, Focus log) fade in over 160 ms (`FADE`) when the selected range changes, without replaying on first view entry. Top task bar widths use a per-label `Tween` over 180 ms (`STANDARD`) so a task shared by two ranges morphs to its new proportion instead of jumping. The Focus time total and daily goal stay immediate so the primary readout never dims. `Reduced` renders the new range instantly.
- **Dial tick glide:** `tick_sample` uses cubic-in-out instead of cubic-out over the same `STANDARD` duration, so the head dot and inner arc start and stop softly on each consecutive one-second tick. All other motion constants and durations stay `FAST` 0.12, `PRESS` 0.08, `STANDARD` 0.18, `FADE` 0.16, `SLOW` 0.22.
- **Repaint discipline:** tweens and range reveals request repaint only while in flight. No looping motion, no new animation on startup, and `Reduced` keeps every endpoint instant.
- Unchanged on purpose: selected segment colors (contrast-safe snap), theme switches, clock digits, fold/row/view-entry behavior, hover and press interpolation.

## Copy and docs

New visible strings: `30 days`, `Highlights`, `vs yesterday`, `vs previous 7 days`, `vs previous 30 days`, `No previous focus`, `None yet`, `Best day`, `Daily average`, `Streak`, `Pomodoros`, `Top tasks`, `Deleted task`, `No task`. Pluralization: `1 day` / `{n} days` for streak values. No em dashes (U+2014).

Update `DESIGN.md` (Stats range, Highlights, Top tasks, motion list), `README.md` (Stats and Motion), `CHANGELOG.md` 0.4.0, and `docs/verification.md` with the verification round.

## Verification

- Unit tests: range labels, 30-day window and four-way wrap; Highlights on empty, legacy, previous periods, percent, best-day tie, streaks with gaps and today empty, pomodoros; Top tasks ordering, limit, missing/untagged labels, range filtering; Tween; range reveal; tick glide midpoint and endpoints.
- `cargo fmt --all -- --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo check --target x86_64-pc-windows-gnu`, `git diff --check`, and the U+2014 grep on touched files.
- Xvfb frames at 360 x 520, 430 x 760, 600 x 900, and 1000 x 760 in light, dark, and Reduced for Stats entry, range switches, empty state, and dial ticks; existing `docs/screenshots/` files are left untouched.
- Not verified: physical HiDPI, real window manager/tray, and native Windows/macOS runtime.
