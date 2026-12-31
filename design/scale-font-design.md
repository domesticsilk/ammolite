# Interface scale and app font: design decisions

Owner request: Settings controls for interface scale and app font. Implemented
directly (not via Helium) per owner instruction for this task.

## Decisions

- **Scale range 80 to 140 percent, 10-point steps.** Seven stops cover
  laptop-dense to low-vision without turning the stepper into a slider hunt;
  10 points matches browser zoom increments and egui's own zoom step.
  Persisted as `Settings.ui_scale_percent` (serde default 100, normalized by
  clamp + snap on load so a hand-edited file cannot go off-grid).
- **Stepper, not segmented track.** Seven percent labels in a segmented
  track would clip at 140% in a 360 px window (about 257 pt effective); a
  `−` / mono percent / `+` hairline stepper survives every width and matches
  the Daily goal stepper language. `Reset to 100%` appears only while scaled.
- **Persisted setting is the single source of truth.** egui's built-in
  keyboard zoom (`Options.zoom_with_keyboard`, on by default, unpersisted)
  is disabled in `sync_style`; Ctrl/Cmd `+`, `-`, `0` route through
  `App::step_ui_scale` / `reset_ui_scale`, the same setters as the stepper.
  Zoom applies on startup and immediately on change, mini mode included
  (verified at 140% in the 260 x 180 minimum: clock and Start fit).
- **Font set: Instrument Sans, Vazirmatn, Atkinson Hyperlegible, Spline
  Sans Mono.** Instrument Sans stays default and identity. Vazirmatn gives
  Persian and Latin one voice for Persian task titles. Atkinson Hyperlegible
  letterforms are shaped for legibility. Spline Sans Mono as full UI font is
  the instrument voice at zero added bytes. IBM Plex Serif was evaluated and
  rejected: about 656 KB for four weights against about 601 KB for Vazirmatn
  plus Atkinson together. Few families done well over a font zoo.
- **Spline Sans Mono stays the numeric/clock face** for every UI font choice;
  the instrument identity does not move.
- **Weight substitutions, documented:** Atkinson ships Regular/Bold only, so
  Medium reads Regular and SemiBold reads Bold. Spline Sans Mono has no
  Regular, so Regular reads Medium.
- **Fallback chain:** chosen face, then Vazirmatn, then Instrument Sans, then
  egui defaults. Persian glyphs render shaped in task titles under every app
  font instead of boxes. egui has no bidirectional reordering, so
  mixed-direction lines and right-to-left paragraph order remain imperfect;
  stated in DESIGN.md, not hidden.
- **Picker previews are real:** each row's label and sample line render in
  the candidate face through named preview families, like the Timer design
  picker's live previews. No fake images.
- **No shortcut-legend change:** the Main footer legend stays task-focused;
  zoom shortcuts are documented in the Settings field description and the
  keyboard reference.

## Assets

Added under `assets/fonts/`, all SIL OFL 1.1 with license files, sizes
HEAD-checked before download:

- Vazirmatn Regular/Medium/SemiBold/Bold: 122,752 / 122,656 / 122,920 /
  123,036 bytes, plus `OFL-Vazirmatn.txt` 4,391.
- Atkinson Hyperlegible Regular/Bold: 54,348 / 55,256 bytes, plus
  `OFL-AtkinsonHyperlegible.txt` 4,352.
- Total added: 609,711 bytes embedded in the binary.

## Verification

- `cargo fmt --check`, `cargo test --locked` (394 passed),
  `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`.
- Live Xvfb with isolated seeded data: Settings Appearance (light), scale
  80/100/110/120/140 on Main, 360 px window at 140%, mini at 140% default
  and 260 x 180 minimum, Main in each font, Vazirmatn dark, Plan wide in
  Vazirmatn and Atkinson. Ctrl+= twice persisted 120, Ctrl+0 reset to 100,
  stepper mouse and keyboard (arrows, Enter reset) exercised, font row click
  persisted and relaunch applied both settings.
- Antislop gate: tokens only, hairlines, 2 px corners, no cards/shadows/
  pills/gradients, sentence case, mono percent readout, 44 px targets,
  radio semantics with AccessKit labels, keyboard cycle updated, empty and
  extreme states checked by screenshot. Partial: one dark theme
  screenshot-checked; 124-theme confidence from token-only styling and
  existing palette AA assertions.
