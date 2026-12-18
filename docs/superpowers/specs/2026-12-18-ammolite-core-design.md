# Ammolite core — design

Date: 2026-12-18
Status: awaiting approval
Name: Ammolite (chosen by the owner).

## Intent and why

Ammolite is a light desktop app for doing focused work on tasks, close in spirit to Super Productivity's core: keep a list of tasks, pick one, run a focus timer against it, and see the time land on the task. It is for people who want a fast, always-open desk timer and task ledger without a dashboard or an account. Success: open the app, type a task, press Start within a few seconds; the timer is the most visible thing on screen; time survives restarts; the app is tiny.

## Goals (core)

1. Tasks: add, edit title, toggle done, delete, select active task; per-task logged focus time.
2. Focus timer with three modes and a clear state machine:
   - Pomodoro (25 work / 5 short break / 15 long break after every 4th work)
   - Flowtime (counts up, suggests a break at 25 min, 60-minute ring)
   - Countdown (chosen duration 5-180 min in 5-min steps)
3. Every focus session binds to the active task and logs elapsed time to it (full or partial).
4. Local persistence (JSON), including a running timer surviving app restart; corrupt-file recovery.
5. Good UI/UX: the direction in `DESIGN.md` (warm paper, Braun segmented dial, Swiss ledger, light/dark, single focal point), fully keyboard-operable actions, phone-like portrait default window that resizes into the desktop two-column layout at 780 px inner width.

## Non-goals (explicitly not in the core)

Projects, tags, priorities, notes/subtasks, time estimates, schedule/today plan, recurring tasks, idle detection, tray icon, sound/notifications, global hotkeys, accounts/sync, import/export, multiple windows, settings page, logo/icon asset, Persian/RTL UI (English UI only; egui has no Arabic-script shaping or bidi). Theme toggle and countdown length live in the main screen.

## Anti-goals

- A dashboard with stats, charts, cards, or fake "productivity" numbers.
- A visual clone of Super Productivity's Material look, or of TIDE/Notion/Linear; see `DESIGN.md` anchors.
- Auto-starting timers on app launch, or hidden time logging without explicit user action.
- Losing data: every mutation is saved atomically; a partial or corrupt file never crashes the app.

## Constraints

- Rust 1.100, `egui`/`eframe` 0.37 (same stack as the workspace's `cerium`), single binary, Linux primary (must compile on Linux; avoid OS-specific code where cheap).
- Global `antislop` DURING mode and `DESIGN.md` apply to every UI change. `antislop` Delivery Gate report is required at delivery.
- Dependencies kept small: `eframe`, `egui`, `serde`, `serde_json`, `directories`, `chrono`. Dev-deps: none.
- Fonts: Archivo static TTFs (Regular, Medium, SemiBold, Bold) from Omnibus-Type/Archivo (OFL), embedded via `include_bytes!`; keep the `OFL.txt` license file next to them.
- UI copy is English. No em dashes in UI copy or docs (R-02).

## Approaches considered

1. **egui + custom-painted dial, single window** (chosen). One pure-Rust binary, fastest path to a distinctive instrument look; the dial is painted with `egui::Painter` so the Braun-style segmented ring is not constrained by stock widgets. Cost: custom drawing and keyboard handling are ours to write.
2. **egui with only stock widgets.** Less code, but a ring/progress bar made of stock widgets would look like every other egui app; rejects the design direction.
3. **Tauri (Rust + web UI).** Best styling freedom but two toolchains, heavier build, WebKitGTK dependency, and overkill for a core this small.
4. **iced.** Pure Rust and retained, cleaner stock styling, but slower to iterate on a custom-drawn dial and more code for the same core.

## Visual direction

See `DESIGN.md` for the full direction, reference translation table, tokens, typography, composition sketch, and motion rules. Summary: Archivo type, warm paper `#F2EDE4` light / dim room `#171512` dark, ink text, one signal orange `#C94518` / `#E26A36` accent, moss for rest, hairlines instead of shadows, 60-block dial as the single focal point. Dials `ENERGY 2 / RHYTHM 2 / MOTION 1`.

## Screen behavior

Window: **default 430×760** (phone-like portrait), minimum 360×520, freely resizable. Inner width below 780 px renders the single column (console above ledger, as in the default window); 780 px and wider renders the desktop two-column layout (ledger left ~42%, console right ~58%). The top strip stays one row in both layouts (wordmark, `Focus today`, theme toggle; if the strip is too narrow the `Focus today` text drops below the wordmark rather than clipping). Native title bar. While running or paused the window title is `<time> · Ammolite`; idle is `Ammolite`.

### Top strip

Wordmark `Ammolite` (left), `Focus today 1h 25m` from real day log (middle, muted), theme toggle (right, sun/moon drawn as a small geometric toggle, labeled `Dark`/`Light` for what pressing it switches to). 1px bottom hairline.

### Left column: task ledger (about 42% wide)

- Heading `Tasks` + count `3 open`.
- Quick-add `TextEdit` (`Add a task…`) always visible above the list. Enter adds the trimmed title (ignored if blank, max 120 chars), keeps focus and clears text. Escape clears and unfocuses. Adding is allowed in every timer state.
- Rows, separated by 1px hairlines, no cards:
  - checkbox (done toggle, drawn as a small square/circle geometric mark; visible focus state)
  - title (double-click or `E` on selected row to edit inline; Enter commits, Escape cancels; empty edit reverts)
  - logged time, right-aligned, tabular numerals, muted (`18m`, `1h 05m`), hidden when zero
  - `×` delete affordance at row end (visible on hover or selected row; `danger` color on hover)
  - a 4×4 px accent square marker before the title of the task the timer is bound to
  - the selected row has `surface` fill and a 1px `line` border
- Selection: click a row (or Up/Down). While a timer is Running or Paused, selection changes and done/edit/delete are disabled with tooltip `Stop the timer to change tasks`; add stays enabled. Active row keeps its marker and a muted note replaces its row actions.
- While Idle, a small `▶`/`Start` text-button may appear at the row end of the selected row to start on that task (optional if keyboard/console already cover it; the console Start is the primary control).
- `Done (n)` fold at the bottom (collapsed by default), completed rows muted with strikethrough; checkbox un-completes; delete works.
- Empty state: "No tasks yet." + "Write down the first thing you want to finish." with a quiet underline input hint. No illustration.

### Right column: focus console (about 58% wide)

- Task context line: active task title (20px SemiBold) or `No task selected` (muted). Below while timer is bound: mode/phase line.
- Dial: a ring of 60 rounded-none blocks around the clock digits. Filled blocks = elapsed fraction of the phase target (countdown/Pomodoro), or elapsed minutes capped at 60 for Flowtime (each block = 1 minute). Focus = `accent`, break = `rest`; unfilled = 1px `line` outline blocks on transparent. A 1.5–2° gap between blocks, no rounded corners. Ring outer diameter is computed from available column width: `clamp(avail_width - 128, 200, 280)` (about 240 px in the default 430 px window, 280 px on desktop, 200 px at minimum width). All buttons, mode segments, and task rows are at least 44 px tall.
  - Center digits: 72px Archivo Bold tabular; format `mm:ss` under one hour, `h:mm:ss` over. Pomodoro and Countdown digits count **down** (remaining time); Flowtime digits count **up** (elapsed). While idle shows the ready duration (`25:00`, countdown target, or `00:00` for Flowtime). The font size auto-fits the ring's inner diameter (start at 72px, shrink until the formatted string fits; the ring size does not grow). Ring fill is always elapsed fraction.
  - State line under digits: `Focus`, `Paused`, `Break`, `Break is due`, `Countdown finished`, or a quiet hint when idle (`Select a task to begin` if none).
- Mode selector: recessed segmented track with three segments `Pomodoro`, `Flowtime`, `Countdown`; active segment inverts to `ink` with `bg` text. Disabled unless Idle. Switching logs nothing because it only happens when Idle.
- Mode-specific row:
  - Pomodoro: cycle progress, e.g. `2 of 4 work sessions · next long break 15m` shown as four small 8px squares (filled = completed, ink; current = accent outline) plus short text.
  - Countdown (Idle only): stepper `− 25 min +`, 5-minute steps, range 5–180. Disabled while not Idle.
  - Flowtime: `25-minute mark suggests a break` hint when Idle; while Running past 25 min, a moss line `You have been at it 25m.` plus a secondary text button `Take a break`.
- Controls row: primary button (filled accent, `on_accent` text, 6px radius, 44px tall, min 120px wide): `Start` (Idle) / `Pause` (Running) / `Resume` (Paused); disabled (muted, no accent) when Idle with no task selected, tooltip `Select a task first`. Secondary button (hairline border, transparent): `Stop` while Running/Paused in Focus or Flowtime (logs elapsed, returns Idle), `Skip break` during a break. `Stop` on a break acts as skip (no logging).
- Break behavior: Pomodoro work completion auto-starts the break (short or long per cycle); break completion returns to Idle Focus at the full work duration. Flowtime `Take a break` logs the flow session and starts a 5-minute break; break completion returns Idle Focus.
- Window title mirrors the running/paused time (see above).

### Keyboard model and focus

Edition: two layers, standard focus + shortcuts.

- **Focus order (Tab / Shift+Tab, wrapping):** quick-add field → active task row → mode switch → countdown stepper (when visible) → primary button → secondary button (when visible) → theme toggle. The done fold and the delete control are reached from a focused task row (`Enter` toggles completion on the row's checkbox; `Delete` deletes it). A focused control gets a 2px `accent` focus ring; the task row shows a `line` border plus the ring.
- **Keys on a focused control:** `Enter` or `Space` activates that control (button press, mode segment, checkbox, theme toggle). On the mode switch, `Left`/`Right` move between segments; on the stepper, `Left`/`Right` step by 5 min; on the task row, `Up`/`Down` change the selected task and `E` edits the title inline, `D` toggles done. In the quick-add field, `Enter` adds and keeps focus; `Esc` leaves the field.
- **Global shortcuts (only when focus is on no control, i.e. the neutral state; `Esc` from any control returns to neutral):** `A` focus quick-add · `Up`/`Down` select task · `Enter` or `Space` start/pause on the selected task · `E` edit selected title · `D` toggle done (Idle only) · `S` stop (or skip break) · `B` take a break when flowtime break is due · `1`/`2`/`3` mode · `T` theme · `Delete` delete selected task.
- While editing a title or typing in any text field, only the text field handles keys (`Enter` commits, `Esc` cancels/leaves).
- A muted one-line legend at the bottom of the ledger shows the main shortcuts (`A add · Enter start · E edit · Del delete`).

Deleting a task with `Delete`: if it is the active task and the timer is active, stop the timer (no log, task is gone), clear selection. Screen-reader semantics: standard egui widgets get AccessKit names/roles automatically; custom-painted controls call `Response::widget_info` with a label and role so AccessKit exposes them, but a full screen-reader test pass is not part of the core (keyboard, focus, and contrast are).

## Timer state machine

Pure logic in `src/timer.rs`, independent of egui, unit-tested.

```
Mode   = Pomodoro | Flowtime | Countdown
Phase  = Focus | Break
Status = Idle | Running | Paused

Timer {
  mode: Mode,
  phase: Phase,
  status: Status,
  task_id: Option<u64>,          // bound from selected task on Start
  target_secs: u64,              // Pomodoro work=1500, short=300, long=900; Countdown=chosen; Flowtime focus ignores target
  elapsed_secs: u64,             // accrued before the current running segment
  run_started_at: Option<i64>,   // unix seconds when the current running segment began
  cycle_done: u32,               // completed work sessions in current Pomodoro cycle (0..=4)
}
```

Constants: pomodoro work 1500s, short break 300s, long break 900s, cycle length 4; flowtime break cue 1500s, flow break 300s, flow ring 3600s; countdown default 1500s, step 300s, min 300s, max 10800s.

Rules:
- `Start` requires a selected task and `Idle`/`Paused`; binds `task_id`; sets `run_started_at = now`, `Running`. For Flowtime focus, `target_secs = 0` (not used).
- `Pause` folds current elapsed into `elapsed_secs`, clears `run_started_at`. `Resume` sets it again.
- `Stop` (Focus/Flowtime or break): finalize elapsed; if phase is Focus and elapsed ≥ 1s, log `floor(elapsed)` seconds to the bound task and to `day_log[today]`; return to `Idle | Focus` with full ready duration for the mode (Pomodoro 1500, Countdown keeps chosen target). Break: `Skip break`, no logging, `Idle | Focus`.
- Natural completion is evaluated by a pure `advance(state, now, tasks, day_log, today) -> events` called every frame and on load (catch-up when the app was closed):
  - Countdown focus reaches target: log target (or computed elapsed) to task and day log; return `Idle | Focus` at same target; event `CountdownFinished`.
  - Pomodoro focus reaches 1500: log 1500 (actual elapsed floor, at least 1500), increment cycle_done (max 4); choose break target = 900 if cycle_done == 4 else 300; on break completion reset cycle_done to 0 when the long break ends (or when next work starts? Rule: after long break completes, cycle_done = 0; the 4th increment is kept during the long break for display "4 of 4"); enter `Break` with that target and immediately `Running` with `run_started_at` = the exact completion timestamp (so catch-up handles a break that also elapsed); event `WorkComplete`.
  - Pomodoro/Flow break reaches target: return `Idle | Focus` target 1500; event `BreakComplete`. For Pomodoro if it was a long break (cycle 4), reset cycle_done to 0.
  - Flowtime focus never completes naturally; elapsed grows. `elapsed >= 1500` exposes `break_due = true`. `Take a break`: logs elapsed to task/day log; enters `Break` target 300 and `Running` at now; event `FlowBreakStarted`.
  - Catch-up loop advances using exact completion timestamps so multiple phases elapsed while closed resolve correctly; loop capped (64 iterations) and absurd jumps (e.g. clock moved years) clamp by resetting to `Idle | Focus` after cap.
- Mode switch: only allowed when `Idle`; changing mode resets phase to `Focus`, elapsed 0, keeps `cycle_done` for Pomodoro (not for others; cycle_done only meaningful in Pomodoro). Countdown target retained in settings.
- Timer continues while idle in app but not while closed as Paused. Running persists `run_started_at`; on load, `advance` runs with current time.
- No task, no start.

Day log: `BTreeMap<String, u64>` keyed by local date `YYYY-MM-DD` (chrono), value focus seconds logged that day. Header sums today's entry (0 if absent). Tasks store `logged_secs: u64` and `pomodoros: u32` (incremented on each completed Pomodoro work session). A session's seconds are credited to the local date of the moment that completes it: `now` for Stop or Flowtime break, and the exact completion timestamp for natural completion (including catch-up after the app was closed). A session that crosses midnight counts wholly toward the day it ends; this rule is documented in code and tested.

Known limit (recorded as a `shortcut:` comment in code): two Ammolite processes sharing the same data directory are last-writer-wins; single-instance locking is out of scope for the core.

## Data model and persistence

```
StateFile {
  version: 1,
  next_id: u64,
  tasks: Vec<Task>,           // newest first? prepend new tasks (top of list)
  timer: Timer,
  settings: { theme: "light"|"dark", mode: Mode, countdown_secs: u64 },
  day_log: BTreeMap<String, u64>,
}
Task { id, title, done, created_at, logged_secs, pomodoros }
```

- Path: `directories::ProjectDirs::from("", "", "ammolite")` data dir + `state.json`; override with `AMMOLITE_DATA_DIR` env var (used by tests/dev).
- Load: missing file → default fresh state. Unreadable/invalid/wrong version → rename to `state.json.bak` (replacing existing), start fresh, set banner `data_recovered` shown once with dismiss button. Any running-state catch-up events apply after load.
- Save: triggered on every state mutation and after completion events; serialize pretty JSON; write `state.json.tmp` in same dir, then rename over `state.json`. Save error keeps app running and sets a dismissible error banner with the OS error text; next mutation retries.
- Fresh state: default settings light theme, Pomodoro mode, countdown 1500s; theme persisted. (First launch defaults to light per DESIGN.md; remembers dark once toggled.)

## Architecture

```
ammolite/
  Cargo.toml
  DESIGN.md
  assets/fonts/{Archivo-Regular,Archivo-Medium,Archivo-SemiBold,Archivo-Bold}.ttf, OFL.txt
  src/
    main.rs      eframe entry, window options, fonts, load state, boot App
    model.rs     StateFile/Task/Settings serde, persistence, corrupt recovery, day_log
    timer.rs     Mode/Phase/Status/Timer, transitions + advance(), formatting helpers
    app.rs       App struct, eframe::App::update, keyboard shortcuts, mutation -> save
    theme.rs     palette tokens (light/dark), egui Style/Visuals setup, font install
    ui/
      mod.rs
      top_strip.rs
      ledger.rs   add input, rows, inline edit, done fold, empty state, legend
      console.rs  context line, mode switch, mode row, controls
      dial.rs     Painter-drawn 60-block ring + center readout
      widgets.rs  shared button/segmented/checkbox drawing with focus/hover/disabled states
  tests/ (optional integration for persistence; unit tests live in modules)
```

- Single `App` holds `StateFile`, transient UI state (edit buffer, banner, counts) and `dirty` flag; a small `commit(app, ctx, events)` helper applies mutations and saves.
- `update()`: compute now, run `timer::advance` when needed (running), request repaint every 200 ms while Running, lay out single-column below 780 px and two-column at/above, handle shortcuts, draw banners.
- egui specifics: `eframe::NativeOptions` viewport inner size 430×760, min 360×520, resizable; fonts installed into `FontDefinitions` (`Archivo` family as default proportional, plus a monospace alias also Archivo for numeric stability). Custom widget states use `ui.interact`/`Response` and painter focus rings. Theme switch swaps `Visuals` and `ctx.set_visuals`.

## Verification

- `cargo test` covering timer rules: pause/resume, stop logs partial, pomodoro cycle + long break + auto-start break, skip break, countdown completion/early stop, flowtime break cue + take a break, catch-up across closed phases, clock-jump cap, mode switch constraints, formatting; model: roundtrip, corrupt backup + fresh state, day_log accumulation.
- `cargo build --release` and run the app on the real display; click-through and screenshot: empty state, add/edit/toggle/delete, select + start/pause/resume/stop, all three modes, pomodoro break state, flowtime break-due, countdown finished, light and dark, default 430×760 narrow window, resized wide desktop two-column layout, minimum 360×520, banners (corrupt save file), restart with running timer.
- Contrast check of every text token pair in both themes (≥4.5:1 normal).
- `antislop` Delivery Gate PASS/FAIL report with evidence at delivery.
