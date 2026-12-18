# Ammolite

A quiet, tactile desktop focus timer and task ledger. Built with Rust and egui/eframe as a single native window, with local JSON persistence and light and dark themes.

![Ammolite in light theme with a Pomodoro session running](docs/screenshots/03-pomodoro-running-light.png)

## What it does

- Task ledger: quick add, select, inline edit, complete, fold completed tasks, and delete. New tasks appear first. Titles are trimmed and capped at 120 characters.
- Focus console with three modes:
  - Pomodoro: 25 minute work sessions, 5 minute breaks, and a 15 minute long break after every 4 completed work sessions. Breaks start automatically.
  - Flowtime: counts up; after 25 minutes a moss "Break is due" line and a "Take a break" action appear. Taking a break logs the session and starts a 5 minute break.
  - Countdown: 5 to 180 minutes in 5 minute steps, adjustable while idle.
- Focus time is credited to the selected task and to today's total. A running timer keeps counting from its real start time if the app is closed and reopened; completion that happened while closed is caught up on the next launch. While a timer is active the window title shows the remaining or elapsed time.
- Active timers lock task changes (rows, checkboxes, and delete controls are disabled; adding tasks still works). The bound task stays visible while other tasks are locked with the tooltip "Stop the timer to change tasks".
- Local persistence: `state.json` is written atomically through `state.json.tmp` and rename. If the file is unreadable or has an unsupported version, it is moved to `state.json.bak`, the app starts fresh, and shows a dismissible recovery banner. A failed save keeps the app usable, shows the OS error in a dismissible banner, and retries on the next change.
- Keyboard and mouse operation, 44 px controls, visible focus rings, light and dark themes, narrow layout below 780 px and two-column layout at or above 780 px. Default window is 430 x 760; minimum is 360 x 520.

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

Ammolite stores everything in one local JSON file and never uses the network.

- Linux: `$XDG_DATA_HOME/ammolite/state.json`, defaulting to `~/.local/share/ammolite/state.json`
- Windows: `%APPDATA%\ammolite\data\state.json`
- Override: set `AMMOLITE_DATA_DIR` to a directory and Ammolite reads and writes `state.json` there.

Backups from recovery are written next to it as `state.json.bak`.

## Shortcuts

Shortcuts work from neutral focus. Press `Esc` on any focused control to return to neutral focus.

| Context | Key | Action |
| :--- | :--- | :--- |
| Any control | `Tab` / `Shift+Tab` | Move focus through the visible controls |
| Focused control | `Enter` / `Space` | Activate the control |
| Focused mode switch | `Left` / `Right` | Previous or next mode (wraps, idle only) |
| Focused countdown stepper | `Left` / `Right` | Decrease or increase by 5 minutes (idle only) |
| Focused task row | `Enter` / `Space` | Toggle done |
| Focused task row | `Up` / `Down` | Select previous or next open task |
| Focused task row | `E` | Edit the selected title |
| Focused task row | `D` | Toggle done |
| Focused task row | `Delete` | Delete the selected task |
| Focused done fold | `Enter` / `Space` | Expand or collapse the done list |
| Focused done row | `Up` / `Down` | Select previous or next done task (fold open, idle only) |
| Focused done row | `Enter` / `Space` | Restore the done task to the open list and focus its row |
| Focused done row | `Delete` | Delete the done task and its logged time |
| Neutral | `A` | Focus quick add |
| Neutral | `Up` / `Down` | Select previous or next open task |
| Neutral | `Enter` / `Space` | Start, pause, or resume the selected task |
| Neutral | `E` | Edit the selected task title |
| Neutral | `D` | Toggle done for the selected task (idle only) |
| Neutral | `Delete` | Delete the selected task (deleting the bound task while active stops the timer without logging) |
| Neutral | `S` | Stop the timer, or skip a break |
| Neutral | `B` | Take a break when a Flowtime break is due |
| Neutral | `1` / `2` / `3` | Switch to Pomodoro / Flowtime / Countdown (idle only) |
| Neutral | `T` | Toggle light and dark theme |
| Quick add | `Enter` | Add the typed task |
| Quick add | `Esc` | Clear the field and leave focus |
| Inline edit | `Enter` | Commit the edit |
| Inline edit | `Esc` | Cancel the edit |
| Inline edit | `Tab` / `Shift+Tab` | Commit the edit and move focus |
| Inline edit | Click elsewhere or click the primary Start button | Commit the edit; Start then begins the timer on the renamed task in both layouts |

Focused controls receive a 2 px accent focus ring. The ledger legend shows the four most common shortcuts: `A add · Enter start · E edit · Del delete`.

## Known limits and skipped scope

- Single instance only: two Ammolite processes sharing the same data directory are last-writer-wins. There is no single-instance lock (recorded as a `shortcut:` comment in `src/model.rs`).
- English-only interface. RTL layout is not implemented.
- A session is credited wholly to the local day in which it ends, including sessions that cross midnight.
- No sound, notifications, tray icon, idle detection, or login autostart.
- No projects, tags, notes, estimates, settings page, accounts, or sync.
- Clock jumps that would replay more than 64 timer transitions are clamped back to idle and focus instead of catching up indefinitely.
- The Windows atomic replace path uses `MoveFileExW`. It passes `cargo check --target x86_64-pc-windows-gnu` on this host, but runtime verification was done on Linux only.
- Custom-painted controls expose AccessKit roles, labels, and selected/disabled states, but a full screen-reader test pass is out of scope for the core.
- Hairline borders (approximately 1.3:1 to 1.4:1 against the background by design) carry the quiet paper look; text and the accent focus ring meet the contrast targets documented in `docs/verification.md`.

## More

- `DESIGN.md`: design direction, palette, typography, and component rules.
- `docs/verification.md`: click-through results, screenshots, contrast audit, and the antislop Delivery Gate report.
- `docs/superpowers/specs/2026-12-18-ammolite-core-design.md` and `docs/superpowers/plans/2026-12-18-ammolite-core.md`: approved core design and implementation plan.
