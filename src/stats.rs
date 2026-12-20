use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Utc};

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

pub const HEATMAP_WEEKS: usize = 53;
pub const OLDER_FOCUS_LABEL: &str = "Older focus";
pub const NO_TASK_LABEL: &str = "No task";
pub const DELETED_TASK_LABEL: &str = "Deleted task";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeatCell {
    pub day: String,
    pub secs: u64,
    pub level: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heatmap {
    pub weeks: Vec<Vec<HeatCell>>,
    pub month_labels: Vec<(usize, &'static str)>,
    pub total_secs: u64,
    pub active_days: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerSegment {
    pub label: String,
    pub secs: u64,
    pub older: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerDay {
    pub day: String,
    pub total_secs: u64,
    pub segments: Vec<TowerSegment>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerTotal {
    pub label: String,
    pub secs: u64,
    pub older: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeeklyTowers {
    pub days: Vec<TowerDay>,
    pub totals: Vec<TowerTotal>,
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

pub fn heat_level(secs: u64, max_secs: u64) -> u8 {
    if secs == 0 || max_secs == 0 {
        return 0;
    }
    let ratio = secs as f64 / max_secs as f64;
    if ratio <= 0.25 {
        1
    } else if ratio <= 0.50 {
        2
    } else if ratio <= 0.75 {
        3
    } else {
        4
    }
}

fn month_abbrev(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS[(month.clamp(1, 12) - 1) as usize]
}

pub fn past_year_heatmap(state: &StateFile, now: i64) -> Heatmap {
    let today = local_date(now);
    let current_monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let first_monday = current_monday - Duration::weeks((HEATMAP_WEEKS - 1) as i64);
    let mut weeks: Vec<Vec<HeatCell>> = Vec::with_capacity(HEATMAP_WEEKS);
    let mut month_labels: Vec<(usize, &'static str)> = Vec::new();
    for column in 0..HEATMAP_WEEKS {
        let monday = first_monday + Duration::weeks(column as i64);
        let mut cells = Vec::with_capacity(7);
        let mut first_of_month: Option<&'static str> = None;
        for row in 0..7 {
            let date = monday + Duration::days(row as i64);
            if date > today {
                break;
            }
            if column > 0 && date.day() == 1 {
                first_of_month = Some(month_abbrev(date.month()));
            }
            let day = day_key(date);
            let secs = state.day_log.get(&day).copied().unwrap_or(0);
            cells.push(HeatCell {
                day,
                secs,
                level: 0,
            });
        }
        if column == 0 {
            month_labels.push((0, month_abbrev(monday.month())));
        } else if let Some(abbrev) = first_of_month {
            if month_labels.last().map(|(_, last)| *last) != Some(abbrev) {
                month_labels.push((column, abbrev));
            }
        }
        weeks.push(cells);
    }

    let mut total_secs = 0u64;
    let mut active_days = 0usize;
    let mut max_secs = 0u64;
    for cell in weeks.iter().flatten() {
        total_secs = total_secs.saturating_add(cell.secs);
        if cell.secs > 0 {
            active_days += 1;
        }
        max_secs = max_secs.max(cell.secs);
    }
    for cell in weeks.iter_mut().flatten() {
        cell.level = heat_level(cell.secs, max_secs);
    }
    Heatmap {
        weeks,
        month_labels,
        total_secs,
        active_days,
    }
}

pub fn weekly_towers(state: &StateFile, now: i64) -> WeeklyTowers {
    let window = last_seven_days(state, now);
    let mut titles: BTreeMap<u64, &str> = BTreeMap::new();
    for task in &state.tasks {
        titles.entry(task.id).or_insert(task.title.as_str());
    }

    let mut day_maps: Vec<BTreeMap<String, u64>> = Vec::with_capacity(window.len());
    let mut older_days: Vec<u64> = Vec::with_capacity(window.len());
    let mut week_totals: BTreeMap<String, u64> = BTreeMap::new();
    let mut older_week = 0u64;
    for bar in &window {
        let mut by_label: BTreeMap<String, u64> = BTreeMap::new();
        for session in state
            .sessions
            .iter()
            .filter(|session| session.day == bar.day && session.secs > 0)
        {
            let label = match session.task_id {
                None => NO_TASK_LABEL.to_owned(),
                Some(id) => titles
                    .get(&id)
                    .map(|title| (*title).to_owned())
                    .unwrap_or_else(|| DELETED_TASK_LABEL.to_owned()),
            };
            let day_entry = by_label.entry(label.clone()).or_insert(0);
            *day_entry = day_entry.saturating_add(session.secs);
            let week_entry = week_totals.entry(label).or_insert(0);
            *week_entry = week_entry.saturating_add(session.secs);
        }
        let session_sum = by_label
            .values()
            .fold(0u64, |total, secs| total.saturating_add(*secs));
        let older = state
            .day_log
            .get(&bar.day)
            .copied()
            .unwrap_or(0)
            .saturating_sub(session_sum);
        older_week = older_week.saturating_add(older);
        day_maps.push(by_label);
        older_days.push(older);
    }

    let mut ordered: Vec<(String, u64)> = week_totals
        .into_iter()
        .filter(|(_, secs)| *secs > 0)
        .collect();
    ordered.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut totals: Vec<TowerTotal> = ordered
        .iter()
        .map(|(label, secs)| TowerTotal {
            label: label.clone(),
            secs: *secs,
            older: false,
        })
        .collect();
    if older_week > 0 {
        totals.push(TowerTotal {
            label: OLDER_FOCUS_LABEL.to_owned(),
            secs: older_week,
            older: true,
        });
    }

    let days = window
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let day_map = &day_maps[index];
            let mut segments: Vec<TowerSegment> = ordered
                .iter()
                .filter_map(|(label, _)| {
                    let secs = *day_map.get(label)?;
                    (secs > 0).then(|| TowerSegment {
                        label: label.clone(),
                        secs,
                        older: false,
                    })
                })
                .collect();
            let older = older_days[index];
            if older > 0 {
                segments.push(TowerSegment {
                    label: OLDER_FOCUS_LABEL.to_owned(),
                    secs: older,
                    older: true,
                });
            }
            let total_secs = segments
                .iter()
                .fold(0u64, |total, segment| total.saturating_add(segment.secs));
            TowerDay {
                day: bar.day.clone(),
                total_secs,
                segments,
            }
        })
        .collect();

    WeeklyTowers { days, totals }
}

pub fn stack_heights(secs: &[u64], total_px: f32) -> Vec<f32> {
    let mut heights = vec![0.0f32; secs.len()];
    if secs.is_empty() {
        return heights;
    }
    let rounded = total_px.max(0.0).round();
    if rounded.is_nan() || rounded <= 0.0 {
        return heights;
    }
    let target = rounded as usize;
    let total_secs: f64 = secs.iter().map(|&segment_secs| segment_secs as f64).sum();
    if target == 0 || total_secs <= 0.0 {
        return heights;
    }

    let mut px_heights = vec![0usize; secs.len()];
    let mut cumulative_secs = 0.0f64;
    let mut previous_px = 0usize;
    for (index, &segment_secs) in secs.iter().enumerate() {
        cumulative_secs += segment_secs as f64;
        let boundary = ((cumulative_secs / total_secs) * target as f64).round() as usize;
        px_heights[index] = boundary.saturating_sub(previous_px);
        previous_px = boundary;
    }

    let positive: Vec<usize> = secs
        .iter()
        .enumerate()
        .filter_map(|(index, &segment_secs)| (segment_secs > 0).then_some(index))
        .collect();
    if target >= positive.len() {
        for &index in &positive {
            if px_heights[index] > 0 {
                continue;
            }
            let mut donor = positive[0];
            for &candidate in &positive[1..] {
                if px_heights[candidate] > px_heights[donor] {
                    donor = candidate;
                }
            }
            px_heights[donor] -= 1;
            px_heights[index] = 1;
        }
    } else {
        let mut ranked = positive.clone();
        ranked.sort_by(|a, b| secs[*b].cmp(&secs[*a]).then_with(|| a.cmp(b)));
        for (position, &index) in ranked.iter().enumerate() {
            px_heights[index] = usize::from(position < target);
        }
    }

    for (index, height) in px_heights.into_iter().enumerate() {
        heights[index] = height as f32;
    }
    heights
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FocusSession, StateFile, Task};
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
            id: 0,
            counted_pomodoro: false,
            repeat_closed: false,
        }
    }

    fn task(id: u64, title: &str) -> Task {
        Task {
            id,
            title: title.to_owned(),
            done: false,
            created_at: 0,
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
        }
    }

    fn tower_session(day: &str, secs: u64, task_id: Option<u64>) -> FocusSession {
        FocusSession {
            day: day.to_owned(),
            secs,
            task_id,
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            id: 0,
            counted_pomodoro: false,
            repeat_closed: false,
        }
    }

    fn seg(label: &str, secs: u64, older: bool) -> TowerSegment {
        TowerSegment {
            label: label.to_owned(),
            secs,
            older,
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

    #[test]
    fn heat_level_scales_quarters_and_handles_zero_max() {
        assert_eq!(
            (heat_level(0, 100), heat_level(25, 100), heat_level(26, 100)),
            (0, 1, 2)
        );
        assert_eq!(
            (
                heat_level(50, 100),
                heat_level(51, 100),
                heat_level(75, 100)
            ),
            (2, 3, 3)
        );
        assert_eq!(
            (heat_level(76, 100), heat_level(100, 100), heat_level(5, 0)),
            (4, 4, 0)
        );
    }

    #[test]
    fn past_year_heatmap_spans_53_monday_first_weeks_through_today() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        for (day, secs) in [
            ("2026-01-03", 400),
            ("2025-12-31", 120),
            ("2025-12-30", 50),
            ("2025-01-01", 200),
            ("2025-06-01", 300),
            ("2024-12-29", 999),
            ("2026-01-04", 999),
        ] {
            state.day_log.insert(day.to_owned(), secs);
        }
        let heat = past_year_heatmap(&state, now);
        assert_eq!(heat.weeks.len(), 53);
        assert_eq!(heat.weeks[0].len(), 7);
        assert_eq!(heat.weeks[0][0].day, "2024-12-30");
        assert_eq!(
            heat.weeks[52]
                .iter()
                .map(|cell| cell.day.as_str())
                .collect::<Vec<_>>(),
            vec![
                "2025-12-29",
                "2025-12-30",
                "2025-12-31",
                "2026-01-01",
                "2026-01-02",
                "2026-01-03"
            ]
        );
        assert_eq!(heat.weeks.iter().map(Vec::len).sum::<usize>(), 370);
        assert_eq!(heat.total_secs, 1070);
        assert_eq!(heat.active_days, 5);
        assert_eq!(
            heat.month_labels,
            vec![
                (0, "Dec"),
                (4, "Feb"),
                (8, "Mar"),
                (13, "Apr"),
                (17, "May"),
                (21, "Jun"),
                (26, "Jul"),
                (30, "Aug"),
                (35, "Sep"),
                (39, "Oct"),
                (43, "Nov"),
                (48, "Dec"),
                (52, "Jan")
            ]
        );
        let cell = |day: &str| {
            heat.weeks
                .iter()
                .flatten()
                .find(|cell| cell.day == day)
                .cloned()
        };
        assert_eq!(
            cell("2026-01-03"),
            Some(HeatCell {
                day: "2026-01-03".into(),
                secs: 400,
                level: 4,
            })
        );
        assert_eq!(cell("2025-06-01").map(|c| c.level), Some(3));
        assert_eq!(cell("2025-01-01").map(|c| c.level), Some(2));
        assert_eq!(cell("2025-12-31").map(|c| c.level), Some(2));
        assert_eq!(cell("2025-12-30").map(|c| c.level), Some(1));
        assert_eq!(
            cell("2025-01-02"),
            Some(HeatCell {
                day: "2025-01-02".into(),
                secs: 0,
                level: 0,
            })
        );
        assert_eq!(cell("2024-12-29"), None);

        let empty = past_year_heatmap(&StateFile::default(), now);
        assert_eq!(empty.weeks.len(), 53);
        assert_eq!(empty.weeks.iter().map(Vec::len).sum::<usize>(), 370);
        assert!(empty
            .weeks
            .iter()
            .flatten()
            .all(|cell| cell.secs == 0 && cell.level == 0));
        assert_eq!(empty.total_secs, 0);
        assert_eq!(empty.active_days, 0);
    }

    #[test]
    fn weekly_towers_stack_task_labels_older_focus_and_totals() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile {
            tasks: vec![task(1, "Write spec"), task(2, "Review PR")],
            sessions: vec![
                tower_session("2026-01-03", 60, Some(1)),
                tower_session("2026-01-03", 30, Some(1)),
                tower_session("2026-01-03", 30, Some(2)),
                tower_session("2026-01-03", 20, None),
                tower_session("2026-01-03", 10, Some(99)),
                tower_session("2026-01-03", 0, Some(1)),
                tower_session("2026-01-02", 120, Some(1)),
                tower_session("2026-01-02", 15, None),
                tower_session("2026-01-01", 300, Some(2)),
            ],
            ..Default::default()
        };
        state.day_log.insert("2026-01-03".into(), 100);
        state.day_log.insert("2026-01-02".into(), 200);
        state.day_log.insert("2026-01-01".into(), 300);
        state.day_log.insert("2025-12-31".into(), 120);

        let towers = weekly_towers(&state, now);
        assert_eq!(
            towers
                .days
                .iter()
                .map(|day| day.day.as_str())
                .collect::<Vec<_>>(),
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
            towers
                .days
                .iter()
                .map(|day| day.total_secs)
                .collect::<Vec<_>>(),
            vec![0, 0, 0, 120, 300, 200, 150]
        );
        assert_eq!(towers.days[3].segments, vec![seg("Older focus", 120, true)]);
        assert_eq!(towers.days[4].segments, vec![seg("Review PR", 300, false)]);
        assert_eq!(
            towers.days[5].segments,
            vec![
                seg("Write spec", 120, false),
                seg("No task", 15, false),
                seg("Older focus", 65, true),
            ]
        );
        assert_eq!(
            towers.days[6].segments,
            vec![
                seg("Review PR", 30, false),
                seg("Write spec", 90, false),
                seg("No task", 20, false),
                seg("Deleted task", 10, false),
            ]
        );
        assert_eq!(
            towers.totals,
            vec![
                TowerTotal {
                    label: "Review PR".into(),
                    secs: 330,
                    older: false,
                },
                TowerTotal {
                    label: "Write spec".into(),
                    secs: 210,
                    older: false,
                },
                TowerTotal {
                    label: "No task".into(),
                    secs: 35,
                    older: false,
                },
                TowerTotal {
                    label: "Deleted task".into(),
                    secs: 10,
                    older: false,
                },
                TowerTotal {
                    label: "Older focus".into(),
                    secs: 185,
                    older: true,
                },
            ]
        );
    }

    #[test]
    fn weekly_towers_merge_labels_tie_break_and_ignore_zero_sessions() {
        let now = local_ts(2026, 1, 3);
        let state = StateFile {
            tasks: vec![
                task(1, "Shared"),
                task(2, "Shared"),
                task(3, "Zeta"),
                task(4, "alpha"),
            ],
            sessions: vec![
                tower_session("2026-01-03", 60, Some(1)),
                tower_session("2026-01-03", 30, Some(2)),
                tower_session("2026-01-03", 10, Some(98)),
                tower_session("2026-01-03", 5, Some(99)),
                tower_session("2026-01-03", 7, None),
                tower_session("2026-01-03", 3, None),
                tower_session("2026-01-02", 60, Some(3)),
                tower_session("2026-01-02", 60, Some(4)),
            ],
            ..Default::default()
        };
        let towers = weekly_towers(&state, now);
        let labels: Vec<&str> = towers
            .totals
            .iter()
            .map(|total| total.label.as_str())
            .collect();
        assert_eq!(
            labels,
            vec!["Shared", "Zeta", "alpha", "Deleted task", "No task"]
        );
        assert_eq!(towers.totals[0].secs, 90);
        assert_eq!(
            towers.days[5].segments,
            vec![seg("Zeta", 60, false), seg("alpha", 60, false)]
        );
        assert_eq!(
            towers.days[6].segments,
            vec![
                seg("Shared", 90, false),
                seg("Deleted task", 15, false),
                seg("No task", 10, false),
            ]
        );

        let mut zeros = StateFile::default();
        zeros.tasks.push(task(1, "Write spec"));
        zeros.sessions.push(tower_session("2026-01-03", 0, Some(1)));
        let empty = weekly_towers(&zeros, now);
        assert_eq!(empty.days.len(), 7);
        assert!(empty
            .days
            .iter()
            .all(|day| day.total_secs == 0 && day.segments.is_empty()));
        assert!(empty.totals.is_empty());
    }

    #[test]
    fn stack_heights_apportions_exact_pixels_with_one_px_floor() {
        assert_eq!(stack_heights(&[], 100.0), Vec::<f32>::new());
        assert_eq!(stack_heights(&[10, 20, 30], 100.0), vec![17.0, 33.0, 50.0]);
        assert_eq!(stack_heights(&[1000, 1, 1], 100.0), vec![98.0, 1.0, 1.0]);
        assert_eq!(stack_heights(&[1, 10, 5], 2.0), vec![0.0, 1.0, 1.0]);
        assert_eq!(stack_heights(&[10, 0], 10.0), vec![10.0, 0.0]);
        assert_eq!(stack_heights(&[5, 5], 0.0), vec![0.0, 0.0]);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EstimateRow {
    pub title: String,
    pub estimate_secs: u64,
    pub logged_secs: u64,
    pub ratio: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EstimateAccuracy {
    pub done_count: usize,
    pub estimate_secs: u64,
    pub logged_secs: u64,
    /// Total logged over total estimated, across done tasks.
    pub ratio: f32,
    pub median_ratio: f32,
    /// Done tasks sorted by how far the ratio is from 1, worst first.
    pub rows: Vec<EstimateRow>,
    /// Open tasks that have already logged more than their estimate.
    pub open_over: usize,
}

/// Accuracy over done tasks that carry an estimate. Open tasks are excluded
/// from the ratio because their logged time is still growing; they only
/// contribute the over-estimate count. `None` when no task has an estimate.
pub fn estimate_accuracy(state: &StateFile) -> Option<EstimateAccuracy> {
    let mut rows: Vec<EstimateRow> = Vec::new();
    let mut open_over = 0;
    let mut any_estimate = false;
    for task in &state.tasks {
        let Some(mins) = task.estimate_mins else {
            continue;
        };
        any_estimate = true;
        let estimate_secs = mins as u64 * 60;
        if task.done {
            rows.push(EstimateRow {
                title: task.title.clone(),
                estimate_secs,
                logged_secs: task.logged_secs,
                ratio: task.logged_secs as f32 / estimate_secs as f32,
            });
        } else if task.logged_secs > estimate_secs {
            open_over += 1;
        }
    }
    if !any_estimate {
        return None;
    }
    let estimate_secs = rows
        .iter()
        .fold(0u64, |total, row| total.saturating_add(row.estimate_secs));
    let logged_secs = rows
        .iter()
        .fold(0u64, |total, row| total.saturating_add(row.logged_secs));
    let ratio = if estimate_secs > 0 {
        logged_secs as f32 / estimate_secs as f32
    } else {
        0.0
    };
    let mut ratios: Vec<f32> = rows.iter().map(|row| row.ratio).collect();
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_ratio = match ratios.len() {
        0 => 0.0,
        n if n % 2 == 1 => ratios[n / 2],
        n => (ratios[n / 2 - 1] + ratios[n / 2]) / 2.0,
    };
    rows.sort_by(|a, b| {
        (b.ratio - 1.0)
            .abs()
            .partial_cmp(&(a.ratio - 1.0).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Some(EstimateAccuracy {
        done_count: rows.len(),
        estimate_secs,
        logged_secs,
        ratio,
        median_ratio,
        rows,
        open_over,
    })
}

#[cfg(test)]
mod accuracy_tests {
    use super::*;
    use crate::model::Task;

    fn task(id: u64, done: bool, logged_secs: u64, estimate_mins: Option<u32>) -> Task {
        Task {
            id,
            title: format!("Task {id}"),
            done,
            created_at: 0,
            logged_secs,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins,
            due: None,
            repeat: None,
            remind_mins: None,
            done_at: None,
            archived: false,
            reminded_for: None,
        }
    }

    #[test]
    fn accuracy_uses_done_tasks_and_counts_open_overruns() {
        let mut state = StateFile::default();
        assert!(estimate_accuracy(&state).is_none());
        state.tasks = vec![
            task(1, true, 5400, Some(60)),  // 1.5x
            task(2, true, 1800, Some(60)),  // 0.5x
            task(3, true, 3600, Some(60)),  // 1.0x
            task(4, false, 7200, Some(60)), // open, over
            task(5, false, 600, Some(60)),  // open, under
            task(6, true, 9999, None),      // no estimate, ignored
        ];
        let accuracy = estimate_accuracy(&state).unwrap();
        assert_eq!(accuracy.done_count, 3);
        assert_eq!(accuracy.estimate_secs, 10_800);
        assert_eq!(accuracy.logged_secs, 10_800);
        assert!((accuracy.ratio - 1.0).abs() < 0.001);
        assert!((accuracy.median_ratio - 1.0).abs() < 0.001);
        assert_eq!(accuracy.open_over, 1);
        // Worst deviation first: 1.5x and 0.5x before the exact one.
        assert_eq!(accuracy.rows[2].title, "Task 3");
    }

    #[test]
    fn accuracy_logged_total_saturates_on_extreme_imported_values() {
        let state = StateFile {
            tasks: vec![
                task(1, true, u64::MAX, Some(60)),
                task(2, true, u64::MAX, Some(60)),
            ],
            ..Default::default()
        };
        let accuracy = estimate_accuracy(&state).unwrap();
        assert_eq!(accuracy.logged_secs, u64::MAX);
        assert_eq!(accuracy.estimate_secs, 7200);
        assert!(accuracy.ratio.is_finite());
        assert!(accuracy.rows.iter().all(|row| row.ratio.is_finite()));
    }
}
