#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;

use ammolite::app::{unix_now, App};
use ammolite::model::Store;
use ammolite::theme;

const INSTANCE_PORT: u16 = 47832;

/// Hold a local port for the lifetime of the process. A second launch bumps
/// the first window back into view and exits, so two windows never write the
/// same state file.
fn single_instance() -> Option<TcpListener> {
    TcpListener::bind(("127.0.0.1", INSTANCE_PORT)).ok()
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--apply-update") {
        std::process::exit(ammolite::update::helper_main(&args[2..]));
    }
    let Some(listener) = single_instance() else {
        let _ = TcpStream::connect(("127.0.0.1", INSTANCE_PORT));
        return Ok(());
    };
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("Ammolite")
            .with_inner_size([430.0, 760.0])
            .with_decorations(false)
            .with_min_inner_size([360.0, 520.0])
            .with_resizable(true)
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/icon-64.rgba").to_vec(),
                width: 64,
                height: 64,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "Ammolite",
        options,
        Box::new(move |cc| {
            let (activate_tx, activate_rx) = mpsc::channel();
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                for _ in listener.incoming().flatten() {
                    if activate_tx.send(()).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
            let mut app = App::new(Store::new(), unix_now());
            theme::install_fonts(&cc.egui_ctx, app.state.settings.app_font);
            app.attach_instance_listener(activate_rx);
            let _ = ammolite::autostart::set(app.state.settings.launch_at_login);
            app.attach_tray(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}
