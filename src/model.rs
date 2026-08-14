use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::{Duration, SystemTime};

/// The mechanism currently holding the desktop awake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InhibitionMethod {
    FreedesktopScreenSaver,
    GnomeSessionManager,
    SystemdLogind,
}

impl fmt::Display for InhibitionMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FreedesktopScreenSaver => write!(f, "Freedesktop ScreenSaver D-Bus"),
            Self::GnomeSessionManager => write!(f, "GNOME Session Manager D-Bus"),
            Self::SystemdLogind => write!(f, "systemd-logind inhibit lock"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InhibitionStatus {
    Disabled,
    Enabled {
        method: InhibitionMethod,
        /// Human-readable list of every provider held (may be composite).
        detail: String,
        since: SystemTime,
    },
    Working,
    Error(String),
}

impl InhibitionStatus {
    pub fn elapsed(&self, now: SystemTime) -> Option<Duration> {
        match self {
            Self::Enabled { since, .. } => now.duration_since(*since).ok(),
            _ => None,
        }
    }

    pub fn is_enabled(&self) -> bool {
        matches!(self, Self::Enabled { .. })
    }
}

/// Formats elapsed time without adding a date/time dependency.
pub fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_elapsed_time() {
        assert_eq!(format_duration(Duration::from_secs(3_661)), "01:01:01");
    }
}
