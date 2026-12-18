# Ammolite — Design Direction

Name: **Ammolite** (chosen by the product owner). It appears in the window title, top-left wordmark, and data directory.

This file is the direction the anti-slop filter runs on top of. `antislop` (DURING mode) is the filter; this file provides the soul.

## Brief constraint (one sentence)

A quiet, tactile desktop focus instrument and task ledger for people who work in deep blocks: it should feel like a precision desk timer on warm paper, not a productivity dashboard.

**Semantic tension:** Swiss editorial clarity and instrument precision vs. warm, low-pressure calm.

## Dials

`Dial: ENERGY 2 / RHYTHM 2 / MOTION 1`

- **ENERGY 2**: confident and specific, never loud. One focal point per view (the dial); everything else defers to it.
- **RHYTHM 2**: a stable two-column shell; the console changes character with timer state (idle, focus, break, paused) rather than changing layout.
- **MOTION 1**: only functional motion. The dial updates as time passes; buttons have hover/active states; break/phase changes may cross-fade the state label. No decorative entrance animations, no pulsing glows, nothing that moves longer than needed to communicate state.

## Visual references and translation

149 pins were curated from Pinterest via `pinterest-mcp` in six cross-disciplinary queries (architecture, Swiss print, Braun industrial design, material/clock still life, paper materiality, digital craft ≤ 17%). Contact sheets and `pins.json` live in `design/refs/`. Final working anchors:

| Anchor | Job | Extracted property (why it works) | Translation into Ammolite |
| :--- | :--- | :--- | :--- |
| #054 Braun circular dial with segmented orange arc | Instrument & control | The ring is made of discrete bold blocks with visible gaps, so progress reads as countable units, not a smooth gauge. One warm signal orange on a pale matte ground. | Timer dial is a ring of 60 discrete tick blocks. Elapsed blocks fill in signal orange (focus) or moss (break); remaining blocks are hairline outlines. No gradient ring, no glow. |
| #069 Braun disc with yellow center key and engraved number arc | Materiality & controls | A tactile center button, engraved tick scale, warm matte plastic. Physical switches read as recessed tracks, not floating pills. | Mode selector is a recessed three-position segmented track (Pomodoro / Flowtime / Countdown); primary Start/Pause is a solid signal-orange disc with cream text sitting at the bottom of the dial column. Corner radius 6px on controls, 2px on fields and ticks. |
| #002 Warm shoji grid, amber light behind paper panels | Surface & mood | Paper panels glow from behind; darkness outside frames warmth inside. Grid lines are thin and structural. | Light theme is warm paper (`#F2EDE4`) with cream surfaces (`#FAF7F0`) and hairline rules (`#D8D0C2`). Dark theme is a dim room (`#171512`) with the same orange dial glowing as the single bright object. The shoji grid is not copied as a background; its calm, warm-dark contrast is. |
| #039 Swiss poster: oversized numerals, hairline grid, one red block | Editorial hierarchy | Display numerals carry the page; rules and small metadata organize without noise. | The countdown digits are the largest type on screen (tabular numerals). Section labels are small but normal case (not tracked-out uppercase). Dividers are 1px hairlines. No colored stripes, no decorative blocks. |
| #101 Sage linen notebook with debossed cover | Secondary color & rest | A muted, tactile green that reads as rest, not as "success". | Break phase color is moss (`#586B54` light / `#8FA487` dark). Used only on the break arc, the break label, and the break state cue. |
| #121/122 Warm paper and soft natural light | Ground & restraint | Nothing is pure white; light is warm and even. | No pure `#FFFFFF` or `#000000` anywhere. Light mode is the default; dark mode keeps the same warm cast. |

**Three non-UI disciplines combined:** industrial hardware (Braun dial + recessed switch), Swiss editorial print (hierarchy + hairline ledger), material photography (warm paper, dim-room dark mode).

**Studio coherence test:** A photographer, typographer, and frontend engineer reading only the table above would produce the same warm-paper, hairline, tabular-numeral, single-orange-object universe.

## Palette tokens

Neutrals do not count toward the palette; the palette is two core colors + one accent.

| Token | Light | Dark | Role |
| :--- | :--- | :--- | :--- |
| `bg` | `#F2EDE4` | `#171512` | Window ground (warm paper / dim room) |
| `surface` | `#FAF7F0` | `#211E19` | Inputs, selected row, raised panels |
| `ink` | `#1E1C18` | `#F2ECDF` | Primary text, timer digits |
| `ink_muted` | `#6B6558` | `#A79E8E` | Metadata, secondary labels (≥4.5:1 on bg and surface) |
| `line` | `#D8D0C2` | `#35302A` | 1px hairline rules, unfilled dial blocks, input borders |
| `accent` | `#C94518` | `#E26A36` | Signal orange: focus arc, primary button, active mode, break-due cue |
| `on_accent` | `#FFF9F0` | `#171512` | Text on accent fill (contrast verified ≥4.5:1) |
| `rest` | `#586B54` | `#8FA487` | Moss: break arc, break label, break state |
| `on_rest` | `#F7F5EE` | `#171512` | Text on rest fill |
| `danger` | `#9B2C1F` | `#F08578` | Destructive hover (delete task), read errors |

Reason for each: `bg`/`surface`/`ink` come from warm paper (#121) and dim-room dark (#002); `accent` and `rest` from the Braun dial (#054) and sage notebook (#101); `line` exists so structure never relies on shadows. No shadows at all in the UI; elevation is shown by surface tone and hairlines. No gradients, no glows, no glass.

Contrast check at implementation time: every text pairing must hit ≥4.5:1 (normal) or ≥3:1 (large). Light `on_accent` on `#C94518` measures 4.61:1; if it is adjusted, only darker is allowed.

## Typography

**Archivo** (Omnibus-Type, OFL), static weights: Regular 400, Medium 500, SemiBold 600, Bold 700, embedded in the binary.

Reason: Archivo is a grotesque with signage/industrial roots, sturdy enough to pair with a Braun dial, and carries clean tabular numerals for the clock. It is not the current AI default (Inter, Space Grotesk, Geist) and it is not a monospace used for "terminal" flavor. The clock uses the same family with tabular figures, not a separate mono font.

Scale (logical px, desktop):
- Timer digits: 72px Bold, tabular numerals, `ink`
- Task title in console: 20px SemiBold
- Section heading: 16px SemiBold
- Task title: 15px Medium
- Metadata / labels: 12.5px Medium, `ink_muted`, normal case
- Button label: 14px SemiBold

No uppercase-with-wide-tracking labels. Sentence case everywhere except short state words on the console when needed for scanability (e.g. `PAUSED` is not used; "Paused" in sentence case).

## Composition

Window: **phone-like portrait by default, 430×760**, minimum 360×520, freely resizable. Below 780px inner width (which includes the default) the layout is a single column with the focus console on top and the task ledger below; at 780px and wider it becomes the desktop two-column layout (ledger left ~42%, console right ~58%). Controls are at least 44px tall so the narrow window is touch-friendly. The dial ring is sized from available width: about 240px in the default narrow window, up to 280px on desktop.

```
NARROW (default, phone-like)            WIDE (desktop, resized)
+----------------------------+          +----------------------------+----------------------+
| Ammolite   Focus today 12m |          | Ammolite  Focus today 12m           [Light/Dark] |
|                    [Dark]  |          +----------------------------+----------------------+
+----------------------------+          | Tasks               3 open | (task title)         |
| (task title being focused) |          | [ Add a task…            ] |                      |
|      .--------- .          |          |                            |     .--------- .     |
|    /  dial ring  \         |          | ( ) Draft the launch note  |   /  dial ring  \    |
|   |     25:00       |      |          |     18m                 ×  |  |     25:00       |  |
|    \   FOCUS         /     |          | ( ) Reply to Sami      12m |   \   FOCUS         /  |
|      '--------- '          |          |                            |     '--------- '     |
|  [Pomodoro|Flow|Countdown] |          | Done (2)                   |  [Pomodoro|Flow|Count]|
|  1 of 4 done · long 15m    |          |  ✓ Old task                |   ( Start )  ( Reset ) |
|    ( Start )   ( Reset )   |          |  ✓ Another                 |                      |
+----------------------------+          +----------------------------+----------------------+
| Tasks               3 open |
| [ Add a task…           ]  |
| ( ) Draft the launch note  |
|     18m                  × |
| ( ) Reply to Sami    12m   |
| Done (2)                   |
+----------------------------+
```

Decisions and reasons:
- **Two columns, no sidebar.** The core has only two jobs: choose a task, run the timer. A sidebar would add navigation for pages that do not exist.
- **Console is wider (~58%) and holds the only focal point.** The dial is the largest object; the task title above it ties the session to a task.
- **Ledger is a list of hairline rows, not cards.** Swiss ledger (#039): each row is checkbox, title, logged time right-aligned in tabular numerals, and a play affordance. No per-row cards, no shadows, no colored stripes.
- **Selected task row** gets `surface` fill and a 1px `line` border; the row being timed carries a small orange square marker before the title (a state marker, not decoration).
- **Quick add is a single always-visible input** at the top of the ledger ("Add a task…"), Enter appends and keeps focus for the next entry. Escape clears.
- **Done tasks** fold under a "Done (n)" toggle; completed rows are muted with strikethrough; delete (×, danger on hover) appears on row hover or focus, and is always reachable by keyboard.
- **State is carried by the dial and one line of text**, not by banners. Idle: unfilled hairline ticks, digits at the ready duration, "Select a task to begin" hint if none selected. Focus running: orange blocks fill as time elapses. Paused: the filled part stays orange, the state line reads "Paused", primary button reads "Resume". Break: arc and label switch to moss. Flowtime: counts up, 60 blocks = 60 minutes, and once 25 minutes have elapsed a moss "Break is due" line + "Take a break" text button appears. Countdown: duration stepper (− 25 min +, 5-minute steps, 5–180 range) sits under the mode switch when idle.
- **Icons**: none from icon libraries. Checkbox, play/pause, delete ×, and theme toggle are drawn as simple geometric marks (or text labels where clearer). No sparkles, no rockets, no Lucide-style glyphs.

## Interaction and motion rules

- All controls keyboard reachable, visible focus ring in `accent` (2px offset ring on buttons/track/rows), Enter/Space activate, Escape closes inline edit / clears input / backs out of a pending edit.
- Hover states change tone (surface fill or ink), active states depress by 1px or invert, disabled controls are `ink_muted` at reduced opacity with `not-allowed` equivalent semantics. In egui: use `Sense::click`, distinct widget visuals per interaction state.
- State transitions (focus → break, running → paused) may animate the label/dial color over 200ms. The running dial updates once per second. Nothing animates on idle. No animation loops.
- Native window, no custom title bar; window title `Ammolite`.

## Copy tone

Plain, specific, quiet. Examples: "No tasks yet. Write down the first thing you want to finish." / "Nice. 25 minutes on Draft the launch note." (only shown from real logged time) / "Saved data could not be read. Ammolite started fresh and kept the old file as state.json.bak." No marketing words, no em dashes, no fake stats.

## Accessibility notes (egui)

- Accessibility (egui): every painted control registers a label and role through `Response::widget_info` so AccessKit sees it; standard widgets carry their own. Visible 2px `accent` focus ring on the focused control and a `line` + ring on the selected row. egui's own AccessKit feature stays enabled. Full screen-reader testing is out of scope.
- Contrast checked per palette above in both themes.
- No motion is required to understand state; the dial's filled blocks and the state line both carry it.
