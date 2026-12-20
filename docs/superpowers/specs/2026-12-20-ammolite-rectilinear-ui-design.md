# Ammolite: rectilinear UI language across the app, Focus deferred

Date: 2026-12-20
Status: proposed for owner approval
Branch: `feat/maia-themes` (current checkout with uncommitted bugfixes, motion polish, and theme-picker work)

## Why

The owner likes the Stats view best: its square chart marks, crisp hairlines, strong color blocks, generous tonal calm, and high contrast. The rest of the interface still mixes 4 px and 6 px radii, pill-like tracks, and soft boxes that do not read like Stats. Focus should eventually become much quieter than it is now, but the owner asked to start with the rest of the app and change Focus only after the shared language is in place.

This pass establishes the Stats language as the app's common visual language and applies it to every non-Focus surface. It does not redesign Focus layout or content. A dedicated Focus pass follows after this work is reviewed.

## Goals

- Make controls, inputs, tracks, rows, popups, and panels read as rectilinear blocks on a ruled grid, matching the Stats charts.
- Use hatching only where it carries the same "set aside or aggregate" meaning it already has in Stats.
- Keep the existing 124 palettes and apply their tokens strictly, preserving or improving contrast.
- Make Main, Settings, and shared chrome feel like sibling views of Stats without adding density, controls, or copy.
- Keep Focus layout untouched in this pass; it only inherits shared control geometry.

## Non-goals

- No Focus composition, copy, or control changes in this pass. Focus gets its own design after this language lands, with a much quieter layout as the stated goal.
- No changes to Stats chart layout, data, legends, labels, or colors. Stats is the reference; only shared controls it uses (the range track) adopt the common geometry.
- No new palette tokens, themes, fonts, dependencies, shadows, glows, gradients, transparency, looping motion, or changed motion rules.
- No behavior, shortcut, focus-order, AccessKit role/label, copy, window-chrome, persistence, or import/export changes.
- No changes to 44 px targets, breakpoints, column caps, or the 430 x 760 default and 360 x 520 minimum window sizes.

## Visual language

### Geometry

Two radii replace the current mix of 4 px and 6 px values:

| Element | Radius |
| :--- | ---: |
| Window controls, hairline rules, 7-day bars, tower segments, tiny markers | 0 px |
| Buttons, segment cells and track frames, composer bar, Add cell, inputs, theme trigger, search field, filter buttons, picker popup, picker rows, theme swatches, banners, import confirmation box, save-path box | 2 px |
| Daily goal progress bar (8 px tall) | 1 px |
| Stats heatmap cells and legend swatches | 2 px (unchanged) |

The Main dial ring, its ticks, and the circular instrument geometry stay as they are. The dial is the one intentional circle and is not flattened into a rectangle.

Rules:

- A selected segment is an `ink` block with `bg` text sitting inside a 2 px `line` track frame, with 2 px inset. This is the Stats range track treatment, reused by the mode track, Motion, Alerts, and Goal tracks.
- Primary buttons are solid `accent` blocks with `on_accent` labels. Secondary buttons are transparent or `bg` with a 1 px `line` hairline, `ink` labels, `surface` hover fill, and `ink_muted` hover border. Disabled controls keep their current muted treatment.
- Rectilinear does not mean doubled borders or boxed groups. Sections stay separated by single hairlines with open space, as in Stats.

### Hatch

One shared diagonal hatch is extracted from the Stats tower code: 1 px `ink_muted` lines, 5 px spacing, clipped to the filled rectangle over a `line` base.

Hatch means **set aside or aggregate, not a live task**. In this pass it appears only in:

- Stats `Older focus` tower segments and their legend swatch (existing look, now drawn by the shared helper).
- Main `Done (n)` fold: a 10 x 10 hatched square at the left of the fold row, matching the Stats legend swatch, followed by the `Done (n)` label and the rotating chevron at the right. Completed tasks are folded away, so the same visual key applies.

Hatch is not used as decoration on buttons, fields, backgrounds, focus states, or selected rows. Focus does not gain hatching in this pass.

### Color and contrast

- Keep every palette value in `src/theme_catalog.rs` unchanged. No new color tokens.
- Existing accent roles stay as they are: primary buttons and Add, checked checkboxes, banner actions, the dial's focus fill and signal markers, the daily goal bar before it is reached, and the current-theme marker. This pass adds no new accent roles; hover fills and borders use `ink` and `ink_muted` over `surface` or `bg`.
- Active selection uses the `ink` / `bg` pair for chosen segments, filters, and the picker cursor. Ledger row selection and applied/current picker rows use `bg`/`surface` with a 1 px `line` hairline. Quiet structure uses `bg`, `surface`, `line`, `ink`, and `ink_muted`; `rest` remains break/rest only; `danger` remains error and destructive hover only.
- Settings controls that currently use one-off blends take these exact roles:
  - **Theme trigger:** `surface` fill and 1 px `line` stroke at rest; hover and press keep `surface` and move the stroke to `ink_muted`; open keeps `surface`, uses an `ink_muted` stroke, and flips the chevron up. `ink` label, `ink_muted` chevron, no accent.
  - **Search field:** `bg` fill, 1 px `line` stroke at rest, `ink_muted` stroke while focused, `ink` text, `ink_muted` hint. No accent ring.
  - **Filter buttons:** active is an `ink` block with `bg` SemiBold text; inactive is transparent with a 1 px `line` stroke and `ink_muted` text, hovering to `surface` fill, `ink_muted` stroke, and `ink` text. Active press uses the shared segment pressed mix.
  - **Theme rows:** rest is transparent with `ink` Medium text. Hover uses a `bg` fill and 1 px `line` stroke. The keyboard/search cursor (highlighted, not current) is an `ink` block with `bg` Semibold text and no border. The applied theme (current, not highlighted) uses a `bg` fill, 1 px `line` stroke, `ink` Semibold text, a 2 x 26 px `accent` bar inset at the left, and an `ink` check mark at the right. When a row is both current and highlighted, the `ink` block and `bg` text win, the accent bar is omitted, and the check mark uses `bg`; the check mark alone still marks the current theme. Swatches keep their own border and are unaffected by row state.
  - **Popup frame:** `surface` fill, 1 px `line` stroke, 2 px corners, no shadow.
- The hatch base and line never carry a text label alone; text on `Older focus` remains `ink`, and the Done fold label remains `ink_muted` (hovering to `ink`). Add contrast assertions across all 124 themes for `ink` on `line`, `bg` on `ink` (picker cursor), `ink` on `bg` and `surface`, and `ink_muted` on `bg` and `surface`, and keep existing sampled-state assertions passing. Checked checkboxes and other unchanged controls keep their existing tested pairs.
- Theme switching remains instant; no colors crossfade.

### Type, alignment, and rhythm

- Type scale, faces, and weights stay as documented in `DESIGN.md`. No new sizes are introduced.
- Numeric counts in section headings move to the existing mono numeric style: the `Tasks` open count (`3 open`) and the `Done (n)` count. Labels and units stay sans.
- Settings keeps its existing ruled-section skeleton and adopts the same 2 px controls and token roles; spacing and copy do not change.
- The Main composer becomes one rectilinear horizontal grid: a 48 px bar with plus cell, text field, and inline 44 px `Add` cell, separated by spacing and a 2 px inset. Add remains `accent` only when enabled. Field margins, hint, caret behavior, and target sizes stay unchanged.

## Surface changes

### Main view

- Console: primary and secondary buttons, mode track cells/frame, and countdown stepper buttons move from 4/6 px radii to 2 px. No layout or size changes.
- Composer: outer bar and `Add` cell use 2 px radii; the bar stays 48 px tall with its 44 px inset Add cell. Geometry that changes is limited to the corner radius.
- Ledger rows, inline editor, delete target, and banners: remaining 6/4 px radii become 2 px. Row layout, checkboxes, tags, time readout, and hover/focus behavior are unchanged.
- `Done (n)`: add the 10 x 10 hatch swatch as the left marker. The row stays a 44 px toggle with the same label, hover fill, chevron rotation, and fold reveal motion. The chevron moves to the right edge of the row so the left side reads like a Stats legend item. Keyboard and AccessKit behavior are unchanged.
- `Tasks` heading keeps its position and size; the open count uses mono 12.5 px `ink_muted`.

### Settings

- Theme trigger, search field, All/Light/Dark filters, theme rows, and picker popup adopt 2 px radii and the shared token roles. Swatches stay 28 px in the trigger and 20 px in rows, now with 2 px corners.
- Motion, Goal, Sound, and Notifications tracks use the shared 2 px segment and frame geometry.
- Save-path box and import confirmation box use 2 px corners. Banners and all other boxes follow the same radius.
- No section copy, order, controls, or confirmation flow changes.

### Top strip, banners, and window chrome

- Window controls are already square and unchanged.
- Top-strip wordmark, `Focus today`, nav buttons, and hairline are unchanged except any shared text-button/metric treatment already provides.
- Banner boxes move to 2 px corners; layout and copy are unchanged.

### Stats

- No visual redesign. The range track inherits the shared 2 px frame and cell radius. All charts, legends, heatmap, goal bar radius change included in the global geometry, and text remain otherwise untouched.
- The hatch helper must reproduce the existing `Older focus` pixels and legend swatch treatment.

### Focus

- Layout, clock size, state line, picker, controls, and copy stay untouched.
- Focus inherits the 2 px shared button/segment geometry automatically. Its full redesign is a separate next pass, planned only after this pass is accepted, with "very, very sparse" as the starting constraint.

## Preservation and verification

- Unit tests: update or add tests for the shared hatch geometry helper (clipping, 5 px spacing, deterministic marks) and font/contrast tokens. Keep all existing behavior, focus, motion, persistence, transfer, and 124-theme contrast tests passing.
- Static: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo check --target x86_64-pc-windows-gnu`, `cargo build --release`.
- Live verification under Xvfb with fresh captures under `/tmp/opencode/` for light and dark, Full and Reduced motion, at 360 x 520, 430 x 760, 600 px, and wide layouts. Check Main idle/running/done open, Settings and open theme picker, Stats, banners, and Focus unchanged layout. No existing `docs/screenshots/` file is overwritten.
- Manual checks: all controls show 2 px or less radii, hatch appears only in the two documented roles, no layout shift or target shrink, keyboard cycles and clicking still work, theme switching is instant, and Stats remains visually the reference.
- Documentation after approval and implementation: update `DESIGN.md` geometry, hatch, color-role, composer, Done fold, and Settings descriptions; update `README.md` only where behavior or visual rules are stated. The Focus redesign gets its own spec and plan.

## Risks and mitigations

- Broad visual diff touches nearly every screen. Mitigation: changes are limited to radii, shared hatch, and token-role alignment; no layout, copy, behavior, or state changes.
- 124 themes can expose contrast edge cases in new hatch or re-skinned Settings controls. Mitigation: shared tokens only, plus 124-theme contrast assertions and live spot checks in light, dark, and colorful palettes.
- Changing `Done` fold geometry could break keyboard reveal or hit areas. Mitigation: keep the full 44 px row as the target and keep label, state, and motion behavior intact; verify pointer, Tab, and AccessKit labels.
- Focus will still feel busy until its dedicated pass. That is expected and explicitly staged.
