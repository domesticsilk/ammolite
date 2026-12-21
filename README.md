# Ammolite

A quiet, tactile desktop focus timer and task ledger. Built with Rust and egui/eframe as one borderless native window, with local JSON persistence, one-file export and import, 124 built-in themes (44 light, 80 dark) with a searchable picker, task tags, inline due dates with repetition and reminders, task search and archive, task notes and checklists, a hybrid Stats view with weekly task towers, a past-year heatmap and a Focus log for correcting recorded time, a Focus view, a compact always-on-top mini mode, a dynamic system tray with launch at login and background reminders, configurable Pomodoro intervals, and a small in-window Settings view.

![Ammolite in light theme with tasks and the composer](docs/screenshots/02-tasks-light.png)

## What it does

- Rectilinear UI: rectangular controls, rows, fields, popup, banners, and boxes use 2 px corners over hairline rules and the existing palette tokens; hairlines, window controls, 7-day bars, tower segments, and tiny markers stay square or 1 px, the daily goal bar is 1 px, and heatmap cells are 2 px. The Main dial remains circular. Diagonal hatching (1 px `ink_muted` at 5 px spacing over `line`) is the brand motif and marks set-aside, aggregate, or empty states; it appears on Stats `Older focus` tower segments and legend swatch, the Main `Done (n)` and `Archived (n)` fold swatches, the 14 x 14 brand mark before `Ammolite` in the title strip, 16 x 16 ledger empty-state markers, and 12 x 12 Stats empty-note markers. Active selections use `ink` fill with `bg` text; the applied theme row uses `bg`, a `line` border, a 2 px `accent` bar, and a check mark. All 124 palettes are unchanged and keep AA contrast assertions.
- Task composer and ledger: the composer sits at the top of the ledger with a plus mark, a text field, and an inline `Add` button that enables when text exists. `Enter` and `Add` share the same path: trim, ignore blanks, parse tags, schedule tokens and estimates, cap the title at 120 characters, clear, and keep focus in the field. The `Tasks` heading shows the open count in mono and a 44 px search glyph left of it; the `Done (n)` fold shows a 10 x 10 hatched swatch on the left, the count in mono, and a chevron on the right. Open tasks can be selected, edited inline, completed, folded under `Done (n)`, and deleted; new tasks appear first. Done rows add a 44 px archive glyph (`Archive {title}`) before delete. Archived rows live under an `Archived (n)` fold with the same swatch and chevron layout; rows are muted with strikethrough, have no checkbox toggle or time meta, and expose 44 px Restore and Delete targets. Search and Archived focus rows join the Tab cycle only when visible (search open; archived fold open and idle).
- Task details: open tasks can carry plain-text notes (up to 2000 characters) and a checklist (up to 20 items, 120 characters each). Open the selected task's details with `N` or by clicking its list glyph left of Delete; the view shows the title, a Notes heading row with a right-aligned character counter, a 5-row Notes field, and Checklist with checkboxes, strikethrough on done items, and Remove buttons, plus a 44 px add-item field and matching `Add` button on one center line until 20 items exist. Long checklist items wrap and their rows grow while the first line stays aligned with the checkbox and `Remove`. Each edit saves immediately. Open rows show muted `notes` and `checklist {done}/{total}` indicators on the second line. Editing notes and the checklist is locked while a timer runs, and `Esc` or `Back` returns to Main.
- Task tags with inline `#tag` syntax:
  - Type `#tag` words in the composer or inline edit, for example `Write spec #Work #deep`. Tags are whitespace-delimited words starting with `#` whose remaining characters are Unicode alphanumeric, `-`, or `_`. A word must start with `#`; bare `#`, `C#`, `#work,`, and `#work.` stay in the title.
  - Tags are stored lowercase (Unicode `to_lowercase`), deduped in first-occurrence order, truncated to 24 characters, and capped at 5 unique tags per task. Extra tag words are removed from the title and not stored.
  - Tag-only input (a title that is empty after parsing) is not addable: `Add` stays disabled and `Enter` does nothing, leaving the text in the field. Inline edit ignores a tag-only commit and leaves the task unchanged.
  - Rows show tags as plain muted `#tag #tag` text on a second line under the title, followed by the schedule summary (due, repeat, reminder) separated by ` · `; if only schedule exists it takes that second line. Tags are never chips or pills. Done and archived rows omit the schedule summary; done and archived titles stay muted and struck through while tag text is not struck through.
  - Inline edit opens with the title followed by its stored tags (`Write spec #work #deep`). Adding, removing, or renaming a `#tag` word commits through the same parser and saves once. Inline edit is locked while a timer is active, so a credited session always sees the locked tags.
  - `#untagged` is an ordinary tag and stays separate from the Stats `Untagged` bucket.
- Task time estimates with inline `t` syntax: type `t90m`, `t2h`, `t1.5h`, or `t1h30m` in the composer or inline edit, for example `Study calculus #math t1.5h`. The token is stored as whole minutes (1 to 1440) and removed from the title; a later token replaces an earlier one, and invalid tokens such as `t0m`, `t25h`, or `tea` stay in the title. Rows show `est 1h 30m` on the right, or `25m / 1h 30m` once time is logged against the task. Inline edit opens with the canonical token (`t45m`, `t1.5h`, `t2h`) after the tags; deleting it clears the estimate.
- Due dates, repetition, and reminders with inline syntax: whitespace tokens in the composer or inline edit. `@YYYY-MM-DD`, `@today`, `@tomorrow`, or `@mon` to `@sun` (next occurrence including today) set a due date; `~daily`, `~weekdays`, `~weekly`, or `~monthly` set a repeat rhythm; `!HH:MM` (24-hour) sets a reminder only when the same input also has a valid due date. Tokens are case-insensitive, a later valid token replaces an earlier one, and any other `@word`, `~word`, or `!HH:MM` stays in the title. Invalid calendar dates or times stay in the title. Stored dates are resolved `YYYY-MM-DD` strings; inline edit shows canonical order `title #tags tokm @YYYY-MM-DD ~repeat !HH:MM`. Open rows show a muted 12.5 px second line with tags and the schedule summary: `overdue {date}` before today, `due today`, `due tomorrow`, or `due {Mon D}` (year appended when different), plus repeat and reminder; overdue and due-today text uses `ink`, other schedule text stays `ink_muted`. Titles and schedules truncate to the title column without moving the right meta or checkbox. Completing a repeating task keeps the same task open, advances its due date at least one step strictly after today (weekdays skip weekends; monthly clamps to month end), resets the occurrence's logged time and pomodoros, clears `done_at` and reminder state, and leaves recorded sessions and day totals untouched; sessions from earlier occurrences stay in the log and only change day totals when edited, deleted, or restored, never the current occurrence's counters. A repeating task with no due date gets its first due date from today. Non-repeating completion sets `done_at` and reopening clears it. Reminders fire once per due date when the due date is past, or today at or after `!HH:MM`, showing a `Reminder: {title} · {HH:MM}` banner (newest after older banners) with `Snooze 10m` and `Dismiss` actions, and sending a notification and chime according to Settings. `Snooze 10m` clears the banner and re-arms the same reminder to fire again after 10 minutes (persisted in state); `Dismiss` clears it until the next due date. Overdue reminders fire on the first tick after launch; done and archived tasks never remind, and completing or reopening a task clears its snooze.
- Task search and archive: `/` from neutral Main focus, or the 44 px search glyph in the `Tasks` header, opens a 48 px search field between the composer and rows and focuses it; clicking the glyph again (labelled `Close search` while open) closes the field and clears the query. Search is a transient case-insensitive filter on the trimmed query across title and `#tag` text; whitespace only is no filter. Filtering applies to open rows, Done fold rows, Archived fold rows and their counts; the header's `{open} open` count stays total. When nothing matches, the ledger shows `No tasks match.` beside a 16 x 16 hatch tile and zero-count folds are hidden. While the query is non-empty and matching archived rows exist, the `Archived (n)` fold renders expanded without changing the stored open preference and its toggle is blocked. `Esc` from any Main focus closes search and clears the query, except an open inline editor owns `Esc` first; Tab or clicking another control leaves text focus while keeping the open box and query. While the search field has keyboard focus, typing edits it and Main shortcuts do not fire. Hidden selections fall to the first matching row or none, and visible-row actions (`E`, `D`, `L`, Delete, Alt+Up/Down, editing, arrow navigation) act only on matching rows. Done rows have a 44 px archive glyph (`Archive {title}`) before delete and `A` on a focused done row archives it; archiving keeps `done = true`, sets `archived = true`, and removes it from Done. At launch, done unarchived tasks whose `done_at` is at least 30 days old auto-archive in one save; old done tasks with `done_at = None` are never auto-archived. Archived tasks stay visible to titles in Stats towers, Estimate accuracy and session labels, and are searchable, restorable and deletable under `Archived (n)`; Delete uses the shared undo slot and restores archived state. Archive and restore are locked while a timer runs; search and reminders keep working.
- Focus log corrections: Stats adds a `Focus log` section after tag rows and Top tasks and before Estimate accuracy whenever the selected range has sessions. It lists the newest 20 sessions in range (date descending, then original order descending) with a muted note `Showing the latest 20 of {n} sessions in this range.` when capped. Each 48 px row shows the task's current title (archived and done included; `Deleted task` for missing ids, `No task` when untagged), its tags/mode and date (date only when the range is not Today) on a muted second line, duration in mono on the right, and a 44 px delete glyph on hover or selection. `Enter` on a selected row or double-clicking its title opens an inline duration field seeded as `25m`, `1h30m` or `1h 30m`; valid input is 1 to 1440 minutes in `25m`, `1h30m`, `1.5h`, or plain-minutes form. `Enter` or clicking away commits, `Esc` cancels, and invalid or unchanged input closes without changing anything. Editing or deleting updates `day_log` and the task's `logged_secs` (archived included, and current repeat occurrence only) by the signed delta saturating at zero; editing or deleting a current session that counted as a completed pomodoro clears that flag and decrements the task's `pomodoros` once. Delete stores the session for 10 seconds of shared undo (`Ctrl+Z` or the Undo banner) restoring its original state and index.
- Idle pause: Settings > Alerts adds an `Idle pause` On/Off track below Notifications, default On, described as `Pause the running focus timer after 5 minutes without keyboard or mouse input. Idle time is not logged.` On each tick, an idle running focus phase pauses at the last input moment (clamped to the current focus segment), never credits idle time, saves, and shows `Paused at {HH:MM} after 5 minutes without input.` with an optional `Timer paused` system notification and no chime. Breaks are never auto-paused and the check pauses at most once. Linux loads X11/XScreenSaver through runtime `dlopen` (no compile-time X11 link); Windows uses `GetLastInputInfo`; tests and other targets treat idle as unavailable so the toggle still saves. The threshold is fixed at 5 minutes.
- Focus console with three modes:
  - Pomodoro: work, short break, and long break lengths and the cycle size come from Settings > Pomodoro, defaulting to 25 minute work sessions, 5 minute breaks, and a 15 minute long break after every 4 completed work sessions. `Auto-start breaks` defaults on and `Auto-start focus` defaults off; with either off, the next phase waits idle. An idle Pomodoro break can be started or skipped without a bound task.
  - Flowtime: counts up; after 25 minutes a moss "Break is due" line and a "Take a break" action appear. Taking a break logs the session and starts a fixed 5 minute break.
  - Countdown: 5 to 180 minutes in 5 minute steps, adjustable while idle.
  - The 60-block ring speaks each mode's language. Pomodoro groups blocks into five 5-minute chunks with elapsed-minute labels; Flowtime is open-ended with only a break-cue marker at 25 and the hour at the top; Countdown drains, starting full, with labels counting the minutes left. All three share a head dot on the moving edge, an inner arc sweeping once per minute, a boundary ripple, and a last-minute drift toward the rest colour. The line under the clock reads like `7:28 done · next 10 in 2:32` (Pomodoro), `break cue in 17:32` (Flowtime), or `7:28 done · of 25:00 total` (Countdown).
- Daily goal: an optional focus-time target in half-hour steps (Settings > Goal, off by default). Settings offers a `−` / `+` stepper, common presets (`Off`, `1h`, `2h`, `4h`, `6h`, `8h`), and today's total against the goal. When set, the top strip reads `Focus today 3h 20m / 8h 00m` and switches the duration to moss at the target. Stats shows a goal block with the percentage, an 8 px progress bar that turns moss when reached, and remaining or over time; AccessKit reads the goal total, percentage, and remaining time.
- Phase-end alerts: a short synthesized chime (rising for work finished, falling for break over, three beeps for countdown) played through the platform player, plus a system notification (`notify-send` on Linux, a toast on Windows). Both default on, toggle under Settings > Alerts, and stay silent when a phase ended while the app was closed.
- Active timers collapse the mode switcher: while the timer is running or paused, the mode track fades and collapses over 180 ms and is removed from pointer, Tab, and AccessKit navigation. The current mode stays visible in the context line (`Pomodoro · Focus`). Stopping expands it again.
- Top strip navigation: `Main`, `Stats`, `Focus`, and `Settings` text buttons sit left to right in the title strip, after `Focus today` on the two-row layout and before the window buttons on the one-row layout. All four are 44 px targets with 4 px gaps, 8 px before the window buttons, and 20 px side insets. Clicking `Main` from Stats, Focus, Settings, or Task details commits a pending edit, clears view-local transient state (session edit, pending import, copied feedback, theme picker, details draft), and returns to the main view focusing the `Main` tab; clicking it while already on Main just focuses and reveals it. `Main` also joins the Main keyboard cycle before `Stats`.
  - Below 600 px width the strip is two rows, 88 px tall: the 14 px hatched brand mark, `Ammolite`, and window buttons on row 1; `Focus today` left and the nav group right on row 2. If the `Focus today` readout would leave less than 8 px before the nav group, it is omitted for that frame instead of clipping.
  - At 600 px and wider the strip is one row, 44 px tall: the 14 px hatched brand mark, `Ammolite`, 16 px gap, `Focus today`, then the nav group with at least 12 px slack before it, then window buttons. With four tabs, `Focus today` is omitted at 360 px and at 600 px with a goal set rather than overlapping the nav group.
- Stats view: an in-window view with a ruled single column, reached from the top-strip `Stats` button.
  - Range track `Today` / `7 days` / `30 days` / `All time` (48 px track, 44 px segments); default `Today`, selected state is not persisted across restarts.
  - General focus time and session count come from real state: focus time sums `day_log` for the selected range (so legacy focus time and break-free credited time count), and the session count is the number of recorded `FocusSession` entries in that range (`1 session`, `0 sessions`, `{n} sessions`).
  - Highlights rows follow the daily goal block: comparison `vs yesterday` / `vs previous 7 days` / `vs previous 30 days` against the equal-length window before the selected range (`+`/`-` percent, `0%`, muted `No previous focus` or `None yet`; omitted for `All time`), `Best day` (`{Mon D} · {duration}`, ties to the newer day), `Daily average` (range total divided by non-zero in-range days, rounded down), `Streak` (`{current} day(s) · best {longest} day(s)` over consecutive local calendar days, current allowed to end yesterday while today is empty, longest across all days), and `Pomodoros` (in-range sessions with `counted_pomodoro`).
  - A `Last 7 days` mini row shows seven bars ending today from `day_log`, scaled from 4 to 28 px against the largest day in the window, with day-of-month numbers and today highlighted. Non-zero days expose hover text and AccessKit labels `YYYY-MM-DD · <duration>`; the row is not interactive.
  - A `Weekly towers` chart below it shows the same seven days as 132 px stacked columns, one segment per task display label plus a hatched `Older focus` remainder for `day_log` time not covered by sessions. Sessions group by the task's current title, with `No task` for untagged sessions and `Deleted task` when the task id is missing; zero-second sessions are ignored and repeated titles merge. Segment fills cycle through six token-derived colors in weekly-total order (ties by label), with `No task` and `Deleted task` treated as first-class labels; `Older focus` sits on top with a `line` fill and 1 px `ink_muted` diagonal hatch at 5 px spacing. Inline labels are durations only (`25m`, `1h 05m`), drawn in Spline Sans Mono 10.5 only when a segment is at least 13 px tall and the label fits inside its tower width minus 4 px. Hovering a day shows `YYYY-MM-DD · <duration>` plus one `{label} {duration}` line per segment; AccessKit exposes the same content joined by ` · `. The legend below lists labels in color order with 10 x 10 swatches, titles truncated to 24 characters plus `…`, and weekly totals in muted mono; `Older focus` is always last. An empty week shows `No focus time in the last 7 days.` and hides the legend. The chart is hover/AccessKit only and not a Tab stop.
  - A `Past year` heatmap shows 53 Monday-first week columns ending with the current week, with cells after today absent. Each present day reads `day_log` seconds and falls into five levels: zero uses `line`; nonzero days scale against the year's maximum at ratios up to 0.25, 0.50, 0.75, and above, filled with gamma-interpolated blends of `bg` and `accent`. The header shows `{total} · {n} active day(s)`, month abbreviations sit above the grid without overlap, and `Mon` / `Wed` / `Fri` appear beside it when the content is at least 360 px wide. Hovering a cell shows `YYYY-MM-DD · <duration>` at the lower right; a `Less` / `More` five-swatch legend sits below. The heatmap always covers the trailing year regardless of the Stats range tabs. AccessKit exposes `Past year focus heatmap, {n} active day(s), {total} total`. The chart is hover/AccessKit only and not a Tab stop.
  - Top tasks: shown after the tag rows and before Focus log when the range has sessions; lists up to five tasks by total session time in the range (current title including done and archived, `Deleted task` for missing ids, `No task` when untagged, truncated at 28 characters with `…`), sorted by seconds descending then label, each with duration and a thin 3 px proportional bar scaled against the top task.
  - Focus log: after Top tasks and before Estimate accuracy, lists the newest 20 recorded sessions in the selected range with title, muted tags/mode/date line, mono duration, and a 44 px delete glyph; inline edit corrects duration, invalid or unchanged input changes nothing, and deleting shows the shared Undo banner for 10 seconds. A note reads `Showing the latest 20 of {n} sessions in this range.` when capped. See the Focus log corrections bullet above for the exact totals, pomodoro and undo rules.
  - Estimate accuracy, shown when any task carries an estimate: done tasks compare logged time against their estimate (total and median ratio, an optimistic/pessimistic verdict, and the five furthest-off tasks), and open tasks already over their estimate are counted separately.
  - Tag breakdown rows list `#tag` durations plus an `Untagged` bucket for sessions credited without tags, sorted by duration descending, then label, with `Untagged` last on a tie. A session with multiple tags counts under each tag, so rows can add up to more than the general total; a note appears whenever any session in range has more than one tag.
  - Legacy `day_log` time without recorded sessions has no tag rows; it stays in the general total and bars, and the note `Older focus time stays in the total and has no tag rows.` appears with `0 sessions` when only legacy time exists. With no tag rows, `No tag rows in this range yet.` appears beside a 12 x 12 hatch tile. The empty-week note `No focus time in the last 7 days.` carries the same tile.
  - Footer `Esc returns to the timer.` closes to Main focusing the top-strip `Stats` button. View focus cycle is `Back` -> range track -> `Focus log` (when rows exist); Left/Right changes range with wrap while the range track is focused, Enter/Space advances range, Back closes, and Escape closes (cancelling an open session editor first). With a log row focused, Up/Down selects rows, Enter/Space edits, Delete deletes, and an inline editor uses Enter to commit, Esc to cancel, and Tab or click-away to commit and leave; `Ctrl+Z` undoes the last task or session deletion from anywhere in Stats.
- Focus view: an in-window timer presentation, reached from the top-strip `Focus` button or `F` from Main neutral focus.
  - One dominant digits-only clock in Spline Sans Mono Medium, starting at 112 px on the default narrow column and growing with the window width up to 184 px while capped at 28% of the view viewport height so it never takes over the page; it auto-shrinks to fit narrow columns with a 36 px minimum. It shows the same value as the Main dial: elapsed focus in Flowtime, otherwise remaining time, and the ready duration while idle. The clock never animates or rolls.
  - State line: `{Mode} · Ready` while idle, `{Mode} · Focus` while running, `Paused` while paused, `Break` during a break, or moss `Break is due` when Flowtime is due; completion notices reuse the Main console sentence. While active, a bound task line shows the task title below the state line.
  - Controls: primary `Start` / `Pause` / `Resume` (accent when enabled, disabled with tooltip `Select a task first` when no task is selected) and secondary `Stop` or `Skip break` while active. Pause freezes elapsed time; Stop logs elapsed focus as a session and returns to idle; Skip break resets a break without logging.
  - Flowtime break due shows `You have been at it 25m.` and a moss `Take a break` action above the controls. It logs the session and starts the 5 minute break.
  - Idle-only task picker: heading `Choose a task` followed by open tasks in ledger order as quiet 44 px rows. Clicking a row or pressing Enter on a focused row selects it and starts the timer; Up/Down moves selection. When no open tasks exist it shows `No open tasks. Add one in the timer view.` and Start stays disabled. The picker is completely absent from layout, focus, pointer, and AccessKit while running or paused.
  - Composition: the clock, state line, controls, picker, and footer sit centered vertically when the body fits the viewport with at least 28 px spare on both sides, and top-anchored with a 28 px top gap and 20 px trailing scroll gap on shorter windows.
  - `Esc` closes to Main focusing the top-strip `Focus` button. Focus view cycle (visual order, wrapping): idle with open tasks `task picker -> primary`; idle without open tasks `primary`; active `primary -> secondary`; plus the `Take a break` control before primary when the prompt is visible. Shift+Tab reverses.
- Mini mode: `M` from neutral Main focus or the tray's `Mini mode` item switches the window to a 340 x 220, non-resizable, always-on-top mini player with a state line, `Exit mini` text button, remaining or elapsed clock, selected or bound task title, and `Start`/`Pause`/`Resume` plus `Stop`/`Skip break` when applicable. Dragging the header moves the window. `M` or `Esc` exits and restores the previous view, focus, window size, and maximized state; entering while maximized uses the last non-maximized size, falling back to 430 x 760. Mini keys: `Enter`/`Space` activates the focused control, `Tab`/`Shift+Tab` and `Left`/`Right` cycle focus, `S` stops or skips the break, and `B` takes a Flowtime break when due. Start is disabled with tooltip `Select a task first` when idle with no selected open task; idle Pomodoro break ready shows `Start break` and `Skip break`. The title truncates with an ellipsis; mini state is transient and closing to the tray keeps it.
- Settings view: a `Settings` button in the title strip replaces the main content while the title strip and banners stay visible. It has seven sections:
  - Appearance: a searchable theme picker with All/Light/Dark filter over 124 built-in themes, applied immediately and saved.
  - Motion: Full or Reduced. Reduced makes every transition instant, including built-in egui animations.
  - Alerts: On/Off tracks for `Sound` (turning it on plays a preview chime), `Notifications`, and `Idle pause` (default On; described above).
  - Goal: `Daily goal` in half-hour steps, off by default. The stepper sits above the preset row, with `Today {focus} of {goal}` (or `Off: no daily target is tracked.`) below. Presets are selected-state controls; Left/Right and Enter/Space step the goal by 30 minutes.
  - Pomodoro: four rows of `−` / `+` steppers for `Work` (5 to 120 minutes in 5-minute steps), `Short break` (1 to 60 minutes in 1-minute steps), `Long break` (5 to 120 minutes in 5-minute steps), and `Cycle` (1 to 8 sessions before a long break), stored as whole minutes. Changes apply immediately to an idle Pomodoro timer and take effect on the next phase or cycle; the cycle progress clamps to the new cycle length. Below are On/Off tracks for `Auto-start breaks` (default On) and `Auto-start focus` (default Off; stops after a break only if the bound task is still open).
  - System: On/Off tracks for `Close to tray` (default On; hides the window instead of quitting when a tray exists) and `Launch at login` (default Off; applies the OS autostart entry and shows any error below the track without changing the saved setting).
  - Data: shows the save folder and a `Copy path` button that copies the folder and shows `Copied` for about 1.5 seconds. `Export` writes everything (tasks, sessions, day totals, settings) to one JSON file through the native save dialog; the timer is stored idle, never running. `Import` reads an export (or a bare `state.json` copy) through the native open dialog, validates it, and shows what it contains before anything changes; confirming first backs the current data up in the save folder as `state-before-import-YYYYMMDD-HHMMSS.json`, then replaces it. Import is disabled while a timer is running, and invalid files are rejected with a reason and change nothing.
  - `Back`, `Esc`, and the Tab cycle (`Back`, Theme, Motion, Sound, Notifications, Idle pause, Daily goal, Work, Short break, Long break, Cycle, Auto-start breaks, Auto-start focus, Close to tray, Launch at login, `Copy path`, `Export`, `Import`, plus `Replace data` and `Cancel` while an import waits for confirmation) keep the view keyboard operable. Enter/Space toggles an On/Off track or steps a Pomodoro value up, Left/Right selects an explicit On/Off state or steps a Pomodoro value, and Left/Right on `Daily goal` steps in half-hour increments. The autostart entry is also re-synced at launch. `Esc` cancels a pending import before it closes Settings, and the confirmation starts focused on `Cancel`. The timer keeps running and saving while Settings, Stats, or Focus view is open.
- Borderless window chrome: the app uses a custom title strip instead of OS decorations. The strip is 88 px tall below 600 px window width (two 44 px rows) and 44 px tall at 600 px and wider, with a 1 px hairline. Dragging anywhere on the strip outside the nav and window buttons moves the window; double-clicking toggles maximize and restore. Minimize, Maximize/Restore, and Close are 44 x 44 painted buttons (pointer and AccessKit, outside the Tab ring), and invisible 5 px edge and 10 px corner zones resize the window with matching cursors.
- Focus time is credited to the selected task and to today's total, and each credited focus stretch also appends an immutable `FocusSession` (local day, credited seconds, task id, tag snapshot, mode). A running timer keeps counting from its real start time if the app is closed and reopened; completion that happened while closed is caught up on the next launch. While a timer is active the window title shows the remaining or elapsed time.
- System tray and launch at login: the tray menu carries state-aware labels and enabled states: `Show Ammolite` / `Hide Ammolite`, `Start` / `Pause` / `Resume` / `Start break`, `Stop` / `Skip break`, `Take a break` (enabled only while a Flowtime break is due), `Mini mode` / `Exit mini mode`, and `Quit Ammolite`. Its dynamic compact title is `{clock} · {phase}` while active (for example `24:10 · Focus`, with ` · Paused` or `Break due` when applicable), `Break ready` for an idle Pomodoro break, and `Ammolite` otherwise; the tooltip uses `Ammolite · {clock} · {state}` when idle or `{title} · {task}` when active. On Linux the compact title is set as the AppIndicator label (tooltips are unavailable and AppIndicator reports no tray clicks, so Show/Hide drives visibility); on Windows and macOS the tooltip updates and left-clicking the tray icon toggles the window. With Settings > System `Close to tray` on (default) and a tray available, closing the window hides it instead of quitting; the timer, reminders, notifications, and chimes keep running and the tray icon brings the window back. Without a tray the close button quits normally. `Launch at login` (default off) writes a Linux `~/.config/autostart/ammolite.desktop` entry (honoring `XDG_CONFIG_HOME`), a Windows `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value via `reg`, or a macOS `~/Library/LaunchAgents/com.ammolite.app.plist`; startup re-syncs the entry with the saved setting, and a failure shows its error under the toggle without changing state. A local single-instance lock on `127.0.0.1:47832` makes a second launch raise the running window and exit instead of opening a duplicate.
- Active timers lock task changes (open-row checkboxes, edit, archive, notes/checklist, and delete controls, Done-row archive, and Archived-row restore/delete are disabled; adding tasks, searching, opening task details, session corrections, and reminders still work). The bound task stays visible while other tasks are locked with the tooltip `Stop the timer to change tasks`.
- Local persistence: `state.json` is written atomically through `state.json.tmp` and rename. If the file is unreadable or has an unsupported version, it is moved to `state.json.bak`, the app starts fresh, and shows a dismissible recovery banner. A failed save keeps the app usable, shows the OS error in a dismissible banner, and retries on the next change. Older state files without task `tags`, schedule fields, archive fields, `done_at`, notes, checklist, snooze, Pomodoro/system settings, or session ids load normally without recovery or a backup file; defaults are empty/absent, idle pause, auto-start breaks, and close to tray default true, session ids and out-of-range settings are normalized in memory on load and import, notes and checklist are clamped to their limits, and new fields are written on the next save. Old task titles are not retroactively parsed for tags or schedule tokens until edited; old `done_at = None` tasks never auto-archive; old `day_log` time remains in general totals. Exports and imports keep state version 1; malformed due dates, reminders above 1439, or archived-but-not-done tasks are rejected with a reason, and archived tasks must still be done.
- Keyboard and mouse operation, 44 px targets (including row delete, composer plus/Add, top-strip nav, window buttons, and Settings controls), 124 built-in themes, narrow layout below 780 px and two-column layout at or above 780 px. Default window is 430 x 760; minimum is 360 x 520; mini mode is fixed at 340 x 220.

## Typography and motion

- **Instrument Sans** (Regular, Medium, SemiBold, Bold) carries the UI: wordmark, task titles, labels, buttons, prose, tag lines, Stats labels and notes, and hints.
- **Spline Sans Mono** (Medium, SemiBold, Bold) carries the timer clocks (Main dial, Focus view big clock, and the 46 px mini-mode clock) as well as the standalone numeric readouts: the Stats big total, tag durations, 7-day day numbers, task logged times, the `Focus today` duration, the `Tasks` open count, the `Done (n)` count, the countdown value, and the save path. The clock uses Medium with uniform digit cells and a narrower 0.62-cell colon so spacing and centering stay even; the dial clock is centered on its ink and moves up 10 px only when a state line sits below it. Prose lines that contain numbers stay in Instrument Sans.
- Motion uses five fixed durations in `src/motion.rs`: hover 120 ms, press 80 ms, standard transitions 180 ms, done-row fade 160 ms, and slow 220 ms. Motion explains state changes only (collapsing the mode track, dial fill and phase changes, dial tick glide with cubic-in-out easing, hover and press colors, view entry, done rows, Stats chart entry growth, and Stats range fade with Top tasks bar morph) and never loops. Theme changes stay instant so colors never pass through low-contrast midpoints. View entry for Settings, Stats, Focus view, and Task details fades and slides 10 px from the right over 220 ms, instant under Reduced.

## Run

Requires a Rust toolchain (tested with rustc and cargo 1.100.1) and the usual eframe/glow desktop libraries for your OS. Linux builds also need GTK 3 and AppIndicator development headers (`libgtk-3-dev libayatana-appindicator3-dev` on Debian/Ubuntu) for the tray; without a tray host the app still runs and simply quits on window close.

```sh
cargo run --release
```

Or build and launch the binary directly:

```sh
cargo build --release
./target/release/ammolite
```

Run the tests with:

```sh
cargo test
```

The release binary is written to `target/release/ammolite` (or `target\release\ammolite.exe` on Windows).

To build the per-user Windows installer from Linux, install NSIS (`makensis`) and the `x86_64-pc-windows-gnu` Rust target, then run:

```sh
packaging/windows/build-installer.sh
```

The installer is written to `target/x86_64-pc-windows-gnu/Ammolite-Setup-<version>.exe`. It installs under `%LOCALAPPDATA%\Programs\Ammolite`, adds a Start menu shortcut, an app icon, and an Add or Remove Programs entry, and keeps saved focus data in `%APPDATA%\ammolite` when uninstalled. The Windows installer is not code-signed.

## Data location

Ammolite stores everything in one local JSON file and never uses the network. The Settings view shows the active folder and can copy it to the clipboard.

- Linux: `$XDG_DATA_HOME/ammolite/state.json`, defaulting to `~/.local/share/ammolite/state.json`
- Windows: `%APPDATA%\ammolite\data\state.json`
- Override: set `AMMOLITE_DATA_DIR` to a directory, and Ammolite reads and writes `state.json` there.

Backups from recovery are written next to it as `state.json.bak`. An export file wraps the same state with a small header (`app`, `export_version`, `exported_at`); importing one replaces the current data after writing a `state-before-import-YYYYMMDD-HHMMSS.json` backup next to `state.json`, which can itself be imported to undo. There is no merge: an import is a restore, not a sync.

## Shortcuts

Global shortcuts work from neutral focus on the Main view only and require no modifiers. Press `Esc` on any focused control to return to neutral focus. While Settings, Stats, Focus, or Task details view is open, the Main global timer and task shortcuts are inactive and each view uses its own focus cycle. Mini mode has its own small key set listed below; `M` enters it from neutral Main focus and `M` or `Esc` leaves it from any mini focus.

### Mini mode

| Context | Key | Action |
| :--- | :--- | :--- |
| Any mini focus | `M` / `Esc` | Exit mini mode and restore the previous view, focus, and window size |
| Any mini focus | `Tab` / `Shift+Tab` | Cycle focused controls: primary, secondary when active or idle break ready, `Exit mini` |
| Any mini focus | `Left` / `Right` | Previous or next mini control (wraps) |
| Any mini focus | `S` | Stop the timer, or skip the break |
| Any mini focus | `B` | Take a Flowtime break when due |
| Focused primary | `Enter` / `Space` | Start, pause, or resume |
| Focused secondary | `Enter` / `Space` | Stop or skip the break and focus primary |
| Focused `Exit mini` | `Enter` / `Space` | Exit mini mode |

### Main view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any control | `Tab` / `Shift+Tab` | Move focus through the visible controls: composer, search field (while search is open), open rows, done fold, done rows (fold open and idle), archived fold, archived rows (archived fold open and idle), mode track (idle), countdown stepper (idle Countdown), primary button, secondary button (active), `Main`, `Stats`, `Focus`, `Settings` |
| Neutral | `A` | Focus the task composer |
| Neutral | `/` | Open and focus task search (from neutral Main focus only) |
| Neutral | `F` | Open the Focus view |
| Neutral | `M` | Enter mini mode (exit with `M` or `Esc`) |
| Neutral | `Up` / `Down` | Select previous or next matching open task |
| Neutral | `Enter` / `Space` | Start, pause, or resume the selected task |
| Neutral | `E` | Edit the selected task title and tags |
| Neutral | `N` | Open notes and checklist for the selected open task |
| Neutral | `D` | Toggle done for the selected task (idle only) |
| Neutral | `Delete` | Delete the selected task (deleting the bound task while active stops the timer without logging) |
| Neutral / focused row | `Ctrl+Z` | Undo the last task or session deletion (within 10 seconds; also the banner's Undo button) |
| Neutral / focused row | `Alt+Up` / `Alt+Down` | Move the selected open task up or down among open tasks |
| Neutral / focused row | `L` | Log time manually on the selected task: type `25m`, `1h30m`, `1.5h`, or plain minutes, then Enter. Counts toward today, the task, and sessions, never as a pomodoro |
| Neutral | `S` | Stop the timer, or skip a break |
| Neutral | `B` | Take a break when a Flowtime break is due |
| Neutral | `1` / `2` / `3` | Switch to Pomodoro / Flowtime / Countdown (idle only) |
| Neutral | `T` | Toggle light and dark theme on the Main view |
| Any Main focus | `Esc` | Close search and clear the query while search is open; otherwise return to neutral focus. An open inline edit or import confirmation consumes Esc first |
| Search field | Type | Filter open, Done and Archived rows live without firing Main shortcuts |
| Search field | `Tab` / `Shift+Tab` | Leave text focus and move through the Main cycle, keeping the search box and query open |
| Composer | Type | Parse `#tags`, `t1.5h` estimates, `@due`, `~repeat`, and `!HH:MM` reminder tokens on add or edit |
| Composer | `Enter` | Add the typed task with tags and schedule tokens, clear the field, keep focus for the next entry; title-only-empty text (tags/schedule only) is ignored |
| Composer | `Esc` | Clear the field and leave focus |
| Composer | Click `+` | Focus the field |
| Composer | Click `Add` | Add the typed task when the parsed title is not blank (disabled otherwise) |
| Inline edit | `Enter` | Commit the parsed title, tags, estimate and schedule |
| Inline edit | `Esc` | Cancel the edit, keeping old title, tags, estimate, schedule |
| Inline edit | `Tab` / `Shift+Tab` | Commit the edit and move focus |
| Inline edit | Click elsewhere or click the primary Start button | Commit the edit; Start then begins the timer on the renamed task in both layouts |
| Focused control | `Enter` / `Space` | Activate the control |
| Focused mode track | `Left` / `Right` | Previous or next mode (wraps, idle only) |
| Focused countdown stepper | `Left` / `Right` | Decrease or increase by 5 minutes (idle only) |
| Focused task row | `Enter` / `Space` | Toggle done |
| Focused task row | `Up` / `Down` | Select previous or next open task |
| Focused task row | `E` / `D` / `N` / `Delete` | Edit title and tags, toggle done, open task details, or delete the selected task |
| Task row details glyph | Click | Open notes and checklist for that task (left of Delete; 44 px target) |
| Focused done fold | `Enter` / `Space` | Expand or collapse the done list |
| Focused done row | `Up` / `Down` | Select previous or next done task (fold open, idle only) |
| Focused done row | `Enter` / `Space` | Restore the done task to the open list and focus its row |
| Focused done row | `A` | Archive the done task (idle only); the row leaves Done and joins Archived |
| Focused done row | `Delete` | Delete the done task and its logged time |
| Done row archive glyph | Click | Archive the done task (disabled while the timer runs) |
| Focused Archived fold | `Enter` / `Space` | Expand or collapse Archived (blocked while a non-empty search query forces it open) |
| Focused archived row | `Up` / `Down` | Select previous or next archived task (idle only) |
| Focused archived row | `Enter` / `Space` | Restore the archived task to Done and focus its done row or the Done fold |
| Focused archived row | `Delete` | Delete the archived task; Undo restores its archived state |
| Focused `Main` | `Enter` / `Space` | Focus the `Main` tab in the title strip |
| Focused `Stats` / `Focus` / `Settings` | `Enter` / `Space` | Open that view |

Filtering changes selections: hidden open, done and archived selections fall to the first matching row or none. `E`, `D`, `L`, Delete, Alt+Up/Down and row editing act only on matching visible open rows; Up/Down on a focused open row moves through matching rows only. Search and selection state are transient and not persisted.

### Task details view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any details control | `Tab` / `Shift+Tab` | Cycle focus through `Back`, Notes, new checklist item, `Add` |
| Focused `Back` | `Enter` / `Space` | Close Task details and return focus to the selected Main row |
| Focused Notes | Type | Edit notes directly; changes save as you type |
| Focused new checklist item | Type and `Enter` | Add a trimmed checklist item (120 characters max); `Enter` on an empty field does nothing |
| Focused `Add` | `Enter` / `Space` | Add the typed checklist item |
| Details view | `Esc` | Close Task details and return to Main |
| Details view | Mouse | Click notes to focus them; click a checkbox to toggle an item; click `Remove` to delete an item; click `Back` to close |

Notes and checklist edits are disabled while a timer runs. Main global shortcuts (`A`, `E`, `S`, `B`, `T`, `1`/`2`/`3`, arrows, Enter, `/`) are inactive in Task details.

### Stats view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any Stats control | `Tab` / `Shift+Tab` | Cycle focus among `Back`, the range track, and the `Focus log` when rows exist |
| Focused `Back` | `Enter` / `Space` | Close Stats and focus the top-strip `Stats` button |
| Focused range track | `Left` / `Right` | Previous or next range (wraps `Today`, `7 days`, `30 days`, `All time`) |
| Focused range track | `Enter` / `Space` | Advance to the next range with wrap |
| Range track | Click a segment | Select that range immediately |
| Focused Focus log row | `Up` / `Down` | Select previous or next session in the current range (clamped) |
| Focused Focus log row | `Enter` / `Space` | Edit the selected session duration inline |
| Focused Focus log row | `Delete` | Delete the session; Undo banner or `Ctrl+Z` restores it within 10 seconds |
| Session inline edit | Type and `Enter` | Commit a valid 1 to 1440 minute duration (`25m`, `1h30m`, `1.5h`, plain minutes); invalid or unchanged input closes without change |
| Session inline edit | `Esc` | Cancel the edit, keeping the original duration |
| Session inline edit | `Tab` / `Shift+Tab` | Commit a valid duration and move focus |
| Stats view / any Stats focus | `Ctrl+Z` | Undo the last task or session deletion within 10 seconds |
| Stats view | `Esc` | Cancel an open session editor first; otherwise close Stats and focus the top-strip `Stats` button |

### Focus view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any Focus control | `Tab` / `Shift+Tab` | Move through the visible Focus controls in visual order (task picker when idle with open tasks, `Take a break` when due, primary, secondary when active) |
| Focused task picker | `Up` / `Down` | Select previous or next open task |
| Focused task picker | `Enter` / `Space` | Start the timer on the selected task and focus the primary button |
| Focused `Take a break` | `Enter` / `Space` | Log the session, start the 5 minute Flowtime break, and focus the primary button |
| Focused primary | `Enter` / `Space` | Start, pause, or resume |
| Focused secondary | `Enter` / `Space` | Stop or skip break, then focus the primary button |
| Focus view | `Esc` | Close Focus and focus the top-strip `Focus` button |

### Settings view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any Settings control | `Tab` / `Shift+Tab` | Cycle focus through `Back`, Theme, Motion, Sound, Notifications, Idle pause, Daily goal, Work, Short break, Long break, Cycle, Auto-start breaks, Auto-start focus, Close to tray, Launch at login, `Copy path`, `Export`, `Import` (wraps; `Import` is skipped while a timer runs, and `Replace data` / `Cancel` join while an import waits) |
| Focused control | `Enter` / `Space` | Activate `Back`, `Copy path`, `Export`, `Import`, `Replace data`, or `Cancel`; open Theme picker; toggle an On/Off track; step Daily goal or a Pomodoro value up |
| Focused On/Off track | `Left` / `Right` | Select On (Left) or Off (Right) explicitly for Motion, Sound, Notifications, Idle pause, Auto-start breaks, Auto-start focus, Close to tray, or Launch at login |
| Focused Daily goal | `Left` / `Right` | Decrease or increase the goal in half-hour steps |
| Focused Work / Short break / Long break / Cycle | `Left` / `Right` | Decrease or increase by that row's step (5, 1, 5, or 1) within its range |
| Theme picker open | type, `Up` / `Down`, `Tab`, `Enter`, `Esc` | Search, move highlight, cycle All/Light/Dark filter, apply theme, close |
| Focused Motion track | `Left` / `Right` | Select Full or Reduced |
| Settings view | `Esc` | Cancel a pending import, or close Settings and return focus to the `Settings` button in the title strip |

The window buttons are outside the app Tab ring; use the operating system's window shortcuts for keyboard minimize, maximize, and close. The ledger legend shows the common Main-view shortcuts: `A add · Enter start · E edit · N details · Del delete · / search`.

## Fonts and credits

Two font families are embedded in the binary under the SIL Open Font License 1.1:

- Instrument Sans: UI family, static instances Regular, Medium, SemiBold and Bold. License: `assets/fonts/OFL-InstrumentSans.txt`.
- Spline Sans Mono: timer clocks and numeric readouts, static instances Medium, SemiBold and Bold. License: `assets/fonts/OFL-SplineSansMono.txt`.

The earlier Archivo and Sora fonts, with their license files, were removed.

## Known limits and skipped scope

- Task notes and checklist are plain text only (no rich text, due dates, or item reordering), capped at 2000 note characters, 20 checklist items, and 120 characters per item. Task search matches titles and `#tag` text only, not notes or checklist items. Notes save on each edit, and checklist items cannot be edited in place, only toggled or removed.
- Reminder snooze is a fixed 10 minutes; a snoozed reminder fires once more when that window elapses, and snooze state is stored per task in `state.json`. Snooze is cleared when a task is completed, reopened, or its due/repeat occurrence advances.
- Tags are not retroactively parsed from old task titles. A task saved before this feature that already contains literal `#word` keeps that text in its title until it is edited, at which point normal tag parsing applies.
- Tag syntax is whitespace-delimited and applies to new or edited input, so a literal `#word` typed into a title becomes a tag; use punctuation attached to the word (`#word,`) or a non-tag context (`C#`) when literal text is intended.
- Tags have no manager, rename, delete, color, picker, filter, search, or ordering UI. Tags beyond the 5-tag cap and tag-only inputs are dropped on commit.
- Old `day_log` data has no tag breakdown and no session count. Legacy time stays in the general total and 7-day bars, but produces no tag rows and is explained by the legacy note. The only way to add historical tag seconds is to run new focus sessions.
- `sessions` can be corrected in duration or deleted only through the Stats `Focus log`; there is no session split, backfill, task/tag/mode/day editing, or bulk pruning, and sessions beyond the newest 20 in range remain in totals but are not listed (narrow the range to see older days). Export and import move the whole file at once; import replaces rather than merges, resets the timer to idle, and keeps a timestamped backup of the replaced data in the save folder.
- The Stats range selection is transient and resets to `Today` on launch. `Weekly towers` always covers the last 7 local days and `Past year` always covers the trailing 53 calendar weeks; neither follows the range tabs.
- Weekly towers use each task's current title, so renaming a task relabels its earlier sessions in the chart; duplicate titles merge, missing ids merge under `Deleted task`, and `No task` is separate. More than 6 distinct labels in a week repeat the 6-color cycle. Inline segment labels are omitted when a segment is shorter than 13 px or the time does not fit inside its tower width minus 4 px; the exact values remain in the hover tooltip and AccessKit label. No breakdown table, task-name labels inside towers, zoom, pan, or heatmap navigation exists.
- Legend labels longer than 24 characters are truncated with `…` in the visible legend while the full title appears in the hover tooltip and AccessKit. The heatmap month labels shift or drop to avoid overlap at narrow widths; heatmap cells are hover/AccessKit only, not clickable or Tab stops.
- Single instance uses a fixed loopback port (`127.0.0.1:47832`): a second launch connects to it to raise the running window and exits, and the lock is machine-wide rather than per data directory. If another process already owns that port, Ammolite cannot start and exits silently. Repeating tasks keep one task row; snooze and reminders are checked only while Ammolite is running (including hidden in the tray), never by a separate background service.
- Schedule tokens are typed text, not a date picker or calendar integration; due dates are local calendar dates, monthly recurrence clamps to the month's last day, and reminders are checked at most once per second on the app tick, so a reminder can fire up to about a second after its minute and overdue reminders fire on the first tick after startup. Search is transient (not persisted), there is no bulk archive or archive expiry, and auto-archive runs only at launch for done tasks with `done_at` at least 30 days old.
- English-only interface. RTL layout is not implemented.
- A session is credited wholly to the local day in which it ends, including sessions that cross midnight.
- Settings covers Appearance, Motion, Alerts (sound, notifications, idle pause), the daily goal, Pomodoro intervals and auto-start toggles, System (close to tray and launch at login), the save location readout, and export/import. Idle pause stays fixed at 5 minutes; accounts and sync remain out of scope. Tray behavior depends on the desktop: Linux uses GTK/AppIndicator, Windows the notification area, and macOS a status item; without a working tray the app quits on close and Close to tray has no effect. Linux AppIndicator has no tooltip API (the compact title is set as its label where the host shows one) and does not report tray icon clicks, so left-click toggling applies to Windows and macOS only; dynamic menu labels and enabled states, snapshot diffs, and Linux GTK-thread marshalling are covered by tests and process runs, but real tray panel interaction, tooltip rendering, and click behavior were not runtime-tested here, and the Windows/macOS paths are checked statically and by cross-compilation. Launch at login uses `reg.exe` on Windows and a LaunchAgent on macOS; runtime autostart verification was done on Linux only. Idle detection depends on the platform: Linux uses X11 XScreenSaver through runtime `dlopen` and no-ops on Wayland or when `DISPLAY`, `libX11` or `libXss` is unavailable; Windows uses `GetLastInputInfo`; other targets and tests no-op while the toggle still saves. Idle pause applies only to running focus phases, never breaks. File dialogs are native (XDG Desktop Portal on Linux, so a portal backend or zenity is needed there).
- Borderless window behavior and mini-mode AlwaysOnTop, maximize restore, and drag depend on the window manager. Linux verification ran under Xvfb, which has no window manager, so drag, double-click maximize, minimize, maximize and restore visuals, AlwaysOnTop, and real edge resize still need a desktop check. Under Xvfb the window buttons were exercised for hover, pressed, and Close; `Minimize` and `Maximize` sent their viewport commands without crashing the process, and `Close` exited it. Mini mode was exercised live at 340 x 220 for state, clock, task truncation, Start/Pause/Resume, Stop/Skip break, keyboard routing, light and dark themes, and restoring a resized 620 x 700 window; its transient entry/exit state and tray snapshot are covered by tests. Real tray panel interactions, hiding and restoring the window, and launch at login at desktop session start were not runtime-tested in this environment; the hidden window's timer, reminders, snooze, and tray actions are covered by state-level tests.
- Clock jumps that would replay more than 64 timer transitions are clamped back to idle and focus instead of catching up indefinitely.
- The Windows atomic replace path uses `MoveFileExW`. A Windows executable is built and published with each release, but runtime verification so far was done on Linux only.
- Custom-painted controls expose AccessKit roles, labels, and selected/disabled states, but a full screen-reader test pass is out of scope.
- Hidden scrollbars keep columns clean but show no persistent scroll position; wheel, touchpad, and keyboard focus reveal still scroll the content.
- Hairline borders (approximately 1.3:1 to 1.4:1 against the background by design) carry the quiet paper look; text and non-text indicators meet the contrast targets documented in `docs/verification.md`.

## More

- `DESIGN.md`: design direction, palette, typography, motion constants, chrome, view layouts, focus and keyboard maps, and component rules.
- `docs/verification.md`: click-through results, screenshots, contrast audit, and the antislop Delivery Gate report.
- `docs/superpowers/specs/2026-12-19-ammolite-sora-towers-heatmap-design.md` and `docs/superpowers/plans/2026-12-19-ammolite-sora-towers-heatmap.md`: approved Sora clock, weekly towers, and past-year heatmap design and plan.
- `docs/superpowers/specs/2026-12-18-ammolite-tags-stats-focus-design.md` and `docs/superpowers/plans/2026-12-18-ammolite-tags-stats-focus.md`: approved tags, Stats, and Focus design (including the 2026-12-19 timer font amendment) and implementation plan.
- `docs/superpowers/specs/2026-12-18-ammolite-ui-refresh-design.md` and `docs/superpowers/plans/2026-12-18-ammolite-ui-refresh.md`: approved refresh design and implementation plan.
- `docs/superpowers/specs/2026-12-18-ammolite-core-design.md` and `docs/superpowers/plans/2026-12-18-ammolite-core.md`: original core design and plan.

## Screenshots

| File | Scenario |
| :--- | :--- |
| `01-empty-light.png` | Empty state, 430 x 760 light |
| `02-tasks-light.png` | Tasks with composer and focused row, 430 x 760 light |
| `03-pomodoro-running-light.png` | Pomodoro running with mode track collapsed |
| `04-break-auto-light.png` | Break auto-started with notice |
| `05-flowtime-due-light.png` | Flowtime with break due action |
| `06-countdown-finished-light.png` | Countdown finished and logged |
| `07-dark-running.png` | Dark theme while running |
| `08-wide-light.png` | Wide two-column layout with done fold open, 1000 x 720 |
| `09-min-dark.png` | Minimum size, 360 x 520 dark |
| `10-recovery-banner.png` | Recovery banner after corrupt state |
| `11-save-error-banner.png` | Save error banner with OS message |
| `12-unicode-wrap-light.png` | Long mixed-script title wrapping |
| `13-settings-light.png` | Settings view, 430 x 760 light |
| `14-settings-dark-reduced.png` | Settings with Dark and Reduced selected |
| `15-settings-wide.png` | Settings centered at 560 px on a 1000 x 720 window |
| `16-composer-typing.png` | Composer with typed text and enabled Add |
| `17-composer-hover.png` | Composer hover state |
| `18-composer-focused.png` | Composer focused with ring |
| `19-window-close-hover.png` | Close button hover state |
| `20-window-close-pressed.png` | Close button pressed state |
| `21-settings-copied.png` | Settings with `Copied` feedback focused |
| `22-tags-light.png` | Tag rows in light theme with Done fold open (`#work #deep`, `#reading`, `#کار`, Done row `#work`) |
| `23-tags-dark.png` | Tag rows in dark theme with Done fold open |
| `24-inline-edit-tags.png` | Inline edit composing title plus `#work #deep` tags |
| `25-stats-today-light.png` | Stats Today range with general total, session count, 7-day bars, tag rows and overlap note |
| `26-stats-7days-light.png` | Stats 7 days range |
| `27-stats-alltime-light.png` | Stats All time range |
| `28-stats-legacy-light.png` | Stats after loading legacy-only state: general total, `0 sessions`, no tag rows, legacy note |
| `29-stats-overlap-untagged-dark.png` | Stats 7 days dark showing multi-tag overlap and `#untagged` beside `Untagged` |
| `30-stats-empty-light.png` | Empty Stats view: `0m`, `0 sessions`, empty tag note |
| `31-focus-idle-light.png` | Focus view idle with big mono clock, Ready state, Start and task picker |
| `32-focus-running-light.png` | Focus view running with bound task and Pause/Stop |
| `33-focus-paused-dark.png` | Focus view paused in dark theme with Resume/Stop |
| `34-focus-due-light.png` | Focus view Flowtime break due with Take a break prompt |
| `35-focus-min-light.png` | Focus view at 360 x 520 minimum size |
| `36-strip-600-light.png` | One-row top strip at 600 px with Stats focused and three nav buttons |
| `37-stats-wide-light.png` | Stats view centered at 1000 x 720 |
| `38-focus-wide-light.png` | Focus view wide at 1000 x 720 |
| `39-focus-empty-light.png` | Focus view idle with no open tasks and disabled Start |
| `40-stats-towers-heatmap-light.png` | Full Stats page at 600 x 900 light with weekly towers, legend, and past-year heatmap |
| `41-stats-towers-heatmap-dark.png` | Full Stats page at 600 x 900 dark |
| `42-stats-tower-hover-light.png` | Weekly tower hover tooltip with day total and per-task breakdown |
| `43-stats-heatmap-hover-light.png` | Past-year heatmap hover caption for today |
| `44-stats-towers-heatmap-430-dark.png` | Stats charts at 430 x 760 dark |
| `45-stats-towers-heatmap-430-light.png` | Stats charts at 430 x 760 light |
| `46-stats-towers-360-light.png` | Weekly towers and legend at 360 x 520 |
| `47-stats-heatmap-360-light.png` | Past-year heatmap at 360 x 520 with weekday labels hidden |
| `48-stats-empty-week-600-light.png` | Empty weekly towers note and all-zero past-year heatmap at 600 x 900 |
| `49-stats-legacy-hatch-600-light.png` | Legacy-only `Older focus` hatched tower and heatmap levels at 600 x 900 |
| `50-stats-many-labels-600-light.png` | More than 6 task labels wrapping the 6-color legend at 600 x 900 |
| `51-stats-towers-heatmap-wide-light.png` | Centered 560 px Stats column at 1000 x 900 with towers and heatmap |

## License

Ammolite is free software under the GNU General Public License, version 3. See [LICENSE](LICENSE).
