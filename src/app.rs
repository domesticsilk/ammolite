use egui::{Context, Event, Key, Modifiers};

use std::path::{Path, PathBuf};

use crate::model::{LoadOutcome, StateFile, Store, Task, Theme, ThemeFilter};
use crate::stats::StatsRange;
use crate::tags;
use crate::timer::{self, Mode, Notice, Status, Timer};
use crate::transfer::{self, ImportSummary};

pub(crate) fn quick_add_id() -> egui::Id {
    egui::Id::unique("ammolite_quick_add")
}

pub(crate) fn theme_search_id() -> egui::Id {
    egui::Id::unique("ammolite_theme_search")
}

pub fn count_label(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// Whether two paths name the same file, resolving symlinks and `.`/`..`
/// in the parent directory so the not-yet-existing side still compares.
fn same_path(a: &Path, b: &Path) -> bool {
    fn resolved(path: &Path) -> PathBuf {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path)
        };
        match (absolute.parent(), absolute.file_name()) {
            (Some(parent), Some(name)) => parent
                .canonicalize()
                .map(|parent| parent.join(name))
                .unwrap_or(absolute),
            _ => absolute,
        }
    }
    resolved(a) == resolved(b)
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
    Settings,
    Stats,
    FocusMode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    None,
    Add,
    Row,
    DoneFold,
    DoneRow,
    Mode,
    Stepper,
    Primary,
    Secondary,
    StatsNav,
    FocusNav,
    Settings,
    SettingsBack,
    SettingsTheme,
    SettingsMotion,
    SettingsSound,
    SettingsNotifications,
    SettingsGoal,
    SettingsCopy,
    SettingsExport,
    SettingsImport,
    SettingsImportConfirm,
    SettingsImportCancel,
    StatsBack,
    StatsRange,
    FocusModeTask,
    FocusModeBreak,
    FocusModePrimary,
    FocusModeSecondary,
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

#[derive(Debug)]
pub struct App {
    pub state: StateFile,
    pub store: Store,
    pub selected: Option<u64>,
    pub done_selected: Option<u64>,
    pub add_text: String,
    pub focus: Focus,
    pub view: View,
    pub stats_range: StatsRange,
    pub editing: Option<Edit>,
    pub done_open: bool,
    pub banner: Option<String>,
    pub save_error: Option<String>,
    /// Last deleted task with its index, restorable for a few seconds.
    pub undo_delete: Option<(crate::model::Task, usize, i64)>,
    pub notice: Option<Notice>,
    pub edit_focus_pending: bool,
    pub reveal_pending: bool,
    pub copied_until: Option<i64>,
    pub pending_import: Option<PendingImport>,
    pub transfer_status: Option<TransferStatus>,
    pub theme_picker: ThemePicker,
    pub(crate) last_theme: Option<Theme>,
    pub(crate) last_reduced_motion: Option<bool>,
    last_title: String,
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
            add_text: String::new(),
            focus: Focus::None,
            view: View::Main,
            stats_range: StatsRange::default(),
            editing: None,
            done_open: false,
            banner,
            save_error: None,
            undo_delete: None,
            notice: None,
            edit_focus_pending: false,
            reveal_pending: false,
            copied_until: None,
            pending_import: None,
            transfer_status: None,
            theme_picker: ThemePicker::default(),
            last_theme: None,
            last_reduced_motion: None,
            last_title: String::new(),
        };
        let notices = timer::advance(&mut app.state, now);
        if let Some(notice) = notices.last() {
            app.notice = Some(*notice);
        }
        if !notices.is_empty() {
            app.save();
        }
        app.selected = app.bound_visible().or_else(|| app.first_open());
        app
    }

    pub fn save(&mut self) {
        match self.store.save(&self.state) {
            Ok(()) => self.save_error = None,
            Err(err) => self.save_error = Some(err),
        }
    }

    pub fn timer_active(&self) -> bool {
        self.state.timer.status != Status::Idle
    }

    fn first_open(&self) -> Option<u64> {
        self.state
            .tasks
            .iter()
            .find(|task| !task.done)
            .map(|task| task.id)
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
        let parsed = tags::parse(&self.add_text);
        if parsed.title.is_empty() {
            return;
        }
        self.notice = None;
        let id = self.state.next_id;
        self.state.next_id = self.state.next_id.saturating_add(1);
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
            },
        );
        self.add_text.clear();
        if self.selected.is_none() {
            self.selected = Some(id);
        }
        self.save();
    }

    pub fn toggle_done(&mut self, id: u64, _now: i64) {
        if self.timer_active() {
            return;
        }
        let Some(task) = self.state.tasks.iter_mut().find(|t| t.id == id) else {
            return;
        };
        self.notice = None;
        task.done = !task.done;
        let now_done = task.done;
        if self.editing.as_ref().is_some_and(|e| e.task_id == id) {
            self.editing = None;
            self.edit_focus_pending = false;
        }
        if now_done && self.selected == Some(id) {
            self.selected = self.first_open();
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
        self.undo_delete = Some((removed, index, now + 10));
        if self.done_selected == Some(id) {
            self.done_selected = None;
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
        self.save();
    }

    pub fn undo_delete(&mut self) {
        let Some((task, index, _)) = self.undo_delete.take() else {
            return;
        };
        if self.state.tasks.iter().any(|t| t.id == task.id) {
            return;
        }
        let at = index.min(self.state.tasks.len());
        let id = task.id;
        let done = task.done;
        self.state.tasks.insert(at, task);
        if done {
            self.done_selected = Some(id);
        } else if !self.timer_active() {
            self.selected = Some(id);
        }
        self.save();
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
            .filter(|(_, t)| !t.done)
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
                text: tags::compose(&task.title, &task.tags, task.estimate_mins),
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
        let parsed = tags::parse(&edit.text);
        if parsed.title.is_empty() {
            return;
        }
        let mut changed = false;
        if let Some(task) = self.state.tasks.iter_mut().find(|t| t.id == edit.task_id) {
            if task.title != parsed.title
                || task.tags != parsed.tags
                || task.estimate_mins != parsed.estimate_mins
            {
                task.title = parsed.title;
                task.tags = parsed.tags;
                task.estimate_mins = parsed.estimate_mins;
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
            self.save();
        }
    }

    pub fn stop_timer(&mut self, now: i64) {
        if timer::stop(&mut self.state, now) {
            self.notice = None;
            self.save();
        }
    }

    pub fn take_break(&mut self, now: i64) {
        if timer::take_break(&mut self.state, now) {
            self.notice = None;
            self.save();
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if timer::set_mode(&mut self.state, mode) {
            self.notice = None;
            self.save();
        }
    }

    pub fn step_countdown(&mut self, dir: i32) {
        if timer::step_countdown(&mut self.state, dir) {
            self.notice = None;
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

    pub fn step_daily_goal(&mut self, steps: i32) {
        let next = (self.state.settings.daily_goal_mins as i32 + steps * 30).clamp(0, 720);
        if next as u32 == self.state.settings.daily_goal_mins {
            return;
        }
        self.state.settings.daily_goal_mins = next as u32;
        self.save();
    }

    pub fn set_notifications(&mut self, notifications: bool) {
        if self.state.settings.notifications == notifications {
            return;
        }
        self.state.settings.notifications = notifications;
        self.save();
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
        self.selected = self.first_open();
        self.done_selected = None;
        self.done_open = false;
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
        self.copied_until = None;
        self.reveal_pending = true;
    }

    pub fn open_focus_view(&mut self, now: i64) {
        self.commit_edit(now);
        self.view = View::FocusMode;
        self.copied_until = None;
        self.reveal_pending = true;
        if self.state.timer.status == Status::Idle
            && self.selected_open().is_none()
            && self.has_open_task()
        {
            self.ensure_open_selection();
            self.focus = Focus::FocusModeTask;
        } else {
            self.focus = Focus::FocusModePrimary;
        }
    }

    pub fn close_focus_view(&mut self) {
        self.view = View::Main;
        self.focus = Focus::FocusNav;
        self.copied_until = None;
        self.reveal_pending = true;
    }

    pub fn set_stats_range(&mut self, range: StatsRange) {
        self.stats_range = range;
    }

    pub fn next_stats_range(&mut self, delta: i32) {
        self.stats_range = self.stats_range.adjacent(delta);
    }

    pub fn tick(&mut self, now: i64) {
        if self
            .undo_delete
            .as_ref()
            .is_some_and(|(_, _, expires)| now > *expires)
        {
            self.undo_delete = None;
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
        if self.timer_active() {
            self.selected = self.bound_visible();
        } else {
            let valid = self
                .selected
                .is_some_and(|id| self.state.tasks.iter().any(|t| t.id == id && !t.done));
            if !valid {
                self.selected = self.first_open();
            }
        }
    }

    pub fn handle_keys(&mut self, ctx: &Context, now: i64) {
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

    pub fn reveal_focus(&mut self, ui: &egui::Ui, rect: egui::Rect) {
        if self.reveal_pending {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
            self.reveal_pending = false;
        }
    }

    fn route_keys(&mut self, ctx: &Context, now: i64) {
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
            Focus::StatsNav => {
                if consume_activate(ctx) {
                    self.open_stats(now);
                }
            }
            Focus::FocusNav => {
                if consume_activate(ctx) {
                    self.open_focus_view(now);
                }
            }
            Focus::Settings => {
                if consume_activate(ctx) {
                    self.open_settings(now);
                }
            }
            Focus::Add
            | Focus::SettingsBack
            | Focus::SettingsTheme
            | Focus::SettingsMotion
            | Focus::SettingsSound
            | Focus::SettingsNotifications
            | Focus::SettingsGoal
            | Focus::SettingsCopy
            | Focus::SettingsExport
            | Focus::SettingsImport
            | Focus::SettingsImportConfirm
            | Focus::SettingsImportCancel
            | Focus::StatsBack
            | Focus::StatsRange
            | Focus::FocusModeTask
            | Focus::FocusModeBreak
            | Focus::FocusModePrimary
            | Focus::FocusModeSecondary => {}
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
            Focus::SettingsGoal => {
                if left {
                    self.step_daily_goal(-1);
                }
                if right || activate {
                    self.step_daily_goal(1);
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
                    self.next_stats_range(-1);
                }
                if right {
                    self.next_stats_range(1);
                }
                if activate {
                    self.next_stats_range(1);
                }
            }
            _ => {}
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
            Focus::FocusModeTask => {
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowUp) {
                    self.move_selection(-1);
                }
                if consume_exact(ctx, Modifiers::NONE, Key::ArrowDown) {
                    self.move_selection(1);
                }
                if consume_activate(ctx) && self.selected_open().is_some() {
                    self.toggle_primary(now);
                    self.focus = Focus::FocusModePrimary;
                }
            }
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
            _ => {}
        }
        self.normalize_focus(now);
    }

    fn handle_row_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::COMMAND, Key::Z) {
            self.undo_delete();
        }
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

    fn handle_global_keys(&mut self, ctx: &Context, now: i64) {
        if consume_exact(ctx, Modifiers::COMMAND, Key::Z) {
            self.undo_delete();
        }
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowUp) {
            self.move_task(-1);
        }
        if consume_exact(ctx, Modifiers::ALT, Key::ArrowDown) {
            self.move_task(1);
        }
        if consume_exact(ctx, Modifiers::NONE, Key::F) {
            self.open_focus_view(now);
            return;
        }
        if consume_exact(ctx, Modifiers::NONE, Key::A) {
            self.focus = Focus::Add;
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
        if consume_exact(ctx, Modifiers::NONE, Key::Delete) {
            if let Some(id) = self.selected_open() {
                self.delete_task(id, now);
            }
        }
    }

    pub fn apply_focus(&mut self, ctx: &Context) {
        if self.editing.is_some() {
            return;
        }
        if self.focus == Focus::Add && self.view == View::Main {
            let id = quick_add_id();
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

    fn has_done_task(&self) -> bool {
        self.state.tasks.iter().any(|t| t.done)
    }

    pub fn selected_open(&self) -> Option<u64> {
        self.selected
            .filter(|id| self.state.tasks.iter().any(|t| t.id == *id && !t.done))
    }

    fn selected_done(&self) -> Option<u64> {
        self.done_selected
            .filter(|id| self.state.tasks.iter().any(|t| t.id == *id && t.done))
    }

    fn focus_cycle(&self, now: i64) -> Vec<Focus> {
        match self.view {
            View::Settings => {
                let mut cycle = vec![
                    Focus::SettingsBack,
                    Focus::SettingsTheme,
                    Focus::SettingsMotion,
                    Focus::SettingsSound,
                    Focus::SettingsNotifications,
                    Focus::SettingsGoal,
                    Focus::SettingsCopy,
                    Focus::SettingsExport,
                ];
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
            View::Stats => return vec![Focus::StatsBack, Focus::StatsRange],
            View::FocusMode => {
                let mut cycle = Vec::new();
                if self.timer_active() {
                    if self.state.timer.break_prompt_due(now) {
                        cycle.push(Focus::FocusModeBreak);
                    }
                    cycle.push(Focus::FocusModePrimary);
                    cycle.push(Focus::FocusModeSecondary);
                } else {
                    if self.has_open_task() {
                        cycle.push(Focus::FocusModeTask);
                    }
                    cycle.push(Focus::FocusModePrimary);
                }
                return cycle;
            }
            View::Main => {}
        }
        let mut cycle = vec![Focus::Add];
        if self.has_open_task() {
            cycle.push(Focus::Row);
        }
        if self.has_done_task() {
            cycle.push(Focus::DoneFold);
            if self.done_open && !self.timer_active() {
                cycle.push(Focus::DoneRow);
            }
        }
        if self.state.timer.status == Status::Idle {
            cycle.push(Focus::Mode);
        }
        if self.state.timer.status == Status::Idle && self.state.timer.mode == Mode::Countdown {
            cycle.push(Focus::Stepper);
        }
        cycle.push(Focus::Primary);
        if self.timer_active() {
            cycle.push(Focus::Secondary);
        }
        cycle.push(Focus::StatsNav);
        cycle.push(Focus::FocusNav);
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
    }

    fn normalize_focus(&mut self, now: i64) {
        if self.focus == Focus::None {
            return;
        }
        let cycle = self.focus_cycle(now);
        if !cycle.contains(&self.focus) {
            const MAIN_ORDER: [Focus; 14] = [
                Focus::Add,
                Focus::Row,
                Focus::DoneFold,
                Focus::DoneRow,
                Focus::Mode,
                Focus::Stepper,
                Focus::Primary,
                Focus::Secondary,
                Focus::StatsNav,
                Focus::FocusNav,
                Focus::Settings,
                Focus::SettingsBack,
                Focus::SettingsTheme,
                Focus::SettingsMotion,
            ];
            const SETTINGS_ORDER: [Focus; 8] = [
                Focus::SettingsBack,
                Focus::SettingsTheme,
                Focus::SettingsMotion,
                Focus::SettingsCopy,
                Focus::SettingsExport,
                Focus::SettingsImport,
                Focus::SettingsImportConfirm,
                Focus::SettingsImportCancel,
            ];
            const STATS_ORDER: [Focus; 2] = [Focus::StatsBack, Focus::StatsRange];
            const FOCUS_ORDER: [Focus; 4] = [
                Focus::FocusModeTask,
                Focus::FocusModeBreak,
                Focus::FocusModePrimary,
                Focus::FocusModeSecondary,
            ];
            let (order, fallback): (&[Focus], Focus) = match self.view {
                View::Settings => (&SETTINGS_ORDER, Focus::SettingsBack),
                View::Stats => (&STATS_ORDER, Focus::StatsBack),
                View::FocusMode => (&FOCUS_ORDER, Focus::FocusModePrimary),
                View::Main => (&MAIN_ORDER, Focus::Settings),
            };
            self.focus = match order.iter().position(|f| *f == self.focus) {
                Some(pos) => (1..=order.len())
                    .map(|step| order[(pos + step) % order.len()])
                    .find(|f| cycle.contains(f))
                    .unwrap_or(fallback),
                None => fallback,
            };
        }
        if self.focus == Focus::Row {
            self.ensure_open_selection();
        }
        if self.focus == Focus::DoneRow {
            self.ensure_done_selection();
        }
    }

    fn ensure_open_selection(&mut self) {
        let valid = self
            .selected
            .is_some_and(|id| self.state.tasks.iter().any(|t| t.id == id && !t.done));
        if !valid {
            self.selected = self.state.tasks.iter().find(|t| !t.done).map(|t| t.id);
        }
    }

    fn ensure_done_selection(&mut self) {
        let valid = self
            .done_selected
            .is_some_and(|id| self.state.tasks.iter().any(|t| t.id == id && t.done));
        if !valid {
            self.done_selected = self.state.tasks.iter().find(|t| t.done).map(|t| t.id);
        }
    }

    fn move_done_selection(&mut self, delta: i32) {
        let done: Vec<u64> = self
            .state
            .tasks
            .iter()
            .filter(|t| t.done)
            .map(|t| t.id)
            .collect();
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
        let open: Vec<u64> = self
            .state
            .tasks
            .iter()
            .filter(|t| !t.done)
            .map(|t| t.id)
            .collect();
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
                } if *k == key && *m == modifiers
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

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = unix_now();
        self.tick(now);
        self.handle_keys(ctx, now);
        self.apply_focus(ctx);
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
        app.undo_delete();
        assert_eq!(
            app.state.tasks.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 2, 1]
        );
        assert_eq!(app.selected, Some(2));
        // After the window passes, the snapshot is gone.
        app.delete_task(2, T0 + 2);
        app.tick(T0 + 13);
        assert!(app.undo_delete.is_none());
        app.undo_delete();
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
        for _ in 0..8 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::Add,
                Focus::Row,
                Focus::DoneFold,
                Focus::Mode,
                Focus::Primary,
                Focus::StatsNav,
                Focus::FocusNav,
                Focus::Settings
            ]
        );
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::Add);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Settings);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusNav);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::StatsNav);

        app.focus = Focus::None;
        app.reveal_pending = true;
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Settings);
        assert!(app.reveal_pending);

        app.set_mode(Mode::Countdown);
        app.focus = Focus::None;
        let mut seen = Vec::new();
        for _ in 0..9 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::Add,
                Focus::Row,
                Focus::DoneFold,
                Focus::Mode,
                Focus::Stepper,
                Focus::Primary,
                Focus::StatsNav,
                Focus::FocusNav,
                Focus::Settings
            ]
        );

        app.focus = Focus::Primary;
        key(&mut app, Key::Enter, T0 + 10);
        assert!(app.timer_active());
        app.focus = Focus::None;
        let mut seen = Vec::new();
        for _ in 0..8 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::Add,
                Focus::Row,
                Focus::DoneFold,
                Focus::Primary,
                Focus::Secondary,
                Focus::StatsNav,
                Focus::FocusNav,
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
        assert_eq!(app.focus, Focus::Mode);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::Add);

        app.add_text = "One".to_owned();
        app.add_task(T0);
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
        for _ in 0..9 {
            press_tab(&mut app, false);
            seen.push(app.focus);
        }
        assert_eq!(
            seen,
            vec![
                Focus::SettingsTheme,
                Focus::SettingsMotion,
                Focus::SettingsSound,
                Focus::SettingsNotifications,
                Focus::SettingsGoal,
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
        assert_eq!(app.focus, Focus::FocusNav);
        assert_eq!(app.copied_until, None);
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
        assert_eq!(app.focus, Focus::FocusModeTask);
        assert_eq!(app.selected, Some(3));

        app.close_focus_view();
        app.toggle_done(2, T0 + 2);
        app.selected = Some(2);
        app.open_focus_view(T0 + 3);
        assert_eq!(app.focus, Focus::FocusModeTask);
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

        app.focus = Focus::FocusNav;
        key(&mut app, Key::Space, T0 + 3);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        key(&mut app, Key::Escape, T0 + 4);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::FocusNav);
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
        assert_eq!(app.focus, Focus::FocusNav);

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
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::ArrowRight, T0 + 3);
        assert_eq!(app.stats_range, StatsRange::Today);
        key(&mut app, Key::ArrowLeft, T0 + 4);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::ArrowLeft, T0 + 5);
        assert_eq!(app.stats_range, StatsRange::SevenDays);
        key(&mut app, Key::ArrowLeft, T0 + 6);
        assert_eq!(app.stats_range, StatsRange::Today);

        key(&mut app, Key::Enter, T0 + 7);
        assert_eq!(app.stats_range, StatsRange::SevenDays);
        key(&mut app, Key::Space, T0 + 8);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::Space, T0 + 9);
        assert_eq!(app.stats_range, StatsRange::Today);

        key(&mut app, Key::Escape, T0 + 10);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);
        assert_eq!(app.stats_range, StatsRange::Today);

        app.open_stats(T0 + 11);
        app.set_stats_range(StatsRange::AllTime);
        assert_eq!(app.stats_range, StatsRange::AllTime);
        key(&mut app, Key::Enter, T0 + 12);
        assert_eq!(app.view, View::Main);
        assert_eq!(app.focus, Focus::StatsNav);

        app.open_stats(T0 + 13);
        key(&mut app, Key::Space, T0 + 14);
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
    fn focus_view_picker_keys_start_pause_stop_and_cycle() {
        let (mut app, root) = app_with_tasks("focus-keys");
        app.selected = Some(2);
        app.open_focus_view(T0);
        assert_eq!(app.view, View::FocusMode);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeTask);
        key(&mut app, Key::ArrowUp, T0 + 1);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::ArrowDown, T0 + 2);
        assert_eq!(app.selected, Some(2));
        key(&mut app, Key::ArrowUp, T0 + 3);
        assert_eq!(app.selected, Some(3));
        key(&mut app, Key::Enter, T0 + 4);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.task_id, Some(3));
        assert_eq!(app.focus, Focus::FocusModePrimary);

        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeSecondary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModeSecondary);
        press_tab(&mut app, true);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        key(&mut app, Key::Space, T0 + 10);
        assert_eq!(app.state.timer.status, Status::Paused);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeSecondary);

        key(&mut app, Key::Space, T0 + 20);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModeTask);
        press_tab(&mut app, false);
        assert_eq!(app.focus, Focus::FocusModePrimary);

        app.focus = Focus::FocusModeTask;
        app.selected = None;
        key(&mut app, Key::Space, T0 + 30);
        assert_eq!(app.state.timer.status, Status::Idle);
        assert_eq!(app.focus, Focus::FocusModeTask);

        app.selected = Some(2);
        app.focus = Focus::FocusModePrimary;
        key(&mut app, Key::Space, T0 + 31);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.state.timer.task_id, Some(2));
        app.stop_timer(T0 + 40);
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
        assert!(!press(&mut app, Key::Tab, Modifiers::SHIFT, due));
        assert_eq!(app.focus, Focus::FocusModeBreak);
        key(&mut app, Key::Space, due);
        assert_eq!(app.state.timer.phase, Phase::Break);
        assert_eq!(app.state.timer.status, Status::Running);
        assert_eq!(app.focus, Focus::FocusModePrimary);
        assert_eq!(app.state.sessions.len(), 1);
        assert_eq!(app.state.sessions[0].secs, crate::timer::FLOW_BREAK_CUE);
        assert_eq!(app.state.sessions[0].mode, Mode::Flowtime);

        press_tab(&mut app, true);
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
        assert_eq!(app.focus, Focus::FocusModeTask);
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
}
