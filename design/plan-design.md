# Plan View: Design Decision Document

> Design read: Weekly day-level planning ledger for focused desktop workers, in Ammolite's warm-paper precision-instrument style, dial **ENERGY 2 / RHYTHM 2 / MOTION 2**.

Data model uses existing fields with no schema change: `task.due` (`YYYY-MM-DD`, Monday-first weeks), `task.estimate_mins`, and `settings.daily_goal_mins`. `archived` tasks are excluded. `Overdue` = open, not archived, `due < today` (outside displayed week). `Unscheduled` = open, not archived, `due.is_none()`. `Done` tasks stay visible in their due day, muted and struck through.

---

## 1. Composition and Exact Geometry

### Top strip (5 tabs, `STRIP_BREAKPOINT` raised `600 px -> 640 px`)
Nav order: `Main` (48) / `Plan` (44) / `Stats` (46) / `Focus` (50) / `Settings` (68) with `4 px` gaps = **`272 px`** nav group (each `44 px` tall, label galley + `12 px`, min `44 px`). Active tab gets a `2 px` bottom `accent` bar inset `6 px` horizontally from the button edges, `6 px` above the bottom hairline.
- **One-row (`>= 640 px`, height `44 px`)**: `20` pad + `14` brand + `7` gap + `~74` wordmark + `16` gap + `Focus today` + nav (`272`) + `8` gap + window btns (`132`) = `527 px` fixed without readout (`113 px` free at `640 px`). Existing `12 px` collision guard omits `Focus today` when it would touch nav.
- **Two-row (`< 640 px`, height `88 px`)**: Row 1 (`44 px`): brand + wordmark left, window btns right. Row 2 (`44 px`): `12 px` left/right pad (`336 px` inner at `360 px`), `Focus today` left, nav (`272 px`) right (`64 px` spare at `360 px`, zero overflow; `8 px` collision guard omits `Focus today`).

### Wide layout (`inner_w >= 780 px`, exempt from `560 px` cap)
Outer padding: `20 px` left/right, `18 px` top, `20 px` bottom. Scrollbar track hidden; scrolls vertically when columns or tray exceed height.
- **Plan header (`44 px` row, `12 px` bottom gap)**: left `Plan` + `12 px` gap + week label (`Week of Dec 28`, adds year if not current year); right `<` (`44×44`), `4 px`, `Today` (min `68×44`, `12 px` h-pad), `4 px`, `>` (`44×44`).
- **Overdue section** (rendered only when count `> 0`, `14 px` gap below to grid): `1 px line` frame, `2 px` radius, `surface` fill. Header `44 px` clickable fold (`12 px` h-pad, `10×10` shared hatch, `Overdue`, mono count, rotating chevron). When expanded (default open), rows sit in a hairline-ruled grid: `2 cols` (`780..959 px`, `24 px` gutter) or `3 cols` (`>= 960 px`, `28 px` gutter), `12 px` h-pad, `4 px` bottom pad.
- **7-column week grid**: `grid_w = viewport_w - 40.0`. Edges snapped via `x[i] = left + (grid_w * i / 7.0).round()` so seams are crisp `1 px` with zero doubled borders.
  - At **`780 px`**: `grid_w = 740 px` → cols `[106, 106, 105, 106, 106, 105, 106]`.
  - At **`1180 px`**: `grid_w = 1140 px` → cols `[163, 163, 163, 163, 163, 162, 163]`.
  - Column header heights: `12 px` top pad + `16 px` weekday + `26 px` date numeral + (`8 px` gap + `6 px` blocks + `5 px` gap when `goal > 0`) + `16 px` load line + (`14 px` unestimated line when `> 0`) + `10 px` bottom gap = **`88 px`** (`goal == 0`, no unest) to **`121 px`** (`goal > 0`, with unest).
  - Column minimum body height: `220 px` (so empty days hold open space calmly and form generous drop targets). Bottom of each column: pinned `+ Add` button (`44 px` tall, full column width minus `4 px` inset).
  - Day-column task row (`>= 44 px` tall, `1 px line` top divider except first row): checkbox hit slot `44 × 44` at `[col_left, col_left + 44]` with `15 × 15` visual square aligned at `(col_left + 10, row_top + 12)` (`12 px` pad at `>= 960 px`); title column `[col_left + 44, col_right - pad]` (`pad = 6` at `< 960 px`, `10` at `>= 960 px`), wrapping max 3 lines (`780..959`) or 2 lines (`>= 960`), followed by 1-line meta (`max_rows = 1`, break-anywhere ellipsis). When a wide day-column **open** row is selected, it reveals a `44 px` bottom `Details` text button row inside the selected frame.
- **Unscheduled tray** (`14 px` gap below grid, always rendered even when empty): `1 px line` frame, `2 px` radius. Header `44 px` (`14 px` h-pad): `Unscheduled` + `10 px` + mono count + quiet right-aligned hint (`Drag a task here to clear its date`) + `+ Add` button (`min 64 × 44` flush right). Body min height `64 px`. Non-empty rows use same `2-col` (`780..959`, `24 px` gutter, `~344 px` wide) / `3-col` (`>= 960`, `28 px` gutter, `~352 px` wide) grid as Overdue; full-width row height `>= 48 px` with `44 × 48` checkbox left and `44 × 48` details glyph right (matching `Main`).

### Narrow layout (`inner_w < 780 px`)
Outer padding `0 px` on pinned chrome, `20 px` h-pad inside day/fold sections (`16 px` at `< 390 px` for maximum title room).
- **Pinned top block (`108 px` total height, stays above scroll area, `1 px line` bottom hairline)**:
  - Row 1 (`44 px`): week header (`Week of Dec 28` left, `<` `44×44`, `Today` `min 60×44`, `>` `44×44` right; at `360 px` label drops `"Week of "` to `"Dec 28"` if width collides, keeping `8 px` clearance).
  - Row 2 (`64 px`): 7-cell week strip, edges snapped `x[i] = (viewport_w * i / 7.0).round()`.
    - At **`360 px`**: `51.4 px`/cell (`51/52 px`), `5 px` h-pad (`41.4 px` inner); 6 mini blocks = `5.65 px` × `4 px`, `1.5 px` gap.
    - At **`430 px`**: `61.4 px`/cell (`61/62 px`), `6 px` h-pad (`49.4 px` inner); 6 mini blocks = `6.57 px` × `4 px`, `2.0 px` gap.
    - Cell contents vertically centered: `14 px` weekday 2-letter label (`Mo`..`Su`), `2 px` gap, `20 px` mono date numeral, `5 px` gap, `4 px` mini capacity row (or `4 × 4` dot when `goal == 0` and day has tasks). Every cell is `>= 51 × 64 px`.
- **Scrollable body**:
  - **7 stacked day sections** (Mon..Sun, separated by `1 px line` bottom rule): `12 px` top pad, `4 px` bottom pad. Section header `min 36 px` (`Thursday, Dec 31` left; load readout right; optional `+{n} unestimated` below on `< 400 px` when needed so nothing overflows). Rows `>= 48 px` (`44 × 48` checkbox left, `44 × 48` details list glyph right on open rows, matching `Main`). Each section ends with a full-width `44 px` `+ Add a task` button.
  - **Overdue fold** (`44 px` row, default open when non-empty, hidden when count `= 0`): `10 × 10` shared hatch + `Overdue` + mono count + rotating chevron. Rows match stacked day rows.
  - **Unscheduled fold** (`44 px` row, default **closed**, always visible): `Unscheduled` + mono count + rotating chevron. Expanded body includes rows plus a `44 px` `+ Add a task` button.

---

## 2. Typography

Uses embedded **Instrument Sans** (UI/prose) and **Spline Sans Mono** (standalone numeric readouts only). Sentence case everywhere; zero tracked uppercase.

| Element | Family | Size (px) | Weight | Color |
| :--- | :--- | ---: | :--- | :--- |
| View title `Plan` | Instrument Sans | 24 | SemiBold | `ink` |
| Week range (`Week of Dec 28`) | Instrument Sans | 12.5 | Medium | `ink_muted` |
| Week nav `<`, `Today`, `>` | Instrument Sans | 13.5 | SemiBold | `ink` |
| Wide weekday (`Monday`, `Thursday · Today`) | Instrument Sans | 12.5 | SemiBold | `ink_muted` (`accent` today) |
| Wide date numeral | Spline Sans Mono | 22 | SemiBold | `ink` (`ink_muted` past) |
| Narrow strip weekday (`Mo`..`Su`) | Instrument Sans | 11.5 | SemiBold | `ink_muted` (`accent` today) |
| Narrow strip date numeral | Spline Sans Mono | 16 | SemiBold | `ink` (`ink_muted` past) |
| Narrow section heading (`Thursday, Dec 31`) | Instrument Sans | 16 | SemiBold | `ink` (`accent` today) |
| Load durations (`3h 15m`, `4h`, `30m`) | Spline Sans Mono | 11.5 | Medium | `ink` / `ink_muted` (`accent` over) |
| Load prose (` / `, `over`, `unestimated`) | Instrument Sans | 11.5 | Medium | `ink_muted` (`accent` for `over`) |
| Task title (wide column) | Instrument Sans | 13.5 | Medium | `ink` (`ink_muted` done) |
| Task title (narrow / tray / overdue) | Instrument Sans | 15 | Medium | `ink` (`ink_muted` done) |
| Task meta tags / `no est` / `overdue Dec 29` | Instrument Sans | 11.5 (wide) / 12.5 (full) | Medium | `ink_muted` (`ink` overdue/today) |
| Task meta estimate (`1h 30m`) | Spline Sans Mono | 11.5 (wide) / 12.5 (full) | Medium | `ink_muted` |
| Fold label (`Overdue`, `Unscheduled`) | Instrument Sans | 14 | SemiBold | `ink` (`ink_muted` hover→`ink`) |
| Fold / tray counts | Spline Sans Mono | 12.5 | Medium | `ink_muted` |
| `+ Add`, `+ Add a task`, `Details` | Instrument Sans | 13.5 | SemiBold | `ink_muted` (hover `ink`) |
| Inline composer text / hint | Instrument Sans | 14 (wide) / 15 (full) | Medium | `ink` / `ink_muted` |
| Empty state text | Instrument Sans | 12.5 | Medium | `ink_muted` |

---

## 3. Color and Token Mapping

Palette tokens only (`bg`, `surface`, `ink`, `ink_muted`, `line`, `accent`, `on_accent`, `rest`, `on_rest`, `danger`). Zero hex, zero pure white/black, zero alpha tints, zero shadows. All 124 palettes maintain AA contrast.

- **Normal day column / section / tray**: `bg` fill, `1 px line` rules, `ink` text.
- **Today column / strip cell**: `surface` fill, `2 px` inset top `accent` bar, `accent` weekday label (`Today`), `ink` date numeral. (Narrow section header uses `accent` heading text + `2 px` inset left? No, no colored left stripes: `2 px` top hairline in `accent` above the section.)
- **Past day**: `bg` fill (no tint, keeping contrast guaranteed across all 124 themes), `ink_muted` weekday/date/load text.
- **Overdue section**: `surface` fill, `1 px line` frame, shared `ink_muted` diagonal hatch (`5 px` spacing on `line` base), `ink` heading & overdue date meta. (`danger` stays reserved for errors and Delete hover per `DESIGN.md`.)
- **Selected row**: `surface` fill (`bg` when sitting inside a `surface` Today column so it stays distinct) + `1 px line` border, `2 px` radius.
- **Hovered row / control**: `surface` fill (`bg` inside Today) + `1 px ink_muted` border (animated over `FAST`).
- **Timed (bound) task marker**: `7 × 7` square `accent` fill inline before the task title (never on merely selected tasks).
- **Done row**: checkbox `accent` fill with `on_accent` checkmark; title `ink_muted` with strikethrough; meta stays unstruck.
- **Over capacity**: rightmost `over_blocks` filled `accent` (`1 px accent` border); within-capacity filled blocks use `ink` on **all** days (including Today) so over-capacity always stands apart; load figure + `over` text use `accent`.
- **Drag source (original slot)**: title/meta muted to `ink_muted`, `1 px line` dashed/outline frame holding space.
- **Drag ghost (floating on `Order::Foreground`)**: `surface` fill, `1 px ink` border, `2 px` radius, no shadow, max `220 × 44 px`.
- **Valid drop target (hovered while dragging)**: `surface` fill (`bg` on Today) + `2 px accent` inset perimeter border.
- **Focus indicator (non-Main view)**: `2 px accent` ring around focused control.
- **Active nav tab (`Plan`)**: `2 px accent` bottom underline.

---

## 4. Capacity Blocks Math, `goal = 0`, and Unestimated Tasks

```
est_mins    = sum(t.estimate_mins.unwrap_or(0))  for non-archived tasks with due == day (open + done)
unest_count = count(t.estimate_mins.is_none())   for non-archived tasks with due == day (open + done)
goal_mins   = settings.daily_goal_mins
```

- **`goal_mins > 0` (12 blocks wide/section, 6 blocks mini strip)**:
  - `est_mins == 0`: `filled = 0`, `over_blocks = 0`.
  - `0 < est_mins <= goal_mins`: half-up rounding with floor 1 so any planned task shows progress:
    `filled = ((est_mins * 12.0 / goal_mins) + 0.5).floor().clamp(1.0, 12.0)` (`ink` fill). Remaining `12 - filled` are `1 px line` outlines (`6 px` tall, `2 px` gap, `1 px` radius).
    *(Check vs 4h goal: 3h 30m→11, 2h→6, 3h 15m→10, 1h 30m→5, 45m→2, 5m→1.)*
  - `est_mins > goal_mins`: all 12 blocks filled; `over_mins = est_mins - goal_mins`;
    `over_blocks = ((over_mins * 12.0 / goal_mins) + 0.5).floor().clamp(1.0, 12.0)` (`accent` on indices `12 - over_blocks .. 12`, `ink` on `0 .. 12 - over_blocks`).
    *(Check vs 4h goal: 4h 30m → 30m over → 10 `ink` + 2 `accent`.)*
  - Mini strip (6 blocks): `mini_filled = if est_mins == 0 { 0 } else { (filled + 1) / 2 }`; `mini_over = if over_mins == 0 { 0 } else { ((over_blocks + 1) / 2).clamp(1, 6) }`.
  - Load readout: `{est} / {goal}` (`est` in `ink` mono, `/ {goal}` in `ink_muted`); when over, `{est} / {goal} · {over} over` (`est` and `{over} over` in `accent`).
- **`goal_mins == 0` (no fake capacity)**:
  - Omit the 12-block bar and 6-block strip meter completely.
  - Day header shows only `{est}` in `ink_muted` mono when `est_mins > 0` (omitted when `0`).
  - Narrow strip cell renders a single `4 × 4` `ink_muted` square dot centered below the date only when the day has `>= 1` non-archived task.
- **Tasks without estimates**:
  - Count `0` toward `est_mins` (never invent a default estimate).
  - Row meta shows `no est` (joined with ` · ` after tags when present).
  - Day header adds a quiet line `{unest_count} unestimated` (`ink_muted`, count mono) whenever `unest_count > 0`.

---

## 5. Interaction Model

- **Select**: clicking a row (outside checkbox/details) sets `selected_id` without disturbing `bound_task_id` or an active timer.
- **Checkbox**: toggles done (repeat tasks advance `due` strictly past today and reset occurrence counters identically to `Main`). **Locked while a timer is active** (matches `Main`; `enabled = !timer_running`).
- **Task details**: opened by `N` on any selected open row, double-clicking an open row title, clicking the `44 × 48` details list glyph on narrow/Overdue/Unscheduled rows (`>= 220 px` wide), or clicking the `44 px` `Details` bottom row on a selected open wide day-column row. Returns to `Plan` on `Back` / `Esc`.
- **Drag and drop** (custom pointer drag state; stays **enabled while a timer runs** since it only changes `due`):
  - **Sources**: any open or done task row in Overdue, week days, or Unscheduled.
  - **Threshold**: activates after `>= 6 px` pointer drag (so a quick tap on a checkbox toggles done, while dragging from anywhere on the row moves it). Cursor becomes `Grabbing`.
  - **Ghost**: follows pointer offset `(+12, +10)` on `Order::Foreground` (truncated title + estimate).
  - **Targets**: wide 7 day columns, wide Unscheduled tray, narrow 7 week-strip cells, narrow 7 day sections. `Overdue` is **not** a drop target.
  - **Commit**: sets `task.due = Some(target_day)` or `None` (Unscheduled). Clearing `due` to `None` also clears `remind_mins`, `reminded_for`, and `snoozed_until` (reminders require a due date). Saves once, selects the moved task. Dropping on source day or outside any target is a no-op.
  - **Cancel**: pressing `Escape` cancels drag immediately with zero mutation.
- **Inline composer** (per day + Unscheduled tray; stays **enabled while a timer runs**):
  - Clicking `+ Add` / `+ Add a task` opens a single-line `44 px` recessed `TextEdit` in that column/section (closes any other empty composer). Auto-focuses input.
  - Reuses existing parser (`#tag`, `t1.5h`, `@date`, `~repeat`, `!HH:MM`). Default `due` = that column's day (`None` for Unscheduled tray) unless an explicit `@date` token overrides it.
  - `Enter` adds (ignoring blank/tag-only input), clears input, keeps focus in that composer for rapid entry.
  - `Escape` closes the composer, clears draft, returns focus to that day's `+ Add`.
- **Week navigation**: `<` shifts `week_start` `-7 days`; `>` shifts `+7 days`; `Today` jumps to current Monday and scrolls Today into view (in narrow view, scrolls Today's section to top below the pinned strip).
- **Week-strip cell click (narrow)**: highlights that day and scrolls its stacked section cleanly beneath the pinned strip (`STANDARD` `0.18 s` ease-out under `Full`, instant under `Reduced`).
- **Folds & empty tray**:
  - Wide: `Overdue` default **open** when non-empty (hidden when 0); `Unscheduled` tray always visible (min body `64 px`) so clearing dates by drag is always discoverable.
  - Narrow: `Overdue` fold default **open** when non-empty (hidden when 0); `Unscheduled` fold default **closed** (always visible).

---

## 6. Keyboard Model

- **From Main neutral focus**: **`P`** opens Plan (free key; `A/F/M/T/N/D/E/S/B/1/2/3` stay unchanged).
- **Entry focus**: lands on `Today` button with visible `2 px accent` ring.
- **Tab cycle (`Tab` / `Shift+Tab`, wrapping)**:
  `<` → `Today` → `>` → *(narrow: strip cells Mo..Su)* → Overdue fold & visible rows (when count > 0) → for each day Mon..Sun: visible rows then `+ Add` (or active composer input) → Unscheduled fold (narrow) & `+ Add` & visible rows → top strip `Main` → `Plan` → `Stats` → `Focus` → `Settings`.
- **Escape order**: (1) cancel active drag → (2) close open composer & clear draft → (3) return to `Main` focusing `Plan` strip tab.
- **Shortcuts on Plan** (when no composer holds text focus):
  - `A`: open composer for focused row's day (or Today if none).
  - `D` / `Enter` / `Space` on focused row: toggle done (idle only).
  - `N` on focused open row: open Task details.
  - `Up` / `Down`: move selection across visible rows inside group (continuing across days at edge).
  - `Left` / `Right`: jump to adjacent day column (wide) or strip cell (narrow).
  - `[` / `]`: previous / next week.
  - **`Alt+Left` / `Alt+Right`**: reschedule focused task `-1 day` / `+1 day` (keyboard parity for drag-and-drop). **`Alt+0` / `Alt+Backspace`**: move focused task to Unscheduled.
  - `F` / `M` / `T`: Focus view / Mini mode / toggle theme (matching Main).

---

## 7. Empty States and Exact UI Copy

All strings sentence case, zero em dashes, zero buzzwords.
- Empty day column (wide) / section (narrow): `12 × 12` shared hatch tile + `Nothing planned.`
- Entire week empty (still shows 7 columns/sections so days stay droppable): one quiet line under Plan header right of week range (replacing nothing else): `No tasks planned this week.`
- Empty Unscheduled tray (wide): `12 × 12` shared hatch tile + `No unscheduled tasks.` + hint `Drag a task here to clear its date, or add one above.`
- Empty Unscheduled fold (narrow, expanded): `12 × 12` shared hatch tile + `No unscheduled tasks.`
- Non-empty tray header hint (wide, idle): `Drag a task onto a day to plan it`
- Tray header hint (wide, dragging a scheduled task): `Drop to move to Unscheduled`
- Buttons & labels: `Plan`, `Week of {Mon D}`, `Today`, `Overdue`, `Unscheduled`, `+ Add`, `+ Add a task`, `Details`, `no est`, `{n} unestimated`, `{est} / {goal}`, `{over} over`.
- Composer hint: `Add a task… #tag t1.5h`

---

## 8. Accessibility

- Every control registers role, label, and state via `Response::widget_info`:
  - Week nav: `Role::Button`, `Previous week`, `Go to today`, `Next week`.
  - Strip cells: `Role::Button`, `{Weekday} {Mon D}, {n} tasks, {est} planned` (plus `of {goal}` when set, `over by {over}` when over).
  - Day headers (AccessKit summary): `{Weekday} {Mon D}, {est} of {goal}` or `{est} planned` (`{n} unestimated` when `> 0`).
  - Task rows: `{title}, {tags}, {estimate or no estimate}, {due summary}, {done or open}` (`enabled` for checkbox reflects `!timer_running`); details controls labelled `Open notes and checklist for {title}`.
  - Folds: `Overdue ({n}), expanded/collapsed`, `Unscheduled ({n}), expanded/collapsed`.
  - Drop targets: no separate Tab stop; keyboard parity provided via `Alt+Left`/`Alt+Right`/`Alt+0` (`Backspace`).
- Focus rings (`2 px accent`) appear on all keyboard-focused Plan controls (unlike Main neutral cues), keeping `Tab` navigation unmistakably visible (R-32).
- Every interactive target is `>= 44 × 44 px` (strip cells `>= 51 × 64`, checkboxes `44 × 44` / `44 × 48`, `+ Add` `44 px` high, nav buttons `>= 44 × 44`, details buttons `44 px`).
- Motion uses only `FAST` (`0.12 s`), `PRESS` (`0.08 s`), `STANDARD` (`0.18 s`), `FADE` (`0.16 s`), and `SLOW` (`0.22 s`, view entry); `Reduced` makes all durations `0.0`. No state relies on color or motion alone.

---

## 9. Deviations from `design/plan-mockup.html`

- **Past-day background**: pure `bg` + `ink_muted` labels instead of translucent `rgba(216,208,194,.18)` — keeps all 124 themes strictly on Palette tokens with verified AA contrast.
- **Overdue styling and interactivity**: shared `ink_muted`/`line` hatch + `ink` label (not `danger` `#9B2C1F`) and interactive draggable rows (not a flat summary strip) — follows `DESIGN.md` (`danger` = errors/destructive hover only) and spec (drag out of Overdue).
- **Capacity block colors**: `ink` for within-capacity blocks on **all** days including Today, `accent` only for over-capacity tail blocks — mockup colored Today's normal blocks `accent`, masking over-capacity on Today.
- **Narrow week navigation and full week**: adds a `44 px` week-nav row above the pinned week strip and renders all 7 days (Overdue default open, Unscheduled default closed) — mockup omitted week nav and 5 of 7 days.
- **Empty tray and tray `+ Add`**: Unscheduled tray stays rendered when empty and includes a `+ Add` button — guarantees drop-target discoverability and date-free quick entry.
- **Accent square marker**: shown strictly on the **timed (bound)** task, not on the selected row — matches `DESIGN.md` and `Main`.
- **Wide selected-row `Details` & `goal = 0`**: reveals a `44 px` `Details` row on selected wide day-column open tasks and hides capacity bars when `goal = 0` — provides mouse access to Task details at `>= 44 px` and avoids fake capacity.
- **Strip breakpoint**: raised from `600 px` to `640 px` — accommodates 5 tabs without crowding at `600..639 px`.

---

## 10. Antislop Self-Check

- **R-02 (no em dashes)**: PASS, zero em dashes in UI copy or spec.
- **R-03 (mobile/narrow responsiveness)**: PASS, verified width math at `360 px` and `430 px` with zero horizontal overflow and `>= 44 px` targets.
- **R-17 / R-38 (real data only)**: PASS, all figures come from `task.due`, `estimate_mins`, and `daily_goal_mins`; `goal = 0` hides bars and unestimated tasks count `0` honestly.
- **R-24 / R-26 (no dead controls)**: PASS, `Plan` tab, week nav, folds, checkboxes, details affordances, inline composers, and drag targets all specify real behavior.
- **R-25 / R-34 (contrast across all 124 themes)**: PASS, Palette tokens only, zero translucent tints or hardcoded hex.
- **R-27 (empty/error/locked states)**: PASS, empty day, empty week, empty tray, `goal = 0`, and timer-running locked controls all specified.
- **R-32 (keyboard access & focus)**: PASS, full Tab order, `P` entry, Escape stack, visible `2 px accent` focus rings, and `Alt+Left/Right/0` keyboard rescheduling parity.
- **R-35 (build & click-through)**: DEFERRED (design step only; runs after code implementation).
- **Liveliness (`ENERGY 2 / RHYTHM 2 / MOTION 2`)**: PASS, one clear focal object (Today column on wide, Today section/strip on narrow), warm paper hairline ledger identity, disciplined single `accent`, shared hatch motif on set-aside/empty states only.
