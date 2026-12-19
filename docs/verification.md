# Verification: Ammolite tags, Stats, Focus view, and strip navigation (Task 10)

Date: 2026-12-19
Branch: `feat/tags-stats-focus` in worktree `/home/cecropia/projects/ammolite-ui-refresh`, branched from `feat/ui-refresh` at `118adf9`; design `4889ae9`, plan `cca9e47`, implementation commits `7ec8d24` through `8bf1e1d` (including the Inter timer clock override), plus this verification and docs commit.
Toolchain: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0d 2026-11-05)
Live checks: release binary (`target/release/ammolite`, 14,245,672 bytes at verification time), Linux, Xvfb `:99` at `1400x900x24` with no window manager (outer geometry equals inner size), XTest pointer and keyboard input through python-xlib, isolated `AMMOLITE_DATA_DIR` directories per scenario, window title read from `_NET_WM_NAME`, screenshots captured with ffmpeg x11grab (`-draw_mouse 0`) and cropped to the window geometry with PIL. Clipboard paste used a Python Xlib `CLIPBOARD` selection owner (`/tmp/opencode/verify10/clipboard_owner.py`) because `xclip`/`xsel` are not installed. Live scripts and fixtures: `/tmp/opencode/verify10/{harness,seed,check_tags,check_stats,check_focus,check_strip,shoot_refresh}.py`.

This document covers the tags, Stats, Focus view, top-strip navigation, and timer clock font changes on this branch. The UI refresh verification (core console, composer, ledger, Settings, chrome, banners, contrast tokens) remains in the branch history at `118adf9`; those behaviors were re-exercised where the new views or strip touch them, and the screenshots 01 to 21 were refreshed on this build.

## Automated checks

Run on the branch HEAD after the final docs edits:

| Check | Command | Result |
| :--- | :--- | :--- |
| Formatting | `cargo fmt --check` | clean |
| Unit tests | `cargo test` | 127 passed, 0 failed, 0 ignored (lib tests); 0 in the binary target; 0 doctests |
| Lints | `cargo clippy --all-targets -- -D warnings` | 0 warnings |
| Release build | `cargo build --release` | clean, binary at `target/release/ammolite` (14,245,672 bytes) |
| Windows cross-check | `cargo check --target x86_64-pc-windows-gnu` | clean (compile check only; not run on Windows) |
| Em dash check | `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` | empty (exit 1; no U+2014 in README, docs including spec and plan, DESIGN, or src) |

Test distribution: `app` 48, `timer` 21, `model` 9, `stats` 7, `tags` 3, `motion` 4, `theme` 4, `ui::console` 5, `ui::dial` 4, `ui::focus` 3, `ui::ledger` 3, `ui::stats` 4, `ui::tests` 1, `ui::top_strip` 5, `ui::widgets` 3, `ui::window` 3. Total grew from 85 on the UI refresh branch to 127.

Coverage added or updated by this branch:

- Tags parser and model: `tags::parse_splits_tags_out_of_the_title`, `tags::parse_dedupes_truncated_tags_and_keeps_first_order`, `tags::format_helpers_join_plain_hashtags`, `model::old_state_without_tags_and_sessions_loads_with_empty_defaults`.
- Session recording: `timer::stop_records_session_with_tags_snapshot_and_paused_or_zero_stops`, `timer::pomodoro_completion_records_work_session_and_breaks_add_none`, `timer::countdown_stop_and_completion_record_countdown_sessions`, `timer::flowtime_take_break_records_focus_session_and_break_end_adds_none`, `timer::midnight_crossing_work_credits_completion_day`, `timer::missing_task_credits_only_day_log`, `timer::break_prompt_due_only_while_running_flowtime_focus_at_cue`.
- Stats aggregation: `stats::range_labels_and_adjacent_wrap`, `stats::range_days_resolves_local_calendar_days`, `stats::summarize_today_sessions_and_overlap`, `stats::summarize_seven_days_and_all_time`, `stats::ties_sort_by_tag_label_and_untagged_last`, `stats::last_seven_days_lists_oldest_to_today_with_zeros`, `stats::old_state_with_only_day_log_has_no_rows`.
- Tags, views, and focus routing in the app: `app::add_task_parses_tags_and_persists_them`, `app::add_task_ignores_tag_only_input_without_saving_or_clearing_text`, `app::inline_edit_composes_tags_and_updates_title_and_tags_together`, `app::f_key_opens_focus_only_from_main_neutral`, `app::open_focus_view_picks_initial_focus_from_idle_selection`, `app::focus_view_picker_keys_start_pause_stop_and_cycle`, `app::focus_view_flowtime_break_and_countdown_finish_stay_in_view`, `app::focus_view_ignores_global_shortcuts`, `app::stats_keys_cycle_ranges_and_close`, `app::stats_ignores_global_shortcuts`, `app::strip_nav_buttons_open_stats_and_focus_with_keys`, `app::opening_stats_and_focus_commits_edit_clears_feedback_and_reveals`, `app::timer_keeps_running_and_records_across_views`, plus updated `app::tab_cycle_matches_focus_order_and_filters_conditions` and `app::edit_commits_trims_reverts_empty_and_cancels`.
- Focus view helpers: `ui::focus::clock_text_matches_dial_ready_elapsed_and_remaining_values`, `ui::focus::picker_is_visible_only_while_idle`, `ui::focus::state_line_orders_notice_pause_break_due_break_focus_and_ready`.
- Stats view helpers: `ui::stats::bar_height_scales_zero_to_twenty_eight_with_four_px_floor`, `ui::stats::bucket_label_distinguishes_untagged_tag_from_untagged_bucket`, `ui::stats::notes_lists_empty_overlap_and_legacy_reasons_in_order`, `ui::stats::session_count_label_pluralizes`.
- Task row tags and composer: `ui::ledger::add_enabled_only_for_non_blank_text` (now parses title and tags), `ui::ledger::stacked_row_lines_fit_centered_without_overlap`.
- Top strip: `ui::top_strip::two_row_strip_places_nav_and_guards_focus_at_360`, `ui::top_strip::two_row_strip_keeps_focus_and_drag_clear_at_430_and_599`, `ui::top_strip::one_row_strip_at_600_places_nav_before_window_gap`, `ui::top_strip::one_row_strip_at_1000_keeps_focus_and_spans_drag`, `ui::top_strip::strip_height_switches_at_six_hundred_pixels`.
- Timer clock font: `theme::font_helpers_map_to_named_families` (asserts `clock(72.0).family == FontFamily::Name("clock")` and size), `ui::widgets::tabular_clock_cells_keep_clock_width_stable` (renders `11:11` and `04:47` in `TabularClock`, verifies equal total width, five cells, and fit at widths 10000, 100, and 250).
- Contrast and motion tests from the refresh still pass unchanged (`light_theme_text_tokens_meet_wcag_aa`, `dark_theme_text_tokens_meet_wcag_aa`, `interactive_text_states_meet_wcag_aa`, `sampled_widget_state_colors_meet_wcag_aa`, `window_glyphs_keep_contrast_across_interpolated_states`, `authoritative_durations_and_reduced_motion`, `reduced_motion_zeroes_egui_animation_time_and_full_restores_default`).

## Timer clock font override

The owner asked for the timer clock to look like the iOS Clock face rather than monospaced Spline Sans Mono. Implemented in commit `8bf1e1d` and recorded as an amendment in the design spec.

| Item | Evidence |
| :--- | :--- |
| Font and license | `assets/fonts/Inter-SemiBold.ttf` (static SemiBold, weight 600, no variable axis) under SIL OFL 1.1 with `assets/fonts/OFL-Inter.txt` (Copyright 2020 The Inter Project Authors, no reserved font name). Verified metadata: family `Inter SemiBold`, weight 600, digits 0-9 and colon present. Chosen as the closest open-licensed match to SF Pro after comparing Inter 500/600, Instrument Sans, Heebo, Noto Sans, Roboto, IBM Plex Sans, Mulish, Geist, and Figtree. |
| Scope | Only the two large clocks: Main dial clock and Focus view clock. `theme::clock(size)` returns family `"clock"` registered as `clock-semibold` with `sans_fallback`. Spline Sans Mono stays on the Stats big total, tag durations, 7-day day numbers, task logged time, `Focus today` duration, countdown value, and save path; Instrument Sans stays on all prose and labels. |
| Stable width | Inter's digits are proportional, so `ui::widgets::TabularClock` lays out each digit centered in a fixed-width cell sized to the widest digit 0 through 9, with the colon at natural width; `fit_clock_size` / `clock_width` measure that tabular width for auto-shrink. Main dial starts at 72 px (min 20), Focus clock starts at 112 px (min 36). The clock still never animates or rolls. |
| Visual check | Refreshed screenshots 02, 03, 05, 07, 08, 09, 17, 25 to 39 show the Inter clock in light and dark, at 430, 600, 1000, and 360 x 520; 09 and 35 show auto-shrink at the minimum width; 31 to 34, 38, 39 show the Focus clock across idle, running, paused, due, wide, and empty states. No clipping or horizontal shift observed while ticks changed (`24:59`, `26:05`, `23:27`). |

## Click-through: tags, Stats, Focus, strip, and shared paths

Live script results on this build: `check_tags.py` 10 / 10 PASS, `check_stats.py` 5 / 5 PASS (migration assertions) plus live screenshot captures for the Stats states, `check_focus.py` 15 / 15 PASS, `check_strip.py` 23 / 23 PASS. Raw outputs: `/tmp/opencode/verify10/out-{tags,stats,focus,strip}.txt`.

### Task tags and inline edit

| Element | Action | Observed |
| :--- | :--- | :--- |
| Composer mixed-case tags | Neutral `a`, paste `Fix API #Work #Deep`, `Enter` | Saved task title `Fix API`, tags `['work', 'deep']` (lowercased, parsed out of title). |
| Unicode tag | Paste `Fix bug #کار`, `Enter` | Saved title `Fix bug`, tags `['کار']` (screenshots 22 and 23 show `Fix bug` with `#کار` on the second line). |
| Punctuation stays | Paste `Issue #work, C# notes #`, `Enter` | Title `Issue #work, C# notes #`, tags `[]`; comma-attached, mid-word `#`, and bare `#` stay in the title. |
| Five-tag cap | Paste `A #one #two #three #four #five #six`, `Enter` | Title `A`, tags `['one', 'two', 'three', 'four', 'five']`; sixth tag dropped. |
| 24-char tag cap | Paste `Long #` + 30 `a` characters, `Enter` | Title `Long`, single tag of 24 `a` characters. |
| Tag-only input | Paste `#onlytag`, `Enter` with 5 existing tasks | Task count stayed 5; text stayed in the field; Add stayed disabled. Locked by `tags::parse_*`, `add_enabled_only_for_non_blank_text`, and `add_task_ignores_tag_only_input_without_saving_or_clearing_text`. Live capture `check-tag-only-kept.png`. |
| Replace after tag-only | `Select all`, paste `Real task #focus`, `Enter` | Saved title `Real task`, tags `['focus']`; the field is not stuck. |
| Row display | View curated task list light and dark, 430 | Tags render as plain muted `#work #deep` on a second line, never chips or pills; title/time/delete geometry preserved (screenshots 22, 23, 08). |
| Done-row tags | Done fold open on `Plan week` (`#work`) | Done title muted and struck; tag line muted and not struck (screenshots 22, 23, 08). |
| Inline edit composition | Scroll ledger, `E` on `Write spec` with tags `work`, `deep` | Edit field shows `Write spec #work #deep` (screenshot 24). Live: reopening on `Real task` and changing tags to `#focus #deep` saved (`Real task`, `['focus', 'deep']`), then changing to `#focus` saved (`Real task`, `['focus']`), one task changed each time. |
| Cancel and empty title | Inline edit `Esc`; commit text that parses to empty | Cancel keeps old title and tags; tag-only commit is ignored and leaves the task unchanged (tests `inline_edit_composes_tags_and_updates_title_and_tags_together`, `edit_commits_trims_reverts_empty_and_cancels`). |
| Save and reload | Close process and relaunch on the same data dir | Reloaded tasks identical to saved state (`tags/save-reload`, 6 tasks). |
| Active timer lock | While a timer is active | Inline edit remains locked as before; adding tasks still works; sessions snapshot the locked tags. |
| Accessibility | Source and tests | Row/widget AccessKit labels compose title and tags via `tags::labeled`; tests cover plain `#tag` helper output. |

### Legacy state migration

Seeded old-format `state.json` with no `tags` or `sessions` fields: version 1, task `Write spec` (logged 1800 s, pomodoros 1, no tags), `day_log` today 1800 s and yesterday 600 s, timer idle, settings unchanged.

| Step | Observed |
| :--- | :--- |
| Launch old file | No `state.json.bak` created, no recovery banner (`migration/no-bak-no-recovery`, directory listing `['state.json']`). `Write spec` tags backfilled as `[]` on the next save. |
| Stats before new session | Screenshot 28: `Today`, `30m`, `0 sessions`, no tag rows, `No tag rows in this range yet.`, `Older focus time stays in the total and has no tag rows.`; 7-day bars show the legacy day values (18 and 19 bars); `Back` focused. |
| Add tagged task | In Main, paste `Deep work #reading`, `Enter`; saved `('Deep work', ['reading'])` (`migration/add-tagged-task`). |
| Run and stop timer | Select task, `Enter`, wait about 2.3 s, `S`; saved `sessions[0]` = day `2026-12-19`, `secs >= 1`, `task_id 2`, `tags ['reading']`, `mode pomodoro` (`migration/session-recorded`). |
| Legacy time preserved | `day_log[today]` grew from 1800 to at least 1801 (`migration/legacy-total-kept`). Reopening Stats shows the new session count and `#reading` row while the old 1800 s remains in the general total and bars (capture `check-migration-stats-after-session.png` in `/tmp/opencode/verify10/shots`). |

### Stats view

Seeded fixture for screenshots 25 to 27 and 29: tasks `Write spec` (`work`, `deep`), `Read docs` (`reading`), `Plan week` (`work`, done), `Study map` (`study`); `day_log` today 2700 s, -1 900 s, -2 400 s, -5 1800 s, -10 3600 s; sessions today 600 s (`work`,`deep`), 300 s (`reading`), 180 s (no tags); -1 900 s (`work`); -2 400 s (`untagged`); -5 1800 s (`study`); -10 3600 s (`work`).

| Element | Action | Observed |
| :--- | :--- | :--- |
| Open Stats | Click top-strip `Stats` at `(260, 66)` at 430 | Opens Stats, `Back` focused; 220 ms slide/fade entry (instant under Reduced). |
| Today range | Read screenshot 25 | `45m` general total (`day_log` today 2700 s), `3 sessions`, rows `#deep 10m`, `#work 10m`, `#reading 5m`, `Untagged 3m`; overlap note and legacy note both visible; `Last 7 days` bars 13 to 19 with 14, 17, 18, 19 non-zero and 19 tallest. |
| 7 days range | Focus range with `Tab`, press `Right` | Screenshot 26: `1h 36m`, `6 sessions`, rows `#study 30m`, `#work 25m`, `#deep 10m`, `#untagged 6m`, `#reading 5m`, `Untagged 3m`; focus ring around range track; overlap and legacy notes visible. |
| All time range | Press `Right` again; also direct click on `All time` at `(345, 188)` | Screenshot 27: `2h 36m`, `7 sessions`, rows `#work 1h 25m`, `#study 30m`, `#deep 10m`, `#untagged 6m`, `#reading 5m`, `Untagged 3m`; all-time selected. |
| Range keyboard and wrap | `Left` / `Right`, `Enter` / `Space`, `Tab` / `Shift+Tab`, `Back` or `Esc`; reopen with `Enter` while `Stats` strip button focused | `Right` steps Today to 7 days to All time and wraps; arrows wrap; Enter/Space advances; Back click at `(386, 126)` and `Esc` close to Main focusing the `Stats` strip button; `Enter` reopens Stats at default `Today` (captures `check-stats-*` in `/tmp/opencode/verify10/shots`). Locked by `stats_keys_cycle_ranges_and_close` and `strip_nav_buttons_open_stats_and_focus_with_keys`. |
| Overlap and `#untagged` vs `Untagged` | Dark theme, 7 days (screenshot 29) | Tag `#untagged` (`ink`) is a separate row above the `Untagged` bucket (`ink_muted`); multi-tag session counts full seconds under both `#work` and `#deep`; overlap note shown. Locked by `bucket_label_distinguishes_untagged_tag_from_untagged_bucket`, `summarize_today_sessions_and_overlap`, `ties_sort_by_tag_label_and_untagged_last`. |
| Empty breakdown | Fresh empty state, Today (screenshot 30) | `0m`, `0 sessions`, seven baseline days 13 to 19, `No tag rows in this range yet.` only (no overlap or legacy note). |
| Legacy-only breakdown | Old state without sessions (screenshot 28) | Covered in migration table: total from `day_log`, `0 sessions`, empty-note plus `Older focus time stays in the total and has no tag rows.` Locked by `old_state_with_only_day_log_has_no_rows`. |
| 7-day mini row | Read screenshots 25 to 27, 29, 30; hover/label check | Seven columns ending today; bars scale linearly from 4 px to 28 px; zero days show baseline only; today's bar and day number in `ink`, others `ink_muted`; AccessKit label and hover text `YYYY-MM-DD · <duration>`; not interactive and not a Tab stop. Locked by `bar_height_scales_zero_to_twenty_eight_with_four_px_floor`, `last_seven_days_lists_oldest_to_today_with_zeros`. |
| Narrow and wide | 430 default, 360 x 520 verified in the Task 8 live pass, 1000 x 720 (screenshots 37) | Full-width column below 780, 560 px centered column at 1000 (x 220 to 780); no horizontal overflow at 430 or 1000. |
| Session count copy | Read screenshots and tests | `0 sessions`, `1 session`, `3 sessions`; `session_count_label_pluralizes`. |
| Notes order | Screenshots 25 to 29, tests | Empty note, overlap note, legacy note appear in that order when applicable; `notes_lists_empty_overlap_and_legacy_reasons_in_order`. |
| Timer continues | Start a timer, then visit Stats (also Settings and Focus) | Timer stayed `running` with the same `run_started_at`; live `timer-views/continues` plus `timer_keeps_running_and_records_across_views`. Global shortcuts ignored in Stats (`stats_ignores_global_shortcuts`). |

### Focus view

| Element | Action | Observed |
| :--- | :--- | :--- |
| Entry via `F` | Neutral `F` from Main | Opens Focus view with large Inter clock (`25:00`), `Pomodoro · Ready`, Start, and idle picker (screenshot 31). `F` is ignored outside Main neutral focus (`f_key_opens_focus_only_from_main_neutral`). |
| Entry via strip | Click `Focus` at `(313, 66)` at 430; also clicked at every strip test width | Opens Focus view (screenshot 38 via strip click then resize to 1000; check_strip passes at 360, 430, 599, 600, 1000). |
| Idle picker and selection | Idle with open tasks; `Tab` / `Shift+Tab`, `Down` / `Up` | Picker lists open tasks in ledger order as quiet 44 px rows with only titles; selected row uses `surface` + `line`, accent ring when picker focused; `Down`/`Up` move selection (`open_focus_view_picks_initial_focus_from_idle_selection`, live `check-focus-down-select`). |
| Start from picker | `Return` on picker row | Timer started on task 1 (`status running`, `task_id 1`, `run_started_at` set); screenshot 32 shows `24:59`, `Pomodoro · Focus`, bound task `Write spec`, Pause focused, Stop. Live `focus/start-from-picker`. |
| Picker absent while active | While running click former picker row `(200, 418)`; `Tab` cycle | Click had no effect; task and running state unchanged; Tab from cleared focus entered at Primary, not picker. Live `focus/no-picker-while-running`; locked by `picker_is_visible_only_while_idle`, `focus_view_picker_keys_start_pause_stop_and_cycle`. |
| Pause and resume | `Return` on focused Pause, then `Return` on Resume | Paused (`status paused`, `run_started_at null`, `elapsed_secs >= 1`); resume returned to `running` with a new `run_started_at`. Screenshots `check-focus-paused-light` and 33 (seeded dark paused at `23:25` with `Paused`, `Write spec`, Resume focused, Stop). |
| Stop logs session | `Tab` to Stop, `Return` | Timer idle, `task_id null`, one session recorded with `task_id 1`, tags `['work', 'deep']`, mode `pomodoro`. Live `focus/stop-logs-session`. |
| Escape and reopen | `Escape` from Focus view, then `Return` while `Focus` strip button focused | Escape returned to Main focusing `Focus` strip button; Enter reopened Focus (`check-focus-escape-main`, `check-focus-reopen`). Strip Focus click also opens from any view. |
| Click picker + Start | Click second picker row `(200, 462)`, click Start `(215, 323)` | Started on task 2 (`Read docs`, tags `['reading']`); live `focus/click-picker-and-start`. Click Stop at `(282, 346)` returned idle and appended second session for task 2 (`focus/click-stop`). |
| Empty picker | Fresh state with no open tasks (screenshot 39) | Shows `No open tasks. Add one in the timer view.`; Start is disabled with muted fill and `Select a task first` tooltip; Enter did nothing (`focus/empty-start-disabled`). |
| Pomodoro completion and `Skip break` | Preload Pomodoro running 1502 s ago; launch; open Focus; `Tab` to `Skip break`, `Return` | Catch-up logged 1500 s session (`tags ['work']`, mode `pomodoro`), task `logged_secs 1500`, `pomodoros 1`, timer in break phase running with `target_secs 300`, `cycle_done 1`; Skip break returned idle in focus phase with session count still 1 (`pomodoro/auto-break`, `pomodoro/skip-break-idle`). |
| Countdown completion | Preload Countdown target 300 s running 302 s ago; launch; open Focus; `Tab` and `Tab` | Completion returned idle in focus phase, logged one session (300 s, task 2, tags `['reading']`, mode `countdown`) (`countdown/completes-to-idle`); picker visible again in idle screenshots and focus normalized to primary (tests `focus_view_flowtime_break_and_countdown_finish_stay_in_view`). |
| Flowtime due and `Take a break` | Preload Flowtime focus running 1562 s ago; open Focus; click `Take a break` at `(305, 338)` | Screenshot 34: `26:05`, `Break is due`, bound task `Deep work`, moss `You have been at it 25m.` and `Take a break`; click logged one session (`secs >= 1560`, tags `['work']`, mode `flowtime`) and started a break with `target_secs 300`. Then `Tab` to `Skip break` and Enter returned idle without logging another session (`flowtime/take-break`, `flowtime/skip-break`). |
| Timer across views | Start timer, click Settings, Stats, Focus via strip, wait between | Timer stayed `running` with unchanged `run_started_at` in all views (`timer-views/started`, `timer-views/continues`); Focus global shortcuts (`S`) ignored (`focus_view_ignores_global_shortcuts`). |
| Minimum size | 360 x 520, 4 open tasks, open Focus, wheel scroll | Screenshot 35 fits the clock and controls without horizontal overflow; picker rows scroll (`check-focus-min-scrolled`). |
| Wide | 430 then resize to 1000 x 720 while active (screenshot 38) | `23:27`, `Pomodoro · Focus`, `Write spec`, Pause focused, Stop; column remains centered at 560 px. |
| State line priorities | Screenshots 31 to 34, 38, 39; tests | `{Mode} · Ready` idle, `{Mode} · Focus` running, `Paused`, `Break is due` while Flowtime due, `Break` during break, notices first; `state_line_orders_notice_pause_break_due_break_focus_and_ready`. |
| Clock values | Screenshots 31 to 34, 38; tests | Main dial and Focus clock show the same value (`clock_text_matches_dial_ready_elapsed_and_remaining_values`): ready duration idle, remaining time otherwise, elapsed focus for Flowtime. |

### Top strip navigation

`check_strip.py` 23 / 23 PASS. Nav button centers were computed from the layout (`Stats` 48 px, `Focus` 50 px, `Settings` 68 px wide; 4 px gaps; 20 px right inset on two rows, or 8 px before the 132 px window-button block on one row).

| Check | Widths | Observed |
| :--- | :--- | :--- |
| Strip height and bottom hairline | 360, 430, 599, 600, 1000 | Hairline rows measured at 86 to 87 on two-row widths and 42 to 43 at 600 and 1000; `strip_height_switches_at_six_hundred_pixels` locks 599 -> 88, 600 -> 44. Screenshots 36 (600 one-row, Stats focused) and 13/25 (430 two-row). |
| `Settings` click | all five widths | View changed on click at computed center for every width; `Esc` closed back to Main. |
| `Focus` click | all five widths | View changed on click at computed center for every width; `Esc` returned. |
| `Stats` click | all five widths | View changed on click at computed center for every width; `Esc` returned. |
| Geometry and no overlap | 360, 430, 599, 600, 1000 | Layout tests verify 44 px targets, non-overlap, inside strip, nav y at 44 (two-row) or 22 (one-row), drag regions disjoint from nav and window buttons, and `Focus today` omitted when a 200 px readout would collide. |
| `Focus today` normal values | 360, 430, 600, 1000 | Fits before nav with guard: `Focus today 45m` visible at 600 (screenshot 36), `Focus today 0m` at 360/430 in Focus/Stats screenshots 25, 31, 39. |
| Window buttons | 430 | Hover Min/Max active, clicks kept process alive under Xvfb (no window manager), Close exited (`window/minimize-keeps-alive`, `window/maximize-keeps-alive`, `window/close-exits`). |
| Keyboard reach | 600, 430 | `Stats`, `Focus`, `Settings` are in the Main Tab cycle after Secondary and before wrap; Enter/Space opens; `strip_nav_buttons_open_stats_and_focus_with_keys` and `tab_cycle_matches_focus_order_and_filters_conditions`. |

### Shared paths rechecked on this build

| Path | Evidence |
| :--- | :--- |
| Composer, add, inline edit, done fold, delete, active lock | Refreshed screenshots 02, 08, 09, 12, 16 to 18, 22 to 24; existing tests pass; composer hint now `Add a task… #tag`; Add disabled for tag-only. |
| Settings view | Refreshed screenshots 13, 14, 15, 21; Settings focus cycle, Escape return, Theme/Motion persistence, Copy path verified on the refresh branch and tests still pass; clicking Stats or Focus from Settings switches directly (live strip click tests and `opening_stats_and_focus_commits_edit_clears_feedback_and_reveals`). |
| Banners and persistence | Refreshed screenshots 10 (recovery) and 11 (save error); recovery and save error tests pass; legacy state without tags/sessions loads without recovery (`old_state_without_tags_and_sessions_loads_with_empty_defaults`, live migration). |
| Timer core | Session recording added at `timer::credit_focus`: Pomodoro work completion, Countdown completion, Flowtime `Take a break`, and stop on Running/Paused each record one session; breaks, `Skip break`, and zero-second stops record none; completion across midnight credits the completion day's local date. All 21 timer tests pass. |

## Layout and visual checks

Screenshots are in `docs/screenshots/`, captured from the release build with a clean window crop (1400 x 900 display, pointer hidden). Pixel sizes verified with PIL.

| File | Size and theme | Scenario |
| :--- | :--- | :--- |
| `01-empty-light.png` | 430 x 760 light | Empty state with refreshed two-row strip, disabled composer, idle dial, empty ledger copy |
| `02-tasks-light.png` | 430 x 760 light | Tasks with composer, focused selected row, Done fold open, dial in Inter |
| `03-pomodoro-running-light.png` | 430 x 760 light | Pomodoro running with collapsed mode track and Inter dial |
| `04-break-auto-light.png` | 430 x 760 light | Break auto-started after work completion with notice |
| `05-flowtime-due-light.png` | 430 x 760 light | Flowtime with `Break is due` and `Take a break` |
| `06-countdown-finished-light.png` | 430 x 760 light | Countdown finished and logged, idle |
| `07-dark-running.png` | 430 x 760 dark | Dark theme running with Inter dial |
| `08-wide-light.png` | 1000 x 720 light | Wide two-column layout, one-row strip, tag rows on open and done rows |
| `09-min-dark.png` | 360 x 520 dark | Minimum size dark, two-row strip, countdown stepper, shrunk Inter dial |
| `10-recovery-banner.png` | 430 x 760 light | Recovery banner after corrupt state |
| `11-save-error-banner.png` | 430 x 760 light | Save error banner with OS message while timer runs |
| `12-unicode-wrap-light.png` | 430 x 760 light | Long mixed-script title wrapping |
| `13-settings-light.png` | 430 x 760 light | Settings view light, Back focused |
| `14-settings-dark-reduced.png` | 430 x 760 dark | Settings Dark and Reduced selected |
| `15-settings-wide.png` | 1000 x 720 light | Settings centered at 560 px under one-row strip |
| `16-composer-typing.png` | 430 x 760 light | Composer typing, Add enabled in accent |
| `17-composer-hover.png` | 430 x 760 light | Composer hover state with Inter dial visible |
| `18-composer-focused.png` | 430 x 760 light | Empty composer focused with 2 px accent ring |
| `19-window-close-hover.png` | 430 x 760 light | Close button hover: danger fill, on-accent glyph |
| `20-window-close-pressed.png` | 430 x 760 light | Close button pressed: deeper fill, glyph shifted down |
| `21-settings-copied.png` | 430 x 760 light | Settings Copy path after activation: `Copied` label, focus ring |
| `22-tags-light.png` | 430 x 760 light | Tag rows in light theme with Done fold open (`#work #deep`, `#reading`, `#کار`, Done `Plan week` with `#work`) |
| `23-tags-dark.png` | 430 x 760 dark | Tag rows in dark theme with Done fold open |
| `24-inline-edit-tags.png` | 430 x 760 light | Inline edit composing `Write spec #work #deep` over tag rows |
| `25-stats-today-light.png` | 430 x 760 light | Stats Today: `45m`, `3 sessions`, 7-day bars, tag rows, overlap and legacy notes, Back focused |
| `26-stats-7days-light.png` | 430 x 760 light | Stats 7 days: `1h 36m`, `6 sessions`, tag rows, range track focused |
| `27-stats-alltime-light.png` | 430 x 760 light | Stats All time: `2h 36m`, `7 sessions`, tag rows |
| `28-stats-legacy-light.png` | 430 x 760 light | Legacy-only Stats: `30m`, `0 sessions`, no tag rows, empty and legacy notes |
| `29-stats-overlap-untagged-dark.png` | 430 x 760 dark | Stats 7 days dark: overlap note and `#untagged` row above `Untagged` bucket |
| `30-stats-empty-light.png` | 430 x 760 light | Empty Stats: `0m`, `0 sessions`, empty tag note |
| `31-focus-idle-light.png` | 430 x 760 light | Focus idle: Inter `25:00`, `Pomodoro · Ready`, Start, idle picker |
| `32-focus-running-light.png` | 430 x 760 light | Focus running: `24:59`, `Pomodoro · Focus`, bound task, Pause and Stop |
| `33-focus-paused-dark.png` | 430 x 760 dark | Focus paused dark: `23:25`, `Paused`, bound task, Resume and Stop |
| `34-focus-due-light.png` | 430 x 760 light | Focus Flowtime break due: `26:05`, `Break is due`, bound task, `You have been at it 25m.`, `Take a break` |
| `35-focus-min-light.png` | 360 x 520 light | Focus at minimum size with 4 open tasks, picker scrolling, clock fitted |
| `36-strip-600-light.png` | 600 x 720 light | One-row strip at 600 px with Stats focused and all three nav buttons visible |
| `37-stats-wide-light.png` | 1000 x 720 light | Stats centered at 560 px under one-row strip |
| `38-focus-wide-light.png` | 1000 x 720 light | Focus running wide: `23:27`, Pause focused, Stop |
| `39-focus-empty-light.png` | 430 x 760 light | Focus idle with no open tasks: empty picker copy and disabled Start |

Additional live captures kept outside the repo in `/tmp/opencode/verify10/shots`: `check-tag-only-kept.png`, `tags-inline-edit.png`, `check-migration-stats-after-session.png`, `check-stats-*` (range click, Back, Escape return, reopen default), `check-focus-*` (Tab cycle, Down select, pause, running secondary, stop, Escape return, reopen, break auto/skip, countdown finish, Flowtime due/take break/skip, paused dark, min scroll, wide). The full pre-crop desktop frames were discarded.

## Live limitations

- Xvfb has no window manager: real dragging, double-click maximize, minimize/restore visuals, and `BeginResize` edge drags need a desktop check. Borderless hints and window buttons were exercised (Minimize and Maximize left the process alive; Close exited), and synthetic resizes covered 360 x 520 through 1000 x 720.
- No cursor image capture under Xvfb; cursor choices are verified in source and tests.
- No screen-reader bridge under Xvfb; AccessKit roles, labels, enabled/selected states for rows, tags, stats bars, Focus clock, picker, nav, and window buttons are verified in source and unit tests, not a full screen-reader pass.
- Clipboard paste used a Python Xlib selection owner because `xclip`/`xsel` are not installed.
- Windows was compile-checked only (`cargo check --target x86_64-pc-windows-gnu`); no Windows executable was built or run.
- Scrollbars are intentionally hidden, so there is no persistent scroll position indicator; wheel and focus reveal still scroll (seen in screenshot 35 and live scroll checks).
- Font choice: Inter SemiBold approximates the iOS Clock look using an open license; it is not SF Pro, and the cell layout centers each proportional digit rather than rounding digit outlines. No digit roll or clock animation is implemented by design.
- The clock font override is limited to the Main dial and Focus view clocks; Spline Sans Mono stays on all other numeric readouts.

## Contrast audit

The palette tokens and interactive state mixes are unchanged from the UI refresh; no new color tokens were added. Thresholds: 4.5:1 for normal text and 3:1 for large text and non-text UI indicators (WCAG 2.2 AA). Existing token ratios still hold and are locked by the theme, widget-state, and window-glyph tests.

| Pair (foreground on background) | Light | Dark | Result |
| :--- | ---: | ---: | :--- |
| Ink on background (titles, clock digits, tag labels, active text) | 14.59 | 15.48 | Pass |
| Ink on surface (selected picker row, typed composer text) | 15.90 | 14.11 | Pass |
| Muted on background (tag line, Stats notes, state line, bound task, hints, inactive day numbers) | 4.96 | 6.88 | Pass |
| Muted on surface (selected picker secondary text, disabled controls) | 5.41 | 6.27 | Pass |
| Rest on background (break label, `Break is due`, `Take a break` text button, due prompt) | 4.94 | 6.79 | Pass |
| Rest on surface (break status on surface) | 5.38 | 6.19 | Pass |
| On accent on accent (enabled Start/Pause/Resume) | 4.61 | 5.51 | Pass |
| Background on ink (active Stats range segment, active mode segment) | 14.59 | 15.48 | Pass |
| Accent on background (focus ring, non-text) | 4.14 | 5.51 | Pass (non-text, at least 3:1) |
| Accent on surface (picker focus ring, non-text) | 4.51 | 5.02 | Pass (non-text, at least 3:1) |
| On rest on rest (break segment) | 5.28 | 6.79 | Pass |
| Danger on background (error banner, delete hover) | 6.49 | 7.29 | Pass |
| Hairline on background / surface (decorative separators and baselines) | 1.31 / 1.43 | 1.39 / 1.27 | Exempt, decorative only |

Tags render in Instrument Sans muted text on the paper background (no colored tag backgrounds); `Untagged` uses muted ink; progress bars use `ink_muted` with today in `ink`. No text or indicator pair on the new views falls below these thresholds.

## Whole-branch review

A fresh-context review of the whole branch (`118adf9..8d010b9`, 14 commits) ran on 2026-12-19 with the review package at `.superpowers/sdd/2026-12-18-ammolite-tags-stats-focus/review-118adf9..8d010b9.diff`. Verdict: **Ready to merge (Yes)**. No Critical or Important findings.

Strengths recorded: pure, well-tested tag and stats helpers with saturating sums and legacy reconciliation; session snapshots taken at credit time so later tag edits cannot rewrite history; breaks and zero-second credits record nothing; Focus view picker absent from layout, Tab order, keys, pointer, and AccessKit while active; Inter clock amendment scoped to the two big clocks; top-strip geometry and drag exclusions pinned by tests; verification docs match the tree (127 tests, 39 screenshots, Inter metadata, no em dash or TODO markers).

Declined to judge by the reviewer:

- Live interactive UI runs (Xvfb/XTest scripts and click-through tables) were not re-executed; judged from source, unit tests, and this document. The implementer ran them on the release build as recorded above.
- Real screen-reader behavior and native Windows runtime launch were not exercised; only source AccessKit wiring and the `x86_64-pc-windows-gnu` compile check were verified.
- Screenshot pixel fidelity was not re-inspected; only file existence, dimensions, and documentation mapping were checked.

Minor findings deferred to the SDD ledger (no behavioral or spec impact):

1. `src/ui/mod.rs:232-235`: dead `#[allow(dead_code)] fn today_secs` pre-existing on the base commit, duplicated inline at `src/ui/top_strip.rs:193`. Left untouched on this branch to keep the verified surface stable; delete the helper and its unused `today_key` import in a later cleanup.
2. `src/ui/focus.rs:166-177` and `src/ui/top_strip.rs:203-209`: painted informational galleys (bound task title in active Focus view, top-strip wordmark and `Focus today` line) do not expose their own AccessKit nodes, unlike the clock, state line, nav buttons, and Stats labels. Not required by the spec; consider adding a hover-sense rect with `WidgetInfo::labeled(Role::Label, ...)` later, or document them as decorative.

## Antislop Delivery Gate

Mode: DURING, run before delivery against the branch diff, live checks, and refreshed docs. Every item below is PASS. No FAIL items.

### Block 1: Hard Gate (all answers must be no)

- R-02 PASS: no em dash (U+2014) in UI copy, `README.md`, `docs/` (including spec and plan), `DESIGN.md`, or `src/`; verified with `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` returning empty. The spec amendment uses hyphens and middle dots; the plan never quotes the character.
- R-03 PASS: no horizontal overflow or clipped text at 360 x 520, 430 x 760, 600 x 720, or 1000 x 720 in light or dark; screenshots 01 to 39; long and mixed-script titles wrap or ellipsize (12), tags truncate on the row width (22, 23), Stats notes wrap (25 to 30), Focus picker scrolls at minimum (35), wide columns stay capped (37, 38); 44 px targets on composer, Add, plus, rows, checkboxes, row delete, done rows, stepper, primary, secondary, `Take a break`, strip `Stats`/`Focus`/`Settings`, `Back`, range segments, picker rows, Focus buttons, and window buttons.
- R-17 PASS: every displayed number comes from real state: timer clock, `Focus today`, task logged times, `day_log` totals, session counts, tag durations, 7-day bars and day numbers, cycle count, countdown minutes. No marketing or performance statistics appear.
- R-18 PASS: no testimonials, avatars, names, job titles, or reviews anywhere in the app, README, or docs.
- R-23 PASS: no invented logo, icon, photo, illustration, or avatar. The wordmark is plain text `Ammolite`; fonts are open-licensed OFL families with license files (Instrument Sans, Spline Sans Mono, and the owner-requested Inter SemiBold clock); painted marks are functional controls (window glyphs, plus, delete `×`, stepper `−`/`+`, checkbox, disclosure triangle).
- R-24 PASS: single-window app; no navbar, links, or routes. The only view changes are the in-window Stats, Focus, and Settings views with `Back`/`Esc`; no dead navigation.
- R-25 PASS: contrast table above; existing theme and widget tests lock all token pairs; new views reuse the tested tokens, with clock digits in `ink` and muted notes on background or surface at 4.96:1 or higher in both themes; focus rings and picker rings exceed 3:1.
- R-26 PASS: every interactive element in the click-through tables works: composer and inline edit tags, row selection, checkbox, done fold, delete, mode track, stepper, primary, secondary, `Take a break`, strip nav, Back, range track, Focus picker rows, Focus buttons, Settings controls, banners, window buttons. Disabled Start shows `Select a task first`; disabled Add ignores clicks; tag-only Enter is a deliberate no-op with text preserved; no dead controls and no TODO/FIXME stubs in `src/`.
- R-27 PASS: empty states exist for the ledger (01, 39), Stats (`0m`, `0 sessions`, `No tag rows in this range yet.` in 30), and Focus (`No open tasks. Add one in the timer view.` in 39); disabled Add and Start states, recovery banner (10), save error banner (11), focus, hover, pressed, selected, done, locked, break, paused, and legacy-migration states were exercised live or by test.
- R-28 PASS: no FAQ exists.
- R-32 PASS: full keyboard operation: Tab and Shift+Tab order and wrap in Main, Stats, Focus, and Settings with a visible 2 px accent ring; Enter/Space activation; arrows for selection, stepping, and range switching; `Esc` back to neutral or to Main focusing the owning strip button; letter shortcuts (`A`, `F`, `E`, `D`, `S`, `B`, `T`, `1/2/3`); composer and inline edit keys; picker keys. Locked by `tab_cycle_matches_focus_order_and_filters_conditions`, `stats_keys_cycle_ranges_and_close`, `focus_view_picker_keys_start_pause_stop_and_cycle`, `strip_nav_buttons_open_stats_and_focus_with_keys`, `f_key_opens_focus_only_from_main_neutral`, and `settings_keys_select_toggle_copy_and_persist`. Window buttons are an intentional pointer/AccessKit exception documented in `DESIGN.md` with OS window shortcuts as the keyboard path.
- R-33 PASS: all UI and behavior are written in `src/`; no external script or runtime style patching; fonts are embedded at compile time; no network use.
- R-34 PASS: light theme exercised in 01 to 06, 08, 10 to 13, 15 to 32, 34 to 39; dark theme exercised in 07, 09, 14, 23, 29, 33; both themes render dial, tags, Stats, Focus, Settings, composer, banners, and layouts without broken contrast or layout.
- R-35 PASS: release binary built and run; click-through tables record every new element with live state, saved JSON, screenshots, or test evidence; `check_tags` 10/10, migration 5/5, `check_focus` 15/15, `check_strip` 23/23; 127 tests pass, clippy clean, fmt clean, Windows cross-check passes.
- R-36 PASS: no security, compliance, performance, or customer claims appear in the app or README; only measured facts are recorded, and unverified platform behavior (window manager, screen reader, Windows runtime) is marked as a limitation.
- R-37 PASS: `DESIGN.md` declares direction, brief, semantic tension, and dials `Dial: ENERGY 2 / RHYTHM 2 / MOTION 2` with references and translation table; the tags/Stats/Focus spec was approved before implementation and amended in writing for the owner's timer font change.
- R-38 PASS: no fabricated testimonials, features, statistics, ghost links, or team content; task titles and fixtures are sample user data, not claims, and Stats figures are computed from fixture `day_log` and `sessions`.
- R-39 PASS: native desktop controls use egui and AccessKit `widget_info`: nav buttons are labelled text buttons with hover underline and focus rings; Stats segments report radio role and selected state; task rows include tags in their labels; Stats bars expose `YYYY-MM-DD · <duration>`; Focus view exposes clock text and state line; picker rows expose labels and are absent from AccessKit while active; buttons report labels and enabled/disabled states with pointing cursors where clickable; text fields expose values and hints; hover, pressed, focused, selected, disabled, and empty states exist throughout (screenshots 01 to 39, tests). Reduced motion is a first-class setting: custom durations and egui `animation_time` become zero; transitions are at most 220 ms and never loop. Native window title is `Ammolite` or `{m:ss} · Ammolite`. No web document, media, or zoom concerns apply.
- R-40 PASS: no media elements, third-party scripts, or late content; repaint is requested only during active timers, active transitions, or the 2 second copied feedback; no unmeasured performance claim is shown.

### Block 2: Purpose-Gate (technique allowed, reason required)

- R-01 PASS: no gradients and no glows; flat palette tokens from `DESIGN.md`; no ambient or glow animation.
- R-04 PASS: no icon library and no decorative icons; only functional glyphs: plus, delete `×`, stepper `−`/`+`, disclosure triangle, checkbox mark, 7-day bars, and painted window Minimize/Maximize/Restore/Close marks, each a direct control or data mark; geometry written in `DESIGN.md`.
- R-06 PASS: Instrument Sans is the UI voice, Spline Sans Mono is reserved for standalone numeric readouts outside the big clocks, and Inter SemiBold is the owner-requested iOS Clock-like face for the two large timer clocks only. All three choices, the comparison, the fixed-width cell rationale, and the OFL licenses are written in `DESIGN.md` and the spec amendment; no uppercase tracked labels, no large monospace headings.
- R-07 PASS: no background pattern, grid, graph paper, or texture; warm paper and dim room surfaces are flat; the 60-block dial ring is a functional progress instrument, not decoration.
- R-08 PASS: no decorative arrows on buttons; primary actions are words `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Stats`, `Focus`, `Settings`, `Dismiss`. The disclosure triangle and stepper marks are functional.
- R-09 PASS: no capsule badges or pills; tags are plain text on a second line, not chips; radii are 6 px for controls and tracks, 4 px for inline Add, 2 px for fields/ticks/rows/banners, and square for window buttons.
- R-10 PASS: no glassmorphism, blur, or transparency; window is opaque and square.
- R-12 PASS: no shadows; depth comes from surface tint and 1 px hairlines, including Stats rows, picker rows, and Stats bar baseline.
- R-13 PASS: no glow effects; motion is limited to color/opacity/height crossfades and a 10 px view entry slide.
- R-14 PASS: no feature-card grid; ledger rows are hairline list rows, Stats is a ruled single column with full-width tag rows, Focus is one clock plus quiet picker rows, Settings is a ruled form column.
- R-19 PASS: no template animations (no fade-up, float, bounce, scale loops, digit roll, or looping motion). Motion follows MOTION 2 with the five authoritative durations in `src/motion.rs`; Stats and Focus data appear at final state; mode track collapse and view entry have state reasons; Reduced makes every duration and egui animation instant.
- R-22 PASS: no illustrations or stock art; only painted functional marks, the 60-block ring, and data bars.

### Block 3: Liveliness (all answers must be yes)

- Dials explicit: YES, `DESIGN.md` sets `Dial: ENERGY 2 / RHYTHM 2 / MOTION 2` and lists authoritative motion constants.
- Output consistent with dials: YES, one focal point per view (dial, Stats total, Focus clock, Settings title), stable two-column shell at wide sizes, quiet picker and ruled rows, short functional transitions with stated reasons, no looping motion.
- Focal point per screen: YES, the 60-block dial and Inter clock dominate Main, the big total leads Stats, the big Inter clock leads Focus view, and the `Settings` title leads Settings.
- Whitespace structural: YES, spacing separates clock, state, controls, picker, notes, and rows; Stats and Settings use hairlines and consistent rhythm; tag lines sit quietly under titles.
- One deliberate accent: YES, signal orange is reserved for focus progress, primary buttons, active segments, Add enabled, bound marker, focus ring, and break-due cue; moss marks rest, breaks, and the Flowtime due prompt; danger marks delete hover, Close hover, and error text.
- Identity motif: YES, the 60-block segmented ring repeats as break progress and cycle squares; Spline Sans Mono readouts, Inter clocks, warm paper hairlines, plain-text `#tag` rows, and painted window glyphs extend the desk-instrument identity.
- Design Read declared before generation: YES, `DESIGN.md` records brief, semantic tension, references and translation table, palette, type roles, and dials; both the refresh spec and the tags/Stats/Focus spec were approved before implementation.

### Block 4: Craftsmanship and Quality Locks (all answers must be no)

- C-1 PASS: every visual and copy choice traces to `DESIGN.md` or the approved specs: warm paper tokens, hairlines, Instrument Sans/Spline Sans Mono split, Inter clock amendment, plain-text tags on a second row, ruled Stats column with bars and tag rows, quiet Focus view with idle-only picker, text-button strip nav; no AI-default styling.
- C-2 PASS: every interactive element works and appears in the click-through tables: composer, Add, rows, checkboxes, inline edit, delete, done fold, done rows, mode track, stepper, primary, secondary, `Take a break`, strip `Stats`/`Focus`/`Settings`, Back, range track, Focus picker, Focus buttons, Settings controls, Dismiss, Minimize, Maximize/Restore, Close; no dead controls.
- C-3 PASS: no filler sections; every area has a product job (strip, banners, Main console/ledger, Stats ranges/7-day compare/tag breakdown, Focus clock/picker, Settings Appearance/Motion/Data).
- C-4 PASS: verified across empty, tasks, running, paused, break, Flowtime due, Take a break, countdown finished, tags light/dark, inline edit with tags, Stats ranges light/dark, legacy-only, overlap, empty Stats, Focus idle/running/paused/due/empty, 360 x 520, 600, 1000, both themes, and keyboard-only; desktop window manager behavior is documented as an environment limitation.
- C-5 PASS: no fabricated testimonials, statistics, or claims; all copy is labels, hints, real computable timer/Stats state, or OS errors; README and verification distinguish measured facts from unverified platform checks.
- R-05 PASS: no web landing template; layout is an instrument console, paper ledger, ruled Stats column, and single-clock Focus view matching RHYTHM 2.
- R-11 PASS: radii vary by role: 6 px controls and tracks, 4 px inline Add, 2 px fields/ticks/rows/banners, 0 px window buttons; tags are not chips.
- R-15 PASS: CTAs are specific: `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Settings`, `Stats`, `Focus`, `Dismiss`.
- R-16 PASS: no buzzwords or marketing language in UI copy or README; copy is plain labels, hints, and OS errors.
- R-20 PASS: removing the name still leaves the segmented ring instrument, warm paper palette, Inter clock, plain-text tag rows, hairline ledger, ruled Stats, and painted window glyphs; not a generic timer or analytics template.
- R-21 PASS: light warm paper is the default; dark is an explicit Settings choice and `T` shortcut, persisted and exercised in 07, 09, 14, 23, 29, 33 and live runs; not forced or deferred.
- R-29 PASS: palette remains the defined token system in `DESIGN.md`: two core colors plus one accent, with ink, muted, line, on-accent, rest, on-rest, danger; no new tokens were added for tags, Stats, Focus, or the clock font.
- R-30 PASS: no resemblance to a known product clone; direction is a precision desk timer and paper ledger with experimental hybrid stats, not a dashboard or web app template.
- R-31 PASS: each major branch decision has a one-line reason in `DESIGN.md` or the spec: per-session tag snapshots to keep Stats honest after edits; tags as plain second-line text to avoid chip clutter; legacy `day_log` kept in general totals while tag rows use sessions; hybrid Stats with a transient range for low-commitment review; Focus view as an in-window presentation with an idle-only picker to keep one quiet timer; strip text buttons at both widths to hold navigation without a sidebar; Inter SemiBold on fixed-width cells to satisfy the owner's iOS Clock-like request without horizontal tick jitter.
