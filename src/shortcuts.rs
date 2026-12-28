use crate::app::Msg;
use iced::{
    Event, Subscription, event,
    keyboard::{self, Key, key::Named},
    window,
};

pub fn listen(a: &crate::app::App) -> Subscription<Msg> {
    if a.panel == crate::app::Panel::Console && a.pending.is_none() {
        return event::listen_with(|event, _, _| match event {
            Event::Window(window::Event::CloseRequested) => Some(Msg::Quit),
            Event::Window(window::Event::Resized(size)) => Some(Msg::Width(size.width)),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Msg::Cancel),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                ..
            }) if modifiers.command() && key.to_latin(physical_key) == Some('j') => {
                Some(Msg::Cancel)
            }
            Event::Keyboard(e) => Some(Msg::Input(e)),
            _ => None,
        });
    }
    event::listen_with(|event, status, _| match event {
        Event::Window(window::Event::CloseRequested) => Some(Msg::Quit),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        }) if status == event::Status::Ignored && !modifiers.command() && !modifiers.alt() => {
            Some(Msg::CycleSearch)
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::F8),
            modifiers,
            ..
        }) => Some(Msg::NextIssue(modifiers.shift())),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            physical_key,
            repeat: false,
            ..
        }) if modifiers.control() && modifiers.alt() && key.to_latin(physical_key) == Some('i') => {
            Some(crate::chat::Command::Toggle.into())
        }
        Event::Window(window::Event::FileDropped(p)) => Some(Msg::Open(p, None)),
        Event::Window(window::Event::Resized(size) | window::Event::Opened { size, .. }) => {
            Some(Msg::Width(size.width))
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) => Some(Msg::Cancel),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat: false,
            ..
        }) if modifiers.command() && !modifiers.alt() => {
            let shift = modifiers.shift();
            match key.to_latin(physical_key)? {
                'm' if shift => Some(Msg::Problems),
                't' => Some(Msg::Theme),
                ',' => Some(Msg::Settings),
                'g' => Some(Msg::GoTo),
                'j' => Some(Msg::Terminal),
                'o' => Some(Msg::Pick(shift)),
                'n' => Some(Msg::New),
                's' => Some(Msg::Save(shift)),
                'w' => Some(Msg::CloseActive),
                'f' => Some(Msg::Search(shift)),
                'b' => Some(Msg::Sidebar),
                'z' => Some(Msg::Undo(shift)),
                'y' => Some(Msg::Undo(true)),
                'q' => Some(Msg::Quit),
                'p' => Some(Msg::Palette),
                _ => None,
            }
        }
        _ => None,
    })
}
