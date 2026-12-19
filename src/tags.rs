pub const MAX_TAGS: usize = 5;
pub const MAX_TAG_CHARS: usize = 24;
pub const MAX_TITLE_CHARS: usize = 120;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedTask {
    pub title: String,
    pub tags: Vec<String>,
}

pub fn parse(input: &str) -> ParsedTask {
    let mut words = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    for word in input.split_whitespace() {
        if let Some(tag) = tag_word(word) {
            if tags.len() < MAX_TAGS && !tags.contains(&tag) {
                tags.push(tag);
            }
        } else {
            words.push(word);
        }
    }
    let title: String = words.join(" ").chars().take(MAX_TITLE_CHARS).collect();
    if title.is_empty() {
        return ParsedTask {
            title: String::new(),
            tags: Vec::new(),
        };
    }
    ParsedTask { title, tags }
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

pub fn compose(title: &str, tags: &[String]) -> String {
    let tags = hashtags(tags);
    if tags.is_empty() {
        title.to_owned()
    } else {
        format!("{title} {tags}")
    }
}

pub fn labeled(title: &str, tags: &[String]) -> String {
    compose(title, tags)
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
            }
        );
        assert_eq!(
            parse("Fix bug #کار"),
            ParsedTask {
                title: "Fix bug".into(),
                tags: vec!["کار".into()],
            }
        );
        assert_eq!(
            parse("Issue #work, #deep"),
            ParsedTask {
                title: "Issue #work,".into(),
                tags: vec!["deep".into()],
            }
        );
        assert_eq!(
            parse("C# notes #"),
            ParsedTask {
                title: "C# notes #".into(),
                tags: vec![],
            }
        );
        assert_eq!(
            parse("#draft #draft #DRAFT #a #b #c #d #e"),
            ParsedTask {
                title: String::new(),
                tags: vec![],
            }
        );
        assert_eq!(
            parse("#onlytag"),
            ParsedTask {
                title: String::new(),
                tags: vec![],
            }
        );
        assert_eq!(
            parse("#-tag #work."),
            ParsedTask {
                title: "#-tag #work.".into(),
                tags: vec![],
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
            }
        );
        assert_eq!(
            parse(&format!("T #{} #{}", "a".repeat(30), "a".repeat(24))),
            ParsedTask {
                title: "T".into(),
                tags: vec!["a".repeat(24)],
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
            }
        );
    }

    #[test]
    fn format_helpers_join_plain_hashtags() {
        assert_eq!(hashtags(&[]), "");
        assert_eq!(hashtags(&["work".into(), "deep".into()]), "#work #deep");
        assert_eq!(compose("Write spec", &[]), "Write spec");
        assert_eq!(
            compose("Write spec", &["work".into(), "deep".into()]),
            "Write spec #work #deep"
        );
        assert_eq!(labeled("Write spec", &[]), "Write spec");
        assert_eq!(labeled("Write spec", &["work".into()]), "Write spec #work");
    }
}
