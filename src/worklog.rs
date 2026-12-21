use crate::model::{FocusSession, StateFile};

fn add_delta(value: &mut u64, delta: i128) {
    if delta >= 0 {
        *value = value.saturating_add(delta.min(u64::MAX as i128) as u64);
    } else {
        let drop = delta.unsigned_abs().min(u64::MAX as u128) as u64;
        *value = value.saturating_sub(drop);
    }
}

fn add_day(state: &mut StateFile, day: &str, delta: i128) {
    if delta == 0 {
        return;
    }
    let total = state.day_log.entry(day.to_owned()).or_insert(0);
    add_delta(total, delta);
    if *total == 0 {
        state.day_log.remove(day);
    }
}

/// Rewrite one session's duration and keep the day total and task time in
/// step. Editing a pomodoro-credited session drops its pomodoro credit.
pub fn update_secs(state: &mut StateFile, session_id: u64, new_secs: u64) -> bool {
    let Some(session) = state.sessions.iter_mut().find(|s| s.id == session_id) else {
        return false;
    };
    let old_secs = session.secs;
    if old_secs == new_secs {
        return false;
    }
    let delta = new_secs as i128 - old_secs as i128;
    let day = session.day.clone();
    let task_id = session.task_id;
    let was_counted = session.counted_pomodoro;
    let repeat_closed = session.repeat_closed;
    session.secs = new_secs;
    session.counted_pomodoro = false;
    add_day(state, &day, delta);
    if let Some(task_id) = task_id {
        if !repeat_closed {
            if let Some(task) = state.tasks.iter_mut().find(|t| t.id == task_id) {
                add_delta(&mut task.logged_secs, delta);
                if was_counted {
                    task.pomodoros = task.pomodoros.saturating_sub(1);
                }
            }
        }
    }
    true
}

/// Remove a session, returning it and its original index for undo.
pub fn remove(state: &mut StateFile, session_id: u64) -> Option<(FocusSession, usize)> {
    let index = state.sessions.iter().position(|s| s.id == session_id)?;
    let removed = state.sessions.remove(index);
    let day = removed.day.clone();
    add_day(state, &day, -(removed.secs as i128));
    if let Some(task_id) = removed.task_id {
        if !removed.repeat_closed {
            if let Some(task) = state.tasks.iter_mut().find(|t| t.id == task_id) {
                add_delta(&mut task.logged_secs, -(removed.secs as i128));
                if removed.counted_pomodoro {
                    task.pomodoros = task.pomodoros.saturating_sub(1);
                }
            }
        }
    }
    Some((removed, index))
}

/// Put a removed session back at its old index with its time and pomodoro
/// credit. The id is kept and `next_session_id` stays above it.
pub fn restore(state: &mut StateFile, session: FocusSession, index: usize) {
    let at = index.min(state.sessions.len());
    state.next_session_id = state
        .next_session_id
        .max(session.id.saturating_add(1))
        .max(1);
    let day = session.day.clone();
    let secs = session.secs as i128;
    let task_id = session.task_id;
    let counted = session.counted_pomodoro;
    let repeat_closed = session.repeat_closed;
    state.sessions.insert(at, session);
    add_day(state, &day, secs);
    if let Some(task_id) = task_id {
        if !repeat_closed {
            if let Some(task) = state.tasks.iter_mut().find(|t| t.id == task_id) {
                add_delta(&mut task.logged_secs, secs);
                if counted {
                    task.pomodoros = task.pomodoros.saturating_add(1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FocusSession, StateFile, Task};
    use crate::timer::Mode;

    fn task(id: u64, logged_secs: u64, pomodoros: u32) -> Task {
        Task {
            id,
            title: "Write spec".to_owned(),
            done: false,
            created_at: 0,
            logged_secs,
            pomodoros,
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
        }
    }

    fn session(id: u64, secs: u64, task_id: Option<u64>, counted: bool) -> FocusSession {
        FocusSession {
            id,
            day: "2026-12-20".to_owned(),
            secs,
            task_id,
            tags: vec!["work".to_owned()],
            mode: Mode::Pomodoro,
            counted_pomodoro: counted,
            repeat_closed: false,
        }
    }

    fn fixture() -> StateFile {
        let mut state = StateFile {
            tasks: vec![task(1, 1500, 2)],
            sessions: vec![session(5, 1500, Some(1), true), session(6, 60, None, false)],
            next_session_id: 7,
            ..Default::default()
        };
        state.day_log.insert("2026-12-20".to_owned(), 1560);
        state
    }

    #[test]
    fn update_adjusts_session_day_and_task_and_clears_pomodoro_once() {
        let mut state = fixture();
        assert!(!update_secs(&mut state, 99, 10));
        assert!(!update_secs(&mut state, 6, 60));
        assert!(update_secs(&mut state, 6, 125));
        assert_eq!(state.sessions[1].secs, 125);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&1625));
        assert_eq!(state.tasks[0].logged_secs, 1500);
        assert_eq!(state.tasks[0].pomodoros, 2);

        assert!(update_secs(&mut state, 5, 1000));
        assert_eq!(state.sessions[0].secs, 1000);
        assert!(!state.sessions[0].counted_pomodoro);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&1125));
        assert_eq!(state.tasks[0].logged_secs, 1000);
        assert_eq!(state.tasks[0].pomodoros, 1);

        // Once the flag is cleared, further edits leave pomodoros alone.
        assert!(update_secs(&mut state, 5, 900));
        assert_eq!(state.day_log.get("2026-12-20"), Some(&1025));
        assert_eq!(state.tasks[0].logged_secs, 900);
        assert_eq!(state.tasks[0].pomodoros, 1);
    }

    #[test]
    fn update_saturates_at_zero_and_handles_deleted_tasks() {
        let mut state = fixture();
        state.tasks[0].logged_secs = 60;
        state.tasks[0].pomodoros = 0;
        state.day_log.insert("2026-12-20".to_owned(), 30);
        assert!(update_secs(&mut state, 5, 0));
        assert_eq!(state.tasks[0].logged_secs, 0);
        assert_eq!(state.tasks[0].pomodoros, 0);
        assert_eq!(state.day_log.get("2026-12-20"), None);

        let mut missing = fixture();
        missing.sessions[0].task_id = Some(999);
        assert!(update_secs(&mut missing, 5, 2000));
        assert!(!missing.sessions[0].counted_pomodoro);
        assert_eq!(missing.day_log.get("2026-12-20"), Some(&2060));
        assert_eq!(missing.tasks[0].logged_secs, 1500);
    }

    #[test]
    fn remove_and_restore_adjust_totals_and_keep_the_original_session() {
        let mut state = fixture();
        assert!(remove(&mut state, 404).is_none());
        let (removed, index) = remove(&mut state, 5).expect("session removed");
        assert_eq!(index, 0);
        assert_eq!(removed, session(5, 1500, Some(1), true));
        assert_eq!(state.sessions, vec![session(6, 60, None, false)]);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&60));
        assert_eq!(state.tasks[0].logged_secs, 0);
        assert_eq!(state.tasks[0].pomodoros, 1);

        // Deleting the other session leaves the task's pomodoro untouched.
        let (other, at) = remove(&mut state, 6).expect("session removed");
        assert_eq!(at, 0);
        assert_eq!(state.day_log.get("2026-12-20"), None);
        assert_eq!(state.tasks[0].pomodoros, 1);

        restore(&mut state, removed.clone(), 0);
        restore(&mut state, other, 99);
        assert_eq!(state.sessions, vec![removed, session(6, 60, None, false)]);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&1560));
        assert_eq!(state.tasks[0].logged_secs, 1500);
        assert_eq!(state.tasks[0].pomodoros, 2);
        assert_eq!(state.next_session_id, 7);
    }

    #[test]
    fn closed_repeat_sessions_change_days_without_touching_current_task_cycle() {
        let mut state = fixture();
        state.tasks[0].logged_secs = 0;
        state.tasks[0].pomodoros = 0;
        state.sessions[0].repeat_closed = true;

        assert!(update_secs(&mut state, 5, 1200));
        assert_eq!(state.day_log.get("2026-12-20"), Some(&1260));
        assert_eq!(state.tasks[0].logged_secs, 0);
        assert_eq!(state.tasks[0].pomodoros, 0);
        assert!(!state.sessions[0].counted_pomodoro);

        let (removed, index) = remove(&mut state, 5).expect("session removed");
        assert_eq!(state.day_log.get("2026-12-20"), Some(&60));
        assert_eq!(state.tasks[0].logged_secs, 0);
        assert_eq!(state.tasks[0].pomodoros, 0);

        restore(&mut state, removed, index);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&1260));
        assert_eq!(state.tasks[0].logged_secs, 0);
        assert_eq!(state.tasks[0].pomodoros, 0);
    }

    #[test]
    fn counted_pomodoro_with_missing_task_still_clears_flag_and_restores_day() {
        let mut state = fixture();
        state.tasks.clear();
        assert!(update_secs(&mut state, 5, 600));
        assert!(!state.sessions[0].counted_pomodoro);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&660));
        let (removed, _) = remove(&mut state, 6).expect("session removed");
        assert_eq!(state.day_log.get("2026-12-20"), Some(&600));
        restore(&mut state, removed, 1);
        assert_eq!(state.day_log.get("2026-12-20"), Some(&660));
    }
}
