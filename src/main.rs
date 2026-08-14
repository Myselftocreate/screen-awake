use adw::prelude::*;

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(screen_awake::APP_ID)
        .build();
    app.connect_activate(screen_awake::ui::build);
    app.run()
}
