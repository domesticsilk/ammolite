# Today-aware Main

This record documents the shipped today-aware Main round in Ammolite. The feature connects the Main view to today's plan with no schema change and keeps pure logic unit-tested in `src/today.rs`.

## Decisions and reasons

- **Placement.** The 44 px today summary row sits in the ledger after the composer and search field and above the task rows, closed by a bottom hairline with a quiet right-aligned `Plan` cue. It stays distinct from the top-strip Focus today logged-vs-goal readout so daily plan status and daily focus progress are not conflated. Click or `Enter` opens Plan on the current week scrolled to today, with an AccessKit label carrying the summary counts. Console progress sits under the console title alongside the phase slot, and `Up next` / `Start with` sit below the timer controls so the dial remains the single visual focal point.
- **Ordering.** `Up next` selects the next open due-today task after the current selection in Plan slice order with no wrap, so Main follows the same order the user arranged in Plan instead of introducing a separate queue. In the Tab cycle, `TodaySummary` sits after Search, and `Up next` / `Start with` sit after archived rows and before the mode track.
- **`Start with` semantics and reachability fix.** When idle, not break-ready, the selected task is not due today (or there is no selection, or the selected task is done), and at least one open due-today task exists, Main renders a full-width hairline `Start with {title}` button that selects the first due-today task and starts the current mode. When nothing is planned, the console falls back to the existing hint. Without precedence, an idle non-due-today selection would resolve `Up next` to that same first due-today task, duplicating the suggestion or hiding the start action. Giving `Start with` precedence when idle and not break-ready and making the two controls mutually exclusive in both rendering and the Tab cycle guarantees `Start with` is always reachable when applicable without duplicate controls or dead Tab stops. `Up next` remains available for break-ready idle (with a rest-color prefix) and running or paused states (disabled), and hides when there is no next due-today task.
- **Reserved slots.** The console reserves a 20 px progress slot under the title and an 18 px phase slot so switching between estimated, unestimated, checklist-bearing, and empty states does not shift the dial or controls vertically. Estimated tasks render 12 ink blocks plus up to 6 accent over-estimate blocks, a mono readout (for example `45m of 1h`), and inline checklist done/total when present. Unestimated tasks show logged time only with no blocks.
- **Logged source.** Progress reads directly from persisted `logged_secs` rather than duplicating timer state or adding a new schema field.

## Antislop gate checklist

- [x] Existing warm-paper palette, hairline borders, and 2 px corner language preserved.
- [x] No schema change, new setting, or parallel task store added.
- [x] Reserved 20 px progress and 18 px phase slots prevent vertical layout shift.
- [x] Summary row copy stays distinct from the top-strip Focus today logged-vs-goal readout.
- [x] Exact summary states cover tasks with estimates (`3 due today · 2h 30m planned · 1 overdue`), without estimates (`{n} due today · no estimates`), and empty (`Nothing due today`).
- [x] Overdue accent appears only when overdue count is greater than zero; over-estimate tail is capped at 6 accent blocks; idle break-ready prefix uses rest color.
- [x] `Up next` and `Start with` are mutually exclusive in both render and Tab order.
- [x] AccessKit label exposes the summary counts, and keyboard parity covers summary, `Up next`, and `Start with`.
- [x] Narrow (including 360 px), wide, dark, break, and suggestion views inspected with live screenshots.

## Helium and guide split

Design intent, placement rationale, slot reservations, and gate checks stay in `DESIGN.md` and this record. User-facing behavior, feature summaries, and keyboard tables stay in `README.md` and `docs/reference.md`. Helium review checks remain separate from the user guide so published docs describe only shipped behavior.

## Verification

- 389 tests passing; `clippy`, `fmt`, and `build` clean.
- Live Xvfb screenshots checked for narrow, wide, dark, 360, break, and suggestion states.
- Interactive flows verified: summary click opens Plan on the current week; `Up next` click and `Enter` select the task without starting; `Start with` starts the timer on the suggested task (`state.json` running).
