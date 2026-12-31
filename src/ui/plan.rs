use std::collections::HashMap;

use chrono::NaiveDate;
use egui::accesskit::Role;
use egui::scroll_area::ScrollBarVisibility;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    pos2, vec2, Align, Color32, CornerRadius, CursorIcon, Frame, Id, Key, LayerId, Order, Pos2,
    Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, WidgetInfo,
};

use crate::app::{App, Focus, TransferStatus};
use crate::model::Task;
use crate::motion;
use crate::plan::{self, DayPlan, PlanTarget, WeekPlan};
use crate::schedule;
use crate::tags;
use crate::theme::{self, Palette, Weight};
use crate::ui::ledger;
use crate::ui::widgets;

const WIDE_BREAKPOINT: f32 = 780.0;
const THREE_COL_BREAKPOINT: f32 = 960.0;
const LOCK_HINT: &str = "Stop the timer to change tasks";
const ROW_MIN_H_WIDE: f32 = 44.0;
const ROW_MIN_H_FULL: f32 = 48.0;
const DAY_BODY_MIN_H: f32 = 220.0;
const TRAY_BODY_MIN_H: f32 = 64.0;
const STRIP_H: f32 = 64.0;
const NAV_BTN_H: f32 = 44.0;
const ADD_HINT: &str = "Add a task… #tag t1.5h";
const EXPORT_TOOLTIP: &str =
    "Export this week and open overdue tasks as JSON. Excludes unscheduled and archived tasks.";
const IMPORT_TOOLTIP: &str =
    "Import a weekly plan JSON file and merge into your tasks. Duplicates are skipped.";
const IMPORT_LOCK_TOOLTIP: &str = "Stop the timer before importing.";

struct FrameCtx<'a> {
    today: NaiveDate,
    monday: NaiveDate,
    goal_mins: u32,
    timer_active: bool,
    bound_task_id: Option<u64>,
    selected: Option<u64>,
    done_selected: Option<u64>,
    focus: Focus,
    dragging_id: Option<u64>,
    hovered_target: Option<PlanTarget>,
    reduced: bool,
    add_target: Option<PlanTarget>,
    plan_scroll_to: Option<NaiveDate>,
    window_width: f32,
    overdue_count: usize,
    tasks: &'a HashMap<u64, Task>,
    p: &'a Palette,
}

#[derive(Default)]
struct PlanActions {
    shift_week: Option<i32>,
    go_today: bool,
    export_plan: bool,
    import_plan: bool,
    carry_over: bool,
    toggle_done: Option<u64>,
    select_task: Option<u64>,
    open_details: Option<u64>,
    open_add: Option<PlanTarget>,
    close_add: bool,
    submit_add: bool,
    toggle_overdue: bool,
    toggle_unscheduled: bool,
    scroll_to: Option<NaiveDate>,
    clear_scroll_to: bool,
    start_drag: Option<u64>,
    reveal_rect: Option<Rect>,
}

struct ComposerState<'a> {
    text: &'a mut String,
    focus_pending: &'a mut bool,
}

#[derive(Clone, Copy)]
enum RowKind {
    WideDay { compact: bool, in_today: bool },
    Full { overdue: bool },
}

pub fn plan_view(ui: &mut Ui, app: &mut App, now: i64, width: f32, window_width: f32, p: &Palette) {
    let prev_zones = std::mem::take(&mut app.plan_zones);
    let ctx = ui.ctx().clone();
    let pointer_pos = ctx.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()));
    let primary_released = ctx.input(|i| i.pointer.primary_released());
    let esc_pressed = ctx.input(|i| i.key_pressed(Key::Escape));

    let mut cancelled_drag = false;
    if app.plan_drag.is_some() && esc_pressed {
        app.plan_drag = None;
        cancelled_drag = true;
    }

    let today = schedule::local_date(now);
    let monday = plan::week_monday(today, app.plan_week_offset);
    let goal_mins = app.state.settings.daily_goal_mins;
    let timer_active = app.timer_active();
    let bound_task_id = if timer_active {
        app.state.timer.task_id
    } else {
        None
    };
    let dragging_id = app.plan_drag;
    let week = plan::group_week(&app.state.tasks, monday, today);
    let overdue_count = plan::overdue_ids(&app.state.tasks, today).len();
    let tasks = collect_tasks(&app.state.tasks, &week, dragging_id);
    let hovered_target = dragging_id.and(pointer_pos).and_then(|pos| {
        prev_zones
            .iter()
            .find(|(_, rect)| rect.contains(pos))
            .map(|(target, _)| *target)
    });

    if dragging_id.is_some() {
        ctx.set_cursor_icon(CursorIcon::Grabbing);
    }

    let frame = FrameCtx {
        today,
        monday,
        goal_mins,
        timer_active,
        bound_task_id,
        selected: app.selected,
        done_selected: app.done_selected,
        focus: app.focus,
        dragging_id,
        hovered_target,
        reduced: motion::reduced(&ctx),
        add_target: app.plan_add_target,
        plan_scroll_to: app.plan_scroll_to,
        window_width,
        overdue_count,
        tasks: &tasks,
        p,
    };

    let progress = crate::ui::view_entry(&ctx, "plan");
    let mut actions = PlanActions::default();
    let mut zones: Vec<(PlanTarget, Rect)> = Vec::new();
    let mut composer = ComposerState {
        text: &mut app.plan_add_text,
        focus_pending: &mut app.plan_add_focus_pending,
    };
    let overdue_open = app.plan_overdue_open;
    let unscheduled_open = app.plan_unscheduled_open;
    let plan_status = app.plan_status.as_ref();
    let week_empty = week.days.iter().all(|d| d.task_ids.is_empty());

    if window_width >= WIDE_BREAKPOINT {
        ScrollArea::vertical()
            .id_salt("plan_scroll")
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(width);
                ui.multiply_opacity(progress);
                ui.add_space(18.0);
                draw_wide_header(ui, &frame, width, week_empty, &mut actions);
                if let Some(status) = plan_status {
                    ui.add_space(6.0);
                    draw_plan_status(ui, status, width, p);
                }
                ui.add_space(12.0);
                if frame.overdue_count > 0 {
                    draw_overdue_wide(ui, &frame, &week.overdue, overdue_open, width, &mut actions);
                    ui.add_space(14.0);
                }
                draw_wide_grid(
                    ui,
                    &frame,
                    &week,
                    width,
                    &mut composer,
                    &mut actions,
                    &mut zones,
                );
                ui.add_space(14.0);
                draw_unscheduled_wide(
                    ui,
                    &frame,
                    &week.unscheduled,
                    width,
                    &mut composer,
                    &mut actions,
                    &mut zones,
                );
                ui.add_space(20.0);
            });
    } else {
        let strip_zone_start = zones.len();
        draw_narrow_header(ui, &frame, width, &mut actions);
        draw_narrow_actions(ui, &frame, width, &mut actions);
        if let Some(status) = plan_status {
            draw_plan_status(ui, status, width, p);
            ui.add_space(6.0);
        }
        draw_narrow_strip(ui, &frame, &week, width, &mut actions, &mut zones);
        let strip_rect = Rect::from_min_max(
            pos2(ui.min_rect().left(), ui.cursor().top()),
            pos2(ui.min_rect().left() + width, ui.cursor().top()),
        );
        ui.painter().line_segment(
            [
                pos2(strip_rect.left(), strip_rect.top()),
                pos2(strip_rect.right(), strip_rect.top()),
            ],
            Stroke::new(1.0, p.line),
        );
        let _ = strip_zone_start;

        ScrollArea::vertical()
            .id_salt("plan_scroll")
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(width);
                ui.multiply_opacity(progress);
                if week_empty {
                    ui.add_space(10.0);
                    let galley = ui.painter().layout_no_wrap(
                        "No tasks planned this week.".to_owned(),
                        theme::font(Weight::Medium, 12.5),
                        p.ink_muted,
                    );
                    let (r, _) =
                        ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
                    ui.painter().galley(r.min, galley, p.ink_muted);
                }
                for day in &week.days {
                    draw_narrow_day(
                        ui,
                        &frame,
                        day,
                        width,
                        &mut composer,
                        &mut actions,
                        &mut zones,
                    );
                }
                if frame.overdue_count > 0 {
                    draw_overdue_narrow(
                        ui,
                        &frame,
                        &week.overdue,
                        overdue_open,
                        width,
                        &mut actions,
                    );
                }
                draw_unscheduled_narrow(
                    ui,
                    &frame,
                    &week.unscheduled,
                    unscheduled_open,
                    width,
                    &mut composer,
                    &mut actions,
                    &mut zones,
                );
                ui.add_space(20.0);
            });
    }

    if !cancelled_drag && app.plan_add_target.is_some() && esc_pressed && actions.close_add {
        app.plan_add_target = None;
        app.plan_add_text.clear();
        app.plan_add_focus_pending = false;
    }

    apply_actions(app, ui, now, actions);

    if let Some(drag_id) = app.plan_drag {
        if primary_released {
            if let Some(pos) = pointer_pos {
                if let Some((target, _)) = zones.iter().find(|(_, rect)| rect.contains(pos)) {
                    app.move_task_to_plan(drag_id, *target);
                }
            }
            app.plan_drag = None;
        } else if let Some(pos) = pointer_pos {
            paint_drag_ghost(&ctx, &tasks, drag_id, pos, p);
        }
    }

    app.plan_zones = zones;
}

fn collect_tasks(all: &[Task], week: &WeekPlan, drag_id: Option<u64>) -> HashMap<u64, Task> {
    let mut map = HashMap::new();
    let by_id: HashMap<u64, &Task> = all.iter().map(|t| (t.id, t)).collect();
    for id in week
        .overdue
        .iter()
        .chain(week.unscheduled.iter())
        .chain(week.days.iter().flat_map(|d| d.task_ids.iter()))
        .copied()
        .chain(drag_id)
    {
        if let Some(task) = by_id.get(&id) {
            map.entry(id).or_insert_with(|| (*task).clone());
        }
    }
    map
}

fn apply_actions(app: &mut App, ui: &Ui, now: i64, actions: PlanActions) {
    if let Some(delta) = actions.shift_week {
        app.plan_shift_week(delta);
    }
    if actions.go_today {
        app.plan_go_today();
    }
    if actions.export_plan {
        app.plan_export_dialog(now);
    }
    if actions.import_plan {
        app.plan_import_dialog(now);
    }
    if actions.carry_over {
        app.carry_over_overdue(now);
    }
    if actions.toggle_overdue {
        app.plan_overdue_open = !app.plan_overdue_open;
    }
    if actions.toggle_unscheduled {
        app.plan_unscheduled_open = !app.plan_unscheduled_open;
    }
    if let Some(date) = actions.scroll_to {
        app.plan_scroll_to = Some(date);
    } else if actions.clear_scroll_to {
        app.plan_scroll_to = None;
    }
    if let Some(id) = actions.select_task {
        app.select_task(id);
    }
    if let Some(id) = actions.toggle_done {
        app.toggle_done(id, now);
    }
    if let Some(id) = actions.open_details {
        app.selected = Some(id);
        app.open_task_details(now);
    }
    if actions.close_add {
        app.plan_add_target = None;
        app.plan_add_text.clear();
        app.plan_add_focus_pending = false;
    }
    if let Some(target) = actions.open_add {
        if app.plan_add_target != Some(target) {
            app.plan_add_text.clear();
        }
        app.plan_add_target = Some(target);
        app.plan_add_focus_pending = true;
    }
    if actions.submit_add && app.add_plan_task(now) {
        app.plan_add_focus_pending = true;
    }
    if let Some(id) = actions.start_drag {
        if !app.timer_active() {
            app.plan_drag = Some(id);
        }
    }
    if app.reveal_pending {
        if let Some(rect) = actions.reveal_rect {
            app.reveal_focus(ui, rect);
        }
    }
}

fn draw_wide_header(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    width: f32,
    week_empty: bool,
    actions: &mut PlanActions,
) {
    let (row, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
    let title_g = ui.painter().layout_no_wrap(
        "Plan".to_owned(),
        theme::font(Weight::Semibold, 24.0),
        f.p.ink,
    );
    let title_pos = pos2(row.left(), row.center().y - title_g.size().y * 0.5);
    ui.painter().galley(title_pos, title_g.clone(), f.p.ink);

    let range = plan::range_label(f.monday, f.today);
    let range_g =
        ui.painter()
            .layout_no_wrap(range, theme::font(Weight::Medium, 12.5), f.p.ink_muted);
    let range_x = title_pos.x + title_g.size().x + 12.0;
    let range_pos = pos2(range_x, row.center().y - range_g.size().y * 0.5 + 2.0);
    ui.painter()
        .galley(range_pos, range_g.clone(), f.p.ink_muted);

    let nav_right = row.right();
    let right_w = draw_wide_header_controls(ui, f, nav_right, row.top(), actions);

    if week_empty {
        let empty_x = range_pos.x + range_g.size().x + 14.0;
        let max_w = (nav_right - right_w - 12.0) - empty_x;
        if max_w > 110.0 {
            let empty_g = ui.painter().layout_no_wrap(
                "No tasks planned this week.".to_owned(),
                theme::font(Weight::Medium, 12.5),
                f.p.ink_muted,
            );
            if empty_g.size().x <= max_w {
                ui.painter().galley(
                    pos2(empty_x, row.center().y - empty_g.size().y * 0.5 + 2.0),
                    empty_g,
                    f.p.ink_muted,
                );
            }
        }
    }
}

fn draw_wide_header_controls(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    right_x: f32,
    top_y: f32,
    actions: &mut PlanActions,
) -> f32 {
    let today_w = widgets::text_button_width(ui, "Today").max(68.0);
    let nav_w = NAV_BTN_H + 4.0 + today_w + 4.0 + NAV_BTN_H;
    let export_w = widgets::text_button_width(ui, "Export").max(NAV_BTN_H);
    let import_w = widgets::text_button_width(ui, "Import").max(NAV_BTN_H);
    let divider_gap = 10.0;
    let total_w = nav_w + divider_gap * 2.0 + 1.0 + export_w + 4.0 + import_w;
    let start_x = right_x - total_w;

    draw_week_nav_buttons(ui, f, start_x + nav_w, top_y, true, actions);

    let div_x = start_x + nav_w + divider_gap;
    ui.painter().line_segment(
        [
            pos2(div_x, top_y + 12.0),
            pos2(div_x, top_y + NAV_BTN_H - 12.0),
        ],
        Stroke::new(1.0, f.p.line),
    );

    let export_rect = Rect::from_min_size(
        pos2(div_x + 1.0 + divider_gap, top_y),
        vec2(export_w, NAV_BTN_H),
    );
    let import_rect = Rect::from_min_size(
        pos2(export_rect.right() + 4.0, top_y),
        vec2(import_w, NAV_BTN_H),
    );
    draw_plan_transfer_buttons(ui, f, export_rect, import_rect, actions);
    total_w
}

fn draw_narrow_header(ui: &mut Ui, f: &FrameCtx<'_>, width: f32, actions: &mut PlanActions) {
    let (row, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
    let nav_w = draw_week_nav_buttons(ui, f, row.right(), row.top(), false, actions);
    let max_label_w = (width - nav_w - 8.0).max(40.0);
    let full = plan::range_label(f.monday, f.today);
    let mut g = ui.painter().layout_no_wrap(
        full.clone(),
        theme::font(Weight::Medium, 12.5),
        f.p.ink_muted,
    );
    if g.size().x > max_label_w {
        let compact = full.strip_prefix("Week of ").unwrap_or(&full).to_owned();
        g = single_line_galley(
            ui,
            compact,
            theme::font(Weight::Medium, 12.5),
            f.p.ink_muted,
            max_label_w,
        );
    }
    ui.painter().galley(
        pos2(row.left(), row.center().y - g.size().y * 0.5),
        g,
        f.p.ink_muted,
    );
}

fn draw_narrow_actions(ui: &mut Ui, f: &FrameCtx<'_>, width: f32, actions: &mut PlanActions) {
    let (row, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
    let export_w = widgets::text_button_width(ui, "Export").max(NAV_BTN_H);
    let import_w = widgets::text_button_width(ui, "Import").max(NAV_BTN_H);
    let export_rect = Rect::from_min_size(row.min, vec2(export_w, NAV_BTN_H));
    let import_rect = Rect::from_min_size(
        pos2(export_rect.right() + 4.0, row.top()),
        vec2(import_w, NAV_BTN_H),
    );
    draw_plan_transfer_buttons(ui, f, export_rect, import_rect, actions);
    let used_w = import_rect.right() - row.left();
    let max_hint_w = width - used_w - 12.0;
    if max_hint_w > 40.0 {
        let hint_g = ui.painter().layout_no_wrap(
            "Week + overdue".to_owned(),
            theme::font(Weight::Medium, 11.5),
            f.p.ink_muted,
        );
        if hint_g.size().x <= max_hint_w {
            ui.painter().galley(
                pos2(
                    row.right() - hint_g.size().x,
                    row.center().y - hint_g.size().y * 0.5,
                ),
                hint_g,
                f.p.ink_muted,
            );
        }
    }
}

fn draw_plan_transfer_buttons(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    export_rect: Rect,
    import_rect: Rect,
    actions: &mut PlanActions,
) {
    if draw_plan_action_btn(
        ui,
        export_rect,
        "plan_export",
        "Export",
        "Export weekly plan",
        EXPORT_TOOLTIP,
        true,
        f.focus == Focus::PlanExport,
        f.p,
        actions,
    ) {
        actions.export_plan = true;
    }
    let import_enabled = !f.timer_active;
    let import_tip = if import_enabled {
        IMPORT_TOOLTIP
    } else {
        IMPORT_LOCK_TOOLTIP
    };
    if draw_plan_action_btn(
        ui,
        import_rect,
        "plan_import",
        "Import",
        "Import weekly plan",
        import_tip,
        import_enabled,
        f.focus == Focus::PlanImport,
        f.p,
        actions,
    ) {
        actions.import_plan = true;
    }
}

fn draw_plan_status(ui: &mut Ui, status: &TransferStatus, width: f32, p: &Palette) {
    let (text, color) = match status {
        TransferStatus::Ok(msg) => (msg.as_str(), p.ink_muted),
        TransferStatus::Err(msg) => (msg.as_str(), p.danger),
    };
    let galley = ui.painter().layout(
        text.to_owned(),
        theme::font(Weight::Medium, 12.5),
        color,
        width,
    );
    let height = galley.size().y.max(16.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().galley(rect.min, galley, color);
}

fn draw_week_nav_buttons(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    right_x: f32,
    top_y: f32,
    wide: bool,
    actions: &mut PlanActions,
) -> f32 {
    let today_min = if wide { 68.0 } else { 60.0 };
    let today_w = widgets::text_button_width(ui, "Today").max(today_min);
    let total_w = NAV_BTN_H + 4.0 + today_w + 4.0 + NAV_BTN_H;
    let prev_rect = Rect::from_min_size(pos2(right_x - total_w, top_y), vec2(NAV_BTN_H, NAV_BTN_H));
    let today_rect = Rect::from_min_size(
        pos2(prev_rect.right() + 4.0, top_y),
        vec2(today_w, NAV_BTN_H),
    );
    let next_rect = Rect::from_min_size(
        pos2(today_rect.right() + 4.0, top_y),
        vec2(NAV_BTN_H, NAV_BTN_H),
    );

    if draw_nav_chevron_btn(
        ui,
        prev_rect,
        "plan_prev",
        true,
        "Previous week",
        f.focus == Focus::PlanPrev,
        f.p,
        actions,
    ) {
        actions.shift_week = Some(-1);
    }
    if draw_nav_text_btn(
        ui,
        today_rect,
        "plan_today",
        "Today",
        "Go to today",
        f.focus == Focus::PlanToday,
        f.p,
        actions,
    ) {
        actions.go_today = true;
    }
    if draw_nav_chevron_btn(
        ui,
        next_rect,
        "plan_next",
        false,
        "Next week",
        f.focus == Focus::PlanNext,
        f.p,
        actions,
    ) {
        actions.shift_week = Some(1);
    }
    total_w
}

#[allow(clippy::too_many_arguments)]
fn draw_nav_chevron_btn(
    ui: &mut Ui,
    rect: Rect,
    id_key: &'static str,
    left: bool,
    a11y: &'static str,
    focused: bool,
    p: &Palette,
    actions: &mut PlanActions,
) -> bool {
    let id = Id::unique(id_key);
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, a11y));
    let (ht, pt) = widgets::state_times(
        ui.ctx(),
        id,
        resp.hovered(),
        resp.is_pointer_button_down_on(),
    );
    let bg = motion::mix_state(
        p.bg,
        p.surface,
        widgets::mix(p.surface, p.line, 0.5),
        ht,
        pt,
    );
    if ht > 0.0 || pt > 0.0 {
        ui.painter()
            .rect_filled(rect.shrink(2.0), CornerRadius::same(widgets::CORNER), bg);
    }
    let stroke_col = widgets::mix(p.ink_muted, p.ink, ht);
    let c = rect.center();
    let dir = if left { -1.0 } else { 1.0 };
    let pts = [
        pos2(c.x - dir * 3.0, c.y - 5.5),
        pos2(c.x + dir * 2.5, c.y),
        pos2(c.x - dir * 3.0, c.y + 5.5),
    ];
    let st = Stroke::new(1.6, stroke_col);
    ui.painter().line_segment([pts[0], pts[1]], st);
    ui.painter().line_segment([pts[1], pts[2]], st);
    if focused {
        paint_focus_ring(ui.painter(), rect.shrink(1.0), p);
        actions.reveal_rect = Some(rect);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

#[allow(clippy::too_many_arguments)]
fn draw_nav_text_btn(
    ui: &mut Ui,
    rect: Rect,
    id_key: &'static str,
    label: &'static str,
    a11y: &'static str,
    focused: bool,
    p: &Palette,
    actions: &mut PlanActions,
) -> bool {
    draw_plan_action_btn(
        ui, rect, id_key, label, a11y, None, true, focused, p, actions,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_plan_action_btn(
    ui: &mut Ui,
    rect: Rect,
    id_key: &'static str,
    label: &'static str,
    a11y: &'static str,
    tooltip: impl Into<Option<&'static str>>,
    enabled: bool,
    focused: bool,
    p: &Palette,
    actions: &mut PlanActions,
) -> bool {
    let id = Id::unique(id_key);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sense);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, a11y));
    let (ht, pt) = if enabled {
        widgets::state_times(
            ui.ctx(),
            id,
            resp.hovered(),
            resp.is_pointer_button_down_on(),
        )
    } else {
        (0.0, 0.0)
    };
    let bg = motion::mix_state(
        p.bg,
        p.surface,
        widgets::mix(p.surface, p.line, 0.5),
        ht,
        pt,
    );
    if ht > 0.0 || pt > 0.0 {
        ui.painter()
            .rect_filled(rect.shrink(2.0), CornerRadius::same(widgets::CORNER), bg);
    }
    let text_col = if enabled {
        widgets::mix(p.ink_muted, p.ink, ht.max(f32::from(focused)))
    } else {
        p.ink_muted
    };
    let weight = if enabled {
        Weight::Semibold
    } else {
        Weight::Medium
    };
    let g = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::font(weight, 13.5), text_col);
    ui.painter().galley(
        pos2(
            rect.center().x - g.size().x * 0.5,
            rect.center().y - g.size().y * 0.5,
        ),
        g,
        text_col,
    );
    if enabled && focused {
        paint_focus_ring(ui.painter(), rect.shrink(1.0), p);
        actions.reveal_rect = Some(rect);
    }
    let resp = match tooltip.into() {
        Some(text) => resp.on_hover_text(text),
        None => resp,
    };
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}

fn draw_narrow_strip(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    week: &WeekPlan,
    width: f32,
    actions: &mut PlanActions,
    zones: &mut Vec<(PlanTarget, Rect)>,
) {
    let (strip_rect, _) = ui.allocate_exact_size(vec2(width, STRIP_H), Sense::hover());
    let edges = snapped_edges(strip_rect.left(), width);

    for (i, day) in week.days.iter().enumerate() {
        let cell = Rect::from_min_max(
            pos2(edges[i], strip_rect.top()),
            pos2(edges[i + 1], strip_rect.bottom()),
        );
        let target = PlanTarget::Day(day.date);
        zones.push((target, cell));

        let is_today = day.date == f.today;
        let is_past = day.date < f.today;
        let is_drop = f.hovered_target == Some(target);
        let id = Id::unique(("plan_strip", plan::day_key(day.date)));
        let resp = ui.interact(cell, id, Sense::click());
        let summary = day_a11y_summary(day, f.today, f.goal_mins);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, summary.clone()));
        let (ht, _) = widgets::state_times(
            ui.ctx(),
            id,
            resp.hovered(),
            resp.is_pointer_button_down_on(),
        );

        let base_bg = if is_today { f.p.surface } else { f.p.bg };
        let fill = if is_drop {
            if is_today {
                f.p.bg
            } else {
                f.p.surface
            }
        } else {
            widgets::mix(
                base_bg,
                if is_today { f.p.bg } else { f.p.surface },
                ht * 0.5,
            )
        };
        ui.painter().rect_filled(cell, CornerRadius::ZERO, fill);
        if is_today {
            let bar = Rect::from_min_max(
                pos2(cell.left() + 1.0, cell.top()),
                pos2(cell.right() - 1.0, cell.top() + 2.0),
            );
            ui.painter()
                .rect_filled(bar, CornerRadius::ZERO, f.p.accent);
        }
        if is_drop {
            ui.painter().rect_stroke(
                cell.shrink(1.0),
                CornerRadius::ZERO,
                Stroke::new(2.0, f.p.accent),
                StrokeKind::Inside,
            );
        }
        if i > 0 {
            ui.painter().line_segment(
                [
                    pos2(cell.left(), cell.top() + 8.0),
                    pos2(cell.left(), cell.bottom() - 8.0),
                ],
                Stroke::new(1.0, f.p.line),
            );
        }

        let wd_col = if is_today { f.p.accent } else { f.p.ink_muted };
        let num_col = if is_past { f.p.ink_muted } else { f.p.ink };
        let wd_g = ui.painter().layout_no_wrap(
            plan::weekday_two(day.date).to_owned(),
            theme::font(Weight::Semibold, 11.5),
            wd_col,
        );
        let num_g = ui.painter().layout_no_wrap(
            day.date
                .format("%d")
                .to_string()
                .trim_start_matches('0')
                .to_owned(),
            theme::mono(Weight::Semibold, 16.0),
            num_col,
        );

        let top_y = cell.top() + 8.0;
        ui.painter().galley(
            pos2(cell.center().x - wd_g.size().x * 0.5, top_y),
            wd_g,
            wd_col,
        );
        ui.painter().galley(
            pos2(cell.center().x - num_g.size().x * 0.5, top_y + 15.0),
            num_g,
            num_col,
        );

        let bar_y = top_y + 39.0;
        let hpad = if cell.width() < 50.0 {
            4.0
        } else if cell.width() < 58.0 {
            5.0
        } else {
            6.0
        };
        let inner_w = (cell.width() - hpad * 2.0).max(16.0);
        if let Some((filled, over)) = plan::mini_capacity(day.load_mins, f.goal_mins) {
            let gap = if cell.width() < 54.0 { 1.5 } else { 2.0 };
            let bw = ((inner_w - 5.0 * gap) / 6.0).max(2.0);
            let start_x = cell.center().x - (bw * 6.0 + gap * 5.0) * 0.5;
            paint_blocks(
                ui.painter(),
                pos2(start_x, bar_y),
                6,
                bw,
                4.0,
                gap,
                filled,
                over,
                f.p,
            );
        } else if !day.task_ids.is_empty() {
            let dot = Rect::from_center_size(pos2(cell.center().x, bar_y + 2.0), vec2(4.0, 4.0));
            ui.painter()
                .rect_filled(dot, CornerRadius::same(1), f.p.ink_muted);
        }

        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            actions.scroll_to = Some(day.date);
        }
    }
}

fn draw_wide_grid(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    week: &WeekPlan,
    width: f32,
    composer: &mut ComposerState<'_>,
    actions: &mut PlanActions,
    zones: &mut Vec<(PlanTarget, Rect)>,
) {
    let left = ui.cursor().left();
    let top = ui.cursor().top();
    let edges = snapped_edges(left, width);
    let compact = f.window_width < THREE_COL_BREAKPOINT;
    let pad_l = if compact { 8.0 } else { 10.0 };
    let pad_r = if compact { 6.0 } else { 10.0 };

    let mut max_load_h: f32 = 16.0;
    let mut any_unest = false;
    let mut load_galleys = Vec::with_capacity(7);
    for (i, day) in week.days.iter().enumerate() {
        let col_w = edges[i + 1] - edges[i];
        let inner_w = (col_w - pad_l - pad_r).max(40.0);
        let g = layout_load_readout(
            ui,
            day.load_mins,
            f.goal_mins,
            day.date < f.today,
            inner_w,
            f.p,
        );
        if let Some(ref gal) = g {
            max_load_h = max_load_h.max(gal.size().y);
        }
        if day.without_estimate > 0 {
            any_unest = true;
        }
        load_galleys.push(g);
    }

    let header_h = 12.0
        + 16.0
        + 26.0
        + if f.goal_mins > 0 {
            8.0 + 6.0 + 5.0
        } else {
            6.0
        }
        + max_load_h
        + if any_unest { 14.0 } else { 0.0 }
        + 10.0;

    // Pre-pass: measure column body heights so all 7 columns share one calm grid height.
    let mut max_body_h = DAY_BODY_MIN_H;
    for (i, day) in week.days.iter().enumerate() {
        let col_w = edges[i + 1] - edges[i];
        let mut h = 0.0;
        for id in &day.task_ids {
            if let Some(task) = f.tasks.get(id) {
                let kind = RowKind::WideDay {
                    compact,
                    in_today: day.date == f.today,
                };
                let is_sel = is_row_selected(task, f.selected, f.done_selected);
                h += measure_row_height(ui, task, col_w, kind, is_sel, f);
            }
        }
        if day.task_ids.is_empty() {
            h += 38.0;
        }
        h += 8.0;
        let composer_open = f.add_target == Some(PlanTarget::Day(day.date));
        h += if composer_open && col_w < 210.0 {
            92.0
        } else {
            NAV_BTN_H + 4.0
        };
        max_body_h = max_body_h.max(h);
    }

    let total_h = header_h + max_body_h;
    let grid_rect = Rect::from_min_size(pos2(left, top), vec2(width, total_h));
    ui.painter()
        .rect_filled(grid_rect, CornerRadius::same(widgets::CORNER), f.p.bg);

    for (i, day) in week.days.iter().enumerate() {
        let col_rect = Rect::from_min_max(pos2(edges[i], top), pos2(edges[i + 1], top + total_h));
        let col_w = col_rect.width();
        let target = PlanTarget::Day(day.date);
        zones.push((target, col_rect));

        let is_today = day.date == f.today;
        let is_past = day.date < f.today;
        let is_drop = f.hovered_target == Some(target);

        let bg = if is_drop {
            if is_today {
                f.p.bg
            } else {
                f.p.surface
            }
        } else if is_today {
            f.p.surface
        } else {
            f.p.bg
        };
        ui.painter().rect_filled(col_rect, CornerRadius::ZERO, bg);
        if is_today {
            let bar = Rect::from_min_max(
                pos2(col_rect.left() + 1.0, col_rect.top()),
                pos2(col_rect.right() - 1.0, col_rect.top() + 2.0),
            );
            ui.painter()
                .rect_filled(bar, CornerRadius::ZERO, f.p.accent);
        }
        if i > 0 {
            ui.painter().line_segment(
                [
                    pos2(col_rect.left(), col_rect.top()),
                    pos2(col_rect.left(), col_rect.bottom()),
                ],
                Stroke::new(1.0, f.p.line),
            );
        }

        // Day header
        let hdr_rect = Rect::from_min_size(col_rect.min, vec2(col_w, header_h));
        let hdr_resp = ui.interact(
            hdr_rect,
            Id::unique(("plan_hdr", plan::day_key(day.date))),
            Sense::hover(),
        );
        let summary = day_a11y_summary(day, f.today, f.goal_mins);
        hdr_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, summary.clone()));
        hdr_resp.on_hover_text(summary);

        let inner_x = col_rect.left() + pad_l;
        let inner_w = (col_w - pad_l - pad_r).max(40.0);
        let wd_text = if is_today {
            if col_w < 130.0 {
                format!("{} · Today", plan::weekday_short(day.date))
            } else {
                format!("{} · Today", plan::weekday_name(day.date))
            }
        } else if col_w < 108.0 {
            plan::weekday_short(day.date).to_owned()
        } else {
            plan::weekday_name(day.date).to_owned()
        };
        let wd_col = if is_today { f.p.accent } else { f.p.ink_muted };
        let wd_g = single_line_galley(
            ui,
            wd_text,
            theme::font(Weight::Semibold, 12.5),
            wd_col,
            inner_w,
        );
        ui.painter()
            .galley(pos2(inner_x, col_rect.top() + 12.0), wd_g, wd_col);

        let num_col = if is_past { f.p.ink_muted } else { f.p.ink };
        let num_g = ui.painter().layout_no_wrap(
            day.date
                .format("%d")
                .to_string()
                .trim_start_matches('0')
                .to_owned(),
            theme::mono(Weight::Semibold, 22.0),
            num_col,
        );
        ui.painter()
            .galley(pos2(inner_x, col_rect.top() + 28.0), num_g, num_col);

        let mut hy = col_rect.top() + 54.0;
        if let Some(cap) = plan::capacity(day.load_mins, f.goal_mins) {
            hy += 8.0;
            let gap = 2.0;
            let bw = ((inner_w - 11.0 * gap) / 12.0).max(2.0);
            paint_blocks(
                ui.painter(),
                pos2(inner_x, hy),
                12,
                bw,
                6.0,
                gap,
                cap.filled,
                cap.over_blocks,
                f.p,
            );
            hy += 6.0 + 5.0;
        } else {
            hy += 6.0;
        }
        if let Some(gal) = &load_galleys[i] {
            ui.painter()
                .galley(pos2(inner_x, hy), gal.clone(), f.p.ink_muted);
        }
        hy += max_load_h;
        if day.without_estimate > 0 {
            let unest_g = layout_unestimated(ui, day.without_estimate, inner_w, f.p);
            ui.painter()
                .galley(pos2(inner_x, hy + 1.0), unest_g, f.p.ink_muted);
        }

        ui.painter().line_segment(
            [
                pos2(col_rect.left(), col_rect.top() + header_h),
                pos2(col_rect.right(), col_rect.top() + header_h),
            ],
            Stroke::new(1.0, f.p.line),
        );

        // Day rows
        let mut ry = col_rect.top() + header_h;
        let kind = RowKind::WideDay {
            compact,
            in_today: is_today,
        };
        if day.task_ids.is_empty() {
            let er = Rect::from_min_size(pos2(inner_x, ry + 12.0), vec2(inner_w, 20.0));
            draw_empty_line(ui, er, "Nothing planned.", None, f.p);
        } else {
            for (idx, id) in day.task_ids.iter().enumerate() {
                if let Some(task) = f.tasks.get(id) {
                    let is_sel = is_row_selected(task, f.selected, f.done_selected);
                    let rh = measure_row_height(ui, task, col_w, kind, is_sel, f);
                    let rrect = Rect::from_min_size(pos2(col_rect.left(), ry), vec2(col_w, rh));
                    if idx > 0 {
                        ui.painter().line_segment(
                            [
                                pos2(rrect.left() + 6.0, rrect.top()),
                                pos2(rrect.right() - 6.0, rrect.top()),
                            ],
                            Stroke::new(1.0, f.p.line),
                        );
                    }
                    draw_task_row(ui, f, task, rrect, kind, actions);
                    ry += rh;
                }
            }
        }

        // Bottom-pinned + Add or inline composer
        if f.add_target == Some(target) {
            let ch = if col_w < 210.0 { 92.0 } else { NAV_BTN_H };
            let crect = Rect::from_min_size(
                pos2(col_rect.left() + 4.0, col_rect.bottom() - ch - 4.0),
                vec2(col_w - 8.0, ch),
            );
            draw_composer_in_rect(ui, crect, target, composer, f.p, actions);
        } else {
            let add_rect = Rect::from_min_size(
                pos2(col_rect.left() + 2.0, col_rect.bottom() - NAV_BTN_H - 2.0),
                vec2(col_w - 4.0, NAV_BTN_H),
            );
            draw_add_row_btn(ui, add_rect, target, "+ Add", is_today, f.p, actions);
        }

        if is_drop {
            ui.painter().rect_stroke(
                col_rect.shrink(1.0),
                CornerRadius::ZERO,
                Stroke::new(2.0, f.p.accent),
                StrokeKind::Inside,
            );
        }
    }

    ui.painter().rect_stroke(
        grid_rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(1.0, f.p.line),
        StrokeKind::Inside,
    );
    ui.advance_cursor_after_rect(grid_rect);
}

fn draw_overdue_wide(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    ids: &[u64],
    open: bool,
    width: f32,
    actions: &mut PlanActions,
) {
    let cols = if f.window_width >= THREE_COL_BREAKPOINT {
        3
    } else {
        2
    };
    let gutter = if cols == 3 { 28.0 } else { 24.0 };
    let top = ui.cursor().top();
    let left = ui.cursor().left();

    let has_rows = !ids.is_empty();
    let show_body = open && has_rows;
    let mut body_h = 0.0;
    let col_w = (width - 24.0 - gutter * (cols - 1) as f32) / cols as f32;
    let kind = RowKind::Full { overdue: true };
    if show_body {
        let mut row_heights = Vec::new();
        for chunk in ids.chunks(cols) {
            let mut rh = ROW_MIN_H_FULL;
            for id in chunk {
                if let Some(t) = f.tasks.get(id) {
                    let sel = is_row_selected(t, f.selected, f.done_selected);
                    rh = rh.max(measure_row_height(ui, t, col_w, kind, sel, f));
                }
            }
            row_heights.push(rh);
            body_h += rh;
        }
        body_h += 4.0;
        let _ = row_heights;
    }

    let frame_rect = Rect::from_min_size(pos2(left, top), vec2(width, NAV_BTN_H + body_h));
    ui.painter()
        .rect_filled(frame_rect, CornerRadius::same(widgets::CORNER), f.p.surface);

    let hdr_rect = Rect::from_min_size(frame_rect.min, vec2(width, NAV_BTN_H));
    let (toggle_clicked, carry_clicked, carry_rect) = draw_overdue_header(
        ui,
        hdr_rect,
        "plan_overdue_fold",
        f.overdue_count,
        has_rows,
        ids.len(),
        open,
        f.focus == Focus::PlanCarryOver,
        f.timer_active,
        f.reduced,
        f.p,
    );
    if toggle_clicked {
        actions.toggle_overdue = true;
    }
    if carry_clicked {
        actions.carry_over = true;
    }
    if f.focus == Focus::PlanCarryOver {
        actions.reveal_rect = Some(carry_rect);
    }

    if show_body {
        ui.painter().line_segment(
            [
                pos2(frame_rect.left(), hdr_rect.bottom()),
                pos2(frame_rect.right(), hdr_rect.bottom()),
            ],
            Stroke::new(1.0, f.p.line),
        );
        draw_multi_col_rows(
            ui,
            f,
            ids,
            pos2(left + 12.0, hdr_rect.bottom()),
            col_w,
            cols,
            gutter,
            kind,
            actions,
        );
    }

    ui.painter().rect_stroke(
        frame_rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(1.0, f.p.line),
        StrokeKind::Inside,
    );
    ui.advance_cursor_after_rect(frame_rect);
}

fn draw_unscheduled_wide(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    ids: &[u64],
    width: f32,
    composer: &mut ComposerState<'_>,
    actions: &mut PlanActions,
    zones: &mut Vec<(PlanTarget, Rect)>,
) {
    let cols = if f.window_width >= THREE_COL_BREAKPOINT {
        3
    } else {
        2
    };
    let gutter = if cols == 3 { 28.0 } else { 24.0 };
    let col_w = (width - 24.0 - gutter * (cols - 1) as f32) / cols as f32;
    let kind = RowKind::Full { overdue: false };
    let composer_open = f.add_target == Some(PlanTarget::Unscheduled);

    let mut body_h = if ids.is_empty() {
        TRAY_BODY_MIN_H
    } else {
        let mut h = 0.0;
        for chunk in ids.chunks(cols) {
            let mut rh = ROW_MIN_H_FULL;
            for id in chunk {
                if let Some(t) = f.tasks.get(id) {
                    let sel = is_row_selected(t, f.selected, f.done_selected);
                    rh = rh.max(measure_row_height(ui, t, col_w, kind, sel, f));
                }
            }
            h += rh;
        }
        (h + 8.0).max(TRAY_BODY_MIN_H)
    };
    if composer_open {
        body_h += NAV_BTN_H + 8.0;
    }

    let left = ui.cursor().left();
    let top = ui.cursor().top();
    let tray_rect = Rect::from_min_size(pos2(left, top), vec2(width, NAV_BTN_H + body_h));
    let target = PlanTarget::Unscheduled;
    zones.push((target, tray_rect));
    let is_drop = f.hovered_target == Some(target);
    let bg = if is_drop { f.p.surface } else { f.p.bg };
    ui.painter()
        .rect_filled(tray_rect, CornerRadius::same(widgets::CORNER), bg);

    // Header
    let hdr_rect = Rect::from_min_size(tray_rect.min, vec2(width, NAV_BTN_H));
    let title_g = ui.painter().layout_no_wrap(
        "Unscheduled".to_owned(),
        theme::font(Weight::Semibold, 14.0),
        f.p.ink,
    );
    let cnt_g = ui.painter().layout_no_wrap(
        ids.len().to_string(),
        theme::mono(Weight::Medium, 12.5),
        f.p.ink_muted,
    );
    let tx = hdr_rect.left() + 14.0;
    ui.painter().galley(
        pos2(tx, hdr_rect.center().y - title_g.size().y * 0.5),
        title_g.clone(),
        f.p.ink,
    );
    let cx = tx + title_g.size().x + 10.0;
    ui.painter().galley(
        pos2(cx, hdr_rect.center().y - cnt_g.size().y * 0.5 + 1.0),
        cnt_g.clone(),
        f.p.ink_muted,
    );

    let add_w = widgets::text_button_width(ui, "+ Add").max(64.0);
    let add_rect = Rect::from_min_size(
        pos2(hdr_rect.right() - add_w - 6.0, hdr_rect.top()),
        vec2(add_w, NAV_BTN_H),
    );
    if !composer_open {
        draw_add_row_btn(ui, add_rect, target, "+ Add", is_drop, f.p, actions);
    }

    let hint = if f.dragging_id.is_some() {
        "Drop to move to Unscheduled"
    } else if ids.is_empty() {
        "Drag a task here to clear its date"
    } else {
        "Drag a task onto a day to plan it"
    };
    let hint_g = ui.painter().layout_no_wrap(
        hint.to_owned(),
        theme::font(Weight::Medium, 12.5),
        f.p.ink_muted,
    );
    let hint_x = add_rect.left() - hint_g.size().x - 12.0;
    if hint_x > cx + cnt_g.size().x + 16.0 {
        ui.painter().galley(
            pos2(hint_x, hdr_rect.center().y - hint_g.size().y * 0.5),
            hint_g,
            f.p.ink_muted,
        );
    }

    ui.painter().line_segment(
        [
            pos2(tray_rect.left(), hdr_rect.bottom()),
            pos2(tray_rect.right(), hdr_rect.bottom()),
        ],
        Stroke::new(1.0, f.p.line),
    );

    let mut by = hdr_rect.bottom();
    if composer_open {
        let crect = Rect::from_min_size(pos2(left + 12.0, by + 6.0), vec2(width - 24.0, NAV_BTN_H));
        draw_composer_in_rect(ui, crect, target, composer, f.p, actions);
        by += NAV_BTN_H + 8.0;
    }

    if ids.is_empty() {
        let er = Rect::from_min_size(pos2(left + 14.0, by + 20.0), vec2(width - 28.0, 24.0));
        draw_empty_line(
            ui,
            er,
            "No unscheduled tasks.",
            Some("Drag a task here to clear its date, or add one above."),
            f.p,
        );
    } else {
        draw_multi_col_rows(
            ui,
            f,
            ids,
            pos2(left + 12.0, by),
            col_w,
            cols,
            gutter,
            kind,
            actions,
        );
    }

    let stroke = if is_drop {
        Stroke::new(2.0, f.p.accent)
    } else {
        Stroke::new(1.0, f.p.line)
    };
    ui.painter().rect_stroke(
        tray_rect,
        CornerRadius::same(widgets::CORNER),
        stroke,
        StrokeKind::Inside,
    );
    ui.advance_cursor_after_rect(tray_rect);
}

#[allow(clippy::too_many_arguments)]
fn draw_multi_col_rows(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    ids: &[u64],
    origin: Pos2,
    col_w: f32,
    cols: usize,
    gutter: f32,
    kind: RowKind,
    actions: &mut PlanActions,
) {
    let mut y = origin.y;
    for (row_idx, chunk) in ids.chunks(cols).enumerate() {
        let mut rh = ROW_MIN_H_FULL;
        for id in chunk {
            if let Some(t) = f.tasks.get(id) {
                let sel = is_row_selected(t, f.selected, f.done_selected);
                rh = rh.max(measure_row_height(ui, t, col_w, kind, sel, f));
            }
        }
        for (c, id) in chunk.iter().enumerate() {
            let x = origin.x + c as f32 * (col_w + gutter);
            let rrect = Rect::from_min_size(pos2(x, y), vec2(col_w, rh));
            if row_idx > 0 {
                ui.painter().line_segment(
                    [
                        pos2(rrect.left(), rrect.top()),
                        pos2(rrect.right(), rrect.top()),
                    ],
                    Stroke::new(1.0, f.p.line),
                );
            }
            if let Some(task) = f.tasks.get(id) {
                draw_task_row(ui, f, task, rrect, kind, actions);
            }
        }
        y += rh;
    }
}

fn draw_narrow_day(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    day: &DayPlan,
    width: f32,
    composer: &mut ComposerState<'_>,
    actions: &mut PlanActions,
    zones: &mut Vec<(PlanTarget, Rect)>,
) {
    let start_y = ui.cursor().top();
    let left = ui.cursor().left();
    let is_today = day.date == f.today;
    let is_past = day.date < f.today;
    let target = PlanTarget::Day(day.date);
    let is_drop = f.hovered_target == Some(target);

    ui.add_space(12.0);
    // Keep Today quiet on narrow screens: the accent heading identifies it
    // without a full-width accent divider across the viewport.
    let _ = (is_today, left, start_y);

    let hdr_col = if is_today {
        f.p.accent
    } else if is_past {
        f.p.ink_muted
    } else {
        f.p.ink
    };
    let heading_g = ui.painter().layout_no_wrap(
        plan::day_label(day.date, f.today),
        theme::font(Weight::Semibold, 16.0),
        hdr_col,
    );
    let load_g = layout_load_readout(
        ui,
        day.load_mins,
        f.goal_mins,
        is_past,
        (width * 0.55).max(80.0),
        f.p,
    );
    let stack_load = load_g
        .as_ref()
        .is_some_and(|g| heading_g.size().x + g.size().x + 12.0 > width);
    let hdr_h = if stack_load {
        24.0 + load_g.as_ref().map_or(0.0, |g| g.size().y + 2.0)
    } else {
        28.0
    };
    let (hdr_rect, hdr_resp) = ui.allocate_exact_size(vec2(width, hdr_h), Sense::hover());
    let summary = day_a11y_summary(day, f.today, f.goal_mins);
    hdr_resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, summary.clone()));
    ui.painter().galley(
        pos2(hdr_rect.left(), hdr_rect.top() + 2.0),
        heading_g,
        hdr_col,
    );
    if let Some(lg) = load_g {
        let pos = if stack_load {
            pos2(hdr_rect.left(), hdr_rect.top() + 24.0)
        } else {
            pos2(hdr_rect.right() - lg.size().x, hdr_rect.top() + 6.0)
        };
        ui.painter().galley(pos, lg, f.p.ink_muted);
    }

    // Omit per-section capacity blocks on narrow screens: the week strip above
    // already encodes capacity visually, and the heading readout carries exact
    // load/overage without adding a heavy bar beneath every day title.
    if day.without_estimate > 0 {
        let unest_g = layout_unestimated(ui, day.without_estimate, width, f.p);
        let (ur, _) = ui.allocate_exact_size(vec2(width, unest_g.size().y + 2.0), Sense::hover());
        ui.painter().galley(ur.min, unest_g, f.p.ink_muted);
    }

    ui.add_space(4.0);
    let kind = RowKind::Full { overdue: false };
    if day.task_ids.is_empty() {
        let (er, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
        draw_empty_line(
            ui,
            Rect::from_min_size(pos2(er.left(), er.top() + 6.0), vec2(width, 20.0)),
            "Nothing planned.",
            None,
            f.p,
        );
    } else {
        for (idx, id) in day.task_ids.iter().enumerate() {
            if let Some(task) = f.tasks.get(id) {
                let sel = is_row_selected(task, f.selected, f.done_selected);
                let rh = measure_row_height(ui, task, width, kind, sel, f);
                let (rrect, _) = ui.allocate_exact_size(vec2(width, rh), Sense::hover());
                if idx > 0 {
                    ui.painter().line_segment(
                        [
                            pos2(rrect.left(), rrect.top()),
                            pos2(rrect.right(), rrect.top()),
                        ],
                        Stroke::new(1.0, f.p.line),
                    );
                }
                draw_task_row(ui, f, task, rrect, kind, actions);
            }
        }
    }

    if f.add_target == Some(target) {
        let (crect, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
        draw_composer_in_rect(ui, crect, target, composer, f.p, actions);
    } else {
        let (add_rect, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
        draw_add_row_btn(ui, add_rect, target, "+ Add a task", false, f.p, actions);
    }

    ui.add_space(4.0);
    let end_y = ui.cursor().top();
    let section_rect = Rect::from_min_max(pos2(left, start_y), pos2(left + width, end_y));
    ui.painter().line_segment(
        [pos2(left, end_y), pos2(left + width, end_y)],
        Stroke::new(1.0, f.p.line),
    );
    if is_drop {
        ui.painter().rect_stroke(
            section_rect.shrink(1.0),
            CornerRadius::ZERO,
            Stroke::new(2.0, f.p.accent),
            StrokeKind::Inside,
        );
    }
    let clipped = section_rect.intersect(ui.clip_rect());
    if clipped.is_positive() {
        zones.push((target, clipped));
    }
    if f.plan_scroll_to == Some(day.date) {
        ui.scroll_to_rect(section_rect, Some(Align::TOP));
        actions.clear_scroll_to = true;
    }
}

fn draw_overdue_narrow(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    ids: &[u64],
    open: bool,
    width: f32,
    actions: &mut PlanActions,
) {
    let has_rows = !ids.is_empty();
    let (hdr_rect, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
    let (toggle_clicked, carry_clicked, carry_rect) = draw_overdue_header(
        ui,
        hdr_rect,
        "plan_overdue_fold_n",
        f.overdue_count,
        has_rows,
        ids.len(),
        open,
        f.focus == Focus::PlanCarryOver,
        f.timer_active,
        f.reduced,
        f.p,
    );
    if toggle_clicked {
        actions.toggle_overdue = true;
    }
    if carry_clicked {
        actions.carry_over = true;
    }
    if f.focus == Focus::PlanCarryOver {
        actions.reveal_rect = Some(carry_rect);
    }
    if open && has_rows {
        let kind = RowKind::Full { overdue: true };
        for (idx, id) in ids.iter().enumerate() {
            if let Some(task) = f.tasks.get(id) {
                let sel = is_row_selected(task, f.selected, f.done_selected);
                let rh = measure_row_height(ui, task, width, kind, sel, f);
                let (rrect, _) = ui.allocate_exact_size(vec2(width, rh), Sense::hover());
                if idx > 0 {
                    ui.painter().line_segment(
                        [
                            pos2(rrect.left(), rrect.top()),
                            pos2(rrect.right(), rrect.top()),
                        ],
                        Stroke::new(1.0, f.p.line),
                    );
                }
                draw_task_row(ui, f, task, rrect, kind, actions);
            }
        }
    }
    let y = ui.cursor().top();
    ui.painter().line_segment(
        [pos2(hdr_rect.left(), y), pos2(hdr_rect.right(), y)],
        Stroke::new(1.0, f.p.line),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_unscheduled_narrow(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    ids: &[u64],
    open: bool,
    width: f32,
    composer: &mut ComposerState<'_>,
    actions: &mut PlanActions,
    zones: &mut Vec<(PlanTarget, Rect)>,
) {
    let start_y = ui.cursor().top();
    let left = ui.cursor().left();
    let target = PlanTarget::Unscheduled;
    let is_drop = f.hovered_target == Some(target);
    let composer_open = f.add_target == Some(target);

    let (hdr_rect, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
    if draw_fold_header(
        ui,
        hdr_rect,
        "plan_unsched_fold_n",
        "Unscheduled",
        ids.len(),
        open,
        false,
        f.reduced,
        f.p,
    ) {
        actions.toggle_unscheduled = true;
    }
    if open {
        if ids.is_empty() {
            let (er, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
            draw_empty_line(
                ui,
                Rect::from_min_size(pos2(er.left(), er.top() + 6.0), vec2(width, 20.0)),
                "No unscheduled tasks.",
                None,
                f.p,
            );
        } else {
            let kind = RowKind::Full { overdue: false };
            for (idx, id) in ids.iter().enumerate() {
                if let Some(task) = f.tasks.get(id) {
                    let sel = is_row_selected(task, f.selected, f.done_selected);
                    let rh = measure_row_height(ui, task, width, kind, sel, f);
                    let (rrect, _) = ui.allocate_exact_size(vec2(width, rh), Sense::hover());
                    if idx > 0 {
                        ui.painter().line_segment(
                            [
                                pos2(rrect.left(), rrect.top()),
                                pos2(rrect.right(), rrect.top()),
                            ],
                            Stroke::new(1.0, f.p.line),
                        );
                    }
                    draw_task_row(ui, f, task, rrect, kind, actions);
                }
            }
        }
    }
    if composer_open {
        let (crect, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
        draw_composer_in_rect(ui, crect, target, composer, f.p, actions);
    } else if open {
        let (add_rect, _) = ui.allocate_exact_size(vec2(width, NAV_BTN_H), Sense::hover());
        draw_add_row_btn(ui, add_rect, target, "+ Add a task", false, f.p, actions);
    }
    let end_y = ui.cursor().top();
    let section_rect = Rect::from_min_max(pos2(left, start_y), pos2(left + width, end_y));
    ui.painter().line_segment(
        [pos2(left, end_y), pos2(left + width, end_y)],
        Stroke::new(1.0, f.p.line),
    );
    if is_drop {
        ui.painter().rect_stroke(
            section_rect.shrink(1.0),
            CornerRadius::ZERO,
            Stroke::new(2.0, f.p.accent),
            StrokeKind::Inside,
        );
    }
    let clipped = section_rect.intersect(ui.clip_rect());
    if clipped.is_positive() {
        zones.push((target, clipped));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_fold_header(
    ui: &mut Ui,
    rect: Rect,
    id_key: &'static str,
    label: &'static str,
    count: usize,
    open: bool,
    hatch: bool,
    reduced: bool,
    p: &Palette,
) -> bool {
    let id = Id::unique(id_key);
    let resp = ui.interact(rect, id, Sense::click());
    let state_word = if open { "expanded" } else { "collapsed" };
    resp.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            format!("{label} ({count}), {state_word}"),
        )
    });
    let (ht, _) = widgets::state_times(
        ui.ctx(),
        id,
        resp.hovered(),
        resp.is_pointer_button_down_on(),
    );
    let label_col = widgets::mix(p.ink, p.ink, ht);

    let mut x = rect.left() + if hatch { 12.0 } else { 0.0 };
    if hatch {
        let sw = Rect::from_center_size(pos2(x + 5.0, rect.center().y), vec2(10.0, 10.0));
        widgets::hatch_swatch(ui.painter(), sw, p);
        x += 18.0;
    }
    let g = ui.painter().layout_no_wrap(
        label.to_owned(),
        theme::font(Weight::Semibold, 14.0),
        label_col,
    );
    ui.painter().galley(
        pos2(x, rect.center().y - g.size().y * 0.5),
        g.clone(),
        label_col,
    );
    let cg = ui.painter().layout_no_wrap(
        count.to_string(),
        theme::mono(Weight::Medium, 12.5),
        p.ink_muted,
    );
    ui.painter().galley(
        pos2(
            x + g.size().x + 10.0,
            rect.center().y - cg.size().y * 0.5 + 1.0,
        ),
        cg,
        p.ink_muted,
    );

    let t = motion::ease(
        ui.ctx(),
        Id::unique((id_key, "chev")),
        open,
        motion::STANDARD,
        reduced,
    );
    let angle = t * std::f32::consts::FRAC_PI_2;
    let c = pos2(rect.right() - 18.0, rect.center().y);
    let rot = |v: Vec2| {
        pos2(
            c.x + v.x * angle.cos() - v.y * angle.sin(),
            c.y + v.x * angle.sin() + v.y * angle.cos(),
        )
    };
    let st = Stroke::new(1.5, widgets::mix(p.ink_muted, p.ink, ht));
    ui.painter()
        .line_segment([rot(vec2(-2.5, -4.5)), rot(vec2(2.5, 0.0))], st);
    ui.painter()
        .line_segment([rot(vec2(2.5, 0.0)), rot(vec2(-2.5, 4.5))], st);

    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn carry_over_label(count: usize) -> String {
    if count == 1 {
        "Move 1 overdue task to today".to_owned()
    } else {
        format!("Move {count} overdue tasks to today")
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_overdue_header(
    ui: &mut Ui,
    rect: Rect,
    id_key: &'static str,
    total_count: usize,
    has_rows: bool,
    shown_count: usize,
    open: bool,
    focused: bool,
    locked: bool,
    reduced: bool,
    p: &Palette,
) -> (bool, bool, Rect) {
    let btn_label = "Move to today";
    let measure = ui.painter().layout_no_wrap(
        btn_label.to_owned(),
        theme::font(Weight::Medium, 13.0),
        p.ink,
    );
    let btn_w = (measure.size().x + 20.0).max(44.0);
    let btn_right = if has_rows {
        rect.right() - 44.0
    } else {
        rect.right() - 4.0
    };
    let btn_rect = Rect::from_min_max(
        pos2((btn_right - btn_w).max(rect.left()), rect.top()),
        pos2(btn_right, rect.bottom()),
    );

    let (toggle_clicked, ht) = if has_rows {
        let toggle_rect = Rect::from_min_max(rect.min, pos2(btn_rect.left(), rect.bottom()));
        let chev_rect = Rect::from_min_max(pos2(rect.right() - 44.0, rect.top()), rect.max);
        let fold_id = Id::unique(id_key);
        let chev_id = Id::unique((id_key, "chev_btn"));
        let fold_resp = ui.interact(toggle_rect, fold_id, Sense::click());
        let chev_resp = ui.interact(chev_rect, chev_id, Sense::click());
        let state_word = if open { "expanded" } else { "collapsed" };
        fold_resp.widget_info(|| {
            let label = if shown_count < total_count {
                format!("Overdue ({total_count}, {shown_count} shown here), {state_word}")
            } else {
                format!("Overdue ({total_count}), {state_word}")
            };
            WidgetInfo::labeled(Role::Button, true, label)
        });
        chev_resp.widget_info(|| {
            let verb = if open { "Collapse" } else { "Expand" };
            WidgetInfo::labeled(Role::Button, true, format!("{verb} overdue tasks"))
        });
        let hovered = fold_resp.hovered() || chev_resp.hovered();
        let pressed =
            fold_resp.is_pointer_button_down_on() || chev_resp.is_pointer_button_down_on();
        let (ht, _) = widgets::state_times(ui.ctx(), fold_id, hovered, pressed);
        let clicked = fold_resp
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
            || chev_resp
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked();
        (clicked, ht)
    } else {
        (false, 0.0)
    };

    let mut x = rect.left() + 12.0;
    let sw = Rect::from_center_size(pos2(x + 5.0, rect.center().y), vec2(10.0, 10.0));
    widgets::hatch_swatch(ui.painter(), sw, p);
    x += 18.0;
    let g = ui.painter().layout_no_wrap(
        "Overdue".to_owned(),
        theme::font(Weight::Semibold, 14.0),
        p.ink,
    );
    ui.painter().galley(
        pos2(x, rect.center().y - g.size().y * 0.5),
        g.clone(),
        p.ink,
    );
    let cg = ui.painter().layout_no_wrap(
        total_count.to_string(),
        theme::mono(Weight::Medium, 12.5),
        p.ink_muted,
    );
    ui.painter().galley(
        pos2(
            x + g.size().x + 10.0,
            rect.center().y - cg.size().y * 0.5 + 1.0,
        ),
        cg,
        p.ink_muted,
    );

    let btn_id = Id::unique((id_key, "carry"));
    let enabled = !locked && total_count > 0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let btn_resp = ui.interact(btn_rect, btn_id, sense);
    btn_resp
        .widget_info(|| WidgetInfo::labeled(Role::Button, enabled, carry_over_label(total_count)));
    let (btn_ht, btn_pt) = widgets::state_times(
        ui.ctx(),
        btn_id,
        enabled && btn_resp.hovered(),
        enabled && btn_resp.is_pointer_button_down_on(),
    );
    let btn_col = if enabled {
        let hover_col = widgets::mix(p.ink, p.accent, 0.25);
        let press_col = widgets::mix(p.ink, p.accent, 0.45);
        motion::mix_state(p.ink, hover_col, press_col, btn_ht, btn_pt)
    } else {
        p.ink_muted
    };
    let btn_galley = ui.painter().layout_no_wrap(
        btn_label.to_owned(),
        theme::font(Weight::Medium, 13.0),
        btn_col,
    );
    let text_size = btn_galley.size();
    let text_pos = pos2(
        btn_rect.center().x - text_size.x * 0.5,
        btn_rect.center().y - text_size.y * 0.5,
    );
    ui.painter().galley(text_pos, btn_galley, btn_col);
    if enabled && btn_ht > 0.0 {
        let y = text_pos.y + text_size.y + 1.5;
        ui.painter().line_segment(
            [pos2(text_pos.x, y), pos2(text_pos.x + text_size.x, y)],
            Stroke::new(1.0, widgets::overlay(btn_col, btn_ht)),
        );
    }
    if focused && enabled {
        ui.painter().rect_stroke(
            btn_rect.shrink(1.0),
            CornerRadius::same(widgets::CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
    }
    let btn_resp = if enabled {
        btn_resp.on_hover_cursor(CursorIcon::PointingHand)
    } else if locked {
        btn_resp.on_hover_text("Stop the timer to move tasks.")
    } else {
        btn_resp
    };
    let carry_clicked = enabled && btn_resp.clicked();

    if has_rows {
        let t = motion::ease(
            ui.ctx(),
            Id::unique((id_key, "chev")),
            open,
            motion::STANDARD,
            reduced,
        );
        let angle = t * std::f32::consts::FRAC_PI_2;
        let c = pos2(rect.right() - 18.0, rect.center().y);
        let rot = |v: Vec2| {
            pos2(
                c.x + v.x * angle.cos() - v.y * angle.sin(),
                c.y + v.x * angle.sin() + v.y * angle.cos(),
            )
        };
        let st = Stroke::new(1.5, widgets::mix(p.ink_muted, p.ink, ht));
        ui.painter()
            .line_segment([rot(vec2(-2.5, -4.5)), rot(vec2(2.5, 0.0))], st);
        ui.painter()
            .line_segment([rot(vec2(2.5, 0.0)), rot(vec2(-2.5, 4.5))], st);
    }

    (toggle_clicked, carry_clicked, btn_rect)
}

fn draw_add_row_btn(
    ui: &mut Ui,
    rect: Rect,
    target: PlanTarget,
    label: &'static str,
    on_surface: bool,
    p: &Palette,
    actions: &mut PlanActions,
) {
    let key = match target {
        PlanTarget::Day(d) => format!("plan_add_{}", plan::day_key(d)),
        PlanTarget::Unscheduled => "plan_add_unsched".to_owned(),
    };
    let id = Id::unique(key);
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let (ht, pt) = widgets::state_times(
        ui.ctx(),
        id,
        resp.hovered(),
        resp.is_pointer_button_down_on(),
    );
    let rest = if on_surface { p.surface } else { p.bg };
    let hov = if on_surface { p.bg } else { p.surface };
    if ht > 0.0 || pt > 0.0 {
        let bg = motion::mix_state(rest, hov, widgets::mix(hov, p.line, 0.4), ht, pt);
        ui.painter()
            .rect_filled(rect, CornerRadius::same(widgets::CORNER), bg);
    }
    let col = widgets::mix(p.ink_muted, p.ink, ht);
    let g = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::font(Weight::Semibold, 13.5), col);
    let tx = if rect.width() < 120.0 {
        rect.center().x - g.size().x * 0.5
    } else {
        rect.left() + 10.0
    };
    ui.painter()
        .galley(pos2(tx, rect.center().y - g.size().y * 0.5), g, col);
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.open_add = Some(target);
    }
}

fn draw_composer_in_rect(
    ui: &mut Ui,
    rect: Rect,
    target: PlanTarget,
    composer: &mut ComposerState<'_>,
    p: &Palette,
    actions: &mut PlanActions,
) {
    let key = match target {
        PlanTarget::Day(d) => format!("plan_add_input_{}", plan::day_key(d)),
        PlanTarget::Unscheduled => "plan_add_input_unsched".to_owned(),
    };
    let edit_id = Id::unique(key);
    let stacked = rect.width() < 210.0;
    let can_submit = ledger::can_add(composer.text);

    ui.painter()
        .rect_filled(rect, CornerRadius::same(widgets::CORNER), p.surface);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );

    let (edit_rect, btn_rect) = if stacked {
        let e = Rect::from_min_max(
            pos2(rect.left() + 6.0, rect.top() + 4.0),
            pos2(rect.right() - 6.0, rect.top() + 42.0),
        );
        let b = Rect::from_min_max(pos2(rect.left(), rect.bottom() - NAV_BTN_H), rect.max);
        (e, b)
    } else {
        let bw = widgets::text_button_width(ui, "Add").max(52.0);
        let b = Rect::from_min_max(pos2(rect.right() - bw, rect.top()), rect.max);
        let e = Rect::from_min_max(
            pos2(rect.left() + 10.0, rect.top() + 6.0),
            pos2(b.left() - 6.0, rect.bottom() - 6.0),
        );
        (e, b)
    };

    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(edit_rect));
    let font_size = if stacked { 14.0 } else { 15.0 };
    let out = TextEdit::singleline(composer.text)
        .id(edit_id)
        .hint_text(
            RichText::new(ADD_HINT)
                .color(p.ink_muted)
                .font(theme::font(Weight::Medium, font_size)),
        )
        .font(theme::font(Weight::Medium, font_size))
        .text_color(p.ink)
        .frame(Frame::NONE)
        .desired_width(edit_rect.width())
        .show(&mut child);

    if *composer.focus_pending {
        out.response.request_focus();
        *composer.focus_pending = false;
    }

    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    let esc = ui.input(|i| i.key_pressed(Key::Escape));
    if out.response.lost_focus() && enter && can_submit {
        actions.submit_add = true;
    } else if (out.response.has_focus() || out.response.lost_focus()) && esc {
        actions.close_add = true;
    }

    let btn_id = Id::unique((edit_id, "btn"));
    let btn_resp = ui.interact(
        btn_rect,
        btn_id,
        if can_submit {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    btn_resp.widget_info(|| WidgetInfo::labeled(Role::Button, can_submit, "Add task"));
    let (ht, pt) = widgets::state_times(
        ui.ctx(),
        btn_id,
        can_submit && btn_resp.hovered(),
        can_submit && btn_resp.is_pointer_button_down_on(),
    );
    let text_col = if can_submit {
        let (fill, fg) = widgets::primary_colors(ht, pt, p);
        ui.painter().rect_filled(
            btn_rect.shrink(2.0),
            CornerRadius::same(widgets::CORNER),
            fill,
        );
        fg
    } else {
        p.ink_muted
    };
    let g = ui.painter().layout_no_wrap(
        "Add".to_owned(),
        theme::font(Weight::Semibold, 13.5),
        text_col,
    );
    ui.painter().galley(
        pos2(
            btn_rect.center().x - g.size().x * 0.5,
            btn_rect.center().y - g.size().y * 0.5,
        ),
        g,
        text_col,
    );
    if can_submit && btn_resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.submit_add = true;
    }
}

fn measure_row_height(
    ui: &Ui,
    task: &Task,
    col_w: f32,
    kind: RowKind,
    selected: bool,
    f: &FrameCtx<'_>,
) -> f32 {
    let (title_size, meta_size, pad_r, max_lines, min_h) = match kind {
        RowKind::WideDay { compact, .. } => (
            13.5,
            11.5,
            if compact { 6.0 } else { 10.0 },
            if compact { 3 } else { 2 },
            ROW_MIN_H_WIDE,
        ),
        RowKind::Full { .. } => (
            15.0,
            12.5,
            if task.done { 10.0 } else { 44.0 },
            2,
            ROW_MIN_H_FULL,
        ),
    };
    let bound_w = if f.bound_task_id == Some(task.id) {
        12.0
    } else {
        0.0
    };
    let text_w = (col_w - 44.0 - pad_r - bound_w).max(32.0);
    let title_g = layout_title(ui, task, text_w, title_size, max_lines, f.p);
    let meta_g = layout_meta(
        ui,
        task,
        f.today,
        text_w,
        meta_size,
        matches!(kind, RowKind::Full { overdue: true }),
        f.p,
    );
    let content_h =
        8.0 + title_g.size().y + meta_g.as_ref().map_or(0.0, |g| 2.0 + g.size().y) + 8.0;
    let details_extra = if matches!(kind, RowKind::WideDay { .. }) && selected && !task.done {
        NAV_BTN_H
    } else {
        0.0
    };
    content_h.max(min_h) + details_extra
}

fn draw_task_row(
    ui: &mut Ui,
    f: &FrameCtx<'_>,
    task: &Task,
    rect: Rect,
    kind: RowKind,
    actions: &mut PlanActions,
) {
    let locked = f.timer_active;
    let is_selected = is_row_selected(task, f.selected, f.done_selected);
    let is_drag_src = f.dragging_id == Some(task.id);
    let is_bound = f.bound_task_id == Some(task.id);
    let in_today = matches!(kind, RowKind::WideDay { in_today: true, .. });
    let is_overdue = matches!(kind, RowKind::Full { overdue: true });
    let show_wide_details = matches!(kind, RowKind::WideDay { .. }) && is_selected && !task.done;
    let body_rect = if show_wide_details {
        Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - NAV_BTN_H))
    } else {
        rect
    };

    let row_id = Id::unique(("plan_row", task.id, if is_overdue { "ov" } else { "pl" }));
    let sense = if locked {
        Sense::hover()
    } else {
        Sense::click_and_drag()
    };
    let resp = ui.interact(body_rect, row_id, sense);
    let summary = row_a11y_summary(task, f.today, is_overdue);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, !locked, summary.clone()));

    let (ht, pt) = widgets::state_times(
        ui.ctx(),
        row_id,
        !locked && resp.hovered(),
        !locked && resp.is_pointer_button_down_on(),
    );
    let base_bg = if in_today { f.p.surface } else { f.p.bg };
    let alt_bg = if in_today { f.p.bg } else { f.p.surface };

    if is_drag_src {
        paint_dashed_rect(
            ui.painter(),
            rect.shrink(1.0),
            Stroke::new(1.0, f.p.line),
            4.0,
            3.0,
        );
    } else if is_selected {
        ui.painter().rect_filled(
            rect.shrink(1.0),
            CornerRadius::same(widgets::CORNER),
            alt_bg,
        );
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            CornerRadius::same(widgets::CORNER),
            Stroke::new(1.0, f.p.line),
            StrokeKind::Inside,
        );
    } else if ht > 0.0 || pt > 0.0 {
        let fill = motion::mix_state(base_bg, alt_bg, widgets::mix(alt_bg, f.p.line, 0.3), ht, pt);
        ui.painter()
            .rect_filled(rect.shrink(1.0), CornerRadius::same(widgets::CORNER), fill);
        let bcol = widgets::mix(base_bg, f.p.ink_muted, ht);
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            CornerRadius::same(widgets::CORNER),
            Stroke::new(1.0, bcol),
            StrokeKind::Inside,
        );
    }

    if is_selected && f.focus == Focus::PlanRow {
        paint_focus_ring(ui.painter(), rect.shrink(1.0), f.p);
        actions.reveal_rect = Some(rect);
    }

    if !locked {
        if resp.drag_started() {
            actions.start_drag = Some(task.id);
        }
        if resp.double_clicked() && !task.done {
            actions.open_details = Some(task.id);
        } else if resp.clicked() && !task.done {
            actions.select_task = Some(task.id);
        }
    }
    let resp = if locked {
        resp.on_hover_text(LOCK_HINT)
    } else {
        resp.on_hover_cursor(CursorIcon::Grab)
    };
    let _ = resp;

    // Text
    let (title_size, meta_size, pad_r, max_lines) = match kind {
        RowKind::WideDay { compact, .. } => (
            13.5,
            11.5,
            if compact { 6.0 } else { 10.0 },
            if compact { 3 } else { 2 },
        ),
        RowKind::Full { .. } => (15.0, 12.5, if task.done { 10.0 } else { 44.0 }, 2),
    };
    let text_x = body_rect.left() + 44.0;
    let bound_w = if is_bound { 12.0 } else { 0.0 };
    let text_w = (body_rect.width() - 44.0 - pad_r - bound_w).max(32.0);
    let mut ty = body_rect.top() + 8.0;
    if is_bound {
        let sq = Rect::from_min_size(pos2(text_x, ty + title_size * 0.5 - 2.0), vec2(7.0, 7.0));
        ui.painter().rect_filled(sq, CornerRadius::ZERO, f.p.accent);
    }
    let title_g = layout_title(ui, task, text_w, title_size, max_lines, f.p);
    let title_col = if task.done || is_drag_src {
        f.p.ink_muted
    } else {
        f.p.ink
    };
    ui.painter()
        .galley(pos2(text_x + bound_w, ty), title_g.clone(), title_col);
    ty += title_g.size().y + 2.0;
    if let Some(meta_g) = layout_meta(ui, task, f.today, text_w, meta_size, is_overdue, f.p) {
        ui.painter().galley(pos2(text_x, ty), meta_g, f.p.ink_muted);
    }

    // Checkbox rendered on top for pointer priority
    let cb_rect = Rect::from_min_size(body_rect.min, vec2(44.0, body_rect.height().min(48.0)));
    let mut cb_ui = ui.new_child(egui::UiBuilder::new().max_rect(cb_rect));
    let cb_resp = widgets::checkbox(
        &mut cb_ui,
        task.done,
        !locked,
        f.p,
        &tags::labeled(&task.title, &task.tags),
    );
    if locked {
        cb_resp.on_hover_text(LOCK_HINT);
    } else if cb_resp.clicked() {
        actions.toggle_done = Some(task.id);
    }

    // Details glyph on full/narrow/overdue/unscheduled open rows
    if matches!(kind, RowKind::Full { .. }) && !task.done {
        let dr = Rect::from_min_size(
            pos2(body_rect.right() - 44.0, body_rect.top()),
            vec2(44.0, body_rect.height().min(48.0)),
        );
        draw_details_glyph_btn(ui, dr, task, !locked, f.p, actions);
    }

    // Wide selected open row bottom Details button
    if show_wide_details {
        let drect = Rect::from_min_max(
            pos2(rect.left() + 1.0, rect.bottom() - NAV_BTN_H),
            pos2(rect.right() - 1.0, rect.bottom() - 1.0),
        );
        ui.painter().line_segment(
            [
                pos2(drect.left() + 6.0, drect.top()),
                pos2(drect.right() - 6.0, drect.top()),
            ],
            Stroke::new(1.0, f.p.line),
        );
        let did = Id::unique(("plan_details_btn", task.id));
        let dresp = ui.interact(
            drect,
            did,
            if locked {
                Sense::hover()
            } else {
                Sense::click()
            },
        );
        dresp.widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                !locked,
                format!("Open notes and checklist for {}", task.title),
            )
        });
        let (dht, _) = widgets::state_times(
            ui.ctx(),
            did,
            !locked && dresp.hovered(),
            !locked && dresp.is_pointer_button_down_on(),
        );
        let dcol = if locked {
            f.p.ink_muted
        } else {
            widgets::mix(f.p.ink_muted, f.p.ink, dht)
        };
        let dg = ui.painter().layout_no_wrap(
            "Details".to_owned(),
            theme::font(Weight::Semibold, 13.5),
            dcol,
        );
        ui.painter().galley(
            pos2(
                drect.center().x - dg.size().x * 0.5,
                drect.center().y - dg.size().y * 0.5,
            ),
            dg,
            dcol,
        );
        if locked {
            dresp.on_hover_text(LOCK_HINT);
        } else if dresp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            actions.open_details = Some(task.id);
        }
    }
}

fn draw_details_glyph_btn(
    ui: &mut Ui,
    rect: Rect,
    task: &Task,
    enabled: bool,
    p: &Palette,
    actions: &mut PlanActions,
) {
    let id = Id::unique(("plan_det_glyph", task.id));
    let resp = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    resp.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            enabled,
            format!("Open notes and checklist for {}", task.title),
        )
    });
    let (ht, _) = widgets::state_times(
        ui.ctx(),
        id,
        enabled && resp.hovered(),
        enabled && resp.is_pointer_button_down_on(),
    );
    let col = if enabled {
        widgets::mix(p.ink_muted, p.ink, ht)
    } else {
        p.line
    };
    let c = rect.center();
    for dy in [-4.5, 0.0, 4.5] {
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(c.x - 6.0, c.y + dy - 0.8), vec2(1.8, 1.8)),
            CornerRadius::ZERO,
            col,
        );
        ui.painter().line_segment(
            [pos2(c.x - 2.0, c.y + dy), pos2(c.x + 6.0, c.y + dy)],
            Stroke::new(1.4, col),
        );
    }
    if !enabled {
        resp.on_hover_text(LOCK_HINT);
    } else if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        actions.open_details = Some(task.id);
    }
}

fn layout_title(
    ui: &Ui,
    task: &Task,
    max_w: f32,
    size: f32,
    max_rows: usize,
    p: &Palette,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    let color = if task.done { p.ink_muted } else { p.ink };
    let strikethrough = if task.done {
        Stroke::new(1.0, p.ink_muted)
    } else {
        Stroke::NONE
    };
    job.append(
        &task.title,
        0.0,
        TextFormat {
            font_id: theme::font(Weight::Medium, size),
            color,
            strikethrough,
            ..Default::default()
        },
    );
    job.wrap = TextWrapping {
        max_width: max_w,
        max_rows,
        break_anywhere: false,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

fn layout_meta(
    ui: &Ui,
    task: &Task,
    today: NaiveDate,
    max_w: f32,
    size: f32,
    is_overdue: bool,
    p: &Palette,
) -> Option<std::sync::Arc<egui::Galley>> {
    let mut job = LayoutJob::default();
    let mut count = 0usize;
    let mut push_sep = |j: &mut LayoutJob| {
        if count > 0 {
            j.append(
                " · ",
                0.0,
                TextFormat {
                    font_id: theme::font(Weight::Medium, size),
                    color: p.ink_muted,
                    ..Default::default()
                },
            );
        }
        count += 1;
    };

    if is_overdue {
        if let Some(due) = &task.due {
            let (lbl, emph) = schedule::due_label(due, today);
            push_sep(&mut job);
            job.append(
                &lbl,
                0.0,
                TextFormat {
                    font_id: theme::font(Weight::Medium, size),
                    color: if emph { p.ink } else { p.ink_muted },
                    ..Default::default()
                },
            );
        }
    }

    let tag_text = tags::hashtags(&task.tags);
    if !tag_text.is_empty() {
        push_sep(&mut job);
        job.append(
            &tag_text,
            0.0,
            TextFormat {
                font_id: theme::font(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    }

    push_sep(&mut job);
    if let Some(est) = task.estimate_mins {
        job.append(
            &plan::fmt_mins(est),
            0.0,
            TextFormat {
                font_id: theme::mono(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    } else {
        job.append(
            "no est",
            0.0,
            TextFormat {
                font_id: theme::font(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    }

    if let Some(rep) = task.repeat {
        push_sep(&mut job);
        job.append(
            schedule::repeat_label(rep),
            0.0,
            TextFormat {
                font_id: theme::font(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    }
    if let Some(rm) = task.remind_mins {
        push_sep(&mut job);
        job.append(
            &schedule::fmt_remind(rm),
            0.0,
            TextFormat {
                font_id: theme::mono(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    }
    if !task.notes.trim().is_empty() {
        push_sep(&mut job);
        job.append(
            "notes",
            0.0,
            TextFormat {
                font_id: theme::font(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    }
    if !task.checklist.is_empty() {
        let done = task.checklist.iter().filter(|c| c.done).count();
        push_sep(&mut job);
        job.append(
            &format!("{done}/{}", task.checklist.len()),
            0.0,
            TextFormat {
                font_id: theme::mono(Weight::Medium, size),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    }

    if count == 0 {
        return None;
    }
    job.wrap = TextWrapping {
        max_width: max_w,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    Some(ui.painter().layout_job(job))
}

fn layout_load_readout(
    ui: &Ui,
    load_mins: u32,
    goal_mins: u32,
    is_past: bool,
    max_w: f32,
    p: &Palette,
) -> Option<std::sync::Arc<egui::Galley>> {
    if goal_mins == 0 && load_mins == 0 {
        return None;
    }
    let mut job = LayoutJob::default();
    if goal_mins == 0 {
        job.append(
            &plan::fmt_mins(load_mins),
            0.0,
            TextFormat {
                font_id: theme::mono(Weight::Medium, 11.5),
                color: p.ink_muted,
                ..Default::default()
            },
        );
    } else if let Some(cap) = plan::capacity(load_mins, goal_mins) {
        let est_col = if cap.over_mins > 0 {
            p.accent
        } else if is_past {
            p.ink_muted
        } else {
            p.ink
        };
        job.append(
            &plan::fmt_mins(load_mins),
            0.0,
            TextFormat {
                font_id: theme::mono(Weight::Medium, 11.5),
                color: est_col,
                ..Default::default()
            },
        );
        job.append(
            " / ",
            0.0,
            TextFormat {
                font_id: theme::font(Weight::Medium, 11.5),
                color: p.ink_muted,
                ..Default::default()
            },
        );
        job.append(
            &plan::fmt_mins(goal_mins),
            0.0,
            TextFormat {
                font_id: theme::mono(Weight::Medium, 11.5),
                color: p.ink_muted,
                ..Default::default()
            },
        );
        if cap.over_mins > 0 {
            job.append(
                " · ",
                0.0,
                TextFormat {
                    font_id: theme::font(Weight::Medium, 11.5),
                    color: p.ink_muted,
                    ..Default::default()
                },
            );
            job.append(
                &plan::fmt_mins(cap.over_mins),
                0.0,
                TextFormat {
                    font_id: theme::mono(Weight::Medium, 11.5),
                    color: p.accent,
                    ..Default::default()
                },
            );
            job.append(
                " over",
                0.0,
                TextFormat {
                    font_id: theme::font(Weight::Medium, 11.5),
                    color: p.accent,
                    ..Default::default()
                },
            );
        }
    }
    job.wrap = TextWrapping {
        max_width: max_w,
        max_rows: 2,
        break_anywhere: false,
        overflow_character: Some('…'),
    };
    Some(ui.painter().layout_job(job))
}

fn layout_unestimated(
    ui: &Ui,
    count: usize,
    max_w: f32,
    p: &Palette,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    job.append(
        &count.to_string(),
        0.0,
        TextFormat {
            font_id: theme::mono(Weight::Medium, 11.5),
            color: p.ink_muted,
            ..Default::default()
        },
    );
    job.append(
        " unestimated",
        0.0,
        TextFormat {
            font_id: theme::font(Weight::Medium, 11.5),
            color: p.ink_muted,
            ..Default::default()
        },
    );
    job.wrap = TextWrapping {
        max_width: max_w,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

fn single_line_galley(
    ui: &Ui,
    text: String,
    font_id: egui::FontId,
    color: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    job.append(
        &text,
        0.0,
        TextFormat {
            font_id,
            color,
            ..Default::default()
        },
    );
    job.wrap = TextWrapping {
        max_width: max_w,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

#[allow(clippy::too_many_arguments)]
fn paint_blocks(
    painter: &egui::Painter,
    origin: Pos2,
    total: usize,
    bw: f32,
    bh: f32,
    gap: f32,
    filled: usize,
    over_blocks: usize,
    p: &Palette,
) {
    let over = over_blocks.min(total);
    let ink_count = if over > 0 {
        total - over
    } else {
        filled.min(total)
    };
    let r = CornerRadius::same(1);
    for i in 0..total {
        let rect = Rect::from_min_size(
            pos2(origin.x + i as f32 * (bw + gap), origin.y),
            vec2(bw, bh),
        );
        if over > 0 && i >= ink_count {
            painter.rect_filled(rect, r, p.accent);
        } else if i < ink_count {
            painter.rect_filled(rect, r, p.ink);
        } else {
            // Subtle p.line fill grounds unfilled slots on warm paper without adding a color token.
            painter.rect_filled(rect, r, p.line.gamma_multiply(0.45));
            painter.rect_stroke(rect, r, Stroke::new(1.0, p.line), StrokeKind::Inside);
        }
    }
}

fn draw_empty_line(ui: &mut Ui, rect: Rect, primary: &str, secondary: Option<&str>, p: &Palette) {
    let font = theme::font(Weight::Medium, 12.5);
    let x = rect.left() + 12.0 + 8.0;
    let avail = rect.right() - x;
    if avail <= 0.0 {
        let sw = Rect::from_min_size(pos2(rect.left(), rect.center().y - 6.0), vec2(12.0, 12.0));
        widgets::hatch_swatch(ui.painter(), sw, p);
        return;
    }
    let g = ui
        .painter()
        .layout_no_wrap(primary.to_owned(), font.clone(), p.ink_muted);
    if g.size().x <= avail {
        let sw = Rect::from_min_size(pos2(rect.left(), rect.center().y - 6.0), vec2(12.0, 12.0));
        widgets::hatch_swatch(ui.painter(), sw, p);
        let gw = g.size().x;
        let gy = g.size().y;
        ui.painter()
            .galley(pos2(x, rect.center().y - gy * 0.5), g, p.ink_muted);
        if let Some(sec) = secondary {
            let sec_x = x + gw + 8.0;
            let sec_avail = rect.right() - sec_x;
            if sec_avail > 60.0 {
                let sg = single_line_galley(ui, sec.to_owned(), font, p.ink_muted, sec_avail);
                ui.painter().galley(
                    pos2(sec_x, rect.center().y - sg.size().y * 0.5),
                    sg,
                    p.ink_muted,
                );
            }
        }
    } else {
        let line_h = g.size().y;
        let mut job = egui::text::LayoutJob::single_section(
            primary.to_owned(),
            egui::TextFormat::simple(font, p.ink_muted),
        );
        job.wrap.max_width = avail;
        job.wrap.max_rows = 2;
        job.wrap.overflow_character = Some('…');
        let wg = ui.painter().layout_job(job);
        let y = (rect.center().y - wg.size().y * 0.5).max(rect.top());
        let sw = Rect::from_min_size(
            pos2(rect.left(), y + (line_h - 12.0) * 0.5),
            vec2(12.0, 12.0),
        );
        widgets::hatch_swatch(ui.painter(), sw, p);
        ui.painter().galley(pos2(x, y), wg, p.ink_muted);
    }
}

fn paint_drag_ghost(
    ctx: &egui::Context,
    tasks: &HashMap<u64, Task>,
    drag_id: u64,
    pointer: Pos2,
    p: &Palette,
) {
    let Some(task) = tasks.get(&drag_id) else {
        return;
    };
    let painter = ctx.layer_painter(LayerId::new(
        Order::Foreground,
        Id::unique("plan_drag_ghost"),
    ));
    let est_g = task.estimate_mins.map(|m| {
        painter.layout_no_wrap(
            plan::fmt_mins(m),
            theme::mono(Weight::Medium, 11.5),
            p.ink_muted,
        )
    });
    let est_w = est_g.as_ref().map_or(0.0, |g| g.size().x + 10.0);
    let mut job = LayoutJob::default();
    job.append(
        &task.title,
        0.0,
        TextFormat {
            font_id: theme::font(Weight::Medium, 13.5),
            color: p.ink,
            ..Default::default()
        },
    );
    job.wrap = TextWrapping {
        max_width: (196.0 - est_w).max(48.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let title_g = painter.layout_job(job);
    let w = (title_g.size().x + est_w + 24.0).clamp(80.0, 220.0);
    let rect = Rect::from_min_size(pointer + vec2(12.0, 10.0), vec2(w, 40.0));
    painter.rect_filled(rect, CornerRadius::same(widgets::CORNER), p.surface);
    painter.rect_stroke(
        rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(1.0, p.ink),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(rect.left() + 12.0, rect.center().y - title_g.size().y * 0.5),
        title_g,
        p.ink,
    );
    if let Some(eg) = est_g {
        painter.galley(
            pos2(
                rect.right() - 12.0 - eg.size().x,
                rect.center().y - eg.size().y * 0.5,
            ),
            eg,
            p.ink_muted,
        );
    }
}

fn paint_focus_ring(painter: &egui::Painter, rect: Rect, p: &Palette) {
    painter.rect_stroke(
        rect,
        CornerRadius::same(widgets::CORNER),
        Stroke::new(2.0, p.accent),
        StrokeKind::Inside,
    );
}

fn paint_dashed_rect(painter: &egui::Painter, rect: Rect, stroke: Stroke, dash: f32, gap: f32) {
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let delta = b - a;
        let len = delta.length();
        if len <= 0.0 {
            continue;
        }
        let dir = delta / len;
        let mut d = 0.0;
        while d < len {
            let end = (d + dash).min(len);
            painter.line_segment([a + dir * d, a + dir * end], stroke);
            d += dash + gap;
        }
    }
}

fn snapped_edges(left: f32, width: f32) -> [f32; 8] {
    let mut e = [left; 8];
    for (i, slot) in e.iter_mut().enumerate() {
        *slot = left + (width * i as f32 / 7.0).round();
    }
    e
}

fn is_row_selected(task: &Task, selected: Option<u64>, done_selected: Option<u64>) -> bool {
    if task.done {
        done_selected == Some(task.id)
    } else {
        selected == Some(task.id)
    }
}

fn day_a11y_summary(day: &DayPlan, today: NaiveDate, goal_mins: u32) -> String {
    let mut s = format!(
        "{}, {} tasks",
        plan::short_label(day.date, today),
        day.task_ids.len()
    );
    if let Some(cap) = plan::capacity(day.load_mins, goal_mins) {
        s.push_str(&format!(
            ", {} of {}",
            plan::fmt_mins(day.load_mins),
            plan::fmt_mins(goal_mins)
        ));
        if cap.over_mins > 0 {
            s.push_str(&format!(", over by {}", plan::fmt_mins(cap.over_mins)));
        }
    } else if day.load_mins > 0 {
        s.push_str(&format!(", {} planned", plan::fmt_mins(day.load_mins)));
    }
    if day.without_estimate > 0 {
        s.push_str(&format!(", {} unestimated", day.without_estimate));
    }
    s
}

fn row_a11y_summary(task: &Task, today: NaiveDate, is_overdue: bool) -> String {
    let mut parts = vec![tags::labeled(&task.title, &task.tags)];
    parts.push(
        task.estimate_mins
            .map_or_else(|| "no estimate".to_owned(), plan::fmt_mins),
    );
    if is_overdue {
        if let Some(due) = &task.due {
            let (lbl, _) = schedule::due_label(due, today);
            parts.push(lbl);
        }
    } else if let Some(sched) = schedule::schedule_summary(task, today) {
        parts.push(sched);
    }
    parts.push(if task.done { "done" } else { "open" }.to_owned());
    parts.join(", ")
}
