# Verification: Ammolite Sora clock, weekly towers, past-year heatmap, and Stats charts (Task 5)

Date: 2026-12-19
Branch: `feat/tags-stats-focus` in worktree `/home/cecropia/projects/ammolite-ui-refresh`, branched from `feat/ui-refresh` at `118adf9`; prior branch verification through `8e1f023`; design `bcfcdb2`, plan `a4ffc1d`, implementation commits `15f4355` (Sora clock), `80ddba7` (pure tower and heatmap aggregation), `931ef6f` (weekly towers UI), `dcbd81b` (past-year heatmap UI), `48f8bf1` (month-label overlap fix), plus this verification and docs commit.
Toolchain: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05)
Live checks: release binary (`target/release/ammolite`, 14,042,920 bytes at verification time, sha256 prefix `8e737766a8373a1d`), Linux, Xvfb `:99` at `1400x900x24` with no window manager (outer geometry equals inner size), XTest pointer and keyboard input through python-xlib, isolated `AMMOLITE_DATA_DIR` directories per scenario, window title read from `_NET_WM_NAME`, screenshots captured with ffmpeg x11grab (`-draw_mouse 0`) and cropped to the window geometry with PIL. Live scripts and fixtures: `/tmp/opencode/verify10/{harness,seed,round11_fixtures,check_round11,check_tags,check_stats,check_focus,check_strip,shoot_round11}.py`.

This document covers the Sora timer clock face, the weekly task towers, the past-year focus heatmap, and the verification round on top of the tags, Stats, Focus view, and strip navigation branch. The prior branch behaviors were re-exercised on this build: `check_tags.py` 10 / 10 PASS, `check_stats.py` 5 / 5 PASS (legacy migration), `check_strip.py` 23 / 23 PASS, `check_focus.py` 15 / 15 PASS, and screenshots 01 to 39 were refreshed on this build where pixel output changed.

## Automated checks

Run on the branch HEAD after the final docs edits:

| Check | Command | Result |
| :--- | :--- | :--- |
| Formatting | `cargo fmt --check` | clean |
| Unit tests | `cargo test` | 145 passed, 0 failed, 0 ignored (lib tests); 0 in the binary target; 0 doctests |
| Lints | `cargo clippy --all-targets -- -D warnings` | 0 warnings |
| Release build | `cargo build --release` | clean, binary at `target/release/ammolite` (14,042,920 bytes) |
| Windows cross-check | `cargo check --target x86_64-pc-windows-gnu` | clean (compile check only; no Windows executable was built or run) |
| Em dash check | `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` | empty (exit 1; no U+2014 in README, docs including specs and plans, DESIGN, or src) |

Test distribution: `app` 48, `timer` 21, `stats` 12, `model` 9, `ui::stats` 17, `ui::console` 5, `ui::top_strip` 5, `motion` 4, `theme` 4, `ui::dial` 4, `tags` 3, `ui::focus` 3, `ui::ledger` 3, `ui::widgets` 3, `ui::window` 3, `ui::tests` 1. Total grew from 127 on the prior branch head to 145 (+5 in `stats`, +13 in `ui::stats`).

Coverage added or updated by this round:

- Sora font and fixed-width clock cells: `theme::tests::font_helpers_map_to_named_families` (asserts `clock(72.0)` maps to the `clock` family at size 72) and `ui::widgets::tests::tabular_clock_cells_keep_clock_width_stable` (renders `11:11` and `04:47` in `TabularClock`, checks equal total width, five cells, and fit at widths 10000, 100, and 250).
- Pure aggregation in `src/stats.rs`: `range_labels_and_adjacent_wrap`, `range_days_resolves_local_calendar_days`, `summarize_today_sessions_and_overlap`, `summarize_seven_days_and_all_time`, `ties_sort_by_tag_label_and_untagged_last`, `old_state_with_only_day_log_has_no_rows`, `last_seven_days_lists_oldest_to_today_with_zeros`, `heat_level_scales_quarters_and_handles_zero_max`, `past_year_heatmap_spans_53_monday_first_weeks_through_today`, `weekly_towers_stack_task_labels_older_focus_and_totals`, `weekly_towers_merge_labels_tie_break_and_ignore_zero_sessions`, `stack_heights_apportions_exact_pixels_with_one_px_floor`.
- Stats UI helpers in `src/ui/stats.rs`: `bar_height_scales_zero_to_twenty_eight_with_four_px_floor`, `session_count_label_pluralizes`, `bucket_label_distinguishes_untagged_tag_from_untagged_bucket`, `notes_lists_empty_overlap_and_legacy_reasons_in_order`, `tower_color_cycle_pairs_meet_aa_and_fills_stay_distinct`, `tower_width_clamps_to_slot_fraction`, `tower_label_fits_requires_height_and_own_tower_width`, `truncate_legend_label_keeps_24_chars_then_ellipsis`, `tower_tooltip_and_a11y_join_day_and_segments`, `empty_week_note_only_when_all_days_zero`, `tower_plot_height_scales_rounds_and_floors_at_3`, `heat_layout_fits_53_weeks_at_320_390_560`, `heat_fill_levels_are_distinct_in_both_themes`, `active_days_label_pluralizes_days_and_formats_total`, `heatmap_a11y_label_pluralizes_days`, `month_labels_shift_to_avoid_overlap_and_stay_inside_grid`, `heat_cell_at_resolves_present_cells_only`.
- Prior app, timer, tags, model, motion, and view tests remain unchanged and passing: 127 tests from the tags/Stats/Focus round plus 18 new tests above.

## Timer clock font: Sora SemiBold

The owner reviewed contact sheets after the first verified branch and picked Sora SemiBold as the two timer clock faces. Implemented in commit `15f4355`; the 2026-12-18 tags/Stats/Focus spec carries the written amendment.

| Item | Evidence |
| :--- | :--- |
| Font and license | `assets/fonts/Sora-SemiBold.ttf` (static SemiBold, weight 600, no variable axis, 46,216 bytes) under SIL OFL 1.1 with `assets/fonts/OFL-Sora.txt`. The prior timer font and its license file were removed in the same commit. |
| Scope | Only the two large clocks: Main dial clock and Focus view clock. `theme::clock(size)` returns family `"clock"` registered as `"clock-semibold"` with the sans fallback (`src/theme.rs`). Spline Sans Mono stays on the Stats big total, tag durations, 7-day day numbers, task logged time, `Focus today` duration, countdown value, and save path; Instrument Sans stays on all prose and labels. |
| Stable width | Sora digits are proportional, so `ui::widgets::TabularClock` centers each digit in a fixed-width cell sized to the widest digit 0 through 9 and lays out the colon at natural width. `fit_clock_size` / `clock_width` measure that same tabular width for auto-shrink. Main dial starts at 72 px (min 20), Focus clock starts at 112 px (min 36). The clock never animates or rolls. |
| Live tick check | `check_round11.py` clock group, 11 / 11 PASS: Main idle `25:00`; running ticks change text (`24:59` to `24:58`), retain four digit glyphs plus colon, and keep digit cell positions within 0.5 px with total width stable at 172 px; Focus running clock reads `24:57`, Focus idle reads `25:00`, four digit cells with maximum shift 1.0 px, fitted width stable. |
| Visual check | Screenshots 02, 03, 05, 07, 08, 09, 17, 25 to 39 show the Sora clock in light and dark at 430 x 760, 600 x 720, 1000 x 720, and 360 x 520; 09 and 35 show auto-shrink at the minimum width; 31 to 34, 38, 39 show the Focus clock idle, running, paused, due, wide, and empty. |

## Live click-through: weekly towers, past year heatmap, and Stats integration

Main live suite: `check_round11.py` 106 / 106 PASS on the release build. Raw output: `/tmp/opencode/verify10/out11-round11.txt`. Fixture: `/tmp/opencode/verify10/round11_fixtures.py` (multi-day, multi-task sessions with overlapping tags, done task sessions, duplicate task titles, missing task ids, `None` task id, zero-second session, legacy `day_log` remainders, today's sessions exceeding `day_log`, an out-of-window `day_log` day, and separate empty-week, empty-year, legacy-only, and many-label fixtures).

Rich fixture towers (last 7 local days ending 2026-12-19): day totals `[3600, 1500, 2400, 0, 2100, 2850]` over days 13 to 19, with day 15 zero, giving scaled tower heights `[0, 132, 55, 88, 0, 77, 105]` against the 132 px plot. Weekly legend totals: Write spec 45m, Read docs 40m, Review PR 40m, Plan week 20m, No task 15m, Shared 15m, Deleted task 9m, Older focus 23m. Rich fixture heatmap: 11 active days, total 20700 s (`5h 45m · 11 active days`); the out-of-window day with 99999 s is excluded from total, active count, and maximum. Today's heatmap cell reads 2000 s (`2026-12-19 · 33m`).

### Weekly towers

| Element | Action | Observed |
| :--- | :--- | :--- |
| Block order and baseline | Open Stats at 600 x 900, read screenshot 40 and live pixels | `Weekly towers` sits below the existing compact `Last 7 days` bars and above `Past year`. Baseline is a 1 px `line` rule at y 536, spanning the content width; day numbers 13 to 19 render below under each slot in mono Medium 12 (today `ink`, others `ink_muted`). A day with zero focus (`15`) draws no tower and keeps its day number. |
| Tower geometry and heights | Measure rendered towers in the 600 px fixture | Seven equal slots; tower width is `(slot * 0.62).clamp(28, 46)` px centered in each slot; tower heights measured `[0, 132, 55, 88, 0, 77, 105]`, matching `max(3, round(132 * day_total / max_total))`. Locked by `tower_width_clamps_to_slot_fraction`, `tower_plot_height_scales_rounds_and_floors_at_3`, `stack_heights_apportions_exact_pixels_with_one_px_floor`. |
| Stack order and task fills | Sample segment pixels in the fixture and dark theme | Segments stack bottom-up in weekly legend order with no gaps, square corners. Live pixel colors match the 6-color cycle: Write spec `accent` (201, 69, 24), Review PR `ink` (30, 28, 24), Read docs `rest` (88, 107, 84), Plan week `ink_muted` (107, 101, 88), `accent` blended 50% toward `rest` (145, 88, 54), `rest` blended 50% toward `ink` (59, 68, 54); today's stack samples `(accent, ink, accent-rest blend, accent)`. Grouping follows the task's current title; duplicate titles merge, missing ids merge under `Deleted task`, `None` merges under `No task`, and the zero-second session produces no segment (`weekly_towers_*` tests). Today's sessions total 2850 s over `day_log` 2000 s, so the tower shows the sessions honestly and adds no `Older focus` remainder. Locked by `tower_color_cycle_pairs_meet_aa_and_fills_stay_distinct`. |
| `Older focus` remainder and hatching | Inspect columns for days -5 and -4, and the legacy-only fixture; count hatch pixels | `Older focus` sits on top with `line` fill, 1 px `ink_muted` diagonal hatch lines clipped to the segment at 5 px spacing, and `ink` text. Hatch pixels appear only on `Older focus` segments (520 line-like and 302 dark hatch samples on the rich fixture; zero hatch samples on solid task fills); legacy-only fixture draws one maximal 132 px hatched tower. Locked by `weekly_towers_stack_task_labels_older_focus_and_totals`. |
| Inline duration labels | OCR tower interiors in the rich fixture and inspect short segments | Only durations appear inside towers (`15m`, `15m`, `25m`, `40m`, `30m`, `7m`, `20m`, `15m` recognized across segments; no task names). Labels are Spline Sans Mono Medium 10.5 in the paired segment text color, drawn only when the segment is at least 13 px tall and the galley width is at most tower width minus 4 px; short segments and segments too narrow at the current width omit the label while keeping the exact value in hover, AccessKit, and the legend. Locked by `tower_label_fits_requires_height_and_own_tower_width`. |
| Legend order, totals, swatches | Read screenshot 40, pixel swatches, and live OCR | Order follows weekly total descending, ties by label ascending, with `Older focus` last: Write spec 45m, Read docs 40m, Review PR 40m, Plan week 20m, No task 15m, Shared 15m, Deleted task 9m, Older focus 23m. `No task` and `Deleted task` are first-class labels in that ordering. Swatches are 10 x 10 px rounded-2 blocks in the same 6-color cycle, and the `Older focus` swatch carries the same hatch. Weekly totals render in mono Medium 11.5 `ink_muted`. |
| Legend wrapping, truncation, cycle wrap | Many-labels fixture (screenshot 50) and long-title fixture | More than 6 task labels wrap across legend rows and repeat the 6-color cycle from index 6 (`towers/six-color-cycle-wraps`). Labels longer than 24 characters truncate to 24 characters plus `…` in the visible legend while the full title stays in hover text and AccessKit (`truncate_legend_label_keeps_24_chars_then_ellipsis`, screenshot 50). |
| Hover and AccessKit | Hover column 1 (14th), column 5 zero day (17th), leave the chart, check tests | Tooltip for 2026-12-14 shows `2026-12-14 · 1h 00m`, then `Write spec 30m`, `Review PR 15m`, `Older focus 15m` in stack order; the zero day shows `2026-12-17 · 0m` with no task lines and a compact tooltip; tooltip disappears on leave. AccessKit label uses the same content joined by ` · ` (`tower_day_tooltip_and_a11y_join_day_and_segments`). The chart is hover only and not a Tab stop. |
| Empty week | Fresh state, 600 x 900 (screenshot 48) | Baseline and day numbers 13 to 19 still draw; `No focus time in the last 7 days.` appears in muted Instrument Sans Medium 12.5; no legend swatches render (`empty_week_note_only_when_all_days_zero`). |
| Legacy-only fixture | `day_log` seeded on day -1 with no sessions (screenshot 49) | Single `Older focus` tower at maximal 132 px with full hatching and inline duration; legend contains only `Older focus 30m` with its hatched swatch; tooltip reads `2026-12-18 · 30m` plus `Older focus 30m`. |
| Dark theme | Seeded dark fixture (screenshots 41, 44) | Tower segment and legend swatch samples match the dark palette tokens: accent (226, 106, 54), rest (143, 164, 135), ink (242, 236, 223), ink_muted (167, 158, 142), accent-rest blend (185, 135, 95), rest-ink blend (193, 200, 179); legend order and totals unchanged. |

### Past year heatmap

| Element | Action | Observed |
| :--- | :--- | :--- |
| Title, summary, and window math | Read screenshot 40 and fixture state | `Past year` on the left, `5h 45m · 11 active days` on the right. Live aggregation matches fixture math: 11 active days, 20700 s, 53 Monday-first week columns ending with the week containing today (2026-12-19), cells after today absent. The out-of-window `day_log` entry (99999 s, 380 days back) is excluded. Locked by `past_year_heatmap_spans_53_monday_first_weeks_through_today`, `heat_level_scales_quarters_and_handles_zero_max`, `active_days_label_pluralizes_days_and_formats_total`, `heatmap_a11y_label_pluralizes_days`. |
| Grid geometry and breakpoints | Measure rendered grids at 600, 430, 360, and 1000 widths | 600 x 900 and 1000 x 900 (content 560 px): weekday labels shown, `grid_left = 30` from content left, gap 2 px, cell `(530 - 2 * 52) / 53 = 8.0377` px. 430 x 760 (content 390 px): weekdays shown (`Mon`, `Wed`, `Fri`), grid left offset 30 px, gap 1 px, cell 5.8113 px, pitch 6.8113 px, grid edges inside the window (screenshot 45). 360 x 520 (content 320 px): weekday labels hidden, grid left offset 0, gap 1 px, cell 5.0566 px, pitch 6.0566 px, grid edges inside the window (screenshot 47). 1000 x 900 (screenshot 51) centers the 560 px column with equal side margins. Locked by `heat_layout_fits_53_weeks_at_320_390_560`. |
| Levels and fills | Compare every expected present cell against rendered pixels in light and dark fixtures | Five distinct fills in both themes. Light: level 0 `line` #D8D0C2, level 1 `bg.lerp_to_gamma(accent, 0.28)` #E7BEAB, level 2 t = 0.50 #DE997E, level 3 t = 0.74 #D4714D, level 4 `accent` #C94518. Dark: level 0 #35302A, level 1 #502D1C, level 2 #7D4024, level 3 #AD542D, level 4 #E26A36. Every expected cell matches its computed level; all five levels appear in the rich fixture; future cells after today are absent (background pixels) in 600, 430, 360, 1000, and dark runs; out-of-window history does not affect levels. Locked by `heat_fill_levels_are_distinct_in_both_themes` and `heat_cell_at_resolves_present_cells_only`. |
| Month labels | OCR month row at 600, 430, and 360 widths; live owner check of gaps | Month abbreviations appear in chronological order with no duplicate month label and at least 8 px of clear gap between adjacent labels in the rich fixture (15 gaps measured); late-year crowding drops or shifts labels via `next_month_label_x` so labels never overlap or pass the grid edge. Locked by `month_labels_shift_to_avoid_overlap_and_stay_inside_grid` (commit `48f8bf1`). |
| Weekday labels | OCR at 600, 430, 1000; verify hidden at 360 | `Mon`, `Wed`, `Fri` render in Instrument Sans Medium 9.5 `ink_muted`, right-aligned 6 px left of the grid when content width is at least 360 px; hidden at 360 x 520 so cells stay larger. |
| Hover caption | Hover today's cell, a zero present cell, a grid gap, and a future area | Today shows `2026-12-19 · 33m` right-aligned below the grid near the lower right in mono Medium 11 `ink`; the first present zero day shows `YYYY-MM-DD · 0m`; hovering a cell gap or future area shows no caption. Hover is tracked by one interactive rect over the grid; no per-cell widgets and no Tab stop. |
| Caption and legend | Read lower caption row and sample swatches | Left: `Less`, five 8 x 8 px rounded-2 swatches for levels 0 through 4 in order, then `More`, in Instrument Sans Medium 11 `ink_muted`. Right: hover caption when a present cell is hovered, empty otherwise. |
| Empty year | Fresh empty state (screenshot 48) | All 53 x 7 present cells use level 0, cells after today absent, summary `0m · 0 active days`, `Less` / `More` legend still visible, no extra note. |
| Legacy-only data | `day_log` only, no sessions (screenshot 49) | Heatmap reads `day_log` directly: summary `1h 20m · 4 active days`, total 4800 s, four active days; cells match day-log-only expectations including days with no recorded sessions. |
| Dark theme | Seeded dark fixture (screenshots 41, 44) | All expected cells match the dark level fills, summary matches, hover caption reads `2026-12-19 · 33m`, and all five levels appear. |

### Layout, keyboard, theme, and regression

| Check | Action | Observed |
| :--- | :--- | :--- |
| Range tabs stay independent of both charts | Change Today -> 7 days -> All time and pixel-diff the Stats top section and chart regions | Total and session count change (`45m` / `3 sessions` -> `1h 36m` / `6 sessions` -> `2h 36m` / `7 sessions`) while the compact 7-day bars, weekly towers, and heatmap regions are pixel-identical across ranges (`stats/range-tabs-leave-towers-heatmap-fixed`: no diff for 7 days or All time). Both charts always cover their fixed windows. |
| Stats keyboard cycle unchanged | `Tab`, `Shift+Tab`, `Right`, `Left`, `Enter`, `Esc`, `Back`, open/close/reopen | `StatsBack` -> range track wraps; Tab from `Back` reaches the range track; Right changes range; Enter/Space advances range; Back click returns to Main focusing `StatsNav`; `Esc` returns to Main focusing `StatsNav`; reopening Stats keeps the chosen transient range and focuses `Back`; opening Stats differs from Main. Charts add no Tab stops. Locked by `stats_keys_cycle_ranges_and_close` and live `stats/keys-*` (6 / 6). |
| Widths and overflow | 360 x 520, 430 x 760, 600 x 900, 1000 x 900 in light and dark | Screenshots 40 to 51: no horizontal overflow or clipping; at 430 the Stats column scrolls to towers, legend, and heatmap (44, 45); at 360 the towers and legend and heatmap fit with weekday labels hidden (46, 47); at 600 and 1000 all Stats blocks fit in one column with 560 px cap (40, 41, 51). |
| Tab strip and other views | Re-run `check_strip.py` and `check_focus.py` on this build | `check_strip.py` 23 / 23 PASS across 360, 430, 599, 600, 1000; `check_focus.py` 15 / 15 PASS (Sora Focus clock idle/running/paused/due/empty, picker, skip break, countdown, Flowtime). |
| Tags and legacy migration | Re-run `check_tags.py` and `check_stats.py` on this build | `check_tags.py` 10 / 10 PASS (mixed-case tags, Unicode tag, punctuation rules, 5-tag cap, 24-char cap, tag-only no-op, replace, row display, save/reload); `check_stats.py` 5 / 5 PASS (old state file without tags/sessions loads with no `.bak`, session records tags snapshot, legacy `day_log` stays in totals). |
| Prior branches | Full `cargo test` | All 127 prior tests plus 18 new tests pass; no palette tokens or schema fields added; `STATE_VERSION` stays 1. |

Live limitation note: `check_focus.py` expects two recorded sessions when it stops after a short wait; if the synthetic stop lands before one second has elapsed, no session is credited by design and that check can flake. It passed 15 / 15 on rerun; no app change was made for it.

## Layout and visual checks

Screenshots are in `docs/screenshots/`, captured from the release build with a clean window crop (1400 x 900 display, pointer hidden). Pixel sizes verified with PIL. Screenshots 01 to 39 were refreshed on this build where output changed (13, 14, 15, 21, and 24 were byte-identical and left unchanged); screenshots 40 to 51 are new.

| File | Size and theme | Scenario |
| :--- | :--- | :--- |
| `01-empty-light.png` | 430 x 760 light | Empty state with refreshed two-row strip, disabled composer, idle dial, empty ledger copy |
| `02-tasks-light.png` | 430 x 760 light | Tasks with composer, done fold open, change-task tooltip, and Sora dial |
| `03-pomodoro-running-light.png` | 430 x 760 light | Pomodoro running with collapsed mode track and Sora dial |
| `04-break-auto-light.png` | 430 x 760 light | Break auto-started after work completion with notice |
| `05-flowtime-due-light.png` | 430 x 760 light | Flowtime with `Break is due` and `Take a break` |
| `06-countdown-finished-light.png` | 430 x 760 light | Countdown finished and logged, idle |
| `07-dark-running.png` | 430 x 760 dark | Dark theme running with Sora dial |
| `08-wide-light.png` | 1000 x 720 light | Wide two-column layout, one-row strip, tag rows on open and done rows |
| `09-min-dark.png` | 360 x 520 dark | Minimum size dark, two-row strip, countdown stepper, shrunk Sora dial |
| `10-recovery-banner.png` | 430 x 760 light | Recovery banner after corrupt state |
| `11-save-error-banner.png` | 430 x 760 light | Save error banner with OS message while timer runs |
| `12-unicode-wrap-light.png` | 430 x 760 light | Long mixed-script title wrapping |
| `13-settings-light.png` | 430 x 760 light | Settings view light, Back focused |
| `14-settings-dark-reduced.png` | 430 x 760 dark | Settings Dark and Reduced selected |
| `15-settings-wide.png` | 1000 x 720 light | Settings centered at 560 px under one-row strip |
| `16-composer-typing.png` | 430 x 760 light | Composer typing, Add enabled in accent |
| `17-composer-hover.png` | 430 x 760 light | Composer hover state over the Sora dial |
| `18-composer-focused.png` | 430 x 760 light | Empty composer focused with 2 px accent ring |
| `19-window-close-hover.png` | 430 x 760 light | Close button hover: danger fill, on-accent glyph |
| `20-window-close-pressed.png` | 430 x 760 light | Close button pressed: deeper fill, glyph shifted down |
| `21-settings-copied.png` | 430 x 760 light | Settings Copy path after activation: `Copied` label, focus ring |
| `22-tags-light.png` | 430 x 760 light | Tag rows in light theme with Done fold open (`#work #deep`, `#reading`, `#کار`, Done `Plan week` with `#work`) |
| `23-tags-dark.png` | 430 x 760 dark | Tag rows in dark theme with Done fold open |
| `24-inline-edit-tags.png` | 430 x 760 light | Inline edit composing `Write spec #work #deep` over tag rows |
| `25-stats-today-light.png` | 430 x 760 light | Stats Today: `45m`, `3 sessions`, compact 7-day bars, weekly towers with duration labels, legend, and past-year heatmap header and grid |
| `26-stats-7days-light.png` | 430 x 760 light | Stats 7 days: `1h 36m`, `6 sessions`, compact bars, weekly towers, legend, heatmap top (tag rows below the fold at 430 x 760) |
| `27-stats-alltime-light.png` | 430 x 760 light | Stats All time: `2h 36m`, `7 sessions`, compact bars, weekly towers, legend, heatmap top |
| `28-stats-legacy-light.png` | 430 x 760 light | Legacy-only Stats: `30m`, `0 sessions`, single `Older focus 40m` hatched tower, heatmap `40m · 2 active days` |
| `29-stats-overlap-untagged-dark.png` | 430 x 760 dark | Stats 7 days dark: weekly towers with dark fills, legend, heatmap; `#untagged` row and overlap note are below the fold at 430 x 760 and were verified live in `check_stats` |
| `30-stats-empty-light.png` | 430 x 760 light | Empty Stats: `0m`, `0 sessions`, `No focus time in the last 7 days.`, all-zero heatmap `0m · 0 active days` |
| `31-focus-idle-light.png` | 430 x 760 light | Focus idle: Sora `25:00`, `Pomodoro · Ready`, Start, idle picker |
| `32-focus-running-light.png` | 430 x 760 light | Focus running: `24:59`, `Pomodoro · Focus`, bound task, Pause and Stop |
| `33-focus-paused-dark.png` | 430 x 760 dark | Focus paused dark: `23:25`, `Paused`, bound task, Resume and Stop |
| `34-focus-due-light.png` | 430 x 760 light | Focus Flowtime break due: `26:05`, `Break is due`, bound task, `You have been at it 25m.`, `Take a break` |
| `35-focus-min-light.png` | 360 x 520 light | Focus at minimum size with 4 open tasks, picker scrolling, Sora clock fitted |
| `36-strip-600-light.png` | 600 x 720 light | One-row strip at 600 px with Stats focused and all three nav buttons visible |
| `37-stats-wide-light.png` | 1000 x 720 light | Stats centered at 560 px with `45m`, compact bars, weekly towers, legend, and heatmap |
| `38-focus-wide-light.png` | 1000 x 720 light | Focus running wide: `23:27`, Pause focused, Stop |
| `39-focus-empty-light.png` | 430 x 760 light | Focus idle with no open tasks: empty picker copy and disabled Start |
| `40-stats-towers-heatmap-light.png` | 600 x 900 light | Full Stats page with rich fixture: weekly towers, 8-item legend, heatmap with month labels, weekdays, summary, and `Less` / `More` legend |
| `41-stats-towers-heatmap-dark.png` | 600 x 900 dark | Full Stats page dark with rich fixture |
| `42-stats-tower-hover-light.png` | 600 x 900 light | Tower hover on column 1: `2026-12-14 · 1h 00m` with Write spec 30m, Review PR 15m, Older focus 15m |
| `43-stats-heatmap-hover-light.png` | 600 x 900 light | Heatmap hover on today: `2026-12-19 · 33m` caption at lower right |
| `44-stats-towers-heatmap-430-dark.png` | 430 x 760 dark | Dark Stats scrolled to weekly towers and heatmap at 430 width |
| `45-stats-towers-heatmap-430-light.png` | 430 x 760 light | Light Stats scrolled to weekly towers and heatmap at 430 width |
| `46-stats-towers-360-light.png` | 360 x 520 light | Weekly towers and legend at minimum width, scrolled |
| `47-stats-heatmap-360-light.png` | 360 x 520 light | Past-year heatmap at minimum width with weekday labels hidden |
| `48-stats-empty-week-600-light.png` | 600 x 900 light | Empty week note with no tower legend and all-zero heatmap `0m · 0 active days` |
| `49-stats-legacy-hatch-600-light.png` | 600 x 900 light | Legacy-only `Older focus` maximal hatched tower and day-log-only heatmap levels |
| `50-stats-many-labels-600-light.png` | 600 x 900 light | Eight task labels wrapping the legend, 6-color cycle repeat, and a 24-character truncated title with `…` |
| `51-stats-towers-heatmap-wide-light.png` | 1000 x 900 light | Centered 560 px Stats column with towers, legend, and full heatmap including weekday labels |

Additional live captures kept outside the repo in `/tmp/opencode/verify10/shots` and `/tmp/opencode/verify10/final-shots`: round 11 captures of every range, hover, empty, legacy, many-label, dark, and layout scenario, plus prior tags, migration, Focus, and strip captures.

## Live limitations

- Xvfb has no window manager: real dragging, double-click maximize, minimize/restore visuals, and `BeginResize` edge drags need a desktop check. Borderless hints and window buttons were exercised (Minimize and Maximize left the process alive; Close exited), and synthetic resizes covered 360 x 520 through 1000 x 900.
- No cursor image capture under Xvfb; cursor choices are verified in source and tests.
- No screen-reader bridge under Xvfb; AccessKit roles, labels, enabled/selected states for rows, tags, Stats bars, tower columns, heatmap grid, Focus clock, picker, nav, and window buttons are verified in source and unit tests, not a full screen-reader pass.
- Clipboard paste used a Python Xlib selection owner because `xclip`/`xsel` are not installed.
- Windows was compile-checked only (`cargo check --target x86_64-pc-windows-gnu`); no Windows executable was built or run.
- Scrollbars are intentionally hidden, so there is no persistent scroll position indicator; wheel and focus reveal still scroll (seen in screenshots 44 to 47 and live scroll checks).
- Sora digits are proportional and centered in fixed-width cells sized to the widest digit; this keeps tick widths stable but is not SF Pro or glyph-outline rounding. No digit roll or clock animation is implemented.
- The Sora override is limited to the Main dial and Focus view clocks; Spline Sans Mono stays on all other numeric readouts, including tower inline durations and heatmap hover captions.
- Weekly towers use each task's current title; renaming relabels earlier sessions, duplicate titles merge, missing ids merge under `Deleted task`, and `No task` is separate. More than 6 distinct labels in a week repeat the 6-color cycle. No breakdown table, task names inside towers, zoom, or pan exists; inline labels are omitted for segments shorter than 13 px or wider than their tower minus 4 px, with exact values remaining in hover, AccessKit, and the legend.
- Legend labels longer than 24 characters truncate with `…` in the visible legend; the full title is in hover text and AccessKit.
- The Stats range resets to `Today` on launch and never changes the 7-day tower window or the trailing 53-week heatmap. Heatmap cells are hover/AccessKit only, not clickable or Tab stops; month labels shift or drop to avoid overlap at narrow widths; the grid cells are about 5 px at 320 px content width and weekday labels are hidden below 360 px content width.
- No new palette tokens were added; tower blends and heatmap levels use existing tokens. Chart baselines and hairlines reuse the decorative `line` token, same as the compact 7-day chart.

## Contrast audit

Thresholds: 4.5:1 for normal text and 3:1 for large text and non-text UI indicators (WCAG 2.2 AA). Existing token pairs and interactive state mixes are unchanged from the prior branch and remain locked by theme, widget-state, and window-glyph tests. Chart data fills (heatmap cells and tower segments) are exempt from the 3:1 non-text rule against `bg` per the approved design: they must be visually distinct in both themes and are backed by text equivalents (inline tower durations, hover text, legend totals, and AccessKit labels).

| Pair (foreground on background) | Light | Dark | Result |
| :--- | ---: | ---: | :--- |
| Ink on background (titles, clock digits, tag labels, active text) | 14.59 | 15.48 | Pass |
| Ink on surface (selected picker row, typed composer text) | 15.90 | 14.11 | Pass |
| Muted on background (tag line, Stats notes and chart labels, state line, bound task, hints, inactive day numbers) | 4.96 | 6.88 | Pass |
| Muted on surface (selected picker secondary text, disabled controls) | 5.41 | 6.27 | Pass |
| Rest on background (break label, `Break is due`, `Take a break` text button, due prompt) | 4.94 | 6.79 | Pass |
| Rest on surface (break status on surface) | 5.38 | 6.19 | Pass |
| On accent on accent (enabled Start/Pause/Resume) | 4.61 | 5.51 | Pass |
| Background on ink (active Stats range segment, active mode segment) | 14.59 | 15.48 | Pass |
| Accent on background (focus ring, non-text) | 4.14 | 5.51 | Pass (non-text, at least 3:1) |
| Accent on surface (picker focus ring, non-text) | 4.51 | 5.02 | Pass (non-text, at least 3:1) |
| On rest on rest (break segment) | 5.28 | 6.79 | Pass |
| Danger on background (error banner, delete hover) | 6.49 | 7.29 | Pass |
| Tower 1: `on_accent` on `accent` | 4.61 | 5.51 | Pass |
| Tower 2: `on_rest` on `rest` | 5.28 | 6.79 | Pass |
| Tower 3: `bg` on `ink` | 14.59 | 15.48 | Pass |
| Tower 4: `bg` on `ink_muted` | 4.96 | 6.88 | Pass |
| Tower 5: `bg` on `accent` blended 50% toward `rest` (#915836 / #B9875F) | 4.93 | 5.81 | Pass |
| Tower 6: `bg` on `rest` blended 50% toward `ink` (#3B4436 / #C1C8B3) | 8.72 | 10.57 | Pass |
| `Older focus` text `ink` on `line` | 11.11 | 11.10 | Pass |
| Hatch lines `ink_muted` on `line` (non-text boundary) | 3.78 | 4.93 | Pass (at least 3:1) |
| Decorative hairline / chart baseline `line` on `bg` | 1.31 | 1.39 | Exempt decorative rule, not a data carrier |
| Heatmap level 0 `line` on `bg` | 1.31 | 1.39 | Data fill, distinct from levels 1 to 4 and backed by caption and hover |
| Heatmap level 1 blend #E7BEAB / #502D1C on `bg` | 1.46 | 1.50 | Data fill, distinct and backed by hover, summary, AccessKit |
| Heatmap level 2 blend #DE997E / #7D4024 on `bg` | 2.01 | 2.28 | Data fill, distinct and backed by hover, summary, AccessKit |
| Heatmap level 3 blend #D4714D / #AD542D on `bg` | 2.87 | 3.54 | Data fill, distinct and backed by hover, summary, AccessKit |
| Heatmap level 4 `accent` on `bg` | 4.14 | 5.51 | Data fill, distinct and backed by hover, summary, AccessKit |

All six tower fills are pairwise distinct in both themes, all five heatmap fills are pairwise distinct in both themes, and all six tower text pairings pass 4.5:1 in both themes (`tower_color_cycle_pairs_meet_aa_and_fills_stay_distinct`, `heat_fill_levels_are_distinct_in_both_themes`). Every text pairing in the new charts uses at least 4.5:1. Focus rings, selected states, controls, and hatch lines exceed 3:1; the hairline baseline is the same decorative `line` token as the compact 7-day chart and carries no data by itself.

## Whole-branch review

Review target: `8e1f023..HEAD` on `feat/tags-stats-focus` against `docs/superpowers/specs/2026-12-19-ammolite-sora-towers-heatmap-design.md` and integration with prior branch `118adf9..8d010b9`.

Fresh-context subagent runs were dispatched for this review, but the provider free-usage limit stopped both before they returned a verdict. The review was therefore completed inline in a separate pass over the full diff, spec, plan, source, tests, docs, and static checks.

Verdict: Ready to merge.

- Critical: 0.
- Important: 0.
- Minor (resolved): the design spec wrote `.lerp` shorthand for the tower blend fills and heatmap levels while the approved plan and implementation use `Color32::lerp_to_gamma`. The implementation follows the approved plan and the recorded contrast audit; a dated interpolation-helper amendment was added to the spec so design, plan, and code agree. No code change was needed.
- Declined to judge: real desktop window manager drag/maximize/minimize visuals, real Windows runtime behavior (compile check only), real screen reader output, and subjective visual taste beyond the verified geometry, contrast, copy, and screenshots.

Static gate rerun on the reviewed HEAD: `cargo fmt --check` clean; `cargo test` 145 passed, 0 failed, 0 ignored, 0 doctests; `cargo clippy --all-targets -- -D warnings` 0 warnings; em dash grep empty (exit 1); `git diff --check 8e1f023..HEAD` clean. No source fixes were required by the review.

## Antislop Delivery Gate

Mode: DURING, run before delivery against the branch diff, live checks, and refreshed docs. Every item below is PASS. No FAIL items.

### Block 1: Hard Gate (all answers must be no)

- R-02 PASS: no em dash (U+2014) in UI copy, `README.md`, `docs/` (including specs and plans), `DESIGN.md`, or `src/`; verified with `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` returning empty. New copy uses hyphens, colons, commas, and middle dots (`·`) for captions and separators.
- R-03 PASS: no horizontal overflow or clipped text at 360 x 520, 430 x 760, 600 x 720, 600 x 900, or 1000 x 900/720 in light or dark; screenshots 01 to 51. Weekly towers and heatmap fit at 320 px content width (360 window) with weekday labels hidden; legend wraps; long labels truncate at 24 characters plus `…`; month labels shift or drop to prevent overlap; Stats column stays capped at 560 px at wide widths. All targets stay at least 44 px; the charts are hover/AccessKit surfaces, not pointer controls.
- R-17 PASS: every displayed number comes from real state: timer clock, `Focus today`, task logged times, `day_log` totals, session counts, tag durations, 7-day bars, tower heights and inline durations, legend weekly totals, heatmap total, active-day count, level fills, and hover captions. No invented or marketing statistics appear; fixtures are sample task data, and computed figures are locked by tests and live math checks (20700 s / 11 active days; tower heights `[0,132,55,88,0,77,105]`; legend totals sum to 12450 s).
- R-18 PASS: no testimonials, avatars, names, job titles, or reviews anywhere in the app, README, or docs.
- R-23 PASS: no invented logo, icon, photo, illustration, or avatar. The wordmark is plain text `Ammolite`; fonts are open-licensed OFL families with license files (Instrument Sans, Spline Sans Mono, Sora); painted marks are functional controls or data marks (window glyphs, plus, delete `×`, stepper `−`/`+`, checkbox, disclosure triangle, bars, towers, hatches, heatmap cells).
- R-24 PASS: single-window app; no navbar, links, or routes. In-window Stats, Focus, and Settings views open from the top strip or shortcuts and close with `Back`/`Esc`; the new charts add no navigation.
- R-25 PASS: contrast audit above; all text pairings meet at least 4.5:1, including inline tower durations on all six paired fills, `Older focus` text, and chart labels in both themes; focus rings, controls, and hatch lines exceed 3:1; data fills are distinct in both themes and backed by text; chart baselines reuse the documented decorative hairline token. Locked by theme, widget, tower, and heatmap tests.
- R-26 PASS: every interactive element works: composer and inline edit tags, row selection, checkbox, done fold, delete, mode track, stepper, primary, secondary, `Take a break`, strip nav, Back, range track, Focus picker rows, Focus buttons, Settings controls, banners, and window buttons. Charts are deliberately hover-only by approved design and their column/grid labels are exposed through AccessKit; empty-week caption and `Less` / `More` legend are informational. No dead controls and no TODO/FIXME stubs in `src/`.
- R-27 PASS: empty states cover the ledger (01, 39), Stats totals and tag rows (30, 29), empty week towers (`No focus time in the last 7 days.`, 48), empty year heatmap (`0m · 0 active days`, 48), and Focus picker (39); recovery banner (10), save error banner (11), disabled Add and Start states, focus, hover, pressed, selected, done, locked, break, paused, legacy-only, and dark states were exercised live or by test.
- R-28 PASS: no FAQ exists.
- R-32 PASS: full keyboard operation: Tab and Shift+Tab order and wrap in Main, Stats, Focus, and Settings with a visible 2 px accent ring; Enter/Space activation; arrows for selection, stepping, and range switching; `Esc` back to neutral or to Main focusing the owning strip button; letter shortcuts (`A`, `F`, `E`, `D`, `S`, `B`, `T`, `1/2/3`); composer and inline edit keys; picker keys. Stats cycle remains `Back` -> range track with no chart stops. Locked by `tab_cycle_matches_focus_order_and_filters_conditions`, `stats_keys_cycle_ranges_and_close`, live `stats/keys-*` (6 / 6), `focus_view_picker_keys_start_pause_stop_and_cycle`, `strip_nav_buttons_open_stats_and_focus_with_keys`, `f_key_opens_focus_only_from_main_neutral`, and `settings_keys_select_toggle_copy_and_persist`. Window buttons remain the documented pointer/AccessKit exception with OS window shortcuts as the keyboard path.
- R-33 PASS: all UI and behavior are written in `src/`; no external script or runtime style patching; fonts are embedded at compile time; no network use. Live and screenshot scripts live only in `/tmp/opencode` and are not runtime dependencies.
- R-34 PASS: light and dark themes both exercised for the new charts: light in 01 to 06, 08, 10 to 13, 15 to 32, 34 to 37, 39 to 43, 45 to 51; dark in 07, 09, 14, 23, 29, 33, 41, 44; tower and heatmap fills, legend labels, summaries, hover captions, and layouts pass live and unit checks in both themes.
- R-35 PASS: release binary built and run; click-through tables record every changed element with live state, saved JSON, screenshots, or test evidence; `check_round11` 106/106, `check_tags` 10/10, `check_stats` 5/5, `check_strip` 23/23, `check_focus` 15/15 (159 live checks); 145 tests pass, clippy clean, fmt clean, Windows cross-check compiles (compile check only).
- R-36 PASS: no security, compliance, performance, or customer claims appear in the app or README; only measured facts are recorded, and unverified platform behavior (window manager, screen reader, Windows runtime) is marked as a limitation.
- R-37 PASS: `DESIGN.md` declares direction, brief, semantic tension, and dials `Dial: ENERGY 2 / RHYTHM 2 / MOTION 2` with references and translation table; both the tags/Stats/Focus spec (with Sora amendment) and the Sora/towers/heatmap spec were approved before implementation.
- R-38 PASS: no fabricated testimonials, features, statistics, ghost links, or team content; task titles and fixtures are sample user data, not claims, and all displayed figures are computed from fixture `day_log` and `sessions`.
- R-39 PASS: native desktop controls use egui and AccessKit `widget_info`: nav buttons are labelled text buttons with hover underline and focus rings; Stats segments report radio role and selected state; task rows include tags in their labels; Stats bars expose `YYYY-MM-DD · <duration>`; tower columns expose the day total plus per-segment `{label} {duration}` entries; heatmap grid exposes `Past year focus heatmap, {n} active day(s), {total} total`; legend items expose full label plus weekly total on hover and AccessKit; Focus view exposes clock text and state line; picker rows expose labels and are absent from AccessKit while active; buttons report labels and enabled/disabled states with pointing cursors where clickable; text fields expose values and hints; hover, pressed, focused, selected, disabled, and empty states exist throughout (screenshots 01 to 51, tests). Reduced motion is a first-class setting: custom durations and egui `animation_time` become zero; transitions are at most 220 ms and never loop. Native window title is `Ammolite` or `{m:ss} · Ammolite`. No web document, media, or zoom concerns apply.
- R-40 PASS: no media elements, third-party scripts, or late content; repaint is requested only during active timers, active transitions, hover tooltips, or the 2 second copied feedback; no unmeasured performance claim is shown.

### Block 2: Purpose-Gate (technique allowed, reason required)

- R-01 PASS: no gradients or glows; flat palette tokens from `DESIGN.md`; tower blends and heatmap levels interpolate token pairs only for data encoding; no ambient or glow animation.
- R-04 PASS: no icon library and no decorative icons; only functional glyphs: plus, delete `×`, stepper `−`/`+`, disclosure triangle, checkbox mark, 7-day bars, weekly towers, heatmap cells, and painted window Minimize/Maximize/Restore/Close marks, each a direct control or data mark; geometry written in `DESIGN.md` and the approved spec.
- R-06 PASS: Instrument Sans is the UI voice, Spline Sans Mono is reserved for standalone numeric readouts outside the big clocks, and Sora SemiBold is the owner-selected face for the two large timer clocks only. All three choices, the contact-sheet review, the fixed-width cell rationale, and the OFL licenses are written in `DESIGN.md`, README, and the specs; no uppercase tracked labels and no large monospace headings.
- R-07 PASS: no background pattern, grid, graph paper, or texture; warm paper and dim room surfaces are flat; the 60-block dial ring and the heatmap grid are functional instruments, not decoration.
- R-08 PASS: no decorative arrows on buttons; primary actions are words `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Stats`, `Focus`, `Settings`, `Dismiss`. The disclosure triangle and stepper marks are functional.
- R-09 PASS: no capsule badges or pills; tags are plain text on a second line, not chips; radar-like capsules are absent; radii are 6 px for controls and tracks, 4 px for inline Add, 2 px for fields/ticks/rows/banners/swatches/chart cells, and square for window buttons.
- R-10 PASS: no glassmorphism, blur, or transparency; window is opaque and square.
- R-12 PASS: no shadows; depth comes from surface tint and 1 px hairlines, including Stats rows, picker rows, chart baselines, and tag rows.
- R-13 PASS: no glow effects; motion is limited to color/opacity/height crossfades and a 10 px view entry slide.
- R-14 PASS: no feature-card grid; ledger rows are hairline list rows, Stats is a ruled single column with data charts and tag rows, Focus is one clock plus quiet picker rows, Settings is a ruled form column.
- R-19 PASS: no template animations (no fade-up, float, bounce, scale loops, digit roll, or looping motion). Motion follows `MOTION 2` with the five authoritative durations in `src/motion.rs`; Stats charts, including towers and heatmap, appear at final state with no grow or fade; mode track collapse and view entry have state reasons; Reduced makes every duration and egui animation instant.
- R-22 PASS: no illustrations or stock art; only painted functional marks, the 60-block ring, and data bars/cells/towers.

### Block 3: Liveliness (all answers must be yes)

- Dials explicit: YES, `DESIGN.md` sets `Dial: ENERGY 2 / RHYTHM 2 / MOTION 2` and lists authoritative motion constants.
- Output consistent with dials: YES, one focal point per view (dial, Stats total, Focus clock, Settings title), stable two-column shell at wide sizes, quiet picker and ruled rows, short functional transitions with stated reasons, no looping motion.
- Focal point per screen: YES, the 60-block dial and Sora clock dominate Main, the big total leads Stats above compact bars and the two charts, the big Sora clock leads Focus view, and the `Settings` title leads Settings.
- Whitespace structural: YES, spacing separates clock, state, controls, picker, notes, chart blocks, and rows; Stats and Settings use hairlines and consistent rhythm; tag lines sit quietly under titles.
- One deliberate accent: YES, signal orange is reserved for focus progress, primary buttons, active segments, Add enabled, bound marker, focus ring, break-due cue, the accent tower fill, and the hottest heatmap level; moss marks rest, breaks, and the Flowtime due prompt; danger marks delete hover, Close hover, and error text.
- Identity motif: YES, the 60-block segmented ring repeats as break progress and cycle squares; Spline Sans Mono readouts, Sora clocks, warm paper hairlines, plain-text `#tag` rows, duration-only tower labels with hatched legacy remainders, and a calendar heatmap extend the desk-instrument identity.
- Design Read declared before generation: YES, `DESIGN.md` records brief, semantic tension, references and translation table, palette, type roles, and dials; both the tags/Stats/Focus spec and this round's spec were approved before implementation.

### Block 4: Craftsmanship and Quality Locks (all answers must be no)

- C-1 PASS: every visual and copy choice traces to `DESIGN.md` or the approved specs: warm paper tokens, hairlines, Instrument Sans/Spline Sans Mono split, Sora clock, plain-text tags on a second row, ruled Stats column with compact bars, weekly towers, past-year heatmap, quiet Focus view with idle-only picker, text-button strip nav; no AI-default styling.
- C-2 PASS: every interactive element works and appears in the click-through tables: composer, Add, rows, checkboxes, inline edit, delete, done fold, done rows, mode track, stepper, primary, secondary, `Take a break`, strip `Stats`/`Focus`/`Settings`, Back, range track, Focus picker, Focus buttons, Settings controls, Dismiss, Minimize, Maximize/Restore, Close; no dead controls. Charts are hover/AccessKit surfaces by approved design.
- C-3 PASS: no filler sections; every area has a product job (strip, banners, Main console/ledger, Stats ranges/7-day compare/compact bars/weekly towers/past-year heatmap/tag breakdown, Focus clock/picker, Settings Appearance/Motion/Data).
- C-4 PASS: verified across empty, tasks, running, paused, break, Flowtime due, Take a break, countdown finished, tags light/dark, inline edit with tags, Stats ranges light/dark, legacy-only, overlap, empty week, many labels, long labels, Tower hover and heatmap hover, 360 x 520, 430 x 760, 600 x 900, 1000 x 900, both themes, and keyboard-only; desktop window manager behavior and real screen reader are documented as environment limitations.
- C-5 PASS: no fabricated testimonials, statistics, or claims; all copy is labels, hints, real computable timer/Stats state, or OS errors; README and verification distinguish measured facts from unverified platform checks.
- R-05 PASS: no web landing template; layout is an instrument console, paper ledger, ruled Stats column, and single-clock Focus view matching RHYTHM 2.
- R-11 PASS: radii vary by role: 6 px controls and tracks, 4 px inline Add, 2 px fields/ticks/rows/banners/swatches/chart cells, 0 px window buttons and tower segments; tags are not chips.
- R-15 PASS: CTAs are specific: `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Settings`, `Stats`, `Focus`, `Dismiss`.
- R-16 PASS: no buzzwords or marketing language in UI copy or README; copy is plain labels, hints, and OS errors.
- R-20 PASS: removing the name still leaves the segmented ring instrument, warm paper palette, Sora clock, plain-text tag rows, hairline ledger, ruled Stats charts, and painted window glyphs; not a generic timer or analytics template.
- R-21 PASS: light warm paper is the default; dark is an explicit Settings choice and `T` shortcut, persisted and exercised in 07, 09, 14, 23, 29, 33, 41, 44 and live runs; both themes work for the new charts.
- R-29 PASS: palette remains the defined token system in `DESIGN.md`: ink, muted, line, on-accent, rest, on-rest, danger, bg, surface, accent; no new tokens were added for Sora, towers, or the heatmap. Tower blends and heatmap levels are token interpolations.
- R-30 PASS: no resemblance to a known product clone; the heatmap uses the familiar calendar-grid idiom at the approved design's direction while towers use vertical stacked task bars with duration-only labels and hatched legacy remainders; direction remains a precision desk timer and paper ledger.
- R-31 PASS: each major branch decision has a one-line reason in `DESIGN.md` or the specs: per-session tag snapshots keep Stats honest after edits; tags as plain second-line text avoid chip clutter; legacy `day_log` kept in general totals and shown as `Older focus` hatch in towers and day-log cells in the heatmap; hybrid Stats with a transient range; Focus view as an in-window presentation with an idle-only picker; strip text buttons at both widths; Sora SemiBold on fixed-width cells for a stable owner-selected clock; duration-only tower labels with exact breakdown in hover and AccessKit to keep the chart quiet; a fixed trailing 53-week heatmap independent of range tabs so the annual view stays comparable; month labels shift or drop to avoid overlap at narrow widths.

## Export and import round (2026-12-19)

Branch `feat/export-import`, based on `main` at `0e7c8c0` (v0.1.0). Settings gains an `Export and import` field in the Data section: `Export` and `Import` secondary buttons opening the native file dialog through `rfd` 0.18 (XDG Desktop Portal on Linux, native dialogs on Windows; three new lockfile packages, no GTK). An export wraps the state with `app`, `export_version`, and `exported_at`; import also accepts a bare `state.json`. The timer is stored and restored idle. Import validates before changing anything (JSON shape, app and format version, state version, unique task ids, non-blank titles, real calendar days), repairs `next_id`, tag casing/caps, and the countdown clamp, then shows a confirmation box with task, session, and focus totals, focused on `Cancel`. Confirming writes `state-before-import-YYYYMMDD-HHMMSS.json` into the save folder first and only swaps the live state after the imported state is saved, so a failed backup or save leaves the current data untouched. Import is disabled and leaves the focus cycle while a timer runs; Escape cancels a pending import before closing Settings; exporting over the live `state.json` is refused.

Automated checks on this branch: `cargo fmt --check` clean; `cargo test` 160 passed, 0 failed (151 before, +6 in `transfer`, +2 in `app`, +1 headless Settings render test in `ui::settings`); `cargo clippy --all-targets -- -D warnings` clean; `cargo check --target x86_64-pc-windows-gnu` clean. New coverage: export/import round trip with a running timer reset to idle, bare `state.json` import, rejection reasons for invalid JSON, wrong app, format and state versions, duplicate ids, blank titles and invalid days, `next_id`/tag/countdown repair, atomic export write and replace, dated export and non-colliding backup names, the full app flow (export, prepare, Escape cancels, confirm replaces and persists with a re-importable backup), timer-active import block, invalid file changes nothing, export over `state.json` refused, the extended Settings focus cycle, and a headless render of the Data section with a pending import at 320 px content width asserting the Export, Import, Replace data, Cancel, summary, and status texts.

Live check: debug build under Xvfb at 430 x 760 with an isolated `AMMOLITE_DATA_DIR`; Settings opened by pointer, scrolled to the Data section, and the `Export and import` label, description, and both buttons render in the existing secondary-button treatment with no overlap. The native file dialog itself was not exercised in this environment (no desktop portal under Xvfb), and the confirmation box is covered by the headless render test and app tests rather than a live click-through.

## Task estimates and focus outline removal round (2026-12-19)

Branch `feat/task-estimates`, based on `feat/export-import` at `339eeb3`. Tasks gain an optional `estimate_mins` (serde default, omitted when unset, so older state files load unchanged) set from an inline token in the composer or inline edit: `t90m`, `t2h`, `t1.5h`, or `t1h30m`, rounded to whole minutes and bounded to 1..1440; invalid tokens stay in the title and a later token replaces an earlier one. Rows show `est 1h 30m` or `logged / estimate`; inline edit round-trips the canonical token and deleting it clears the estimate. Import repair drops a zero estimate and caps it at 1440. The composer hint is now `Add a task… #tag t1.5h`.

The 2 px accent focus ring is removed everywhere: the shared `focus_ring` painter and the `focused` parameter on button, checkbox, segment, segmented track, and text button are deleted, along with every call site (nav, Back, rows, composer, inline edit, mode track, stepper, theme trigger). Tab order and reveal-on-focus scrolling are unchanged; remaining focus cues are the selected row fill, the text caret, and the theme picker highlighted row, which now uses a stronger surface fill instead of the ring.

Automated checks on this branch: `cargo fmt --check` clean; `cargo test` 163 passed, 0 failed (160 before, +2 in `tags`, +1 in `app`); `cargo clippy --all-targets -- -D warnings` clean. New coverage: estimate token forms and rejections, canonical token round trip, and the add/edit/clear flow with persistence.

## Ring scale round (2026-12-19)

- The 60-block dial gained a scale: chunks of three to six per ring (5 minutes in a pomodoro, 1 minute in a short break, 10 minutes in Flowtime), wider gaps at chunk boundaries, elapsed-minute labels with dots that turn moss when passed, a head dot on the leading edge, an inner arc sweeping once per minute, and a center line counting to the next boundary. Crossing a boundary sends one 600 ms ripple (skipped under reduced motion); the last minute of focus drifts the fill toward the rest colour.
- `cargo test`: 165 passed, 0 failed (163 before, +2 dial tests for scale choice and the running line; one existing break-line expectation updated). `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo check --target x86_64-pc-windows-gnu` clean.
- Live check under Xvfb at 430x760 with a seeded running pomodoro at 7:28 elapsed: labels 5/10/15/20/25, moss dot at 5, head dot, seconds arc, and `7:33 done · next 10 in 2:27` rendered cleanly. A seeded break at 2:15 elapsed showed labels 1-5 in moss with the same line form. The ripple and last-minute colour drift are covered by code path only, not observed live.
- Mode split, same day: Flowtime focus dropped the chunk scale for a single break-cue marker at 25 (plus 60 at the top) and a `break cue in ...` line; Countdown now drains from a full ring with remaining-minute labels and an `of ... total` line. Live Xvfb screenshots of both at 7:33 elapsed confirmed the two readings; 166 tests pass.

## Alerts round (2026-12-19)

- Phase-end chime and system notification, both default on and toggleable under Settings > Alerts (sound plays a preview when switched on). The chime is synthesized in code as a decay-envelope WAV and played through paplay/aplay on Linux, afplay on macOS, and PowerShell SoundPlayer on Windows; notifications use notify-send on Linux and a PowerShell toast on Windows. No new dependencies. Alerts fire only from the live tick, so a phase that ended while the app was closed stays silent, and they are compiled out under `cargo test`.
- `cargo test`: 168 passed, 0 failed (+2 alerts tests; settings focus-cycle expectation updated for the two new stops). Clippy, fmt, and the Windows target check are clean.
- Live check under Xvfb with stub `paplay`/`notify-send` on PATH and a pomodoro seeded to end in about 4 seconds: the stub log recorded `paplay /tmp/ammolite-work-finished.wav` and `notify-send -a Ammolite Work finished Time for a break.` Actual audible playback and the Windows toast were not observed.

## Daily goal round (2026-12-19)

- Optional daily focus goal in half-hour steps (0-12 h, off by default) under Settings > Goal, with keyboard support in the settings focus cycle. When set, the top strip shows `Focus today <done> / <goal>` and Stats gains a Daily goal progress bar (accent, moss when reached, with percentage or "Goal reached").
- `cargo test`: 168 passed, 0 failed (settings cycle expectation updated). Clippy and the Windows target check are clean. The goal bar and top-strip readout were not screenshot-verified this round.

## Undo and reorder round (2026-12-19)

- Deleting a task now keeps a 10-second undo snapshot: a banner names the deleted task with an Undo button, and Ctrl+Z restores it at its original index and reselects it. Alt+Up/Alt+Down move the selected open task among open tasks; done tasks keep their slots and reordering is blocked while a timer is active, like other task changes.
- `cargo test`: 170 passed, 0 failed (+2 tests for undo restore/expiry and neighbour swapping). Clippy and the Windows target check are clean.

## Estimate accuracy round (2026-12-19)

- Stats gains an Estimate accuracy block when any task has an estimate: done tasks drive the total and median logged/estimate ratios with an optimistic/pessimistic verdict, the five furthest-off done tasks are listed, and open tasks already over their estimate are counted separately. With estimates but no done task it shows a hint instead.
- `cargo test`: 171 passed, 0 failed (+1 accuracy test). Clippy and the Windows target check are clean. The block was not screenshot-verified this round.

## Manual log round (2026-12-19)

- `L` on the selected open task opens an inline log field (`25m`, `1h30m`, `1.5h`, or plain minutes, 1-1440). Enter credits today, the task's logged time, and a session with the task's tags, without counting a pomodoro; invalid text changes nothing. Blocked while a timer is active, like other task edits.
- `cargo test`: 173 passed, 0 failed (+2 tests). Clippy and the Windows target check are clean.

## 0.4.0 mini mode and smarter tray round (2026-12-21)

- Mini mode: `M` from neutral Main focus or the tray's `Mini mode` item switches the app to a transient 340 x 220, non-resizable, `AlwaysOnTop` player with a 44 px header (state line, drag region, `Exit mini`), a centered Spline Sans Mono Medium tabular clock (46 px, minimum 30 px), one centered truncated task title, and a 44 px primary/secondary row (`Start` / `Pause` / `Resume` / `Start break`, plus `Stop` / `Skip break` when active or an idle Pomodoro break is ready). Mini replaces the top strip, banners, and resize edges. Exiting restores the previous view, focus, window size, and maximized state; entering while maximized restores the last tracked non-maximized size, falling back to 430 x 760. Mini keys: `M`/`Esc` exit, `Enter`/`Space` activate, `Tab`/`Shift+Tab` and `Left`/`Right` cycle, `S` stops or skips the break, and `B` takes a Flowtime break when due. Focus falls back to primary when secondary disappears.
- Tray: dynamic snapshot title/tooltip (`24:10 · Focus`, ` · Paused`, `Break due`, `Break ready`) and state-aware menu labels and enabled states (`Show`/`Hide Ammolite`, `Start`/`Pause`/`Resume`/`Start break`, `Stop`/`Skip break`, `Take a break` only while Flowtime break is due, `Mini mode`/`Exit mini mode`, `Quit Ammolite`). Linux drains snapshots on the GTK thread with a 50 ms timeout source and sets the compact title as its AppIndicator label; Windows/macOS update the tooltip and toggle the window on tray left-click Up. Hidden and minimized windows both label the menu item `Show Ammolite`.
- Automated checks: `cargo fmt --all -- --check` clean; `cargo test` 260 passed, 0 failed; `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean. New tests cover mini entry/exit restore, control and key routing, focus fallback, tray snapshot transitions across idle/running/paused/break/idle-break/Flowtime-due, hidden/minimized labels, and tray menu ID mapping.
- Live Xvfb checks at 340 x 220 and 430 x 760 with an isolated `AMMOLITE_DATA_DIR`: mini opened from `M` and exited via `Esc`, `M`, Tab+Enter on `Exit mini`, and pointer; Start/Pause/Resume, Stop, Skip break, `S`, `B`, light and dark themes, long task truncation, no-task disabled Start, idle break ready, running, paused, Flowtime break due, phase-end notices, and countdown finish all rendered without clipping. Entering mini and exiting restored a resized 620 x 700 window; window and tray titles updated with timer state; close-to-tray hid the window and a second launch raised it again. Main views (empty, tasks, running, paused, dark, search, task details, Stats, Focus, Settings, theme picker at 430 and 360 widths, narrow 360 x 520) were also swept with pointer/keyboard and screenshot inspection; no UI/UX regressions were found beyond aligning the tray Show label with minimized state.
- Not verified live: a real desktop tray panel (menu text/enabled updates, Linux label, tooltip rendering, Windows/macOS left-click), always-on-top and maximize restore under a real window manager, and Windows/macOS runtime behavior. Xvfb has no window manager and no tray host; these paths are covered statically, by cross-compilation, and by state-level tests.

## 0.4.0 clock and search toggle round (2026-12-21)

- Timer clock: the Main dial, Focus view, and mini clocks now use Spline Sans Mono Medium on uniform digit cells with the colon in a 0.62-cell slot; Sora SemiBold and its license file were removed. `TabularClock` centers each glyph in its cell, and the dial clock centers on the ring when no state line is shown, rising 10 px only when a line sits below.
- Task search toggle: the `Tasks` header search glyph opens search when closed and closes it plus clears the query when open (`Close search`), matching `Esc`; `App::toggle_search` owns the branch.
- Automated checks: `cargo test` 260 passed, 0 failed; `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean. New assertions cover `toggle_search` round trip and the clock width with the narrower colon cell.
- Live Xvfb checks at 430 x 760 and 620 x 760: search opened by glyph, typed `spec`, closed by clicking the glyph again (query cleared, full rows restored), reopened, and closed again; the dial clock rendered centered with and without a state line in light and dark themes, plus Focus view and mini mode running states. Not verified live: physical HiDPI scaling beyond the Xvfb 1x framebuffer.

## 0.4.0 focus composition and details polish round (2026-12-21)

- Focus view: the clock, state line, controls, idle task picker and footer are centered vertically when the body fits the viewport with at least 28 px spare on both sides, and top-anchor with a 28 px top gap and 20 px trailing gap when the view scrolls. Layout height and gaps are computed once in `focus.rs`; `focus_vertical_gaps` is unit-tested at fitting, boundary and tight viewport heights. The stale 2 px accent ring mention was removed from the picker spec.
- Task details: checklist rows now reserve height for wrapped item text at least 44 px tall, with the checkbox and `Remove` centered on the first line, so long 120-character items no longer overlap the hairline and add-item row; `checklist_row_metrics` is unit-tested for single-line, wrapped and tall-font cases.
- Automated checks: `cargo fmt --all -- --check` clean; `cargo test` 262 passed, 0 failed; `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean.
- Live Xvfb checks at 430 x 760 and 360 x 520 with an isolated `AMMOLITE_DATA_DIR`: Focus idle in light and dark, running and paused states, short-window scrolling; Task details with a 120-character wrapped checklist item in idle and timer-locked states at both widths. Not verified live: physical HiDPI scaling and real window-manager/tray behavior.

## 0.4.0 focus clock scaling round (2026-12-21)

- Focus view clock: size now grows with the column from 112 px at the default 390 px width to 184 px on wide windows and is capped at 28% of the view viewport height (minimum 36 px, auto-shrinking to fit narrow columns). `focus_clock_cap` is unit-tested at narrow, default, intermediate, wide, tall and short viewport sizes.
- Automated checks: `cargo fmt --all -- --check` clean; `cargo test` 263 passed, 0 failed; `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean.
- Live Xvfb checks at 360 x 520, 430 x 760, 560 x 760, 700 x 760, 1000 x 760, 1000 x 880 and 1000 x 460 in light and dark, idle and running: the clock grows with the window, stays centered with the picker and footer, and yields to the height cap and existing scroll on short windows. Not verified live: physical HiDPI scaling and real window-manager/tray behavior.

## 0.4.0 Stats expansion and motion polish round (2026-12-21)

- Stats range now has four segments (`Today`, `7 days`, `30 days`, `All time`) with 30-day local window and four-way keyboard wrap. A `Highlights` block after the goal block shows previous-period comparison, best day, active-day average, current/longest streak, and completed pomodoros. A `Top tasks` block after Tags lists up to five tasks in range with duration and a 3 px proportional bar scaled against the top task. Pure aggregation (`highlights`, `top_tasks`) lives in `src/stats.rs`.
- Motion: shared `motion::Tween` helpers drive Stats entry growth (7-day bars, tower stacks from the baseline, heatmap fill blend from `line`) and a 160 ms `FADE` reveal of range-dependent Stats sections plus 180 ms per-label Top tasks bar morphs on range change; totals and goal stay immediate. Dial tick glide now uses cubic-in-out over `STANDARD`. `Reduced` renders every endpoint instantly, and Stats motion temp state is cleared when leaving the view.
- Automated checks: `cargo fmt --all -- --check` clean; `cargo test` 276 passed, 0 failed (+13 tests covering 30-day range and wrap, Highlights comparisons, ties, streaks across month boundaries and today-empty, pomodoros, Top tasks grouping/order/limit/labels/range, Tween snap/retarget/settle/Reduced, tick glide midpoint, and Stats UI copy/format/reveal helpers); `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean; `git diff --check` clean; no U+2014 in touched files.
- Live Xvfb checks with seeded history and an isolated `AMMOLITE_DATA_DIR` at 360 x 520, 430 x 760, 600 x 900, and 1000 x 760 in light, dark, and Reduced: range switches across all four ranges, Highlights values (`+118%` 30 days, omitted comparison for All time), long task title truncation, Top tasks rows/bars including deleted and untagged labels, Focus log after Top tasks, and the empty state (`None yet`, `0` pomodoros, no Top tasks block) all rendered without clipping. Fast X11 grabs during a range switch showed the range sections mid-fade at 25 ms and settled in the follow-up frame; grabs during Stats entry showed the 7-day bars mid-growth at 100 ms. `docs/screenshots/` was left untouched.
- Not verified live: physical HiDPI scaling, real window-manager/tray behavior, Windows/macOS runtime, and a mid-tick frame of the dial glide easing (covered by the midpoint unit test).

## 0.4.0 Main tab and field cleanup round (2026-12-21)

- Top strip: `Main` joins `Stats`, `Focus`, and `Settings` as the first text-button tab (4-tab layout, same 44 px targets, 4 px gaps, 8 px before window buttons). Clicking `Main` from Stats, Focus, Settings, or Task details commits a pending edit, clears transient view state (details draft, session edit, pending import, copied feedback, theme picker), and returns to Main focusing and revealing the `Main` tab; clicking it on Main just focuses and reveals it. `Focus::MainNav` sits before `StatsNav` in the Main cycle, and Enter/Space on it calls `App::open_main`.
- Task details fields: the notes character counter moved onto the `Notes` heading row right-aligned; the notes area is 5 rows of 15 px Medium text with 12 px padding. The checklist add row is 44 px high on both the field and `Add` button with an 8 px gap, the field filling the width with 10 px horizontal padding and vertically centered text. The inline task editor and Stats Focus log editor now vertically center their text. `notes_count_label` and `checklist_add_field_width` are unit-tested; top-strip tests cover the four-tab layout at 360/430/599/600/1000.
- Automated checks: `cargo fmt --all -- --check` clean; `cargo test` 279 passed, 0 failed (+3 tests: `main_nav_returns_to_main_from_each_view`, `notes_counter_shows_used_and_clamps_at_the_limit`, `checklist_add_field_fills_the_row_minus_the_button_and_gap`, plus updated cycle/strip expectations); `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean; `git diff --check` clean; no U+2014 in touched files.
- Field padding follow-up: custom-framed `TextEdit`s previously passed `.margin()` alongside `.frame(custom)`, which egui ignores because a custom frame carries its own `inner_margin`; that left notes, checklist, composer, search, inline editor, Stats Focus log editor, and theme search hints flush against their borders. Each custom frame now sets `.inner_margin(...)` directly, restoring the intended 6 to 12 px padding.
- Live Xvfb checks with an isolated `AMMOLITE_DATA_DIR` at 360 x 520, 430 x 760, 600 x 900, and 1000 x 760 in light, dark, and Reduced: `Main` clicked from Stats, Focus, Settings, and Task details returned to Main with the tab group intact; at 360 the four tabs fit on row 2 and `Focus today` is hidden, at 600 the one-row strip hides `Focus today` when a daily goal is set while four tabs still fit, and at 1000 the full one-row strip fits. Task details at 360/430/600/1000 and dark/Reduced showed the counter on the Notes heading row, no clipped field edges, and the 44 px add field beside `Add`; adding an item via keyboard worked. Ledger inline edit and Stats Focus log edit showed vertically centered text; notes, checklist add, composer, search, inline edit, and Stats Focus log hints all showed the restored inner padding. `docs/screenshots/` was left untouched.
- Not verified live: physical HiDPI scaling, real window-manager/tray behavior, Windows/macOS runtime, and pointer hover states on the new tab.

## 0.4.0 scroll view-entry fix round (2026-12-21)

- View entry transform: Main, Stats, Focus, Settings, and Task details previously wrapped their content in `with_visual_transform` only while the 220 ms entry animation ran, then rendered without the wrapper once it finished. The wrapper creates a child `Ui` with a different auto id, so each view's `ScrollArea` used one persistent id during entry and a different one after it ended; returning to a scrolled view showed it at the top for the animation, then snapped to the old scroll offset in one tick. All five views now share `ui::view_entry_transform`, which always renders through the same wrapper (translation zero at full progress), keeping the scroll area id stable across frames and views. A unit test asserts child persistent ids match at progress 0.0, 0.5, and 1.0.
- Automated checks: `cargo fmt --all -- --check` clean; `cargo test` 280 passed, 0 failed (+1 test: `view_entry_transform_keeps_child_ids_stable_across_progress`); `cargo clippy --all-targets -- -D warnings` clean; Windows cross-target check clean; `git diff --check` clean; no U+2014 in touched files.
- Live Xvfb 60 fps capture at 430 x 760: scrolled Main down, opened Stats, then returned to Main; frame-by-frame review confirmed the returned Main view stays at the saved scroll offset throughout the entry fade/slide with no jump, and the earlier top-then-snap frame at the end of the animation is gone. `docs/screenshots/` was left untouched.
- Not verified live after this fix: the other four views were covered by the shared helper and unit test rather than separate frame captures; physical HiDPI, window-manager/tray, and Windows/macOS runtime behavior remain unverified here.

## README presentation round (2026-12-21)

- README: redesigned around the app icon, a short product statement, six local SVG badges, a wide hero, a nine-image tour, quick start, inline task syntax, core keyboard shortcuts, data behavior, design tokens, documentation links, and license. Detailed feature behavior, typography and motion, the complete keyboard maps, backup details, fonts, known limits, and the 51-row screenshot index moved to `docs/reference.md` without changing the claims.
- Assets: six badges in `docs/badges/` (40 px viewBox, displayed at 38 px, 2 px corners, palette tokens only, XML valid, each with a `<title>` and alt text). Contrast audits: label 14.59:1, accent value 4.61:1, moss value 5.28:1, paper value 14.59:1. Nine current 0.4.0 captures in `docs/readme/` were taken under Xvfb from the debug build with isolated fixture state; `docs/screenshots/` and its pre-existing local edits or untracked files were not touched.
- Checks: all local README and reference links and image paths resolve (27 and 2 local references); all 16 README `<img>` tags carry alt text; every badge SVG renders with `rsvg-convert`; README rendered through `markdown-it` in headless Firefox at 1100 px with no missing assets or broken tables. `cargo test --locked` passed 280 tests; no U+2014 in `README.md`, `docs/reference.md`, `docs/badges/`, or this entry; `git diff --check` clean.
- Not verified: GitHub's own Markdown and SVG rendering, GitHub dark-mode appearance, and badge text metrics with the Instrument Sans webfont absent (the SVG family list falls back to system sans fonts).

## Website round (2026-12-22)

- Site: static single page in `site/` (`index.html`, `styles.css`, local WOFF2 Instrument Sans and Spline Sans Mono with OFL texts, favicon and touch icons, 1200 x 630 Open Graph card, `robots.txt`, and the nine current 0.4.0 screenshots copied from `docs/readme/`). No JavaScript, framework, third-party request, or build step. Release buttons use `releases/latest/download/ammolite-linux-x86_64` and `ammolite-windows-x86_64.exe`.
- Checker: `python3 scripts/check_site.py` (standard library only) validates document basics, landmarks and skip link, local links, anchors and assets, HTTPS external links, exact release URLs, image dimensions against PNG headers, hero eager priority, lazy screenshots, required copy and sections, all nine screenshots used, no em dash, no pure white or black, palette tokens, reduced-motion block, and no scripts or external resources. Run against a placeholder page it exited 1 with 26 failures; against the finished site it passed.
- Responsive checks: headless Firefox screenshots of the local page at 1440, 1024, 768, 430, 390, and 360 px widths. Found and fixed during review: `.dark` swapped tokens without setting the section background, so the timer band and footer rendered on paper until `background` and `color` were added; the mobile ledger caption wrapped to one word per line until it was given block width; download buttons were bottom-aligned per platform card; the Windows data path no longer breaks after the backslash. Re-checks at 1440, 768, 430, and 360 showed no horizontal overflow (only full-width hairline borders and tinted sections touch the viewport edge), no clipped or colliding text, the 360 px header fits brand, GitHub, and Download, and the hero swaps to the portrait screenshot at 700 px and below.
- Contrast audit (WCAG 2.x relative luminance): light ink on paper 14.59:1, ink on surface 15.90:1, muted on paper 4.96:1, muted on surface 5.41:1, on-accent on accent button 4.61:1, on-accent on hover 5.73:1; dark ink on dim ground 15.48:1, ink on surface 14.11:1, muted on ground 6.88:1, muted on surface 6.27:1, accent on ground 5.51:1, accent on surface 5.02:1. All body and small text pairings pass AA; the light accent is kept off small text on paper (4.14:1) and used only for non-text marks, focus rings, and button fills.
- Press and anti-slop scope: every control is a native link with a real destination (`href` verified by the checker); focus uses a 2 px accent outline, hover and press transitions run 120 ms and 80 ms with global `prefers-reduced-motion` overrides, and `scroll-behavior: smooth` applies only under `no-preference`. Copy facts come from `README.md` and `docs/reference.md` (124 themes, 44 light and 80 dark, 340 x 220 mini mode, 10 minute snooze); no testimonials, counters, benchmarks, or claims were added. The diagonal hatch on screenshot mats carries the app's 1 px hatch over `line`; accent orange is limited to primary download buttons, the eyebrow marks, and the hero's focus square.
- Anti-Slop Delivery Gate, `antislop` DURING mode on `DESIGN.md` (ENERGY 2 / RHYTHM 2 / MOTION 2):
  - Block 1 Hard Gate: PASS. No U+2014 in site, script, workflow, README, spec, or plan; no horizontal overflow at 360 to 1440 px; every number is a real product fact; no testimonials, fabricated assets, or dead nav links; all text pairs pass AA; no dead controls or forms; no theme toggle to break; page was run and inspected in a real browser; keyboard focus ring and landmarks present; `lang`, `<title>`, skip link, alt text, and dimensions present; hero is eager with `fetchpriority="high"`, other screenshots lazy, no third-party scripts, no performance numbers claimed.
  - Block 2 Purpose-Gate: PASS. No gradients or glows beyond the flat hatch mat (identity motif from the app); no icon set or generic icons; mono type is limited to clocks, tokens, filenames, and eyebrow labels, matching the app's numeric voice; uppercase eyebrow labels are short section markers; no decorative arrows, capsule badges, glass, large shadows, identical feature card grids, template animations, or generic illustrations.
  - Block 3 Liveliness: PASS. Dials declared above; section rhythm varies (asymmetric hero, dark timer band, ledger table, reversed Stats grid, three-up details, download panel, dark footer); each section has one focal screenshot or display heading; whitespace separates sections; one accent color and one hatch motif; Design Read stated in the spec.
  - Block 4 Craftsmanship and Quality Locks: PASS. No default-only decisions, no dead controls or template filler sections, no fabricated claims, layouts reflow at every checked breakpoint, section rhythm is not a uniform card grid, corners stay at 2 px, CTAs name the platform, no AI marketing buzzwords, palette stays within the app tokens, and dark surfaces follow the app's dim-room theme rather than an unrequested toggle.
- Deploy: GitHub Pages enabled with `build_type=workflow`; the first `Pages` run (51068694290) failed at `configure-pages` because Pages was still unset, so the workflow now passes `enablement: true`. Run 51068884177 on `main` passed build and deploy; `https://domesticsilk.github.io/ammolite/` returned 200 with the expected title, both `releases/latest/download/` URLs returned 200, sampled CSS, font, icon, Open Graph and screenshot assets returned 200, and the repository Homepage is set to the live URL. A live headless Firefox capture confirmed fonts, layout, and the dark band.
- `cargo test --locked`: 280 passed. `git diff --check` clean; `docs/screenshots/` local edits and untracked files were not touched. Not verified: real mobile devices, Safari, screen-reader output, custom domain or CDN behavior, and field Core Web Vitals.
