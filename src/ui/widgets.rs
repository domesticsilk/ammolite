use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Painter, Pos2, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
};

use crate::theme::{font, Palette, Weight};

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

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

pub fn focus_ring(painter: &Painter, rect: Rect, radius: u8, p: &Palette) {
    painter.rect_stroke(
        rect.expand(2.0),
        CornerRadius::same(radius.saturating_add(2)),
        Stroke::new(2.0, p.accent),
        StrokeKind::Middle,
    );
}

pub fn button(
    ui: &mut Ui,
    label: &str,
    kind: Kind,
    focused: bool,
    enabled: bool,
    p: &Palette,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font(Weight::Semibold, 14.0), p.ink);
    let min_width = match kind {
        Kind::Primary => 120.0,
        Kind::Secondary => 88.0,
    };
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let width = (galley.size().x + 36.0).max(min_width);
    let (rect, response) = allocate(ui, Vec2::new(width, 44.0), sense, enabled);
    let painter = ui.painter();
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();

    let (fill, stroke, text_color) = match kind {
        Kind::Primary => {
            if !enabled {
                (p.surface, Stroke::new(1.0, p.line), p.ink_muted)
            } else {
                let fill = if pressed {
                    mix(p.accent, p.ink, 0.18)
                } else if hovered {
                    mix(p.accent, p.ink, 0.10)
                } else {
                    p.accent
                };
                (fill, Stroke::NONE, p.on_accent)
            }
        }
        Kind::Secondary => {
            let text = if enabled { p.ink } else { p.ink_muted };
            if !enabled {
                (Color32::TRANSPARENT, Stroke::new(1.0, p.line), text)
            } else if pressed {
                (p.surface, Stroke::new(1.0, p.ink), text)
            } else if hovered {
                (p.surface, Stroke::new(1.0, p.ink_muted), text)
            } else {
                (Color32::TRANSPARENT, Stroke::new(1.0, p.line), text)
            }
        }
    };

    painter.rect_filled(rect, CornerRadius::same(6), fill);
    if stroke.width > 0.0 {
        painter.rect_stroke(rect, CornerRadius::same(6), stroke, StrokeKind::Inside);
    }
    if focused {
        focus_ring(painter, rect, 6, p);
    }
    painter.text(
        rect.center(),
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

pub fn checkbox(
    ui: &mut Ui,
    checked: bool,
    focused: bool,
    enabled: bool,
    p: &Palette,
    label: &str,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = allocate(ui, Vec2::new(44.0, 44.0), sense, enabled);
    let box_rect = Rect::from_center_size(rect.center(), Vec2::new(18.0, 18.0));
    let painter = ui.painter();
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let radius = CornerRadius::same(2);

    if checked {
        let fill = if !enabled {
            p.ink_muted
        } else if pressed {
            mix(p.accent, p.ink, 0.18)
        } else if hovered {
            mix(p.accent, p.ink, 0.10)
        } else {
            p.accent
        };
        painter.rect_filled(box_rect, radius, fill);
        let stroke = Stroke::new(2.0, p.on_accent);
        let a = Pos2::new(box_rect.left() + 4.5, box_rect.center().y);
        let b = Pos2::new(box_rect.left() + 7.8, box_rect.bottom() - 4.5);
        let c = Pos2::new(box_rect.right() - 4.0, box_rect.top() + 4.8);
        painter.line_segment([a, b], stroke);
        painter.line_segment([b, c], stroke);
    } else {
        let stroke_color = if !enabled {
            p.line
        } else if hovered {
            p.ink
        } else {
            p.ink_muted
        };
        let fill = if hovered && enabled {
            p.surface
        } else {
            Color32::TRANSPARENT
        };
        painter.rect_filled(box_rect, radius, fill);
        painter.rect_stroke(
            box_rect,
            radius,
            Stroke::new(1.5, stroke_color),
            StrokeKind::Inside,
        );
    }

    if focused {
        focus_ring(painter, box_rect, 2, p);
    }
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, checked, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn segment(
    ui: &mut Ui,
    label: &str,
    active: bool,
    focused: bool,
    enabled: bool,
    p: &Palette,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font(Weight::Semibold, 13.5), p.ink);
    let width = (galley.size().x + 32.0).max(88.0);
    segment_sized(ui, label, width, active, focused, enabled, p)
}

pub fn segment_sized(
    ui: &mut Ui,
    label: &str,
    width: f32,
    active: bool,
    focused: bool,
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
    let painter = ui.painter();
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();

    let fill = if active {
        if enabled && pressed {
            mix(p.ink, p.bg, 0.18)
        } else if enabled && hovered {
            mix(p.ink, p.bg, 0.08)
        } else {
            p.ink
        }
    } else if hovered {
        p.surface
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(inner, CornerRadius::same(4), fill);
    }
    let text_color = if active {
        p.bg
    } else if !enabled {
        p.ink_muted
    } else if hovered {
        p.ink
    } else {
        p.ink_muted
    };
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
    if focused {
        focus_ring(painter, inner, 4, p);
    }
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, active, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn text_button_width(ui: &Ui, label: &str) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        font(Weight::Semibold, 12.5),
        Color32::PLACEHOLDER,
    );
    (galley.size().x + 12.0).max(44.0)
}

pub fn text_button(
    ui: &mut Ui,
    label: &str,
    color: Color32,
    focused: bool,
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
    let painter = ui.painter();
    let color = if enabled { color } else { p.ink_muted };
    let hovered = enabled && response.hovered();
    let text_rect = painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font(Weight::Semibold, 12.5),
        color,
    );
    if hovered {
        let y = text_rect.bottom() + 2.0;
        painter.line_segment(
            [
                Pos2::new(text_rect.left(), y),
                Pos2::new(text_rect.right(), y),
            ],
            Stroke::new(1.0, color),
        );
    }
    if focused {
        focus_ring(painter, rect.shrink(8.0), 2, p);
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Theme;
    use crate::theme::{contrast, palette};

    #[test]
    fn interactive_text_states_meet_wcag_aa() {
        for theme in [Theme::Light, Theme::Dark] {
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
