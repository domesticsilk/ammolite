pub const MAX_TAGS: usize = 5;
pub const MAX_TAG_CHARS: usize = 24;
pub const MAX_TITLE_CHARS: usize = 120;
/// Longest task time estimate, in minutes (24 hours).
pub const MAX_ESTIMATE_MINS: u32 = 24 * 60;
pub const MAX_NOTES_CHARS: usize = 2000;
pub const MAX_CHECKLIST_ITEMS: usize = 20;
pub const MAX_CHECKLIST_ITEM_CHARS: usize = 120;

use crate::model::Repeat;
use crate::schedule;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedTask {
    pub title: String,
    pub tags: Vec<String>,
    pub estimate_mins: Option<u32>,
    pub due: Option<String>,
    pub repeat: Option<Repeat>,
    pub remind_mins: Option<u16>,
}

pub fn parse(input: &str) -> ParsedTask {
    parse_at(input, crate::app::unix_now())
}

pub fn parse_at(input: &str, now: i64) -> ParsedTask {
    let today = schedule::local_date(now);
    let mut tags: Vec<String> = Vec::new();
    let mut estimate_mins = None;
    let mut due: Option<String> = None;
    let mut repeat: Option<Repeat> = None;
    let mut remind_mins: Option<u16> = None;
    for word in input.split_whitespace() {
        if let Some(tag) = tag_word(word) {
            if tags.len() < MAX_TAGS && !tags.contains(&tag) {
                tags.push(tag);
            }
        } else if let Some(mins) = estimate_word(word) {
            // A later estimate token replaces an earlier one.
            estimate_mins = Some(mins);
        } else if let Some(date) = schedule::parse_due(word, today) {
            due = Some(date);
        } else if let Some(rhythm) = repeat_word(word) {
            repeat = Some(rhythm);
        } else if let Some(mins) = schedule::parse_remind(word) {
            remind_mins = Some(mins);
        }
    }
    let has_due = due.is_some();
    let mut words = Vec::new();
    for word in input.split_whitespace() {
        if tag_word(word).is_some()
            || estimate_word(word).is_some()
            || schedule::parse_due(word, today).is_some()
            || repeat_word(word).is_some()
            || (has_due && schedule::parse_remind(word).is_some())
        {
            continue;
        }
        words.push(word);
    }
    let title: String = words.join(" ").chars().take(MAX_TITLE_CHARS).collect();
    if title.is_empty() {
        return ParsedTask {
            title: String::new(),
            tags: Vec::new(),
            estimate_mins: None,
            due: None,
            repeat: None,
            remind_mins: None,
        };
    }
    if !has_due {
        remind_mins = None;
    }
    ParsedTask {
        title,
        tags,
        estimate_mins,
        due,
        repeat,
        remind_mins,
    }
}

fn repeat_word(word: &str) -> Option<Repeat> {
    let raw = word.strip_prefix('~')?.to_lowercase();
    match raw.as_str() {
        "daily" => Some(Repeat::Daily),
        "weekdays" => Some(Repeat::Weekdays),
        "weekly" => Some(Repeat::Weekly),
        "monthly" => Some(Repeat::Monthly),
        _ => None,
    }
}

/// A time estimate token: `t90m`, `t2h`, `t1.5h`, or `t1h30m`.
/// Returns whole minutes, rounded, between 1 and [`MAX_ESTIMATE_MINS`].
fn estimate_word(word: &str) -> Option<u32> {
    let rest = word.strip_prefix(['t', 'T'])?;
    let (hours, rest) = match rest.split_once(['h', 'H']) {
        Some((hours, rest)) => (parse_amount(hours)?, rest),
        None => (0.0, rest),
    };
    let minutes = if rest.is_empty() {
        if hours == 0.0 {
            return None;
        }
        0.0
    } else {
        let amount = rest.strip_suffix(['m', 'M'])?;
        parse_amount(amount)?
    };
    let total = (hours * 60.0 + minutes).round();
    if !(1.0..=MAX_ESTIMATE_MINS as f64).contains(&total) {
        return None;
    }
    Some(total as u32)
}

fn parse_amount(text: &str) -> Option<f64> {
    if text.is_empty()
        || !text.chars().all(|ch| ch.is_ascii_digit() || ch == '.')
        || text.matches('.').count() > 1
    {
        return None;
    }
    let value: f64 = text.parse().ok()?;
    (value > 0.0).then_some(value)
}

/// Parse a manual-log duration: `25m`, `1h30m`, `1.5h`, or plain minutes
/// like `90`. Same 1..=1440 minute range as estimates.
pub fn parse_duration_mins(text: &str) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(mins) = text.parse::<u32>() {
        return (1..=MAX_ESTIMATE_MINS).contains(&mins).then_some(mins);
    }
    estimate_word(&format!("t{text}"))
}

/// The canonical token for an estimate, as written back into the edit field:
/// `t45m`, `t1.5h`, `t2h`.
pub fn estimate_token(mins: u32) -> String {
    if mins.is_multiple_of(60) {
        format!("t{}h", mins / 60)
    } else if mins > 60 && mins.is_multiple_of(30) {
        format!("t{}.5h", mins / 60)
    } else {
        format!("t{mins}m")
    }
}

fn tag_word(word: &str) -> Option<String> {
    let raw = word.strip_prefix('#')?;
    let mut chars = raw.chars();
    if !chars.next()?.is_alphanumeric() {
        return None;
    }
    if !raw
        .chars()
        .all(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_')
    {
        return None;
    }
    let tag: String = raw.to_lowercase().chars().take(MAX_TAG_CHARS).collect();
    if tag.is_empty() {
        None
    } else {
        Some(tag)
    }
}

pub fn hashtags(tags: &[String]) -> String {
    tags.iter()
        .map(|tag| format!("#{tag}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn compose(
    title: &str,
    tags: &[String],
    estimate_mins: Option<u32>,
    due: Option<&str>,
    repeat: Option<Repeat>,
    remind_mins: Option<u16>,
) -> String {
    let mut text = title.to_owned();
    let tags = hashtags(tags);
    if !tags.is_empty() {
        text.push(' ');
        text.push_str(&tags);
    }
    if let Some(mins) = estimate_mins {
        text.push(' ');
        text.push_str(&estimate_token(mins));
    }
    if let Some(due) = due {
        text.push(' ');
        text.push('@');
        text.push_str(due);
    }
    if let Some(repeat) = repeat {
        text.push(' ');
        text.push('~');
        text.push_str(schedule::repeat_label(repeat));
    }
    if due.is_some() {
        if let Some(mins) = remind_mins {
            text.push(' ');
            text.push('!');
            text.push_str(&schedule::fmt_remind(mins));
        }
    }
    text
}

pub fn labeled(title: &str, tags: &[String]) -> String {
    compose(title, tags, None, None, None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_splits_tags_out_of_the_title() {
        assert_eq!(
            parse("Write spec #Work #deep"),
            ParsedTask {
                title: "Write spec".into(),
                tags: vec!["work".into(), "deep".into()],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("Fix bug #کار"),
            ParsedTask {
                title: "Fix bug".into(),
                tags: vec!["کار".into()],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("Issue #work, #deep"),
            ParsedTask {
                title: "Issue #work,".into(),
                tags: vec!["deep".into()],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("C# notes #"),
            ParsedTask {
                title: "C# notes #".into(),
                tags: vec![],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("#draft #draft #DRAFT #a #b #c #d #e"),
            ParsedTask {
                title: String::new(),
                tags: vec![],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("#onlytag"),
            ParsedTask {
                title: String::new(),
                tags: vec![],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("#-tag #work."),
            ParsedTask {
                title: "#-tag #work.".into(),
                tags: vec![],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("A #one #two #three #four #five #six"),
            ParsedTask {
                title: "A".into(),
                tags: vec![
                    "one".into(),
                    "two".into(),
                    "three".into(),
                    "four".into(),
                    "five".into(),
                ],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(parse("  spaced   out\ttitle  ").title, "spaced out title");
        assert_eq!(
            parse(&format!("T #{}", "a".repeat(30))).tags[0]
                .chars()
                .count(),
            24
        );
        assert_eq!(
            parse(&format!("{} #tag", "ب".repeat(150)))
                .title
                .chars()
                .count(),
            120
        );
    }

    #[test]
    fn parse_dedupes_truncated_tags_and_keeps_first_order() {
        assert_eq!(
            parse("T #Beta #alpha #BETA"),
            ParsedTask {
                title: "T".into(),
                tags: vec!["beta".into(), "alpha".into()],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse(&format!("T #{} #{}", "a".repeat(30), "a".repeat(24))),
            ParsedTask {
                title: "T".into(),
                tags: vec!["a".repeat(24)],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
        assert_eq!(
            parse("T #work #under_score #two-words #a1 #_under"),
            ParsedTask {
                title: "T #_under".into(),
                tags: vec![
                    "work".into(),
                    "under_score".into(),
                    "two-words".into(),
                    "a1".into()
                ],
                estimate_mins: None,
                due: None,
                repeat: None,
                remind_mins: None,
            }
        );
    }

    #[test]
    fn format_helpers_join_plain_hashtags() {
        assert_eq!(hashtags(&[]), "");
        assert_eq!(hashtags(&["work".into(), "deep".into()]), "#work #deep");
        assert_eq!(
            compose("Write spec", &[], None, None, None, None),
            "Write spec"
        );
        assert_eq!(
            compose(
                "Write spec",
                &["work".into(), "deep".into()],
                Some(90),
                None,
                None,
                None
            ),
            "Write spec #work #deep t1.5h"
        );
        assert_eq!(labeled("Write spec", &[]), "Write spec");
        assert_eq!(labeled("Write spec", &["work".into()]), "Write spec #work");
    }
    #[test]
    fn parse_reads_time_estimate_tokens() {
        assert_eq!(parse("Study calculus t1.5h").estimate_mins, Some(90));
        assert_eq!(parse("Study calculus t1.5h").title, "Study calculus");
        assert_eq!(parse("t45m Review").estimate_mins, Some(45));
        assert_eq!(parse("Review t2h").estimate_mins, Some(120));
        assert_eq!(parse("Review t1h30m").estimate_mins, Some(90));
        assert_eq!(parse("Review T0.5H").estimate_mins, Some(30));
        assert_eq!(parse("Review t.5h").estimate_mins, Some(30));
        assert_eq!(parse("Review t90m #math").tags, vec!["math"]);
        assert_eq!(parse("Review t30m t1h").estimate_mins, Some(60));
        assert_eq!(parse("Review t24h").estimate_mins, Some(1440));
        // Invalid or out-of-range tokens stay in the title.
        for input in [
            "Review t0m",
            "Review t25h",
            "Review th",
            "Review t1.5x",
            "Review t-30m",
            "Review tea",
            "Review t1h30",
        ] {
            let parsed = parse(input);
            assert_eq!(parsed.estimate_mins, None, "{input}");
            assert_eq!(parsed.title, input, "{input}");
        }
        // An estimate alone is not a task.
        assert_eq!(parse("t1h").title, "");
        assert_eq!(parse("t1h").estimate_mins, None);
    }

    #[test]
    fn estimate_token_round_trips_through_parse() {
        for mins in [1, 25, 45, 60, 75, 90, 100, 120, 150, 1440] {
            let token = estimate_token(mins);
            assert_eq!(parse(&format!("Task {token}")).estimate_mins, Some(mins));
        }
        assert_eq!(estimate_token(90), "t1.5h");
        assert_eq!(estimate_token(120), "t2h");
        assert_eq!(estimate_token(45), "t45m");
    }
    fn local_ts(y: i32, m: u32, d: u32) -> i64 {
        use chrono::{Local, TimeZone};
        Local
            .with_ymd_and_hms(y, m, d, 12, 0, 0)
            .earliest()
            .unwrap()
            .timestamp()
    }

    #[test]
    fn parse_schedule_tokens_into_fields_and_keep_title_words() {
        let now = local_ts(2026, 12, 20);
        let parsed = parse_at("Ship @2026-12-25 ~weekly !09:00 #work", now);
        assert_eq!(parsed.title, "Ship");
        assert_eq!(parsed.tags, vec!["work"]);
        assert_eq!(parsed.due.as_deref(), Some("2026-12-25"));
        assert_eq!(parsed.repeat, Some(crate::model::Repeat::Weekly));
        assert_eq!(parsed.remind_mins, Some(540));

        assert_eq!(parse_at("T @today", now).due.as_deref(), Some("2026-12-20"));
        assert_eq!(
            parse_at("T @TOMORROW", now).due.as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(parse_at("T @mon", now).due.as_deref(), Some("2026-12-21"));
        assert_eq!(parse_at("T @sun", now).due.as_deref(), Some("2026-12-20"));
        for (token, repeat) in [
            ("~daily", crate::model::Repeat::Daily),
            ("~WEEKDAYS", crate::model::Repeat::Weekdays),
            ("~weekly", crate::model::Repeat::Weekly),
            ("~monthly", crate::model::Repeat::Monthly),
        ] {
            assert_eq!(parse_at(&format!("T {token}"), now).repeat, Some(repeat));
        }
    }

    #[test]
    fn later_schedule_tokens_replace_earlier_ones() {
        let now = local_ts(2026, 12, 20);
        let parsed = parse_at(
            "T @today @2026-12-25 !08:00 !09:30 ~daily ~weekly #a #b",
            now,
        );
        assert_eq!(parsed.title, "T");
        assert_eq!(parsed.tags, vec!["a", "b"]);
        assert_eq!(parsed.due.as_deref(), Some("2026-12-25"));
        assert_eq!(parsed.repeat, Some(crate::model::Repeat::Weekly));
        assert_eq!(parsed.remind_mins, Some(9 * 60 + 30));
    }

    #[test]
    fn invalid_schedule_tokens_and_reminder_without_due_stay_in_title() {
        let now = local_ts(2026, 12, 20);
        let invalid = "T @2026-02-30 @foo ~yearly !9:00 !24:00";
        let parsed = parse_at(invalid, now);
        assert_eq!(parsed.title, invalid);
        assert_eq!(parsed.due, None);
        assert_eq!(parsed.repeat, None);
        assert_eq!(parsed.remind_mins, None);

        let reminder_only = "Call !09:00";
        let parsed = parse_at(reminder_only, now);
        assert_eq!(parsed.title, reminder_only);
        assert_eq!(parsed.remind_mins, None);

        let kept_order = "A @foo B @today C ~bad D";
        let parsed = parse_at(kept_order, now);
        assert_eq!(parsed.title, "A @foo B C ~bad D");
        assert_eq!(parsed.due.as_deref(), Some("2026-12-20"));
    }

    #[test]
    fn schedule_fields_compose_in_canonical_order_and_round_trip() {
        let now = local_ts(2026, 12, 20);
        let text = compose(
            "Write spec",
            &["work".into(), "deep".into()],
            Some(90),
            Some("2026-12-25"),
            Some(crate::model::Repeat::Weekly),
            Some(545),
        );
        assert_eq!(
            text,
            "Write spec #work #deep t1.5h @2026-12-25 ~weekly !09:05"
        );
        let parsed = parse_at(&text, now);
        assert_eq!(parsed.title, "Write spec");
        assert_eq!(parsed.tags, vec!["work", "deep"]);
        assert_eq!(parsed.estimate_mins, Some(90));
        assert_eq!(parsed.due.as_deref(), Some("2026-12-25"));
        assert_eq!(parsed.repeat, Some(crate::model::Repeat::Weekly));
        assert_eq!(parsed.remind_mins, Some(545));

        assert_eq!(
            compose("T", &[], None, None, None, Some(540)),
            "T",
            "reminder without due is not composed"
        );
        let only_schedule = parse_at("@today ~daily t30m #work", now);
        assert!(only_schedule.title.is_empty());
        assert_eq!(only_schedule.tags, Vec::<String>::new());
        assert_eq!(only_schedule.estimate_mins, None);
        assert_eq!(only_schedule.due, None);
        assert_eq!(only_schedule.repeat, None);
        assert_eq!(only_schedule.remind_mins, None);
    }

    #[test]
    fn duration_mins_accepts_log_syntax() {
        assert_eq!(parse_duration_mins("25m"), Some(25));
        assert_eq!(parse_duration_mins("1h30m"), Some(90));
        assert_eq!(parse_duration_mins("1.5h"), Some(90));
        assert_eq!(parse_duration_mins("90"), Some(90));
        assert_eq!(parse_duration_mins(" 45m "), Some(45));
        assert_eq!(parse_duration_mins(""), None);
        assert_eq!(parse_duration_mins("0"), None);
        assert_eq!(parse_duration_mins("25h"), None);
        assert_eq!(parse_duration_mins("soon"), None);
    }
}
