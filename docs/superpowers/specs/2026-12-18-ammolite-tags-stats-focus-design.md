# Ammolite tags, Stats, and Focus view: design

Date: 2026-12-18
Status: implemented (2026-12-19, including the owner timer font amendment below)
Scope: task tags with inline `#tag` syntax, a hybrid Stats view (general totals plus per-tag breakdown), a Focus view (big timer with Start/Stop and an idle-only task picker), and the top-strip navigation needed for both views.

## Intent and why

The owner reviewed the refreshed app and asked for three additions before the next round of polish:

1. Tasks need tags. Tags should be quick to type, not a separate form, and should not turn rows into a wall of chips.
2. Stats should be experimental and hybrid: some overall numbers, plus a breakdown by tag. Super Productivity is an inspiration point for having both views, not a UI to copy.
3. A Focus view: "just a big timer with start and stop on it, with selecting tasks, which only appears when idle." It should quiet the rest of the app without breaking the borderless window chrome.

These land together because they share one data change (tags and session history), one navigation surface (the title strip), and one keyboard/focus model. The visual direction does not change: warm paper, hairlines, one focal point per view, Spline Sans Mono numerals, MOTION 2.

The owner approved the proposed direction: per-session history with tag snapshots, inline `#tag` syntax in the composer and inline edit, lowercase normalized tags stored on tasks, Stats with Today / 7 days / All time, and Focus as an in-window view with Start/Pause/Resume and Stop/Skip break.

## Goals

1. Tags on tasks: parse `#tag` words out of composer or inline-edit text, store canonical lowercase tags on the task, show them as plain `#tag` text (not pills) in open and done rows, and include tags in inline edit so edits never drop them.
2. Session history: record one immutable `FocusSession` per credited focus stretch, carrying local day, seconds, task id, mode, and a snapshot of the bound task's tags at credit time.
3. Stats view: a new in-window view with a range control (Today, 7 days, All time), a general total focus time and session count from real state, a quiet 7-day mini row, and a per-tag breakdown including an `Untagged` bucket. Old `day_log` data keeps contributing to general totals; tag rows and session counts come from recorded sessions.
4. Focus view: a new in-window view showing one large Spline Sans Mono timer, its state, Start/Pause/Resume and Stop/Skip break (plus `Take a break` when a Flowtime break is due), and an open-task picker only while the timer is Idle. Enter from the `Focus` strip button or `F`; leave with `Esc` or strip navigation.
5. Top strip: add `Stats` and `Focus` text buttons beside `Settings` at both two-row (below 600 px) and one-row (600 px and wider) layouts, with 44 px targets, drag preserved, and no overlap at 360 px.
6. Keep all existing timer, task, save, recovery, Settings, and window-chrome behavior. Existing state files load with empty tags and no sessions, without recovery.

## Non-goals

- No tag manager, tag rename/delete/color/icon/order UI, tag filter, tag search, or tag picker popover. Tags are typed inline or not at all.
- No editing or backfilling old sessions, no per-task Stats detail, no charts beyond the 7-day mini row, no streaks, goals, productivity scores, averages, or comparisons.
- No export/import, sync, accounts, cloud, notifications, sound, tray, idle detection, or multi-window.
- No persistence of the Stats range selection across app restarts; it is transient UI state.
- No change to the palette, fonts, radii, shadows, or motion constants. No new runtime dependency.
- No change to timer rules, break rules, day-crediting rules, or save/recovery semantics.
- No full screen-reader pass and no Windows runtime test; Windows remains compile-checked only.

## Anti-goals

- A dashboard with cards, sparklines with axes, donuts, streaks, badges, or invented "productivity" numbers.
- Tag pills, chips, colored tag backgrounds, or tags stealing the single accent.
- A menus-only navigation bar; the strip stays quiet text buttons and keeps the drag and window controls working.
- Hiding the picker while still letting it receive focus, clicks, or AccessKit entries.
- Losing data or silently rewriting old state: existing `state.json` files load, old `day_log` totals keep counting, and old titles are not retroactively parsed until edited.
- Letting a tag-only input create a blank task or let an inline edit wipe a task title.

## Constraints

- Stack stays Rust, egui / eframe 0.37, glow, single binary; Linux primary, Windows compile check (`cargo check --target x86_64-pc-windows-gnu`).
- UI copy stays English, sentence case, plain and specific; no em dash (U+2014) anywhere in UI copy, docs, README, DESIGN, or comments.
- Warm-paper palette and hairlines from `DESIGN.md`; every text pairing keeps at least 4.5:1 contrast in both themes, non-text indicators at least 3:1. No new palette tokens are needed.
- Every pointer or touch control is at least 44 px in both dimensions. Stats range segments and top-strip nav buttons use existing 44 px helpers.
- Keyboard model stays complete: every app control is reachable by keyboard; visible 2 px accent focus ring; Escape backs out. Top-strip nav buttons become part of the Main Tab cycle; view content controls replace the Main cycle in each view.
- `antislop` DURING mode and the Delivery Gate apply during implementation and delivery; `DESIGN.md` is updated with the new views, typography rows, navigation, and copy.
- `STATE_VERSION` stays 1. `Task.tags` and `StateFile.sessions` use `#[serde(default)]` so older files load unchanged in version terms and are written with the new fields on the next save.
- Existing `timer::credit_focus` remains the single recording choke point for focus credit. Breaks and zero-second credits never record sessions.
- The top-strip height breakpoint stays 600 px. The existing tests `height(599) == 88` and `height(600) == 44` remain true.
- The app remains single-window, offline, and local-only. The Focus view is an in-window view, not a separate window or OS fullscreen mode.

## Approaches considered

### Tag capture

- **Separate tag input and tag chips in the composer:** more discoverable but adds a second field, a picker, and row chrome; rejects the "quick to type" request.
- **Hashtag syntax parsed on save, tags edited as part of inline edit (chosen):** one text field everywhere, no new controls, tags live in the same place as the title. Cost: a literal `#word` typed or edited into a title becomes a tag; documented as a known limit.
- **Stored tags without inline syntax via a task menu:** more clicks, more UI, and inline edit would need a second editor.

### Stats history

- **Aggregate only from `day_log` and task totals:** cannot answer "by tag in the last 7 days", loses tags after task edits, and gives no session count.
- **Pre-aggregated per-day tag totals:** compact but cannot produce session counts, task linkage, mode, or future ranges without migration; merging partial writes is easier to get wrong.
- **Append one `FocusSession` per credited focus stretch, with day and tag snapshot (chosen):** simple, append-only, auditable, supports any range from the same data, and keeps `day_log` as the canonical general-time log for old data.

### Stats presentation

- **A separate window or dashboard tab with cards and charts:** rejects the single-window, quiet-desk direction and adds window state.
- **In-window view like Settings (chosen):** replaces the central content while the title strip and banners remain; reuses the 560 px centered column, focus ring, Escape return, and entry motion. Hybrid stats fit naturally as one ruled column: range track, general number, 7-day mini row, tag rows.

### Focus view

- **A separate always-on-top or OS-fullscreen window:** breaks the single-window model, drag/chrome behavior, and platform simplicity.
- **An enlarged dial with mode track and controls (no separate view):** duplicates the console and does not quiet the app.
- **In-window view keeping the top strip for drag and window controls, with a large digits-only clock and minimal controls (chosen):** meets "just a big timer" without losing the borderless window affordances. The 60-block ring stays a Main-console motif; Focus view's focal point is the numeral itself.

### Top-strip navigation

- **A single `More` menu:** hides Stats and Focus behind clicks and introduces popup focus handling.
- **Three text buttons `Stats`, `Focus`, `Settings` (chosen):** matches the existing Settings text button, is directly keyboard reachable in the Main cycle, and fits on one row at 600 px and in the second row at 360 px.

## Data model and persistence

In `src/model.rs`:

```rust
pub const MAX_TAGS: usize = 5;
pub const MAX_TAG_CHARS: usize = 24;

pub struct Task {
    // existing fields unchanged
    #[serde(default)]
    pub tags: Vec<String>,
}

pub struct StateFile {
    // existing fields unchanged
    #[serde(default)]
    pub sessions: Vec<FocusSession>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusSession {
    pub day: String,          // local "YYYY-MM-DD" at the credit timestamp
    pub secs: u64,            // credited focus seconds, always > 0
    pub task_id: Option<u64>, // bound task id at credit time
    pub tags: Vec<String>,    // normalized snapshot of that task's tags; empty if none or task missing
    pub mode: Mode,           // timer mode that produced the session
}
```

Rules:

- `STATE_VERSION` stays 1. Old files lack `tags` and `sessions`; field-level serde defaults load them as empty vectors. Saving writes both fields. No recovery or backup is triggered by this migration.
- Old task titles are not parsed on load. A title that already contains `#word` stays as-is until the user edits it; committing that edit then parses tags normally.
- `Task.tags` is authoritative on the task and always normalized (lowercase, deduped, at most 5). A session's `tags` is a cloned snapshot taken at credit time; later task edits never change recorded sessions.
- `FocusSession` is append-only, in chronological credit order. It is never pruned or rewritten. `task_id` may point to a deleted task or be `None` when a session was credited without a task; Stats never dereferences it.
- `Options`/settings gain no fields. Stats range is an `App` field, not persisted.
- `Task` and `StateFile` literals across tests gain `tags: Vec::new()` / `sessions: Vec::new()` (or `..Default::default()` where suitable).

### Session recording

`timer::credit_focus` is extended to record a session whenever it credits focus seconds. It receives the timer `mode` (and still receives `task_id`, `secs`, `ts`, `count_pomodoro`). Before mutating the task it looks up the bound task and clones its `tags` (empty if the task is missing). It keeps all existing behavior: skip when `secs == 0`; add to `day_log` under `today_key(ts)`; add `logged_secs` to the task; increment `pomodoros` only when `count_pomodoro`. Then it pushes:

```text
FocusSession { day: today_key(ts), secs, task_id, tags, mode }
```

Call paths and expected sessions:

| Path | Timestamp used | Mode | Session recorded |
| :--- | :--- | :--- | :--- |
| `stop` / `S` / `Stop` during Focus, Running or Paused | `now` | current timer mode | one, with elapsed folded time, if `secs > 0` |
| Pomodoro work reaches target in `advance` | exact completion timestamp | Pomodoro | one per completed work stretch, with `secs = target_secs` |
| Countdown focus reaches target in `advance` | exact completion timestamp | Countdown | one, with `secs = target_secs` |
| Flowtime `take_break` (after 25 min cue) | `now` | Flowtime | one, with elapsed time |
| Any break start, break completion, `Skip break`, or skipping a break | n/a | n/a | none (breaks are never credited) |
| `stop` at zero elapsed | `now` | current | none (`secs == 0` is skipped before `day_log` or session write) |
| Missing bound task | credit timestamp | current | one with `task_id`, `tags` empty snapshot |

Catch-up after being closed still credits at the exact completion timestamp, so a midnight-crossing session is recorded wholly on its completion day, matching `day_log`. Notice and save triggers are unchanged; `App` already saves after every action/tick that changes state.

## Tags

Pure parsing lives in a small testable module (`src/tags.rs` or equivalent in `model.rs`), shared by add and inline edit so both paths behave identically.

### Syntax and normalization

1. Split input into Unicode whitespace-delimited words.
2. A word is a tag word when it starts with `#`, the first character after `#` is alphanumeric (`char::is_alphanumeric`), and every character after `#` is alphanumeric, `-`, or `_`. A bare `#`, `#-tag`, `C#`, a word containing `#` inside it, or a word with attached punctuation such as `#work,` or `#work.` is not a tag word and stays in the title. This whitespace-boundary rule keeps issue numbers and punctuation predictable.
3. For each tag word: drop `#`, lowercase with Unicode `to_lowercase()`, keep at most 24 chars (`chars().take(MAX_TAG_CHARS)`), and skip if empty after normalization.
4. Dedupe after normalization. Keep tags in first-occurrence order, up to 5 unique tags (`MAX_TAGS`). Additional tag words beyond the limit are removed from the title along with the kept ones and are not stored.
5. Non-tag words are joined with single spaces and trimmed; the resulting title is capped at 120 characters (`chars().take(120)`), as before. This normalizes internal whitespace runs to one space when saving. Tag words are removed before the title cap is applied.
6. A tag word that is too long is truncated to 24 chars, not rejected. Duplicates created by truncation are deduped. `#untagged` is a normal tag; it is unrelated to the Stats `Untagged` bucket.

Examples:

| Input | Stored title | Stored tags |
| :--- | :--- | :--- |
| `Write spec #Work #deep` | `Write spec` | `work`, `deep` |
| `Fix bug #کار` | `Fix bug` | `کار` |
| `Issue #work, #deep` | `Issue #work,` | `deep` |
| `C# notes #` | `C# notes #` | none |
| `#draft #draft #DRAFT #a #b #c #d #e` | empty (not addable) | none kept because title is empty |
| `#onlytag` | empty (not addable) | none |
| `A #one #two #three #four #five #six` | `A` | `one`, `two`, `three`, `four`, `five` |

Tag-only input (title empty after parsing) cannot be added: `can_add` is based on the trimmed input having a non-empty parsed title, so the composer `Add` button stays disabled and Enter does nothing, leaving the typed text in the field. Inline edit with a tag-only value is ignored like today's blank edit: the edit closes, the original title and tags stay unchanged.

### Composer and inline edit

- Composer hint becomes `Add a task… #tag` so the syntax is discoverable. Field size, Add button, plus target, focus ring, Enter/Escape behavior, and 120-character title cap remain as in the refresh. `add_task` runs the shared parser and stores the parsed title and tags; blank-title input is ignored.
- Inline edit starts with the title followed by its stored tags as ` #tag` words (single spaces), so opening and committing an unchanged edit preserves title and tags. `Edit` state can either carry the composed text string only or title plus tags; the edit field displays the composed text.
- `commit_edit` runs the shared parser. If the parsed title is empty, nothing changes (existing behavior). Otherwise it updates the title and the tag list when either differs and saves once if anything changed. Removing a `#tag` word in the field removes that tag from the task; adding one adds it; renaming title text keeps the remaining tag words. Cancel leaves both title and tags untouched.
- Inline edit is still unavailable while a timer is active. Tags cannot change while a timer is active, so the snapshot at credit time always matches the bound task's locked tags.

### Display in task rows

- Tags are plain text, never pills, chips, or colored backgrounds.
- In open and done rows, when `task.tags` is non-empty, the title renders on the upper line and the tag line renders beneath it in Instrument Sans Medium 12.5 px `ink_muted` as `#tag #tag` separated by single spaces, truncated to one line with the row's available width. No tag line when there are no tags.
- Row height stays 48 px. With tags, the title and tag line are stacked and vertically balanced within the row (title line around 18 px, tag line around 15 px, small gap); without tags the title stays vertically centered as today. The checkbox, logged time, bound-task accent square, selected fill/border, focus ring, and delete target keep their current geometry.
- Done rows keep the muted title and strikethrough; tag text is muted and not struck through.
- While the timer is active and rows are locked, the bound row still shows its tags like other rows.
- AccessKit row labels include title plus tags (for example `Write spec #work #deep`) where the row/checkbox expose a label, so tags are not visual-only. Composer hint text is exposed through the TextEdit hint as usual.

## Stats view

`View` gains `Stats` and `FocusMode` alongside `Main` and `Settings`. All three non-Main views follow the Settings shell: title strip and banners stay, central content is replaced, column is capped at 560 px and centered at 780 px and wider (full width below 780 px), hidden scrollbars, Escape returns to Main focusing the strip button that owns the view. Opening a view commits any pending inline edit, sets `reveal_pending`, and clears copy feedback; entry motion matches Settings (10 px slide from the right plus fade over `SLOW`, instant under Reduced).

### Pure computations

Put range and aggregation math in a pure module (`src/stats.rs` or equivalent):

```text
enum StatsRange { Today, SevenDays, AllTime }   // default Today

range_days(range, now) -> set of local "YYYY-MM-DD" keys:
  Today:     the single local date of now
  SevenDays: today and the 6 preceding local calendar dates (7 keys), using
             date arithmetic on the local date, not fixed 86400-second steps
  AllTime:   all keys (filter passes everything)

general_secs(range) = saturating sum of day_log values whose key is in range
session_count(range) = number of sessions with session.day in range
session_secs(range)  = saturating sum of session.secs for sessions in range
legacy_secs(range)   = general_secs(range).saturating_sub(session_secs(range))

breakdown(range):
  rows: map from bucket to secs; bucket is either Tag(normalized name) or Untagged
  for each session in range:
    if session.tags is empty: Untagged += session.secs
    else: for each tag in session.tags: Tag(tag) += session.secs
  keep rows with secs > 0; sort by secs descending, then label ascending,
  with Untagged after tagged rows on a tie
  overlap = any session in range has more than one tag
  legacy = legacy_secs(range) > 0

last_seven_days(now): seven entries oldest to newest (six days ago through today),
  each with local day key and day_log value for that key (0 if absent)
```

- A tag `#untagged` is a `Tag("untagged")` bucket and stays separate from the `Untagged` bucket (different type/variant, not a string key).
- General focus time is always `day_log`, so pre-feature data counts in every range where its day key applies. Sessions count only recorded post-feature sessions. Legacy time is never folded into `Untagged`; it has no known tags and is explained by a note.
- The 7-day mini row always shows the seven days ending today and is independent of the selected range. It reads `day_log` so it includes legacy time on those days.
- Sessions with multiple tags count in each tag bucket, so tag rows can sum to more than general time. The `overlap` flag drives the note; `session_count` always counts each session once.
- No caching is required; recomputing on paint is linear in session count and trivial for a local app.

### Layout and copy

Single ruled column, top to bottom:

1. **Header**: `Stats` title (Instrument Sans SemiBold 24, `ink`) left, `Back` text button (44 px target, `ink`, focus `StatsBack`) right, hairline rule below.
2. **Range track**: three-segment recessed track across the column width, 48 px tall, 6 px radius, 1 px `line` border, 2 px inset, 44 px cells, same segment language as the mode track and Settings tracks. Labels `Today`, `7 days`, `All time`; active segment is filled as the existing active segment style; `StatsRange` paints the 2 px accent ring around the track. Selecting applies immediately and is not persisted.
3. **General block**: after 20 px space, small label `Focus time` (12.5 Medium `ink_muted`), the big total `fmt_total(general_secs)` in Spline Sans Mono SemiBold 36 px `ink` (auto-shrink to fit column width, down to 24 px if needed), and `{n} sessions` (`1 session`, `0 sessions`, `3 sessions`) in 12.5 Medium `ink_muted`. This is the view's single focal point.
4. **7-day mini row**: after 20 px space, caption `Last 7 days` (12.5 Medium `ink_muted`), then seven equal columns across the column width. Each column is at least 44 px wide at the 320 px minimum content width (about 45 px), holds a thin vertical bar in a 28 px tall bar area sitting on a 1 px `line` baseline, and a day-of-month number label beneath in Spline Sans Mono Medium 12 px. Bar height scales linearly from 4 px (smallest non-zero day) to 28 px relative to the largest value in the window; zero days show only the baseline. Bars use `ink_muted`, with today's bar in `ink`; today's day number is `ink`, others `ink_muted`. Each column exposes hover text and an AccessKit label `YYYY-MM-DD · <fmt_total>`; not interactive and not in the Tab ring. No axes, legends, grid lines, or animation.
5. **Tag breakdown**: hairline rule, then section heading `Tags` (Instrument Sans SemiBold 16, `ink`), 6 px gap, and rows. Each row is 36 px tall with a 1 px `line` hairline bottom, label left in Instrument Sans Medium 15 (`#tag` in `ink`, `Untagged` in `ink_muted`) and duration right in Spline Sans Mono Medium 12.5 `ink_muted` using `fmt_total`. No bars, chips, or icons. Tag labels stay in Instrument Sans even when they contain digits. Rows are informational, not Tab stops.
6. **Notes** under rows, 12.5 Medium `ink_muted`, wrapped:
   - When there are no breakdown rows: `No tag rows in this range yet.`
   - When `overlap`: `Sessions with more than one tag count under each tag, so the rows can add up to more than the total.`
   - When `legacy`: `Older focus time stays in the total and has no tag rows.`
   Both notes can appear together. If only legacy time exists (old state), the breakdown shows both the empty line and the legacy note, and the session count reads `0 sessions`.
7. **Footer**: `Esc returns to the timer.` in 12 Medium `ink_muted`, 20 px bottom padding. Whole view scrolls with hidden scrollbar at small heights.

### Navigation and focus

- Entry: top-strip `Stats` button, or via other views' top strip. Opening sets focus `StatsBack`, view `Stats`, commits edit, sets `reveal_pending`.
- Focus cycle: `StatsBack` → `StatsRange` → wrap; Shift+Tab reverses. Pointer clicks on a range segment focus `StatsRange`; Back click closes. Background click clears focus to None; Tab from None enters `StatsBack`.
- Keys: `Esc` closes to Main focusing top-strip `StatsNav`. Enter/Space on Back closes. Left/Right on `StatsRange` selects previous/next range with wrap among the three options; Enter/Space advances to the next range with wrap; clicking a segment selects it directly. Global timer and task shortcuts are inactive in Stats.
- Clicking the top-strip `Stats` button while Stats is already open sets focus `StatsBack` and reveals it, matching the Settings button behavior.

## Focus view

`View::FocusMode` is the in-window focus presentation. It shows one dominant digits-only clock and the few controls needed to run it. It does not show the ledger, composer, dial ring, mode track, countdown stepper, or console rows.

### Layout and copy

Single centered column capped at 560 px (full width below 780 px), inside the standard hidden-scrollbar scroll area; top strip and banners remain. Top to bottom:

1. **Big clock**: Spline Sans Mono Bold starting at 112 px (at wide sizes) and auto-shrinking by 4 px steps to fit the column width, minimum 36 px, color `ink`. It shows the same value as the Main dial clock: Flowtime focus elapsed while that phase is active, otherwise remaining time for the current phase, and the ready duration while Idle (`25:00` for Pomodoro, `00:00` for Flowtime, chosen minutes for Countdown). No digit roll or transition animation. Exposes an AccessKit label containing the clock text and state line.
2. **State line** beneath the clock (Instrument Sans Medium 13, centered, wrapped):
   - When `app.notice` is set: the existing console sentence (`Work finished. Break started.`, `Break over.`, `Countdown finished.`) in `ink_muted`.
   - Else when Paused: `Paused` in `ink_muted`.
   - Else when Running and `timer.break_due(now)`: `Break is due` in moss (`rest`).
   - Else when Running during Break: `Break` in moss (`rest`).
   - Else when Running during Focus: `{Mode} · Focus` (`Pomodoro · Focus`, `Flowtime · Focus`, `Countdown · Focus`) in `ink_muted`.
   - Else Idle: `{Mode} · Ready` in `ink_muted`.
3. **Bound task line** while timers are active (`status != Idle`): the bound task's title in Instrument Sans Medium 12.5 `ink_muted`, single line truncated to column width (omitted if the task is missing). While Idle this line is absent because the picker is shown instead.
4. **Flowtime break-due prompt** only when mode is Flowtime, phase Focus, status Running, and `break_due(now)`: `You have been at it 25m.` (Instrument Sans Medium 12.5, moss) plus a `Take a break` text button in moss (44 px target, 8 px gap, same action and copy as Main). Sits just above the controls row.
5. **Controls row** centered, 12 px gap: primary button (`Start` / `Pause` / `Resume`, accent when enabled, 44 px tall, min 120 wide) and secondary button when active (`Stop` for focus phases, `Skip break` during a break, 44 px tall, min 88 wide). Same behavior and enabled rules as Main: Start enabled only with a selected open task, disabled with tooltip `Select a task first`; Pause/Resume and Stop/Skip break enabled whenever active; clicking controls sets focus to the corresponding Focus view variant.
6. **Idle task picker** only when `timer.status == Status::Idle`: a small muted heading `Choose a task` (12.5 Medium `ink_muted`) followed by open tasks in ledger order as quiet 44 px rows with hairline separators. Rows show the task title (Instrument Sans Medium 15) truncated single-line; the selected row uses `surface` fill and 1 px `line` border, with the 2 px accent ring when the picker is focused. No checkboxes, logged times, or delete controls. Clicking a row selects that task and focuses `FocusModeTask`; it does not start the timer. When there are no open tasks, the heading is followed by `No open tasks. Add one in the timer view.` (12.5 Medium `ink_muted`, wrapped) and Start stays disabled. The picker is completely absent from layout, pointer, focus, and AccessKit while Running or Paused.
7. **Footer**: `Esc returns to the timer.` in 12 Medium `ink_muted`, 20 px bottom padding. The page scrolls when the picker or minimum 360 x 520 window needs it; controls and clock never overflow horizontally.

The clock does not have to be vertically centered by flex; it sits near the top with comfortable breathing room (about 24 to 40 px below the top strip), and the picker/controls follow. No extra decoration fills unused space.

### Entry, exit, and view switching

- `F` with no modifiers from Main neutral focus (`Focus::None`, not editing) opens Focus view. It is inactive in Settings, Stats, and Focus view, and on focused controls just like other global shortcuts.
- Top-strip `Focus` button opens Focus view from Main, Settings, or Stats. Opening commits any pending edit, sets view `FocusMode`, clears copy feedback, sets `reveal_pending`, and starts the view entry fade/slide.
- Initial focus on opening Focus view: if Idle and there is no valid selected open task but open tasks exist, focus `FocusModeTask`; otherwise focus `FocusModePrimary`. While active, focus is always primary.
- `Esc` in Focus view returns to Main and focuses top-strip `FocusNav`, mirroring Settings. `F` does not toggle out; only Escape and strip navigation leave.
- Top-strip Stats, Focus, and Settings buttons remain visible and usable in Focus view. Clicking Stats or Settings switches directly to those views; the timer keeps running and saving. Clicking Focus while Focus view is already open re-runs the open behavior (focus default as above and reveal).
- Picker visibility follows timer status live: starting a timer hides it and normalizes focus to primary; stopping, skipping a break, or finishing a countdown shows it again with focus on primary.

### Focus model and keys

New `Focus` variants: `StatsNav`, `FocusNav` (top-strip buttons; existing `Settings` remains the Settings strip button), `StatsBack`, `StatsRange`, `FocusModeTask`, `FocusModeBreak`, `FocusModePrimary`, `FocusModeSecondary`.

- Main cycle: `Add` → `Row` (if any open task) → `DoneFold` (if any done task) → `DoneRow` (fold open and idle) → `Mode` (idle) → `Stepper` (idle Countdown) → `Primary` → `Secondary` (active) → `StatsNav` → `FocusNav` → `Settings` → wrap. Enter/Space on `StatsNav` or `FocusNav` opens that view; on `Settings` opens Settings; pointer click does the same and sets that focus.
- Stats cycle: `StatsBack` → `StatsRange` → wrap.
- Focus view cycle (visual order, wrapping): idle with open tasks: `FocusModeTask` → `FocusModePrimary`; idle with no open tasks: `FocusModePrimary`; active: `FocusModePrimary` → `FocusModeSecondary`; plus `FocusModeBreak` immediately before `FocusModePrimary` when the Flowtime break-due prompt is visible. Shift+Tab reverses.
- Focus view keys on focused controls:
  - `FocusModeTask`: Up/Down move selection among open tasks; Enter/Space starts the timer on the selected task and moves focus to `FocusModePrimary`. No action when no open task is selected.
  - `FocusModeBreak`: Enter/Space calls `take_break(now)` and normalizes focus to `FocusModePrimary`.
  - `FocusModePrimary`: Enter/Space calls `toggle_primary(now)`; stays focused on primary.
  - `FocusModeSecondary`: Enter/Space calls `stop_timer(now)` and moves focus to `FocusModePrimary`.
  - `Esc` exits to Main focusing `FocusNav`. Background click clears focus to None; Tab from None enters the first visible cycle item for the current state. Global timer/task shortcuts (`A`, `E`, `S`, `B`, `T`, `1/2/3`, arrows, Enter-to-start, Delete) are inactive in Focus view apart from the focused-control keys above. Pointer clicks on picker rows, primary, secondary, break button work as described.
- Focus normalization moves a no-longer-valid focus to the next valid control in visual order (or previous when moving backward), falling back to primary for Focus view, `StatsBack` for Stats, and `Settings` for Main. In particular, starting a timer while `FocusModeTask` is focused lands on `FocusModePrimary`; `FocusModeBreak` disappears with the prompt; `FocusModeTask` is never reachable while active.
- `apply_focus` only requests the composer TextEdit when on Main and focused on `Add`; in the new views it stops stray text input as in Settings so no hidden field receives typing.
- Opening a view from a top-strip button while `editing` is Some commits that edit first; inline edit is not present in Stats or Focus view. Opening Settings/Stats/Focus from each other sets that view's focus and entry animation; closing via Escape always returns to Main focusing the owning strip button.

## Top strip navigation

The strip stays a single top panel with a 1 px bottom hairline, 20 px side insets, wordmark left, window buttons flush right (3 x 44 = 132 px), and drag/double-click behavior over all non-button strip space. Height stays 88 px below 600 px and 44 px at 600 px and wider.

Three text buttons are added in this order left to right: `Stats`, `Focus`, `Settings`. Each uses `widgets::text_button` and `widgets::text_button_width` (44 px tall, width = label galley + 12 px, min 44 px), `p.ink` color, existing hover underline and 2 px focus ring. Gaps: 4 px between nav buttons, 8 px between the nav group and the window buttons. At Instrument Sans SemiBold 14 the measured text widths are about 34, 39, and 56 px, so button widths are about 46, 51, and 68 px (nav group about 174 px including 4 px gaps).

Two-row layout (window width below 600 px, height 88 px):

- Row 1: wordmark `Ammolite` left centered at x = 20, window buttons flush right. Drag covers row 1 except the window buttons.
- Row 2: `Focus today` (label plus mono duration) centered vertically on the left at x = 20; nav group right-aligned with `Settings` rightmost at x = width - 20. At 360 px the usable row is 320 px; typical `Focus today 1h 25m` is about 118 px wide and the nav group about 174 px, leaving about 20 to 28 px gap. If an extreme duration would leave less than 8 px before the nav group, omit the `Focus today` line for that frame rather than overlap or clip. Drag covers row 2 except the three nav button rectangles (all gaps and remaining space are draggable).
- Row 1 and row 2 vertical splits stay 44 px each.

One-row layout (window width 600 px and wider, height 44 px):

- Left: wordmark at x = 20, then 16 px gap, then `Focus today` centered on the row. Right: nav group followed by 8 px gap and the window buttons flush right.
- At 600 px the fixed widths fit with roughly 30 px slack for typical `Focus today` values (`Focus today 1h 25m` ends near x = 233; nav group starts near x = 266). If the left group plus 12 px would meet or overlap the nav group (absurdly large durations), omit `Focus today` for that frame.
- Drag covers all strip area except the three nav buttons and the window buttons, including wordmark, `Focus today`, and the gap between the groups.

Button actions:

- `Stats`: if not on Stats, open Stats (commits edit, focus `StatsBack`); if already on Stats, set focus `StatsBack` and reveal.
- `Focus`: if not on Focus view, open Focus (commits edit, focus default as above); if already on Focus, re-focus default and reveal.
- `Settings`: unchanged behavior; if Settings is open it focuses `SettingsBack` and reveals, otherwise opens Settings with focus `SettingsBack`.
- Focus highlight on strip buttons uses the new `StatsNav`, `FocusNav`, and existing `Settings` focus variants. All three are in the Main Tab cycle in that visual order; when a view is open, content focus cycle applies and Escape returns to that view's strip button.

ASCII sketch (default narrow 430, and 360 minimum):

```text
+--------------------------------+
| Ammolite            -  []  x   |
| Focus today 12m  Stats Focus Settings |
+--------------------------------+
```

At 360 px the same two rows hold; the focus line may be shortened only by the collision guard. Wide (600 px and up):

```text
| Ammolite  Focus today 12m      Stats Focus Settings  - [] x |
```

## Motion and visual direction

- No new durations or easing curves. `src/motion.rs` constants remain authoritative: `FAST` 0.12 for hover on nav buttons, range segments, picker rows, and buttons; `PRESS` 0.08 for press colors and the 1 px pressed label shift; `SLOW` view entry if the builder reuses the Settings entry; no animation for stats numbers, bars, picker appearance/disappearance, or Focus clock digits.
- Stats and Focus view entry reuses the Settings entry (10 px slide from the right plus fade over 220 ms, cubic-out, instant under Reduced). Each view keeps its own temp entry start id, cleared whenever that view is not active, so switching between views plays that view's entry once. No exit animation; closing returns to Main immediately.
- The 7-day bars, tag rows, and big clock appear at final state without grow/fade/counter animation. No looping motion, counters, shimmer, or digit roll.
- Visual language: Stats is a ruled column led by the big mono total, with the range track as its only control cluster besides Back; tag rows are hairline text rows like the ledger. Focus view is mostly calm space around the large numeral, with controls and picker secondary. One accent per view: active range segment uses ink fill like existing tracks; primary Start uses accent; focus rings use accent; moss marks the break-due state and `Take a break`; no accent decoration on tag text or bars.
- Palette, shadows, radius, hairline, and contrast rules are unchanged. New text pairings use existing tokens: `ink` on `bg`, `ink_muted` on `bg`, `rest` on `bg`, `ink`/`ink_muted` on `surface`, `on_accent` on `accent`, and existing segment/window states.

## Typography additions

| Role | Face | Size | Weight | Color |
| :--- | :--- | ---: | :--- | :--- |
| Stats big total | Spline Sans Mono | 36, auto-shrink to fit, min 24 | SemiBold | ink |
| Stats tag row label | Instrument Sans | 15 | Medium | ink (`Untagged`: ink_muted) |
| Stats tag row duration, 7-day bar values | Spline Sans Mono | 12.5 | Medium | ink_muted |
| Stats 7-day day numbers | Spline Sans Mono | 12 | Medium | ink_muted (today: ink) |
| Stats focus label, session count, notes | Instrument Sans | 12.5 | Medium | ink_muted |
| Stats/Focus footer hint | Instrument Sans | 12 | Medium | ink_muted |
| Focus clock | Spline Sans Mono | 112 start, auto-shrink to fit column, min 36 | Bold | ink |
| Focus state line | Instrument Sans | 13 | Medium | ink_muted or rest |
| Focus bound task line | Instrument Sans | 12.5 | Medium | ink_muted |
| Picker heading, picker empty line, due prompt | Instrument Sans | 12.5 | Medium | ink_muted (prompt: rest) |
| Picker row title | Instrument Sans | 15 | Medium | ink |
| Task row tags | Instrument Sans | 12.5 | Medium | ink_muted |

Mono stays limited to standalone numeric readouts: the big stats total, stats tag durations, 7-day day numbers, Focus clock, and existing readouts. Tag text stays Instrument Sans even when it contains digits. Prose lines with numbers (session counts, notes, state lines, due prompt) stay entirely in Instrument Sans.

## Copy additions

Control labels stay imperative and literal: `Stats`, `Focus`, `Back`, `Today`, `7 days`, `All time`, `Take a break`. New fixed copy: composer hint `Add a task… #tag`; picker heading `Choose a task`; picker empty `No open tasks. Add one in the timer view.`; idle state `{Mode} · Ready`; active focus state `{Mode} · Focus`; Stats label `Focus time`; session count `{n} session` / `{n} sessions`; `Last 7 days`; `Tags`; `Untagged`; `No tag rows in this range yet.`; `Sessions with more than one tag count under each tag, so the rows can add up to more than the total.`; `Older focus time stays in the total and has no tag rows.`; footer `Esc returns to the timer.` No marketing words, no em dashes, no fake statistics.

## Files and structure

- `src/model.rs`: `Task.tags`, `StateFile.sessions`, `FocusSession`, constants, serde defaults, migration/roundtrip tests.
- `src/tags.rs` (new, or helpers in model): tag word parsing, normalization, caps, title reconstruction, edit-text composition, unit tests.
- `src/stats.rs` (new, or helpers in model): `StatsRange`, local range day keys, general/session/legacy/tag aggregation, sorting, overlap flag, last-seven-days entries, unit tests.
- `src/timer.rs`: `credit_focus` records sessions with mode and tag snapshot; session assertions across stop, Pomodoro, Countdown, Flowtime break, catch-up, midnight, missing task, zero seconds; existing tests updated for new `Task` fields.
- `src/app.rs`: `View::{Stats, FocusMode}`, new `Focus` variants, `stats_range`, open/close Stats and Focus actions, `F` shortcut, key routing for new views, focus cycles and normalization, Main cycle with strip nav buttons, `add_task`/`commit_edit` using tag parser, `start_edit` composing tags, tests.
- `src/ui/ledger.rs`: composer parses tags and hint copy; rows and done rows render tags as second-line plain text; inline edit composes/commits tags; `can_add` checks parsed title; tests.
- `src/ui/stats.rs` (new): Stats view layout, range track, general block, 7-day mini row, tag rows, notes, focus/keys integration, geometry tests where practical.
- `src/ui/focus.rs` (new): Focus view clock auto-fit, state/bound-task lines, due prompt, controls, idle picker, footer, focus handling, tests for pure helpers.
- `src/ui/top_strip.rs`: `Stats`/`Focus`/`Settings` nav group at both layouts, collision guard, drag exclusions, button actions, layout tests (height kept, geometry/non-overlap at 360 and 600, target sizes).
- `src/ui/settings.rs` / `src/ui/widgets.rs`: reuse or share the segmented track helper for the three-segment Stats range, share entry animation helper if clean; no visual regressions to Settings.
- `src/ui/mod.rs`: dispatch Stats and Focus views, entry clearing per view, shared column layout maybe moved to `ui/mod.rs`; banners remain.
- `src/lib.rs`: register new modules.
- `DESIGN.md`, `README.md`, `docs/verification.md`: update direction, typography, layout sketch, focus/keyboard maps, motion list, feature list, shortcuts, known limits, screenshots, click-through evidence, and the Antislop Delivery Gate report for this branch.

## Verification

Unit tests:

- Tags: parser and normalization cases from the examples table, punctuation and whitespace boundaries, Unicode/Persian tags, casing and dedupe, 24-character truncation, 5-tag cap, 120-character title cap after tag removal, tag-only input not addable, inline edit composition and commit add/remove/preserve, saving only on real change.
- Model: old state JSON without `tags` and `sessions` loads, defaults empty, survives save/load; state version remains 1; new roundtrip includes sessions.
- Timer: session recorded on stop (Running and Paused), Pomodoro completion, Countdown completion, Flowtime `take_break`; no session for breaks, skipping breaks, or zero elapsed; completion timestamp day for midnight crossing and catch-up; missing task session has empty tags; tag snapshot frozen after later task edit; long catch-up cap still records only the one credited session.
- Stats: Today and 7-day local key sets across month/year boundaries; general total sums `day_log` for each range including legacy time; session count counts sessions once; `Untagged` bucket for empty snapshots; multi-tag session counted in each tag; `#untagged` tag separate from `Untagged`; sort order with ties and Untagged last; overlap and legacy flags; all-time total; last-seven-days order and zero days; old state with day_log only shows general total, 0 sessions, no tag rows, legacy flag.
- App/UI: add and inline edit store normalized tags and truncation; tag-only disabled and ignored; focus cycles and key routing for Stats and Focus view; `F` entry only from Main neutral; opening views commits inline edit; Escape returns to owning strip button; range keys wrap; picker only present in cycle when idle; starting from picker moves focus to primary; paused hides picker; Flowtime break-due adds the break control; global shortcuts inert in new views; top-strip height (599/600) and nav geometry at 360 and 600 without overlap; timer running while views are open and notices preserved.
- Existing tests stay green; update tests that enumerate Main focus cycle, Task literals, or top-strip layout.

Live checks under Xvfb (`:99`, 1400x900) with an isolated `AMMOLITE_DATA_DIR`:

- Add tasks with `#tags`, verify row display plain text, inline edit keeps/removes/adds tags, tag-only Add disabled, 5-tag cap and long tag truncation, Unicode tag.
- Seed an old-format `state.json` (no tags/sessions) and verify normal load, Stats general total and 0 sessions with no tag rows plus legacy note, then run a timer and verify new session, session count, tag row, and `Untagged` bucket.
- Stats Today / 7 days / All time, 7-day bars, multi-tag overlap note, empty state, light/dark, narrow 360 and default 430, wide 1000, 600 px strip layout.
- Focus view entry via `F` and strip button, idle picker click/selection, Start, Pause, Resume, Stop, Pomodoro auto-break and Skip break, Countdown completion, Flowtime due with `Take a break`, picker absent while running/paused, Escape back to Main focusing `Focus` strip button, timer continues when switching to Settings/Stats.
- Top strip at 360, 430, 599, 600, 1000 widths: three nav buttons visible, no overlap, 44 px targets, drag and window button hover/click still work, `Focus today` fits or cleanly hides only at extreme values.
- Capture fresh screenshots covering tags in rows (light and dark), inline edit with tags if practical, Stats Today, 7 days, All time, legacy-only Stats, overlap note, empty breakdown, Focus idle picker, Focus running/paused, Flowtime due, 360 x 520 minimum, 600 px single-row strip, wide Focus and Stats.

Commands and evidence:

- `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release`, `cargo check --target x86_64-pc-windows-gnu`.
- Grep for U+2014 (`git grep -n $'\xe2\x80\x94' -- README.md docs DESIGN.md src`) returns empty.
- Update `docs/verification.md` with session/range test evidence, click-through tables for tags, Stats, Focus, and nav, contrast confirmation for new pairings, known limits (old data has no tag rows or session count; tag parsing on edited old titles; no pruning of sessions; Xvfb limits; Windows compile-only), screenshot table, and the Antislop Delivery Gate report with a PASS/FAIL line per applicable item for this feature branch.

## Amendment: timer clock font (owner override, 2026-12-19)

After reviewing the branch, the owner asked for the timer clock to use a face like the iOS Clock font instead of Spline Sans Mono. The two big timer clocks (the Main dial clock and the Focus view big clock) now use Inter SemiBold (static 600, SIL OFL 1.1, `assets/fonts/OFL-Inter.txt`), chosen as the closest open-licensed match to SF Pro after a contact-sheet comparison against Instrument Sans, Heebo, Noto Sans, Roboto, IBM Plex Sans, Mulish, Geist, and Figtree. Inter's digits are proportional, so each glyph is laid out in a fixed-width cell sized to the widest digit 0 through 9, with the colon at its natural width, and the auto-shrink fit measures that same tabular width. This is the only override to the font constraint above: the palette, all other typography roles, and Spline Sans Mono on the remaining numeric readouts (Stats big total, tag durations, 7-day day numbers, task logged time, `Focus today` duration, countdown value, save path) are unchanged. The clock implementation lives in `src/theme.rs` (`theme::clock`) and `src/ui/widgets.rs` (`TabularClock`, `fit_clock_size`), and is locked by `theme::tests::font_helpers_map_to_named_families` and `ui::widgets::tests::tabular_clock_cells_keep_clock_width_stable`.

## Builder check resolutions (author calls)

A fresh general-purpose (desktop software engineer) subagent read this document and reported: "nothing important left". No questions needed owner input; every point left to the builder remains a builder-owned choice as listed below.

## What is left to the builder

- Exact pure-module split (`tags.rs`/`stats.rs` vs helpers in `model.rs`) and function names, keeping parsing and aggregation independently testable.
- Exact auto-shrink loop steps and line spacing for the large Focus clock and Stats total within the listed sizes and minimums.
- Whether the segmented track helper is generalized in `widgets.rs`, `ui/mod.rs`, or shared from `settings.rs`; no visual change to Settings or the mode track.
- Exact geometry helper shape for testing the top strip at 360 and 600 px; if a pure rect-layout helper is extracted, keep the live checks too.
- Exact pixel offsets for the two-line task row (title/tag line balance within 48 px), tag line truncation point, and picker row spacing within the tokens above.
- How Focus view entry animation ids are keyed per view; ensure switching views replays only the entering view and Reduced is instant.
- Exact wording/length fitting for new wrapped copy at 360 px and any minor punctuation choices consistent with no em dashes and sentence case.
- Which existing tests need literal updates (`Task` construction, Main focus cycle order, top-strip expectations) and whether any old focus enum test needs renaming for the new strip nav variants.
- Screenshot file names and count beyond covering the scenarios listed in Verification; docs/verification details and ledger entries.
