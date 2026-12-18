use egui::Ui;

use crate::app::App;
use crate::theme::Palette;

pub fn ledger(ui: &mut Ui, _app: &mut App, _now: i64, _p: &Palette) {
    ui.label("Tasks");
}
