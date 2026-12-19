#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use ammolite::app::{unix_now, App};
use ammolite::model::Store;
use ammolite::theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("Ammolite")
            .with_inner_size([430.0, 760.0])
            .with_decorations(false)
            .with_min_inner_size([360.0, 520.0])
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "Ammolite",
        options,
        Box::new(|cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(App::new(Store::new(), unix_now())))
        }),
    )
}
