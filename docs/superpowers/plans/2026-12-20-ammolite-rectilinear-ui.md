# Ammolite Rectilinear UI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Execute natively in this session; do not commit because the branch already carries uncommitted owner work.

**Goal:** Apply the Stats visual language (2 px rectilinear controls, shared semantic hatch, strict token roles) to Main, Settings, and shared chrome, while leaving Focus layout and all behavior unchanged.

**Architecture:** Put the shared corner radius and hatch painter in `src/ui/widgets.rs`, replace every 4/6 px control radius with that constant, restyle the Settings theme picker using only existing palette tokens, and add the hatch swatch and mono counts to the Main ledger. Stats data and charts stay untouched; Focus only inherits shared control geometry.

**Tech Stack:** Rust, egui/eframe, existing `Palette` tokens, existing motion helpers, egui shape inspection in unit tests.

**Spec:** `docs/superpowers/specs/2026-12-20-ammolite-rectilinear-ui-design.md`

## Global Constraints

- No U+2014 em dash in source, docs, or copy.
- Preserve 124-theme behavior and every palette value in `src/theme_catalog.rs`.
- No new dependencies, palette tokens, fonts, shadows, glows, gradients, loops, theme color crossfades, or chart animation.
- Preserve 44 px targets, 430 x 760 default, 360 x 520 minimum, 600 px strip and 780 px content breakpoints.
- Do not change copy, shortcuts, focus cycles, AccessKit roles/labels, persistence, or import/export behavior.
- Do not overwrite `docs/screenshots/`; live captures go under `/tmp/opencode/`.
- Do not commit; working tree has uncommitted bugfixes, motion work, and owner theme-picker changes.

## Review Focus

- `Older focus` tower and legend hatch must render at the same 5 px diagonal spacing, clipped to the segment or 10 x 10 swatch. Pinned by `hatch_lines_follow_5px_diagonal_grid` and a live Stats capture.
- Theme rows must keep keyboard cursor and applied-theme states distinguishable, including when both are true and across all 124 themes. Pinned by `theme_row_cursor_and_current_states_use_distinct_tokens` and the 124-theme contrast test.
- The `Done (n)` fold must keep the full row as its 44 px target, keep chevron and label from overlapping, and keep the AccessKit label. Pinned by `done_fold_layout_keeps_label_and_chevron_separate`.
- Every rectangular control must stay at or below a 2 px radius, except the circular dial. Checked by the live capture check and source grep for stale 4/6 px radii.
- Focus layout must not shift. Checked by comparing Focus live captures before and after at 430 x 760 and 1000 x 720.

---

### Task 1: Shared corner constant, hatch helper, and global geometry

**Files:**
- Modify: `src/ui/widgets.rs`
- Modify: `src/ui/stats.rs`
- Modify: `src/ui/console.rs`
- Modify: `src/theme.rs`
- Test: inline tests in `src/ui/widgets.rs` and `src/theme.rs`

**Interfaces:**
- Produces: `widgets::CORNER: u8 = 2`
- Produces: `widgets::paint_hatch(painter: &Painter, rect: Rect, p: &Palette)`
- Produces: `widgets::hatch_swatch(painter: &Painter, rect: Rect, p: &Palette)`
- Produces: `widgets::hatch_lines(rect: Rect) -> Vec<[Pos2; 2]>` (private, used by painter and test)

- [ ] **Step 1: Write the failing hatch geometry test in `src/ui/widgets.rs`**

```rust
#[test]
fn hatch_lines_follow_5px_diagonal_grid() {
    let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(10.0, 10.0));
    let lines = hatch_lines(rect);
    assert_eq!(lines.len(), 4);
    for (index, [a, b]) in lines.iter().enumerate() {
        let offset = -10.0 + 5.0 * index as f32;
        assert_eq!(*a, Pos2::new(10.0 + offset, 30.0));
        assert_eq!(*b, Pos2::new(20.0 + offset, 20.0));
    }
    assert!(hatch_lines(Rect::NOTHING).is_empty());
}
```

- [ ] **Step 2: Run the test and see it fail because `hatch_lines` does not exist**

Run: `cargo test --lib ui::widgets::tests::hatch_lines_follow_5px_diagonal_grid`
Expected: compile error naming `hatch_lines`.

- [ ] **Step 3: Implement the shared constant and hatch helpers in `src/ui/widgets.rs`**

Add `pub(crate) const CORNER: u8 = 2;`. Move the clipping loop from `stats::paint_hatch` into `hatch_lines` using the exact current offsets: start at `-rect.height()`, step by `5.0`, stop when `offset < rect.width()`, endpoints `(left + offset, bottom)` to `(left + offset + height, top)`. `paint_hatch` paints each line with `Stroke::new(1.0, p.ink_muted)` inside `painter.with_clip_rect(rect)`. `hatch_swatch` fills `rect` with `p.line` at `CornerRadius::same(CORNER)` then calls `paint_hatch`. Remove `stats::paint_hatch` and make Stats call `widgets::paint_hatch` for tower segments and `widgets::hatch_swatch` for the `Older focus` legend swatch.

- [ ] **Step 4: Replace every 4/6 px rectangular radius with `widgets::CORNER`**

Replace radii in `widgets::button`, `widgets::segment_sized`, and `widgets::segmented_track`; `theme.rs` `window_corner_radius`, `menu_corner_radius`, and per-widget corner radius; `console.rs` mode-track frame and `step_button`; `ledger.rs` composer bar and Add cell (`quick_add`); `stats.rs` goal progress bar radius from `4.0` to `1.0`. Keep 0 px window controls, 1 px tiny markers, 2 px heatmap cells/checkboxes/swatches, and the circular dial geometry. Remove now-unused `CornerRadius` imports if any.

- [ ] **Step 5: Add 124-theme token contrast assertions in `src/theme.rs`**

Extend `all_catalog_themes_meet_wcag_aa_and_split_accent_rest` with `ink` on `line` and `bg` on `ink` assertions at 4.5:1.

- [ ] **Step 6: Run targeted and full tests**

Run: `cargo test --lib ui::widgets::tests::hatch_lines_follow_5px_diagonal_grid` and `cargo test`
Expected: PASS, including all theme contrast tests.

---

### Task 2: Main ledger composer, counts, and Done fold hatch swatch

**Files:**
- Modify: `src/ui/ledger.rs`
- Test: inline tests in `src/ui/ledger.rs`

**Interfaces:**
- Consumes: `widgets::CORNER`, `widgets::hatch_swatch`, `widgets::paint_hatch`
- Produces: private `DoneFoldLayout { swatch: Rect, label_x: f32, chevron_center: Pos2 }` and `done_fold_layout(rect: Rect) -> DoneFoldLayout`

- [ ] **Step 1: Write the failing Done fold geometry test**

```rust
#[test]
fn done_fold_layout_keeps_label_and_chevron_separate() {
    let row = Rect::from_min_size(Pos2::new(20.0, 100.0), Vec2::new(300.0, ROW_HEIGHT));
    let layout = done_fold_layout(row);
    assert_eq!(layout.swatch, Rect::from_min_size(Pos2::new(30.0, 119.0), Vec2::splat(10.0)));
    assert_eq!(layout.label_x, 48.0);
    assert_eq!(layout.chevron_center.x, 304.0);
    assert!(layout.chevron_center.x - 4.0 > layout.label_x + 80.0);
    assert_eq!(layout.chevron_center.y, row.center().y);
}
```

- [ ] **Step 2: Run it and see it fail because `done_fold_layout` does not exist**

Run: `cargo test --lib ui::ledger::tests::done_fold_layout_keeps_label_and_chevron_separate`
Expected: compile error naming `done_fold_layout`.

- [ ] **Step 3: Implement the Done fold layout and restyle `section` and `done_fold`**

Use swatch at `(rect.left() + 10.0, rect.center().y - 5.0)` size 10 x 10, label at `swatch.right() + 8.0`, chevron at `(rect.right() - 16.0, rect.center().y)`. Keep the full 44 px row clickable, same hover fill at 2 px radius, same 160 ms chevron rotation, and same AccessKit label and toggle behavior. Paint the swatch with `widgets::hatch_swatch`; draw the label as a `LayoutJob` with `Done (` in 13.5 Medium sans, the count in 12.5 Medium mono, and `)` in 13.5 Medium sans, all in the existing animated label color. Use `mono(Weight::Medium, 12.5)` for the `{open_count} open` readout in the Tasks heading. Keep composer geometry and behavior, only changing radii to `widgets::CORNER`.

- [ ] **Step 4: Run ledger tests and full tests**

Run: `cargo test --lib ui::ledger::tests` and `cargo test`
Expected: PASS.

---

### Task 3: Settings picker and fields exact token roles

**Files:**
- Modify: `src/ui/settings.rs`
- Test: inline test in `src/ui/settings.rs`

**Interfaces:**
- Consumes: `widgets::CORNER`, `widgets::hatch_swatch` (not used here), `widgets::state_times`, `motion::mix_state`
- Produces: no exported API; restyles `theme_trigger`, `filter_button`, `theme_row`, `theme_popup`, and `paint_swatch`.

- [ ] **Step 1: Write the failing theme-row state rendering test**

Render three separate rows in one egui pass with `install_fonts`: current only, highlighted only, and both. Collect `Shape::Rect` fills. Assert the highlighted row paints a filled rect equal to `p.ink`, the current-only row paints a `p.bg` fill with a 1 px `p.line` stroke, the current-only render paints one accent bar rect (`p.accent`, 2 px wide), and the both-current-and-highlighted render paints no accent bar while still drawing a check mark in `p.bg`. Use distinct widths/positions or one row per pass if needed to distinguish shapes.

- [ ] **Step 2: Run it and see it fail against the old blended radii/fills**

Run: `cargo test --lib ui::settings::tests::theme_row_cursor_and_current_states_use_distinct_tokens`
Expected: FAIL because the old row paints mixed surface/bg fills and always draws the accent bar for current.

- [ ] **Step 3: Implement the exact Settings styles**

- `paint_swatch`: radius `CORNER`.
- `theme_trigger`: radius `CORNER`; `surface` fill; stroke `ink_muted` when open, else `mix(line, ink_muted, hover_t.max(press_t))`; open flips the chevron; no accent.
- Search field in `theme_popup`: frame `bg` fill, `line` stroke, radius `CORNER`; after `.show`, if `search_response.has_focus()`, paint a 1 px `ink_muted` inside stroke over the same rect and radius.
- `filter_button`: radius `CORNER`; active paints `ink` fill with hover/press mixes already present and `bg` text; inactive is transparent with `line` stroke and `ink_muted` text, hovering to `surface` fill, `ink_muted` stroke, and `ink` text.
- `theme_row`: radius `CORNER`. Highlighted (keyboard/search cursor) paints `ink` fill, no border, `bg` text, SemiBold. Current without highlight paints `bg` fill, 1 px `line` stroke, `ink` SemiBold text, 2 x 26 px `accent` bar at `left + 3`, `top + 9`, radius 1, and check mark in `ink`. Other rows are transparent at rest; hover/press fades in a `bg` overlay over `surface` using existing `state_times` and paints a 1 px `line` stroke, with `ink` Medium text. Current + highlighted uses the `ink` block, `bg` text, check mark in `bg`, and omits the accent bar. Swatches keep their own border, 20 px size, and radius.
- Popup frame: radius `CORNER`, `surface` fill, 1 px `line` stroke, no shadow. Keep 12 px padding, 6 px row gap, 44 px rows, search/filter geometry, focus handling, and AccessKit labels unchanged.

- [ ] **Step 4: Run settings tests and full tests**

Run: `cargo test --lib ui::settings::tests` and `cargo test`
Expected: PASS.

---

### Task 4: Docs, full static verification, and live visual check

**Files:**
- Modify: `DESIGN.md`
- Modify: `README.md`
- No product behavior files beyond Tasks 1 to 3.

- [ ] **Step 1: Update `DESIGN.md` and `README.md`**

Describe the 2 px radius rule and exceptions, shared hatch helper and its two roles (`Older focus` and Done fold), strict Settings picker state roles, mono counts, rectilinear composer, and the fact that all charts/data are unchanged. Remove stale references to 6/4 px composer, button, field, or tick radii. Do not add em dashes. Do not overwrite screenshots.

- [ ] **Step 2: Run static checks**

Run in `/home/cecropia/projects/ammolite`:
`cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test --quiet`; `cargo check --target x86_64-pc-windows-gnu`; `cargo build --release`.
Expected: all pass; no warnings. Also grep `CornerRadius::same(4\|6)` and `.corner_radius(4\|6)` under `src` and expect no matches.

- [ ] **Step 3: Live Xvfb verification**

Use `/tmp/opencode/verify10/harness.py` and the running display `:99` with a fresh release binary and a fresh data directory under `/tmp/opencode/verify11/`. Capture light and dark at 430 x 760, plus 360 x 520, 600 x 900, and 1000 x 720 wide. Cover Main idle, Main with tasks and Done fold open, Main running, Settings top, Settings open theme picker with highlight on a different theme than current, Settings open picker with current + highlighted same row, Stats, and Focus view at 430 and 1000 for before/after layout comparison. Also capture Reduced motion instantly opening the picker. Inspect every capture as an image and check:

- 2 px corners on controls, composer, Add, rows, trigger, popup, filters; square window controls; dial unchanged.
- Hatch appears only in `Older focus` towers/legend and the Done fold swatch.
- Theme trigger, filter, highlighted row, current row, and search focus match the spec states in light and dark.
- Done fold label, count, swatch, and right chevron do not overlap at 360 px.
- No layout shift in Focus; no behavior or copy regressions.

- [ ] **Step 4: Final report**

Report changed files, exact commands and results, live capture directory, any remaining caveat (Windows runtime not available, only `cargo check --target x86_64-pc-windows-gnu`). Do not commit.
