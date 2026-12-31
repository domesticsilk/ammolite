# Settings redesign (2026-12-31)

Owner asked for a cleaner Settings page and no Persian text in app UI copy.
Helium was briefed to design and code it with the design skills fed verbatim,
but its quota was exhausted on both accounts (429/503, confirmed with a
minimal prompt), so the guide took over design and code directly, applying
the same skills:

- antislop (DURING): purpose test per technique; no cards, shadows, pills,
  or gradients; sentence case; delivery gate below.
- anti-slop-design: extreme restraint, delete clutter before adding styling,
  duplication ban (descriptions no longer repeat labels), hairline borders,
  spacing geometry on an 8 px grid, typographic hierarchy over decoration.
- dashboard-designer: scanability and hierarchy; the page answers "where is
  the control" in one scroll, most-used appearance controls first.
- layout-designer: one grid (shared 216 px control column, shared right
  edge), rhythm through repeated row padding and hairlines, hierarchy by
  size/weight/position only.
- typography-expert / design-systems: existing type scale kept (section 16
  SemiBold, label 15 Medium, description 12.5 muted, mono only numeric);
  one row grammar reused everywhere instead of per-section inventions.
- motion-design: no new animation; entry motion and Reduced behavior
  unchanged.

Decisions:
- Five sections: Appearance (Theme, Interface scale, App font, Timer
  design, Motion), Timer (Daily goal, Intervals, Auto-start breaks/focus),
  Alerts (Sound, Notifications, Idle pause), System (Close to tray, Launch
  at login, Automatic updates + version/check/status/restart), Data (Save
  location, Export and import). Appearance controls that were scattered
  across three sections now sit together; goal and intervals share Timer.
- Compact rows put label+description left and the control in a shared
  216 px right column at 500 px content width and up; below that the label
  stacks above a full-width control, so 360 px and 140% scale stay clean.
- Full-width controls (pickers, goal, intervals, data) keep a
  label/description header; picker rows already share one language.
- No section index, search, or tabs: five sections scan in one scroll and
  nothing is hidden from keyboard or find.
- Copy shortened everywhere; descriptions state only what the label does
  not. "Check for updates automatically" becomes "Automatic updates".
- Font picker sample is English only ("Deep work, one task at a time.") and
  the Vazirmatn description is neutral ("Open apertures, even rhythm.").
  The font option and glyph fallback stay; user task titles are user
  content, not app copy. No Arabic-script characters remain in src/ UI
  strings (test fixtures for Unicode tags are not UI copy).
- Focus cycle follows the new visual order exactly.

Antislop gate: PASS tokens only, hairlines, 2 px corners, no
cards/shadows/pills/gradients, sentence case, mono numeric only, 44 px
targets, keyboard cycle in visual order, narrow/140% stacking. PARTIAL:
one dark theme screenshot-checked; 124-theme confidence from token-only
styling plus existing palette AA assertions.
