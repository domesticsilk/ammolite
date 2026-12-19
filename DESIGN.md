# Ammolite: Design Direction

Name: **Ammolite** (chosen by the product owner). It appears in the window title, top-left wordmark, and data directory.

This file is the direction the anti-slop filter runs on top of. `antislop` (DURING mode) is the filter; this file provides the soul. The UI refresh direction (`MOTION 2`, Instrument Sans / Spline Sans Mono, the task composer, the Settings view, and borderless chrome) replaces the first-pass typography and window rules while keeping the warm paper palette, hairlines, and one-focal-dial composition. The tags/Stats/Focus round adds plain-text row tags, a hybrid Stats view, an in-window Focus view, and `Stats` / `Focus` / `Settings` strip navigation. The owner override of 2026-12-19 sets the two big timer clocks in Sora SemiBold laid out in fixed-width digit cells, and adds weekly task towers plus a past-year focus heatmap to Stats; Spline Sans Mono stays on the other numeric readouts.

## Brief constraint (one sentence)

A quiet, tactile desktop focus instrument and task ledger for people who work in deep blocks: it should feel like a precision desk timer on warm paper, not a productivity dashboard.

**Semantic tension:** Swiss editorial clarity and instrument precision vs. warm, low-pressure calm.

## Dials

`Dial: ENERGY 2 / RHYTHM 2 / MOTION 2`

- **ENERGY 2**: confident and specific, never loud. One focal point per view (the dial on the timer, the big total in Stats, the clock in Focus view, the Settings title on Settings); everything else defers to it.
- **RHYTHM 2**: a stable two-column shell at wide sizes; the console changes character with timer state (idle, focus, break, paused) rather than changing layout. The mode track collapses while a timer is active, so the focus state gets quieter, not busier.
- **MOTION 2**: short, functional transitions only. State changes explain themselves with color, height, or opacity, and every transition has a reason in this file. No decorative entrance animations, no pulsing glows, no looping motion, no animated digit roll, no theme color crossfade.

### Authoritative motion constants

`src/motion.rs` owns the durations. No inline durations are allowed outside this set:

| Constant | Duration | Used for |
| :--- | ---: | :--- |
| `FAST` | 0.12 s | Hover color changes on buttons, rows, folds, text buttons, segments, checkboxes, stepper, composer, settings tracks, and window controls |
| `PRESS` | 0.08 s | Press color changes and the 1 px pressed content shift |
| `STANDARD` | 0.18 s | Mode track fade and collapse, and a newly filled or cleared dial block |
| `FADE` | 0.16 s | Done rows fading in when the Done fold opens |
| `SLOW` | 0.22 s | Dial phase color crossfade and Settings entry |

`Reduced` in Settings makes every custom duration zero (instant endpoints) and sets egui's `style.animation_time` to `0.0`, so built-in egui animations are instant too. Under `Full`, easing is cubic-out for expansion and fades and ease-in-out for color changes. Theme switching stays instant in both modes; colors never crossfade. Nothing loops in either mode, and the running timer keeps its existing 200 ms repaint.

## Visual references and translation

149 pins were curated from Pinterest via `pinterest-mcp` in six cross-disciplinary queries (architecture, Swiss print, Braun industrial design, material/clock still life, paper materiality, digital craft ≤ 17%). Contact sheets and `pins.json` live in `design/refs/`. Final working anchors:

| Anchor | Job | Extracted property (why it works) | Translation into Ammolite |
| :--- | :--- | :--- | :--- |
| #054 Braun circular dial with segmented orange arc | Instrument & control | The ring is made of discrete bold blocks with visible gaps, so progress reads as countable units, not a smooth gauge. One warm signal orange on a pale matte ground. | Timer dial is a ring of 60 discrete tick blocks. Pomodoro groups them into five chunks by wider boundary gaps with elapsed-minute labels; Flowtime carries only a break-cue marker at 25 and the hour at the top; Countdown drains from full with labels counting minutes left. Elapsed blocks fill in signal orange (focus) or moss (break) with a subtle tonal ramp toward the head dot on the leading edge; remaining blocks are hairline outlines. An inner hairline arc sweeps once per minute. No glow. |
| #069 Braun disc with yellow center key and engraved number arc | Materiality & controls | A tactile center button, engraved tick scale, warm matte plastic. Physical switches read as recessed tracks, not floating pills. | Mode selector and Settings segmented tracks are recessed tracks with 44 px cells; composer, buttons, and window controls share 6 px radii, while fields and ticks use 2 px. |
| #002 Warm shoji grid, amber light behind paper panels | Surface & mood | Paper panels are lit from behind; darkness outside frames warmth inside. Grid lines are thin and structural. | Light theme is warm paper (`#F2EDE4`) with cream surfaces (`#FAF7F0`) and hairline rules (`#D8D0C2`). Dark theme is a dim room (`#171512`). The orange dial is the single bright object. The shoji grid is not copied as a background; its calm, warm-dark contrast is. |
| #039 Swiss poster: oversized numerals, hairline grid, one red block | Editorial hierarchy | Display numerals carry the page; rules and small metadata organize without noise. | The clock digits are the largest type on screen, set in Sora SemiBold on fixed-width digit cells so the owner-selected clock face keeps stable digit widths; metadata readouts use Spline Sans Mono. Section labels are normal case (not tracked-out uppercase). Dividers are 1 px hairlines. No colored stripes, no decorative blocks. |
| #101 Sage linen notebook with debossed cover | Secondary color & rest | A muted, tactile green that reads as rest, not as "success". | Break phase color is moss (`#586B54` light / `#8FA487` dark). Used only on the break arc, the break label, the break state cue, and the Flowtime break-due prompt. |
| #121/122 Warm paper and soft natural light | Ground & restraint | Nothing is pure white; light is warm and even. | No pure `#FFFFFF` or `#000000` anywhere. Light mode is the default; dark mode keeps the same warm cast. |

**Three non-UI disciplines combined:** industrial hardware (Braun dial + recessed switch), Swiss editorial print (hierarchy + hairline ledger), material photography (warm paper, dim-room dark mode).

**Studio coherence test:** A photographer, typographer, and frontend engineer reading only the table above would produce the same warm-paper, hairline, tabular-numeral, single-orange-object universe.

## Palette tokens

Neutrals do not count toward the palette; the palette is two core colors + one accent.

| Token | Light | Dark | Role |
| :--- | :--- | :--- | :--- |
| `bg` | `#F2EDE4` | `#171512` | Window ground (warm paper / dim room) |
| `surface` | `#FAF7F0` | `#211E19` | Inputs, selected row, raised panels, window hover fill |
| `ink` | `#1E1C18` | `#F2ECDF` | Primary text, timer digits, window glyphs |
| `ink_muted` | `#6B6558` | `#A79E8E` | Metadata, secondary labels, hover borders (≥4.5:1 on bg and surface) |
| `line` | `#D8D0C2` | `#35302A` | 1 px hairline rules, unfilled dial blocks, input borders |
| `accent` | `#C94518` | `#E26A36` | Signal orange: focus arc, primary button, active mode, Add button, break-due cue |
| `on_accent` | `#FFF9F0` | `#171512` | Text and glyphs on accent or danger fills (contrast verified ≥4.5:1) |
| `rest` | `#586B54` | `#8FA487` | Moss: break arc, break label, break state |
| `on_rest` | `#F7F5EE` | `#171512` | Text on rest fill |
| `danger` | `#9B2C1F` | `#F08578` | Destructive hover (delete task, Close window hover), read errors |

Reason for each: `bg`/`surface`/`ink` come from warm paper (#121) and dim-room dark (#002); `accent` and `rest` from the Braun dial (#054) and sage notebook (#101); `line` exists so structure never relies on shadows. No shadows at all in the UI; elevation is shown by surface tone and hairlines. No gradients, no glows, no glass, no transparency, no rounded window corners.

Contrast check at implementation time: every text pairing must hit ≥4.5:1 (normal) or ≥3:1 (large or non-text indicators). Light `on_accent` on `#C94518` measures 4.61:1; if it is adjusted, only darker is allowed. Window glyphs keep ≥3:1 through sampled hover and press interpolations in both themes, and Close hover measures 7.23:1 in both themes.

## Typography

Three open families, all under the SIL Open Font License 1.1, embedded in the binary from `assets/fonts/` with their license files (`OFL-InstrumentSans.txt`, `OFL-SplineSansMono.txt`, `OFL-Sora.txt`):

- **Instrument Sans** (UI): static instances Regular 400, Medium 500, SemiBold 600, Bold 700, instanced at width 100 from the upstream variable font. It carries the wordmark, task titles, labels, prose, buttons, and hints with a clean contemporary grotesque voice that suits warm paper better than a default system stack.
- **Spline Sans Mono** (instrument numerals): static instances Medium 500, SemiBold 600, Bold 700 from the upstream variable font. It is reserved for standalone numeric readouts outside the big clocks so digits stay fixed-width in time metadata and stats readouts.
- **Sora** (timer clocks): static SemiBold 600 instance (no variable axis), used only for the Main dial clock and the Focus view big clock. After reviewing the first verified branch, the owner picked Sora SemiBold from a second OFL contact sheet. Sora's digits are proportional (`1` is narrower than `4`), so `widgets::TabularClock` lays out each glyph in a fixed cell sized to the widest digit 0 through 9, and the colon at its natural width, and the auto-shrink fit measures that same tabular width. The result ticks without horizontal jitter while keeping the Sora face. No reserved font name is declared in its license.

The earlier Archivo font and the prior clock font, with their license files, were removed (the clock font with the Sora replacement in the Sora/towers/heatmap round).

| Role | Face | Size | Weight | Color |
| :--- | :--- | ---: | :--- | :--- |
| Wordmark | Instrument Sans | 17 | SemiBold | ink |
| Dial clock | Sora | 72 start, auto-shrinks to fit (min 20), fixed-width digit cells | SemiBold | ink |
| Focus clock | Sora | 112 start, auto-shrinks to fit column (min 36), fixed-width digit cells | SemiBold | ink |
| Console task title | Instrument Sans | 22 | SemiBold | ink |
| Settings / Stats page title | Instrument Sans | 24 | SemiBold | ink |
| Section heading (`Tasks`, `Tags`, settings sections) | Instrument Sans | 16 | SemiBold | ink |
| Task title, row edit | Instrument Sans | 15 | Medium | ink |
| Stats tag row label | Instrument Sans | 15 | Medium | ink (`Untagged` bucket muted) |
| Task row tag line | Instrument Sans | 12.5 | Medium | ink_muted |
| Composer text and hint | Instrument Sans | 15 | Medium | ink / ink_muted |
| Row label, settings row label | Instrument Sans | 15 | Medium | ink |
| Mode segment, segmented settings, Stats range | Instrument Sans | 13.5 | SemiBold active, Medium inactive | per state |
| Focus state line | Instrument Sans | 13 | Medium | ink_muted / rest |
| Button label, text button, top-strip nav | Instrument Sans | 14 | SemiBold | per state (strip nav `ink`) |
| Metadata, hints, descriptions, Stats labels and notes, Focus bound task | Instrument Sans | 12.5 | Medium | ink_muted / rest |
| Shortcut legend, footer hint | Instrument Sans | 12 | Medium | ink_muted |
| Stats big total | Spline Sans Mono | 36 start, auto-shrinks to fit (min 24) | SemiBold | ink |
| Logged task time, tag durations, Focus today duration | Spline Sans Mono | 12.5 | Medium | ink_muted |
| 7-day day numbers | Spline Sans Mono | 12 | Medium | ink_muted (today ink) |
| Countdown value (`25 min`) | Spline Sans Mono | 14 | SemiBold | ink when idle, ink_muted when active |
| Save path | Spline Sans Mono | 12.5 | Medium | ink |

Rules: no uppercase tracked labels; sentence case everywhere except short proper names. Mono applies only to standalone numeric readouts outside the big clocks: the Stats big total, tag durations, 7-day day numbers, task logged time, the duration in `Focus today`, the whole countdown value, and the save path. Tag text stays in Instrument Sans even when it contains digits. Prose lines that happen to contain numbers (`1 of 4 work sessions · next long break 15m`, Flowtime hints, `You have been at it 25m.`, session counts, Stats notes) stay entirely in Instrument Sans, which avoids mixed-font sentences and keeps widths predictable. Clock digits never animate or roll; the tabular cells keep each tick from shifting horizontally.

## Composition and window chrome

Window: **phone-like portrait by default, 430×760**, minimum 360×520, freely resizable, borderless (`with_decorations(false)`). The window stays square and opaque at the OS edge; there is no custom OS shadow, transparency, or rounded frame.

### Title strip (in-app chrome)

- Height 88 px below 600 px width: row 1 is a 44 px title bar with the wordmark on the left and the Minimize, Maximize/Restore, and Close buttons flush right; row 2 is a 44 px utility row with `Focus today` on the left and the `Stats`, `Focus`, `Settings` nav group at the right inset.
- Height 44 px at 600 px width and above: wordmark, 16 px gap, `Focus today`, and the `Stats`, `Focus`, `Settings` nav group near the right before the same three window buttons.
- Nav buttons use the shared text-button treatment (Instrument Sans 14 SemiBold `ink`, 44 px tall, width = label galley + 12 px, min 44 px, hover underline) in the order `Stats`, `Focus`, `Settings`, with 4 px gaps between them and 8 px from the nav group to the window buttons. At 600 px their widths are about 48, 50, and 68 px.
- `Focus today` collision guards: on two rows the readout is omitted for a frame if its right edge plus 8 px would meet the nav group; on one row the guard is 12 px. Typical values fit even at 360 px and 600 px.
- A 1 px bottom hairline stays. The 600 px strip threshold is independent of the 780 px content breakpoint.
- `Focus today` uses the muted sans label plus a Spline Sans Mono duration.
- Drag area: every part of the strip except the three nav buttons and window buttons, including wordmark and `Focus today` text. Dragging sends `ViewportCommand::StartDrag`; double-clicking toggles `ViewportCommand::Maximized`. Cursor stays default. Clicking the strip still clears focus like any background click.
- Window buttons: three 44×44 targets, flush right, square corners. Glyphs are painted marks (10 px horizontal line for Minimize, 10 px square outline for Maximize and overlapping squares for Restore, 1.5 px diagonal cross for Close). Rest and hover: `ink` glyph with hover fill `surface`; Close hover fills `danger` with `on_accent` glyph; pressed state mixes toward `ink` and shifts glyph 1 px down. Each reports `Role::Button` with label `Minimize`, `Maximize` / `Restore`, or `Close window` and is pointer/AccessKit only, not in the Tab ring. A pointing-hand cursor appears on hover.
- Resize edges: 5 px invisible strips on every edge and 10 px corner squares, placed above content so they win pointer hits, with matching resize cursors; pressing sends `ViewportCommand::BeginResize`. Disabled while maximized. No visible grip is added.

### Content layout

Below 780 px inner width (including the default) the layout is a single scrollable column with the focus console on top and the task ledger below. At 780 px and wider it becomes a two-column layout: ledger left 42%, console right 58%, 28 px gutter. The non-Main views (Settings, Stats, Focus view) replace the central content with a single column capped at 560 px and centered at or above 780 px, and full width below it. Controls are at least 44 px in both dimensions, including row delete targets. Scroll areas hide their scrollbar tracks and reserve no visible gutter; content fills the full column width and scrolls with the wheel, touchpad, or keyboard focus reveal.

```
NARROW (default, 430)                   WIDE (desktop, resized)
+----------------------------------+    +--------------------------------------------------------------+
| Ammolite          -  []  x       |    | Ammolite  Focus today 12m  Stats Focus Settings  -  []  x    |
| Focus today 12m                  |    +--------------------------------------------------------------+
| Stats  Focus  Settings           |    +--------------------------------------------------------------+
+----------------------------------+    | Tasks                 3 open | (task title being focused)    |
+----------------------------------+    | [ + Add a task… #tag t1.5h  Add ]  |      .---------.              |
| (task title being focused)       |    | ( ) Draft launch notes 18m x |    / 25:00 dial \             |
|       .---------.                |    | ( ) Reply to Sami      12m x |    \             /            |
|     / 25:00 dial \               |    |                               |      '---------'             |
|     \             /              |    | Done (2)                     |  [Pomodoro|Flow|Countdown]    |
|       '---------'                |    |   [x] Old task          12m x |    ( Start )   ( Stop )      |
|   [Pomodoro|Flow|Countdown]      |    +--------------------------------------------------------------+
|   1 of 4 work sessions ...       |    +--------------------------------------------------------------+
|     ( Start )   ( Stop )         |    | [ + Add a task… #tag t1.5h  Add ]                                  |
+----------------------------------+    | ( ) Draft launch notes 18m x                                 |
+----------------------------------+    | ( ) Reply to Sami      12m x                                 |
| Tasks                 3 open     |    | Done (2)                                                     |
| [ + Add a task… #tag t1.5h  Add ]      |    +--------------------------------------------------------------+
| ( ) Draft launch notes 18m x     |
| ( ) Reply to Sami      12m x     |
| Done (2)                         |
+----------------------------------+
```

Decisions and reasons:
- **Two columns, no sidebar.** The core has only two jobs: choose a task, run the timer. Settings, Stats, and Focus view are in-window views, not a third column or a modal.
- **Console holds the only focal point.** The dial is the largest object; the task title above it ties the session to a task. In Settings and Stats the title and section rhythm carry the hierarchy; in Focus view the clock is the single focal point.
- **Ledger is a list of hairline rows, not cards.** Each row is checkbox, title (plus a second plain-text tag line when tags exist), logged time right-aligned in Spline Sans Mono, and a delete affordance. No per-row cards, no shadows, no colored stripes, no tag pills.
- **Selected task row** gets `surface` fill and a 1 px `line` border; the row being timed carries a small orange square marker before the title.
- **Done tasks** fold under a `Done (n)` toggle; completed rows are muted with strikethrough and fade in over 160 ms when opened. Delete (`×`, danger on hover) appears on row hover or focus and is always reachable by keyboard.
- **State is carried by the dial and one line of text**, not by banners. Idle: unfilled hairline ticks, digits at the ready duration, `Select a task to begin` hint if none selected. Focus running: orange blocks fill as time elapses, chunk labels turn moss as boundaries pass, and the line under the clock counts to the next boundary (`7:28 done · next 10 in 2:32`). Paused: the filled part stays orange, the state line reads `Paused`, primary reads `Resume`. Break: arc and label switch to moss. Flowtime counts up with 60 blocks = 60 minutes; after 25 minutes a moss `Break is due` line and `Take a break` text button appear. Countdown has the stepper (`− 25 min +`, 5-minute steps, 5 to 180 range) under the mode track when idle.
- **Icons**: none from icon libraries. Checkbox, plus, delete ×, window glyphs, disclosure triangle, and the minimizer mark are drawn geometric marks or text labels.

## Quick-add composer

The old plain input is replaced by a task composer at the top of the ledger under the `Tasks` heading:

- Full-width 48 px track, radius 6, `surface` fill, 1 px `line` border that animates toward `ink_muted` on hover over 120 ms.
- Left 44 px hit area paints a plus mark (two 1.5 px strokes, 12 px long, `ink_muted` shifting to `ink` on hover). Clicking it commits any pending inline edit and focuses the field.
- Center: borderless `TextEdit::singleline` with hint `Add a task… #tag t1.5h` at 15 px Medium `ink_muted` and typed text at 15 px Medium `ink`, vertically centered with the caret and selection. Selection uses `accent`. The field stays enabled while a timer is active.
- Right: inline `Add` button, 64×44 px, inset 2 px, radius 4. Disabled when trimmed input has no parsed title: `surface` fill, `line` border, `ink_muted` text, no pointing cursor. Enabled when a parsed title exists: `accent` fill, `on_accent` text, same hover/pressed mixes as the primary button, and a 1 px pressed label shift.
- Behavior: Enter and clicking Add share the same add path: trim, ignore blank, parse tags, cap the title at 120 characters after removing tag words, clear, keep focus in the field for the next entry. Escape clears and leaves focus. Clicking the field commits any pending row edit first.
- Accessibility: the field is the Tab stop; `Focus::Add` paints the 2 px `accent` ring around the whole track. Add registers `Role::Button`, label `Add task`, and its enabled state for AccessKit and pointer users, and is not a separate Tab stop.

## Task tags

- Inline syntax: whitespace-delimited words that start with `#`, followed by a Unicode alphanumeric first character and then only Unicode alphanumeric, `-`, or `_`. Bare `#`, `#-tag`, `C#`, `#work,`, and words containing `#` inside stay in the title. Shared parser in `src/tags.rs` serves both composer add and inline edit commit.
- Normalization: drop `#`, lowercase with Unicode `to_lowercase()`, keep at most 24 chars, dedupe in first-occurrence order, cap at 5 unique tags (`MAX_TAGS`). Extra tag words are removed from the title and dropped. Title words rejoin with single spaces and trim, then cap at 120 chars. Tag-only input has an empty parsed title and is not addable; inline edit ignores it and keeps old title and tags.
- Inline edit opens composed as title plus stored tags (`Write spec #work #deep`). Commit parses and updates title and tags together, saving once when anything changed. Cancel keeps both. Inline edit is locked while a timer is active.
- Row display: when a task has tags, the 48 px row stacks the title line above a single muted 12.5 px `#tag #tag` line, truncated to the row width. Tags are plain text, never pills or colored chips. Done rows keep muted struck title with unstruck muted tags. Row checkbox, logged time, bound marker, delete target, selected fill geometry does not change. The right-hand readout shows the estimate as `est 1h 30m`, or `logged / estimate` once time is logged.
- `#untagged` is an ordinary tag separate from the Stats `Untagged` bucket.

## Stats view

Stats is an in-window view using the same shell as Settings: top strip and banners stay, central content is replaced by a single ruled column capped at 560 px (full width below 780 px), with the standard hidden-scrollbar scroll area and 220 ms entry slide/fade from the right (instant under Reduced).

- Header: `Stats` title 24 px SemiBold left, `Back` text button (44 px target) right, hairline below.
- Range track: recessed 48 px three-segment track (`Today`, `7 days`, `All time`), same segment language as the mode track, active segment in `ink` with `background` text, 44 px cells. Range is transient (`App.stats_range`), default `Today`, not persisted. Focus ring around the track when focused.
- General block: label `Focus time` 12.5 px, big Spline Sans Mono SemiBold total 36 px auto-shrinking to fit the column (min 24 px) showing `fmt_total(sum general_secs)` from `day_log`, and session count `{n} session` / `{n} sessions` in muted 12.5 px. This total is the view's single focal point.
- 7-day mini row: caption `Last 7 days`, then seven equal columns (about 44 px at the 360 px minimum) each with a thin vertical bar sitting on a 1 px `line` baseline and a Spline Sans Mono day-of-month number below. Bar heights scale linearly from 4 px to 28 px against the largest value in the seven days ending today; zero days show only the baseline. Bars are `ink_muted`, today's bar and day number are `ink`. Reads `day_log` so legacy time appears here. Hover text and AccessKit label `YYYY-MM-DD · <duration>`; not interactive and not in the Tab ring.
- **Weekly towers** (`Weekly towers` label 12.5 px Medium `ink_muted`, then a 132 px plot on a 1 px `line` baseline): seven columns for the last 7 local days, each day's sessions stacked by task display label with an `Older focus` remainder on top for uncovered `day_log` seconds. Tower width is `(slot * 0.62).clamp(28, 46)` px, centered in each slot; non-zero tower height is `max(3, round(132 * day_total / max))` px, and `stack_heights` apportions exact integer pixels by cumulative fractions with at least 1 px per positive segment when the tower allows. Task segments use a 6-color token cycle in weekly-total order (ties by label): `accent`/`on_accent`, `rest`/`on_rest`, `ink`/`bg`, `ink_muted`/`bg`, `accent` blended 50% toward `rest`/`bg`, and `rest` blended 50% toward `ink`/`bg`; the cycle repeats after 6 labels. `No task` (untagged sessions) and `Deleted task` (missing task ids merged) are first-class labels in that order. `Older focus` fill is `line` with 1 px `ink_muted` diagonal hatch lines at 5 px spacing clipped to the segment, text `ink`. Inline labels are durations only (`timer::fmt_total`) in Spline Sans Mono Medium 10.5 with the segment's paired text color, centered in the segment, drawn only when segment height is at least 13 px and the galley width fits the tower width minus 4 px. No task names or breakdown table appear. Day numbers below the baseline use mono Medium 12 (today `ink`, others `ink_muted`). Legend below wraps items in color order then `Older focus` last: 10 x 10 px radius-2 swatch (hatched for `Older focus`), title in Instrument Sans Medium 12.5 `ink` truncated at 24 chars with `…`, weekly total in mono Medium 11.5 `ink_muted`; 8 px horizontal and 6 px vertical gaps. Hover and AccessKit per column expose `YYYY-MM-DD · <duration>` plus `{label} {duration}` per segment. An all-zero week shows `No focus time in the last 7 days.` and no legend.
- **Past year** (`Past year` label left and `{total} · {n} active day(s)` right in 12.5 px Medium `ink_muted`): 53 Monday-first week columns ending with the current week; cells after today are absent. Grid cells `(grid_width - gap * 52) / 53` px with radius 2; `gap` is 2 px at content width 480 px and wider, 1 px below; weekday labels `Mon` / `Wed` / `Fri` in 9.5 px Medium `ink_muted` right-aligned 6 px before the grid when content width is at least 360 px (a 30 px label column), and hidden below that. Month labels are 10 px Medium `ink_muted` above the grid, one per month transition, nudged right by at least 3 px when they would touch and dropped if they cannot fit inside the grid. Each present day reads `day_log` seconds and maps to five fills: zero is `line`; nonzero cells scale against the year's maximum at ratios up to 0.25, 0.50, 0.75, and above, filled with `bg.lerp_to_gamma(accent, t)` for t = 0.28, 0.50, 0.74, and 1.0 (`accent`). One hover-only interactive rect covers the grid; hovering a cell draws `YYYY-MM-DD · <duration>` right-aligned in mono Medium 11 `ink` at the lower right below the grid. The caption below shows `Less`, five 8 x 8 px level swatches, and `More` in 11 px Medium `ink_muted`. AccessKit exposes one label `Past year focus heatmap, {n} active day(s), {total} total`. The heatmap always covers the trailing 53 weeks, independent of the Stats range tabs.
- Tag breakdown: hairline then `Tags` heading 16 px SemiBold, 36 px rows with a bottom hairline, label left (`#tag` in `ink`, `Untagged` in `ink_muted`), duration right in Spline Sans Mono 12.5 px muted. Rows sort by seconds descending then label ascending, with `Untagged` after tagged rows on a tie. Each session is bucketed by its tag snapshot: empty snapshot goes to `Untagged`, each tag in a multi-tag snapshot gets the full session seconds, so rows can sum to more than the general total. The overlap note appears whenever any session in range has more than one tag.
- Notes in muted 12.5 px: `No tag rows in this range yet.` when the breakdown is empty; `Sessions with more than one tag count under each tag, so the rows can add up to more than the total.` on overlap; `Older focus time stays in the total and has no tag rows.` when `day_log` general seconds in range exceed recorded session seconds in range. Notes can appear together. Legacy-only state shows the general total, `0 sessions`, the empty line, and the legacy note.
- Footer: `Esc returns to the timer.` in 12 px muted text. Whole view scrolls when short.
- Focus and keys: entry focuses `Back`; cycle `Back` -> range track -> wrap; Shift+Tab reverses. Left/Right select previous/next range with wrap; Enter/Space advance range with wrap; clicking a segment selects it; clicking empty background clears focus. `Esc` or `Back` closes Stats and returns focus to the top-strip `Stats` button. Global timer and task shortcuts are inactive in Stats. Opening Stats commits any pending inline edit; clicking `Stats` while Stats is open refocuses `Back` and reveals it.
- Pure aggregation lives in `src/stats.rs`: range day-key sets from local dates, `day_log` general seconds, session count and seconds, legacy seconds, tag bucket breakdown, overlap flag, last-seven-days entries, weekly task towers with label merging and `Older focus` remainder, exact-pixel stack heights, and the trailing 53-week Monday-first heatmap with month labels and quarter-level scaling.

## Focus view

Focus view (`View::FocusMode`) is an in-window timer presentation using the same view shell and 560 px centered column. It keeps the top strip and banners, and shows one dominant clock with only the controls needed to run it.

- Big clock: Sora SemiBold starting at 112 px and auto-shrinking to fit the column width, minimum 36 px, `ink`, with each digit centered in a fixed-width tabular cell. Shows the same value as the Main dial clock (Flowtime focus elapsed, otherwise remaining phase time, ready duration while idle). AccessKit label combines clock text and state line. No animation or digit roll.
- State line beneath the clock in Instrument Sans Medium 13 px: completion notice when present (`Work finished. Break started.`, `Break over.`, `Countdown finished.`) in `ink_muted`; else `Paused`; else moss `Break is due` while running and Flowtime break due; else moss `Break` during a break; else `{Mode} · Focus` running; else `{Mode} · Ready` idle. Flowtime break-due cue uses moss `rest`.
- Bound task line only while active (`status != Idle`): bound task title in muted 12.5 px, single-line truncated, omitted if missing.
- Flowtime due prompt above the controls only when Flowtime focus is running and break due: `You have been at it 25m.` in moss plus moss `Take a break` text button with a 44 px target. It logs the session and starts the 5 minute break.
- Controls row centered with 12 px gap: primary `Start` / `Pause` / `Resume` (accent when enabled, disabled with tooltip `Select a task first` when no selected open task) and secondary `Stop` for focus phases or `Skip break` during a break while active. Same actions and enabled rules as the Main console; Stop and Skip break log only when credited focus seconds exist.
- Idle-only task picker: heading `Choose a task` in muted 12.5 px, then open tasks in ledger order as quiet 44 px rows with hairline separators, title only (no checkbox, time, or delete). Selected row uses `surface` fill and 1 px `line`, plus 2 px accent ring when the picker is focused. Clicking a row or pressing Enter on a focused row selects the task and starts the timer. Empty state shows `No open tasks. Add one in the timer view.` and Start stays disabled. The picker is absent from layout, focus, pointer, and AccessKit while Running or Paused.
- Footer: `Esc returns to the timer.` in muted 12 px. The view scrolls when needed at minimum size.
- Entry and exit: `F` from Main neutral focus, or the top-strip `Focus` button from any view, opens Focus view and commits pending edits. Initial focus is the task picker when idle with open tasks and no valid selection, otherwise primary. While active focus stays on primary or secondary. `Esc` closes to Main focusing the top-strip `Focus` button. Clicking `Focus` while Focus view is open re-runs the default focus and reveal. The timer keeps running and saving in every view.
- Focus cycle (visual order, wrapping): idle with open tasks `FocusModeTask` -> `FocusModePrimary`; idle with no open tasks `FocusModePrimary`; active `FocusModePrimary` -> `FocusModeSecondary`; plus `FocusModeBreak` immediately before primary when the Flowtime due prompt is visible. Shift+Tab reverses. Picker keys: Up/Down move selection, Enter/Space starts. Start normalizes focus to primary; stopping or completing returns to idle and shows the picker again.

## Mode switcher fade and collapse

- The three-segment mode track is visible only while the timer is idle.
- When the timer leaves idle, the track collapses to zero height and fades out over 180 ms cubic-out, including its 8 px gaps above and below, and the mode row and controls move up in the same transition. Returning to idle expands and fades it back in. Reduced motion makes both instant.
- During collapse and while hidden the track is non-interactive: no hover, no pointing cursor, no click, no AccessKit radio entries once collapsed. `Focus::Mode` leaves the focus cycle while active; starting a timer normalizes focus to Primary. Tab skips the hidden track.
- The current mode stays readable in the console context line (`Pomodoro · Focus`). The mode-specific row (cycle squares, countdown value, Flowtime hint or break-due prompt) stays visible.

## Settings view

Settings replaces the central content while the title strip and banners remain. It is an in-window view, not a modal overlay and not a separate window. At 780 px and wider the content column is capped at 560 px and centered; below 780 px it uses full width. Entry uses the shared view motion (10 px slide from the right plus fade over 220 ms, instant under Reduced).

- Header: `Settings` title (24 px SemiBold) on the left, `Back` text button (44 px target) on the right, hairline rule below.
- Sections, separated by hairline rules:
  1. **Appearance**: label `Theme`, description `Light, Dark, or any of 122 Maia palettes.`, and a picker trigger showing the current theme swatch and label. It opens a popup with search, an All/Light/Dark filter, and a scrollable swatch list of all 124 built-in themes (44 light, 80 dark). Selecting applies immediately and saves; the choice persists in state.json (old `light`/`dark` values still load).
  2. **Motion**: label `Motion`, description `Short transitions that explain state changes. Reduced switches instantly.`, and a two-segment track `Full` / `Reduced`. Selecting persists, applies immediately, and sets egui animation time to zero under Reduced.
  3. **Data**: label `Save location`, description `Tasks, timer and settings are saved in state.json in this folder.`, a `surface` box with 1 px `line` border holding the directory path in 12.5 px monospace with wrap-anywhere text, and a `Copy path` secondary button. Clicking or activating copies the directory path and shows `Copied` for about 1.5 seconds, then returns to `Copy path`. Below it, label `Export and import` with description `Save everything to one JSON file, or replace the current data with an export. Import backs up the current data first and needs the timer stopped.` and two secondary buttons, `Export` and `Import` (44 px, 8 px gap). Both open the native file dialog; `Import` is disabled while a timer is running. A chosen import file is validated first and shown in a `surface` confirmation box (2 px radius, 12 px padding): `Replace current data with {file}?` in 15 px SemiBold, a 12.5 px muted summary line with task, session and focus totals, then a primary `Replace data` button and a secondary `Cancel`. Confirming writes a timestamped backup of the current data into the save folder before replacing anything. The outcome of an export or import appears as a 12.5 px status line under the buttons, muted for success and `danger` for failure; invalid files change nothing.
- Footer hint: `Esc returns to the timer.` in 12 px muted text.
- The timer keeps running and saving while Settings is open; notices still appear on the main view after returning. The top strip stays visible and usable (drag and window buttons work, and clicking `Settings` while Settings is open focuses `Back` and reveals it). Clicking `Stats` or `Focus` switches directly to that view, committing any pending inline edit first as every view open does.

Navigation and focus:
- Opening Settings commits any pending inline edit, sets the view to Settings, and focuses `Back`.
- Settings focus cycle: `Back` → `Theme` → `Motion` → `Copy path` → `Export` → `Import` → wrap; Shift+Tab reverses. `Import` leaves the cycle while a timer is running, and `Replace data` → `Cancel` join after it while an import waits for confirmation. The confirmation opens focused on `Cancel`, the safe choice. Every focused control paints the 2 px `accent` ring.
- Keys on focused controls: Enter/Space activates Back, Copy path, Export, Import, Replace data and Cancel, opens the Theme picker, or toggles Motion; Left/Right selects Full/Reduced explicitly. In the open picker, typing searches, Up/Down moves the highlight, Tab cycles the All/Light/Dark filter, Enter applies the highlighted theme, and Escape closes without changing it.
- Escape cancels a pending import first; otherwise it closes Settings and returns focus to the title strip `Settings` button.
- Global timer and task shortcuts (`A`, `E`, `S`, `B`, `T`, `1/2/3`, arrows, Enter start) are inactive while Settings is open.
- Pointer clicks on empty Settings background clear focus to None; Tab from None enters at Back.

## Motion in detail

1. **Mode track**: fade and collapse, 180 ms (`STANDARD`), cubic-out, described above.
2. **Widget state changes**: hover and press color interpolation (`FAST` 120 ms, `PRESS` 80 ms) on primary and secondary buttons, text buttons, segments, checkboxes, stepper buttons, task rows, done rows, done fold, composer Add, Settings segmented controls, and window controls. Primary, secondary, and window control glyphs shift down 1 px while pressed without moving layout or hit rects. Every interpolated midpoint between rest, hover, and pressed states stays at 4.5:1 for text and 3:1 for window glyphs in both themes.
3. **Dial phase and fill**:
   - Ring fill color crossfades between `accent` and `rest` over 220 ms (`SLOW`) when phase changes.
   - A newly filled block fades in from its empty `line` outline toward the fill color over 180 ms (`STANDARD`). When the ring clears or resets (stop, phase change, target change), previously filled blocks fade out over 180 ms. The clock digits never animate.
4. **View entry**: when Settings, Stats, or Focus view opens, content fades in and slides 10 px from the right over 220 ms (`SLOW`), cubic-out, keyed per view so switching plays the entering view once. Closing returns immediately. No animation plays on initial launch.
5. **Done rows**: opening the fold fades rows in over 160 ms (`FADE`); closing is immediate.
6. **Stats and Focus view data**: totals, 7-day bars, weekly towers, heatmap cells, tag rows, and the Focus clock appear at final state without grow, fade, counter, or digit roll.

Interaction and accessibility:
- Animations never block input; controls stay clickable during transitions.
- `Reduced` makes every custom duration zero and zeroes egui's animation time.
- Theme switches stay instant in both modes so mid-blend colors never drop contrast below AA.
- No looping animation, no ambient motion, no digit roll.

## Focus and keyboard map

**Main view focus cycle (`Tab` / `Shift+Tab`, wrapping):** quick-add field → open task row (when any) → `Done fold` (when any done task) → done row (when fold open and idle) → mode track (idle only) → countdown stepper (idle and Countdown only) → primary button → secondary button (active only) → `Stats` → `Focus` → `Settings`. Hidden or filtered controls are skipped. Each focused control paints a 2 px `accent` ring and is scrolled into view when needed.

**Stats focus cycle:** `Back` → range track → wrap. **Stats keys:** Enter/Space on `Back` closes to Main focusing the `Stats` strip button; Left/Right selects previous/next range with wrap; Enter/Space advances range with wrap; Escape closes to Main focusing the `Stats` strip button.

**Focus view focus cycle (visual order, wrapping):** idle with open tasks: task picker → primary; idle with no open tasks: primary; active: primary → secondary; plus the `Take a break` control immediately before primary while the Flowtime due prompt is visible. **Focus view keys:** on the picker, Up/Down moves selection and Enter/Space starts on that task and normalizes focus to primary; on `Take a break`, Enter/Space calls the break action and normalizes focus to primary; on primary, Enter/Space starts, pauses, or resumes; on secondary, Enter/Space stops or skips the break and moves focus to primary; Escape closes to Main focusing the `Focus` strip button. Main global shortcuts are inactive in Focus view.

**Settings focus cycle:** `Back` → `Theme` → `Motion` → `Copy path` → `Export` → `Import` → wrap, with `Replace data` → `Cancel` after `Import` while an import waits and `Import` skipped while a timer runs.

**Settings keys:** Enter/Space activates the focused control or opens the Theme picker; Left/Right chooses Full/Reduced explicitly; Escape cancels a pending import, then closes to the `Settings` button in the title strip; Tab/Shift+Tab moves the ring. In the open Theme picker, typing searches, Up/Down moves, Tab cycles All/Light/Dark, Enter applies, Escape closes.

**Main keys from neutral focus:** `A` focus quick-add; `F` open Focus view; `Up`/`Down` select; `Enter`/`Space` start, pause, or resume; `E` edit; `D` toggle done (idle); `Delete` delete selected task (bound task while active stops the timer without logging); `S` stop or skip break; `B` take a Flowtime break when due; `1`/`2`/`3` mode (idle); `T` toggle theme on the main view. Global shortcuts require exact modifiers and are inactive in Settings, Stats, and Focus view.

**Focused controls:** Enter/Space activates; mode track Left/Right switches mode with wrap; countdown stepper Left/Right steps 5 minutes; focused row Enter/Space toggles done, Up/Down selects, E edits title and tags, D toggles, Delete removes; done fold Enter/Space expands or collapses; done row Up/Down moves, Enter/Space restores and focuses the open row, Delete removes the done task; strip `Stats`, `Focus`, and `Settings` open or refocus their views. Inline edit and composer keys are described above.

Focused controls paint no outline ring; keyboard focus is tracked internally and shown only through existing cues (selected row fill, text caret, theme picker row fill). Window controls are intentionally outside the app Tab ring; they are pointer and AccessKit buttons, and keyboard users use operating system window shortcuts. Resize edges are pointer-only and intentionally hit-only.

## Copy tone

Plain, specific, quiet. Examples: `No tasks yet. Write down the first thing you want to finish.` / `Select a task to begin` / `Saved data could not be read, so Ammolite started fresh. The old file is kept as state.json.bak.` / `Could not save to …` with the OS error / `No open tasks. Add one in the timer view.` / `No tag rows in this range yet.` / `Weekly towers` / `Past year` / `No focus time in the last 7 days.` / `Older focus` / `No task` / `Deleted task` / `Less` / `More` / `{total} · {n} active day(s)`. No marketing words, no em dashes, no fake stats. Control labels stay imperative and literal: `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Copied`, `Stats`, `Focus`, `Settings`, `Dismiss`. Stats notes explain real data behavior in full sentences.

## Accessibility notes (egui)

- Every painted control registers a label, role, enabled state, and selected/checked state through `Response::widget_info` so AccessKit sees it; standard widgets carry their own. Composer Add is `Role::Button`, label `Add task`, with enabled/disabled state. Window buttons are `Role::Button` labelled `Minimize`, `Maximize`/`Restore`, and `Close window`. Segmented tracks use `Role::RadioButton` with selected state. Top-strip `Stats`, `Focus`, and `Settings` are text buttons with their labels. Task rows include title and tags in their labels when tags exist; hidden picker rows are absent from AccessKit while active. Focus view's clock exposes clock text plus state line, the 7-day bars expose `YYYY-MM-DD · <duration>`, tower columns expose the day total plus per-segment `{label} {duration}` entries, and the heatmap grid exposes `Past year focus heatmap, {n} active day(s), {total} total`. Selected rows use `surface` plus `line`; no control paints a focus outline.
- All pointer and touch targets are at least 44×44 px, including composer plus/Add, row delete, top-strip nav, Stats range segments, Focus picker rows and buttons, Settings controls, stepper, fold, and window buttons. Invisible resize edges are the deliberate exception sized by the window-behavior spec (5 px strips, 10 px corners).
- Contrast is checked per palette in all 124 themes and for sampled animated midpoints; text meets 4.5:1 and non-text indicators meet 3:1.
- Reduced motion makes custom and egui animations instant. No state is communicated by motion alone; labels, color, and dial blocks carry the same information.
- Full screen-reader testing is out of scope; AccessKit semantics, keyboard operation, focus visibility, and contrast are verified.
