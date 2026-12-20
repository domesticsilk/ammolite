# Changelog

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
