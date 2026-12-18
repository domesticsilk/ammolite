# Verification: Ammolite core (Task 10)

Date: 2026-12-18
Branch: `master` (initial delivery on `feat/core`, merged at `88fe275`; review fixes follow on `master`)
Toolchain: rustc 1.100.1, cargo 1.100.1
Live checks: release binary (`target/release/ammolite`, 14 MB), Linux, Xvfb `1400x900x24` with no window manager (outer geometry equals inner size), XTest pointer and keyboard input, isolated `AMMOLITE_DATA_DIR` directories per scenario, window title read from `_NET_WM_NAME`.

Screenshots referenced below are in `docs/screenshots/`. Inputs are written as `{n}` for a count, `m:ss` for clock digits.

## Automated checks

| Check | Command | Result |
| :--- | :--- | :--- |
| Unit and integration tests | `cargo test` | 63 passed, 0 failed |
| Lints | `cargo clippy --all-targets` | 0 warnings |
| Formatting | `cargo fmt --check` | clean |
| Release build | `cargo build --release` | clean, binary at `target/release/ammolite` |
| Windows cross-check | `cargo check --target x86_64-pc-windows-gnu` | clean (compile check only; not run on Windows) |

Tests cover the timer state machine (mode transitions, pause and resume, restart catch-up, midnight and multi-transition clamping, day attribution and breakdown), persistence (atomic save through tmp and rename, corrupt JSON and wrong version recovery to `.bak`, save failure keeping the old file, failed save preserving in-memory state and clearing on the next success), task operations, shortcut routing and focus, AccessKit widget info, copy strings, and contrast ratios. Review-fix tests cover committing an inline edit before Start binds the task, clearing a stale notice on the next task, theme, selection or done-row action, keyboard focus, restore and delete of done rows, and `Paused` winning over break and break-due lines. `ui::widgets::tests::interactive_text_states_meet_wcag_aa` locks the interactive text state ratios at 4.5:1 or higher in both themes.

## Click-through: every interactive element

Each row was exercised against the release binary with real pointer or key events, and the resulting `state.json`, window title, or screenshot was checked.

### Top strip

| Element | Action | Observed |
| :--- | :--- | :--- |
| Theme toggle | Click `Dark` / `Light` label | Theme switches immediately, persists in `settings.theme`, entire window restyles (screenshots 03, 07) |
| Theme toggle | `T` from neutral focus | Same switch; ignored while quick-add or inline edit is focused |
| Theme toggle | Focus + `Enter` / `Space` | Switches theme; 2 px focus ring visible |
| `Focus today` readout | None (read-only) | Shows real sum from `day_log` for today; updates after a session logs (for example `Focus today 1h 30m`) |

### Task ledger

| Element | Action | Observed |
| :--- | :--- | :--- |
| Quick-add field | Click, type, `Enter` | Trimmed title added at top, field clears and keeps focus, saved |
| Quick-add field | Type only spaces or press `Enter` empty | Ignored, no task created |
| Quick-add field | Type 150 characters, `Enter` | Stored title clamped to 120 characters |
| Quick-add field | `Esc` | Text cleared and field leaves focus |
| Quick-add field | `A` from neutral, type, `Enter`, `Esc` | Field focused; `A` typed inside the field stays text and does not re-trigger the shortcut |
| Quick-add field | `Tab` / `Shift+Tab` while focused | Moves focus and saves the text event without typing the tab into a newly focused field |
| Quick-add while active | Add a task while timer running | Allowed; new task appears, selection and bound task stay locked |
| Empty state | No tasks | Dial line `Select a task to begin`, ledger `No tasks yet.` and `Write down the first thing you want to finish.` (screenshots 01, 09) |
| Task row | Click | Selects the task; selected row gets surface fill and hairline border; console context line updates; reveals on focus scroll |
| Task row | Click checkbox or press `Enter` / `Space` on focused row | Toggles done, persists, removes from open list into `Done` fold; selection moves to next open task |
| Task row | Double-click title | Opens inline edit at the title; same as `E` on the selected row |
| Task row | `Up` / `Down` while row focused or neutral | Selects previous or next open task; skips done tasks |
| Task row | `D` on focused row or neutral | Toggles done |
| Task row | `Delete` on focused row or neutral | Deletes immediately, no confirmation; if it was selected, selection moves to next open task |
| Task row | Hover | Row body paints `surface` fill and shows a pointing-hand cursor; delete `×` appears at row end and turns `danger` color when hovered |
| Task row while active | Click row, checkbox, `D`, delete `×`, `Delete`, `E`, `Up` / `Down` | Locked except for the bound active task; those controls show tooltip `Stop the timer to change tasks`; bound task shows the accent marker; adding tasks still works |
| Bound task delete while active | Bound row focused, `Delete` or `×` | Timer stops to idle, no time logged, task removed, selection cleared |
| Inline edit field | Type and `Enter` | Commits trimmed title, saved, focus returns to row |
| Inline edit field | Type and `Esc` | Cancels; original title unchanged, including Unicode sample |
| Inline edit field | Type and `Tab` / `Shift+Tab` | Commits and moves focus to next / previous control |
| Inline edit field | Type and click elsewhere | Commits, saved |
| Inline edit field | Type and click primary Start while editing | Commits the trimmed title, then starts the timer on that renamed task; verified live in narrow and wide layouts |
| Inline edit field | Clear all text, commit | Reverts to original title |
| Inline edit field | Type over 120 characters | Clamped to 120 |
| Inline edit field | Type letters that are shortcuts (`A`, `D`, `E`, `S`, `T`, digits) | Inserted as text; no shortcuts fire |
| Row delete `×` | Click on selected or hovered open row | Deletes row; saved; selection moves to next open task |
| Done fold | Click, or `Tab` to focus then `Enter` / `Space` | Expands and collapses done rows; label reads `Done ({n})` with a disclosure triangle; fold disappears when no done tasks remain |
| Done row checkbox | Click checked box | Restores task to open list at its original id and order, keeping logged time; done count drops |
| Done row | With fold open and idle, `Tab` from the fold focuses the first done row with a 2 px accent ring; `Up` / `Down` moves between done rows | Focus ring and row surface show the current done row; arrow keys clamp at both ends |
| Done row | Hover row body, then click away from checkbox and delete | Hover paints `surface` fill and shows a pointing-hand cursor; click selects the done row and paints the 2 px focus ring; checkbox and delete keep their own click targets; verified live |
| Done row | `Enter` / `Space` on a focused done row | Restores task to open list at its original id and order, keeps logged time, selects it and moves focus to its open row; verified live |
| Done row | `Delete` on a focused done row | Deletes the done task and its logged history; focus stays on the next done row, or moves to the mode switch when the last done task is removed; verified live |
| Done row delete `×` | Click | Deletes the done task and its logged history; saved |
| Long titles | 120 characters and Unicode (`Café résumé · Łódź · Straße · São Paulo · Zürich · Ελληνικά · Привет · 🦀`) | Truncated with ellipsis in rows; context line wraps or truncates without horizontal overflow (screenshots 02, 12) |
| Legend | None (read-only) | `A add · Enter start · E edit · Del delete` |

### Console

| Element | Action | Observed |
| :--- | :--- | :--- |
| Mode segment (Pomodoro / Flowtime / Countdown) | Click each segment, or neutral keys `1` / `2` / `3` | Switches mode, dial and controls update, mode saved |
| Mode segment | Focus + `Left` / `Right` | Moves and selects previous / next mode with wrap |
| Mode segment while active | Click, `1` / `2` / `3`, `Left` / `Right` | Disabled, no change |
| Countdown stepper `−` / `+` | Click while idle in Countdown | Changes duration by 5 minutes; dial digits update; saved |
| Countdown stepper | Focus + `Left` / `Right` | Decrease / increase by 5 minutes |
| Countdown stepper | Repeated `−` / `+` | Clamps at 5m (300s) and 180m (10800s) |
| Countdown stepper while active | Click / keys | Disabled |
| Flowtime idle | Enter Flowtime while idle | Muted hint `25 minutes of focus suggests a break` under the ring |
| Flowtime break due | Run Flowtime past 25 minutes | Moss line `Break is due`, dial line `You have been at it 25m.`, text action `Take a break` appears |
| `Take a break` | Click, or neutral `B` | Logs the Flowtime focus session to the bound task and today, starts 5 minute break, title shows remaining break time |
| Primary button | Start with a selected open task (click, focused `Enter` / `Space`, neutral `Enter` / `Space`) | Starts selected mode, binds task, accent square marks bound row, title switches to `{m:ss} · Ammolite` |
| Primary button | Click `Pause` | Freezes elapsed time, title holds paused time, dial shows `Paused`; click `Resume` continues from held time |
| Primary button | Pause during a break, or pause Flowtime after the break cue | Dial shows `Paused` instead of `Break` or `Break is due`; resuming restores `Break` or `Break is due`; verified live and by test |
| Primary button | Click `Resume` | Continues running with same task and target |
| Primary button | No task selected or only done tasks | Disabled; click is a no-op; hover tooltip `Select a task first`; neutral `Enter` / `Space` with no task does nothing (screenshot evidence in run, hover check) |
| Secondary `Stop` | Click, or neutral `S` | Logs elapsed focus time to bound task and today, returns to idle, title returns to `Ammolite` |
| Pomodoro completion | Let a 25 minute work session finish | Time logged, `Work finished` line, break starts automatically (5 minute short break after work session 1 to 3, 15 minute long break after session 4) (screenshot 04) |
| Cycle row | Read after sessions | `{n} of 4 work sessions · next long break 15m`; during long break after 4th: `4 of 4 work sessions · long break 15m` |
| Secondary `Skip break` | Click, or neutral `S` | Ends break, returns to focus idle without logging break time |
| Countdown completion | Let Countdown target finish | Time logged, idle state, dial line `Countdown finished`, notice line under controls, title `Ammolite` (screenshot 06) |
| Completion notice clearing | After a notice is shown, toggle theme or add, edit, select, complete or delete a task | Notice line under controls and notice dial line clear on the next user action; timer actions still replace or clear notices as before; verified live for theme toggle and by test for all listed actions |
| Dial ring | Watch while running | 60-block ring fills with elapsed time; during break ring shows break progress; no looping animation, only functional updates tied to timer state |

### Banners, persistence, and window

| Element | Action | Observed |
| :--- | :--- | :--- |
| Recovery banner | Launch with truncated/corrupt `state.json` | Original moved to `state.json.bak`, fresh state loaded, banner `Saved data could not be read, so Ammolite started fresh. The old file is kept as state.json.bak.` with `Dismiss` (screenshot 10) |
| Recovery banner `Dismiss` | Click | Banner closes; adding a task writes new valid `state.json` next to intact `state.json.bak` |
| Wrong version file | Launch with unsupported `version` | Same recovery path, `.bak` keeps the original file |
| Missing file | First launch | Fresh state, no banner |
| Save error banner | Launch with read-only data directory (`chmod 555`) and start timer | Timer runs, in-memory state continues, banner shows the OS permission error with `Dismiss` (screenshot 11) |
| Save error banner `Dismiss` | Click | Banner closes; next successful save rechecks and clears error; restoring permissions and stopping timer writes state and logs focus time |
| Running timer across close | Kill process while running, relaunch | Timer resumes from `run_started_at`, title continues from correct remaining time; no time lost or double counted |
| Completion while closed | Kill before countdown end, relaunch after target | Catch-up logs the full session to task and day, returns to idle, title `Ammolite` |
| Window title | Running, paused, idle | `{mm:ss} · Ammolite` running or paused, `Ammolite` idle |
| Window size | Resize | Default 430 x 760; minimum 360 x 520; wide 1000 x 720; layout switches at 780 px inner width |
| Window resize scroll | Narrow and wide | `0 open` and row counts are not clipped by the scrollbar after switching to solid scroll style |
| Default data directory | Launch with `XDG_DATA_HOME` set and no `AMMOLITE_DATA_DIR`, add a task | State written to `$XDG_DATA_HOME/ammolite/state.json` |

### Keyboard and focus pass (Task 9 repeat on final build)

| Element | Action | Observed |
| :--- | :--- | :--- |
| Tab order | Repeated `Tab` / `Shift+Tab` | Wraps: quick-add, active row, done fold when done tasks exist, done row when the fold is open and idle, mode switch, stepper when visible, primary, secondary when visible, theme toggle; each focused control paints a 2 px accent ring |
| `Esc` | On any focused control | Returns to neutral focus |
| Global shortcuts | From neutral focus only | `A`, `Enter` / `Space`, `S`, `B`, `E`, `D`, `Delete`, `Up` / `Down`, `1` / `2` / `3`, `T` act as documented in `README.md`; disabled while a timer is active except add, theme, stop, skip and break actions |
| Focus reveal | Tab to control below the fold | Page scrolls that control into view |
| Without mouse | Whole session (add, complete, edit, start, pause, resume, stop, switch mode, step countdown, take break, toggle theme, delete, expand done fold, move across done rows, restore done task, delete done task) | Completed with keyboard only |
| AccessKit | Custom widgets | Buttons, checkbox, radio segments, text buttons, row selectables, delete controls, theme toggle and stepper report role, label, enabled, checked or selected state through `Response::widget_info`; standard text fields use egui built-in semantics |

## Layout and visual checks

| Scenario | Size and theme | Result | Screenshot |
| :--- | :--- | :--- | :--- |
| Empty state | 430 x 760 light | Console on top, ledger below, dial prompt, no clipping | `01-empty-light.png` |
| Tasks and done fold open | 430 x 760 light | Unicode title, truncation, done fold, hairlines, all controls visible | `02-tasks-light.png` |
| Pomodoro running | 430 x 760 light | Dial, bound task context, locked rows, pause and stop | `03-pomodoro-running-light.png` |
| Break auto-started | 430 x 760 light | Moss break line and progress, skip control | `04-break-auto-light.png` |
| Flowtime break due | 430 x 760 light | Due line and `Take a break` action | `05-flowtime-due-light.png` |
| Countdown finished | 430 x 760 light | Finished dial line, logged time, idle controls | `06-countdown-finished-light.png` |
| Running dark | 430 x 760 dark | Dark tokens throughout, no broken contrast or layout | `07-dark-running.png` |
| Wide two-column | 1000 x 720 light | Ledger left 42 percent, console right 58 percent, 28 px gutter | `08-wide-light.png` |
| Minimum size dark | 360 x 520 dark | Single column, stepper visible, no horizontal overflow | `09-min-dark.png` |
| Recovery banner | 430 x 760 light | Banner full width above content, Dismiss at 44 px | `10-recovery-banner.png` |
| Save error banner | 430 x 760 light | Banner with OS error, timer still running below | `11-save-error-banner.png` |
| Unicode wrap | 430 x 760 light | Long mixed-script title wraps in context line and ellipsizes in row | `12-unicode-wrap-light.png` |

## Contrast audit

Thresholds: 4.5:1 for normal text, 3:1 for large text and non-text UI indicators (WCAG 2.2 AA). Ratios were computed from the hex tokens in `DESIGN.md` and are locked by unit tests for the interactive states.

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
| Accent on surface (Dismiss text button) | 4.51 | 5.02 | Pass |
| Accent on background (focus ring, non-text) | 4.14 | 5.51 | Pass (non-text, at least 3:1) |
| Rest on background | 4.94 | 6.79 | Pass |
| Rest on surface (status line) | 5.38 | 6.19 | Pass |
| Danger on background (error banner text) | 6.49 | 7.23 | Pass |
| Danger on surface (delete hover) | 7.08 | 6.59 | Pass |
| Active row title on background (ink, bg at 0.38) | 4.54 | 6.51 | Pass |
| Active row title on surface | 4.94 | 5.94 | Pass |
| Disabled primary label (muted on surface) | 5.41 | 6.27 | Pass |
| Disabled checked checkbox (on accent on muted, non-text check mark) | 5.53 | 6.88 | Pass (non-text, at least 3:1) |
| Disabled segment label (muted on surface) | 5.41 | 6.27 | Pass |
| Hairline on background (non-text decorative) | 1.31 | 1.39 | Exempt, decorative separators only; no text or control relies on them |
| Hairline on surface (non-text decorative) | 1.43 | 1.27 | Exempt, decorative separators only |

Earlier iterations failed the primary hover and pressed states (light 3.86 and 3.28, dark 4.54 and 3.79) and the disabled segment text (light 3.06, dark 4.41). They were fixed by darkening the hover and pressed fills toward ink and using `ink_muted` for disabled labels and checked boxes. The final values above are measured on the shipped code.

## Fresh-context review and fixes

A fresh-context review subagent was launched against `master` with no shared conversation context and access to the spec, plan, `DESIGN.md`, `Cargo.toml`, and `src/`. The first attempt failed on provider free usage limits. The second attempt completed and returned "Nothing blocking" with four ranked findings. Each finding was verified in the code, fixed with a test first where the behavior was covered at state level, and rechecked live:

1. Inline edit outcome depended on layout: clicking Start while editing committed in wide (ledger rendered before console) but discarded in narrow (console rendered first and starting locked the timer before the edit lost focus). Fixed by having `toggle_primary` commit a pending edit before starting the timer, so both render orders and keyboard or mouse triggers match. Test: `starting_while_editing_commits_title_before_timer_binds`. Live: narrow and wide edit-then-Start both saved the title and bound the timer.
2. Done rows were not keyboard reachable: the focus cycle had no state for them and row keys only acted on open tasks. Fixed by adding `Focus::DoneRow`, `done_selected`, and a done-row key handler: Tab reaches the first done row when the fold is open and idle, Up/Down move, Enter/Space restores and focuses the open row, Delete removes the done task, and focus normalizes to the mode switch when no done rows remain. Done rows show the same surface and 2 px focus ring as open rows, and row clicks focus them. Test: `done_rows_are_keyboard_reachable_restorable_and_deletable`. Live: keyboard restore, re-complete and delete sequence verified in `state.json` and screenshots.
3. Completion notice went stale after unrelated actions: the plan requires it cleared on the next action, but task add, edit, select, delete and done, theme toggle, and selection movement left `notice` set. Fixed by clearing `notice` in those actions and in done-row selection, while timer actions keep replacing or clearing it as before. Test: `next_user_action_clears_stale_notice`. Live: Countdown finished notice cleared on theme toggle.
4. Paused dial line ordering: `default_line` checked break-due and Break before Paused, so a paused break showed `Break` and paused Flowtime after the cue showed `Break is due`. Fixed by checking Paused before break states, after notice overrides. Test: `paused_line_wins_over_break_and_due_states`. Live: both states show `Paused` and resume restores their break line.

Remaining known limits are unchanged and recorded in `README.md`: single-instance last-writer-wins, English-only UI, local-day attribution at log time, Windows runtime not exercised on this Linux host (the Windows target passes `cargo check`), and custom-painted controls lack a full screen-reader pass.

## Antislop Delivery Gate

Mode: DURING, run before delivery against the shipped build and rechecked after the review fixes and the R-39 row cursor and hover affordance fix. Every item below is PASS. No FAIL items.

### Block 1: Hard Gate (all answers must be no)

- R-02 PASS: no em dash character in UI copy, `README.md`, `docs/`, `DESIGN.md` or `src/`; earlier title dashes in `DESIGN.md` and the spec were replaced with colons. Verified with `git grep` for U+2014.
- R-03 PASS: no horizontal overflow or clipped text at 360 x 520, 430 x 760 or 1000 x 720 in light or dark; 120 character and mixed-script titles wrap in the context line and ellipsize in rows; live screenshots 01 to 12; 44 px minimum targets on buttons, inputs, rows, checkbox, segment, stepper and fold.
- R-17 PASS: every displayed number is computed from real state (clock digits, logged time, day total from `day_log`, task counts, cycle count, stepper minutes); no marketing or performance statistics exist.
- R-18 PASS: no testimonials, avatars, names, titles or reviews anywhere.
- R-23 PASS: no logo, icon, photo or illustration asset was invented; the wordmark is plain text `Ammolite` per spec, and the only drawn graphic is the functional 60-block timer ring defined in the approved `DESIGN.md`.
- R-24 PASS: no navbar, links or routes exist; single window app.
- R-25 PASS: contrast table above; all text pairs at 4.5:1 or higher in both themes, focus ring and indicators at 3:1 or higher, locked by `interactive_text_states_meet_wcag_aa`.
- R-26 PASS: every interactive element in the click-through tables above has real behavior; disabled Start shows tooltip `Select a task first`; no dead controls and no `TODO` stubs in UI.
- R-27 PASS: empty state (`No task selected`, `Select a task to begin`, `No tasks yet.`), recovery banner for corrupt and unsupported files, save error banner with OS message, disabled and focus states all implemented and exercised live.
- R-28 PASS: no FAQ exists.
- R-32 PASS: full keyboard-only session completed including done fold expansion, done row movement, restore and delete; Tab and Shift+Tab order with visible 2 px accent ring, Enter and Space activation, arrows for selection and stepping, Esc to neutral, letter shortcuts, focus reveal scrolling; verified live and with shortcut routing tests.
- R-33 PASS: all UI and behavior are written in `src/`; no external script or runtime style patching exists.
- R-34 PASS: light and dark themes both exercised for empty, tasks, running, break, Flowtime due, Countdown finished, banners, wide, minimum size, hover and disabled states; screenshots 01 to 12 and additional live runs.
- R-35 PASS: release binary built and run; click-through of every element recorded above with state and title verification and screenshots; 63 automated tests, zero clippy warnings.
- R-36 PASS: no security, compliance, performance or customer claims appear in the app or README; binary size is the only measured metric and is reported as such.
- R-37 PASS: `DESIGN.md` declares direction, brief, semantic tension and dials `ENERGY 2 / RHYTHM 2 / MOTION 1`; spec and plan were approved before implementation.
- R-38 PASS: no fabricated testimonials, features, statistics, ghost links or team content; copy is limited to labels, hints and real timer state.
- R-39 PASS: native desktop controls use egui widgets and AccessKit `widget_info` for roles, labels, enabled, checked and selected states; delete controls are labelled `Delete {title}`, theme toggle `Switch to {action} theme`, stepper buttons `Decrease countdown` and `Increase countdown`, done fold `Done ({n}), {state}`, text buttons and mode segments report their visible label, standard egui `TextEdit` fields expose their value and hint `Add a task…`; buttons, checkboxes, segments, clickable open and done rows, fold and delete controls show pointing-hand cursors when enabled; buttons, checkboxes, segments, rows and fields have hover, pressed, focused, selected or disabled states; motion is limited to functional state updates with no looping decorative animation; no web document, media or zoom concerns apply to a native window; checked by tests and live pass.
- R-40 PASS: no media elements, no third-party scripts, no loaded assets with layout shift, no unmeasured performance claims.

### Block 2: Purpose-Gate (technique plus written reason, or not used)

- R-01 PASS: no gradients and no glows; flat palette tokens from `DESIGN.md`.
- R-04 PASS: no icon library and no decorative icons; the only glyphs are functional `×` delete, `−` and `+` stepper, disclosure triangle, checkbox mark and the geometric theme label, all direct controls.
- R-06 PASS: Archivo was chosen for Swiss editorial clarity with tabular numerals and calm weight range, written in `DESIGN.md`; no large monospace, no wide-tracked uppercase labels.
- R-07 PASS: no background pattern, grid or texture; warm paper and dim room surfaces are flat.
- R-08 PASS: no decorative arrows on buttons; primary actions are words `Start`, `Pause`, `Resume`, `Stop`, `Take a break`, `Skip break`.
- R-09 PASS: no capsule badges or pills.
- R-10 PASS: no glassmorphism.
- R-12 PASS: no shadows; depth comes from surface tint and 1 px hairlines.
- R-13 PASS: no glow effects.
- R-14 PASS: no card grid; console and ledger have deliberately different structure and one focal dial.
- R-19 PASS: no template animations (no fade up, float, bounce or scale loops); `MOTION 1` in `DESIGN.md` allows only functional dial and ring updates.
- R-22 PASS: no illustrations or stock art.

### Block 3: Liveliness (all answers must be yes)

- Dials explicit: YES, `DESIGN.md` sets `Dial: ENERGY 2 / RHYTHM 2 / MOTION 1`.
- Output consistent with dials: YES, ENERGY 2 keeps one quiet focal dial and specific copy; RHYTHM 2 pairs a stable two-column shell with a console that changes character by state (idle, focus, break, paused, due) rather than rearranging; MOTION 1 has functional dial updates only.
- Focal point per screen: YES, the 60-block dial and its time digits dominate every state; ledger is secondary.
- Whitespace structural: YES, console spacing separates context, dial, mode, cycle and controls; ledger uses hairlines and consistent row rhythm, not leftover gaps.
- One deliberate accent: YES, signal orange is reserved for primary, active segment, bound marker and focus ring; moss green marks rest and breaks; danger appears only on delete hover and error text.
- Identity motif: YES, the 60-block segmented ring repeats as break progress, cycle markers use the same square language, and the dial is unique to Ammolite.
- Design Read declared before generation: YES, `DESIGN.md` records the brief, semantic tension (Swiss editorial precision vs warm low-pressure calm), palette, typography and composition before code was written.

### Block 4: Craftsmanship and Quality Locks (all answers must be no)

- C-1 PASS: every visual choice traces to a line in `DESIGN.md` (Archivo, warm paper tokens, hairlines, 60-block dial, orange accent); no AI-default styling.
- C-2 PASS: every interactive element works and is listed in the click-through tables; no dead or placeholder controls.
- C-3 PASS: no filler sections; every area carries product function (top strip, ledger, console, banners).
- C-4 PASS: verified across empty, tasks, running, paused, break, Flowtime due, Countdown finished, recovery, save error, active lock, both themes, three sizes, and keyboard-only use.
- C-5 PASS: no fabricated testimonials, statistics or claims.
- R-05 PASS: no web landing template; layout follows a desktop instrument and ledger with state-driven console character.
- R-11 PASS: corners are square or 2 px radius; no pill shapes.
- R-15 PASS: calls to action are specific (`Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Dismiss`, `Add a task`), not generic marketing labels.
- R-16 PASS: no buzzwords or marketing language in UI copy or README.
- R-20 PASS: removing the name would still leave the segmented ring instrument, warm paper palette and ledger identity; not a generic timer template.
- R-21 PASS: light is the default warm paper theme; dark is a user toggle persisted in settings and fully exercised, not forced as a default or deferred.
- R-29 PASS: palette is a defined system in `DESIGN.md`: two surfaces, ink and muted text, hairline, one accent, one rest color, one danger color, with all tokens named and contrast-checked.
- R-30 PASS: no resemblance to a known product clone; direction is a precision desk timer and paper ledger, not a dashboard.
- R-31 PASS: each major decision has a one-line reason in `DESIGN.md` or the spec: portrait default for a desk timer, console-first narrow layout, 42/58 wide split, hairlines instead of shadows, single accent, Archivo type.
