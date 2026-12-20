# Ammolite deep gaps: worklog corrections, idle pause, due dates and repetition, search and archive

Date: 2026-12-20
Status: proposed (awaiting owner approval and builder check)

## Intent

Super Productivity covers three deep areas Ammolite still lacks: correcting
historical time, scheduling work, and keeping a growing ledger clean. This
round closes those three gaps in Ammolite's own vocabulary: one window, local
JSON, inline tokens, keyboard first, no new page, no palette or theme change.

Scope was chosen by the owner on 2026-12-20 as the three-part priority package:
manual editing and deletion of recorded time plus OS idle detection, due dates
with repetition and reminders, and task search with archive. The owner picked
the inline approach (option 1) over a task-detail panel and over a minimal
subset, and accepted the defaults stated with it: idle after 5 minutes of no
system input, completing a repeating task advances that same task, and done
tasks auto-archive after 30 days.

## Goals

- A recorded focus session can be corrected or removed in Stats, with the day
  total and task time staying consistent and a short undo for deletion.
- A running focus timer stops itself at the start of OS idle time, so idle
  minutes are never credited.
- Tasks can carry a due date, a repeat rhythm, and a reminder time using the
  same inline grammar as `#tag` and `t1.5h`; reminders fire once per due date.
- The ledger can be searched live and finished work can be archived manually
  or automatically, with archived work still searchable, restorable, and
  visible to historical stats.

## Non-goals

- No task detail page, no date picker popover, no calendar integration.
- No session split, no changing a session's task, tags, mode, or day, and no
  general "add time on another date" form. Existing `L` manual logging stays
  as today.
- No configurable idle threshold, no configurable pomodoro durations.
- No bulk archive, no archive expiry, no sync or issue tracker import.
- No new views, themes, palette tokens, or dependencies beyond adding `libc`
  (already in the lock file) for loading X11 symbols at runtime.
- No change to Focus layout, Stats charts, or timer mode math.

## Approaches considered

1. **Inline tokens and in-place surfaces (chosen).** Due/repeat/reminder are
   typed tokens next to tags and estimates; session corrections live in a
   Focus log section inside Stats; archive is a fold in Main. Reuses existing
   rows, parser, folds, keyboard cycles, and banners. Cost: due dates are
   text tokens rather than a calendar widget.
2. **Task detail panel.** Clicking a task opens a side surface with date and
   time pickers, repeat controls, reminder toggle, and a per-task worklog.
   More discoverable for heavy project users, but adds a new surface, more
   clicks, and moves away from the single-column ledger. Rejected because it
   changes Ammolite's identity.
3. **Minimal subset.** Only manual session edit/delete, auto-archive after 30
   days, and search. Faster, but leaves idle detection, reminders, and
   repetition open. Rejected because the gaps are the point.

## Data model and migration

State stays version 1. All new fields use serde defaults so old `state.json`
files, exports, and imports load unchanged; new fields persist on next save.

`Task` additions:

- `due: Option<String>` skip-if-none, exact local date `YYYY-MM-DD`.
- `repeat: Option<Repeat>` skip-if-none, `Repeat` is lowercase serde:
  `daily`, `weekdays`, `weekly`, `monthly`.
- `remind_mins: Option<u16>` skip-if-none, minutes after local midnight,
  valid `0..=1439`. A reminder never applies without a due date.
- `done_at: Option<i64>` skip-if-none, set to `now` when a non-repeating task
  is marked done, cleared when reopened or completed as repeating. Old done
  tasks keep `None` and are never auto-archived.
- `archived: bool` default false, only true for done tasks.
- `reminded_for: Option<String>` skip-if-none, the due date for which the
  reminder has already fired.

`FocusSession` additions:

- `id: u64` default 0.
- `counted_pomodoro: bool` default false (true only when the session was
  credited as a completed pomodoro and incremented `task.pomodoros`).

`StateFile` addition: `next_session_id: u64` default 1.

Migration for sessions runs in memory on load and on import: any session with
id 0 or a duplicate id gets the next free id starting from `next_session_id`;
`next_session_id` is raised past every id. Pure normalization helper so tests
cover it without disk. There is no session timestamp; order inside a day is
the original vector order.

`Settings` addition: `idle_pause: bool` default true. Because `Settings`
already uses struct-level serde default, adding the field with `true` in
`Default` makes old files load with idle pause on; the toggle saves off as
usual.

Import sanitization extends to the new fields: a task with a malformed `due`
or `reminded_for`, or `remind_mins > 1439` is rejected with a plain reason;
archived-but-not-done tasks are rejected as well. Session ids are normalized
rather than rejected. The export/import format version and state version stay
unchanged.

No session id is allocated for an empty state. Deleting and undoing a task
keeps its id; restored session undo keeps its original id and `next_session_id`
stays above it.

## Session corrections

Stats gains a `Focus log` section after the tag rows and before Estimate
accuracy. It renders only when the selected Stats range contains at least one
session. It lists the newest 20 sessions in range, ordered by `day`
descending then original state order descending. If more exist, a muted note
reads `Showing the latest 20 of {n} sessions in this
range.` Legacy `day_log` time remains covered by the existing note.

Each log row uses the ledger's visual language:

- Row height at least 48 px, separated by a hairline; title left, duration in
  mono right, 44 px delete target at the far right on hover/selection.
- Title: the task's current title if its id resolves (archived or done tasks
  included), `Deleted task` for a missing id, or `No task` when none.
- Second line: session tags as plain `#tag` text when present, the mode
  (`Pomodoro`, `Flowtime`, `Countdown`), and the date (`Dec 20` style, plus
  year when different) when the range is not Today.
- Pointer click selects the row and focuses it. Selection uses the same subtle
  `surface` fill and `line` stroke as the ledger; hover uses the same overlay.
- Keyboard focus cycle in Stats becomes `Back` -> range track -> `Focus log`
  when rows are visible. Up/Down moves the selected log row; changing range
  clamps selection to the first row in range or drops it. Range keys only act
  while the range track is focused.
- Enter on a selected row (or double-click on its title area) opens an inline
  duration field seeded with the canonical duration text (`25m`, `1h 30m` or
  `fmt_total` minutes value; parser accepts `25m`, `1h30m`, `1.5h`, or plain
  minutes). Enter commits a valid 1..=1440 minute value; Esc cancels; invalid
  or unchanged input closes the editor with no change. Clicking elsewhere
  commits a valid value like other inline edits.
- Delete key or clicking the delete glyph removes the session with undo.

Editing or deleting a session updates, in one save:

- `session.secs` (edit only) and `day_log[session.day]` by the signed delta,
  saturating at zero.
- `task.logged_secs` for the referenced task if it still exists, by the same
  saturating delta (archived tasks included).
- If a session had `counted_pomodoro`, any edit that changes its duration
  clears the flag and decrements that task's `pomodoros` once, saturating at
  zero; deletion does the same. This prevents an edited session from claiming
  a completed pomodoro. Editing to the same seconds changes nothing.

Deletion stores the removed session with its original index for 10 seconds.
`Ctrl+Z` or the banner Undo restores it exactly (flag included) and re-adds its
seconds and pomodoro credit. There is one shared undo slot for the most recent
task or session deletion; a newer deletion replaces the older pending undo.
Banner text for a session names its duration and task label.

While a session duration editor is open, key routing goes to its text field;
Enter/Esc behave as above and global shortcuts stay inactive.

## Idle pause

Settings > Alerts gains an `Idle pause` On/Off segmented track below
Notifications, described as: `Pause the running focus timer after 5 minutes
without keyboard or mouse input. Idle time is not logged.` Default On. It joins
the Settings focus cycle between Notifications and Goal.

A platform helper `src/idle.rs` returns seconds since the last OS input:

- Linux (X11): load `libX11.so.6` and `libXss.so.1` at runtime with `dlopen`
  through `libc`, use `XOpenDisplay`, `XScreenSaverAllocInfo`,
  `XScreenSaverQueryInfo`, and close the display; return `None` if `DISPLAY`
  is missing, either library or symbol is missing, or the extension does not
  answer. No compile-time X11/Xss link requirement.
- Windows: `GetLastInputInfo` plus `GetTickCount` from user32/kernel32 via raw
  FFI, wrapping 32-bit tick arithmetic.
- Other targets and tests: return `None` (idle pause is a no-op, the toggle
  still renders and saves).

On each app tick, if `idle_pause` is on, the timer is Running in a Focus phase,
and the helper reports at least 300 seconds, the timer pauses at the last
input moment: `pause_at = now - idle_secs`, clamped to the current running
segment's start, using a `timer::pause_at` helper that folds elapsed time up
to that timestamp. Idle time after `pause_at` is never credited. Breaks are
never auto-paused. A pause happens at most once because the timer is now
Paused.

After an idle pause the app saves and shows a dismissible banner: `Paused at
{HH:MM} after 5 minutes without input.` If Notifications is on, it also sends
a system notification titled `Timer paused` with body `No input for 5
minutes.` No chime plays for idle pause. The banner clears on Dismiss or the
next timer action.

Idle decision logic is a pure `App::maybe_pause_idle(now, idle_secs)` so tests
cover it without OS input: respects the toggle, only Running + Focus, pauses
at the right timestamp, no double pause, off falls through.

## Due dates, repetition, and reminders

### Inline grammar

Parsing remains whitespace-token based and runs on add and inline edit, with
the local date derived from the supplied `now`. Existing `parse(input)` keeps
working for tests with absolute tokens; relative tokens use local today there.

- Due token `@...`:
  - `@YYYY-MM-DD` valid four-digit calendar date, year 1970..=9999.
  - `@today`, `@tomorrow`.
  - `@mon`, `@tue`, `@wed`, `@thu`, `@fri`, `@sat`, `@sun`: next occurrence
    including today when that weekday is today.
  - Case-insensitive. A later valid due token replaces an earlier one.
  - Any other `@word` stays ordinary title text. The stored value is the
    resolved explicit date.
- Repeat token `~daily`, `~weekdays`, `~weekly`, `~monthly`,
  case-insensitive. Later valid token replaces earlier. Other `~word` stays
  in the title. A repeat token is valid without a due date; the first
  completion then sets the next due date from today.
- Reminder token `!HH:MM` with exactly two-digit 24-hour hour and minute
  (`00:00..=23:59` as parsed by numeric range). Later valid token replaces.
  A reminder is only accepted when the same input also has a valid due token;
  otherwise that `!HH:MM` word stays in the title. Reminders are independent
  of repeat: they fire on the due date.
- Estimate parsing keeps its existing token rules. When trimming the title,
  order of kept words is preserved. Tag-only behaviour generalizes: input
  whose kept title is empty is not addable, and inline edit ignores it.

Canonical order when composing an inline edit: `title`, `#tags`, estimate
token, `@YYYY-MM-DD`, `~repeat`, `!HH:MM`. Inserts replace existing tokens as
today. Edited relative tokens become explicit dates.

### Task row display

The second text line under an open task title carries tags when present and
then the schedule summary (`due`, repeat, reminder) in muted 12.5 px text,
separated by ` · `; if only schedule exists it occupies that second line.
Summary format:

- Due: `overdue {date}` when due is before today, `due today`, `due tomorrow`,
  or `due {Mon D}` (year appended when not the current year). Overdue and due
  today render in `ink`, others in `ink_muted`; repeat and reminder stay
  `ink_muted`.
- Repeat: `daily`, `weekdays`, `weekly`, `monthly`.
- Reminder: `{HH:MM}` 24-hour.
- Titles and schedules are truncated to the existing title column width; the
  right meta (`logged / estimate`) and checkbox positions do not change.
  Done and archived rows omit the schedule summary. AccessKit labels include
  the schedule summary.

### Completing repeating tasks

`toggle_done` keeps its idle-only guard. For a non-repeating task it also sets
or clears `done_at` as described; everything else is unchanged, including
Done fold and undo delete.

Completing an open repeating task does not move it to Done. Instead:

- Compute the next due date from the task's current due date (or today when
  none) and its repeat rhythm, always advancing at least one step and
  continuing until the result is strictly after today. Daily adds 1 day;
  weekdays skips weekends; weekly adds 7 days; monthly adds one calendar
  month, clamping the day to the month's last day. Date overflow or an
  out-of-range year leaves the due date unchanged and still completes
  normally (defensive bound).
- Set `due` to that date, reset `logged_secs = 0`, `pomodoros = 0` for the new
  occurrence, clear `done_at` and `reminded_for`, and keep the task open and
  selected. Sessions and day totals already recorded stay untouched and still
  point at this task id and title. Save. No Done row appears and no undo slot
  is created.
- With no due date, the computed next due is the first step after today
  (daily -> tomorrow, weekdays -> next weekday, weekly -> today + 7, monthly
  -> today + 1 month clamped).

### Reminders

On tick (checked at most once per second), for every open, non-archived task
with due and reminder set: fire when `due < today`, or `due == today` and
local time in minutes is at or after `remind_mins`, and `reminded_for` is not
already that due date. For each firing task set `reminded_for = Some(due)`,
queue an in-app banner `Reminder: {title} · {HH:MM}` (each dismissible; newest
after older banners), save, and if Notifications is on send a system
notification titled `Reminder` with the task title. If Sound is on, play the
existing short chime for that notification. Reminder checks work across views
and while the timer runs or pauses; they do not fire for done or archived
tasks. Startup catch-up fires overdue reminders on the first tick.

## Search and archive

### Search

Search is a transient filter on the Main ledger, not persisted.

- `/` from neutral Main focus, or a 44 x 44 search glyph button in the Tasks
  header (left of the open count), opens a 48 px search field between the
  composer and the task rows. The field is `bg` or `surface` with 1 px `line`
  border, 2 px corners, `ink` text, muted placeholder `Search tasks`, focused
  on open. A small clear/close glyph is not required; Esc closes.
- Search matches case-insensitively: the trimmed lowercase query appears in
  `title` or in the task's hashtag string (`#work`) when non-empty. Whitespace
  only is no filter.
- Filtering applies to open rows, the Done fold rows, and Archived fold rows
  and their counts. The header's `{open} open` count remains the total open
  count. If nothing matches at all, the list shows `No tasks match.` instead
  of the usual empty state. Done and Archived folds are hidden when their
  filtered count is zero.
- `Esc` closes search and clears the query from any Main focus while the box
  is open (unless a task inline editor is open, where Esc cancels that editor
  first); clicking another control or pressing Tab closes the text-focus
  mode but keeps the open search box and query visible until Esc. While the search field has keyboard focus, typing
  edits it and global Main shortcuts do not fire. `/` opens and focuses the
  field. Focus cycle includes Search after Add whenever the search box is
  open.
- Filter changes normalize selections: hidden open selection falls to first
  matching open row or none; hidden done/archive selections fall to first
  matching row or none. `E`, `D`, `L`, Delete, Alt+Up/Down and row editing act
  only on visible matching rows. Selected row arrow navigation moves through
  visible open rows only. Archive/manual task mutations remain blocked while
  a timer is active as today; search itself works while a timer runs.

### Archive

`archived` is a property of done tasks. Archived tasks are excluded from open
counts, the Done fold, Focus task picker (already open-only), and Main lists
unless the Archived fold is shown. They still resolve titles in Stats towers,
Estimate accuracy, and session log; search includes them.

- **Manual:** Done rows gain an archive glyph button (44 x 44, label `Archive
  {title}`, hover/focus styling) before the delete glyph, and `A` while a Done
  row is focused archives that task. It is blocked while a timer is running
  with the same disabled treatment as other done-row actions. Archiving keeps
  `done = true`, sets `archived = true`, and removes the row from Done.
- **Automatic:** At app start, any done, unarchived task with `done_at` at
  least 30 * 86400 seconds before `now` becomes archived in one save. Old done
  tasks with `done_at = None` are never auto-archived. No background job runs
  mid-session.
- **Archived fold:** When at least one archived task exists (or matches during
  search), Main shows a fold under Done with the same 44 px fold layout,
  label `Archived ({n})` with mono count, 10 x 10 hatched swatch (extending
  the set-aside hatch language), chevron, and 160 ms reveal collapse. Default
  closed, ephemeral like Done. While the search query is non-empty and there
  are matching archived rows, the fold renders expanded without changing the
  stored closed/open preference, and its toggle does not act while search
  forces it; when the query is cleared it returns to that preference. Archive
  focus rows remain reachable while matching.
- **Archived rows:** muted done-style rows with strikethrough, no checkbox
  toggle, time meta, a 44 x 44 Restore glyph (`Restore {title}`) and the
  existing delete glyph. Clicking selects; keyboard focus cycle adds
  ArchivedFold after DoneRow and ArchivedRow when open. Up/Down moves rows;
  Enter or click Restore sets `archived = false` (task returns to Done);
  Delete deletes with the shared task undo slot, restoring archived state.
  While a timer runs rows are locked and controls disabled. Footer hint
  becomes `A add · Enter start · E edit · Del delete · / search`.

Archive changes affect only list presentation and future auto-archive;
recorded sessions, day_log, and stats stay untouched.

## Integration, visuals, and keyboard

- Everything uses existing palette tokens; no accent/danger text on low
  contrast surfaces except existing patterns. Surfaces follow the rectilinear
  rules: 2 px corners on fields/rows/search, hairline rules, 44 px targets.
  The Archive fold swatch uses the shared hatch helper and joins Stats
  `Older focus` and Done fold as a documented set-aside use.
- Main focus cycle becomes: Add, Search (only when open), Row (when visible
  open rows), DoneFold, DoneRow (when done open and idle), ArchiveFold,
  ArchiveRow (when archive open and idle), Mode, Stepper, Primary, Secondary,
  StatsNav, FocusNav, Settings. Settings cycle adds SettingsIdle after
  SettingsNotifications. Stats cycle adds StatsLog when rows exist.
- Banners render in order: recovery, save error, shared undo (task or
  session), idle pause, reminder queue; each keeps the existing 44 px banner
  row and action button. Dismissing one leaves others.
- Active timer behaviour stays: task add works; row checkboxes/edit/delete,
  archive/restore and Import remain locked. Session edit/delete, search, and
  reminders work while the timer runs.
- No new animations beyond reusing existing hover/fold/fade motion; Reduced
  keeps everything instant. Settings search/theme popup, Stats range, charts,
  Focus layout, and timer mode math are unchanged beyond the listed additions.

## Testing plan

- Parser/compose unit tests for every due form (including weekday wrap and
  invalid tokens staying in title), repeat variants, reminder requiring a
  due date, later-token replacement, canonical order, tag-only-like empty
  title rejection, and inline edit round trip.
- Recurrence tests for daily, weekdays (Friday/weekend skip), weekly, monthly
  clamp and year boundary, overdue catch-up to strictly future, and no due
  date.
- Reminder tests for due today before/after time, overdue catch-up, once per
  due date persistence, skipping done/archived, clearing on repeat completion,
  and banner queue.
- Session id migration/normalization, edit/delete/undo arithmetic including
  saturating totals, counted-pomodoro decrement and restore, and Stats summary
  consistency.
- Idle tests through `maybe_pause_idle` with injected idle seconds: toggle
  off, running focus pauses at last input and excludes idle time, paused/break
  untouched, no double pause, banner text and dismiss; platform helper
  unsupported path returns None.
- Search filtering/matching tests, `/` open and Esc close, focus and selection
  normalization, archived fold expansion during search, archive/restore/delete
  undo, auto-archive threshold with old done_at None untouched, timer locking.
- Transfer import/export round trip with new fields; malformed due, reminder
  range, archived-not-done rejection; old state without new fields loads with
  defaults and normalizes sessions.
- Focus cycle and keyboard tests updated for new states; existing 187 tests
  kept passing with intentional expectation updates where cycles/row metadata
  changed (e.g., Settings cycle includes Idle).
- Live Xvfb capture pass in `/tmp/opencode/` at 360, 430, 600, 1000 widths,
  light/dark/reduced: Stats log row edit/delete/undo, Settings idle toggle,
  due/repeat/reminder rows and completion/repeat, reminder banner, search open
  and filtered empty state, Done row archive, Archived fold restore/delete.
  Docs `DESIGN.md` and `README.md` updated with no U+2014.

## Open points left to the builder

- Exact helper names, module split for date math, and FFI details.
- Whether to share row painting helpers between log/archived/done rows versus
  local functions, as long as geometry and tokens match.
- How to time reminder checks to once per second without adding a timer loop
  dependency (a stored last-checked timestamp in App is fine).
