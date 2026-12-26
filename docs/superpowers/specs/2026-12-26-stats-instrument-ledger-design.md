# Ammolite: Stats Instrument Ledger

Date: 2026-12-26
Status: approved and implemented

## Why

Stats already answers how much focus time there is, which tasks and tags hold it, a seven-day task breakdown, and a trailing-year heatmap. It does not answer three questions people ask of their own ledger: which timer mode the time came from, how long a typical session actually runs, and which weekdays carry their focus. The small `Last 7 days` bar row also repeats the daily totals that `Weekly towers` already shows with more context, so it spends vertical space on the same seven days twice.

This round adds three charts drawn with the existing warm-paper instrument language and reworks two existing blocks so the page reads as one precise ledger rather than a stack of unrelated widgets. The visual references were curated from Pinterest via `pinterest-mcp` on 2026-12-26 (six cross-disciplinary queries, 144 unique pins; scratch contact sheets and `pins.json` in `/tmp/opencode/stats-refs/`). The chosen direction is Instrument Ledger: Braun instrument scales, Swiss editorial numerals, architectural rhythm columns, and Isotype-era restraint, translated only through existing tokens.

## Goals

- Add `Focus mix`: range-aware focus seconds by timer mode plus legacy `Older focus`, drawn as a segmented Braun-style ring with legend.
- Add `Session lengths`: range-aware horizontal span plot per active mode showing minimum, median, and maximum session duration on one shared scale.
- Add `Weekday rhythm`: all-history focus by weekday as seven slender architectural columns.
- Remove the `Last 7 days` mini bar row entirely and give its slot to `Session lengths`; `Weekly towers` remains the seven-day daily breakdown.
- Rework `Daily goal` into a 12-cell graduated block scale without changing its text, numbers, reach behavior, or AccessKit label.
- Rework `Highlights` into a Swiss editorial figure block: the range comparison becomes a larger mono figure, while the four remaining metrics sit in a measured two-column hairline grid that falls back to the current single-column rows when values do not fit.
- Keep Stats scrollable, quiet, keyboard-operable, and identical in focus order and shortcuts. New charts are hover/AccessKit labels only and never enter the Tab ring.
- Keep all data derived from `state.day_log` and `state.sessions`; no state schema, persisted setting, or dependency changes.

## Non-goals

- No change to how sessions are recorded, capped, edited, deleted, or listed in `Focus log`.
- No new range tab, no persisted range, and no new interactive filter.
- No changes to `Weekly towers`, `Past year`, `Tags`, `Top tasks`, `Estimate accuracy`, or `Focus log` data and interactions.
- No new palette tokens, themes, gradients, shadows, glows, rounded cards, uppercase labels, or raster chart assets.
- No changes to the main timer, Focus view, mini mode, Settings, tray, or updater.
- No attempt to reconstruct time-of-day start times; `FocusSession` stores a day key but no start timestamp.

## Anti-goals

- Do not make charts whose only encoding is decoration; every mark maps to recorded focus time or session count.
- Do not let new figures compete with the 36 px `Focus time` total as the single focal point; the largest new numeral is the 24 px comparison figure, below the total.
- Do not use moss (`rest`) for mode or category encoding; it stays limited to break state and reached daily goal.
- Do not hide data without a stated reason: no silent caps on sessions or weekdays in the new pure calculations.
- Do not change focus cycle order, shortcut behavior, or 44 px targets.

## Constraints

- Rust, egui/eframe 0.37, existing `src/stats.rs` pure data functions and `src/ui/stats.rs` painted egui blocks. No new crates.
- Palette: `bg`, `surface`, `ink`, `ink_muted`, `line`, `accent`, `on_accent`, `rest`, `on_rest`, `danger` only. Mode mix and charts use `accent`, `ink`, `ink_muted`, and `line` with the existing `widgets::paint_hatch` and `widgets::hatch_tile` motif for `Older focus`.
- Typography: Spline Sans Mono (`mono`) for standalone numeric readouts (ring center percent, weekday durations, session axis labels, comparison figure, existing metric values); Instrument Sans (`font`) for labels, mode names, prose, and mixed date/word values. No uppercase tracked labels.
- Geometry: content column capped at 560 px; minimum window 360 x 520 gives 320 px content width; default window 430 x 760 gives 390 px content width. Hairlines stay 1 px; rectangular marks keep 1 px or 2 px radii; ring ticks are square-ended. No elevation beyond surface tone and hairlines.
- Motion: use only existing constants in `src/motion.rs`. View entry uses `SLOW` 220 ms (already wrapping Stats). Range-sensitive blocks use the existing `FADE` 160 ms reveal keyed by `StatsRange`. `Reduced` renders every endpoint instantly. No looping animation and no new motion hooks.
- Key names and strings must be ASCII-safe where existing code relies on them; use the existing `\u{2026}` ellipsis and `\u{b7}` middle dot escapes, and no em dash anywhere.
- Do not touch or stage user-owned `docs/screenshots/` changes; no new screenshot assets are required for this round.
- Empty, legacy-only, zero-second, malformed-day, and extreme imported values must be handled without panic or overflow.

## Approaches considered

- `A`: only add `Focus mix` and `Weekday rhythm`, leaving the existing `Daily goal` and `Highlights` layouts and the `Last 7 days` row in place. Smallest diff, but leaves the page visually inconsistent and keeps the redundant row.
- `B` (chosen): `Focus mix`, `Session lengths` replacing `Last 7 days`, and `Weekday rhythm`, plus the 12-cell goal scale and editorial Highlights grid. A cohesive Instrument Ledger with every addition tied to an existing chart or simplification.
- `C`: a purely Swiss editorial page with `Month by month` columns, a session-length tick strip, and oversized Highlights figures, dropping the ring motif. More print-like, but less aligned with Ammolite's existing dial and instrument identity.

The person chose `B`, then asked to remove `Last 7 days` because `Weekly towers` already covers the same seven days and to place a new chart in that slot. `Session lengths` fills that slot.

## Design

### Visual references and translation

Scratch references from the 2026-12-26 Pinterest pass (numbers match `/tmp/opencode/stats-refs/contact-sheet-1.png` through `contact-sheet-6.png`):

| Anchor pins | Extracted property | Translation |
| :--- | :--- | :--- |
| `#054` Braun kitchen scale ring, `#067` Braun T 3 circular scale, `#053` circular dial | Discrete bold ring blocks with visible gaps; one warm signal color on pale matte ground; engraved numeric ticks | `Focus mix`: 48 square-ended ticks around a 104 px ring, each tick a share of focus time, `accent` on Pomodoro and quiet ink tones for the rest. No glow and no smooth gauge. |
| `#051` Braun scale macro, `#058` Braun numbered tick arc, `#070` Braun gauge face | Fine engraved scale, clear major marks, a single orange pointer | `Session lengths`: shared horizontal scale with minor ticks, range whisker, and a 3 px `accent` median mark. `Daily goal`: 12 equal major blocks instead of an undifferentiated bar. |
| `#101` to `#104`, `#117`, `#118` architectural rhythm and columns | Slender vertical piers, repeating spacing, shadow as quiet repetition | `Weekday rhythm`: seven narrow columns on a 1 px baseline, one accent column for the strongest weekday, quiet ink for the rest. |
| `#002`, `#007`, `#009`, `#020` Swiss statistical print | Oversized numerals, hairline grid, small labels, warm paper | `Highlights`: 24 px mono comparison figure lead and a 2 x 2 hairline metric grid; the existing 36 px total remains the page's largest number. |
| `#003` Isotype dot grid, `#026` to `#048` Isotype rows, `#134` periodic strip plot, `#141` and `#143` editorial data pages | Countable marks, thin axes, restrained annotation, readable empty space | `Focus mix` legend counts durations and shares explicitly; `Session lengths` avoids heavy blocks and uses a thin scale with only the median emphasized; empty states stay quiet sentences. |

### Layout order

Stats keeps the same header, range track, general block, daily goal placement, section order after charts, and footer. The chart region becomes:

1. Header and range track (unchanged).
2. `Focus time` total, session count (unchanged), optional `Daily goal` (new 12-cell scale).
3. `Highlights` (reworked comparison lead and figure grid).
4. `Focus mix` (new, range-dependent, fades with the range reveal).
5. `Session lengths` (new, range-dependent, replaces `Last 7 days`, fades with the range reveal).
6. `Weekly towers` (unchanged, trailing seven days).
7. `Weekday rhythm` (new, all history, grows with view entry).
8. `Past year` heatmap (unchanged, trailing 53 weeks).
9. Hairline rule, `Tags`, `Top tasks`, `Focus log`, `Estimate accuracy`, footer (unchanged).

All gaps stay 20 px between major blocks, matching the existing rhythm. The `Last 7 days` block, its `week_block` renderer, and its private layout constants are removed; `weekly_towers` keeps using `last_seven_days` internally for its seven-day window.

### Focus mix

Pure data in `src/stats.rs`:

- `ModeMixKind` has fixed order `Pomodoro`, `Flowtime`, `Countdown`, `OlderFocus`.
- `mode_mix(state, range, now) -> ModeMix` uses the same local-day range filter as `summarize` and `highlights`.
- For sessions in range with `secs > 0`, group seconds by `session.mode`; ignore zero-second sessions for the mix so no empty slice appears. Sum with `saturating_add`.
- `legacy_secs` comes from `summarize(...).legacy_secs` (range total minus session seconds), placed last as `Older focus`; if zero, omit the slice.
- Slices keep fixed order regardless of size; equal seconds do not reorder the legend. Total is the saturating sum of slices.
- `apportion_mix_ticks(secs: &[u64], total_ticks: u32) -> Vec<u32>` allocates exactly 48 ticks when total is positive: each positive slice gets at least one tick, the remaining ticks follow largest fractional remainder of `secs / total * 48`, ties resolve by fixed slice order, and exact integer shares take precedence; zero slices get zero ticks. When total is zero all ticks are zero. Sum of ticks equals 48 whenever total seconds are positive.
- `ModeMix::top_slice` returns the slice with the largest seconds, ties resolved by fixed order. No slice when total is zero.

UI in `src/ui/stats.rs`:

- Caption row: `Focus mix` left in 12.5 px Medium `ink_muted`; right side `By timer mode` in 12.5 px Medium `ink_muted`.
- Ring: 104 px outer diameter, 10 px thick ticks, 48 ticks with a visible angular gap between blocks, square ends, centered on a `bg` fill. Tick colors: Pomodoro `accent`, Flowtime `ink`, Countdown `ink_muted`, Older focus `line` with the existing 1 px `ink_muted` diagonal hatch clipped to the tick. `rest` is never used.
- Ring center: top slice percent rounded to the nearest whole percent in Spline Sans Mono SemiBold 20 px `ink`, with the top slice label in Instrument Sans Medium 11 px `ink_muted` beneath. Percent uses the same rounding as `goal_block` (`(fraction * 100.0).round() as u32`), clamped to 100. Ties show the top slice from fixed order. The center is omitted when total is zero.
- Legend: one row per positive slice in fixed order, 20 px high, wrapped items with 8 px horizontal and 6 px vertical gaps. Each item has a 10 x 10 px radius-2 swatch (hatched for Older focus), label in Instrument Sans Medium 12.5 px `ink`, and duration plus share in Spline Sans Mono Medium 11.5 px `ink_muted` (`2h 10m · 54%`). Percent shares are computed from slice seconds and total and may sum to 99 or 101 due to rounding; no normalization fudging.
- Layout: side-by-side ring left and legend right when `104 + 16 + widest_legend_item <= width`; otherwise ring centered above a full-width legend. At 320 px content width the ring shrinks to 88 px if needed before stacking. `Older focus` label uses the existing label string.
- Interaction and accessibility: the whole block is a single non-interactive `Role::Label` region (not in Tab ring) with AccessKit text `Focus mix, Pomodoro 2h 10m 54%, Flowtime 40m 17%, Older focus 1h 10m 29%` over positive slices; hover tooltip lists the same lines one per line. No per-tick hover targets.
- Empty state: caption stays, then `empty_note` with `No focus mix in this range yet.` and its 12 x 12 hatch tile; no ring or legend.
- Motion: on view entry, tick fills blend from `line` to their final tick color with the existing `entry` progress (like heatmap cells); on range change, the whole block uses the shared `with_reveal` `FADE`. Reduced renders both instantly.

### Session lengths

Pure data in `src/stats.rs`:

- `SessionLengthRow { mode: Mode, count: usize, min_secs: u64, median_secs: u64, max_secs: u64 }`.
- `SessionLengths { rows: Vec<SessionLengthRow>, axis_max_secs: u64 }`.
- `session_lengths(state, range, now) -> SessionLengths` filters sessions in range with `secs > 0`, groups by `mode`, and emits rows only for modes with at least one session in fixed mode order `Pomodoro`, `Flowtime`, `Countdown`.
- Each row records count, minimum, maximum, and median. Median sorts the durations ascending; odd length takes the middle value, even length averages the two middle values using widened arithmetic and clamps to `u64::MAX`, so extreme imported values stay finite.
- `nice_session_axis(max_secs: u64) -> u64` returns the smallest value from the fixed minute ladder `5, 10, 15, 30, 45, 60, 90, 120, 180, 240, 360, 480, 720` minutes that is at least `max_secs`, rounded up by whole minutes; above 720 minutes it rounds up to the next whole hour. Empty or zero returns 0. All comparisons use saturating arithmetic.
- `axis_max_secs` is `nice_session_axis` of the maximum `max_secs` across emitted rows, or 0 when there are no sessions.

UI in `src/ui/stats.rs`:

- Caption row: `Session lengths` left in 12.5 px Medium `ink_muted`; right side `{n} session(s)` in 12.5 px Medium `ink_muted` for sessions in range (zero included in empty state).
- For each row, a header line 18 px high: mode label left in Instrument Sans Medium 12.5 px `ink` (reuse the existing console mode label casing), and `{n} session(s) · median {duration}` right in Instrument Sans Medium 12.5 px `ink_muted` (prose stays in Instrument Sans).
- Strip 16 px high below the header: a 1 px `line` baseline across the plot; a 2 px `ink_muted` range segment from `min_secs` to `max_secs`; 8 px tall 1 px end caps at min and max in `ink_muted`; and a 14 px tall, 3 px wide `accent` median mark centered on the median position, painted last. Positions map linearly from 0 to `axis_max_secs` across the full content width; zero range never divides by zero because rows only exist when axis is positive.
- One shared axis below the last row: 14 px label row with `0m` left, `fmt_total(axis_max_secs / 2)` centered, `fmt_total(axis_max_secs)` right in Spline Sans Mono Medium 10.5 px `ink_muted`. Small 4 px 1 px `line` ticks sit at left, center, and right on the baseline. Skip the center label if its galley would overlap either end label at narrow widths.
- Rows use a 10 px vertical gap. Each row has a hover/AccessKit region covering its header and strip: `Pomodoro, 14 sessions, median 25m, range 5m to 45m`, with singular `1 session`. Rows are non-interactive `Role::Label` and not in the Tab ring.
- Empty state: caption plus `empty_note` with `No sessions in this range yet.` and no axis.
- Motion: enclosed in the shared `with_reveal` `FADE` for range changes; no separate grow animation. Legend text, axis, and hover values stay final.

### Weekday rhythm

Pure data in `src/stats.rs`:

- `WeekdayBar { label: &'static str, long_label: &'static str, secs: u64, active_days: usize }`.
- `WeekdayRhythm { days: [WeekdayBar; 7], total_secs: u64, active_days: usize, max_secs: u64 }`.
- `weekday_rhythm(state) -> WeekdayRhythm` scans all `state.day_log`; keys that fail `NaiveDate::parse_from_str("%Y-%m-%d")` are ignored, zero or missing seconds are skipped, and each positive day adds its seconds with `saturating_add` to `days[weekday.num_days_from_monday()]`, increments that weekday's active days, and increments the overall active days and total. Dates use the stored calendar key, not the current timezone.
- Labels are Monday-first `Mon` through `Sun`; long labels are `Monday` through `Sunday`. `max_secs` is the largest weekday total, zero when empty. Ties for the leading weekday resolve to the earliest in Monday-first order at render time.
- The chart is all history and independent of the Stats range tabs, matching `Past year` and `Weekly towers` window behavior.

UI in `src/ui/stats.rs`:

- Caption row: `Weekday rhythm` left in 12.5 px Medium `ink_muted`; right `{total} · {n} active day(s)` in 12.5 px Medium `ink_muted` (same wording style as `Past year`'s active-days summary).
- Plot height 96 px on a 1 px `line` baseline. Seven equal slots across the content width; column width is `(slot * 0.34).clamp(8.0, 18.0)` px centered in each slot. Non-zero height is `max(4.0, round(96.0 * secs / max_secs))` px scaled by the existing `entry` progress for growth from the baseline.
- Fill: the leading weekday (earliest on ties) uses `accent`; all other non-zero columns use `ink_muted`; zero columns draw no bar. Day label below the baseline is Instrument Sans Medium 12 px `ink` for today's local weekday and `ink_muted` otherwise.
- Duration label below the day label: `fmt_total(secs)` in Spline Sans Mono Medium 10.5 px `ink_muted`, drawn only when its galley width is at most `slot - 4` px, otherwise omitted visually and still present in hover and AccessKit.
- Each column has a hover and AccessKit region reading `Monday · 4h 20m · 12 active days` with singular `1 active day` and `0 active days` for zero columns; hover tooltip is the same string. Non-interactive `Role::Label`, not in Tab ring.
- Empty state: caption plus `empty_note` with `No focus by weekday yet.` and no columns.
- Motion: columns grow from the baseline with the existing `entry` progress like the removed 7-day bars and weekly towers; labels, hover text, and AccessKit values are final. Reduced renders instantly.

### Daily goal scale

- Replace the single 8 px track with 12 equal cells separated by 2 px gaps; cell width is `(width - 22.0) / 12.0`, height 8 px, radius 1 px.
- Progress `fraction = clamp(today_secs / goal_secs, 0, 1)`; cell `i` fills `(fraction * 12 - i).clamp(0, 1)` of its width. Full or partial fill uses `accent`, or `rest` when the goal is reached; unfilled portions and gaps stay `line` (gaps are simply background between cells, unfilled cell remainder is `line` underneath). When reached, every cell is full `rest`.
- The header row (`Daily goal` left, percent or `Goal reached` right), footer (`{today} of {goal}` and `{remaining} to go` / `On target` / `+{over} over`), compact single-line fallback, fonts, colors, and the existing AccessKit strings (`Daily goal, ...` / `Daily goal reached, ...`) are unchanged.
- The whole 12-cell row is the hit/label rect. No animation is added; goal state stays immediate as today. Goal off still hides the block.

### Highlights figure block

- Heading `Highlights` stays 16 px SemiBold `ink` with 6 px gap.
- Comparison block (present only when the range has a previous window, so omitted for `All time`): label `vs yesterday` / `vs previous 7 days` / `vs previous 30 days` in 12.5 px Medium `ink_muted` on its own line; beneath it, a non-muted value (`0%`, `+18%`, `-6%`) in Spline Sans Mono SemiBold 24 px `ink`. Muted states `No previous focus` and `None yet` stay in Instrument Sans Medium 12.5 px `ink_muted` on the value line so they do not look like a headline. Block height 64 px with a 1 px `line` bottom hairline. AccessKit row label stays `{label}, {value}`.
- Four metric cells in fixed order `Best day`, `Daily average`, `Streak`, `Pomodoros`, each preserving its existing value formatting, muted state, font family choices, and AccessKit label `{label}, {value}`.
- Cell layout: label in Instrument Sans Medium 12.5 px `ink_muted`; value below in its existing font/color (`Best day` and non-muted `Streak` Instrument Sans Medium 13.5 px `ink`; `Daily average` and `Pomodoros` Spline Sans Mono Medium 12.5 px `ink`; empty values 12.5 px `ink_muted`). Each cell is 48 px tall.
- Two-column grid when content width is at least 360 px and every value galley fits its half-cell width minus 8 px padding; otherwise render four full-width rows with the existing 36 px row height, left label, right value, and bottom hairline. In grid mode, cells sit in two columns with 16 px column gap; a 1 px `line` vertical rule separates columns; each row has a 1 px `line` bottom hairline. Labels and values are left-aligned within each cell.
- Motion: the whole Highlights block stays inside the existing `with_reveal` `FADE` for range changes; no tween is added.

### Removed Last 7 days

- Delete the `week_block` renderer, `bar_height`, `WEEK_CHART_HEIGHT`, `WEEK_COLUMN_HEIGHT`, and their now-unused tests/imports from `src/ui/stats.rs`; replace its call site with `Session lengths`.
- Keep `stats::last_seven_days` because `weekly_towers` depends on it for its seven-day window, or keep it private if only used there.
- Docs and copy that list `Last 7 days` bars are updated to describe the new charts; no stale claim remains in `DESIGN.md` or `docs/reference.md`. README and website copy that mentions stats charts may be updated to mention focus mix, session lengths, and weekday rhythm only if the wording would otherwise be inaccurate; screenshots are not regenerated and user-owned `docs/screenshots/` is not touched.

### Testing and verification

- Pure tests in `src/stats.rs`:
  - `mode_mix`: empty state, range filtering today/7 days/30 days/all time, mode grouping and fixed slice order including ties, zero-second sessions excluded, legacy seconds as `Older focus`, saturating sums, and top-slice ties.
  - `apportion_mix_ticks`: zero total, single slice gets all 48, proportional split, minimum one tick for tiny positive slices, tie determinism, and sum exactly 48 for positive totals.
  - `session_lengths`: no sessions, zero-second sessions ignored, multiple modes, range filtering, odd and even median, single-session min equals median equals max, extreme values do not panic, `nice_session_axis` ladder boundaries and above-ladder rounding.
  - `weekday_rhythm`: Monday-first ordering, malformed day keys ignored, zero days ignored, active-day counts, saturating totals, all-empty state, and all seven columns present.
- Helper and render tests in `src/ui/stats.rs` and existing Stats view tests:
  - Goal scale produces 12 cells, zero/partial/full/reached fills, and keeps the compact fallback and AccessKit text.
  - Highlights grid chooses two columns only when values fit and narrow width falls back to single rows; existing value formatting and muted states unchanged.
  - Weekday bar height floor/scale and duration-label fit helper.
  - Empty Stats still renders its notes with no panic; `Last 7 days` text no longer appears; new captions and empty-state strings appear; range changes update Focus mix and Session lengths.
- Existing full checks: `cargo fmt --all -- --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`, `python3 scripts/check_site.py`, `git diff --check`, no `U+2014` in changed files.
- Live Xvfb pass after implementation: seed an isolated data directory with multiple days, modes, and session lengths; capture Stats at default width, minimum 360 width, and 560 column width in light and dark themes; verify ring slices/legend, session spans/axis, weekday columns, 12-cell goal, Highlights grid, empty state, range switching, `Reduced` motion, focus ring and keyboard shortcuts still working, and timer continues running while Stats is open. Append a verification round to `docs/verification.md` and record unverified items (none expected beyond platform input details, which are not OS-specific here).

### Documentation

- `DESIGN.md`: update `## Stats view` with the new layout order, `Focus mix`, `Session lengths`, `Weekday rhythm`, reworked `Daily goal` and `Highlights`, remove the `7-day mini row` paragraph, update motion item 6 for new chart entry behavior, and update the visual references note with the 2026-12-26 Pinterest anchors.
- `docs/reference.md`: replace the `7-day bars` description in the Stats summary and detailed Stats section with the new charts and reworked goal/Highlights; keep the focus cycle and keyboard sections accurate (no new focus stops).
- Check `README.md` and `site/index.html` for the phrase `seven-day bars` or chart lists that would be stale; update only the copy that names the removed block, without touching screenshots or site assets. Re-run `python3 scripts/check_site.py` if site HTML changes.
- Add this design document and its implementation plan under `docs/superpowers/`.

## What is left to the builder

- Exact helper names and module placement for the pure calculations and render helpers, matching the local naming style in `src/stats.rs` and `src/ui/stats.rs`.
- Exact tick-drawing math for the 48-block ring (rotated rectangles or short radial segments) that keeps square ends and crisp 1 px gaps at every DPI scale.
- Exact measured-fit predicates for the Focus mix side-by-side layout and Highlights two-column fallback.
- Plan-level task split and order, TDD steps, and the live Xvfb fixture values.
