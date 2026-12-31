use chrono::{Datelike, NaiveDate, Weekday};

use crate::model::Task;

const MAX_WEEK_OFFSET: i32 = 520;
const CAPACITY_BLOCKS: u64 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanTarget {
    Day(NaiveDate),
    Unscheduled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayPlan {
    pub date: NaiveDate,
    pub task_ids: Vec<u64>,
    pub load_mins: u32,
    pub without_estimate: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekPlan {
    pub monday: NaiveDate,
    pub days: [DayPlan; 7],
    pub overdue: Vec<u64>,
    pub unscheduled: Vec<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacity {
    pub filled: usize,
    pub over_blocks: usize,
    pub over_mins: u32,
}

fn add_days(date: NaiveDate, days: i32) -> Option<NaiveDate> {
    date.num_days_from_ce()
        .checked_add(days)
        .and_then(NaiveDate::from_num_days_from_ce_opt)
}

pub fn monday_of(date: NaiveDate) -> NaiveDate {
    let back = i32::try_from(date.weekday().num_days_from_monday()).unwrap_or(0);
    add_days(date, -back).unwrap_or(date)
}

pub fn week_monday(today: NaiveDate, offset_weeks: i32) -> NaiveDate {
    let base = monday_of(today);
    let clamped = offset_weeks.clamp(-MAX_WEEK_OFFSET, MAX_WEEK_OFFSET);
    let min = NaiveDate::from_ymd_opt(1970, 1, 1).unwrap_or(base);
    let max = NaiveDate::from_ymd_opt(9999, 12, 31).unwrap_or(base);
    add_days(base, clamped * 7)
        .filter(|d| (min..=max).contains(d))
        .unwrap_or(base)
}

pub fn day_key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn parse_day_key(text: &str) -> Option<NaiveDate> {
    if text.len() != 10 {
        return None;
    }
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
    if !(1970..=9999).contains(&date.year()) {
        return None;
    }
    // Reject non-canonical forms like single-digit month/day that chrono accepts.
    (day_key(date) == text).then_some(date)
}

pub fn target_due(target: PlanTarget) -> Option<String> {
    match target {
        PlanTarget::Day(date) => Some(day_key(date)),
        PlanTarget::Unscheduled => None,
    }
}

pub fn group_week(tasks: &[Task], monday: NaiveDate, today: NaiveDate) -> WeekPlan {
    let mut days: [DayPlan; 7] = std::array::from_fn(|i| {
        let offset = i32::try_from(i).unwrap_or(0);
        let date = add_days(monday, offset).unwrap_or(monday);
        DayPlan {
            date,
            task_ids: Vec::new(),
            load_mins: 0,
            without_estimate: 0,
        }
    });
    let mut unscheduled: Vec<u64> = Vec::new();
    let monday_ce = monday.num_days_from_ce();

    for task in tasks {
        if task.archived {
            continue;
        }
        match task.due.as_deref().and_then(parse_day_key) {
            Some(due) => {
                if let Some(offset) = due.num_days_from_ce().checked_sub(monday_ce) {
                    if (0..7).contains(&offset) {
                        let day = &mut days[offset as usize];
                        day.task_ids.push(task.id);
                        match task.estimate_mins {
                            Some(mins) => day.load_mins = day.load_mins.saturating_add(mins),
                            None => day.without_estimate += 1,
                        }
                    }
                }
            }
            None => {
                if !task.done {
                    unscheduled.push(task.id);
                }
            }
        }
    }

    let overdue = overdue_entries(tasks, today)
        .into_iter()
        .filter(|(due, _)| !matches!(due.num_days_from_ce().checked_sub(monday_ce), Some(0..=6)))
        .map(|(_, id)| id)
        .collect();

    WeekPlan {
        monday,
        days,
        overdue,
        unscheduled,
    }
}

fn overdue_entries(tasks: &[Task], today: NaiveDate) -> Vec<(NaiveDate, u64)> {
    let mut entries: Vec<(NaiveDate, u64)> = tasks
        .iter()
        .filter(|task| !task.archived && !task.done)
        .filter_map(|task| {
            let due = task.due.as_deref().and_then(parse_day_key)?;
            (due < today).then_some((due, task.id))
        })
        .collect();
    entries.sort_by_key(|(due, _)| *due);
    entries
}

pub fn overdue_ids(tasks: &[Task], today: NaiveDate) -> Vec<u64> {
    overdue_entries(tasks, today)
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn round_half_up_blocks(mins: u32, goal_mins: u32) -> usize {
    let num = u64::from(mins) * CAPACITY_BLOCKS;
    let goal = u64::from(goal_mins);
    let rounded = (num + goal / 2) / goal;
    rounded.clamp(1, CAPACITY_BLOCKS) as usize
}

pub fn capacity(load_mins: u32, goal_mins: u32) -> Option<Capacity> {
    if goal_mins == 0 {
        return None;
    }
    if load_mins == 0 {
        return Some(Capacity {
            filled: 0,
            over_blocks: 0,
            over_mins: 0,
        });
    }
    if load_mins <= goal_mins {
        return Some(Capacity {
            filled: round_half_up_blocks(load_mins, goal_mins),
            over_blocks: 0,
            over_mins: 0,
        });
    }
    let over_mins = load_mins - goal_mins;
    Some(Capacity {
        filled: CAPACITY_BLOCKS as usize,
        over_blocks: round_half_up_blocks(over_mins, goal_mins),
        over_mins,
    })
}

pub fn mini_capacity(load_mins: u32, goal_mins: u32) -> Option<(usize, usize)> {
    let cap = capacity(load_mins, goal_mins)?;
    let mini_filled = if load_mins == 0 {
        0
    } else {
        cap.filled.div_ceil(2)
    };
    let mini_over = if cap.over_mins == 0 {
        0
    } else {
        cap.over_blocks.div_ceil(2).clamp(1, 6)
    };
    Some((mini_filled, mini_over))
}

pub fn fmt_mins(mins: u32) -> String {
    let h = mins / 60;
    let m = mins % 60;
    match (h, m) {
        (0, _) => format!("{m}m"),
        (_, 0) => format!("{h}h"),
        _ => format!("{h}h {m}m"),
    }
}

pub fn weekday_name(date: NaiveDate) -> &'static str {
    match date.weekday() {
        Weekday::Mon => "Monday",
        Weekday::Tue => "Tuesday",
        Weekday::Wed => "Wednesday",
        Weekday::Thu => "Thursday",
        Weekday::Fri => "Friday",
        Weekday::Sat => "Saturday",
        Weekday::Sun => "Sunday",
    }
}

pub fn weekday_short(date: NaiveDate) -> &'static str {
    match date.weekday() {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}

pub fn weekday_two(date: NaiveDate) -> &'static str {
    match date.weekday() {
        Weekday::Mon => "Mo",
        Weekday::Tue => "Tu",
        Weekday::Wed => "We",
        Weekday::Thu => "Th",
        Weekday::Fri => "Fr",
        Weekday::Sat => "Sa",
        Weekday::Sun => "Su",
    }
}

pub fn short_label(date: NaiveDate, today: NaiveDate) -> String {
    let month = date.format("%b");
    let day = date.day();
    if date.year() != today.year() {
        format!("{month} {day}, {}", date.year())
    } else {
        format!("{month} {day}")
    }
}

pub fn range_label(monday: NaiveDate, today: NaiveDate) -> String {
    format!("Week of {}", short_label(monday, today))
}

pub fn day_label(date: NaiveDate, today: NaiveDate) -> String {
    format!("{}, {}", weekday_name(date), short_label(date, today))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn make_task(
        id: u64,
        due: Option<&str>,
        estimate_mins: Option<u32>,
        done: bool,
        archived: bool,
    ) -> Task {
        Task {
            id,
            title: format!("Task {id}"),
            done,
            created_at: 0,
            logged_secs: 0,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins,
            due: due.map(str::to_string),
            repeat: None,
            remind_mins: None,
            done_at: None,
            archived,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        }
    }

    #[test]
    fn monday_of_cases() {
        assert_eq!(monday_of(d(2026, 10, 26)), d(2026, 10, 26));
        assert_eq!(monday_of(d(2026, 10, 28)), d(2026, 10, 26));
        assert_eq!(monday_of(d(2026, 11, 1)), d(2026, 10, 26));
        assert_eq!(monday_of(d(2027, 1, 1)), d(2026, 12, 28));
    }

    #[test]
    fn week_monday_offsets_and_clamping() {
        let today = d(2026, 5, 6);
        assert_eq!(week_monday(today, 0), d(2026, 5, 4));
        assert_eq!(week_monday(today, -1), d(2026, 4, 27));
        assert_eq!(week_monday(today, 2), d(2026, 5, 18));

        let min_clamped = week_monday(today, i32::MIN);
        assert_eq!(min_clamped, week_monday(today, -520));
        let max_clamped = week_monday(today, i32::MAX);
        assert_eq!(max_clamped, week_monday(today, 520));

        assert_eq!(week_monday(d(9999, 12, 31), 520), d(9999, 12, 27));
        let early = d(1970, 1, 1);
        assert_eq!(week_monday(early, -520), monday_of(early));
    }

    #[test]
    fn parse_day_key_strictness() {
        assert_eq!(parse_day_key("2026-02-03"), Some(d(2026, 2, 3)));
        assert_eq!(parse_day_key("1970-01-01"), Some(d(1970, 1, 1)));
        assert_eq!(parse_day_key("9999-12-31"), Some(d(9999, 12, 31)));
        assert_eq!(parse_day_key("2026-2-03"), None);
        assert_eq!(parse_day_key("2026-02-30"), None);
        assert_eq!(parse_day_key("1969-12-31"), None);
        assert_eq!(parse_day_key(" 2026-02-03"), None);
        assert_eq!(parse_day_key("not-a-date"), None);
        assert_eq!(day_key(d(2026, 2, 3)), "2026-02-03");
        assert_eq!(
            target_due(PlanTarget::Day(d(2026, 2, 3))),
            Some("2026-02-03".to_string())
        );
        assert_eq!(target_due(PlanTarget::Unscheduled), None);
    }

    #[test]
    fn group_week_buckets_order_and_totals() {
        let monday = d(2026, 5, 4);
        let today = d(2026, 5, 6);
        let tasks = vec![
            make_task(1, Some("2026-05-04"), Some(30), false, false), // Mon (past in week)
            make_task(2, Some("2026-05-04"), None, true, false),      // Mon done in week
            make_task(3, Some("2026-05-04"), Some(15), false, true),  // archived
            make_task(4, Some("2026-05-02"), Some(20), false, false), // overdue
            make_task(5, Some("2026-04-30"), None, false, false),     // overdue earlier
            make_task(6, Some("2026-05-02"), None, false, false),     // overdue tie
            make_task(7, Some("2026-05-01"), None, true, false),      // done outside
            make_task(8, Some("2026-05-11"), Some(40), false, false), // future beyond week
            make_task(9, None, None, false, false),                   // unscheduled
            make_task(10, Some("garbage"), None, false, false),       // unscheduled garbage
            make_task(11, None, None, true, false),                   // done unscheduled
            make_task(12, Some("2026-05-10"), Some(60), false, false), // Sunday
            make_task(13, Some("2026-05-10"), Some(u32::MAX), false, false), // saturating load
        ];

        let plan = group_week(&tasks, monday, today);
        assert_eq!(plan.monday, monday);
        assert_eq!(plan.days[0].date, d(2026, 5, 4));
        assert_eq!(plan.days[0].task_ids, vec![1, 2]);
        assert_eq!(plan.days[0].load_mins, 30);
        assert_eq!(plan.days[0].without_estimate, 1);
        assert_eq!(plan.days[6].date, d(2026, 5, 10));
        assert_eq!(plan.days[6].task_ids, vec![12, 13]);
        assert_eq!(plan.days[6].load_mins, u32::MAX);
        assert_eq!(plan.days[6].without_estimate, 0);
        assert_eq!(plan.overdue, vec![5, 4, 6]);
        assert_eq!(plan.unscheduled, vec![9, 10]);
    }

    #[test]
    fn overdue_ids_filters_and_orders() {
        let today = d(2026, 5, 6);
        let tasks = vec![
            make_task(1, Some("2026-05-05"), None, false, false), // yesterday (in-week past day)
            make_task(2, Some("2026-05-02"), None, false, false), // earlier overdue
            make_task(3, Some("2026-04-30"), None, false, false), // earliest overdue
            make_task(4, Some("2026-05-02"), None, false, false), // tie with 2, later in slice
            make_task(5, Some("2026-05-01"), None, true, false),  // done excluded
            make_task(6, Some("2026-05-01"), None, false, true),  // archived excluded
            make_task(7, Some("2026-05-06"), None, false, false), // today excluded
            make_task(8, Some("2026-05-07"), None, false, false), // future excluded
            make_task(9, None, None, false, false),               // no due excluded
            make_task(10, Some("not-a-date"), None, false, false), // unparseable excluded
            make_task(11, Some("2026-5-1"), None, false, false),  // non-canonical excluded
        ];
        assert_eq!(overdue_ids(&tasks, today), vec![3, 2, 4, 1]);
        assert!(overdue_ids(&[], today).is_empty());
    }

    #[test]
    fn capacity_math() {
        assert_eq!(capacity(100, 0), None);
        assert_eq!(
            capacity(0, 240),
            Some(Capacity {
                filled: 0,
                over_blocks: 0,
                over_mins: 0,
            })
        );
        assert_eq!(capacity(210, 240).unwrap().filled, 11);
        assert_eq!(capacity(195, 240).unwrap().filled, 10);
        assert_eq!(capacity(90, 240).unwrap().filled, 5);
        assert_eq!(capacity(45, 240).unwrap().filled, 2);
        assert_eq!(capacity(5, 240).unwrap().filled, 1);
        assert_eq!(
            capacity(240, 240),
            Some(Capacity {
                filled: 12,
                over_blocks: 0,
                over_mins: 0,
            })
        );
        assert_eq!(
            capacity(270, 240),
            Some(Capacity {
                filled: 12,
                over_blocks: 2,
                over_mins: 30,
            })
        );
        assert_eq!(capacity(10_000, 240).unwrap().over_blocks, 12);
    }

    #[test]
    fn mini_capacity_math() {
        assert_eq!(mini_capacity(100, 0), None);
        assert_eq!(mini_capacity(0, 240), Some((0, 0)));
        assert_eq!(mini_capacity(120, 240), Some((3, 0)));
        assert_eq!(mini_capacity(5, 240), Some((1, 0)));
        assert_eq!(mini_capacity(270, 240), Some((6, 1)));
        assert_eq!(mini_capacity(10_000, 240), Some((6, 6)));
    }

    #[test]
    fn formatting_and_labels() {
        assert_eq!(fmt_mins(0), "0m");
        assert_eq!(fmt_mins(45), "45m");
        assert_eq!(fmt_mins(60), "1h");
        assert_eq!(fmt_mins(195), "3h 15m");
        assert_eq!(fmt_mins(240), "4h");

        let today = d(2026, 12, 30);
        assert_eq!(range_label(d(2026, 12, 28), today), "Week of Dec 28");
        assert_eq!(range_label(d(2025, 12, 29), today), "Week of Dec 29, 2025");
        assert_eq!(day_label(d(2026, 12, 31), today), "Thursday, Dec 31");
        assert_eq!(day_label(d(2027, 1, 1), today), "Friday, Jan 1, 2027");
        assert_eq!(short_label(d(2026, 12, 31), today), "Dec 31");
        assert_eq!(short_label(d(2027, 1, 1), today), "Jan 1, 2027");

        let week = [
            (d(2026, 10, 26), "Monday", "Mon", "Mo"),
            (d(2026, 10, 27), "Tuesday", "Tue", "Tu"),
            (d(2026, 10, 28), "Wednesday", "Wed", "We"),
            (d(2026, 10, 29), "Thursday", "Thu", "Th"),
            (d(2026, 10, 30), "Friday", "Fri", "Fr"),
            (d(2026, 10, 31), "Saturday", "Sat", "Sa"),
            (d(2026, 11, 1), "Sunday", "Sun", "Su"),
        ];
        for (date, full, short, two) in week {
            assert_eq!(weekday_name(date), full);
            assert_eq!(weekday_short(date), short);
            assert_eq!(weekday_two(date), two);
        }
    }
}
