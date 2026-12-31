use egui::{Context, Event, Key, KeyboardShortcut, Modifiers};

use std::path::{Path, PathBuf};

use crate::model::{
    normalize_ui_scale_percent, step_ui_scale_percent, AppFont, ChecklistItem, FocusSession,
    LoadOutcome, StateFile, Store, Task, Theme, ThemeFilter, TimerDesign, UI_SCALE_DEFAULT_PERCENT,
};
use crate::plan::{self, PlanTarget};
use crate::stats::StatsRange;
use crate::tags;
use crate::timer::{self, Mode, Notice, Phase, Status, Timer};
use crate::transfer::{self, ImportSummary};
use crate::update::{UpdateEvent, UpdateState};

/// No keyboard or mouse input for this long pauses a running focus timer.
pub const IDLE_PAUSE_SECS: u64 = 300;
pub const SESSION_LOG_CAP: usize = 20;
const MIN_WINDOW_SIZE: egui::Vec2 = egui::Vec2::new(360.0, 520.0);
const DEFAULT_WINDOW_SIZE: egui::Vec2 = egui::Vec2::new(430.0, 760.0);
const MINI_DEFAULT_SIZE: egui::Vec2 = egui::Vec2::new(340.0, 220.0);
const MINI_MIN_SIZE: egui::Vec2 = egui::Vec2::new(260.0, 180.0);

fn mini_target_size(last: Option<egui::Vec2>) -> egui::Vec2 {
    match last {
        Some(size) => egui::Vec2::new(size.x.max(MINI_MIN_SIZE.x), size.y.max(MINI_MIN_SIZE.y)),
        None => MINI_DEFAULT_SIZE,
    }
}

fn title_excerpt(title: &str, max_chars: usize) -> String {
    if title.chars().count() <= max_chars {
        return title.to_owned();
    }
    let mut excerpt: String = title.chars().take(max_chars.saturating_sub(1)).collect();
    excerpt.push('…');
    excerpt
}

/// Canonical editable duration: whole minutes in a form the duration parser
/// accepts back unchanged (`25m`, `1h30m`, `1h`).
pub fn canonical_duration_text(secs: u64) -> String {
    let mins = (secs / 60).clamp(1, tags::MAX_ESTIMATE_MINS as u64);
    if mins < 60 {
        format!("{mins}m")
    } else if mins.is_multiple_of(60) {
        format!("{}h", mins / 60)
    } else {
        format!("{}h{}m", mins / 60, mins % 60)
    }
}

pub(crate) fn quick_add_id() -> egui::Id {
    egui::Id::unique("ammolite_quick_add")
}

pub(crate) fn search_id() -> egui::Id {
    egui::Id::unique("ammolite_task_search")
}

pub(crate) fn theme_search_id() -> egui::Id {
    egui::Id::unique("ammolite_theme_search")
}

pub(crate) fn details_notes_id() -> egui::Id {
    egui::Id::unique("ammolite_details_notes")
}

pub(crate) fn details_item_id() -> egui::Id {
    egui::Id::unique("ammolite_details_item")
}

pub fn count_label(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// Whether two paths name the same file, resolving symlinks along every
/// existing component and collapsing `.`/`..` even through missing folders.
fn same_path(a: &Path, b: &Path) -> bool {
    fn resolved(path: &Path) -> PathBuf {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path)
        };
        let mut out = PathBuf::new();
        for component in absolute.components() {
            match component {
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => {
                    out.pop();
                }
                other => {
                    out.push(other.as_os_str());
                    if let Ok(canonical) = out.canonicalize() {
                        out = canonical;
                    }
                }
            }
        }
        out
    }
    #[cfg(windows)]
    {
        resolved(a).to_string_lossy().to_lowercase() == resolved(b).to_string_lossy().to_lowercase()
    }
    #[cfg(not(windows))]
    {
        resolved(a) == resolved(b)
    }
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Main,
    Plan,
    Settings,
    Stats,
    FocusMode,
    TaskDetails,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    None,
    Add,
    Search,
    Row,
    DoneFold,
    DoneRow,
    ArchiveFold,
    ArchiveRow,
    TodaySummary,
    UpNext,
    StartWith,
    Mode,
    Stepper,
    Primary,
    Secondary,
    FocusView,
    MainNav,
    PlanNav,
    StatsNav,
    Settings,
    PlanPrev,
    PlanToday,
    PlanNext,
    PlanExport,
    PlanImport,
    PlanCarryOver,
    PlanRow,
    SettingsBack,
    SettingsTheme,
    SettingsScale,
    SettingsFont,
    SettingsMotion,
    SettingsTimerDesign,
    SettingsSound,
    SettingsNotifications,
    SettingsIdle,
    SettingsGoal,
    SettingsWork,
    SettingsShortBreak,
    SettingsLongBreak,
    SettingsCycle,
    SettingsAutoBreaks,
    SettingsAutoFocus,
    SettingsCloseToTray,
    SettingsAutostart,
    SettingsAutoUpdate,
    SettingsCheckNow,
    SettingsRestartNow,
    SettingsCopy,
    SettingsExport,
    SettingsImport,
    SettingsImportConfirm,
    SettingsImportCancel,
    StatsBack,
    StatsRange,
    StatsTowerTags,
    StatsLog,
    FocusModeBreak,
    FocusModePrimary,
    FocusModeSecondary,
    FocusModeExit,
    DetailsBack,
    DetailsNotes,
    DetailsNewItem,
    DetailsAdd,
    MiniBreak,
    MiniPrimary,
    MiniSecondary,
    MiniExit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReminderBanner {
    pub task_id: u64,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PomodoroSetting {
    Work,
    ShortBreak,
    LongBreak,
    Cycle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePicker {
    pub open: bool,
    pub query: String,
    pub filter: ThemeFilter,
    pub highlight: Option<Theme>,
    pub(crate) search_focus_pending: bool,
    pub(crate) scroll_to_highlight: bool,
}

impl Default for ThemePicker {
    fn default() -> Self {
        ThemePicker {
            open: false,
            query: String::new(),
            filter: ThemeFilter::All,
            highlight: None,
            search_focus_pending: false,
            scroll_to_highlight: false,
        }
    }
}

impl ThemePicker {
    pub fn results(&self) -> Vec<Theme> {
        Theme::filtered(&self.query, self.filter)
    }

    pub fn sync_highlight(&mut self, current: Theme) {
        let results = self.results();
        if results.is_empty() {
            self.highlight = None;
            return;
        }
        if self.highlight.is_some_and(|theme| results.contains(&theme)) {
            return;
        }
        self.highlight = Some(if results.contains(&current) {
            current
        } else {
            results[0]
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Title,
    Log,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub task_id: u64,
    pub text: String,
    pub kind: EditKind,
}

/// A validated import waiting for the user to confirm replacing the
/// current data. Nothing on disk changes until it is confirmed.
#[derive(Clone, Debug, PartialEq)]
pub struct PendingImport {
    pub path: PathBuf,
    pub state: StateFile,
    pub summary: ImportSummary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransferStatus {
    Ok(String),
    Err(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarryOverEntry {
    pub id: u64,
    pub prev_due: Option<String>,
    pub prev_reminded_for: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UndoAction {
    Task { task: Task, index: usize },
    Session { session: FocusSession, index: usize },
    CarryOver { entries: Vec<CarryOverEntry> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEdit {
    pub session_id: u64,
    pub text: String,
    pub focus_pending: bool,
}

#[derive(Debug)]
pub struct App {
    pub state: StateFile,
    pub store: Store,
    pub selected: Option<u64>,
    pub done_selected: Option<u64>,
    pub archive_selected: Option<u64>,
    pub search_open: bool,
    pub search_query: String,
    pub archive_open: bool,
    pub reminders: Vec<ReminderBanner>,
    pub add_text: String,
    pub focus: Focus,
    pub view: View,
    pub(crate) focus_last_activity: Option<f64>,
    pub(crate) focus_controls_bounds: egui::Rect,
    pub stats_range: StatsRange,
    pub stats_log_selected: Option<u64>,
    pub tower_tag_selected: usize,
    pub session_edit: Option<SessionEdit>,
    pub editing: Option<Edit>,
    pub done_open: bool,
    pub banner: Option<String>,
    pub save_error: Option<String>,
    pub idle_banner: Option<String>,
    /// Last deleted task or session with its index, restorable for ten seconds.
    pub undo: Option<(UndoAction, i64)>,
    last_reminder_check: Option<i64>,
    pub notice: Option<Notice>,
    pub edit_focus_pending: bool,
    pub reveal_pending: bool,
    pub copied_until: Option<i64>,
    pub pending_import: Option<PendingImport>,
    pub transfer_status: Option<TransferStatus>,
    pub theme_picker: ThemePicker,
    pub(crate) last_theme: Option<Theme>,
    pub(crate) last_reduced_motion: Option<bool>,
    pub(crate) last_app_font: Option<AppFont>,
    pub(crate) last_ui_scale_percent: Option<u16>,
    last_title: String,
    pub tray: Option<crate::tray::Tray>,
    instance_rx: Option<std::sync::mpsc::Receiver<()>>,
    allow_quit: bool,
    window_hidden: bool,
    window_minimized: bool,
    pub details_input: String,
    details_return: View,
    pub plan_week_offset: i32,
    pub plan_add_target: Option<PlanTarget>,
    pub plan_add_text: String,
    pub plan_add_focus_pending: bool,
    pub plan_overdue_open: bool,
    pub plan_unscheduled_open: bool,
    pub plan_drag: Option<u64>,
    pub plan_zones: Vec<(PlanTarget, egui::Rect)>,
    pub plan_scroll_to: Option<chrono::NaiveDate>,
    pub plan_status: Option<TransferStatus>,
    pub autostart_error: Option<String>,
    pub update: UpdateState,
    pub update_banner_dismissed: bool,
    update_rx: Option<std::sync::mpsc::Receiver<UpdateEvent>>,
    update_helper_stdin: Option<std::process::ChildStdin>,
    auto_check_done: bool,
    auto_check_at: Option<std::time::Instant>,
    quit_update_handled: bool,
    pub mini: bool,
    mini_return_focus: Focus,
    mini_restore_size: Option<egui::Vec2>,
    mini_was_maximized: bool,
    mini_size: Option<egui::Vec2>,
    last_window_size: Option<egui::Vec2>,
    last_tray: Option<crate::tray::TraySnapshot>,
}

impl App {
    pub fn new(store: Store, now: i64) -> App {
        let (state, banner) = match store.load() {
            LoadOutcome::Fresh(state) | LoadOutcome::Loaded(state) => (state, None),
            LoadOutcome::Recovered { state, message } => (state, Some(message)),
        };
        let mut app = App {
            state,
            store,
            selected: None,
            done_selected: None,
            archive_selected: None,
            search_open: false,
            search_query: String::new(),
            archive_open: false,
            reminders: Vec::new(),
            add_text: String::new(),
            focus: Focus::None,
            view: View::Main,
            focus_last_activity: None,
            focus_controls_bounds: egui::Rect::NOTHING,
            stats_range: StatsRange::default(),
            stats_log_selected: None,
            tower_tag_selected: 0,
            session_edit: None,
            editing: None,
            done_open: false,
            banner,
            save_error: None,
            idle_banner: None,
            undo: None,
            last_reminder_check: None,
            notice: None,
            edit_focus_pending: false,
            reveal_pending: false,
            copied_until: None,
            pending_import: None,
            transfer_status: None,
            theme_picker: ThemePicker::default(),
            last_theme: None,
            last_reduced_motion: None,
            last_app_font: None,
            last_ui_scale_percent: None,
            last_title: String::new(),
            tray: None,
            instance_rx: None,
            allow_quit: false,
            window_hidden: false,
            window_minimized: false,
            details_input: String::new(),
            details_return: View::Main,
            plan_week_offset: 0,
            plan_add_target: None,
            plan_add_text: String::new(),
            plan_add_focus_pending: false,
            plan_overdue_open: true,
            plan_unscheduled_open: false,
            plan_drag: None,
            plan_zones: Vec::new(),
            plan_scroll_to: None,
            plan_status: None,
            autostart_error: None,
            update: UpdateState::Idle,
            update_banner_dismissed: false,
            update_rx: None,
            update_helper_stdin: None,
            auto_check_done: false,
            auto_check_at: None,
            quit_update_handled: false,
            mini: false,
            mini_return_focus: Focus::None,
            mini_restore_size: None,
            mini_was_maximized: false,
            mini_size: None,
            last_window_size: None,
            last_tray: None,
        };
        let notices = timer::advance(&mut app.state, now);
        if let Some(notice) = notices.last() {
            app.notice = Some(*notice);
        }
        if !notices.is_empty() {
            app.save();
        }
        let mut archived = false;
        for task in &mut app.state.tasks {
            if task.done
                && !task.archived
                && task.done_at.is_some_and(|done_at| {
                    now.saturating_sub(done_at) >= crate::schedule::ARCHIVE_AFTER_SECS
                })
            {
                task.archived = true;
                archived = true;
            }
        }
        if archived {
            app.save();
        }
        app.selected = app.bound_visible().or_else(|| app.first_open());
        crate::update::cleanup_stale(&app.store.dir);
        app
    }

    pub fn save(&mut self) {
        crate::stats::record_plan_snapshot(
            &mut self.state,
            crate::schedule::local_date(unix_now()),
        );
        match self.store.save(&self.state) {
            Ok(()) => self.save_error = None,
            Err(err) => self.save_error = Some(err),
        }
    }

    pub fn timer_active(&self) -> bool {
        self.state.timer.status != Status::Idle
    }

    pub fn idle_pomodoro_break(&self) -> bool {
        self.state.timer.status == Status::Idle
            && self.state.timer.mode == Mode::Pomodoro
            && self.state.timer.phase == Phase::Break
    }

    fn first_open(&self) -> Option<u64> {
        self.visible_open().first().copied()
    }

    fn bound_visible(&self) -> Option<u64> {
        if !self.timer_active() {
            return None;
        }
        self.state
            .timer
            .task_id
            .filter(|id| self.state.tasks.iter().any(|t| t.id == *id && !t.done))
    }

    pub fn add_task(&mut self, now: i64) {
        let parsed = tags::parse_at(&self.add_text, now);
        if parsed.title.is_empty() {
            return;
        }
        self.notice = None;
        let mut id = self.state.next_id;
        while self.state.tasks.iter().any(|task| task.id == id) {
            let Some(next) = id.checked_add(1) else {
                return;
            };
            id = next;
        }
        self.state.next_id = id.saturating_add(1);
        self.state.tasks.insert(
            0,
            Task {
                id,
                title: parsed.title,
                done: false,
                created_at: now,
                logged_secs: 0,
                pomodoros: 0,
                tags: parsed.tags,
                estimate_mins: parsed.estimate_mins,
                due: parsed.due,
                repeat: parsed.repeat,
                remind_mins: parsed.remind_mins,
                done_at: None,
                archived: false,
                reminded_for: None,
                notes: String::new(),
                checklist: Vec::new(),
                snoozed_until: None,
            },
        );
        self.add_text.clear();
        if self.selected.is_none() {
            self.selected = Some(id);
        }
        self.save();
    }

    pub fn add_plan_task(&mut self, now: i64) -> bool {
        let parsed = tags::parse_at(&self.plan_add_text, now);
        if parsed.title.is_empty() {
            return false;
        }
        let due = parsed
            .due
            .or_else(|| self.plan_add_target.and_then(plan::target_due));
        // The tag parser drops !HH:MM when no @date token was typed; recover it
        // here because Plan supplies a due date from the target day.
        let remind_mins = parsed.remind_mins.or_else(|| {
            due.as_ref()?;
            self.plan_add_text
                .split_whitespace()
                .find_map(crate::schedule::parse_remind)
        });
        self.notice = None;
        let mut id = self.state.next_id;
        while self.state.tasks.iter().any(|task| task.id == id) {
            let Some(next) = id.checked_add(1) else {
                return false;
            };
            id = next;
        }
        self.state.next_id = id.saturating_add(1);
        self.state.tasks.insert(
            0,
            Task {
                id,
                title: parsed.title,
                done: false,
                created_at: now,
                logged_secs: 0,
                pomodoros: 0,
                tags: parsed.tags,
                estimate_mins: parsed.estimate_mins,
                due,
                repeat: parsed.repeat,
                remind_mins,
                done_at: None,
                archived: false,
                reminded_for: None,
                notes: String::new(),
                checklist: Vec::new(),
                snoozed_until: None,
            },
        );
        self.selected = Some(id);
        self.plan_add_text.clear();
        self.save();
        true
    }

    pub fn move_task_to_plan(&mut self, id: u64, target: PlanTarget) -> bool {
        if self.timer_active() {
            return false;
        }
        let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == id) else {
            return false;
        };
        let new_due = plan::target_due(target);
        if task.due == new_due {
            return false;
        }
        task.due = new_due;
        task.reminded_for = None;
        if task.due.is_none() {
            task.remind_mins = None;
            task.snoozed_until = None;
        }
        let done = task.done;
        self.dismiss_reminder(id);
        if done {
            self.done_selected = Some(id);
        } else {
            self.selected = Some(id);
        }
        self.save();
        true
    }

    pub fn carry_over_overdue(&mut self, now: i64) -> usize {
        if self.timer_active() {
            return 0;
        }
        let today = crate::schedule::local_date(now);
        let ids = plan::overdue_ids(&self.state.tasks, today);
        if ids.is_empty() {
            return 0;
        }
        let today_key = plan::day_key(today);
        let mut entries = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == id) {
                entries.push(CarryOverEntry {
                    id,
                    prev_due: task.due.clone(),
                    prev_reminded_for: task.reminded_for.clone(),
                });
                task.due = Some(today_key.clone());
                task.reminded_for = None;
            }
        }
        let moved = entries.len();
        if moved == 0 {
            return 0;
        }
        for entry in &entries {
            self.dismiss_reminder(entry.id);
        }
        if self.focus == Focus::PlanCarryOver {
            self.focus = if !self.visible_plan_rows(now).is_empty() {
                Focus::PlanRow
            } else {
                Focus::PlanToday
            };
        }
        self.undo = Some((UndoAction::CarryOver { entries }, now.saturating_add(10)));
        self.save();
        moved
    }

    pub fn toggle_done(&mut self, id: u64, now: i64) {
        if self.timer_active() {
            return;
        }
        let Some(index) = self.state.tasks.iter().position(|t| t.id == id) else {
            return;
        };
        self.notice = None;
        if !self.state.tasks[index].done {
            if let Some(repeat) = self.state.tasks[index].repeat {
                let today = crate::schedule::local_date(now);
                let next = crate::schedule::next_due(
                    repeat,
                    self.state.tasks[index].due.as_deref(),
                    today,
                );
                let task = &mut self.state.tasks[index];
                if let Some(next) = next {
                    task.due = Some(next);
                }
                task.logged_secs = 0;
                task.pomodoros = 0;
                task.done_at = None;
                task.reminded_for = None;
                task.snoozed_until = None;
                self.dismiss_reminder(id);
                for session in &mut self.state.sessions {
                    if session.task_id == Some(id) {
                        session.repeat_closed = true;
                    }
                }
                self.selected = Some(id);
                if self.editing.as_ref().is_some_and(|e| e.task_id == id) {
                    self.editing = None;
                    self.edit_focus_pending = false;
                }
                if self.done_selected == Some(id) {
                    self.done_selected = None;
                }
                self.save();
                return;
            }
        }
        let task = &mut self.state.tasks[index];
        task.done = !task.done;
        let now_done = task.done;
        if now_done {
            task.done_at = Some(now);
            task.snoozed_until = None;
        } else {
            task.done_at = None;
            task.archived = false;
        }
        if self.editing.as_ref().is_some_and(|e| e.task_id == id) {
            self.editing = None;
            self.edit_focus_pending = false;
        }
        if now_done {
            self.dismiss_reminder(id);
            if self.selected == Some(id) {
                self.selected = self.first_open();
            }
        }
        if !now_done && self.done_selected == Some(id) {
            self.done_selected = None;
        }
        self.save();
    }

    pub fn delete_task(&mut self, id: u64, now: i64) {
        let Some(index) = self.state.tasks.iter().position(|t| t.id == id) else {
            return;
        };
        let active = self.timer_active();
        let bound = active && self.state.timer.task_id == Some(id);
        if active && !bound {
            return;
        }
        self.notice = None;
        if bound {
            self.state.timer =
                Timer::for_mode(self.state.settings.mode, self.state.settings.countdown_secs);
        }
        let was_selected = self.selected == Some(id);
        let removed = self.state.tasks.remove(index);
        self.forget_reminder(id);
        self.undo = Some((
            UndoAction::Task {
                task: removed,
                index,
            },
            now.saturating_add(10),
        ));
        if self.done_selected == Some(id) {
            self.done_selected = None;
        }
        if self.archive_selected == Some(id) {
            self.archive_selected = None;
        }
        if self.editing.as_ref().is_some_and(|e| e.task_id == id) {
            self.editing = None;
            self.edit_focus_pending = false;
        }
        if was_selected {
            self.selected = self.first_open();
        }
        if self.focus == Focus::DoneRow {
            self.ensure_done_selection();
        }
        if self.focus == Focus::ArchiveRow {
            self.ensure_archive_selection();
        }
        self.save();
    }

    pub fn undo_last(&mut self) {
        let Some((action, _)) = self.undo.take() else {
            return;
        };
        match action {
            UndoAction::Task { task, index } => {
                if self.state.tasks.iter().any(|t| t.id == task.id) {
                    return;
                }
                let at = index.min(self.state.tasks.len());
                let id = task.id;
                let done = task.done;
                let archived = task.archived;
                self.state.tasks.insert(at, task);
                if archived {
                    self.archive_selected = Some(id);
                } else if done {
                    self.done_selected = Some(id);
                } else if !self.timer_active() {
                    self.selected = Some(id);
                }
                self.save();
            }
            UndoAction::Session { session, index } => {
                if self.state.sessions.iter().any(|s| s.id == session.id) {
                    return;
                }
                let id = session.id;
                crate::worklog::restore(&mut self.state, session, index);
                if self.view == View::Stats {
                    self.stats_log_selected = Some(id);
                }
                self.save();
            }
            UndoAction::CarryOver { entries } => {
                let mut restored = false;
                for entry in entries {
                    if let Some(task) = self.state.tasks.iter_mut().find(|t| t.id == entry.id) {
                        task.due = entry.prev_due;
                        task.reminded_for = entry.prev_reminded_for;
                        restored = true;
                    }
                }
                if restored {
                    self.save();
                }
            }
        }
    }

    pub fn undo_banner_text(&self) -> Option<String> {
        self.undo.as_ref().map(|(action, _)| match action {
            UndoAction::Task { task, .. } => {
                format!("Deleted \u{201c}{}\u{201d}", task.title)
            }
            UndoAction::Session { session, .. } => format!(
                "Deleted session: {} \u{b7} {}",
                timer::fmt_total(session.secs),
                self.session_task_label(session.task_id)
            ),
            UndoAction::CarryOver { entries } => {
                let n = entries.len();
                if n == 1 {
                    "Moved 1 task to today".to_owned()
                } else {
                    format!("Moved {n} tasks to today")
                }
            }
        })
    }

    /// Title shown for a recorded session: live, done, and archived tasks
    /// resolve by id; missing and absent tasks get their own labels.
    pub fn session_task_label(&self, task_id: Option<u64>) -> String {
        match task_id {
            None => "No task".to_owned(),
            Some(id) => self
                .state
                .tasks
                .iter()
                .find(|t| t.id == id)
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "Deleted task".to_owned()),
        }
    }

    pub fn delete_session(&mut self, session_id: u64, now: i64) -> bool {
        let Some((session, index)) = crate::worklog::remove(&mut self.state, session_id) else {
            return false;
        };
        self.notice = None;
        self.undo = Some((
            UndoAction::Session { session, index },
            now.saturating_add(10),
        ));
        if self.stats_log_selected == Some(session_id) {
            self.normalize_stats_log_selection(now);
        }
        self.save();
        true
    }

    pub fn visible_session_log(&self, now: i64) -> Vec<FocusSession> {
        let days = crate::stats::range_days(self.stats_range, now);
        let mut rows: Vec<(usize, &FocusSession)> = self
            .state
            .sessions
            .iter()
            .enumerate()
            .filter(|(_, session)| days.as_ref().is_none_or(|days| days.contains(&session.day)))
            .collect();
        rows.sort_by(|(ia, a), (ib, b)| b.day.cmp(&a.day).then_with(|| ib.cmp(ia)));
        rows.into_iter()
            .take(SESSION_LOG_CAP)
            .map(|(_, session)| session.clone())
            .collect()
    }

    pub fn session_log_total(&self, now: i64) -> usize {
        let days = crate::stats::range_days(self.stats_range, now);
        self.state
            .sessions
            .iter()
            .filter(|session| days.as_ref().is_none_or(|days| days.contains(&session.day)))
            .count()
    }

    pub fn selected_session(&self, now: i64) -> Option<u64> {
        self.stats_log_selected
            .filter(|id| self.visible_session_log(now).iter().any(|s| s.id == *id))
    }

    pub fn move_session_selection(&mut self, delta: i32, now: i64) {
        let rows = self.visible_session_log(now);
        if rows.is_empty() {
            return;
        }
        self.notice = None;
        let index = self
            .stats_log_selected
            .and_then(|id| rows.iter().position(|s| s.id == id));
        let next = match index {
            Some(index) => (index as i32 + delta).clamp(0, rows.len() as i32 - 1) as usize,
            None if delta >= 0 => 0,
            None => rows.len() - 1,
        };
        self.stats_log_selected = Some(rows[next].id);
    }

    /// Toggle whether `tag` segments Weekly towers. Persisted in Settings.
    pub fn toggle_tower_tag(&mut self, tag: &str) {
        let hidden = &mut self.state.settings.hidden_tower_tags;
        if let Some(index) = hidden.iter().position(|t| t == tag) {
            hidden.remove(index);
        } else {
            hidden.push(tag.to_owned());
        }
        self.notice = None;
        self.save();
    }

    pub fn move_tower_tag_selection(&mut self, delta: i32, now: i64) {
        let tags = crate::stats::tower_tags(&self.state, now);
        if tags.is_empty() {
            return;
        }
        let next =
            (self.tower_tag_selected as i32 + delta).clamp(0, tags.len() as i32 - 1) as usize;
        self.tower_tag_selected = next;
    }

    pub fn toggle_selected_tower_tag(&mut self, now: i64) {
        let tags = crate::stats::tower_tags(&self.state, now);
        if let Some(tag) = tags.get(self.tower_tag_selected.min(tags.len().saturating_sub(1))) {
            let tag = tag.clone();
            self.toggle_tower_tag(&tag);
        }
    }

    pub fn normalize_stats_log_selection(&mut self, now: i64) {
        let rows = self.visible_session_log(now);
        if self
            .stats_log_selected
            .is_some_and(|id| !rows.iter().any(|s| s.id == id))
        {
            self.stats_log_selected = rows.first().map(|s| s.id);
        }
    }

    fn ensure_session_selection(&mut self, now: i64) {
        let rows = self.visible_session_log(now);
        if !self
            .stats_log_selected
            .is_some_and(|id| rows.iter().any(|s| s.id == id))
        {
            self.stats_log_selected = rows.first().map(|s| s.id);
        }
    }

    pub fn start_session_edit(&mut self, session_id: u64) {
        let Some(session) = self.state.sessions.iter().find(|s| s.id == session_id) else {
            return;
        };
        self.notice = None;
        self.stats_log_selected = Some(session_id);
        self.session_edit = Some(SessionEdit {
            session_id,
            text: canonical_duration_text(session.secs),
            focus_pending: true,
        });
    }

    /// Commit the open session editor. Invalid or unchanged input simply
    /// closes it; a valid change updates totals and saves once.
    pub fn commit_session_edit(&mut self, _now: i64) -> bool {
        let Some(edit) = self.session_edit.take() else {
            return false;
        };
        let Some(mins) = tags::parse_duration_mins(&edit.text) else {
            return false;
        };
        let secs = u64::from(mins) * 60;
        if crate::worklog::update_secs(&mut self.state, edit.session_id, secs) {
            self.notice = None;
            self.save();
            return true;
        }
        false
    }

    pub fn cancel_session_edit(&mut self) {
        self.session_edit = None;
    }

    pub fn task_matches(&self, task: &Task) -> bool {
        let query = self.search_query.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        if task.title.to_lowercase().contains(&query) {
            return true;
        }
        task.tags
            .iter()
            .map(|tag| format!("#{}", tag.to_lowercase()))
            .collect::<Vec<_>>()
            .join(" ")
            .contains(&query)
    }

    pub fn visible_open(&self) -> Vec<u64> {
        self.state
            .tasks
            .iter()
            .filter(|t| !t.done && self.task_matches(t))
            .map(|t| t.id)
            .collect()
    }

    pub fn visible_done(&self) -> Vec<u64> {
        self.state
            .tasks
            .iter()
            .filter(|t| t.done && !t.archived && self.task_matches(t))
            .map(|t| t.id)
            .collect()
    }

    pub fn visible_archived(&self) -> Vec<u64> {
        self.state
            .tasks
            .iter()
            .filter(|t| t.done && t.archived && self.task_matches(t))
            .map(|t| t.id)
            .collect()
    }

    pub fn search_filtering(&self) -> bool {
        !self.search_query.trim().is_empty()
    }

    pub fn archive_forced_open(&self) -> bool {
        self.search_filtering() && !self.visible_archived().is_empty()
    }

    pub fn archive_fold_open(&self) -> bool {
        self.archive_open || self.archive_forced_open()
    }

    pub fn toggle_archive_fold(&mut self) {
        if !self.archive_forced_open() {
            self.archive_open = !self.archive_open;
        }
    }

    pub fn open_search(&mut self) {
        if !self.search_open {
            self.search_open = true;
            self.search_query.clear();
        }
        self.focus = Focus::Search;
    }

    pub fn close_search(&mut self) {
        self.search_open = false;
        self.search_query.clear();
        if self.focus == Focus::Search {
            self.focus = Focus::None;
        }
        self.normalize_filtered_selection();
    }

    pub fn toggle_search(&mut self) {
        if self.search_open {
            self.close_search();
        } else {
            self.open_search();
        }
    }

    pub fn normalize_filtered_selection(&mut self) {
        let open = self.visible_open();
        let done = self.visible_done();
        let archived = self.visible_archived();
        if !self.selected.is_some_and(|id| open.contains(&id)) {
            self.selected = open.first().copied();
        }
        if !self.done_selected.is_some_and(|id| done.contains(&id)) {
            self.done_selected = done.first().copied();
        }
        if !self
            .archive_selected
            .is_some_and(|id| archived.contains(&id))
        {
            self.archive_selected = archived.first().copied();
        }
    }

    pub fn archive_task(&mut self, id: u64) -> bool {
        if self.timer_active() {
            return false;
        }
        let found = match self
            .state
            .tasks
            .iter_mut()
            .find(|t| t.id == id && t.done && !t.archived)
        {
            Some(task) => {
                task.archived = true;
                true
            }
            None => false,
        };
        if !found {
            return false;
        }
        if self.done_selected == Some(id) {
            self.done_selected = None;
        }
        if self.focus == Focus::DoneRow {
            self.ensure_done_selection();
        }
        self.save();
        true
    }

    pub fn restore_task(&mut self, id: u64) -> bool {
        if self.timer_active() {
            return false;
        }
        let found = match self
            .state
            .tasks
            .iter_mut()
            .find(|t| t.id == id && t.done && t.archived)
        {
            Some(task) => {
                task.archived = false;
                true
            }
            None => false,
        };
        if !found {
            return false;
        }
        self.forget_reminder(id);
        if self.archive_selected == Some(id) {
            self.archive_selected = None;
        }
        self.save();
        true
    }

    pub fn move_archive_selection(&mut self, delta: i32) {
        let archived = self.visible_archived();
        if archived.is_empty() {
            return;
        }
        self.notice = None;
        let index = self
            .archive_selected
            .and_then(|id| archived.iter().position(|&x| x == id));
        let next = match index {
            Some(index) => (index as i32 + delta).clamp(0, archived.len() as i32 - 1) as usize,
            None if delta >= 0 => 0,
            None => archived.len() - 1,
        };
        self.archive_selected = Some(archived[next]);
    }

    pub fn selected_archived(&self) -> Option<u64> {
        self.archive_selected
            .filter(|id| self.visible_archived().contains(id))
    }

    pub fn check_reminders(&mut self, now: i64) -> bool {
        let mut fired = Vec::new();
        for task in &mut self.state.tasks {
            if crate::schedule::reminder_ready(task, now) {
                if let Some(due) = task.due.clone() {
                    task.reminded_for = Some(due);
                    task.snoozed_until = None;
                    let mins = task.remind_mins.unwrap_or(0);
                    fired.push((
                        task.id,
                        task.title.clone(),
                        crate::schedule::fmt_remind(mins),
                    ));
                }
            }
        }
        if fired.is_empty() {
            return false;
        }
        for (task_id, title, time) in fired {
            let text = format!("Reminder: {title} \u{b7} {time}");
            self.reminders.push(ReminderBanner {
                task_id,
                text: text.clone(),
            });
            crate::alerts::notify_reminder(
                &title,
                self.state.settings.sound,
                self.state.settings.notifications,
            );
        }
        self.save();
        true
    }

    pub fn dismiss_reminder(&mut self, task_id: u64) {
        self.reminders
            .retain(|reminder| reminder.task_id != task_id);
    }

    pub fn snooze_reminder(&mut self, task_id: u64, now: i64) {
        let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == task_id) else {
            self.dismiss_reminder(task_id);
            return;
        };
        task.reminded_for = None;
        task.snoozed_until = Some(now.saturating_add(600));
        self.dismiss_reminder(task_id);
        self.save();
    }

    fn forget_reminder(&mut self, task_id: u64) {
        self.dismiss_reminder(task_id);
    }

    /// Swap the selected open task with its open neighbour, so the list
    /// order can follow the day's priorities. Done tasks keep their place.
    pub fn move_task(&mut self, delta: i32) {
        if self.timer_active() {
            return;
        }
        let Some(id) = self.selected_open() else {
            return;
        };
        let open: Vec<usize> = self
            .state
            .tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.done && self.task_matches(t))
            .map(|(index, _)| index)
            .collect();
        let Some(position) = open
            .iter()
            .position(|&index| self.state.tasks[index].id == id)
        else {
            return;
        };
        let target = position as i32 + delta;
        if target < 0 || target as usize >= open.len() {
            return;
        }
        self.state.tasks.swap(open[position], open[target as usize]);
        self.save();
    }

    pub fn select_task(&mut self, id: u64) {
        if self.timer_active() {
            return;
        }
        if self.state.tasks.iter().any(|t| t.id == id && !t.done) {
            self.notice = None;
            self.selected = Some(id);
        }
    }

    pub fn start_edit(&mut self, id: u64) {
        if self.timer_active() {
            return;
        }
        if let Some(task) = self.state.tasks.iter().find(|t| t.id == id && !t.done) {
            self.notice = None;
            self.editing = Some(Edit {
                task_id: id,
                text: tags::compose(
                    &task.title,
                    &task.tags,
                    task.estimate_mins,
                    task.due.as_deref(),
                    task.repeat,
                    task.remind_mins,
                ),
                kind: EditKind::Title,
            });
            self.edit_focus_pending = true;
        }
    }

    pub fn start_log(&mut self, id: u64) {
        if self.timer_active() {
            return;
        }
        if self.state.tasks.iter().any(|t| t.id == id && !t.done) {
            self.notice = None;
            self.editing = Some(Edit {
                task_id: id,
                text: String::new(),
                kind: EditKind::Log,
            });
            self.edit_focus_pending = true;
        }
    }

    pub fn commit_edit(&mut self, now: i64) {
        if self.timer_active() {
            self.cancel_edit();
            return;
        }
        let Some(edit) = self.editing.take() else {
            return;
        };
        self.notice = None;
        self.edit_focus_pending = false;
        if edit.kind == EditKind::Log {
            if let Some(mins) = tags::parse_duration_mins(&edit.text) {
                timer::log_manual(&mut self.state, edit.task_id, mins, now);
                self.save();
            }
            return;
        }
        let parsed = tags::parse_at(&edit.text, now);
        if parsed.title.is_empty() {
            return;
        }
        let mut changed = false;
        if let Some(task) = self.state.tasks.iter_mut().find(|t| t.id == edit.task_id) {
            if task.title != parsed.title
                || task.tags != parsed.tags
                || task.estimate_mins != parsed.estimate_mins
                || task.due != parsed.due
                || task.repeat != parsed.repeat
                || task.remind_mins != parsed.remind_mins
            {
                task.title = parsed.title;
                task.tags = parsed.tags;
                task.estimate_mins = parsed.estimate_mins;
                task.due = parsed.due;
                task.repeat = parsed.repeat;
                task.remind_mins = parsed.remind_mins;
                changed = true;
            }
        }
        if changed {
            self.save();
        }
    }

    pub fn cancel_edit(&mut self) {
        self.editing = None;
        self.edit_focus_pending = false;
    }

    pub fn toggle_primary(&mut self, now: i64) {
        self.commit_edit(now);
        let changed = match self.state.timer.status {
            Status::Idle => timer::start(&mut self.state, self.selected, now),
            Status::Running => timer::pause(&mut self.state, now),
            Status::Paused => timer::resume(&mut self.state, now),
        };
        if changed {
            self.notice = None;
            self.idle_banner = None;
            self.save();
        }
    }

    pub fn stop_timer(&mut self, now: i64) {
        if timer::stop(&mut self.state, now) {
            self.notice = None;
            self.idle_banner = None;
            self.save();
        }
    }

    pub fn take_break(&mut self, now: i64) {
        if timer::take_break(&mut self.state, now) {
            self.notice = None;
            self.idle_banner = None;
            self.save();
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if timer::set_mode(&mut self.state, mode) {
            self.notice = None;
            self.idle_banner = None;
            self.save();
        }
    }

    pub fn step_countdown(&mut self, dir: i32) {
        if timer::step_countdown(&mut self.state, dir) {
            self.notice = None;
            self.idle_banner = None;
            self.save();
        }
    }

    pub fn set_theme(&mut self, theme: Theme) {
        if self.state.settings.theme == theme {
            return;
        }
        self.notice = None;
        self.state.settings.theme = theme;
        self.save();
    }

    pub fn toggle_theme(&mut self) {
        let next = self.state.settings.theme.toggle_target();
        self.set_theme(next);
    }

    pub fn open_theme_picker(&mut self, ctx: &Context) {
        self.theme_picker.open = true;
        self.theme_picker.query.clear();
        self.theme_picker.filter = ThemeFilter::All;
        self.theme_picker.highlight = Some(self.state.settings.theme);
        self.theme_picker.search_focus_pending = true;
        self.theme_picker.scroll_to_highlight = true;
        ctx.memory_mut(|memory| memory.request_focus(theme_search_id()));
    }

    pub fn close_theme_picker(&mut self, ctx: &Context) {
        self.theme_picker = ThemePicker::default();
        self.focus = Focus::SettingsTheme;
        ctx.memory_mut(|memory| memory.surrender_focus(theme_search_id()));
    }

    pub fn set_theme_filter(&mut self, filter: ThemeFilter) {
        if self.theme_picker.filter == filter {
            return;
        }
        self.theme_picker.filter = filter;
        self.theme_picker.sync_highlight(self.state.settings.theme);
        self.theme_picker.scroll_to_highlight = true;
        self.theme_picker.search_focus_pending = true;
    }

    pub fn cycle_theme_filter(&mut self, dir: i32) {
        let current = self.theme_picker.filter;
        let index = ThemeFilter::ALL
            .iter()
            .position(|filter| *filter == current)
            .unwrap_or(0);
        let next = (index as i32 + dir).rem_euclid(ThemeFilter::ALL.len() as i32) as usize;
        self.set_theme_filter(ThemeFilter::ALL[next]);
    }

    pub fn move_theme_highlight(&mut self, delta: i32) {
        let results = self.theme_picker.results();
        if results.is_empty() {
            self.theme_picker.highlight = None;
            return;
        }
        let index = self
            .theme_picker
            .highlight
            .and_then(|theme| results.iter().position(|candidate| *candidate == theme));
        let next = match index {
            Some(index) => (index as i32 + delta).rem_euclid(results.len() as i32) as usize,
            None if delta >= 0 => 0,
            None => results.len() - 1,
        };
        self.theme_picker.highlight = Some(results[next]);
        self.theme_picker.scroll_to_highlight = true;
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        if self.state.settings.reduced_motion == reduced {
            return;
        }
        self.state.settings.reduced_motion = reduced;
        self.save();
    }

    pub fn set_timer_design(&mut self, design: TimerDesign) {
        if self.state.settings.timer_design == design {
            return;
        }
        self.notice = None;
        self.state.settings.timer_design = design;
        self.save();
    }

    pub fn set_app_font(&mut self, app_font: AppFont) {
        if self.state.settings.app_font == app_font {
            return;
        }
        self.state.settings.app_font = app_font;
        self.save();
    }

    pub fn set_ui_scale_percent(&mut self, percent: u16) {
        let percent = normalize_ui_scale_percent(percent);
        if self.state.settings.ui_scale_percent == percent {
            return;
        }
        self.state.settings.ui_scale_percent = percent;
        self.save();
    }

    pub fn step_ui_scale(&mut self, delta_steps: i32) {
        let next = step_ui_scale_percent(self.state.settings.ui_scale_percent, delta_steps);
        self.set_ui_scale_percent(next);
    }

    pub fn reset_ui_scale(&mut self) {
        self.set_ui_scale_percent(UI_SCALE_DEFAULT_PERCENT);
    }

    pub fn set_sound(&mut self, sound: bool) {
        if self.state.settings.sound == sound {
            return;
        }
        self.state.settings.sound = sound;
        self.save();
        if sound {
            crate::alerts::play_chime(crate::timer::Notice::WorkFinished);
        }
    }

    pub fn set_daily_goal(&mut self, minutes: u32) {
        let minutes = minutes.min(720);
        if minutes == self.state.settings.daily_goal_mins {
            return;
        }
        self.state.settings.daily_goal_mins = minutes;
        self.save();
    }

    pub fn step_daily_goal(&mut self, steps: i32) {
        let next = (self.state.settings.daily_goal_mins as i32 + steps * 30).clamp(0, 720);
        self.set_daily_goal(next as u32);
    }

    pub fn set_notifications(&mut self, notifications: bool) {
        if self.state.settings.notifications == notifications {
            return;
        }
        self.state.settings.notifications = notifications;
        self.save();
    }

    pub fn set_idle_pause(&mut self, enabled: bool) {
        if self.state.settings.idle_pause == enabled {
            return;
        }
        self.state.settings.idle_pause = enabled;
        self.save();
    }

    pub fn step_pomodoro(&mut self, field: PomodoroSetting, dir: i32) {
        use crate::timer::{
            POMODORO_CYCLE_MAX, POMODORO_CYCLE_MIN, POMODORO_LONG_MAX_MINS, POMODORO_LONG_MIN_MINS,
            POMODORO_SHORT_MAX_MINS, POMODORO_SHORT_MIN_MINS, POMODORO_WORK_MAX_MINS,
            POMODORO_WORK_MIN_MINS,
        };
        let settings = &mut self.state.settings;
        let (value, min, max, step) = match field {
            PomodoroSetting::Work => (
                settings.pomodoro_work_mins,
                POMODORO_WORK_MIN_MINS,
                POMODORO_WORK_MAX_MINS,
                5,
            ),
            PomodoroSetting::ShortBreak => (
                settings.pomodoro_short_break_mins,
                POMODORO_SHORT_MIN_MINS,
                POMODORO_SHORT_MAX_MINS,
                1,
            ),
            PomodoroSetting::LongBreak => (
                settings.pomodoro_long_break_mins,
                POMODORO_LONG_MIN_MINS,
                POMODORO_LONG_MAX_MINS,
                5,
            ),
            PomodoroSetting::Cycle => (
                settings.pomodoro_cycle,
                POMODORO_CYCLE_MIN,
                POMODORO_CYCLE_MAX,
                1,
            ),
        };
        let next = (value as i32 + dir * step).clamp(min as i32, max as i32) as u32;
        if next == value {
            return;
        }
        let cycle_changed = matches!(field, PomodoroSetting::Cycle);
        match field {
            PomodoroSetting::Work => settings.pomodoro_work_mins = next,
            PomodoroSetting::ShortBreak => settings.pomodoro_short_break_mins = next,
            PomodoroSetting::LongBreak => settings.pomodoro_long_break_mins = next,
            PomodoroSetting::Cycle => settings.pomodoro_cycle = next,
        }
        if cycle_changed {
            self.state.timer.cycle_done = self.state.timer.cycle_done.min(next);
        }
        timer::refresh_idle_pomodoro(&mut self.state);
        self.save();
    }

    pub fn set_auto_start_breaks(&mut self, enabled: bool) {
        if self.state.settings.auto_start_breaks == enabled {
            return;
        }
        self.state.settings.auto_start_breaks = enabled;
        self.save();
    }

    pub fn set_auto_start_focus(&mut self, enabled: bool) {
        if self.state.settings.auto_start_focus == enabled {
            return;
        }
        self.state.settings.auto_start_focus = enabled;
        self.save();
    }

    pub fn set_close_to_tray(&mut self, enabled: bool) {
        if self.state.settings.close_to_tray == enabled {
            return;
        }
        self.state.settings.close_to_tray = enabled;
        self.save();
    }

    pub fn set_launch_at_login(&mut self, enabled: bool) {
        if self.state.settings.launch_at_login == enabled {
            return;
        }
        match crate::autostart::set(enabled) {
            Ok(()) => {
                self.state.settings.launch_at_login = enabled;
                self.autostart_error = None;
                self.save();
            }
            Err(err) => self.autostart_error = Some(err),
        }
    }

    pub fn set_auto_check_updates(&mut self, enabled: bool) {
        if self.state.settings.auto_check_updates == enabled {
            return;
        }
        self.state.settings.auto_check_updates = enabled;
        self.save();
    }

    pub fn check_now(&mut self, ctx: &egui::Context) {
        if self.update.is_busy() || self.update.ready().is_some() {
            return;
        }
        self.update = UpdateState::Checking;
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some(rx);
        crate::update::spawn_worker(ctx.clone(), tx, self.store.dir.clone());
    }

    fn poll_update(&mut self) {
        let Some(rx) = self.update_rx.as_ref() else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(UpdateEvent::UpToDate) => self.update = UpdateState::UpToDate,
                Ok(UpdateEvent::Downloading {
                    version,
                    downloaded,
                    total,
                }) => {
                    self.update = UpdateState::Downloading {
                        version,
                        downloaded,
                        total,
                    };
                }
                Ok(UpdateEvent::Ready { version, path }) => {
                    self.update = UpdateState::Ready { version, path };
                    self.update_banner_dismissed = false;
                }
                Ok(UpdateEvent::Error(message)) => self.update = UpdateState::Error(message),
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.update_rx = None;
                    if self.update.is_busy() {
                        self.update = UpdateState::Error("The update check stopped.".to_owned());
                    }
                    break;
                }
            }
        }
    }

    fn maybe_auto_check(&mut self, ctx: &egui::Context) {
        if self.auto_check_done {
            return;
        }
        if !self.state.settings.auto_check_updates {
            self.auto_check_done = true;
            return;
        }
        let Some(at) = self.auto_check_at else {
            let delay = std::time::Duration::from_secs(1);
            self.auto_check_at = Some(std::time::Instant::now() + delay);
            ctx.request_repaint_after(delay);
            return;
        };
        if std::time::Instant::now() >= at {
            self.auto_check_done = true;
            self.auto_check_at = None;
            self.check_now(ctx);
        }
    }

    pub fn update_banner_visible(&self) -> bool {
        self.update.ready().is_some()
            && !self.update_banner_dismissed
            && self.view != View::FocusMode
            && !self.mini
    }

    pub fn dismiss_update_banner(&mut self) {
        self.update_banner_dismissed = true;
    }

    fn install_on_exit(&mut self, relaunch: bool) -> Result<(), String> {
        let Some((_, path)) = self.update.ready() else {
            return Ok(());
        };
        if self.update_helper_stdin.is_some() {
            return Ok(());
        }
        let staged = path.to_path_buf();
        let target = std::env::current_exe()
            .map_err(|err| format!("Could not find the running app: {err}"))?;
        crate::update::can_write_install_dir(&target)?;
        let stdin = crate::update::spawn_helper(&staged, &target, relaunch, &self.store.dir)?;
        self.update_helper_stdin = Some(stdin);
        Ok(())
    }

    pub fn restart_for_update(&mut self, ctx: &egui::Context) {
        if self.update.ready().is_none() || self.quit_update_handled {
            return;
        }
        self.save();
        if self.save_error.is_some() {
            self.update = UpdateState::Error(
                "Could not save your data, so the update was not installed.".to_owned(),
            );
            return;
        }
        match self.install_on_exit(true) {
            Ok(()) => {
                self.allow_quit = true;
                self.quit_update_handled = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(message) => self.update = UpdateState::Error(message),
        }
    }

    pub fn open_task_details(&mut self, now: i64) -> bool {
        let Some(id) = self.selected_open() else {
            return false;
        };
        self.commit_edit(now);
        if self.state.tasks.iter().any(|task| task.id == id) {
            if matches!(self.view, View::Main | View::Plan) {
                self.details_return = self.view;
            }
            self.view = View::TaskDetails;
            self.focus = Focus::DetailsBack;
            self.details_input.clear();
            self.copied_until = None;
            self.reveal_pending = true;
            return true;
        }
        false
    }

    pub fn close_task_details(&mut self) {
        let ret = if matches!(self.details_return, View::Main | View::Plan) {
            self.details_return
        } else {
            View::Main
        };
        self.view = ret;
        self.focus = match ret {
            View::Plan => Focus::PlanRow,
            _ => Focus::Row,
        };
        self.details_input.clear();
        self.reveal_pending = true;
    }

    pub fn set_task_notes(&mut self, task_id: u64, notes: String) -> bool {
        if self.timer_active() {
            return false;
        }
        let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == task_id) else {
            return false;
        };
        if task.notes == notes {
            return false;
        }
        task.notes = notes;
        task.sanitize_details();
        self.save();
        true
    }

    pub fn add_checklist_item(&mut self, task_id: u64, text: &str) -> bool {
        if self.timer_active() {
            return false;
        }
        let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == task_id) else {
            return false;
        };
        if task.checklist.len() >= crate::tags::MAX_CHECKLIST_ITEMS {
            return false;
        }
        let text: String = text
            .trim()
            .chars()
            .take(crate::tags::MAX_CHECKLIST_ITEM_CHARS)
            .collect();
        if text.is_empty() {
            return false;
        }
        task.checklist.push(ChecklistItem { text, done: false });
        self.save();
        true
    }

    pub fn toggle_checklist_item(&mut self, task_id: u64, index: usize) -> bool {
        if self.timer_active() {
            return false;
        }
        let Some(item) = self
            .state
            .tasks
            .iter_mut()
            .find(|task| task.id == task_id)
            .and_then(|task| task.checklist.get_mut(index))
        else {
            return false;
        };
        item.done = !item.done;
        self.save();
        true
    }

    pub fn remove_checklist_item(&mut self, task_id: u64, index: usize) -> bool {
        if self.timer_active() {
            return false;
        }
        let Some(task) = self.state.tasks.iter_mut().find(|task| task.id == task_id) else {
            return false;
        };
        if index >= task.checklist.len() {
            return false;
        }
        task.checklist.remove(index);
        self.save();
        true
    }

    /// Pause a running focus timer once it has been idle long enough, at the
    /// last input moment. Returns whether it paused.
    pub fn maybe_pause_idle(&mut self, now: i64, idle_secs: u64) -> bool {
        if !self.state.settings.idle_pause
            || idle_secs < IDLE_PAUSE_SECS
            || self.state.timer.status != Status::Running
            || self.state.timer.phase != Phase::Focus
        {
            return false;
        }
        let Some(started) = self.state.timer.run_started_at else {
            return false;
        };
        let last_input = now.saturating_sub(idle_secs.min(i64::MAX as u64) as i64);
        let pause_at = last_input.max(started).min(now);
        if !timer::pause_at(&mut self.state, pause_at) {
            return false;
        }
        self.idle_banner = Some(format!(
            "Paused at {} after 5 minutes without input.",
            crate::schedule::local_hhmm(pause_at)
        ));
        crate::alerts::notify_idle(self.state.settings.notifications);
        self.save();
        true
    }

    pub fn save_path(&self) -> String {
        self.store.dir.display().to_string()
    }

    pub fn copy_feedback(&self, now: i64) -> bool {
        self.copied_until.is_some_and(|until| now < until)
    }

    pub fn copy_path(&mut self, ctx: &Context, now: i64) {
        ctx.copy_text(self.save_path());
        self.copied_until = Some(now.saturating_add(2));
    }

    pub fn export_dialog(&mut self, now: i64) {
        let dialog = rfd::FileDialog::new()
            .set_title("Export Ammolite data")
            .add_filter("Ammolite export", &["json"])
            .set_file_name(transfer::default_export_name(now));
        if let Some(path) = dialog.save_file() {
            self.export_to(&path, now);
        }
    }

    pub fn export_to(&mut self, path: &Path, now: i64) {
        // An export is not a state file; writing one over state.json would
        // send the next launch into recovery.
        if same_path(path, &self.store.path) {
            self.transfer_status = Some(TransferStatus::Err(
                "Choose a different file name: state.json is the live save file.".to_owned(),
            ));
            return;
        }
        self.transfer_status = Some(match transfer::write_export(path, &self.state, now) {
            Ok(()) => TransferStatus::Ok(format!("Exported to {}.", path.display())),
            Err(err) => TransferStatus::Err(err),
        });
    }

    pub fn import_dialog(&mut self) {
        if self.timer_active() {
            self.transfer_status = Some(TransferStatus::Err(
                "Stop the timer before importing.".to_owned(),
            ));
            return;
        }
        let dialog = rfd::FileDialog::new()
            .set_title("Import Ammolite data")
            .add_filter("Ammolite export", &["json"]);
        if let Some(path) = dialog.pick_file() {
            self.prepare_import(path);
        }
    }

    /// Validate an import file and hold it for confirmation. The current
    /// data stays untouched until `confirm_import`.
    pub fn prepare_import(&mut self, path: PathBuf) {
        if self.timer_active() {
            self.transfer_status = Some(TransferStatus::Err(
                "Stop the timer before importing.".to_owned(),
            ));
            return;
        }
        match transfer::read_import(&path) {
            Ok(parsed) => {
                self.pending_import = Some(PendingImport {
                    path,
                    state: parsed.state,
                    summary: parsed.summary,
                });
                self.transfer_status = None;
                // The safe choice holds focus; replacing data takes a
                // deliberate move to the confirm button.
                self.focus = Focus::SettingsImportCancel;
                self.reveal_pending = true;
            }
            Err(err) => {
                self.pending_import = None;
                self.transfer_status = Some(TransferStatus::Err(err));
            }
        }
    }

    pub fn cancel_import(&mut self) {
        self.pending_import = None;
        self.focus = Focus::SettingsImport;
        self.reveal_pending = true;
    }

    /// Replace the current data with the pending import. The current data
    /// is backed up into the save folder first, and the import is written
    /// to disk before it becomes the live state, so a failed backup or
    /// save leaves everything as it was.
    pub fn confirm_import(&mut self, now: i64) {
        if self.timer_active() {
            self.transfer_status = Some(TransferStatus::Err(
                "Stop the timer before importing.".to_owned(),
            ));
            return;
        }
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let backup = transfer::backup_path(&self.store.dir, now);
        if let Err(err) = transfer::write_export(&backup, &self.state, now) {
            self.pending_import = Some(pending);
            self.transfer_status = Some(TransferStatus::Err(format!(
                "Import stopped because the backup failed. {err}"
            )));
            return;
        }
        if let Err(err) = self.store.save(&pending.state) {
            self.pending_import = Some(pending);
            self.transfer_status = Some(TransferStatus::Err(format!(
                "Import stopped because the new data could not be saved. {err}"
            )));
            return;
        }
        let summary = pending.summary;
        self.state = pending.state;
        if let Err(err) = crate::autostart::set(self.state.settings.launch_at_login) {
            self.autostart_error = Some(err);
        } else {
            self.autostart_error = None;
        }
        self.undo = None;
        self.selected = self.first_open();
        self.done_selected = None;
        self.archive_selected = None;
        self.done_open = false;
        self.archive_open = false;
        self.search_open = false;
        self.search_query.clear();
        self.idle_banner = None;
        self.reminders.clear();
        self.last_reminder_check = None;
        self.editing = None;
        self.edit_focus_pending = false;
        self.notice = None;
        self.banner = None;
        self.save_error = None;
        self.theme_picker = ThemePicker::default();
        self.focus = Focus::SettingsImport;
        self.reveal_pending = true;
        let backup_name = backup
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| backup.display().to_string());
        self.transfer_status = Some(TransferStatus::Ok(format!(
            "Imported {} and {}. Previous data is backed up as {backup_name} in the save folder.",
            count_label(summary.tasks, "task"),
            count_label(summary.sessions, "session"),
        )));
    }

    pub fn open_settings(&mut self, now: i64) {
        self.commit_edit(now);
        self.view = View::Settings;
        self.focus = Focus::SettingsBack;
        self.copied_until = None;
        self.pending_import = None;
        self.transfer_status = None;
        self.theme_picker = ThemePicker::default();
        self.reveal_pending = true;
    }

    pub fn close_settings(&mut self) {
        self.view = View::Main;
        self.focus = Focus::Settings;
        self.copied_until = None;
        self.pending_import = None;
        self.transfer_status = None;
        self.theme_picker = ThemePicker::default();
        self.reveal_pending = true;
    }

    pub fn open_main(&mut self, now: i64) {
        self.commit_edit(now);
        self.view = View::Main;
        self.focus = Focus::MainNav;
        self.session_edit = None;
        self.copied_until = None;
        self.pending_import = None;
        self.transfer_status = None;
        self.theme_picker = ThemePicker::default();
        self.details_input.clear();
        self.reveal_pending = true;
    }

    pub fn open_plan(&mut self, now: i64) {
        self.commit_edit(now);
        self.close_search();
        self.search_query.clear();
        self.view = View::Plan;
        self.focus = Focus::PlanToday;
        self.copied_until = None;
        self.pending_import = None;
        self.transfer_status = None;
        self.theme_picker = ThemePicker::default();
        self.details_input.clear();
        self.plan_drag = None;
        self.plan_add_target = None;
        self.plan_add_text.clear();
        self.plan_add_focus_pending = false;
        self.plan_status = None;
        self.reveal_pending = true;
    }

    pub fn open_plan_today(&mut self, now: i64) {
        self.open_plan(now);
        self.plan_week_offset = 0;
        self.plan_scroll_to = Some(crate::schedule::local_date(now));
    }

    pub fn context_task_id(&self) -> Option<u64> {
        if self.timer_active() {
            self.state.timer.task_id
        } else {
            self.selected
        }
    }

    pub fn up_next_id(&self, now: i64) -> Option<u64> {
        let today = crate::schedule::local_date(now);
        crate::today::up_next(&self.state.tasks, today, self.context_task_id())
    }

    pub fn idle_suggestion_id(&self, now: i64) -> Option<u64> {
        let today = crate::schedule::local_date(now);
        crate::today::idle_suggestion(
            &self.state.tasks,
            today,
            self.selected,
            self.state.timer.status == Status::Idle,
            self.idle_pomodoro_break(),
        )
    }

    pub fn start_with_suggestion(&mut self, now: i64) {
        let Some(id) = self.idle_suggestion_id(now) else {
            return;
        };
        self.commit_edit(now);
        self.select_task(id);
        if self.selected == Some(id) && timer::start(&mut self.state, self.selected, now) {
            self.notice = None;
            self.idle_banner = None;
            self.focus = Focus::Primary;
            self.save();
        }
    }

    pub fn close_plan(&mut self) {
        self.view = View::Main;
        self.focus = Focus::PlanNav;
        self.plan_drag = None;
        self.plan_add_target = None;
        self.plan_add_text.clear();
        self.plan_add_focus_pending = false;
        self.plan_status = None;
        self.reveal_pending = true;
    }

    pub fn plan_shift_week(&mut self, delta: i32) {
        self.plan_week_offset = (self.plan_week_offset + delta).clamp(-520, 520);
    }

    pub fn plan_go_today(&mut self) {
        self.plan_week_offset = 0;
        self.plan_scroll_to = Some(crate::schedule::local_date(unix_now()));
    }

    pub fn plan_export_dialog(&mut self, now: i64) {
        let today = crate::schedule::local_date(now);
        let monday = crate::plan::week_monday(today, self.plan_week_offset);
        let dialog = rfd::FileDialog::new()
            .set_title("Export weekly plan")
            .add_filter("Ammolite weekly plan", &["json"])
            .set_file_name(transfer::default_plan_export_name(monday));
        if let Some(path) = dialog.save_file() {
            self.export_plan_to(&path, now);
        }
    }

    pub fn export_plan_to(&mut self, path: &Path, now: i64) {
        if same_path(path, &self.store.path) {
            self.plan_status = Some(TransferStatus::Err(
                "Choose a different file name: state.json is the live save file.".to_owned(),
            ));
            return;
        }
        let today = crate::schedule::local_date(now);
        let monday = crate::plan::week_monday(today, self.plan_week_offset);
        self.plan_status = Some(
            match transfer::write_plan_export(path, &self.state.tasks, monday, today, now) {
                Ok(count) => TransferStatus::Ok(format!(
                    "Exported {} for {} to {}.",
                    count_label(count, "task"),
                    crate::plan::range_label(monday, today),
                    path.display(),
                )),
                Err(err) => TransferStatus::Err(err),
            },
        );
    }

    pub fn plan_import_dialog(&mut self, now: i64) {
        if self.timer_active() {
            self.plan_status = Some(TransferStatus::Err(
                "Stop the timer before importing.".to_owned(),
            ));
            return;
        }
        let dialog = rfd::FileDialog::new()
            .set_title("Import weekly plan")
            .add_filter("Ammolite weekly plan", &["json"]);
        if let Some(path) = dialog.pick_file() {
            self.import_plan_from(&path, now);
        }
    }

    pub fn import_plan_from(&mut self, path: &Path, now: i64) {
        if self.timer_active() {
            self.plan_status = Some(TransferStatus::Err(
                "Stop the timer before importing.".to_owned(),
            ));
            return;
        }
        let parsed = match transfer::read_plan_import(path) {
            Ok(parsed) => parsed,
            Err(err) => {
                self.plan_status = Some(TransferStatus::Err(err));
                return;
            }
        };
        let mut next = self.state.clone();
        let summary = match transfer::merge_plan(&mut next, &parsed, now) {
            Ok(summary) => summary,
            Err(err) => {
                self.plan_status = Some(TransferStatus::Err(err));
                return;
            }
        };
        if summary.added > 0 {
            if let Err(err) = self.store.save(&next) {
                self.plan_status = Some(TransferStatus::Err(format!(
                    "Import stopped because the updated tasks could not be saved. {err}"
                )));
                return;
            }
            self.state = next;
            self.save_error = None;
            if self.selected.is_none() {
                self.selected = self.first_open();
            }
        }
        let today = crate::schedule::local_date(now);
        let current_monday = crate::plan::monday_of(today);
        let diff_days = parsed
            .week_start
            .signed_duration_since(current_monday)
            .num_days();
        self.plan_week_offset = (diff_days / 7).clamp(-520, 520) as i32;
        self.plan_scroll_to = None;
        self.plan_drag = None;
        self.plan_add_target = None;
        self.plan_add_text.clear();
        self.plan_add_focus_pending = false;
        self.focus = Focus::PlanImport;
        self.reveal_pending = true;
        let range = crate::plan::range_label(parsed.week_start, today);
        let message = match (summary.added, summary.skipped) {
            (0, 0) => format!("{range} contains no tasks to import."),
            (0, skipped) => format!(
                "No new tasks imported for {range} ({} skipped).",
                count_label(skipped, "duplicate"),
            ),
            (added, 0) => format!("Imported {} into {range}.", count_label(added, "task")),
            (added, skipped) => format!(
                "Imported {} into {range} ({} skipped).",
                count_label(added, "task"),
                count_label(skipped, "duplicate"),
            ),
        };
        self.plan_status = Some(TransferStatus::Ok(message));
    }

    pub fn open_stats(&mut self, now: i64) {
        self.commit_edit(now);
        self.view = View::Stats;
        self.focus = Focus::StatsBack;
        self.copied_until = None;
        self.reveal_pending = true;
    }

    pub fn close_stats(&mut self) {
        self.view = View::Main;
        self.focus = Focus::StatsNav;
        self.session_edit = None;
        self.copied_until = None;
        self.reveal_pending = true;
    }

    pub fn open_focus_view(&mut self, now: i64) {
        self.commit_edit(now);
        self.view = View::FocusMode;
        self.copied_until = None;
        self.reveal_pending = true;
        self.focus_last_activity = None;
        self.focus_controls_bounds = egui::Rect::NOTHING;
        if self.state.timer.status == Status::Idle
            && !self.idle_pomodoro_break()
            && self.selected_open().is_none()
            && self.has_open_task()
        {
            self.ensure_open_selection();
        }
        self.focus = Focus::FocusModePrimary;
    }

    pub fn close_focus_view(&mut self) {
        self.view = View::Main;
        self.focus = Focus::FocusView;
        self.copied_until = None;
        self.reveal_pending = true;
        self.focus_last_activity = None;
        self.focus_controls_bounds = egui::Rect::NOTHING;
    }

    pub fn set_stats_range(&mut self, range: StatsRange, now: i64) {
        self.stats_range = range;
        self.normalize_stats_log_selection(now);
    }

    pub fn next_stats_range(&mut self, delta: i32, now: i64) {
        self.stats_range = self.stats_range.adjacent(delta);
        self.normalize_stats_log_selection(now);
    }

    pub fn tick(&mut self, now: i64) {
        if self
            .undo
            .as_ref()
            .is_some_and(|(_, expires)| now > *expires)
        {
            self.undo = None;
        }
        if self.state.timer.status == Status::Running {
            let notices = timer::advance(&mut self.state, now);
            if let Some(notice) = notices.last() {
                self.notice = Some(*notice);
                self.save();
                crate::alerts::fire(
                    *notice,
                    self.state.settings.sound,
                    self.state.settings.notifications,
                );
            }
            if !notices.is_empty() && self.view == View::FocusMode {
                if self.state.timer.status == Status::Idle {
                    self.focus = Focus::FocusModePrimary;
                } else {
                    self.normalize_focus(now);
                }
            }
        }
        if let Some(idle_secs) = crate::idle::seconds_since_input() {
            self.maybe_pause_idle(now, idle_secs);
        }
        if self.last_reminder_check != Some(now) {
            self.last_reminder_check = Some(now);
            self.check_reminders(now);
        }
        if self.timer_active() {
            self.selected = self.bound_visible();
        } else if self.view != View::Plan {
            // Plan manages its own selection across open/done rows without fighting tick().
            let valid = self
                .selected
                .is_some_and(|id| self.visible_open().contains(&id));
            if !valid {
                self.selected = self.first_open();
            }
        }
    }

    pub fn handle_keys(&mut self, ctx: &Context, now: i64) {
        self.route_zoom_shortcuts(ctx);
        self.track_focus_activity(ctx);
        if ctx.input(|i| i.pointer.primary_clicked()) && !self.theme_picker.open {
            self.focus = Focus::None;
            self.reveal_pending = false;
        }
        let before = self.focus;
        self.route_keys(ctx, now);
        if self.focus != before && self.focus != Focus::None {
            self.reveal_pending = true;
        }
    }

    /// Browser-style interface scale shortcuts. egui's built-in keyboard
    /// zoom is disabled in sync_style so the persisted setting stays the
    /// single source of truth; these route through the same setter as the
    /// Settings stepper.
    fn route_zoom_shortcuts(&mut self, ctx: &Context) {
        let zoom_in = KeyboardShortcut::new(Modifiers::COMMAND, Key::Plus);
        let zoom_in_secondary = KeyboardShortcut::new(Modifiers::COMMAND, Key::Equals);
        let zoom_out = KeyboardShortcut::new(Modifiers::COMMAND, Key::Minus);
        let zoom_reset = KeyboardShortcut::new(Modifiers::COMMAND, Key::Num0);
        if ctx.input_mut(|input| input.consume_shortcut(&zoom_reset)) {
            self.reset_ui_scale();
        } else {
            if ctx.input_mut(|input| input.consume_shortcut(&zoom_in))
                || ctx.input_mut(|input| input.consume_shortcut(&zoom_in_secondary))
            {
                self.step_ui_scale(1);
            }
            if ctx.input_mut(|input| input.consume_shortcut(&zoom_out)) {
                self.step_ui_scale(-1);
            }
        }
    }

    fn track_focus_activity(&mut self, ctx: &Context) {
        if self.view != View::FocusMode || self.mini {
            return;
        }
        let time = ctx.input(|i| i.time);
        let exit_rect = crate::ui::widgets::overlay_exit_rect(ctx.content_rect());
        let active = ctx.input(|i| {
            i.events.iter().any(crate::ui::focus::activity_event)
                || i.pointer.hover_pos().is_some_and(|pos| {
                    self.focus_controls_bounds.contains(pos) || exit_rect.contains(pos)
                })
        });
        if self.focus_last_activity.is_none() || active {
            self.focus_last_activity = Some(time);
        }
    }

    pub fn reveal_focus(&mut self, ui: &egui::Ui, rect: egui::Rect) {
        if self.reveal_pending {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
            self.reveal_pending = false;
        }
    }

    fn route_keys(&mut self, ctx: &Context, now: i64) {
        if self.mini {
            self.drop_text_events(ctx);
            self.route_mini_keys(ctx, now);
            return;
        }
        if self.session_edit.is_some() {
            let (shift_tab, tab) = consume_tabs(ctx);
            if shift_tab || tab {
                self.commit_session_edit(now);
                self.move_focus(Focus::StatsLog, if shift_tab { -1 } else { 1 }, now);
                return;
            }
            if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
                self.cancel_session_edit();
                return;
            }
            if consume_exact(ctx, Modifiers::NONE, Key::Enter) {
                self.commit_session_edit(now);
            }
            return;
        }
        if self.editing.is_some() {
            let (shift_tab, tab) = consume_tabs(ctx);
            if shift_tab || tab {
                self.commit_edit(now);
                self.move_focus(Focus::Row, if shift_tab { -1 } else { 1 }, now);
            }
            return;
        }
        if self.view == View::Settings {
            if !self.theme_picker.open {
                self.drop_text_events(ctx);
            }
            self.route_settings_keys(ctx, now);
            return;
        }
        if self.view == View::Plan {
            self.route_plan_keys(ctx, now);
            return;
        }
        if self.view == View::Stats {
            self.drop_text_events(ctx);
            self.route_stats_keys(ctx, now);
            return;
        }
        if self.view == View::FocusMode {
            self.drop_text_events(ctx);
            self.route_focus_keys(ctx, now);
            return;
        }
        if self.view == View::TaskDetails {
            self.route_details_keys(ctx, now);
            return;
        }
        if self.view == View::Main
            && self.search_open
            && consume_exact(ctx, Modifiers::NONE, Key::Escape)
        {
            self.close_search();
            self.normalize_focus(now);
            return;
        }
        if self.focus == Focus::Search && self.search_open {
            let (shift_tab, tab) = consume_tabs(ctx);
            if shift_tab || tab {
                self.move_focus(Focus::Search, if shift_tab { -1 } else { 1 }, now);
            }
            return;
        }
        if self.focus == Focus::Add {
            let (shift_tab, tab) = consume_tabs(ctx);
            if shift_tab || tab {
                self.move_focus(Focus::Add, if shift_tab { -1 } else { 1 }, now);
            }
            return;
        }
        // No text field has focus here; drop text input so a shortcut opening one
        // (A, E) cannot type its own character into the field.
        self.drop_text_events(ctx);
        if consume_exact(ctx, Modifiers::COMMAND, Key::Z) {
            self.undo_last();
            self.normalize_focus(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            self.focus = Focus::None;
            return;
        }
        self.normalize_focus(now);

        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }

        match self.focus {
            Focus::None => self.handle_global_keys(ctx, now),
            Focus::Row => self.handle_row_keys(ctx, now),
            Focus::DoneFold => {
                if consume_activate(ctx) {
                    self.done_open = !self.done_open;
                }
            }
            Focus::DoneRow => self.handle_done_row_keys(ctx, now),
            Focus::ArchiveFold => {
                if consume_activate(ctx) {
                    self.toggle_archive_fold();
                }
            }
            Focus::ArchiveRow => self.handle_archive_row_keys(ctx, now),
            Focus::Mode => {
                let left = consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft);
                let right = consume_exact(ctx, Modifiers::NONE, Key::ArrowRight);
                let activate = consume_activate(ctx);
                let delta = match (left, right, activate) {
                    (true, _, _) => -1,
                    (_, true, _) | (_, _, true) => 1,
                    _ => 0,
                };
                if delta != 0 && self.state.timer.status == Status::Idle {
                    let next = adjacent_mode(self.state.timer.mode, delta);
                    self.set_mode(next);
                }
            }
            Focus::Stepper => {
                let _ = consume_activate(ctx);
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft) {
                    self.step_countdown(-1);
                }
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowRight) {
                    self.step_countdown(1);
                }
            }
            Focus::Primary => {
                if consume_activate(ctx) {
                    self.toggle_primary(now);
                }
            }
            Focus::Secondary => {
                if consume_activate(ctx) {
                    self.stop_timer(now);
                    self.focus = Focus::Primary;
                }
            }
            Focus::TodaySummary => {
                if consume_activate(ctx) {
                    self.open_plan_today(now);
                }
            }
            Focus::UpNext => {
                if consume_activate(ctx) && !self.timer_active() {
                    if let Some(id) = self.up_next_id(now) {
                        self.select_task(id);
                        self.reveal_pending = true;
                    }
                }
            }
            Focus::StartWith => {
                if consume_activate(ctx) {
                    self.start_with_suggestion(now);
                }
            }
            Focus::FocusView => {
                if consume_activate(ctx) {
                    self.open_focus_view(now);
                }
            }
            Focus::MainNav => {
                if consume_activate(ctx) {
                    self.open_main(now);
                }
            }
            Focus::PlanNav => {
                if consume_activate(ctx) {
                    self.open_plan(now);
                }
            }
            Focus::StatsNav => {
                if consume_activate(ctx) {
                    self.open_stats(now);
                }
            }
            Focus::Settings => {
                if consume_activate(ctx) {
                    self.open_settings(now);
                }
            }
            Focus::Add
            | Focus::Search
            | Focus::PlanPrev
            | Focus::PlanToday
            | Focus::PlanNext
            | Focus::PlanExport
            | Focus::PlanImport
            | Focus::PlanCarryOver
            | Focus::PlanRow
            | Focus::SettingsBack
            | Focus::SettingsTheme
            | Focus::SettingsScale
            | Focus::SettingsFont
            | Focus::SettingsMotion
            | Focus::SettingsTimerDesign
            | Focus::SettingsSound
            | Focus::SettingsNotifications
            | Focus::SettingsIdle
            | Focus::SettingsGoal
            | Focus::SettingsWork
            | Focus::SettingsShortBreak
            | Focus::SettingsLongBreak
            | Focus::SettingsCycle
            | Focus::SettingsAutoBreaks
            | Focus::SettingsAutoFocus
            | Focus::SettingsCloseToTray
            | Focus::SettingsAutostart
            | Focus::SettingsAutoUpdate
            | Focus::SettingsCheckNow
            | Focus::SettingsRestartNow
            | Focus::SettingsCopy
            | Focus::SettingsExport
            | Focus::SettingsImport
            | Focus::SettingsImportConfirm
            | Focus::SettingsImportCancel
            | Focus::StatsBack
            | Focus::StatsRange
            | Focus::StatsTowerTags
            | Focus::StatsLog
            | Focus::FocusModeBreak
            | Focus::FocusModePrimary
            | Focus::FocusModeSecondary
            | Focus::FocusModeExit
            | Focus::DetailsBack
            | Focus::DetailsNotes
            | Focus::DetailsNewItem
            | Focus::DetailsAdd
            | Focus::MiniBreak
            | Focus::MiniPrimary
            | Focus::MiniSecondary
            | Focus::MiniExit => {}
        }
        self.normalize_focus(now);
    }

    fn drop_text_events(&self, ctx: &Context) {
        ctx.input_mut(|input| {
            input
                .events
                .retain(|event| !matches!(event, Event::Text(_)));
        });
    }

    fn route_settings_keys(&mut self, ctx: &Context, now: i64) {
        if self.theme_picker.open {
            self.route_theme_picker_keys(ctx);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            // Escape first backs out of a pending import, then closes.
            if self.pending_import.is_some() {
                self.cancel_import();
            } else {
                self.close_settings();
            }
            return;
        }
        self.normalize_focus(now);
        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }
        let activate = consume_activate(ctx);
        let left = consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft);
        let right = consume_exact(ctx, Modifiers::NONE, Key::ArrowRight);
        match self.focus {
            Focus::SettingsBack => {
                if activate {
                    self.close_settings();
                    return;
                }
            }
            Focus::SettingsTheme => {
                if activate {
                    self.open_theme_picker(ctx);
                    return;
                }
            }
            Focus::SettingsScale => {
                if left {
                    self.step_ui_scale(-1);
                }
                if right {
                    self.step_ui_scale(1);
                }
                if activate {
                    self.reset_ui_scale();
                }
            }
            Focus::SettingsFont => {
                let up = consume_exact(ctx, Modifiers::NONE, Key::ArrowUp);
                let down = consume_exact(ctx, Modifiers::NONE, Key::ArrowDown);
                if left || up {
                    self.set_app_font(self.state.settings.app_font.step(-1));
                } else if right || down || activate {
                    self.set_app_font(self.state.settings.app_font.step(1));
                }
            }
            Focus::SettingsMotion => {
                if left {
                    self.set_reduced_motion(false);
                }
                if right {
                    self.set_reduced_motion(true);
                }
                if activate {
                    let next = !self.state.settings.reduced_motion;
                    self.set_reduced_motion(next);
                }
            }
            Focus::SettingsTimerDesign => {
                let up = consume_exact(ctx, Modifiers::NONE, Key::ArrowUp);
                let down = consume_exact(ctx, Modifiers::NONE, Key::ArrowDown);
                if left || up {
                    self.set_timer_design(self.state.settings.timer_design.step(-1));
                } else if right || down || activate {
                    self.set_timer_design(self.state.settings.timer_design.step(1));
                }
            }
            Focus::SettingsSound => {
                if left {
                    self.set_sound(true);
                }
                if right {
                    self.set_sound(false);
                }
                if activate {
                    let next = !self.state.settings.sound;
                    self.set_sound(next);
                }
            }
            Focus::SettingsNotifications => {
                if left {
                    self.set_notifications(true);
                }
                if right {
                    self.set_notifications(false);
                }
                if activate {
                    let next = !self.state.settings.notifications;
                    self.set_notifications(next);
                }
            }
            Focus::SettingsIdle => {
                if left {
                    self.set_idle_pause(true);
                }
                if right {
                    self.set_idle_pause(false);
                }
                if activate {
                    let next = !self.state.settings.idle_pause;
                    self.set_idle_pause(next);
                }
            }
            Focus::SettingsGoal => {
                if left {
                    self.step_daily_goal(-1);
                }
                if right || activate {
                    self.step_daily_goal(1);
                }
            }
            Focus::SettingsWork => {
                if left {
                    self.step_pomodoro(PomodoroSetting::Work, -1);
                }
                if right || activate {
                    self.step_pomodoro(PomodoroSetting::Work, 1);
                }
            }
            Focus::SettingsShortBreak => {
                if left {
                    self.step_pomodoro(PomodoroSetting::ShortBreak, -1);
                }
                if right || activate {
                    self.step_pomodoro(PomodoroSetting::ShortBreak, 1);
                }
            }
            Focus::SettingsLongBreak => {
                if left {
                    self.step_pomodoro(PomodoroSetting::LongBreak, -1);
                }
                if right || activate {
                    self.step_pomodoro(PomodoroSetting::LongBreak, 1);
                }
            }
            Focus::SettingsCycle => {
                if left {
                    self.step_pomodoro(PomodoroSetting::Cycle, -1);
                }
                if right || activate {
                    self.step_pomodoro(PomodoroSetting::Cycle, 1);
                }
            }
            Focus::SettingsAutoBreaks => {
                if left {
                    self.set_auto_start_breaks(true);
                }
                if right {
                    self.set_auto_start_breaks(false);
                }
                if activate {
                    let next = !self.state.settings.auto_start_breaks;
                    self.set_auto_start_breaks(next);
                }
            }
            Focus::SettingsAutoFocus => {
                if left {
                    self.set_auto_start_focus(true);
                }
                if right {
                    self.set_auto_start_focus(false);
                }
                if activate {
                    let next = !self.state.settings.auto_start_focus;
                    self.set_auto_start_focus(next);
                }
            }
            Focus::SettingsCloseToTray => {
                if left {
                    self.set_close_to_tray(true);
                }
                if right {
                    self.set_close_to_tray(false);
                }
                if activate {
                    let next = !self.state.settings.close_to_tray;
                    self.set_close_to_tray(next);
                }
            }
            Focus::SettingsAutostart => {
                if left {
                    self.set_launch_at_login(true);
                }
                if right {
                    self.set_launch_at_login(false);
                }
                if activate {
                    let next = !self.state.settings.launch_at_login;
                    self.set_launch_at_login(next);
                }
            }
            Focus::SettingsAutoUpdate => {
                if left {
                    self.set_auto_check_updates(true);
                }
                if right {
                    self.set_auto_check_updates(false);
                }
                if activate {
                    let next = !self.state.settings.auto_check_updates;
                    self.set_auto_check_updates(next);
                }
            }
            Focus::SettingsCheckNow => {
                if activate {
                    self.check_now(ctx);
                }
            }
            Focus::SettingsRestartNow => {
                if activate {
                    self.restart_for_update(ctx);
                }
            }
            Focus::SettingsCopy if activate => {
                self.copy_path(ctx, now);
            }
            Focus::SettingsExport if activate => {
                self.export_dialog(now);
            }
            Focus::SettingsImport if activate => {
                self.import_dialog();
            }
            Focus::SettingsImportConfirm if activate => {
                self.confirm_import(now);
            }
            Focus::SettingsImportCancel if activate => {
                self.cancel_import();
            }
            _ => {}
        }
        self.normalize_focus(now);
    }

    fn route_theme_picker_keys(&mut self, ctx: &Context) {
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            self.close_theme_picker(ctx);
            return;
        }
        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.cycle_theme_filter(if shift_tab { -1 } else { 1 });
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
            self.move_theme_highlight(-1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
            self.move_theme_highlight(1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Enter) {
            if let Some(theme) = self.theme_picker.highlight {
                self.set_theme(theme);
            }
        }
    }

    fn route_stats_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::COMMAND, Key::Z) {
            self.undo_last();
            self.normalize_focus(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            self.close_stats();
            return;
        }
        self.normalize_focus(now);
        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }
        let left = consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft);
        let right = consume_exact(ctx, Modifiers::NONE, Key::ArrowRight);
        let activate = consume_activate(ctx);
        match self.focus {
            Focus::StatsBack => {
                if activate {
                    self.close_stats();
                    return;
                }
            }
            Focus::StatsRange => {
                if left {
                    self.next_stats_range(-1, now);
                }
                if right {
                    self.next_stats_range(1, now);
                }
                if activate {
                    self.next_stats_range(1, now);
                }
            }
            Focus::StatsTowerTags => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
                    self.move_tower_tag_selection(-1, now);
                }
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
                    self.move_tower_tag_selection(1, now);
                }
                if activate {
                    self.toggle_selected_tower_tag(now);
                }
            }
            Focus::StatsLog => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
                    self.move_session_selection(-1, now);
                }
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
                    self.move_session_selection(1, now);
                }
                if activate {
                    if let Some(id) = self.selected_session(now) {
                        self.start_session_edit(id);
                    }
                    return;
                }
                if consume_exact(ctx, Modifiers::NONE, Key::Delete) {
                    if let Some(id) = self.selected_session(now) {
                        self.delete_session(id, now);
                    }
                }
            }
            _ => {}
        }
        self.normalize_focus(now);
    }

    fn route_mini_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::NONE, Key::Escape)
            || consume_exact(ctx, Modifiers::NONE, Key::M)
        {
            self.exit_mini(ctx);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::S) {
            self.stop_timer(now);
            self.focus = Focus::MiniPrimary;
            self.normalize_focus(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::B) {
            self.take_break(now);
            self.focus = Focus::MiniPrimary;
            self.normalize_focus(now);
            return;
        }
        self.normalize_focus(now);
        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }
        let left = consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft);
        let right = consume_exact(ctx, Modifiers::NONE, Key::ArrowRight);
        if left || right {
            self.move_focus(self.focus, if left { -1 } else { 1 }, now);
            return;
        }
        if consume_activate(ctx) {
            match self.focus {
                Focus::MiniSecondary => {
                    self.stop_timer(now);
                    self.focus = Focus::MiniPrimary;
                }
                Focus::MiniBreak => {
                    self.take_break(now);
                    self.focus = Focus::MiniPrimary;
                }
                Focus::MiniExit => {
                    self.exit_mini(ctx);
                    return;
                }
                _ => self.toggle_primary(now),
            }
        }
        self.normalize_focus(now);
    }

    fn route_focus_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            self.close_focus_view();
            return;
        }
        self.normalize_focus(now);
        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }
        match self.focus {
            Focus::FocusModeBreak => {
                if consume_activate(ctx) {
                    self.take_break(now);
                    self.focus = Focus::FocusModePrimary;
                }
            }
            Focus::FocusModePrimary => {
                if consume_activate(ctx) {
                    self.toggle_primary(now);
                }
            }
            Focus::FocusModeSecondary if consume_activate(ctx) => {
                self.stop_timer(now);
                self.focus = Focus::FocusModePrimary;
            }
            Focus::FocusModeExit if consume_activate(ctx) => self.close_focus_view(),
            _ => {}
        }
        self.normalize_focus(now);
    }

    fn route_details_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            self.close_task_details();
            return;
        }
        self.normalize_focus(now);
        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }
        let new_item_enter =
            self.focus == Focus::DetailsNewItem && consume_exact(ctx, Modifiers::NONE, Key::Enter);
        let activate =
            matches!(self.focus, Focus::DetailsBack | Focus::DetailsAdd) && consume_activate(ctx);
        match self.focus {
            Focus::DetailsBack if activate => self.close_task_details(),
            Focus::DetailsNewItem if new_item_enter => {
                if let Some(id) = self.selected_open() {
                    let text = std::mem::take(&mut self.details_input);
                    if !self.add_checklist_item(id, &text) {
                        self.details_input = text;
                    }
                }
            }
            Focus::DetailsAdd if activate => {
                if let Some(id) = self.selected_open() {
                    let text = std::mem::take(&mut self.details_input);
                    if !self.add_checklist_item(id, &text) {
                        self.details_input = text;
                    }
                }
            }
            _ => {}
        }
        self.normalize_focus(now);
    }

    fn handle_row_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowUp) {
            self.move_task(-1);
        }
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowDown) {
            self.move_task(1);
        }
        if consume_activate(ctx) {
            if let Some(id) = self.selected_open() {
                self.toggle_done(id, now);
            }
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
            self.move_selection(-1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
            self.move_selection(1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::E) {
            if let Some(id) = self.selected_open() {
                self.start_edit(id);
            }
        }
        if consume_exact(ctx, Modifiers::NONE, Key::D) {
            if let Some(id) = self.selected_open() {
                self.toggle_done(id, now);
            }
        }
        if consume_exact(ctx, Modifiers::NONE, Key::L) {
            if let Some(id) = self.selected_open() {
                self.start_log(id);
            }
        }
        if consume_exact(ctx, Modifiers::NONE, Key::N) {
            self.open_task_details(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Delete) {
            if let Some(id) = self.selected_open() {
                self.delete_task(id, now);
            }
        }
    }

    fn handle_done_row_keys(&mut self, ctx: &Context, now: i64) {
        if consume_activate(ctx) {
            if let Some(id) = self.selected_done() {
                self.toggle_done(id, now);
                if !self.state.tasks.iter().any(|t| t.id == id && t.done) {
                    self.selected = Some(id);
                    self.done_selected = None;
                    self.focus = Focus::Row;
                }
            }
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::A) {
            if let Some(id) = self.selected_done() {
                self.archive_task(id);
            }
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
            self.move_done_selection(-1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
            self.move_done_selection(1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Delete) {
            if let Some(id) = self.selected_done() {
                self.delete_task(id, now);
            }
        }
    }

    fn handle_archive_row_keys(&mut self, ctx: &Context, now: i64) {
        if self.timer_active() {
            return;
        }
        if consume_activate(ctx) {
            if let Some(id) = self.selected_archived() {
                if self.restore_task(id) {
                    self.done_selected = Some(id);
                    self.focus = if self.done_open {
                        Focus::DoneRow
                    } else {
                        Focus::DoneFold
                    };
                }
            }
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
            self.move_archive_selection(-1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
            self.move_archive_selection(1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Delete) {
            if let Some(id) = self.selected_archived() {
                self.delete_task(id, now);
            }
        }
    }

    fn handle_global_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowUp) {
            self.move_task(-1);
        }
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowDown) {
            self.move_task(1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::P) {
            self.open_plan(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::F) {
            self.open_focus_view(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::M) {
            self.enter_mini(ctx, now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::A) {
            self.focus = Focus::Add;
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Slash) {
            self.open_search();
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Num1) {
            self.set_mode(Mode::Pomodoro);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Num2) {
            self.set_mode(Mode::Flowtime);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Num3) {
            self.set_mode(Mode::Countdown);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::T) {
            self.toggle_theme();
        }
        if consume_exact(ctx, Modifiers::NONE, Key::S) {
            self.stop_timer(now);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::B) {
            self.take_break(now);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
            self.move_selection(-1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
            self.move_selection(1);
        }
        if consume_activate(ctx) {
            self.toggle_primary(now);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::E) {
            if let Some(id) = self.selected_open() {
                self.start_edit(id);
                if self.editing.is_some() {
                    self.focus = Focus::Row;
                }
            }
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::D) {
            if let Some(id) = self.selected_open() {
                self.toggle_done(id, now);
            }
        }
        if consume_exact(ctx, Modifiers::NONE, Key::L) {
            if let Some(id) = self.selected_open() {
                self.start_log(id);
                if self.editing.is_some() {
                    self.focus = Focus::Row;
                }
            }
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::N) {
            self.open_task_details(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Delete) {
            if let Some(id) = self.selected_open() {
                self.delete_task(id, now);
            }
        }
    }

    pub fn apply_focus(&mut self, ctx: &Context) {
        if self.mini {
            ctx.memory_mut(|memory| memory.stop_text_input());
            return;
        }
        if self.editing.is_some()
            || self.session_edit.is_some()
            || (self.view == View::Plan && self.plan_add_target.is_some())
        {
            return;
        }
        if self.focus == Focus::Add && self.view == View::Main {
            let id = quick_add_id();
            if ctx.memory(|m| m.focused()) != Some(id) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        } else if self.focus == Focus::Search && self.view == View::Main && self.search_open {
            let id = search_id();
            if ctx.memory(|m| m.focused()) != Some(id) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        } else if self.view == View::TaskDetails && self.focus == Focus::DetailsNotes {
            let id = details_notes_id();
            if ctx.memory(|m| m.focused()) != Some(id) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        } else if self.view == View::TaskDetails && self.focus == Focus::DetailsNewItem {
            let id = details_item_id();
            if ctx.memory(|m| m.focused()) != Some(id) {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        } else if !self.theme_picker.open && !ctx.input(|i| i.pointer.primary_clicked()) {
            // egui's own focus navigation must not re-focus the add field behind our back.
            ctx.memory_mut(|m| m.stop_text_input());
        }
    }

    fn has_open_task(&self) -> bool {
        self.state.tasks.iter().any(|t| !t.done)
    }

    pub fn selected_open(&self) -> Option<u64> {
        self.selected.filter(|id| self.visible_open().contains(id))
    }

    fn selected_done(&self) -> Option<u64> {
        self.done_selected
            .filter(|id| self.visible_done().contains(id))
    }

    fn focus_cycle(&self, now: i64) -> Vec<Focus> {
        if self.mini {
            let mut cycle = Vec::new();
            if self.state.timer.break_prompt_due(now) {
                cycle.push(Focus::MiniBreak);
            }
            cycle.push(Focus::MiniPrimary);
            if self.timer_active() || self.idle_pomodoro_break() {
                cycle.push(Focus::MiniSecondary);
            }
            cycle.push(Focus::MiniExit);
            return cycle;
        }
        match self.view {
            View::Settings => {
                let mut cycle = vec![
                    Focus::SettingsBack,
                    Focus::SettingsTheme,
                    Focus::SettingsScale,
                    Focus::SettingsFont,
                    Focus::SettingsTimerDesign,
                    Focus::SettingsMotion,
                    Focus::SettingsGoal,
                    Focus::SettingsWork,
                    Focus::SettingsShortBreak,
                    Focus::SettingsLongBreak,
                    Focus::SettingsCycle,
                    Focus::SettingsAutoBreaks,
                    Focus::SettingsAutoFocus,
                    Focus::SettingsSound,
                    Focus::SettingsNotifications,
                    Focus::SettingsIdle,
                    Focus::SettingsCloseToTray,
                    Focus::SettingsAutostart,
                    Focus::SettingsAutoUpdate,
                    Focus::SettingsCheckNow,
                ];
                if matches!(self.update, UpdateState::Ready { .. }) {
                    cycle.push(Focus::SettingsRestartNow);
                }
                cycle.push(Focus::SettingsCopy);
                cycle.push(Focus::SettingsExport);
                // Import replaces data, so it joins the cycle only while
                // no timer is running, like other task changes.
                if !self.timer_active() {
                    cycle.push(Focus::SettingsImport);
                }
                if self.pending_import.is_some() {
                    cycle.push(Focus::SettingsImportConfirm);
                    cycle.push(Focus::SettingsImportCancel);
                }
                return cycle;
            }
            View::Plan => {
                let mut cycle = vec![
                    Focus::PlanPrev,
                    Focus::PlanToday,
                    Focus::PlanNext,
                    Focus::PlanExport,
                ];
                if !self.timer_active() {
                    cycle.push(Focus::PlanImport);
                    let today = crate::schedule::local_date(now);
                    if !plan::overdue_ids(&self.state.tasks, today).is_empty() {
                        cycle.push(Focus::PlanCarryOver);
                    }
                }
                if !self.visible_plan_rows(now).is_empty() {
                    cycle.push(Focus::PlanRow);
                }
                cycle.push(Focus::MainNav);
                cycle.push(Focus::PlanNav);
                cycle.push(Focus::StatsNav);
                cycle.push(Focus::Settings);
                return cycle;
            }
            View::Stats => {
                let mut cycle = vec![Focus::StatsBack, Focus::StatsRange];
                if !crate::stats::tower_tags(&self.state, now).is_empty() {
                    cycle.push(Focus::StatsTowerTags);
                }
                if self.session_log_total(now) > 0 {
                    cycle.push(Focus::StatsLog);
                }
                return cycle;
            }
            View::FocusMode => {
                let mut cycle = Vec::new();
                if self.timer_active() {
                    if self.state.timer.break_prompt_due(now) {
                        cycle.push(Focus::FocusModeBreak);
                    }
                    cycle.push(Focus::FocusModePrimary);
                    cycle.push(Focus::FocusModeSecondary);
                } else {
                    cycle.push(Focus::FocusModePrimary);
                    if self.idle_pomodoro_break() {
                        cycle.push(Focus::FocusModeSecondary);
                    }
                }
                cycle.push(Focus::FocusModeExit);
                return cycle;
            }
            View::TaskDetails => {
                return vec![
                    Focus::DetailsBack,
                    Focus::DetailsNotes,
                    Focus::DetailsNewItem,
                    Focus::DetailsAdd,
                ];
            }
            View::Main => {}
        }
        let mut cycle = vec![Focus::Add];
        if self.search_open {
            cycle.push(Focus::Search);
        }
        cycle.push(Focus::TodaySummary);
        if !self.visible_open().is_empty() {
            cycle.push(Focus::Row);
        }
        if !self.visible_done().is_empty() {
            cycle.push(Focus::DoneFold);
            if self.done_open && !self.timer_active() {
                cycle.push(Focus::DoneRow);
            }
        }
        if !self.visible_archived().is_empty() {
            cycle.push(Focus::ArchiveFold);
            if self.archive_fold_open() && !self.timer_active() {
                cycle.push(Focus::ArchiveRow);
            }
        }
        if self.idle_suggestion_id(now).is_some() {
            cycle.push(Focus::StartWith);
        } else if self.up_next_id(now).is_some() && !self.timer_active() {
            cycle.push(Focus::UpNext);
        }
        if self.state.timer.status == Status::Idle {
            cycle.push(Focus::Mode);
        }
        if self.state.timer.status == Status::Idle && self.state.timer.mode == Mode::Countdown {
            cycle.push(Focus::Stepper);
        }
        cycle.push(Focus::Primary);
        if self.timer_active() || self.idle_pomodoro_break() {
            cycle.push(Focus::Secondary);
        }
        cycle.push(Focus::FocusView);
        cycle.push(Focus::MainNav);
        cycle.push(Focus::PlanNav);
        cycle.push(Focus::StatsNav);
        cycle.push(Focus::Settings);
        cycle
    }

    fn move_focus(&mut self, from: Focus, dir: i32, now: i64) {
        let cycle = self.focus_cycle(now);
        let next = match cycle.iter().position(|f| *f == from) {
            Some(index) => {
                let len = cycle.len() as i32;
                cycle[(index as i32 + dir).rem_euclid(len) as usize]
            }
            None if dir >= 0 => cycle[0],
            None => cycle[cycle.len() - 1],
        };
        self.focus = next;
        if next == Focus::Row {
            self.ensure_open_selection();
        }
        if next == Focus::DoneRow {
            self.ensure_done_selection();
        }
        if next == Focus::ArchiveRow {
            self.ensure_archive_selection();
        }
        if next == Focus::StatsLog {
            self.ensure_session_selection(now);
        }
        if next == Focus::PlanRow {
            self.ensure_plan_selection(now);
        }
    }

    fn normalize_focus(&mut self, now: i64) {
        if self.focus == Focus::None {
            return;
        }
        let cycle = self.focus_cycle(now);
        if !cycle.contains(&self.focus) {
            if self.mini {
                self.focus = Focus::MiniPrimary;
            } else {
                const MAIN_ORDER: [Focus; 25] = [
                    Focus::Add,
                    Focus::Search,
                    Focus::TodaySummary,
                    Focus::Row,
                    Focus::DoneFold,
                    Focus::DoneRow,
                    Focus::ArchiveFold,
                    Focus::ArchiveRow,
                    Focus::UpNext,
                    Focus::StartWith,
                    Focus::Mode,
                    Focus::Stepper,
                    Focus::Primary,
                    Focus::Secondary,
                    Focus::FocusView,
                    Focus::MainNav,
                    Focus::PlanNav,
                    Focus::StatsNav,
                    Focus::Settings,
                    Focus::SettingsBack,
                    Focus::SettingsTheme,
                    Focus::SettingsScale,
                    Focus::SettingsFont,
                    Focus::SettingsMotion,
                    Focus::SettingsTimerDesign,
                ];
                const PLAN_ORDER: [Focus; 11] = [
                    Focus::PlanPrev,
                    Focus::PlanToday,
                    Focus::PlanNext,
                    Focus::PlanExport,
                    Focus::PlanImport,
                    Focus::PlanCarryOver,
                    Focus::PlanRow,
                    Focus::MainNav,
                    Focus::PlanNav,
                    Focus::StatsNav,
                    Focus::Settings,
                ];
                const SETTINGS_ORDER: [Focus; 26] = [
                    Focus::SettingsBack,
                    Focus::SettingsTheme,
                    Focus::SettingsScale,
                    Focus::SettingsFont,
                    Focus::SettingsTimerDesign,
                    Focus::SettingsMotion,
                    Focus::SettingsGoal,
                    Focus::SettingsWork,
                    Focus::SettingsShortBreak,
                    Focus::SettingsLongBreak,
                    Focus::SettingsCycle,
                    Focus::SettingsAutoBreaks,
                    Focus::SettingsAutoFocus,
                    Focus::SettingsSound,
                    Focus::SettingsNotifications,
                    Focus::SettingsIdle,
                    Focus::SettingsCloseToTray,
                    Focus::SettingsAutostart,
                    Focus::SettingsAutoUpdate,
                    Focus::SettingsCheckNow,
                    Focus::SettingsRestartNow,
                    Focus::SettingsCopy,
                    Focus::SettingsExport,
                    Focus::SettingsImport,
                    Focus::SettingsImportConfirm,
                    Focus::SettingsImportCancel,
                ];
                const STATS_ORDER: [Focus; 4] = [
                    Focus::StatsBack,
                    Focus::StatsRange,
                    Focus::StatsTowerTags,
                    Focus::StatsLog,
                ];
                const DETAILS_ORDER: [Focus; 4] = [
                    Focus::DetailsBack,
                    Focus::DetailsNotes,
                    Focus::DetailsNewItem,
                    Focus::DetailsAdd,
                ];
                const FOCUS_ORDER: [Focus; 4] = [
                    Focus::FocusModeBreak,
                    Focus::FocusModePrimary,
                    Focus::FocusModeSecondary,
                    Focus::FocusModeExit,
                ];
                const MINI_ORDER: [Focus; 4] = [
                    Focus::MiniBreak,
                    Focus::MiniPrimary,
                    Focus::MiniSecondary,
                    Focus::MiniExit,
                ];
                let (order, fallback): (&[Focus], Focus) = if self.mini {
                    (&MINI_ORDER, Focus::MiniPrimary)
                } else {
                    match self.view {
                        View::Plan => (&PLAN_ORDER, Focus::PlanToday),
                        View::Settings => (&SETTINGS_ORDER, Focus::SettingsBack),
                        View::Stats => (&STATS_ORDER, Focus::StatsBack),
                        View::FocusMode => (&FOCUS_ORDER, Focus::FocusModePrimary),
                        View::TaskDetails => (&DETAILS_ORDER, Focus::DetailsBack),
                        View::Main => (&MAIN_ORDER, Focus::Settings),
                    }
                };
                self.focus = match order.iter().position(|f| *f == self.focus) {
                    Some(pos) => (1..=order.len())
                        .map(|step| order[(pos + step) % order.len()])
                        .find(|f| cycle.contains(f))
                        .unwrap_or(fallback),
                    None => fallback,
                };
            }
        }
        if self.focus == Focus::Row {
            self.ensure_open_selection();
        }
        if self.focus == Focus::DoneRow {
            self.ensure_done_selection();
        }
        if self.focus == Focus::ArchiveRow {
            self.ensure_archive_selection();
        }
        if self.focus == Focus::StatsLog {
            self.ensure_session_selection(now);
        }
        if self.focus == Focus::PlanRow {
            self.ensure_plan_selection(now);
        }
    }

    fn ensure_open_selection(&mut self) {
        let open = self.visible_open();
        if !self.selected.is_some_and(|id| open.contains(&id)) {
            self.selected = open.first().copied();
        }
    }

    fn ensure_done_selection(&mut self) {
        let done = self.visible_done();
        if !self.done_selected.is_some_and(|id| done.contains(&id)) {
            self.done_selected = done.first().copied();
        }
    }

    fn ensure_archive_selection(&mut self) {
        let archived = self.visible_archived();
        if !self
            .archive_selected
            .is_some_and(|id| archived.contains(&id))
        {
            self.archive_selected = archived.first().copied();
        }
    }

    fn move_done_selection(&mut self, delta: i32) {
        let done = self.visible_done();
        if done.is_empty() {
            return;
        }
        self.notice = None;
        let index = self
            .done_selected
            .and_then(|id| done.iter().position(|&x| x == id));
        let next = match index {
            Some(index) => (index as i32 + delta).clamp(0, done.len() as i32 - 1) as usize,
            None if delta >= 0 => 0,
            None => done.len() - 1,
        };
        self.done_selected = Some(done[next]);
    }

    fn move_selection(&mut self, delta: i32) {
        if self.timer_active() {
            return;
        }
        let open = self.visible_open();
        if open.is_empty() {
            return;
        }
        self.notice = None;
        let index = self
            .selected
            .and_then(|id| open.iter().position(|&x| x == id));
        let next = match index {
            Some(index) => (index as i32 + delta).clamp(0, open.len() as i32 - 1) as usize,
            None if delta >= 0 => 0,
            None => open.len() - 1,
        };
        self.selected = Some(open[next]);
    }

    fn route_plan_keys(&mut self, ctx: &Context, now: i64) {
        if self.plan_add_target.is_some() {
            // Leave text, Enter, and Escape for the Plan composer UI.
            let (shift_tab, tab) = consume_tabs(ctx);
            if shift_tab || tab {
                self.plan_add_target = None;
                self.plan_add_text.clear();
                self.plan_add_focus_pending = false;
                self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            }
            return;
        }
        self.drop_text_events(ctx);
        if consume_exact(ctx, Modifiers::COMMAND, Key::Z) {
            self.undo_last();
            self.normalize_focus(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::Escape) {
            if self.plan_drag.is_some() {
                self.plan_drag = None;
            } else {
                self.close_plan();
            }
            return;
        }
        self.normalize_focus(now);

        let (shift_tab, tab) = consume_tabs(ctx);
        if shift_tab || tab {
            self.move_focus(self.focus, if shift_tab { -1 } else { 1 }, now);
            return;
        }

        if consume_exact(ctx, Modifiers::NONE, Key::OpenBracket) {
            self.plan_shift_week(-1);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::CloseBracket) {
            self.plan_shift_week(1);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::A) {
            let today = crate::schedule::local_date(now);
            let monday = plan::week_monday(today, self.plan_week_offset);
            let target_date = self
                .plan_active_task_id()
                .and_then(|id| self.state.tasks.iter().find(|t| t.id == id))
                .and_then(|t| t.due.as_deref())
                .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
                .filter(|d| plan::monday_of(*d) == monday)
                .unwrap_or_else(|| {
                    if plan::monday_of(today) == monday {
                        today
                    } else {
                        monday
                    }
                });
            self.plan_add_target = Some(PlanTarget::Day(target_date));
            self.plan_add_text.clear();
            self.plan_add_focus_pending = true;
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::D) {
            if let Some(id) = self.plan_active_task_id() {
                self.toggle_done(id, now);
            }
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::N) {
            self.open_task_details(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::F) {
            self.open_focus_view(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::M) {
            self.enter_mini(ctx, now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::T) {
            self.toggle_theme();
            return;
        }
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowLeft) {
            self.plan_reschedule_selected(-1, now);
            return;
        }
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowRight) {
            self.plan_reschedule_selected(1, now);
            return;
        }
        if consume_exact(ctx, Modifiers::ALT, Key::Num0)
            || consume_exact(ctx, Modifiers::ALT, Key::Backspace)
        {
            if let Some(id) = self.plan_active_task_id() {
                self.move_task_to_plan(id, PlanTarget::Unscheduled);
            }
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
            self.move_plan_selection(-1, now);
            self.focus = Focus::PlanRow;
            self.normalize_focus(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
            self.move_plan_selection(1, now);
            self.focus = Focus::PlanRow;
            self.normalize_focus(now);
            return;
        }

        match self.focus {
            Focus::PlanPrev => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft) {
                    self.plan_shift_week(-1);
                } else if consume_exact(ctx, Modifiers::NONE, Key::ArrowRight) {
                    self.plan_shift_week(1);
                } else if consume_activate(ctx) {
                    self.plan_shift_week(-1);
                }
            }
            Focus::PlanToday => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft) {
                    self.plan_shift_week(-1);
                } else if consume_exact(ctx, Modifiers::NONE, Key::ArrowRight) {
                    self.plan_shift_week(1);
                } else if consume_activate(ctx) {
                    self.plan_go_today();
                }
            }
            Focus::PlanNext => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft) {
                    self.plan_shift_week(-1);
                } else if consume_exact(ctx, Modifiers::NONE, Key::ArrowRight)
                    || consume_activate(ctx)
                {
                    self.plan_shift_week(1);
                }
            }
            Focus::PlanExport => {
                if consume_activate(ctx) {
                    self.plan_export_dialog(now);
                }
            }
            Focus::PlanImport => {
                if consume_activate(ctx) {
                    self.plan_import_dialog(now);
                }
            }
            Focus::PlanCarryOver => {
                if consume_activate(ctx) {
                    self.carry_over_overdue(now);
                }
            }
            Focus::PlanRow => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowLeft) {
                    self.jump_plan_day(-1, now);
                } else if consume_exact(ctx, Modifiers::NONE, Key::ArrowRight) {
                    self.jump_plan_day(1, now);
                }
            }
            Focus::MainNav => {
                if consume_activate(ctx) {
                    self.open_main(now);
                }
            }
            Focus::PlanNav => {
                if consume_activate(ctx) {
                    self.focus = Focus::PlanToday;
                }
            }
            Focus::StatsNav => {
                if consume_activate(ctx) {
                    self.open_stats(now);
                }
            }
            Focus::Settings if consume_activate(ctx) => {
                self.open_settings(now);
            }
            _ => {}
        }
        self.normalize_focus(now);
    }

    fn plan_active_task_id(&self) -> Option<u64> {
        if let Some(id) = self.selected {
            if self
                .state
                .tasks
                .iter()
                .any(|t| t.id == id && !t.archived && !t.done)
            {
                return Some(id);
            }
        }
        if let Some(id) = self.done_selected {
            if self
                .state
                .tasks
                .iter()
                .any(|t| t.id == id && !t.archived && t.done)
            {
                return Some(id);
            }
        }
        None
    }

    fn plan_day_rows(&self, date: chrono::NaiveDate) -> Vec<u64> {
        let key = plan::day_key(date);
        let mut open = Vec::new();
        let mut done = Vec::new();
        for task in &self.state.tasks {
            if task.archived || task.due.as_deref() != Some(key.as_str()) {
                continue;
            }
            if task.done {
                done.push(task.id);
            } else {
                open.push(task.id);
            }
        }
        open.extend(done);
        open
    }

    /// Display order for keyboard navigation in Plan: overdue (when open),
    /// Mon..Sun, then unscheduled (always included because the wide layout
    /// always shows the unscheduled tray).
    fn visible_plan_rows(&self, now: i64) -> Vec<u64> {
        let today = crate::schedule::local_date(now);
        let today_key = plan::day_key(today);
        let monday = plan::week_monday(today, self.plan_week_offset);
        let mut rows = Vec::new();
        if self.plan_overdue_open {
            for task in &self.state.tasks {
                if !task.done
                    && !task.archived
                    && task.due.as_deref().is_some_and(|d| d < today_key.as_str())
                {
                    rows.push(task.id);
                }
            }
        }
        for i in 0..7u64 {
            if let Some(date) = monday.checked_add_days(chrono::Days::new(i)) {
                for id in self.plan_day_rows(date) {
                    if !rows.contains(&id) {
                        rows.push(id);
                    }
                }
            }
        }
        for task in &self.state.tasks {
            if !task.done && !task.archived && task.due.is_none() {
                rows.push(task.id);
            }
        }
        rows
    }

    fn select_plan_task(&mut self, id: u64) {
        if let Some(task) = self.state.tasks.iter().find(|t| t.id == id) {
            if task.done {
                self.done_selected = Some(id);
                self.selected = None;
            } else {
                self.selected = Some(id);
                self.done_selected = None;
            }
        }
    }

    fn ensure_plan_selection(&mut self, now: i64) {
        let rows = self.visible_plan_rows(now);
        if self
            .plan_active_task_id()
            .is_some_and(|id| rows.contains(&id))
        {
            return;
        }
        if let Some(&first) = rows.first() {
            self.select_plan_task(first);
        }
    }

    fn move_plan_selection(&mut self, delta: i32, now: i64) {
        let rows = self.visible_plan_rows(now);
        if rows.is_empty() {
            return;
        }
        self.notice = None;
        let index = self
            .plan_active_task_id()
            .and_then(|id| rows.iter().position(|&x| x == id));
        let next = match index {
            Some(i) => (i as i32 + delta).clamp(0, rows.len() as i32 - 1) as usize,
            None if delta >= 0 => 0,
            None => rows.len() - 1,
        };
        self.select_plan_task(rows[next]);
    }

    fn jump_plan_day(&mut self, delta: i32, now: i64) {
        let today = crate::schedule::local_date(now);
        let monday = plan::week_monday(today, self.plan_week_offset);
        let days: Vec<chrono::NaiveDate> = (0..7u64)
            .filter_map(|i| monday.checked_add_days(chrono::Days::new(i)))
            .collect();
        if days.len() != 7 {
            return;
        }
        let current_due = self
            .plan_active_task_id()
            .and_then(|id| self.state.tasks.iter().find(|t| t.id == id))
            .and_then(|t| t.due.as_deref());
        let current_col =
            current_due.and_then(|due| days.iter().position(|d| plan::day_key(*d) == due));
        let start_col = match current_col {
            Some(col) => {
                let next = col as i32 + delta;
                if !(0..7).contains(&next) {
                    return;
                }
                next
            }
            None => {
                let today_col = days.iter().position(|d| *d == today).unwrap_or(0);
                if let Some(&first) = self.plan_day_rows(days[today_col]).first() {
                    self.select_plan_task(first);
                    return;
                }
                today_col as i32 + delta
            }
        };
        let mut col = start_col;
        while (0..7).contains(&col) {
            if let Some(&first) = self.plan_day_rows(days[col as usize]).first() {
                self.select_plan_task(first);
                return;
            }
            col += delta;
        }
    }

    fn plan_reschedule_selected(&mut self, delta_days: i32, now: i64) {
        let Some(id) = self.plan_active_task_id() else {
            return;
        };
        let today = crate::schedule::local_date(now);
        let base = self
            .state
            .tasks
            .iter()
            .find(|t| t.id == id)
            .and_then(|t| t.due.as_deref())
            .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .unwrap_or(today);
        let new_date = if delta_days >= 0 {
            base.checked_add_days(chrono::Days::new(delta_days as u64))
        } else {
            base.checked_sub_days(chrono::Days::new((-delta_days) as u64))
        };
        if let Some(date) = new_date {
            self.move_task_to_plan(id, PlanTarget::Day(date));
        }
    }
}

fn adjacent_mode(mode: Mode, delta: i32) -> Mode {
    let index = match mode {
        Mode::Pomodoro => 0,
        Mode::Flowtime => 1,
        Mode::Countdown => 2,
    };
    match (index + delta).rem_euclid(3) {
        0 => Mode::Pomodoro,
        1 => Mode::Flowtime,
        _ => Mode::Countdown,
    }
}

fn consume_exact(ctx: &Context, modifiers: Modifiers, key: Key) -> bool {
    ctx.input_mut(|input| {
        let before = input.events.len();
        input.events.retain(|event| {
            !matches!(
                event,
                Event::Key {
                    key: k,
                    pressed: true,
                    modifiers: m,
                    ..
                } if *k == key && m.matches_exact(modifiers)
            )
        });
        input.events.len() < before
    })
}

fn consume_tabs(ctx: &Context) -> (bool, bool) {
    let shift_tab = consume_exact(ctx, Modifiers::SHIFT, Key::Tab);
    let tab = consume_exact(ctx, Modifiers::NONE, Key::Tab);
    (shift_tab, tab)
}

fn consume_activate(ctx: &Context) -> bool {
    let enter = consume_exact(ctx, Modifiers::NONE, Key::Enter);
    let space = consume_exact(ctx, Modifiers::NONE, Key::Space);
    enter || space
}

impl App {
    pub fn attach_tray(&mut self, ctx: &Context) {
        if self.tray.is_none() {
            self.tray = crate::tray::Tray::new(ctx.clone());
        }
    }

    pub fn attach_instance_listener(&mut self, rx: std::sync::mpsc::Receiver<()>) {
        self.instance_rx = Some(rx);
    }

    fn take_activation(&self) -> bool {
        let mut activated = false;
        if let Some(rx) = &self.instance_rx {
            while rx.try_recv().is_ok() {
                activated = true;
            }
        }
        activated
    }

    fn show_window(&mut self, ctx: &Context) {
        self.window_hidden = false;
        self.window_minimized = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn toggle_window(&mut self, ctx: &Context) {
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if self.window_hidden || minimized {
            self.show_window(ctx);
        } else {
            self.window_hidden = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    fn track_window_size(&mut self, ctx: &Context) {
        let (maximized, fullscreen, minimized, size) = ctx.input(|i| {
            let vp = i.viewport();
            (
                vp.maximized.unwrap_or(false),
                vp.fullscreen.unwrap_or(false),
                vp.minimized.unwrap_or(false),
                vp.inner_rect.map(|rect| rect.size()),
            )
        });
        self.window_minimized = minimized;
        if self.mini {
            if let Some(size) = size.filter(|s| s.x >= MINI_MIN_SIZE.x && s.y >= MINI_MIN_SIZE.y) {
                self.mini_size = Some(size);
            }
            return;
        }
        if !maximized && !fullscreen {
            if let Some(size) =
                size.filter(|s| s.x >= MIN_WINDOW_SIZE.x && s.y >= MIN_WINDOW_SIZE.y)
            {
                self.last_window_size = Some(size);
            }
        }
    }

    pub fn enter_mini(&mut self, ctx: &Context, now: i64) {
        if self.mini {
            return;
        }
        let return_focus = self.focus;
        self.commit_edit(now);
        self.commit_session_edit(now);
        self.theme_picker = ThemePicker::default();
        let (maximized, fullscreen, size, minimized) = ctx.input(|i| {
            let vp = i.viewport();
            (
                vp.maximized.unwrap_or(false),
                vp.fullscreen.unwrap_or(false),
                vp.inner_rect.map(|rect| rect.size()),
                vp.minimized.unwrap_or(false),
            )
        });
        self.mini_was_maximized = maximized;
        self.mini_restore_size = if maximized || fullscreen {
            self.last_window_size
        } else {
            size.filter(|s| s.x >= MIN_WINDOW_SIZE.x && s.y >= MIN_WINDOW_SIZE.y)
                .or(self.last_window_size)
        };
        self.mini_return_focus = return_focus;
        self.mini = true;
        self.focus = Focus::MiniPrimary;
        self.reveal_pending = false;
        ctx.memory_mut(|memory| memory.stop_text_input());
        if maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        }
        if minimized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(MINI_MIN_SIZE));
        ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(egui::Vec2::INFINITY));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(mini_target_size(
            self.mini_size,
        )));
        ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    pub fn exit_mini(&mut self, ctx: &Context) {
        if !self.mini {
            return;
        }
        self.mini = false;
        let restore = self.mini_restore_size.take().unwrap_or(DEFAULT_WINDOW_SIZE);
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(MIN_WINDOW_SIZE));
        ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(egui::Vec2::INFINITY));
        ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::Normal,
        ));
        if self.mini_was_maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(restore));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.focus = self.mini_return_focus;
        self.reveal_pending = true;
    }

    pub fn tray_snapshot(&self, now: i64) -> crate::tray::TraySnapshot {
        let timer = &self.state.timer;
        let idle = timer.status == Status::Idle;
        let idle_break = self.idle_pomodoro_break();
        let (title, tooltip) = if idle {
            let clock = crate::ui::focus::clock_text(self, now);
            let title = if idle_break {
                "Break ready".to_owned()
            } else {
                "Ammolite".to_owned()
            };
            let state = if idle_break { "Break ready" } else { "Ready" };
            (title, format!("Ammolite · {clock} · {state}"))
        } else {
            let clock = crate::ui::focus::clock_text(self, now);
            let phase = if timer.status == Status::Running && timer.break_due(now) {
                "Break due"
            } else {
                match timer.phase {
                    Phase::Focus => "Focus",
                    Phase::Break => "Break",
                }
            };
            let mut title = format!("{clock} · {phase}");
            if timer.status == Status::Paused {
                title.push_str(" · Paused");
            }
            let task = timer
                .task_id
                .and_then(|id| self.state.tasks.iter().find(|task| task.id == id))
                .map(|task| task.title.as_str())
                .filter(|title| !title.is_empty());
            let tooltip = match task {
                Some(task) => format!("{title} · {}", title_excerpt(task, 48)),
                None => title.clone(),
            };
            (title, tooltip)
        };
        let busy = !idle;
        let toggle_label = match timer.status {
            Status::Idle if idle_break => "Start break",
            Status::Idle => "Start",
            Status::Running => "Pause",
            Status::Paused => "Resume",
        };
        let stop_enabled = busy || idle_break;
        crate::tray::TraySnapshot {
            title,
            tooltip,
            window_label: if self.window_hidden || self.window_minimized {
                "Show Ammolite"
            } else {
                "Hide Ammolite"
            },
            toggle_label,
            toggle_enabled: busy || self.selected_open().is_some() || idle_break,
            stop_label: if stop_enabled && timer.phase == Phase::Break {
                "Skip break"
            } else {
                "Stop"
            },
            stop_enabled,
            break_enabled: timer.mode == Mode::Flowtime
                && timer.status == Status::Running
                && timer.break_due(now),
            mini_label: if self.mini {
                "Exit mini mode"
            } else {
                "Mini mode"
            },
        }
    }

    fn handle_tray_actions(&mut self, ctx: &Context, now: i64) {
        let mut actions = Vec::new();
        while let Some(action) = self.tray.as_ref().and_then(|tray| tray.try_recv()) {
            actions.push(action);
        }
        for action in actions {
            self.handle_tray_action(ctx, action, now);
        }
    }

    fn handle_tray_action(&mut self, ctx: &Context, action: crate::tray::TrayAction, now: i64) {
        match action {
            crate::tray::TrayAction::ToggleWindow => self.toggle_window(ctx),
            crate::tray::TrayAction::ToggleTimer => self.toggle_primary(now),
            crate::tray::TrayAction::Stop => self.stop_timer(now),
            crate::tray::TrayAction::TakeBreak => {
                if self.state.timer.mode == Mode::Flowtime && self.state.timer.break_prompt_due(now)
                {
                    self.take_break(now);
                } else if self.idle_pomodoro_break() {
                    self.toggle_primary(now);
                }
            }
            crate::tray::TrayAction::ToggleMini => {
                if self.mini {
                    self.exit_mini(ctx);
                    self.show_window(ctx);
                } else {
                    self.show_window(ctx);
                    self.enter_mini(ctx, now);
                }
            }
            crate::tray::TrayAction::Quit => {
                self.prepare_quit_update();
                self.allow_quit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn prepare_quit_update(&mut self) {
        if self.quit_update_handled {
            return;
        }
        self.quit_update_handled = true;
        let _ = self.install_on_exit(false);
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_update();
        self.maybe_auto_check(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_quit {
            if self.state.settings.close_to_tray && self.tray.is_some() {
                self.window_hidden = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                self.prepare_quit_update();
            }
        }
        if self.take_activation() {
            self.show_window(ctx);
        }
        let now = unix_now();
        self.track_window_size(ctx);
        self.handle_tray_actions(ctx, now);
        self.tick(now);
        if self.tray.is_some() {
            let snapshot = self.tray_snapshot(now);
            if self.last_tray.as_ref() != Some(&snapshot) {
                if let Some(tray) = &self.tray {
                    tray.update(snapshot.clone());
                }
                self.last_tray = Some(snapshot);
            }
        }
        if !self.window_hidden {
            self.handle_keys(ctx, now);
            self.apply_focus(ctx);
        }
        let title = window_title(self, now);
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
        if let Some(until) = self.copied_until {
            if now >= until {
                self.copied_until = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
        if self.state.timer.status == Status::Running {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if self.view == View::FocusMode && !self.mini {
            if let Some(last) = self.focus_last_activity {
                let remaining = crate::ui::focus::AUTO_HIDE_DELAY - (ctx.input(|i| i.time) - last);
                if remaining > 0.0 {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(remaining));
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = unix_now();
        crate::ui::frame(ui, self, now);
    }
}

fn window_title(app: &App, now: i64) -> String {
    let timer = &app.state.timer;
    if timer.status == Status::Idle {
        return "Ammolite".to_owned();
    }
    let secs = if timer.mode == Mode::Flowtime && timer.phase == timer::Phase::Focus {
        timer.now_elapsed(now)
    } else {
        timer.remaining(now)
    };
    format!("{} · Ammolite", timer::fmt_clock(secs))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{today_key, Task, RECOVERY_MESSAGE};
    use crate::timer::{
        Mode, Notice, Phase, COUNTDOWN_MAX, COUNTDOWN_MIN, FLOW_BREAK, FLOW_BREAK_CUE,
        POMODORO_WORK,
    };
    use std::path::PathBuf;

    const T0: i64 = 1_700_000_000;

    fn temp_store(name: &str) -> (Store, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("ammolite-test-app-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        (Store::from_dir(root.clone()), root)
    }

    fn cleanup(root: &PathBuf) {
        let _ = std::fs::remove_dir_all(root);
    }

    fn app_with_task(name: &str) -> (App, PathBuf) {
        let (store, root) = temp_store(name);
        let mut app = App::new(store, T0);
        app.add_text = "Write the core".to_owned();
        app.add_task(T0);
        (app, root)
    }

    fn app_with_tasks(name: &str) -> (App, PathBuf) {
        let (store, root) = temp_store(name);
        let mut app = App::new(store, T0);
        for title in ["First", "Second", "Third"] {
            app.add_text = title.to_owned();
            app.add_task(T0);
        }
        (app, root)
    }

    fn app_with_open_and_done(name: &str) -> (App, PathBuf) {
        let (store, root) = temp_store(name);
        let mut app = App::new(store, T0);
        for (title, done) in [("One", false), ("Two", false), ("Three", true)] {
            app.add_text = title.to_owned();
            app.add_task(T0);
            if done {
                let id = app.state.tasks[0].id;
                app.toggle_done(id, T0);
            }
        }
        (app, root)
    }

    fn press(app: &mut App, key: Key, modifiers: Modifiers, now: i64) -> bool {
        let ctx = Context::default();
        let input = egui::RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let mut left_in_input = false;
        let output = ctx.run_pass(input, |ctx| {
            app.handle_keys(ctx, now);
            app.apply_focus(ctx);
            left_in_input = ctx.input(|i| {
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        Event::Key {
                            key: k,
                            pressed: true,
                            ..
                        } if *k == key
                    )
                })
            });
        });
        output.drop_without_applying_deltas();
        left_in_input
    }

    fn key(app: &mut App, key: Key, now: i64) {
        assert!(
            !press(app, key, Modifiers::NONE, now),
            "{key:?} should be consumed"
        );
    }

    fn press_tab(app: &mut App, shift: bool) {
        let modifiers = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::NONE
        };
        assert!(
            !press(app, Key::Tab, modifiers, T0),
            "Tab should be consumed"
        );
    }

    fn press_tab_at(app: &mut App, shift: bool, now: i64) {
        let modifiers = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::NONE
        };
        assert!(
            !press(app, Key::Tab, modifiers, now),
            "Tab should be consumed"
        );
    }

    #[test]
    fn plan_add_defaults_due_and_overrides_and_recovers_remind() {
        let (store, root) = temp_store("plan-add");
        let mut app = App::new(store, T0);
        let today = crate::schedule::local_date(T0);
        let tomorrow = today.checked_add_days(chrono::Days::new(1)).unwrap();

        app.plan_add_target = Some(PlanTarget::Day(today));
        app.plan_add_text = "   ".to_owned();
        assert!(!app.add_plan_task(T0));

        app.plan_add_text = "Write report !09:30".to_owned();
        assert!(app.add_plan_task(T0));
        assert!(app.plan_add_text.is_empty());
        assert_eq!(app.plan_add_target, Some(PlanTarget::Day(today)));
        assert_eq!(
            app.state.tasks[0].due.as_deref(),
            Some(plan::day_key(today).as_str())
        );
        assert!(app.state.tasks[0].remind_mins.is_some());

        app.plan_add_text = "Call mom @tomorrow".to_owned();
        assert!(app.add_plan_task(T0));
        assert_eq!(
            app.state.tasks[0].due.as_deref(),
            Some(plan::day_key(tomorrow).as_str())
        );
        cleanup(&root);
    }

    #[test]
    fn plan_move_task_updates_due_unschedules_and_respects_timer() {
        let (store, root) = temp_store("plan-move");
        let mut app = App::new(store, T0);
        let today = crate::schedule::local_date(T0);
        let tomorrow = today.checked_add_days(chrono::Days::new(1)).unwrap();

        app.plan_add_target = Some(PlanTarget::Day(today));
        app.plan_add_text = "Plan item !09:30".to_owned();
        assert!(app.add_plan_task(T0));
        let id = app.state.tasks[0].id;
        app.state.tasks[0].reminded_for = Some(plan::day_key(today));
        app.state.tasks[0].snoozed_until = Some(T0 + 600);

        assert!(!app.move_task_to_plan(id, PlanTarget::Day(today)));
        assert!(app.move_task_to_plan(id, PlanTarget::Day(tomorrow)));
        assert_eq!(
            app.state.tasks[0].due.as_deref(),
            Some(plan::day_key(tomorrow).as_str())
        );
        assert!(app.state.tasks[0].reminded_for.is_none());

        assert!(app.move_task_to_plan(id, PlanTarget::Unscheduled));
        assert!(app.state.tasks[0].due.is_none());
        assert!(app.state.tasks[0].remind_mins.is_none());
        assert!(app.state.tasks[0].snoozed_until.is_none());

        app.state.timer.status = Status::Running;
        assert!(!app.move_task_to_plan(id, PlanTarget::Day(today)));
        cleanup(&root);
    }

    #[test]
    fn plan_carry_over_moves_overdue_preserves_fields_undoes_and_respects_timer() {
        use chrono::Datelike;

        let (store, root) = temp_store("plan-carry-over");
        let mut app = App::new(store, T0);
        // Pick a day guaranteed not to be Monday so yesterday sits inside the displayed week.
        let now = if crate::schedule::local_date(T0).weekday() == chrono::Weekday::Mon {
            T0 + 86_400 * 2
        } else {
            T0
        };
        let today = crate::schedule::local_date(now);
        let yesterday = today.checked_sub_days(chrono::Days::new(1)).unwrap();
        let last_week = today.checked_sub_days(chrono::Days::new(8)).unwrap();
        let tomorrow = today.checked_add_days(chrono::Days::new(1)).unwrap();
        let today_key = plan::day_key(today);
        let yesterday_key = plan::day_key(yesterday);
        let last_week_key = plan::day_key(last_week);
        let tomorrow_key = plan::day_key(tomorrow);

        // Empty carry-over is a no-op with no undo slot.
        assert_eq!(app.carry_over_overdue(now), 0);
        assert!(app.undo.is_none());

        let add = |app: &mut App, target: PlanTarget, text: &str| -> u64 {
            app.plan_add_target = Some(target);
            app.plan_add_text = text.to_owned();
            assert!(app.add_plan_task(now));
            app.state.tasks[0].id
        };

        let in_week_id = add(&mut app, PlanTarget::Day(yesterday), "In-week past !09:30");
        let old_id = add(&mut app, PlanTarget::Day(last_week), "Last week task");
        let done_id = add(&mut app, PlanTarget::Day(last_week), "Done old task");
        let archived_id = add(&mut app, PlanTarget::Day(last_week), "Archived old task");
        let future_id = add(&mut app, PlanTarget::Day(tomorrow), "Future task");
        let unscheduled_id = add(&mut app, PlanTarget::Unscheduled, "Unscheduled task");

        fn by_id(app: &App, id: u64) -> &Task {
            app.state.tasks.iter().find(|t| t.id == id).unwrap()
        }
        fn by_id_mut(app: &mut App, id: u64) -> &mut Task {
            app.state.tasks.iter_mut().find(|t| t.id == id).unwrap()
        }

        {
            let t = by_id_mut(&mut app, in_week_id);
            t.reminded_for = Some(yesterday_key.clone());
            t.estimate_mins = Some(45);
            t.tags = vec!["ops".to_owned()];
            t.notes = "keep note".to_owned();
        }
        let repeat_before = by_id(&app, in_week_id).repeat;
        let remind_before = by_id(&app, in_week_id).remind_mins;
        let checklist_before = by_id(&app, in_week_id).checklist.clone();

        by_id_mut(&mut app, old_id).reminded_for = Some(last_week_key.clone());
        by_id_mut(&mut app, done_id).done = true;
        by_id_mut(&mut app, archived_id).archived = true;

        // Timer active blocks carry-over completely.
        app.state.timer.status = Status::Running;
        assert_eq!(app.carry_over_overdue(now), 0);
        assert!(app.undo.is_none());
        assert_eq!(
            by_id(&app, in_week_id).due.as_deref(),
            Some(yesterday_key.as_str())
        );
        app.state.timer.status = Status::Idle;

        // Confirm yesterday is in the displayed week (not in week.overdue).
        let monday = plan::week_monday(today, 0);
        let wp = plan::group_week(&app.state.tasks, monday, today);
        assert!(wp.overdue.contains(&old_id));
        assert!(!wp.overdue.contains(&in_week_id));

        app.focus = Focus::PlanCarryOver;
        assert_eq!(app.carry_over_overdue(now), 2);
        assert_eq!(app.focus, Focus::PlanRow);
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Moved 2 tasks to today")
        );

        assert_eq!(
            by_id(&app, in_week_id).due.as_deref(),
            Some(today_key.as_str())
        );
        assert!(by_id(&app, in_week_id).reminded_for.is_none());
        assert_eq!(by_id(&app, in_week_id).repeat, repeat_before);
        assert_eq!(by_id(&app, in_week_id).remind_mins, remind_before);
        assert_eq!(by_id(&app, in_week_id).estimate_mins, Some(45));
        assert_eq!(by_id(&app, in_week_id).tags, vec!["ops".to_owned()]);
        assert_eq!(by_id(&app, in_week_id).notes, "keep note");
        assert_eq!(by_id(&app, in_week_id).checklist, checklist_before);

        assert_eq!(by_id(&app, old_id).due.as_deref(), Some(today_key.as_str()));
        assert!(by_id(&app, old_id).reminded_for.is_none());

        // Done, archived, future, and unscheduled stay untouched.
        assert_eq!(
            by_id(&app, done_id).due.as_deref(),
            Some(last_week_key.as_str())
        );
        assert_eq!(
            by_id(&app, archived_id).due.as_deref(),
            Some(last_week_key.as_str())
        );
        assert_eq!(
            by_id(&app, future_id).due.as_deref(),
            Some(tomorrow_key.as_str())
        );
        assert!(by_id(&app, unscheduled_id).due.is_none());

        // Undo restores previous dues and reminded_for.
        app.undo_last();
        assert_eq!(
            by_id(&app, in_week_id).due.as_deref(),
            Some(yesterday_key.as_str())
        );
        assert_eq!(
            by_id(&app, in_week_id).reminded_for.as_deref(),
            Some(yesterday_key.as_str())
        );
        assert_eq!(
            by_id(&app, old_id).due.as_deref(),
            Some(last_week_key.as_str())
        );
        assert_eq!(
            by_id(&app, old_id).reminded_for.as_deref(),
            Some(last_week_key.as_str())
        );

        // Singular banner text when moving 1 task.
        app.state.tasks.retain(|t| t.id != old_id);
        assert_eq!(app.carry_over_overdue(now), 1);
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Moved 1 task to today")
        );

        cleanup(&root);
    }

    #[test]
    fn plan_shift_week_clamps_and_open_close_preserve_offset() {
        let (store, root) = temp_store("plan-open-close");
        let mut app = App::new(store, T0);
        app.plan_shift_week(600);
        assert_eq!(app.plan_week_offset, 520);
        app.plan_shift_week(-2000);
        assert_eq!(app.plan_week_offset, -520);
        app.plan_shift_week(522);
        assert_eq!(app.plan_week_offset, 2);

        app.search_open = true;
        app.search_query = "filter".to_owned();
        app.open_plan(T0);
        assert_eq!(app.view, View::Plan);
        assert_eq!(app.focus, Focus::PlanToday);
        assert_eq!(app.plan_week_offset, 2);
        assert!(!app.search_open);
        assert!(app.search_query.is_empty());

        app.plan_drag = Some(1);
        app.plan_add_target = Some(PlanTarget::Unscheduled);
        app.plan_add_text = "draft".to_owned();
        app.close_plan();
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::PlanNav);
        assert!(app.plan_drag.is_none());
        assert!(app.plan_add_target.is_none());
        assert!(app.plan_add_text.is_empty());
        cleanup(&root);
    }

    #[test]
    fn plan_details_round_trip_and_escape_drag() {
        let (mut app, root) = app_with_task("plan-details");
        app.open_plan(T0);
        assert!(app.open_task_details(T0));
        assert_eq!(app.view, View::TaskDetails);
        app.close_task_details();
        assert_eq!(app.view, View::Plan);
        assert_eq!(app.focus, Focus::PlanRow);

        app.plan_drag = Some(app.state.tasks[0].id);
        key(&mut app, Key::Escape, T0);
        assert!(app.plan_drag.is_none());
        assert_eq!(app.view, View::Plan);
        key(&mut app, Key::Escape, T0);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::PlanNav);
        cleanup(&root);
    }

    #[test]
    fn auto_check_setting_persists_and_keeps_update_state() {
        let (mut app, root) = app_with_task("update-setting");
        assert!(app.state.settings.auto_check_updates);
        app.update = crate::update::UpdateState::Ready {
            version: "9.9.9".to_owned(),
            path: root.join("staged"),
        };
        app.set_auto_check_updates(false);
        assert!(!app.state.settings.auto_check_updates);
        assert!(matches!(
            app.update,
            crate::update::UpdateState::Ready { .. }
        ));
        match app.store.load() {
            LoadOutcome::Loaded(state) => assert!(!state.settings.auto_check_updates),
            other => panic!("expected Loaded, got {other:?}"),
        }
        cleanup(&root);
    }

    #[test]
    fn poll_update_tracks_events_and_resets_banner_dismissal() {
        let (mut app, root) = app_with_task("update-poll");
        let (tx, rx) = std::sync::mpsc::channel();
        app.update_rx = Some(rx);
        app.update_banner_dismissed = true;
        tx.send(crate::update::UpdateEvent::Downloading {
            version: "9.9.9".to_owned(),
            downloaded: 45,
            total: Some(100),
        })
        .unwrap();
        app.poll_update();
        assert_eq!(
            app.update,
            crate::update::UpdateState::Downloading {
                version: "9.9.9".to_owned(),
                downloaded: 45,
                total: Some(100),
            }
        );
        let path = root.join("staged");
        tx.send(crate::update::UpdateEvent::Ready {
            version: "9.9.9".to_owned(),
            path: path.clone(),
        })
        .unwrap();
        app.poll_update();
        assert_eq!(
            app.update,
            crate::update::UpdateState::Ready {
                version: "9.9.9".to_owned(),
                path,
            }
        );
        assert!(!app.update_banner_dismissed);
        drop(tx);
        app.poll_update();
        assert!(app.update_rx.is_none());

        app.update = crate::update::UpdateState::Checking;
        let (tx, rx) = std::sync::mpsc::channel();
        app.update_rx = Some(rx);
        drop(tx);
        app.poll_update();
        assert!(matches!(app.update, crate::update::UpdateState::Error(_)));
        cleanup(&root);
    }

    #[test]
    fn update_banner_hidden_in_focus_mini_and_after_later() {
        let (mut app, root) = app_with_task("update-banner");
        app.update = crate::update::UpdateState::Ready {
            version: "9.9.9".to_owned(),
            path: root.join("staged"),
        };
        assert!(app.update_banner_visible());
        app.dismiss_update_banner();
        assert!(!app.update_banner_visible());
        app.update_banner_dismissed = false;
        app.view = View::FocusMode;
        assert!(!app.update_banner_visible());
        app.view = View::Main;
        app.mini = true;
        assert!(!app.update_banner_visible());
        cleanup(&root);
    }

    #[test]
    fn check_now_is_ignored_while_busy_or_ready() {
        let (mut app, root) = app_with_task("update-check-guard");
        let ctx = Context::default();
        app.update = crate::update::UpdateState::Checking;
        app.check_now(&ctx);
        assert!(app.update_rx.is_none());
        app.update = crate::update::UpdateState::Ready {
            version: "9.9.9".to_owned(),
            path: root.join("staged"),
        };
        app.check_now(&ctx);
        assert!(app.update_rx.is_none());
        cleanup(&root);
    }

    #[test]
    fn tray_quit_runs_the_quit_update_handler() {
        let (mut app, root) = app_with_task("update-tray-quit");
        let ctx = Context::default();
        app.allow_quit = false;
        app.quit_update_handled = false;
        app.handle_tray_action(&ctx, crate::tray::TrayAction::Quit, T0);
        assert!(app.allow_quit);
        assert!(app.quit_update_handled);
        cleanup(&root);
    }

    #[test]
    fn restart_for_update_does_nothing_unless_ready() {
        let (mut app, root) = app_with_task("update-restart-guard");
        let ctx = Context::default();
        app.update = crate::update::UpdateState::UpToDate;
        app.restart_for_update(&ctx);
        assert!(!app.allow_quit);
        assert_eq!(app.update, crate::update::UpdateState::UpToDate);
        cleanup(&root);
    }

    #[test]
    fn auto_check_waits_briefly_and_skips_when_disabled() {
        let (mut app, root) = app_with_task("update-auto");
        let ctx = Context::default();
        app.maybe_auto_check(&ctx);
        assert!(app.auto_check_at.is_some());
        assert!(app.update_rx.is_none());
        let (mut app, root2) = app_with_task("update-auto-off");
        app.state.settings.auto_check_updates = false;
        app.maybe_auto_check(&ctx);
        assert!(app.auto_check_done);
        assert!(app.update_rx.is_none());
        cleanup(&root);
        cleanup(&root2);
    }

    #[test]
    fn maybe_pause_idle_pauses_running_focus_at_last_input_and_saves() {
        let (mut app, root) = app_with_task("idle-pause");
        app.toggle_primary(T0);
        assert!(!app.maybe_pause_idle(T0 + 299, 299));
        assert!(app.maybe_pause_idle(T0 + 400, 300));
        assert_eq!(app.state.timer.status, Status::Paused);
        assert_eq!(app.state.timer.elapsed_secs, 100);
        assert_eq!(app.state.timer.run_started_at, None);
        let paused_at = crate::schedule::local_hhmm(T0 + 100);
        assert_eq!(
            app.idle_banner.as_deref(),
            Some(format!("Paused at {paused_at} after 5 minutes without input.").as_str())
        );
        assert_eq!(app.state.tasks[0].logged_secs, 0);
        // A second call never pauses twice.
        assert!(!app.maybe_pause_idle(T0 + 500, 400));
        assert_eq!(app.state.timer.elapsed_secs, 100);
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.timer.status, Status::Paused);
        assert_eq!(loaded.timer.elapsed_secs, 100);

        // The next timer action clears the idle banner; stopping credits only
        // the time before idle began.
        app.toggle_primary(T0 + 600);
        assert_eq!(app.idle_banner, None);
        app.stop_timer(T0 + 600);
        assert_eq!(app.state.tasks[0].logged_secs, 100);
        cleanup(&root);
    }

    #[test]
    fn maybe_pause_idle_clamps_to_segment_start_and_skips_breaks_paused_and_off() {
        let (mut app, root) = app_with_task("idle-clamp");
        app.set_idle_pause(false);
        app.toggle_primary(T0);
        assert!(!app.maybe_pause_idle(T0 + 1000, 600));
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.idle_banner, None);

        app.set_idle_pause(true);
        // Idle began before the timer did: pause at the segment start, no
        // idle time credited and no negative elapsed.
        assert!(app.maybe_pause_idle(T0 + 50, 300));
        assert_eq!(app.state.timer.elapsed_secs, 0);
        assert_eq!(
            app.idle_banner.as_deref(),
            Some(
                format!(
                    "Paused at {} after 5 minutes without input.",
                    crate::schedule::local_hhmm(T0)
                )
                .as_str()
            )
        );
        assert!(!app.maybe_pause_idle(T0 + 1000, 900));
        app.stop_timer(T0 + 1000);
        assert_eq!(app.state.tasks[0].logged_secs, 0);

        // Breaks are never auto-paused.
        let (mut app, root2) = app_with_task("idle-break");
        app.toggle_primary(T0);
        let work_end = T0 + POMODORO_WORK as i64;
        app.tick(work_end);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.status, Status::Running);
        assert!(!app.maybe_pause_idle(work_end + 30, 600));
        assert_eq!(app.state.timer.status, Status::Running);

        cleanup(&root);
        cleanup(&root2);
    }

    #[test]
    fn settings_idle_toggle_defaults_on_saves_and_cycles() {
        let (mut app, root) = app_with_task("idle-setting");
        assert!(app.state.settings.idle_pause);
        app.open_settings(T0);
        app.focus = Focus::SettingsNotifications;
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::SettingsIdle);

        key(&mut app, Key::ArrowRight, T0 + 1);
        assert!(!app.state.settings.idle_pause);
        key(&mut app, Key::ArrowLeft, T0 + 2);
        assert!(app.state.settings.idle_pause);
        key(&mut app, Key::Enter, T0 + 3);
        assert!(!app.state.settings.idle_pause);
        key(&mut app, Key::Space, T0 + 4);
        assert!(app.state.settings.idle_pause);
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert!(loaded.settings.idle_pause);
        assert_eq!(loaded, app.state);
        cleanup(&root);
    }

    fn local_ts(y: i32, m: u32, d: u32, h: u32, min: u32) -> i64 {
        use chrono::{Local, TimeZone};
        Local
            .with_ymd_and_hms(y, m, d, h, min, 0)
            .earliest()
            .expect("valid local time")
            .timestamp()
    }

    #[test]
    fn completing_repeating_task_advances_same_task_without_done_row() {
        let (mut app, root) = app_with_task("repeat-complete");
        let today = local_ts(2026, 12, 20, 12, 0);
        app.state.tasks[0].title = "Weekly review".to_owned();
        app.state.tasks[0].due = Some("2026-12-19".to_owned());
        app.state.tasks[0].repeat = Some(crate::model::Repeat::Weekly);
        app.state.tasks[0].remind_mins = Some(540);
        app.state.tasks[0].reminded_for = Some("2026-12-19".to_owned());
        app.state.tasks[0].logged_secs = 1500;
        app.state.tasks[0].pomodoros = 2;
        app.state.day_log.insert("2026-12-19".to_owned(), 1500);
        app.state.sessions.push(crate::model::FocusSession {
            id: 1,
            day: "2026-12-19".to_owned(),
            secs: 1500,
            task_id: Some(1),
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            counted_pomodoro: true,
            repeat_closed: false,
        });
        app.selected = Some(1);
        app.toggle_done(1, today);

        let task = &app.state.tasks[0];
        assert!(!task.done);
        assert_eq!(task.due.as_deref(), Some("2026-12-26"));
        assert_eq!(task.logged_secs, 0);
        assert_eq!(task.pomodoros, 0);
        assert_eq!(task.done_at, None);
        assert_eq!(task.reminded_for, None);
        assert!(!task.archived);
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.state.tasks.len(), 1);
        assert!(app.undo.is_none());
        assert_eq!(app.state.sessions.len(), 1);
        assert!(app.state.sessions[0].repeat_closed);
        app.start_session_edit(1);
        app.session_edit.as_mut().unwrap().text = "20m".to_owned();
        assert!(app.commit_session_edit(today));
        assert_eq!(app.state.tasks[0].logged_secs, 0);
        assert_eq!(app.state.tasks[0].pomodoros, 0);
        assert_eq!(app.state.day_log.get("2026-12-19").copied(), Some(1200));
        assert!(app.delete_session(1, today));
        app.undo_last();
        assert_eq!(app.state.day_log.get("2026-12-19").copied(), Some(1200));
        assert_eq!(app.state.tasks[0].logged_secs, 0);
        assert_eq!(app.state.tasks[0].pomodoros, 0);
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].due.as_deref(), Some("2026-12-26"));

        // Daily catches up past overdue days to strictly after today, and a
        // repeat with no due date starts from today.
        app.state.tasks[0].due = Some("2026-12-10".to_owned());
        app.state.tasks[0].repeat = Some(crate::model::Repeat::Daily);
        app.toggle_done(1, today);
        assert_eq!(app.state.tasks[0].due.as_deref(), Some("2026-12-21"));
        app.state.tasks[0].due = None;
        app.toggle_done(1, today);
        assert_eq!(app.state.tasks[0].due.as_deref(), Some("2026-12-21"));

        // A running timer still locks completion and the repeat advance.
        app.toggle_primary(today + 1);
        assert!(app.timer_active());
        app.state.tasks[0].due = Some("2026-12-19".to_owned());
        app.toggle_done(1, today + 2);
        assert_eq!(app.state.tasks[0].due.as_deref(), Some("2026-12-19"));
        assert_eq!(app.state.tasks[0].logged_secs, 0);
        cleanup(&root);
    }

    #[test]
    fn toggle_done_sets_and_clears_done_at_for_non_repeating_tasks() {
        let (mut app, root) = app_with_task("done-at");
        app.toggle_done(1, T0 + 5);
        assert!(app.state.tasks[0].done);
        assert_eq!(app.state.tasks[0].done_at, Some(T0 + 5));
        app.toggle_done(1, T0 + 8);
        assert!(!app.state.tasks[0].done);
        assert_eq!(app.state.tasks[0].done_at, None);
        app.toggle_done(1, T0 + 11);
        assert_eq!(app.state.tasks[0].done_at, Some(T0 + 11));
        cleanup(&root);
    }

    #[test]
    fn check_reminders_fires_once_per_due_date_and_skips_done_or_archived() {
        let (mut app, root) = app_with_task("reminders");
        let due_day = local_ts(2026, 12, 20, 9, 0);
        app.state.tasks[0].title = "Ship it".to_owned();
        app.state.tasks[0].due = Some("2026-12-20".to_owned());
        app.state.tasks[0].remind_mins = Some(9 * 60);

        assert!(!app.check_reminders(local_ts(2026, 12, 20, 8, 59)));
        assert!(app.reminders.is_empty());
        assert!(app.check_reminders(due_day));
        assert_eq!(
            app.reminders
                .iter()
                .map(|reminder| reminder.text.as_str())
                .collect::<Vec<_>>(),
            vec!["Reminder: Ship it · 09:00"]
        );
        assert_eq!(
            app.state.tasks[0].reminded_for.as_deref(),
            Some("2026-12-20")
        );
        assert!(!app.check_reminders(due_day + 60));
        assert_eq!(app.reminders.len(), 1);
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].reminded_for.as_deref(), Some("2026-12-20"));

        // Advancing the due date re-arms it for the new date.
        app.state.tasks[0].due = Some("2026-12-21".to_owned());
        app.state.tasks[0].reminded_for = None;
        assert!(app.check_reminders(local_ts(2026, 12, 21, 9, 1)));
        assert_eq!(
            app.state.tasks[0].reminded_for.as_deref(),
            Some("2026-12-21")
        );
        assert_eq!(app.reminders.len(), 2);

        // Overdue reminders fire on the next check, even early in the day.
        app.state.tasks[0].due = Some("2026-12-22".to_owned());
        app.state.tasks[0].reminded_for = None;
        assert!(!app.check_reminders(local_ts(2026, 12, 22, 8, 0)));
        assert!(app.check_reminders(local_ts(2026, 12, 23, 7, 0)));
        assert_eq!(
            app.state.tasks[0].reminded_for.as_deref(),
            Some("2026-12-22")
        );

        // Done and archived tasks never fire, and the fired one saves.
        let mut state = app.state.clone();
        state.tasks[0].done = true;
        state.tasks[0].reminded_for = None;
        state.tasks[0].due = Some("2026-12-19".to_owned());
        let (store, root2) = temp_store("reminder-skip");
        let mut skip = App::new(store, T0);
        skip.state = state;
        skip.add_text = "Second".to_owned();
        skip.add_task(T0);
        let second = skip.state.tasks[0].id;
        let task = skip
            .state
            .tasks
            .iter_mut()
            .find(|t| t.id == second)
            .unwrap();
        task.done = true;
        task.archived = true;
        task.due = Some("2026-12-19".to_owned());
        task.remind_mins = Some(8 * 60);
        skip.add_text = "Third".to_owned();
        skip.add_task(T0);
        let third = skip.state.tasks[0].id;
        let task = skip.state.tasks.iter_mut().find(|t| t.id == third).unwrap();
        task.due = Some("2026-12-19".to_owned());
        task.remind_mins = Some(7 * 60);
        assert!(skip.check_reminders(local_ts(2026, 12, 20, 6, 0)));
        assert_eq!(
            skip.reminders
                .iter()
                .map(|reminder| reminder.text.as_str())
                .collect::<Vec<_>>(),
            vec!["Reminder: Third · 07:00"]
        );
        assert_eq!(
            skip.state
                .tasks
                .iter()
                .find(|t| t.id == third)
                .unwrap()
                .reminded_for
                .as_deref(),
            Some("2026-12-19")
        );
        assert_eq!(
            skip.state
                .tasks
                .iter()
                .find(|t| t.id == second)
                .unwrap()
                .reminded_for,
            None
        );
        cleanup(&root);
        cleanup(&root2);
    }

    #[test]
    fn tick_catches_up_overdue_reminders_on_startup_once() {
        let (store, root) = temp_store("reminder-tick");
        let mut app = App::new(store, local_ts(2026, 12, 18, 12, 0));
        app.add_text = "Ship it".to_owned();
        app.add_task(local_ts(2026, 12, 18, 12, 0));
        app.state.tasks[0].due = Some("2026-12-19".to_owned());
        app.state.tasks[0].remind_mins = Some(9 * 60);
        app.save();

        let now = local_ts(2026, 12, 20, 6, 0);
        let mut reopened = App::new(app.store.clone(), now);
        assert!(reopened.reminders.is_empty());
        reopened.tick(now);
        assert_eq!(
            reopened
                .reminders
                .iter()
                .map(|reminder| reminder.text.as_str())
                .collect::<Vec<_>>(),
            vec!["Reminder: Ship it · 09:00"]
        );
        reopened.tick(now);
        assert_eq!(reopened.reminders.len(), 1);
        cleanup(&root);
    }

    #[test]
    fn snoozed_reminder_waits_ten_minutes_then_fires_again() {
        let (mut app, root) = app_with_task("reminder-snooze");
        let due_day = local_ts(2026, 12, 20, 9, 0);
        app.state.tasks[0].title = "Ship it".to_owned();
        app.state.tasks[0].due = Some("2026-12-20".to_owned());
        app.state.tasks[0].remind_mins = Some(9 * 60);
        assert!(app.check_reminders(due_day));
        let id = app.state.tasks[0].id;

        app.snooze_reminder(id, due_day + 30);
        assert!(app.reminders.is_empty());
        assert_eq!(app.state.tasks[0].reminded_for, None);
        assert_eq!(app.state.tasks[0].snoozed_until, Some(due_day + 630));
        assert!(!app.check_reminders(due_day + 629));
        assert!(app.reminders.is_empty());

        assert!(app.check_reminders(due_day + 630));
        assert_eq!(app.reminders.len(), 1);
        assert_eq!(app.reminders[0].task_id, id);
        assert_eq!(app.state.tasks[0].snoozed_until, None);
        assert_eq!(
            app.state.tasks[0].reminded_for.as_deref(),
            Some("2026-12-20")
        );

        // Dismissing removes the banner but does not re-arm the reminder.
        app.dismiss_reminder(id);
        assert!(app.reminders.is_empty());
        assert!(!app.check_reminders(due_day + 700));
        cleanup(&root);
    }

    #[test]
    fn auto_archive_runs_at_start_for_aged_done_tasks_only() {
        let (mut app, root) = app_with_task("auto-archive");
        for title in ["Aged", "Young", "Legacy"] {
            app.add_text = title.to_owned();
            app.add_task(T0);
        }
        let now = T0 + 100 * 86_400;
        let aged = now - crate::schedule::ARCHIVE_AFTER_SECS;
        for task in &mut app.state.tasks {
            task.done = true;
            task.done_at = match task.title.as_str() {
                "Aged" => Some(aged),
                "Young" | "Write the core" => Some(aged + 1),
                "Legacy" => None,
                _ => Some(now),
            };
        }
        app.save();
        let reopened = App::new(app.store.clone(), now);
        let by_title = |title: &str| {
            reopened
                .state
                .tasks
                .iter()
                .find(|t| t.title == title)
                .unwrap()
        };
        assert!(by_title("Aged").archived);
        assert!(by_title("Aged").done);
        assert!(!by_title("Young").archived);
        assert!(!by_title("Legacy").archived);
        assert!(!by_title("Write the core").archived);
        let loaded = match reopened.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert!(
            loaded
                .tasks
                .iter()
                .find(|t| t.title == "Aged")
                .unwrap()
                .archived
        );
        assert!(reopened
            .visible_done()
            .iter()
            .all(|id| *id != by_title("Aged").id));
        assert_eq!(reopened.visible_archived(), vec![by_title("Aged").id]);
        cleanup(&root);
    }

    #[test]
    fn archive_restore_and_archive_navigation_respect_lock_and_visibility() {
        let (mut app, root) = app_with_open_and_done("archive-backend");
        app.done_selected = Some(3);
        assert!(app.archive_task(3));
        let three = app.state.tasks.iter().find(|t| t.id == 3).unwrap();
        assert!(three.archived);
        assert!(three.done);
        assert_eq!(app.done_selected, None);
        assert!(app.visible_done().is_empty());
        assert_eq!(app.visible_archived(), vec![3]);
        assert!(!app.archive_task(3));
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert!(loaded.tasks.iter().find(|t| t.id == 3).unwrap().archived);

        // Archive another done task so navigation has two rows.
        app.add_text = "Four".to_owned();
        app.add_task(T0);
        let four = app.state.tasks[0].id;
        app.toggle_done(four, T0);
        assert!(app.archive_task(four));
        assert_eq!(app.visible_archived(), vec![four, 3]);
        app.archive_selected = Some(four);
        app.move_archive_selection(1);
        assert_eq!(app.archive_selected, Some(3));
        app.move_archive_selection(1);
        assert_eq!(app.archive_selected, Some(3));
        app.move_archive_selection(-1);
        assert_eq!(app.archive_selected, Some(four));
        assert_eq!(app.selected_archived(), Some(four));

        // A running timer locks archive and restore.
        app.toggle_done(2, T0 + 1);
        assert!(app.state.tasks.iter().find(|t| t.id == 2).unwrap().done);
        app.selected = Some(1);
        app.toggle_primary(T0 + 2);
        assert!(app.timer_active());
        assert!(!app.archive_task(2));
        assert!(!app.restore_task(3));
        assert!(app.state.tasks.iter().find(|t| t.id == 3).unwrap().archived);
        app.stop_timer(T0 + 3);

        app.archive_selected = Some(3);
        assert!(app.restore_task(3));
        assert!(!app.state.tasks.iter().find(|t| t.id == 3).unwrap().archived);
        assert_eq!(app.archive_selected, None);
        assert_eq!(app.visible_done(), vec![3, 2]);
        assert_eq!(app.visible_archived(), vec![four]);
        assert!(!app.restore_task(3));
        cleanup(&root);
    }

    #[test]
    fn search_filters_lists_case_insensitively_and_normalizes_selections() {
        let (store, root) = temp_store("search");
        let mut app = App::new(store, T0);
        for text in ["Write #Spec", "Ship #Work", "Old report #Archive", "Other"] {
            app.add_text = text.to_owned();
            app.add_task(T0);
        }
        app.toggle_done(2, T0);
        app.toggle_done(3, T0);
        app.archive_task(3);
        app.open_search();
        assert!(app.search_open);
        assert_eq!(app.focus, Focus::Search);
        assert_eq!(app.visible_open(), vec![4, 1]);
        assert_eq!(app.visible_done(), vec![2]);
        assert_eq!(app.visible_archived(), vec![3]);
        app.search_query = "   ".to_owned();
        assert_eq!(app.visible_open(), vec![4, 1]);

        app.search_query = "sPeC".to_owned();
        assert_eq!(app.visible_open(), vec![1]);
        assert!(app.visible_done().is_empty());
        assert!(app.visible_archived().is_empty());
        app.search_query = "ARCHIVE".to_owned();
        assert_eq!(app.visible_archived(), vec![3]);
        assert!(app.visible_done().is_empty());
        app.search_query = "work".to_owned();
        assert_eq!(app.visible_done(), vec![2]);
        app.search_query = "#work".to_owned();
        assert_eq!(app.visible_done(), vec![2]);
        app.search_query = "zzz".to_owned();
        assert!(app.visible_open().is_empty());
        assert!(app.visible_done().is_empty());
        assert!(app.visible_archived().is_empty());

        app.selected = Some(4);
        app.done_selected = Some(2);
        app.archive_selected = Some(3);
        app.search_query = "spec".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.done_selected, None);
        assert_eq!(app.archive_selected, None);

        app.search_query = "work".to_owned();
        app.selected = Some(1);
        app.done_selected = Some(99);
        app.archive_selected = Some(3);
        app.normalize_filtered_selection();
        assert_eq!(app.selected, None);
        assert_eq!(app.done_selected, Some(2));
        assert_eq!(app.archive_selected, None);
        assert_eq!(app.selected_open(), None);
        assert_eq!(app.selected_archived(), None);
        app.move_selection(1);
        assert_eq!(app.selected, None);

        app.search_query = "archive".to_owned();
        app.selected = Some(1);
        app.done_selected = Some(2);
        app.archive_selected = Some(99);
        app.normalize_filtered_selection();
        assert_eq!(app.selected, None);
        assert_eq!(app.done_selected, None);
        assert_eq!(app.archive_selected, Some(3));
        assert_eq!(app.selected_archived(), Some(3));
        app.archive_selected = Some(3);
        app.search_query = "work".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.archive_selected, None);
        assert_eq!(app.selected_archived(), None);

        app.search_query = "spec".to_owned();
        app.focus = Focus::Search;
        app.close_search();
        assert!(!app.search_open);
        assert!(app.search_query.is_empty());
        assert_eq!(app.focus, Focus::None);
        assert_eq!(app.visible_open(), vec![4, 1]);
        assert_eq!(app.visible_done(), vec![2]);
        assert_eq!(app.visible_archived(), vec![3]);

        app.toggle_search();
        assert!(app.search_open);
        assert_eq!(app.focus, Focus::Search);
        app.toggle_search();
        assert!(!app.search_open);
        assert_eq!(app.focus, Focus::None);
        cleanup(&root);
    }

    #[test]
    fn slash_search_focus_isolates_typing_and_escape_precedence() {
        let (mut app, root) = app_with_tasks("search-focus-keys");
        app.focus = Focus::Row;
        assert!(press(&mut app, Key::Slash, Modifiers::NONE, T0));
        assert!(!app.search_open);
        app.focus = Focus::Add;
        assert!(press(&mut app, Key::Slash, Modifiers::NONE, T0));
        assert!(!app.search_open);
        app.focus = Focus::None;
        key(&mut app, Key::Slash, T0);
        assert!(app.search_open);
        assert_eq!(app.focus, Focus::Search);

        app.search_query = "sec".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.selected, Some(2));
        for key_code in [
            Key::A,
            Key::D,
            Key::E,
            Key::L,
            Key::T,
            Key::S,
            Key::F,
            Key::Num1,
            Key::Delete,
            Key::Enter,
            Key::Space,
            Key::Slash,
        ] {
            assert!(
                press(&mut app, key_code, Modifiers::NONE, T0),
                "{key_code:?} should be edited in the search field"
            );
            assert_eq!(app.focus, Focus::Search);
        }
        assert_eq!(app.search_query, "sec");
        assert_eq!(app.state.settings.theme, Theme::Light);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert!(app.state.tasks.iter().all(|t| !t.done));
        assert_eq!(app.state.tasks.len(), 3);

        // Tab closes the text-focus mode but keeps the open box and query.
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::TodaySummary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Row);
        assert!(app.search_open);
        assert_eq!(app.search_query, "sec");
        assert_eq!(app.selected, Some(2));
        assert!(press(&mut app, Key::Slash, Modifiers::NONE, T0));
        assert_eq!(app.focus, Focus::Row);
        key(&mut app, Key::Escape, T0);
        assert!(!app.search_open);
        assert!(app.search_query.is_empty());
        assert_eq!(app.focus, Focus::Row);

        // Esc closes search from composer focus as well.
        app.focus = Focus::None;
        key(&mut app, Key::Slash, T0);
        app.search_query = "first".to_owned();
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Add);
        key(&mut app, Key::Escape, T0);
        assert!(!app.search_open);
        assert!(app.search_query.is_empty());
        assert_eq!(app.focus, Focus::Add);

        // An inline editor owns Esc before the open search.
        app.focus = Focus::None;
        key(&mut app, Key::Slash, T0);
        app.search_query = "sec".to_owned();
        app.selected = Some(2);
        app.focus = Focus::Row;
        app.start_edit(2);
        assert!(app.editing.is_some());
        assert!(press(&mut app, Key::Escape, Modifiers::NONE, T0));
        assert!(app.search_open);
        assert_eq!(app.search_query, "sec");
        assert!(app.editing.is_some());
        app.cancel_edit();
        key(&mut app, Key::Escape, T0);
        assert!(!app.search_open);
        assert!(app.search_query.is_empty());

        // A pointer click leaves text focus but keeps search open.
        app.focus = Focus::None;
        key(&mut app, Key::Slash, T0);
        app.search_query = "sec".to_owned();
        let ctx = Context::default();
        let pos = egui::pos2(10.0, 10.0);
        let button = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let input = egui::RawInput {
            events: vec![button(true), button(false)],
            ..Default::default()
        };
        let output = ctx.run_pass(input, |ctx| {
            app.handle_keys(ctx, T0);
        });
        output.drop_without_applying_deltas();
        assert_eq!(app.focus, Focus::None);
        assert!(app.search_open);
        assert_eq!(app.search_query, "sec");
        cleanup(&root);
    }

    #[test]
    fn search_forces_archive_open_and_orders_main_cycle() {
        let (mut app, root) = app_with_tasks("search-archive-cycle");
        app.toggle_done(2, T0);
        assert!(app.archive_task(2));
        app.search_open = true;
        app.search_query = "sec".to_owned();
        app.normalize_filtered_selection();
        assert!(app.visible_open().is_empty());
        assert!(app.visible_done().is_empty());
        assert_eq!(app.visible_archived(), vec![2]);
        assert!(!app.archive_open);
        assert!(app.archive_fold_open());
        assert_eq!(
            app.focus_cycle(T0),
            vec![
                Focus::Add,
                Focus::Search,
                Focus::TodaySummary,
                Focus::ArchiveFold,
                Focus::ArchiveRow,
                Focus::Mode,
                Focus::Primary,
                Focus::FocusView,
                Focus::MainNav,
                Focus::PlanNav,
                Focus::StatsNav,
                Focus::Settings,
            ]
        );
        app.toggle_archive_fold();
        assert!(!app.archive_open);

        app.search_query.clear();
        assert_eq!(app.visible_open(), vec![3, 1]);
        assert!(app.visible_done().is_empty());
        assert!(!app.archive_fold_open());
        let cycle = app.focus_cycle(T0);
        assert!(cycle.contains(&Focus::ArchiveFold));
        assert!(!cycle.contains(&Focus::ArchiveRow));
        app.toggle_archive_fold();
        assert!(app.archive_open);
        assert!(app.focus_cycle(T0).contains(&Focus::ArchiveRow));

        app.selected = Some(3);
        app.toggle_primary(T0 + 1);
        assert!(app.timer_active());
        let cycle = app.focus_cycle(T0 + 1);
        assert!(cycle.contains(&Focus::ArchiveFold));
        assert!(!cycle.contains(&Focus::ArchiveRow));
        cleanup(&root);
    }

    #[test]
    fn done_row_a_archives_and_archive_rows_restore_delete_undo() {
        let (mut app, root) = app_with_open_and_done("archive-rows-keys");
        app.focus = Focus::None;
        key(&mut app, Key::A, T0);
        assert_eq!(app.focus, Focus::Add);

        app.done_selected = Some(3);
        app.done_open = true;
        app.focus = Focus::DoneRow;
        key(&mut app, Key::A, T0 + 1);
        let three = app.state.tasks.iter().find(|t| t.id == 3).unwrap();
        assert!(three.archived && three.done);
        assert!(app.visible_done().is_empty());
        assert_eq!(app.visible_archived(), vec![3]);
        assert_eq!(app.focus, Focus::ArchiveFold);

        key(&mut app, Key::Enter, T0 + 2);
        app.done_open = true;
        assert!(app.archive_open);
        app.done_open = true;
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::ArchiveRow);
        assert_eq!(app.archive_selected, Some(3));

        key(&mut app, Key::Enter, T0 + 3);
        let three = app.state.tasks.iter().find(|t| t.id == 3).unwrap();
        assert!(!three.archived && three.done);
        assert_eq!(app.done_selected, Some(3));
        assert_eq!(app.focus, Focus::DoneRow);
        assert_eq!(app.visible_done(), vec![3]);

        assert!(app.archive_task(3));
        app.archive_selected = Some(3);
        app.focus = Focus::ArchiveRow;
        key(&mut app, Key::Delete, T0 + 4);
        assert!(app.state.tasks.iter().all(|t| t.id != 3));
        assert!(app.undo.is_some());
        assert!(!press(&mut app, Key::Z, Modifiers::COMMAND, T0 + 5));
        let three = app.state.tasks.iter().find(|t| t.id == 3).unwrap();
        assert!(three.archived && three.done);
        assert_eq!(app.visible_archived(), vec![3]);
        assert_eq!(app.archive_selected, Some(3));

        // A running timer keeps the archive rows out of reach and unmodified.
        app.selected = Some(2);
        app.toggle_primary(T0 + 6);
        assert!(app.timer_active());
        app.focus = Focus::ArchiveRow;
        app.archive_selected = Some(3);
        assert!(!app.focus_cycle(T0 + 6).contains(&Focus::ArchiveRow));
        assert!(press(&mut app, Key::Delete, Modifiers::NONE, T0 + 7));
        assert!(app.state.tasks.iter().any(|t| t.id == 3));
        cleanup(&root);
    }

    #[test]
    fn search_close_restores_selection_and_archive_delete_keeps_next_row() {
        let (mut app, root) = app_with_tasks("search-selection-close");
        app.open_search();
        app.search_query = "Third".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.selected, Some(3));
        app.search_query = "zzz".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.selected, None);
        app.close_search();
        assert_eq!(app.selected, Some(3));
        assert_eq!(app.visible_open(), vec![3, 2, 1]);

        app.toggle_done(2, T0);
        app.archive_task(2);
        app.open_search();
        app.search_query = "Second".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.done_selected, None);
        assert_eq!(app.archive_selected, Some(2));

        app.close_search();
        let (mut fresh, fresh_root) = app_with_open_and_done("archive-delete-selection");
        fresh.add_text = "Four".to_owned();
        fresh.add_task(T0);
        let four = fresh.state.tasks[0].id;
        fresh.toggle_done(four, T0);
        fresh.done_open = true;
        fresh.done_selected = Some(four);
        fresh.focus = Focus::DoneRow;
        key(&mut fresh, Key::A, T0 + 1);
        assert!(fresh.visible_done().contains(&3));
        assert_eq!(fresh.focus, Focus::DoneRow);
        assert_eq!(fresh.done_selected, Some(3));
        key(&mut fresh, Key::A, T0 + 2);
        assert!(fresh.visible_done().is_empty());
        assert_eq!(fresh.focus, Focus::ArchiveFold);

        fresh.archive_open = true;
        fresh.archive_selected = Some(four);
        fresh.focus = Focus::ArchiveRow;
        key(&mut fresh, Key::Delete, T0 + 3);
        assert!(fresh.state.tasks.iter().all(|t| t.id != four));
        assert_eq!(fresh.focus, Focus::ArchiveRow);
        assert_eq!(fresh.archive_selected, Some(3));
        assert!(!press(&mut fresh, Key::Z, Modifiers::COMMAND, T0 + 4));
        let four_task = fresh.state.tasks.iter().find(|t| t.id == four).unwrap();
        assert!(four_task.done && four_task.archived);
        assert_eq!(fresh.archive_selected, Some(four));
        cleanup(&fresh_root);
        cleanup(&root);
    }

    #[test]
    fn filtered_search_keys_use_only_visible_rows() {
        let (mut app, root) = app_with_tasks("search-visible-keys");
        app.open_search();
        app.search_query = "sec".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.visible_open(), vec![2]);
        assert_eq!(app.selected, Some(2));

        app.selected = Some(1);
        app.focus = Focus::None;
        for key_code in [Key::E, Key::D, Key::L, Key::Delete] {
            let _ = press(&mut app, key_code, Modifiers::NONE, T0);
        }
        let _ = press(&mut app, Key::ArrowUp, Modifiers::ALT, T0);
        let _ = press(&mut app, Key::ArrowDown, Modifiers::ALT, T0);
        assert!(app.state.tasks.iter().all(|t| !t.done));
        assert_eq!(app.state.tasks.len(), 3);
        assert!(app.editing.is_none());
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 2, 1]
        );

        app.search_query = "i".to_owned();
        app.normalize_filtered_selection();
        assert_eq!(app.visible_open(), vec![3, 1]);
        app.selected = Some(3);
        app.focus = Focus::Row;
        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.selected, Some(1));
        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.selected, Some(1));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(3));

        // Alt+Down swaps visible neighbours and leaves the hidden row between.
        assert!(!press(&mut app, Key::ArrowDown, Modifiers::ALT, T0));
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        assert_eq!(app.selected, Some(3));

        key(&mut app, Key::E, T0);
        assert_eq!(app.editing.as_ref().map(|e| e.task_id), Some(3));
        app.cancel_edit();
        app.focus = Focus::Row;
        key(&mut app, Key::Delete, T0);
        assert!(app.state.tasks.iter().all(|t| t.id != 3));
        assert_eq!(app.selected, Some(1));
        cleanup(&root);
    }

    #[test]
    fn shared_undo_restores_sessions_and_tasks_and_expires() {
        let (mut app, root) = app_with_task("session-undo");
        crate::timer::log_manual(&mut app.state, 1, 25, T0);
        let original_sessions = app.state.sessions.clone();
        let original_day = app.state.day_log.clone();
        let session_id = app.state.sessions[0].id;
        assert!(app.delete_session(session_id, T0 + 5));
        assert!(app.state.sessions.is_empty());
        assert!(app.state.day_log.is_empty());
        assert_eq!(app.state.tasks[0].logged_secs, 0);
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Deleted session: 25m · Write the core")
        );
        assert!(matches!(
            app.undo.as_ref(),
            Some((UndoAction::Session { .. }, _))
        ));
        app.undo_last();
        assert_eq!(app.state.sessions, original_sessions);
        assert_eq!(app.state.day_log, original_day);
        assert_eq!(app.state.tasks[0].logged_secs, 1500);
        assert_eq!(app.state.sessions[0].id, session_id);
        app.undo_last();
        assert_eq!(app.state.sessions, original_sessions);

        // A missing task and no task each get their own label.
        let sid = app.state.sessions[0].id;
        app.state.sessions[0].task_id = Some(999);
        assert!(app.delete_session(sid, T0 + 6));
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Deleted session: 25m · Deleted task")
        );
        app.undo_last();
        app.state.sessions[0].task_id = None;
        assert!(app.delete_session(sid, T0 + 7));
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Deleted session: 25m · No task")
        );
        app.undo_last();
        assert_eq!(app.state.sessions.len(), 1);

        // The newest deletion replaces the older undo slot, and task undo
        // still restores the exact task.
        app.delete_task(1, T0 + 8);
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Deleted \u{201c}Write the core\u{201d}")
        );
        assert!(matches!(
            app.undo.as_ref(),
            Some((UndoAction::Task { .. }, _))
        ));
        app.undo_last();
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].id, 1);

        assert!(app.delete_session(sid, T0 + 10));
        app.tick(T0 + 21);
        assert!(app.undo.is_none());
        app.undo_last();
        assert!(app.state.sessions.is_empty());
        cleanup(&root);
    }

    #[test]
    fn visible_session_log_orders_newest_caps_at_twenty_and_filters_range() {
        let (store, root) = temp_store("session-log-order");
        let now = local_ts(2026, 12, 20, 12, 0);
        let mut app = App::new(store, now);
        for id in 100..122u64 {
            app.state.sessions.push(crate::model::FocusSession {
                id,
                day: "2026-12-20".to_owned(),
                secs: 60,
                task_id: None,
                tags: Vec::new(),
                mode: Mode::Pomodoro,
                counted_pomodoro: false,
                repeat_closed: false,
            });
        }
        for id in 200..203u64 {
            app.state.sessions.push(crate::model::FocusSession {
                id,
                day: "2026-12-19".to_owned(),
                secs: 60,
                task_id: None,
                tags: Vec::new(),
                mode: Mode::Flowtime,
                counted_pomodoro: false,
                repeat_closed: false,
            });
        }
        app.set_stats_range(StatsRange::AllTime, now);
        let all: Vec<u64> = app
            .visible_session_log(now)
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(all.len(), 20);
        assert_eq!(all[0], 121);
        assert_eq!(all[19], 102);
        assert_eq!(app.session_log_total(now), 25);

        app.set_stats_range(StatsRange::Today, now);
        let today: Vec<u64> = app
            .visible_session_log(now)
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert_eq!(today.len(), 20);
        assert_eq!(today[0], 121);
        assert_eq!(app.session_log_total(now), 22);

        app.set_stats_range(StatsRange::SevenDays, now);
        assert_eq!(app.session_log_total(now), 25);
        assert_eq!(app.visible_session_log(now)[0].id, 121);
        cleanup(&root);
    }

    #[test]
    fn session_task_label_resolves_live_done_archived_and_deleted_tasks() {
        let (mut app, root) = app_with_task("session-labels");
        for title in ["Done", "Archived"] {
            app.add_text = title.to_owned();
            app.add_task(T0);
        }
        app.state.tasks.iter_mut().find(|t| t.id == 2).unwrap().done = true;
        {
            let task = app.state.tasks.iter_mut().find(|t| t.id == 3).unwrap();
            task.done = true;
            task.archived = true;
        }
        assert_eq!(app.session_task_label(Some(1)), "Write the core");
        assert_eq!(app.session_task_label(Some(2)), "Done");
        assert_eq!(app.session_task_label(Some(3)), "Archived");
        assert_eq!(app.session_task_label(Some(999)), "Deleted task");
        assert_eq!(app.session_task_label(None), "No task");
        cleanup(&root);
    }

    #[test]
    fn stats_focus_cycle_adds_log_with_sessions_and_moves_selection() {
        let (mut app, root) = app_with_task("stats-log-cycle");
        let now = local_ts(2026, 12, 20, 12, 0);
        app.open_stats(now);
        assert_eq!(app.focus, Focus::StatsBack);
        press_tab_at(&mut app, false, now);
        assert_eq!(app.focus, Focus::StatsRange);
        press_tab_at(&mut app, false, now);
        assert_eq!(app.focus, Focus::StatsBack);

        crate::timer::log_manual(&mut app.state, 1, 25, now);
        crate::timer::log_manual(&mut app.state, 1, 60, now + 1);
        let first_id = app.state.sessions[0].id;
        let second_id = app.state.sessions[1].id;
        app.open_stats(now);
        press_tab_at(&mut app, false, now);
        assert_eq!(app.focus, Focus::StatsRange);
        press_tab_at(&mut app, false, now);
        assert_eq!(app.focus, Focus::StatsLog);
        assert_eq!(app.stats_log_selected, Some(second_id));
        press_tab_at(&mut app, false, now);
        assert_eq!(app.focus, Focus::StatsBack);
        press_tab_at(&mut app, true, now);
        assert_eq!(app.focus, Focus::StatsLog);

        key(&mut app, Key::ArrowRight, now + 2);
        key(&mut app, Key::ArrowLeft, now + 3);
        assert_eq!(app.stats_range, StatsRange::Today);
        assert_eq!(app.stats_log_selected, Some(second_id));
        key(&mut app, Key::ArrowUp, now + 4);
        assert_eq!(app.stats_log_selected, Some(second_id));
        key(&mut app, Key::ArrowDown, now + 5);
        assert_eq!(app.stats_log_selected, Some(first_id));
        key(&mut app, Key::ArrowDown, now + 6);
        assert_eq!(app.stats_log_selected, Some(first_id));
        assert_eq!(app.selected_session(now), Some(first_id));
        cleanup(&root);
    }

    #[test]
    fn session_editor_commits_valid_values_and_consumes_shortcuts() {
        let (mut app, root) = app_with_task("session-edit");
        let now = local_ts(2026, 12, 20, 12, 0);
        crate::timer::log_manual(&mut app.state, 1, 25, now);
        crate::timer::log_manual(&mut app.state, 1, 60, now + 1);
        let first_id = app.state.sessions[0].id;
        let second_id = app.state.sessions[1].id;
        assert_eq!(app.state.tasks[0].logged_secs, 5100);
        app.open_stats(now);
        press_tab_at(&mut app, false, now);
        press_tab_at(&mut app, false, now);
        assert_eq!(app.stats_log_selected, Some(second_id));

        app.start_session_edit(second_id);
        assert_eq!(app.session_edit.as_ref().unwrap().text, "1h");
        assert!(app.session_edit.as_ref().unwrap().focus_pending);
        assert!(press(&mut app, Key::ArrowDown, Modifiers::NONE, now + 2));
        assert!(app.session_edit.is_some());
        assert!(press(&mut app, Key::A, Modifiers::NONE, now + 3));
        assert!(app.session_edit.is_some());
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsLog);
        assert_eq!(app.stats_log_selected, Some(second_id));

        app.session_edit.as_mut().unwrap().text = "1h30m".to_owned();
        key(&mut app, Key::Enter, now + 4);
        assert!(app.session_edit.is_none());
        let edited = app
            .state
            .sessions
            .iter()
            .find(|s| s.id == second_id)
            .unwrap();
        assert_eq!(edited.secs, 5400);
        assert_eq!(app.state.tasks[0].logged_secs, 6900);
        let day = crate::model::today_key(now);
        assert_eq!(app.state.day_log.get(&day).copied(), Some(6900));
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(
            loaded
                .sessions
                .iter()
                .find(|s| s.id == second_id)
                .unwrap()
                .secs,
            5400
        );

        app.start_session_edit(second_id);
        app.session_edit.as_mut().unwrap().text = "soon".to_owned();
        key(&mut app, Key::Enter, now + 5);
        assert!(app.session_edit.is_none());
        assert_eq!(
            app.state
                .sessions
                .iter()
                .find(|s| s.id == second_id)
                .unwrap()
                .secs,
            5400
        );
        app.start_session_edit(first_id);
        assert_eq!(app.session_edit.as_ref().unwrap().text, "25m");
        key(&mut app, Key::Enter, now + 6);
        assert!(app.session_edit.is_none());
        assert_eq!(
            app.state
                .sessions
                .iter()
                .find(|s| s.id == first_id)
                .unwrap()
                .secs,
            1500
        );
        app.start_session_edit(first_id);
        app.session_edit.as_mut().unwrap().text = "12m".to_owned();
        key(&mut app, Key::Escape, now + 7);
        assert!(app.session_edit.is_none());
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsLog);
        assert_eq!(
            app.state
                .sessions
                .iter()
                .find(|s| s.id == first_id)
                .unwrap()
                .secs,
            1500
        );

        // Session edits stay available while the timer runs.
        app.close_stats();
        app.selected = Some(1);
        app.toggle_primary(now + 8);
        assert!(app.timer_active());
        app.open_stats(now + 9);
        app.start_session_edit(first_id);
        app.session_edit.as_mut().unwrap().text = "30m".to_owned();
        key(&mut app, Key::Enter, now + 10);
        assert_eq!(
            app.state
                .sessions
                .iter()
                .find(|s| s.id == first_id)
                .unwrap()
                .secs,
            1800
        );
        assert_eq!(app.state.day_log.get(&day).copied(), Some(7200));
        cleanup(&root);
    }

    #[test]
    fn session_delete_uses_shared_undo_and_ctrl_z_restores_credit() {
        let (mut app, root) = app_with_task("session-delete");
        let now = local_ts(2026, 12, 20, 12, 0);
        crate::timer::log_manual(&mut app.state, 1, 25, now);
        let id = app.state.sessions[0].id;
        {
            let session = &mut app.state.sessions[0];
            session.counted_pomodoro = true;
        }
        app.state.tasks[0].pomodoros = 1;
        app.save();
        app.open_stats(now);
        press_tab_at(&mut app, false, now);
        press_tab_at(&mut app, false, now);
        assert_eq!(app.stats_log_selected, Some(id));

        key(&mut app, Key::Delete, now + 1);
        assert!(app.state.sessions.is_empty());
        assert!(app.state.day_log.is_empty());
        assert_eq!(app.state.tasks[0].logged_secs, 0);
        assert_eq!(app.state.tasks[0].pomodoros, 0);
        assert_eq!(
            app.undo_banner_text().as_deref(),
            Some("Deleted session: 25m · Write the core")
        );
        assert_eq!(app.focus, Focus::StatsBack);

        assert!(!press(&mut app, Key::Z, Modifiers::COMMAND, now + 2));
        assert_eq!(app.state.sessions.len(), 1);
        assert_eq!(app.state.sessions[0].id, id);
        assert!(app.state.sessions[0].counted_pomodoro);
        assert_eq!(app.state.tasks[0].logged_secs, 1500);
        assert_eq!(app.state.tasks[0].pomodoros, 1);
        assert_eq!(
            app.state
                .day_log
                .get(&crate::model::today_key(now))
                .copied(),
            Some(1500)
        );
        assert!(app.visible_session_log(now).iter().any(|s| s.id == id));
        cleanup(&root);
    }

    #[test]
    fn stats_range_changes_clamp_log_selection_to_first_visible_or_none() {
        let (store, root) = temp_store("stats-range-clamp");
        let now = local_ts(2026, 12, 20, 12, 0);
        let mut app = App::new(store, now);
        app.state.sessions = vec![
            crate::model::FocusSession {
                id: 1,
                day: "2026-12-01".to_owned(),
                secs: 60,
                task_id: None,
                tags: Vec::new(),
                mode: Mode::Pomodoro,
                counted_pomodoro: false,
                repeat_closed: false,
            },
            crate::model::FocusSession {
                id: 2,
                day: "2026-12-20".to_owned(),
                secs: 60,
                task_id: None,
                tags: Vec::new(),
                mode: Mode::Pomodoro,
                counted_pomodoro: false,
                repeat_closed: false,
            },
        ];
        app.state.next_session_id = 3;
        app.set_stats_range(StatsRange::AllTime, now);
        app.stats_log_selected = Some(1);
        app.set_stats_range(StatsRange::Today, now);
        assert_eq!(app.stats_log_selected, Some(2));

        app.set_stats_range(StatsRange::AllTime, now);
        app.stats_log_selected = Some(1);
        app.next_stats_range(1, now);
        assert_eq!(app.stats_range, StatsRange::Today);
        assert_eq!(app.stats_log_selected, Some(2));

        let (store, root2) = temp_store("stats-range-empty");
        let mut empty = App::new(store, now);
        empty.state.sessions = vec![crate::model::FocusSession {
            id: 9,
            day: "2026-12-01".to_owned(),
            secs: 60,
            task_id: None,
            tags: Vec::new(),
            mode: Mode::Pomodoro,
            counted_pomodoro: false,
            repeat_closed: false,
        }];
        empty.set_stats_range(StatsRange::AllTime, now);
        empty.stats_log_selected = Some(9);
        empty.set_stats_range(StatsRange::Today, now);
        assert_eq!(empty.stats_log_selected, None);
        cleanup(&root);
        cleanup(&root2);
    }

    #[test]
    fn add_task_trims_ignores_blank_and_truncates_unicode() {
        let (store, root) = temp_store("add");
        let mut app = App::new(store, T0);
        app.add_text = "   \t  ".to_owned();
        app.add_task(T0);
        assert!(app.state.tasks.is_empty());
        assert_eq!(app.selected, None);
        assert!(!app.store.path.exists());

        app.add_text = "  Ship the core  ".to_owned();
        app.add_task(T0 + 5);
        assert_eq!(app.state.tasks.len(), 1);
        let first = &app.state.tasks[0];
        assert_eq!(first.id, 1);
        assert_eq!(first.title, "Ship the core");
        assert_eq!(first.created_at, T0 + 5);
        assert!(!first.done);
        assert_eq!(first.logged_secs, 0);
        assert_eq!(first.pomodoros, 0);
        assert_eq!(app.state.next_id, 2);
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.add_text, "");

        let input = format!("{}{}", "س".repeat(100), "🦀".repeat(100));
        assert_eq!(input.chars().count(), 200);
        app.add_text = format!("  {input}  ");
        app.add_task(T0 + 10);
        let expected: String = input.chars().take(120).collect();
        let task = app.state.tasks.iter().find(|t| t.id == 2).unwrap();
        assert_eq!(task.title, expected);
        assert_eq!(task.title.chars().count(), 120);
        assert_eq!(
            task.title.chars().collect::<Vec<_>>(),
            input.chars().take(120).collect::<Vec<_>>()
        );
        // Second add prepends and does not replace the existing selection.
        assert_eq!(app.state.tasks[0].id, 2);
        assert_eq!(app.selected, Some(1));
        cleanup(&root);
    }

    #[test]
    fn add_task_parses_tags_and_persists_them() {
        let (store, root) = temp_store("tags-add");
        let mut app = App::new(store, T0);
        app.add_text = "  Write   spec #Work #deep  ".to_owned();
        app.add_task(T0);
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].title, "Write spec");
        assert_eq!(
            app.state.tasks[0].tags,
            vec!["work".to_owned(), "deep".to_owned()]
        );
        assert_eq!(app.add_text, "");
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].title, "Write spec");
        assert_eq!(
            loaded.tasks[0].tags,
            vec!["work".to_owned(), "deep".to_owned()]
        );

        app.add_text = "Cap #One #two #three #four #five #six".to_owned();
        app.add_task(T0 + 1);
        let capped = app.state.tasks.iter().find(|t| t.title == "Cap").unwrap();
        assert_eq!(
            capped.tags,
            vec![
                "one".to_owned(),
                "two".to_owned(),
                "three".to_owned(),
                "four".to_owned(),
                "five".to_owned()
            ]
        );

        app.add_text = format!("Long #dup #DUP #{}", "a".repeat(30));
        app.add_task(T0 + 2);
        let long = app.state.tasks.iter().find(|t| t.title == "Long").unwrap();
        assert_eq!(long.tags, vec!["dup".to_owned(), "a".repeat(24)]);
        cleanup(&root);
    }

    #[test]
    fn task_estimate_token_is_parsed_edited_and_cleared() {
        let (store, root) = temp_store("estimate");
        let mut app = App::new(store, T0);
        app.add_text = "Study calculus #math t1.5h".to_owned();
        app.add_task(T0);
        assert_eq!(app.state.tasks[0].title, "Study calculus");
        assert_eq!(app.state.tasks[0].estimate_mins, Some(90));
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].estimate_mins, Some(90));

        let id = app.state.tasks[0].id;
        app.start_edit(id);
        assert_eq!(
            app.editing.as_ref().unwrap().text,
            "Study calculus #math t1.5h"
        );
        app.editing.as_mut().unwrap().text = "Study calculus #math t45m".to_owned();
        app.commit_edit(T0 + 1);
        assert_eq!(app.state.tasks[0].estimate_mins, Some(45));

        app.start_edit(id);
        app.editing.as_mut().unwrap().text = "Study calculus #math".to_owned();
        app.commit_edit(T0 + 2);
        assert_eq!(app.state.tasks[0].estimate_mins, None);
        cleanup(&root);
    }

    #[test]
    fn add_task_ignores_tag_only_input_without_saving_or_clearing_text() {
        let (store, root) = temp_store("tags-only");
        let mut app = App::new(store, T0);
        for input in ["#onlytag", "#a #b"] {
            app.add_text = input.to_owned();
            app.add_task(T0);
            assert!(app.state.tasks.is_empty());
            assert_eq!(app.selected, None);
            assert_eq!(app.add_text, input);
            assert!(!app.store.path.exists());
        }

        app.add_text = "Keep me".to_owned();
        app.add_task(T0);
        assert_eq!(app.selected, Some(1));
        std::fs::remove_file(&app.store.path).unwrap();
        for input in ["#onlytag", "#a #b"] {
            app.add_text = input.to_owned();
            app.add_task(T0 + 1);
            assert_eq!(app.state.tasks.len(), 1);
            assert_eq!(app.selected, Some(1));
            assert_eq!(app.add_text, input);
            assert!(!app.store.path.exists());
        }
        cleanup(&root);
    }

    #[test]
    fn toggle_done_guards_active_timer_and_adjusts_selection() {
        let (store, root) = temp_store("done");
        let mut app = App::new(store, T0);
        app.add_text = "First".to_owned();
        app.add_task(T0);
        app.add_text = "Second".to_owned();
        app.add_task(T0);
        assert_eq!(app.selected, Some(1));

        // Completing the selected task moves selection to the next open task.
        app.toggle_done(1, T0 + 10);
        assert!(app.state.tasks.iter().find(|t| t.id == 1).unwrap().done);
        assert_eq!(app.selected, Some(2));

        // Un-completing leaves it unselected.
        app.toggle_done(1, T0 + 20);
        assert!(!app.state.tasks.iter().find(|t| t.id == 1).unwrap().done);
        assert_eq!(app.selected, Some(2));

        // Completing every open task leaves no selection.
        app.toggle_done(1, T0 + 25);
        assert_eq!(app.selected, Some(2));
        app.toggle_done(2, T0 + 30);
        assert_eq!(app.selected, None);
        app.toggle_done(2, T0 + 40);
        app.select_task(2);
        assert_eq!(app.selected, Some(2));

        // Toggle-done is rejected while a timer is active.
        app.toggle_primary(T0 + 50);
        assert!(app.timer_active());
        app.toggle_done(2, T0 + 60);
        assert!(!app.state.tasks.iter().find(|t| t.id == 2).unwrap().done);
        cleanup(&root);
    }

    #[test]
    fn delete_active_task_stops_timer_without_logging() {
        let (mut app, root) = app_with_task("delete-active");
        let start = T0 + 100;
        app.toggle_primary(start);
        assert!(app.timer_active());
        app.delete_task(1, start + 500);
        assert!(app.state.tasks.is_empty());
        assert_eq!(app.selected, None);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.timer.phase, Phase::Focus);
        assert_eq!(app.state.timer.task_id, None);
        assert_eq!(app.state.timer.target_secs, POMODORO_WORK);
        assert!(app.state.day_log.is_empty());

        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert!(loaded.tasks.is_empty());
        assert_eq!(loaded.timer.status, Status::Idle);
        cleanup(&root);
    }

    #[test]
    fn delete_other_task_is_blocked_while_timer_runs() {
        let (store, root) = temp_store("delete-other");
        let mut app = App::new(store, T0);
        app.add_text = "Bound".to_owned();
        app.add_task(T0);
        app.add_text = "Other".to_owned();
        app.add_task(T0);
        assert_eq!(app.selected, Some(1));
        app.toggle_primary(T0 + 10);
        app.delete_task(2, T0 + 20);
        assert_eq!(app.state.tasks.len(), 2);
        assert!(app.timer_active());
        cleanup(&root);
    }

    #[test]
    fn delete_selected_task_selects_next_open_and_clears_edit() {
        let (store, root) = temp_store("delete-selected");
        let mut app = App::new(store, T0);
        app.add_text = "One".to_owned();
        app.add_task(T0);
        app.add_text = "Two".to_owned();
        app.add_task(T0);
        app.start_edit(1);
        assert!(app.editing.is_some());
        app.delete_task(1, T0 + 10);
        assert_eq!(app.selected, Some(2));
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].id, 2);
        app.delete_task(2, T0 + 20);
        assert_eq!(app.selected, None);
        cleanup(&root);
    }

    #[test]
    fn edit_commits_trims_reverts_empty_and_cancels() {
        let (mut app, root) = app_with_task("edit");
        app.start_edit(1);
        let editing = app.editing.as_ref().unwrap();
        assert_eq!(editing.task_id, 1);
        assert_eq!(editing.text, "Write the core");
        assert!(app.edit_focus_pending);

        app.editing.as_mut().unwrap().text = "  Sharpen title  ".to_owned();
        app.commit_edit(T0);
        assert!(app.editing.is_none());
        assert!(!app.edit_focus_pending);
        assert_eq!(app.state.tasks[0].title, "Sharpen title");
        assert_eq!(app.state.tasks[0].logged_secs, 0);

        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "   ".to_owned();
        app.commit_edit(T0);
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks[0].title, "Sharpen title");

        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Throw away".to_owned();
        app.cancel_edit();
        assert!(app.editing.is_none());
        assert!(!app.edit_focus_pending);
        assert_eq!(app.state.tasks[0].title, "Sharpen title");

        app.start_edit(999);
        assert!(app.editing.is_none());

        let long = "ب".repeat(150);
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = long.clone();
        app.commit_edit(T0);
        assert_eq!(app.state.tasks[0].title.chars().count(), 120);
        assert_eq!(
            app.state.tasks[0].title,
            long.chars().take(120).collect::<String>()
        );

        // Editing is blocked while a timer is active.
        app.toggle_primary(T0 + 100);
        app.start_edit(1);
        assert!(app.editing.is_none());
        cleanup(&root);
    }

    #[test]
    fn inline_edit_composes_tags_and_updates_title_and_tags_together() {
        let (store, root) = temp_store("tags-edit");
        let mut app = App::new(store, T0);
        app.add_text = "Write spec #Work #deep".to_owned();
        app.add_task(T0);
        assert_eq!(app.state.tasks[0].title, "Write spec");
        assert_eq!(
            app.state.tasks[0].tags,
            vec!["work".to_owned(), "deep".to_owned()]
        );

        app.start_edit(1);
        assert_eq!(app.editing.as_ref().unwrap().text, "Write spec #work #deep");
        std::fs::remove_file(&app.store.path).unwrap();
        app.commit_edit(T0 + 1);
        assert!(app.editing.is_none());
        assert!(!app.store.path.exists());

        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Renamed #deep #new".to_owned();
        app.commit_edit(T0 + 2);
        let task = app.state.tasks.iter().find(|t| t.id == 1).unwrap();
        assert_eq!(task.title, "Renamed");
        assert_eq!(task.tags, vec!["deep".to_owned(), "new".to_owned()]);
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].title, "Renamed");
        assert_eq!(
            loaded.tasks[0].tags,
            vec!["deep".to_owned(), "new".to_owned()]
        );

        // Removing a tag word removes only that tag.
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Renamed #new".to_owned();
        app.commit_edit(T0 + 3);
        let task = app.state.tasks.iter().find(|t| t.id == 1).unwrap();
        assert_eq!(task.title, "Renamed");
        assert_eq!(task.tags, vec!["new".to_owned()]);

        // A title without tags clears the tag list.
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Tagless".to_owned();
        app.commit_edit(T0 + 4);
        let task = app.state.tasks.iter().find(|t| t.id == 1).unwrap();
        assert_eq!(task.title, "Tagless");
        assert!(task.tags.is_empty());
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert!(loaded.tasks[0].tags.is_empty());

        // Tag-only edit closes and leaves title and tags untouched.
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Keep #work".to_owned();
        app.commit_edit(T0 + 5);
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "#only".to_owned();
        app.commit_edit(T0 + 6);
        assert!(app.editing.is_none());
        let task = app.state.tasks.iter().find(|t| t.id == 1).unwrap();
        assert_eq!(task.title, "Keep");
        assert_eq!(task.tags, vec!["work".to_owned()]);

        // Cancel leaves title and tags untouched.
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Discard #other".to_owned();
        app.cancel_edit();
        assert!(app.editing.is_none());
        let task = app.state.tasks.iter().find(|t| t.id == 1).unwrap();
        assert_eq!(task.title, "Keep");
        assert_eq!(task.tags, vec!["work".to_owned()]);
        cleanup(&root);
    }

    #[test]
    fn primary_without_selection_does_nothing() {
        let (store, root) = temp_store("no-selection");
        let mut app = App::new(store, T0);
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.timer.task_id, None);
        assert!(!app.store.path.exists());

        app.selected = Some(42);
        app.toggle_primary(T0 + 1);
        assert_eq!(app.state.timer.status, Status::Idle);
        cleanup(&root);
    }

    #[test]
    fn full_start_pause_resume_stop_logs_partial_and_saves() {
        let (mut app, root) = app_with_task("flow");
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Running);
        app.tick(T0 + 100);
        app.toggle_primary(T0 + 100);
        assert_eq!(app.state.timer.status, Status::Paused);
        assert_eq!(app.state.timer.elapsed_secs, 100);
        app.toggle_primary(T0 + 200);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.run_started_at, Some(T0 + 200));
        app.stop_timer(T0 + 250);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.tasks[0].logged_secs, 150);
        assert_eq!(app.state.tasks[0].pomodoros, 0);
        assert_eq!(
            app.state.day_log.get(&today_key(T0 + 250)).copied(),
            Some(150)
        );

        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].logged_secs, 150);
        assert_eq!(loaded.timer.status, Status::Idle);
        assert_eq!(app.selected, Some(1));
        cleanup(&root);
    }

    #[test]
    fn mode_changes_are_blocked_while_running() {
        let (mut app, root) = app_with_task("mode");
        app.toggle_primary(T0);
        app.set_mode(Mode::Flowtime);
        assert_eq!(app.state.settings.mode, Mode::Pomodoro);
        assert_eq!(app.state.timer.mode, Mode::Pomodoro);
        app.stop_timer(T0 + 5);
        app.set_mode(Mode::Countdown);
        assert_eq!(app.state.settings.mode, Mode::Countdown);
        assert_eq!(app.state.timer.mode, Mode::Countdown);
        app.step_countdown(1);
        assert_eq!(app.state.settings.countdown_secs, 1800);
        assert_eq!(app.state.timer.target_secs, 1800);
        cleanup(&root);
    }

    #[test]
    fn tick_catches_up_saves_and_sets_notice() {
        let (mut app, root) = app_with_task("tick");
        let start = T0;
        app.toggle_primary(start);
        assert!(app.store.path.exists());

        app.tick(start + 100);
        assert_eq!(app.state.timer.phase, Phase::Focus);
        assert!(app.notice.is_none());

        let end = start + POMODORO_WORK as i64 + 30;
        app.tick(end);
        assert_eq!(app.notice, Some(Notice::WorkFinished));
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.tasks[0].pomodoros, 1);
        assert_eq!(app.selected, Some(1));

        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.timer.phase, Phase::Break);
        assert_eq!(loaded.tasks[0].pomodoros, 1);
        cleanup(&root);
    }

    #[test]
    fn tick_clears_selection_when_bound_task_disappeared() {
        let (mut app, root) = app_with_task("missing");
        app.toggle_primary(T0);
        // Simulate a bound task vanishing from the list while the timer runs.
        app.state.tasks.clear();
        app.tick(T0 + POMODORO_WORK as i64);
        assert_eq!(app.selected, None);
        assert_eq!(app.state.timer.task_id, None);
        assert_eq!(app.notice, Some(Notice::WorkFinished));
        assert_eq!(app.state.day_log.values().sum::<u64>(), POMODORO_WORK);
        cleanup(&root);
    }

    #[test]
    fn theme_toggle_persists_across_reload() {
        let (mut app, root) = app_with_task("theme");
        assert_eq!(app.state.settings.theme, Theme::Light);
        app.toggle_theme();
        assert_eq!(app.state.settings.theme, Theme::Dark);
        let app2 = App::new(app.store.clone(), T0);
        assert_eq!(app2.state.settings.theme, Theme::Dark);
        assert_eq!(app2.state.tasks.len(), 1);
        cleanup(&root);
    }

    #[test]
    fn recovery_banner_is_set_from_corrupt_file() {
        let (store, root) = temp_store("recover");
        std::fs::write(&store.path, b"not json at all").unwrap();
        let app = App::new(store, T0);
        assert_eq!(app.banner.as_deref(), Some(RECOVERY_MESSAGE));
        assert!(app.state.tasks.is_empty());
        assert!(app.store.backup_path.exists());
        assert_eq!(app.selected, None);
        cleanup(&root);
    }

    #[test]
    fn save_error_keeps_state_usable_and_clears_on_next_success() {
        let (_store, root) = temp_store("save-error");
        let blocked = root.join("data");
        std::fs::write(&blocked, b"file, not a directory").unwrap();
        let store = Store::from_dir(blocked.clone());
        let mut app = App::new(store, T0);
        app.add_text = "One".to_owned();
        app.add_task(T0);
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.selected, Some(1));
        assert!(app.save_error.is_some());

        std::fs::remove_file(&blocked).unwrap();
        std::fs::create_dir_all(&blocked).unwrap();
        app.add_text = "Two".to_owned();
        app.add_task(T0 + 1);
        assert_eq!(app.state.tasks.len(), 2);
        assert_eq!(app.save_error, None);
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks.len(), 2);
        cleanup(&root);
    }

    #[test]
    fn manual_log_credits_task_day_and_session() {
        let (store, root) = temp_store("manual-log");
        let mut app = App::new(store, T0);
        app.add_text = "Study #math".to_owned();
        app.add_task(T0);
        app.start_log(1);
        app.editing.as_mut().unwrap().text = "1h30m".to_owned();
        app.commit_edit(T0 + 10);
        let task = &app.state.tasks[0];
        assert_eq!(task.logged_secs, 5400);
        assert_eq!(task.pomodoros, 0);
        assert_eq!(app.state.sessions.len(), 1);
        assert_eq!(app.state.sessions[0].secs, 5400);
        assert_eq!(app.state.sessions[0].tags, vec!["math".to_owned()]);
        assert_eq!(
            app.state
                .day_log
                .get(&crate::model::today_key(T0 + 10))
                .copied(),
            Some(5400)
        );
        // Invalid durations change nothing.
        app.start_log(1);
        app.editing.as_mut().unwrap().text = "soon".to_owned();
        app.commit_edit(T0 + 20);
        assert_eq!(app.state.tasks[0].logged_secs, 5400);
        assert_eq!(app.state.sessions.len(), 1);
        cleanup(&root);
    }

    #[test]
    fn undo_delete_restores_task_at_its_index_and_expires() {
        let (store, root) = temp_store("undo-delete");
        let mut app = App::new(store, T0);
        for title in ["One", "Two", "Three"] {
            app.add_text = title.to_owned();
            app.add_task(T0);
        }
        app.delete_task(2, T0 + 1);
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 1]
        );
        app.undo_last();
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 2, 1]
        );
        assert_eq!(app.selected, Some(2));
        // After the window passes, the snapshot is gone.
        app.delete_task(2, T0 + 2);
        app.tick(T0 + 13);
        assert!(app.undo.is_none());
        app.undo_last();
        assert_eq!(app.state.tasks.len(), 2);
        cleanup(&root);
    }

    #[test]
    fn move_task_swaps_with_open_neighbour_only() {
        let (store, root) = temp_store("move-task");
        let mut app = App::new(store, T0);
        for title in ["One", "Two", "Three"] {
            app.add_text = title.to_owned();
            app.add_task(T0);
        }
        app.state.tasks[1].done = true;
        // List starts newest-first: [3, 2(done), 1].
        app.selected = Some(1);
        app.move_task(-1);
        // One swaps with Three; the done task keeps its slot.
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        app.move_task(-1);
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        app.move_task(1);
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 2, 1]
        );
        cleanup(&root);
    }

    #[test]
    fn delete_task_does_not_touch_unrelated_task_time() {
        let (store, root) = temp_store("delete-unrelated");
        let mut app = App::new(store, T0);
        app.state.tasks.push(Task {
            id: 1,
            title: "Old".to_owned(),
            done: false,
            created_at: T0,
            logged_secs: 300,
            pomodoros: 2,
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
        app.state.tasks.push(Task {
            id: 2,
            title: "Keep".to_owned(),
            done: false,
            created_at: T0,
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
        app.state.next_id = 3;
        app.selected = Some(2);
        app.delete_task(1, T0 + 5);
        assert_eq!(app.selected, Some(2));
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].id, 2);
        cleanup(&root);
    }

    #[test]
    fn tab_cycle_matches_focus_order_and_filters_conditions() {
        let (mut app, root) = app_with_open_and_done("cycle");
        let mut seen = Vec::new();
        for _ in 0..11 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::Add,
                Focus::TodaySummary,
                Focus::Row,
                Focus::DoneFold,
                Focus::Mode,
                Focus::Primary,
                Focus::FocusView,
                Focus::MainNav,
                Focus::PlanNav,
                Focus::StatsNav,
                Focus::Settings
            ]
        );
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Add);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Settings);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::StatsNav);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::PlanNav);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::MainNav);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusView);

        app.focus = Focus::None;
        app.reveal_pending = true;
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Settings);
        assert!(app.reveal_pending);

        app.set_mode(Mode::Countdown);
        app.focus = Focus::None;
        let mut seen = Vec::new();
        for _ in 0..12 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::Add,
                Focus::TodaySummary,
                Focus::Row,
                Focus::DoneFold,
                Focus::Mode,
                Focus::Stepper,
                Focus::Primary,
                Focus::FocusView,
                Focus::MainNav,
                Focus::PlanNav,
                Focus::StatsNav,
                Focus::Settings
            ]
        );

        app.focus = Focus::Primary;
        key(&mut app, Key::Enter, T0 + 10);
        assert!(app.timer_active());
        app.focus = Focus::None;
        let mut seen = Vec::new();
        for _ in 0..11 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::Add,
                Focus::TodaySummary,
                Focus::Row,
                Focus::DoneFold,
                Focus::Primary,
                Focus::Secondary,
                Focus::FocusView,
                Focus::MainNav,
                Focus::PlanNav,
                Focus::StatsNav,
                Focus::Settings
            ]
        );
        cleanup(&root);
    }

    #[test]
    fn done_fold_and_row_are_skipped_without_matching_tasks() {
        let (store, root) = temp_store("cycle-empty");
        let mut app = App::new(store, T0);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Add);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::TodaySummary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Mode);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::TodaySummary);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Add);

        app.add_text = "One".to_owned();
        app.add_task(T0);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::TodaySummary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Row);
        assert_eq!(app.selected, Some(1));
        key(&mut app, Key::Enter, T0 + 5);
        assert!(app.state.tasks[0].done);
        assert_eq!(app.focus, Focus::DoneFold);

        assert!(!app.done_open);
        key(&mut app, Key::Enter, T0 + 6);
        assert!(app.done_open);
        key(&mut app, Key::Space, T0 + 7);
        assert!(!app.done_open);
        cleanup(&root);
    }

    #[test]
    fn focused_row_navigates_selects_edits_and_deletes() {
        let (mut app, root) = app_with_tasks("row-keys");
        app.focus = Focus::Row;
        assert_eq!(app.selected, Some(1));

        // Visible open order is [3, 2, 1]; arrows clamp at the ends.
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(2));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.selected, Some(2));

        // Enter toggles done on the selected row; selection moves to the next open task.
        key(&mut app, Key::Enter, T0 + 1);
        assert!(app.state.tasks.iter().find(|t| t.id == 2).unwrap().done);
        assert_eq!(app.selected, Some(3));
        assert_eq!(app.focus, Focus::Row);

        // E starts inline editing; typing keys belong to the field.
        key(&mut app, Key::E, T0 + 2);
        assert_eq!(app.focus, Focus::Row);
        assert_eq!(app.editing.as_ref().map(|e| e.task_id), Some(3));
        for key_code in [Key::T, Key::D, Key::E, Key::S, Key::Delete, Key::Enter] {
            assert!(
                press(&mut app, key_code, Modifiers::NONE, T0 + 3),
                "{key_code:?} should be left for the inline edit"
            );
        }
        assert!(app.editing.is_some());
        assert!(!app.state.tasks.iter().find(|t| t.id == 3).unwrap().done);
        assert_eq!(app.state.settings.theme, Theme::Light);
        assert_eq!(app.state.timer.status, Status::Idle);

        app.editing.as_mut().unwrap().text = "  Third renamed  ".to_owned();
        press_tab(&mut app, false);
        assert!(app.editing.is_none());
        assert_eq!(
            app.state.tasks.iter().find(|t| t.id == 3).unwrap().title,
            "Third renamed"
        );
        assert_eq!(app.focus, Focus::DoneFold);

        // Delete removes the selected open task and advances focus when Row disappears.
        app.focus = Focus::Row;
        app.selected = Some(3);
        key(&mut app, Key::Delete, T0 + 4);
        assert!(app.state.tasks.iter().all(|t| t.id != 3));
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.focus, Focus::Row);
        key(&mut app, Key::Delete, T0 + 5);
        assert!(app.state.tasks.iter().all(|t| t.id != 1));
        assert_eq!(app.selected, None);
        assert_eq!(app.focus, Focus::DoneFold);
        assert_eq!(app.state.tasks.len(), 1);
        cleanup(&root);
    }

    #[test]
    fn focused_console_controls_activate_with_keys() {
        let (mut app, root) = app_with_tasks("controls");
        app.focus = Focus::Mode;
        key(&mut app, Key::ArrowRight, T0);
        assert_eq!(app.state.timer.mode, Mode::Flowtime);
        key(&mut app, Key::ArrowRight, T0);
        assert_eq!(app.state.timer.mode, Mode::Countdown);
        key(&mut app, Key::Enter, T0);
        assert_eq!(app.state.timer.mode, Mode::Pomodoro);
        key(&mut app, Key::Space, T0);
        assert_eq!(app.state.timer.mode, Mode::Flowtime);
        key(&mut app, Key::ArrowLeft, T0);
        assert_eq!(app.state.timer.mode, Mode::Pomodoro);
        key(&mut app, Key::ArrowLeft, T0);
        assert_eq!(app.state.timer.mode, Mode::Countdown);

        app.focus = Focus::Stepper;
        key(&mut app, Key::ArrowRight, T0);
        assert_eq!(app.state.settings.countdown_secs, 1800);
        key(&mut app, Key::ArrowLeft, T0);
        assert_eq!(app.state.settings.countdown_secs, 1500);
        for _ in 0..10 {
            key(&mut app, Key::ArrowLeft, T0);
        }
        assert_eq!(app.state.settings.countdown_secs, COUNTDOWN_MIN);
        for _ in 0..50 {
            key(&mut app, Key::ArrowRight, T0);
        }
        assert_eq!(app.state.settings.countdown_secs, COUNTDOWN_MAX);

        app.focus = Focus::Primary;
        key(&mut app, Key::Enter, T0 + 10);
        assert_eq!(app.state.timer.status, Status::Running);
        key(&mut app, Key::Enter, T0 + 20);
        assert_eq!(app.state.timer.status, Status::Paused);
        key(&mut app, Key::Space, T0 + 30);
        assert_eq!(app.state.timer.status, Status::Running);

        app.focus = Focus::Mode;
        let mode = app.state.timer.mode;
        assert!(press(&mut app, Key::ArrowLeft, Modifiers::NONE, T0 + 31));
        assert_eq!(app.focus, Focus::Primary);
        assert_eq!(app.state.timer.mode, mode);

        // Stepper is not in the cycle while active, so focus normalizes forward.
        app.focus = Focus::Stepper;
        assert!(press(&mut app, Key::ArrowLeft, Modifiers::NONE, T0 + 32));
        assert_eq!(app.focus, Focus::Primary);
        assert_eq!(app.state.settings.countdown_secs, COUNTDOWN_MAX);

        app.focus = Focus::Primary;
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Secondary);
        key(&mut app, Key::Enter, T0 + 100);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::Primary);
        assert!(
            app.state
                .tasks
                .iter()
                .find(|t| t.id == 1)
                .unwrap()
                .logged_secs
                > 0
        );

        app.focus = Focus::Settings;
        key(&mut app, Key::Enter, T0 + 110);
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);
        key(&mut app, Key::Escape, T0 + 111);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::Settings);
        key(&mut app, Key::Escape, T0 + 112);
        assert_eq!(app.focus, Focus::None);
        cleanup(&root);
    }

    #[test]
    fn global_shortcuts_work_from_neutral_focus_only_when_applicable() {
        let (mut app, root) = app_with_tasks("global-keys");
        key(&mut app, Key::A, T0);
        assert_eq!(app.focus, Focus::Add);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::TodaySummary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Row);
        key(&mut app, Key::Escape, T0);
        assert_eq!(app.focus, Focus::None);
        assert_eq!(app.selected, Some(1));

        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(2));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.selected, Some(2));

        key(&mut app, Key::E, T0);
        assert_eq!(app.focus, Focus::Row);
        assert_eq!(app.editing.as_ref().map(|e| e.task_id), Some(2));
        app.editing.as_mut().unwrap().text = "Second edited".to_owned();
        assert!(press(&mut app, Key::Enter, Modifiers::NONE, T0));
        assert!(app.editing.is_some());
        press_tab(&mut app, false);
        assert!(app.editing.is_none());
        assert_eq!(
            app.state.tasks.iter().find(|t| t.id == 2).unwrap().title,
            "Second edited"
        );
        assert_eq!(app.focus, Focus::Mode);

        key(&mut app, Key::Escape, T0);
        assert_eq!(app.focus, Focus::None);
        key(&mut app, Key::D, T0);
        assert!(app.state.tasks.iter().find(|t| t.id == 2).unwrap().done);
        assert_eq!(app.selected, Some(3));

        key(&mut app, Key::Enter, T0 + 10);
        assert_eq!(app.state.timer.status, Status::Running);
        key(&mut app, Key::Space, T0 + 20);
        assert_eq!(app.state.timer.status, Status::Paused);
        key(&mut app, Key::Space, T0 + 30);
        assert_eq!(app.state.timer.status, Status::Running);

        key(&mut app, Key::ArrowDown, T0 + 31);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::Num1, T0 + 31);
        assert_eq!(app.state.timer.mode, Mode::Pomodoro);
        let theme = app.state.settings.theme;
        key(&mut app, Key::T, T0 + 31);
        assert_ne!(app.state.settings.theme, theme);
        key(&mut app, Key::D, T0 + 32);
        assert!(!app.state.tasks.iter().find(|t| t.id == 3).unwrap().done);
        key(&mut app, Key::E, T0 + 32);
        assert!(app.editing.is_none());
        key(&mut app, Key::S, T0 + 60);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(
            app.state
                .tasks
                .iter()
                .find(|t| t.id == 3)
                .unwrap()
                .logged_secs,
            40
        );

        key(&mut app, Key::Delete, T0 + 61);
        assert_eq!(app.state.tasks.len(), 2);
        assert_eq!(app.selected, Some(1));
        key(&mut app, Key::Num3, T0 + 62);
        assert_eq!(app.state.timer.mode, Mode::Countdown);
        key(&mut app, Key::Num2, T0 + 63);
        assert_eq!(app.state.timer.mode, Mode::Flowtime);
        key(&mut app, Key::B, T0 + 64);
        assert_eq!(app.state.timer.status, Status::Idle);
        cleanup(&root);
    }

    #[test]
    fn global_keys_require_exact_modifiers() {
        let (mut app, root) = app_with_tasks("modifiers");
        assert!(press(&mut app, Key::D, Modifiers::ALT, T0));
        assert!(app.state.tasks.iter().all(|t| !t.done));
        assert!(press(&mut app, Key::A, Modifiers::SHIFT, T0));
        assert_eq!(app.focus, Focus::None);
        assert!(press(&mut app, Key::Delete, Modifiers::CTRL, T0));
        assert_eq!(app.state.tasks.len(), 3);
        key(&mut app, Key::A, T0);
        assert_eq!(app.focus, Focus::Add);
        cleanup(&root);
    }

    #[test]
    fn undo_accepts_winit_linux_ctrl_and_command_modifiers() {
        let (mut app, root) = app_with_tasks("winit-modifiers");
        let id = app.state.tasks[0].id;
        app.delete_task(id, T0);
        assert_eq!(app.state.tasks.len(), 2);
        let winit_ctrl = Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        assert!(!press(&mut app, Key::Z, winit_ctrl, T0 + 1));
        assert_eq!(app.state.tasks.len(), 3);
        assert!(app.state.tasks.iter().any(|t| t.id == id));
        cleanup(&root);
    }

    #[test]
    fn global_b_takes_due_flowtime_break_and_s_skips_break() {
        let (store, root) = temp_store("flow-break");
        let mut app = App::new(store, T0);
        app.add_text = "Deep work".to_owned();
        app.add_task(T0);
        app.set_mode(Mode::Flowtime);
        key(&mut app, Key::Enter, T0 + 5);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.task_id, Some(1));
        key(&mut app, Key::B, T0 + 5 + FLOW_BREAK_CUE as i64 - 1);
        assert_eq!(app.state.timer.phase, Phase::Focus);
        assert_eq!(app.state.timer.status, Status::Running);
        key(&mut app, Key::B, T0 + 5 + FLOW_BREAK_CUE as i64);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.target_secs, FLOW_BREAK);
        assert_eq!(app.state.tasks[0].logged_secs, FLOW_BREAK_CUE);
        key(&mut app, Key::S, T0 + 5 + FLOW_BREAK_CUE as i64 + 10);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.timer.phase, Phase::Focus);
        assert_eq!(app.state.tasks[0].logged_secs, FLOW_BREAK_CUE);
        cleanup(&root);
    }

    #[test]
    fn delete_bound_active_task_from_neutral_focus_stops_timer() {
        let (mut app, root) = app_with_tasks("delete-active-key");
        key(&mut app, Key::Enter, T0 + 10);
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.state.timer.task_id, Some(1));
        key(&mut app, Key::Delete, T0 + 50);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.timer.task_id, None);
        assert!(app.state.tasks.iter().all(|t| t.id != 1));
        assert_eq!(app.selected, Some(3));
        assert_eq!(app.focus, Focus::None);
        assert!(app.state.tasks.iter().all(|t| t.logged_secs == 0));
        cleanup(&root);
    }

    #[test]
    fn text_field_focus_leaves_typing_keys_to_the_field() {
        let (mut app, root) = app_with_tasks("typing");
        key(&mut app, Key::A, T0);
        assert_eq!(app.focus, Focus::Add);
        for key_code in [
            Key::T,
            Key::D,
            Key::E,
            Key::S,
            Key::B,
            Key::Num1,
            Key::Enter,
            Key::Escape,
            Key::Delete,
            Key::Space,
        ] {
            assert!(
                press(&mut app, key_code, Modifiers::NONE, T0),
                "{key_code:?} should be left to the add field"
            );
            assert_eq!(app.focus, Focus::Add);
        }
        assert_eq!(app.state.settings.theme, Theme::Light);
        assert!(app.state.tasks.iter().all(|t| !t.done));
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.tasks.len(), 3);

        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Settings);
        cleanup(&root);
    }

    #[test]
    fn shortcut_opening_text_field_drops_its_text_event() {
        let (mut app, root) = app_with_tasks("text-event");
        let ctx = Context::default();
        let input = egui::RawInput {
            events: vec![
                Event::Key {
                    key: Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                },
                Event::Text("a".to_owned()),
            ],
            ..Default::default()
        };
        let output = ctx.run_pass(input, |ctx| {
            app.handle_keys(ctx, T0);
            let text_events = ctx.input(|i| {
                i.events
                    .iter()
                    .filter(|event| matches!(event, Event::Text(_)))
                    .count()
            });
            assert_eq!(text_events, 0);
        });
        output.drop_without_applying_deltas();
        assert_eq!(app.focus, Focus::Add);
        cleanup(&root);
    }

    #[test]
    fn pointer_click_clears_focus_and_reveal() {
        let (mut app, root) = app_with_task("click-clear");
        app.focus = Focus::Row;
        app.reveal_pending = true;
        let ctx = Context::default();
        let pos = egui::pos2(10.0, 10.0);
        let button = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let input = egui::RawInput {
            events: vec![button(true), button(false)],
            ..Default::default()
        };
        let output = ctx.run_pass(input, |ctx| {
            app.handle_keys(ctx, T0);
        });
        output.drop_without_applying_deltas();
        assert_eq!(app.focus, Focus::None);
        assert!(!app.reveal_pending);
        cleanup(&root);
    }

    #[test]
    fn apply_focus_drives_egui_focus_for_add_and_clears_otherwise() {
        let (mut app, root) = app_with_task("apply-focus");
        let ctx = Context::default();
        app.focus = Focus::Add;
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.apply_focus(ctx);
            assert_eq!(ctx.memory(|m| m.focused()), Some(quick_add_id()));
        });
        output.drop_without_applying_deltas();
        app.focus = Focus::Row;
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.apply_focus(ctx);
            assert_eq!(ctx.memory(|m| m.focused()), None);
        });
        output.drop_without_applying_deltas();
        app.search_open = true;
        app.focus = Focus::Search;
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.apply_focus(ctx);
            assert_eq!(ctx.memory(|m| m.focused()), Some(search_id()));
        });
        output.drop_without_applying_deltas();
        app.search_open = false;
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.apply_focus(ctx);
            assert_eq!(ctx.memory(|m| m.focused()), None);
        });
        output.drop_without_applying_deltas();
        app.editing = Some(Edit {
            task_id: 1,
            text: "Write the core".to_owned(),
            kind: EditKind::Title,
        });
        let inline_id = egui::Id::unique(("ammolite_inline_edit", 1u64));
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.memory_mut(|m| m.request_focus(inline_id));
            app.apply_focus(ctx);
            assert_eq!(ctx.memory(|m| m.focused()), Some(inline_id));
        });
        output.drop_without_applying_deltas();
        cleanup(&root);
    }

    #[test]
    fn starting_while_editing_commits_title_before_timer_binds() {
        let (mut app, root) = app_with_task("start-edit");
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "  Renamed before start  ".to_owned();
        app.toggle_primary(T0 + 5);
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks[0].title, "Renamed before start");
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.task_id, Some(1));
        let loaded = match app.store.load() {
            LoadOutcome::Loaded(state) => state,
            other => panic!("expected Loaded, got {other:?}"),
        };
        assert_eq!(loaded.tasks[0].title, "Renamed before start");
        cleanup(&root);
    }

    #[test]
    fn next_user_action_clears_stale_notice() {
        let (mut app, root) = app_with_tasks("notice-clear");
        app.add_text = "Fourth".to_owned();
        app.add_task(T0);
        assert_eq!(app.state.tasks[0].title, "Fourth");

        app.notice = Some(Notice::CountdownFinished);
        app.toggle_theme();
        assert_eq!(app.notice, None);

        app.notice = Some(Notice::CountdownFinished);
        app.select_task(1);
        assert_eq!(app.notice, None);

        app.notice = Some(Notice::CountdownFinished);
        app.start_edit(1);
        assert_eq!(app.notice, None);
        app.notice = Some(Notice::WorkFinished);
        app.editing.as_mut().unwrap().text = "First renamed".to_owned();
        app.commit_edit(T0);
        assert_eq!(app.notice, None);
        assert_eq!(
            app.state.tasks.iter().find(|t| t.id == 1).unwrap().title,
            "First renamed"
        );

        app.notice = Some(Notice::CountdownFinished);
        app.toggle_done(2, T0);
        assert_eq!(app.notice, None);

        app.notice = Some(Notice::CountdownFinished);
        app.delete_task(4, T0);
        assert_eq!(app.notice, None);

        app.notice = Some(Notice::CountdownFinished);
        app.move_selection(-1);
        assert_eq!(app.notice, None);

        app.done_selected = Some(2);
        app.notice = Some(Notice::CountdownFinished);
        app.move_done_selection(1);
        assert_eq!(app.notice, None);

        app.add_text = "Fifth".to_owned();
        app.notice = Some(Notice::CountdownFinished);
        app.add_task(T0);
        assert_eq!(app.notice, None);
        cleanup(&root);
    }

    #[test]
    fn done_rows_are_keyboard_reachable_restorable_and_deletable() {
        let (mut app, root) = app_with_tasks("done-keys");
        app.toggle_done(2, T0);
        app.toggle_done(1, T0);
        assert_eq!(app.selected, Some(3));
        assert_eq!(app.done_selected, None);

        app.focus = Focus::DoneFold;
        app.done_open = true;
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::DoneRow);
        assert_eq!(app.done_selected, Some(2));

        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.done_selected, Some(1));
        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.done_selected, Some(1));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.done_selected, Some(2));
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.done_selected, Some(2));

        key(&mut app, Key::Delete, T0 + 1);
        assert!(app.state.tasks.iter().all(|t| t.id != 2));
        assert_eq!(app.focus, Focus::DoneRow);
        assert_eq!(app.done_selected, Some(1));

        key(&mut app, Key::Enter, T0 + 2);
        assert!(!app.state.tasks.iter().find(|t| t.id == 1).unwrap().done);
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.focus, Focus::Row);
        assert_eq!(app.done_selected, None);

        app.toggle_done(1, T0 + 3);
        app.done_open = true;
        app.focus = Focus::DoneRow;
        app.done_selected = Some(1);
        key(&mut app, Key::Space, T0 + 4);
        assert!(!app.state.tasks.iter().find(|t| t.id == 1).unwrap().done);
        assert_eq!(app.selected, Some(1));
        assert_eq!(app.focus, Focus::Row);

        app.toggle_done(1, T0 + 5);
        app.focus = Focus::DoneRow;
        app.done_selected = Some(1);
        key(&mut app, Key::Delete, T0 + 6);
        assert!(app.state.tasks.iter().all(|t| t.id != 1));
        assert_eq!(app.focus, Focus::Mode);

        app.add_text = "Later open".to_owned();
        app.add_task(T0 + 7);
        app.toggle_done(3, T0 + 7);
        app.done_open = true;
        app.focus = Focus::DoneFold;
        app.toggle_primary(T0 + 8);
        assert!(app.timer_active());
        assert_eq!(app.selected, Some(4));
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Primary);
        cleanup(&root);
    }

    #[test]
    fn settings_cycle_and_escape_return_focus_to_settings_button() {
        let (mut app, root) = app_with_task("settings-cycle");
        app.open_settings(T0);
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);

        let mut seen = Vec::new();
        for _ in 0..23 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::SettingsTheme,
                Focus::SettingsScale,
                Focus::SettingsFont,
                Focus::SettingsTimerDesign,
                Focus::SettingsMotion,
                Focus::SettingsGoal,
                Focus::SettingsWork,
                Focus::SettingsShortBreak,
                Focus::SettingsLongBreak,
                Focus::SettingsCycle,
                Focus::SettingsAutoBreaks,
                Focus::SettingsAutoFocus,
                Focus::SettingsSound,
                Focus::SettingsNotifications,
                Focus::SettingsIdle,
                Focus::SettingsCloseToTray,
                Focus::SettingsAutostart,
                Focus::SettingsAutoUpdate,
                Focus::SettingsCheckNow,
                Focus::SettingsCopy,
                Focus::SettingsExport,
                Focus::SettingsImport,
                Focus::SettingsBack
            ]
        );
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::SettingsImport);

        app.focus = Focus::None;
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::SettingsBack);
        key(&mut app, Key::Escape, T0 + 1);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::Settings);
        cleanup(&root);
    }

    #[test]
    fn settings_cycle_adds_restart_only_when_update_ready() {
        let (mut app, root) = app_with_task("settings-update-cycle");
        app.open_settings(T0);
        let cycle = app.focus_cycle(T0);
        let position = |focus| cycle.iter().position(|item| *item == focus).unwrap();
        assert_eq!(
            position(Focus::SettingsAutoUpdate) + 1,
            position(Focus::SettingsCheckNow)
        );
        assert_eq!(
            position(Focus::SettingsCheckNow) + 1,
            position(Focus::SettingsCopy)
        );
        assert!(!cycle.contains(&Focus::SettingsRestartNow));

        app.update = crate::update::UpdateState::Ready {
            version: "9.9.9".to_owned(),
            path: root.join("staged"),
        };
        let cycle = app.focus_cycle(T0);
        let position = |focus| cycle.iter().position(|item| *item == focus).unwrap();
        assert_eq!(
            position(Focus::SettingsCheckNow) + 1,
            position(Focus::SettingsRestartNow)
        );
        assert_eq!(
            position(Focus::SettingsRestartNow) + 1,
            position(Focus::SettingsCopy)
        );

        app.focus = Focus::SettingsCheckNow;
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::SettingsRestartNow);
        app.update = crate::update::UpdateState::Error("Network unavailable.".to_owned());
        app.normalize_focus(T0);
        assert_eq!(app.focus, Focus::SettingsCopy);
        cleanup(&root);
    }

    #[test]
    fn settings_keys_select_toggle_copy_and_persist() {
        let (mut app, root) = app_with_task("settings-keys");
        app.open_settings(T0);

        app.focus = Focus::SettingsTheme;
        key(&mut app, Key::Enter, T0);
        assert!(app.theme_picker.open);
        assert_eq!(app.theme_picker.highlight, Some(Theme::Light));
        assert_eq!(app.theme_picker.filter, ThemeFilter::All);
        key(&mut app, Key::ArrowDown, T0);
        assert_eq!(app.theme_picker.highlight, Some(Theme::Dark));
        key(&mut app, Key::Enter, T0);
        assert_eq!(app.state.settings.theme, Theme::Dark);
        assert!(app.theme_picker.open);
        press_tab(&mut app, false);
        assert_eq!(app.theme_picker.filter, ThemeFilter::Light);
        app.theme_picker.query = "tokyo".to_owned();
        app.theme_picker.sync_highlight(app.state.settings.theme);
        key(&mut app, Key::ArrowDown, T0);
        key(&mut app, Key::ArrowUp, T0);
        assert_eq!(app.theme_picker.highlight, Some(Theme::TokyoNightDay));
        key(&mut app, Key::Enter, T0);
        assert_eq!(app.state.settings.theme, Theme::TokyoNightDay);
        key(&mut app, Key::Escape, T0);
        assert!(!app.theme_picker.open);
        assert_eq!(app.focus, Focus::SettingsTheme);

        app.focus = Focus::SettingsMotion;
        key(&mut app, Key::ArrowRight, T0);
        assert!(app.state.settings.reduced_motion);
        key(&mut app, Key::ArrowLeft, T0);
        assert!(!app.state.settings.reduced_motion);
        key(&mut app, Key::Enter, T0);
        assert!(app.state.settings.reduced_motion);
        key(&mut app, Key::Space, T0);
        assert!(!app.state.settings.reduced_motion);
        assert!(matches!(app.store.load(), LoadOutcome::Loaded(ref s) if s == &app.state));

        app.focus = Focus::SettingsCopy;
        key(&mut app, Key::Enter, T0 + 10);
        assert_eq!(app.save_path(), app.store.dir.display().to_string());
        assert_eq!(app.copied_until, Some(T0 + 12));
        assert!(app.copy_feedback(T0 + 10));
        assert!(app.copy_feedback(T0 + 11));
        assert!(!app.copy_feedback(T0 + 12));

        app.focus = Focus::SettingsBack;
        key(&mut app, Key::Space, T0 + 20);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::Settings);

        app.focus = Focus::Settings;
        key(&mut app, Key::Enter, T0 + 21);
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);
        cleanup(&root);
    }

    #[test]
    fn second_launch_activation_drains_once() {
        let (mut app, root) = app_with_task("instance-activation");
        let (tx, rx) = std::sync::mpsc::channel();
        app.attach_instance_listener(rx);
        assert!(!app.take_activation());
        tx.send(()).unwrap();
        tx.send(()).unwrap();
        assert!(app.take_activation());
        assert!(!app.take_activation());
        cleanup(&root);
    }

    #[test]
    fn pomodoro_and_system_settings_step_toggle_and_persist() {
        let (mut app, root) = app_with_task("pomodoro-settings");
        app.open_settings(T0);
        assert_eq!(app.state.timer.target_secs, 1500);

        app.focus = Focus::SettingsWork;
        key(&mut app, Key::ArrowRight, T0 + 1);
        assert_eq!(app.state.settings.pomodoro_work_mins, 30);
        assert_eq!(app.state.timer.target_secs, 1800);
        key(&mut app, Key::ArrowLeft, T0 + 2);
        assert_eq!(app.state.settings.pomodoro_work_mins, 25);
        assert_eq!(app.state.timer.target_secs, 1500);

        app.focus = Focus::SettingsShortBreak;
        key(&mut app, Key::ArrowRight, T0 + 3);
        assert_eq!(app.state.settings.pomodoro_short_break_mins, 6);
        app.focus = Focus::SettingsLongBreak;
        key(&mut app, Key::ArrowRight, T0 + 4);
        assert_eq!(app.state.settings.pomodoro_long_break_mins, 20);
        app.focus = Focus::SettingsCycle;
        key(&mut app, Key::ArrowRight, T0 + 5);
        assert_eq!(app.state.settings.pomodoro_cycle, 5);
        app.state.timer.cycle_done = 4;
        for _ in 0..40 {
            app.step_pomodoro(PomodoroSetting::Work, -1);
        }
        assert_eq!(app.state.settings.pomodoro_work_mins, 5);
        assert_eq!(app.state.timer.target_secs, 300);
        assert_eq!(app.state.settings.pomodoro_short_break_mins, 6);
        for _ in 0..100 {
            app.step_pomodoro(PomodoroSetting::ShortBreak, 1);
        }
        assert_eq!(app.state.settings.pomodoro_short_break_mins, 60);
        for _ in 0..40 {
            app.step_pomodoro(PomodoroSetting::LongBreak, -1);
        }
        assert_eq!(app.state.settings.pomodoro_long_break_mins, 5);
        for _ in 0..40 {
            app.step_pomodoro(PomodoroSetting::Cycle, -1);
        }
        assert_eq!(app.state.settings.pomodoro_cycle, 1);
        assert!(app.state.timer.cycle_done <= 1);

        app.focus = Focus::SettingsAutoBreaks;
        key(&mut app, Key::Space, T0 + 6);
        assert!(!app.state.settings.auto_start_breaks);
        key(&mut app, Key::Enter, T0 + 7);
        assert!(app.state.settings.auto_start_breaks);
        app.focus = Focus::SettingsAutoFocus;
        key(&mut app, Key::ArrowLeft, T0 + 8);
        assert!(app.state.settings.auto_start_focus);
        key(&mut app, Key::ArrowRight, T0 + 9);
        assert!(!app.state.settings.auto_start_focus);
        app.focus = Focus::SettingsCloseToTray;
        key(&mut app, Key::Space, T0 + 10);
        assert!(!app.state.settings.close_to_tray);
        key(&mut app, Key::Space, T0 + 11);
        assert!(app.state.settings.close_to_tray);
        app.focus = Focus::SettingsAutoUpdate;
        key(&mut app, Key::ArrowRight, T0 + 12);
        assert!(!app.state.settings.auto_check_updates);
        key(&mut app, Key::ArrowLeft, T0 + 13);
        assert!(app.state.settings.auto_check_updates);
        key(&mut app, Key::Space, T0 + 14);
        assert!(!app.state.settings.auto_check_updates);
        key(&mut app, Key::Space, T0 + 15);
        assert!(app.state.settings.auto_check_updates);
        assert!(matches!(app.store.load(), LoadOutcome::Loaded(ref s) if s == &app.state));
        cleanup(&root);
    }

    #[test]
    fn task_details_key_edits_notes_and_checklist_and_locks_while_timer_runs() {
        let (mut app, root) = app_with_tasks("task-details");
        let id = app.state.tasks[0].id;
        app.selected = Some(id);
        app.focus = Focus::Row;
        key(&mut app, Key::N, T0);
        assert_eq!(app.view, View::TaskDetails);
        assert_eq!(app.focus, Focus::DetailsBack);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::DetailsNotes);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::DetailsNewItem);
        key(&mut app, Key::Enter, T0 + 1);
        assert_eq!(app.focus, Focus::DetailsNewItem);

        assert!(app.set_task_notes(id, "Line one\nLine two".into()));
        assert!(!app.set_task_notes(id, "Line one\nLine two".into()));
        assert!(app.add_checklist_item(id, "  first  "));
        assert!(app.add_checklist_item(id, "second"));
        assert!(!app.add_checklist_item(id, "   "));
        assert!(app.toggle_checklist_item(id, 0));
        assert!(app.remove_checklist_item(id, 1));
        let task = app.state.tasks.iter().find(|task| task.id == id).unwrap();
        assert_eq!(task.notes, "Line one\nLine two");
        assert_eq!(task.checklist.len(), 1);
        assert_eq!(task.checklist[0].text, "first");
        assert!(task.checklist[0].done);

        let long = "x".repeat(150);
        assert!(app.add_checklist_item(id, &long));
        let task = app.state.tasks.iter().find(|task| task.id == id).unwrap();
        assert_eq!(
            task.checklist.last().unwrap().text.chars().count(),
            crate::tags::MAX_CHECKLIST_ITEM_CHARS
        );
        let count = task.checklist.len();
        for index in 0..30 {
            app.add_checklist_item(id, &format!("item {index}"));
        }
        let task = app.state.tasks.iter().find(|task| task.id == id).unwrap();
        assert!(task.checklist.len() <= crate::tags::MAX_CHECKLIST_ITEMS);
        assert!(task.checklist.len() >= count);

        key(&mut app, Key::Escape, T0 + 2);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::Row);
        assert_eq!(app.selected, Some(id));
        key(&mut app, Key::N, T0 + 3);
        app.toggle_primary(T0 + 4);
        assert!(app.timer_active());
        let before = app.state.tasks.clone();
        assert!(!app.set_task_notes(id, "changed".into()));
        assert!(!app.add_checklist_item(id, "new"));
        assert!(!app.toggle_checklist_item(id, 0));
        assert!(!app.remove_checklist_item(id, 0));
        assert_eq!(app.state.tasks, before);
        cleanup(&root);
    }

    #[test]
    fn daily_goal_presets_steps_and_clamps_in_persisted_state() {
        let (mut app, root) = app_with_task("daily-goal");
        app.open_settings(T0);
        app.set_daily_goal(120);
        assert_eq!(app.state.settings.daily_goal_mins, 120);
        app.focus = Focus::SettingsGoal;
        key(&mut app, Key::ArrowRight, T0 + 1);
        assert_eq!(app.state.settings.daily_goal_mins, 150);
        key(&mut app, Key::ArrowLeft, T0 + 2);
        key(&mut app, Key::ArrowLeft, T0 + 3);
        assert_eq!(app.state.settings.daily_goal_mins, 90);
        key(&mut app, Key::Enter, T0 + 4);
        assert_eq!(app.state.settings.daily_goal_mins, 120);
        app.set_daily_goal(9999);
        assert_eq!(app.state.settings.daily_goal_mins, 720);
        app.set_daily_goal(0);
        assert_eq!(app.state.settings.daily_goal_mins, 0);
        assert!(matches!(app.store.load(), LoadOutcome::Loaded(ref s) if s == &app.state));
        cleanup(&root);
    }

    #[test]
    fn export_then_import_replaces_data_and_backs_up_current() {
        let (mut app, root) = app_with_task("export-import");
        app.open_settings(T0);

        // Export the one-task state, then change the live data.
        let export_path = root.join("my-export.json");
        app.export_to(&export_path, T0);
        assert!(matches!(app.transfer_status, Some(TransferStatus::Ok(_))));
        app.add_text = "Second task".to_owned();
        app.add_task(T0 + 1);
        assert_eq!(app.state.tasks.len(), 2);

        // Preparing holds the import for confirmation, focused on Cancel,
        // and Escape backs out without touching the data.
        app.prepare_import(export_path.clone());
        let pending = app.pending_import.as_ref().expect("pending import");
        assert_eq!(pending.summary.tasks, 1);
        assert_eq!(app.focus, Focus::SettingsImportCancel);
        key(&mut app, Key::Escape, T0 + 2);
        assert!(app.pending_import.is_none());
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.state.tasks.len(), 2);

        // Confirming replaces the data, persists it, and leaves a backup
        // of the two-task state in the save folder.
        app.prepare_import(export_path);
        app.focus = Focus::SettingsImportConfirm;
        key(&mut app, Key::Enter, T0 + 3);
        assert!(app.pending_import.is_none());
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].title, "Write the core");
        assert_eq!(app.selected, Some(app.state.tasks[0].id));
        assert_eq!(app.focus, Focus::SettingsImport);
        match &app.transfer_status {
            Some(TransferStatus::Ok(text)) => {
                assert!(text.contains("Imported 1 task and 0 sessions"), "{text}");
                assert!(text.contains("state-before-import-"), "{text}");
            }
            other => panic!("expected Ok status, got {other:?}"),
        }
        assert!(matches!(app.store.load(), LoadOutcome::Loaded(ref s) if s == &app.state));
        let backups: Vec<PathBuf> = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("state-before-import-"))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        let backup = transfer::read_import(&backups[0]).unwrap();
        assert_eq!(backup.summary.tasks, 2);
        cleanup(&root);
    }

    #[test]
    fn import_is_blocked_while_timer_runs_and_invalid_files_change_nothing() {
        let (mut app, root) = app_with_task("import-blocked");
        let export_path = root.join("export.json");
        app.export_to(&export_path, T0);

        app.toggle_primary(T0);
        assert!(app.timer_active());
        app.prepare_import(export_path);
        assert!(app.pending_import.is_none());
        assert!(matches!(
            app.transfer_status,
            Some(TransferStatus::Err(ref text)) if text.contains("Stop the timer")
        ));
        app.stop_timer(T0 + 60);

        let bad_path = root.join("bad.json");
        std::fs::write(&bad_path, b"{\"nope\": true}").unwrap();
        app.prepare_import(bad_path);
        assert!(app.pending_import.is_none());
        assert!(matches!(app.transfer_status, Some(TransferStatus::Err(_))));
        assert_eq!(app.state.tasks.len(), 1);

        // Exporting over the live save file is refused and leaves it intact.
        let before = std::fs::read(&app.store.path).unwrap();
        app.export_to(&app.store.path.clone(), T0 + 120);
        assert!(matches!(
            app.transfer_status,
            Some(TransferStatus::Err(ref text)) if text.contains("state.json")
        ));
        assert_eq!(std::fs::read(&app.store.path).unwrap(), before);
        cleanup(&root);
    }

    #[test]
    fn theme_picker_state_moves_wraps_filters_and_syncs_highlight() {
        let (mut app, root) = app_with_task("picker-state");
        let ctx = Context::default();
        app.set_theme(Theme::TokyoNightDay);
        app.open_theme_picker(&ctx);
        assert!(app.theme_picker.open);
        assert!(app.theme_picker.query.is_empty());
        assert_eq!(app.theme_picker.filter, ThemeFilter::All);
        assert_eq!(app.theme_picker.highlight, Some(Theme::TokyoNightDay));
        assert!(app.theme_picker.search_focus_pending);
        assert!(app.theme_picker.scroll_to_highlight);

        app.move_theme_highlight(1);
        assert_eq!(app.theme_picker.highlight, Some(Theme::KanagawaLotus));
        app.move_theme_highlight(-1);
        assert_eq!(app.theme_picker.highlight, Some(Theme::TokyoNightDay));
        app.theme_picker.highlight = Some(Theme::Light);
        app.move_theme_highlight(-1);
        assert_eq!(app.theme_picker.highlight, Some(Theme::HighContrastLight));
        app.move_theme_highlight(1);
        assert_eq!(app.theme_picker.highlight, Some(Theme::Light));

        app.cycle_theme_filter(1);
        assert_eq!(app.theme_picker.filter, ThemeFilter::Light);
        assert_eq!(app.theme_picker.highlight, Some(Theme::Light));
        app.cycle_theme_filter(-1);
        assert_eq!(app.theme_picker.filter, ThemeFilter::All);
        app.set_theme_filter(ThemeFilter::Dark);
        assert_eq!(app.theme_picker.highlight, Some(Theme::Dark));
        assert!(app.theme_picker.scroll_to_highlight);
        assert!(app.theme_picker.search_focus_pending);

        app.theme_picker.query = "tokyo".to_owned();
        assert_eq!(app.theme_picker.results().len(), 3);
        app.theme_picker.sync_highlight(Theme::TokyoNightDay);
        assert_eq!(app.theme_picker.highlight, Some(Theme::TokyoNight));
        app.set_theme_filter(ThemeFilter::Light);
        assert_eq!(app.theme_picker.results(), vec![Theme::TokyoNightDay]);
        assert_eq!(app.theme_picker.highlight, Some(Theme::TokyoNightDay));
        app.theme_picker.query = "zzzz".to_owned();
        app.theme_picker.sync_highlight(Theme::TokyoNightDay);
        assert_eq!(app.theme_picker.highlight, None);
        app.move_theme_highlight(1);
        assert_eq!(app.theme_picker.highlight, None);

        app.close_theme_picker(&ctx);
        assert!(!app.theme_picker.open);
        assert_eq!(app.focus, Focus::SettingsTheme);
        cleanup(&root);
    }

    #[test]
    fn set_theme_and_global_toggle_clear_notice_and_persist() {
        let (mut app, root) = app_with_task("theme-persist");
        app.notice = Some(Notice::CountdownFinished);
        app.set_theme(Theme::TokyoNightDay);
        assert_eq!(app.notice, None);
        assert_eq!(app.state.settings.theme, Theme::TokyoNightDay);
        match app.store.load() {
            LoadOutcome::Loaded(state) => {
                assert_eq!(state.settings.theme, Theme::TokyoNightDay);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }
        app.set_theme(Theme::TokyoNightDay);
        assert_eq!(app.state.settings.theme, Theme::TokyoNightDay);

        app.notice = Some(Notice::CountdownFinished);
        app.toggle_theme();
        assert_eq!(app.state.settings.theme, Theme::Dark);
        assert_eq!(app.notice, None);
        app.notice = Some(Notice::CountdownFinished);
        app.set_theme(Theme::Gruvbox);
        app.toggle_theme();
        assert_eq!(app.state.settings.theme, Theme::Light);
        assert_eq!(app.notice, None);
        match app.store.load() {
            LoadOutcome::Loaded(state) => {
                assert_eq!(state.settings.theme, Theme::Light);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }

        app.set_theme(Theme::RosePine);
        app.focus = Focus::None;
        key(&mut app, Key::T, T0 + 5);
        assert_eq!(app.state.settings.theme, Theme::Light);
        app.set_theme(Theme::RosePineDawn);
        app.focus = Focus::None;
        key(&mut app, Key::T, T0 + 6);
        assert_eq!(app.state.settings.theme, Theme::Dark);
        cleanup(&root);
    }

    #[test]
    fn set_timer_design_clears_notice_and_persists() {
        let (mut app, root) = app_with_task("timer-design-persist");
        assert_eq!(app.state.settings.timer_design, TimerDesign::Segmented);
        app.notice = Some(Notice::CountdownFinished);
        app.set_timer_design(TimerDesign::HairlineArc);
        assert_eq!(app.notice, None);
        assert_eq!(app.state.settings.timer_design, TimerDesign::HairlineArc);
        match app.store.load() {
            LoadOutcome::Loaded(state) => {
                assert_eq!(state.settings.timer_design, TimerDesign::HairlineArc);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }

        // Calling with the current design is a no-op and preserves notice.
        app.notice = Some(Notice::CountdownFinished);
        app.set_timer_design(TimerDesign::HairlineArc);
        assert_eq!(app.notice, Some(Notice::CountdownFinished));
        assert_eq!(app.state.settings.timer_design, TimerDesign::HairlineArc);
        cleanup(&root);
    }

    #[test]
    fn settings_timer_design_keys_wrap_and_keep_focus() {
        let (mut app, root) = app_with_task("timer-design-keys");
        app.open_settings(T0);
        app.focus = Focus::SettingsTimerDesign;
        assert_eq!(app.state.settings.timer_design, TimerDesign::Segmented);

        key(&mut app, Key::ArrowRight, T0 + 1);
        assert_eq!(app.state.settings.timer_design, TimerDesign::HairlineArc);
        assert_eq!(app.focus, Focus::SettingsTimerDesign);

        key(&mut app, Key::ArrowDown, T0 + 2);
        assert_eq!(app.state.settings.timer_design, TimerDesign::LinearScale);
        assert_eq!(app.focus, Focus::SettingsTimerDesign);

        key(&mut app, Key::Enter, T0 + 3);
        assert_eq!(app.state.settings.timer_design, TimerDesign::EditorialRule);
        assert_eq!(app.focus, Focus::SettingsTimerDesign);

        key(&mut app, Key::Space, T0 + 4);
        assert_eq!(app.state.settings.timer_design, TimerDesign::Segmented);
        assert_eq!(app.focus, Focus::SettingsTimerDesign);

        key(&mut app, Key::ArrowLeft, T0 + 5);
        assert_eq!(app.state.settings.timer_design, TimerDesign::EditorialRule);
        assert_eq!(app.focus, Focus::SettingsTimerDesign);

        key(&mut app, Key::ArrowUp, T0 + 6);
        assert_eq!(app.state.settings.timer_design, TimerDesign::LinearScale);
        assert_eq!(app.focus, Focus::SettingsTimerDesign);

        match app.store.load() {
            LoadOutcome::Loaded(state) => {
                assert_eq!(state.settings.timer_design, TimerDesign::LinearScale);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }
        cleanup(&root);
    }

    #[test]
    fn settings_ignores_global_shortcuts_and_timer_keeps_running() {
        let (mut app, root) = app_with_task("settings-shortcuts");
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Running);
        let mode = app.state.timer.mode;
        let theme = app.state.settings.theme;
        app.open_settings(T0 + 10);

        for key_code in [
            Key::A,
            Key::T,
            Key::E,
            Key::S,
            Key::B,
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Delete,
        ] {
            assert!(
                press(&mut app, key_code, Modifiers::NONE, T0 + 11),
                "{key_code:?} should stay inert in Settings"
            );
        }
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);
        assert_eq!(app.state.settings.theme, theme);
        assert_eq!(app.state.timer.mode, mode);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.tasks.len(), 1);

        let before = app.state.timer.remaining(T0 + 10);
        app.tick(T0 + 30);
        let after = app.state.timer.remaining(T0 + 30);
        assert!(after < before);
        assert_eq!(app.state.timer.status, Status::Running);
        cleanup(&root);
    }

    #[test]
    fn opening_settings_commits_inline_edit() {
        let (mut app, root) = app_with_task("settings-edit");
        let id = app.state.tasks[0].id;
        app.start_edit(id);
        app.editing.as_mut().unwrap().text = "  Renamed in settings  ".to_owned();
        app.open_settings(T0 + 5);
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks[0].title, "Renamed in settings");
        assert_eq!(app.view, View::Settings);
        cleanup(&root);
    }

    #[test]
    fn mode_focus_moves_to_primary_when_timer_starts() {
        let (mut app, root) = app_with_task("mode-normalize");
        app.focus = Focus::Mode;
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Running);
        app.normalize_focus(T0);
        assert_eq!(app.focus, Focus::Primary);
        cleanup(&root);
    }

    #[test]
    fn opening_stats_and_focus_commits_edit_clears_feedback_and_reveals() {
        let (mut app, root) = app_with_task("view-open");
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Renamed in stats #deep".to_owned();
        app.copied_until = Some(T0 + 50);
        app.reveal_pending = false;
        app.open_stats(T0);
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks[0].title, "Renamed in stats");
        assert_eq!(app.state.tasks[0].tags, vec!["deep".to_owned()]);
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsBack);
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);

        app.copied_until = Some(T0 + 60);
        app.reveal_pending = false;
        app.close_stats();
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);

        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Renamed in focus #work".to_owned();
        app.copied_until = Some(T0 + 70);
        app.reveal_pending = false;
        app.open_focus_view(T0 + 1);
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks[0].title, "Renamed in focus");
        assert_eq!(app.state.tasks[0].tags, vec!["work".to_owned()]);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);

        app.copied_until = Some(T0 + 80);
        app.reveal_pending = false;
        app.close_focus_view();
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::FocusView);
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);
        cleanup(&root);
    }

    #[test]
    fn main_nav_returns_to_main_from_each_view() {
        let (mut app, root) = app_with_task("main-nav");
        app.focus = Focus::Add;
        app.reveal_pending = false;
        app.open_main(T0);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::MainNav);
        assert!(app.reveal_pending);

        app.open_stats(T0 + 1);
        app.start_edit(1);
        app.editing.as_mut().unwrap().text = "Renamed from stats #deep".to_owned();
        app.session_edit = Some(SessionEdit {
            session_id: 7,
            text: "25m".to_owned(),
            focus_pending: false,
        });
        app.copied_until = Some(T0 + 50);
        app.reveal_pending = false;
        app.open_main(T0 + 2);
        assert!(app.editing.is_none());
        assert_eq!(app.state.tasks[0].title, "Renamed from stats");
        assert_eq!(app.state.tasks[0].tags, vec!["deep".to_owned()]);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::MainNav);
        assert!(app.session_edit.is_none());
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);

        app.open_focus_view(T0 + 3);
        app.copied_until = Some(T0 + 60);
        app.reveal_pending = false;
        app.open_main(T0 + 4);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::MainNav);
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);

        app.open_settings(T0 + 5);
        app.copied_until = Some(T0 + 70);
        app.transfer_status = Some(TransferStatus::Ok("done".to_owned()));
        app.theme_picker.open = true;
        app.theme_picker.query = "rose".to_owned();
        app.reveal_pending = false;
        app.open_main(T0 + 6);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::MainNav);
        assert_eq!(app.copied_until, None);
        assert!(app.pending_import.is_none());
        assert!(app.transfer_status.is_none());
        assert_eq!(app.theme_picker, ThemePicker::default());
        assert!(app.reveal_pending);

        app.selected = Some(1);
        assert!(app.open_task_details(T0 + 7));
        app.details_input = "draft".to_owned();
        app.reveal_pending = false;
        app.open_main(T0 + 8);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::MainNav);
        assert!(app.details_input.is_empty());
        assert!(app.reveal_pending);
        cleanup(&root);
    }

    #[test]
    fn open_focus_view_picks_initial_focus_from_idle_selection() {
        let (mut app, root) = app_with_tasks("focus-init");
        app.open_focus_view(T0);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        app.close_focus_view();
        app.selected = Some(999);
        app.open_focus_view(T0 + 1);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(app.selected, Some(3));

        app.close_focus_view();
        app.toggle_done(2, T0 + 2);
        app.selected = Some(2);
        app.open_focus_view(T0 + 3);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(app.selected, Some(3));

        app.close_focus_view();
        app.selected = Some(3);
        app.toggle_primary(T0 + 4);
        assert_eq!(app.state.timer.status, Status::Running);
        app.selected = None;
        app.open_focus_view(T0 + 5);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        app.stop_timer(T0 + 6);

        let (store, root2) = temp_store("focus-init-empty");
        let mut empty = App::new(store, T0);
        empty.open_focus_view(T0);
        assert_eq!(empty.focus, Focus::FocusModePrimary);
        assert_eq!(empty.selected, None);
        cleanup(&root2);
        cleanup(&root);
    }

    #[test]
    fn strip_nav_buttons_open_stats_and_focus_with_keys() {
        let (mut app, root) = app_with_task("nav-keys");
        app.focus = Focus::StatsNav;
        key(&mut app, Key::Enter, T0 + 1);
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsBack);
        key(&mut app, Key::Escape, T0 + 2);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);

        app.focus = Focus::FocusView;
        key(&mut app, Key::Space, T0 + 3);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        key(&mut app, Key::Escape, T0 + 4);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::FocusView);

        app.focus = Focus::MainNav;
        app.reveal_pending = false;
        key(&mut app, Key::Enter, T0 + 5);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::MainNav);
        assert!(app.reveal_pending);
        cleanup(&root);
    }

    #[test]
    fn f_key_opens_focus_only_from_main_neutral() {
        let (mut app, root) = app_with_task("focus-f");
        key(&mut app, Key::F, T0);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        key(&mut app, Key::Escape, T0 + 1);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::FocusView);

        app.focus = Focus::None;
        assert!(press(&mut app, Key::F, Modifiers::SHIFT, T0 + 2));
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::None);

        app.focus = Focus::Row;
        assert!(press(&mut app, Key::F, Modifiers::NONE, T0 + 3));
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::Row);

        app.open_settings(T0 + 4);
        assert!(press(&mut app, Key::F, Modifiers::NONE, T0 + 5));
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);

        app.open_stats(T0 + 6);
        assert!(press(&mut app, Key::F, Modifiers::NONE, T0 + 7));
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsBack);

        app.open_focus_view(T0 + 8);
        assert!(press(&mut app, Key::F, Modifiers::NONE, T0 + 9));
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        cleanup(&root);
    }

    #[test]
    fn stats_keys_cycle_ranges_and_close() {
        let (mut app, root) = app_with_task("stats-keys");
        app.open_stats(T0);
        assert_eq!(app.focus, Focus::StatsBack);
        assert_eq!(app.stats_range, StatsRange::Today);

        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::StatsRange);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::StatsBack);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::StatsRange);

        key(&mut app, Key::ArrowRight, T0 + 1);
        assert_eq!(app.stats_range, StatsRange::SevenDays);
        key(&mut app, Key::ArrowRight, T0 + 2);
        assert_eq!(app.stats_range, StatsRange::ThirtyDays);
        key(&mut app, Key::ArrowRight, T0 + 3);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::ArrowRight, T0 + 4);
        assert_eq!(app.stats_range, StatsRange::Today);
        key(&mut app, Key::ArrowLeft, T0 + 5);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::ArrowLeft, T0 + 6);
        assert_eq!(app.stats_range, StatsRange::ThirtyDays);
        key(&mut app, Key::ArrowLeft, T0 + 7);
        assert_eq!(app.stats_range, StatsRange::SevenDays);
        key(&mut app, Key::ArrowLeft, T0 + 8);
        assert_eq!(app.stats_range, StatsRange::Today);

        key(&mut app, Key::Enter, T0 + 9);
        assert_eq!(app.stats_range, StatsRange::SevenDays);
        key(&mut app, Key::Space, T0 + 10);
        assert_eq!(app.stats_range, StatsRange::ThirtyDays);
        key(&mut app, Key::Space, T0 + 11);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::Space, T0 + 12);
        assert_eq!(app.stats_range, StatsRange::Today);

        key(&mut app, Key::Escape, T0 + 13);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);
        assert_eq!(app.stats_range, StatsRange::Today);

        app.open_stats(T0 + 14);
        app.set_stats_range(StatsRange::AllTime, T0 + 14);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::Enter, T0 + 15);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);

        app.open_stats(T0 + 16);
        key(&mut app, Key::Space, T0 + 17);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);

        app.copied_until = Some(T0 + 100);
        app.reveal_pending = false;
        app.close_stats();
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);
        assert_eq!(app.copied_until, None);
        assert!(app.reveal_pending);
        cleanup(&root);
    }

    #[test]
    fn stats_ignores_global_shortcuts() {
        let (mut app, root) = app_with_tasks("stats-shortcuts");
        app.open_stats(T0 + 10);
        app.focus = Focus::None;
        let before_range = app.stats_range;
        for key_code in [
            Key::A,
            Key::E,
            Key::S,
            Key::B,
            Key::T,
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Delete,
            Key::Enter,
        ] {
            let _ = press(&mut app, key_code, Modifiers::NONE, T0 + 11);
            assert_eq!(app.view, View::Stats);
            assert_eq!(app.focus, Focus::None);
            assert_eq!(app.stats_range, before_range);
            assert_eq!(app.state.settings.theme, Theme::Light);
            assert_eq!(app.state.timer.mode, Mode::Pomodoro);
            assert_eq!(app.state.timer.status, Status::Idle);
            assert_eq!(app.state.tasks.len(), 3);
            assert_eq!(app.selected, Some(1));
        }
        cleanup(&root);
    }

    #[test]
    fn focus_view_keys_start_pause_stop_cycle_and_exit() {
        let (mut app, root) = app_with_tasks("focus-keys");
        app.selected = Some(2);
        app.open_focus_view(T0);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(
            app.focus_cycle(T0),
            vec![Focus::FocusModePrimary, Focus::FocusModeExit]
        );

        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeExit);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModeExit);
        assert!(press(&mut app, Key::ArrowUp, Modifiers::NONE, T0 + 1));
        assert!(press(&mut app, Key::ArrowDown, Modifiers::NONE, T0 + 2));
        assert_eq!(app.selected, Some(2));
        assert_eq!(app.focus, Focus::FocusModeExit);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        key(&mut app, Key::Space, T0 + 4);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.task_id, Some(2));
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(
            app.focus_cycle(T0 + 4),
            vec![
                Focus::FocusModePrimary,
                Focus::FocusModeSecondary,
                Focus::FocusModeExit,
            ]
        );

        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeSecondary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeExit);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModeExit);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModeSecondary);

        key(&mut app, Key::Space, T0 + 10);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        key(&mut app, Key::Space, T0 + 15);
        assert_eq!(app.state.timer.status, Status::Running);
        key(&mut app, Key::Space, T0 + 20);
        assert_eq!(app.state.timer.status, Status::Paused);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeSecondary);
        key(&mut app, Key::Space, T0 + 25);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        app.focus = Focus::FocusModeExit;
        key(&mut app, Key::Enter, T0 + 30);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::FocusView);
        cleanup(&root);
    }

    #[test]
    fn focus_view_flowtime_break_and_countdown_finish_stay_in_view() {
        let (mut app, root) = app_with_task("focus-flow");
        app.set_mode(Mode::Flowtime);
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Running);
        app.open_focus_view(T0 + 5);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        app.tick(T0 + crate::timer::FLOW_BREAK_CUE as i64 - 1);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeSecondary);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        let due = T0 + crate::timer::FLOW_BREAK_CUE as i64;
        app.tick(due);
        assert_eq!(
            app.focus_cycle(due),
            vec![
                Focus::FocusModeBreak,
                Focus::FocusModePrimary,
                Focus::FocusModeSecondary,
                Focus::FocusModeExit,
            ]
        );
        assert!(!press(&mut app, Key::Tab, Modifiers::SHIFT, due));
        assert_eq!(app.focus, Focus::FocusModeBreak);
        key(&mut app, Key::Space, due);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(app.state.sessions.len(), 1);
        assert_eq!(app.state.sessions[0].secs, crate::timer::FLOW_BREAK_CUE);
        assert_eq!(app.state.sessions[0].mode, Mode::Flowtime);

        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeSecondary);
        app.stop_timer(due + 10);
        assert_eq!(app.state.timer.status, Status::Idle);

        app.set_mode(Mode::Countdown);
        app.selected = Some(1);
        app.focus = Focus::FocusModePrimary;
        app.toggle_primary(T0 + 100);
        app.open_focus_view(T0 + 105);
        assert_eq!(app.state.timer.status, Status::Running);
        app.focus = Focus::FocusModeSecondary;
        app.tick(T0 + 100 + crate::timer::COUNTDOWN_DEFAULT as i64 + 5);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.notice, Some(Notice::CountdownFinished));
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeExit);
        cleanup(&root);
    }

    #[test]
    fn timer_keeps_running_and_records_across_views() {
        let (mut app, root) = app_with_task("views-timer");
        app.selected = Some(1);
        app.toggle_primary(T0);
        assert_eq!(app.state.timer.status, Status::Running);

        app.open_settings(T0 + 10);
        let work_end = T0 + POMODORO_WORK as i64;
        app.tick(work_end + 5);
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);
        assert_eq!(app.notice, Some(Notice::WorkFinished));
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.sessions.len(), 1);
        assert_eq!(app.state.sessions[0].secs, POMODORO_WORK);

        app.open_stats(work_end + 6);
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsBack);
        let break_end = work_end + crate::timer::POMODORO_SHORT_BREAK as i64;
        app.tick(break_end + 5);
        assert_eq!(app.view, View::Stats);
        assert_eq!(app.focus, Focus::StatsBack);
        assert_eq!(app.notice, Some(Notice::BreakOver));
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.sessions.len(), 1);

        app.open_focus_view(break_end + 6);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        key(&mut app, Key::Space, break_end + 7);
        assert_eq!(app.state.timer.status, Status::Running);
        let second_end = break_end + 7 + POMODORO_WORK as i64;
        app.tick(second_end + 5);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(app.notice, Some(Notice::WorkFinished));
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.sessions.len(), 2);
        app.stop_timer(second_end + 10);
        assert_eq!(app.state.timer.status, Status::Idle);
        cleanup(&root);
    }

    #[test]
    fn focus_view_ignores_global_shortcuts() {
        let (mut app, root) = app_with_tasks("focus-shortcuts");
        app.open_focus_view(T0);
        app.focus = Focus::None;
        let mode = app.state.timer.mode;
        let theme = app.state.settings.theme;
        for key_code in [
            Key::A,
            Key::E,
            Key::S,
            Key::B,
            Key::T,
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Delete,
            Key::Enter,
            Key::Space,
            Key::ArrowUp,
        ] {
            let _ = press(&mut app, key_code, Modifiers::NONE, T0 + 3);
            assert_eq!(app.view, View::FocusMode);
            assert_eq!(app.focus, Focus::None);
            assert_eq!(app.state.timer.status, Status::Idle);
            assert_eq!(app.state.timer.mode, mode);
            assert_eq!(app.state.settings.theme, theme);
            assert_eq!(app.state.tasks.len(), 3);
            assert_eq!(app.selected, Some(1));
            assert!(app.editing.is_none());
        }
        cleanup(&root);
    }

    #[test]
    fn import_clears_previous_undo_and_export_refuses_live_save_lookalikes() {
        let (mut app, root) = app_with_task("import-undo");
        let export_path = root.join("snapshot.json");
        app.export_to(&export_path, T0);

        app.add_text = "Delete me".to_owned();
        app.add_task(T0 + 1);
        let deleted_id = app.state.tasks[0].id;
        app.delete_task(deleted_id, T0 + 2);
        assert!(app.undo.is_some());

        app.prepare_import(export_path);
        app.confirm_import(T0 + 3);
        assert!(app.undo.is_none());
        app.undo_last();
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].title, "Write the core");

        let before = std::fs::read(&app.store.path).unwrap();
        let traversal = root.join("missing").join("..").join("state.json");
        app.export_to(&traversal, T0 + 4);
        assert!(matches!(
            app.transfer_status,
            Some(TransferStatus::Err(ref text)) if text.contains("state.json")
        ));
        assert_eq!(std::fs::read(&app.store.path).unwrap(), before);
        assert!(!root.join("missing").exists());

        #[cfg(unix)]
        {
            let link = root.join("link.json");
            std::os::unix::fs::symlink(&app.store.path, &link).unwrap();
            app.export_to(&link, T0 + 5);
            assert!(matches!(
                app.transfer_status,
                Some(TransferStatus::Err(ref text)) if text.contains("state.json")
            ));
            assert_eq!(std::fs::read(&app.store.path).unwrap(), before);
        }
        cleanup(&root);
    }

    #[test]
    fn add_task_never_reuses_a_saturated_imported_id() {
        let (store, root) = temp_store("saturated-ids");
        let mut app = App::new(store, T0);
        app.state.tasks.push(Task {
            id: u64::MAX - 1,
            title: "Existing".to_owned(),
            done: false,
            created_at: T0,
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
        app.state.next_id = u64::MAX;
        app.add_text = "Last id".to_owned();
        app.add_task(T0 + 1);
        assert_eq!(app.state.tasks[0].id, u64::MAX);
        app.add_text = "No ids left".to_owned();
        app.add_task(T0 + 2);
        let mut ids: Vec<u64> = app.state.tasks.iter().map(|task| task.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), app.state.tasks.len());
        assert_eq!(app.state.tasks.len(), 2);
        cleanup(&root);
    }

    #[test]
    fn mini_mode_restores_view_focus_and_handles_controls() {
        let (mut app, root) = app_with_task("mini");
        app.view = View::Settings;
        app.focus = Focus::SettingsBack;
        let ctx = Context::default();
        app.enter_mini(&ctx, T0);
        assert!(app.mini);
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::MiniPrimary);
        assert_eq!(
            app.focus_cycle(T0),
            vec![Focus::MiniPrimary, Focus::MiniExit]
        );

        // Space toggles the timer from the primary focus.
        key(&mut app, Key::Space, T0 + 10);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(
            app.focus_cycle(T0 + 10),
            vec![Focus::MiniPrimary, Focus::MiniSecondary, Focus::MiniExit]
        );
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::MiniSecondary);
        key(&mut app, Key::Enter, T0 + 20);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::MiniPrimary);

        // M exits and returns to the prior view and focus.
        key(&mut app, Key::M, T0 + 30);
        assert!(!app.mini);
        assert_eq!(app.view, View::Settings);
        assert_eq!(app.focus, Focus::SettingsBack);

        // Entering via the global shortcut works from neutral Main focus.
        app.view = View::Main;
        app.focus = Focus::None;
        key(&mut app, Key::M, T0 + 40);
        assert!(app.mini);
        key(&mut app, Key::Escape, T0 + 50);
        assert!(!app.mini);
        assert_eq!(app.focus, Focus::None);
        cleanup(&root);
    }

    #[test]
    fn mini_focus_falls_back_when_secondary_disappears() {
        let (mut app, root) = app_with_task("mini-fallback");
        let ctx = Context::default();
        app.enter_mini(&ctx, T0);
        key(&mut app, Key::Space, T0 + 10);
        app.focus = Focus::MiniSecondary;
        app.stop_timer(T0 + 20);
        app.normalize_focus(T0 + 20);
        assert_eq!(app.focus, Focus::MiniPrimary);
        cleanup(&root);
    }

    #[test]
    fn mini_break_control_exit_and_keys() {
        let (mut app, root) = app_with_task("mini-break");
        app.set_mode(Mode::Flowtime);
        app.toggle_primary(T0);
        let due = T0 + FLOW_BREAK_CUE as i64;
        app.tick(due);
        let ctx = Context::default();
        app.enter_mini(&ctx, due);
        assert_eq!(
            app.focus_cycle(due),
            vec![
                Focus::MiniBreak,
                Focus::MiniPrimary,
                Focus::MiniSecondary,
                Focus::MiniExit,
            ]
        );
        press_tab_at(&mut app, true, due);
        assert_eq!(app.focus, Focus::MiniBreak);
        key(&mut app, Key::Space, due);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.focus, Focus::MiniPrimary);
        assert_eq!(
            app.focus_cycle(due),
            vec![Focus::MiniPrimary, Focus::MiniSecondary, Focus::MiniExit]
        );
        app.focus = Focus::MiniExit;
        key(&mut app, Key::Enter, due + 10);
        assert!(!app.mini);
        app.stop_timer(due + 20);
        cleanup(&root);
    }

    #[test]
    fn mini_flow_shortcuts_take_and_stop_break() {
        let (mut app, root) = app_with_task("mini-shortcuts");
        app.set_mode(Mode::Flowtime);
        app.toggle_primary(T0);
        let due = T0 + FLOW_BREAK_CUE as i64;
        app.tick(due);
        let ctx = Context::default();
        app.enter_mini(&ctx, due);
        app.focus = Focus::MiniSecondary;
        key(&mut app, Key::B, due);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.focus, Focus::MiniPrimary);
        app.focus = Focus::MiniExit;
        key(&mut app, Key::S, due + 10);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.state.timer.phase, Phase::Focus);
        assert_eq!(app.focus, Focus::MiniPrimary);
        key(&mut app, Key::S, due + 20);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::MiniPrimary);
        cleanup(&root);
    }

    #[test]
    fn tray_snapshot_tracks_timer_and_window_state() {
        let (mut app, root) = app_with_task("tray-snapshot");
        let idle = app.tray_snapshot(T0);
        assert_eq!(idle.title, "Ammolite");
        assert_eq!(idle.tooltip, "Ammolite · 25:00 · Ready");
        assert_eq!(idle.window_label, "Hide Ammolite");
        assert_eq!(idle.toggle_label, "Start");
        assert!(idle.toggle_enabled);
        assert_eq!(idle.stop_label, "Stop");
        assert!(!idle.stop_enabled);
        assert!(!idle.break_enabled);
        assert_eq!(idle.mini_label, "Mini mode");

        app.toggle_primary(T0);
        let running = app.tray_snapshot(T0 + 5);
        assert_eq!(running.title, "24:55 · Focus");
        assert_eq!(running.tooltip, "24:55 · Focus · Write the core");
        assert_eq!(running.toggle_label, "Pause");
        assert_eq!(running.stop_label, "Stop");
        assert!(running.stop_enabled);
        assert!(!running.break_enabled);
        assert_ne!(running, idle);

        app.toggle_primary(T0 + 6);
        let paused = app.tray_snapshot(T0 + 7);
        assert_eq!(paused.title, "24:54 · Focus · Paused");
        assert_eq!(paused.toggle_label, "Resume");
        app.stop_timer(T0 + 8);

        app.window_hidden = true;
        app.mini = true;
        let hidden = app.tray_snapshot(T0 + 9);
        assert_eq!(hidden.window_label, "Show Ammolite");
        assert_eq!(hidden.mini_label, "Exit mini mode");
        app.window_hidden = false;
        app.mini = false;

        app.window_minimized = true;
        assert_eq!(app.tray_snapshot(T0 + 9).window_label, "Show Ammolite");
        app.window_minimized = false;
        assert_eq!(app.tray_snapshot(T0 + 9).window_label, "Hide Ammolite");

        app.set_mode(Mode::Flowtime);
        app.toggle_primary(T0 + 10);
        let flow = app.tray_snapshot(T0 + 10 + FLOW_BREAK_CUE as i64);
        assert_eq!(flow.title, "25:00 · Break due");
        assert!(flow.break_enabled);
        app.take_break(T0 + 10 + FLOW_BREAK_CUE as i64 + 1);
        let brk = app.tray_snapshot(T0 + 10 + FLOW_BREAK_CUE as i64 + 2);
        assert_eq!(brk.title, "04:59 · Break");
        assert_eq!(brk.stop_label, "Skip break");
        assert!(!brk.break_enabled);
        app.stop_timer(T0 + 10 + FLOW_BREAK_CUE as i64 + 3);

        app.state.timer = Timer {
            mode: Mode::Pomodoro,
            phase: Phase::Break,
            status: Status::Idle,
            task_id: None,
            target_secs: 300,
            elapsed_secs: 0,
            run_started_at: None,
            cycle_done: 1,
        };
        let ready = app.tray_snapshot(T0 + 100);
        assert_eq!(ready.title, "Break ready");
        assert_eq!(ready.tooltip, "Ammolite · 05:00 · Break ready");
        assert_eq!(ready.toggle_label, "Start break");
        assert_eq!(ready.stop_label, "Skip break");
        assert!(ready.stop_enabled);
        assert!(ready.toggle_enabled);

        assert_eq!(title_excerpt("short", 48), "short");
        let long = "a".repeat(60);
        assert_eq!(title_excerpt(&long, 48), format!("{}…", "a".repeat(47)));
        cleanup(&root);
    }

    #[test]
    fn mini_target_size_defaults_and_clamps_to_minimum() {
        assert_eq!(mini_target_size(None), MINI_DEFAULT_SIZE);
        assert_eq!(
            mini_target_size(Some(egui::Vec2::new(500.0, 320.0))),
            egui::Vec2::new(500.0, 320.0)
        );
        assert_eq!(
            mini_target_size(Some(egui::Vec2::new(100.0, 100.0))),
            MINI_MIN_SIZE
        );
    }

    #[test]
    fn mini_viewport_commands_are_resizable_and_restore_main_window() {
        let (mut app, root) = app_with_task("mini-viewport");
        let ctx = Context::default();
        let run = |app: &mut App, f: &dyn Fn(&mut App, &Context)| {
            let output = ctx.run_ui(egui::RawInput::default(), |_ui| f(app, &ctx));
            let commands = output
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map(|viewport| viewport.commands.clone())
                .unwrap_or_default();
            output.drop_without_applying_deltas();
            commands
        };

        let commands = run(&mut app, &|app, ctx| app.enter_mini(ctx, T0));
        assert!(commands.contains(&egui::ViewportCommand::MinInnerSize(MINI_MIN_SIZE)));
        assert!(commands.contains(&egui::ViewportCommand::MaxInnerSize(egui::Vec2::INFINITY)));
        assert!(commands.contains(&egui::ViewportCommand::InnerSize(MINI_DEFAULT_SIZE)));
        assert!(commands.contains(&egui::ViewportCommand::Resizable(true)));
        assert!(commands.contains(&egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop
        )));
        assert!(!commands.contains(&egui::ViewportCommand::Resizable(false)));

        app.mini_restore_size = Some(egui::Vec2::new(430.0, 760.0));
        app.mini_was_maximized = false;
        let commands = run(&mut app, &|app, ctx| app.exit_mini(ctx));
        assert!(commands.contains(&egui::ViewportCommand::MinInnerSize(MIN_WINDOW_SIZE)));
        assert!(commands.contains(&egui::ViewportCommand::MaxInnerSize(egui::Vec2::INFINITY)));
        assert!(commands.contains(&egui::ViewportCommand::Resizable(true)));
        assert!(
            commands.contains(&egui::ViewportCommand::InnerSize(egui::Vec2::new(
                430.0, 760.0
            )))
        );

        app.mini_size = Some(egui::Vec2::new(480.0, 300.0));
        let commands = run(&mut app, &|app, ctx| app.enter_mini(ctx, T0));
        assert!(
            commands.contains(&egui::ViewportCommand::InnerSize(egui::Vec2::new(
                480.0, 300.0
            )))
        );

        app.mini = false;
        app.mini_size = None;
        run(&mut app, &|app, ctx| app.track_window_size(ctx));
        cleanup(&root);
    }

    #[test]
    fn mini_remembered_size_tracks_resized_viewport_and_ignores_tiny_sizes() {
        let (mut app, root) = app_with_task("mini-size-track");
        app.mini = true;
        let ctx = Context::default();
        let track = |app: &mut App, size: egui::Vec2| {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .inner_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
            let output = ctx.run_pass(input, |ctx| app.track_window_size(ctx));
            output.drop_without_applying_deltas();
        };

        track(&mut app, egui::Vec2::new(480.0, 300.0));
        assert_eq!(app.mini_size, Some(egui::Vec2::new(480.0, 300.0)));
        track(&mut app, egui::Vec2::new(100.0, 100.0));
        assert_eq!(app.mini_size, Some(egui::Vec2::new(480.0, 300.0)));

        app.mini = false;
        app.last_window_size = None;
        track(&mut app, egui::Vec2::new(500.0, 640.0));
        assert_eq!(app.last_window_size, Some(egui::Vec2::new(500.0, 640.0)));
        cleanup(&root);
    }

    #[test]
    fn focus_activity_resets_on_input_and_focus_entry() {
        let (mut app, root) = app_with_task("focus-activity");
        app.open_focus_view(T0);
        assert_eq!(app.focus_last_activity, None);
        let ctx = Context::default();
        let run = |app: &mut App, time: f64, events: Vec<Event>| {
            let input = egui::RawInput {
                time: Some(time),
                events,
                ..Default::default()
            };
            let output = ctx.run_pass(input, |ctx| app.handle_keys(ctx, T0));
            output.drop_without_applying_deltas();
        };

        run(&mut app, 10.0, Vec::new());
        assert_eq!(app.focus_last_activity, Some(10.0));
        run(&mut app, 12.5, Vec::new());
        assert_eq!(app.focus_last_activity, Some(10.0));

        run(
            &mut app,
            13.0,
            vec![Event::Key {
                key: Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert_eq!(app.focus_last_activity, Some(13.0));
        assert_eq!(app.focus, Focus::FocusModeExit);

        app.focus_controls_bounds =
            egui::Rect::from_min_size(egui::Pos2::new(10.0, 10.0), egui::Vec2::new(120.0, 44.0));
        run(
            &mut app,
            14.0,
            vec![Event::PointerMoved(egui::Pos2::new(20.0, 20.0))],
        );
        assert_eq!(app.focus_last_activity, Some(14.0));
        run(&mut app, 20.0, Vec::new());
        assert_eq!(app.focus_last_activity, Some(20.0));

        app.close_focus_view();
        assert_eq!(app.focus_last_activity, None);
        cleanup(&root);
    }
}
