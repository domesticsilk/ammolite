# Weekly towers by tag (0.7.1)

Owner request: Weekly towers should segment by tag, not task title, and it
must be selectable which tags are left out. Their tasks carry
`[subject, main]` for تخصصی and `[subject, extra]` for عمومی, so hiding
`main` and `extra` must leave subject towers.

## Decisions

- Attribution: a session counts once, under the first tag on its task that
  is not hidden (task tag order). No double counting, unlike the Tags rows
  below which still count a session under each of its tags.
- Deleted task: the tags recorded on the session itself are used the same
  way, so deleting a task does not collapse its history into one bucket.
  Sessions with no task, no tags, or only hidden tags land in `No tag`,
  ordered after named tags in legend and stacks.
- Day-log time with no session stays `Older focus`, hatched, unchanged.
- No top-N cap: tags are naturally few (max 5 per task, subjects in
  practice), so every tag gets a segment and legend entry; tower colors
  cycle through the existing six AA-checked pairings.
- Default: nothing hidden. No silent behavior change; the owner unchecks
  `main` and `extra` once and it persists.
- Persistence: `Settings.hidden_tower_tags`, serde default empty and
  skipped when empty, normalized on load (trim, strip `#`, lowercase,
  dedupe, 24-char cap). Old state files load unchanged.

## UI

The toggles live in the Weekly towers block itself, under the legend,
where the effect is visible immediately: a `Tags in towers` heading, one
hint line, then one 44 px checkbox row per tag present on tasks or on
sessions in the tower window, hairlines between rows, `#tag` label left,
`Shown`/`Hidden` right. No cards, pills, or shadows; tokens only; sentence
case; English copy. Keyboard: Tab reaches the list (after the range track,
before the focus log), arrows move, Enter or Space toggles; the selected
row gets the surface fill and 2 px accent ring. Each row is an AccessKit
checkbox labelled `Show #tag in Weekly towers`. Rows are full width, so
360 px and 140% scale cannot overflow.

Skills applied: antislop DURING (purpose test per element, no decoration),
anti-slop-design (hairlines over boxes, restraint), dashboard-designer
(control beside the chart it changes), layout-designer (one row grammar,
shared right edge for state labels), typography-expert and design-systems
(existing 12.5/15 px roles, mono only for durations). Helium quota was
exhausted; designed and coded directly.

## Verification

Unit tests: tag stacking with Older focus and totals, hiding main+extra
leaves subjects, first-visible-tag attribution, No tag bucket, deleted
task session tags, hidden-tags persistence default and round trip.
Live Xvfb screenshots seeded with subject+main/extra tasks and sessions,
before and after hiding, narrow included.
