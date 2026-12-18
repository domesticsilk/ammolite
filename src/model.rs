use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::timer::{Mode, Timer};

pub const STATE_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub created_at: i64,
    pub logged_secs: u64,
    pub pomodoros: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub mode: Mode,
    pub countdown_secs: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Theme::Light,
            mode: Mode::Pomodoro,
            countdown_secs: crate::timer::COUNTDOWN_DEFAULT,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateFile {
    pub version: u32,
    pub next_id: u64,
    pub tasks: Vec<Task>,
    pub timer: Timer,
    pub settings: Settings,
    pub day_log: BTreeMap<String, u64>,
}

impl Default for StateFile {
    fn default() -> Self {
        let settings = Settings::default();
        StateFile {
            version: STATE_VERSION,
            next_id: 1,
            tasks: Vec::new(),
            timer: Timer::for_mode(settings.mode, settings.countdown_secs),
            settings,
            day_log: BTreeMap::new(),
        }
    }
}

/// Local calendar day of a unix timestamp as `YYYY-MM-DD`.
pub fn today_key(ts: i64) -> String {
    use chrono::{DateTime, Local, Utc};
    DateTime::<Utc>::from_timestamp(ts, 0)
        .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "1970-01-01".to_owned())
}

/// Add focus seconds to the local day of `ts`.
pub fn credit_day_log(log: &mut BTreeMap<String, u64>, ts: i64, secs: u64) {
    if secs == 0 {
        return;
    }
    let entry = log.entry(today_key(ts)).or_insert(0);
    *entry = entry.saturating_add(secs);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Local, TimeZone};

    fn local_ts(y: i32, m: u32, d: u32, h: u32, min: u32, s: u32) -> i64 {
        Local
            .with_ymd_and_hms(y, m, d, h, min, s)
            .earliest()
            .expect("valid local time")
            .timestamp()
    }

    #[test]
    fn defaults_are_sane() {
        let s = StateFile::default();
        assert_eq!(s.version, STATE_VERSION);
        assert_eq!(s.next_id, 1);
        assert!(s.tasks.is_empty());
        assert!(s.day_log.is_empty());
        assert_eq!(s.settings, Settings::default());
        assert_eq!(s.settings.theme, Theme::Light);
        assert_eq!(s.settings.mode, Mode::Pomodoro);
        assert_eq!(s.settings.countdown_secs, 1500);
        assert_eq!(s.timer.mode, Mode::Pomodoro);
        assert_eq!(s.timer.status, crate::timer::Status::Idle);
        assert_eq!(s.timer.target_secs, 1500);
    }

    #[test]
    fn day_log_accumulates_and_today_key_formats_local_date() {
        let ts = local_ts(2026, 2, 10, 12, 0, 0);
        assert_eq!(today_key(ts), "2026-02-10");
        assert_eq!(today_key(local_ts(2026, 2, 10, 23, 59, 59)), "2026-02-10");
        assert_eq!(today_key(local_ts(2026, 2, 11, 0, 0, 0)), "2026-02-11");

        let mut log = BTreeMap::new();
        credit_day_log(&mut log, ts, 100);
        credit_day_log(&mut log, ts + 60, 50);
        credit_day_log(&mut log, ts, 0);
        assert_eq!(log.len(), 1);
        assert_eq!(log.get("2026-02-10"), Some(&150));

        let next = local_ts(2026, 2, 11, 0, 0, 1);
        credit_day_log(&mut log, next, 25);
        assert_eq!(log.get("2026-02-11"), Some(&25));
        assert_eq!(log.get("2026-02-10"), Some(&150));
    }
}
