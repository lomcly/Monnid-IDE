mod analysis;
mod app;
mod assist;
mod chat;
mod document;
mod i18n;
mod language;
mod logging;
mod prompt;
mod session;
mod shortcuts;
mod ui;
mod window;

use app::App;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    logging::init()?;
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "Starting Monnid");
    let settings = window::settings();
    tracing::debug!(size = ?settings.size, "Initial window size");
    iced::application(App::boot, App::update, App::view)
        .font(&include_bytes!("../assets/fonts/Inter-Regular.ttf")[..])
        .font(&include_bytes!("../assets/fonts/Inter-SemiBold.ttf")[..])
        .font(&include_bytes!("../assets/fonts/CascadiaMono-Regular.ttf")[..])
        .default_font(ui::tokens::UI)
        .antialiasing(true)
        .scale_factor(|app: &App| f32::from(app.prefs.zoom) / 100.)
        .title(App::title)
        .window(settings)
        .theme(App::theme)
        .style(App::style)
        .subscription(shortcuts::listen)
        .run()?;
    tracing::info!("Monnid closed");
    Ok(())
}
