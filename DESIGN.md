# Ammolite: Design Direction

Name: **Ammolite** (chosen by the product owner). It appears in the window title, top-left wordmark, and data directory.

This file is the direction the anti-slop filter runs on top of. `antislop` (DURING mode) is the filter; this file provides the soul. The UI refresh direction (`MOTION 2`, Instrument Sans / Spline Sans Mono, the task composer, the Settings view, and borderless chrome) replaces the first-pass typography and window rules while keeping the warm paper palette, hairlines, and one-focal-dial composition.

## Brief constraint (one sentence)

A quiet, tactile desktop focus instrument and task ledger for people who work in deep blocks: it should feel like a precision desk timer on warm paper, not a productivity dashboard.

**Semantic tension:** Swiss editorial clarity and instrument precision vs. warm, low-pressure calm.

## Dials

`Dial: ENERGY 2 / RHYTHM 2 / MOTION 2`

- **ENERGY 2**: confident and specific, never loud. One focal point per view (the dial on the timer, the Settings title on Settings); everything else defers to it.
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
| #054 Braun circular dial with segmented orange arc | Instrument & control | The ring is made of discrete bold blocks with visible gaps, so progress reads as countable units, not a smooth gauge. One warm signal orange on a pale matte ground. | Timer dial is a ring of 60 discrete tick blocks. Elapsed blocks fill in signal orange (focus) or moss (break); remaining blocks are hairline outlines. No gradient ring, no glow. |
| #069 Braun disc with yellow center key and engraved number arc | Materiality & controls | A tactile center button, engraved tick scale, warm matte plastic. Physical switches read as recessed tracks, not floating pills. | Mode selector and Settings segmented tracks are recessed tracks with 44 px cells; composer, buttons, and window controls share 6 px radii, while fields and ticks use 2 px. |
| #002 Warm shoji grid, amber light behind paper panels | Surface & mood | Paper panels are lit from behind; darkness outside frames warmth inside. Grid lines are thin and structural. | Light theme is warm paper (`#F2EDE4`) with cream surfaces (`#FAF7F0`) and hairline rules (`#D8D0C2`). Dark theme is a dim room (`#171512`). The orange dial is the single bright object. The shoji grid is not copied as a background; its calm, warm-dark contrast is. |
| #039 Swiss poster: oversized numerals, hairline grid, one red block | Editorial hierarchy | Display numerals carry the page; rules and small metadata organize without noise. | The clock digits are the largest type on screen, set in Spline Sans Mono so their widths stay fixed. Section labels are normal case (not tracked-out uppercase). Dividers are 1 px hairlines. No colored stripes, no decorative blocks. |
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
| `accent` | `#C94518` | `#E26A36` | Signal orange: focus arc, primary button, active mode, Add button, focus ring, break-due cue |
| `on_accent` | `#FFF9F0` | `#171512` | Text and glyphs on accent or danger fills (contrast verified ≥4.5:1) |
| `rest` | `#586B54` | `#8FA487` | Moss: break arc, break label, break state |
| `on_rest` | `#F7F5EE` | `#171512` | Text on rest fill |
| `danger` | `#9B2C1F` | `#F08578` | Destructive hover (delete task, Close window hover), read errors |

Reason for each: `bg`/`surface`/`ink` come from warm paper (#121) and dim-room dark (#002); `accent` and `rest` from the Braun dial (#054) and sage notebook (#101); `line` exists so structure never relies on shadows. No shadows at all in the UI; elevation is shown by surface tone and hairlines. No gradients, no glows, no glass, no transparency, no rounded window corners.

Contrast check at implementation time: every text pairing must hit ≥4.5:1 (normal) or ≥3:1 (large or non-text indicators). Light `on_accent` on `#C94518` measures 4.61:1; if it is adjusted, only darker is allowed. Window glyphs keep ≥3:1 through sampled hover and press interpolations in both themes, and Close hover measures 7.23:1 in both themes.

## Typography

Two open families, both under the SIL Open Font License 1.1, embedded in the binary from `assets/fonts/` with their license files (`OFL-InstrumentSans.txt`, `OFL-SplineSansMono.txt`):

- **Instrument Sans** (UI): static instances Regular 400, Medium 500, SemiBold 600, Bold 700, instanced at width 100 from the upstream variable font. It carries the wordmark, task titles, labels, prose, buttons, and hints with a clean contemporary grotesque voice that suits warm paper better than a default system stack or Inter.
- **Spline Sans Mono** (instrument numerals): static instances Medium 500, SemiBold 600, Bold 700 from the upstream variable font. It is reserved for standalone numeric readouts so digits stay fixed-width inside the ring and in time metadata, and the clock reads as an instrument rather than terminal output.

Archivo and its license file were removed when the refresh landed.

| Role | Face | Size | Weight | Color |
| :--- | :--- | ---: | :--- | :--- |
| Wordmark | Instrument Sans | 17 | SemiBold | ink |
| Dial clock | Spline Sans Mono | 72 start, auto-shrinks to fit | Bold | ink |
| Console task title | Instrument Sans | 22 | SemiBold | ink |
| Settings page title | Instrument Sans | 24 | SemiBold | ink |
| Section heading (`Tasks`, settings sections) | Instrument Sans | 16 | SemiBold | ink |
| Task title, row edit | Instrument Sans | 15 | Medium | ink |
| Composer text and hint | Instrument Sans | 15 | Medium | ink / ink_muted |
| Row label, settings row label | Instrument Sans | 15 | Medium | ink |
| Mode segment, segmented settings | Instrument Sans | 13.5 | SemiBold active, Medium inactive | per state |
| Button label, text button | Instrument Sans | 14 | SemiBold | per state |
| Metadata, hints, descriptions | Instrument Sans | 12.5 | Medium | ink_muted |
| Shortcut legend, footer hint | Instrument Sans | 12 | Medium | ink_muted |
| Dial state line | Instrument Sans | 12.5 | Medium | ink_muted / rest |
| Logged task time, Focus today duration | Spline Sans Mono | 12.5 | Medium | ink_muted |
| Countdown value (`25 min`) | Spline Sans Mono | 14 | SemiBold | ink when idle, ink_muted when active |
| Save path | Spline Sans Mono | 12.5 | Medium | ink |

Rules: no uppercase tracked labels; sentence case everywhere except short proper names. Mono applies only to standalone numeric readouts: the dial clock, task logged time, the duration in `Focus today`, the whole countdown value, and the save path. Prose lines that happen to contain numbers (`1 of 4 work sessions · next long break 15m`, Flowtime hints, `You have been at it 25m.`) stay entirely in Instrument Sans, which avoids mixed-font sentences and keeps widths predictable.

## Composition and window chrome

Window: **phone-like portrait by default, 430×760**, minimum 360×520, freely resizable, borderless (`with_decorations(false)`). The window stays square and opaque at the OS edge; there is no custom OS shadow, transparency, or rounded frame.

### Title strip (in-app chrome)

- Height 88 px below 600 px width: row 1 is a 44 px title bar with the wordmark on the left and the Minimize, Maximize/Restore, and Close buttons flush right; row 2 is a 44 px utility row with `Focus today` on the left and the `Settings` text button at the right inset.
- Height 44 px at 600 px width and above: wordmark and `Focus today` on the left, `Settings` near the right before the same three window buttons.
- A 1 px bottom hairline stays. The 600 px strip threshold is independent of the 780 px content breakpoint. The old 420 px one-row threshold is gone.
- `Focus today` uses the muted sans label plus a Spline Sans Mono duration.
- Drag area: every part of the strip except the Settings button and window buttons, including wordmark and `Focus today` text. Dragging sends `ViewportCommand::StartDrag`; double-clicking toggles `ViewportCommand::Maximized`. Cursor stays default. Clicking the strip still clears focus like any background click.
- Window buttons: three 44×44 targets, flush right, square corners. Glyphs are painted marks (10 px horizontal line for Minimize, 10 px square outline for Maximize and overlapping squares for Restore, 1.5 px diagonal cross for Close). Rest and hover: `ink` glyph with hover fill `surface`; Close hover fills `danger` with `on_accent` glyph; pressed state mixes toward `ink` and shifts glyph 1 px down. Each reports `Role::Button` with label `Minimize`, `Maximize` / `Restore`, or `Close window` and is pointer/AccessKit only, not in the Tab ring. A pointing-hand cursor appears on hover.
- Resize edges: 5 px invisible strips on every edge and 10 px corner squares, placed above content so they win pointer hits, with matching resize cursors; pressing sends `ViewportCommand::BeginResize`. Disabled while maximized. No visible grip is added.

### Content layout

Below 780 px inner width (including the default) the layout is a single scrollable column with the focus console on top and the task ledger below. At 780 px and wider it becomes a two-column layout: ledger left 42%, console right 58%, 28 px gutter. Settings replaces the central content with a single column capped at 560 px and centered at or above 780 px, and full width below it. Controls are at least 44 px in both dimensions, including row delete targets. Scroll areas hide their scrollbar tracks and reserve no visible gutter; content fills the full column width and scrolls with the wheel, touchpad, or keyboard focus reveal.

```
NARROW (default, 430)                         WIDE (desktop, resized)
+------------------------------+              +--------------------------------------------+
| Ammolite          -  []  x   |              | Ammolite  Focus today 12m  Settings - [] x |
| Focus today 12m    Settings  |              +--------------------------------------------+
+------------------------------+              | Tasks                 3 open | (task title)  |
| (task title being focused)   |              | [ + Add a task…      Add ]  |               |
|      .---------.             |              |                              |   .---------. |
|    / 25:00 dial \            |              | ( ) Draft launch notes  18m x |  / 25:00     \|
|    \             /           |              | ( ) Reply to Sami       12m x |  \           /|
|      '---------'             |              |                              |   '---------' |
|  [Pomodoro|Flow|Countdown]   |              | Done (2)                     |               |
|  1 of 4 work sessions ...    |              |   [x] Old task          12m x | [Pomodoro|...]|
|    ( Start )   ( Reset )     |              |                              | ( Start )     |
+------------------------------+              +--------------------------------------------+
| Tasks                 3 open |
| [ + Add a task…       Add ]  |
| ( ) Draft launch notes 18m x |
| ( ) Reply to Sami      12m x |
| Done (2)                     |
+------------------------------+
```

Decisions and reasons:
- **Two columns, no sidebar.** The core has only two jobs: choose a task, run the timer. Settings is an in-window view, not a third column or a modal.
- **Console holds the only focal point.** The dial is the largest object; the task title above it ties the session to a task. In Settings the title and section rhythm carry the hierarchy.
- **Ledger is a list of hairline rows, not cards.** Each row is checkbox, title, logged time right-aligned in Spline Sans Mono, and a delete affordance. No per-row cards, no shadows, no colored stripes.
- **Selected task row** gets `surface` fill and a 1 px `line` border; the row being timed carries a small orange square marker before the title.
- **Done tasks** fold under a `Done (n)` toggle; completed rows are muted with strikethrough and fade in over 160 ms when opened. Delete (`×`, danger on hover) appears on row hover or focus and is always reachable by keyboard.
- **State is carried by the dial and one line of text**, not by banners. Idle: unfilled hairline ticks, digits at the ready duration, `Select a task to begin` hint if none selected. Focus running: orange blocks fill as time elapses. Paused: the filled part stays orange, the state line reads `Paused`, primary reads `Resume`. Break: arc and label switch to moss. Flowtime counts up with 60 blocks = 60 minutes; after 25 minutes a moss `Break is due` line and `Take a break` text button appear. Countdown has the stepper (`− 25 min +`, 5-minute steps, 5 to 180 range) under the mode track when idle.
- **Icons**: none from icon libraries. Checkbox, plus, delete ×, window glyphs, disclosure triangle, and the minimizer mark are drawn geometric marks or text labels.

## Quick-add composer

The old plain input is replaced by a task composer at the top of the ledger under the `Tasks` heading:

- Full-width 48 px track, radius 6, `surface` fill, 1 px `line` border that animates toward `ink_muted` on hover over 120 ms.
- Left 44 px hit area paints a plus mark (two 1.5 px strokes, 12 px long, `ink_muted` shifting to `ink` on hover). Clicking it commits any pending inline edit and focuses the field.
- Center: borderless `TextEdit::singleline` with hint `Add a task…` at 15 px Medium `ink_muted` and typed text at 15 px Medium `ink`, vertically centered with the caret and selection. Selection uses `accent`. The field stays enabled while a timer is active.
- Right: inline `Add` button, 64×44 px, inset 2 px, radius 4. Disabled when trimmed text is empty: `surface` fill, `line` border, `ink_muted` text, no pointing cursor. Enabled when text exists: `accent` fill, `on_accent` text, same hover/pressed mixes as the primary button, and a 1 px pressed label shift.
- Behavior: Enter and clicking Add share the same add path: trim, ignore blank, cap at 120 characters, clear, keep focus in the field for the next entry. Escape clears and leaves focus. Clicking the field commits any pending row edit first.
- Accessibility: the field is the Tab stop; `Focus::Add` paints the 2 px `accent` ring around the whole track. Add registers `Role::Button`, label `Add task`, and its enabled state for AccessKit and pointer users, and is not a separate Tab stop.

## Mode switcher fade and collapse

- The three-segment mode track is visible only while the timer is idle.
- When the timer leaves idle, the track collapses to zero height and fades out over 180 ms cubic-out, including its 8 px gaps above and below, and the mode row and controls move up in the same transition. Returning to idle expands and fades it back in. Reduced motion makes both instant.
- During collapse and while hidden the track is non-interactive: no hover, no pointing cursor, no click, no focus ring, no AccessKit radio entries once collapsed. `Focus::Mode` leaves the focus cycle while active; starting a timer normalizes focus to Primary. Tab skips the hidden track.
- The current mode stays readable in the console context line (`Pomodoro · Focus`). The mode-specific row (cycle squares, countdown value, Flowtime hint or break-due prompt) stays visible.

## Settings view

Settings replaces the central content while the title strip and banners remain. It is an in-window view, not a modal overlay and not a separate window. At 780 px and wider the content column is capped at 560 px and centered; below 780 px it uses full width.

- Header: `Settings` title (24 px SemiBold) on the left, `Back` text button (44 px target) on the right, hairline rule below.
- Sections, separated by hairline rules:
  1. **Appearance**: label `Theme`, description `Warm paper for daylight, dim room for night.`, and a two-segment recessed track `Light` / `Dark`. Selecting applies immediately and saves.
  2. **Motion**: label `Motion`, description `Short transitions that explain state changes. Reduced switches instantly.`, and a two-segment track `Full` / `Reduced`. Selecting persists, applies immediately, and sets egui animation time to zero under Reduced.
  3. **Data**: label `Save location`, description `Tasks, timer and settings are saved in state.json in this folder.`, a `surface` box with 1 px `line` border holding the directory path in 12.5 px monospace with wrap-anywhere text, and a `Copy path` secondary button. Clicking or activating copies the directory path and shows `Copied` for about 1.5 seconds, then returns to `Copy path`.
- Footer hint: `Esc returns to the timer.` in 12 px muted text.
- The timer keeps running and saving while Settings is open; notices still appear on the main view after returning. The top strip stays visible and usable (drag and window buttons work, Settings focuses `Back` if clicked while Settings is already open).

Navigation and focus:
- Opening Settings commits any pending inline edit, sets the view to Settings, and focuses `Back`.
- Settings focus cycle: `Back` → `Theme` → `Motion` → `Copy path` → wrap; Shift+Tab reverses. Every focused control paints the 2 px `accent` ring.
- Keys on focused controls: Enter/Space activates Back, Copy path, and toggles Theme or Motion; Left/Right selects Light/Dark or Full/Reduced explicitly.
- Escape closes Settings and returns focus to the title strip `Settings` button.
- Global timer and task shortcuts (`A`, `E`, `S`, `B`, `T`, `1/2/3`, arrows, Enter start) are inactive while Settings is open.
- Pointer clicks on empty Settings background clear focus to None; Tab from None enters at Back.

## Motion in detail

1. **Mode track**: fade and collapse, 180 ms (`STANDARD`), cubic-out, described above.
2. **Widget state changes**: hover and press color interpolation (`FAST` 120 ms, `PRESS` 80 ms) on primary and secondary buttons, text buttons, segments, checkboxes, stepper buttons, task rows, done rows, done fold, composer Add, Settings segmented controls, and window controls. Primary, secondary, and window control glyphs shift down 1 px while pressed without moving layout or hit rects. Every interpolated midpoint between rest, hover, and pressed states stays at 4.5:1 for text and 3:1 for window glyphs in both themes.
3. **Dial phase and fill**:
   - Ring fill color crossfades between `accent` and `rest` over 220 ms (`SLOW`) when phase changes.
   - A newly filled block fades in from its empty `line` outline toward the fill color over 180 ms (`STANDARD`). When the ring clears or resets (stop, phase change, target change), previously filled blocks fade out over 180 ms. The clock digits never animate.
4. **Settings entry**: when Settings opens, content fades in and slides 10 px from the right over 220 ms (`SLOW`), cubic-out. Closing returns immediately. No animation plays on initial launch.
5. **Done rows**: opening the fold fades rows in over 160 ms (`FADE`); closing is immediate.

Interaction and accessibility:
- Animations never block input; controls stay clickable during transitions.
- `Reduced` makes every custom duration zero and zeroes egui's animation time.
- Theme switches stay instant in both modes so mid-blend colors never drop contrast below AA.
- No looping animation, no ambient motion, no digit roll.

## Focus and keyboard map

**Main view focus cycle (`Tab` / `Shift+Tab`, wrapping):** quick-add field → open task row (when any) → `Done fold` (when any done task) → done row (when fold open and idle) → mode track (idle only) → countdown stepper (idle and Countdown only) → primary button → secondary button (active only) → `Settings`. Hidden or filtered controls are skipped. Each focused control paints a 2 px `accent` ring and is scrolled into view when needed.

**Settings focus cycle:** `Back` → `Theme` → `Motion` → `Copy path` → wrap.

**Settings keys:** Enter/Space activates or toggles the focused control; Left/Right chooses Light/Dark or Full/Reduced explicitly; Escape closes to the `Settings` button in the title strip; Tab/Shift+Tab moves the ring.

**Main keys from neutral focus:** `A` focus quick-add; `Up`/`Down` select; `Enter`/`Space` start, pause, or resume; `E` edit; `D` toggle done (idle); `Delete` delete selected task (bound task while active stops the timer without logging); `S` stop or skip break; `B` take a Flowtime break when due; `1`/`2`/`3` mode (idle); `T` toggle theme on the main view. Global shortcuts require exact modifiers and are inactive while Settings is open.

**Focused controls:** Enter/Space activates; mode track Left/Right switches mode with wrap; countdown stepper Left/Right steps 5 minutes; focused row Enter/Space toggles done, Up/Down selects, E edits, D toggles, Delete removes; done fold Enter/Space expands or collapses; done row Up/Down moves, Enter/Space restores and focuses the open row, Delete removes the done task. Inline edit and composer keys are described above.

Focused controls receive a 2 px accent focus ring. Window controls are intentionally outside the app Tab ring; they are pointer and AccessKit buttons, and keyboard users use operating system window shortcuts. Resize edges are pointer-only and intentionally hit-only.

## Copy tone

Plain, specific, quiet. Examples: `No tasks yet. Write down the first thing you want to finish.` / `Select a task to begin` / `Saved data could not be read, so Ammolite started fresh. The old file is kept as state.json.bak.` / `Could not save to …` with the OS error. No marketing words, no em dashes, no fake stats. Control labels stay imperative and literal: `Start`, `Pause`, `Resume`, `Stop`, `Skip break`, `Take a break`, `Add`, `Back`, `Copy path`, `Copied`, `Settings`, `Dismiss`.

## Accessibility notes (egui)

- Every painted control registers a label, role, enabled state, and selected/checked state through `Response::widget_info` so AccessKit sees it; standard widgets carry their own. Composer Add is `Role::Button`, label `Add task`, with enabled/disabled state. Window buttons are `Role::Button` labelled `Minimize`, `Maximize`/`Restore`, and `Close window`. Segmented tracks use `Role::RadioButton` with selected state. Focused controls paint a 2 px `accent` ring; selected rows use `surface` plus `line` and a focus ring.
- All pointer and touch targets are at least 44×44 px, including composer plus/Add, row delete, Settings controls, segments, stepper, fold, and window buttons. Invisible resize edges are the deliberate exception sized by the window-behavior spec (5 px strips, 10 px corners).
- Contrast is checked per palette in both themes and for sampled animated midpoints; text meets 4.5:1 and non-text indicators meet 3:1.
- Reduced motion makes custom and egui animations instant. No state is communicated by motion alone; labels, color, and dial blocks carry the same information.
- Full screen-reader testing is out of scope; AccessKit semantics, keyboard operation, focus visibility, and contrast are verified.
