<p align="center">
  <img src="assets/ammolite-icon.png" width="112" height="112" alt="Ammolite app icon: three faceted orange and cream gemstones on a signal-orange rounded square">
</p>

<h1 align="center">Ammolite</h1>

<p align="center">
  <strong>A quiet, tactile focus timer and task ledger for deep work.</strong><br>
  One borderless native window. Local JSON storage. No account, and network access only for GitHub update checks and downloads.
</p>

<p align="center">
  <img src="docs/badges/rust.svg" alt="Built with Rust" height="38">
  <img src="docs/badges/egui.svg" alt="UI: egui and eframe" height="38">
  <img src="docs/badges/platforms.svg" alt="Runs on Linux and Windows" height="38"><br>
  <img src="docs/badges/themes.svg" alt="124 built-in themes" height="38">
  <img src="docs/badges/local.svg" alt="Data: local JSON" height="38">
  <img src="docs/badges/license.svg" alt="License: GPL-3.0" height="38">
</p>

<p align="center">
  <a href="https://domesticsilk.github.io/ammolite/">Website</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/domesticsilk/ammolite/releases/latest">Download the latest release</a>
  &nbsp;·&nbsp;
  <a href="#build-from-source">Build from source</a>
  &nbsp;·&nbsp;
  <a href="#keyboard-shortcuts">Keyboard shortcuts</a>
  &nbsp;·&nbsp;
  <a href="DESIGN.md">Design notes</a>
</p>

<p align="center">
  <img src="docs/readme/main-wide.png" width="860" alt="Ammolite wide layout in light theme: a timer dial on the right and the task ledger on the left, with Main, Plan, Stats, and Settings tabs">
</p>

<p align="center"><sub>The Main view: a segmented focus dial, a task ledger, and today's focus against your daily goal.</sub></p>

## Why Ammolite

Ammolite keeps the timer and the work in one quiet window. Built with Rust and egui/eframe, it runs as a borderless desktop app and feels closer to a precision desk timer than a productivity dashboard. Everything you record stays in one local JSON file.

- **Focus timer built around one dial.** Pomodoro, Flowtime, and Countdown share a fixed slot with four selectable Main console designs in Settings: `Segmented ring` (the default 60-block ring), `Hairline arc`, `Linear scale`, and `Editorial rule`. The console tracks logged progress against the selected task's estimate and offers `Up next` or `Start with` for due-today work. The mode track collapses while a session runs. Open Focus view from the `Focus view` button in the Main console header (or `F`) for an enlarged clock; mini mode stays on top at a default 340 x 220 and resizes down to 260 x 180. Both Focus view and mini mode stay unchanged regardless of the selected face.
- **A task ledger that stays out of the way.** Add tasks with inline syntax for tags, estimates, due dates, repetition, and reminders. A today summary row shows what is due, planned, and overdue and jumps straight to the current week in Plan, while notes and checklists, search, Done and Archived folds, inline editing, and ten-second undo live in the same view.
- **A weekly Plan view without a second database.** A Monday-first calendar week reads directly from task due dates, showing daily capacity against your daily goal, Overdue and Unscheduled sections, drag-and-drop rescheduling, one-click carry-over of overdue tasks to today with undo, inline task entry, and JSON export/import of the displayed week plus open overdue tasks. Narrow windows switch to a seven-cell week strip and stacked day sections.
- **Stats from real sessions.** Today, 7 days, 30 days, and All time ranges total focus time and sessions, with comparisons, streaks, Top tasks, estimate accuracy, and a Focus log for correcting recorded time. Weekly task towers, plan-vs-actual columns from recorded daily snapshots, tag rows, and a trailing-year heatmap sit alongside them.
- **Desktop-native details.** System tray with a live clock title, close-to-tray, launch at login, reminders with a 10-minute snooze, synthesized chimes, native notifications, idle pause, and a compact always-on-top mini player.
- **Private by construction.** Atomic local saves, a recovery backup for unreadable state, one-file JSON export and import with a timestamped backup before replacing data, and no account. The only network calls check and download updates from GitHub, and automatic checks can be turned off in Settings.
- **Visually yours.** 124 built-in themes (44 light, 80 dark) with a searchable picker, four interface typefaces (Instrument Sans, Vazirmatn, Atkinson Hyperlegible, Spline Sans Mono), an 80 to 140 percent interface scale with Ctrl + / - / 0 shortcuts, warm-paper and dim-room base palettes, rectilinear hairline controls, and a two-pixel corner language around the circular dial.

## A closer look

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/readme/main-light.png" width="300" alt="Ammolite Main view in light theme with a 25 minute dial, focused task, mode track, and task composer">
    </td>
    <td align="center" width="50%">
      <img src="docs/readme/dark-running.png" width="300" alt="Ammolite dark theme with a running Pomodoro: orange dial blocks, remaining time, and Pause and Stop actions">
    </td>
  </tr>
  <tr>
    <td align="center"><sub><strong>Main, light.</strong> Segmented dial, mode track, and the ledger.</sub></td>
    <td align="center"><sub><strong>Running, dark.</strong> Focus blocks fill in signal orange and the mode track collapses.</sub></td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/readme/stats-light.png" width="320" alt="Ammolite Stats view showing range totals, daily goal progress, highlights, and tags in an earlier layout">
    </td>
    <td align="center" width="50%">
      <img src="docs/readme/stats-charts.png" width="320" alt="Ammolite Stats charts showing weekly task towers, a trailing-year heatmap, tag rows, and Top tasks">
    </td>
  </tr>
  <tr>
    <td align="center"><sub><strong>Stats.</strong> Range totals, daily goal, highlights, and tags; the current Stats view adds focus mix, session lengths, and weekday rhythm.</sub></td>
    <td align="center"><sub><strong>Stats charts.</strong> Weekly task towers, a trailing-year heatmap, tag rows, and Top tasks.</sub></td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/readme/focus-light.png" width="300" alt="Ammolite Focus view with a large 25 minute clock and Start button, no top strip">
    </td>
    <td align="center" width="50%">
      <img src="docs/readme/task-details.png" width="300" alt="Ammolite Task details view with a notes field and a checklist with completed and open items">
    </td>
  </tr>
  <tr>
    <td align="center"><sub><strong>Focus view.</strong> One oversized clock and only the controls, no top strip.</sub></td>
    <td align="center"><sub><strong>Task details.</strong> Plain-text notes and a checklist with inline add.</sub></td>
  </tr>
</table>

<table>
  <tr>
    <td align="center" width="50%" valign="middle">
      <img src="docs/readme/theme-picker.png" width="280" alt="Ammolite Settings with the theme picker open: search field, All, Light, and Dark filters, and palette rows">
    </td>
    <td align="center" width="50%" valign="middle">
      <img src="docs/readme/mini-dark.png" width="320" alt="Ammolite mini mode in dark theme: a 340 by 220 player with remaining time, Pause, and Stop">
    </td>
  </tr>
  <tr>
    <td align="center"><sub><strong>124 themes.</strong> Search and All / Light / Dark filters in Settings.</sub></td>
    <td align="center"><sub><strong>Mini mode.</strong> A compact always-on-top player, 340 x 220 by default.</sub></td>
  </tr>
</table>

## Quick start

### Download

Prebuilt binaries for Linux x86_64 and Windows x86_64 are attached to each [release](https://github.com/domesticsilk/ammolite/releases/latest):

- `ammolite-linux-x86_64`
- `ammolite-windows-x86_64.exe` (portable executable)
- `Ammolite-Setup-<version>.exe` (Windows installer)
- `SHA256SUMS` (checksums used by the in-app updater)

With `Check for updates automatically` on in Settings, Ammolite checks GitHub at launch, downloads a newer release in the background, verifies its SHA-256 checksum, and installs it on `Restart now` or when you quit normally. Release binaries are not code-signed, releases without `SHA256SUMS` report an error, read-only install locations cannot be replaced, and the updater is Linux and Windows only.

### Build from source

Requires a Rust toolchain (tested with rustc and cargo 1.100.1). On Debian or Ubuntu, install the libraries used by the release workflow:

```sh
sudo apt-get install -y libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libgtk-3-dev libayatana-appindicator3-dev
```

GTK 3 and AppIndicator provide the system tray. Without a tray host the app still runs and quits on window close. Build and test with:

```sh
# Run directly
cargo run --release

# Or build and launch the binary
cargo build --release
./target/release/ammolite

# Run the test suite
cargo test
```

The release binary is written to `target/release/ammolite` (`target\release\ammolite.exe` on Windows).

Windows releases include the per-user installer `Ammolite-Setup-<version>.exe`. To build it from Linux, install NSIS and the `x86_64-pc-windows-gnu` Rust target, then run `packaging/windows/build-installer.sh`. The output is `target/x86_64-pc-windows-gnu/Ammolite-Setup-<version>.exe`. It installs under `%LOCALAPPDATA%\Programs\Ammolite`, shows the GPL-3.0 license, adds Start menu and optional desktop shortcuts with the Ammolite icon, and keeps saved data in `%APPDATA%\ammolite` after uninstall. The installer is not code-signed.

## Inline task syntax

Type these tokens directly in the composer or inline edit; Ammolite parses them on commit and stores the canonical form.

| Token | Example | Effect |
| :--- | :--- | :--- |
| `#tag` | `Write spec #work #deep` | Plain tag rows, stored lowercase, up to 5 unique tags of 24 characters. |
| `t...` | `t1.5h`, `t90m`, `t1h30m` | Time estimate in whole minutes (1 to 1440), shown on the task row. |
| `@...` | `@today`, `@tomorrow`, `@2026-12-31`, `@mon` | Due date; weekday names pick the next occurrence including today. |
| `~...` | `~daily`, `~weekdays`, `~weekly`, `~monthly` | Repeating task; completion advances the due date and resets the occurrence counters. |
| `!HH:MM` | `!09:30` together with a due token | Reminder with a `Snooze 10m` action; fires once per due date. |

Limits: titles cap at 120 characters, notes at 2000 characters, and checklists at 20 items of 120 characters each. A task with tags or schedule tokens but no title is not added. Invalid tokens stay in the title. Exact parsing rules live in the [full reference](docs/reference.md#what-it-does).

## Keyboard shortcuts

Shortcuts work from neutral focus on the Main view and require no modifiers. Press `Esc` on any focused control to return to neutral focus. Plan, Stats, Focus, Settings, Task details, and mini mode each have their own focus cycle and keys.

| Key | Action |
| :--- | :--- |
| `A` | Focus the task composer |
| `/` | Open and focus task search |
| `N` | Open notes and checklist for the selected task |
| `E` | Edit the selected task |
| `D` | Toggle done for the selected task (idle only) |
| `Up` / `Down` | Select the previous or next open task |
| `Enter` / `Space` | Start, pause, or resume the selected task |
| `S` | Stop the timer, or skip a break |
| `1` / `2` / `3` | Switch to Pomodoro, Flowtime, or Countdown (idle only) |
| `P` | Open the Plan view |
| `F` | Open the Focus view |
| `M` | Enter or exit mini mode |
| `T` | Toggle light and dark theme |
| `Ctrl+Z` | Undo the last task or session deletion within 10 seconds |
| `Esc` | Close search and clear the query, or return to neutral focus |

In **Plan**, `[` and `]` shift weeks, `A` opens the inline composer, `Up`/`Down` move selection, `Left`/`Right` jump days (or shift weeks on week-nav controls), `Alt+Left`/`Alt+Right` reschedule by a day, `Alt+0` or `Alt+Backspace` unschedules, `D` toggles done, `N` opens Task details, `Ctrl/Cmd+Z` undoes, and `Esc` cancels a drag, closes the composer, or returns to Main.

`Tab` and `Shift+Tab` move through the visible controls. The complete key map for every view is in the [keyboard reference](docs/reference.md#keyboard-reference).

## Your data

Ammolite stores everything in one local JSON file and makes no network calls except checking and downloading updates from GitHub. Automatic checks can be disabled in Settings. Settings shows the active folder and can copy it to the clipboard.

- Linux: `$XDG_DATA_HOME/ammolite/state.json`, defaulting to `~/.local/share/ammolite/state.json`
- Windows: `%APPDATA%\ammolite\data\state.json`
- Override: set `AMMOLITE_DATA_DIR` to a directory, and Ammolite reads and writes `state.json` there
- Staged update downloads live under `updates/` inside the data directory and are removed at the next launch if unused

`state.json` is written atomically through `state.json.tmp` and a rename. If the file is unreadable or has an unsupported version, it is moved to `state.json.bak`, the app starts fresh, and a recovery banner explains what happened. A failed save keeps the app usable and retries on the next change.

In Settings, Export writes the complete state to one JSON file through the native save dialog; Import validates a file and previews its contents before changing anything, backs up the current data as `state-before-import-YYYYMMDD-HHMMSS.json`, then replaces it as a full restore (resetting the timer to idle). In Plan, Export writes a `weekly-plan` JSON file (`ammolite-plan-YYYY-MM-DD.json`) containing the displayed week (open and done) plus open overdue tasks without focus history or reminder state; Import merges immediately with exact `(title, due, estimate_mins)` deduplication instead of replacing data, requires the timer stopped, and refuses overwriting `state.json`.

## Design

Ammolite's direction is a warm-paper desk instrument: in light, `#F2EDE4` paper, `#FAF7F0` surfaces, `#1E1C18` ink, a single `#C94518` signal orange for focus, and moss `#586B54` for rest; dark uses the same roles on `#171512` dim-room ground with `#E26A36` signal orange and `#8FA487` moss. All 124 built-in palettes are checked for AA contrast. Controls use 2 px corners and hairline rules instead of shadows; the default `Segmented ring` and `Hairline arc` faces stay circular while `Linear scale` and `Editorial rule` use the same slot for horizontal instrument scales. Instrument Sans carries the interface by default (Vazirmatn, Atkinson Hyperlegible, and Spline Sans Mono are selectable in Settings) and Spline Sans Mono always carries clocks and numeric readouts. Reduced motion makes every transition instant.

The full token table, layout rules, motion constants, and accessibility notes are in [DESIGN.md](DESIGN.md).

## Documentation

- [Website](https://domesticsilk.github.io/ammolite/): downloads, screenshots, and a tour of the timer, ledger, Stats, and themes
- [Full reference](docs/reference.md): complete feature behavior, every shortcut, fonts, known limits, and the numbered screenshot index
- [Design direction](DESIGN.md): palette, typography, motion, layout rules, and component specs
- [Verification log](docs/verification.md): test evidence, live checks, contrast audit, and the Anti-Slop Delivery Gate
- [Changelog](CHANGELOG.md): release history
- [Design specs](docs/superpowers/specs) and [implementation plans](docs/superpowers/plans): feature decisions and build records

## License

Ammolite is free software under the GNU General Public License, version 3. See [LICENSE](LICENSE).
