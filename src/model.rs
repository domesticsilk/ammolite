use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::timer::{Mode, Timer};

pub const STATE_VERSION: u32 = 1;
pub const RECOVERY_MESSAGE: &str = "Saved data could not be read, so Ammolite started fresh. The old file is kept as state.json.bak.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[repr(usize)]
pub enum Theme {
    #[default]
    #[serde(rename = "light", alias = "Light")]
    Light,
    #[serde(rename = "dark", alias = "Dark")]
    Dark,
    Midnight,
    Graphite,
    Lagoon,
    Navy,
    Mocha,
    TokyoNight,
    Gruvbox,
    Dracula,
    Nord,
    OneDark,
    Everforest,
    Kanagawa,
    RosePine,
    SolarizedDark,
    NightOwl,
    CatppuccinFrappe,
    CatppuccinMacchiato,
    Monokai,
    Palenight,
    AyuDark,
    AyuMirage,
    RosePineMoon,
    TokyoNightStorm,
    KanagawaDragon,
    Nightfox,
    FlexokiDark,
    GitHubDark,
    GitHubDimmed,
    Zenburn,
    TomorrowNight,
    OceanicNext,
    Horizon,
    Cobalt2,
    Synthwave,
    Moonlight,
    Poimandres,
    Oxocarbon,
    ModusVivendi,
    Iceberg,
    DarkModern,
    Darcula,
    XcodeDark,
    MaterialDarker,
    DoomOne,
    Sonokai,
    GruvboxMaterial,
    Vesper,
    Andromeda,
    ShadesOfPurple,
    Carbonfox,
    Duskfox,
    VitesseDark,
    Paper,
    Linen,
    Latte,
    SolarizedLight,
    RosePineDawn,
    GruvboxLight,
    AyuLight,
    EverforestLight,
    TokyoNightDay,
    KanagawaLotus,
    OneLight,
    LightOwl,
    Dayfox,
    FlexokiLight,
    GitHubLight,
    Tomorrow,
    IcebergLight,
    ModusOperandi,
    SelenizedLight,
    QuietLight,
    PaperColor,
    LightModern,
    IntelliJLight,
    XcodeLight,
    Dawnfox,
    VitesseLight,
    GruvboxMaterialLight,
    Alabaster,
    MonokaiPro,
    Everblush,
    Jellybeans,
    Srcery,
    Terafox,
    EdgeDark,
    Eighties,
    Panda,
    Cyberdream,
    Mariana,
    Embark,
    SpacemacsDark,
    MelangeDark,
    EdgeLight,
    MonokaiProLight,
    Alucard,
    Zenbones,
    SpacemacsLight,
    Leuven,
    DoomOneLight,
    TokyoNightMoon,
    Nordfox,
    SelenizedDark,
    Vague,
    Moonfly,
    MaterialOcean,
    Oldworld,
    ChallengerDeep,
    Noctis,
    AuraDark,
    Houston,
    Lackluster,
    FleetDark,
    MelangeLight,
    BlulocoLight,
    NoctisLux,
    MinLight,
    MaterialLighter,
    HorizonLight,
    PencilLight,
    HighContrastDark,
    HighContrastLight,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeFilter {
    #[default]
    All,
    Light,
    Dark,
}

impl ThemeFilter {
    pub const ALL: [ThemeFilter; 3] = [ThemeFilter::All, ThemeFilter::Light, ThemeFilter::Dark];

    pub fn label(self) -> &'static str {
        match self {
            ThemeFilter::All => "All",
            ThemeFilter::Light => "Light",
            ThemeFilter::Dark => "Dark",
        }
    }

    pub fn accepts(self, theme: Theme) -> bool {
        match self {
            ThemeFilter::All => true,
            ThemeFilter::Light => theme.is_light(),
            ThemeFilter::Dark => theme.is_dark(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    Daily,
    Weekdays,
    Weekly,
    Monthly,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistItem {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub created_at: i64,
    pub logged_secs: u64,
    pub pomodoros: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Planned duration from a `t1.5h` token in the title, in minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate_mins: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_mins: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_at: Option<i64>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminded_for: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checklist: Vec<ChecklistItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snoozed_until: Option<i64>,
}

impl Task {
    pub fn sanitize_details(&mut self) {
        self.notes = self
            .notes
            .chars()
            .take(crate::tags::MAX_NOTES_CHARS)
            .collect();
        let mut items = Vec::new();
        for mut item in self.checklist.drain(..) {
            let text: String = item
                .text
                .trim()
                .chars()
                .take(crate::tags::MAX_CHECKLIST_ITEM_CHARS)
                .collect();
            if text.is_empty() {
                continue;
            }
            item.text = text;
            items.push(item);
            if items.len() >= crate::tags::MAX_CHECKLIST_ITEMS {
                break;
            }
        }
        self.checklist = items;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusSession {
    #[serde(default)]
    pub id: u64,
    pub day: String,
    pub secs: u64,
    pub task_id: Option<u64>,
    pub tags: Vec<String>,
    pub mode: Mode,
    #[serde(default)]
    pub counted_pomodoro: bool,
    /// Belongs to an already completed occurrence of a repeating task; edits
    /// keep totals in step without touching the current cycle counters.
    #[serde(default)]
    pub repeat_closed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimerDesign {
    #[default]
    Segmented,
    HairlineArc,
    LinearScale,
    EditorialRule,
}

impl TimerDesign {
    pub const ALL: [TimerDesign; 4] = [
        TimerDesign::Segmented,
        TimerDesign::HairlineArc,
        TimerDesign::LinearScale,
        TimerDesign::EditorialRule,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TimerDesign::Segmented => "Segmented ring",
            TimerDesign::HairlineArc => "Hairline arc",
            TimerDesign::LinearScale => "Linear scale",
            TimerDesign::EditorialRule => "Editorial rule",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            TimerDesign::Segmented => {
                "Sixty discrete blocks with chunk gaps and an inner seconds sweep."
            }
            TimerDesign::HairlineArc => {
                "Engraved minute ticks around a continuous thin progress arc."
            }
            TimerDesign::LinearScale => "Mono digits above a graduated sixty-block horizontal bar.",
            TimerDesign::EditorialRule => {
                "Oversized numerals over a hairline rule with chunk marks."
            }
        }
    }

    pub fn step(self, delta: i32) -> TimerDesign {
        let index = Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or(0);
        let next = (index as i32 + delta).rem_euclid(Self::ALL.len() as i32) as usize;
        Self::ALL[next]
    }
}

/// UI typeface choice. Instrument Sans is the identity default; the others
/// each earn their place (Persian coverage, legibility, instrument mono).
/// Spline Sans Mono stays the numeric/clock face for every choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppFont {
    #[default]
    InstrumentSans,
    Vazirmatn,
    AtkinsonHyperlegible,
    SplineSansMono,
}

impl AppFont {
    pub const ALL: [AppFont; 4] = [
        AppFont::InstrumentSans,
        AppFont::Vazirmatn,
        AppFont::AtkinsonHyperlegible,
        AppFont::SplineSansMono,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppFont::InstrumentSans => "Instrument Sans",
            AppFont::Vazirmatn => "Vazirmatn",
            AppFont::AtkinsonHyperlegible => "Atkinson Hyperlegible",
            AppFont::SplineSansMono => "Spline Sans Mono",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            AppFont::InstrumentSans => "Default. Quiet grotesque for warm paper.",
            AppFont::Vazirmatn => "Open apertures, even rhythm.",
            AppFont::AtkinsonHyperlegible => "Letterforms shaped for legibility.",
            AppFont::SplineSansMono => "The instrument mono, everywhere.",
        }
    }

    pub fn step(self, delta: i32) -> AppFont {
        let index = Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or(0);
        let next = (index as i32 + delta).rem_euclid(Self::ALL.len() as i32) as usize;
        Self::ALL[next]
    }
}

pub const UI_SCALE_MIN_PERCENT: u16 = 80;
pub const UI_SCALE_MAX_PERCENT: u16 = 140;
pub const UI_SCALE_STEP_PERCENT: u16 = 10;
pub const UI_SCALE_DEFAULT_PERCENT: u16 = 100;

/// Clamp to the supported range and snap to the nearest step, so a
/// hand-edited state file can never produce an off-grid scale.
pub fn normalize_ui_scale_percent(percent: u16) -> u16 {
    let clamped = percent.clamp(UI_SCALE_MIN_PERCENT, UI_SCALE_MAX_PERCENT);
    let steps =
        (clamped - UI_SCALE_MIN_PERCENT + UI_SCALE_STEP_PERCENT / 2) / UI_SCALE_STEP_PERCENT;
    UI_SCALE_MIN_PERCENT + steps * UI_SCALE_STEP_PERCENT
}

pub fn step_ui_scale_percent(percent: u16, delta_steps: i32) -> u16 {
    let next =
        normalize_ui_scale_percent(percent) as i32 + delta_steps * UI_SCALE_STEP_PERCENT as i32;
    normalize_ui_scale_percent(next.clamp(0, u16::MAX as i32) as u16)
}

fn default_ui_scale_percent() -> u16 {
    UI_SCALE_DEFAULT_PERCENT
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    #[serde(default)]
    pub timer_design: TimerDesign,
    #[serde(default)]
    pub app_font: AppFont,
    /// Interface scale in percent; 100 is the designed size.
    #[serde(default = "default_ui_scale_percent")]
    pub ui_scale_percent: u16,
    pub mode: Mode,
    pub countdown_secs: u64,
    pub reduced_motion: bool,
    pub sound: bool,
    pub notifications: bool,
    /// Daily focus goal in minutes; 0 means no goal.
    pub daily_goal_mins: u32,
    pub idle_pause: bool,
    #[serde(default = "default_pomodoro_work")]
    pub pomodoro_work_mins: u32,
    #[serde(default = "default_pomodoro_short_break")]
    pub pomodoro_short_break_mins: u32,
    #[serde(default = "default_pomodoro_long_break")]
    pub pomodoro_long_break_mins: u32,
    #[serde(default = "default_pomodoro_cycle")]
    pub pomodoro_cycle: u32,
    #[serde(default = "default_true")]
    pub auto_start_breaks: bool,
    #[serde(default)]
    pub auto_start_focus: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    /// Tags excluded from Stats Weekly towers segmentation, in the order
    /// they were hidden. Empty means every tag can segment a tower.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_tower_tags: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_pomodoro_work() -> u32 {
    25
}

fn default_pomodoro_short_break() -> u32 {
    5
}

fn default_pomodoro_long_break() -> u32 {
    15
}

fn default_pomodoro_cycle() -> u32 {
    4
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Theme::Light,
            timer_design: TimerDesign::Segmented,
            app_font: AppFont::InstrumentSans,
            ui_scale_percent: UI_SCALE_DEFAULT_PERCENT,
            mode: Mode::Pomodoro,
            countdown_secs: crate::timer::COUNTDOWN_DEFAULT,
            reduced_motion: false,
            sound: true,
            notifications: true,
            daily_goal_mins: 0,
            idle_pause: true,
            pomodoro_work_mins: default_pomodoro_work(),
            pomodoro_short_break_mins: default_pomodoro_short_break(),
            pomodoro_long_break_mins: default_pomodoro_long_break(),
            pomodoro_cycle: default_pomodoro_cycle(),
            auto_start_breaks: true,
            auto_start_focus: false,
            close_to_tray: true,
            launch_at_login: false,
            auto_check_updates: true,
            hidden_tower_tags: Vec::new(),
        }
    }
}

#[cfg(test)]
mod timer_design_tests {
    use super::*;

    #[test]
    fn timer_design_defaults_to_segmented_and_round_trips() {
        assert_eq!(Settings::default().timer_design, TimerDesign::Segmented);
        for design in TimerDesign::ALL {
            let settings = Settings {
                timer_design: design,
                ..Settings::default()
            };
            let json = serde_json::to_string(&settings).expect("serialize settings");
            let loaded: Settings = serde_json::from_str(&json).expect("deserialize settings");
            assert_eq!(loaded.timer_design, design);
        }
    }

    #[test]
    fn old_settings_json_without_timer_design_defaults_to_segmented() {
        let json = r#"{
            "theme": "light",
            "mode": "pomodoro",
            "countdown_secs": 1500,
            "reduced_motion": false,
            "sound": true,
            "notifications": true,
            "daily_goal_mins": 0,
            "idle_pause": true
        }"#;
        let loaded: Settings = serde_json::from_str(json).expect("deserialize legacy settings");
        assert_eq!(loaded.timer_design, TimerDesign::Segmented);
    }

    #[test]
    fn timer_design_serde_names_and_wrapping_step() {
        assert_eq!(
            serde_json::to_string(&TimerDesign::Segmented).unwrap(),
            "\"segmented\""
        );
        assert_eq!(
            serde_json::to_string(&TimerDesign::HairlineArc).unwrap(),
            "\"hairline_arc\""
        );
        assert_eq!(
            serde_json::to_string(&TimerDesign::LinearScale).unwrap(),
            "\"linear_scale\""
        );
        assert_eq!(
            serde_json::to_string(&TimerDesign::EditorialRule).unwrap(),
            "\"editorial_rule\""
        );
        assert_eq!(TimerDesign::Segmented.step(-1), TimerDesign::EditorialRule);
        assert_eq!(TimerDesign::EditorialRule.step(1), TimerDesign::Segmented);
        assert_eq!(TimerDesign::HairlineArc.step(1), TimerDesign::LinearScale);
    }
}

#[cfg(test)]
mod appearance_tests {
    use super::*;

    #[test]
    fn app_font_and_scale_default_and_round_trip() {
        assert_eq!(Settings::default().app_font, AppFont::InstrumentSans);
        assert_eq!(
            Settings::default().ui_scale_percent,
            UI_SCALE_DEFAULT_PERCENT
        );
        for app_font in AppFont::ALL {
            for ui_scale_percent in [80, 100, 140] {
                let settings = Settings {
                    app_font,
                    ui_scale_percent,
                    ..Settings::default()
                };
                let json = serde_json::to_string(&settings).expect("serialize settings");
                let loaded: Settings = serde_json::from_str(&json).expect("deserialize settings");
                assert_eq!(loaded.app_font, app_font);
                assert_eq!(loaded.ui_scale_percent, ui_scale_percent);
            }
        }
    }

    #[test]
    fn old_settings_json_without_font_or_scale_defaults() {
        let json = r#"{
            "theme": "light",
            "mode": "pomodoro",
            "countdown_secs": 1500,
            "reduced_motion": false,
            "sound": true,
            "notifications": true,
            "daily_goal_mins": 0,
            "idle_pause": true
        }"#;
        let loaded: Settings = serde_json::from_str(json).expect("deserialize legacy settings");
        assert_eq!(loaded.app_font, AppFont::InstrumentSans);
        assert_eq!(loaded.ui_scale_percent, UI_SCALE_DEFAULT_PERCENT);
    }

    #[test]
    fn hidden_tower_tags_default_empty_and_round_trip() {
        assert!(Settings::default().hidden_tower_tags.is_empty());
        let settings = Settings {
            hidden_tower_tags: vec!["main".into(), "extra".into()],
            ..Settings::default()
        };
        let json = serde_json::to_string(&settings).expect("serialize settings");
        let loaded: Settings = serde_json::from_str(&json).expect("deserialize settings");
        assert_eq!(loaded.hidden_tower_tags, vec!["main", "extra"]);

        let legacy = r#"{
            "theme": "light",
            "mode": "pomodoro",
            "countdown_secs": 1500,
            "reduced_motion": false,
            "sound": true,
            "notifications": true,
            "daily_goal_mins": 0,
            "idle_pause": true
        }"#;
        let loaded: Settings = serde_json::from_str(legacy).expect("deserialize legacy settings");
        assert!(loaded.hidden_tower_tags.is_empty());
    }

    #[test]
    fn app_font_serde_names_and_wrapping_step() {
        assert_eq!(
            serde_json::to_string(&AppFont::InstrumentSans).unwrap(),
            "\"instrument_sans\""
        );
        assert_eq!(
            serde_json::to_string(&AppFont::Vazirmatn).unwrap(),
            "\"vazirmatn\""
        );
        assert_eq!(
            serde_json::to_string(&AppFont::AtkinsonHyperlegible).unwrap(),
            "\"atkinson_hyperlegible\""
        );
        assert_eq!(
            serde_json::to_string(&AppFont::SplineSansMono).unwrap(),
            "\"spline_sans_mono\""
        );
        assert_eq!(AppFont::InstrumentSans.step(-1), AppFont::SplineSansMono);
        assert_eq!(AppFont::SplineSansMono.step(1), AppFont::InstrumentSans);
    }

    #[test]
    fn ui_scale_normalizes_clamps_and_steps() {
        assert_eq!(normalize_ui_scale_percent(0), 80);
        assert_eq!(normalize_ui_scale_percent(79), 80);
        assert_eq!(normalize_ui_scale_percent(84), 80);
        assert_eq!(normalize_ui_scale_percent(85), 90);
        assert_eq!(normalize_ui_scale_percent(100), 100);
        assert_eq!(normalize_ui_scale_percent(137), 140);
        assert_eq!(normalize_ui_scale_percent(999), 140);
        assert_eq!(step_ui_scale_percent(100, 1), 110);
        assert_eq!(step_ui_scale_percent(100, -1), 90);
        assert_eq!(step_ui_scale_percent(140, 1), 140);
        assert_eq!(step_ui_scale_percent(80, -1), 80);
        assert_eq!(step_ui_scale_percent(95, 1), 110);
    }
}

const PLANNED_MINS_MAX: u32 = 10_080;
const WITHOUT_ESTIMATE_MAX: u32 = 10_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedDay {
    #[serde(default)]
    pub planned_mins: u32,
    #[serde(default)]
    pub without_estimate: u32,
}

fn is_canonical_day_key(key: &str) -> bool {
    use chrono::{Datelike, NaiveDate};
    let bytes = key.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    matches!(
        NaiveDate::parse_from_str(key, "%Y-%m-%d"),
        Ok(date) if (1970..=9999).contains(&date.year())
    )
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateFile {
    pub version: u32,
    pub next_id: u64,
    pub tasks: Vec<Task>,
    pub timer: Timer,
    pub settings: Settings,
    pub day_log: BTreeMap<String, u64>,
    #[serde(default)]
    pub sessions: Vec<FocusSession>,
    #[serde(default = "one")]
    pub next_session_id: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plan_snapshots: BTreeMap<String, PlannedDay>,
}

fn one() -> u64 {
    1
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
            sessions: Vec::new(),
            next_session_id: 1,
            plan_snapshots: BTreeMap::new(),
        }
    }
}

impl StateFile {
    pub fn normalize_loaded(&mut self) {
        use crate::timer::{self, COUNTDOWN_MAX, COUNTDOWN_MIN};
        self.settings.countdown_secs = self
            .settings
            .countdown_secs
            .clamp(COUNTDOWN_MIN, COUNTDOWN_MAX);
        self.settings.daily_goal_mins = self.settings.daily_goal_mins.min(720);
        self.settings.ui_scale_percent = normalize_ui_scale_percent(self.settings.ui_scale_percent);
        let mut seen_tags = std::collections::BTreeSet::new();
        self.settings.hidden_tower_tags.retain(|tag| {
            let tag = tag.trim().trim_start_matches('#').to_lowercase();
            !tag.is_empty() && tag.chars().count() <= 24 && seen_tags.insert(tag)
        });
        self.settings.hidden_tower_tags = self
            .settings
            .hidden_tower_tags
            .iter()
            .map(|tag| tag.trim().trim_start_matches('#').to_lowercase())
            .collect();
        self.settings.pomodoro_work_mins = self
            .settings
            .pomodoro_work_mins
            .clamp(timer::POMODORO_WORK_MIN_MINS, timer::POMODORO_WORK_MAX_MINS);
        self.settings.pomodoro_short_break_mins = self.settings.pomodoro_short_break_mins.clamp(
            timer::POMODORO_SHORT_MIN_MINS,
            timer::POMODORO_SHORT_MAX_MINS,
        );
        self.settings.pomodoro_long_break_mins = self
            .settings
            .pomodoro_long_break_mins
            .clamp(timer::POMODORO_LONG_MIN_MINS, timer::POMODORO_LONG_MAX_MINS);
        self.settings.pomodoro_cycle = self
            .settings
            .pomodoro_cycle
            .clamp(timer::POMODORO_CYCLE_MIN, timer::POMODORO_CYCLE_MAX);
        for task in &mut self.tasks {
            task.sanitize_details();
        }
        self.plan_snapshots.retain(|day, snap| {
            if !is_canonical_day_key(day) {
                return false;
            }
            snap.planned_mins = snap.planned_mins.min(PLANNED_MINS_MAX);
            snap.without_estimate = snap.without_estimate.min(WITHOUT_ESTIMATE_MAX);
            true
        });
        self.timer.cycle_done = self.timer.cycle_done.min(self.settings.pomodoro_cycle);
        timer::refresh_idle_pomodoro(self);
    }

    /// Give every legacy or duplicate session id a fresh unique id and raise
    /// `next_session_id` past every id. Returns whether anything changed.
    pub fn normalize_session_ids(&mut self) -> Result<bool, String> {
        let before = (
            self.next_session_id,
            self.sessions.iter().map(|s| s.id).collect::<Vec<_>>(),
        );
        let exhausted = || "This data has run out of session ids and was not loaded.".to_owned();
        let highest = self
            .sessions
            .iter()
            .map(|session| session.id)
            .max()
            .unwrap_or(0);
        let mut next = self
            .next_session_id
            .max(1)
            .max(highest.checked_add(1).ok_or_else(|| {
                "This data has run out of session ids and was not loaded.".to_owned()
            })?);
        let mut seen = std::collections::BTreeSet::new();
        for session in &mut self.sessions {
            if session.id != 0 && seen.insert(session.id) {
                continue;
            }
            while session.id == 0 || seen.contains(&session.id) {
                session.id = next;
                next = next.checked_add(1).ok_or_else(exhausted)?;
            }
            seen.insert(session.id);
        }
        self.next_session_id = next;
        Ok(before
            != (
                self.next_session_id,
                self.sessions.iter().map(|s| s.id).collect::<Vec<_>>(),
            ))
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

// shortcut: two processes sharing this data dir are last-writer-wins, add a single-instance lock if multi-window becomes supported.
#[derive(Clone, Debug)]
pub struct Store {
    pub dir: PathBuf,
    pub path: PathBuf,
    pub backup_path: PathBuf,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LoadOutcome {
    Fresh(StateFile),
    Loaded(StateFile),
    Recovered { state: StateFile, message: String },
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

impl Store {
    pub fn new() -> Store {
        let dir = std::env::var_os("AMMOLITE_DATA_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                directories::ProjectDirs::from("", "", "ammolite")
                    .map(|dirs| dirs.data_dir().to_path_buf())
            })
            .unwrap_or_else(|| PathBuf::from(".ammolite"));
        Store::from_dir(dir)
    }

    pub fn from_dir(dir: PathBuf) -> Store {
        Store {
            path: dir.join("state.json"),
            backup_path: dir.join("state.json.bak"),
            dir,
        }
    }

    pub fn load(&self) -> LoadOutcome {
        match std::fs::read(&self.path) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                LoadOutcome::Fresh(StateFile::default())
            }
            Err(_) => self.recover(),
            Ok(bytes) => match serde_json::from_slice::<StateFile>(&bytes) {
                Ok(mut state) if state.version == STATE_VERSION => {
                    match state.normalize_session_ids() {
                        Ok(_) => {
                            state.normalize_loaded();
                            LoadOutcome::Loaded(state)
                        }
                        Err(_) => self.recover(),
                    }
                }
                _ => self.recover(),
            },
        }
    }

    fn recover(&self) -> LoadOutcome {
        // Keep the unreadable file for inspection, replacing any older backup.
        let _ = std::fs::remove_file(&self.backup_path);
        let _ = std::fs::rename(&self.path, &self.backup_path);
        LoadOutcome::Recovered {
            state: StateFile::default(),
            message: RECOVERY_MESSAGE.to_owned(),
        }
    }

    pub fn save(&self, state: &StateFile) -> Result<(), String> {
        let tmp = self.dir.join("state.json.tmp");
        let attempt = || -> std::io::Result<()> {
            std::fs::create_dir_all(&self.dir)?;
            let mut json = serde_json::to_vec_pretty(state)
                .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
            json.push(b'\n');
            std::fs::write(&tmp, json)?;
            replace_file(&tmp, &self.path)
        };
        attempt().map_err(|err| {
            let _ = std::fs::remove_file(&tmp);
            format!("Could not save to {}: {err}", self.path.display())
        })
    }
}

/// Rename `from` over `to`, replacing an existing `to` atomically.
/// `std::fs::rename` refuses to replace an existing file on Windows.
pub(crate) fn replace_file(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    #[cfg(not(windows))]
    {
        let _ = to;
        std::fs::rename(from, to)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
        const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
        }
        let wide = |path: &std::path::Path| -> Vec<u16> {
            path.as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        };
        let from = wide(from);
        let to = wide(to);
        let ok = unsafe {
            MoveFileExW(
                from.as_ptr(),
                to.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if ok == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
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
        assert!(!s.settings.reduced_motion);
        assert_eq!(s.timer.mode, Mode::Pomodoro);
        assert_eq!(s.timer.status, crate::timer::Status::Idle);
        assert_eq!(s.timer.target_secs, 1500);
        assert!(s.sessions.is_empty());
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

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ammolite-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn cleanup(dir: &std::path::Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn store_roundtrip_and_paths() {
        let dir = temp_dir("roundtrip");
        let store = Store::from_dir(dir.clone());
        assert_eq!(store.dir, dir);
        assert_eq!(store.path, dir.join("state.json"));
        assert_eq!(store.backup_path, dir.join("state.json.bak"));

        let mut state = StateFile::default();
        state.tasks.push(Task {
            id: 1,
            title: "Ship core".to_owned(),
            done: false,
            created_at: 1_700_000_000,
            logged_secs: 90,
            pomodoros: 1,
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
        });
        state.next_id = 2;
        state.day_log.insert("2026-02-10".to_owned(), 90);
        state.settings.theme = Theme::Dark;
        state.settings.mode = Mode::Flowtime;
        state.timer = Timer::for_mode(Mode::Flowtime, 1500);

        store.save(&state).unwrap();
        assert!(!dir.join("state.json.tmp").exists());
        // Saving again replaces the existing state file.
        state.tasks[0].title = "Ship core v2".to_owned();
        store.save(&state).unwrap();
        match store.load() {
            LoadOutcome::Loaded(loaded) => assert_eq!(loaded, state),
            other => panic!("expected Loaded, got {other:?}"),
        }
        cleanup(&dir);
    }

    #[test]
    fn auto_check_updates_defaults_true_and_roundtrips() {
        assert!(Settings::default().auto_check_updates);
        let mut value = serde_json::to_value(StateFile::default()).unwrap();
        value["settings"]
            .as_object_mut()
            .unwrap()
            .remove("auto_check_updates");
        let state: StateFile = serde_json::from_value(value).unwrap();
        assert!(state.settings.auto_check_updates);
        let mut state = StateFile::default();
        state.settings.auto_check_updates = false;
        let json = serde_json::to_string(&state).unwrap();
        let back: StateFile = serde_json::from_str(&json).unwrap();
        assert!(!back.settings.auto_check_updates);
    }

    #[test]
    fn old_state_without_reduced_motion_loads_and_migrates_on_save() {
        let dir = temp_dir("old-settings");
        let store = Store::from_dir(dir.clone());
        let mut state = StateFile::default();
        state.settings.theme = Theme::Dark;
        state.settings.mode = Mode::Flowtime;
        state.next_id = 2;
        state.tasks.push(Task {
            id: 1,
            title: "Keep me".to_owned(),
            done: false,
            created_at: 1_700_000_000,
            logged_secs: 90,
            pomodoros: 1,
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
        });
        let mut value = serde_json::to_value(&state).unwrap();
        value["settings"]
            .as_object_mut()
            .unwrap()
            .remove("reduced_motion");
        std::fs::write(&store.path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();

        let mut loaded = match store.load() {
            LoadOutcome::Loaded(loaded) => loaded,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.version, STATE_VERSION);
        assert_eq!(loaded.tasks, state.tasks);
        assert_eq!(loaded.settings.theme, Theme::Dark);
        assert_eq!(loaded.settings.mode, Mode::Flowtime);
        assert!(!loaded.settings.reduced_motion);

        loaded.settings.reduced_motion = true;
        store.save(&loaded).unwrap();
        match store.load() {
            LoadOutcome::Loaded(again) => {
                assert!(again.settings.reduced_motion);
                assert_eq!(again.tasks, state.tasks);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }
        cleanup(&dir);
    }

    #[test]
    fn old_state_without_tags_and_sessions_loads_with_empty_defaults() {
        let dir = temp_dir("old-tags-sessions");
        let store = Store::from_dir(dir.clone());
        let mut state = StateFile {
            next_id: 3,
            ..Default::default()
        };
        state.tasks.push(Task {
            id: 1,
            title: "Tagged".to_owned(),
            done: false,
            created_at: 1_700_000_000,
            logged_secs: 60,
            pomodoros: 1,
            tags: vec!["work".to_owned()],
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
        });
        state.tasks.push(Task {
            id: 2,
            title: "Plain".to_owned(),
            done: false,
            created_at: 1_700_000_000,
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
        });
        state.sessions.push(FocusSession {
            day: "2026-02-10".to_owned(),
            secs: 60,
            task_id: Some(1),
            tags: vec!["work".to_owned()],
            mode: Mode::Pomodoro,
            id: 1,
            counted_pomodoro: false,
            repeat_closed: false,
        });

        let mut value = serde_json::to_value(&state).unwrap();
        value.as_object_mut().unwrap().remove("sessions");
        for task in value["tasks"].as_array_mut().unwrap() {
            task.as_object_mut().unwrap().remove("tags");
        }
        std::fs::write(&store.path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();

        let mut loaded = match store.load() {
            LoadOutcome::Loaded(loaded) => loaded,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.version, STATE_VERSION);
        assert!(loaded.sessions.is_empty());
        assert!(loaded.tasks.iter().all(|task| task.tags.is_empty()));
        assert!(!store.backup_path.exists());
        assert_eq!(loaded.tasks[0].title, "Tagged");
        assert_eq!(loaded.tasks[0].logged_secs, 60);

        loaded.tasks[0].tags = vec!["work".to_owned()];
        loaded.sessions = state.sessions.clone();
        store.save(&loaded).unwrap();
        match store.load() {
            LoadOutcome::Loaded(again) => {
                assert_eq!(again.tasks[0].tags, vec!["work".to_owned()]);
                assert_eq!(again.sessions, state.sessions);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }
        cleanup(&dir);
    }

    #[test]
    fn theme_catalog_has_124_unique_options_in_order_with_light_dark_filters() {
        assert_eq!(STATE_VERSION, 1);
        assert_eq!(Theme::ALL.len(), 124);
        assert_eq!(Theme::default(), Theme::Light);
        let mut labels = std::collections::BTreeSet::new();
        for (index, theme) in Theme::ALL.into_iter().enumerate() {
            assert_eq!(theme as usize, index);
            let label = theme.label();
            assert!(!label.is_empty());
            assert!(!label.contains('\u{2014}'), "{label}");
            assert!(labels.insert(label), "duplicate label {label}");
        }
        assert_eq!(
            Theme::ALL.iter().filter(|theme| theme.is_light()).count(),
            44
        );
        assert_eq!(
            Theme::ALL.iter().filter(|theme| theme.is_dark()).count(),
            80
        );
        assert!(Theme::Light.is_light());
        assert!(Theme::Dark.is_dark());
        assert_eq!(Theme::Light.toggle_target(), Theme::Dark);
        assert_eq!(Theme::Dark.toggle_target(), Theme::Light);
        assert_eq!(Theme::TokyoNight.toggle_target(), Theme::Light);
        assert_eq!(Theme::Latte.toggle_target(), Theme::Dark);

        assert_eq!(Theme::filtered("", ThemeFilter::All), Theme::ALL);
        assert_eq!(Theme::filtered("", ThemeFilter::Light).len(), 44);
        assert_eq!(Theme::filtered("", ThemeFilter::Dark).len(), 80);
        for theme in Theme::filtered("", ThemeFilter::Light) {
            assert!(theme.is_light());
        }
        for theme in Theme::filtered("", ThemeFilter::Dark) {
            assert!(theme.is_dark());
        }
        assert_eq!(
            ThemeFilter::ALL.map(ThemeFilter::label),
            ["All", "Light", "Dark"]
        );
    }

    #[test]
    fn theme_search_matches_labels_and_variant_names_case_insensitively() {
        let tokyo = Theme::filtered("  TOKYO  ", ThemeFilter::All);
        for expected in [
            Theme::TokyoNight,
            Theme::TokyoNightStorm,
            Theme::TokyoNightDay,
            Theme::TokyoNightMoon,
        ] {
            assert!(tokyo.contains(&expected), "{expected:?}");
        }
        assert!(tokyo.contains(&Theme::TokyoNightMoon));
        assert_eq!(
            Theme::filtered("tokyo", ThemeFilter::Light),
            vec![Theme::TokyoNightDay]
        );
        assert!(Theme::filtered("tokyo", ThemeFilter::Dark)
            .iter()
            .all(|t| t.is_dark()));
        assert_eq!(
            Theme::filtered("rose pine", ThemeFilter::All),
            vec![Theme::RosePine, Theme::RosePineMoon, Theme::RosePineDawn]
        );
        assert!(Theme::filtered("frappé", ThemeFilter::All).contains(&Theme::CatppuccinFrappe));
        assert!(Theme::filtered("no-such-theme", ThemeFilter::All).is_empty());
    }

    #[test]
    fn theme_serde_preserves_legacy_lowercase_and_round_trips_all_variants() {
        assert_eq!(serde_json::to_string(&Theme::Light).unwrap(), "\"light\"");
        assert_eq!(serde_json::to_string(&Theme::Dark).unwrap(), "\"dark\"");
        assert_eq!(
            serde_json::to_string(&Theme::TokyoNight).unwrap(),
            "\"TokyoNight\""
        );
        for theme in Theme::ALL {
            let json = serde_json::to_string(&theme).unwrap();
            let back: Theme = serde_json::from_str(&json).unwrap();
            assert_eq!(back, theme, "{json}");
        }
        assert_eq!(
            serde_json::from_str::<Theme>("\"light\"").unwrap(),
            Theme::Light
        );
        assert_eq!(
            serde_json::from_str::<Theme>("\"dark\"").unwrap(),
            Theme::Dark
        );

        let dir = temp_dir("legacy-theme");
        for (raw, expected) in [("light", Theme::Light), ("dark", Theme::Dark)] {
            let store = Store::from_dir(dir.clone());
            let mut value = serde_json::to_value(StateFile {
                settings: Settings {
                    theme: expected,
                    ..Settings::default()
                },
                ..Default::default()
            })
            .unwrap();
            value["settings"]["theme"] = serde_json::Value::String(raw.to_owned());
            std::fs::write(&store.path, serde_json::to_vec(&value).unwrap()).unwrap();
            match store.load() {
                LoadOutcome::Loaded(loaded) => assert_eq!(loaded.settings.theme, expected),
                other => panic!("expected Loaded, got {other:?}"),
            }
        }
        cleanup(&dir);
    }

    #[test]
    fn old_state_without_schedule_session_and_idle_fields_loads_with_defaults() {
        let dir = temp_dir("old-deep-fields");
        let store = Store::from_dir(dir.clone());
        let mut state = StateFile::default();
        state.tasks.push(Task {
            id: 1,
            title: "Old task".to_owned(),
            done: false,
            created_at: 1_700_000_000,
            logged_secs: 60,
            pomodoros: 0,
            tags: Vec::new(),
            estimate_mins: None,
            due: Some("2026-12-25".to_owned()),
            repeat: Some(Repeat::Weekly),
            remind_mins: Some(540),
            done_at: None,
            archived: false,
            reminded_for: None,
            notes: String::new(),
            checklist: Vec::new(),
            snoozed_until: None,
        });
        state.sessions.push(FocusSession {
            id: 7,
            day: "2026-12-19".to_owned(),
            secs: 60,
            task_id: Some(1),
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            counted_pomodoro: false,
            repeat_closed: false,
        });
        state.next_session_id = 9;
        state.settings.idle_pause = false;
        let mut value = serde_json::to_value(&state).unwrap();
        value.as_object_mut().unwrap().remove("next_session_id");
        value["settings"]
            .as_object_mut()
            .unwrap()
            .remove("idle_pause");
        for task in value["tasks"].as_array_mut().unwrap() {
            for field in [
                "due",
                "repeat",
                "remind_mins",
                "done_at",
                "archived",
                "reminded_for",
            ] {
                task.as_object_mut().unwrap().remove(field);
            }
        }
        for session in value["sessions"].as_array_mut().unwrap() {
            session.as_object_mut().unwrap().remove("id");
            session.as_object_mut().unwrap().remove("counted_pomodoro");
        }
        std::fs::write(&store.path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();

        let loaded = match store.load() {
            LoadOutcome::Loaded(loaded) => loaded,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert!(loaded.settings.idle_pause);
        assert_eq!(loaded.tasks[0].due, None);
        assert_eq!(loaded.tasks[0].repeat, None);
        assert_eq!(loaded.tasks[0].remind_mins, None);
        assert_eq!(loaded.tasks[0].done_at, None);
        assert!(!loaded.tasks[0].archived);
        assert_eq!(loaded.tasks[0].reminded_for, None);
        assert!(!loaded.sessions[0].counted_pomodoro);
        // The legacy session had no id and is normalized in memory.
        assert_eq!(loaded.sessions[0].id, 1);
        assert_eq!(loaded.next_session_id, 2);
        cleanup(&dir);
    }

    #[test]
    fn normalize_session_ids_assigns_zero_and_duplicate_ids_and_raises_counter() {
        let mut state = StateFile {
            sessions: vec![
                FocusSession {
                    id: 0,
                    day: "2026-12-19".into(),
                    secs: 60,
                    task_id: None,
                    tags: Vec::new(),
                    mode: Mode::Pomodoro,
                    counted_pomodoro: false,
                    repeat_closed: false,
                },
                FocusSession {
                    id: 5,
                    day: "2026-12-19".into(),
                    secs: 60,
                    task_id: None,
                    tags: Vec::new(),
                    mode: Mode::Pomodoro,
                    counted_pomodoro: false,
                    repeat_closed: false,
                },
                FocusSession {
                    id: 5,
                    day: "2026-12-19".into(),
                    secs: 60,
                    task_id: None,
                    tags: Vec::new(),
                    mode: Mode::Pomodoro,
                    counted_pomodoro: false,
                    repeat_closed: false,
                },
                FocusSession {
                    id: 0,
                    day: "2026-12-19".into(),
                    secs: 60,
                    task_id: None,
                    tags: Vec::new(),
                    mode: Mode::Pomodoro,
                    counted_pomodoro: false,
                    repeat_closed: false,
                },
            ],
            ..Default::default()
        };
        assert!(state.normalize_session_ids().unwrap());
        assert_eq!(
            state.sessions.iter().map(|s| s.id).collect::<Vec<_>>(),
            vec![6, 5, 7, 8]
        );
        assert_eq!(state.next_session_id, 9);
        assert!(!state.normalize_session_ids().unwrap());

        let mut raised = StateFile::default();
        raised.sessions.push(FocusSession {
            id: 3,
            day: "2026-12-19".into(),
            secs: 60,
            task_id: None,
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            counted_pomodoro: false,
            repeat_closed: false,
        });
        assert!(raised.normalize_session_ids().unwrap());
        assert_eq!(raised.next_session_id, 4);
        assert!(!raised.normalize_session_ids().unwrap());
    }

    #[test]
    fn exhausted_session_ids_error_and_recover_instead_of_looping() {
        let mut state = StateFile::default();
        state.sessions.push(FocusSession {
            id: u64::MAX,
            day: "2026-12-19".into(),
            secs: 60,
            task_id: None,
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            counted_pomodoro: false,
            repeat_closed: false,
        });
        assert!(state.normalize_session_ids().is_err());

        let root = temp_dir("exhausted-session-ids");
        let store = Store::from_dir(root.join("exhausted"));
        std::fs::create_dir_all(&store.dir).unwrap();
        std::fs::write(&store.path, serde_json::to_vec(&state).unwrap()).unwrap();
        assert!(matches!(store.load(), LoadOutcome::Recovered { .. }));
        cleanup(&root);
    }

    #[test]
    fn missing_file_loads_fresh() {
        let root = temp_dir("missing");
        let store = Store::from_dir(root.join("nested"));
        assert_eq!(store.load(), LoadOutcome::Fresh(StateFile::default()));
        cleanup(&root);
    }

    #[test]
    fn corrupt_json_is_backed_up_and_replaced() {
        let dir = temp_dir("corrupt");
        let store = Store::from_dir(dir.clone());
        let bad = b"{ this is not json";
        std::fs::write(&store.path, bad).unwrap();
        std::fs::write(&store.backup_path, b"older backup").unwrap();

        match store.load() {
            LoadOutcome::Recovered { state, message } => {
                assert_eq!(state, StateFile::default());
                assert_eq!(message, RECOVERY_MESSAGE);
            }
            other => panic!("expected Recovered, got {other:?}"),
        }
        assert!(!store.path.exists());
        assert_eq!(std::fs::read(&store.backup_path).unwrap(), bad);

        let mut fresh = StateFile::default();
        fresh.tasks.push(Task {
            id: 1,
            title: "Start over".to_owned(),
            done: false,
            created_at: 1_700_000_000,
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
        });
        fresh.next_id = 2;
        store.save(&fresh).unwrap();
        assert_eq!(store.load(), LoadOutcome::Loaded(fresh));
        assert_eq!(std::fs::read(&store.backup_path).unwrap(), bad);
        cleanup(&dir);
    }

    #[test]
    fn wrong_version_and_non_objects_are_recovered() {
        let root = temp_dir("version");

        let store = Store::from_dir(root.join("v2"));
        std::fs::create_dir_all(&store.dir).unwrap();
        let state = StateFile {
            version: STATE_VERSION + 1,
            ..StateFile::default()
        };
        let bytes = serde_json::to_vec(&state).unwrap();
        std::fs::write(&store.path, &bytes).unwrap();
        assert!(matches!(store.load(), LoadOutcome::Recovered { .. }));
        assert!(!store.path.exists());
        assert_eq!(std::fs::read(&store.backup_path).unwrap(), bytes);

        let store = Store::from_dir(root.join("array"));
        std::fs::create_dir_all(&store.dir).unwrap();
        std::fs::write(&store.path, b"[1, 2, 3]").unwrap();
        assert!(matches!(store.load(), LoadOutcome::Recovered { .. }));
        assert_eq!(std::fs::read(&store.backup_path).unwrap(), b"[1, 2, 3]");

        let store = Store::from_dir(root.join("truncated"));
        std::fs::create_dir_all(&store.dir).unwrap();
        let full = serde_json::to_vec(&StateFile::default()).unwrap();
        let cut = &full[..full.len() / 2];
        std::fs::write(&store.path, cut).unwrap();
        assert!(matches!(store.load(), LoadOutcome::Recovered { .. }));
        assert_eq!(std::fs::read(&store.backup_path).unwrap(), cut);

        cleanup(&root);
    }

    #[test]
    fn normalize_loaded_clamps_new_settings_and_task_details() {
        let mut state = StateFile::default();
        state.settings.pomodoro_work_mins = 999;
        state.settings.pomodoro_short_break_mins = 0;
        state.settings.pomodoro_long_break_mins = 999;
        state.settings.pomodoro_cycle = 0;
        state.timer.cycle_done = 9;
        let mut task = Task {
            id: 1,
            title: "Details".to_owned(),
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
            notes: "n".repeat(crate::tags::MAX_NOTES_CHARS + 50),
            checklist: vec![ChecklistItem {
                text: "   ".to_owned(),
                done: false,
            }],
            snoozed_until: Some(1_700_000_600),
        };
        for index in 0..30 {
            task.checklist.push(ChecklistItem {
                text: format!("  {index} {}", "x".repeat(200)),
                done: index % 2 == 0,
            });
        }
        state.tasks.push(task);
        state.normalize_loaded();

        assert_eq!(state.settings.pomodoro_work_mins, 120);
        assert_eq!(state.settings.pomodoro_short_break_mins, 1);
        assert_eq!(state.settings.pomodoro_long_break_mins, 120);
        assert_eq!(state.settings.pomodoro_cycle, 1);
        assert_eq!(state.timer.cycle_done, 1);
        assert_eq!(state.timer.target_secs, 120 * 60);
        let task = &state.tasks[0];
        assert_eq!(task.notes.chars().count(), crate::tags::MAX_NOTES_CHARS);
        assert_eq!(task.checklist.len(), crate::tags::MAX_CHECKLIST_ITEMS);
        assert_eq!(
            task.checklist[0].text.chars().count(),
            crate::tags::MAX_CHECKLIST_ITEM_CHARS
        );
        assert!(task
            .checklist
            .iter()
            .all(|item| !item.text.trim().is_empty()));
        assert_eq!(task.snoozed_until, Some(1_700_000_600));
    }

    #[test]
    fn save_failure_reports_error_and_keeps_old_file() {
        let root = temp_dir("unwritable");
        let not_a_dir = root.join("not-a-dir");
        std::fs::write(&not_a_dir, b"x").unwrap();
        let store = Store::from_dir(not_a_dir);
        assert!(store.save(&StateFile::default()).is_err());
        cleanup(&root);

        // A rename that fails must leave the old state.json untouched.
        let dir = temp_dir("rename-fail");
        let store = Store::from_dir(dir.clone());
        std::fs::create_dir_all(store.path.join("keep")).unwrap();
        std::fs::write(store.path.join("keep").join("old.txt"), b"old").unwrap();
        assert!(store.save(&StateFile::default()).is_err());
        assert_eq!(
            std::fs::read(store.path.join("keep").join("old.txt")).unwrap(),
            b"old"
        );
        cleanup(&dir);
    }
}
