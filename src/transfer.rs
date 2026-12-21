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

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{replace_file, today_key, StateFile, STATE_VERSION};
use crate::tags::{MAX_ESTIMATE_MINS, MAX_TAGS, MAX_TAG_CHARS, MAX_TITLE_CHARS};
use crate::timer::{Timer, COUNTDOWN_MAX, COUNTDOWN_MIN};

pub const EXPORT_VERSION: u32 = 1;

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
    let tmp = tmp_sibling(path);
    let attempt = || -> std::io::Result<()> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&tmp, &json)?;
        replace_file(&tmp, path)
    };
    attempt().map_err(|err| {
        let _ = std::fs::remove_file(&tmp);
        format!("Could not write {}: {err}", path.display())
    })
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
}
