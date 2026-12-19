use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, Local, NaiveDate, Utc};

use crate::model::StateFile;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatsRange {
    #[default]
    Today,
    SevenDays,
    AllTime,
}

impl StatsRange {
    pub const ALL: [StatsRange; 3] = [
        StatsRange::Today,
        StatsRange::SevenDays,
        StatsRange::AllTime,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StatsRange::Today => "Today",
            StatsRange::SevenDays => "7 days",
            StatsRange::AllTime => "All time",
        }
    }

    pub fn adjacent(self, delta: i32) -> StatsRange {
        let index = self as i32;
        StatsRange::ALL[(index + delta).rem_euclid(3) as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TagBucket {
    Tag(String),
    Untagged,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagRow {
    pub bucket: TagBucket,
    pub secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayBar {
    pub day: String,
    pub secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatsSummary {
    pub general_secs: u64,
    pub session_count: usize,
    pub session_secs: u64,
    pub legacy_secs: u64,
    pub rows: Vec<TagRow>,
    pub overlap: bool,
    pub legacy: bool,
}

fn local_date(now: i64) -> NaiveDate {
    DateTime::<Utc>::from_timestamp(now, 0)
        .map(|dt| dt.with_timezone(&Local).date_naive())
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid fallback date"))
}

fn day_key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn range_days(range: StatsRange, now: i64) -> Option<BTreeSet<String>> {
    let today = local_date(now);
    let days = match range {
        StatsRange::Today => 1,
        StatsRange::SevenDays => 7,
        StatsRange::AllTime => return None,
    };
    Some(
        (0..days)
            .map(|back| day_key(today - Duration::days(back)))
            .collect(),
    )
}

pub fn summarize(state: &StateFile, range: StatsRange, now: i64) -> StatsSummary {
    let days = range_days(range, now);
    let in_range = |day: &str| match &days {
        Some(set) => set.contains(day),
        None => true,
    };

    let general_secs = state
        .day_log
        .iter()
        .filter(|(day, _)| in_range(day))
        .fold(0u64, |total, (_, secs)| total.saturating_add(*secs));

    let mut session_count = 0usize;
    let mut session_secs = 0u64;
    let mut overlap = false;
    let mut buckets: BTreeMap<TagBucket, u64> = BTreeMap::new();
    for session in &state.sessions {
        if !in_range(&session.day) {
            continue;
        }
        session_count = session_count.saturating_add(1);
        session_secs = session_secs.saturating_add(session.secs);
        if session.tags.len() > 1 {
            overlap = true;
        }
        if session.tags.is_empty() {
            let entry = buckets.entry(TagBucket::Untagged).or_insert(0);
            *entry = entry.saturating_add(session.secs);
        } else {
            for tag in &session.tags {
                let entry = buckets.entry(TagBucket::Tag(tag.clone())).or_insert(0);
                *entry = entry.saturating_add(session.secs);
            }
        }
    }

    let mut rows: Vec<TagRow> = buckets
        .into_iter()
        .filter(|(_, secs)| *secs > 0)
        .map(|(bucket, secs)| TagRow { bucket, secs })
        .collect();
    rows.sort_by(|a, b| b.secs.cmp(&a.secs).then_with(|| a.bucket.cmp(&b.bucket)));

    let legacy_secs = general_secs.saturating_sub(session_secs);
    StatsSummary {
        general_secs,
        session_count,
        session_secs,
        legacy_secs,
        rows,
        overlap,
        legacy: legacy_secs > 0,
    }
}

pub fn last_seven_days(state: &StateFile, now: i64) -> Vec<DayBar> {
    let today = local_date(now);
    (0..7)
        .rev()
        .map(|back| {
            let day = day_key(today - Duration::days(back));
            let secs = state.day_log.get(&day).copied().unwrap_or(0);
            DayBar { day, secs }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FocusSession, StateFile};
    use crate::timer::Mode;
    use chrono::{Local, TimeZone};

    fn local_ts(y: i32, m: u32, d: u32) -> i64 {
        Local
            .with_ymd_and_hms(y, m, d, 12, 0, 0)
            .earliest()
            .expect("valid local time")
            .timestamp()
    }

    fn session(day: &str, secs: u64, tags: &[&str]) -> FocusSession {
        FocusSession {
            day: day.to_owned(),
            secs,
            task_id: Some(1),
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
            mode: Mode::Pomodoro,
        }
    }

    fn seeded() -> StateFile {
        let mut state = StateFile::default();
        state.day_log.insert("2026-01-03".into(), 500);
        state.day_log.insert("2026-01-02".into(), 120);
        state.day_log.insert("2025-12-26".into(), 70);
        state.day_log.insert("2026-01-05".into(), 40);
        state.sessions = vec![
            session("2026-01-03", 100, &["work"]),
            session("2026-01-03", 200, &["work", "deep"]),
            session("2026-01-02", 50, &["untagged"]),
            session("2026-01-02", 30, &[]),
            session("2025-12-26", 70, &["work"]),
        ];
        state
    }

    #[test]
    fn range_labels_and_adjacent_wrap() {
        assert_eq!(
            StatsRange::ALL.map(StatsRange::label),
            ["Today", "7 days", "All time"]
        );
        assert_eq!(StatsRange::default(), StatsRange::Today);
        assert_eq!(StatsRange::Today.adjacent(-1), StatsRange::AllTime);
        assert_eq!(StatsRange::Today.adjacent(1), StatsRange::SevenDays);
        assert_eq!(StatsRange::SevenDays.adjacent(1), StatsRange::AllTime);
        assert_eq!(StatsRange::AllTime.adjacent(1), StatsRange::Today);
        assert_eq!(StatsRange::AllTime.adjacent(-1), StatsRange::SevenDays);
    }

    #[test]
    fn range_days_resolves_local_calendar_days() {
        let now = local_ts(2026, 1, 3);
        let today: BTreeSet<String> = ["2026-01-03".to_owned()].into_iter().collect();
        assert_eq!(range_days(StatsRange::Today, now), Some(today.clone()));

        let late = Local
            .with_ymd_and_hms(2026, 1, 3, 23, 59, 59)
            .earliest()
            .unwrap()
            .timestamp();
        assert_eq!(range_days(StatsRange::Today, late), Some(today));

        let seven: Vec<String> = range_days(StatsRange::SevenDays, now)
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(
            seven,
            vec![
                "2025-12-28",
                "2025-12-29",
                "2025-12-30",
                "2025-12-31",
                "2026-01-01",
                "2026-01-02",
                "2026-01-03"
            ]
        );
        assert_eq!(range_days(StatsRange::AllTime, now), None);
    }

    #[test]
    fn summarize_today_sessions_and_overlap() {
        let now = local_ts(2026, 1, 3);
        let state = seeded();
        let today = summarize(&state, StatsRange::Today, now);
        assert_eq!(today.general_secs, 500);
        assert_eq!(today.session_count, 2);
        assert_eq!(today.session_secs, 300);
        assert_eq!(today.legacy_secs, 200);
        assert!(today.legacy);
        assert!(today.overlap);
        assert_eq!(
            today.rows,
            vec![
                TagRow {
                    bucket: TagBucket::Tag("work".into()),
                    secs: 300,
                },
                TagRow {
                    bucket: TagBucket::Tag("deep".into()),
                    secs: 200,
                },
            ]
        );
    }

    #[test]
    fn summarize_seven_days_and_all_time() {
        let now = local_ts(2026, 1, 3);
        let state = seeded();

        let week = summarize(&state, StatsRange::SevenDays, now);
        assert_eq!(week.general_secs, 620);
        assert_eq!(week.session_count, 4);
        assert_eq!(week.session_secs, 380);
        assert_eq!(week.legacy_secs, 240);
        assert!(week.legacy);
        assert!(week.overlap);
        assert_eq!(
            week.rows,
            vec![
                TagRow {
                    bucket: TagBucket::Tag("work".into()),
                    secs: 300,
                },
                TagRow {
                    bucket: TagBucket::Tag("deep".into()),
                    secs: 200,
                },
                TagRow {
                    bucket: TagBucket::Tag("untagged".into()),
                    secs: 50,
                },
                TagRow {
                    bucket: TagBucket::Untagged,
                    secs: 30,
                },
            ]
        );
        assert_ne!(TagBucket::Tag("untagged".into()), TagBucket::Untagged);

        let all = summarize(&state, StatsRange::AllTime, now);
        assert_eq!(all.general_secs, 730);
        assert_eq!(all.session_count, 5);
        assert_eq!(all.session_secs, 450);
        assert_eq!(all.legacy_secs, 280);
        assert!(all.legacy);
        assert!(all.overlap);
        assert_eq!(
            all.rows,
            vec![
                TagRow {
                    bucket: TagBucket::Tag("work".into()),
                    secs: 370,
                },
                TagRow {
                    bucket: TagBucket::Tag("deep".into()),
                    secs: 200,
                },
                TagRow {
                    bucket: TagBucket::Tag("untagged".into()),
                    secs: 50,
                },
                TagRow {
                    bucket: TagBucket::Untagged,
                    secs: 30,
                },
            ]
        );
    }

    #[test]
    fn ties_sort_by_tag_label_and_untagged_last() {
        let now = local_ts(2026, 1, 3);
        let state = StateFile {
            sessions: vec![
                session("2026-01-03", 60, &["beta"]),
                session("2026-01-03", 60, &[]),
                session("2026-01-03", 120, &["gamma"]),
                session("2026-01-03", 60, &["alpha"]),
            ],
            ..Default::default()
        };
        let summary = summarize(&state, StatsRange::Today, now);
        assert_eq!(
            summary.rows,
            vec![
                TagRow {
                    bucket: TagBucket::Tag("gamma".into()),
                    secs: 120,
                },
                TagRow {
                    bucket: TagBucket::Tag("alpha".into()),
                    secs: 60,
                },
                TagRow {
                    bucket: TagBucket::Tag("beta".into()),
                    secs: 60,
                },
                TagRow {
                    bucket: TagBucket::Untagged,
                    secs: 60,
                },
            ]
        );
    }

    #[test]
    fn old_state_with_only_day_log_has_no_rows() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        state.day_log.insert("2026-01-03".into(), 400);
        state.day_log.insert("2026-01-02".into(), 100);
        let today = summarize(&state, StatsRange::Today, now);
        assert_eq!(today.general_secs, 400);
        assert_eq!(today.session_count, 0);
        assert_eq!(today.session_secs, 0);
        assert!(today.rows.is_empty());
        assert_eq!(today.legacy_secs, 400);
        assert!(today.legacy);
        assert!(!today.overlap);
    }

    #[test]
    fn last_seven_days_lists_oldest_to_today_with_zeros() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        state.day_log.insert("2026-01-03".into(), 400);
        state.day_log.insert("2026-01-02".into(), 100);
        state.day_log.insert("2026-01-04".into(), 999);
        let bars = last_seven_days(&state, now);
        assert_eq!(
            bars.iter().map(|bar| bar.day.as_str()).collect::<Vec<_>>(),
            vec![
                "2025-12-28",
                "2025-12-29",
                "2025-12-30",
                "2025-12-31",
                "2026-01-01",
                "2026-01-02",
                "2026-01-03"
            ]
        );
        assert_eq!(
            bars.iter().map(|bar| bar.secs).collect::<Vec<_>>(),
            vec![0, 0, 0, 0, 0, 100, 400]
        );
    }
}
