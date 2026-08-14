//! Run with `dbus-run-session -- cargo test --test dbus_integration`.
//! A live desktop service is intentionally not required for CI; this verifies the
//! session-bus prerequisite and documents where a real ScreenSaver contract test runs.

#[test]
fn can_connect_to_disposable_session_bus() {
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        eprintln!("skipped: run this test under dbus-run-session");
        return;
    }
    match zbus::blocking::Connection::session() {
        Ok(_connection) => {}
        // Some sandboxes expose DBUS_SESSION_BUS_ADDRESS but deny the socket.
        Err(error) if error.to_string().contains("Operation not permitted") => {
            eprintln!("skipped: sandbox denied access to the session bus");
        }
        Err(error) => panic!("connect to session D-Bus: {error}"),
    }
}

#[test]
#[ignore = "requires a desktop exporting org.freedesktop.ScreenSaver"]
fn screensaver_service_can_be_probed_manually() {
    let connection = zbus::blocking::Connection::session().unwrap();
    let proxy = zbus::blocking::Proxy::new(
        &connection,
        "org.freedesktop.ScreenSaver",
        "/org/freedesktop/ScreenSaver",
        "org.freedesktop.ScreenSaver",
    )
    .unwrap();
    let _: u32 = proxy
        .call("Inhibit", &("Screen Awake test", "manual integration test"))
        .unwrap();
}
