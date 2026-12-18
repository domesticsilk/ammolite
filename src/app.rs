use crate::model::{LoadOutcome, StateFile, Store, Task, Theme};
use crate::timer::{self, Mode, Notice, Status, Timer};

pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    None,
    Add,
    Row,
    DoneFold,
    Mode,
    Stepper,
    Primary,
    Secondary,
    Theme,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub task_id: u64,
    pub text: String,
}

#[derive(Debug)]
pub struct App {
    pub state: StateFile,
    pub store: Store,
    pub selected: Option<u64>,
    pub add_text: String,
    pub focus: Focus,
    pub editing: Option<Edit>,
    pub done_open: bool,
    pub banner: Option<String>,
    pub save_error: Option<String>,
    pub notice: Option<Notice>,
    pub edit_focus_pending: bool,
    pub(crate) last_theme: Option<Theme>,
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
            add_text: String::new(),
            focus: Focus::None,
            editing: None,
            done_open: false,
            banner,
            save_error: None,
            notice: None,
            edit_focus_pending: false,
            last_theme: None,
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
        let trimmed = self.add_text.trim();
        if trimmed.is_empty() {
            return;
        }
        let title: String = trimmed.chars().take(120).collect();
        let id = self.state.next_id;
        self.state.next_id = self.state.next_id.saturating_add(1);
        self.state.tasks.insert(
            0,
            Task {
                id,
                title,
                done: false,
                created_at: now,
                logged_secs: 0,
                pomodoros: 0,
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
        task.done = !task.done;
        let now_done = task.done;
        if self.editing.as_ref().is_some_and(|e| e.task_id == id) {
            self.editing = None;
            self.edit_focus_pending = false;
        }
        if now_done && self.selected == Some(id) {
            self.selected = self.first_open();
        }
        self.save();
    }

    pub fn delete_task(&mut self, id: u64, _now: i64) {
        if !self.state.tasks.iter().any(|t| t.id == id) {
            return;
        }
        let active = self.timer_active();
        let bound = active && self.state.timer.task_id == Some(id);
        if active && !bound {
            return;
        }
        if bound {
            self.state.timer =
                Timer::for_mode(self.state.settings.mode, self.state.settings.countdown_secs);
            self.notice = None;
        }
        let was_selected = self.selected == Some(id);
        self.state.tasks.retain(|t| t.id != id);
        if self.editing.as_ref().is_some_and(|e| e.task_id == id) {
            self.editing = None;
            self.edit_focus_pending = false;
        }
        if was_selected {
            self.selected = self.first_open();
        }
        self.save();
    }

    pub fn select_task(&mut self, id: u64) {
        if self.timer_active() {
            return;
        }
        if self.state.tasks.iter().any(|t| t.id == id && !t.done) {
            self.selected = Some(id);
        }
    }

    pub fn start_edit(&mut self, id: u64) {
        if self.timer_active() {
            return;
        }
        if let Some(task) = self.state.tasks.iter().find(|t| t.id == id && !t.done) {
            self.editing = Some(Edit {
                task_id: id,
                text: task.title.clone(),
            });
            self.edit_focus_pending = true;
        }
    }

    pub fn commit_edit(&mut self, _now: i64) {
        if self.timer_active() {
            self.cancel_edit();
            return;
        }
        let Some(edit) = self.editing.take() else {
            return;
        };
        self.edit_focus_pending = false;
        let title: String = edit.text.trim().chars().take(120).collect();
        if title.is_empty() {
            return;
        }
        if let Some(task) = self.state.tasks.iter_mut().find(|t| t.id == edit.task_id) {
            if task.title != title {
                task.title = title;
                self.save();
            }
        }
    }

    pub fn cancel_edit(&mut self) {
        self.editing = None;
        self.edit_focus_pending = false;
    }

    pub fn toggle_primary(&mut self, now: i64) {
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

    pub fn toggle_theme(&mut self) {
        self.state.settings.theme = match self.state.settings.theme {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        };
        self.save();
    }

    pub fn tick(&mut self, now: i64) {
        if self.state.timer.status == Status::Running {
            let notices = timer::advance(&mut self.state, now);
            if let Some(notice) = notices.last() {
                self.notice = Some(*notice);
                self.save();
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
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = unix_now();
        self.tick(now);
        let title = window_title(self, now);
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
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
    use crate::timer::{Mode, Notice, Phase, POMODORO_WORK};
    use std::path::PathBuf;

    const T0: i64 = 1_700_000_000;

    fn temp_store(name: &str) -> (Store, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "ammolite-test-app-{}-{name}",
            std::process::id()
        ));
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
        assert_eq!(task.title.chars().collect::<Vec<_>>(), input.chars().take(120).collect::<Vec<_>>());
        // Second add prepends and does not replace the existing selection.
        assert_eq!(app.state.tasks[0].id, 2);
        assert_eq!(app.selected, Some(1));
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
        });
        app.state.tasks.push(Task {
            id: 2,
            title: "Keep".to_owned(),
            done: false,
            created_at: T0,
            logged_secs: 0,
            pomodoros: 0,
        });
        app.state.next_id = 3;
        app.selected = Some(2);
        app.delete_task(1, T0 + 5);
        assert_eq!(app.selected, Some(2));
        assert_eq!(app.state.tasks.len(), 1);
        assert_eq!(app.state.tasks[0].id, 2);
        cleanup(&root);
    }
}
