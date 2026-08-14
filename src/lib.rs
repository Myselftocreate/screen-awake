//! Screen Awake application library.  The UI talks to the backend only through
//! messages, keeping D-Bus and filesystem work off GTK's main thread.

pub mod backend;
pub mod config;
pub mod model;
pub mod tray;
#[cfg(feature = "gui")]
pub mod ui;

pub const APP_ID: &str = "io.github.screenawake.ScreenAwake";
pub const APP_NAME: &str = "Screen Awake";
