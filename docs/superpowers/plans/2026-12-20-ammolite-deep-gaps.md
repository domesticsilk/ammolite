# Ammolite Deep Gaps Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close the three deep gaps in Ammolite: correctable worklog plus idle pause, inline due/repeat/reminder scheduling, and live search plus archive.

**Architecture:** Extend the existing `StateFile` with serde-defaulted fields (state version stays 1), add a pure `schedule` module for date/token math, a `worklog` module for session mutation arithmetic, and an `idle` platform helper. App methods own state transitions; existing Stats, Settings, and ledger surfaces render new sections/rows with existing widgets and keyboard cycles.

**Tech Stack:** Rust 2021, egui/eframe 0.37, serde/serde_json, chrono 0.4, libc (already locked) for runtime X11 loading; no new UI framework.

**Spec:** `docs/superpowers/specs/2026-12-20-ammolite-deep-gaps-design.md`

## Global Constraints

- Do not commit: the branch already carries owner work; keep all changes uncommitted.
- No `U+2014` em dash in source, docs, or copy; no new palette values or themes; 124 themes and AA tests stay.
- State and export version stay 1; old `state.json` and exports load with defaults; new fields serialize on next save.
- 44 px targets, `widgets::CORNER` (2 px) corners, hairline rules; hatch only Stats `Older focus`, Done fold, and the new Archived fold swatch (no other hatch).
- No new dependency except `libc = "0.2"`, already present in `Cargo.lock`.
- Active timers lock task mutations (add allowed; archive/restore/toggle/edit/delete/import blocked) but not search, session log correction, or reminders.
- Focus layout, timer mode durations, Stats charts, and theme picker behavior stay unchanged.
- Verify Windows with `cargo check --target x86_64-pc-windows-gnu` only; no Windows runtime here.
- Run live visual checks with a fresh data dir under `/tmp/opencode/`; never overwrite `docs/screenshots/`.

## Review Focus

- **Legacy state and arithmetic:** old state files with sessions lacking ids, or edits/deletes on sessions whose task was archived/deleted, must not panic or desync `day_log` from sessions/task time; clamping at zero and counted-pomodoro decrement/restore are covered in Task 2 tests and Task 1 migration tests.
- **Idle boundary:** idle pause must clamp to the running segment start, exclude idle time from credited focus, never fire on breaks/paused/off toggle, and never double-pause; covered in Task 2 tests.
- **Schedule edges:** malformed tokens stay in titles; month-end clamp, overdue recurrence catch-up, and date overflow behavior are pinned in Task 1 tests; repeat completion while timer active is tested in Task 3.
- **Search/archive visibility:** filtering must normalize hidden selections and prevent E/D/L/Delete/Alt+Move from acting on hidden rows; archived delete undo must restore archived state; covered in Tasks 3 and 5 tests.
- **Reminder duplication:** a reminder fires once per due date across repeated ticks and restarts, not for done/archived tasks, and old done tasks with `done_at = None` are never auto-archived; covered in Task 3 tests.

---

### Task 1: Model fields, schedule math, parser tokens, migration and import sanitization

**Files:**
- Create: `src/schedule.rs` (module declared in `src/lib.rs`)
- Modify: `src/model.rs` (Task, FocusSession, StateFile, Settings, helpers, tests)
- Modify: `src/tags.rs` (ParsedTask, parse_at/parse, compose, tests)
- Modify: `src/transfer.rs` (sanitize new fields, tests)
- Modify: `src/app.rs` (add_task/start_edit/commit_edit call updated parser/compose signatures)

**Interfaces:**
- Consumes existing `model::{today_key, StateFile, Task}`, `chrono::Local/NaiveDate`.
- Produces:
  - `model::Repeat { Daily, Weekdays, Weekly, Monthly }` (serde lowercase).
  - `Task { due: Option<String>, repeat: Option<Repeat>, remind_mins: Option<u16>, done_at: Option<i64>, archived: bool, reminded_for: Option<String> }`.
  - `FocusSession { id: u64, counted_pomodoro: bool, ..existing }`.
  - `StateFile::next_session_id: u64` (default 1); `StateFile::normalize_session_ids(&mut self) -> bool`.
  - `schedule::{local_date(now: i64) -> NaiveDate, parse_due(token: &str, today: NaiveDate) -> Option<String>, parse_remind(token: &str) -> Option<u16>, fmt_remind(mins: u16) -> String, next_due(repeat: Repeat, due: Option<&str>, today: NaiveDate) -> Option<String>, due_label(due: &str, today: NaiveDate) -> (String, bool), schedule_summary(task: &Task, today: NaiveDate) -> Option<String>, local_minutes(now: i64) -> u16, reminder_ready(task: &Task, now: i64) -> bool}`.
  - `tags::ParsedTask { title, tags, estimate_mins, due, repeat, remind_mins }`; `tags::parse_at(input, now) -> ParsedTask`; `tags::parse(input)` wrapper using local now; `tags::compose(title, tags, estimate_mins, due, repeat, remind_mins) -> String`.

- [ ] **Step 1: Write failing tests for schedule math and parser**

In `src/schedule.rs` tests: `parse_due` resolves `@today`, `@tomorrow`, `@mon` (including same-day and wrap), exact `@2026-12-25`, rejects `@2026-02-30` and `@foo`; `next_due` daily/weekly/weekdays (Friday -> Monday)/monthly Jan 31 -> Feb 28 and leap year, always strictly after today with overdue catch-up, no due uses today; `parse_remind("!09:05") == Some(545)`, rejects `!24:00`, `!9:00`, `!12:60`; `due_label` overdue/today/tomorrow and year handling; `schedule_summary` joins parts with ` · `; `reminder_ready` before/after time and overdue. In `src/tags.rs`: tags/repeat/reminder/due token removal, later token replacement, reminder kept in title without due, invalid tokens stay, canonical compose order, tag-only-like empty title rejection. In `src/model.rs`: old state JSON without new fields deserializes with defaults (`idle_pause == true`, `archived == false`, `counted_pomodoro == false`); `normalize_session_ids` assigns zero/duplicate ids and raises `next_session_id`. In `src/transfer.rs`: valid new fields round trip; malformed due/reminder range/archived-not-done rejected; duplicate session ids normalized.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib schedule tags model transfer`
Expected: compile failures for missing fields/functions.

- [ ] **Step 3: Implement model fields, schedule module, parser, normalization, sanitize**

Add serde-default/skip_serializing_if per spec. Keep `parse(input)` working for existing tests (absolute tokens unaffected) and migrate App call sites to `parse_at(input, now)`. `compose` canonical order: title, `#tags`, estimate, `@YYYY-MM-DD`, `~repeat`, `!HH:MM`. Weekday `@xxx` resolves next occurrence including today. Reminder requires due in same input; if due absent, keep the reminder word as title text. For current running timer sessions, `credit_focus` temporarily constructs new fields with placeholders (`id: 0`, `counted_pomodoro: false`), fixed in Task 2. Transfer `sanitized` validates due/reminded_for via `NaiveDate::parse_from_str` + formatting round trip, `remind_mins <= 1439`, rejects `archived && !done`, then calls session id normalization. `Default`/serde default for `Settings::idle_pause` is true.

- [ ] **Step 4: Run tests and static checks**

Run: `cargo test --quiet` (existing tests updated only where `ParsedTask` literals change), `cargo clippy --all-targets -- -D warnings`, `cargo check --target x86_64-pc-windows-gnu`.
Expected: all pass, clippy clean.

---

### Task 2: Session id allocation, worklog mutation, Stats consistency, idle platform module and Settings toggle

**Files:**
- Create: `src/worklog.rs`, `src/idle.rs` (modules in `src/lib.rs`)
- Modify: `Cargo.toml` (add `libc = "0.2"`)
- Modify: `src/timer.rs` (`credit_focus` assigns session id + counted_pomodoro; `pause_at`)
- Modify: `src/alerts.rs` (idle notification helper)
- Modify: `src/app.rs`, `src/ui/settings.rs`, `src/ui/mod.rs` (idle setting field/UI + banner)
- Tests in each file.

**Interfaces:**
- Consumes Task 1 fields; `model::StateFile`.
- Produces:
  - `timer::pause_at(state: &mut StateFile, at: i64) -> bool`; `pause` delegates to it.
  - `worklog::{update_secs(state: &mut StateFile, session_id: u64, new_secs: u64) -> bool, remove(state: &mut StateFile, session_id: u64) -> Option<(FocusSession, usize)>, restore(state: &mut StateFile, session: FocusSession, index: usize)}`.
  - `idle::seconds_since_input() -> Option<u64>`.
  - `alerts::notify_idle(notifications: bool)` (no chime).
  - `App { idle_banner: Option<String>, .. }`, `App::set_idle_pause(enabled: bool)`, `App::maybe_pause_idle(now: i64, idle_secs: u64) -> bool`.
  - `Focus::SettingsIdle`.

- [ ] **Step 1: Write failing tests**

`worklog` tests: update session secs adds/subtracts delta across `session.secs`, `day_log[day]`, resolving task `logged_secs`; clamps at zero; deleted task only changes day_log; counted_pomodoro edit clears flag and decrements once; delete removes session and adjusts totals; restore exact; `timer` tests for `pause_at` folding elapsed and session id allocation/counted flag for full pomodoro completions vs stop/partial/manual log. `idle` tests: decision tests on `maybe_pause_idle` (off toggle no-op, Running+Focus pauses at now-idle clamped to segment start and elapsed excludes idle, break/paused no-op, second call no double pause, banner text); `alerts` copy test. Settings tests assert idle toggle persists and defaults on.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib worklog idle timer alerts` and the new app/settings tests.
Expected: compile failures for missing APIs.

- [ ] **Step 3: Implement**

`credit_focus`: allocate unique session id from `next_session_id` (skip existing), set `counted_pomodoro = count_pomodoro`, keep existing credit semantics. `worklog` arithmetic uses signed delta saturating helper for u64. counted_pomodoro decrement only when duration actually changes/delete; restore adds back exactly. Idle Linux: `dlopen` `libX11.so.6` and `libXss.so.1` via `libc`, cache symbols, `XOpenDisplay(std::ptr::null())`, `XDefaultScreen`, `XRootWindow`, `XScreenSaverAllocInfo`, `XScreenSaverQueryInfo`, return `ms_away / 1000`, close display, free info with libc::free; return None on missing `DISPLAY`, symbol, or null display/info. Windows FFI `GetLastInputInfo` + `GetTickCount` with 32-bit wrapping; other cfg `None`. App `tick`: after timer advance check idle when setting on, Running, phase Focus; call `maybe_pause_idle`; on pause save, set `idle_banner = Some(format!("Paused at {} after 5 minutes without input.", local_hhmm(pause_at)))`, call `alerts::notify_idle(settings.notifications)`. Dismiss banner UI in `ui/mod.rs`; clear on next timer action. Settings UI adds `idle_track` segmented On/Off under Notifications with copy from spec; focus cycle adds `SettingsIdle` after `SettingsNotifications`; route keys left/right/activate; update settings focus tests.

- [ ] **Step 4: Run tests and checks**

Run: `cargo test --quiet`, `cargo clippy --all-targets -- -D warnings`, `cargo check --target x86_64-pc-windows-gnu`.
Expected: pass; update app focus tests for new SettingsIdle cycle entry.

---

### Task 3: App backend for repeating completion, reminders, archive, shared undo, and search filtering

**Files:**
- Modify: `src/app.rs` (new fields/methods, undo enum, tick reminder/auto-archive, tests)
- Modify: `src/model.rs` or `src/schedule.rs` (auto-archive helper if cleaner; `ARCHIVE_AFTER_SECS = 30 * 86400`)
- Modify: `src/alerts.rs` (reminder notification with optional chime)
- Modify: `src/ui/mod.rs` (render idle/reminder banners and dismiss actions)
- Tests in `src/app.rs`, `src/ui/mod.rs`, `src/alerts.rs`.

**Interfaces:**
- Consumes Tasks 1–2.
- Produces on `App`:
  - `pub enum UndoAction { Task { task: Task, index: usize }, Session { session: FocusSession, index: usize } }`; field `undo: Option<(UndoAction, i64)>`; `undo_last`; existing `undo_delete` callers/tests migrate.
  - `pub search_open: bool, pub search_query: String, pub archive_open: bool, pub archive_selected: Option<u64>, pub reminders: Vec<String>`, pending flags.
  - `App::task_matches(&self, task: &Task) -> bool`, `App::visible_open(&self) -> Vec<u64>`, `App::visible_done(&self) -> Vec<u64>`, `App::visible_archived(&self) -> Vec<u64>`, `App::open_search(&mut self)`, `App::close_search(&mut self)`, `App::normalize_filtered_selection(&mut self)`.
  - `App::archive_task(&mut self, id: u64)`, `App::restore_task(&mut self, id: u64)`, `App::move_archive_selection(&mut self, delta: i32)`, `App::selected_archived(&self) -> Option<u64>`.
  - `App::check_reminders(&mut self, now: i64) -> bool` (called from tick; shows banners and alerts).
  - `alerts::notify_reminder(title: &str, sound: bool, notifications: bool)`.

- [ ] **Step 1: Write failing tests**

Repeat completion: open repeating task in Done? (completion advances same task, due next, logged_secs/pomodoros reset, no Done row, selection kept, reminder cleared, blocked when timer active). Reminder: fires at due/time, overdue catch-up, only once across ticks/restart via `reminded_for`, skips done/archived, banner queued, sound/notification toggles respected (copy/helper logic test). Auto archive: launch with done task `done_at = now - 30d` archives and saves; `done_at = None` or younger stays; archived excluded from visible counts. Undo: task delete still restores exact task including archived; session delete undo restores via `worklog::restore`; latest deletion wins. Search: matching title/hashtags case-insensitive, empty/whitespace no filter, hidden selection normalization, close clears query.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib app alerts`
Expected: compile/test failures for new APIs.

- [ ] **Step 3: Implement**

`toggle_done` branch for repeating open task; non-repeat sets/clears `done_at`; `archive/restore` idle-only; auto archive in `App::new` after notices, save once if changed. Unified undo banner text: task `Deleted “{title}”`, session `Deleted session: {duration} · {label}`; 10 s expiry in tick; Ctrl+Z restores latest. Reminder check in tick (run each tick but persisted flag dedupes; per task fire only once; push banner `Reminder: {title} · {HH:MM}`; call `alerts::notify_reminder` with sound/notifications). Search helpers use lowercase haystack `title + " " + hashtags`. Selection normalization called after filter/range/task mutations. Clear idle banner and reminder banners on corresponding actions per spec.

- [ ] **Step 4: Run tests and checks**

Run: `cargo test --quiet`, `cargo clippy --all-targets -- -D warnings`, `cargo check --target x86_64-pc-windows-gnu`.
Expected: pass.

---

### Task 4: Stats Focus log UI and keyboard editing/undo

**Files:**
- Modify: `src/ui/stats.rs` (Focus log section and row helpers/tests)
- Modify: `src/app.rs` (Focus::StatsLog, selection, session editor state, key routing, Stats focus cycle)
- Modify: `src/ui/mod.rs` (banner rendering/undo already shared; confirm)
- Tests in `src/app.rs`, `src/ui/stats.rs`.

**Interfaces:**
- Consumes `worklog`, App undo/search/reminder fields.
- Produces:
  - `App { stats_log_selected: Option<u64>, session_edit: Option<SessionEdit> }`, `SessionEdit { session_id, text, focus_pending }`.
  - `App::visible_session_log(&self, now: i64) -> Vec<FocusSession>` (newest-first, day desc then original index desc, capped 20, plus total count helper) or equivalent tested helper.
  - `Focus::StatsLog`.
  - `ui/stats.rs`: `focus_log_block`, `session_row` internal.

- [ ] **Step 1: Write failing tests**

Stats view model tests: order/cap and range filtering; 20-note text; row label for live/archived/deleted/none tasks. App key tests: Tab cycle StatsBack -> StatsRange -> StatsLog when sessions exist and skip without; Up/Down; Enter opens editor, typing new duration Enter commits and updates totals, Esc cancels, invalid/unchanged no change; Delete removes with shared undo and `Ctrl+Z` restores; range change clamps selection; editor consumes global keys; editing while timer active allowed.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib stats ui::stats app::tests`
Expected: failures for new focus/UI APIs.

- [ ] **Step 3: Implement**

Add section after tag rows before accuracy; uses existing typography/palette (title Instrument Sans 15 Medium, meta 12.5 muted, duration mono 12.5 muted, delete X hairline hover danger matching ledger). Inline duration field reuses text input style (44 px, `bg`/`surface`, 1 px line, 2 px corners). Route keys: before global/editing routes handle `session_edit` Enter/Esc/Tab/click-away commit; update focus cycle and normalization; delete control hover/selected as ledger. Undo banner already covers session label.

- [ ] **Step 4: Run tests and checks**

Run: `cargo test --quiet`, `cargo clippy --all-targets -- -D warnings`.
Expected: pass.

---

### Task 5: Main ledger search, schedule line, done archive action, Archived fold/rows, focus/keyboard

**Files:**
- Modify: `src/ui/ledger.rs` (header search button, search field, filtered lists, schedule line, done archive glyph, archived fold/rows, footer hint; layout tests)
- Modify: `src/app.rs` (Focus::{Search, ArchiveFold, ArchiveRow}, search text handling, archive keys, focus cycles, selection/key normalization)
- Tests in `src/ui/ledger.rs`, `src/app.rs`.

**Interfaces:**
- Consumes Task 3 App backend, Task 1 `schedule_summary`, existing `done_fold_layout` / hatch.
- Produces `Focus::{Search, ArchiveFold, ArchiveRow}` and ledger row helpers.

- [ ] **Step 1: Write failing tests**

Key tests: `/` opens/focuses search only from neutral Main; Search joins cycle after Add; typing in search does not trigger global shortcuts; Esc from any Main focus closes/clears search unless task editor open (editor cancels first); Tab leaves text focus keeping query/filter; filtered counts and `No tasks match.`; E/D/L/Delete/Alt+Up/Down ignore hidden selection; done row `A` archives while neutral `A` focuses composer; ArchiveFold/ArchiveRow cycle when open; Enter restores archived to Done; Delete archived and Ctrl+Z restores archived state; timer active blocks archive/restore and locks archived rows. Ledger tests: header stays 44 px and fits 360; schedule second line truncates and keeps time meta/checkbox positions; archived fold layout uses same swatch/chevron spacing; archived row keeps restore+delete 44 px targets at narrow width.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test --lib ledger app::tests`
Expected: failures for new focus variants/UI helpers.

- [ ] **Step 3: Implement**

Header: Tasks label + 44 px search glyph + mono open count. Search field 48 px below composer. Filter lists through `visible_*`, preserve fold rules, forced-open archived during non-empty query. Open row second line: tags + schedule summary with due color emphasis; done/archived omit schedule. Done row archive glyph 44 px before delete; hover/focus styling; `A` on DoneRow archives. Archived fold uses done fold layout with `Archived ({n})` and hatch swatch; archived rows muted, strikethrough, restore glyph + delete X, no checkbox toggle; keyboard per spec. Update footer hint and all Main focus cycle/key routing/tests. Timer active locking behavior preserved.

- [ ] **Step 4: Run tests and checks**

Run: `cargo test --quiet`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check`.
Expected: pass and formatted.

---

### Task 6: Docs, full verification, and live Xvfb capture pass

**Files:**
- Modify: `DESIGN.md`, `README.md`
- Create captures only under `/tmp/opencode/verify12/` (never `docs/screenshots/`).

**Interfaces:**
- Consumes all prior tasks.

- [ ] **Step 1: Update docs**

`README.md` feature bullets for Focus log corrections + idle pause, inline due/repeat/reminder tokens and repeating completion, search + archive and auto-archive (30 days, `done_at`), new shortcuts (`/`, `A` on Done row, Stats log keys), new Settings Idle toggle. `DESIGN.md` geometry (search field, archive rows/fold swatch hatch set-aside), typography/mono counts where applicable, Stats Focus log, Settings idle, schedule meta line, archived fold hatch semantics. No `U+2014`; grep to confirm.

- [ ] **Step 2: Full static checks**

Run: `cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings && cargo test --quiet && cargo check --target x86_64-pc-windows-gnu && cargo build --release`.
Expected: all clean/pass; record test count.

- [ ] **Step 3: Live captures under Xvfb**

Start fresh data dirs under `/tmp/opencode/verify12`; capture 360, 430, 600, 1000 widths light/dark/reduced for: Settings with Idle toggle; Stats Focus log with edit/delete/undo; Main due/repeat/reminder rows with second line; repeat completion advancing due; reminder banner; search open + filtered + empty state; Done row archive; Archived fold expanded; restore archived; Focus unchanged layout. Inspect images for 2 px corners, hatch only allowed places, no overlap at 360, sane colors, no layout shifts in Focus. Verify idle logic through unit tests plus a real Xvfb idle check if XScreenSaver reports it (otherwise note fallback).

- [ ] **Step 4: Record results and report**

Update `/tmp/opencode/verify12/progress.md` ledger with task rulings and results. Report changed files, commands, captures, and skipped checks (no commit, Windows runtime not run).
