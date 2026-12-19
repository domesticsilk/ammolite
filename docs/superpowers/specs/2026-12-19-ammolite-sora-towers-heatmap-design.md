# Ammolite: Sora timer clock, weekly towers, and past-year heatmap

Date: 2026-12-19
Status: proposed for owner approval
Branch: `feat/tags-stats-focus` (continues from `8e1f023`; merges to `feat/ui-refresh` when done)

## Intent and why

After the tags, Stats, Focus view, and strip navigation branch was verified, the owner reviewed it and asked for three follow-ups before merging:

1. The timer clock font (Inter SemiBold) still did not feel right. The owner was shown contact sheets of OFL candidates and picked **Sora SemiBold**.
2. Stats should gain an **annual heatmap** like GitHub's contribution graph.
3. Stats should gain a **new, taller weekly tower chart** (the owner's option C: bigger towers for the last 7 days, added alongside the existing small 7-day bars) where **each task's amount inside the tower is written as time only** (no task names inside the blocks and no extra breakdown table). The reference image is Maia's free-up storage bar (solid used segment plus a hatched remainder, text inside), turned vertical. Maia is GPLv3 and Ammolite has no license file, so no Maia code is copied; only the visual idea is used with original Ammolite code and tokens.

## Goals

- Replace the big timer clock face with Sora SemiBold 600 (OFL) on the Main dial and the Focus view clock, keeping fixed-width digit cells so ticking never shifts width.
- Add a "Past year" GitHub-style heatmap to Stats that fits the 560 px column and the 430 px phone-width window, using per-day focus totals from `day_log`.
- Add a "Weekly towers" block to Stats: seven vertical stacked towers for the last 7 days, one segment per task per day plus a hatched "Older focus" remainder, with each segment's duration written inside when it fits and exact values available on hover and to AccessKit.
- Keep all existing behaviors, tokens, contrasts, keyboard cycles, and the existing compact "Last 7 days" bars intact.

## Non-goals

- No change to timer logic, session recording, tag parsing, or `STATE_VERSION` (stays 1). No schema change to `Task`, `FocusSession`, or `StateFile`.
- No new palette tokens, no gradient/glow/shadow, no new dependency, no chart animation.
- No new Tab stops in Stats; charts remain hover/label surfaces.
- No task filter or tag manager; no yearly navigation or zoom for the heatmap.
- No Windows executable; Windows stays a compile check only.

## Anti-goals

- Task names inside tower segments (owner asked for time only).
- A separate breakdown table below the towers (owner chose against it).
- Heatmap cells colored by tag or by session mode; the heatmap is total focus per day.
- Replacing or removing the existing compact "Last 7 days" bar chart.
- Em dash (U+2014) in any copy, docs, README, DESIGN, or source comment.

## Constraints

- Rust, egui / eframe 0.37, glow, single binary; no new dependencies. Stack and module split stay as they are (`src/stats.rs` pure aggregation, `src/ui/stats.rs` painting, `src/theme.rs` fonts).
- Palette stays the defined token set (`bg`, `surface`, `ink`, `ink_muted`, `line`, `accent`, `on_accent`, `rest`, `on_rest`, `danger`). Heatmap levels and tower colors are blends of existing tokens only.
- Text contrast at least 4.5:1 for normal text; non-text UI indicators and boundaries (controls, focus rings, chart baselines, and hatch lines) at least 3:1, in both themes. Chart labels use paired text colors that pass 4.5:1. Data fills (heatmap cells and tower segments) are not held to 3:1 against `bg`; they must be visually distinct in both themes and are backed by text equivalents (inline tower times, hover text, legend, and AccessKit labels).
- Every pointer control stays at least 44 px; Stats charts are not interactive controls (hover only) and do not enter the Tab cycle. Stats Tab cycle stays `StatsBack` -> `StatsRange` with `Esc` back to Main focusing `StatsNav`.
- Fonts are OFL with license files in `assets/fonts/`.
- Content widths to design for: 320 px (360 window), 390 px (430 window), 560 px (600 window and 1000 wide column).

## Approaches considered

- **Font:** contact sheets of OFL faces (contemporary sans, DIN/instrument, mono, display) were rendered at 96 px on the warm-paper palette. Owner picked Sora SemiBold 600. The existing fixed-width digit cell layout (`TabularClock`) is kept; no return to a monospaced clock.
- **Tower placement:** (A) replace the existing compact 7-day chart, or (B) add a new taller tower chart beside it. Owner chose B ("new tower chart ... more precise") and kept the compact chart.
- **Tower labels:** (A) time labels inside segments plus hover/AccessKit breakdown, or (B) A plus a 7-day text breakdown table under the chart. Owner chose A with time-only labels in the towers.
- **Tower data:** per-day stack by session `task_id`, plus a hatched remainder for `day_log` time not covered by sessions (legacy time). Grouping by display label (not raw id) keeps the legend readable and matches the existing snapshot-honest Stats style.
- **Heatmap window:** fixed trailing 53 calendar weeks (annual, GitHub-style), independent of the Today / 7 days / All time range tabs, which continue to drive the big total, session count, and tag rows.

## Timer clock font: Sora SemiBold

- Assets: add `assets/fonts/Sora-SemiBold.ttf` (static weight 600) and `assets/fonts/OFL-Sora.txt`; delete `assets/fonts/Inter-SemiBold.ttf` and `assets/fonts/OFL-Inter.txt`.
- `src/theme.rs`: `CLOCK` embeds Sora; `clock(size)` returns family `"clock"` registered as `"clock-semibold"` with the sans fallback, same as today.
- Scope unchanged: Sora applies only to the Main dial clock and Focus view big clock. Spline Sans Mono stays on Stats big total, tag durations, 7-day day numbers, task logged time, `Focus today` duration, countdown value, and save path. Instrument Sans stays on prose, labels, buttons, and new chart captions.
- `src/ui/widgets.rs` `TabularClock`, `digit_cell`, `clock_width`, and `fit_clock_size` remain; Sora digits are proportional, so each digit is centered in a fixed-width cell sized to the widest digit 0 through 9, colon natural width.
- Update the 2026-12-18 tags/stats/focus spec amendment so it records Sora as the owner-selected clock face after review replaced Inter.

## Stats layout

Existing order stays; two blocks are inserted between "Last 7 days" and the Tags rule:

1. Header row (`Stats`, `Back`)
2. Hairline rule
3. Range track (`Today` / `7 days` / `All time`)
4. "Focus time" total and session count
5. "Last 7 days" compact 28 px bars (unchanged)
6. **"Weekly towers"** (new)
7. **"Past year"** heatmap (new)
8. Hairline rule
9. "Tags" rows and notes
10. `Esc returns to the timer.`

Vertical rhythm uses the existing 20 px gaps between blocks. Section labels use the existing style: Instrument Sans Medium 12.5, `ink_muted` ("Past year", "Weekly towers").

## Weekly towers

### Data

- Window: last 7 local calendar days ending today inclusive, same window as `last_seven_days`.
- For each day, collect sessions whose `day` matches, summing `secs` by task display label:
  - `task_id` is `Some(id)` and a task with that id exists in `state.tasks` (open or done): label is the task's current `title`.
  - `task_id` is `Some(id)` with no matching task: label is `"Deleted task"` (all missing ids merge).
  - `task_id` is `None`: label is `"No task"`.
  - Sessions with `secs == 0` are ignored.
- `Older focus`: `day_log[day].saturating_sub(session_secs_sum)`; when greater than zero it is one extra hatched segment on top of that day's stack. It represents legacy `day_log` time with no session/task.
- Day tower total is the sum of its segments. In healthy data that equals `day_log[day]`; if sessions exceed `day_log` the tower shows the sessions honestly.
- Global label order for the week: every stack label present in any of the 7 days (task titles plus the fallback labels `No task` and `Deleted task`, treated the same way) sorted by weekly total seconds descending, then label text ascending (case-sensitive natural string compare). This order assigns colors and the legend order (the 6-color cycle indexes this list, so fallback labels consume slots like task titles); each day stacks its present segments bottom-up in that same order, with `Older focus` always on top.

### Geometry and scaling

- `TOWER_CHART_HEIGHT = 132.0` px plot height; baseline is a 1 px `line` rule across the content width (same visual language as the compact chart).
- Slot width = content width / 7; tower width = `(slot * 0.62).clamp(28.0, 46.0)` px, centered in the slot. At 320 px content width slots are about 45.7 px and towers about 28.3 px; at 390 px towers about 34.5 px; at 560 px the formula gives 49.6 px before clamping, so towers are 46 px.
- Max seconds = the largest day tower total across the 7 days. A non-zero day's tower height = `max(3.0, plot_height * day_total / max)` rounded to whole pixels; zero days draw no tower. A helper `stack_heights(secs, total_px)` apportions the tower height by cumulative fractions so segment heights sum exactly to the tower height, and every positive segment gets at least 1 px when the tower height allows (if segments outnumber pixels, allocate 1 px to the largest ones). Heights are proportional and testable.
- Day numbers below the baseline use the existing mono Medium 12 style, `ink` for today and `ink_muted` for other days, aligned under each slot.

### Colors and hatching

- Tasks use a 6-entry color cycle derived only from existing palette tokens, in week order:
  1. fill `accent`, text `on_accent`
  2. fill `rest`, text `on_rest`
  3. fill `ink`, text `bg`
  4. fill `ink_muted`, text `bg`
  5. fill `accent.lerp(rest, 0.5)`, text `bg`
  6. fill `rest.lerp(ink, 0.5)`, text `bg`
- Every text pairing above must pass 4.5:1 in both themes (locked by a unit test); if the visual check shows two fills too close, tuning the blends is a builder call as long as the pairings stay token-derived and pass contrast.
- If more than 6 distinct task labels appear in one week, the cycle repeats (documented limit).
- `Older focus` fill is `line` with diagonal 1 px `ink_muted` hatch lines clipped to the segment (spacing 5 px, Maia's hatched-remainder idea turned vertical); its text color is `ink`.
- Segments stack contiguously inside the tower with no gaps; corners stay square like the existing bars.

### Labels inside towers

- Each positive segment's label is its duration only, formatted by `timer::fmt_total` (`25m`, `1h 05m`), in Spline Sans Mono Medium 10.5 with the paired text color, centered horizontally in the tower and vertically in the segment.
- A label is drawn only when the segment height is at least 13 px and the label width is at most the tower width minus 4 px, so inline text always stays inside its own segment fill and keeps its paired 4.5:1 contrast; a label that would spill past the tower is omitted. Segments that are too short or narrow omit the inline text; their exact value is still in the tower tooltip, AccessKit label, and legend weekly total.
- No task names or words inside tower segments (owner override).

### Legend, hover, and accessibility

- Legend: wrapped items below the towers, in color order, then `Older focus` last when present. Each item is a 10 x 10 px rounded-2 swatch (hatched for `Older focus`), 6 px gap, task title truncated to 24 characters with `…` if longer (full title in tooltip and AccessKit), and the task's weekly total duration in mono Medium 11.5 `ink_muted`. Items space 8 px horizontally and 6 px vertically.
- Hover: each of the 7 tower column rects has `Sense::hover()` and an `on_hover_text` tooltip:
  - first line `YYYY-MM-DD · duration` (day total),
  - one line per segment: `{label} {duration}` (for example `Write spec 25m`, `Older focus 5m`).
- AccessKit: one `WidgetInfo::labeled(Role::Label, true, ...)` per column with the same content joined by ` · ` separators; zero days expose `YYYY-MM-DD · 0m`. Columns are not Tab stops.
- Empty week (all 7 totals zero): baseline and day numbers still render; below the baseline show one muted line `No focus time in the last 7 days.` (existing note style, Instrument Sans Medium 12.5 `ink_muted`); no legend.

## Past year heatmap

### Calendar window and data

- 53 week columns, Monday-first rows (Mon through Sun). The last column is the local calendar week containing today; the first column starts 52 weeks earlier (Monday of that week). Cells after today in the final column are absent.
- Per-day seconds come from `state.day_log` for that `YYYY-MM-DD` key (all recorded focus time, including legacy time and all modes). Sessions and tags are not used here.
- Header summary aggregates the days present in the window: `total_secs` (sum) and `active_days` (days with seconds > 0).
- Levels relative to the busiest day in the window (`max_secs`): 0 seconds = level 0; otherwise ratio <= 0.25 = 1, <= 0.50 = 2, <= 0.75 = 3, > 0.75 = 4. If `max_secs == 0`, all cells are level 0.
- Month labels: column 0 gets the month abbreviation of its first day; every later column that contains a day-of-month 1 gets that month's abbreviation at that column (skip a duplicate if column 0 already carries the same month). Abbreviations: Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec.

### Geometry

- Content width `w` (320, 390, or 560 px). When `w >= 360`, show a 24 px weekday label column plus a 6 px gap to the left of the grid; below 360 hide weekday labels so cells stay larger.
- Cell gap is 2 px when `w >= 480`, else 1 px. Cell size = `(grid_width - gap * 52) / 53`, square cells. At 320 px without weekday labels the cell is about 5.1 px; at 390 px with labels about 5.8 px; at 560 px with labels and 2 px gaps about 8.0 px.
- Weekday labels are rows Mon (0), Wed (2), Fri (4): Instrument Sans Medium 9.5, `ink_muted`, right-aligned 6 px left of the grid.
- Month labels sit 4 px above the grid, Instrument Sans Medium 10, `ink_muted`, left-aligned at their column's x, clamped so the text does not pass the right edge of the grid.
- Cells are rounded-2 rects. Level 0 uses `line`; levels 1 through 4 derive from `bg.lerp(accent, t)` with t = 0.28, 0.50, 0.74, 1.0. A unit test checks all five fills are distinct in both themes; tuning t within these token-derived blends is a builder call if visual review requires it.

### Header, caption, hover, and accessibility

- Title row: left `Past year` (section label style); right `{total} · {active_days} active day(s)` in Instrument Sans Medium 12.5 `ink_muted`, with `1 active day` / `0 active days` / `12 active days` pluralization (`00m` shown as `0m` from `fmt_total`).
- Caption row under the grid, left: `Less`, five 8 x 8 px rounded-2 swatches for levels 0 through 4 (same gap as grid or 2 px), `More`; Instrument Sans Medium 11 `ink_muted`. Right: when the pointer is over a day cell, `YYYY-MM-DD · duration` in mono Medium 11 `ink`; otherwise empty.
- Hover detection uses one interactive rect over the whole grid (not one widget per cell); the day under the pointer is derived from pointer position. No tooltip on empty/future areas.
- AccessKit: one `WidgetInfo::labeled(Role::Label, true, "Past year focus heatmap, {active_days} active days, {total} total")` on the grid. Not a Tab stop.
- Empty year: grid renders all level 0 cells, summary `0m · 0 active days`, legend still visible, no extra note.

## Copy additions

- `Weekly towers`
- `Older focus`
- `Deleted task`
- `No task`
- `No focus time in the last 7 days.`
- `Past year`
- `{total} · {n} active day(s)` (for example `1h 36m · 12 active days`)
- `Less`, `More`

All copy is English, sentence case, plain, and contains no em dash.

## Testing and verification expectations

- Pure unit tests in `src/stats.rs` for the heatmap window (53 Monday-first weeks ending with the current week, today present, future cells absent), level scaling including legacy `day_log`, month labels in order without duplicates, and window totals/active days; and for towers: per-day task aggregation, label fallbacks (`No task`, `Deleted task`), `Older focus` remainder, global week ordering, empty week, and `stack_heights` proportionality / minimum 1 px / exact sum.
- UI module tests in `src/ui/stats.rs` for tower color/text contrast pairings in both themes, heatmap level fills distinct in both themes, label-fit thresholds, heatmap cell size/gap math at 320 / 390 / 560 content widths, active-day pluralization, and the empty-week copy helper.
- Existing theme/widget tests stay green; update `theme::tests::font_helpers_map_to_named_families` if needed and keep `tabular_clock_cells_keep_clock_width_stable` passing with Sora.
- Live verification on the release build under Xvfb (same harness approach as prior rounds) with a seeded multi-day, multi-task fixture covering sessions, multi-tag, no-task, deleted-task, and legacy `day_log` days: towers stack/label/legend/tooltip, heatmap levels/months/hover/empty and legacy days, narrow 360 and wide 1000 layouts, light and dark themes, keyboard cycle unchanged.
- Refresh existing screenshots that show the clock (Sora) and Stats (new blocks); add new numbered screenshots for the towers and heatmap states (light, dark, wide, legacy, empty). Update `DESIGN.md`, `README.md`, `docs/verification.md`, the 2026-12-18 spec amendment, and the SDD ledger; rerun fmt, tests, clippy, release build, Windows compile check, em-dash grep, and the Antislop Delivery Gate before the branch is merged to `feat/ui-refresh`.

## Known limits

- Task labels in towers come from the current task list by `task_id`; renaming a task updates its tower label, and deleted tasks merge under `Deleted task` (labels are not snapshotted in sessions).
- The heatmap shows local calendar days from `day_log` only; it does not break down by tag and has no pan/zoom to earlier years.
- Inline tower labels are omitted for segments shorter than 13 px or when the duration label is wider than the tower minus 4 px (common for long durations at 320 and 390 px widths); those values remain in hover text, AccessKit, and the legend's weekly total.
- More than 6 distinct task labels in one week repeat the color cycle.
- The 53-week grid is compact at 320 px content width (about 5 px cells) and hides weekday labels there.

## Amendment: interpolation helper (builder check, 2026-12-19)

The approved plan pins the blended token fills to `Color32::lerp_to_gamma` for tower colors 5 and 6 and heatmap levels 1 through 4, and the implementation, screenshots, and contrast audit follow that helper. The `.lerp` mentions in the tower color and heatmap level bullets above describe those same token blends and are read as `lerp_to_gamma` for this round. No token, blend fraction, or palette value changed.

## What is left to the builder

- Exact helper names, internal data shapes, and spacing constants within the constraints above.
- Tuning the accent blend fractions or the two non-token-pair blend shades if visual checks show adjacent fills too close, as long as pairings pass 4.5:1 and use existing tokens.
- Final screenshot numbering for the new captures and exact split of test cases across tests.
