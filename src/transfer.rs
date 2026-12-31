//! Export and import of the whole Ammolite state as one JSON file.
//!
//! An export wraps the state file with a small header so the file is
//! recognisable on its own:
//!
//! ```json
//! { "app": "ammolite", "export_version": 1, "exported_at": 0, "state": { } }
//! ```
//!
//! Import also accepts a bare `state.json`, so a manual copy of the save
//! file (or a `state.json.bak` kept by recovery) can be restored the same
//! way. Either way the imported timer is reset to idle: an export is a
//! snapshot of tasks, sessions and settings, not a running timer, and
//! restoring one must never credit phantom focus time.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use crate::model::{
    replace_file, today_key, ChecklistItem, Repeat, StateFile, Task, STATE_VERSION,
};
use crate::plan;
use crate::tags::{
    MAX_CHECKLIST_ITEMS, MAX_CHECKLIST_ITEM_CHARS, MAX_ESTIMATE_MINS, MAX_NOTES_CHARS, MAX_TAGS,
    MAX_TAG_CHARS, MAX_TITLE_CHARS,
};
use crate::timer::{Timer, COUNTDOWN_MAX, COUNTDOWN_MIN};

pub const EXPORT_VERSION: u32 = 1;
pub const PLAN_EXPORT_KIND: &str = "weekly-plan";
pub const PLAN_EXPORT_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct ExportFile {
    app: String,
    export_version: u32,
    exported_at: i64,
    state: StateFile,
}

/// What an import would bring in, shown before the user confirms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub tasks: usize,
    pub open_tasks: usize,
    pub sessions: usize,
    pub focus_secs: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedImport {
    pub state: StateFile,
    pub summary: ImportSummary,
}

/// File name offered by the export dialog, dated by local day.
pub fn default_export_name(now: i64) -> String {
    format!("ammolite-export-{}.json", today_key(now))
}

/// Path for the automatic backup written before an import replaces data.
/// A `-2`, `-3`, ... suffix keeps two imports in the same second apart.
pub fn backup_path(dir: &Path, now: i64) -> PathBuf {
    use chrono::{DateTime, Local, Utc};
    let stamp = DateTime::<Utc>::from_timestamp(now, 0)
        .map(|dt| dt.with_timezone(&Local).format("%Y%m%d-%H%M%S").to_string())
        .unwrap_or_else(|| "19700101-000000".to_owned());
    let first = dir.join(format!("state-before-import-{stamp}.json"));
    if !first.exists() {
        return first;
    }
    for n in 2.. {
        let candidate = dir.join(format!("state-before-import-{stamp}-{n}.json"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!("the counter always finds a free name")
}

/// Serialise `state` as an export file. The timer is reset to idle.
pub fn export_json(state: &StateFile, exported_at: i64) -> Result<Vec<u8>, String> {
    let file = ExportFile {
        app: "ammolite".to_owned(),
        export_version: EXPORT_VERSION,
        exported_at,
        state: sanitized(state.clone())?,
    };
    let mut json = serde_json::to_vec_pretty(&file)
        .map_err(|err| format!("Could not prepare the export: {err}"))?;
    json.push(b'\n');
    Ok(json)
}

/// Write an export to `path`, atomically through a sibling temp file so a
/// failed write never leaves a half-written export behind.
pub fn write_export(path: &Path, state: &StateFile, exported_at: i64) -> Result<(), String> {
    let json = export_json(state, exported_at)?;
    write_atomic(path, &json)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = tmp_sibling(path);
    let attempt = || -> std::io::Result<()> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&tmp, bytes)?;
        replace_file(&tmp, path)
    };
    attempt().map_err(|err| {
        let _ = std::fs::remove_file(&tmp);
        format!("Could not write {}: {err}", path.display())
    })
}

/// Which section of a weekly plan a task belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlanBucket {
    Week,
    Overdue,
}

/// Portable representation of one planned task. History and reminder runtime
/// state (`logged_secs`, `pomodoros`, `created_at`, `done_at`, `reminded_for`,
/// `snoozed_until`) are intentionally omitted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanTask {
    pub bucket: PlanBucket,
    pub title: String,
    pub due: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate_mins: Option<u32>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_mins: Option<u16>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checklist: Vec<ChecklistItem>,
    #[serde(default)]
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct WeeklyPlanFile {
    app: String,
    kind: String,
    version: u32,
    week_start: String,
    exported_at: i64,
    tasks: Vec<PlanTask>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedPlan {
    pub week_start: NaiveDate,
    pub exported_at: i64,
    pub tasks: Vec<PlanTask>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanMergeSummary {
    pub added: usize,
    pub skipped: usize,
}

/// File name offered by the Plan export dialog, dated by Monday week start.
pub fn default_plan_export_name(week_start: NaiveDate) -> String {
    format!("ammolite-plan-{}.json", plan::day_key(week_start))
}

/// Serialise the displayed week (including done tasks) plus open overdue tasks.
/// Unscheduled and archived tasks are excluded.
pub fn export_plan_json(
    tasks: &[Task],
    week_start: NaiveDate,
    today: NaiveDate,
    exported_at: i64,
) -> Result<(Vec<u8>, usize), String> {
    let monday = plan::monday_of(week_start);
    let week = plan::group_week(tasks, monday, today);
    let by_id: HashMap<u64, &Task> = tasks.iter().map(|task| (task.id, task)).collect();
    let mut out = Vec::new();
    for id in &week.overdue {
        if let Some(task) = by_id.get(id) {
            if let Some(entry) = plan_task_from(task, PlanBucket::Overdue) {
                out.push(entry);
            }
        }
    }
    for day in &week.days {
        for id in &day.task_ids {
            if let Some(task) = by_id.get(id) {
                if let Some(entry) = plan_task_from(task, PlanBucket::Week) {
                    out.push(entry);
                }
            }
        }
    }
    let count = out.len();
    let file = WeeklyPlanFile {
        app: "ammolite".to_owned(),
        kind: PLAN_EXPORT_KIND.to_owned(),
        version: PLAN_EXPORT_VERSION,
        week_start: plan::day_key(monday),
        exported_at,
        tasks: out,
    };
    let mut json = serde_json::to_vec_pretty(&file)
        .map_err(|err| format!("Could not prepare the weekly plan export: {err}"))?;
    json.push(b'\n');
    Ok((json, count))
}

/// Write a weekly plan export to `path` atomically.
pub fn write_plan_export(
    path: &Path,
    tasks: &[Task],
    week_start: NaiveDate,
    today: NaiveDate,
    exported_at: i64,
) -> Result<usize, String> {
    let (json, count) = export_plan_json(tasks, week_start, today, exported_at)?;
    write_atomic(path, &json)?;
    Ok(count)
}

/// Read and validate a weekly plan import file without changing disk state.
pub fn read_plan_import(path: &Path) -> Result<ParsedPlan, String> {
    let bytes =
        std::fs::read(path).map_err(|err| format!("Could not read {}: {err}", path.display()))?;
    parse_plan_import(&bytes)
}

/// Parse and validate a weekly plan JSON file.
pub fn parse_plan_import(bytes: &[u8]) -> Result<ParsedPlan, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|err| format!("This file is not valid JSON: {err}"))?;
    let Some(object) = value.as_object() else {
        return Err("This file is not a valid Ammolite weekly plan.".to_owned());
    };
    if !object.contains_key("kind") {
        if is_export(&value) {
            return Err(
                "This file is a full Ammolite backup, not a weekly plan. Import it from Settings."
                    .to_owned(),
            );
        }
        return Err("This file is not a valid Ammolite weekly plan.".to_owned());
    }
    if let Some(kind) = object.get("kind").and_then(|v| v.as_str()) {
        if kind != PLAN_EXPORT_KIND {
            return Err(format!(
                "This file has kind {kind}, not {PLAN_EXPORT_KIND}."
            ));
        }
    }
    let file: WeeklyPlanFile = serde_json::from_value(value)
        .map_err(|err| format!("This file is not a valid Ammolite weekly plan: {err}"))?;
    if file.app != "ammolite" {
        return Err(format!(
            "This weekly plan belongs to {}, not Ammolite.",
            file.app
        ));
    }
    if file.kind != PLAN_EXPORT_KIND {
        return Err(format!(
            "This file has kind {}, not {PLAN_EXPORT_KIND}.",
            file.kind
        ));
    }
    if file.version != PLAN_EXPORT_VERSION {
        return Err(format!(
            "This weekly plan uses format version {}, which this Ammolite cannot read.",
            file.version
        ));
    }
    let week_start = plan::parse_day_key(&file.week_start).ok_or_else(|| {
        format!(
            "This weekly plan has an invalid week start date ({}), so it was not imported.",
            file.week_start
        )
    })?;
    if week_start.weekday() != Weekday::Mon {
        return Err(format!(
            "This weekly plan start date ({}) is not a Monday, so it was not imported.",
            file.week_start
        ));
    }
    let week_start_ce = week_start.num_days_from_ce();
    let mut tasks = Vec::with_capacity(file.tasks.len());
    for mut task in file.tasks {
        let trimmed = task.title.trim();
        if trimmed.is_empty() {
            return Err(
                "This weekly plan has a task with no title, so it was not imported.".to_owned(),
            );
        }
        task.title = trimmed.chars().take(MAX_TITLE_CHARS).collect();
        let due = plan::parse_day_key(&task.due).ok_or_else(|| {
            format!(
                "This weekly plan has an invalid due date ({}), so it was not imported.",
                task.due
            )
        })?;
        let offset = due.num_days_from_ce().checked_sub(week_start_ce);
        let in_week = offset.is_some_and(|days| (0..7).contains(&days));
        match task.bucket {
            PlanBucket::Week if !in_week => {
                return Err(format!(
                    "This weekly plan has a week task due outside that week ({}), so it was not imported.",
                    task.due
                ));
            }
            PlanBucket::Overdue if task.done => {
                return Err(format!(
                    "This weekly plan has a completed overdue task ({}), so it was not imported.",
                    task.title
                ));
            }
            PlanBucket::Overdue if in_week => {
                return Err(format!(
                    "This weekly plan has an overdue task inside that week ({}), so it was not imported.",
                    task.due
                ));
            }
            _ => {}
        }
        if task.remind_mins.is_some_and(|mins| mins > 1439) {
            return Err(
                "This weekly plan has an out-of-range reminder time, so it was not imported."
                    .to_owned(),
            );
        }
        task.tags = normalized_tags(&task.tags);
        task.estimate_mins = task
            .estimate_mins
            .filter(|mins| *mins > 0)
            .map(|mins| mins.min(MAX_ESTIMATE_MINS));
        sanitize_plan_details(&mut task.notes, &mut task.checklist);
        tasks.push(task);
    }
    Ok(ParsedPlan {
        week_start,
        exported_at: file.exported_at,
        tasks,
    })
}

/// Merge a validated weekly plan into `state`, allocating fresh task ids and
/// skipping exact `(title, due, estimate_mins)` duplicates against existing
/// non-archived tasks and within the plan file itself.
pub fn merge_plan(
    state: &mut StateFile,
    plan: &ParsedPlan,
    now: i64,
) -> Result<PlanMergeSummary, String> {
    let mut seen: BTreeSet<(String, String, Option<u32>)> = BTreeSet::new();
    let mut max_id = 0u64;
    for task in &state.tasks {
        max_id = max_id.max(task.id);
        if !task.archived {
            if let Some(due) = task.due.as_ref() {
                seen.insert((task.title.clone(), due.clone(), task.estimate_mins));
            }
        }
    }
    let mut next_id = state.next_id.max(max_id.saturating_add(1)).max(1);
    let mut added = 0usize;
    let mut skipped = 0usize;
    let mut new_tasks = Vec::new();
    for item in &plan.tasks {
        let key = (item.title.clone(), item.due.clone(), item.estimate_mins);
        if !seen.insert(key) {
            skipped += 1;
            continue;
        }
        let id = next_id;
        next_id = next_id
            .checked_add(1)
            .ok_or_else(|| "Cannot import more tasks because task ids are exhausted.".to_owned())?;
        let mut task = Task {
            id,
            title: item.title.clone(),
            done: item.done,
            created_at: now,
            logged_secs: 0,
            pomodoros: 0,
            tags: item.tags.clone(),
            estimate_mins: item.estimate_mins,
            due: Some(item.due.clone()),
            repeat: item.repeat,
            remind_mins: item.remind_mins,
            done_at: item.done.then_some(now),
            archived: false,
            reminded_for: None,
            notes: item.notes.clone(),
            checklist: item.checklist.clone(),
            snoozed_until: None,
        };
        task.sanitize_details();
        new_tasks.push(task);
        added += 1;
    }
    state.tasks.extend(new_tasks);
    state.next_id = next_id;
    Ok(PlanMergeSummary { added, skipped })
}

fn plan_task_from(task: &Task, bucket: PlanBucket) -> Option<PlanTask> {
    let due = task.due.clone()?;
    let mut notes = task.notes.clone();
    let mut checklist = task.checklist.clone();
    sanitize_plan_details(&mut notes, &mut checklist);
    Some(PlanTask {
        bucket,
        title: task.title.trim().chars().take(MAX_TITLE_CHARS).collect(),
        due,
        estimate_mins: task
            .estimate_mins
            .filter(|mins| *mins > 0)
            .map(|mins| mins.min(MAX_ESTIMATE_MINS)),
        tags: normalized_tags(&task.tags),
        repeat: task.repeat,
        remind_mins: task.remind_mins.filter(|mins| *mins <= 1439),
        notes,
        checklist,
        done: task.done,
    })
}

fn sanitize_plan_details(notes: &mut String, checklist: &mut Vec<ChecklistItem>) {
    *notes = notes.chars().take(MAX_NOTES_CHARS).collect();
    let mut items = Vec::new();
    for mut item in checklist.drain(..) {
        let text: String = item
            .text
            .trim()
            .chars()
            .take(MAX_CHECKLIST_ITEM_CHARS)
            .collect();
        if text.is_empty() {
            continue;
        }
        item.text = text;
        items.push(item);
        if items.len() >= MAX_CHECKLIST_ITEMS {
            break;
        }
    }
    *checklist = items;
}

fn tmp_sibling(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

/// Read and validate an import file. Nothing is changed on disk.
pub fn read_import(path: &Path) -> Result<ParsedImport, String> {
    let bytes =
        std::fs::read(path).map_err(|err| format!("Could not read {}: {err}", path.display()))?;
    parse_import(&bytes)
}

/// Parse an export file or a bare `state.json`, validate it, and reset its
/// timer to idle. Invalid files are rejected with a plain reason and the
/// current data is never touched.
pub fn parse_import(bytes: &[u8]) -> Result<ParsedImport, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|err| format!("This file is not valid JSON: {err}"))?;
    let state = if is_export(&value) {
        let file: ExportFile = serde_json::from_value(value)
            .map_err(|err| format!("This file is not a valid Ammolite export: {err}"))?;
        if file.app != "ammolite" {
            return Err(format!(
                "This export belongs to {}, not Ammolite.",
                file.app
            ));
        }
        if file.export_version != EXPORT_VERSION {
            return Err(format!(
                "This export uses format version {}, which this Ammolite cannot read.",
                file.export_version
            ));
        }
        file.state
    } else {
        serde_json::from_value::<StateFile>(value)
            .map_err(|err| format!("This file is not a valid Ammolite export: {err}"))?
    };
    let state = sanitized(state)?;
    let summary = ImportSummary {
        tasks: state.tasks.len(),
        open_tasks: state.tasks.iter().filter(|task| !task.done).count(),
        sessions: state.sessions.len(),
        focus_secs: state
            .day_log
            .values()
            .fold(0u64, |total, secs| total.saturating_add(*secs)),
    };
    Ok(ParsedImport { state, summary })
}

fn is_export(value: &serde_json::Value) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.contains_key("export_version") || object.contains_key("state"))
}

/// Bring a state from a file back inside the invariants the app maintains:
/// supported version, unique task ids, `next_id` past every id, real
/// calendar days, normalised tags, and an idle timer. Anything that cannot
/// be repaired without guessing is rejected.
fn sanitized(mut state: StateFile) -> Result<StateFile, String> {
    if state.version != STATE_VERSION {
        return Err(format!(
            "This data uses state version {}, which this Ammolite cannot read.",
            state.version
        ));
    }
    let mut ids = BTreeSet::new();
    for task in &mut state.tasks {
        if task.id == 0 || !ids.insert(task.id) {
            return Err("This file has duplicate task ids, so it was not imported.".to_owned());
        }
        if task.title.trim().is_empty() {
            return Err("This file has a task with no title, so it was not imported.".to_owned());
        }
        task.title = task.title.chars().take(MAX_TITLE_CHARS).collect();
        task.tags = normalized_tags(&task.tags);
        task.estimate_mins = task
            .estimate_mins
            .filter(|mins| *mins > 0)
            .map(|mins| mins.min(MAX_ESTIMATE_MINS));
        if task.archived && !task.done {
            return Err(format!(
                "This file has an archived task that is not done ({}), so it was not imported.",
                task.title
            ));
        }
        if let Some(due) = task.due.as_deref() {
            if !is_day_key(due) || !(1970..=9999).contains(&due_year(due)) {
                return Err(format!(
                    "This file has an invalid due date ({due}), so it was not imported."
                ));
            }
        }
        if let Some(reminded) = task.reminded_for.as_deref() {
            if !is_day_key(reminded) || !(1970..=9999).contains(&due_year(reminded)) {
                return Err(format!(
                    "This file has an invalid reminded date ({reminded}), so it was not imported."
                ));
            }
        }
        if task.remind_mins.is_some_and(|mins| mins > 1439) {
            return Err(
                "This file has an out-of-range reminder time, so it was not imported.".to_owned(),
            );
        }
    }
    let past_last = ids.last().map(|id| id.saturating_add(1)).unwrap_or(1);
    state.next_id = state.next_id.max(past_last).max(1);
    for day in state.day_log.keys() {
        if !is_day_key(day) {
            return Err(format!(
                "This file has an invalid day ({day}), so it was not imported."
            ));
        }
    }
    for session in &mut state.sessions {
        if !is_day_key(&session.day) {
            return Err(format!(
                "This file has a session on an invalid day ({}), so it was not imported.",
                session.day
            ));
        }
        session.tags = normalized_tags(&session.tags);
    }
    state.settings.countdown_secs = state
        .settings
        .countdown_secs
        .clamp(COUNTDOWN_MIN, COUNTDOWN_MAX);
    state.settings.daily_goal_mins = state.settings.daily_goal_mins.min(720);
    state.settings.pomodoro_work_mins = state.settings.pomodoro_work_mins.clamp(
        crate::timer::POMODORO_WORK_MIN_MINS,
        crate::timer::POMODORO_WORK_MAX_MINS,
    );
    state.settings.pomodoro_short_break_mins = state.settings.pomodoro_short_break_mins.clamp(
        crate::timer::POMODORO_SHORT_MIN_MINS,
        crate::timer::POMODORO_SHORT_MAX_MINS,
    );
    state.settings.pomodoro_long_break_mins = state.settings.pomodoro_long_break_mins.clamp(
        crate::timer::POMODORO_LONG_MIN_MINS,
        crate::timer::POMODORO_LONG_MAX_MINS,
    );
    state.settings.pomodoro_cycle = state.settings.pomodoro_cycle.clamp(
        crate::timer::POMODORO_CYCLE_MIN,
        crate::timer::POMODORO_CYCLE_MAX,
    );
    for task in &mut state.tasks {
        task.sanitize_details();
    }
    if state.timer.cycle_done > state.settings.pomodoro_cycle {
        state.timer.cycle_done = state.settings.pomodoro_cycle;
    }
    state
        .normalize_session_ids()
        .map_err(|_| "This file has run out of session ids, so it was not imported.".to_owned())?;
    state.timer = Timer::for_state(&state, state.settings.mode);
    Ok(state)
}

fn due_year(day: &str) -> i32 {
    day.get(0..4)
        .and_then(|year| year.parse().ok())
        .unwrap_or(0)
}

fn normalized_tags(tags: &[String]) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for tag in tags {
        let tag: String = tag
            .trim()
            .trim_start_matches('#')
            .to_lowercase()
            .chars()
            .take(MAX_TAG_CHARS)
            .collect();
        if !tag.is_empty() && !normalized.contains(&tag) && normalized.len() < MAX_TAGS {
            normalized.push(tag);
        }
    }
    normalized
}

fn is_day_key(day: &str) -> bool {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .is_ok_and(|date| date.format("%Y-%m-%d").to_string() == day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FocusSession, Task, Theme};
    use crate::timer::{Mode, Status};

    fn sample_state() -> StateFile {
        let mut state = StateFile::default();
        state.tasks.push(Task {
            id: 2,
            title: "Write spec".to_owned(),
            done: false,
            created_at: 1_700_000_000,
            logged_secs: 1500,
            pomodoros: 1,
            tags: vec!["work".to_owned()],
            estimate_mins: None,
            due: None,
            repeat: None,
            remind_mins: None,
            done_at: None,
            archived: false,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        });
        state.tasks.push(Task {
            id: 1,
            title: "Old task".to_owned(),
            done: true,
            created_at: 1_699_000_000,
            logged_secs: 300,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins: None,
            due: None,
            repeat: None,
            remind_mins: None,
            done_at: None,
            archived: false,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        });
        state.next_id = 3;
        state.day_log.insert("2026-12-18".to_owned(), 1800);
        state.day_log.insert("2026-12-19".to_owned(), 1500);
        state.sessions.push(FocusSession {
            day: "2026-12-19".to_owned(),
            secs: 1500,
            task_id: Some(2),
            tags: vec!["work".to_owned()],
            mode: Mode::Pomodoro,
            id: 1,
            counted_pomodoro: false,
            repeat_closed: false,
        });
        state.settings.theme = Theme::TokyoNight;
        state
    }

    #[test]
    fn export_round_trips_through_import_with_idle_timer() {
        let mut state = sample_state();
        // A running timer in the source must not survive the trip.
        state.timer.status = Status::Running;
        state.timer.task_id = Some(2);
        state.timer.run_started_at = Some(1_700_000_100);
        state.timer.elapsed_secs = 600;

        let json = export_json(&state, 1_700_000_200).unwrap();
        let text = String::from_utf8(json.clone()).unwrap();
        assert!(text.contains("\"app\": \"ammolite\""));
        assert!(text.contains("\"export_version\": 1"));
        assert!(text.contains("\"exported_at\": 1700000200"));

        let parsed = parse_import(&json).unwrap();
        assert_eq!(parsed.state.tasks, state.tasks);
        assert_eq!(parsed.state.sessions, state.sessions);
        assert_eq!(parsed.state.day_log, state.day_log);
        assert_eq!(parsed.state.settings.theme, Theme::TokyoNight);
        assert_eq!(parsed.state.timer.status, Status::Idle);
        assert_eq!(parsed.state.timer.task_id, None);
        assert_eq!(parsed.state.timer.elapsed_secs, 0);
        assert_eq!(
            parsed.summary,
            ImportSummary {
                tasks: 2,
                open_tasks: 1,
                sessions: 1,
                focus_secs: 3300,
            }
        );
    }

    #[test]
    fn bare_state_json_imports_the_same_way() {
        let state = sample_state();
        let bytes = serde_json::to_vec_pretty(&state).unwrap();
        let parsed = parse_import(&bytes).unwrap();
        assert_eq!(parsed.state.tasks, state.tasks);
        assert_eq!(parsed.summary.tasks, 2);
        assert_eq!(parsed.state.timer.status, Status::Idle);
    }

    #[test]
    fn scoped_fields_round_trip_and_bad_values_are_rejected() {
        let mut state = sample_state();
        state.tasks[0].due = Some("2026-12-25".into());
        state.tasks[0].repeat = Some(crate::model::Repeat::Monthly);
        state.tasks[0].remind_mins = Some(9 * 60 + 30);
        state.tasks[0].reminded_for = Some("2026-12-25".into());
        state.tasks[1].done_at = Some(1_700_000_000);
        state.tasks[1].archived = true;
        state.sessions[0].id = 4;
        state.sessions[0].counted_pomodoro = true;
        state.next_session_id = 5;
        let bytes = serde_json::to_vec(&state).unwrap();
        let imported = parse_import(&bytes).unwrap().state;
        assert_eq!(imported.tasks[0].due, Some("2026-12-25".into()));
        assert_eq!(
            imported.tasks[0].repeat,
            Some(crate::model::Repeat::Monthly)
        );
        assert_eq!(imported.tasks[0].remind_mins, Some(570));
        assert_eq!(imported.tasks[0].reminded_for, Some("2026-12-25".into()));
        assert_eq!(imported.tasks[1].done_at, Some(1_700_000_000));
        assert!(imported.tasks[1].archived);
        assert_eq!(imported.sessions[0].id, 4);
        assert!(imported.sessions[0].counted_pomodoro);

        let mut bad_due = state.clone();
        bad_due.tasks[0].due = Some("2026-02-30".into());
        assert!(parse_import(&serde_json::to_vec(&bad_due).unwrap())
            .unwrap_err()
            .contains("due date"));

        let mut bad_reminded = state.clone();
        bad_reminded.tasks[0].reminded_for = Some("25/12/2026".into());
        assert!(parse_import(&serde_json::to_vec(&bad_reminded).unwrap())
            .unwrap_err()
            .contains("reminded date"));

        let mut bad_remind = state.clone();
        bad_remind.tasks[0].remind_mins = Some(1440);
        assert!(parse_import(&serde_json::to_vec(&bad_remind).unwrap())
            .unwrap_err()
            .contains("reminder time"));

        let mut bad_archive = state.clone();
        bad_archive.tasks[0].archived = true;
        assert!(parse_import(&serde_json::to_vec(&bad_archive).unwrap())
            .unwrap_err()
            .contains("archived"));

        // Session ids are normalized rather than rejected.
        let mut sessions = sample_state();
        sessions.sessions.push(FocusSession {
            day: "2026-12-19".into(),
            secs: 60,
            task_id: Some(2),
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            id: 0,
            counted_pomodoro: false,
            repeat_closed: false,
        });
        sessions.sessions[0].id = 0;
        sessions.next_session_id = 1;
        let imported = parse_import(&serde_json::to_vec(&sessions).unwrap()).unwrap();
        let ids: Vec<u64> = imported
            .state
            .sessions
            .iter()
            .map(|session| session.id)
            .collect();
        assert_eq!(ids.len(), 2);
        assert!(ids.iter().all(|id| *id > 0));
        assert_ne!(ids[0], ids[1]);
        assert!(imported.state.next_session_id > ids.iter().copied().max().unwrap());

        let mut exhausted = sample_state();
        exhausted.sessions[0].id = u64::MAX;
        let err = parse_import(&serde_json::to_vec(&exhausted).unwrap()).unwrap_err();
        assert!(err.contains("run out of session ids"));
    }

    #[test]
    fn invalid_files_are_rejected_with_a_reason() {
        assert!(parse_import(b"{ not json")
            .unwrap_err()
            .contains("not valid JSON"));
        assert!(parse_import(b"[1, 2, 3]")
            .unwrap_err()
            .contains("not a valid Ammolite export"));
        assert!(parse_import(b"{\"hello\": true}")
            .unwrap_err()
            .contains("not a valid Ammolite export"));

        let mut wrong_app = serde_json::to_value(ExportFile {
            app: "other".to_owned(),
            export_version: EXPORT_VERSION,
            exported_at: 0,
            state: sample_state(),
        })
        .unwrap();
        assert!(parse_import(&serde_json::to_vec(&wrong_app).unwrap())
            .unwrap_err()
            .contains("not Ammolite"));

        wrong_app["app"] = serde_json::Value::String("ammolite".to_owned());
        wrong_app["export_version"] = serde_json::Value::from(EXPORT_VERSION + 1);
        assert!(parse_import(&serde_json::to_vec(&wrong_app).unwrap())
            .unwrap_err()
            .contains("format version"));

        let mut future = sample_state();
        future.version = STATE_VERSION + 1;
        assert!(parse_import(&serde_json::to_vec(&future).unwrap())
            .unwrap_err()
            .contains("state version"));
    }

    #[test]
    fn broken_invariants_are_rejected_or_repaired() {
        let mut duplicate = sample_state();
        duplicate.tasks[1].id = 2;
        assert!(parse_import(&serde_json::to_vec(&duplicate).unwrap())
            .unwrap_err()
            .contains("duplicate task ids"));

        let mut blank = sample_state();
        blank.tasks[0].title = "   ".to_owned();
        assert!(parse_import(&serde_json::to_vec(&blank).unwrap())
            .unwrap_err()
            .contains("no title"));

        let mut bad_day = sample_state();
        bad_day.day_log.insert("2026-2-3".to_owned(), 60);
        assert!(parse_import(&serde_json::to_vec(&bad_day).unwrap())
            .unwrap_err()
            .contains("invalid day"));

        let mut bad_session = sample_state();
        bad_session.sessions[0].day = "19/12/2026".to_owned();
        assert!(parse_import(&serde_json::to_vec(&bad_session).unwrap())
            .unwrap_err()
            .contains("invalid day"));

        // next_id behind the largest id is repaired, tags are normalised,
        // and an out-of-range countdown is clamped.
        let mut repaired = sample_state();
        repaired.next_id = 1;
        repaired.tasks[0].tags = vec![
            "#Work".to_owned(),
            "work".to_owned(),
            "Deep".to_owned(),
            "a".to_owned(),
            "b".to_owned(),
            "c".to_owned(),
            "d".to_owned(),
        ];
        repaired.settings.countdown_secs = 60;
        repaired.settings.mode = Mode::Countdown;
        repaired.settings.daily_goal_mins = u32::MAX;
        let parsed = parse_import(&serde_json::to_vec(&repaired).unwrap()).unwrap();
        assert_eq!(parsed.state.next_id, 3);
        assert_eq!(
            parsed.state.tasks[0].tags,
            vec!["work", "deep", "a", "b", "c"]
        );
        assert_eq!(parsed.state.settings.countdown_secs, COUNTDOWN_MIN);
        assert_eq!(parsed.state.settings.daily_goal_mins, 720);
        assert_eq!(parsed.state.timer.mode, Mode::Countdown);
        assert_eq!(parsed.state.timer.target_secs, COUNTDOWN_MIN);
    }

    #[test]
    fn write_export_is_atomic_and_read_import_round_trips() {
        let dir =
            std::env::temp_dir().join(format!("ammolite-test-transfer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("nested").join("export.json");
        write_export(&path, &sample_state(), 1_700_000_200).unwrap();
        assert!(path.exists());
        assert!(!tmp_sibling(&path).exists());

        let parsed = read_import(&path).unwrap();
        assert_eq!(parsed.summary.tasks, 2);

        // Writing again replaces the previous export.
        let mut changed = sample_state();
        changed.tasks.clear();
        write_export(&path, &changed, 1_700_000_300).unwrap();
        assert_eq!(read_import(&path).unwrap().summary.tasks, 0);

        assert!(read_import(&dir.join("missing.json"))
            .unwrap_err()
            .contains("Could not read"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn names_are_dated_and_backups_do_not_collide() {
        assert!(default_export_name(1_700_000_000).starts_with("ammolite-export-"));
        assert!(default_export_name(1_700_000_000).ends_with(".json"));

        let dir = std::env::temp_dir().join(format!("ammolite-test-backup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let first = backup_path(&dir, 1_700_000_000);
        assert!(first
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("state-before-import-"));
        std::fs::write(&first, b"x").unwrap();
        let second = backup_path(&dir, 1_700_000_000);
        assert_ne!(first, second);
        assert!(second
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with("-2.json"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn plan_task(
        id: u64,
        title: &str,
        due: Option<&str>,
        estimate_mins: Option<u32>,
        done: bool,
        archived: bool,
    ) -> Task {
        Task {
            id,
            title: title.to_owned(),
            done,
            created_at: 1_700_000_000,
            logged_secs: 900,
            pomodoros: 2,
            tags: Vec::new(),
            estimate_mins,
            due: due.map(str::to_owned),
            repeat: None,
            remind_mins: None,
            done_at: done.then_some(1_700_000_100),
            archived,
            reminded_for: Some("2026-05-04".to_owned()),
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: Some(1_700_000_200),
        }
    }

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn plan_export_round_trips_through_import_and_group_week() {
        let monday = d(2026, 5, 4);
        let today = d(2026, 5, 6);
        let mut mon = plan_task(1, "Monday plan", Some("2026-05-04"), Some(60), false, false);
        mon.tags = vec!["work".to_owned(), "deep".to_owned()];
        mon.repeat = Some(Repeat::Weekly);
        mon.remind_mins = Some(9 * 60 + 15);
        mon.notes = "Draft notes".to_owned();
        mon.checklist = vec![ChecklistItem {
            text: "First check".to_owned(),
            done: true,
        }];
        let sun_done = plan_task(2, "Sunday wrap", Some("2026-05-10"), Some(30), true, false);
        let overdue = plan_task(
            3,
            "Overdue item",
            Some("2026-05-01"),
            Some(45),
            false,
            false,
        );
        let unscheduled = plan_task(4, "Backlog item", None, None, false, false);
        let archived = plan_task(5, "Archived item", Some("2026-05-05"), Some(15), true, true);
        let next_mon = plan_task(6, "Next week", Some("2026-05-11"), Some(20), false, false);
        let done_outside = plan_task(7, "Old done", Some("2026-04-30"), Some(10), true, false);
        let source = vec![
            mon.clone(),
            sun_done.clone(),
            overdue.clone(),
            unscheduled,
            archived,
            next_mon,
            done_outside,
        ];

        let (bytes, count) = export_plan_json(&source, monday, today, 1_700_000_500).unwrap();
        assert_eq!(count, 3);
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(text.contains("\"app\": \"ammolite\""));
        assert!(text.contains("\"kind\": \"weekly-plan\""));
        assert!(text.contains("\"version\": 1"));
        assert!(text.contains("\"week_start\": \"2026-05-04\""));
        assert!(text.contains("\"exported_at\": 1700000500"));
        assert!(text.contains("\"bucket\": \"overdue\""));
        assert!(text.contains("\"bucket\": \"week\""));
        assert!(!text.contains("logged_secs"));
        assert!(!text.contains("pomodoros"));
        assert!(!text.contains("reminded_for"));
        assert!(!text.contains("snoozed_until"));

        let parsed = parse_plan_import(&bytes).unwrap();
        assert_eq!(parsed.week_start, monday);
        assert_eq!(parsed.exported_at, 1_700_000_500);
        assert_eq!(parsed.tasks.len(), 3);

        let mut fresh = StateFile::default();
        let now = 1_778_000_000;
        let summary = merge_plan(&mut fresh, &parsed, now).unwrap();
        assert_eq!(
            summary,
            PlanMergeSummary {
                added: 3,
                skipped: 0,
            }
        );
        assert_eq!(fresh.next_id, 4);

        let src_week = plan::group_week(&source, monday, today);
        let dst_week = plan::group_week(&fresh.tasks, monday, today);
        assert_eq!(dst_week.unscheduled, Vec::<u64>::new());
        assert_eq!(dst_week.overdue.len(), src_week.overdue.len());
        for i in 0..7 {
            let src_titles: Vec<&str> = src_week.days[i]
                .task_ids
                .iter()
                .map(|id| source.iter().find(|t| t.id == *id).unwrap().title.as_str())
                .collect();
            let dst_titles: Vec<&str> = dst_week.days[i]
                .task_ids
                .iter()
                .map(|id| {
                    fresh
                        .tasks
                        .iter()
                        .find(|t| t.id == *id)
                        .unwrap()
                        .title
                        .as_str()
                })
                .collect();
            assert_eq!(dst_titles, src_titles);
            assert_eq!(dst_week.days[i].load_mins, src_week.days[i].load_mins);
        }

        let imported_mon = fresh
            .tasks
            .iter()
            .find(|t| t.title == "Monday plan")
            .unwrap();
        assert_eq!(imported_mon.tags, mon.tags);
        assert_eq!(imported_mon.repeat, mon.repeat);
        assert_eq!(imported_mon.remind_mins, mon.remind_mins);
        assert_eq!(imported_mon.notes, mon.notes);
        assert_eq!(imported_mon.checklist, mon.checklist);
        assert_eq!(imported_mon.logged_secs, 0);
        assert_eq!(imported_mon.pomodoros, 0);
        assert_eq!(imported_mon.created_at, now);
        assert_eq!(imported_mon.done_at, None);
        assert_eq!(imported_mon.reminded_for, None);
        assert_eq!(imported_mon.snoozed_until, None);

        let imported_sun = fresh
            .tasks
            .iter()
            .find(|t| t.title == "Sunday wrap")
            .unwrap();
        assert!(imported_sun.done);
        assert_eq!(imported_sun.done_at, Some(now));
    }

    #[test]
    fn plan_import_dedupes_against_existing_and_within_file() {
        let mut state = StateFile::default();
        state.tasks.push(plan_task(
            10,
            "Review",
            Some("2026-05-04"),
            Some(30),
            false,
            false,
        ));
        state.tasks.push(plan_task(
            11,
            "Archived",
            Some("2026-05-04"),
            Some(15),
            true,
            true,
        ));
        state.next_id = 12;

        let parsed = ParsedPlan {
            week_start: d(2026, 5, 4),
            exported_at: 0,
            tasks: vec![
                // Matches existing non-archived task -> skip
                PlanTask {
                    bucket: PlanBucket::Week,
                    title: "Review".to_owned(),
                    due: "2026-05-04".to_owned(),
                    estimate_mins: Some(30),
                    tags: Vec::new(),
                    repeat: None,
                    remind_mins: None,
                    notes: String::new(),
                    checklist: Vec::new(),
                    done: false,
                },
                // Same title and due but different estimate -> add
                PlanTask {
                    bucket: PlanBucket::Week,
                    title: "Review".to_owned(),
                    due: "2026-05-04".to_owned(),
                    estimate_mins: Some(60),
                    tags: Vec::new(),
                    repeat: None,
                    remind_mins: None,
                    notes: String::new(),
                    checklist: Vec::new(),
                    done: false,
                },
                // Matches only an archived task -> add
                PlanTask {
                    bucket: PlanBucket::Week,
                    title: "Archived".to_owned(),
                    due: "2026-05-04".to_owned(),
                    estimate_mins: Some(15),
                    tags: Vec::new(),
                    repeat: None,
                    remind_mins: None,
                    notes: String::new(),
                    checklist: Vec::new(),
                    done: false,
                },
                // Duplicate within file -> skip
                PlanTask {
                    bucket: PlanBucket::Week,
                    title: "Archived".to_owned(),
                    due: "2026-05-04".to_owned(),
                    estimate_mins: Some(15),
                    tags: Vec::new(),
                    repeat: None,
                    remind_mins: None,
                    notes: String::new(),
                    checklist: Vec::new(),
                    done: false,
                },
            ],
        };

        let summary = merge_plan(&mut state, &parsed, 1_700_000_000).unwrap();
        assert_eq!(
            summary,
            PlanMergeSummary {
                added: 2,
                skipped: 2,
            }
        );
        assert_eq!(state.tasks.len(), 4);
        assert_eq!(state.next_id, 14);
        assert_eq!(state.tasks[2].id, 12);
        assert_eq!(state.tasks[3].id, 13);
    }

    #[test]
    fn plan_import_rejects_invalid_inputs() {
        assert!(parse_plan_import(b"{ bad")
            .unwrap_err()
            .contains("not valid JSON"));
        assert!(parse_plan_import(b"[]")
            .unwrap_err()
            .contains("not a valid Ammolite weekly plan"));

        let full_export = export_json(&StateFile::default(), 0).unwrap();
        assert!(parse_plan_import(&full_export)
            .unwrap_err()
            .contains("full Ammolite backup"));

        let base = |tasks: Vec<PlanTask>| WeeklyPlanFile {
            app: "ammolite".to_owned(),
            kind: PLAN_EXPORT_KIND.to_owned(),
            version: PLAN_EXPORT_VERSION,
            week_start: "2026-05-04".to_owned(),
            exported_at: 0,
            tasks,
        };
        let valid_task = PlanTask {
            bucket: PlanBucket::Week,
            title: "Task".to_owned(),
            due: "2026-05-05".to_owned(),
            estimate_mins: Some(30),
            tags: Vec::new(),
            repeat: None,
            remind_mins: None,
            notes: String::new(),
            checklist: Vec::new(),
            done: false,
        };

        let mut wrong_app = base(Vec::new());
        wrong_app.app = "other".to_owned();
        assert!(parse_plan_import(&serde_json::to_vec(&wrong_app).unwrap())
            .unwrap_err()
            .contains("not Ammolite"));

        let mut wrong_kind = base(Vec::new());
        wrong_kind.kind = "daily-plan".to_owned();
        assert!(parse_plan_import(&serde_json::to_vec(&wrong_kind).unwrap())
            .unwrap_err()
            .contains("has kind daily-plan"));

        let mut wrong_version = base(Vec::new());
        wrong_version.version = PLAN_EXPORT_VERSION + 1;
        assert!(
            parse_plan_import(&serde_json::to_vec(&wrong_version).unwrap())
                .unwrap_err()
                .contains("format version")
        );

        let mut bad_week_start = base(Vec::new());
        bad_week_start.week_start = "2026-02-30".to_owned();
        assert!(
            parse_plan_import(&serde_json::to_vec(&bad_week_start).unwrap())
                .unwrap_err()
                .contains("week start date")
        );

        let mut non_monday = base(Vec::new());
        non_monday.week_start = "2026-05-05".to_owned();
        assert!(parse_plan_import(&serde_json::to_vec(&non_monday).unwrap())
            .unwrap_err()
            .contains("not a Monday"));

        let mut blank_title = valid_task.clone();
        blank_title.title = "   ".to_owned();
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![blank_title])).unwrap())
                .unwrap_err()
                .contains("no title")
        );

        let mut bad_due = valid_task.clone();
        bad_due.due = "2026-5-5".to_owned();
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![bad_due])).unwrap())
                .unwrap_err()
                .contains("invalid due date")
        );

        let mut week_prev_sun = valid_task.clone();
        week_prev_sun.due = "2026-05-03".to_owned();
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![week_prev_sun])).unwrap())
                .unwrap_err()
                .contains("outside that week")
        );

        let mut week_next_mon = valid_task.clone();
        week_next_mon.due = "2026-05-11".to_owned();
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![week_next_mon])).unwrap())
                .unwrap_err()
                .contains("outside that week")
        );

        let mut overdue_in_week = valid_task.clone();
        overdue_in_week.bucket = PlanBucket::Overdue;
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![overdue_in_week])).unwrap())
                .unwrap_err()
                .contains("inside that week")
        );

        let mut overdue_done = valid_task.clone();
        overdue_done.bucket = PlanBucket::Overdue;
        overdue_done.due = "2026-05-01".to_owned();
        overdue_done.done = true;
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![overdue_done])).unwrap())
                .unwrap_err()
                .contains("completed overdue task")
        );

        let mut bad_remind = valid_task;
        bad_remind.remind_mins = Some(1440);
        assert!(
            parse_plan_import(&serde_json::to_vec(&base(vec![bad_remind])).unwrap())
                .unwrap_err()
                .contains("reminder time")
        );
    }

    #[test]
    fn plan_import_sanitizes_limits_and_allows_empty_or_past_weeks() {
        let mut raw = WeeklyPlanFile {
            app: "ammolite".to_owned(),
            kind: PLAN_EXPORT_KIND.to_owned(),
            version: PLAN_EXPORT_VERSION,
            week_start: "2026-05-04".to_owned(),
            exported_at: 10,
            tasks: vec![PlanTask {
                bucket: PlanBucket::Week,
                title: "x".repeat(MAX_TITLE_CHARS + 10),
                due: "2026-05-04".to_owned(),
                estimate_mins: Some(MAX_ESTIMATE_MINS + 10),
                tags: vec![
                    "#Work".to_owned(),
                    "work".to_owned(),
                    "a".to_owned(),
                    "b".to_owned(),
                    "c".to_owned(),
                    "d".to_owned(),
                    "e".to_owned(),
                ],
                repeat: None,
                remind_mins: Some(1439),
                notes: "n".repeat(MAX_NOTES_CHARS + 10),
                checklist: (0..MAX_CHECKLIST_ITEMS + 3)
                    .map(|i| ChecklistItem {
                        text: format!("Item {i}"),
                        done: false,
                    })
                    .collect(),
                done: false,
            }],
        };
        let parsed = parse_plan_import(&serde_json::to_vec(&raw).unwrap()).unwrap();
        let task = &parsed.tasks[0];
        assert_eq!(task.title.chars().count(), MAX_TITLE_CHARS);
        assert_eq!(task.estimate_mins, Some(MAX_ESTIMATE_MINS));
        assert_eq!(task.tags, vec!["work", "a", "b", "c", "d"]);
        assert_eq!(task.notes.chars().count(), MAX_NOTES_CHARS);
        assert_eq!(task.checklist.len(), MAX_CHECKLIST_ITEMS);

        // Estimate 0 becomes None.
        raw.tasks[0].estimate_mins = Some(0);
        let parsed = parse_plan_import(&serde_json::to_vec(&raw).unwrap()).unwrap();
        assert_eq!(parsed.tasks[0].estimate_mins, None);

        // Empty week round-trips cleanly.
        let (empty_json, count) = export_plan_json(&[], d(2026, 5, 4), d(2026, 5, 6), 1).unwrap();
        assert_eq!(count, 0);
        let parsed_empty = parse_plan_import(&empty_json).unwrap();
        let mut state = StateFile::default();
        assert_eq!(
            merge_plan(&mut state, &parsed_empty, 1).unwrap(),
            PlanMergeSummary {
                added: 0,
                skipped: 0,
            }
        );

        // Past week export with an overdue task due between week end and today round-trips.
        let past_monday = d(2026, 4, 20);
        let today = d(2026, 5, 6);
        let between = plan_task(1, "Mid overdue", Some("2026-05-01"), Some(20), false, false);
        let (past_json, count) = export_plan_json(&[between], past_monday, today, 2).unwrap();
        assert_eq!(count, 1);
        let parsed_past = parse_plan_import(&past_json).unwrap();
        assert_eq!(parsed_past.tasks[0].bucket, PlanBucket::Overdue);
    }

    #[test]
    fn plan_write_is_atomic_and_named_with_week_start() {
        let monday = d(2026, 5, 4);
        assert_eq!(
            default_plan_export_name(monday),
            "ammolite-plan-2026-05-04.json"
        );
        let dir = std::env::temp_dir().join(format!(
            "ammolite-test-plan-transfer-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("nested").join(default_plan_export_name(monday));
        let task = plan_task(
            1,
            "Ship plan IO",
            Some("2026-05-06"),
            Some(45),
            false,
            false,
        );
        let count =
            write_plan_export(&path, &[task], monday, d(2026, 5, 6), 1_700_000_000).unwrap();
        assert_eq!(count, 1);
        assert!(path.exists());
        assert!(!tmp_sibling(&path).exists());

        let parsed = read_plan_import(&path).unwrap();
        assert_eq!(parsed.tasks.len(), 1);
        assert_eq!(parsed.tasks[0].title, "Ship plan IO");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
