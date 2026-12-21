# Ammolite: Main nav tab and field cleanup

Date: 2026-12-21
Status: approved and implemented

## Why

The top strip has tabs for Stats, Focus, and Settings but no way back to the main timer/task page except `Back` or `Esc` inside each view. Task details also has inconsistent input boxes: the checklist add field is short next to a 44 px `Add` button, the notes counter sits alone under the field, and the fields use different padding/text metrics than every other input in the app.

## Approaches

- **Main tab:** add `Main` as the first of four text tabs in the existing top strip (`Main`, `Stats`, `Focus`, `Settings`) in the same text-button style, rather than switching to an icon bar or segmented control. Lowest visual change and keeps the title strip identity.
- **Fields:** normalize the existing rectilinear fields (1 px `line`, 2 px radius, surface fill, consistent padding and 15 px Medium text) instead of introducing boxed labels or a new input style. Fixes the rows without changing the design system.

## Design

### Main tab

- Top strip nav becomes `Main`, `Stats`, `Focus`, `Settings`; `Main` sits first. Clicking it from Stats, Focus, Settings, or Task details commits any pending edit and returns to the main view, clearing transient view state as the view's own close path does, and focuses the `Main` tab. Clicking it while already on Main just focuses/reveals the tab.
- New `Focus::MainNav` joins the main focus cycle immediately before `StatsNav`; Enter/Space on it returns to Main. Tab order in views stays unchanged.
- Top strip layout and tests extend from three to four nav rects; two-row under 600 px still fits all four at 360 px. One-row focus-line guard behaves as today.
- No active-tab highlight change (all top-strip tabs keep the existing text-button look).

### Field cleanup

- **Task details notes:** put the character counter on the `Notes` heading row, right-aligned, so no stray line sits under the field. Notes field keeps a multiline 5-row area with `surface` fill, 1 px `line` stroke, 2 px radius, 12 px inner padding, 15 px Medium text, and the existing hint/limit behavior.
- **Task details checklist add row:** single-line field and `Add` button both 44 px tall, aligned on the same center line, 8 px gap, field fills the remaining width; text vertically centered with 10 px horizontal padding, font 15 px Medium, same surface/stroke/radius as Notes. Disabled/locked appearance unchanged.
- **Other inputs audit:** ledger inline edit and Stats focus-log inline edit get the same vertical text centering (`Align2::LEFT_CENTER`) so their 44 px boxes match the composer; search, composer, theme picker search, and Stats range fields already follow this pattern. No layout, hit-target, focus-order, or copy changes beyond the tabs and counter position.
- No new palette tokens, fonts, dependencies, or saved-state changes. `Reduced` remains instant.

## Verification

- Unit tests: four-tab layout has no overlap at 360/600/1000 widths; `main_nav_returns_to_main_from_each_view`; focus cycle/order tests updated for `MainNav`; details header/counter rows and 44 px field metrics (pure helpers) if extracted.
- `cargo fmt --all -- --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, Windows target check, `git diff --check`, U+2014 grep.
- Live Xvfb screenshots at 360 x 520, 430 x 760, 600 x 900, 1000 x 760 in light, dark, and Reduced: Main/Stats/Focus/Settings/Task details switching from the top strip, notes and checklist rows, inline edits.
- Not verified: physical HiDPI, real window manager/tray, native Windows/macOS runtime.
