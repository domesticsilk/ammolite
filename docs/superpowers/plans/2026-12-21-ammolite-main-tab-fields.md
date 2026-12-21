# Main Nav Tab and Field Cleanup Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a `Main` tab as the first top-strip nav item and make the task details fields and other inline inputs consistent 44 px rectilinear controls.

**Architecture:** Top-strip nav arrays and layout move from 3 to 4 items with a new `Focus::MainNav` and `App::open_main`. Task details and inline edit fields switch to shared 44 px field metrics inside `src/ui/details.rs`, `src/ui/ledger.rs`, and `src/ui/stats.rs`.

**Tech Stack:** Rust, egui / eframe 0.37, existing `widgets` and `theme` helpers.

**Spec:** `docs/superpowers/specs/2026-12-21-ammolite-main-tab-fields-design.md`

## Global Constraints

- No new palette tokens, fonts, dependencies, saved-state changes, or layout breakpoints.
- No em dash (U+2014). Do not commit. Never touch `docs/screenshots/` or prior spec/plan files.
- Keep `Reduced` instant; no new animation.
- Existing hit-target sizes, stats/focus/settings key behavior, and view close paths stay intact.

## Review Focus

- Clicking `Main` from each view (Stats, Focus, Settings, Task details) commits a pending edit and clears view-local transient state (session edit, import confirmation, details input, copied feedback).
- Adding a fourth tab must not overlap nav, window buttons, focus line, or drag regions at 360/430/599/600/1000 widths.
- The checklist add row stays usable at 360 px width and while locked by a running timer.
- Inline edit fields keep their existing commit/cancel/focus behavior while gaining centered text.

---

### Task 1: Main nav tab

**Files:** `src/ui/top_strip.rs`, `src/app.rs`

**Interfaces:**
- `NAV_LABELS: [&str; 4] = ["Main", "Stats", "Focus", "Settings"]`; `StripLayout.nav: [Rect; 4]`; `strip_layout(rect, wordmark, focus, nav_widths: [f32; 4])`.
- `Focus::MainNav`; `App::open_main(&mut self, now: i64)`.
- Top-strip click index 0 returns to Main (or focuses/reveals `MainNav` when already there); `Focus::MainNav` Enter/Space calls `open_main`; `focus_cycle` pushes `MainNav` before `StatsNav`.

- [x] **Step 1:** Update top-strip tests for four nav rects: 360 hides the standard focus line but shows a short one; 430 fits focus; 600 and 1000 fit focus and no overlaps.
- [x] **Step 2:** Add app test `main_nav_returns_to_main_from_each_view` covering Stats, Focus, Settings, and Task details, pending edit commit, reveal, and focus.
- [x] **Step 3:** Run `cargo test` and confirm new/updated tests fail.
- [x] **Step 4:** Implement `MainNav`, `open_main`, top-strip index mapping, layout four-rect arrays, and update exact focus-cycle expectations in app tests.
- [x] **Step 5:** Run `cargo test` and confirm all pass.

### Task 2: Field cleanup in Task details and inline edits

**Files:** `src/ui/details.rs`, `src/ui/ledger.rs`, `src/ui/stats.rs`

**Interfaces:**
- Private helpers in `src/ui/details.rs`: `field_frame(p: &Palette) -> Frame`, `notes_count_label(chars: usize) -> String`.
- Notes heading row shows `Notes` left and the character count right; notes field uses 15 px Medium text, 12 px inner margin, 5 rows, surface fill/line stroke/2 px radius.
- Checklist add field uses 15 px Medium text, 10 px horizontal / 11 px vertical margin, `min_size(width, 44)`, `Align2::LEFT_CENTER`, same frame, beside the existing 44 px `Add` button.
- Ledger inline edit and Stats focus-log inline edit add `.align(Align2::LEFT_CENTER)`.

- [x] **Step 1:** Add tests in `src/ui/details.rs` for `notes_count_label` (`0`, `124`, `2000+` clamp) and `checklist_add_field_width(available, add_width)` staying positive at 320/390/560 widths and leaving the 8 px gap.
- [x] **Step 2:** Run `cargo test details` and confirm failures.
- [x] **Step 3:** Implement helpers and layout/field changes.
- [x] **Step 4:** Run `cargo test` and confirm all pass; run `cargo fmt --all`.

### Task 3: Docs and verification

**Files:** `DESIGN.md`, `README.md`, `CHANGELOG.md`, `docs/verification.md`

- [x] **Step 1:** Update `DESIGN.md` top-strip nav list/count and Task details field spec; update `README.md` top-strip stats/nav and task-details bullets; add a 0.4.0 `CHANGELOG.md` bullet.
- [x] **Step 2:** Run `cargo fmt --all -- --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo check --target x86_64-pc-windows-gnu`, `git diff --check`, and U+2014 grep.
- [x] **Step 3:** Live Xvfb checks at 360/430/600/1000 light, dark, and Reduced: Main tab switching from each view, notes counter, checklist add row, inline edit fields. Append the verification round to `docs/verification.md`.
