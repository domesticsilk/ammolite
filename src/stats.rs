use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Utc};

use crate::model::{PlannedDay, StateFile, Task};
use crate::timer::Mode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatsRange {
    #[default]
    Today,
    SevenDays,
    ThirtyDays,
    AllTime,
}

impl StatsRange {
    pub const ALL: [StatsRange; 4] = [
        StatsRange::Today,
        StatsRange::SevenDays,
        StatsRange::ThirtyDays,
        StatsRange::AllTime,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StatsRange::Today => "Today",
            StatsRange::SevenDays => "7 days",
            StatsRange::ThirtyDays => "30 days",
            StatsRange::AllTime => "All time",
        }
    }

    pub fn adjacent(self, delta: i32) -> StatsRange {
        let index = self as i32;
        StatsRange::ALL[(index + delta).rem_euclid(StatsRange::ALL.len() as i32) as usize]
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
        StatsRange::ThirtyDays => 30,
        StatsRange::AllTime => return None,
    };
    Some(
        (0..days)
            .map(|back| day_key(today - Duration::days(back)))
            .collect(),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanActualDay {
    pub date: NaiveDate,
    pub planned: Option<PlannedDay>,
    pub actual_secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanActual {
    pub days: Vec<PlanActualDay>,
    pub planned_mins: u32,
    pub actual_secs: u64,
    pub recorded_days: usize,
    pub window_days: usize,
    pub without_estimate: u32,
    pub adherence_percent: Option<u32>,
    pub first_recorded: Option<NaiveDate>,
}

/// Sum planned minutes and unestimated tasks due on `day` (open and done, excluding archived).
pub fn planned_for_day(tasks: &[Task], day: &str) -> PlannedDay {
    let mut planned_mins = 0u32;
    let mut without_estimate = 0u32;
    for task in tasks {
        if task.archived || task.due.as_deref() != Some(day) {
            continue;
        }
        match task.estimate_mins {
            Some(mins) => planned_mins = planned_mins.saturating_add(mins),
            None => without_estimate = without_estimate.saturating_add(1),
        }
    }
    PlannedDay {
        planned_mins,
        without_estimate,
    }
}

/// Upsert today's live plan snapshot into `state.plan_snapshots`.
pub fn record_plan_snapshot(state: &mut StateFile, today: NaiveDate) {
    let key = day_key(today);
    let snapshot = planned_for_day(&state.tasks, &key);
    state.plan_snapshots.insert(key, snapshot);
}

fn adherence_percent(actual_secs: u64, planned_mins: u32) -> Option<u32> {
    if planned_mins == 0 {
        return None;
    }
    let denom = u128::from(planned_mins) * 60;
    let numer = u128::from(actual_secs) * 100;
    // `denom` is a multiple of 60 (even), so `denom / 2` gives exact round half up.
    let rounded = (numer + denom / 2) / denom;
    Some(u32::try_from(rounded).unwrap_or(u32::MAX))
}

/// Compare planned minutes against recorded focus time for `range`.
/// Today always counts as recorded using live tasks. Past days use persisted snapshots only.
/// Totals and adherence cover recorded days only. `first_recorded` is the earliest date among
/// valid persisted snapshots and today's live plan.
pub fn plan_vs_actual(state: &StateFile, range: StatsRange, now: i64) -> PlanActual {
    let today = local_date(now);
    let dates: Vec<NaiveDate> = match range {
        StatsRange::Today => vec![today],
        StatsRange::SevenDays => (0..7)
            .rev()
            .map(|back| today - Duration::days(back))
            .collect(),
        StatsRange::ThirtyDays => (0..30)
            .rev()
            .map(|back| today - Duration::days(back))
            .collect(),
        StatsRange::AllTime => {
            let mut all: BTreeSet<NaiveDate> = state
                .plan_snapshots
                .keys()
                .filter_map(|key| NaiveDate::parse_from_str(key, "%Y-%m-%d").ok())
                .collect();
            all.insert(today);
            all.into_iter().collect()
        }
    };

    let mut actual_by_day: BTreeMap<&str, u64> = BTreeMap::new();
    for session in &state.sessions {
        let entry = actual_by_day.entry(session.day.as_str()).or_insert(0);
        *entry = entry.saturating_add(session.secs);
    }

    let mut days = Vec::with_capacity(dates.len());
    let mut planned_mins = 0u32;
    let mut recorded_actual_secs = 0u64;
    let mut recorded_days = 0usize;
    let mut without_estimate = 0u32;

    for date in dates {
        let key = day_key(date);
        let planned = if date == today {
            Some(planned_for_day(&state.tasks, &key))
        } else {
            state.plan_snapshots.get(&key).copied()
        };
        let actual_secs = actual_by_day.get(key.as_str()).copied().unwrap_or(0);
        if let Some(plan) = planned {
            planned_mins = planned_mins.saturating_add(plan.planned_mins);
            without_estimate = without_estimate.saturating_add(plan.without_estimate);
            recorded_days += 1;
            recorded_actual_secs = recorded_actual_secs.saturating_add(actual_secs);
        }
        days.push(PlanActualDay {
            date,
            planned,
            actual_secs,
        });
    }

    let window_days = days.len();
    let first_recorded = state
        .plan_snapshots
        .keys()
        .filter_map(|key| NaiveDate::parse_from_str(key, "%Y-%m-%d").ok())
        .chain(std::iter::once(today))
        .min();

    PlanActual {
        days,
        planned_mins,
        actual_secs: recorded_actual_secs,
        recorded_days,
        window_days,
        without_estimate,
        adherence_percent: adherence_percent(recorded_actual_secs, planned_mins),
        first_recorded,
    }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Highlights {
    pub previous_secs: Option<u64>,
    pub best_day: Option<DayBar>,
    pub active_days: usize,
    pub average_secs: u64,
    pub current_streak: usize,
    pub longest_streak: usize,
    pub pomodoros: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopTaskRow {
    pub label: String,
    pub secs: u64,
}

fn previous_day_keys(range: StatsRange, now: i64) -> Option<BTreeSet<String>> {
    let today = local_date(now);
    let (recent_back, older_back) = match range {
        StatsRange::Today => (1, 1),
        StatsRange::SevenDays => (7, 13),
        StatsRange::ThirtyDays => (30, 59),
        StatsRange::AllTime => return None,
    };
    Some(
        (recent_back..=older_back)
            .map(|back| day_key(today - Duration::days(back)))
            .collect(),
    )
}

fn parse_day(day: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()
}

pub fn highlights(state: &StateFile, range: StatsRange, now: i64) -> Highlights {
    let days = range_days(range, now);
    let in_range = |day: &str| match &days {
        Some(set) => set.contains(day),
        None => true,
    };
    let previous_secs = previous_day_keys(range, now).map(|previous| {
        state
            .day_log
            .iter()
            .filter(|(day, _)| previous.contains(day.as_str()))
            .fold(0u64, |total, (_, &secs)| total.saturating_add(secs))
    });

    let mut general_secs = 0u64;
    let mut active_days = 0usize;
    let mut best: Option<(NaiveDate, &str, u64)> = None;
    let mut active_dates: BTreeSet<NaiveDate> = BTreeSet::new();
    for (day, &secs) in &state.day_log {
        if secs == 0 {
            continue;
        }
        let Some(date) = parse_day(day) else {
            continue;
        };
        active_dates.insert(date);
        if !in_range(day) {
            continue;
        }
        general_secs = general_secs.saturating_add(secs);
        active_days = active_days.saturating_add(1);
        let better = match best {
            None => true,
            Some((best_date, _, best_secs)) => {
                secs > best_secs || (secs == best_secs && date > best_date)
            }
        };
        if better {
            best = Some((date, day.as_str(), secs));
        }
    }

    let today = local_date(now);
    let yesterday = today - Duration::days(1);
    let mut cursor = if active_dates.contains(&today) {
        Some(today)
    } else {
        active_dates.contains(&yesterday).then_some(yesterday)
    };
    let mut current_streak = 0usize;
    while let Some(date) = cursor {
        if !active_dates.contains(&date) {
            break;
        }
        current_streak = current_streak.saturating_add(1);
        cursor = date.pred_opt();
    }

    let mut longest_streak = 0usize;
    let mut run = 0usize;
    let mut previous_date: Option<NaiveDate> = None;
    for &date in &active_dates {
        run = match previous_date {
            Some(previous) if previous.succ_opt() == Some(date) => run.saturating_add(1),
            _ => 1,
        };
        longest_streak = longest_streak.max(run);
        previous_date = Some(date);
    }

    let pomodoros = state
        .sessions
        .iter()
        .filter(|session| session.counted_pomodoro && in_range(&session.day))
        .count();
    let average_secs = if active_days > 0 {
        general_secs / active_days as u64
    } else {
        0
    };

    Highlights {
        previous_secs,
        best_day: best.map(|(_, day, secs)| DayBar {
            day: day.to_owned(),
            secs,
        }),
        active_days,
        average_secs,
        current_streak,
        longest_streak,
        pomodoros,
    }
}

pub fn top_tasks(state: &StateFile, range: StatsRange, now: i64, limit: usize) -> Vec<TopTaskRow> {
    let days = range_days(range, now);
    let in_range = |day: &str| days.as_ref().is_none_or(|set| set.contains(day));
    let mut totals: BTreeMap<String, u64> = BTreeMap::new();
    for session in &state.sessions {
        if session.secs == 0 || !in_range(&session.day) {
            continue;
        }
        let label = match session.task_id {
            None => NO_TASK_LABEL,
            Some(id) => state
                .tasks
                .iter()
                .find(|task| task.id == id)
                .map(|task| task.title.as_str())
                .unwrap_or(DELETED_TASK_LABEL),
        };
        let entry = totals.entry(label.to_owned()).or_insert(0);
        *entry = entry.saturating_add(session.secs);
    }
    let mut rows: Vec<TopTaskRow> = totals
        .into_iter()
        .map(|(label, secs)| TopTaskRow { label, secs })
        .collect();
    rows.sort_by(|a, b| b.secs.cmp(&a.secs).then_with(|| a.label.cmp(&b.label)));
    rows.truncate(limit);
    rows
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekdayBar {
    pub label: &'static str,
    pub long_label: &'static str,
    pub secs: u64,
    pub active_days: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekdayRhythm {
    pub days: [WeekdayBar; 7],
    pub total_secs: u64,
    pub active_days: usize,
    pub max_secs: u64,
}

pub fn weekday_rhythm(state: &StateFile) -> WeekdayRhythm {
    const LABELS: [(&str, &str); 7] = [
        ("Mon", "Monday"),
        ("Tue", "Tuesday"),
        ("Wed", "Wednesday"),
        ("Thu", "Thursday"),
        ("Fri", "Friday"),
        ("Sat", "Saturday"),
        ("Sun", "Sunday"),
    ];
    let mut days = LABELS.map(|(label, long_label)| WeekdayBar {
        label,
        long_label,
        secs: 0,
        active_days: 0,
    });
    let mut total_secs = 0u64;
    let mut active_days = 0usize;
    for (day, &secs) in &state.day_log {
        if secs == 0 {
            continue;
        }
        let Some(date) = parse_day(day) else {
            continue;
        };
        let bar = &mut days[date.weekday().num_days_from_monday() as usize];
        bar.secs = bar.secs.saturating_add(secs);
        bar.active_days = bar.active_days.saturating_add(1);
        total_secs = total_secs.saturating_add(secs);
        active_days = active_days.saturating_add(1);
    }
    let max_secs = days.iter().map(|day| day.secs).max().unwrap_or(0);
    WeekdayRhythm {
        days,
        total_secs,
        active_days,
        max_secs,
    }
}

pub const HEATMAP_WEEKS: usize = 53;
pub const OLDER_FOCUS_LABEL: &str = "Older focus";
pub const NO_TASK_LABEL: &str = "No task";
pub const DELETED_TASK_LABEL: &str = "Deleted task";
pub const NO_TAG_LABEL: &str = "No tag";

pub const MIX_TICKS: u32 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeMixKind {
    Pomodoro,
    Flowtime,
    Countdown,
    OlderFocus,
}

impl ModeMixKind {
    pub const ALL: [ModeMixKind; 4] = [
        ModeMixKind::Pomodoro,
        ModeMixKind::Flowtime,
        ModeMixKind::Countdown,
        ModeMixKind::OlderFocus,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ModeMixKind::Pomodoro => "Pomodoro",
            ModeMixKind::Flowtime => "Flowtime",
            ModeMixKind::Countdown => "Countdown",
            ModeMixKind::OlderFocus => OLDER_FOCUS_LABEL,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeMixSlice {
    pub kind: ModeMixKind,
    pub secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeMix {
    pub slices: Vec<ModeMixSlice>,
    pub total_secs: u64,
}

impl ModeMix {
    pub fn top_slice(&self) -> Option<&ModeMixSlice> {
        let mut top: Option<&ModeMixSlice> = None;
        for slice in &self.slices {
            match top {
                Some(current) if slice.secs <= current.secs => {}
                _ => top = Some(slice),
            }
        }
        top
    }
}

pub fn mode_mix(state: &StateFile, range: StatsRange, now: i64) -> ModeMix {
    let days = range_days(range, now);
    let in_range = |day: &str| days.as_ref().is_none_or(|set| set.contains(day));
    let mut by_mode = [0u64; 3];
    for session in &state.sessions {
        if session.secs == 0 || !in_range(&session.day) {
            continue;
        }
        let index = match session.mode {
            Mode::Pomodoro => 0,
            Mode::Flowtime => 1,
            Mode::Countdown => 2,
        };
        by_mode[index] = by_mode[index].saturating_add(session.secs);
    }
    let legacy_secs = summarize(state, range, now).legacy_secs;
    let mut slices = Vec::new();
    for kind in ModeMixKind::ALL {
        let secs = match kind {
            ModeMixKind::Pomodoro => by_mode[0],
            ModeMixKind::Flowtime => by_mode[1],
            ModeMixKind::Countdown => by_mode[2],
            ModeMixKind::OlderFocus => legacy_secs,
        };
        if secs > 0 {
            slices.push(ModeMixSlice { kind, secs });
        }
    }
    let total_secs = slices
        .iter()
        .fold(0u64, |total, slice| total.saturating_add(slice.secs));
    ModeMix { slices, total_secs }
}

pub fn apportion_mix_ticks(secs: &[u64], total_ticks: u32) -> Vec<u32> {
    let mut ticks = vec![0u32; secs.len()];
    if total_ticks == 0 {
        return ticks;
    }
    let total: u128 = secs.iter().fold(0u128, |sum, &slice_secs| {
        sum.saturating_add(slice_secs as u128)
    });
    if total == 0 {
        return ticks;
    }
    let target = total_ticks as u128;
    let mut counts = Vec::with_capacity(secs.len());
    let mut remainders = Vec::with_capacity(secs.len());
    let mut ceils = Vec::with_capacity(secs.len());
    let mut sum = 0u128;
    for &slice_secs in secs {
        let numerator = slice_secs as u128 * target;
        let floor = (numerator / total) as u32;
        remainders.push(numerator % total);
        ceils.push(numerator.div_ceil(total) as u64);
        let count = if slice_secs > 0 { floor.max(1) } else { 0 };
        counts.push(count);
        sum += count as u128;
    }
    while sum > target {
        let mut donor: Option<usize> = None;
        for (index, &count) in counts.iter().enumerate() {
            if count > 1 && donor.is_none_or(|best| count > counts[best]) {
                donor = Some(index);
            }
        }
        let Some(donor) = donor else {
            break;
        };
        counts[donor] -= 1;
        sum -= 1;
    }
    while sum < target {
        let mut best: Option<usize> = None;
        for (index, &count) in counts.iter().enumerate() {
            if secs[index] == 0 || count as u64 >= ceils[index] {
                continue;
            }
            if best.is_none_or(|current| remainders[index] > remainders[current]) {
                best = Some(index);
            }
        }
        let Some(best) = best else {
            break;
        };
        counts[best] += 1;
        sum += 1;
    }
    ticks.copy_from_slice(&counts);
    ticks
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionLengthRow {
    pub mode: Mode,
    pub count: usize,
    pub min_secs: u64,
    pub median_secs: u64,
    pub max_secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionLengths {
    pub rows: Vec<SessionLengthRow>,
    pub axis_max_secs: u64,
}

pub fn session_lengths(state: &StateFile, range: StatsRange, now: i64) -> SessionLengths {
    let days = range_days(range, now);
    let in_range = |day: &str| days.as_ref().is_none_or(|set| set.contains(day));
    let mut durations: [Vec<u64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for session in &state.sessions {
        if session.secs == 0 || !in_range(&session.day) {
            continue;
        }
        let index = match session.mode {
            Mode::Pomodoro => 0,
            Mode::Flowtime => 1,
            Mode::Countdown => 2,
        };
        durations[index].push(session.secs);
    }
    let mut rows = Vec::new();
    for (index, mode) in [Mode::Pomodoro, Mode::Flowtime, Mode::Countdown]
        .into_iter()
        .enumerate()
    {
        let mut values = std::mem::take(&mut durations[index]);
        if values.is_empty() {
            continue;
        }
        values.sort_unstable();
        let count = values.len();
        let median_secs = if count % 2 == 1 {
            values[count / 2]
        } else {
            let a = values[count / 2 - 1] as u128;
            let b = values[count / 2] as u128;
            ((a + b) / 2).min(u64::MAX as u128) as u64
        };
        rows.push(SessionLengthRow {
            mode,
            count,
            min_secs: values[0],
            median_secs,
            max_secs: values[count - 1],
        });
    }
    let axis_max_secs = rows
        .iter()
        .map(|row| row.max_secs)
        .max()
        .map_or(0, nice_session_axis);
    SessionLengths {
        rows,
        axis_max_secs,
    }
}

const SESSION_AXIS_LADDER_MINS: [u64; 13] =
    [5, 10, 15, 30, 45, 60, 90, 120, 180, 240, 360, 480, 720];

pub fn nice_session_axis(max_secs: u64) -> u64 {
    if max_secs == 0 {
        return 0;
    }
    let minutes = max_secs.div_ceil(60);
    if minutes <= 720 {
        for step in SESSION_AXIS_LADDER_MINS {
            if minutes <= step {
                return step * 60;
            }
        }
    }
    minutes.div_ceil(60).saturating_mul(3600)
}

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

/// Every tag that can segment Weekly towers: tags on tasks plus tags
/// recorded on sessions in the tower window (so a deleted task's tags stay
/// selectable). Alphabetical, deduplicated.
pub fn tower_tags(state: &StateFile, now: i64) -> Vec<String> {
    let window: BTreeSet<String> = last_seven_days(state, now)
        .into_iter()
        .map(|bar| bar.day)
        .collect();
    let mut tags: BTreeSet<String> = BTreeSet::new();
    for task in &state.tasks {
        tags.extend(task.tags.iter().cloned());
    }
    for session in &state.sessions {
        if window.contains(&session.day) {
            tags.extend(session.tags.iter().cloned());
        }
    }
    tags.into_iter().collect()
}

/// Weekly towers segmented by tag. A session counts once, under the first
/// tag on its task that is not hidden (task tag order); when the task is
/// gone, the tags recorded on the session itself are used the same way.
/// Sessions with no visible tag land in `No tag`. Day-log time with no
/// session stays `Older focus`, hatched, as before.
pub fn weekly_towers(state: &StateFile, now: i64) -> WeeklyTowers {
    let window = last_seven_days(state, now);
    let hidden: BTreeSet<&str> = state
        .settings
        .hidden_tower_tags
        .iter()
        .map(String::as_str)
        .collect();
    let mut task_tags: BTreeMap<u64, &[String]> = BTreeMap::new();
    for task in &state.tasks {
        task_tags.entry(task.id).or_insert(task.tags.as_slice());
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
            let tags: &[String] = match session.task_id.and_then(|id| task_tags.get(&id)) {
                Some(tags) => tags,
                None => session.tags.as_slice(),
            };
            let label = tags
                .iter()
                .find(|tag| !hidden.contains(tag.as_str()))
                .map(|tag| format!("#{tag}"))
                .unwrap_or_else(|| NO_TAG_LABEL.to_owned());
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
    ordered.sort_by(|a, b| {
        let a_no_tag = a.0 == NO_TAG_LABEL;
        let b_no_tag = b.0 == NO_TAG_LABEL;
        a_no_tag
            .cmp(&b_no_tag)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.0.cmp(&b.0))
    });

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
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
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

    fn planned_task(
        id: u64,
        due: Option<&str>,
        estimate_mins: Option<u32>,
        archived: bool,
    ) -> Task {
        Task {
            id,
            title: format!("Task {id}"),
            done: false,
            created_at: 0,
            logged_secs: 0,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins,
            due: due.map(str::to_owned),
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
    fn planned_for_day_sums_open_and_done_skips_archived_and_other_days() {
        let mut done = planned_task(2, Some("2026-01-03"), Some(25), false);
        done.done = true;
        let tasks = vec![
            planned_task(1, Some("2026-01-03"), Some(40), false),
            done,
            planned_task(3, Some("2026-01-03"), None, false),
            planned_task(4, Some("2026-01-03"), Some(90), true),
            planned_task(5, Some("2026-01-04"), Some(60), false),
            planned_task(6, None, Some(30), false),
        ];
        assert_eq!(
            planned_for_day(&tasks, "2026-01-03"),
            PlannedDay {
                planned_mins: 65,
                without_estimate: 1,
            }
        );

        let saturating = vec![
            planned_task(1, Some("2026-01-03"), Some(u32::MAX - 5), false),
            planned_task(2, Some("2026-01-03"), Some(20), false),
        ];
        assert_eq!(
            planned_for_day(&saturating, "2026-01-03").planned_mins,
            u32::MAX
        );
    }

    #[test]
    fn record_plan_snapshot_upserts_today() {
        let mut state = StateFile::default();
        let today = NaiveDate::from_ymd_opt(2026, 1, 3).unwrap();
        state
            .tasks
            .push(planned_task(1, Some("2026-01-03"), Some(30), false));
        record_plan_snapshot(&mut state, today);
        assert_eq!(
            state.plan_snapshots.get("2026-01-03").copied(),
            Some(PlannedDay {
                planned_mins: 30,
                without_estimate: 0,
            })
        );

        state
            .tasks
            .push(planned_task(2, Some("2026-01-03"), None, false));
        state
            .tasks
            .push(planned_task(3, Some("2026-01-03"), Some(15), false));
        record_plan_snapshot(&mut state, today);
        assert_eq!(
            state.plan_snapshots.get("2026-01-03").copied(),
            Some(PlannedDay {
                planned_mins: 45,
                without_estimate: 1,
            })
        );
    }

    #[test]
    fn plan_vs_actual_windows_and_all_time() {
        let now = local_ts(2026, 1, 10);
        let mut state = StateFile::default();
        state.plan_snapshots.insert(
            "2025-12-01".to_owned(),
            PlannedDay {
                planned_mins: 60,
                without_estimate: 0,
            },
        );
        state.plan_snapshots.insert(
            "2026-01-08".to_owned(),
            PlannedDay {
                planned_mins: 30,
                without_estimate: 1,
            },
        );
        state
            .tasks
            .push(planned_task(1, Some("2026-01-10"), Some(45), false));

        let today_res = plan_vs_actual(&state, StatsRange::Today, now);
        assert_eq!(today_res.window_days, 1);
        assert_eq!(today_res.recorded_days, 1);
        assert_eq!(today_res.planned_mins, 45);
        assert_eq!(
            today_res.first_recorded,
            NaiveDate::from_ymd_opt(2025, 12, 1)
        );

        let seven = plan_vs_actual(&state, StatsRange::SevenDays, now);
        assert_eq!(seven.window_days, 7);
        assert_eq!(seven.recorded_days, 2);
        assert_eq!(seven.planned_mins, 75);
        assert_eq!(seven.without_estimate, 1);
        assert_eq!(
            seven.days.first().unwrap().date,
            NaiveDate::from_ymd_opt(2026, 1, 4).unwrap()
        );
        assert_eq!(
            seven.days.last().unwrap().date,
            NaiveDate::from_ymd_opt(2026, 1, 10).unwrap()
        );

        let thirty = plan_vs_actual(&state, StatsRange::ThirtyDays, now);
        assert_eq!(thirty.window_days, 30);
        assert_eq!(thirty.recorded_days, 2);

        let all = plan_vs_actual(&state, StatsRange::AllTime, now);
        assert_eq!(all.window_days, 3);
        assert_eq!(all.recorded_days, 3);
        assert_eq!(all.planned_mins, 135);
        assert_eq!(
            all.days.iter().map(|d| d.date).collect::<Vec<_>>(),
            vec![
                NaiveDate::from_ymd_opt(2025, 12, 1).unwrap(),
                NaiveDate::from_ymd_opt(2026, 1, 8).unwrap(),
                NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(),
            ]
        );
    }

    #[test]
    fn plan_vs_actual_excludes_unrecorded_from_totals_and_ratio() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        state.plan_snapshots.insert(
            "2026-01-01".to_owned(),
            PlannedDay {
                planned_mins: 60,
                without_estimate: 0,
            },
        );
        state
            .tasks
            .push(planned_task(1, Some("2026-01-03"), Some(60), false));
        state.sessions = vec![
            session("2026-01-01", 1800, &[]),
            session("2026-01-02", 3600, &[]),
            session("2026-01-03", 1800, &[]),
        ];

        let res = plan_vs_actual(&state, StatsRange::SevenDays, now);
        assert_eq!(res.recorded_days, 2);
        assert_eq!(res.planned_mins, 120);
        assert_eq!(res.actual_secs, 3600);
        assert_eq!(res.adherence_percent, Some(50));

        let unrecorded = res
            .days
            .iter()
            .find(|d| d.date == NaiveDate::from_ymd_opt(2026, 1, 2).unwrap())
            .unwrap();
        assert_eq!(unrecorded.planned, None);
        assert_eq!(unrecorded.actual_secs, 3600);
    }

    #[test]
    fn plan_vs_actual_zero_plan_none_and_over_100_uncapped() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile {
            sessions: vec![session("2026-01-03", 5400, &[])],
            ..StateFile::default()
        };

        let zero = plan_vs_actual(&state, StatsRange::Today, now);
        assert_eq!(zero.planned_mins, 0);
        assert_eq!(zero.adherence_percent, None);
        assert_eq!(zero.first_recorded, NaiveDate::from_ymd_opt(2026, 1, 3));

        state
            .tasks
            .push(planned_task(1, Some("2026-01-03"), Some(60), false));
        let over = plan_vs_actual(&state, StatsRange::Today, now);
        assert_eq!(over.adherence_percent, Some(150));
    }

    #[test]
    fn plan_vs_actual_rounds_half_up() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        state
            .tasks
            .push(planned_task(1, Some("2026-01-03"), Some(200), false));

        state.sessions = vec![session("2026-01-03", 60, &[])];
        assert_eq!(
            plan_vs_actual(&state, StatsRange::Today, now).adherence_percent,
            Some(1)
        );

        state.sessions = vec![session("2026-01-03", 59, &[])];
        assert_eq!(
            plan_vs_actual(&state, StatsRange::Today, now).adherence_percent,
            Some(0)
        );
    }

    #[test]
    fn plan_vs_actual_today_live_overrides_stale_snapshot() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        state.plan_snapshots.insert(
            "2026-01-03".to_owned(),
            PlannedDay {
                planned_mins: 999,
                without_estimate: 5,
            },
        );
        state
            .tasks
            .push(planned_task(1, Some("2026-01-03"), Some(30), false));
        state
            .tasks
            .push(planned_task(2, Some("2026-01-03"), None, false));
        state.sessions = vec![session("2026-01-03", 1800, &[])];

        let res = plan_vs_actual(&state, StatsRange::Today, now);
        assert_eq!(res.planned_mins, 30);
        assert_eq!(res.without_estimate, 1);
        assert_eq!(res.adherence_percent, Some(100));
        assert_eq!(
            res.days[0].planned,
            Some(PlannedDay {
                planned_mins: 30,
                without_estimate: 1,
            })
        );
    }

    #[test]
    fn state_file_plan_snapshots_default_and_normalize() {
        let mut value = serde_json::to_value(StateFile::default()).expect("serialize state");
        assert!(value.get("plan_snapshots").is_none());
        if let Some(obj) = value.as_object_mut() {
            obj.remove("plan_snapshots");
        }
        let mut loaded: StateFile = serde_json::from_value(value).expect("deserialize legacy");
        assert!(loaded.plan_snapshots.is_empty());

        loaded.plan_snapshots.insert(
            "2026-01-01".to_owned(),
            PlannedDay {
                planned_mins: 10_081,
                without_estimate: 10_001,
            },
        );
        loaded
            .plan_snapshots
            .insert("1970-01-01".to_owned(), PlannedDay::default());
        loaded
            .plan_snapshots
            .insert("9999-12-31".to_owned(), PlannedDay::default());
        loaded
            .plan_snapshots
            .insert("1969-12-31".to_owned(), PlannedDay::default());
        loaded
            .plan_snapshots
            .insert("2026-1-3".to_owned(), PlannedDay::default());
        loaded
            .plan_snapshots
            .insert("2026-02-30".to_owned(), PlannedDay::default());
        loaded
            .plan_snapshots
            .insert("2026/01/03".to_owned(), PlannedDay::default());
        loaded
            .plan_snapshots
            .insert("invalid".to_owned(), PlannedDay::default());

        loaded.normalize_loaded();
        assert_eq!(loaded.plan_snapshots.len(), 3);
        assert_eq!(
            loaded.plan_snapshots.get("2026-01-01").copied(),
            Some(PlannedDay {
                planned_mins: 10_080,
                without_estimate: 10_000,
            })
        );
        assert!(loaded.plan_snapshots.contains_key("1970-01-01"));
        assert!(loaded.plan_snapshots.contains_key("9999-12-31"));
    }

    #[test]
    fn range_labels_and_adjacent_wrap() {
        assert_eq!(
            StatsRange::ALL.map(StatsRange::label),
            ["Today", "7 days", "30 days", "All time"]
        );
        assert_eq!(StatsRange::default(), StatsRange::Today);
        assert_eq!(StatsRange::Today.adjacent(-1), StatsRange::AllTime);
        assert_eq!(StatsRange::Today.adjacent(1), StatsRange::SevenDays);
        assert_eq!(StatsRange::SevenDays.adjacent(1), StatsRange::ThirtyDays);
        assert_eq!(StatsRange::ThirtyDays.adjacent(1), StatsRange::AllTime);
        assert_eq!(StatsRange::AllTime.adjacent(1), StatsRange::Today);
        assert_eq!(StatsRange::AllTime.adjacent(-1), StatsRange::ThirtyDays);
        assert_eq!(StatsRange::ThirtyDays.adjacent(-1), StatsRange::SevenDays);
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
        let thirty: Vec<String> = range_days(StatsRange::ThirtyDays, now)
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(thirty.len(), 30);
        assert_eq!(thirty.first().map(String::as_str), Some("2025-12-05"));
        assert_eq!(thirty.last().map(String::as_str), Some("2026-01-03"));
        assert!(!thirty.iter().any(|day| day == "2025-12-04"));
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

    fn tagged_task(id: u64, title: &str, tags: &[&str]) -> Task {
        let mut task = task(id, title);
        task.tags = tags.iter().map(|tag| (*tag).to_owned()).collect();
        task
    }

    #[test]
    fn weekly_towers_stack_tags_older_focus_and_totals() {
        let now = local_ts(2026, 1, 3);
        let mut deleted = tower_session("2026-01-03", 10, Some(99));
        deleted.tags = vec!["physics".into(), "main".into()];
        let mut state = StateFile {
            tasks: vec![
                tagged_task(1, "Calculus box", &["calculus", "main"]),
                tagged_task(2, "Persian box", &["persian", "extra"]),
                tagged_task(3, "Untagged box", &[]),
            ],
            sessions: vec![
                tower_session("2026-01-03", 60, Some(1)),
                tower_session("2026-01-03", 30, Some(1)),
                tower_session("2026-01-03", 30, Some(2)),
                tower_session("2026-01-03", 20, None),
                deleted,
                tower_session("2026-01-03", 5, Some(3)),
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
                .map(|day| day.total_secs)
                .collect::<Vec<_>>(),
            vec![0, 0, 0, 120, 300, 200, 155]
        );
        assert_eq!(towers.days[3].segments, vec![seg("Older focus", 120, true)]);
        assert_eq!(towers.days[4].segments, vec![seg("#persian", 300, false)]);
        assert_eq!(
            towers.days[5].segments,
            vec![
                seg("#calculus", 120, false),
                seg("No tag", 15, false),
                seg("Older focus", 65, true),
            ]
        );
        assert_eq!(
            towers.days[6].segments,
            vec![
                seg("#persian", 30, false),
                seg("#calculus", 90, false),
                seg("#physics", 10, false),
                seg("No tag", 25, false),
            ]
        );
        assert_eq!(
            towers.totals,
            vec![
                TowerTotal {
                    label: "#persian".into(),
                    secs: 330,
                    older: false
                },
                TowerTotal {
                    label: "#calculus".into(),
                    secs: 210,
                    older: false
                },
                TowerTotal {
                    label: "#physics".into(),
                    secs: 10,
                    older: false
                },
                TowerTotal {
                    label: "No tag".into(),
                    secs: 40,
                    older: false
                },
                TowerTotal {
                    label: "Older focus".into(),
                    secs: 185,
                    older: true
                },
            ]
        );
    }

    #[test]
    fn weekly_towers_hidden_main_extra_leaves_subjects() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile {
            tasks: vec![
                tagged_task(1, "Calculus box", &["calculus", "main"]),
                tagged_task(2, "Persian box", &["persian", "extra"]),
                tagged_task(3, "Main only", &["main"]),
            ],
            sessions: vec![
                tower_session("2026-01-03", 90, Some(1)),
                tower_session("2026-01-03", 60, Some(2)),
                tower_session("2026-01-03", 30, Some(3)),
            ],
            ..Default::default()
        };
        // Nothing hidden: first tag wins, so subjects already segment.
        let shown = weekly_towers(&state, now);
        assert_eq!(
            shown
                .totals
                .iter()
                .map(|t| t.label.as_str())
                .collect::<Vec<_>>(),
            vec!["#calculus", "#persian", "#main"]
        );

        state.settings.hidden_tower_tags = vec!["main".into(), "extra".into()];
        let hidden = weekly_towers(&state, now);
        assert_eq!(
            hidden.totals,
            vec![
                TowerTotal {
                    label: "#calculus".into(),
                    secs: 90,
                    older: false
                },
                TowerTotal {
                    label: "#persian".into(),
                    secs: 60,
                    older: false
                },
                TowerTotal {
                    label: "No tag".into(),
                    secs: 30,
                    older: false
                },
            ]
        );
        assert_eq!(
            tower_tags(&state, now),
            vec!["calculus", "extra", "main", "persian"]
        );
    }

    #[test]
    fn weekly_towers_first_visible_tag_and_zero_sessions() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile {
            tasks: vec![
                tagged_task(1, "A", &["main", "physics"]),
                tagged_task(2, "B", &["physics", "main"]),
            ],
            sessions: vec![
                tower_session("2026-01-03", 60, Some(1)),
                tower_session("2026-01-03", 30, Some(2)),
                tower_session("2026-01-03", 0, Some(1)),
            ],
            ..Default::default()
        };
        state.settings.hidden_tower_tags = vec!["main".into()];
        let towers = weekly_towers(&state, now);
        assert_eq!(
            towers.totals,
            vec![TowerTotal {
                label: "#physics".into(),
                secs: 90,
                older: false
            }]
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

    #[test]
    fn highlights_compares_previous_equal_window_per_range() {
        let now = local_ts(2026, 1, 31);
        let mut state = StateFile::default();
        for (day, secs) in [
            ("2026-01-31", 300),
            ("2026-01-30", 200),
            ("2026-01-29", 900),
            ("2026-01-24", 150),
            ("2026-01-18", 50),
            ("2026-01-17", 999),
            ("2026-01-01", 40),
            ("2025-12-03", 60),
            ("2025-12-02", 500),
        ] {
            state.day_log.insert(day.to_owned(), secs);
        }
        assert_eq!(
            highlights(&state, StatsRange::Today, now).previous_secs,
            Some(200)
        );
        assert_eq!(
            highlights(&state, StatsRange::SevenDays, now).previous_secs,
            Some(200)
        );
        assert_eq!(
            highlights(&state, StatsRange::ThirtyDays, now).previous_secs,
            Some(100)
        );
        assert_eq!(
            highlights(&state, StatsRange::AllTime, now).previous_secs,
            None
        );
    }

    #[test]
    fn highlights_best_day_ties_average_and_active_days() {
        let now = local_ts(2026, 1, 3);
        let empty = highlights(&StateFile::default(), StatsRange::Today, now);
        assert_eq!(empty.previous_secs, Some(0));
        assert_eq!(empty.best_day, None);
        assert_eq!(empty.active_days, 0);
        assert_eq!(empty.average_secs, 0);
        assert_eq!((empty.current_streak, empty.longest_streak), (0, 0));
        assert_eq!(empty.pomodoros, 0);

        let mut state = StateFile::default();
        for (day, secs) in [
            ("2026-01-03", 100),
            ("2026-01-02", 400),
            ("2026-01-01", 400),
            ("2025-12-31", 0),
            ("2025-12-26", 70),
            ("bad-key", 999),
        ] {
            state.day_log.insert(day.to_owned(), secs);
        }
        let today = highlights(&state, StatsRange::Today, now);
        assert_eq!(today.active_days, 1);
        assert_eq!(today.average_secs, 100);
        assert_eq!(
            today.best_day,
            Some(DayBar {
                day: "2026-01-03".into(),
                secs: 100
            })
        );

        let week = highlights(&state, StatsRange::SevenDays, now);
        assert_eq!(week.active_days, 3);
        assert_eq!(week.average_secs, 300);
        assert_eq!(
            week.best_day,
            Some(DayBar {
                day: "2026-01-02".into(),
                secs: 400
            })
        );

        let all = highlights(&state, StatsRange::AllTime, now);
        assert_eq!(all.active_days, 4);
        assert_eq!(all.average_secs, 242);
        assert_eq!(
            all.best_day,
            Some(DayBar {
                day: "2026-01-02".into(),
                secs: 400
            })
        );
    }

    #[test]
    fn highlights_streaks_cross_month_boundaries() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        for (day, secs) in [("2025-12-30", 10), ("2025-12-31", 10), ("2026-01-01", 10)] {
            state.day_log.insert(day.to_owned(), secs);
        }
        let stale = highlights(&state, StatsRange::AllTime, now);
        assert_eq!((stale.current_streak, stale.longest_streak), (0, 3));

        state.day_log.insert("2026-01-02".into(), 10);
        let through_yesterday = highlights(&state, StatsRange::AllTime, now);
        assert_eq!(
            (
                through_yesterday.current_streak,
                through_yesterday.longest_streak
            ),
            (4, 4)
        );

        state.day_log.insert("2026-01-03".into(), 10);
        let through_today = highlights(&state, StatsRange::AllTime, now);
        assert_eq!(
            (through_today.current_streak, through_today.longest_streak),
            (5, 5)
        );

        let mut gapped = StateFile::default();
        for day in [
            "2025-12-01",
            "2025-12-02",
            "2025-12-03",
            "2025-12-04",
            "2025-12-30",
            "2025-12-31",
            "2026-01-01",
            "2026-01-08",
            "2026-01-09",
            "2026-01-10",
        ] {
            gapped.day_log.insert(day.to_owned(), 10);
        }
        let later = local_ts(2026, 1, 10);
        let run = highlights(&gapped, StatsRange::AllTime, later);
        assert_eq!((run.current_streak, run.longest_streak), (3, 4));

        let mut invalid = StateFile::default();
        invalid.day_log.insert("2025-13-40".into(), 10);
        invalid.day_log.insert("junk".into(), 10);
        let ignored = highlights(&invalid, StatsRange::AllTime, now);
        assert_eq!((ignored.current_streak, ignored.longest_streak), (0, 0));
    }

    #[test]
    fn highlights_counts_pomodoros_in_range() {
        let now = local_ts(2026, 1, 10);
        let mut state = StateFile::default();
        let mut push = |day: &str, counted: bool| {
            let mut s = session(day, 60, &[]);
            s.counted_pomodoro = counted;
            state.sessions.push(s);
        };
        push("2026-01-10", true);
        push("2026-01-10", false);
        push("2026-01-09", true);
        push("2026-01-05", true);
        push("2025-12-20", true);
        assert_eq!(highlights(&state, StatsRange::Today, now).pomodoros, 1);
        assert_eq!(highlights(&state, StatsRange::SevenDays, now).pomodoros, 3);
        assert_eq!(highlights(&state, StatsRange::ThirtyDays, now).pomodoros, 4);
        assert_eq!(highlights(&state, StatsRange::AllTime, now).pomodoros, 4);

        let mut legacy = StateFile::default();
        legacy.day_log.insert("2026-01-10".into(), 600);
        assert_eq!(highlights(&legacy, StatsRange::Today, now).pomodoros, 0);
    }

    #[test]
    fn top_tasks_groups_orders_limits_and_labels() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        let mut alpha = task(1, "Alpha");
        alpha.done = true;
        let mut beta = task(2, "Beta");
        beta.archived = true;
        let gamma = task(3, "Gamma");
        state.tasks = vec![alpha, beta, gamma];
        let mut s = |day: &str, secs: u64, task_id: Option<u64>| {
            let mut session = tower_session(day, secs, task_id);
            session.id = secs;
            state.sessions.push(session);
        };
        s("2026-01-03", 100, Some(1));
        s("2026-01-02", 50, Some(1));
        s("2026-01-03", 200, Some(2));
        s("2026-01-02", 200, Some(99));
        s("2026-01-03", 60, None);
        s("2026-01-03", 0, Some(3));
        s("2025-12-01", 500, Some(1));
        state.day_log.insert("2026-01-03".into(), 5000);

        assert_eq!(
            top_tasks(&state, StatsRange::SevenDays, now, 5),
            vec![
                TopTaskRow {
                    label: "Beta".into(),
                    secs: 200
                },
                TopTaskRow {
                    label: "Deleted task".into(),
                    secs: 200
                },
                TopTaskRow {
                    label: "Alpha".into(),
                    secs: 150
                },
                TopTaskRow {
                    label: "No task".into(),
                    secs: 60
                },
            ]
        );
        assert_eq!(
            top_tasks(&state, StatsRange::SevenDays, now, 2),
            vec![
                TopTaskRow {
                    label: "Beta".into(),
                    secs: 200
                },
                TopTaskRow {
                    label: "Deleted task".into(),
                    secs: 200
                },
            ]
        );
        assert_eq!(
            top_tasks(&state, StatsRange::Today, now, 5),
            vec![
                TopTaskRow {
                    label: "Beta".into(),
                    secs: 200
                },
                TopTaskRow {
                    label: "Alpha".into(),
                    secs: 100
                },
                TopTaskRow {
                    label: "No task".into(),
                    secs: 60
                },
            ]
        );
        let all = top_tasks(&state, StatsRange::AllTime, now, 5);
        assert_eq!(all[0].label, "Alpha");
        assert_eq!(all[0].secs, 650);
        assert_eq!(all.len(), 4);
    }

    fn mode_session(day: &str, secs: u64, mode: Mode) -> FocusSession {
        let mut session = session(day, secs, &[]);
        session.mode = mode;
        session
    }

    #[test]
    fn mode_mix_groups_fixed_order_ties_and_legacy() {
        let now = local_ts(2026, 1, 3);
        let mut state = StateFile::default();
        state.day_log.insert("2026-01-03".into(), 1500);
        state.sessions = vec![
            mode_session("2026-01-03", 600, Mode::Flowtime),
            mode_session("2026-01-03", 600, Mode::Pomodoro),
            mode_session("2026-01-03", 0, Mode::Countdown),
            mode_session("2026-01-02", 900, Mode::Pomodoro),
        ];
        let mix = mode_mix(&state, StatsRange::Today, now);
        assert_eq!(
            mix.slices,
            vec![
                ModeMixSlice {
                    kind: ModeMixKind::Pomodoro,
                    secs: 600
                },
                ModeMixSlice {
                    kind: ModeMixKind::Flowtime,
                    secs: 600
                },
                ModeMixSlice {
                    kind: ModeMixKind::OlderFocus,
                    secs: 300
                },
            ]
        );
        assert_eq!(mix.total_secs, 1500);
        assert_eq!(
            mix.top_slice().map(|slice| slice.kind),
            Some(ModeMixKind::Pomodoro)
        );
        let seven = mode_mix(&state, StatsRange::SevenDays, now);
        assert_eq!(
            seven.slices[0],
            ModeMixSlice {
                kind: ModeMixKind::Pomodoro,
                secs: 1500
            }
        );
        assert!(seven
            .slices
            .iter()
            .all(|slice| slice.kind != ModeMixKind::Countdown));
    }

    #[test]
    fn mode_mix_empty_legacy_only_and_saturation() {
        let now = local_ts(2026, 1, 3);
        let empty = mode_mix(&StateFile::default(), StatsRange::AllTime, now);
        assert!(empty.slices.is_empty());
        assert_eq!(empty.total_secs, 0);
        assert_eq!(empty.top_slice(), None);

        let mut legacy = StateFile::default();
        legacy.day_log.insert("2026-01-03".into(), 3600);
        assert_eq!(
            mode_mix(&legacy, StatsRange::Today, now).slices,
            vec![ModeMixSlice {
                kind: ModeMixKind::OlderFocus,
                secs: 3600
            }]
        );

        let mut big = StateFile::default();
        big.day_log.insert("2026-01-03".into(), u64::MAX);
        big.sessions = vec![
            mode_session("2026-01-03", u64::MAX, Mode::Pomodoro),
            mode_session("2026-01-03", u64::MAX, Mode::Pomodoro),
        ];
        let mix = mode_mix(&big, StatsRange::Today, now);
        assert_eq!(
            mix.slices,
            vec![ModeMixSlice {
                kind: ModeMixKind::Pomodoro,
                secs: u64::MAX
            }]
        );
        assert_eq!(mix.total_secs, u64::MAX);
    }

    #[test]
    fn apportion_mix_ticks_keeps_positive_slices_and_sums_to_48() {
        assert_eq!(apportion_mix_ticks(&[], 48), Vec::<u32>::new());
        assert_eq!(apportion_mix_ticks(&[0, 0], 48), vec![0, 0]);
        assert_eq!(apportion_mix_ticks(&[120], 48), vec![48]);
        assert_eq!(apportion_mix_ticks(&[50, 25, 25], 48), vec![24, 12, 12]);
        assert_eq!(apportion_mix_ticks(&[0, 1], 48), vec![0, 48]);
        assert_eq!(apportion_mix_ticks(&[1, 1, 1, 2], 48), vec![10, 10, 9, 19]);
        assert_eq!(apportion_mix_ticks(&[u64::MAX, 1], 48), vec![47, 1]);
        assert_eq!(apportion_mix_ticks(&[4_000_000, 1, 1], 48), vec![46, 1, 1]);
        assert_eq!(apportion_mix_ticks(&[1, 2, 3], 12), vec![2, 4, 6]);
        for secs in [vec![u64::MAX, 1], vec![4_000_000, 1, 1], vec![1, 1, 1, 2]] {
            let ticks = apportion_mix_ticks(&secs, 48);
            assert_eq!(ticks.iter().sum::<u32>(), 48, "{secs:?} -> {ticks:?}");
            for (index, &secs) in secs.iter().enumerate() {
                if secs > 0 {
                    assert!(ticks[index] >= 1, "{secs:?} -> {ticks:?}");
                }
            }
        }
    }

    #[test]
    fn session_lengths_groups_modes_medians_and_range() {
        let now = local_ts(2026, 1, 3);
        let state = StateFile {
            sessions: vec![
                mode_session("2026-01-03", 300, Mode::Countdown),
                mode_session("2026-01-03", 1500, Mode::Pomodoro),
                mode_session("2026-01-03", 900, Mode::Pomodoro),
                mode_session("2026-01-03", 0, Mode::Flowtime),
                mode_session("2026-01-02", 1200, Mode::Flowtime),
            ],
            ..Default::default()
        };
        let today = session_lengths(&state, StatsRange::Today, now);
        assert_eq!(
            today.rows,
            vec![
                SessionLengthRow {
                    mode: Mode::Pomodoro,
                    count: 2,
                    min_secs: 900,
                    median_secs: 1200,
                    max_secs: 1500
                },
                SessionLengthRow {
                    mode: Mode::Countdown,
                    count: 1,
                    min_secs: 300,
                    median_secs: 300,
                    max_secs: 300
                },
            ]
        );
        assert_eq!(today.axis_max_secs, 1800);
        let all = session_lengths(&state, StatsRange::AllTime, now);
        assert_eq!(
            all.rows.iter().map(|row| row.mode).collect::<Vec<_>>(),
            vec![Mode::Pomodoro, Mode::Flowtime, Mode::Countdown]
        );
        assert_eq!(all.axis_max_secs, 1800);
        let empty = session_lengths(&StateFile::default(), StatsRange::AllTime, now);
        assert!(empty.rows.is_empty());
        assert_eq!(empty.axis_max_secs, 0);
    }

    #[test]
    fn session_lengths_handles_extreme_values_and_axis_ladder() {
        let now = local_ts(2026, 1, 3);
        let state = StateFile {
            sessions: vec![
                mode_session("2026-01-03", u64::MAX - 1, Mode::Pomodoro),
                mode_session("2026-01-03", u64::MAX, Mode::Pomodoro),
            ],
            ..Default::default()
        };
        let lengths = session_lengths(&state, StatsRange::Today, now);
        let row = &lengths.rows[0];
        assert_eq!(row.count, 2);
        assert_eq!(row.min_secs, u64::MAX - 1);
        assert_eq!(row.median_secs, u64::MAX - 1);
        assert_eq!(row.max_secs, u64::MAX);
        assert_eq!(lengths.axis_max_secs, u64::MAX);

        assert_eq!(nice_session_axis(0), 0);
        assert_eq!(nice_session_axis(1), 300);
        assert_eq!(nice_session_axis(300), 300);
        assert_eq!(nice_session_axis(301), 600);
        assert_eq!(nice_session_axis(2700), 2700);
        assert_eq!(nice_session_axis(43200), 43200);
        assert_eq!(nice_session_axis(43201), 46800);
        assert_eq!(nice_session_axis(46800), 46800);
        assert_eq!(nice_session_axis(46801), 50400);
        assert_eq!(nice_session_axis(u64::MAX), u64::MAX);
    }

    #[test]
    fn weekday_rhythm_is_monday_first_and_counts_active_days() {
        let mut state = StateFile::default();
        state.day_log.insert("2026-01-05".into(), 100);
        state.day_log.insert("2026-01-04".into(), 200);
        state.day_log.insert("2026-01-07".into(), 300);
        state.day_log.insert("2026-01-12".into(), 50);
        state.day_log.insert("bad-day".into(), 999);
        state.day_log.insert("2026-01-06".into(), 0);
        let rhythm = weekday_rhythm(&state);
        let labels: Vec<_> = rhythm.days.iter().map(|day| day.label).collect();
        let long: Vec<_> = rhythm.days.iter().map(|day| day.long_label).collect();
        assert_eq!(labels, ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
        assert_eq!(
            long,
            [
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday"
            ]
        );
        assert_eq!(rhythm.days[0].secs, 150);
        assert_eq!(rhythm.days[0].active_days, 2);
        assert_eq!(rhythm.days[2].secs, 300);
        assert_eq!(rhythm.days[6].secs, 200);
        assert_eq!(rhythm.days[1].secs, 0);
        assert_eq!(rhythm.total_secs, 650);
        assert_eq!(rhythm.active_days, 4);
        assert_eq!(rhythm.max_secs, 300);
    }

    #[test]
    fn weekday_rhythm_empty_and_saturating_totals() {
        let empty = weekday_rhythm(&StateFile::default());
        assert_eq!(empty.days.len(), 7);
        assert!(empty
            .days
            .iter()
            .all(|day| day.secs == 0 && day.active_days == 0));
        assert_eq!(empty.total_secs, 0);
        assert_eq!(empty.active_days, 0);
        assert_eq!(empty.max_secs, 0);

        let mut sat = StateFile::default();
        sat.day_log.insert("2026-01-05".into(), u64::MAX);
        sat.day_log.insert("2026-01-06".into(), u64::MAX);
        let rhythm = weekday_rhythm(&sat);
        assert_eq!(rhythm.total_secs, u64::MAX);
        assert_eq!(rhythm.max_secs, u64::MAX);
        assert_eq!(rhythm.days[0].secs, u64::MAX);
        assert_eq!(rhythm.days[1].secs, u64::MAX);
        assert_eq!(rhythm.active_days, 2);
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
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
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
