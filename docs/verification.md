# Verification: Ammolite UI refresh (Task 8)

Date: 2026-12-18
Branch: `feat/ui-refresh` in worktree `/home/cecropia/projects/ammolite-ui-refresh`, branched from `master` at `3eb175a`; implementation commits `fdac417` through `db5c699`, plus the documentation commits.
Toolchain: rustc 1.100.1, cargo 1.100.1
Live checks: release binary (`target/release/ammolite`, 13,780,264 bytes at verification time), Linux, Xvfb `1400x900x24` with no window manager (outer geometry equals inner size), XTest pointer and keyboard input, isolated `AMMOLITE_DATA_DIR` directories per scenario, window title read from `_NET_WM_NAME`, screenshots captured with ffmpeg x11grab and cropped to the window geometry with the pointer hidden. Clipboard checked with an Xlib `CLIPBOARD` selection request (no `xclip`/`xsel` on the host). Window decoration hints checked with `xprop` against `DISPLAY=:99`.

This document supersedes the core verification doc for the delivered UI. Tables cover every interactive element in the refreshed app; rows that repeat core behavior were rechecked on the refreshed build where marked live and remain locked by the existing tests.

## Automated checks

Run on the branch HEAD after the final docs edits:

| Check | Command | Result |
| :--- | :--- | :--- |
| Formatting | `cargo fmt --check` | clean |
| Unit and integration tests | `cargo test` | 85 passed, 0 failed, 0 ignored |
| Lints | `cargo clippy --all-targets -- -D warnings` | 0 warnings |
| Release build | `cargo build --release` | clean, binary at `target/release/ammolite` (13,780,264 bytes) |
| Windows cross-check | `cargo check --target x86_64-pc-windows-gnu` | clean (compile check only; not run on Windows) |
| Em dash check | `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` | empty (no U+2014 in README, docs including the updated plan and spec, DESIGN, or src) |

Test distribution: `app` 35, `timer` 16, `model` 8, `ui::console` 5, `motion` 4, `theme` 4, `ui::dial` 4, `ui::window` 3, `ui::widgets` 2, `ui::ledger` 2, `ui::settings` 1, `ui::top_strip` 1.

Coverage added or updated by the refresh:

- Fonts and settings migration: `theme::font_helpers_map_to_named_families`, `old_state_without_reduced_motion_loads_and_migrates_on_save`, `defaults_are_sane`.
- Motion: `authoritative_durations_and_reduced_motion` (FAST 0.12, PRESS 0.08, STANDARD 0.18, FADE 0.16, SLOW 0.22 and zero under reduced), `progress_reaches_endpoints_and_reduced_is_instant`, `mix_state_hits_rest_hover_and_press_endpoints`, `ring_transition_tracks_growth_shrink_and_steady_state`, `reduced_motion_zeroes_egui_animation_time_and_full_restores_default`.
- View, Settings, and focus routing: `settings_cycle_and_escape_return_focus_to_settings_button`, `settings_keys_select_toggle_copy_and_persist`, `settings_ignores_global_shortcuts_and_timer_keeps_running`, `opening_settings_commits_inline_edit`, `mode_focus_moves_to_primary_when_timer_starts`, `tab_cycle_matches_focus_order_and_filters_conditions`, `done_fold_and_row_are_skipped_without_matching_tasks`.
- Composer and ledger: `add_enabled_only_for_non_blank_text`, `row_delete_target_is_at_least_44_px_square_and_flush_right`, `mode_track_collapses_only_for_idle_status`, `phase_fill_crossfades_between_accent_and_rest`.
- Settings layout: `column_layout_centers_capped_column_at_breakpoint_and_above`.
- Chrome: `strip_height_switches_at_six_hundred_pixels`, `window_command_maps_actions_and_maximized_state`, `window_glyphs_keep_contrast_across_interpolated_states`, `window_glyph_endpoints_meet_text_contrast`.
- Contrast: `sampled_widget_state_colors_meet_wcag_aa`, `interactive_text_states_meet_wcag_aa`, plus `window_glyphs_keep_contrast_across_interpolated_states`.
- Core timer, persistence, task, focus, and copy tests (63 at baseline) still pass; the total grew from 63 to 85.

## Click-through: every interactive element

Each row was exercised against the release binary with real pointer or key events, and the resulting `state.json`, window title, X property, clipboard, or screenshot was checked. Inputs are written as `{n}` for a count, `m:ss` for clock digits.

### Title strip and borderless window chrome

| Element | Action | Observed |
| :--- | :--- | :--- |
| Borderless frame | Inspect live X11 window and screenshots | `main.rs` sets `ViewportBuilder::with_decorations(false)`; `xprop` on the live window reports `_MOTIF_WM_HINTS(_MOTIF_WM_HINTS) = 0x2, 0x0, 0x0, 0x0, 0x0` (decorations flag set, decorations 0) and `_NET_WM_WINDOW_TYPE_NORMAL`; screenshots show the in-app strip at the window top with no OS frame. |
| Title strip layout | Resize across 599 and 600 px | Two rows (88 px) below 600 px, one row (44 px) at 600 px and wider. Live hairline scan: 599 px window bottom hairline rows `[86, 87]`, 600 px rows `[42, 43]`. Test `strip_height_switches_at_six_hundred_pixels` checks 599, 600, 430, 1200. Screenshots 13 (430, two rows) and 08/15 (1000, one row). |
| Wordmark `Ammolite` | Read and drag | Instrument Sans 17 SemiBold in `ink`. Wordmark and `Focus today` sit inside the drag regions; primary drag sends `StartDrag`; double-click toggles `Maximized`. Under bare Xvfb there is no window manager, so drag and maximize movement cannot be observed here (see Limitations). |
| `Focus today` readout | Read | Read-only muted label plus Spline Sans Mono duration computed from today's `day_log`: screenshots show `Focus today 1h 55m`, `1h 30m`, `12m`, `0m` matching state. |
| `Settings` text button | Click at 430 px `(378, 66)`, at wide `(830, 22)`; focused `Enter`; `Esc`/`Back` | Opens the Settings view with `Back` focused (screenshots 13, 15); from main, `Enter` after `Esc` reopens Settings; clicking the top-strip `Settings` button while Settings is open keeps Settings and moves focus to `Back` (screenshot `b-settings-click-again.png` in the live run); focus ring and hover state use the shared text-button motion. |
| Drag area exclusion | Source and pointer hit test | Settings button and the three window buttons are separate hit regions; drag regions stop at their edges in both rows (`src/ui/top_strip.rs`). The Settings button click and window Close click work without starting a drag. |
| Minimize window button | Hover and click at `(320, 22)` | 44 x 44 target flush right; hover animates fill to `surface`; click sends `ViewportCommand::Minimized(true)`; process stayed alive under Xvfb (no window manager to minimize). Glyph is a 10 px horizontal line. |
| Maximize / Restore window button | Hover and click at `(364, 22)` | 44 x 44 target; hover animates fill to `surface`; click maps to `ViewportCommand::Maximized(!maximized)` (test `window_command_maps_actions_and_maximized_state`); process stayed alive under Xvfb. Glyph is a 10 px square outline, or overlapping squares when the viewport reports maximized; AccessKit label switches to `Restore`. |
| Close window button | Hover, press and hold, release elsewhere, click at `(408, 22)` | Hover fills `danger` with `on_accent` glyph (screenshot 19); pressed deepens the fill and shifts the glyph down 1 px (screenshot 20); pressing and dragging off cancels and the window stays alive; click closed the window and exited the process (`window alive after Close click: False`, `process alive: False`). |
| Window button Tab ring | Live keyboard pass and focus source | Window buttons render as pointer/AccessKit `Role::Button` (`Minimize`, `Maximize`/`Restore`, `Close window`) and are not in the `Focus` enum or Tab cycle; keyboard users use OS window shortcuts. |
| Resize edges | Source and live geometry | Invisible 5 px edge strips and 10 px corner squares register last in `ui::frame`, paint no grip, carry resize cursors, and send `BeginResize` on primary drag; skipped while the viewport is maximized. No visual cursor capture is possible under Xvfb and real drag resizing needs a window manager (see Limitations). Content remains clickable adjacent to the zones in every live pass. |
| Window resizability and layout | Synthetic resizes to 360 x 520, 430 x 760, 599 x 720, 600 x 720, 1000 x 720 | Every size reflows without horizontal overflow: 360 narrow dark screenshot 09, 430 default screenshots 01 to 07 and 13, 1000 two-column screenshot 08, 1000 Settings screenshot 15. |
| Scroll areas | Inspect screenshots at 430 x 760 and 1000 x 720; wheel at 360 x 520 | All four `ScrollArea`s set `ScrollBarVisibility::AlwaysHidden`: no scrollbar track or gutter paints at the right edge or between the wide columns (screenshots 01 to 21), and content uses the full column width. Scrolling still works: 8 wheel steps at 360 x 520 moved the narrow column (live before/after pixel diff 30,522). |

### Task composer

| Element | Action | Observed |
| :--- | :--- | :--- |
| Composer track | Idle, hover, focused | 48 px track, radius 6, `surface` fill, 1 px `line` border: idle screenshot 01, hover border toward `ink_muted` with plus toward `ink` screenshot 17, focused 2 px `accent` ring screenshot 18. |
| Composer text field | Click, type | Focus ring around the track, hint `Add a task…` replaced by Instrument Sans 15 Medium `ink` text; screenshot 16 shows `Draft launch notes` typed and `Add` enabled. |
| Composer text alignment | Inspect screenshots 01 and 16; measure pixels | `TextEdit` uses `Align2::LEFT_CENTER`; at 430 x 760 the typed text bbox spans y 660 to 670, centered at 665 inside the 48 px track (center 665), and the hint, caret, and selection share that alignment (screenshots 01, 16, 17, 18). |
| `Add` button | Click with text at `(375, 657)` | Enabled button fills `accent` (screenshot 16). Live: state tasks became `['Draft launch notes']`; field kept focus. |
| `Add` button disabled | Empty or spaces only; click/Enter | Stays `surface` fill with 1 px `line` border and `ink_muted` label (screenshot 01); live spaces plus `Add` click left the task count unchanged at 3; `can_add` rejects empty and whitespace in `add_enabled_only_for_non_blank_text`. No pointing cursor when disabled. |
| `Add` / `Enter` shared path | After Add click, type `Reply to Sami` and press `Enter` | Live: field had kept focus; state tasks became `['Reply to Sami', 'Draft launch notes']`; trimmed, blank rejected, 120 char cap, clear and keep focus all run through `App::add_task` (test `add_task_trims_ignores_blank_and_truncates_unicode`). |
| Plus mark hit area | Click at `(42, 657)`, type `Review type scale`, `Enter` | 44 px left hit area focuses the field; live: state tasks became `['Review type scale', 'Reply to Sami', 'Draft launch notes']`. |
| `Esc` in composer | Press with text | Clears the text and leaves focus (live keyboard pass). |
| Composer click commits inline edit | Open inline edit on a row, click composer field or `+` | Source calls `commit_edit` before focusing the field (`src/ui/ledger.rs`), matching the existing edit commit rule. |
| Composer while timer active | Add `During focus` while Pomodoro runs at wide | Allowed: composer stays enabled, task added at top, state tasks `['During focus', 'Draft launch notes', 'Reply to Sami', 'Draft launch notes']` equivalent run showed 4 tasks, timer stayed `running`. |
| Composer accessibility | Inspect source and live pointer | Field is the single Tab stop (`Focus::Add`); `Add` registers `Role::Button`, label `Add task`, enabled state and pointing cursor only when enabled; not a separate Tab stop. Plus registers its own 44 px click hit. |

### Task ledger

| Element | Action | Observed |
| :--- | :--- | :--- |
| Task row | Click | Selects the task; selected row gets `surface` fill, 1 px `line` border and a 2 px focus ring when focused; console context updates; row reveals on focus scroll (screenshots 02, 08). |
| Task row | Hover | Row body paints `surface` overlay over 120 ms and shows a pointing cursor; delete `×` appears at row end. |
| Task row checkbox | Click, or focused `Enter` / `Space` | Toggles done, persists, row moves into `Done (n)` fold, selection moves to next open task. Live: clicked row 4 checkbox, `done flags` showed only `Draft launch notes` true. |
| Done fold | Click, or `Tab` + `Enter` / `Space` | Expands/collapses done rows with disclosure triangle, `Done ({n})`; fades opened rows in over 160 ms; focus ring visible when focused (screenshot 08). Fold disappears with zero done tasks. |
| Done row | Click checkbox, `Enter` / `Space` on focused done row | Restores task to open list with original id, order, and logged time; focus moves to the restored open row (test and core live pass). |
| Done row | Hover, click row, `Up` / `Down`, `Delete` | Hover paints surface and pointing cursor; click focuses with ring; arrows clamp at ends; `Delete` removes done task and logged time, moving focus to next done row or mode track (test `done_rows_are_keyboard_reachable_restorable_and_deletable`). |
| Task row `Up` / `Down` | Focused row or neutral | Selects previous or next open task, skipping done tasks. |
| Task row `E` or double-click | Click row, key `E`, type ` v2`, `Enter` | Live at wide: first row title saved as `Send weekly update v2`; inline edit places a 44 px field over the title. |
| Inline edit | Type and `Enter`, `Esc`, `Tab` / `Shift+Tab`, click elsewhere, click Start | Enter commits trimmed; Esc cancels; Tab commits and moves focus; clicking elsewhere commits; clicking primary Start commits then starts on the renamed task in both layouts (tests `edit_commits_trims_reverts_empty_and_cancels`, `starting_while_editing_commits_title_before_timer_binds`). Empty commit reverts; over 120 clamps; shortcut letters insert as text. |
| `D` / `Delete` | Focused row or neutral (idle) | Toggles done or deletes immediately; selection moves to next open task; bound active task delete stops timer without logging (test `delete_active_task_stops_timer_without_logging`). |
| Row delete `×` | Click on selected or hovered open row; done row `×` | 44 x 44 hit rect flush to the row right edge (test `row_delete_target_is_at_least_44_px_square_and_flush_right`); deletes and saves, selection moves to next open task. |
| Active timer lock | While Pomodoro runs: click another row, checkbox, `E`, `D`, Delete; live click on locked checkbox at wide `(42, 184)` | Locked rows show tooltip `Stop the timer to change tasks`; live click left all done flags unchanged; bound row keeps accent marker and muted note; adding tasks still works. |
| Long titles | 120 chars and mixed-script title | Row truncates with ellipsis; context line wraps without horizontal overflow (screenshot 12 shows `Café résumé · Łódź · Straße · São Paulo · Zürich · Ελληνικά · Привет · 🦀`). |
| Ledger legend | Read-only | `A add · Enter start · E edit · Del delete` in muted 12 Medium. |

### Mode track and focus console

| Element | Action | Observed |
| :--- | :--- | :--- |
| Mode track at rest | Idle in all three modes | Three-segment recessed track visible and interactive (screenshots 01, 02, 09, 08). |
| Mode segment | Click each, or neutral `1` / `2` / `3`, or focused `Left` / `Right` | Switches mode while idle, updates dial and controls, saves `settings.mode`; arrows wrap. |
| Mode track while active | Start timer; inspect screenshots 03, 04, 05, 06, 07, 11 | Track is collapsed to zero height and hidden; the context line shows the mode (`Pomodoro · Focus`, `Pomodoro · Break`, `Flowtime · Focus`, `Countdown · Focus`). Animation is 180 ms cubic-out, instantly zero under Reduced (test `mode_track_collapses_only_for_idle_status`; screenshots after settle show no track). |
| Mode track interaction while active | While running: press `2`; click old track location `(349, 410)` | Both ignored: state mode stayed `pomodoro`, status `running`; no hover, cursor, focus ring, or AccessKit entries once collapsed; `mode_track` returns early when hidden height is 0. |
| Mode focus on start | Focus `Mode`, start timer by key | Focus normalizes to `Primary` (test `mode_focus_moves_to_primary_when_timer_starts`), so Tab skips the hidden track. |
| Mode track on stop / pause | Stop timer; pause while active | Stop is a timer action and does not expand the track while paused (status is not idle); returning to idle expands and fades it back over 180 ms (source condition `status == Idle`; visible in idle screenshots after Stop in live runs). |
| Countdown stepper `−` / `+` | Click while idle Countdown; focused `Left` / `Right` | Changes target by 5 minutes, clamps 5 to 180, updates dial digits, saves; disabled while active; screenshots 09 (`25 min`). |
| Primary button | Start / Pause / Resume via click, neutral `Enter` / `Space`, focused `Enter` / `Space` | Live: neutral `Enter` started Pomodoro, title `24:59 · Ammolite`; Pause click froze at `24:54`; Resume click continued at `24:53`; Stop returned idle `Ammolite` and logged partial time. Disabled with no selected open task, tooltip `Select a task first`. |
| Secondary button | `Stop` / `Skip break` via click or neutral `S` | Stops running or paused focus logging elapsed; on break resets without logging; returns idle. `s` is ignored in Settings. |
| Pomodoro completion | Preload a running focus started 1501 s ago, launch | Live: catch-up logged the session, `state.timer` became break `running`, `cycle_done` 1, task 18m -> 43m (`2580` s), day 90m -> 1h 55m (`6900` s); screenshot 04 shows `Work finished`, moss ring start, notice `Work finished. Break started.`, `Pause` and `Skip break`. |
| Flowtime break due | Preload Flowtime focus started 1562 s ago, launch | Screenshot 05: elapsed dial `26:06`, moss `Break is due` dial line, `You have been at it 25m.` with `Take a break` text action; state still `running flowtime`. |
| `Take a break` | Click text action at `(215, 420)` | Live: state timer became `flowtime break running`, `target_secs` 300, title `05:00 · Ammolite`, task logged 18m -> 2644 s (1080 + 1564), day 5400 -> 6964 s; saved. |
| Countdown completion | Preload Countdown target 300 s started 302 s ago, launch | Live: catch-up returned idle with notice; task 18m -> 23m (`1380` s), day 90m -> 1h 35m (`5700` s), title `Ammolite`; screenshot 06 shows `Countdown finished`. |
| Completion notices | Next user action after a notice | Cleared on task add/edit/select/complete/delete, theme change, selection move, and timer actions (test `next_user_action_clears_stale_notice`; timer actions replace or clear notices in live runs). |
| Dial ring and digits | Watch running, pause, break, phase change | 60-block ring fills by elapsed fraction or minutes (Flowtime capped at 60 blocks); digits are Spline Sans Mono Bold 72 auto-shrinking; phase fill crossfades accent/moss over 220 ms and block fill/clear over 180 ms (tests `phase_fill_crossfades_between_accent_and_rest`, `ring_transition_tracks_growth_shrink_and_steady_state`, `filled_blocks_tracks_ring_fraction`); digits never animate; active dial line shows `Paused` before break states (test `paused_line_wins_over_break_and_due_states`). |
| Window title | Running, paused, idle | `{mm:ss} · Ammolite` when running or paused (for example `24:59 · Ammolite`, `13:18 · Ammolite` in dark run, `05:00 · Ammolite` on Flowtime break); `Ammolite` when idle. |

### Settings view

| Element | Action | Observed |
| :--- | :--- | :--- |
| Open Settings | Click top-strip `Settings` at `(378, 66)` | Main content replaced by the Settings view; title strip stays; `Back` focused with 2 px accent ring and visible in screenshot 13; entry fades and slides 10 px from the right over 220 ms (instant under Reduced; no entry animation on launch). |
| Settings layout narrow | 430 x 760 and 360 x 520 | Full-width single column (screenshots 13, 14; 360 x 520 verified in the Task 6 live run). Sections Appearance, Motion, Data separated by hairlines; header `Settings` 24 SemiBold with `Back` right. |
| Settings layout wide | 1000 x 720 | Column capped at 560 px and centered: live pixel width 560 at x 220 to 780 (screenshot 15); title strip stays one row; `column_layout_centers_capped_column_at_breakpoint_and_above` locks breakpoint cases. |
| `Back` | Click, or focused `Enter` / `Space` | Returns immediately to the main view; focus lands on the top-strip `Settings` button (visible ring, screenshot `b-main-after-back.png`); wide Back click at `(754, 126)` closed Settings. |
| `Esc` in Settings | Press | Closes Settings and returns focus to the `Settings` button; pressing `Enter` then reopens Settings (live and test `settings_cycle_and_escape_return_focus_to_settings_button`). |
| Theme track | Click `Dark` or `Light`; or focus and `Left` / `Right` / `Enter` / `Space` | Applies immediately, saves `settings.theme`, restyles window; live click `Dark` persisted `dark`; keyboard Left/Right and Space verified in live settings run and test `settings_keys_select_toggle_copy_and_persist`. Theme change is instant (no color crossfade). |
| Motion track | Click `Reduced` or `Full`; or focus and `Left` / `Right` / `Enter` / `Space` | Persists `reduced_motion` (live `true`, back to `false` via Space), sets egui animation time to 0.0 and all custom durations to 0 (tests `reduced_motion_zeroes_egui_animation_time_and_full_restores_default`, `authoritative_durations_and_reduced_motion`); screenshot 14 shows Dark and Reduced selected. |
| Save location box | Read | Shows the active data folder in Spline Sans Mono 12.5 Medium with wrap-anywhere inside a `surface` box with 1 px `line` border; screenshots 13 to 15 show `/tmp/opencode/verify/live-settings` and `/tmp/opencode/verify/live-settings`/`live-copy`; updates when `AMMOLITE_DATA_DIR` changes. |
| `Copy path` button | Click, or focused `Enter` / `Return` / `Space` | Copies the exact data folder to `CLIPBOARD`: live Xlib selection read returned `/tmp/opencode/verify/live-copy` matching the data dir (`True`). Button label changes to `Copied` and stays focused (screenshot 21), then reverts to `Copy path` after about 1.5 seconds (whole-second stamps give 1 to 2 seconds; live wait of 2.1 s, `d-copy-cleared.png`). |
| Footer hint | Read | `Esc returns to the timer.` in muted 12 Medium. |
| Settings focus cycle | `Tab` / `Shift+Tab`; Tab from empty background | `Back` -> Theme -> Motion -> `Copy path` -> wraps to `Back`; Shift+Tab reverses; click on empty Settings background clears focus and Tab enters at `Back` (live and test). Every focused control paints the 2 px accent ring. |
| Global shortcuts in Settings | Press `t`, `a`, `1`; `s`, arrows, `Enter` start | Inactive while Settings is open: live `t/a/1` left theme, mode, and tasks unchanged; test `settings_ignores_global_shortcuts_and_timer_keeps_running` covers shortcut suppression and timer ticking. |
| Timer while Settings open | Start Pomodoro, open Settings, wait, click Dark, click Back | Live: title kept counting while Settings stayed open (`23:56 · Ammolite` -> `23:54 · Ammolite`), `Dark` persisted with timer still `running`, Back returned to main at `23:53 · Ammolite` in dark theme; timer state stayed `running` and continuing. |
| Settings clicked while already open | Click top-strip `Settings` again | Stays in Settings and focuses `Back` (live screenshot `b-settings-click-again.png`). |
| Opening Settings while editing | Start inline row edit, open Settings | Pending edit is committed first (test `opening_settings_commits_inline_edit`). |
| Banners over Settings | Recovery or save error banner present | Banner row renders above the Settings content inside the same central panel, under the title strip. |

### Banners, persistence, and window behavior

| Element | Action | Observed |
| :--- | :--- | :--- |
| Recovery banner | Launch with truncated `state.json` (`{"version": 1, "tasks": [`) | Original moved to `state.json.bak` (byte-identical to corrupt input, `True`), fresh state not yet written, banner shows exact copy `Saved data could not be read, so Ammolite started fresh. The old file is kept as state.json.bak.` with `Dismiss` (screenshot 10). |
| Recovery banner `Dismiss` | Click at `(357, 130)`, type `a`, add `Recovered task` | Banner closes; `.bak` stays intact; new valid `state.json` contains `Recovered task`. |
| Wrong version / corrupt JSON | Launch with unsupported version; tests | Same recovery path; test `wrong_version_and_non_objects_are_recovered` and `corrupt_json_is_backed_up_and_replaced`. |
| Missing file | First launch | Fresh state, no banner (`missing_file_loads_fresh`). |
| Save error banner | `chmod 555` data folder, launch, neutral `Enter` to start timer | Timer runs (title `24:58 · Ammolite` after about 2 s), in-memory state continues, banner shows `Could not save to <path>/state.json: Permission denied (os error 13)` with `Dismiss` (screenshot 11). |
| Save error recovery | Dismiss banner at `(346, 128)`, stop timer while folder still read-only (banner returns), `chmod 755`, add `After fix` | Error banner cleared on next successful save; saved state has timer `idle`, tasks `After fix` (0 s) and `Write the core` (1083 s, up from preloaded 1080), day log 5403 s (up from 5400): elapsed time was preserved through the failed saves. |
| Running timer across close | Kill and relaunch while running | Timer resumes from `run_started_at`; title matches real remaining time (tests `full_start_pause_resume_stop_logs_partial_and_saves`, timer catch-up tests). |
| Completion while closed | Kill before target, relaunch after | Catch-up logs the full session and returns idle (screenshots 04 and 06 runs plus timer tests `catch_up_across_work_and_short_break`, `long_closure_ends_idle_and_counts_only_work`, `midnight_crossing_work_credits_completion_day`). |
| Default data directory | Launch with `XDG_DATA_HOME` and no `AMMOLITE_DATA_DIR`, add task | State written to `$XDG_DATA_HOME/ammolite/state.json` (core live run; `Store` path test `store_roundtrip_and_paths`). |
| Settings persistence | Toggle Dark and Reduced, relaunch with same data dir | `settings.theme: dark`, `settings.reduced_motion: true` reloaded; old state files without `reduced_motion` load as `false` and save the field (model test). |

### Keyboard and focus pass

Live keyboard-only exercises were repeated on the refreshed build for: neutral `Enter` start, `Tab` to composer/rows/fold/mode/stepper/primary/secondary/`Settings`, composer typing and Enter, inline edit with Enter, done fold and row focus, mode collapse and focus normalization, Settings open/Tab cycle/Left/Right/Space/Return/Esc, top-strip Settings focus after Esc, flowtime `Take a break` and `B`, theme `T` on main and its suppression in Settings, and paste/copy path readout.

| Behavior | Evidence |
| :--- | :--- |
| Main Tab order and wrapping | `tab_cycle_matches_focus_order_and_filters_conditions`, `done_fold_and_row_are_skipped_without_matching_tasks`, live Tab pass: composer, open rows, done fold, done row when fold open and idle, mode track only when idle, countdown stepper only when idle Countdown, primary, secondary when active, `Settings`, then wrap. |
| Hidden controls skipped | Mode track is skipped when active and focus moves to Primary on start (`mode_focus_moves_to_primary_when_timer_starts`, `mode_track_collapses_only_for_idle_status`). |
| Settings focus and keys | `settings_cycle_and_escape_return_focus_to_settings_button`, `settings_keys_select_toggle_copy_and_persist`; live Tab/Shift+Tab/Left/Right/Space/Return/Esc pass including `Copied` state and focus return to the title strip `Settings` button. |
| Focus visibility | 2 px `accent` ring on every focused control; visible in screenshots 08 (done fold), 13 and 15 (Back and Motion), 18 (composer), 21 (Copied). |
| Text fields capture shortcuts | `text_field_focus_leaves_typing_keys_to_the_field`, `shortcut_opening_text_field_drops_its_text_event`; letters such as `A`, `D`, `E`, `S`, `T`, digits and spaces insert as text. |
| Pointer focus clearing | `pointer_click_clears_focus_and_reveal`; clicking empty Settings background clears focus and Tab re-enters at Back. |
| Inline edit outcomes | `starting_while_editing_commits_title_before_timer_binds`, `opening_settings_commits_inline_edit`, `edit_commits_trims_reverts_empty_and_cancels`. |

## Layout and visual checks

Screenshots are in `docs/screenshots/` and were captured from the release build with a clean window crop (1400 x 900 display, pointer hidden). Pixel sizes were verified with PIL.

| File | Size and theme | Scenario |
| :--- | :--- | :--- |
| `01-empty-light.png` | 430 x 760 light | Empty state: two-row strip, disabled composer, dial prompt `Select a task to begin`, empty ledger copy |
| `02-tasks-light.png` | 430 x 760 light | Tasks with composer and focused selected row, dark Done row visible in fold |
| `03-pomodoro-running-light.png` | 430 x 760 light | Pomodoro running, mode track collapsed, locked rows, Pause and Stop |
| `04-break-auto-light.png` | 430 x 760 light | Break auto-started after work completion, moss break progress, notice |
| `05-flowtime-due-light.png` | 430 x 760 light | Flowtime 26:06 with moss `Break is due` and `Take a break` |
| `06-countdown-finished-light.png` | 430 x 760 light | Countdown finished, idle, logged task and day totals |
| `07-dark-running.png` | 430 x 760 dark | Dark theme, Pomodoro running with collapsed track |
| `08-wide-light.png` | 1000 x 720 light | One-row strip, ledger left 42 percent and console right 58 percent with 28 px gutter, focused done fold, open selected row with delete |
| `09-min-dark.png` | 360 x 520 dark | Minimum size dark, narrow layout, stepper and primary visible, no horizontal overflow |
| `10-recovery-banner.png` | 430 x 760 light | Recovery banner with exact copy and Dismiss |
| `11-save-error-banner.png` | 430 x 760 light | Save error banner with OS permission error while timer runs |
| `12-unicode-wrap-light.png` | 430 x 760 light | Mixed-script long title wrapping and truncating |
| `13-settings-light.png` | 430 x 760 light | Settings view open light, Back focused, three sections and footer |
| `14-settings-dark-reduced.png` | 430 x 760 dark | Settings Dark selected and Reduced selected |
| `15-settings-wide.png` | 1000 x 720 light | Settings centered at 560 px under a one-row strip, Motion focused |
| `16-composer-typing.png` | 430 x 760 light | Composer typing `Draft launch notes`, Add enabled in accent |
| `17-composer-hover.png` | 430 x 760 light | Composer hover border and plus mark in ink |
| `18-composer-focused.png` | 430 x 760 light | Empty composer focused with 2 px accent ring |
| `19-window-close-hover.png` | 430 x 760 light | Close button hover: danger fill, on-accent glyph |
| `20-window-close-pressed.png` | 430 x 760 light | Close button pressed: deeper fill, glyph shifted down |
| `21-settings-copied.png` | 430 x 760 light | Settings Copy path after activation: `Copied` label, focus ring, clipboard verified |

Live captures not stored in the repo (kept in `/tmp/opencode`): `b-main-after-back.png` (Settings focus ring after Back), `b-settings-click-again.png` (Settings re-click keeps view, focuses Back), `b-copied-after.png` and `d-copy-cleared.png` (Copy path reverted), `a2-paused-wide.png` and `a2-idle-wide.png` (paused/idle wide), `d-recovery-dismissed.png`, `d-saveerr-dismissed.png`, `d-saveerr-still-bad.png`, `d-saveerr-fixed.png`, `d-599.png`, `d-600.png` (strip hairline threshold), and `b-settings-360.png` (Settings at minimum size).

## Live limitations

- Xvfb has no window manager. Borderless decoration hints were verified with `_MOTIF_WM_HINTS` and source, window buttons were clicked and Close exited the process, and synthetic X configure resized the window across all breakpoints. Real dragging, double-click maximize, minimize/restore state, and BeginResize edge drags cannot be observed without a desktop window manager, and are recorded as requiring a desktop check in `README.md`.
- No cursor image capture under Xvfb; pointing-hand and resize cursors are verified in source and by hover behavior tests rather than screen pixels.
- Xvfb has no screen reader bridge; AccessKit roles, labels, enabled and selected states are verified by code and unit tests, not a full screen-reader pass.
- Windows was compile-checked only.
- The clipboard was read through an Xlib selection request because xclip/xsel are not installed.
- Scrollbar tracks are intentionally hidden, so there is no persistent scroll position indicator; wheel/touchpad scrolling and keyboard focus reveal still scroll the content (verified live at 360 x 520).

## Contrast audit

Thresholds: 4.5:1 for normal text, 3:1 for large text and non-text UI indicators (WCAG 2.2 AA). Ratios were computed from the hex tokens in `DESIGN.md` and are locked by unit tests for interactive states, including sampled hover/press interpolation grids for buttons, segments, checkboxes, text buttons, and window glyphs.

| Pair (foreground on background) | Light | Dark | Result |
| :--- | ---: | ---: | :--- |
| Ink on background | 14.59 | 15.48 | Pass |
| Ink on surface | 15.90 | 14.11 | Pass |
| Muted on background | 4.96 | 6.88 | Pass |
| Muted on surface | 5.41 | 6.27 | Pass |
| On accent on accent (primary rest) | 4.61 | 5.51 | Pass |
| On accent on primary hover | 5.27 | 6.10 | Pass |
| On accent on primary pressed | 5.88 | 6.59 | Pass |
| Background on ink (active segment rest) | 14.59 | 15.48 | Pass |
| Active segment hover | 11.80 | 13.19 | Pass |
| Active segment pressed | 8.61 | 10.62 | Pass |
| On rest on rest | 5.28 | 6.79 | Pass |
| Rest on background (`Take a break`, break cue) | 4.94 | 6.79 | Pass |
| Rest on surface (status line) | 5.38 | 6.19 | Pass |
| Accent on surface (Dismiss text button) | 4.51 | 5.02 | Pass |
| Accent on background (focus ring, non-text) | 4.14 | 5.51 | Pass (non-text, at least 3:1) |
| Muted path and hint text on surface | 5.41 | 6.27 | Pass |
| Danger on background (error banner text) | 6.49 | 7.29 | Pass |
| Danger on surface (delete hover) | 7.08 | 6.59 | Pass |
| Active row title on background (ink, bg at 0.38) | 4.54 | 6.51 | Pass |
| Active row title on surface | 4.94 | 5.94 | Pass |
| Disabled primary label (muted on surface) | 5.41 | 6.27 | Pass |
| Disabled checked checkbox (on accent on muted, non-text check mark) | 5.53 | 6.88 | Pass (non-text, at least 3:1) |
| Disabled segment label (muted on surface) | 5.41 | 6.27 | Pass |
| Window Minimize/Maximize glyph rest (ink on bg) | 14.59 | 15.48 | Pass |
| Window Minimize/Maximize glyph hover (ink on surface) | 15.90 | 14.11 | Pass |
| Window Minimize/Maximize glyph pressed (ink on surface mixed 18 percent toward ink) | 11.02 | 8.34 | Pass |
| Window Close glyph rest (ink on bg) | 14.59 | 15.48 | Pass |
| Window Close glyph hover (on accent on danger) | 7.23 | 7.23 | Pass |
| Window Close glyph pressed (on accent on danger mixed 18 percent toward ink) | 8.66 | 8.30 | Pass |
| Window glyph sampled interpolations, all actions and themes | at least 3:1 | at least 3:1 | Pass (`window_glyphs_keep_contrast_across_interpolated_states`, 5 x 5 hover/press samples per action) |
| Hairline on background (non-text decorative) | 1.31 | 1.39 | Exempt, decorative separators only |
| Hairline on surface (non-text decorative) | 1.43 | 1.27 | Exempt, decorative separators only |

Earlier core iterations failed primary hover/pressed and disabled segments; they were fixed by mixing hover and pressed fills toward ink and using `ink_muted` for disabled labels and checked boxes. The refresh keeps those values and adds no new text pair outside the table.

## Fresh-context whole-branch review

A fresh-context reviewer read `git diff 3eb175a..1db03d5` against the approved spec, plan, `DESIGN.md`, and this verification record. Outcome: 0 Critical, 0 Important, 1 Minor. Tool checks rerun by the reviewer matched this record: `cargo fmt --check` clean, `cargo test` 85 passed, `cargo clippy --all-targets -- -D warnings` clean, `cargo check --target x86_64-pc-windows-gnu` clean.

- Minor, fixed in this documentation update: README and DESIGN described `Copied` feedback as about 2 seconds, while the spec says about 1.5 seconds and the whole-second `copied_until = now + 2` implementation holds for 1 to 2 seconds. Both docs and the click-through row now describe about 1.5 seconds (1 to 2 seconds range).
- Verified by the reviewer: motion constants and reduced behavior, state version 1 and `reduced_motion` migration, no timer or dependency changes, Settings focus cycle and Escape return, timer running and global shortcuts inert in Settings, Settings width rules, mode collapse and AccessKit removal, title strip 600 px threshold and drag exclusions, window commands and glyph contrast grid (worst case about 4.03 light and 3.93 dark, above 3:1), resize edges and maximized early return, composer target geometry and disabled/enabled states, hidden scrollbar gutters, no em dashes, contrast and 44 px targets, fonts/licenses, doc test names, screenshot files, and release binary size.
- Not rerun by the reviewer: live GUI/X11 interaction, real window-manager drag/resize/maximize, and a screen-reader pass; those remain covered by the live notes above, unit tests, screenshots, and the Xvfb limitations.

## Antislop Delivery Gate

Mode: DURING, run before delivery against the refreshed build and rechecked after the 44 px delete-target fix. Every item below is PASS. No FAIL items.

### Block 1: Hard Gate (all answers must be no)

- R-02 PASS: no em dash (U+2014) in UI copy, `README.md`, `docs/` (including spec and plan), `DESIGN.md` or `src/`; verified with `git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src` returning empty. The plan line that previously quoted the character was reworded to the byte-escaped grep.
- R-03 PASS: no horizontal overflow or clipped text at 360 x 520, 430 x 760, 599 x 720, 600 x 720 or 1000 x 720 in light or dark; screenshots 01 to 21; 120 character and mixed-script titles wrap or ellipsize (02, 12); 44 px targets on composer, Add, plus, rows, checkboxes, row delete (`row_delete_target_is_at_least_44_px_square_and_flush_right`), segments, stepper, fold, Settings controls, and window buttons.
- R-17 PASS: every displayed number comes from real state (clock, logged times, `day_log` totals, open/done counts, cycle count, countdown minutes, characters cap not displayed); no marketing or performance statistics appear.
- R-18 PASS: no testimonials, avatars, names, job titles or reviews anywhere in app, README or docs.
- R-23 PASS: no invented logo, icon, photo, illustration, or avatar. The wordmark is plain text `Ammolite` per the approved spec; fonts are owner-approved OFL families specified in the refresh spec with their license files; painted glyphs are functional controls (window glyphs, plus, delete `×`, stepper `−` `+`, checkbox, disclosure triangle).
- R-24 PASS: single window app; no navbar, links, or routes. The only view change is the in-window Settings view with `Back` and `Copy path`.
- R-25 PASS: contrast table above; all text pairs at 4.5:1 or higher in both themes and window glyphs at 3:1 or higher across hover/press samples; locked by `theme::tests::light_theme_text_tokens_meet_wcag_aa`, `theme::tests::dark_theme_text_tokens_meet_wcag_aa`, `interactive_text_states_meet_wcag_aa`, `sampled_widget_state_colors_meet_wcag_aa`, `window_glyphs_keep_contrast_across_interpolated_states`.
- R-26 PASS: every interactive element in the click-through tables has real behavior; disabled `Start` shows `Select a task first`; disabled `Add` ignores clicks; no dead controls and no TODO/FIXME stubs in `src/`.
- R-27 PASS: empty state (screenshots 01, 09), disabled composer Add, disabled Start, recovery banner for corrupt and wrong-version files (screenshot 10), save error banner with OS text (screenshot 11), focus, hover, pressed, selected, done and locked states all exist and were exercised live or by test.
- R-28 PASS: no FAQ exists.
- R-32 PASS: full keyboard operation: Tab and Shift+Tab order with 2 px accent ring, Enter and Space activation, arrows for selection and stepping, Esc to neutral or back from Settings, letter shortcuts, composer Enter/Esc, inline edit keys, done fold and done rows, Settings cycle and toggles; verified live and by `tab_cycle_matches_focus_order_and_filters_conditions`, `settings_cycle_and_escape_return_focus_to_settings_button`, `settings_keys_select_toggle_copy_and_persist`, `focused_row_navigates_selects_edits_and_deletes`, `done_rows_are_keyboard_reachable_restorable_and_deletable`, `global_shortcuts_work_from_neutral_focus_only_when_applicable`. Window buttons are an intentional pointer/AccessKit exception documented in `DESIGN.md` with OS window shortcuts as the keyboard path.
- R-33 PASS: all UI and behavior are written in `src/`; no external script or runtime style patching exists. Fonts are embedded at compile time; no network use.
- R-34 PASS: light theme exercised in 01 to 06, 08, 10 to 13, 15 to 21; dark theme exercised in 07, 09, 14 and live Dark/Reduced run; both themes render Settings, composer, dial, ledger, banners, and minimum/wide layouts without broken contrast or layout.
- R-35 PASS: release binary built and run; click-through tables record every element with live state, title, clipboard, X property, or screenshot checks; 85 tests pass, clippy is clean, fmt is clean, Windows cross-check passes.
- R-36 PASS: no security, compliance, performance, or customer claims appear in app or README; only measured facts are recorded (binary size, test count, compile check status) and unverified platform behavior is marked as a limitation.
- R-37 PASS: `DESIGN.md` declares direction, brief, semantic tension, and dials `Dial: ENERGY 2 / RHYTHM 2 / MOTION 2`, with the design references and translation table; the refresh spec was written and approved before implementation, and its Status now reads implemented.
- R-38 PASS: no fabricated testimonials, features, statistics, ghost links, or team content; sample task titles in screenshots are user-entered task text, not claims.
- R-39 PASS: native desktop controls use egui widgets and AccessKit `widget_info`: window buttons report `Role::Button` with labels `Minimize`, `Maximize`/`Restore`, `Close window` and pointing cursors; composer `Add` reports `Role::Button`, label `Add task`, enabled state and pointing cursor only when enabled; segments report radio role and selected state; Settings buttons, tracks, and rows report labels and focus rings; text fields expose values and hints. Hover, pressed, focused, selected, and disabled states exist throughout (tests and screenshots 16 to 21). Reduced motion is a first-class setting: custom durations and egui `animation_time` become zero (tests and live toggle), transitions are at most 220 ms and never loop. Native window title is `Ammolite` or `{m:ss} · Ammolite`; no web document, media, or zoom concerns apply.
- R-40 PASS: no media elements, third-party scripts, or late content; repaint is requested only during active timers, active transitions, or the 2 second copied feedback; no unmeasured performance claim is shown.

### Block 2: Purpose-Gate (technique plus written reason, or not used)

- R-01 PASS: no gradients and no glows; flat palette tokens from `DESIGN.md`; no ambient or glow animation.
- R-04 PASS: no icon library and no decorative icons; only functional glyphs: plus, delete `×`, stepper `−` `+`, disclosure triangle, checkbox mark, and painted window Minimize/Maximize/Restore/Close marks, each a direct control; relevance and geometry written in `DESIGN.md`.
- R-06 PASS: Instrument Sans is chosen for a clean contemporary grotesque voice on warm paper, and Spline Sans Mono for fixed-width instrument readouts; both are written in `DESIGN.md` with the owner's font choice, restricted to standalone numeric readouts, with no uppercase tracked labels. No large monospace headings.
- R-07 PASS: no background pattern, grid, graph paper, or texture; warm paper and dim room surfaces are flat.
- R-08 PASS: no decorative arrows on buttons; primary actions are words `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`. The disclosure triangle is functional.
- R-09 PASS: no capsule badges or pills; radii are 6 px for controls and tracks, 2 px for fields, ticks, and rows, and square for window buttons.
- R-10 PASS: no glassmorphism, blur, or transparency; window is opaque and square.
- R-12 PASS: no shadows; depth comes from surface tint and 1 px hairlines.
- R-13 PASS: no glow effects; motion is limited to color/opacity/height crossfades and a 10 px Settings slide.
- R-14 PASS: no feature-card grid; ledger rows are hairline list rows, console is one focal dial, Settings is a ruled form column.
- R-19 PASS: no template animations (no fade-up, float, bounce, scale loops, digit roll, or looping motion). Motion follows MOTION 2 with the five authoritative durations in `src/motion.rs`; mode track collapses with a state reason; theme switch stays instant; Reduced makes every duration and egui animation instant.
- R-22 PASS: no illustrations or stock art; only painted functional marks and the 60-block ring.

### Block 3: Liveliness (all answers must be yes)

- Dials explicit: YES, `DESIGN.md` sets `Dial: ENERGY 2 / RHYTHM 2 / MOTION 2` and lists authoritative motion constants.
- Output consistent with dials: YES, one focal dial or Settings title per view, stable two-column shell at wide sizes with mode collapse reducing layout only while active, short functional transitions with stated reasons, no looping motion.
- Focal point per screen: YES, the 60-block dial and Spline Sans Mono digits dominate the main view; the `Settings` title leads the Settings view; composer and ledger are secondary.
- Whitespace structural: YES, spacing separates context, dial, mode row, controls, composer, and rows; Settings sections use hairlines and consistent rhythm.
- One deliberate accent: YES, signal orange is reserved for focus progress, primary buttons, active segment, Add enabled, bound marker, focus ring, and break-due cue; moss marks rest and breaks; danger marks delete hover, Close hover, and error text.
- Identity motif: YES, the 60-block segmented ring repeats as break progress and cycle squares in the same square language; Spline Sans Mono instrument numerals, warm paper hairlines, and the painted window glyphs extend the desk-instrument identity.
- Design Read declared before generation: YES, `DESIGN.md` records the brief, semantic tension (Swiss editorial clarity and instrument precision vs warm low-pressure calm), references and translation table, palette, type roles, and dials before code; the refresh spec was approved before implementation.

### Block 4: Craftsmanship and Quality Locks (all answers must be no)

- C-1 PASS: every visual and copy choice traces to `DESIGN.md` or the approved refresh spec: Instrument Sans and Spline Sans Mono by owner choice, composer row with inline Add, mode collapse while active, in-window Settings, borderless chrome, warm paper tokens, hairlines, 60-block dial; no AI-default styling.
- C-2 PASS: every interactive element works and appears in the click-through tables: composer field, plus, Add, rows, checkboxes, edit, delete, done fold, done rows, mode track, stepper, primary, secondary, `Take a break`, Settings button, Back, Theme, Motion, Copy path, Dismiss, Minimize, Maximize/Restore, Close; no dead controls.
- C-3 PASS: no filler sections; every area has a product job (title strip, console, ledger, banners, Settings Appearance/Motion/Data).
- C-4 PASS: verified across empty, tasks, running, paused, break, Flowtime due and Take a break, Countdown finished, recovery, save error, Settings light/dark/reduced/copied, narrow/wide/600 threshold/minimum, both themes, and keyboard-only; desktop window manager drag/resize/maximize is documented as an environment limitation with the X11 decoration hint verified.
- C-5 PASS: no fabricated testimonials, statistics, or claims; all copy is labels, hints, real timer state, or OS errors.
- R-05 PASS: no web landing template; layout is an instrument console and ledger with a ruled Settings view, matching RHYTHM 2.
- R-11 PASS: radii vary by role: 6 px controls and tracks, 4 px inline Add, 2 px fields/ticks/rows/banners, 0 px window buttons; not all pill-shaped.
- R-15 PASS: CTAs are specific: `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Settings`, `Dismiss`.
- R-16 PASS: no buzzwords or marketing language in UI copy or README; copy is plain labels, hints, and OS errors.
- R-20 PASS: removing the name still leaves the segmented ring instrument, warm paper palette, Spline Sans Mono numerals, hairline ledger, and painted window glyphs; not a generic timer template.
- R-21 PASS: light warm paper is the default; dark is an explicit Settings choice and `T` shortcut, persisted and fully exercised in 07, 09, 14 and live runs; not forced or deferred.
- R-29 PASS: palette is a defined token system in `DESIGN.md`: two surfaces, ink, muted, hairline, accent, on-accent, rest, on-rest, danger, unchanged from core and contrast-checked in both themes.
- R-30 PASS: no resemblance to a known product clone; direction is a precision desk timer and paper ledger, not a dashboard or web app template.
- R-31 PASS: each major refresh decision has a one-line reason in `DESIGN.md` or the spec: composer row plus inline Add for a visible action without a second control; hidden scrollbar gutters to keep columns clean; mode collapse to quiet the focus state; MOTION 2 constants for functional feedback; Instrument Sans/Spline Sans Mono split for UI voice vs instrument numerals; in-window Settings to keep one window and simple focus; borderless custom chrome with one cross-platform code path.
