//! System tray icon and context menu.
//!
//! Linux (GTK/AppIndicator) needs a GTK main loop, so the tray owns a dedicated
//! thread running `gtk::main()`. Windows and macOS create the tray on the main
//! thread, where their native event loop already runs.

use std::sync::mpsc::{self, Receiver};

use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const ICON_RGBA: &[u8] = include_bytes!("../assets/icon-64.rgba");
const ICON_SIZE: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    ToggleWindow,
    ToggleTimer,
    Stop,
    TakeBreak,
    ToggleMini,
    Quit,
}

fn action_for(id: &str) -> Option<TrayAction> {
    match id {
        "ammolite.show" => Some(TrayAction::ToggleWindow),
        "ammolite.toggle" => Some(TrayAction::ToggleTimer),
        "ammolite.stop" => Some(TrayAction::Stop),
        "ammolite.break" => Some(TrayAction::TakeBreak),
        "ammolite.mini" => Some(TrayAction::ToggleMini),
        "ammolite.quit" => Some(TrayAction::Quit),
        _ => None,
    }
}

/// What the tray menu and tooltip should show for the current app state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraySnapshot {
    /// Compact text for panels that show a label next to the icon.
    pub title: String,
    pub tooltip: String,
    pub window_label: &'static str,
    pub toggle_label: &'static str,
    pub toggle_enabled: bool,
    pub stop_label: &'static str,
    pub stop_enabled: bool,
    pub break_enabled: bool,
    pub mini_label: &'static str,
}

fn icon() -> Result<Icon, String> {
    Icon::from_rgba(ICON_RGBA.to_vec(), ICON_SIZE, ICON_SIZE)
        .map_err(|err| format!("Could not create tray icon: {err}"))
}

struct TrayItems {
    window: MenuItem,
    toggle: MenuItem,
    stop: MenuItem,
    break_item: MenuItem,
    mini: MenuItem,
    _quit: MenuItem,
}

impl TrayItems {
    fn build() -> Result<(Menu, TrayItems), String> {
        let menu = Menu::new();
        let window = MenuItem::with_id("ammolite.show", "Hide Ammolite", true, None);
        let toggle = MenuItem::with_id("ammolite.toggle", "Start", true, None);
        let stop = MenuItem::with_id("ammolite.stop", "Stop", false, None);
        let break_item = MenuItem::with_id("ammolite.break", "Take a break", false, None);
        let mini = MenuItem::with_id("ammolite.mini", "Mini mode", true, None);
        let quit = MenuItem::with_id("ammolite.quit", "Quit Ammolite", true, None);
        for item in [&window, &toggle, &stop, &break_item, &mini, &quit] {
            menu.append(item)
                .map_err(|err| format!("Could not build tray menu: {err}"))?;
        }
        Ok((
            menu,
            TrayItems {
                window,
                toggle,
                stop,
                break_item,
                mini,
                _quit: quit,
            },
        ))
    }

    fn apply(&self, snapshot: &TraySnapshot) {
        self.window.set_text(snapshot.window_label);
        self.toggle.set_text(snapshot.toggle_label);
        self.toggle.set_enabled(snapshot.toggle_enabled);
        self.stop.set_text(snapshot.stop_label);
        self.stop.set_enabled(snapshot.stop_enabled);
        self.break_item.set_enabled(snapshot.break_enabled);
        self.mini.set_text(snapshot.mini_label);
    }
}

fn apply_snapshot(icon: &TrayIcon, items: &TrayItems, snapshot: &TraySnapshot) {
    items.apply(snapshot);
    #[cfg(target_os = "linux")]
    {
        // AppIndicator has no tooltip; its label is the visible panel text.
        icon.set_title(Some(snapshot.title.as_str()));
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = icon.set_tooltip(Some(snapshot.tooltip.as_str()));
    }
}

fn install_menu_handler(sender: mpsc::Sender<TrayAction>, ctx: egui::Context) {
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
        if let Some(action) = action_for(event.id.as_ref()) {
            let _ = sender.send(action);
            ctx.request_repaint();
        }
    })));
}

#[cfg(not(target_os = "linux"))]
fn install_click_handler(sender: mpsc::Sender<TrayAction>, ctx: egui::Context) {
    use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = sender.send(TrayAction::ToggleWindow);
            ctx.request_repaint();
        }
    }));
}

pub struct Tray {
    actions: Receiver<TrayAction>,
    #[cfg(target_os = "linux")]
    updates: mpsc::Sender<TraySnapshot>,
    #[cfg(not(target_os = "linux"))]
    icon: TrayIcon,
    #[cfg(not(target_os = "linux"))]
    items: TrayItems,
}

impl std::fmt::Debug for Tray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tray")
    }
}

impl Tray {
    /// Create the tray. On Linux this blocks until the tray thread has
    /// initialised; on failure the app continues without a tray.
    pub fn new(ctx: egui::Context) -> Option<Tray> {
        let (sender, actions) = mpsc::channel();
        #[cfg(target_os = "linux")]
        {
            let (updates, updates_rx) = mpsc::channel::<TraySnapshot>();
            let (ready_tx, ready_rx) = mpsc::channel();
            std::thread::Builder::new()
                .name("ammolite-tray".to_owned())
                .spawn(move || {
                    if gtk::init().is_err() {
                        let _ = ready_tx.send(false);
                        return;
                    }
                    let built = (|| -> Result<(), String> {
                        let (menu, items) = TrayItems::build()?;
                        install_menu_handler(sender, ctx.clone());
                        let icon = TrayIconBuilder::new()
                            .with_menu(Box::new(menu))
                            .with_tooltip("Ammolite")
                            .with_icon(icon()?)
                            .build()
                            .map_err(|err| format!("Could not build tray icon: {err}"))?;
                        // The timeout source keeps the icon and menu handles alive
                        // for as long as the GTK loop runs.
                        gtk::glib::timeout_add_local(
                            std::time::Duration::from_millis(50),
                            move || {
                                while let Ok(snapshot) = updates_rx.try_recv() {
                                    apply_snapshot(&icon, &items, &snapshot);
                                }
                                gtk::glib::ControlFlow::Continue
                            },
                        );
                        Ok(())
                    })();
                    match built {
                        Ok(()) => {
                            let _ = ready_tx.send(true);
                            gtk::main();
                        }
                        Err(_) => {
                            let _ = ready_tx.send(false);
                        }
                    }
                })
                .ok()?;
            if ready_rx
                .recv_timeout(std::time::Duration::from_secs(3))
                .unwrap_or(false)
            {
                Some(Tray { actions, updates })
            } else {
                None
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let (menu, items) = TrayItems::build().ok()?;
            install_menu_handler(sender.clone(), ctx.clone());
            install_click_handler(sender, ctx);
            let icon = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                // Left click toggles the window; the menu stays on right click.
                .with_menu_on_left_click(false)
                .with_tooltip("Ammolite")
                .with_icon(icon().ok()?)
                .build()
                .ok()?;
            Some(Tray {
                actions,
                icon,
                items,
            })
        }
    }

    pub fn try_recv(&self) -> Option<TrayAction> {
        self.actions.try_recv().ok()
    }

    pub fn update(&self, snapshot: TraySnapshot) {
        #[cfg(target_os = "linux")]
        {
            let _ = self.updates.send(snapshot);
        }
        #[cfg(not(target_os = "linux"))]
        {
            apply_snapshot(&self.icon, &self.items, &snapshot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_map_to_tray_actions() {
        assert_eq!(action_for("ammolite.show"), Some(TrayAction::ToggleWindow));
        assert_eq!(action_for("ammolite.toggle"), Some(TrayAction::ToggleTimer));
        assert_eq!(action_for("ammolite.stop"), Some(TrayAction::Stop));
        assert_eq!(action_for("ammolite.break"), Some(TrayAction::TakeBreak));
        assert_eq!(action_for("ammolite.mini"), Some(TrayAction::ToggleMini));
        assert_eq!(action_for("ammolite.quit"), Some(TrayAction::Quit));
        assert_eq!(action_for("other"), None);
    }
}
