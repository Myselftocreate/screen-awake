//! GTK presentation layer. It only renders backend events and sends commands.

use crate::{
    backend::{BackendService, Command, Event},
    model::{format_duration, InhibitionStatus},
    tray::{TrayController, TrayEvent},
    APP_NAME,
};
use adw::prelude::*;
use gtk::{gio, glib};
use std::{cell::RefCell, rc::Rc, sync::mpsc};

pub fn build(app: &adw::Application) {
    let backend = Rc::new(RefCell::new(BackendService::start()));
    let (tray_event_tx, tray_event_rx) = mpsc::channel();
    let tray = Rc::new(TrayController::start(
        backend.borrow().commands.clone(),
        tray_event_tx,
    ));
    let state = Rc::new(RefCell::new(InhibitionStatus::Disabled));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(APP_NAME)
        .default_width(460)
        .default_height(380)
        .build();
    let header = adw::HeaderBar::new();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&header);

    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(560);
    clamp.set_margin_top(28);
    clamp.set_margin_bottom(28);
    clamp.set_margin_start(20);
    clamp.set_margin_end(20);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 18);
    content.set_valign(gtk::Align::Center);

    let title = gtk::Label::new(Some("Keep Screen Awake"));
    title.add_css_class("title-1");
    let description = gtk::Label::new(Some(
        "Prevent blanking, automatic suspend, and screen locking while enabled.",
    ));
    description.set_wrap(true);
    description.set_justify(gtk::Justification::Center);
    description.add_css_class("dim-label");
    let toggle = gtk::Switch::new();
    toggle.set_halign(gtk::Align::Center);
    toggle.set_valign(gtk::Align::Center);
    let toggle_row = adw::ActionRow::builder()
        .title("Keep Screen Awake")
        .subtitle("Enable inhibition")
        .activatable_widget(&toggle)
        .build();
    toggle_row.add_suffix(&toggle);
    let control_group = adw::PreferencesGroup::new();
    control_group.add(&toggle_row);

    let status_row = adw::ActionRow::builder().title("Status").build();
    let status_value = gtk::Label::new(Some("Disabled"));
    status_value.add_css_class("dim-label");
    status_row.add_suffix(&status_value);
    let time_row = adw::ActionRow::builder().title("Time active").build();
    let time_value = gtk::Label::new(Some("00:00:00"));
    time_value.add_css_class("dim-label");
    time_row.add_suffix(&time_value);
    let method_row = adw::ActionRow::builder().title("Inhibition method").build();
    let method_value = gtk::Label::new(Some("—"));
    method_value.add_css_class("dim-label");
    method_value.set_wrap(true);
    method_value.set_max_width_chars(28);
    method_row.add_suffix(&method_value);
    let group = adw::PreferencesGroup::new();
    group.set_title("Current session");
    group.add(&status_row);
    group.add(&time_row);
    group.add(&method_row);

    let autostart = gtk::Switch::new();
    let autostart_row = adw::ActionRow::builder()
        .title("Launch at login")
        .subtitle("Start Screen Awake when you sign in")
        .activatable_widget(&autostart)
        .build();
    autostart_row.add_suffix(&autostart);
    let settings_group = adw::PreferencesGroup::new();
    settings_group.set_title("Preferences");
    settings_group.add(&autostart_row);
    let issue = gtk::Label::new(None);
    issue.set_wrap(true);
    issue.add_css_class("error");
    issue.set_visible(false);

    content.append(&title);
    content.append(&description);
    content.append(&control_group);
    content.append(&group);
    content.append(&settings_group);
    content.append(&issue);
    clamp.set_child(Some(&content));
    root.append(&clamp);
    window.set_content(Some(&root));

    let backend_for_toggle = backend.clone();
    toggle.connect_state_set(move |_, active| {
        let command = if active {
            Command::Enable
        } else {
            Command::Disable
        };
        let _ = backend_for_toggle.borrow().commands.send(command);
        glib::signal::Inhibit(true)
    });
    let backend_for_autostart = backend.clone();
    autostart.connect_state_set(move |_, active| {
        let _ = backend_for_autostart
            .borrow()
            .commands
            .send(Command::SetAutostart(active));
        glib::signal::Inhibit(true)
    });

    let application = app.clone();
    let backend_for_events = backend.clone();
    let state_for_events = state.clone();
    let tray_for_events = tray.clone();
    let time_value_for_events = time_value.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        while let Ok(event) = backend_for_events.borrow().events.try_recv() {
            match event {
                Event::Status(next) => {
                    let switch_on = matches!(
                        next,
                        InhibitionStatus::Enabled { .. } | InhibitionStatus::Working
                    );
                    let tray_on = matches!(next, InhibitionStatus::Enabled { .. });
                    toggle.set_state(switch_on);
                    issue.set_visible(matches!(next, InhibitionStatus::Error(_)));
                    match &next {
                        InhibitionStatus::Disabled => {
                            status_value.set_text("Disabled");
                            method_value.set_text("—");
                            time_value_for_events.set_text("00:00:00");
                        }
                        InhibitionStatus::Working => {
                            status_value.set_text("Working…");
                            method_value.set_text("Connecting to desktop service");
                        }
                        InhibitionStatus::Enabled { detail, .. } => {
                            status_value.set_text("Enabled");
                            method_value.set_text(detail);
                            application.send_notification(
                                Some("inhibition"),
                                &gio::Notification::new("Screen Awake enabled"),
                            );
                        }
                        InhibitionStatus::Error(message) => {
                            status_value.set_text("Unable to enable");
                            method_value.set_text("No supported desktop inhibition service");
                            issue.set_text(message);
                            application.send_notification(
                                Some("inhibition"),
                                &gio::Notification::new("Screen Awake could not be enabled"),
                            );
                        }
                    }
                    if matches!(next, InhibitionStatus::Disabled) {
                        application.send_notification(
                            Some("inhibition"),
                            &gio::Notification::new("Screen Awake disabled"),
                        );
                    }
                    tray_for_events.set_enabled(tray_on);
                    *state_for_events.borrow_mut() = next;
                }
                Event::Settings(settings) => autostart.set_state(settings.autostart),
                Event::Notice(message) => {
                    eprintln!("{message}");
                }
            }
        }
        while let Ok(TrayEvent::Quit) = tray_event_rx.try_recv() {
            application.quit();
        }
        glib::Continue(true)
    });

    let state_for_timer = state.clone();
    glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
        if let Some(elapsed) = state_for_timer
            .borrow()
            .elapsed(std::time::SystemTime::now())
        {
            time_value.set_text(&format_duration(elapsed));
        }
        glib::Continue(true)
    });

    let backend_for_shutdown = backend.clone();
    app.connect_shutdown(move |_| backend_for_shutdown.borrow_mut().shutdown());
    window.present();
}
