use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, Utc};

use crate::model::{Repeat, Task};

pub const ARCHIVE_AFTER_SECS: i64 = 30 * 86_400;

pub fn local_date(now: i64) -> NaiveDate {
    DateTime::<Utc>::from_timestamp(now, 0)
        .map(|dt| dt.with_timezone(&Local).date_naive())
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid fallback date"))
}

pub fn local_minutes(now: i64) -> u16 {
    DateTime::<Utc>::from_timestamp(now, 0)
        .map(|dt| {
            let local = dt.with_timezone(&Local).time();
            (local.format("%H").to_string().parse::<u16>().unwrap_or(0)) * 60
                + local.format("%M").to_string().parse::<u16>().unwrap_or(0)
        })
        .unwrap_or(0)
}

pub fn local_hhmm(now: i64) -> String {
    DateTime::<Utc>::from_timestamp(now, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| "00:00".to_owned())
}

fn parse_day(text: &str) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
    if !(1970..=9999).contains(&date.year()) {
        return None;
    }
    (date.format("%Y-%m-%d").to_string() == text).then_some(date)
}

fn day_key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn parse_due(token: &str, today: NaiveDate) -> Option<String> {
    let raw = token.strip_prefix('@')?;
    let lower = raw.to_lowercase();
    match lower.as_str() {
        "today" => return Some(day_key(today)),
        "tomorrow" => return Some(day_key(today + Duration::days(1))),
        _ => {}
    }
    const WEEKDAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    if let Some(target) = WEEKDAYS.iter().position(|day| *day == lower) {
        let current = today.weekday().num_days_from_monday() as usize;
        let delta = ((target + 7 - current) % 7) as i64;
        return Some(day_key(today + Duration::days(delta)));
    }
    parse_day(raw).map(day_key)
}

pub fn parse_remind(token: &str) -> Option<u16> {
    let raw = token.strip_prefix('!')?;
    let bytes = raw.as_bytes();
    if bytes.len() != 5 || bytes[2] != b':' {
        return None;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 2 || byte.is_ascii_digit())
    {
        return None;
    }
    let hour: u16 = raw[0..2].parse().ok()?;
    let minute: u16 = raw[3..5].parse().ok()?;
    if hour >= 24 || minute >= 60 {
        return None;
    }
    Some(hour * 60 + minute)
}

pub fn fmt_remind(mins: u16) -> String {
    format!("{:02}:{:02}", mins / 60, mins % 60)
}

fn step_repeat(repeat: Repeat, date: NaiveDate) -> Option<NaiveDate> {
    let next = match repeat {
        Repeat::Daily => date.checked_add_days(chrono::Days::new(1)),
        Repeat::Weekdays => {
            let mut next = date.checked_add_days(chrono::Days::new(1))?;
            while matches!(next.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun) {
                next = next.checked_add_days(chrono::Days::new(1))?;
            }
            Some(next)
        }
        Repeat::Weekly => date.checked_add_days(chrono::Days::new(7)),
        Repeat::Monthly => date.checked_add_months(Months::new(1)),
    }?;
    (1970..=9999).contains(&next.year()).then_some(next)
}

pub fn next_due(repeat: Repeat, due: Option<&str>, today: NaiveDate) -> Option<String> {
    let base = due.and_then(parse_day).unwrap_or(today);
    let mut next = base;
    for _ in 0..200_000 {
        next = step_repeat(repeat, next)?;
        if next > today {
            return Some(day_key(next));
        }
    }
    None
}

fn month_abbrev(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS[(month.clamp(1, 12) - 1) as usize]
}

fn short_date(date: NaiveDate, today: NaiveDate) -> String {
    let base = format!("{} {}", month_abbrev(date.month()), date.day());
    if date.year() == today.year() {
        base
    } else {
        format!("{base} {}", date.year())
    }
}

pub fn due_label(due: &str, today: NaiveDate) -> (String, bool) {
    let Some(date) = parse_day(due) else {
        return (String::new(), false);
    };
    if date < today {
        (format!("overdue {}", short_date(date, today)), true)
    } else if date == today {
        ("due today".to_owned(), true)
    } else if date == today + Duration::days(1) {
        ("due tomorrow".to_owned(), false)
    } else {
        (format!("due {}", short_date(date, today)), false)
    }
}

pub fn repeat_label(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::Daily => "daily",
        Repeat::Weekdays => "weekdays",
        Repeat::Weekly => "weekly",
        Repeat::Monthly => "monthly",
    }
}

pub fn schedule_summary(task: &Task, today: NaiveDate) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(due) = task.due.as_deref() {
        let (label, _) = due_label(due, today);
        if !label.is_empty() {
            parts.push(label);
        }
    }
    if let Some(repeat) = task.repeat {
        parts.push(repeat_label(repeat).to_owned());
    }
    if task.due.is_some() {
        if let Some(mins) = task.remind_mins {
            parts.push(fmt_remind(mins));
        }
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

pub fn reminder_ready(task: &Task, now: i64) -> bool {
    if task.done || task.archived {
        return false;
    }
    if task.snoozed_until.is_some_and(|until| now < until) {
        return false;
    }
    let (Some(due), Some(remind_mins)) = (task.due.as_deref(), task.remind_mins) else {
        return false;
    };
    if task.reminded_for.as_deref() == Some(due) {
        return false;
    }
    let Some(due_date) = parse_day(due) else {
        return false;
    };
    let today = local_date(now);
    due_date < today || (due_date == today && local_minutes(now) >= remind_mins)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn task(due: Option<&str>, repeat: Option<Repeat>, remind_mins: Option<u16>) -> Task {
        Task {
            id: 1,
            title: "T".into(),
            done: false,
            created_at: 0,
            logged_secs: 0,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins: None,
            due: due.map(str::to_owned),
            repeat,
            remind_mins,
            done_at: None,
            archived: false,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        }
    }

    fn local_ts(y: i32, m: u32, d: u32, h: u32, min: u32) -> i64 {
        use chrono::{Local, TimeZone};
        Local
            .with_ymd_and_hms(y, m, d, h, min, 0)
            .earliest()
            .unwrap()
            .timestamp()
    }

    #[test]
    fn parse_due_resolves_relative_weekday_and_exact_dates() {
        let sunday = date(2026, 12, 20);
        assert_eq!(parse_due("@today", sunday).as_deref(), Some("2026-12-20"));
        assert_eq!(
            parse_due("@tomorrow", sunday).as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(parse_due("@sun", sunday).as_deref(), Some("2026-12-20"));
        assert_eq!(parse_due("@MON", sunday).as_deref(), Some("2026-12-21"));
        assert_eq!(
            parse_due("@2026-12-25", sunday).as_deref(),
            Some("2026-12-25")
        );
        assert_eq!(parse_due("@2026-02-30", sunday), None);
        assert_eq!(parse_due("@1969-12-31", sunday), None);
        assert_eq!(parse_due("@foo", sunday), None);
        assert_eq!(parse_due("today", sunday), None);
    }

    #[test]
    fn parse_remind_and_format_round_trip() {
        assert_eq!(parse_remind("!09:05"), Some(545));
        assert_eq!(parse_remind("!00:00"), Some(0));
        assert_eq!(parse_remind("!23:59"), Some(1439));
        assert_eq!(parse_remind("!24:00"), None);
        assert_eq!(parse_remind("!9:00"), None);
        assert_eq!(parse_remind("!12:60"), None);
        assert_eq!(parse_remind("09:00"), None);
        assert_eq!(fmt_remind(545), "09:05");
        assert_eq!(fmt_remind(0), "00:00");
    }

    #[test]
    fn next_due_advances_and_skips_weekends_and_clamps_months() {
        let sunday = date(2026, 12, 20);
        assert_eq!(
            next_due(Repeat::Daily, None, sunday).as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(
            next_due(Repeat::Daily, Some("2026-12-18"), sunday).as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(
            next_due(Repeat::Weekly, Some("2026-12-01"), sunday).as_deref(),
            Some("2026-12-22")
        );
        // Friday advances to Monday; weekend days skip to Monday too.
        let friday = date(2026, 12, 18);
        assert_eq!(
            next_due(Repeat::Weekdays, Some("2026-12-18"), friday).as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(
            next_due(Repeat::Weekdays, None, date(2026, 12, 19)).as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(
            next_due(Repeat::Monthly, Some("2026-01-31"), date(2026, 1, 31)).as_deref(),
            Some("2026-02-28")
        );
        assert_eq!(
            next_due(Repeat::Monthly, Some("2024-01-31"), date(2024, 1, 31)).as_deref(),
            Some("2024-02-29")
        );
        assert_eq!(
            next_due(Repeat::Monthly, None, date(2026, 1, 31)).as_deref(),
            Some("2026-02-28")
        );
        // A future due moves one step from itself, not from today.
        assert_eq!(
            next_due(Repeat::Daily, Some("2026-12-25"), sunday).as_deref(),
            Some("2026-12-26")
        );
        assert_eq!(
            next_due(Repeat::Daily, Some("9999-12-31"), date(9999, 12, 31)),
            None
        );
        assert_eq!(
            next_due(Repeat::Monthly, Some("9999-12-15"), date(9999, 12, 20)),
            None
        );
    }

    #[test]
    fn local_hhmm_formats_local_clock() {
        let ts = local_ts(2026, 12, 20, 9, 5);
        assert_eq!(local_hhmm(ts), "09:05");
        let midnight = local_ts(2026, 12, 20, 0, 0);
        assert_eq!(local_hhmm(midnight), "00:00");
    }

    #[test]
    fn due_label_marks_overdue_and_today() {
        let today = date(2026, 12, 20);
        assert_eq!(
            due_label("2026-12-19", today),
            ("overdue Dec 19".to_owned(), true)
        );
        assert_eq!(
            due_label("2026-12-20", today),
            ("due today".to_owned(), true)
        );
        assert_eq!(
            due_label("2026-12-21", today),
            ("due tomorrow".to_owned(), false)
        );
        assert_eq!(
            due_label("2026-12-25", today),
            ("due Dec 25".to_owned(), false)
        );
        assert_eq!(
            due_label("2027-01-05", today),
            ("due Jan 5 2027".to_owned(), false)
        );
        assert_eq!(
            due_label("2025-12-19", today),
            ("overdue Dec 19 2025".to_owned(), true)
        );
    }

    #[test]
    fn schedule_summary_joins_due_repeat_and_reminder() {
        let today = date(2026, 12, 20);
        assert_eq!(schedule_summary(&task(None, None, None), today), None);
        assert_eq!(
            schedule_summary(
                &task(Some("2026-12-25"), Some(Repeat::Weekly), Some(545)),
                today
            )
            .as_deref(),
            Some("due Dec 25 · weekly · 09:05")
        );
        assert_eq!(
            schedule_summary(&task(Some("2026-12-19"), None, None), today).as_deref(),
            Some("overdue Dec 19")
        );
        assert_eq!(
            schedule_summary(&task(None, Some(Repeat::Daily), None), today).as_deref(),
            Some("daily")
        );
        // A reminder without a due date never applies.
        assert_eq!(schedule_summary(&task(None, None, Some(545)), today), None);
    }

    #[test]
    fn reminder_ready_respects_due_time_and_done_flags() {
        let before = local_ts(2026, 12, 20, 8, 59);
        let at = local_ts(2026, 12, 20, 9, 0);
        let after = local_ts(2026, 12, 20, 10, 0);
        let due_today = task(Some("2026-12-20"), None, Some(540));
        assert!(!reminder_ready(&due_today, before));
        assert!(reminder_ready(&due_today, at));
        let overdue = task(Some("2026-12-19"), None, Some(540));
        assert!(reminder_ready(&overdue, before));
        assert!(reminder_ready(&overdue, after));

        let mut fired = due_today.clone();
        fired.reminded_for = Some("2026-12-20".into());
        assert!(!reminder_ready(&fired, after));

        let mut done = due_today.clone();
        done.done = true;
        assert!(!reminder_ready(&done, after));
        let mut archived = due_today.clone();
        archived.done = true;
        archived.archived = true;
        assert!(!reminder_ready(&archived, after));
        assert!(!reminder_ready(
            &task(Some("2026-12-20"), None, None),
            after
        ));
        assert!(!reminder_ready(&task(None, None, Some(540)), after));
    }
}
