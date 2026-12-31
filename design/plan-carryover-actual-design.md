# Plan carry-over and Plan vs actual: design record

Two features built on branch `plan-tab` after the Plan tab, plan transfer, Focus entry, and timer designs. Helium designed and coded both features; the guide assembled context, applied patches, verified, and applied small glue fixes (below). Docs for this round were written by the guide after repeated Helium 503s.

## Carry-over decisions

- Manual button only, no auto-carry, no setting. Dates never change behind the user's back; a calm app does not reschedule silently on launch.
- Scope is every open, non-archived task due before today, including past days inside the displayed week, not only the outside-week rows shown in the Overdue bar. The header count is that total, so the number on screen matches what the button moves. When the outside-week subset is empty the bar still renders as header plus button, otherwise the action would be undiscoverable exactly when only in-week days slipped.
- Undo instead of confirmation. The existing 10-second undo banner restores previous due dates and `reminded_for`, so a confirmation dialog would only add friction. The banner also carries the moved count; `plan_status` stays dedicated to import/export.
- Locked while a timer runs, matching drag rescheduling and import. Rescheduling mid-session is how logged time gets attributed to the wrong day.
- No per-day move buttons. One quiet action in the Overdue header keeps day columns clean; per-day buttons would clutter every past column.
- `Move to today` is its own 44 px target, disjoint from the fold toggle and chevron, and sits in the Plan focus cycle after Import and before the Plan row.

## Plan vs actual decisions

- Persisted daily snapshots instead of computing history from current due dates. Due dates move, so a current-due computation would fabricate a past plan that never existed. `plan_snapshots` records today's planned total (sum of estimates for open and done, non-archived tasks due today, plus the unestimated count) on every save; past days freeze at the last save of that day, and the UI says so.
- Today reads live, not from its snapshot, so the block is correct even before the first save of the day and reflects edits immediately.
- Totals and adherence cover recorded days only. An unrecorded day is absent data, not a zero plan; counting it would punish the user for days before recording existed. Unrecorded days still show their actual fill, with no planned outline.
- Actual time is `FocusSession` seconds by day. Legacy `day_log` seconds without sessions are excluded rather than guessed into days; Weekly towers already shows that time as `Older focus`.
- Adherence is round-half-up percent, uncapped above 100, and omitted when planned time is 0 (no meaningful ratio).
- Placement after Weekly towers, before Weekday rhythm: it is the second per-day view, and towers already answer "where did time go" before this answers "against what plan".
- Range views: Today is one paired bar (a single column would be noise), 7 days is the core seven-column view, 30 days compresses to paired ticks, All time shows totals with the last 30 recorded days and a recording-since line. No new Tab stops; exact values live in hover and AccessKit labels.
- Estimate-less tasks are disclosed with a count note, matching Plan's honesty pattern, instead of silently understating planned time.
- No pruning of snapshots. One small entry per day is negligible, and All time needs the history.

## Verification

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo build --locked` clean; `cargo test --locked` 383 passed (372 before this round, 374 after carry-over).
- Live under Xvfb with seeded data: Plan wide and narrow show the Overdue header total 3 with `Move to today`; clicking it moved all 3 overdue tasks (including the in-week past day) to today, verified in `state.json` dues and in today's snapshot rising to 225 planned minutes with 2 unestimated; the undo banner reads `Moved 3 tasks to today`. Stats 7-day view shows planned outlines, an unrecorded Sunday with actual fill only, and header totals matching hand-checked arithmetic (14h 45m planned, 8h 50m done, 60%). Narrow 430 and 360 px and one dark theme screenshot-checked with no overflow. Screenshots in `workspace/plan-tab-screenshots/` (`plan-carryover-*`, `stats-plan-actual-*`).

## Antislop gate

PASS: token-only colors (no hardcoded hex in new UI code), hairlines, 2 px corners, no cards, shadows, pills, or gradients; sentence case; mono only for numeric readouts; 44 px targets; keyboard reachable carry-over with visible focus ring; empty states with hatch tile; Reduced motion respected by construction (no new animation).

PARTIAL: only one dark theme screenshot-checked (124-theme confidence rests on token-only styling and existing palette assertions); 30-day and All time views are unit-tested but not screenshot-verified; not every control was exhaustively live-click-tested (carry-over click, undo banner, and Stats ranges Today/7 days were).

## Helium vs guide split

Helium designed and coded both features and their tests, fed the antislop and design skills in batched prompts. The guide assembled context, applied output mechanically, ran fmt/clippy/tests/build, fed errors back, and screenshot-verified. Guide glue, logged: patch applicator fixes after marker leaks, one model.rs patch spliced mechanically, `now_secs()` corrected to `unix_now()`, a test `Task` helper adjusted to a struct literal, missing test imports added after truncated Helium output, one clippy fix in a test, the undo banner expiry one-liner (`now` to `now.saturating_add(10)`) after Helium returned repeated 503s, and this round's docs. Helium quota: first account exhausted, second carried with intermittent 503s on larger prompts.
