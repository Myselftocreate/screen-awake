//! Desktop inhibition providers. A `Lock` may hold several complementary D-Bus
//! resources at once so blanking, locking, and idle suspend are all covered.
//! Drop always attempts to release cookie-based calls; logind releases on fd close.

use crate::{model::InhibitionMethod, APP_ID, APP_NAME};
use thiserror::Error;
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::OwnedFd,
};

const REASON: &str = "Keep Screen Awake is enabled";

#[derive(Debug, Error)]
pub enum InhibitError {
    #[error("Desktop '{desktop}' did not expose a supported inhibition service. ScreenSaver: {screensaver}; GNOME: {gnome}; systemd: {systemd}")]
    Unavailable {
        desktop: String,
        screensaver: String,
        gnome: String,
        systemd: String,
    },
}

struct ScreenSaverHold {
    connection: Connection,
    cookie: u32,
}

struct GnomeSessionHold {
    connection: Connection,
    cookie: u32,
}

/// Owns every successful inhibition handle. Dropping releases all of them.
pub struct Lock {
    screensaver: Option<ScreenSaverHold>,
    gnome: Option<GnomeSessionHold>,
    /// The fd is the lock. systemd releases it automatically if this process crashes.
    _systemd: Option<OwnedFd>,
    methods: Vec<InhibitionMethod>,
}

impl Lock {
    /// Preferred label for the UI: GNOME (most complete), then ScreenSaver, then logind.
    pub fn method(&self) -> InhibitionMethod {
        self.methods
            .iter()
            .copied()
            .find(|method| *method == InhibitionMethod::GnomeSessionManager)
            .or_else(|| {
                self.methods
                    .iter()
                    .copied()
                    .find(|method| *method == InhibitionMethod::FreedesktopScreenSaver)
            })
            .unwrap_or(InhibitionMethod::SystemdLogind)
    }

    pub fn describe(&self) -> String {
        self.methods
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" + ")
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some(hold) = self.screensaver.take() {
            let _ = Proxy::new(
                &hold.connection,
                "org.freedesktop.ScreenSaver",
                "/org/freedesktop/ScreenSaver",
                "org.freedesktop.ScreenSaver",
            )
            .and_then(|proxy| proxy.call::<_, _, ()>("UnInhibit", &(hold.cookie,)));
        }
        if let Some(hold) = self.gnome.take() {
            let _ = Proxy::new(
                &hold.connection,
                "org.gnome.SessionManager",
                "/org/gnome/SessionManager",
                "org.gnome.SessionManager",
            )
            .and_then(|proxy| proxy.call::<_, _, ()>("Uninhibit", &(hold.cookie,)));
        }
        // Systemd inhibitor is released when `_systemd` OwnedFd is dropped.
    }
}

pub struct Inhibitor;

impl Inhibitor {
    /// Acquire every available provider. Complementary APIs are held together so a
    /// successful ScreenSaver inhibit cannot leave idle suspend unblocked.
    pub fn acquire() -> Result<Lock, InhibitError> {
        let screensaver_result = Self::screensaver();
        let gnome_result = Self::gnome_session();
        let systemd_result = Self::systemd_logind();

        let mut screensaver = None;
        let mut gnome = None;
        let mut systemd = None;
        let mut methods = Vec::new();
        let mut screensaver_error = None;
        let mut gnome_error = None;
        let mut systemd_error = None;

        match screensaver_result {
            Ok(hold) => {
                methods.push(InhibitionMethod::FreedesktopScreenSaver);
                screensaver = Some(hold);
            }
            Err(error) => screensaver_error = Some(error),
        }
        match gnome_result {
            Ok(hold) => {
                methods.push(InhibitionMethod::GnomeSessionManager);
                gnome = Some(hold);
            }
            Err(error) => gnome_error = Some(error),
        }
        match systemd_result {
            Ok(fd) => {
                methods.push(InhibitionMethod::SystemdLogind);
                systemd = Some(fd);
            }
            Err(error) => systemd_error = Some(error),
        }

        if methods.is_empty() {
            return Err(InhibitError::Unavailable {
                desktop: std::env::var("XDG_CURRENT_DESKTOP")
                    .unwrap_or_else(|_| "unknown desktop".into()),
                screensaver: screensaver_error
                    .map(|error| error.to_string())
                    .unwrap_or_else(|| "unknown".into()),
                gnome: gnome_error
                    .map(|error| error.to_string())
                    .unwrap_or_else(|| "unknown".into()),
                systemd: systemd_error
                    .map(|error| error.to_string())
                    .unwrap_or_else(|| "unknown".into()),
            });
        }

        Ok(Lock {
            screensaver,
            gnome,
            _systemd: systemd,
            methods,
        })
    }

    fn screensaver() -> zbus::Result<ScreenSaverHold> {
        let connection = Connection::session()?;
        let proxy = Proxy::new(
            &connection,
            "org.freedesktop.ScreenSaver",
            "/org/freedesktop/ScreenSaver",
            "org.freedesktop.ScreenSaver",
        )?;
        let cookie: u32 = proxy.call("Inhibit", &(APP_NAME, REASON))?;
        Ok(ScreenSaverHold { connection, cookie })
    }

    fn gnome_session() -> zbus::Result<GnomeSessionHold> {
        let connection = Connection::session()?;
        let proxy = Proxy::new(
            &connection,
            "org.gnome.SessionManager",
            "/org/gnome/SessionManager",
            "org.gnome.SessionManager",
        )?;
        // GNOME flags: suspend (4) + idle (8). Idle covers automatic lock/blank policies.
        let cookie: u32 = proxy.call("Inhibit", &(APP_ID, 0u32, REASON, 4u32 | 8u32))?;
        Ok(GnomeSessionHold { connection, cookie })
    }

    fn systemd_logind() -> zbus::Result<OwnedFd> {
        let connection = Connection::system()?;
        let proxy = Proxy::new(
            &connection,
            "org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
        )?;
        // Equivalent to `systemd-inhibit --what=idle:sleep --mode=block`.
        let fd: OwnedFd = proxy.call("Inhibit", &("idle:sleep", APP_NAME, REASON, "block"))?;
        Ok(fd)
    }
}
