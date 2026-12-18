# Ammolite

A quiet, tactile desktop focus timer and task ledger. Built with Rust and egui/eframe as one borderless native window, with local JSON persistence, light and dark themes, and a small in-window Settings view.

![Ammolite in light theme with tasks and the composer](docs/screenshots/02-tasks-light.png)

## What it does

- Task composer and ledger: the composer sits at the top of the ledger with a plus mark, a text field, and an inline `Add` button that enables when text exists. `Enter` and `Add` share the same path: trim, ignore blanks, cap at 120 characters, clear, and keep focus in the field. Tasks can be selected, edited inline, completed, folded under `Done (n)`, and deleted. New tasks appear first.
- Focus console with three modes:
  - Pomodoro: 25 minute work sessions, 5 minute breaks, and a 15 minute long break after every 4 completed work sessions. Breaks start automatically.
  - Flowtime: counts up; after 25 minutes a moss "Break is due" line and a "Take a break" action appear. Taking a break logs the session and starts a 5 minute break.
  - Countdown: 5 to 180 minutes in 5 minute steps, adjustable while idle.
- Active timers collapse the mode switcher: while the timer is running or paused, the mode track fades and collapses over 180 ms and is removed from pointer, Tab, and AccessKit navigation. The current mode stays visible in the context line (`Pomodoro · Focus`). Stopping expands it again.
- Settings view: a `Settings` button in the title strip replaces the main content while the title strip and banners stay visible. It has three sections:
  - Appearance: Light or Dark, applied immediately and saved.
  - Motion: Full or Reduced. Reduced makes every transition instant, including built-in egui animations.
  - Data: shows the save folder and a `Copy path` button that copies the folder and shows `Copied` for about 1.5 seconds.
  - `Back`, `Esc`, and the focus ring cycle (`Back`, Theme, Motion, `Copy path`) keep the view keyboard operable. The timer keeps running and saving while Settings is open.
- Borderless window chrome: the app uses a custom title strip instead of OS decorations. The strip is 88 px tall below 600 px window width (wordmark and window buttons on row 1, `Focus today` and `Settings` on row 2) and 44 px tall at 600 px and wider. Dragging anywhere on the strip outside the buttons moves the window; double-clicking toggles maximize and restore. Minimize, Maximize/Restore, and Close are 44 x 44 painted buttons (pointer and AccessKit, outside the Tab ring), and invisible 5 px edge and 10 px corner zones resize the window with matching cursors.
- Focus time is credited to the selected task and to today's total. A running timer keeps counting from its real start time if the app is closed and reopened; completion that happened while closed is caught up on the next launch. While a timer is active the window title shows the remaining or elapsed time.
- Active timers lock task changes (rows, checkboxes, and delete controls are disabled; adding tasks still works). The bound task stays visible while other tasks are locked with the tooltip `Stop the timer to change tasks`.
- Local persistence: `state.json` is written atomically through `state.json.tmp` and rename. If the file is unreadable or has an unsupported version, it is moved to `state.json.bak`, the app starts fresh, and shows a dismissible recovery banner. A failed save keeps the app usable, shows the OS error in a dismissible banner, and retries on the next change. Older core state files load without recovery; `reduced_motion` defaults to `false`.
- Keyboard and mouse operation, 44 px targets (including row delete, composer plus/Add, window buttons, and Settings controls), visible 2 px accent focus rings, light and dark themes, narrow layout below 780 px and two-column layout at or above 780 px. Default window is 430 x 760; minimum is 360 x 520.

## Typography and motion

- **Instrument Sans** (Regular, Medium, SemiBold, Bold) carries the UI: wordmark, task titles, labels, buttons, prose, and hints.
- **Spline Sans Mono** (Medium, SemiBold, Bold) is reserved for standalone numeric readouts: the dial clock, task logged times, the `Focus today` duration, the countdown value, and the save path. Prose lines that contain numbers stay in Instrument Sans.
- Motion uses five fixed durations in `src/motion.rs`: hover 120 ms, press 80 ms, standard transitions 180 ms, done-row fade 160 ms, and slow 220 ms. Motion explains state changes only (collapsing the mode track, dial fill and phase changes, hover and press colors, Settings entry, done rows) and never loops. Theme changes stay instant so colors never pass through low-contrast midpoints.

## Run

Requires a Rust toolchain (tested with rustc and cargo 1.100.1) and the usual eframe/glow desktop libraries for your OS.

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

## Data location

Ammolite stores everything in one local JSON file and never uses the network. The Settings view shows the active folder and can copy it to the clipboard.

- Linux: `$XDG_DATA_HOME/ammolite/state.json`, defaulting to `~/.local/share/ammolite/state.json`
- Windows: `%APPDATA%\ammolite\data\state.json`
- Override: set `AMMOLITE_DATA_DIR` to a directory, and Ammolite reads and writes `state.json` there.

Backups from recovery are written next to it as `state.json.bak`.

## Shortcuts

Global shortcuts work from neutral focus on the main view only and require no modifiers. Press `Esc` on any focused control to return to neutral focus. While Settings is open, the timer and task global shortcuts are inactive.

### Main view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any control | `Tab` / `Shift+Tab` | Move focus through the visible controls: composer, open rows, done fold, done rows, mode track (idle), countdown stepper (idle Countdown), primary button, secondary button (active), `Settings` |
| Neutral | `A` | Focus the task composer |
| Neutral | `Up` / `Down` | Select previous or next open task |
| Neutral | `Enter` / `Space` | Start, pause, or resume the selected task |
| Neutral | `E` | Edit the selected task title |
| Neutral | `D` | Toggle done for the selected task (idle only) |
| Neutral | `Delete` | Delete the selected task (deleting the bound task while active stops the timer without logging) |
| Neutral | `S` | Stop the timer, or skip a break |
| Neutral | `B` | Take a break when a Flowtime break is due |
| Neutral | `1` / `2` / `3` | Switch to Pomodoro / Flowtime / Countdown (idle only) |
| Neutral | `T` | Toggle light and dark theme on the main view |
| Composer | `Enter` | Add the typed task, clear the field, keep focus for the next entry |
| Composer | `Esc` | Clear the field and leave focus |
| Composer | Click `+` | Focus the field |
| Composer | Click `Add` | Add the typed task when the field is not blank (disabled otherwise) |
| Inline edit | `Enter` | Commit the edit |
| Inline edit | `Esc` | Cancel the edit |
| Inline edit | `Tab` / `Shift+Tab` | Commit the edit and move focus |
| Inline edit | Click elsewhere or click the primary Start button | Commit the edit; Start then begins the timer on the renamed task in both layouts |
| Focused control | `Enter` / `Space` | Activate the control |
| Focused mode track | `Left` / `Right` | Previous or next mode (wraps, idle only) |
| Focused countdown stepper | `Left` / `Right` | Decrease or increase by 5 minutes (idle only) |
| Focused task row | `Enter` / `Space` | Toggle done |
| Focused task row | `Up` / `Down` | Select previous or next open task |
| Focused task row | `E` / `D` / `Delete` | Edit, toggle done, or delete the selected task |
| Focused done fold | `Enter` / `Space` | Expand or collapse the done list |
| Focused done row | `Up` / `Down` | Select previous or next done task (fold open, idle only) |
| Focused done row | `Enter` / `Space` | Restore the done task to the open list and focus its row |
| Focused done row | `Delete` | Delete the done task and its logged time |

### Settings view

| Context | Key | Action |
| :--- | :--- | :--- |
| Any Settings control | `Tab` / `Shift+Tab` | Cycle focus through `Back`, Theme, Motion, `Copy path` (wraps) |
| Focused control | `Enter` / `Space` | Activate `Back` or `Copy path`; toggle Theme or Motion |
| Focused Theme track | `Left` / `Right` | Select Light or Dark |
| Focused Motion track | `Left` / `Right` | Select Full or Reduced |
| Settings view | `Esc` | Close Settings and return focus to the `Settings` button in the title strip |

The window buttons are outside the app Tab ring; use the operating system's window shortcuts for keyboard minimize, maximize, and close. The ledger legend shows four common main-view shortcuts: `A add · Enter start · E edit · Del delete`.

## Fonts and credits

Both font families are embedded in the binary under the SIL Open Font License 1.1:

- Instrument Sans: UI family, static instances Regular, Medium, SemiBold and Bold. License: `assets/fonts/OFL-InstrumentSans.txt`.
- Spline Sans Mono: numeric readout family, static instances Medium, SemiBold and Bold. License: `assets/fonts/OFL-SplineSansMono.txt`.

The earlier Archivo fonts and license were removed with this refresh.

## Known limits and skipped scope

- Single instance only: two Ammolite processes sharing the same data directory are last-writer-wins. There is no single-instance lock (recorded as a `shortcut:` comment in `src/model.rs`).
- English-only interface. RTL layout is not implemented.
- A session is credited wholly to the local day in which it ends, including sessions that cross midnight.
- Settings covers only Appearance, Motion, and the save location readout. Timer lengths, sounds, tray, idle detection, accounts, and sync remain out of scope.
- Borderless window behavior depends on the window manager. Linux verification ran under Xvfb, which has no window manager, so drag, double-click maximize, minimize, maximize and restore visuals, and real edge resize still need a desktop check. Under Xvfb the window buttons were exercised for hover, pressed, and Close; `Minimize` and `Maximize` sent their viewport commands without crashing the process, and `Close` exited it.
- Clock jumps that would replay more than 64 timer transitions are clamped back to idle and focus instead of catching up indefinitely.
- The Windows atomic replace path uses `MoveFileExW`. It passes `cargo check --target x86_64-pc-windows-gnu` on this host, but runtime verification was done on Linux only.
- Custom-painted controls expose AccessKit roles, labels, and selected/disabled states, but a full screen-reader test pass is out of scope.
- Hairline borders (approximately 1.3:1 to 1.4:1 against the background by design) carry the quiet paper look; text, focus rings, and non-text indicators meet the contrast targets documented in `docs/verification.md`.

## More

- `DESIGN.md`: design direction, palette, typography, motion constants, chrome, Settings, and component rules.
- `docs/verification.md`: click-through results, screenshots, contrast audit, and the antislop Delivery Gate report.
- `docs/superpowers/specs/2026-12-18-ammolite-ui-refresh-design.md` and `docs/superpowers/plans/2026-12-18-ammolite-ui-refresh.md`: approved refresh design and implementation plan.
- `docs/superpowers/specs/2026-12-18-ammolite-core-design.md` and `docs/superpowers/plans/2026-12-18-ammolite-core.md`: original core design and plan.

## Screenshots

| File | Scenario |
| :--- | :--- |
| `01-empty-light.png` | Empty state, 430 x 760 light |
| `02-tasks-light.png` | Tasks with composer, 430 x 760 light |
| `03-pomodoro-running-light.png` | Pomodoro running with mode track collapsed |
| `04-break-auto-light.png` | Break auto-started with notice |
| `05-flowtime-due-light.png` | Flowtime with break due action |
| `06-countdown-finished-light.png` | Countdown finished and logged |
| `07-dark-running.png` | Dark theme while running |
| `08-wide-light.png` | Wide two-column layout, 1000 x 720 |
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
