use egui::Ui;

use crate::app::App;
use crate::theme::Palette;

pub fn console(ui: &mut Ui, _app: &mut App, _now: i64, _column_width: f32, _p: &Palette) {
    ui.label("Focus");
}
