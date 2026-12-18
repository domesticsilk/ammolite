use ammolite::theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("Ammolite")
            .with_inner_size([430.0, 760.0])
            .with_min_inner_size([360.0, 520.0])
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "Ammolite",
        options,
        Box::new(|cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(EmptyApp))
        }),
    )
}

struct EmptyApp;

impl eframe::App for EmptyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("Ammolite");
        });
    }
}
