use iced::Size;
use iced::window::{Position, Settings};

const INITIAL_WIDTH: f32 = 1280.0;
const INITIAL_HEIGHT: f32 = 800.0;

const MIN_WIDTH: f32 = 800.0;
const MIN_HEIGHT: f32 = 500.0;

pub fn settings() -> Settings {
    Settings {
        size: Size::new(INITIAL_WIDTH, INITIAL_HEIGHT),
        min_size: Some(Size::new(MIN_WIDTH, MIN_HEIGHT)),
        position: Position::Centered,
        resizable: true,
        decorations: true,
        transparent: false,
        exit_on_close_request: false,
        ..Settings::default()
    }
}
