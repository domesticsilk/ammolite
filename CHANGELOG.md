# Changelog

## 0.2.0 (unreleased)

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
