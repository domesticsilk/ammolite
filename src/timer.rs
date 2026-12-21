use serde::{Deserialize, Serialize};

use crate::model::{credit_day_log, today_key, FocusSession, StateFile};

pub const POMODORO_WORK: u64 = 1500;
pub const POMODORO_SHORT_BREAK: u64 = 300;
pub const POMODORO_LONG_BREAK: u64 = 900;
pub const POMODORO_CYCLE: u32 = 4;
pub const FLOW_BREAK_CUE: u64 = 1500;
pub const FLOW_BREAK: u64 = 300;
pub const FLOW_RING: u64 = 3600;
pub const COUNTDOWN_DEFAULT: u64 = 1500;
pub const COUNTDOWN_STEP: u64 = 300;
pub const COUNTDOWN_MIN: u64 = 300;
pub const COUNTDOWN_MAX: u64 = 10800;
pub const ADVANCE_CAP: usize = 64;
pub const POMODORO_WORK_MIN_MINS: u32 = 5;
pub const POMODORO_WORK_MAX_MINS: u32 = 120;
pub const POMODORO_SHORT_MIN_MINS: u32 = 1;
pub const POMODORO_SHORT_MAX_MINS: u32 = 60;
pub const POMODORO_LONG_MIN_MINS: u32 = 5;
pub const POMODORO_LONG_MAX_MINS: u32 = 120;
pub const POMODORO_CYCLE_MIN: u32 = 1;
pub const POMODORO_CYCLE_MAX: u32 = 8;

pub fn pomodoro_work_secs(state: &StateFile) -> u64 {
    u64::from(
        state
            .settings
            .pomodoro_work_mins
            .clamp(POMODORO_WORK_MIN_MINS, POMODORO_WORK_MAX_MINS),
    ) * 60
}

pub fn pomodoro_short_break_secs(state: &StateFile) -> u64 {
    u64::from(
        state
            .settings
            .pomodoro_short_break_mins
            .clamp(POMODORO_SHORT_MIN_MINS, POMODORO_SHORT_MAX_MINS),
    ) * 60
}

pub fn pomodoro_long_break_secs(state: &StateFile) -> u64 {
    u64::from(
        state
            .settings
            .pomodoro_long_break_mins
            .clamp(POMODORO_LONG_MIN_MINS, POMODORO_LONG_MAX_MINS),
    ) * 60
}

pub fn pomodoro_cycle(state: &StateFile) -> u32 {
    state
        .settings
        .pomodoro_cycle
        .clamp(POMODORO_CYCLE_MIN, POMODORO_CYCLE_MAX)
}

/// Keep an idle Pomodoro target in step with settings changes.
pub fn refresh_idle_pomodoro(state: &mut StateFile) -> bool {
    if state.timer.mode != Mode::Pomodoro || state.timer.status != Status::Idle {
        return false;
    }
    let target = if state.timer.phase == Phase::Break {
        let cycle = pomodoro_cycle(state);
        if state.timer.cycle_done >= cycle {
            pomodoro_long_break_secs(state)
        } else {
            pomodoro_short_break_secs(state)
        }
    } else {
        pomodoro_work_secs(state)
    };
    if state.timer.target_secs == target {
        return false;
    }
    state.timer.target_secs = target;
    true
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Pomodoro,
    Flowtime,
    Countdown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Focus,
    Break,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Running,
    Paused,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timer {
    pub mode: Mode,
    pub phase: Phase,
    pub status: Status,
    pub task_id: Option<u64>,
    pub target_secs: u64,
    pub elapsed_secs: u64,
    pub run_started_at: Option<i64>,
    pub cycle_done: u32,
}

impl Timer {
    pub fn for_mode(mode: Mode, countdown_secs: u64) -> Timer {
        let target_secs = match mode {
            Mode::Pomodoro => POMODORO_WORK,
            Mode::Flowtime => 0,
            Mode::Countdown => countdown_secs.clamp(COUNTDOWN_MIN, COUNTDOWN_MAX),
        };
        Timer {
            mode,
            phase: Phase::Focus,
            status: Status::Idle,
            task_id: None,
            target_secs,
            elapsed_secs: 0,
            run_started_at: None,
            cycle_done: 0,
        }
    }

    pub fn for_state(state: &StateFile, mode: Mode) -> Timer {
        let mut timer = Self::for_mode(mode, state.settings.countdown_secs);
        timer.target_secs = ready_target(state, mode);
        timer
    }

    pub fn now_elapsed(&self, now: i64) -> u64 {
        match (self.status, self.run_started_at) {
            (Status::Running, Some(started)) => self
                .elapsed_secs
                .saturating_add(now.saturating_sub(started).max(0) as u64),
            _ => self.elapsed_secs,
        }
    }

    pub fn remaining(&self, now: i64) -> u64 {
        self.target_secs.saturating_sub(self.now_elapsed(now))
    }

    pub fn ring_fraction(&self, now: i64) -> f32 {
        if self.status == Status::Idle {
            return 0.0;
        }
        let elapsed = self.now_elapsed(now) as f32;
        if self.mode == Mode::Flowtime && self.phase == Phase::Focus {
            (elapsed / FLOW_RING as f32).min(1.0)
        } else if self.target_secs == 0 {
            0.0
        } else {
            (elapsed / self.target_secs as f32).min(1.0)
        }
    }

    pub fn break_due(&self, now: i64) -> bool {
        self.mode == Mode::Flowtime
            && self.phase == Phase::Focus
            && self.status != Status::Idle
            && self.now_elapsed(now) >= FLOW_BREAK_CUE
    }

    pub fn break_prompt_due(&self, now: i64) -> bool {
        self.status == Status::Running && self.break_due(now)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    WorkFinished,
    BreakOver,
    CountdownFinished,
}

fn ready_target(state: &StateFile, mode: Mode) -> u64 {
    match mode {
        Mode::Pomodoro => pomodoro_work_secs(state),
        Mode::Flowtime => 0,
        Mode::Countdown => state
            .settings
            .countdown_secs
            .clamp(COUNTDOWN_MIN, COUNTDOWN_MAX),
    }
}

/// Record focus time the timer did not measure, for a task the user worked
/// on without starting it. Counts toward today, the task, and sessions,
/// but never as a pomodoro.
pub fn log_manual(state: &mut StateFile, task_id: u64, mins: u32, now: i64) {
    let mode = state.settings.mode;
    credit_focus(state, Some(task_id), mins as u64 * 60, now, false, mode);
}

fn credit_focus(
    state: &mut StateFile,
    task_id: Option<u64>,
    secs: u64,
    ts: i64,
    count_pomodoro: bool,
    mode: Mode,
) {
    if secs == 0 {
        return;
    }
    let mut id = state.next_session_id.max(1);
    let Some(next_id) = (loop {
        if let Some(next) = id.checked_add(1) {
            if !state.sessions.iter().any(|session| session.id == id) {
                break Some(next);
            }
            id = next;
        } else {
            break None;
        }
    }) else {
        return;
    };
    let tags = task_id
        .and_then(|id| state.tasks.iter().find(|task| task.id == id))
        .map(|task| task.tags.clone())
        .unwrap_or_default();
    credit_day_log(&mut state.day_log, ts, secs);
    if let Some(id) = task_id {
        if let Some(task) = state.tasks.iter_mut().find(|t| t.id == id) {
            task.logged_secs = task.logged_secs.saturating_add(secs);
            if count_pomodoro {
                task.pomodoros = task.pomodoros.saturating_add(1);
            }
        }
    }
    state.next_session_id = next_id;
    state.sessions.push(FocusSession {
        id,
        day: today_key(ts),
        secs,
        task_id,
        tags,
        mode,
        counted_pomodoro: count_pomodoro,
        repeat_closed: false,
    });
}

fn reset_idle_focus(state: &mut StateFile, mode: Mode, cycle_done: u32) {
    state.timer = Timer::for_state(state, mode);
    state.timer.cycle_done = cycle_done;
}

pub fn start(state: &mut StateFile, selected_task: Option<u64>, now: i64) -> bool {
    match state.timer.status {
        Status::Paused => {
            state.timer.status = Status::Running;
            state.timer.run_started_at = Some(now);
            true
        }
        Status::Idle => {
            if state.timer.mode == Mode::Pomodoro && state.timer.phase == Phase::Break {
                refresh_idle_pomodoro(state);
                state.timer.status = Status::Running;
                state.timer.elapsed_secs = 0;
                state.timer.run_started_at = Some(now);
                return true;
            }
            let Some(id) = selected_task else {
                return false;
            };
            if !state.tasks.iter().any(|t| t.id == id && !t.done) {
                return false;
            }
            let mode = state.timer.mode;
            let target = ready_target(state, mode);
            let cycle_done = state.timer.cycle_done;
            let timer = &mut state.timer;
            timer.phase = Phase::Focus;
            timer.status = Status::Running;
            timer.task_id = Some(id);
            timer.target_secs = target;
            timer.elapsed_secs = 0;
            timer.run_started_at = Some(now);
            timer.cycle_done = cycle_done;
            true
        }
        Status::Running => false,
    }
}

pub fn pause(state: &mut StateFile, now: i64) -> bool {
    pause_at(state, now)
}

/// Pause the running timer as of `at`, folding only the time up to then so
/// idle minutes after `at` are never credited. A timestamp before the current
/// segment starts folds nothing.
pub fn pause_at(state: &mut StateFile, at: i64) -> bool {
    if state.timer.status != Status::Running {
        return false;
    }
    let started = state.timer.run_started_at.unwrap_or(at);
    let elapsed = state
        .timer
        .elapsed_secs
        .saturating_add(at.saturating_sub(started).max(0) as u64);
    state.timer.elapsed_secs = elapsed;
    state.timer.run_started_at = None;
    state.timer.status = Status::Paused;
    true
}

pub fn resume(state: &mut StateFile, now: i64) -> bool {
    if state.timer.status != Status::Paused {
        return false;
    }
    state.timer.status = Status::Running;
    state.timer.run_started_at = Some(now);
    true
}

pub fn stop(state: &mut StateFile, now: i64) -> bool {
    let idle_break = state.timer.status == Status::Idle
        && state.timer.mode == Mode::Pomodoro
        && state.timer.phase == Phase::Break;
    if state.timer.status == Status::Idle && !idle_break {
        return false;
    }
    let mode = state.timer.mode;
    let cycle_done = state.timer.cycle_done;
    if state.timer.phase == Phase::Break {
        let cycle = if cycle_done >= pomodoro_cycle(state) {
            0
        } else {
            cycle_done
        };
        reset_idle_focus(state, mode, cycle);
        return true;
    }
    let elapsed = state.timer.now_elapsed(now);
    let task_id = state.timer.task_id;
    credit_focus(state, task_id, elapsed, now, false, mode);
    reset_idle_focus(state, mode, cycle_done);
    true
}

pub fn take_break(state: &mut StateFile, now: i64) -> bool {
    if state.timer.mode != Mode::Flowtime
        || state.timer.phase != Phase::Focus
        || state.timer.status == Status::Idle
    {
        return false;
    }
    let elapsed = state.timer.now_elapsed(now);
    if elapsed < FLOW_BREAK_CUE {
        return false;
    }
    let task_id = state.timer.task_id;
    credit_focus(state, task_id, elapsed, now, false, Mode::Flowtime);
    let timer = &mut state.timer;
    timer.phase = Phase::Break;
    timer.status = Status::Running;
    timer.target_secs = FLOW_BREAK;
    timer.elapsed_secs = 0;
    timer.run_started_at = Some(now);
    true
}

pub fn set_mode(state: &mut StateFile, mode: Mode) -> bool {
    if state.timer.status != Status::Idle || state.settings.mode == mode {
        return false;
    }
    state.settings.mode = mode;
    state.timer = Timer::for_state(state, mode);
    true
}

pub fn step_countdown(state: &mut StateFile, dir: i32) -> bool {
    if state.timer.status != Status::Idle || state.timer.mode != Mode::Countdown {
        return false;
    }
    let current = state.settings.countdown_secs as i64;
    let next = (current + dir as i64 * COUNTDOWN_STEP as i64)
        .clamp(COUNTDOWN_MIN as i64, COUNTDOWN_MAX as i64) as u64;
    if next == state.settings.countdown_secs {
        return false;
    }
    state.settings.countdown_secs = next;
    state.timer.target_secs = next;
    true
}

pub fn advance(state: &mut StateFile, now: i64) -> Vec<Notice> {
    let mut notices = Vec::new();
    let mut steps = 0usize;
    // Catch-up resolves phases in order at their exact completion timestamps,
    // so focus is credited to the local day the session actually ended.
    while state.timer.status == Status::Running {
        let mode = state.timer.mode;
        let phase = state.timer.phase;
        if mode == Mode::Flowtime && phase == Phase::Focus {
            break;
        }
        let started = state.timer.run_started_at.unwrap_or(now);
        let remaining_at_start = state
            .timer
            .target_secs
            .saturating_sub(state.timer.elapsed_secs);
        let completion_ts = started.saturating_add(remaining_at_start.min(i64::MAX as u64) as i64);
        if now < completion_ts {
            break;
        }
        if steps >= ADVANCE_CAP {
            let cycle = state.timer.cycle_done;
            state.timer = Timer::for_state(state, mode);
            state.timer.cycle_done = cycle;
            break;
        }
        steps += 1;
        match phase {
            Phase::Focus => match mode {
                Mode::Pomodoro => {
                    let secs = state.timer.target_secs;
                    let task_id = state.timer.task_id;
                    credit_focus(state, task_id, secs, completion_ts, true, mode);
                    state.timer.task_id = state
                        .timer
                        .task_id
                        .filter(|id| state.tasks.iter().any(|t| t.id == *id));
                    let cycle = (state.timer.cycle_done + 1).min(pomodoro_cycle(state));
                    let break_secs = if cycle == pomodoro_cycle(state) {
                        pomodoro_long_break_secs(state)
                    } else {
                        pomodoro_short_break_secs(state)
                    };
                    let auto_start = state.settings.auto_start_breaks;
                    let timer = &mut state.timer;
                    timer.phase = Phase::Break;
                    timer.status = if auto_start {
                        Status::Running
                    } else {
                        Status::Idle
                    };
                    timer.target_secs = break_secs;
                    timer.elapsed_secs = 0;
                    timer.run_started_at = auto_start.then_some(completion_ts);
                    timer.cycle_done = cycle;
                    notices.push(Notice::WorkFinished);
                }
                Mode::Countdown => {
                    let secs = state.timer.target_secs;
                    let task_id = state.timer.task_id;
                    credit_focus(state, task_id, secs, completion_ts, false, mode);
                    let target = if secs == 0 {
                        ready_target(state, Mode::Countdown)
                    } else {
                        secs
                    };
                    let timer = &mut state.timer;
                    timer.phase = Phase::Focus;
                    timer.status = Status::Idle;
                    timer.task_id = None;
                    timer.target_secs = target;
                    timer.elapsed_secs = 0;
                    timer.run_started_at = None;
                    notices.push(Notice::CountdownFinished);
                }
                Mode::Flowtime => break,
            },
            Phase::Break => {
                let cycle = if state.timer.cycle_done >= pomodoro_cycle(state) {
                    0
                } else {
                    state.timer.cycle_done
                };
                let next_task = state.timer.task_id.filter(|id| {
                    mode == Mode::Pomodoro
                        && state.settings.auto_start_focus
                        && state.tasks.iter().any(|task| task.id == *id && !task.done)
                });
                reset_idle_focus(state, mode, cycle);
                if let Some(task_id) = next_task {
                    let target = pomodoro_work_secs(state);
                    let timer = &mut state.timer;
                    timer.phase = Phase::Focus;
                    timer.status = Status::Running;
                    timer.task_id = Some(task_id);
                    timer.target_secs = target;
                    timer.elapsed_secs = 0;
                    timer.run_started_at = Some(completion_ts);
                }
                notices.push(Notice::BreakOver);
            }
        }
    }
    notices
}

pub fn fmt_clock(secs: u64) -> String {
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

pub fn fmt_total(secs: u64) -> String {
    match secs {
        0 => "0m".to_owned(),
        1..=59 => "<1m".to_owned(),
        _ => {
            let mins = secs / 60;
            if mins < 60 {
                format!("{mins}m")
            } else {
                format!("{}h {:02}m", mins / 60, mins % 60)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{today_key, FocusSession, StateFile, Task};
    use chrono::{Local, TimeZone};

    const T0: i64 = 1_700_000_000;

    fn local_ts(y: i32, m: u32, d: u32, h: u32, min: u32, s: u32) -> i64 {
        Local
            .with_ymd_and_hms(y, m, d, h, min, s)
            .earliest()
            .expect("valid local time")
            .timestamp()
    }

    fn task(id: u64, title: &str) -> Task {
        Task {
            id,
            title: title.to_owned(),
            done: false,
            created_at: T0,
            logged_secs: 0,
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
        }
    }

    fn state_with_task() -> StateFile {
        let mut s = StateFile::default();
        s.tasks.push(task(1, "Write spec"));
        s.next_id = 2;
        s
    }

    fn total_logged(s: &StateFile) -> u64 {
        s.day_log.values().sum()
    }

    #[test]
    fn start_requires_selected_open_task() {
        let mut s = state_with_task();
        s.tasks.push(Task {
            done: true,
            ..task(2, "Already finished")
        });
        assert!(!start(&mut s, None, T0));
        assert!(!start(&mut s, Some(99), T0));
        assert!(!start(&mut s, Some(2), T0));
        assert_eq!(s.timer.status, Status::Idle);

        assert!(start(&mut s, Some(1), T0));
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.task_id, Some(1));
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(s.timer.run_started_at, Some(T0));
        assert_eq!(s.timer.now_elapsed(T0 + 7), 7);
        assert_eq!(s.timer.remaining(T0 + 7), POMODORO_WORK - 7);
    }

    #[test]
    fn pause_and_resume_fold_elapsed() {
        let mut s = state_with_task();
        assert!(!pause(&mut s, T0));
        assert!(!resume(&mut s, T0));
        assert!(start(&mut s, Some(1), T0));
        assert_eq!(s.timer.now_elapsed(T0 + 100), 100);
        assert!(pause(&mut s, T0 + 100));
        assert_eq!(s.timer.status, Status::Paused);
        assert_eq!(s.timer.elapsed_secs, 100);
        assert_eq!(s.timer.run_started_at, None);
        assert_eq!(s.timer.now_elapsed(T0 + 500), 100);
        assert_eq!(s.timer.remaining(T0 + 500), POMODORO_WORK - 100);
        assert!(s.timer.ring_fraction(T0 + 500) > 0.0);
        assert!(!pause(&mut s, T0 + 150));

        assert!(resume(&mut s, T0 + 500));
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.run_started_at, Some(T0 + 500));
        assert_eq!(s.timer.now_elapsed(T0 + 540), 140);
        assert_eq!(s.timer.remaining(T0 + 540), POMODORO_WORK - 140);
        assert!(!resume(&mut s, T0 + 541));

        // start() on a paused timer resumes it and ignores the task argument.
        assert!(pause(&mut s, T0 + 540));
        assert!(s.timer.elapsed_secs >= 140);
        let folded = s.timer.elapsed_secs;
        assert!(start(&mut s, None, T0 + 600));
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.task_id, Some(1));
        assert_eq!(s.timer.elapsed_secs, folded);
        assert_eq!(s.timer.run_started_at, Some(T0 + 600));
    }

    #[test]
    fn stop_logs_partial_focus_and_resets() {
        let mut s = state_with_task();
        assert!(!stop(&mut s, T0));
        assert!(start(&mut s, Some(1), T0));
        assert!(stop(&mut s, T0 + 95));
        assert_eq!(s.tasks[0].logged_secs, 95);
        assert_eq!(s.tasks[0].pomodoros, 0);
        assert_eq!(s.day_log.get(&today_key(T0 + 95)).copied(), Some(95));
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(s.timer.elapsed_secs, 0);
        assert_eq!(s.timer.run_started_at, None);
        assert!(!stop(&mut s, T0 + 200));

        // Stopping while paused still logs the folded time.
        assert!(start(&mut s, Some(1), T0 + 300));
        assert!(pause(&mut s, T0 + 310));
        assert!(stop(&mut s, T0 + 900));
        assert_eq!(s.tasks[0].logged_secs, 105);
        assert_eq!(total_logged(&s), 105);

        // Zero elapsed logs nothing but still returns to Idle.
        assert!(start(&mut s, Some(1), T0 + 1000));
        assert!(stop(&mut s, T0 + 1000));
        assert_eq!(s.tasks[0].logged_secs, 105);
        assert_eq!(total_logged(&s), 105);
        assert_eq!(s.timer.status, Status::Idle);
    }

    #[test]
    fn stop_records_session_with_tags_snapshot_and_paused_or_zero_stops() {
        let mut s = state_with_task();
        s.tasks[0].tags = vec!["work".into(), "deep".into()];
        assert!(start(&mut s, Some(1), T0));
        assert!(stop(&mut s, T0 + 95));
        assert_eq!(
            s.sessions,
            vec![FocusSession {
                day: today_key(T0 + 95),
                secs: 95,
                task_id: Some(1),
                tags: vec!["work".into(), "deep".into()],
                mode: Mode::Pomodoro,
                id: 1,
                counted_pomodoro: false,
                repeat_closed: false,
            }]
        );

        // Later tag edits do not rewrite recorded history.
        s.tasks[0].tags = vec!["changed".into()];
        assert_eq!(
            s.sessions[0].tags,
            vec!["work".to_owned(), "deep".to_owned()]
        );

        assert!(start(&mut s, Some(1), T0 + 200));
        assert!(pause(&mut s, T0 + 230));
        assert!(stop(&mut s, T0 + 900));
        assert_eq!(
            s.sessions.last(),
            Some(&FocusSession {
                day: today_key(T0 + 900),
                secs: 30,
                task_id: Some(1),
                tags: vec!["changed".into()],
                mode: Mode::Pomodoro,
                id: 2,
                counted_pomodoro: false,
                repeat_closed: false,
            })
        );

        assert!(start(&mut s, Some(1), T0 + 1000));
        assert!(stop(&mut s, T0 + 1000));
        assert_eq!(s.sessions.len(), 2);
        assert_eq!(s.day_log.values().sum::<u64>(), 95 + 30);
    }

    #[test]
    fn pomodoro_completion_records_work_session_and_breaks_add_none() {
        let mut s = state_with_task();
        s.tasks[0].tags = vec!["work".into()];
        assert!(start(&mut s, Some(1), T0));
        let work_end = T0 + POMODORO_WORK as i64;
        assert_eq!(advance(&mut s, work_end), vec![Notice::WorkFinished]);
        assert_eq!(
            s.sessions,
            vec![FocusSession {
                day: today_key(work_end),
                secs: POMODORO_WORK,
                task_id: Some(1),
                tags: vec!["work".into()],
                mode: Mode::Pomodoro,
                id: 1,
                counted_pomodoro: true,
                repeat_closed: false,
            }]
        );
        let break_end = work_end + POMODORO_SHORT_BREAK as i64;
        assert_eq!(advance(&mut s, break_end), vec![Notice::BreakOver]);
        assert_eq!(s.sessions.len(), 1);

        assert!(start(&mut s, Some(1), break_end));
        let work_end2 = break_end + POMODORO_WORK as i64;
        assert_eq!(advance(&mut s, work_end2), vec![Notice::WorkFinished]);
        assert_eq!(s.sessions.len(), 2);
        // Stopping while on a break leaves history untouched.
        assert!(stop(&mut s, work_end2 + 60));
        assert_eq!(s.sessions.len(), 2);
    }

    #[test]
    fn countdown_stop_and_completion_record_countdown_sessions() {
        let mut s = state_with_task();
        s.tasks[0].tags = vec!["work".into()];
        assert!(set_mode(&mut s, Mode::Countdown));
        assert!(start(&mut s, Some(1), T0));
        assert!(stop(&mut s, T0 + 100));
        assert_eq!(
            s.sessions,
            vec![FocusSession {
                day: today_key(T0 + 100),
                secs: 100,
                task_id: Some(1),
                tags: vec!["work".into()],
                mode: Mode::Countdown,
                id: 1,
                counted_pomodoro: false,
                repeat_closed: false,
            }]
        );

        assert!(start(&mut s, Some(1), T0 + 200));
        let finish = T0 + 200 + COUNTDOWN_DEFAULT as i64;
        assert_eq!(
            advance(&mut s, finish + 500),
            vec![Notice::CountdownFinished]
        );
        assert_eq!(
            s.sessions.last(),
            Some(&FocusSession {
                day: today_key(finish),
                secs: COUNTDOWN_DEFAULT,
                task_id: Some(1),
                tags: vec!["work".into()],
                mode: Mode::Countdown,
                id: 2,
                counted_pomodoro: false,
                repeat_closed: false,
            })
        );
        assert_eq!(s.sessions.len(), 2);
    }

    #[test]
    fn flowtime_take_break_records_focus_session_and_break_end_adds_none() {
        let mut s = state_with_task();
        s.tasks[0].tags = vec!["work".into(), "deep".into()];
        assert!(set_mode(&mut s, Mode::Flowtime));
        assert!(start(&mut s, Some(1), T0));
        assert!(take_break(&mut s, T0 + 1600));
        assert_eq!(
            s.sessions,
            vec![FocusSession {
                day: today_key(T0 + 1600),
                secs: 1600,
                task_id: Some(1),
                tags: vec!["work".into(), "deep".into()],
                mode: Mode::Flowtime,
                id: 1,
                counted_pomodoro: false,
                repeat_closed: false,
            }]
        );
        assert!(!take_break(&mut s, T0 + 1700));
        let break_end = T0 + 1600 + FLOW_BREAK as i64;
        assert_eq!(advance(&mut s, break_end), vec![Notice::BreakOver]);
        assert_eq!(s.sessions.len(), 1);
    }

    #[test]
    fn stop_on_break_skips_log_and_resets_cycle_after_long_break() {
        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), T0));
        let notices = advance(&mut s, T0 + POMODORO_WORK as i64);
        assert_eq!(notices, vec![Notice::WorkFinished]);
        assert_eq!(s.timer.phase, Phase::Break);
        assert_eq!(s.timer.cycle_done, 1);

        assert!(stop(&mut s, T0 + 1600));
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.cycle_done, 1);
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(s.tasks[0].logged_secs, POMODORO_WORK);
        assert_eq!(total_logged(&s), POMODORO_WORK);

        let mut s = state_with_task();
        s.timer = Timer {
            mode: Mode::Pomodoro,
            phase: Phase::Break,
            status: Status::Running,
            task_id: Some(1),
            target_secs: POMODORO_LONG_BREAK,
            elapsed_secs: 0,
            run_started_at: Some(T0),
            cycle_done: POMODORO_CYCLE,
        };
        assert!(stop(&mut s, T0 + 60));
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.cycle_done, 0);
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(total_logged(&s), 0);
        assert_eq!(s.tasks[0].logged_secs, 0);
    }

    #[test]
    fn pomodoro_full_cycle_auto_starts_breaks() {
        let mut s = state_with_task();
        let breaks = [
            POMODORO_SHORT_BREAK,
            POMODORO_SHORT_BREAK,
            POMODORO_SHORT_BREAK,
            POMODORO_LONG_BREAK,
        ];
        let mut t = T0;
        for (i, &brk) in breaks.iter().enumerate() {
            assert!(start(&mut s, Some(1), t));
            assert_eq!(s.timer.phase, Phase::Focus);
            assert_eq!(s.timer.target_secs, POMODORO_WORK);
            assert_eq!(s.timer.remaining(t), POMODORO_WORK);
            assert_eq!(s.timer.ring_fraction(t), 0.0);
            assert_eq!(s.timer.remaining(t + 600), 900);
            assert!((s.timer.ring_fraction(t + 600) - 0.4).abs() < 1e-4);
            assert_eq!(fmt_clock(s.timer.remaining(t + 600)), "15:00");

            assert!(advance(&mut s, t + POMODORO_WORK as i64 - 1).is_empty());
            assert_eq!(s.timer.status, Status::Running);

            let work_end = t + POMODORO_WORK as i64;
            let notices = advance(&mut s, work_end);
            assert_eq!(notices, vec![Notice::WorkFinished]);
            assert_eq!(s.timer.phase, Phase::Break);
            assert_eq!(s.timer.status, Status::Running);
            assert_eq!(s.timer.target_secs, brk);
            assert_eq!(s.timer.elapsed_secs, 0);
            assert_eq!(s.timer.run_started_at, Some(work_end));
            assert_eq!(s.timer.task_id, Some(1));
            assert_eq!(s.timer.cycle_done as usize, i + 1);
            assert_eq!(s.timer.remaining(work_end), brk);
            assert_eq!(s.timer.remaining(work_end + 30), brk - 30);
            assert_eq!(s.tasks[0].pomodoros as usize, i + 1);

            let break_end = work_end + brk as i64;
            assert!(advance(&mut s, break_end - 1).is_empty());
            assert_eq!(s.timer.phase, Phase::Break);
            let notices = advance(&mut s, break_end);
            assert_eq!(notices, vec![Notice::BreakOver]);
            assert_eq!(s.timer.status, Status::Idle);
            assert_eq!(s.timer.phase, Phase::Focus);
            assert_eq!(s.timer.target_secs, POMODORO_WORK);
            assert_eq!(s.timer.task_id, None);
            assert_eq!(s.timer.remaining(0), POMODORO_WORK);
            let expected_cycle = if i == 3 { 0 } else { (i + 1) as u32 };
            assert_eq!(s.timer.cycle_done, expected_cycle);
            t = break_end;
        }
        assert_eq!(s.tasks[0].pomodoros, 4);
        assert_eq!(s.tasks[0].logged_secs, 4 * POMODORO_WORK);
        assert_eq!(total_logged(&s), 4 * POMODORO_WORK);
        // The cycle may cross local midnight depending on the timezone the
        // test runs in, splitting the credit across two days.
        assert!((1..=2).contains(&s.day_log.len()));
        assert_eq!(s.day_log.values().sum::<u64>(), 4 * POMODORO_WORK);
        assert_eq!(s.sessions.len(), 4);
        assert!(s.sessions.iter().all(|session| {
            session.mode == Mode::Pomodoro
                && session.secs == POMODORO_WORK
                && session.task_id == Some(1)
        }));
    }

    #[test]
    fn countdown_finishes_and_early_stop_logs_partial() {
        let mut s = state_with_task();
        assert!(set_mode(&mut s, Mode::Countdown));
        assert_eq!(s.timer.mode, Mode::Countdown);
        assert_eq!(s.timer.target_secs, COUNTDOWN_DEFAULT);

        assert!(start(&mut s, Some(1), T0));
        assert_eq!(s.timer.remaining(T0 + 100), COUNTDOWN_DEFAULT - 100);
        assert_eq!(fmt_clock(s.timer.remaining(T0 + 100)), "23:20");
        assert!(stop(&mut s, T0 + 100));
        assert_eq!(s.tasks[0].logged_secs, 100);
        assert_eq!(s.tasks[0].pomodoros, 0);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.target_secs, COUNTDOWN_DEFAULT);

        assert!(start(&mut s, Some(1), T0 + 200));
        let finish = T0 + 200 + COUNTDOWN_DEFAULT as i64;
        let notices = advance(&mut s, finish + 500);
        assert_eq!(notices, vec![Notice::CountdownFinished]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.target_secs, COUNTDOWN_DEFAULT);
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.elapsed_secs, 0);
        assert_eq!(s.timer.run_started_at, None);
        assert_eq!(s.tasks[0].logged_secs, 100 + COUNTDOWN_DEFAULT);
        assert_eq!(s.tasks[0].pomodoros, 0);
        assert_eq!(total_logged(&s), 100 + COUNTDOWN_DEFAULT);
        assert_eq!(s.sessions.len(), 2);
        assert_eq!(s.sessions[0].secs, 100);
        assert_eq!(s.sessions[1].secs, COUNTDOWN_DEFAULT);
        assert!(s
            .sessions
            .iter()
            .all(|session| session.mode == Mode::Countdown));
    }

    #[test]
    fn flowtime_cue_take_break_and_break_end() {
        let mut s = state_with_task();
        assert!(!take_break(&mut s, T0));
        assert!(set_mode(&mut s, Mode::Flowtime));
        assert_eq!(s.timer.mode, Mode::Flowtime);
        assert_eq!(s.timer.target_secs, 0);

        assert!(start(&mut s, Some(1), T0));
        assert_eq!(s.timer.remaining(T0 + 100), 0);
        assert_eq!(s.timer.ring_fraction(T0), 0.0);
        assert!((s.timer.ring_fraction(T0 + 1800) - 0.5).abs() < 1e-4);
        assert_eq!(s.timer.ring_fraction(T0 + 7200), 1.0);
        assert_eq!(fmt_clock(s.timer.now_elapsed(T0 + 3725)), "1:02:05");

        assert!(!s.timer.break_due(T0 + FLOW_BREAK_CUE as i64 - 1));
        assert!(s.timer.break_due(T0 + FLOW_BREAK_CUE as i64));

        // Flowtime focus never completes naturally.
        assert!(advance(&mut s, T0 + 100_000).is_empty());
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.phase, Phase::Focus);

        assert!(!take_break(&mut s, T0 + FLOW_BREAK_CUE as i64 - 1));
        assert_eq!(s.timer.phase, Phase::Focus);
        assert!(take_break(&mut s, T0 + 1600));
        assert_eq!(s.timer.phase, Phase::Break);
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.target_secs, FLOW_BREAK);
        assert_eq!(s.timer.elapsed_secs, 0);
        assert_eq!(s.timer.run_started_at, Some(T0 + 1600));
        assert_eq!(s.tasks[0].logged_secs, 1600);
        assert_eq!(s.tasks[0].pomodoros, 0);
        assert_eq!(total_logged(&s), 1600);
        assert!(!s.timer.break_due(T0 + 1600));
        assert!(!take_break(&mut s, T0 + 1700));

        let break_end = T0 + 1600 + FLOW_BREAK as i64;
        assert!(advance(&mut s, break_end - 1).is_empty());
        let notices = advance(&mut s, break_end);
        assert_eq!(notices, vec![Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.mode, Mode::Flowtime);
        assert_eq!(s.timer.target_secs, 0);
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.now_elapsed(break_end + 50_000), 0);
        assert_eq!(s.sessions.len(), 1);
        assert_eq!(s.sessions[0].mode, Mode::Flowtime);
        assert_eq!(s.sessions[0].secs, 1600);
    }

    #[test]
    fn break_prompt_due_only_while_running_flowtime_focus_at_cue() {
        let mut s = state_with_task();
        assert!(!s.timer.break_prompt_due(T0));
        assert!(set_mode(&mut s, Mode::Flowtime));
        assert!(start(&mut s, Some(1), T0));
        assert!(!s.timer.break_prompt_due(T0 + FLOW_BREAK_CUE as i64 - 1));
        assert!(s.timer.break_prompt_due(T0 + FLOW_BREAK_CUE as i64));

        assert!(pause(&mut s, T0 + FLOW_BREAK_CUE as i64 + 10));
        assert!(!s.timer.break_prompt_due(T0 + FLOW_BREAK_CUE as i64));
        assert!(!s.timer.break_prompt_due(T0 + FLOW_BREAK_CUE as i64 + 20));

        assert!(resume(&mut s, T0 + FLOW_BREAK_CUE as i64 + 30));
        assert!(s.timer.break_prompt_due(T0 + FLOW_BREAK_CUE as i64 + 40));
        assert!(take_break(&mut s, T0 + FLOW_BREAK_CUE as i64 + 50));
        assert!(!s.timer.break_prompt_due(T0 + FLOW_BREAK_CUE as i64 + 60));
    }

    #[test]
    fn countdown_step_clamps_and_requires_idle_countdown() {
        let mut s = state_with_task();
        assert!(!step_countdown(&mut s, 1));

        assert!(set_mode(&mut s, Mode::Countdown));
        assert_eq!(s.settings.countdown_secs, COUNTDOWN_DEFAULT);
        assert_eq!(s.timer.target_secs, COUNTDOWN_DEFAULT);
        assert!(step_countdown(&mut s, 1));
        assert_eq!(s.settings.countdown_secs, 1800);
        assert_eq!(s.timer.target_secs, 1800);
        assert!(step_countdown(&mut s, -1));
        assert_eq!(s.settings.countdown_secs, 1500);

        for _ in 0..20 {
            step_countdown(&mut s, -1);
        }
        assert_eq!(s.settings.countdown_secs, COUNTDOWN_MIN);
        assert_eq!(s.timer.target_secs, COUNTDOWN_MIN);
        assert!(!step_countdown(&mut s, -1));
        assert_eq!(s.settings.countdown_secs, COUNTDOWN_MIN);

        for _ in 0..60 {
            step_countdown(&mut s, 1);
        }
        assert_eq!(s.settings.countdown_secs, COUNTDOWN_MAX);
        assert_eq!(s.timer.target_secs, COUNTDOWN_MAX);
        assert!(!step_countdown(&mut s, 1));

        assert!(start(&mut s, Some(1), T0));
        assert!(!step_countdown(&mut s, -1));
        assert_eq!(s.settings.countdown_secs, COUNTDOWN_MAX);

        assert!(pause(&mut s, T0 + 10));
        assert!(!step_countdown(&mut s, -1));
        assert_eq!(s.settings.countdown_secs, COUNTDOWN_MAX);

        assert_eq!(
            Timer::for_mode(Mode::Countdown, 50).target_secs,
            COUNTDOWN_MIN
        );
        assert_eq!(
            Timer::for_mode(Mode::Countdown, 999_999).target_secs,
            COUNTDOWN_MAX
        );
    }

    #[test]
    fn custom_pomodoro_settings_drive_targets_cycle_and_break_lengths() {
        let mut s = state_with_task();
        s.settings.pomodoro_work_mins = 30;
        s.settings.pomodoro_short_break_mins = 2;
        s.settings.pomodoro_long_break_mins = 10;
        s.settings.pomodoro_cycle = 2;
        assert!(refresh_idle_pomodoro(&mut s));
        assert_eq!(s.timer.target_secs, 1800);

        assert!(start(&mut s, Some(1), T0));
        let first_end = T0 + 1800;
        assert_eq!(advance(&mut s, first_end), vec![Notice::WorkFinished]);
        assert_eq!(s.timer.phase, Phase::Break);
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.target_secs, 120);
        assert_eq!(s.timer.cycle_done, 1);
        assert_eq!(s.timer.run_started_at, Some(first_end));
        assert_eq!(s.sessions.last().unwrap().secs, 1800);

        let short_end = first_end + 120;
        assert_eq!(advance(&mut s, short_end), vec![Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.target_secs, 1800);
        assert_eq!(s.timer.cycle_done, 1);

        assert!(start(&mut s, Some(1), short_end + 5));
        let second_end = short_end + 5 + 1800;
        assert_eq!(advance(&mut s, second_end), vec![Notice::WorkFinished]);
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.target_secs, 600);
        assert_eq!(s.timer.cycle_done, 2);
        let long_end = second_end + 600;
        assert_eq!(advance(&mut s, long_end), vec![Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.cycle_done, 0);
        assert_eq!(s.timer.target_secs, 1800);
    }

    #[test]
    fn manual_break_starts_from_idle_break_without_a_task_and_can_be_skipped() {
        let mut s = state_with_task();
        s.settings.auto_start_breaks = false;
        assert!(start(&mut s, Some(1), T0));
        let work_end = T0 + POMODORO_WORK as i64;
        assert_eq!(advance(&mut s, work_end), vec![Notice::WorkFinished]);
        assert_eq!(s.timer.phase, Phase::Break);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.target_secs, POMODORO_SHORT_BREAK);
        assert_eq!(s.timer.cycle_done, 1);

        assert!(start(&mut s, None, work_end + 10));
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.phase, Phase::Break);
        assert_eq!(s.timer.run_started_at, Some(work_end + 10));
        let break_end = work_end + 10 + POMODORO_SHORT_BREAK as i64;
        assert_eq!(advance(&mut s, break_end), vec![Notice::BreakOver]);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.cycle_done, 1);

        assert!(start(&mut s, Some(1), break_end + 5));
        let work_end2 = break_end + 5 + POMODORO_WORK as i64;
        assert_eq!(advance(&mut s, work_end2), vec![Notice::WorkFinished]);
        assert!(stop(&mut s, work_end2 + 1));
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.cycle_done, 2);
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
    }

    #[test]
    fn auto_start_focus_restarts_work_only_when_enabled_and_task_stays_open() {
        let mut s = state_with_task();
        s.settings.auto_start_focus = true;
        s.settings.pomodoro_cycle = 1;
        assert!(start(&mut s, Some(1), T0));
        let work_end = T0 + POMODORO_WORK as i64;
        assert_eq!(advance(&mut s, work_end), vec![Notice::WorkFinished]);
        assert_eq!(s.timer.target_secs, POMODORO_LONG_BREAK);
        let break_end = work_end + POMODORO_LONG_BREAK as i64;
        assert_eq!(advance(&mut s, break_end), vec![Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.task_id, Some(1));
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(s.timer.cycle_done, 0);
        assert_eq!(s.timer.run_started_at, Some(break_end));

        let second_end = break_end + POMODORO_WORK as i64;
        assert_eq!(advance(&mut s, second_end), vec![Notice::WorkFinished]);
        s.tasks[0].done = true;
        let second_break_end = second_end + POMODORO_LONG_BREAK as i64;
        assert_eq!(advance(&mut s, second_break_end), vec![Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.cycle_done, 0);
    }

    #[test]
    fn refresh_idle_pomodoro_updates_idle_break_length_only() {
        let mut s = state_with_task();
        s.settings.auto_start_breaks = false;
        assert!(start(&mut s, Some(1), T0));
        let work_end = T0 + POMODORO_WORK as i64;
        advance(&mut s, work_end);
        assert_eq!(s.timer.phase, Phase::Break);
        s.settings.pomodoro_short_break_mins = 9;
        assert!(refresh_idle_pomodoro(&mut s));
        assert_eq!(s.timer.target_secs, 9 * 60);
        s.settings.pomodoro_work_mins = 40;
        assert!(!refresh_idle_pomodoro(&mut s));
        assert_eq!(s.timer.target_secs, 9 * 60);

        s.settings.pomodoro_cycle = 1;
        s.timer.cycle_done = 1;
        s.settings.pomodoro_long_break_mins = 25;
        assert!(refresh_idle_pomodoro(&mut s));
        assert_eq!(s.timer.target_secs, 25 * 60);
    }

    #[test]
    fn set_mode_rejected_unless_idle() {
        let mut s = state_with_task();
        assert!(!set_mode(&mut s, Mode::Pomodoro));
        assert!(set_mode(&mut s, Mode::Flowtime));
        assert_eq!(s.settings.mode, Mode::Flowtime);
        assert_eq!(s.timer.mode, Mode::Flowtime);
        assert_eq!(s.timer.target_secs, 0);

        assert!(start(&mut s, Some(1), T0));
        assert!(!set_mode(&mut s, Mode::Countdown));
        assert!(!set_mode(&mut s, Mode::Flowtime));
        assert_eq!(s.settings.mode, Mode::Flowtime);
        assert_eq!(s.timer.mode, Mode::Flowtime);

        assert!(pause(&mut s, T0 + 10));
        assert!(!set_mode(&mut s, Mode::Pomodoro));
        assert_eq!(s.settings.mode, Mode::Flowtime);
        assert_eq!(s.timer.mode, Mode::Flowtime);
    }

    #[test]
    fn credit_focus_skips_credit_when_session_ids_are_exhausted() {
        let mut s = state_with_task();
        s.next_session_id = u64::MAX;
        s.day_log.insert("2026-12-19".to_owned(), 30);
        credit_focus(&mut s, Some(1), 60, T0, true, Mode::Pomodoro);
        assert!(s.sessions.is_empty());
        assert_eq!(s.tasks[0].logged_secs, 0);
        assert_eq!(s.tasks[0].pomodoros, 0);
        assert_eq!(s.day_log.get("2026-12-19"), Some(&30));
    }

    #[test]
    fn pause_at_folds_elapsed_up_to_the_clamped_timestamp() {
        let mut s = state_with_task();
        assert!(!pause_at(&mut s, T0));
        assert!(start(&mut s, Some(1), T0));
        assert!(pause_at(&mut s, T0 + 100));
        assert_eq!(s.timer.status, Status::Paused);
        assert_eq!(s.timer.elapsed_secs, 100);
        assert_eq!(s.timer.run_started_at, None);
        assert!(!pause_at(&mut s, T0 + 200));

        assert!(start(&mut s, None, T0 + 500));
        assert!(pause_at(&mut s, T0 + 440));
        assert_eq!(s.timer.elapsed_secs, 100);
        assert!(resume(&mut s, T0 + 600));
        assert!(pause_at(&mut s, T0 + 630));
        assert_eq!(s.timer.elapsed_secs, 130);
    }

    #[test]
    fn credit_focus_allocates_unique_session_ids_and_counts_only_completed_pomodoros() {
        let mut s = state_with_task();
        s.sessions.push(FocusSession {
            id: 1,
            day: "2026-12-19".into(),
            secs: 30,
            task_id: None,
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            counted_pomodoro: false,
            repeat_closed: false,
        });
        s.next_session_id = 1;
        assert!(start(&mut s, Some(1), T0));
        assert_eq!(
            advance(&mut s, T0 + POMODORO_WORK as i64),
            vec![Notice::WorkFinished]
        );
        assert_eq!(s.sessions.len(), 2);
        assert_eq!(s.sessions[1].id, 2);
        assert!(s.sessions[1].counted_pomodoro);
        assert_eq!(s.next_session_id, 3);
        assert_eq!(s.tasks[0].pomodoros, 1);

        assert!(stop(&mut s, T0 + POMODORO_WORK as i64 + 10));
        assert!(start(&mut s, Some(1), T0 + 10_000));
        assert!(stop(&mut s, T0 + 10_095));
        assert_eq!(s.sessions.len(), 3);
        assert_eq!(s.sessions[2].id, 3);
        assert!(!s.sessions[2].counted_pomodoro);

        log_manual(&mut s, 1, 10, T0 + 20_000);
        assert_eq!(s.sessions.len(), 4);
        assert_eq!(s.sessions[3].id, 4);
        assert!(!s.sessions[3].counted_pomodoro);
        assert_eq!(s.next_session_id, 5);
        assert_eq!(s.tasks[0].pomodoros, 1);
    }

    #[test]
    fn formats_clock_and_totals() {
        assert_eq!(fmt_clock(0), "00:00");
        assert_eq!(fmt_clock(59), "00:59");
        assert_eq!(fmt_clock(1500), "25:00");
        assert_eq!(fmt_clock(3599), "59:59");
        assert_eq!(fmt_clock(3600), "1:00:00");
        assert_eq!(fmt_clock(3725), "1:02:05");
        assert_eq!(fmt_clock(36000), "10:00:00");

        assert_eq!(fmt_total(0), "0m");
        assert_eq!(fmt_total(1), "<1m");
        assert_eq!(fmt_total(59), "<1m");
        assert_eq!(fmt_total(60), "1m");
        assert_eq!(fmt_total(1080), "18m");
        assert_eq!(fmt_total(3599), "59m");
        assert_eq!(fmt_total(3600), "1h 00m");
        assert_eq!(fmt_total(3900), "1h 05m");
        assert_eq!(fmt_total(7500), "2h 05m");
    }

    #[test]
    fn clock_backwards_clamps_elapsed() {
        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), T0));
        assert_eq!(s.timer.now_elapsed(T0 - 500), 0);
        assert_eq!(s.timer.remaining(T0 - 500), POMODORO_WORK);
        assert_eq!(s.timer.ring_fraction(T0 - 500), 0.0);
        assert!(pause(&mut s, T0 - 500));
        assert_eq!(s.timer.elapsed_secs, 0);
        assert_eq!(s.timer.status, Status::Paused);

        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), T0 + 10_000));
        assert!(advance(&mut s, T0).is_empty());
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(s.timer.now_elapsed(T0), 0);
    }

    #[test]
    fn catch_up_across_work_and_short_break() {
        let start_ts = local_ts(2026, 2, 10, 12, 0, 0);
        let work_end = local_ts(2026, 2, 10, 12, 25, 0);
        let break_end = local_ts(2026, 2, 10, 12, 30, 0);
        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), start_ts));

        let notices = advance(&mut s, break_end);
        assert_eq!(notices, vec![Notice::WorkFinished, Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(s.timer.cycle_done, 1);
        assert_eq!(total_logged(&s), POMODORO_WORK);
        assert_eq!(
            s.day_log.get(&today_key(work_end)).copied(),
            Some(POMODORO_WORK)
        );
        assert_eq!(s.tasks[0].logged_secs, POMODORO_WORK);
        assert_eq!(s.tasks[0].pomodoros, 1);
    }

    #[test]
    fn long_closure_ends_idle_and_counts_only_work() {
        let start_ts = local_ts(2026, 2, 10, 12, 0, 0);
        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), start_ts));

        let notices = advance(&mut s, start_ts + 3 * 3600 + 1800);
        assert_eq!(notices, vec![Notice::WorkFinished, Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(total_logged(&s), POMODORO_WORK);
        assert_eq!(s.tasks[0].logged_secs, POMODORO_WORK);
        assert_eq!(s.tasks[0].pomodoros, 1);
        assert_eq!(s.timer.now_elapsed(start_ts + 4 * 3600), 0);
    }

    #[test]
    fn missing_task_credits_only_day_log() {
        let mut s = StateFile {
            timer: Timer {
                mode: Mode::Pomodoro,
                phase: Phase::Focus,
                status: Status::Running,
                task_id: Some(999),
                target_secs: POMODORO_WORK,
                elapsed_secs: 0,
                run_started_at: Some(T0),
                cycle_done: 0,
            },
            ..StateFile::default()
        };
        let notices = advance(&mut s, T0 + POMODORO_WORK as i64);
        assert_eq!(notices, vec![Notice::WorkFinished]);
        assert_eq!(total_logged(&s), POMODORO_WORK);
        assert!(s.tasks.is_empty());
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.phase, Phase::Break);
        assert_eq!(s.timer.status, Status::Running);
        assert_eq!(
            s.sessions,
            vec![FocusSession {
                day: today_key(T0 + POMODORO_WORK as i64),
                secs: POMODORO_WORK,
                task_id: Some(999),
                tags: Vec::new(),
                mode: Mode::Pomodoro,
                id: 1,
                counted_pomodoro: true,
                repeat_closed: false,
            }]
        );
    }

    #[test]
    fn midnight_crossing_work_credits_completion_day() {
        let start_ts = local_ts(2026, 2, 10, 23, 50, 0);
        let completion = local_ts(2026, 2, 11, 0, 15, 0);
        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), start_ts));
        let notices = advance(&mut s, local_ts(2026, 2, 11, 0, 20, 0));
        assert_eq!(notices, vec![Notice::WorkFinished, Notice::BreakOver]);
        assert_eq!(s.day_log.get(&today_key(start_ts)), None);
        assert_eq!(
            s.day_log.get(&today_key(completion)).copied(),
            Some(POMODORO_WORK)
        );
        assert_eq!(total_logged(&s), POMODORO_WORK);
        assert_eq!(s.sessions.len(), 1);
        assert_eq!(s.sessions[0].day, today_key(completion));
    }

    #[test]
    fn absurd_clock_jump_ends_idle_without_hanging() {
        let mut s = state_with_task();
        assert!(start(&mut s, Some(1), T0));
        let notices = advance(&mut s, T0 + 10 * 365 * 24 * 3600);
        assert!(notices.len() <= ADVANCE_CAP);
        assert_eq!(notices, vec![Notice::WorkFinished, Notice::BreakOver]);
        assert_eq!(s.timer.status, Status::Idle);
        assert_eq!(s.timer.phase, Phase::Focus);
        assert_eq!(s.timer.task_id, None);
        assert_eq!(s.timer.target_secs, POMODORO_WORK);
        assert_eq!(s.timer.elapsed_secs, 0);
        assert_eq!(s.timer.run_started_at, None);
        assert_eq!(total_logged(&s), POMODORO_WORK);
        assert_eq!(s.sessions.len(), 1);
        assert_eq!(s.sessions[0].day, today_key(T0 + POMODORO_WORK as i64));
        assert_eq!(s.sessions[0].secs, POMODORO_WORK);
    }
}
