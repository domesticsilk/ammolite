use std::sync::Arc;

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke,
    TextStyle, Visuals,
};

use crate::model::{AppFont, Theme};

const REGULAR: &[u8] = include_bytes!("../assets/fonts/InstrumentSans-Regular.ttf");
const MEDIUM: &[u8] = include_bytes!("../assets/fonts/InstrumentSans-Medium.ttf");
const SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/InstrumentSans-SemiBold.ttf");
const BOLD: &[u8] = include_bytes!("../assets/fonts/InstrumentSans-Bold.ttf");
const VAZIR_REGULAR: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Regular.ttf");
const VAZIR_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Medium.ttf");
const VAZIR_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-SemiBold.ttf");
const VAZIR_BOLD: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Bold.ttf");
const ATKINSON_REGULAR: &[u8] = include_bytes!("../assets/fonts/AtkinsonHyperlegible-Regular.ttf");
const ATKINSON_BOLD: &[u8] = include_bytes!("../assets/fonts/AtkinsonHyperlegible-Bold.ttf");
const MONO_MEDIUM: &[u8] = include_bytes!("../assets/fonts/SplineSansMono-Medium.ttf");
const MONO_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/SplineSansMono-SemiBold.ttf");
const MONO_BOLD: &[u8] = include_bytes!("../assets/fonts/SplineSansMono-Bold.ttf");

/// Registered font-data name carrying `weight` for `app_font`.
/// Weight substitutions: Atkinson Hyperlegible ships Regular/Bold only, so
/// Medium reads Regular and Semibold reads Bold; Spline Sans Mono has no
/// Regular, so Regular reads Medium.
pub fn font_data_name(app_font: AppFont, weight: Weight) -> &'static str {
    match (app_font, weight) {
        (AppFont::InstrumentSans, Weight::Regular) => "instrument-regular",
        (AppFont::InstrumentSans, Weight::Medium) => "instrument-medium",
        (AppFont::InstrumentSans, Weight::Semibold) => "instrument-semibold",
        (AppFont::InstrumentSans, Weight::Bold) => "instrument-bold",
        (AppFont::Vazirmatn, Weight::Regular) => "vazirmatn-regular",
        (AppFont::Vazirmatn, Weight::Medium) => "vazirmatn-medium",
        (AppFont::Vazirmatn, Weight::Semibold) => "vazirmatn-semibold",
        (AppFont::Vazirmatn, Weight::Bold) => "vazirmatn-bold",
        (AppFont::AtkinsonHyperlegible, Weight::Regular | Weight::Medium) => "atkinson-regular",
        (AppFont::AtkinsonHyperlegible, Weight::Semibold | Weight::Bold) => "atkinson-bold",
        (AppFont::SplineSansMono, Weight::Regular | Weight::Medium) => "spline-mono-medium",
        (AppFont::SplineSansMono, Weight::Semibold) => "spline-mono-semibold",
        (AppFont::SplineSansMono, Weight::Bold) => "spline-mono-bold",
    }
}

fn preview_family_name(app_font: AppFont, weight: Weight) -> String {
    let slug = match app_font {
        AppFont::InstrumentSans => "instrument",
        AppFont::Vazirmatn => "vazirmatn",
        AppFont::AtkinsonHyperlegible => "atkinson",
        AppFont::SplineSansMono => "spline-mono",
    };
    let weight = match weight {
        Weight::Regular => "regular",
        Weight::Medium => "medium",
        Weight::Semibold => "semibold",
        Weight::Bold => "bold",
    };
    format!("preview-{slug}-{weight}")
}

/// FontId rendering in `app_font` itself, for the Settings picker previews,
/// independent of the currently selected UI font.
pub fn preview_font(app_font: AppFont, weight: Weight, size: f32) -> FontId {
    FontId::new(
        size,
        FontFamily::Name(preview_family_name(app_font, weight).into()),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub line: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub rest: Color32,
    pub on_rest: Color32,
    pub danger: Color32,
}

pub fn palette(theme: Theme) -> Palette {
    crate::theme_catalog::palette(theme)
}

pub fn font(weight: Weight, size: f32) -> FontId {
    let family = match weight {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FontFamily::Name("medium".into()),
        Weight::Semibold => FontFamily::Name("semibold".into()),
        Weight::Bold => FontFamily::Name("bold".into()),
    };
    FontId::new(size, family)
}

pub fn mono(weight: Weight, size: f32) -> FontId {
    let family = match weight {
        Weight::Semibold => FontFamily::Name("mono-semibold".into()),
        Weight::Bold => FontFamily::Name("mono-bold".into()),
        Weight::Regular | Weight::Medium => FontFamily::Name("mono-medium".into()),
    };
    FontId::new(size, family)
}

pub fn clock(size: f32) -> FontId {
    mono(Weight::Medium, size)
}

pub fn install_fonts(ctx: &egui::Context, app_font: AppFont) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        ("instrument-regular", REGULAR),
        ("instrument-medium", MEDIUM),
        ("instrument-semibold", SEMIBOLD),
        ("instrument-bold", BOLD),
        ("vazirmatn-regular", VAZIR_REGULAR),
        ("vazirmatn-medium", VAZIR_MEDIUM),
        ("vazirmatn-semibold", VAZIR_SEMIBOLD),
        ("vazirmatn-bold", VAZIR_BOLD),
        ("atkinson-regular", ATKINSON_REGULAR),
        ("atkinson-bold", ATKINSON_BOLD),
        ("spline-mono-medium", MONO_MEDIUM),
        ("spline-mono-semibold", MONO_SEMIBOLD),
        ("spline-mono-bold", MONO_BOLD),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let sans_fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mono_fallback = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    // Chosen face first, then Vazirmatn so Persian/Arabic glyphs never render
    // as boxes in task titles, then Instrument Sans, then egui defaults.
    let ui_family = |weight: Weight| {
        let mut list = vec![
            font_data_name(app_font, weight).to_owned(),
            font_data_name(AppFont::Vazirmatn, weight).to_owned(),
            font_data_name(AppFont::InstrumentSans, weight).to_owned(),
        ];
        list.dedup();
        list.extend(sans_fallback.iter().cloned());
        list
    };
    fonts
        .families
        .insert(FontFamily::Proportional, ui_family(Weight::Regular));
    for (family_name, weight) in [
        ("medium", Weight::Medium),
        ("semibold", Weight::Semibold),
        ("bold", Weight::Bold),
    ] {
        fonts
            .families
            .insert(FontFamily::Name(family_name.into()), ui_family(weight));
    }
    // Picker previews render each candidate in its own face.
    for candidate in AppFont::ALL {
        for weight in [
            Weight::Regular,
            Weight::Medium,
            Weight::Semibold,
            Weight::Bold,
        ] {
            let mut list = vec![
                font_data_name(candidate, weight).to_owned(),
                font_data_name(AppFont::Vazirmatn, weight).to_owned(),
                font_data_name(AppFont::InstrumentSans, weight).to_owned(),
            ];
            list.dedup();
            list.extend(sans_fallback.iter().cloned());
            fonts.families.insert(
                FontFamily::Name(preview_family_name(candidate, weight).into()),
                list,
            );
        }
    }
    // Spline Sans Mono stays the numeric/clock face for every UI font.
    let mono_family = |front: &str| {
        let mut list = vec![front.to_owned(), "vazirmatn-medium".to_owned()];
        list.extend(mono_fallback.iter().cloned());
        list
    };
    fonts
        .families
        .insert(FontFamily::Monospace, mono_family("spline-mono-medium"));
    for (family_name, font_name) in [
        ("mono-medium", "spline-mono-medium"),
        ("mono-semibold", "spline-mono-semibold"),
        ("mono-bold", "spline-mono-bold"),
    ] {
        fonts
            .families
            .insert(FontFamily::Name(family_name.into()), mono_family(font_name));
    }
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, theme: Theme, reduced_motion: bool) {
    let p = palette(theme);
    let light = theme.is_light();
    ctx.set_theme(if light {
        egui::ThemePreference::Light
    } else {
        egui::ThemePreference::Dark
    });
    let mut visuals = if light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.bg;
    visuals.faint_bg_color = p.surface;
    visuals.extreme_bg_color = p.surface;
    visuals.override_text_color = Some(p.ink);
    visuals.weak_text_color = Some(p.ink_muted);
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.accent;
    visuals.error_fg_color = p.danger;
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0, p.on_accent);
    visuals.window_stroke = Stroke::new(1.0, p.line);
    visuals.window_corner_radius = CornerRadius::same(crate::ui::widgets::CORNER);
    visuals.menu_corner_radius = CornerRadius::same(crate::ui::widgets::CORNER);
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.ink_muted);
    widgets.inactive.bg_fill = Color32::TRANSPARENT;
    widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    widgets.inactive.bg_stroke = Stroke::new(1.0, p.line);
    widgets.inactive.fg_stroke = Stroke::new(1.0, p.ink);
    widgets.hovered.bg_fill = p.surface;
    widgets.hovered.weak_bg_fill = p.surface;
    widgets.hovered.bg_stroke = Stroke::new(1.0, p.ink_muted);
    widgets.hovered.fg_stroke = Stroke::new(1.0, p.ink);
    widgets.active.bg_fill = p.surface;
    widgets.active.weak_bg_fill = p.surface;
    widgets.active.bg_stroke = Stroke::new(1.0, p.ink);
    widgets.active.fg_stroke = Stroke::new(1.0, p.ink);
    widgets.open.bg_fill = p.surface;
    widgets.open.weak_bg_fill = p.surface;
    widgets.open.bg_stroke = Stroke::new(1.0, p.ink_muted);
    widgets.open.fg_stroke = Stroke::new(1.0, p.ink);
    for w in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(crate::ui::widgets::CORNER);
    }

    ctx.set_visuals(visuals);
    let default_animation = egui::Style::default().animation_time;
    ctx.all_styles_mut(|style| {
        style.animation_time = if reduced_motion {
            0.0
        } else {
            default_animation
        };
        style
            .text_styles
            .insert(TextStyle::Body, font(Weight::Regular, 15.0));
        style
            .text_styles
            .insert(TextStyle::Button, font(Weight::Semibold, 14.0));
        style
            .text_styles
            .insert(TextStyle::Small, font(Weight::Medium, 12.5));
        style
            .text_styles
            .insert(TextStyle::Heading, font(Weight::Semibold, 20.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, mono(Weight::Medium, 14.0));
        style.spacing.button_padding = egui::vec2(14.0, 10.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.scroll = egui::style::ScrollStyle::solid();
    });
}

/// WCAG 2.1 relative luminance contrast ratio.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        let channel = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Theme;
    use egui::Color32;

    fn assert_aa(theme: Theme, fg: Color32, bg: Color32, label: &str) {
        let ratio = contrast(fg, bg);
        assert!(ratio >= 4.5, "{theme:?} {label}: {ratio:.2} < 4.5");
    }

    #[test]
    fn app_font_weight_mapping_and_substitutions() {
        assert_eq!(
            font_data_name(AppFont::InstrumentSans, Weight::Medium),
            "instrument-medium"
        );
        assert_eq!(
            font_data_name(AppFont::Vazirmatn, Weight::Semibold),
            "vazirmatn-semibold"
        );
        // Atkinson ships Regular/Bold only; Spline Mono has no Regular.
        assert_eq!(
            font_data_name(AppFont::AtkinsonHyperlegible, Weight::Medium),
            "atkinson-regular"
        );
        assert_eq!(
            font_data_name(AppFont::AtkinsonHyperlegible, Weight::Semibold),
            "atkinson-bold"
        );
        assert_eq!(
            font_data_name(AppFont::SplineSansMono, Weight::Regular),
            "spline-mono-medium"
        );
        for app_font in AppFont::ALL {
            for weight in [
                Weight::Regular,
                Weight::Medium,
                Weight::Semibold,
                Weight::Bold,
            ] {
                assert_eq!(
                    preview_font(app_font, weight, 15.0).family,
                    FontFamily::Name(preview_family_name(app_font, weight).into())
                );
            }
        }
    }

    #[test]
    fn font_helpers_map_to_named_families() {
        assert_eq!(font(Weight::Regular, 15.0).family, FontFamily::Proportional);
        assert_eq!(
            font(Weight::Semibold, 17.0).family,
            FontFamily::Name("semibold".into())
        );
        assert_eq!(
            mono(Weight::Medium, 12.5).family,
            FontFamily::Name("mono-medium".into())
        );
        assert_eq!(
            mono(Weight::Semibold, 14.0).family,
            FontFamily::Name("mono-semibold".into())
        );
        assert_eq!(
            mono(Weight::Bold, 72.0).family,
            FontFamily::Name("mono-bold".into())
        );
        assert_eq!(clock(72.0).family, FontFamily::Name("mono-medium".into()));
        assert_eq!(clock(72.0).size, 72.0);
    }

    #[test]
    fn reduced_motion_zeroes_egui_animation_time_and_full_restores_default() {
        let ctx = egui::Context::default();
        apply(&ctx, Theme::Light, true);
        assert_eq!(ctx.style_of(egui::Theme::Light).animation_time, 0.0);
        apply(&ctx, Theme::Dark, false);
        assert_eq!(
            ctx.style_of(egui::Theme::Dark).animation_time,
            egui::Style::default().animation_time
        );
    }

    #[test]
    fn light_theme_text_tokens_meet_wcag_aa() {
        let p = palette(Theme::Light);
        assert_aa(Theme::Light, p.ink, p.bg, "ink on bg");
        assert_aa(Theme::Light, p.ink, p.surface, "ink on surface");
        assert_aa(Theme::Light, p.ink_muted, p.bg, "ink_muted on bg");
        assert_aa(Theme::Light, p.ink_muted, p.surface, "ink_muted on surface");
        assert_aa(Theme::Light, p.on_accent, p.accent, "on_accent on accent");
        assert_aa(Theme::Light, p.on_rest, p.rest, "on_rest on rest");
        assert_aa(Theme::Light, p.danger, p.bg, "danger on bg");
    }

    #[test]
    fn dark_theme_text_tokens_meet_wcag_aa() {
        let p = palette(Theme::Dark);
        assert_aa(Theme::Dark, p.ink, p.bg, "ink on bg");
        assert_aa(Theme::Dark, p.ink, p.surface, "ink on surface");
        assert_aa(Theme::Dark, p.ink_muted, p.bg, "ink_muted on bg");
        assert_aa(Theme::Dark, p.ink_muted, p.surface, "ink_muted on surface");
        assert_aa(Theme::Dark, p.on_accent, p.accent, "on_accent on accent");
        assert_aa(Theme::Dark, p.on_rest, p.rest, "on_rest on rest");
        assert_aa(Theme::Dark, p.danger, p.bg, "danger on bg");
    }

    #[test]
    fn all_catalog_themes_meet_wcag_aa_and_split_accent_rest() {
        for theme in Theme::ALL {
            let p = palette(theme);
            assert_aa(theme, p.ink, p.bg, "ink on bg");
            assert_aa(theme, p.ink, p.surface, "ink on surface");
            assert_aa(theme, p.ink_muted, p.bg, "ink_muted on bg");
            assert_aa(theme, p.ink_muted, p.surface, "ink_muted on surface");
            assert_aa(theme, p.on_accent, p.accent, "on_accent on accent");
            assert_aa(theme, p.on_rest, p.rest, "on_rest on rest");
            assert_aa(theme, p.danger, p.bg, "danger on bg");
            assert_aa(theme, p.ink, p.line, "ink on line");
            assert_aa(theme, p.bg, p.ink, "picker cursor bg on ink");
            assert_ne!(p.accent, p.rest, "{theme:?}");
        }
    }
}
