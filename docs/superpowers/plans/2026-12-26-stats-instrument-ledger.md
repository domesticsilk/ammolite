# Stats Instrument Ledger Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add `Focus mix`, `Session lengths`, and `Weekday rhythm` to Stats, replace the `Last 7 days` mini row, and rework `Daily goal` and `Highlights` into the approved Instrument Ledger direction.

**Architecture:** Pure calculations live in `src/stats.rs` as range-filtered or all-history aggregators with deterministic ordering and saturating arithmetic. Painted blocks and their measured-fit helpers live in `src/ui/stats.rs`; new charts are hover/AccessKit `Role::Label` regions outside the Tab ring. Existing motion helpers, tokens, and `content` layout carry the new blocks.

**Tech Stack:** Rust 2021, egui/eframe 0.37, chrono, existing palette and motion helpers, no new crates.

**Spec:** `docs/superpowers/specs/2026-12-26-stats-instrument-ledger-design.md`

## Global Constraints

- Work locally on `main`; no push, tag, release, workflow dispatch, or deploy.
- Never touch, stage, or commit user-owned `docs/screenshots/` changes: modified `13-settings-light.png`, `14-settings-dark-reduced.png`, `15-settings-wide.png`, `21-settings-copied.png`, or untracked `52-theme-picker-open-light.png` through `60-theme-picker-scroll-reveal.png`.
- No data-model or `state.json` schema changes, no persisted Stats range, no new range tab, no new dependency, and no session recording/editing changes.
- Derive every new number from `state.day_log` and `state.sessions`; `FocusSession` has no time-of-day data, so no start-time encoding.
- No Tab-ring additions; new charts are hover and AccessKit `Role::Label` only. Preserve focus cycle, shortcuts, timer semantics, persistence, 44 px interactive targets, and `Reduced` motion endpoints.
- Palette tokens stay unchanged. Never use moss (`rest`) for mode/category encoding; line/hatch motif uses `line` with `ink_muted`. No shadows, gradients, uppercase labels, new motion hooks, or looping animation.
- Keep warm paper, hairlines, 1 px or 2 px radii, square-ended ring ticks, and the 560 px content column. Numeric readouts use Spline Sans Mono; labels and prose use Instrument Sans.
- Use only existing `SLOW`/`FADE` motion plus the existing view `entry` progress; `Reduced` renders every endpoint instantly.
- No `U+2014` em dash anywhere. In Rust strings use the existing `\u{2026}` ellipsis and `\u{b7}` middle-dot escapes where code composes copy.
- Preserve empty, legacy-only, zero-second, malformed-day, and extreme imported `u64` values without panic or overflow.
- Each task runs `cargo fmt --all`, its targeted test filter, `cargo clippy --locked --all-targets -- -D warnings`, then commits only its named files.

## Review Focus

- Tiny positive mode slices beside an extreme slice (`u64::MAX`): the ring still allocates all 48 ticks and gives every positive slice at least one tick, never dropping the tiny slice to zero; pinned by `apportion_mix_ticks_keeps_positive_slices_and_sums_to_48` in Task 1.
- Legacy-only and extreme `u64` session lengths: even median averaging and the axis above the 720 minute ladder must not overflow or divide by zero, and the axis saturates safely; pinned by `session_lengths_handles_extreme_values_and_axis_ladder` in Task 2.
- Malformed `day_log` keys and saturating weekday totals: weekday rhythm ignores bad keys, keeps all seven Monday-first columns, and never panics or wraps totals; pinned by `weekday_rhythm_is_monday_first_and_counts_active_days` and `weekday_rhythm_empty_and_saturating_totals` in Task 3.
- A very small nonzero Daily goal fraction: only the first cells receive partial fill and no cell reads as full before its turn; pinned by `goal_cells_graduate_and_preserve_accessibility_text` in Task 7.
- Long Highlights values at exactly 360 px content width: the grid must fall back to single rows instead of clipping, while fitting values at 390 px use two columns; pinned by `highlights_grid_requires_width_and_fitting_values` and `highlights_block_uses_grid_at_390_and_rows_at_320` in Task 8.

---

### Task 1: Focus mix pure aggregation

**Files:**
- Modify: `src/stats.rs` (types, `mode_mix`, `apportion_mix_ticks`, unit tests)
- Test: `src/stats.rs` tests module

**Interfaces:**
- Consumes: `StateFile`, `StatsRange`, `summarize`, existing `range_days`/`parse_day`, `crate::timer::Mode`.
- Produces: `pub const MIX_TICKS: u32 = 48`; `pub enum ModeMixKind` (derives `Clone, Copy, Debug, PartialEq, Eq`) with `pub const ALL: [ModeMixKind; 4]` and `label(self) -> &'static str`; `pub struct ModeMixSlice { pub kind: ModeMixKind, pub secs: u64 }` (derives `Clone, Debug, PartialEq, Eq`); `pub struct ModeMix { pub slices: Vec<ModeMixSlice>, pub total_secs: u64 }` (derives `Clone, Debug, PartialEq, Eq`) with `top_slice(&self) -> Option<&ModeMixSlice>`; `pub fn mode_mix(state: &StateFile, range: StatsRange, now: i64) -> ModeMix`; `pub fn apportion_mix_ticks(secs: &[u64], total_ticks: u32) -> Vec<u32>`.

- [ ] **Step 1: Write the failing tests**

Add to `src/stats.rs` tests module, plus helper:

```rust
fn mode_session(day: &str, secs: u64, mode: Mode) -> FocusSession {
    let mut session = session(day, secs, &[]);
    session.mode = mode;
    session
}

#[test]
fn mode_mix_groups_fixed_order_ties_and_legacy() {
    let now = local_ts(2026, 1, 3);
    let mut state = StateFile::default();
    state.day_log.insert("2026-01-03".into(), 1500);
    state.sessions = vec![
        mode_session("2026-01-03", 600, Mode::Flowtime),
        mode_session("2026-01-03", 600, Mode::Pomodoro),
        mode_session("2026-01-03", 0, Mode::Countdown),
        mode_session("2026-01-02", 900, Mode::Pomodoro),
    ];
    let mix = mode_mix(&state, StatsRange::Today, now);
    assert_eq!(
        mix.slices,
        vec![
            ModeMixSlice { kind: ModeMixKind::Pomodoro, secs: 600 },
            ModeMixSlice { kind: ModeMixKind::Flowtime, secs: 600 },
            ModeMixSlice { kind: ModeMixKind::OlderFocus, secs: 300 },
        ]
    );
    assert_eq!(mix.total_secs, 1500);
    assert_eq!(mix.top_slice().map(|slice| slice.kind), Some(ModeMixKind::Pomodoro));
    let seven = mode_mix(&state, StatsRange::SevenDays, now);
    assert_eq!(seven.slices[0], ModeMixSlice { kind: ModeMixKind::Pomodoro, secs: 1500 });
    assert!(seven.slices.iter().all(|slice| slice.kind != ModeMixKind::Countdown));
}

#[test]
fn mode_mix_empty_legacy_only_and_saturation() {
    let now = local_ts(2026, 1, 3);
    let empty = mode_mix(&StateFile::default(), StatsRange::AllTime, now);
    assert!(empty.slices.is_empty());
    assert_eq!(empty.total_secs, 0);
    assert_eq!(empty.top_slice(), None);

    let mut legacy = StateFile::default();
    legacy.day_log.insert("2026-01-03".into(), 3600);
    assert_eq!(
        mode_mix(&legacy, StatsRange::Today, now).slices,
        vec![ModeMixSlice { kind: ModeMixKind::OlderFocus, secs: 3600 }]
    );

    let mut big = StateFile::default();
    big.day_log.insert("2026-01-03".into(), u64::MAX);
    big.sessions = vec![
        mode_session("2026-01-03", u64::MAX, Mode::Pomodoro),
        mode_session("2026-01-03", u64::MAX, Mode::Pomodoro),
    ];
    let mix = mode_mix(&big, StatsRange::Today, now);
    assert_eq!(mix.slices, vec![ModeMixSlice { kind: ModeMixKind::Pomodoro, secs: u64::MAX }]);
    assert_eq!(mix.total_secs, u64::MAX);
}

#[test]
fn apportion_mix_ticks_keeps_positive_slices_and_sums_to_48() {
    assert_eq!(apportion_mix_ticks(&[], 48), Vec::<u32>::new());
    assert_eq!(apportion_mix_ticks(&[0, 0], 48), vec![0, 0]);
    assert_eq!(apportion_mix_ticks(&[120], 48), vec![48]);
    assert_eq!(apportion_mix_ticks(&[50, 25, 25], 48), vec![24, 12, 12]);
    assert_eq!(apportion_mix_ticks(&[0, 1], 48), vec![0, 48]);
    assert_eq!(apportion_mix_ticks(&[1, 1, 1, 2], 48), vec![10, 10, 9, 19]);
    assert_eq!(apportion_mix_ticks(&[u64::MAX, 1], 48), vec![47, 1]);
    assert_eq!(apportion_mix_ticks(&[4_000_000, 1, 1], 48), vec![46, 1, 1]);
    assert_eq!(apportion_mix_ticks(&[1, 2, 3], 12), vec![2, 4, 6]);
    for secs in [vec![u64::MAX, 1], vec![4_000_000, 1, 1], vec![1, 1, 1, 2]] {
        let ticks = apportion_mix_ticks(&secs, 48);
        assert_eq!(ticks.iter().sum::<u32>(), 48, "{secs:?} -> {ticks:?}");
        for (index, &secs) in secs.iter().enumerate() {
            if secs > 0 {
                assert!(ticks[index] >= 1, "{secs:?} -> {ticks:?}");
            }
        }
    }
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked stats::tests::mode_mix` and `cargo test --locked stats::tests::apportion_mix_ticks`
Expected: compile errors for missing `ModeMix`, `ModeMixKind`, `ModeMixSlice`, `mode_mix`, and `apportion_mix_ticks`.

- [ ] **Step 3: Implement the pure Focus mix API in `src/stats.rs`**

Add `use crate::timer::Mode;`. Define `MIX_TICKS`, `ModeMixKind` (`Pomodoro`, `Flowtime`, `Countdown`, `OlderFocus`), `ALL` in that fixed order, and `label()` returning `"Pomodoro"`, `"Flowtime"`, `"Countdown"`, or `OLDER_FOCUS_LABEL`. Define the slice and mix structs; `top_slice()` iterates in slice order and replaces only on strictly greater `secs`, so ties keep the earlier kind.

`mode_mix`: use `range_days(range, now)` with the same local-day filter as `summarize`; sum positive in-range sessions per mode into `[u64; 3]` using `saturating_add`; call `summarize(state, range, now).legacy_secs`; emit only positive slices in fixed order with `OlderFocus` last when legacy is positive; total is the saturating sum of emitted slices.

`apportion_mix_ticks`: with zero ticks or zero `u128` total return zeros. Compute exact integer quotas `floor_i = secs_i * total_ticks / total` and `rem_i = secs_i * total_ticks % total` in `u128`. Start counts at `max(floor_i, 1)` for positive slices and 0 for zero slices. If the sum exceeds `total_ticks`, decrement the largest count greater than one (earliest slice on ties) until equal. While the sum is below `total_ticks`, increment the slice with the largest remainder among those below `ceil_i = (numerator + total - 1) / total`, earliest slice on ties; this preserves exact integer shares and fills the remainder deterministically. If the sum is still below `total_ticks` after all eligible slices reach `ceil_i` (only possible when `total_ticks < positive_count`), leave the capped allocation instead of panicking.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked stats::tests::mode_mix` and `cargo test --locked stats::tests::apportion_mix_ticks`
Expected: all three new tests pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/stats.rs
git commit -m "feat(stats): add mode mix aggregation"
```

---

### Task 2: Session lengths pure aggregation

**Files:**
- Modify: `src/stats.rs` (types, `session_lengths`, `nice_session_axis`, tests)
- Test: `src/stats.rs` tests module

**Interfaces:**
- Consumes: `StateFile`, `StatsRange`, `range_days`, `Mode`.
- Produces: `pub struct SessionLengthRow { pub mode: Mode, pub count: usize, pub min_secs: u64, pub median_secs: u64, pub max_secs: u64 }` and `pub struct SessionLengths { pub rows: Vec<SessionLengthRow>, pub axis_max_secs: u64 }` (both derive `Clone, Debug, PartialEq, Eq`); `pub fn session_lengths(state: &StateFile, range: StatsRange, now: i64) -> SessionLengths`; `pub fn nice_session_axis(max_secs: u64) -> u64`.

- [ ] **Step 1: Write the failing tests**

Add to `src/stats.rs` tests module:

```rust
#[test]
fn session_lengths_groups_modes_medians_and_range() {
    let now = local_ts(2026, 1, 3);
    let mut state = StateFile::default();
    state.sessions = vec![
        mode_session("2026-01-03", 300, Mode::Countdown),
        mode_session("2026-01-03", 1500, Mode::Pomodoro),
        mode_session("2026-01-03", 900, Mode::Pomodoro),
        mode_session("2026-01-03", 0, Mode::Flowtime),
        mode_session("2026-01-02", 1200, Mode::Flowtime),
    ];
    let today = session_lengths(&state, StatsRange::Today, now);
    assert_eq!(
        today.rows,
        vec![
            SessionLengthRow { mode: Mode::Pomodoro, count: 2, min_secs: 900, median_secs: 1200, max_secs: 1500 },
            SessionLengthRow { mode: Mode::Countdown, count: 1, min_secs: 300, median_secs: 300, max_secs: 300 },
        ]
    );
    assert_eq!(today.axis_max_secs, 1800);
    let all = session_lengths(&state, StatsRange::AllTime, now);
    assert_eq!(
        all.rows.iter().map(|row| row.mode).collect::<Vec<_>>(),
        vec![Mode::Pomodoro, Mode::Flowtime, Mode::Countdown]
    );
    assert_eq!(all.axis_max_secs, 1800);
    let empty = session_lengths(&StateFile::default(), StatsRange::AllTime, now);
    assert!(empty.rows.is_empty());
    assert_eq!(empty.axis_max_secs, 0);
}

#[test]
fn session_lengths_handles_extreme_values_and_axis_ladder() {
    let now = local_ts(2026, 1, 3);
    let mut state = StateFile::default();
    state.sessions = vec![
        mode_session("2026-01-03", u64::MAX - 1, Mode::Pomodoro),
        mode_session("2026-01-03", u64::MAX, Mode::Pomodoro),
    ];
    let lengths = session_lengths(&state, StatsRange::Today, now);
    let row = &lengths.rows[0];
    assert_eq!(row.count, 2);
    assert_eq!(row.min_secs, u64::MAX - 1);
    assert_eq!(row.median_secs, u64::MAX - 1);
    assert_eq!(row.max_secs, u64::MAX);
    assert_eq!(lengths.axis_max_secs, u64::MAX);

    assert_eq!(nice_session_axis(0), 0);
    assert_eq!(nice_session_axis(1), 300);
    assert_eq!(nice_session_axis(300), 300);
    assert_eq!(nice_session_axis(301), 600);
    assert_eq!(nice_session_axis(2700), 2700);
    assert_eq!(nice_session_axis(43200), 43200);
    assert_eq!(nice_session_axis(43201), 46800);
    assert_eq!(nice_session_axis(46800), 46800);
    assert_eq!(nice_session_axis(46801), 50400);
    assert_eq!(nice_session_axis(u64::MAX), u64::MAX);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked stats::tests::session_lengths`
Expected: compile errors for missing `session_lengths`, `SessionLengths`, `SessionLengthRow`, and `nice_session_axis`.

- [ ] **Step 3: Implement the Session lengths API in `src/stats.rs`**

Filter `state.sessions` to in-range rows with `secs > 0`, group durations by `Mode`, and emit rows only for modes with at least one session in fixed order Pomodoro, Flowtime, Countdown. Sort each mode's durations ascending; odd count takes the middle value, even count averages the two middle values as `(a as u128 + b as u128) / 2` with `.min(u64::MAX as u128) as u64`. Track min, max, count with saturating operations. `axis_max_secs` is `nice_session_axis` of the largest row `max_secs`, or 0 with no rows.

`nice_session_axis`: return 0 for zero. Let `minutes = max_secs.div_ceil(60)` (saturating ceiling division). For `minutes <= 720`, return the first ladder value in `[5, 10, 15, 30, 45, 60, 90, 120, 180, 240, 360, 480, 720]` multiplied by 60 that is at least `minutes`. Above 720, return `minutes.div_ceil(60).saturating_mul(3600)` so extreme values saturate without panic.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked stats::tests::session_lengths`
Expected: both new tests pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/stats.rs
git commit -m "feat(stats): add session length aggregation"
```

---

### Task 3: Weekday rhythm pure aggregation

**Files:**
- Modify: `src/stats.rs` (types, `weekday_rhythm`, tests)
- Test: `src/stats.rs` tests module

**Interfaces:**
- Consumes: `StateFile`, existing `parse_day`.
- Produces: `pub struct WeekdayBar { pub label: &'static str, pub long_label: &'static str, pub secs: u64, pub active_days: usize }` and `pub struct WeekdayRhythm { pub days: [WeekdayBar; 7], pub total_secs: u64, pub active_days: usize, pub max_secs: u64 }` (both derive `Clone, Debug, PartialEq, Eq`); `pub fn weekday_rhythm(state: &StateFile) -> WeekdayRhythm`.

- [ ] **Step 1: Write the failing tests**

Add to `src/stats.rs` tests module:

```rust
#[test]
fn weekday_rhythm_is_monday_first_and_counts_active_days() {
    let mut state = StateFile::default();
    state.day_log.insert("2026-01-05".into(), 100);
    state.day_log.insert("2026-01-04".into(), 200);
    state.day_log.insert("2026-01-07".into(), 300);
    state.day_log.insert("2026-01-12".into(), 50);
    state.day_log.insert("bad-day".into(), 999);
    state.day_log.insert("2026-01-06".into(), 0);
    let rhythm = weekday_rhythm(&state);
    let labels: Vec<_> = rhythm.days.iter().map(|day| day.label).collect();
    let long: Vec<_> = rhythm.days.iter().map(|day| day.long_label).collect();
    assert_eq!(labels, ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
    assert_eq!(long, ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]);
    assert_eq!(rhythm.days[0].secs, 150);
    assert_eq!(rhythm.days[0].active_days, 2);
    assert_eq!(rhythm.days[2].secs, 300);
    assert_eq!(rhythm.days[6].secs, 200);
    assert_eq!(rhythm.days[1].secs, 0);
    assert_eq!(rhythm.total_secs, 650);
    assert_eq!(rhythm.active_days, 4);
    assert_eq!(rhythm.max_secs, 300);
}

#[test]
fn weekday_rhythm_empty_and_saturating_totals() {
    let empty = weekday_rhythm(&StateFile::default());
    assert_eq!(empty.days.len(), 7);
    assert!(empty.days.iter().all(|day| day.secs == 0 && day.active_days == 0));
    assert_eq!(empty.total_secs, 0);
    assert_eq!(empty.active_days, 0);
    assert_eq!(empty.max_secs, 0);

    let mut sat = StateFile::default();
    sat.day_log.insert("2026-01-05".into(), u64::MAX);
    sat.day_log.insert("2026-01-06".into(), u64::MAX);
    let rhythm = weekday_rhythm(&sat);
    assert_eq!(rhythm.total_secs, u64::MAX);
    assert_eq!(rhythm.max_secs, u64::MAX);
    assert_eq!(rhythm.days[0].secs, u64::MAX);
    assert_eq!(rhythm.days[1].secs, u64::MAX);
    assert_eq!(rhythm.active_days, 2);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked stats::tests::weekday_rhythm`
Expected: compile errors for missing `weekday_rhythm`, `WeekdayRhythm`, and `WeekdayBar`.

- [ ] **Step 3: Implement `weekday_rhythm` in `src/stats.rs`**

Create seven Monday-first entries with labels `Mon` to `Sun` and long labels `Monday` to `Sunday`. Iterate `state.day_log`: skip zero, parse with `parse_day`; ignore malformed keys. Add positive seconds with `saturating_add` to `days[date.weekday().num_days_from_monday() as usize].secs`, increment that day's `active_days`, increment overall `active_days`, and add to `total_secs` with `saturating_add`. `max_secs` is the max over the seven day totals. There is no `now` argument; stored calendar keys decide the weekday.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked stats::tests::weekday_rhythm`
Expected: both new tests pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/stats.rs
git commit -m "feat(stats): add weekday rhythm aggregation"
```

---

### Task 4: Focus mix UI block

**Files:**
- Modify: `src/ui/stats.rs` (imports, constants, ring/legend helpers, `focus_mix_block`, `content` placement, tests)
- Test: `src/ui/stats.rs` tests module

**Interfaces:**
- Consumes: `stats::{mode_mix, apportion_mix_ticks, ModeMix, ModeMixKind, ModeMixSlice, MIX_TICKS}`, `widgets::{mix, hatch_swatch, hatch_tile}`, `console::mode_label`, `empty_note`, `timer::fmt_total`, `Palette`, `Weight`, `font`, `mono`.
- Produces: private helpers `mix_layout`, `mix_percent`, `mix_tooltip`, `mix_a11y_label`, `mix_tick_style`, `mix_tick_polygon`, and `focus_mix_block(ui: &mut Ui, mix: &stats::ModeMix, width: f32, entry: f32, p: &Palette)`.

- [ ] **Step 1: Write the failing tests**

Add tests helpers and tests to `src/ui/stats.rs` tests module. Update imports with `egui::{Pos2, Rect, Vec2}`, `crate::app::App`, `crate::model::{Store, FocusSession}`, `crate::timer::Mode`, and each new helper name as its task adds it; existing local `FocusSession`/`Mode` imports inside older tests can stay or be removed when they become redundant.

```rust
fn focus_session(id: u64, day: &str, secs: u64, mode: Mode) -> FocusSession {
    FocusSession {
        id,
        day: day.to_owned(),
        secs,
        task_id: None,
        tags: Vec::new(),
        mode,
        counted_pomodoro: false,
        repeat_closed: false,
    }
}

fn text_app(name: &str, now: i64) -> (App, std::path::PathBuf) {
    let root = std::env::temp_dir().join(format!(
        "ammolite-test-ui-stats-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    (App::new(Store::from_dir(root.clone()), now), root)
}

fn render_stats_texts(app: &mut App, now: i64, width: f32) -> Vec<String> {
    let ctx = egui::Context::default();
    crate::theme::install_fonts(&ctx);
    motion::set_reduced(&ctx, true);
    let p = palette(app.state.settings.theme);
    let mut texts = Vec::new();
    for _ in 0..2 {
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            egui::Area::new(egui::Id::unique("stats-content-test")).show(ctx, |ui| {
                ui.set_width(width);
                super::content(ui, app, now, width, &p, 1.0);
            });
        });
        texts = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
    }
    texts
}

#[test]
fn focus_mix_helpers_format_percent_labels_and_layout() {
    let mix = stats::ModeMix {
        slices: vec![
            stats::ModeMixSlice { kind: stats::ModeMixKind::Pomodoro, secs: 1800 },
            stats::ModeMixSlice { kind: stats::ModeMixKind::Flowtime, secs: 600 },
            stats::ModeMixSlice { kind: stats::ModeMixKind::OlderFocus, secs: 1200 },
        ],
        total_secs: 3600,
    };
    assert_eq!(mix_percent(1800, 3600), 50);
    assert_eq!(mix_percent(1, 3), 33);
    assert_eq!(mix_percent(2, 3), 67);
    assert_eq!(mix_percent(5, 0), 0);
    assert_eq!(mix_percent(3700, 3600), 100);
    assert_eq!(
        mix_tooltip(&mix),
        "Pomodoro 30m 50%\nFlowtime 10m 17%\nOlder focus 20m 33%"
    );
    assert_eq!(
        mix_a11y_label(&mix),
        "Focus mix, Pomodoro 30m 50%, Flowtime 10m 17%, Older focus 20m 33%"
    );
    assert_eq!(mix_layout(560.0, 180.0), MixLayout { ring: 104.0, side_by_side: true });
    assert_eq!(mix_layout(320.0, 200.0), MixLayout { ring: 104.0, side_by_side: true });
    assert_eq!(mix_layout(320.0, 201.0), MixLayout { ring: 88.0, side_by_side: true });
    assert_eq!(mix_layout(390.0, 200.0), MixLayout { ring: 104.0, side_by_side: true });
    assert_eq!(mix_layout(320.0, 220.0), MixLayout { ring: 104.0, side_by_side: false });
    assert_eq!(mix_layout(90.0, 0.0), MixLayout { ring: 88.0, side_by_side: false });
}

#[test]
fn focus_mix_uses_theme_tokens_without_rest() {
    for theme in Theme::ALL {
        let p = palette(theme);
        for kind in stats::ModeMixKind::ALL {
            let (fill, hatched) = mix_tick_style(kind, &p);
            assert_ne!(fill, p.rest, "{theme:?} {kind:?} uses rest");
            if kind == stats::ModeMixKind::OlderFocus {
                assert_eq!(fill, p.line);
                assert!(hatched);
            } else {
                assert!(!hatched);
            }
        }
    }
}

#[test]
fn focus_mix_renders_legend_center_and_empty_state() {
    let now = local_ts(2026, 1, 3);
    let (mut app, root) = text_app("focus-mix", now);
    let empty = render_stats_texts(&mut app, now, 390.0);
    for expected in ["Focus mix", "By timer mode", "No focus mix in this range yet."] {
        assert!(empty.iter().any(|text| text == expected), "missing {expected:?} in {empty:?}");
    }
    app.state.day_log.insert("2026-01-03".into(), 3600);
    app.state.sessions.push(focus_session(1, "2026-01-03", 3600, Mode::Pomodoro));
    let full = render_stats_texts(&mut app, now, 390.0);
    for expected in ["Focus mix", "Pomodoro", "1h 00m \u{b7} 100%", "100%"] {
        assert!(full.iter().any(|text| text == expected), "missing {expected:?} in {full:?}");
    }
    let _ = std::fs::remove_dir_all(root);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked ui::stats::tests::focus_mix`
Expected: compile errors for missing `MixLayout`, `mix_layout`, `mix_percent`, `mix_tooltip`, `mix_a11y_label`, `mix_tick_style`, and the untested `focus_mix_block`; the render test also fails once compiles because `Focus mix` is absent.

- [ ] **Step 3: Implement the Focus mix block in `src/ui/stats.rs`**

Add constants `MIX_RING_SIZE = 104.0`, `MIX_RING_COMPACT = 88.0`, `MIX_RING_THICKNESS = 10.0`. Define `#[derive(Clone, Copy, Debug, PartialEq)] struct MixLayout { ring: f32, side_by_side: bool }`. `mix_layout(width, widest_legend)`: if `width >= 104 + 16 + widest_legend` use `{104, true}`; else if `width >= 88 + 16 + widest_legend` use `{88, true}`; else stack with ring `104` when width >= 104, otherwise `88.min(width.max(0))`. `mix_percent(secs, total)` returns 0 for zero total, otherwise `((secs as f64 / total as f64) * 100.0).round() as u32` clamped to 100. `mix_tooltip` joins per-slice lines `"{label} {duration} {percent}%"` with `\n`; `mix_a11y_label` formats `Focus mix, ` followed by those lines joined with `, `. `mix_tick_style` maps Pomodoro to `p.accent`, Flowtime to `p.ink`, Countdown to `p.ink_muted`, OlderFocus to `p.line` with `true` hatch flag.

`mix_tick_polygon(center, ring, index)`: radius mid `r_mid = ring / 2 - 5`, pitch `std::f32::consts::TAU * r_mid / MIX_TICKS as f32`, tick tangent width `(pitch - 1.0).max(1.0)`, angle `-FRAC_PI_2 + index * TAU / MIX_TICKS as f32`. Let radial and tangent unit vectors be `(cos angle, sin angle)` and `(-sin angle, cos angle)`. Return the polygon corners in order at inner radius minus half tangent, outer radius minus half tangent, outer radius plus half tangent, inner radius plus half tangent, using inner radius `ring/2 - 10` and outer radius `ring/2`. Fill as a convex polygon with `Shape::convex_polygon` and `Stroke::NONE`, so every tick has square ends and a 1 px angular gap at 88 and 104 px rings.

`focus_mix_block`: caption row 18 px high with `Focus mix` left and `By timer mode` right, both Instrument Sans Medium 12.5 `ink_muted`; add 8 px. If `mix.slices` is empty, call `empty_note(ui, "No focus mix in this range yet.", p)` and return. Allocate ticks with `let counts = apportion_mix_ticks(&slice_secs, MIX_TICKS);` and assign sequential tick indices `0..48` to slices in fixed legend order, so each slice's ticks are contiguous clockwise from the top. Measure all legend items (10 px swatch + 6 px gap + label galley Instrument Sans Medium 12.5 `ink` + 4 px gap + `"{duration} \u{b7} {percent}%"` mono Medium 11.5 `ink_muted`), widest item drives `mix_layout`. Compute wrapped legend height with 20 px item height, 8 px horizontal gap, 6 px vertical gap. Allocate one block response of `width` by `ring.max(legend_height)` side-by-side or `ring + 12 + legend_height` stacked, `Sense::hover()`; paint ring and legend inside its rect. Side-by-side: ring at left, legend left = block.left + ring + 16, legend width = width - ring - 16; center both vertically in the block. Stacked: ring centered horizontally at top, legend starts 12 px below, full width. Paint a `bg` circle of radius `ring / 2`, then all 48 ticks: fill blended `widgets::mix(p.line, final_fill, entry.clamp(0.0, 1.0))`; for OlderFocus clip 1 px `ink_muted` diagonal hatch lines at 5 px spacing to the tick quad (half-plane segment clipping) and blend the hatch stroke from `line` by `entry`. Center text: top slice percent (`mix_percent(top.secs, mix.total_secs)`) in mono SemiBold 20 `ink`, top slice label 11 px Instrument Sans Medium `ink_muted` beneath, both centered around the ring center. Legend swatches use final tick colors (`widgets::hatch_swatch` for OlderFocus, radius-2 fill otherwise); labels and shares use the measured galleys. Set `response.widget_info(|| WidgetInfo::labeled(Role::Label, true, mix_a11y_label(mix)))` and `let _ = response.on_hover_text(&mix_tooltip(mix));`.

In `content`, compute `let focus_mix = stats::mode_mix(&app.state, app.stats_range, now);` beside `highlights`. Extend the `with_reveal` closure to draw `highlights_block(...)`, then `ui.add_space(20.0)`, then `focus_mix_block(ui, &focus_mix, width, entry, p)`. Keep the existing 20 px space before `week_block` and the rest of the order unchanged in this task.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked ui::stats::tests::focus_mix`
Expected: all three new tests pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/ui/stats.rs
git commit -m "feat(stats): render focus mix chart"
```

---

### Task 5: Session lengths UI and remove Last 7 days

**Files:**
- Modify: `src/ui/stats.rs` (remove `bar_height`, `week_block`, `WEEK_CHART_HEIGHT`, `WEEK_COLUMN_HEIGHT`, old test; add session length block/helpers; update `content`; tests)
- Test: `src/ui/stats.rs` tests module

**Interfaces:**
- Consumes: `stats::{session_lengths, SessionLengths, SessionLengthRow}`, `timer::fmt_total`, `console::mode_label`, `empty_note`, `session_count_label`, `Palette`, `Weight`, `font`, `mono`, `widgets::hatch_tile`.
- Produces: `session_span_x(secs: u64, axis_max_secs: u64, left: f32, width: f32) -> f32`, `session_axis_center_fits(left_width: f32, center_width: f32, right_width: f32, width: f32) -> bool`, `session_row_a11y(row: &stats::SessionLengthRow) -> String`, and `session_lengths_block(ui: &mut Ui, lengths: &stats::SessionLengths, width: f32, p: &Palette)`.

- [ ] **Step 1: Write the failing tests**

Add to `src/ui/stats.rs` tests module; remove the old `bar_height_scales_zero_to_twenty_eight_with_four_px_floor` test and the `bar_height` import.

```rust
#[test]
fn session_length_helpers_map_span_fit_axis_and_a11y() {
    assert_eq!(session_span_x(0, 3600, 10.0, 320.0), 10.0);
    assert_eq!(session_span_x(1800, 3600, 10.0, 320.0), 170.0);
    assert_eq!(session_span_x(3600, 3600, 10.0, 320.0), 330.0);
    assert_eq!(session_span_x(3600, 0, 10.0, 320.0), 10.0);
    assert!(session_axis_center_fits(14.0, 36.0, 36.0, 320.0));
    assert!(!session_axis_center_fits(100.0, 120.0, 100.0, 300.0));
    let row = stats::SessionLengthRow {
        mode: Mode::Pomodoro,
        count: 14,
        min_secs: 300,
        median_secs: 1500,
        max_secs: 2700,
    };
    assert_eq!(
        session_row_a11y(&row),
        "Pomodoro, 14 sessions, median 25m, range 5m to 45m"
    );
    let one = stats::SessionLengthRow {
        mode: Mode::Flowtime,
        count: 1,
        min_secs: 600,
        median_secs: 600,
        max_secs: 600,
    };
    assert_eq!(
        session_row_a11y(&one),
        "Flowtime, 1 session, median 10m, range 10m to 10m"
    );
}

#[test]
fn stats_replaces_last_seven_days_and_updates_session_lengths_on_range() {
    let now = local_ts(2026, 1, 3);
    let (mut app, root) = text_app("session-lengths", now);
    let empty = render_stats_texts(&mut app, now, 390.0);
    for expected in [
        "Focus mix",
        "Session lengths",
        "No focus mix in this range yet.",
        "No sessions in this range yet.",
    ] {
        assert!(empty.iter().any(|text| text == expected), "missing {expected:?} in {empty:?}");
    }
    assert_eq!(empty.iter().filter(|text| text.as_str() == "0 sessions").count(), 2);
    assert!(!empty.iter().any(|text| text == "Last 7 days"));

    app.state.sessions.push(focus_session(1, "2026-01-03", 1500, Mode::Pomodoro));
    app.state.day_log.insert("2026-01-03".into(), 1500);
    let today = render_stats_texts(&mut app, now, 390.0);
    assert!(today.iter().any(|text| text.contains("1 session \u{b7} median 25m")), "{today:?}");

    app.state.sessions.push(focus_session(2, "2026-01-02", 2700, Mode::Pomodoro));
    app.state.day_log.insert("2026-01-02".into(), 2700);
    app.set_stats_range(StatsRange::SevenDays, now);
    let seven = render_stats_texts(&mut app, now, 390.0);
    assert!(seven.iter().any(|text| text.contains("2 sessions \u{b7} median 35m")), "{seven:?}");
    assert_eq!(seven.iter().filter(|text| text.as_str() == "2 sessions").count(), 2);
    let _ = std::fs::remove_dir_all(root);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked ui::stats::tests::session_length_helpers` and `cargo test --locked ui::stats::tests::stats_replaces_last_seven_days`
Expected: compile errors for missing helpers and block; after stubs, render assertions fail because `Session lengths` is absent and `Last 7 days` is still present.

- [ ] **Step 3: Implement Session lengths and remove the mini row**

Add constants `SESSION_HEADER_HEIGHT = 18.0`, `SESSION_STRIP_HEIGHT = 16.0`, `SESSION_ROW_HEIGHT = 34.0`, `SESSION_ROW_GAP = 10.0`, `SESSION_TICK_HEIGHT = 4.0`, `SESSION_AXIS_LABEL_HEIGHT = 14.0`, `SESSION_AXIS_HEIGHT = 19.0`. `session_span_x`: if `axis_max_secs == 0` return `left`; else `left + width * (secs as f64 / axis_max_secs as f64).clamp(0.0, 1.0) as f32`. `session_axis_center_fits`: center label width fits when `(width - center_width) / 2.0 >= left_width + 8.0` and `(width + center_width) / 2.0 <= width - right_width - 8.0`. `session_row_a11y`: `"{mode_label}, {session_count_label(count)}, median {fmt_total(median_secs)}, range {fmt_total(min_secs)} to {fmt_total(max_secs)}"` using `crate::ui::console::mode_label`.

`session_lengths_block`: caption row 18 px with `Session lengths` left and total `session_count_label(lengths.rows.iter().map(|row| row.count).sum())` right, both 12.5 px Medium `ink_muted`; add 8 px. If rows are empty, call `empty_note(ui, "No sessions in this range yet.", p)` and return. For each row, allocate `width` by 34 px, draw the 18 px header line with mode label left in Instrument Sans Medium 12.5 `ink` and `"{count_label} \u{b7} median {duration}"` right in Instrument Sans Medium 12.5 `ink_muted`. The strip occupies the lower 16 px: center line y is strip top + 8; draw a 1 px `line` baseline across the full width; map min/median/max with `session_span_x`; draw the 2 px tall `ink_muted` range segment centered on the baseline from min to max; draw 1 px wide, 8 px tall `ink_muted` end caps centered at min and max; draw the 3 px wide, 14 px tall `accent` median mark centered on the median x last. Interact the whole 34 px row as `Role::Label` with `session_row_a11y(row)` and the same hover text. Add 10 px between rows and 10 px before the axis. Axis allocates `width` by 19 px: draw a 1 px `line` baseline across the top, 4 px tall 1 px `line` ticks down at left, center, and right, then the 14 px label row below in mono Medium 10.5 `ink_muted`: `0m` left-aligned, `fmt_total(axis_max_secs / 2)` centered only when `session_axis_center_fits(left_width, center_width, right_width, width)`, and `fmt_total(axis_max_secs)` right-aligned. Measure label galleys before drawing.

Delete `bar_height`, `week_block`, `WEEK_CHART_HEIGHT`, and `WEEK_COLUMN_HEIGHT`; keep `stats::last_seven_days` because `weekly_towers` uses it. In `content`, remove the `week = stats::last_seven_days(...)` local, compute `let session_lengths = stats::session_lengths(&app.state, app.stats_range, now);`, add `ui.add_space(20.0)` and `session_lengths_block(ui, &session_lengths, width, p)` inside the same `with_reveal` closure after `focus_mix_block`, then remove the old `week_block` call and keep one 20 px space before `tower_block`.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked ui::stats::tests::session_length_helpers` and `cargo test --locked ui::stats::tests::stats_replaces_last_seven_days`
Expected: both tests pass, and `Last 7 days` is gone from Stats.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/ui/stats.rs
git commit -m "feat(stats): replace last seven days with session lengths"
```

---

### Task 6: Weekday rhythm UI block

**Files:**
- Modify: `src/ui/stats.rs` (weekday helpers/block, `content` placement, tests)
- Test: `src/ui/stats.rs` tests module

**Interfaces:**
- Consumes: `stats::{weekday_rhythm, WeekdayBar, WeekdayRhythm}`, `active_days_label`, `timer::fmt_total`, `empty_note`, `Palette`, `Weight`, `font`, `mono`, `today_key`/`local_today`.
- Produces: `weekday_bar_height(secs: u64, max_secs: u64, entry: f32) -> f32`, `weekday_column_width(slot_width: f32) -> f32`, `weekday_leading_index(rhythm: &stats::WeekdayRhythm) -> Option<usize>`, `weekday_duration_fits(label_width: f32, slot_width: f32) -> bool`, `weekday_a11y_label(day: &stats::WeekdayBar) -> String`, and `weekday_rhythm_block(ui: &mut Ui, rhythm: &stats::WeekdayRhythm, now: i64, width: f32, entry: f32, p: &Palette)`.

- [ ] **Step 1: Write the failing tests**

Add to `src/ui/stats.rs` tests module:

```rust
#[test]
fn weekday_rhythm_helpers_scale_leading_fit_and_format() {
    assert_eq!(weekday_bar_height(0, 100, 1.0), 0.0);
    assert_eq!(weekday_bar_height(100, 100, 1.0), 96.0);
    assert_eq!(weekday_bar_height(50, 100, 1.0), 48.0);
    assert_eq!(weekday_bar_height(1, 1000, 1.0), 4.0);
    assert_eq!(weekday_bar_height(100, 100, 0.5), 48.0);
    assert_eq!(weekday_bar_height(10, 0, 1.0), 0.0);
    let slot = 320.0 / 7.0;
    assert!((weekday_column_width(slot) - (slot * 0.34)).abs() < 1e-4);
    assert_eq!(weekday_column_width(20.0), 8.0);
    assert_eq!(weekday_column_width(100.0), 18.0);
    assert!(weekday_duration_fits(slot - 4.0, slot));
    assert!(!weekday_duration_fits(slot - 3.9, slot));

    let mut rhythm = stats::weekday_rhythm(&StateFile::default());
    assert_eq!(weekday_leading_index(&rhythm), None);
    rhythm.days[0].secs = 100;
    rhythm.days[1].secs = 100;
    rhythm.days[2].secs = 100;
    assert_eq!(weekday_leading_index(&rhythm), Some(0));
    let day = stats::WeekdayBar {
        label: "Mon",
        long_label: "Monday",
        secs: 15600,
        active_days: 12,
    };
    assert_eq!(
        weekday_a11y_label(&day),
        "Monday \u{b7} 4h 20m \u{b7} 12 active days"
    );
    let one = stats::WeekdayBar { secs: 3600, active_days: 1, ..day };
    assert_eq!(
        weekday_a11y_label(&one),
        "Monday \u{b7} 1h 00m \u{b7} 1 active day"
    );
    let zero = stats::WeekdayBar {
        label: "Tue",
        long_label: "Tuesday",
        secs: 0,
        active_days: 0,
    };
    assert_eq!(
        weekday_a11y_label(&zero),
        "Tuesday \u{b7} 0m \u{b7} 0 active days"
    );
}

#[test]
fn weekday_rhythm_renders_columns_and_empty_note() {
    let now = local_ts(2026, 1, 5);
    let (mut app, root) = text_app("weekday", now);
    let empty = render_stats_texts(&mut app, now, 390.0);
    for expected in [
        "Weekday rhythm",
        "0m \u{b7} 0 active days",
        "No focus by weekday yet.",
    ] {
        assert!(empty.iter().any(|text| text == expected), "missing {expected:?} in {empty:?}");
    }
    app.state.day_log.insert("2026-01-05".into(), 3600);
    let full = render_stats_texts(&mut app, now, 390.0);
    for expected in [
        "Weekday rhythm",
        "Mon",
        "Tue",
        "Wed",
        "Thu",
        "Fri",
        "Sat",
        "Sun",
        "1h 00m \u{b7} 1 active day",
        "1h 00m",
    ] {
        assert!(full.iter().any(|text| text == expected), "missing {expected:?} in {full:?}");
    }
    let _ = std::fs::remove_dir_all(root);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked ui::stats::tests::weekday_rhythm`
Expected: compile errors for missing helpers and block; after stubs, render assertions fail because `Weekday rhythm` is absent.

- [ ] **Step 3: Implement Weekday rhythm in `src/ui/stats.rs`**

Add `WEEKDAY_PLOT_HEIGHT = 96.0`, `WEEKDAY_BASELINE_GAP = 7.0`, `WEEKDAY_LABEL_GAP = 2.0`. `weekday_bar_height`: 0 when `secs == 0 || max_secs == 0`; otherwise `((96.0 * secs as f32 / max_secs as f32).round().max(4.0) * entry.clamp(0.0, 1.0))`. `weekday_column_width(slot)`: `(slot * 0.34).clamp(8.0, 18.0)`. `weekday_leading_index`: first index whose positive `secs` is strictly greater than the current best, so ties keep the earliest Monday-first weekday and all-zero returns `None`. `weekday_duration_fits(width, slot)`: `width <= slot - 4.0`. `weekday_a11y_label`: `"{long_label} \u{b7} {fmt_total(secs)} \u{b7} {active_days_phrase(active_days)}"`.

`weekday_rhythm_block`: caption row 18 px with `Weekday rhythm` left and `active_days_label(rhythm.active_days, rhythm.total_secs)` right, both 12.5 px Medium `ink_muted`; add 8 px. If `rhythm.total_secs == 0`, call `empty_note(ui, "No focus by weekday yet.", p)` and return. Otherwise measure the day-label galley (`Mon` in Instrument Sans Medium 12 `ink_muted`) and duration galley (`0m` in mono Medium 10.5 `ink_muted`), set row height `96 + 7 + day_height + 2 + duration_height`, and allocate `width` by row height. Baseline y = row.top + 96; draw a 1 px `line` baseline across the full width. Compute `slot = width / 7.0`, today's Monday-first index from `local_today(now)`, and leading index. For each weekday index: slot left = row.left + slot * index, column center = slot center, width = `weekday_column_width(slot)`; draw a bar only when `secs > 0` with height `weekday_bar_height(secs, rhythm.max_secs, entry)`, bottom on baseline, fill `p.accent` for the leading index and `p.ink_muted` otherwise. Draw the day label top at baseline + 7, centered, in Instrument Sans Medium 12 (`p.ink` for today, `p.ink_muted` otherwise); draw the duration 2 px below the measured day galley only when `weekday_duration_fits(duration_width, slot)`. Interact each full-height slot rect with `Sense::hover()`, set `Role::Label` to `weekday_a11y_label(day)` for all seven columns, and `on_hover_text` with the same string. No Tab stops and no range filter.

In `content`, compute `let weekday = stats::weekday_rhythm(&app.state);` near the other aggregations. After `tower_block`, add `ui.add_space(20.0)` and call `weekday_rhythm_block(ui, &weekday, now, width, entry, p)` outside `with_reveal`; keep the following 20 px space before `heatmap_block`.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked ui::stats::tests::weekday_rhythm`
Expected: both new tests pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/ui/stats.rs
git commit -m "feat(stats): render weekday rhythm chart"
```

---

### Task 7: Graduated Daily goal scale

**Files:**
- Modify: `src/ui/stats.rs` (`goal_block`, `goal_cell_fill`, `goal_cell_rect`, `goal_a11y_label`, tests)
- Test: `src/ui/stats.rs` tests module

**Interfaces:**
- Consumes: existing `goal_block` copy, footer, compact fallback, `Palette`, `today_key`, `timer::fmt_total`.
- Produces: `goal_cell_fill(fraction: f32, index: usize) -> f32`, `goal_cell_rect(track: Rect, index: usize) -> Rect`, `goal_a11y_label(reached: bool, today_secs: u64, goal_secs: u64, percent: u32) -> String`, and the 12-cell drawing inside `goal_block`.

- [ ] **Step 1: Write the failing tests**

Add to `src/ui/stats.rs` tests module:

```rust
#[test]
fn goal_cells_graduate_and_preserve_accessibility_text() {
    assert_eq!(
        (0..12).map(|index| goal_cell_fill(0.0, index)).collect::<Vec<_>>(),
        vec![0.0; 12]
    );
    assert_eq!(
        (0..12).map(|index| goal_cell_fill(0.5, index)).collect::<Vec<_>>(),
        vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    );
    let tiny = goal_cell_fill(0.5 / 12.0, 0);
    assert!((tiny - 0.5).abs() < 1e-6, "{tiny}");
    assert_eq!(goal_cell_fill(1.0, 11), 1.0);
    assert_eq!(goal_cell_fill(1.2, 0), 1.0);
    assert_eq!(goal_cell_fill(0.5, 12), 0.0);
    assert_eq!(
        goal_a11y_label(false, 1800, 3600, 50),
        "Daily goal, 30m of 1h 00m, 50%, 30m to go"
    );
    assert_eq!(
        goal_a11y_label(true, 3600, 3600, 100),
        "Daily goal reached, 1h 00m of 1h 00m"
    );
    for width in [320.0, 390.0, 560.0] {
        let track = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 8.0));
        let cell_width = (width - 22.0) / 12.0;
        for index in 0..12 {
            let cell = goal_cell_rect(track, index);
            assert!((cell.width() - cell_width).abs() < 1e-4);
            assert!((cell.left() - index as f32 * (cell_width + 2.0)).abs() < 1e-4);
            assert_eq!(cell.height(), 8.0);
        }
        assert!((goal_cell_rect(track, 11).right() - width).abs() < 1e-4);
    }
}

#[test]
fn goal_block_draws_twelve_cells_and_preserves_copy() {
    let now = local_ts(2026, 1, 3);
    let (mut app, root) = text_app("goal", now);
    app.state.settings.daily_goal_mins = 60;
    let key = crate::model::today_key(now);
    app.state.day_log.insert(key.clone(), 1800);
    let p = palette(app.state.settings.theme);
    let cell_width = (320.0 - 22.0) / 12.0;
    let render = |app: &App| {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                egui::Area::new(egui::Id::unique("goal-test")).show(ctx, |ui| {
                    ui.set_width(320.0);
                    super::goal_block(ui, app, now, 320.0, &p);
                });
            });
            shapes = output.shapes.iter().map(|clipped| clipped.shape.clone()).collect();
            output.drop_without_applying_deltas();
        }
        shapes
    };
    let shapes = render(&app);
    let texts: Vec<_> = shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Rect(_) => None,
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect();
    for expected in ["Daily goal", "50%", "30m of 1h 00m", "30m to go"] {
        assert!(texts.iter().any(|text| text == expected), "missing {expected:?} in {texts:?}");
    }
    let count_cells = |fill: egui::Color32, shapes: &[egui::Shape]| {
        shapes
            .iter()
            .filter(|shape| match shape {
                egui::Shape::Rect(rect) => {
                    rect.fill == fill
                        && (rect.rect.width() - cell_width).abs() < 1e-3
                        && (rect.rect.height() - 8.0).abs() < 1e-4
                }
                _ => false,
            })
            .count()
    };
    assert_eq!(count_cells(p.line, &shapes), 12);
    assert_eq!(count_cells(p.accent, &shapes), 6);
    assert_eq!(count_cells(p.rest, &shapes), 0);

    app.state.day_log.insert(key, 3600);
    let reached = render(&app);
    let texts: Vec<_> = reached
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect();
    for expected in ["Goal reached", "On target", "1h 00m of 1h 00m"] {
        assert!(texts.iter().any(|text| text == expected), "missing {expected:?} in {texts:?}");
    }
    assert_eq!(count_cells(p.rest, &reached), 12);
    assert_eq!(count_cells(p.accent, &reached), 0);
    let _ = std::fs::remove_dir_all(root);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked ui::stats::tests::goal_`
Expected: compile errors for missing `goal_cell_fill`, `goal_cell_rect`, and `goal_a11y_label`; cell counts fail until drawn.

- [ ] **Step 3: Replace the single goal bar with 12 cells**

Add `goal_cell_fill(fraction, index) = (fraction * 12.0 - index as f32).clamp(0.0, 1.0)`. `goal_cell_rect(track, index)`: `cell_width = ((track.width() - 22.0) / 12.0).max(0.0)`, left = `track.left() + index as f32 * (cell_width + 2.0)`, `Rect::from_min_size(Pos2::new(left, track.top()), Vec2::new(cell_width, 8.0))`. Extract `goal_a11y_label` with the existing `Daily goal reached, ...` / `Daily goal, ..., {percent}%, ... to go` strings and use it for `widget_info`.

In `goal_block`, keep all existing text, percent calculation, footer, compact fallback, colors, and spacing. Replace the single track paint with: allocate `width` by 8 px `Sense::hover()`; for index `0..12`, get `goal_cell_rect(track, index)`, fill it `p.line` with radius 1, compute `fill = goal_cell_fill(fraction, index)`, and when `fill > 0.0` fill a rect of width `cell.width() * fill` and height 8 at the cell origin with radius 1 using `p.accent`, or `p.rest` when reached. Use the existing `track_response.widget_info` with `goal_a11y_label(...)`. Do not add any animation.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked ui::stats::tests::goal_`
Expected: both new tests pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/ui/stats.rs
git commit -m "feat(stats): render graduated daily goal"
```

---

### Task 8: Editorial Highlights figure block

**Files:**
- Modify: `src/ui/stats.rs` (`highlights_block`, `highlights_use_grid`, tests)
- Test: `src/ui/stats.rs` tests module

**Interfaces:**
- Consumes: existing `comparison_label`, `comparison_value`, `best_day_value`, `streak_value`, `timer::fmt_total`, `Palette`, `Weight`, `font`, `mono`.
- Produces: `highlights_use_grid(width: f32, value_widths: &[f32; 4]) -> bool` and the reworked `highlights_block(ui, range, current_secs, highlights, today, width, p)`.

- [ ] **Step 1: Write the failing tests**

Add to `src/ui/stats.rs` tests module, importing `highlights_use_grid`:

```rust
#[test]
fn highlights_grid_requires_width_and_fitting_values() {
    assert!(!highlights_use_grid(359.9, &[50.0; 4]));
    assert!(highlights_use_grid(360.0, &[50.0; 4]));
    assert!(highlights_use_grid(360.0, &[164.0; 4]));
    assert!(!highlights_use_grid(360.0, &[164.1, 0.0, 0.0, 0.0]));
    assert!(highlights_use_grid(560.0, &[264.0; 4]));
    assert!(!highlights_use_grid(560.0, &[264.1, 0.0, 0.0, 0.0]));
}

#[test]
fn highlights_block_uses_grid_at_390_and_rows_at_320() {
    let now = local_ts(2026, 1, 3);
    let (mut app, root) = text_app("highlights-layout", now);
    app.state.day_log.insert("2026-01-03".into(), 3600);
    app.state.day_log.insert("2026-01-02".into(), 3000);
    let render = |width: f32| {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        motion::set_reduced(&ctx, true);
        let p = palette(app.state.settings.theme);
        let summary = stats::summarize(&app.state, StatsRange::Today, now);
        let highlights = stats::highlights(&app.state, StatsRange::Today, now);
        let mut texts = Vec::new();
        for _ in 0..2 {
            let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
                egui::Area::new(egui::Id::unique("highlights-test")).show(ctx, |ui| {
                    ui.set_width(width);
                    super::highlights_block(
                        ui,
                        StatsRange::Today,
                        summary.general_secs,
                        &highlights,
                        local_today(now),
                        width,
                        &p,
                    );
                });
            });
            texts = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => {
                        Some((text.galley.text().to_owned(), text.pos))
                    }
                    _ => None,
                })
                .collect();
            output.drop_without_applying_deltas();
        }
        texts
    };
    let grid = render(390.0);
    let best = grid.iter().find(|(text, _)| text == "Best day").unwrap().1;
    let average = grid.iter().find(|(text, _)| text == "Daily average").unwrap().1;
    assert!((best.y - average.y).abs() < 0.01, "{best:?} {average:?}");
    assert!(average.x > best.x + 100.0, "{best:?} {average:?}");

    let rows = render(320.0);
    let best = rows.iter().find(|(text, _)| text == "Best day").unwrap().1;
    let average = rows.iter().find(|(text, _)| text == "Daily average").unwrap().1;
    assert!(average.y > best.y, "{best:?} {average:?}");
    assert!((average.x - best.x).abs() < 0.01, "{best:?} {average:?}");
    let _ = std::fs::remove_dir_all(root);
}
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `cargo test --locked ui::stats::tests::highlights_`
Expected: compile error for missing `highlights_use_grid`, and the layout test fails against the old five-row block.

- [ ] **Step 3: Rework the Highlights block in `src/ui/stats.rs`**

`highlights_use_grid(width, value_widths)`: return `width >= 360.0 && value_widths.iter().all(|&value| value <= (width - 16.0) / 2.0 - 8.0)`.

Keep the `Highlights` heading 16 px SemiBold with 6 px gap. If `comparison_label(range)` and `highlights.previous_secs` are both present, allocate a `width` by 64 px hover row and expose `Role::Label` `{label}, {value}`: draw the label at left, vertically centered at top + 10, 12.5 px Instrument Sans Medium `ink_muted`; draw the value at left, vertically centered at top + 40; when not muted use Spline Sans Mono SemiBold 24 `ink`, and when muted use Instrument Sans Medium 12.5 `ink_muted`; draw the bottom hairline at `bottom - 0.5`. For `All time`, omit this block.

Build the four fixed metric rows in order `Best day`, `Daily average`, `Streak`, `Pomodoros` with the existing values and style flags: Best day uses `best_day_value` (`larger = !muted`), Daily average uses `fmt_total(average_secs)` mono when active days exist else muted `None yet`, Streak uses `streak_value` (`larger = !muted`), Pomodoros uses mono count. Measure each value width using the same font rule as the current renderer: mono Medium 12.5 when `mono_value && !muted`, otherwise Instrument Sans Medium 13.5 when `larger && !muted`, else Instrument Sans Medium 12.5. Pass the four widths to `highlights_use_grid(width, &widths)`.

In grid mode, allocate `width` by 96 px and paint a 2 x 2 grid: `cell_width = (width - 16.0) / 2.0`; cell content x is `left + 4.0` for column 0 and `left + cell_width + 16.0 + 4.0` for column 1; row top is block top plus 0 or 48. Each cell is 48 px tall. Draw the label at content x, row top + 13, `Align2::LEFT_CENTER`, Instrument Sans Medium 12.5 `ink_muted`; draw the value at content x, row top + 31, `Align2::LEFT_CENTER` with the font/color rule above. Draw a 1 px `line` vertical rule at `left + cell_width + 8.0` from top to bottom and 1 px `line` bottom hairlines at rows `top + 47.5` and `top + 95.5` across the full width. For each metric cell, interact the full half-cell rect (left column `left..left + cell_width`, right column `left + cell_width + 16..left + width`) with `Sense::hover()`, and set `Role::Label` `{label}, {value}`.

In fallback mode, keep the current 36 px rows: left label 12.5 px Medium `ink_muted`, right-aligned value with the same font/color rule, bottom hairline at `bottom - 0.5`, and `Role::Label` `{label}, {value}` per row. No new motion is added; the block remains inside the existing `with_reveal` `FADE` closure.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `cargo test --locked ui::stats::tests::highlights_`
Expected: new grid tests pass and existing comparison/streak/best-day tests still pass.

- [ ] **Step 5: Format, lint, and commit**

```bash
cargo fmt --all
cargo clippy --locked --all-targets -- -D warnings
git add src/ui/stats.rs
git commit -m "feat(stats): rework highlights figure block"
```

---

### Task 9: Documentation, site copy, live verification, and final checks

**Files:**
- Modify: `DESIGN.md`
- Modify: `docs/reference.md`
- Modify: `docs/verification.md`
- Modify: `README.md`
- Modify: `site/index.html`
- Modify: `docs/superpowers/specs/2026-12-26-stats-instrument-ledger-design.md` (status only)

**Interfaces:**
- Consumes: all prior tasks' shipped behavior and test names.
- Produces: updated product docs, site copy, verification record, and approved/implemented spec status.

- [ ] **Step 1: Update `DESIGN.md`**

In the overview description, add a short 2026-12-26 round sentence naming `Focus mix`, `Session lengths`, `Weekday rhythm`, the 12-cell goal scale, and the editorial Highlights block. In the visual references table, add the 2026-12-26 Pinterest anchors from the spec (Braun scale rings, scale tick arc, architectural rhythm columns, Swiss editorial numerals, Isotype/periodic strip rows). Update geometry bullets: remove `7-day bars`; describe ring ticks, session marks, 12-cell goal scale (8 px cells, 2 px gaps, 1 px radius), and Highlights hairlines; keep heatmap cells and legend swatches at 2 px and the Main dial circular. Update the `accent` token line from unreached goal bar to unreached goal scale and include Focus mix ticks. Update typography rows and rules: remove `7-day day numbers`; add ring center percent and top-slice label, session row header/axis labels, weekday day labels and durations, comparison figure 24 px mono SemiBold, metric cells, and mode labels. Remove the stale claim that the daily goal bar is 1 px and that 7-day bars read `day_log`.

In `## Stats view`, rewrite the affected bullets to match the shipped block order: header, range track, general block, optional Daily goal (12 graduated cells with unchanged text/footer/AccessKit), Highlights (64 px comparison lead with 24 px mono figure and 2 x 2 metric grid/fallback), Focus mix (48 square-ended ticks on 104/88 px ring, center percent/label, wrapped legend, single hover/AccessKit region, empty note), Session lengths (row header, 16 px strip, end caps, accent median, shared axis, row labels, empty note), Weekly towers unchanged, Weekday rhythm (96 px Monday-first columns, leading accent, labels and fitting durations, hover/AccessKit, empty note), Past year unchanged, then hairline/Tags/Top tasks/Focus log/Estimate accuracy/footer. Move the `Last 7 days` paragraph to a note that the block was removed and its slot now shows Session lengths. Update the notes/empty-state bullet to include `No focus mix in this range yet.`, `No sessions in this range yet.`, and `No focus by weekday yet.` beside the 12 x 12 hatch tile. Update the pure-aggregation bullet with `mode_mix`, `apportion_mix_ticks`, `session_lengths`, `nice_session_axis`, and `weekday_rhythm` while keeping `last_seven_days` for towers. Update motion item 6: Focus mix ticks blend from `line` during entry and range changes; Session lengths fades with range; Weekday rhythm grows from baseline on entry; no 7-day bars. Update accessibility: replace the 7-day-bar label sentence with Focus mix single-region label, session row labels, and weekday column labels; note new charts stay outside the Tab ring. Update copy examples and constraints lists that name 7-day bars or the old goal bar.

- [ ] **Step 2: Update `docs/reference.md`, `README.md`, and `site/index.html`**

In `docs/reference.md`, update the top rectilinear/geometry bullet (remove `7-day bars`; describe square ring ticks, 1 px session marks, 8 px goal cells with 1 px radius, 2 px heatmap cells/legend swatches), the Stats bullets under "What it does", and the `Daily goal` summary (replace `8 px progress bar` with `12-cell graduated scale`). In the detailed Stats section, describe the new order and blocks exactly as implemented, remove the `Last 7 days` bullet, keep `Weekly towers` and `Past year` behavior, update the old `day_log` limits line from `7-day bars` to Focus mix `Older focus`, Weekday rhythm (reads `day_log`), and the new empty notes, and state Weekday rhythm always covers all history while Weekly towers and Past year keep their fixed windows. Update the fonts/readouts lines to remove 7-day day numbers and add ring percent, comparison figure, session axis, weekday labels/durations. Update screenshot-index captions that claim current 7-day bars or the old single goal bar to note an earlier Stats capture without changing any image file. Keep focus cycle and keys unchanged.

In `README.md`, change only the Stats alt/caption copy around `docs/readme/stats-light.png` and `docs/readme/stats-charts.png`; do not edit the image files. Use accurate copy that does not claim the older screenshots show the new charts, for example alt `Ammolite Stats view showing range totals, daily goal progress, highlights, and tags in an earlier layout`, caption `Range totals, daily goal, highlights, and tags; the current Stats view adds focus mix, session lengths, and weekday rhythm.` and for charts alt `Ammolite Stats charts showing weekly task towers, a trailing-year heatmap, tag rows, and Top tasks`, caption `Weekly task towers, a trailing-year heatmap, tag rows, and Top tasks.` In `site/index.html`, update only the Stats figure alt/figure caption at the `assets/screenshots/stats-light.png` and `stats-charts.png` figure; mirror the same wording, leave image paths, dimensions, and assets untouched. Do not add new claims or screenshots.

- [ ] **Step 3: Run live Xvfb verification and record it**

Build with `cargo build --locked`. Use Linux Xvfb `:110` at `1400x900x24`, no window manager, isolated `AMMOLITE_DATA_DIR`, debug binary `target/debug/ammolite`, Python XTest pointer/keyboard input, and ffmpeg x11grab screenshots cropped to window geometry with PIL; keep scripts and captures under `/tmp/opencode/stats-live/`. Seed a fixture relative to local today: today has Pomodoro sessions `300`, `1500`, `3000` s, Flowtime `900`, `2700` s, Countdown `600` s, and `day_log` today `9500` s (9000 session seconds plus 500 legacy), goal `240` min; one task `Write spec` bound to some sessions and `None`/tags on others; the previous 14 days each have one positive session and matching `day_log` across mixed modes and all weekdays, plus 30 days ago and 400 days ago entries so range filtering is visible; keep a second fresh data directory for empty state. Open Stats from the top strip and capture at 430 x 760 light and dark, 360 x 520 (minimum), and 1000 x 900 (560 px column). Verify, with evidence in the verification log:

- Focus mix caption `Focus mix` / `By timer mode`, 48 square-ended ticks with visible gaps, colors limited to `accent`, `ink`, `ink_muted`, `line` plus hatch for `Older focus`, no moss fill; center percent matches the top slice and legend order is fixed; hover tooltip lists lines per slice; empty directory shows `No focus mix in this range yet.` with its hatch tile and no ring.
- Session lengths caption shows `6 sessions` for the seeded Today range; rows show Pomodoro median `25m` range `5m to 50m`, Flowtime median `30m` range `15m to 45m`, Countdown median `10m` range `10m to 10m`; baseline, 2 px range, 8 px end caps, 3 px accent median mark, shared axis `0m` / midpoint / max; hover text matches row values; empty directory shows `No sessions in this range yet.`; `Last 7 days` text is absent.
- Daily goal shows 12 cells at 2 px gaps, seeded fraction `9500 / 14400 = 65.97%` rounded `66%`, 7 full accent cells plus one partial accent cell, remaining cells `line`; footer and compact fallback still render; reached state is checked by the unit/render test rather than mutating the live fixture.
- Highlights at 430 and 1000 shows the comparison label on its own line with 24 px mono value and 2 x 2 metric grid with hairlines; at 360 x 520 (320 px content) falls back to four single rows; all labels/values match the fixture.
- Weekday rhythm shows seven Monday-first columns with labels `Mon`..`Sun`, the earliest leading weekday in `accent`, others `ink_muted`, 96 px scale, durations where they fit, hover text format `Monday \u{b7} {duration} \u{b7} {n} active days`, and summary `{total} \u{b7} {n} active days`; empty directory shows `No focus by weekday yet.`.
- Range switching with Left/Right and clicks updates the Focus mix and Session lengths values with the existing `FADE` under Full and instant under Reduced; Weekly towers, Past year, and Weekday rhythm stay independent of the range tabs.
- Tab order remains `Back` -> range track -> first Focus log row when present -> wrap; new charts never receive Tab focus; `Esc` closes to Main focusing `Stats`; start a Pomodoro timer, open Stats, wait, return to Main, and confirm the timer kept running and saved.

Append a `## Stats Instrument Ledger round (2026-12-26)` section to `docs/verification.md` with scope, actual automated check results and test counts from the final run, the live fixture and capture matrix with PASS observations, docs/copy updates, and unverified items (physical desktop/DPI and screen-reader output only). Set the design spec status to `Status: approved and implemented`.

- [ ] **Step 4: Run the full checks and verify the tree**

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
python3 scripts/check_site.py
git diff --check
git grep -n $'\xe2\x80\x94' -- src/stats.rs src/ui/stats.rs DESIGN.md docs/reference.md docs/verification.md README.md site/index.html docs/superpowers/specs/2026-12-26-stats-instrument-ledger-design.md docs/superpowers/plans/2026-12-26-stats-instrument-ledger.md
git status --short
```

Expected: formatting, tests, clippy, and site check pass; `git diff --check` is empty; the em-dash `git grep` exits 1 with no matches; `git status --short` shows only this round's files plus untouched user-owned `docs/screenshots/` entries. Do not stage or commit any `docs/screenshots/` path.

- [ ] **Step 5: Commit docs, spec status, site copy, and verification**

```bash
git add DESIGN.md docs/reference.md docs/verification.md README.md site/index.html docs/superpowers/specs/2026-12-26-stats-instrument-ledger-design.md
git commit -m "docs(stats): document instrument ledger redesign and verification"
```

Do not commit the plan file or spec/plan status again if they were already committed as part of planning; stage only the files changed in this task.
