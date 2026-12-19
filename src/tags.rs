pub const MAX_TAGS: usize = 5;
pub const MAX_TAG_CHARS: usize = 24;
pub const MAX_TITLE_CHARS: usize = 120;
/// Longest task time estimate, in minutes (24 hours).
pub const MAX_ESTIMATE_MINS: u32 = 24 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedTask {
    pub title: String,
    pub tags: Vec<String>,
    pub estimate_mins: Option<u32>,
}

pub fn parse(input: &str) -> ParsedTask {
    let mut words = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    let mut estimate_mins = None;
    for word in input.split_whitespace() {
        if let Some(tag) = tag_word(word) {
            if tags.len() < MAX_TAGS && !tags.contains(&tag) {
                tags.push(tag);
            }
        } else if let Some(mins) = estimate_word(word) {
            // A later estimate token replaces an earlier one.
            estimate_mins = Some(mins);
        } else {
            words.push(word);
        }
    }
    let title: String = words.join(" ").chars().take(MAX_TITLE_CHARS).collect();
    if title.is_empty() {
        return ParsedTask {
            title: String::new(),
            tags: Vec::new(),
            estimate_mins: None,
        };
    }
    ParsedTask {
        title,
        tags,
        estimate_mins,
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

pub fn compose(title: &str, tags: &[String], estimate_mins: Option<u32>) -> String {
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
    text
}

pub fn labeled(title: &str, tags: &[String]) -> String {
    compose(title, tags, None)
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
            }
        );
        assert_eq!(
            parse("Fix bug #کار"),
            ParsedTask {
                title: "Fix bug".into(),
                tags: vec!["کار".into()],
                estimate_mins: None,
            }
        );
        assert_eq!(
            parse("Issue #work, #deep"),
            ParsedTask {
                title: "Issue #work,".into(),
                tags: vec!["deep".into()],
                estimate_mins: None,
            }
        );
        assert_eq!(
            parse("C# notes #"),
            ParsedTask {
                title: "C# notes #".into(),
                tags: vec![],
                estimate_mins: None,
            }
        );
        assert_eq!(
            parse("#draft #draft #DRAFT #a #b #c #d #e"),
            ParsedTask {
                title: String::new(),
                tags: vec![],
                estimate_mins: None,
            }
        );
        assert_eq!(
            parse("#onlytag"),
            ParsedTask {
                title: String::new(),
                tags: vec![],
                estimate_mins: None,
            }
        );
        assert_eq!(
            parse("#-tag #work."),
            ParsedTask {
                title: "#-tag #work.".into(),
                tags: vec![],
                estimate_mins: None,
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
            }
        );
        assert_eq!(
            parse(&format!("T #{} #{}", "a".repeat(30), "a".repeat(24))),
            ParsedTask {
                title: "T".into(),
                tags: vec!["a".repeat(24)],
                estimate_mins: None,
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
            }
        );
    }

    #[test]
    fn format_helpers_join_plain_hashtags() {
        assert_eq!(hashtags(&[]), "");
        assert_eq!(hashtags(&["work".into(), "deep".into()]), "#work #deep");
        assert_eq!(compose("Write spec", &[], None), "Write spec");
        assert_eq!(
            compose("Write spec", &["work".into(), "deep".into()], Some(90)),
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
