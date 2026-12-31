use std::sync::Arc;

use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Galley, Layout, Painter, Pos2, Rect,
    Response, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
};

use crate::motion;
use crate::theme::{clock, font, mono, Palette, Weight};

pub(crate) const CORNER: u8 = 2;
pub(crate) const OVERLAY_EXIT_SIZE: f32 = 44.0;
const HATCH_SPACING: f32 = 5.0;

pub(crate) fn allocate(ui: &mut Ui, size: Vec2, sense: Sense, enabled: bool) -> (Rect, Response) {
    if enabled {
        ui.allocate_exact_size(size, sense)
    } else {
        ui.scope_builder(UiBuilder::new().disabled(), |ui| {
            ui.allocate_exact_size(size, sense)
        })
        .inner
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
}

pub(crate) fn state_times(
    ctx: &egui::Context,
    id: egui::Id,
    hovered: bool,
    pressed: bool,
) -> (f32, f32) {
    let reduced = motion::reduced(ctx);
    (
        motion::ease(ctx, id.with("hover"), hovered, motion::FAST, reduced),
        motion::ease(ctx, id.with("press"), pressed, motion::PRESS, reduced),
    )
}

pub(crate) fn overlay(color: Color32, t: f32) -> Color32 {
    let a = (t.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub(crate) fn primary_colors(hover_t: f32, press_t: f32, p: &Palette) -> (Color32, Color32) {
    let fill = motion::mix_state(
        p.accent,
        mix(p.accent, p.ink, 0.10),
        mix(p.accent, p.ink, 0.18),
        hover_t,
        press_t,
    );
    (fill, p.on_accent)
}

fn secondary_colors(hover_t: f32, press_t: f32, p: &Palette) -> (Color32, Color32, Color32) {
    let fill = mix(p.bg, p.surface, hover_t.max(press_t));
    let stroke = motion::mix_state(p.line, p.ink_muted, p.ink, hover_t, press_t);
    (fill, stroke, p.ink)
}

fn segment_colors(
    active: bool,
    hover_t: f32,
    press_t: f32,
    enabled: bool,
    p: &Palette,
) -> (Color32, Color32) {
    if active {
        let fill = if enabled {
            motion::mix_state(
                p.ink,
                mix(p.ink, p.bg, 0.08),
                mix(p.ink, p.bg, 0.18),
                hover_t,
                press_t,
            )
        } else {
            p.ink
        };
        (fill, p.bg)
    } else if !enabled {
        (p.bg, p.ink_muted)
    } else {
        let fill = mix(p.bg, p.surface, hover_t.max(press_t));
        let text = motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t);
        (fill, text)
    }
}

fn checkbox_colors(
    checked: bool,
    enabled: bool,
    hover_t: f32,
    press_t: f32,
    p: &Palette,
) -> (Color32, Color32) {
    if checked {
        if enabled {
            primary_colors(hover_t, press_t, p)
        } else {
            (p.ink_muted, p.on_accent)
        }
    } else if enabled {
        (
            mix(p.bg, p.surface, hover_t.max(press_t)),
            motion::mix_state(p.ink_muted, p.ink, p.ink, hover_t, press_t),
        )
    } else {
        (p.bg, p.line)
    }
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

pub(crate) fn button_width(ui: &Ui, label: &str, kind: Kind) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        font(Weight::Semibold, 14.0),
        Color32::PLACEHOLDER,
    );
    let min_width = match kind {
        Kind::Primary => 120.0,
        Kind::Secondary => 88.0,
    };
    (galley.size().x + 36.0).max(min_width)
}

pub fn button(ui: &mut Ui, label: &str, kind: Kind, enabled: bool, p: &Palette) -> Response {
    let width = button_width(ui, label, kind);
    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (rect, response) = allocate(ui, Vec2::new(width, 44.0), sense, enabled);
    // Disabled widgets are stripped from hit-testing; block background window drag over them.
    if !enabled {
        ui.interact(rect, response.id.with("drag_guard"), Sense::DRAG);
    }
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let (hover_t, press_t) = state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();

    let radius = CornerRadius::same(CORNER);
    let (fill, stroke, text_color) = match kind {
        Kind::Primary => {
            if enabled {
                let (fill, text) = primary_colors(hover_t, press_t, p);
                (fill, Stroke::NONE, text)
            } else {
                (p.surface, Stroke::new(1.0, p.line), p.ink_muted)
            }
        }
        Kind::Secondary => {
            if enabled {
                let (_, stroke_color, text) = secondary_colors(hover_t, press_t, p);
                (Color32::TRANSPARENT, Stroke::new(1.0, stroke_color), text)
            } else {
                (Color32::TRANSPARENT, Stroke::new(1.0, p.line), p.ink_muted)
            }
        }
    };

    if kind == Kind::Secondary && enabled {
        let t = hover_t.max(press_t);
        if t > 0.0 {
            painter.rect_filled(rect, radius, overlay(p.surface, t));
        }
    } else {
        painter.rect_filled(rect, radius, fill);
    }
    if stroke.width > 0.0 {
        painter.rect_stroke(rect, radius, stroke, StrokeKind::Inside);
    }
    let shift = press_t;
    painter.text(
        rect.center() + Vec2::new(0.0, shift),
        Align2::CENTER_CENTER,
        label,
        font(Weight::Semibold, 14.0),
        text_color,
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn checkbox(ui: &mut Ui, checked: bool, enabled: bool, p: &Palette, label: &str) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = allocate(ui, Vec2::new(44.0, 44.0), sense, enabled);
    let box_rect = Rect::from_center_size(rect.center(), Vec2::new(18.0, 18.0));
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let (hover_t, press_t) = state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let radius = CornerRadius::same(CORNER);
    let (fill, mark) = checkbox_colors(checked, enabled, hover_t, press_t, p);

    if checked {
        painter.rect_filled(box_rect, radius, fill);
        let stroke = Stroke::new(2.0, mark);
        let a = Pos2::new(box_rect.left() + 4.5, box_rect.center().y);
        let b = Pos2::new(box_rect.left() + 7.8, box_rect.bottom() - 4.5);
        let c = Pos2::new(box_rect.right() - 4.0, box_rect.top() + 4.8);
        painter.line_segment([a, b], stroke);
        painter.line_segment([b, c], stroke);
    } else {
        let t = hover_t.max(press_t);
        if enabled && t > 0.0 {
            painter.rect_filled(box_rect, radius, overlay(p.surface, t));
        }
        painter.rect_stroke(box_rect, radius, Stroke::new(1.5, mark), StrokeKind::Inside);
    }

    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, checked, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn segment(ui: &mut Ui, label: &str, active: bool, enabled: bool, p: &Palette) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font(Weight::Semibold, 13.5), p.ink);
    let width = (galley.size().x + 32.0).max(88.0);
    segment_sized(ui, label, width, active, enabled, p)
}

pub fn segment_sized(
    ui: &mut Ui,
    label: &str,
    width: f32,
    active: bool,
    enabled: bool,
    p: &Palette,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = allocate(ui, Vec2::new(width, 44.0), sense, enabled);
    let inner = rect.shrink(2.0);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let (hover_t, press_t) = state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let (fill, text_color) = segment_colors(active, hover_t, press_t, enabled, p);

    if active {
        painter.rect_filled(inner, CornerRadius::same(CORNER), fill);
    } else if enabled {
        let t = hover_t.max(press_t);
        if t > 0.0 {
            painter.rect_filled(inner, CornerRadius::same(CORNER), overlay(p.surface, t));
        }
    }
    let weight = if active {
        Weight::Semibold
    } else {
        Weight::Medium
    };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font(weight, 13.5),
        text_color,
    );
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, active, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub(crate) fn segmented_track(
    ui: &mut Ui,
    width: f32,
    options: &[(&str, bool)],
    p: &Palette,
) -> (Rect, Option<usize>) {
    let (track_rect, _) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::hover());
    let painter = ui.painter();
    let radius = CornerRadius::same(CORNER);
    painter.rect_stroke(
        track_rect,
        radius,
        Stroke::new(1.0, p.line),
        StrokeKind::Inside,
    );
    let cells = Rect::from_min_size(
        Pos2::new(track_rect.left() + 2.0, track_rect.top() + 2.0),
        Vec2::new(track_rect.width() - 4.0, 44.0),
    );
    let cell_width = cells.width() / options.len().max(1) as f32;
    let mut chosen = None;
    for (index, (label, active)) in options.iter().enumerate() {
        let cell_rect = Rect::from_min_size(
            Pos2::new(cells.left() + cell_width * index as f32, cells.top()),
            Vec2::new(cell_width, 44.0),
        );
        let mut cell_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(cell_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        let response = segment_sized(&mut cell_ui, label, cell_width, *active, true, p);
        if response.clicked() {
            chosen = Some(index);
        }
    }
    (track_rect, chosen)
}

pub(crate) fn fit_mono_size(
    ui: &Ui,
    text: &str,
    weight: Weight,
    start: f32,
    min: f32,
    max_width: f32,
) -> f32 {
    let mut size = start;
    loop {
        let galley =
            ui.painter()
                .layout_no_wrap(text.to_owned(), mono(weight, size), Color32::PLACEHOLDER);
        if galley.size().x <= max_width || size <= min {
            return size.max(min);
        }
        size = (size - 4.0).max(min);
    }
}

fn digit_cell(painter: &Painter, font_id: &FontId) -> f32 {
    ('0'..='9')
        .map(|c| {
            painter
                .layout_no_wrap(c.to_string(), font_id.clone(), Color32::PLACEHOLDER)
                .size()
                .x
        })
        .fold(0.0, f32::max)
}

/// The colon rides in a narrower cell than a digit so the two halves of the
/// clock read as one number instead of three spaced groups.
const COLON_CELL: f32 = 0.62;

fn clock_width(painter: &Painter, text: &str, font_id: &FontId) -> f32 {
    let digit = digit_cell(painter, font_id);
    text.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                digit
            } else {
                digit * COLON_CELL
            }
        })
        .sum()
}

pub(crate) fn fit_clock_size(ui: &Ui, text: &str, start: f32, min: f32, max_width: f32) -> f32 {
    let mut size = start;
    loop {
        let width = clock_width(ui.painter(), text, &clock(size));
        if width <= max_width || size <= min {
            return size.max(min);
        }
        size = (size - 4.0).max(min);
    }
}

/// Fixed-width glyph cells keep a running clock from shifting sideways as digits change.
pub(crate) struct TabularClock {
    cells: Vec<(f32, Arc<Galley>)>,
    pub size: Vec2,
}

impl TabularClock {
    pub(crate) fn layout(painter: &Painter, text: &str, size: f32, color: Color32) -> Self {
        let font_id = clock(size);
        let digit = digit_cell(painter, &font_id);
        let mut cells = Vec::with_capacity(text.chars().count());
        let mut x = 0.0_f32;
        let mut height = 0.0_f32;
        for c in text.chars() {
            let galley = painter.layout_no_wrap(c.to_string(), font_id.clone(), color);
            let cell = if c.is_ascii_digit() {
                digit
            } else {
                digit * COLON_CELL
            };
            height = height.max(galley.size().y);
            cells.push((x + (cell - galley.size().x) / 2.0, galley));
            x += cell;
        }
        Self {
            cells,
            size: Vec2::new(x, height),
        }
    }

    pub(crate) fn paint(&self, painter: &Painter, top_left: Pos2, color: Color32) {
        for (offset, galley) in &self.cells {
            painter.galley(top_left + Vec2::new(*offset, 0.0), galley.clone(), color);
        }
    }
}

pub fn text_button_width(ui: &Ui, label: &str) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        font(Weight::Semibold, 14.0),
        Color32::PLACEHOLDER,
    );
    (galley.size().x + 12.0).max(44.0)
}

pub fn text_button(
    ui: &mut Ui,
    label: &str,
    color: Color32,
    enabled: bool,
    p: &Palette,
) -> Response {
    let width = text_button_width(ui, label);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = allocate(ui, Vec2::new(width, 44.0), sense, enabled);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let (hover_t, press_t) = state_times(ui.ctx(), response.id, hovered, pressed);
    let painter = ui.painter();
    let base = if enabled { color } else { p.ink_muted };
    let hover_color = mix(base, p.ink, 0.12);
    let press_color = mix(base, p.ink, 0.24);
    let text_color = motion::mix_state(base, hover_color, press_color, hover_t, press_t);
    let text_rect = painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font(Weight::Semibold, 14.0),
        text_color,
    );
    if enabled && hover_t > 0.0 {
        let y = text_rect.bottom() + 2.0;
        painter.line_segment(
            [
                Pos2::new(text_rect.left(), y),
                Pos2::new(text_rect.right(), y),
            ],
            Stroke::new(1.0, overlay(text_color, hover_t)),
        );
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub(crate) fn overlay_exit_rect(area: Rect) -> Rect {
    Rect::from_min_size(
        Pos2::new(area.right() - OVERLAY_EXIT_SIZE, area.top()),
        Vec2::splat(OVERLAY_EXIT_SIZE),
    )
}

pub(crate) fn overlay_exit(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    focused: bool,
    p: &Palette,
) -> Response {
    let response = ui.interact(
        rect,
        ui.make_persistent_id(("overlay_exit", label)),
        Sense::click(),
    );
    let hovered = response.hovered();
    let reduced = motion::reduced(ui.ctx());
    let hover_t = motion::ease(
        ui.ctx(),
        response.id.with("hover"),
        hovered,
        motion::FAST,
        reduced,
    );
    let painter = ui.painter();
    if hover_t > 0.0 {
        painter.rect_filled(rect, CornerRadius::ZERO, overlay(p.surface, hover_t));
    }
    let cross_t = if focused { 1.0 } else { hover_t };
    if cross_t > 0.0 {
        let center = rect.center();
        let stroke = Stroke::new(1.5, overlay(p.ink_muted, cross_t));
        painter.line_segment(
            [center + Vec2::new(-5.0, -5.0), center + Vec2::new(5.0, 5.0)],
            stroke,
        );
        painter.line_segment(
            [center + Vec2::new(5.0, -5.0), center + Vec2::new(-5.0, 5.0)],
            stroke,
        );
    }
    if focused {
        painter.rect_stroke(
            rect.shrink(1.0),
            CornerRadius::same(CORNER),
            Stroke::new(2.0, p.accent),
            StrokeKind::Inside,
        );
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
}

fn hatch_lines(rect: Rect) -> Vec<[Pos2; 2]> {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Vec::new();
    }
    let height = rect.height();
    let mut lines = Vec::new();
    let mut offset = -height;
    while offset < rect.width() {
        lines.push([
            Pos2::new(rect.left() + offset, rect.bottom()),
            Pos2::new(rect.left() + offset + height, rect.top()),
        ]);
        offset += HATCH_SPACING;
    }
    lines
}

pub(crate) fn paint_hatch(painter: &Painter, rect: Rect, p: &Palette) {
    let lines = hatch_lines(rect);
    if lines.is_empty() {
        return;
    }
    let clip = painter.with_clip_rect(rect);
    let stroke = Stroke::new(1.0, p.ink_muted);
    for [start, end] in lines {
        clip.line_segment([start, end], stroke);
    }
}

pub(crate) fn hatch_swatch(painter: &Painter, rect: Rect, p: &Palette) {
    painter.rect_filled(rect, CornerRadius::same(CORNER), p.line);
    paint_hatch(painter, rect, p);
}

pub(crate) fn hatch_tile(ui: &mut Ui, size: f32, p: &Palette) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    hatch_swatch(ui.painter(), rect, p);
    rect
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Theme;
    use crate::theme::{contrast, palette};

    const SAMPLES: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

    #[test]
    fn tabular_clock_cells_keep_clock_width_stable() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx, crate::model::AppFont::InstrumentSans);
        let output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            egui::Area::new(egui::Id::unique("clock-test")).show(ctx, |ui| {
                let a = TabularClock::layout(ui.painter(), "11:11", 112.0, Color32::WHITE);
                let b = TabularClock::layout(ui.painter(), "04:47", 112.0, Color32::WHITE);
                assert!(
                    (a.size.x - b.size.x).abs() < 0.01,
                    "{} vs {}",
                    a.size.x,
                    b.size.x
                );
                assert_eq!(a.cells.len(), 5);
                assert!(a.size.y > 0.0);
                let digit = digit_cell(ui.painter(), &crate::theme::clock(112.0));
                assert!(
                    (a.size.x - (digit * 4.0 + digit * COLON_CELL)).abs() < 0.01,
                    "{} vs {}",
                    a.size.x,
                    digit * 4.0 + digit * COLON_CELL
                );
                let wide = fit_clock_size(ui, "04:47", 112.0, 36.0, 10_000.0);
                assert_eq!(wide, 112.0);
                let narrow = fit_clock_size(ui, "04:47", 112.0, 36.0, 100.0);
                assert_eq!(narrow, 36.0);
                let fit = fit_clock_size(ui, "04:47", 112.0, 36.0, 250.0);
                assert!(fit > 36.0 && fit < 112.0, "fit {fit}");
                assert!(clock_width(ui.painter(), "04:47", &crate::theme::clock(fit)) <= 250.0);
            });
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn overlay_exit_rect_is_44px_at_top_right() {
        for (width, height) in [(340.0, 220.0), (430.0, 760.0)] {
            let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height));
            let exit = overlay_exit_rect(area);
            assert_eq!(exit.width(), 44.0);
            assert_eq!(exit.height(), 44.0);
            assert_eq!(exit.left(), width - 44.0);
            assert_eq!(exit.right(), width);
            assert_eq!(exit.top(), 0.0);
            assert_eq!(exit.bottom(), 44.0);
        }
        let offset = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(340.0, 220.0));
        assert_eq!(
            overlay_exit_rect(offset),
            Rect::from_min_max(Pos2::new(306.0, 20.0), Pos2::new(350.0, 64.0))
        );
    }

    #[test]
    fn hatch_lines_follow_5px_diagonal_grid() {
        let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(10.0, 10.0));
        let lines = hatch_lines(rect);
        assert_eq!(lines.len(), 4);
        for (index, [a, b]) in lines.iter().enumerate() {
            let offset = -10.0 + 5.0 * index as f32;
            assert_eq!(*a, Pos2::new(10.0 + offset, 30.0));
            assert_eq!(*b, Pos2::new(20.0 + offset, 20.0));
        }
        assert!(hatch_lines(Rect::from_min_size(Pos2::ZERO, Vec2::ZERO)).is_empty());
    }

    #[test]
    fn sampled_widget_state_colors_meet_wcag_aa() {
        for theme in Theme::ALL {
            let p = palette(theme);
            for hover_t in SAMPLES {
                for press_t in SAMPLES {
                    let (fill, text) = primary_colors(hover_t, press_t, &p);
                    let ratio = contrast(text, fill);
                    assert!(
                        ratio >= 4.5,
                        "{theme:?} primary {hover_t}/{press_t}: {ratio:.2}"
                    );
                    let (fill, stroke, text) = secondary_colors(hover_t, press_t, &p);
                    let ratio = contrast(text, fill);
                    assert!(
                        ratio >= 4.5,
                        "{theme:?} secondary text {hover_t}/{press_t}: {ratio:.2}"
                    );
                    if hover_t > 0.0 || press_t > 0.0 {
                        assert_ne!(stroke, p.line);
                    }
                    let (fill, text) = segment_colors(true, hover_t, press_t, true, &p);
                    let ratio = contrast(text, fill);
                    assert!(
                        ratio >= 4.5,
                        "{theme:?} segment active {hover_t}/{press_t}: {ratio:.2}"
                    );
                    let (fill, text) = segment_colors(false, hover_t, press_t, true, &p);
                    let ratio = contrast(text, fill);
                    assert!(
                        ratio >= 4.5,
                        "{theme:?} segment inactive {hover_t}/{press_t}: {ratio:.2}"
                    );
                    let (fill, mark) = checkbox_colors(true, true, hover_t, press_t, &p);
                    let ratio = contrast(mark, fill);
                    assert!(
                        ratio >= 4.5,
                        "{theme:?} checkbox checked {hover_t}/{press_t}: {ratio:.2}"
                    );
                }
            }
            for (label, fg, bg) in [
                ("secondary disabled text", p.ink_muted, p.bg),
                ("segment disabled inactive", p.ink_muted, p.bg),
                ("checkbox disabled checked", p.on_accent, p.ink_muted),
            ] {
                let ratio = contrast(fg, bg);
                assert!(ratio >= 4.5, "{theme:?} {label}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn interactive_text_states_meet_wcag_aa() {
        for theme in Theme::ALL {
            let p = palette(theme);
            for (label, fill) in [
                ("primary rest", p.accent),
                ("primary hover", mix(p.accent, p.ink, 0.10)),
                ("primary pressed", mix(p.accent, p.ink, 0.18)),
            ] {
                let ratio = contrast(p.on_accent, fill);
                assert!(ratio >= 4.5, "{theme:?} {label}: {ratio:.2} < 4.5");
            }
            for (label, fill) in [
                ("segment hover", mix(p.ink, p.bg, 0.08)),
                ("segment pressed", mix(p.ink, p.bg, 0.18)),
            ] {
                let ratio = contrast(p.bg, fill);
                assert!(ratio >= 4.5, "{theme:?} {label}: {ratio:.2} < 4.5");
            }
            for (label, fg, bg) in [
                ("disabled segment", p.ink_muted, p.bg),
                ("active row title on bg", mix(p.ink, p.bg, 0.38), p.bg),
                (
                    "active row title on surface",
                    mix(p.ink, p.bg, 0.38),
                    p.surface,
                ),
                ("disabled checked box", p.on_accent, p.ink_muted),
            ] {
                let ratio = contrast(fg, bg);
                assert!(ratio >= 4.5, "{theme:?} {label}: {ratio:.2} < 4.5");
            }
        }
    }
}
