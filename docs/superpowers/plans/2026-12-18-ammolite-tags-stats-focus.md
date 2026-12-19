# Ammolite Tags, Stats, and Focus View Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add inline task tags, a hybrid Stats view (general totals plus per-tag breakdown), a Focus view (large timer with idle-only task picker), and top-strip navigation for them.

**Architecture:** Tags are parsed into `Task.tags` from a single shared parser. `timer::credit_focus` appends an immutable `FocusSession` (day, seconds, task id, tag snapshot, mode) whenever focus is credited; `day_log` stays the general-time source for backward compatibility. A pure `stats` module aggregates ranges and tag buckets. `View` gains `Stats` and `FocusMode`; `Focus` gains strip, stats, and focus-view variants. Focus and Stats views follow the Settings shell (centered 560 px column, hidden scrollbar, per-view entry animation), and the top strip gains `Stats` and `Focus` buttons beside `Settings`.

**Tech Stack:** Rust, egui / eframe 0.37 (glow), serde / serde_json, chrono; single binary; Linux runtime, Windows compile check only.

**Spec:** `docs/superpowers/specs/2026-12-18-ammolite-tags-stats-focus-design.md`

## Global Constraints

- Stack stays Rust, egui / eframe 0.37, glow, single binary; no new dependency; Linux primary and Windows compile check (`cargo check --target x86_64-pc-windows-gnu`) only.
- UI copy is English, sentence case, plain and specific; no em dash (U+2014) anywhere in UI copy, docs, README, DESIGN, or source comments. Use the existing middle dot `·` where the spec shows it.
- Palette, fonts, radii, hairlines, no shadows/gradients/glass/cards; contrast at least 4.5:1 for text and 3:1 for non-text indicators in both themes.
- Every pointer or touch control is at least 44 px in both dimensions.
- `STATE_VERSION` stays 1. `Task.tags` and `StateFile.sessions` use `#[serde(default)]`; older files load without recovery.
- Timer rules, break rules, and day-crediting stay unchanged. `timer::credit_focus` is the single recording point; breaks and zero-second credits never record; sessions are append-only.
- Stats range is transient UI state defaulting to `Today`; general totals always come from `day_log`; session counts and tag rows come only from `sessions`.
- Top-strip height breakpoint stays 600 px (`height(599) == 88`, `height(600) == 44`); drag and the three 44 px window buttons stay usable in every view.
- Escape returns to Main focusing the owning strip button (`Settings`, `StatsNav`, `FocusNav`); global timer/task shortcuts are inactive outside Main.
- Load `antislop`, `antislop-code`, and `antislop-copywriting` before implementing; report the Antislop Delivery Gate PASS/FAIL per item in `docs/verification.md` and the final reply.
- On every commit in this repo use `git -c user.name="Ammolite Dev" -c user.email="dev@ammolite.local" commit ...`.

## Review Focus

1. Tag-only input (`#tag`, `#draft ...`, bare `#`) or an inline edit that parses to an empty title must never create a blank task, wipe a title, or clear the composer text; Add stays disabled and inline edit no-ops.
2. Old `state.json` without `tags`/`sessions` must load without recovery, keep old `day_log` totals in every range, start tag breakdown at new sessions, never fold legacy time into Untagged, keep `#untagged` distinct from `Untagged`, and count multi-tag sessions under each tag.
3. Break phases, `Skip break`, and zero-second stop must record no session; stop (Running or Paused), Pomodoro work completion, Countdown completion, and Flowtime `take_break` each record exactly one session at the completion timestamp's local day.
4. In Focus view, the task picker must be completely absent from layout, Tab order, keys, pointer, and AccessKit while Running or Paused; starting from the picker moves focus to primary, and stopping or finishing a countdown brings the picker back with focus on primary.
5. Top-strip nav (`Stats`, `Focus`, `Settings`) must fit without overlap or clipping at 360 px two-row and 600 px one-row, keep 44 px targets, hide `Focus today` before collision at extreme durations, and never cover the drag regions or window buttons.

---

### Task 1: Tags parser and data model migration

**Files:**
- Create: `src/tags.rs`
- Modify: `src/lib.rs`, `src/model.rs`, `src/timer.rs` (Task test literals only), `src/app.rs` (Task literals in production add + tests), `src/ui/dial.rs` (Task test literal)
- Test: unit tests inside `src/tags.rs`, `src/model.rs`

**Interfaces:**
- Produces in `src/tags.rs`:
  - `pub const MAX_TAGS: usize = 5;`, `pub const MAX_TAG_CHARS: usize = 24;`, `pub const MAX_TITLE_CHARS: usize = 120;`
  - `pub struct ParsedTask { pub title: String, pub tags: Vec<String> }` deriving `Clone, Debug, PartialEq, Eq`
  - `pub fn parse(input: &str) -> ParsedTask`
  - `pub fn hashtags(tags: &[String]) -> String` (space-joined `#tag` words, empty string for none)
  - `pub fn compose(title: &str, tags: &[String]) -> String` (title plus `hashtags` separated by one space when tags exist)
  - `pub fn labeled(title: &str, tags: &[String]) -> String` (title plus `hashtags` when present)
- Produces in `src/model.rs`:
  - `Task.tags: Vec<String>` with `#[serde(default)]`
  - `StateFile.sessions: Vec<FocusSession>` with `#[serde(default)]`
  - `pub struct FocusSession { pub day: String, pub secs: u64, pub task_id: Option<u64>, pub tags: Vec<String>, pub mode: Mode }` deriving `Clone, Debug, PartialEq, Eq, Serialize, Deserialize`
  - `StateFile::default().sessions` is empty; `Task` constructors in tests add `tags: Vec::new()`.
- Consumes: `crate::timer::Mode` already derives serde.

- [ ] **Step 1: Write failing parser and migration tests**

In `src/tags.rs` tests (using `parse`, `hashtags`, `compose`, `labeled`), cover:

```rust
assert_eq!(parse("Write spec #Work #deep"), ParsedTask { title: "Write spec".into(), tags: vec!["work".into(), "deep".into()] });
assert_eq!(parse("Fix bug #کار"), ParsedTask { title: "Fix bug".into(), tags: vec!["کار".into()] });
assert_eq!(parse("Issue #work, #deep"), ParsedTask { title: "Issue #work,".into(), tags: vec!["deep".into()] });
assert_eq!(parse("C# notes #"), ParsedTask { title: "C# notes #".into(), tags: vec![] });
assert_eq!(parse("#draft #draft #DRAFT #a #b #c #d #e"), ParsedTask { title: String::new(), tags: vec![] });
assert_eq!(parse("#onlytag"), ParsedTask { title: String::new(), tags: vec![] });
assert_eq!(parse("#-tag #work."), ParsedTask { title: "#-tag #work.".into(), tags: vec![] });
assert_eq!(parse("A #one #two #three #four #five #six"), ParsedTask { title: "A".into(), tags: vec!["one".into(), "two".into(), "three".into(), "four".into(), "five".into()] });
assert_eq!(parse("  spaced   out\ttitle  ").title, "spaced out title");
assert_eq!(parse(&format!("T #{}", "a".repeat(30))).tags[0].chars().count(), 24);
assert_eq!(parse(&format!("{} #tag", "ب".repeat(150))).title.chars().count(), 120);
assert_eq!(hashtags(&["work".into(), "deep".into()]), "#work #deep");
assert_eq!(compose("Write spec", &["work".into(), "deep".into()]), "Write spec #work #deep");
assert_eq!(labeled("Write spec", &["work".into()]), "Write spec #work");
```

Also assert duplicate-after-truncation tags dedupe, first-occurrence order is kept, and a 6th tag word is removed from the title and not stored. In `src/model.rs` tests, serialize a `StateFile` with two tasks (one with `tags: vec!["work".into()]`) and one `FocusSession`, then remove `"sessions"` and every task's `"tags"` from the JSON value, write it through `Store`, and assert `LoadOutcome::Loaded` gives empty defaults for the removed fields, `version == 1`, report has no recovery backup, and saving then loading round-trips the new fields. Add a fresh `StateFile` assertions update for `sessions.is_empty()`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test tags:: model::`
Expected: compile failure because `tags` module and fields do not exist.

- [ ] **Step 3: Implement `src/tags.rs` and model fields**

Register `pub mod tags;` in `src/lib.rs`. Parser rules: split on Unicode whitespace; a tag word starts with `#`, has a first char after `#` that is `char::is_alphanumeric`, and every char after `#` is alphanumeric, `-`, or `_`. Normalize by lowercasing (`to_lowercase()`), taking at most 24 chars, skipping empty, deduping in first-occurrence order, keeping at most 5. Non-tag words join with one space; cap title at 120 chars. If the parsed title is empty, return empty tags as well. Add fields and `FocusSession` to `src/model.rs`; update `StateFile::default` and default literal test constructors in `src/app.rs`, `src/model.rs`, `src/timer.rs`, `src/ui/dial.rs` with `tags: Vec::new()` (production `add_task` keeps `tags: Vec::new()` until Task 4).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all tests pass, including existing model recovery and roundtrip tests.

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/tags.rs src/model.rs src/timer.rs src/app.rs src/ui/dial.rs
git commit -m "feat: add task tags and focus session model"
```

---

### Task 2: Record a session at the credit choke point

**Files:**
- Modify: `src/timer.rs`
- Test: `src/timer.rs` tests

**Interfaces:**
- Consumes: `model::FocusSession`, `Task.tags` from Task 1.
- Produces: `fn credit_focus(state: &mut StateFile, task_id: Option<u64>, secs: u64, ts: i64, count_pomodoro: bool, mode: Mode)` (private), called from `stop`, `take_break`, and both `advance` focus-completion arms with the current timer mode.
- Behavior: if `secs == 0` return before any write. Clone the bound task's current `tags` (empty if missing) before mutating, credit `day_log` and task fields as today, then push `FocusSession { day: today_key(ts), secs, task_id, tags, mode }`.

- [ ] **Step 1: Write failing session tests**

Add timer tests asserting:

```rust
// stop (Running and Paused) records one session with tags snapshot and completion day
let mut s = state_with_task();
s.tasks[0].tags = vec!["work".into(), "deep".into()];
assert!(start(&mut s, Some(1), T0));
assert!(stop(&mut s, T0 + 95));
assert_eq!(s.sessions, vec![FocusSession { day: today_key(T0 + 95), secs: 95, task_id: Some(1), tags: vec!["work".into(), "deep".into()], mode: Mode::Pomodoro }]);
```

Add separate assertions that: a later edit of `s.tasks[0].tags` does not change the stored session; a paused stop records folded elapsed; a zero-second stop adds no session; Pomodoro work completion records `mode: Pomodoro`, `secs: POMODORO_WORK`, `day: today_key(completion_ts)` and break end adds none; `stop` on a break and Countdown completion add exactly one Countdown session; Flowtime `take_break` records one `mode: Flowtime` session of elapsed seconds and break end none; missing task records `task_id: Some(999)`, empty tags; midnight-crossing completion uses the completion-day key; the full Pomodoro four-cycle test has 4 sessions; and the absurd clock jump test has exactly 1 session.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test timer::tests`
Expected: compile failure (new argument/field) or assertion failures on `s.sessions`.

- [ ] **Step 3: Implement recording in `credit_focus`**

Update all four call sites to pass `mode`: `stop` uses `state.timer.mode`; `take_break` uses `Mode::Flowtime` (or `state.timer.mode`); Pomodoro and Countdown arms use the loop's `mode`. Snapshot tags before the mutable task borrow. Push the session after the existing writes.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test timer::tests`
Expected: all timer tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/timer.rs
git commit -m "feat: record focus session history on credit"
```

---

### Task 3: Pure Stats aggregation module

**Files:**
- Create: `src/stats.rs`
- Modify: `src/lib.rs`
- Test: unit tests inside `src/stats.rs`

**Interfaces:**
- Produces in `src/stats.rs`:

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatsRange { #[default] Today, SevenDays, AllTime }
impl StatsRange {
    pub const ALL: [StatsRange; 3];
    pub fn label(self) -> &'static str; // "Today", "7 days", "All time"
    pub fn adjacent(self, delta: i32) -> StatsRange; // wraps modulo 3
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TagBucket { Tag(String), Untagged }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagRow { pub bucket: TagBucket, pub secs: u64 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayBar { pub day: String, pub secs: u64 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatsSummary {
    pub general_secs: u64,
    pub session_count: usize,
    pub session_secs: u64,
    pub legacy_secs: u64,
    pub rows: Vec<TagRow>,
    pub overlap: bool,
    pub legacy: bool,
}

pub fn range_days(range: StatsRange, now: i64) -> Option<BTreeSet<String>>; // None for AllTime
pub fn summarize(state: &StateFile, range: StatsRange, now: i64) -> StatsSummary;
pub fn last_seven_days(state: &StateFile, now: i64) -> Vec<DayBar>; // oldest to newest, 7 entries
```

- Rules: local date arithmetic via `chrono::NaiveDate` on the local date of `now` (no fixed 86400-second steps); keys are `YYYY-MM-DD`. SevenDays = today and the 6 previous local dates; Today = today only; AllTime matches all keys. Use saturating arithmetic. General seconds sum `day_log` entries in range. Iterate sessions whose `day` is in range for `session_count`, `session_secs`, `overlap` (any in-range session with `tags.len() > 1`), and the breakdown map (`session.tags.is_empty()` adds to `TagBucket::Untagged`, otherwise adds `session.secs` to `TagBucket::Tag(tag)` for every tag). Keep rows with `secs > 0`; sort by `secs` descending, then tag label ascending, with `Untagged` after any tagged row on a tie. `legacy_secs = general_secs.saturating_sub(session_secs)`; `legacy = legacy_secs > 0`. `last_seven_days` maps the 7 local keys from 6 days ago through today to `day_log.get(key).unwrap_or(0)`.

- [ ] **Step 1: Write failing Stats tests**

Cover: `StatsRange::ALL.map(label)` equals `["Today", "7 days", "All time"]`; `adjacent(-1/1)` wraps; `range_days` at Jan 3 2026 returns `{"2026-01-03"}` for Today, the 7 keys `2025-12-28..=2026-01-03` for SevenDays, `None` for AllTime. Seed `StateFile` with `day_log` entries for today, yesterday, 8 days ago, and a future key; sessions: today `[work]` 100s, today `[work, deep]` 200s, yesterday `[untagged]` 50s, yesterday `[]` 30s, 8 days ago `[work]` 70s. Assert:
- Today: general 300 (or whichever day_log seeded), session_count 2, session_secs 300, rows sorted `Tag("work")=300` and `Tag("deep")=200`, overlap true, legacy follows `general - 300`.
- SevenDays: includes yesterday's `Untagged=30` and `Tag("untagged")=50` as separate rows; excludes the 8-days-ago session; tie ordering puts Untagged last among equal seconds; session_count counts multi-tag sessions once.
- AllTime: includes everything; general includes the future-key `day_log` entry (AllTime matches all keys).
- Old state with only `day_log`: general matches sum, session_count 0, rows empty, legacy true.
- `last_seven_days` returns 7 entries oldest to today with zero for missing days.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test stats::`
Expected: compile failure because `stats` module does not exist.

- [ ] **Step 3: Implement `src/stats.rs` and register it**

Add `pub mod stats;` to `src/lib.rs`. Use `chrono::{DateTime, Local, NaiveDate, Utc}` to get the local date, format keys with `%Y-%m-%d`, and subtract `chrono::Duration::days(n)`. Implement sorting with the explicit tie rule so `Untagged` never sorts before a tag on equal seconds.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test stats::`
Expected: all Stats tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/stats.rs
git commit -m "feat: add stats range and tag aggregation module"
```

---

### Task 4: App parses tags on add and inline edit

**Files:**
- Modify: `src/app.rs`
- Test: `src/app.rs` tests

**Interfaces:**
- Consumes: `crate::tags::{parse, compose}`.
- Produces: `App::add_task` stores `ParsedTask.title` and `ParsedTask.tags`, ignoring input whose parsed title is empty without clearing `add_text`; `App::start_edit` sets `Edit.text = tags::compose(&task.title, &task.tags)`; `App::commit_edit` updates title and tags together only when either differs and saves once; blank parsed title closes the edit without changing the task.

- [ ] **Step 1: Write failing App tag tests**

In `src/app.rs` tests assert:
- Add `"  Write   spec #Work #deep  "` creates one task titled `"Write spec"` with tags `["work", "deep"]`, deduped, 5-tag cap, 24-char truncation, and persisted tags after reload.
- Add `"#onlytag"` and `"#a #b"` create nothing, keep `add_text` unchanged, leave selection unchanged, and do not save.
- `start_edit(1).text` equals `"Write spec #work #deep"`; committing unchanged text does not save (delete `state.json`, commit identical composed text, file must still not exist).
- Edit to `"Renamed #deep #new"` stores title `"Renamed"` and tags `["deep", "new"]` in one save; edit to `"Tagless"` clears tags; edit to `"#only"` closes the edit and leaves title and tags untouched; cancel leaves both untouched.
- Removing a tag word in the inline text removes that tag while keeping the other tags and title.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test app::tests`
Expected: failures because tags are not parsed and edit text lacks tags.

- [ ] **Step 3: Implement tag parsing in `App`**

Use `tags::parse` in `add_task` and `commit_edit`. In `add_task`, compute parsed first; return on empty parsed title before clearing `add_text` or touching notice. In `commit_edit`, keep existing flow (take edit, clear notice/pending, return on empty parsed title), then update task fields when either differs and call `self.save()` once. In `start_edit`, use `tags::compose`. Set `Task.tags` from parsed tags in production `add_task`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test app::tests`
Expected: all App tests pass, including existing blank/trim/long-title tests.

- [ ] **Step 5: Commit**

```bash
git add src/app.rs
git commit -m "feat: parse and edit task tags in app actions"
```

---

### Task 5: App views, Focus model, and key routing

**Files:**
- Modify: `src/app.rs`, `src/timer.rs`
- Test: `src/app.rs`, `src/timer.rs` tests

**Interfaces:**
- `View` gains `Stats` and `FocusMode`.
- `Focus` gains `StatsNav`, `FocusNav`, `StatsBack`, `StatsRange`, `FocusModeTask`, `FocusModeBreak`, `FocusModePrimary`, `FocusModeSecondary`.
- `App` gains `pub stats_range: StatsRange` (default `Today`) and methods:
  - `pub fn open_stats(&mut self, now: i64)` (commit edit, view Stats, focus StatsBack, clear `copied_until`, `reveal_pending = true`)
  - `pub fn open_focus_view(&mut self, now: i64)` (commit edit, view FocusMode, clear `copied_until`, `reveal_pending = true`, focus `FocusModeTask` when Idle with no valid selected open task but at least one open task, else `FocusModePrimary`)
  - `pub fn close_stats(&mut self)` and `pub fn close_focus_view(&mut self)` (view Main, focus `StatsNav` / `FocusNav`, clear `copied_until`, `reveal_pending = true`); keep `open_settings` / `close_settings` behavior and focus `Settings` on close
  - `pub fn set_stats_range(&mut self, range: StatsRange)`; `pub fn next_stats_range(&mut self, delta: i32)` (wraps via `StatsRange::adjacent`)
  - `pub fn selected_open(&self) -> Option<u64>` (make the existing private helper public)
  - `fn focus_cycle(&self, now: i64) -> Vec<Focus>`, `fn move_focus(&mut self, from: Focus, dir: i32, now: i64)`, `fn normalize_focus(&mut self, now: i64)`
- In `timer.rs`: `pub fn break_prompt_due(&self, now: i64) -> bool` returns `self.status == Status::Running && self.break_due(now)`.
- Main cycle: `Add`, `Row` (if open), `DoneFold` (if done), `DoneRow` (if fold open and idle), `Mode` (idle), `Stepper` (idle Countdown), `Primary`, `Secondary` (active), `StatsNav`, `FocusNav`, `Settings`.
- Stats cycle: `StatsBack`, `StatsRange`. Stats keys: Escape closes; Tab/Shift+Tab moves; Enter/Space on Back closes; Left/Right on `StatsRange` step range with wrap; Enter/Space on `StatsRange` advances with wrap; pointer click handled in UI sets range and focus `StatsRange`; global keys are not handled.
- Focus view cycle: Idle with open tasks: `FocusModeTask`, `FocusModePrimary`; Idle without open tasks: `FocusModePrimary`; active: `FocusModePrimary`, `FocusModeSecondary`, with `FocusModeBreak` inserted immediately before `FocusModePrimary` only when `break_prompt_due(now)`. Focus view keys: Escape closes to Main focusing `FocusNav`; Tab/Shift+Tab moves; Up/Down on `FocusModeTask` moves open selection; Enter/Space on `FocusModeTask` starts the timer only when `selected_open()` is valid and sets focus `FocusModePrimary`; Enter/Space on `FocusModeBreak` calls `take_break(now)` then focuses `FocusModePrimary`; Enter/Space on `FocusModePrimary` calls `toggle_primary(now)`; Enter/Space on `FocusModeSecondary` calls `stop_timer(now)` and focuses `FocusModePrimary`. Global keys are inactive.
- Main neutral `Focus::None` key `F` (no modifiers) calls `open_focus_view(now)`; `F` is inactive in other views and focused controls. Main `StatsNav`/`FocusNav` Enter/Space open their views.
- Tick: after `advance` produces notices, normalize Focus view focus; if the timer is now Idle while in Focus view, set focus `FocusModePrimary` (picker returns). Normalization orders: Main includes the new strip buttons before Settings; Stats order `[StatsBack, StatsRange]` fallback `StatsBack`; Focus view order `[FocusModeTask, FocusModeBreak, FocusModePrimary, FocusModeSecondary]` fallback `FocusModePrimary`.

- [ ] **Step 1: Write failing App view tests**

Add tests in `src/app.rs` and `src/timer.rs`:
- Timer `break_prompt_due` is true only for Running Flowtime Focus at or past the cue; false when Paused.
- Opening Stats/Focus commits an active edit, clears copied feedback, sets `reveal_pending`, and sets the documented initial focus.
- Main Tab cycle expectations in existing tests add `StatsNav` and `FocusNav` before `Settings`; activation of each via Enter/Space opens the right view with the right focus. `F` opens Focus from neutral Main; `F` with Shift or from Settings/Stats/Focus or focused Row does nothing.
- Stats: Tab cycles Back ↔ Range, Shift+Tab reverses; Right/Left/Enter/Space wrap the three ranges; Escape and Enter/Space on Back close to Main focusing `StatsNav`; Back pointer path uses `close_stats`; global keys (`A`, `E`, `S`, `B`, `T`, `Num1..3`, `Delete`, Enter on neutral focus) change nothing in Stats.
- Focus: opening idle with valid selected task focuses Primary; with no selected open task but open tasks focuses Task and ensures selection; with no open tasks focuses Primary. From Task, Up/Down moves selection, Enter starts timer and focus becomes Primary, and while Running/Paused Tab cycle is Primary ↔ Secondary (never Task); Pause keeps Primary; Secondary Space calls stop and returns focus Primary. Flowtime due adds `FocusModeBreak` before Primary; Space on Break calls `take_break` and focuses Primary. Countdown finishing (`tick`) in Focus view returns to Idle with focus Primary; stopping shows picker cycle again. Escape closes to Main focusing `FocusNav`. Global keys do nothing in Focus view.
- Timer running continues and records sessions across `Settings`, `Stats`, and `FocusMode` via `tick`; notices are preserved.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test app::tests timer::tests`
Expected: compile failure for missing variants/methods.

- [ ] **Step 3: Implement views, focus cycles, and key routing**

Add the enum variants and App field, initialize `stats_range: StatsRange::default()`. Route keys in `route_keys`: editing branch first, then `Settings`, `Stats`, `FocusMode` (each non-Main view drops `Event::Text` events before routing), then Main. Update `handle_global_keys` for `F`; update Main activation match for `StatsNav`/`FocusNav`; add `route_stats_keys` and `route_focus_keys` implementing the interface above. Thread `now` through `focus_cycle`, `move_focus`, `normalize_focus`; update call sites and view-specific order tables. In `tick`, after notices, call `normalize_focus(now)` when in Focus view and force `FocusModePrimary` when the timer became Idle. In `apply_focus`, keep legacy behavior only for `Focus::Add` on Main; all new view variants fall into the existing `stop_text_input` branch.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test app::tests timer::tests`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add src/app.rs src/timer.rs
git commit -m "feat: add stats and focus views to app focus model"
```

---

### Task 6: Ledger tags, composer hint, and inline edit

**Files:**
- Modify: `src/ui/ledger.rs`
- Test: `src/ui/ledger.rs` tests

**Interfaces:**
- Consumes: `tags::{parse, hashtags, labeled}`; `App::start_edit`/`commit_edit` from Task 4.
- Produces: `can_add(text)` returns `!parse(text).title.is_empty()`; composer hint `Add a task… #tag`; open and done rows render a plain `#tag #tag` second line in Instrument Sans Medium 12.5 `ink_muted` when `task.tags` is non-empty, with the title and tag line stacked and vertically balanced inside the 48 px row (title upper, tags lower, about 18 px + gap + 15 px); without tags the title stays vertically centered as today. Done titles keep strikethrough only on the title, not tags. Row and checkbox labels use `tags::labeled(&task.title, &task.tags)`.
- Builder-owned: exact y offsets within the 48 px row, truncation width (same title area width), and small gap.

- [ ] **Step 1: Write failing ledger tests**

Update and extend `ledger.rs` tests:

```rust
assert!(!can_add(""));
assert!(!can_add("   "));
assert!(!can_add("#tag"));
assert!(!can_add(" #one #two "));
assert!(can_add("a"));
assert!(can_add("a #tag"));
assert!(can_add("س #کار"));
```

Add a pure row-layout helper test if extracted (title and tag line both within `[row.top(), row.bottom()]`, no overlap, centered as a block), or add helper assertions covering two-line vertical placement.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test ui::ledger::tests`
Expected: `can_add("#tag")` and tag-only cases fail.

- [ ] **Step 3: Implement ledger changes**

Change `can_add` to parse. Change composer hint copy to `Add a task… #tag`. In `open_row` and `done_row`, when not editing and `task.tags` is non-empty, paint the title in the upper half and a truncated `tags::hashtags(&task.tags)` galley in the lower half using `font(Weight::Medium, 12.5)` and `p.ink_muted`; keep the bound accent square, checkbox, time readout, delete target, hover and focus ring geometry unchanged. Build the accessible label with `tags::labeled` and pass it to the checkbox and row `WidgetInfo`. Tags must not render while `editing_this` is true because the edit field shows the composed title and tags.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test ui::ledger::tests && cargo test`
Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/ui/ledger.rs
git commit -m "feat: render task tags and accept tag syntax in composer"
```

---

### Task 7: Shared view helpers and Focus view

**Files:**
- Create: `src/ui/focus.rs`
- Modify: `src/ui/mod.rs`, `src/ui/widgets.rs`, `src/ui/settings.rs`, `src/ui/console.rs` (expose copy helpers `pub(crate) fn mode_label`, `pub(crate) fn notice_sentence`)
- Test: `src/ui/focus.rs`, `src/ui/mod.rs` tests

**Interfaces:**
- Consumes: `App` view/focus model from Task 5; `Timer::break_prompt_due`; `widgets::button`, `widgets::text_button`; `console::{mode_label, notice_sentence}`; `ui::settings` segmented track moved to `widgets::segmented_track(ui, width, options: &[(&str, bool)], focused: bool, p: &Palette) -> (Rect, Option<usize>)`.
- Produces in `src/ui/mod.rs`:
  - `pub(crate) fn column_layout(available: f32, window_width: f32) -> (f32, f32)` (560 px cap at 780 px breakpoint, same math as current Settings; settings calls it and its unit test moves with it)
  - `pub(crate) fn view_entry(ctx: &Context, key: &'static str) -> f32` (reduced returns 1.0; otherwise stores start time in temp data keyed by `("ammolite_view_entry", key)` and returns `motion::progress(start, time, motion::SLOW, reduced)`)
  - `pub(crate) fn clear_view_entry(ctx: &Context, key: &'static str)`
  - Keys: `"settings"`, `"stats"`, `"focus"`. `frame` clears entries for every view that is not active; Settings switches its local entry code to this helper with identical motion and layout.
- Produces in `src/ui/widgets.rs`: `pub(crate) fn fit_mono_size(ui: &Ui, text: &str, weight: Weight, start: f32, min: f32, max_width: f32) -> f32` stepping down by 4 px from `start` until the mono galley width fits `max_width` or size reaches `min`.
- Produces in `src/ui/focus.rs`:
  - `pub(crate) struct StateLine { pub text: String, pub rest: bool }`
  - `pub(crate) fn clock_text(app: &App, now: i64) -> String`: Flowtime Focus while active uses `now_elapsed`, otherwise `timer.remaining(now)`; Idle therefore shows `25:00` for Pomodoro, `00:00` for Flowtime, chosen duration for Countdown.
  - `pub(crate) fn state_line(app: &App, now: i64) -> StateLine`: notice sentence (rest false) first; then Paused `"Paused"`; then Running and `timer.break_due(now)` `"Break is due"` (rest true); then Running during Break `"Break"` (rest true); then Running during Focus `"{Mode} · Focus"` (rest false); else Idle `"{Mode} · Ready"` (rest false).
  - `pub(crate) fn picker_visible(status: Status) -> bool` (`Idle` only).
  - `pub fn focus_view(ui: &mut Ui, app: &mut App, now: i64, available_width: f32, window_width: f32, p: &Palette)`.
- Layout: Settings-style scroll area (`AlwaysHidden`, id `"focus_scroll"`), 560 px centered column via `column_layout`, entry slide 10 px from right plus opacity fade over `SLOW` (instant under Reduced). Inside column top to bottom:
  1. About 28 px top breathing room, then the clock centered in the column, Spline Sans Mono Bold `fit_mono_size(..., 112.0, 36.0, column_width)` `ink`; expose AccessKit label containing the clock text and state line (for example `format!("{clock}. {state}")`).
  2. State line centered, Instrument Sans Medium 13, wrapped, `rest` color when `StateLine.rest` else `ink_muted`.
  3. While active (`status != Idle`), bound task title when the bound task exists: Instrument Sans Medium 12.5 `ink_muted`, truncated one line, centered. Absent when Idle or missing task.
  4. When `timer.break_prompt_due(now)` is true: due prompt `flow_due_text()` (`You have been at it 25m.`) in `rest` plus `Take a break` text button in `rest` (focus flag `Focus::FocusModeBreak`, reveal when focused); click calls `app.take_break(now)` and sets focus `FocusModePrimary`; centered above controls.
  5. Controls row centered with 12 px gap: primary `widgets::button` label `Start`/`Pause`/`Resume` (Primary kind, enabled when active or `selected_open()` is valid; disabled tooltip `Select a task first`; focus flag `Focus::FocusModePrimary`; reveal when focused); clicking calls `app.toggle_primary(now)` and sets focus `FocusModePrimary`. When active, secondary `widgets::button` label `Stop` for focus phases or `Skip break` during Break (Secondary kind, always enabled, focus flag `Focus::FocusModeSecondary`; reveal when focused); clicking calls `app.stop_timer(now)` and sets focus `FocusModePrimary`.
  6. Idle task picker only when `picker_visible(status)`: quiet heading `Choose a task` (12.5 Medium `ink_muted`, left aligned), 6 px gap; if no open tasks, wrapped `No open tasks. Add one in the timer view.` (12.5 Medium `ink_muted`); otherwise open tasks in ledger order as quiet 44 px rows with hairline separators, title 15 Medium `ink` truncated single line, no checkbox/time/delete. Selected row (`app.selected == Some(id)`) uses `surface` fill and 1 px `line` border; when `app.focus == Focus::FocusModeTask` and selected, draw the 2 px accent ring and reveal. Hover fill uses `motion::FAST`; clicking selects via `app.select_task(id)` and sets focus `FocusModeTask` (does not start). While not Idle this block is not built at all (no allocation, interaction, focus, or AccessKit node).
  7. Footer `Esc returns to the timer.` 12 Medium `ink_muted`, 20 px bottom padding.
- `frame` dispatch: match `app.view`; `View::FocusMode` calls `focus_view`; Main keeps wide/narrow; Stats added in Task 8.

- [ ] **Step 1: Write failing Focus helper tests**

In `src/ui/focus.rs` tests with a temp store App:
- `clock_text` returns `25:00` idle Pomodoro, `00:00` idle Flowtime, chosen Countdown string idle; Flowtime Running shows elapsed; Pomodoro Running/Paused shows remaining.
- `state_line` cases: notice beats Paused and returns notice sentence with rest false; Paused `Paused`; Running Flowtime at cue `Break is due` rest true; Running Pomodoro Break `Break` rest true; Running focus `Pomodoro · Focus`; Idle `Flowtime · Ready`.
- `picker_visible(Idle)` true; Running and Paused false.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test ui::focus::tests`
Expected: compile failure because module and helpers do not exist.

- [ ] **Step 3: Implement shared helpers and Focus view**

Move `column_layout` into `ui/mod.rs` and update Settings imports/tests. Move the view entry code to `view_entry`/`clear_view_entry` and use key `"settings"` in Settings. Generalize `segmented_track` into `widgets.rs` over a slice and update Settings' two call sites. Add `fit_mono_size`. Create `src/ui/focus.rs` implementing the layout above and register `pub mod focus;` in `ui/mod.rs`; add `View::FocusMode` dispatch in `frame` and clear entry data for inactive views. Make `console::{mode_label, notice_sentence}` `pub(crate)` (and reuse `flow_due_text` or reproduce the exact string `You have been at it 25m.`). Use `Label::wrap` for lines that can wrap at 360 px; keep controls and clock within the column width.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test`
Expected: all tests pass; Settings behavior unchanged.

- [ ] **Step 5: Commit**

```bash
git add src/ui/mod.rs src/ui/widgets.rs src/ui/settings.rs src/ui/console.rs src/ui/focus.rs
git commit -m "feat: add focus view and shared view helpers"
```

---

### Task 8: Stats view

**Files:**
- Create: `src/ui/stats.rs`
- Modify: `src/ui/mod.rs` (register module and dispatch `View::Stats`)
- Test: unit tests inside `src/ui/stats.rs`

**Interfaces:**
- Consumes: `stats::{summarize, last_seven_days, StatsRange, TagBucket, StatsSummary}`; `ui::{column_layout, view_entry}`; `widgets::{segmented_track, fit_mono_size, text_button}`; `timer::{fmt_clock not needed, fmt_total}`; `model::today_key`; `app::App` methods from Task 5.
- Produces in `src/ui/stats.rs`:
  - `pub(crate) fn bar_height(secs: u64, max_secs: u64) -> f32` (0 when secs == 0 or max_secs == 0; otherwise 4.0 + 24.0 * (secs / max_secs), giving 4..=28)
  - `pub(crate) fn session_count_label(n: usize) -> String` (`"1 session"`, otherwise `"{n} sessions"`)
  - `pub(crate) fn bucket_label(bucket: &TagBucket) -> String` (`Tag(t) => "#{t}"`, `Untagged => "Untagged"`)
  - `pub(crate) fn notes(summary: &StatsSummary) -> Vec<&'static str>`: in order, `"No tag rows in this range yet."` when rows empty, `"Sessions with more than one tag count under each tag, so the rows can add up to more than the total."` when overlap, `"Older focus time stays in the total and has no tag rows."` when legacy.
  - `pub fn stats_view(ui: &mut Ui, app: &mut App, now: i64, available_width: f32, window_width: f32, p: &Palette)`.
- Layout: Settings-style hidden-scrollbar scroll area (`"stats_scroll"`), 560 px centered column via `column_layout`, entry slide/fade via `view_entry(ctx, "stats")`. Content top to bottom, using 0 default vertical item spacing and explicit spaces:
  1. Header row 48 px: `Stats` Instrument Sans SemiBold 24 `ink` left, `Back` `widgets::text_button` right (`p.ink`, focus `Focus::StatsBack`, reveal when focused, click calls `app.close_stats()`); hairline rule.
  2. 16 px space, range track: `widgets::segmented_track` with `[("Today", ...), ("7 days", ...), ("All time", ...)]` using `app.stats_range`; focused when `app.focus == Focus::StatsRange`; reveal when focused; if a segment is chosen set `app.set_stats_range(StatsRange::ALL[index])` and `app.focus = Focus::StatsRange`.
  3. 20 px space, general block: `Focus time` 12.5 Medium `ink_muted`; 2 px space; `fmt_total(summary.general_secs)` in Spline Sans Mono SemiBold starting 36 px shrunk with `fit_mono_size(..., 36.0, 24.0, column_width)` `ink`, 2 px space; `session_count_label(summary.session_count)` 12.5 Medium `ink_muted`.
  4. 20 px space, `Last 7 days` caption 12.5 Medium `ink_muted`; 8 px space; seven equal columns across the column width (each at least 44 px wide at 320 px content width). Each has a 28 px tall bar area ending on a 1 px `line` baseline running the full column width, an 8 px wide bar centered in the column with bottom on the baseline, heights from `bar_height(secs, max)` scaled to the max in the 7-day window (`ink_muted`, today's bar `ink`), and a day-of-month number (`day[8..]` as two digits) beneath in Spline Sans Mono Medium 12 (`ink` today, otherwise `ink_muted`). Each column uses hover sense with hover text and `WidgetInfo::labeled` label `"{day} · {fmt_total(secs)}"`; not in the Tab ring. Zero days show only the baseline.
  5. 20 px space, hairline rule, 20 px space, section heading `Tags` Instrument Sans SemiBold 16 `ink`, 6 px space. Each row 36 px tall, full column width, hairline bottom: label left Instrument Sans Medium 15 (`Tag` rows `ink`, `Untagged` row `ink_muted`) and duration right Spline Sans Mono Medium 12.5 `ink_muted` via `fmt_total`; informational, no bars/chips/icons, not focusable. No rows when breakdown is empty.
  6. Under rows or empty space, each `notes(&summary)` line in Instrument Sans Medium 12.5 `ink_muted`, 8 px apart, wrapped.
  7. 20 px space, footer `Esc returns to the timer.` 12 Medium `ink_muted`, 20 px bottom padding. Whole view scrolls at short heights.
- `ui/mod.rs`: register `pub mod stats;` and dispatch `View::Stats => stats::stats_view(ui, app, now, w, window_width, &p)`.

- [ ] **Step 1: Write failing Stats UI helper tests**

Assert:
- `bar_height(0, 100) == 0.0`; `bar_height(100, 100) == 28.0`; `bar_height(50, 100) == 16.0`; `bar_height(1, 1000) >= 4.0 && <= 4.2`.
- `session_count_label(0) == "0 sessions"`, `1 == "1 session"`, `3 == "3 sessions"`.
- `bucket_label(Tag("untagged")) == "#untagged"` and differs from `bucket_label(Untagged) == "Untagged"`.
- `notes` empty summary returns only the no-rows line; summary with overlap and legacy returns all three in the documented order; rows + overlap + legacy returns two without the no-rows line.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test ui::stats::tests`
Expected: compile failure because module does not exist.

- [ ] **Step 3: Implement Stats view and dispatch**

Build the view per layout using `summarize` and `last_seven_days`. For tags duration use `fmt_total`. Keep all text wrapped where prose can exceed 320 px. Wire `View::Stats` in `frame`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test ui::stats::tests && cargo test`
Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/ui/stats.rs src/ui/mod.rs
git commit -m "feat: add hybrid stats view"
```

---

### Task 9: Top strip navigation

**Files:**
- Modify: `src/ui/top_strip.rs`
- Test: `src/ui/top_strip.rs` tests

**Interfaces:**
- Consumes: `widgets::text_button`, `widgets::text_button_width`, `window::{window_buttons, BUTTONS_WIDTH, WindowAction, window_command}`, App open/close methods and `stats` unchanged `Focus today` from `day_log`.
- Produces (builder-owned shape; suggested pure helper so geometry is testable):
  - `struct StripLayout { two_row: bool, wordmark_rect: Rect, focus_rect: Option<Rect>, nav: [Rect; 3], window_row: Rect, drag_regions: Vec<Rect> }`
  - `fn strip_layout(rect: Rect, wordmark: Vec2, focus: Vec2, nav_widths: [f32; 3]) -> StripLayout`
  - Constants: existing `ROW_HEIGHT = 44.0`, `SIDE_INSET = 20.0`, `FOCUS_GAP = 16.0`; add `NAV_GAP = 4.0`, `WINDOW_GAP = 8.0`, two-row collision gap `8.0`, one-row collision gap `12.0`.
- Layout:
  - Nav widths are `widgets::text_button_width(ui, label)` for `"Stats"`, `"Focus"`, `"Settings"` (min 44, 44 tall), order left to right `Stats`, `Focus`, `Settings` with 4 px gaps.
  - Two-row (width < 600, height 88, existing breakpoint): row 1 wordmark `Ammolite` centered vertically at x = left + 20, window buttons flush right occupying the rightmost 132 px; drag covers row 1 left of the window buttons. Row 2: `Focus today` at x = left + 20 centered vertically; nav group right-aligned with `Settings` right edge at rect.right() - 20. Show `Focus today` only if its right edge + 8 <= nav group left; otherwise omit that frame. Drag covers row 2 except the three nav rects (all gaps and remaining space included).
  - One-row (width >= 600, height 44): wordmark at x = 20, then `Focus today` at wordmark.right + 16; nav group right edge at `rect.right() - BUTTONS_WIDTH - 8`; window buttons flush right. Show `Focus today` only if its right edge + 12 <= nav group left; otherwise omit it. Drag covers everything except the three nav rects and window buttons.
- Rendering/actions: each nav button is a `widgets::text_button` at its layout rect with `p.ink`, focused when `app.focus` equals `StatsNav` / `FocusNav` / `Settings`, and on click:
  - `Stats`: if `app.view == View::Stats`, set focus `StatsBack` and `reveal_pending = true`; else `app.open_stats(now)`.
  - `Focus`: call `app.open_focus_view(now)` (re-running the open behavior when already in Focus view: default focus and reveal).
  - `Settings`: keep current behavior (if already Settings set focus `SettingsBack` and reveal; else `app.open_settings(now)`).
- Keep the 1 px bottom hairline, existing window buttons, and drag/double-click behavior; drag regions must not overlap nav or window buttons.

- [ ] **Step 1: Write failing strip layout tests**

Using sample widths (`wordmark = 80.0`, `nav_widths = [46.0, 51.0, 68.0]`, focus width 120.0) on `Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height(width)))`:
- Existing height test stays (`599 -> 88`, `600 -> 44`, etc.).
- At 360 (two-row): `nav` y = 44, heights 44, widths >= 44, settings.right = 340, buttons do not overlap each other or the window buttons, `focus_rect` is Some and ends at least 8 px before `nav[0].left`; with focus width 200 it is None; every drag region has zero-area intersection with nav rects and window buttons; all rects are inside the strip.
- At 430, 599: same invariants, focus fits typical width.
- At 600 (one-row): nav y = 0, settings.right = 600 - 132 - 8 = 460, nav widths >= 44, focus fits with 120 px and is None with 200 px, drag regions exclude nav and window buttons.
- At 1000: one-row layout, buttons inside strip, focus line visible, drag regions span the remaining strip area.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test ui::top_strip::tests`
Expected: compile failure because new helper does not exist.

- [ ] **Step 3: Implement `strip_layout` and wire top strip**

Measure wordmark and focus line galleys, compute nav widths via `widgets::text_button_width`, call `strip_layout`, paint wordmark and optional focus line from the returned rects, create child UIs for the three text buttons, call `window::window_buttons(ui, layout.window_row, p)`, paint the hairline, and register drag regions with `drag` for each rect in `layout.drag_regions` using unique indices. Keep `height()` unchanged.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test ui::top_strip::tests && cargo test`
Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/ui/top_strip.rs
git commit -m "feat: add stats and focus navigation to top strip"
```

---

### Task 10: Live verification, screenshots, docs, and Antislop gate

**Files:**
- Modify: `DESIGN.md`, `README.md`, `docs/verification.md`
- Refresh/add: `docs/screenshots/*.png`
- Create/update: `.superpowers/sdd/2026-12-18-ammolite-tags-stats-focus/progress.md` (or the ledger location used by the harness)

- [ ] **Step 1: Run static and automated checks**

Run:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo check --target x86_64-pc-windows-gnu
git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src
```

Expected: fmt clean; all tests pass; clippy has no warnings; release binary builds; Windows target compiles (never claim a Windows exe); em dash grep exits 1 with no output.

- [ ] **Step 2: Live checks under Xvfb**

Start Xvfb `:99` at `1400x900x24` with no window manager, run the release binary with an isolated empty `AMMOLITE_DATA_DIR` per scenario, drive with XTest pointer/keyboard (same approach as prior verification), read `state.json` for persistence assertions, and capture screenshots with ffmpeg x11grab cropped to the window with pointer hidden. Check and record:
- Tags: add tasks with `#work #deep`, mixed case, Unicode `#کار`, punctuation, 5-tag cap, 24-char tag, tag-only input (Add disabled, Enter leaves text), row second-line display, inline edit showing composed title+tags, add/remove tag in inline edit, done-row tags not struck, save/reload, AccessKit label text in source/tests.
- Migration: seed old-format `state.json` without `tags`/`sessions` (with `day_log` and a task), launch, verify normal load with no recovery banner, Stats general total and `0 sessions`, no tag rows, legacy note; run a short focus session with a tagged task, verify session count and tag row appear while legacy total stays.
- Stats: Today / 7 days / All time switching, 7-day bars and day numbers, empty state, multi-tag overlap note, `#untagged` vs `Untagged`, count-down/stop paths, keyboard Tab/arrows/Enter/Escape, dark and light, 430 default, 360 x 520 minimum, 1000 wide.
- Focus: open via `F` and strip button, idle picker and selection, Start/Pause/Resume/Stop, Pomodoro work completion auto-break and `Skip break`, Countdown completion returning to idle with picker focused cycle, Flowtime due prompt and `Take a break`, picker absent while Running/Paused, Escape back to Main focusing strip `Focus`, timer continues and saves while Settings/Stats open, 360 x 520 scroll, wide 1000.
- Top strip: widths 360, 430, 599 600, 1000; three nav buttons visible with 44 px targets, no overlap, `Focus today` fits or cleanly hides at extreme values; hover/click/drag regions and window button hover still work; heights 88/44.
- Known limits recorded: old `day_log` has no tag breakdown or session count; old titles with `#word` are not retroactively parsed until edited; sessions are append-only with no pruning/export; tag syntax is whitespace-delimited and splits literal `#word` in new/edited titles; no tag manager/filter; Xvfb has no real window manager or screen reader; Windows is compile-checked only with no runtime tested.

- [ ] **Step 3: Refresh screenshots and update docs**

Refresh the existing 21 screenshots so they show the new top strip and preserve their scenarios; add new numbered screenshots for tags in light/dark, inline edit with tags, Stats Today / 7 days / All time, legacy-only Stats, overlap/Untagged notes, empty Stats, Focus idle picker, Focus running, Focus paused, Flowtime break due, 360 x 520 minimum, 600 px single-row strip, wide Stats and Focus. Update `DESIGN.md` (tag rows and typography, Stats and Focus view direction/layout/typography, top strip nav layout at 360/600, focus and key maps, motion entry list, copy list) with no em dashes. Update `README.md` (features, tag syntax and caps, shortcuts `F`, `Esc`, view navigation, Stats behavior and multi-tag/legacy notes, known limits). Update `docs/verification.md` (setup, automated evidence with exact test counts, click-through tables for Tags/Stats/Focus/Top strip with file and geometry evidence, contrast confirmation for new pairings using existing tokens, known limits, screenshot table, and the Antislop Delivery Gate with a PASS/FAIL line per applicable item for this branch). Update the SDD ledger with task commits, test results, live checks, and any deferred minor findings.

- [ ] **Step 4: Run the Antislop Delivery Gate and final checks**

Load `antislop` and verify the delivery gate items against the actual diff and docs; fix any failure and rerun fmt/test/clippy/build/Windows check/em-dash grep. Record PASS/FAIL per item in `docs/verification.md` and prepare the final Persian reply with gate results, any deferred minors, and the Ponytail closing note (what was skipped or not checked and the risk).

- [ ] **Step 5: Commit verification and docs**

```bash
git add DESIGN.md README.md docs/verification.md docs/screenshots
git commit -m "docs: verify tags, stats, focus view, and strip navigation"
```

---

## Self-review notes

- Spec coverage: model and migration (Task 1), session recording paths (Task 2), stats range/aggregation (Task 3), tag add/edit (Task 4), views/focus/key routing/timer continues (Task 5), row tags/plain text/inline edit/can_add (Task 6), Focus view layout/controls/picker/entry/shared helpers (Task 7), Stats view layout/range/7-day/tag rows/notes (Task 8), top strip geometry/actions/drag (Task 9), live checks/screenshots/docs/gate (Task 10).
- Builder-owned points left open: exact pixel offsets inside rows and spacing not fixed above, exact `StripLayout` field names, whether row layout helpers are extracted, screenshot file numbering after the existing 21, and how XTest/ffmpeg live scripts are organized under `/tmp/opencode`.
- Type consistency: `StatsRange`, `TagBucket`, `StatsSummary`, `FocusSession`, `ParsedTask`, `view_entry`, `column_layout`, `segmented_track`, `fit_mono_size`, `break_prompt_due`, and all listed App methods have one name and signature used consistently across tasks.
