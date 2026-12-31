# Plan Transfer, Focus Placement, and Timer Designs

Design record for the three-part update following the Weekly Plan tab round. Tests pass (372), clippy is clean (`-D warnings`), and screenshots were verified.

## Decisions

### 1. Focus view placement and four-tab strip
- Return `STRIP_WIDTH_FOR_ONE_ROW` to `600.0` in `src/ui/top_strip.rs` — four nav tabs (`48 + 44 + 46 + 68 = 206` plus three `4px` gaps = `218px`) fit in `582px <= 600px` with an 18 px margin and the existing 12 px `Focus today` collision guard.
- Place the Focus entry on the right side of the Main console `context_line` header row (task title left, `Focus view` text button right) — keeps it stationary across timer states and mode-track collapse, separates view switching from transport controls, and avoids crowding the controls row at 360 px width.
- Label the button `"Focus view"` using `widgets::text_button` in `p.ink_muted` (44 px tall, hover underline, `Role::Button` AccessKit label `"Focus view"`) — keeps the dial as the single focal point and reuses the existing component without icons, borders, or pills.
- Paint a 2 px `p.accent` `StrokeKind::Inside` focus ring with `widgets::CORNER` (2 px) radius when `app.focus == Focus::FocusView`, and call `app.reveal_focus(ui, response.rect)` — makes keyboard focus visible and scrolled into view.
- Place `Focus::FocusView` in the Main focus cycle right after `Secondary` (and `Primary` when idle) and before `MainNav`, and omit it from the Plan focus cycle — keeps the primary timer workflow direct while retaining `F` in Plan.
- Rename `Focus::FocusNav` to `Focus::FocusView` and have `close_focus_view` return to `View::Main` focusing `Focus::FocusView` — matches the single on-screen entry point, including when entered from Plan via `F`.
- Keep `context_header_layout` optical alignment — single-line titles center vertically against the 44 px button; multi-line wrapped titles start 8 px down so the first line aligns with the button.
- Extract `active_nav_index(view: View) -> Option<usize>` in `src/ui/top_strip.rs` — keeps the Settings underline index (`3`) directly unit-tested alongside geometry and drag-exclusion checks.

### 2. Weekly plan import/export
- Place format logic in `src/transfer.rs` — reuses atomic writes, tag normalization, day-key checks, and `src/tags.rs` limits.
- Fixed scope = displayed week (open + done) plus open Overdue; excludes Unscheduled and archived — avoids a scope picker while matching the weekly planning conversation.
- Explicit `"bucket": "week" | "overdue"` per task with required `due` — makes placement self-describing and validates stray dates or completed overdue rows.
- Reject overdue import dates inside `[week_start, week_start + 6]` and `done: true`, allowing dates outside the week — matches `plan::group_week`.
- Exclude `logged_secs`, `pomodoros`, `reminded_for`, and `snoozed_until`; set `created_at = now` and `done_at = done.then_some(now)` on import — a plan is not focus history or live reminder state.
- Export order: Overdue first (`group_week` date-ascending), then Monday through Sunday in ledger order — matches Plan's visual order.
- Default filename `ammolite-plan-YYYY-MM-DD.json` — carries Monday `week_start` and parallels `ammolite-export-YYYY-MM-DD.json`.
- Allow empty-week export (`"tasks": []`, reports `0 tasks`) — avoids a surprising special-case error.
- Skip Markdown export — keeps the format minimal and round-trippable.
- Immediate merge on import with no confirmation dialog — merge plus exact deduplication is non-destructive.
- Dedupe key: exact `(title, due, estimate_mins)` against existing non-archived tasks and within the file — prevents live duplicates while allowing archived tasks to be re-planned.
- Block import while a timer is active (`"Stop the timer before importing."`), allow export anytime — matches whole-data transfer rules and keeps the active timer's task list stable.
- Refuse exporting over live `state.json` using `same_path` — prevents corrupting live data.
- Clone-merge-save-swap on import; skip disk write when `added == 0` — failed saves leave live state untouched and duplicate-only imports avoid unnecessary writes.
- Dedicated `App.plan_status: Option<TransferStatus>` cleared on `open_plan` / `close_plan`, rendered beneath the Plan header (`ink_muted` ok, `danger` error) — isolates status from Settings' `transfer_status`.
- Jump to imported week (`plan_week_offset` clamped to `-520..=520`), keep `Focus::PlanImport` focused, and seed `selected` only if `None` — surfaces imported tasks without moving an existing selection.
- Wide header (`>= 780 px`): `< Today > | Export Import` right-aligned with a 1 px hairline separator; narrow (`< 780 px`): dedicated 44 px action row below week nav with `Export Import` left and muted `Week + overdue` right — matches Tab order, preserves 44 px targets, and fits 320 px content width.
- Skip `PlanImport` in the `View::Plan` focus cycle while a timer is active and render it in `Weight::Medium` `ink_muted` with hover tooltip `"Stop the timer before importing."` — mirrors `SettingsImport`.
- Keep copy plain and literal (`Export`, `Import`, `Week + overdue`, scope tooltips, and `count_label` status lines) — no em dashes or marketing words.

### 3. Timer designs
- Fix `error[E0004]` by adding `Focus::PlanExport` and `Focus::PlanImport` to the no-op arm in `route_main_keys` in `src/app.rs` — Plan routes handle both; Main ignores them.
- Persist `TimerDesign` enum with serde `snake_case` variants `segmented` (default), `hairline_arc`, `linear_scale`, and `editorial_rule` — readable, stable JSON keys.
- Add `timer_design: TimerDesign` to `Settings` with `#[serde(default)]` defaulting to `TimerDesign::Segmented` — existing state files load unchanged.
- Provide four distinct Braun/Swiss faces sharing palette tokens, phase colors, and exact `diameter` slot height: `Segmented ring`, `Hairline arc`, `Linear scale`, and `Editorial rule` — zero layout jump when switching.
- Place `Timer design` as its own hairline-separated section between `Motion` and `Alerts` in Settings — matches Tab order (`Back -> Theme -> Motion -> Timer design -> Sound`) with room for preview rows.
- Render Settings previews via `dial::preview_face` with a fixed synthetic Pomodoro snapshot (`7:28` elapsed, `17:32` remaining of `25:00`, `animated = false`) in `76 × 52` px preview boxes — real face painting without touching Main animation temp data.
- `Focus::SettingsTimerDesign` accepts `Left`/`Up` (previous), `Right`/`Down` (next), and `Enter`/`Space` (cycle next), wrapping across `TimerDesign::ALL`, with a 2 px `accent` ring around the picker frame and `Role::RadioButton` AccessKit semantics on each row.
- Keep Focus view and mini mode untouched — timer design selection is scoped to the Main console.

## Weekly Plan Format Spec

JSON file written by `src/transfer.rs` (default name `ammolite-plan-YYYY-MM-DD.json`, UTF-8):

```json
{
  "app": "ammolite",
  "kind": "weekly-plan",
  "version": 1,
  "week_start": "2026-12-21",
  "exported_at": 1798667186,
  "tasks": [
    {
      "bucket": "week",
      "title": "Draft launch notes",
      "due": "2026-12-22",
      "estimate_mins": 60,
      "tags": ["writing"],
      "done": false
    }
  ]
}
```

- **Envelope:** `app`, `kind` (`"weekly-plan"`), `version` (`1`), `week_start` (Monday `YYYY-MM-DD`), `exported_at` (unix seconds integer, `i64`), `tasks`.
- **Per-task fields:** `bucket` (`"week"` | `"overdue"`), `title`, `due` (required `YYYY-MM-DD`), `estimate_mins`, `tags`, `done`, plus optional `repeat`, `remind_mins`, `notes`, and `checklist` (omitted when unset or empty via `skip_serializing_if`).
- **Excluded fields:** `logged_secs`, `pomodoros`, `reminded_for`, `snoozed_until`.
- **Scope:** displayed week (open + done) plus open Overdue. Excludes Unscheduled and archived tasks. Empty export writes `"tasks": []`. No Markdown export.
- **Validation & merge:** `bucket: "overdue"` rejects `done: true` and dates inside `[week_start, week_start + 6]`. Refuses overwriting live `state.json`. Import requires idle timer (`"Stop the timer before importing."`). Deduplicates by exact `(title, due, estimate_mins)` against existing non-archived tasks and earlier items in the file. Clone-merge-save-swap skips disk write when `added == 0`. Sets `created_at = now` and `done_at = done.then_some(now)`. Reports added/skipped counts via `App.plan_status` under the Plan header. Jumps `plan_week_offset` (`-520..=520`) to the imported week, keeps `Focus::PlanImport` focused, and seeds `selected` only if `None`.

## Focus Placement and Nav

- Top strip has four tabs: `Main`, `Plan`, `Stats`, `Settings`. `active_nav_index` maps Settings to `3` and Focus view hides the strip.
- Main console `context_line` places the task title left and the `Focus view` text button right (44 px target, `p.ink_muted`, hover underline, 2 px `p.accent` inside ring when `Focus::FocusView`, single-line centered / multi-line top-aligned 8 px down).
- Main focus cycle: `... -> Primary -> Secondary (active only) -> FocusView -> Main -> Plan -> Stats -> Settings`.
- Plan focus cycle: `Previous week -> Today -> Next week -> PlanExport -> PlanImport (idle only) -> PlanRow -> Main -> Plan -> Stats -> Settings` (`F` shortcut stays).
- `close_focus_view` always returns to `View::Main` focusing `Focus::FocusView`, including when Focus was entered from Plan via `F`.

## Timer Design Set and Picker

| Variant | Label | Rendering |
| :--- | :--- | :--- |
| `segmented` (default) | `Segmented ring` | Existing 60-block circular ring |
| `hairline_arc` | `Hairline arc` | 60 engraved radial minute ticks around a continuous thin progress arc |
| `linear_scale` | `Linear scale` | Tabular mono clock above a graduated 60-block horizontal ledger bar |
| `editorial_rule` | `Editorial rule` | Oversized tabular mono numerals above a hairline rule with end caps and chunk/cue ticks |

All faces share the exact `diameter` slot height, palette tokens, and phase colors (`rest` on break). Countdown drains; Flowtime caps at 60 minutes with a 25-minute cue. Settings renders the `Timer design` section between `Motion` and `Alerts` with `76 × 52` px static previews from `dial::preview_face` (Pomodoro `7:28` elapsed, `17:32` remaining of `25:00`, `animated = false`). Focus view and mini mode are unchanged.

## Thresholds and Targets

- `STRIP_WIDTH_FOR_ONE_ROW`: `600.0` px (independent of content breakpoint).
- Content & Plan wide/narrow breakpoint: `780` px (`>= 780`: wide `< Today > | Export Import` header; `< 780`: dedicated 44 px action row with `Export Import` left and `Week + overdue` right).
- Minimum window size: `360 × 520` px (320 px inner content width with zero horizontal overflow).
- Interactive targets: at least `44 × 44` px (`Focus view`, `Export`, `Import`, nav tabs, Settings picker rows).

## Antislop Delivery-Gate Self-Check

| Check | Status | Notes |
| :--- | :--- | :--- |
| Automated tests & lint | PASS | 372 tests pass; `cargo clippy -D warnings` clean. |
| Palette, corners, motion | PASS | Palette tokens only, 2 px corners, hairlines, no cards/shadows/pills/gradients; static Settings previews. |
| Keyboard & AccessKit parity | PASS | Focus cycles updated; `Role::Button` on `Focus view`/`Export`/`Import`; `Role::RadioButton` on timer designs; 2 px `accent` rings. |
| Targets & narrow overflow | PASS | 44 px targets across new controls; Plan narrow action row fits 320 px content width. |
| Native file dialogs | PARTIAL | After installing zenity, Export dialog was exercised live under Xvfb and wrote a real file (`kind: "weekly-plan"`, `week_start: "2026-12-28"`, 6 tasks, unscheduled excluded). Import dialog opened live; file selection through the GTK dialog was not completed in automation, and merge behavior is unit-tested. |
| Theme matrix screenshots | PARTIAL | Token math and contrast invariants pass, but only one dark theme was screenshot-checked in this pass rather than all 124 themes. |
| Settings preview legibility | PARTIAL | `76 × 52` px previews faithfully run `dial::preview_face`, though numerals and hairlines are compact at that box size. |
