//! Backend worker and D-Bus inhibition providers.

mod inhibitor;

use crate::{
    config::{set_autostart, AppSettings, SettingsStore},
    model::InhibitionStatus,
};
use inhibitor::{Inhibitor, Lock};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
};

#[derive(Debug, Clone)]
pub enum Command {
    Enable,
    Disable,
    SetAutostart(bool),
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum Event {
    Status(InhibitionStatus),
    Settings(AppSettings),
    Notice(String),
}

/// Thread-backed boundary between GTK and blocking D-Bus/filesystem operations.
pub struct BackendService {
    pub commands: Sender<Command>,
    pub events: Receiver<Event>,
    worker: Option<JoinHandle<()>>,
}

impl BackendService {
    pub fn start() -> Self {
        let (command_tx, command_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("inhibition-worker".into())
            .spawn(move || run(command_rx, event_tx))
            .expect("start inhibition worker");
        Self {
            commands: command_tx,
            events: event_rx,
            worker: Some(worker),
        }
    }

    pub fn shutdown(&mut self) {
        let _ = self.commands.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for BackendService {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run(commands: Receiver<Command>, events: Sender<Event>) {
    let store = SettingsStore::from_xdg();
    let mut settings = store.load();
    let _ = events.send(Event::Settings(settings.clone()));
    let mut active: Option<Lock> = None;

    if settings.restore_enabled {
        enable(&mut active, &events, &mut settings, &store);
    }

    while let Ok(command) = commands.recv() {
        match command {
            Command::Enable if active.is_none() => {
                enable(&mut active, &events, &mut settings, &store)
            }
            Command::Disable => disable(&mut active, &events, &mut settings, &store),
            Command::SetAutostart(value) => {
                if let Err(error) = set_autostart(value) {
                    let _ = events.send(Event::Notice(format!(
                        "Could not update auto start: {error}"
                    )));
                } else {
                    settings.autostart = value;
                    let _ = store.save(&settings);
                    let _ = events.send(Event::Settings(settings.clone()));
                }
            }
            Command::Shutdown => {
                disable(&mut active, &events, &mut settings, &store);
                break;
            }
            _ => {}
        }
    }
}

fn enable(
    active: &mut Option<Lock>,
    events: &Sender<Event>,
    settings: &mut AppSettings,
    store: &SettingsStore,
) {
    let _ = events.send(Event::Status(InhibitionStatus::Working));
    match Inhibitor::acquire() {
        Ok(lock) => {
            let method = lock.method();
            let detail = lock.describe();
            *active = Some(lock);
            settings.restore_enabled = true;
            let _ = store.save(settings);
            let _ = events.send(Event::Status(InhibitionStatus::Enabled {
                method,
                detail: detail.clone(),
                since: std::time::SystemTime::now(),
            }));
            let _ = events.send(Event::Notice(format!(
                "Screen awake enabled using {detail}"
            )));
        }
        Err(error) => {
            settings.restore_enabled = false;
            let _ = store.save(settings);
            let _ = events.send(Event::Status(InhibitionStatus::Error(error.to_string())));
        }
    }
}

fn disable(
    active: &mut Option<Lock>,
    events: &Sender<Event>,
    settings: &mut AppSettings,
    store: &SettingsStore,
) {
    // Dropping the D-Bus cookie/fd releases the active inhibition lock.
    let was_active = active.take().is_some();
    if settings.restore_enabled {
        settings.restore_enabled = false;
        let _ = store.save(settings);
    }
    if was_active {
        let _ = events.send(Event::Status(InhibitionStatus::Disabled));
        let _ = events.send(Event::Notice("Screen awake disabled".into()));
    }
}

#[cfg(test)]
mod tests {
    use crate::model::InhibitionMethod;

    #[test]
    fn method_names_are_user_facing() {
        assert!(InhibitionMethod::SystemdLogind
            .to_string()
            .contains("systemd"));
    }
}
