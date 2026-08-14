//! Freedesktop StatusNotifierItem tray integration.
//!
//! GNOME needs an AppIndicator/StatusNotifier extension to display legacy tray
//! items. Ubuntu enables this by default; unsupported shells simply omit the icon.

use crate::backend::Command;
use ksni::{
    menu::{MenuItem, StandardItem},
    Tray, TrayMethods,
};
use std::sync::mpsc::{self, Sender};

#[derive(Debug, Clone)]
pub enum TrayEvent {
    Quit,
}

pub struct TrayController {
    updates: Sender<bool>,
}

impl TrayController {
    pub fn start(backend: Sender<Command>, ui_events: Sender<TrayEvent>) -> Self {
        let (updates, update_rx) = mpsc::channel::<bool>();
        std::thread::Builder::new()
            .name("status-notifier".into())
            .spawn(move || {
                let tray = AwakeTray {
                    enabled: false,
                    backend,
                    ui_events,
                };
                let handle = match async_io::block_on(tray.spawn()) {
                    Ok(handle) => handle,
                    // No watcher is normal on desktops without a tray host.
                    Err(error) => {
                        eprintln!("StatusNotifierItem unavailable: {error}");
                        return;
                    }
                };
                while let Ok(enabled) = update_rx.recv() {
                    let _ = async_io::block_on(handle.update(move |tray| tray.enabled = enabled));
                }
            })
            .expect("start tray thread");
        Self { updates }
    }

    pub fn set_enabled(&self, enabled: bool) {
        let _ = self.updates.send(enabled);
    }
}

struct AwakeTray {
    enabled: bool,
    backend: Sender<Command>,
    ui_events: Sender<TrayEvent>,
}

impl Tray for AwakeTray {
    fn id(&self) -> String {
        "screen-awake".into()
    }
    fn title(&self) -> String {
        if self.enabled {
            "Screen Awake — Enabled"
        } else {
            "Screen Awake — Disabled"
        }
        .into()
    }
    fn icon_name(&self) -> String {
        if self.enabled {
            "screen-awake-on"
        } else {
            "screen-awake-off"
        }
        .into()
    }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let enable = self.backend.clone();
        let disable = self.backend.clone();
        let quit = self.ui_events.clone();
        vec![
            StandardItem {
                label: "Enable".into(),
                enabled: !self.enabled,
                activate: Box::new(move |_| {
                    let _ = enable.send(Command::Enable);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Disable".into(),
                enabled: self.enabled,
                activate: Box::new(move |_| {
                    let _ = disable.send(Command::Disable);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(move |_| {
                    let _ = quit.send(TrayEvent::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}
