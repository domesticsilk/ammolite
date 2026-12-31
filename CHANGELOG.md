# Changelog

## 0.7.1 (2026-12-31)

- Weekly towers by tag: Stats towers now segment each day by task tag instead of task title. A session counts once, under the first tag on its task that is not hidden (a deleted task's sessions use the tags recorded on the session); sessions with no visible tag land in `No tag`, and session-less day-log time stays hatched `Older focus`. Under the towers, `Tags in towers` lists every tag with a checkbox; unchecking a tag leaves it out of the segmentation, so hiding grouping tags such as `main` and `extra` leaves subject towers. The choice persists as `Settings.hidden_tower_tags` (serde default empty, so old state files load unchanged and nothing is hidden until unchecked). Keyboard: Tab to the list, arrows move, Enter or Space toggles.

## 0.7.0 (2026-12-31)

- Settings redesign: five sections (Appearance with Theme, Interface scale, App font, Timer design, and Motion together; Timer with Daily goal, Intervals, and auto-start; Alerts; System; Data), one row grammar with a shared 216 px control column and hairlines between rows, shortened descriptions, and no Persian text in app UI copy (font sample is English only; Vazirmatn remains a font option with glyph fallback for user task titles).
- Interface scale and app font: Settings Appearance gains an interface scale stepper (80 to 140 percent in 10-point steps, persisted as `Settings.ui_scale_percent` with serde default 100, applied through egui zoom on startup and immediately, mini mode included; egui built-in keyboard zoom is disabled and Ctrl/Cmd + / - / 0 route through the same persisted setter; `Reset to 100%` appears while scaled) and an app font picker (persisted as `Settings.app_font` with serde default `instrument_sans`, so existing users keep the current look). Four UI typefaces with live previews in each candidate face: Instrument Sans (default), Vazirmatn (Persian and Latin, four weights), Atkinson Hyperlegible (Regular/Bold, Medium reads Regular and SemiBold reads Bold), and Spline Sans Mono (already bundled). Spline Sans Mono stays the clock and numeric face for every choice; fallback runs chosen face, then Vazirmatn, then Instrument Sans, so Persian glyphs render shaped instead of boxes (egui has no bidirectional reordering, so mixed-direction order remains imperfect). Added OFL font assets total 609,711 bytes including license files; IBM Plex Serif was evaluated and rejected on size.

- Today-aware Main: connects the Main view directly to today's plan with no schema change (`src/today.rs` pure logic, unit-tested). Adds a 44 px today summary row in the ledger after composer and search with a hairline bottom and right-aligned quiet `Plan` action (`3 due today · 2h 30m planned · 1 overdue` with overdue in accent only when above zero, `{n} due today · no estimates`, or `Nothing due today`; AccessKit label includes the counts; click or `Enter` opens Plan on the current week scrolled to today; distinct from the top-strip Focus today logged-vs-goal readout). Adds a reserved 20 px progress slot under the console title alongside the reserved 18 px phase slot showing 12 ink blocks plus up to 6 accent over-estimate blocks, a mono readout (`45m of 1h`), and inline checklist done/total when present, backed by persisted `logged_secs` (logged only with no blocks when unestimated). Below the controls, renders mutually exclusive `Up next` (next open due-today task after the selected task in Plan slice order, no wrap; click or `Enter` selects only; disabled while running or paused; idle break-ready prefix in rest color; hidden when none) or a full-width hairline `Start with {title}` button (idle, not break-ready, selected not due today, none, or done, and a due-today open task exists; selects the first due-today task and starts the current mode; falls back to the existing hint when nothing is planned). Updates the Main Tab cycle to place the today summary after search and `Up next` / `Start with` after archived rows and before the mode track.
- Plan carry-over: added a manual `Move to today` button to the Plan `Overdue` header (wide and narrow, 44 px, keyboard reachable after `Import`) that moves every open, non-archived task due before today, including past days inside the displayed week, to today. It clears `reminded_for`, keeps repeat, reminder time, estimates, tags, notes, and checklists, is locked while a timer runs, and reports through the existing 10-second undo banner (`Moved {n} tasks to today`); `Undo` restores the previous due dates. No auto-carry and no new setting.
- Plan vs actual: added a Stats block after `Weekly towers` comparing planned time with logged focus time per day. Planned time is persisted as daily snapshots (`plan_snapshots` in the state file, recorded for today on every save, so past days keep the plan as last saved that day and old state files load unchanged); today reads live. Totals and adherence cover recorded days only, unestimated tasks are counted in a note, and unrecorded days draw no planned outline. `Today` shows a paired bar, `7 days` seven planned-outline/done-fill columns, `30 days` paired ticks, and `All time` totals with the last 30 recorded days.
- Weekly Plan tab: added a Monday-first calendar week view (`Main` / `Plan` / `Stats` / `Settings` navigation, opened with `P` from Main neutral focus) with no schema change. Reads `Task.due` (`YYYY-MM-DD`), excludes archived tasks, keeps done tasks in the displayed week muted and struck while counting them in daily load, surfaces `Overdue` (only when non-empty, default open) and an always-visible `Unscheduled` tray/fold so drag-to-clear stays discoverable. Wide layouts (780 px and wider) use the full content width with seven hairline day columns, 12-block capacity bars against `daily_goal_mins` (blocks hidden when goal is 0, planned total only), and `+ Add` pinned at each column bottom. Narrow layouts (below 780 px, down to 360 px with no horizontal overflow) show a pinned week-nav row, a seven-cell week strip with mini capacity blocks or a dot at goal 0, and stacked day sections without repeated capacity blocks or a full-width today divider. Supports drag-and-drop rescheduling and unscheduling (clearing `reminded_for`, plus `remind_mins` and `snoozed_until` when unscheduling, and dismissing active reminder banners), inline token-parsed task entry with rapid entry on `Enter`/`Add`, timer-active locking matching Main (composer stays enabled), keyboard shortcuts and 2 px `accent` focus rings, and Task details returning to Plan when opened from Plan.
- Title strip and Focus entry: kept the four-tab strip (`Main`, `Plan`, `Stats`, `Settings`) with the 600 px one-row threshold, a 2 px `accent` underline on the active tab, and the `Focus today` collision guard. Moved Focus view entry out of the strip to a 44 px `Focus view` text button at the right of the Main console context-line header (Main cycle right after `Secondary`, omitted from Plan cycle while `F` remains); closing Focus view returns to Main focusing `Focus view` even when entered from Plan. Focus view itself stays strip-free.
- Weekly plan import/export: added `weekly-plan` JSON transfer (`version: 1`, `ammolite-plan-YYYY-MM-DD.json`) in `src/transfer.rs` covering the displayed week (open and done) plus open Overdue while excluding Unscheduled, archived tasks, focus history, and live reminder state. Empty exports are allowed and Markdown export is omitted. Import merges immediately with exact `(title, due, estimate_mins)` deduplication against non-archived tasks and within the file, blocks while a timer is active, refuses exporting over live `state.json`, jumps to the imported week, and reports added/skipped counts beneath the Plan header. Wide layouts place `< Today > | Export Import` right-aligned with a hairline separator; narrow layouts add a dedicated 44 px action row with `Week + overdue`.
- Timer designs: added four selectable Main console timer faces (`Segmented ring` default, `Hairline arc`, `Linear scale`, `Editorial rule`) persisted as `Settings.timer_design` with serde default `segmented`. All four share palette tokens, phase colors (`rest` on break), and the exact `diameter` slot height with countdown draining and Flowtime 60-minute cap / 25-minute cue. Added a `Timer design` picker in Settings Appearance with static `76 × 52` px previews (`dial::preview_face`, Pomodoro `17:32` remaining), `Role::RadioButton` semantics, and wrapping `Left`/`Up`/`Right`/`Down`/`Enter`/`Space` keyboard controls. Focus view and mini mode are unchanged.

## 0.6.0 (2026-12-26)

- In-app automatic updates on Linux and Windows: with `Check for updates automatically` on in Settings > System, Ammolite checks GitHub about a second after launch, downloads a newer release to the app data directory, and verifies its SHA-256 checksum from the release's `SHA256SUMS` asset before staging it. Settings shows the current version, the toggle, `Check now`, and one status line; when a verified update is ready, a banner in Main, Task details, Stats, and Settings offers `Restart now` and `Later`. `Restart now` installs and relaunches, normal quit and tray `Quit Ammolite` install without relaunching, and Focus view and mini mode never show the banner. Downloads follow at most five HTTPS GitHub redirects and are capped at 100 MB. Releases now publish `SHA256SUMS` alongside the binaries, and the updater has no macOS support. Binaries remain unsigned and read-only install locations cannot be replaced.
- Focus view auto-hide and resizable mini mode: Focus controls and the exit target fade out after 3 seconds without pointer or keyboard activity and return on any movement, click, scroll, key press, or hover; `Esc` exits Focus from any state. Mini mode can be resized from edges and corners down to 260 x 180 with a clock scaled from 30 to 96 px, remembers its size for the run, and restores the previous main window size and maximized state on exit.
- Stats Instrument Ledger redesign: Stats adds a 48-tick `Focus mix` ring with a fixed-order legend and a 48-tick allocation that gives every positive mode at least one tick; `Session lengths` replaces the `Last 7 days` bar row with per-mode span rows, median marks, and a shared duration axis; and `Weekday rhythm` shows all-history Monday-first focus totals with active-day counts. `Daily goal` becomes a 12-cell graduated scale, and `Highlights` gains a comparison lead and a 2 x 2 hairline metric grid that falls back to full-width rows at narrow widths. Existing ranges, keys, persistence, and reduced-motion behavior are unchanged.
- The Stats view keeps the same range tabs, 560 px column, warm paper tokens, hairlines, mono numeric readouts, and hover/AccessKit labels; the new charts add no Tab stops, and `Reduced` motion renders their final state immediately.

## 0.5.0 (2026-12-22)

- Focus view is now time-only: the top strip, state line, task title, task picker, footer, and shortcut hint are gone, leaving a centered clock with Start/Pause/Resume, Stop/Skip break, an optional Take a break row for Flowtime, transient banners, and a hidden-until-hover-or-focus exit target in the top-right corner. Opening Focus idle with no valid selection selects the first open task; with no open task, Start stays disabled with the Main tooltip. Dragging empty background moves the window, while dragging on controls does not.
- Mini mode is now time-only too: header, state line, task title, and text exit button are gone, leaving a centered clock and the same controls in a fixed 340 x 220 window, with the same hidden exit target, keyboard cycle, and drag behavior.
- Windows installer: added the GPL-3.0 license page, a components page with a default-on optional desktop shortcut, a running-app Retry/Cancel guard before install and uninstall, and the app's warm-paper palette with header and Welcome/Finish bitmaps. Uninstall still keeps `%APPDATA%\ammolite`.

## 0.4.1 (2026-12-22)

- Enlarged the app icon artwork to fill 90% of its canvas instead of 73%, so the icon on the window, tray, Start menu shortcut, and installer matches the visual footprint of other apps.
- Windows releases now include `Ammolite-Setup-<version>.exe`, a per-user NSIS installer that installs under `%LOCALAPPDATA%\Programs\Ammolite` and adds a Start menu shortcut with the Ammolite icon. The portable `ammolite-windows-x86_64.exe` stays available. The installer is not code-signed.

## 0.4.0 (2026-12-21)

- System tray: a tray icon with state-aware labels and enabled states: `Show Ammolite` / `Hide Ammolite`, `Start` / `Pause` / `Resume` / `Start break`, `Stop` / `Skip break`, `Take a break` (only while a Flowtime break is due), `Mini mode` / `Exit mini mode`, and `Quit Ammolite`. Active titles read `{clock} · {phase}` (with ` · Paused` or `Break due`), idle Pomodoro breaks show `Break ready`, and the Linux AppIndicator label or Windows/macOS tooltip follows the snapshot; left-clicking the tray icon toggles the window on Windows and macOS. Closing the window hides it to the tray while the timer and reminders keep running when the tray is available; a second launch raises the existing window instead of opening a duplicate. `Close to tray` and `Launch at login` live in Settings > System, with Linux `.desktop`, Windows `HKCU Run`, and macOS LaunchAgent entries.
- Mini mode: `M` from neutral Main focus or the tray's `Mini mode` item opens a 340 x 220, non-resizable, always-on-top mini player with a state line, clock, truncated task title, `Start` / `Pause` / `Resume` and `Stop` / `Skip break`, and `Exit mini`. Dragging the header moves the window; `M` or `Esc` restores the previous view, focus, window size, and maximized state. Inside mini, `Tab`/`Shift+Tab` and `Left`/`Right` cycle controls, `Enter`/`Space` activates, `S` stops or skips the break, and `B` takes a Flowtime break when due.
- Configurable Pomodoro: Settings > Pomodoro edits work length (5 to 120
  minutes in 5-minute steps), short break (1 to 60 minutes), long break (5 to
  120 minutes in 5-minute steps), and cycle length (1 to 8 sessions), plus
  `Auto-start breaks` (on by default) and `Auto-start focus` (off by default).
  Idle breaks can be started or skipped without a bound task.
- Task details: notes up to 2000 characters and a checklist of up to 20 items
  (120 characters each), opened with `N` or the row details glyph. Open rows
  show muted `notes` and `checklist done/total` indicators; editing is locked
  while the timer runs. Long checklist items wrap in rows that grow to fit
  while keeping the first line aligned with the checkbox and `Remove`.
- Focus view composition: the clock, state line, controls, idle task picker
  and footer center vertically when the body fits the viewport with room on
  both sides, and top-anchor with a trailing scroll gap on short windows.
- Timer clock: all three clocks (Main dial, Focus view, mini mode) now use Spline Sans Mono Medium on uniform digit cells with a narrower 0.62-cell colon, replacing Sora SemiBold. The dial clock centers on its ink and rises 10 px only when a state line sits below it, so the number sits dead center inside the ring when no line is shown. Sora and its license file were removed.
- Focus clock sizing: the Focus clock scales with the column width from 112 px at the default width up to 184 px on wide windows, capped at 28% of the view viewport height, then shrinks to fit narrow columns with a 36 px minimum. This keeps it one dominant focal point without filling the page.
- Task search toggle: clicking the `Tasks` header search glyph again closes search and clears the query (labelled `Close search` while open), in addition to `Esc`.
- Reminder `Snooze 10m`: reminder banners gain a snooze action that hides the
  banner and fires the same reminder again after ten minutes (persisted in
  state), while Dismiss still clears it until the next due date.
- Stats expansion: a new `30 days` range joins the Stats track (`Today`, `7 days`, `30 days`, `All time`), plus a `Highlights` block comparing the range with the previous equal-length period and showing best day, daily average, current/longest streak, and completed pomodoros, and a `Top tasks` block ranking up to five tasks in range with thin proportional bars.
- Motion polish: a shared `Tween` helper drives Stats entry growth for 7-day bars, tower stacks, and heatmap fills, fades range-dependent Stats sections and morphs Top tasks bars on range changes, and dial tick glide now eases in and out; `Reduced` stays instant.
- Main tab and field cleanup: the top strip gains `Main` before `Stats`
  (and in the Main Tab cycle), returning to the timer from Stats, Focus,
  Settings, or Task details while clearing view-local state. Task details
  moves the notes character counter onto the Notes heading row, uses a 5-row
  15 px notes field, and aligns a 44 px checklist add field with the 44 px
  `Add` button; inline task and Focus log editors use the same centered text.
- App icon from the supplied artwork on the window, tray, and Windows
  installer.

## 0.3.0 (2026-12-20)

- Scheduled tasks: inline `due`, `repeat`, and `remind` tokens plus a muted
  schedule line on open rows with due coloring, recurring completion that
  advances the same task, and reminder banners fired once per due date.
- Task search and archive: `/` filters open, done, and archived rows with an
  empty-state marker; done rows archive into an `Archived (n)` fold (restore,
  delete, and shared undo), and old done tasks auto-archive after 30 days.
- Idle pause in Settings, Alerts (on by default): pauses a running focus
  timer after 5 minutes without input, excludes idle time, and shows a
  dismissible banner plus optional notification.
- Stats Focus log corrections: edit a recorded session's duration inline or
  delete it, with totals and task counters adjusted and 10-second undo.
- Daily goal polish: Settings adds a stepper, common presets (`Off`, `1h`,
  `2h`, `4h`, `6h`, `8h`), and today's total; Stats shows a goal block with
  percentage, moss reached state, remaining or over time, and fuller screen
  reader text; the top strip duration turns moss at the target.
- The shared diagonal hatch now appears as the title-strip brand mark and on
  ledger and Stats empty-state notes, alongside Stats `Older focus` and the
  Done/Archived fold swatches.
- `Ctrl+Z` works on Linux/X11 when winit reports Command and Ctrl together.
- Editing or undoing sessions from an earlier repeat occurrence no longer
  changes the current occurrence's task time or pomodoros, and exhausted
  session ids recover or reject the file instead of hanging startup.

## 0.2.0 (2026-12-19)

- Export and import in Settings, Data: a single JSON file with tasks,
  sessions, day totals, and settings. Import validates the file, keeps a
  timestamped backup of the current data first, and resets the timer.
- Task time estimates with inline tokens: `t90m`, `t2h`, `t1.5h`,
  `t1h30m`. Rows show `est 1h 30m`, or logged against estimate.
- The timer ring gained a scale: five-minute chunks with elapsed labels
  and boundary dots, a head dot on the leading edge, an inner seconds
  arc, and a done/next-boundary line. Flowtime shows only its break cue;
  Countdown drains with minutes-left labels.
- Phase-end alerts: a synthesized chime and a desktop notification when
  work finishes, a break ends, or a countdown reaches zero. Sound and
  notifications can be turned off in Settings, Alerts.
- Optional daily focus goal in Settings, Goal, shown in the top strip
  and as a progress bar in Stats.
- Undo task deletion within ten seconds (banner button or Ctrl+Z), and
  reorder open tasks with Alt+Up / Alt+Down.
- Estimate accuracy in Stats: logged against estimated for done tasks,
  with a median ratio and the furthest-off tasks listed.
- Manual session logging: press `L` on a task and type `25m`, `1h30m`,
  `1.5h`, or plain minutes.
- Focus outline rings around buttons and controls are gone; keyboard
  order and reveal-on-focus scrolling stay.

## 0.1.0 (2026-12-19)

- First public release: tasks with tags, Pomodoro / Flowtime / Countdown
  modes, the 60-block ring dial, Stats with towers, heatmap, and tag
  totals, 124 built-in themes, and local JSON storage.
