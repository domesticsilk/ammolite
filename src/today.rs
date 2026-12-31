use chrono::NaiveDate;

use crate::model::Task;
use crate::plan::{fmt_mins, parse_day_key};

pub const PROGRESS_BLOCKS: usize = 12;
pub const MAX_OVER_BLOCKS: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TodaySummary {
    /// Open, non-archived tasks due today.
    pub open_due: usize,
    /// Sum of `estimate_mins` over open, non-archived tasks due today.
    pub planned_mins: u32,
    /// Open due-today tasks with `None` or `Some(0)` estimate.
    pub unestimated: usize,
    /// Open, non-archived tasks due strictly before today.
    pub overdue: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgressBlocks {
    pub filled: usize,
    pub over: usize,
    pub over_secs: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskProgress {
    pub logged_secs: u64,
    pub estimate_mins: Option<u32>,
    pub blocks: Option<ProgressBlocks>,
    pub checklist: Option<(usize, usize)>,
}

fn is_open(task: &Task) -> bool {
    !task.archived && !task.done
}

fn is_due_on(task: &Task, date: NaiveDate) -> bool {
    task.due.as_deref().and_then(parse_day_key) == Some(date)
}

fn open_due_today(tasks: &[Task], today: NaiveDate) -> impl Iterator<Item = &Task> {
    tasks
        .iter()
        .filter(move |task| is_open(task) && is_due_on(task, today))
}

pub fn summarize(tasks: &[Task], today: NaiveDate) -> TodaySummary {
    let mut summary = TodaySummary::default();
    for task in tasks {
        if !is_open(task) {
            continue;
        }
        let Some(due) = task.due.as_deref().and_then(parse_day_key) else {
            continue;
        };
        if due == today {
            summary.open_due += 1;
            match task.estimate_mins {
                Some(mins) if mins > 0 => {
                    summary.planned_mins = summary.planned_mins.saturating_add(mins);
                }
                _ => summary.unestimated += 1,
            }
        } else if due < today {
            summary.overdue += 1;
        }
    }
    summary
}

pub fn summary_main_text(summary: TodaySummary) -> String {
    if summary.open_due == 0 {
        "Nothing due today".to_string()
    } else if summary.planned_mins > 0 {
        format!(
            "{} due today · {} planned",
            summary.open_due,
            fmt_mins(summary.planned_mins)
        )
    } else {
        format!("{} due today · no estimates", summary.open_due)
    }
}

pub fn summary_overdue_text(summary: TodaySummary) -> Option<String> {
    (summary.overdue > 0).then(|| format!("{} overdue", summary.overdue))
}

pub fn summary_access_label(summary: TodaySummary) -> String {
    let main = summary_main_text(summary);
    match summary_overdue_text(summary) {
        Some(overdue) => format!("{main}, {overdue}. Open plan for today."),
        None => format!("{main}. Open plan for today."),
    }
}

fn round_half_up_u128(num: u128, den: u128) -> u128 {
    (num + den / 2) / den
}

pub fn progress_blocks(logged_secs: u64, estimate_mins: u32) -> Option<ProgressBlocks> {
    if estimate_mins == 0 {
        return None;
    }
    let est_secs = u64::from(estimate_mins).saturating_mul(60);
    if logged_secs == 0 {
        return Some(ProgressBlocks {
            filled: 0,
            over: 0,
            over_secs: 0,
        });
    }
    let blocks = u128::from(PROGRESS_BLOCKS as u64);
    let den = u128::from(est_secs);
    if logged_secs <= est_secs {
        let filled =
            round_half_up_u128(u128::from(logged_secs) * blocks, den).clamp(1, blocks) as usize;
        Some(ProgressBlocks {
            filled,
            over: 0,
            over_secs: 0,
        })
    } else {
        let over_secs = logged_secs - est_secs;
        let max_over = u128::from(MAX_OVER_BLOCKS as u64);
        let over =
            round_half_up_u128(u128::from(over_secs) * blocks, den).clamp(1, max_over) as usize;
        Some(ProgressBlocks {
            filled: PROGRESS_BLOCKS,
            over,
            over_secs,
        })
    }
}

pub fn checklist_progress(task: &Task) -> Option<(usize, usize)> {
    if task.checklist.is_empty() {
        return None;
    }
    let done = task.checklist.iter().filter(|item| item.done).count();
    Some((done, task.checklist.len()))
}

pub fn task_progress(task: &Task) -> TaskProgress {
    let estimate_mins = task.estimate_mins.filter(|&m| m > 0);
    let blocks = estimate_mins.and_then(|est| progress_blocks(task.logged_secs, est));
    TaskProgress {
        logged_secs: task.logged_secs,
        estimate_mins,
        blocks,
        checklist: checklist_progress(task),
    }
}

pub fn fmt_logged(secs: u64) -> String {
    if secs == 0 {
        "0m".to_string()
    } else if secs < 60 {
        "<1m".to_string()
    } else {
        let mins = u32::try_from(secs / 60).unwrap_or(u32::MAX);
        fmt_mins(mins)
    }
}

pub fn progress_readout(progress: &TaskProgress) -> String {
    let logged = fmt_logged(progress.logged_secs);
    match progress.estimate_mins {
        Some(est) if est > 0 => format!("{logged} of {}", fmt_mins(est)),
        _ => logged,
    }
}

/// Returns the next open, non-archived task due today after `selected_id`
/// in Plan slice order (no wrap-around). If `selected_id` is not due today
/// (or is done/archived), returns the first open due-today task. Returns
/// `None` when `selected_id` is `None`.
pub fn up_next(tasks: &[Task], today: NaiveDate, selected_id: Option<u64>) -> Option<u64> {
    let selected = selected_id?;
    let mut iter = open_due_today(tasks, today);
    let first = iter.next()?;
    if first.id == selected {
        return iter.next().map(|t| t.id);
    }
    while let Some(task) = iter.next() {
        if task.id == selected {
            return iter.next().map(|t| t.id);
        }
    }
    Some(first.id)
}

/// Returns the first open, non-archived task due today when the timer is idle,
/// not break-ready, and the selected task is not itself due today.
pub fn idle_suggestion(
    tasks: &[Task],
    today: NaiveDate,
    selected_id: Option<u64>,
    timer_idle: bool,
    break_ready: bool,
) -> Option<u64> {
    if !timer_idle || break_ready {
        return None;
    }
    let mut due_today = open_due_today(tasks, today);
    let first = due_today.next()?;
    if selected_id.is_some_and(|id| id == first.id || due_today.any(|t| t.id == id)) {
        return None;
    }
    Some(first.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ChecklistItem;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn task(id: u64, due: Option<&str>, est: Option<u32>, logged_secs: u64) -> Task {
        Task {
            id,
            title: format!("Task {id}"),
            done: false,
            created_at: 0,
            logged_secs,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins: est,
            due: due.map(str::to_string),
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

    #[test]
    fn summarize_counts_open_due_and_overdue_only() {
        let today = d(2026, 4, 21);
        let mut done_today = task(4, Some("2026-04-21"), Some(60), 0);
        done_today.done = true;
        let mut arch_today = task(5, Some("2026-04-21"), Some(45), 0);
        arch_today.archived = true;
        let mut done_overdue = task(6, Some("2026-04-20"), Some(15), 0);
        done_overdue.done = true;

        let tasks = vec![
            task(1, Some("2026-04-21"), Some(30), 0),
            task(2, Some("2026-04-21"), Some(0), 0),
            task(3, Some("2026-04-21"), None, 0),
            done_today,
            arch_today,
            done_overdue,
            task(7, Some("2026-04-19"), Some(20), 0),
            task(8, Some("2026-04-22"), Some(90), 0),
            task(9, Some("bad-date"), Some(15), 0),
            task(10, None, Some(15), 0),
        ];

        assert_eq!(
            summarize(&tasks, today),
            TodaySummary {
                open_due: 3,
                planned_mins: 30,
                unestimated: 2,
                overdue: 1,
            }
        );
    }

    #[test]
    fn summary_copy_variants() {
        let empty = TodaySummary::default();
        assert_eq!(summary_main_text(empty), "Nothing due today");
        assert_eq!(summary_overdue_text(empty), None);
        assert_eq!(
            summary_access_label(empty),
            "Nothing due today. Open plan for today."
        );

        let no_est = TodaySummary {
            open_due: 2,
            planned_mins: 0,
            unestimated: 2,
            overdue: 1,
        };
        assert_eq!(summary_main_text(no_est), "2 due today · no estimates");
        assert_eq!(summary_overdue_text(no_est).as_deref(), Some("1 overdue"));
        assert_eq!(
            summary_access_label(no_est),
            "2 due today · no estimates, 1 overdue. Open plan for today."
        );

        let planned = TodaySummary {
            open_due: 3,
            planned_mins: 90,
            unestimated: 1,
            overdue: 0,
        };
        assert_eq!(
            summary_main_text(planned),
            format!("3 due today · {} planned", fmt_mins(90))
        );
    }

    #[test]
    fn progress_blocks_and_overage_math() {
        assert_eq!(progress_blocks(600, 0), None);
        assert_eq!(
            progress_blocks(0, 60),
            Some(ProgressBlocks {
                filled: 0,
                over: 0,
                over_secs: 0,
            })
        );
        // Tiny non-zero time renders at least one block.
        assert_eq!(progress_blocks(10, 60).unwrap().filled, 1);
        assert_eq!(progress_blocks(30 * 60, 60).unwrap().filled, 6);
        assert_eq!(
            progress_blocks(60 * 60, 60),
            Some(ProgressBlocks {
                filled: 12,
                over: 0,
                over_secs: 0,
            })
        );
        // 15m over on a 60m estimate -> 3 over blocks.
        assert_eq!(
            progress_blocks(75 * 60, 60),
            Some(ProgressBlocks {
                filled: 12,
                over: 3,
                over_secs: 15 * 60,
            })
        );
        // Large overage clamps to MAX_OVER_BLOCKS.
        assert_eq!(progress_blocks(300 * 60, 60).unwrap().over, MAX_OVER_BLOCKS);
    }

    #[test]
    fn task_progress_readout_and_checklist() {
        let mut t = task(1, Some("2026-04-21"), Some(90), 45 * 60);
        t.checklist = vec![
            ChecklistItem {
                text: "a".into(),
                done: true,
            },
            ChecklistItem {
                text: "b".into(),
                done: false,
            },
        ];
        let p = task_progress(&t);
        assert_eq!(p.checklist, Some((1, 2)));
        assert_eq!(
            progress_readout(&p),
            format!("{} of {}", fmt_mins(45), fmt_mins(90))
        );

        let unest = task(2, None, Some(0), 25);
        let pu = task_progress(&unest);
        assert_eq!(pu.estimate_mins, None);
        assert_eq!(pu.blocks, None);
        assert_eq!(pu.checklist, None);
        assert_eq!(progress_readout(&pu), "<1m");
        assert_eq!(fmt_logged(0), "0m");
    }

    #[test]
    fn up_next_ordering_and_edge_cases() {
        let today = d(2026, 4, 21);
        let mut done = task(2, Some("2026-04-21"), None, 0);
        done.done = true;
        let mut arch = task(4, Some("2026-04-21"), None, 0);
        arch.archived = true;
        let tasks = vec![
            task(10, Some("2026-04-22"), None, 0),
            task(1, Some("2026-04-21"), None, 0),
            done,
            task(3, Some("2026-04-21"), None, 0),
            arch,
            task(5, Some("2026-04-21"), None, 0),
        ];

        assert_eq!(up_next(&tasks, today, Some(1)), Some(3));
        assert_eq!(up_next(&tasks, today, Some(3)), Some(5));
        assert_eq!(up_next(&tasks, today, Some(5)), None);
        assert_eq!(up_next(&tasks, today, Some(10)), Some(1));
        assert_eq!(up_next(&tasks, today, Some(2)), Some(1));
        assert_eq!(up_next(&tasks, today, None), None);
    }

    #[test]
    fn idle_suggestion_gates_properly() {
        let today = d(2026, 4, 21);
        let mut done = task(1, Some("2026-04-21"), None, 0);
        done.done = true;
        let tasks = vec![done, task(2, Some("2026-04-21"), None, 0)];

        assert_eq!(idle_suggestion(&tasks, today, None, true, false), Some(2));
        assert_eq!(
            idle_suggestion(&tasks, today, Some(1), true, false),
            Some(2)
        );
        assert_eq!(
            idle_suggestion(&tasks, today, Some(99), true, false),
            Some(2)
        );
        assert_eq!(idle_suggestion(&tasks, today, Some(2), true, false), None);
        assert_eq!(idle_suggestion(&tasks, today, None, false, false), None);
        assert_eq!(idle_suggestion(&tasks, today, None, true, true), None);

        let future_only = vec![task(3, Some("2026-04-22"), None, 0)];
        assert_eq!(
            idle_suggestion(&future_only, today, None, true, false),
            None
        );

        let mixed = vec![
            task(3, Some("2026-04-22"), None, 0),
            task(4, None, None, 0),
            task(2, Some("2026-04-21"), None, 0),
            task(5, Some("2026-04-21"), None, 0),
        ];
        assert_eq!(
            idle_suggestion(&mixed, today, Some(3), true, false),
            Some(2)
        );
        assert_eq!(
            idle_suggestion(&mixed, today, Some(4), true, false),
            Some(2)
        );
        assert_eq!(idle_suggestion(&mixed, today, Some(2), true, false), None);
        assert_eq!(idle_suggestion(&mixed, today, Some(5), true, false), None);
        assert_eq!(idle_suggestion(&mixed, today, Some(3), false, false), None);
        assert_eq!(idle_suggestion(&mixed, today, Some(3), true, true), None);
    }
}
