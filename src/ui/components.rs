use super::*;
use iced::widget::{svg, tooltip};
use iced::{Border, Color, Length};

pub fn surface(color: Color) -> container::Style {
    container::Style::default().background(color)
}
pub fn framed(p: Palette) -> container::Style {
    surface(p.surface_raised).border(Border::default().width(1).color(p.border_strong).rounded(6))
}
pub fn small(s: impl Into<String>, c: Color) -> iced::widget::Text<'static> {
    text(s.into()).size(12).color(c)
}
pub fn icon(id: &str, color: Color, px: f32) -> iced::widget::Svg<'static> {
    let path = match id {
        "run" => "M6 3L21 12L6 21Z",
        "chat" => "M4 4H20V16H11L6 20V16H4ZM8 9H16M8 12H13",
        "terminal" => "M4 5H20V19H4ZM8 9L11 12L8 15M13 15H16",
        "folder" => "M2 6Q2 4 4 4H9L12 7H20Q22 7 22 9V18Q22 20 20 20H4Q2 20 2 18ZM2 10H22",
        "new-project" => {
            "M2 6Q2 4 4 4H9L12 7H20Q22 7 22 9V18Q22 20 20 20H4Q2 20 2 18ZM9 13H15M12 10V16"
        }
        "rust" => "M3 6L12 1L21 6V18L12 23L3 18ZM8 17V7H13C17 7 17 12 13 12H8M12 12L16 17",
        "file" => "M5 3H14L19 8V21H5ZM14 3V8H19M9 12H15M9 16H14",
        "new" => "M12 4V20M4 12H20",
        "search" => "M17 10.5A6.5 6.5 0 1 1 4 10.5A6.5 6.5 0 1 1 17 10.5M15 15L21 21",
        "save" => "M4 3H17L21 7V21H4ZM8 3V9H16V3M8 21V14H17V21",
        "settings" => {
            "M4 6H8M12 6H20M4 18H8M12 18H20M4 12H14M18 12H20M8 6A2 2 0 1 0 12 6A2 2 0 1 0 8 6M14 12A2 2 0 1 0 18 12A2 2 0 1 0 14 12M8 18A2 2 0 1 0 12 18A2 2 0 1 0 8 18"
        }
        "sidebar" => "M3 4H21V20H3ZM9 4V20",
        "close" => "M6 6L18 18M18 6L6 18",
        "undo" => "M9 5L4 10L9 15M4 10H14Q20 10 20 16V19",
        "redo" => "M15 5L20 10L15 15M20 10H10Q4 10 4 16V19",
        "refresh" => "M20 10A8 8 0 1 0 19 17M20 4V10H14",
        "right" => "M9 6L15 12L9 18",
        "down" => "M6 9L12 15L18 9",
        "sun" => {
            "M16 12A4 4 0 1 1 8 12A4 4 0 1 1 16 12M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6 6M18 18L19 19M5 19L6 18M18 6L19 5"
        }
        "moon" => "M20 15A9 9 0 0 1 9 4A9 9 0 1 0 20 15Z",
        "code" => "M8 6L2 12L8 18M16 6L22 12L16 18M14 4L10 20",
        "minus" => "M5 12H19",
        _ => "M4 12H20",
    };
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="white" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    );
    svg(svg::Handle::from_memory(data.into_bytes()))
        .width(px)
        .height(px)
        .style(move |_, _| svg::Style { color: Some(color) })
}
pub fn mark(size: f32) -> iced::widget::Svg<'static> {
    svg(svg::Handle::from_memory(
        &include_bytes!("../../assets/icons/monnid.svg")[..],
    ))
    .width(size)
    .height(size)
}
pub fn btn<'a>(
    p: Palette,
    body: impl Into<El<'a>>,
    msg: Msg,
    active: bool,
) -> button::Button<'a, Msg> {
    button(body)
        .on_press(msg)
        .padding([6, 10])
        .style(move |_, s| {
            let (bg, fg, edge) = match s {
                button::Status::Pressed => (p.surface_pressed, p.accent_pressed, p.focus),
                button::Status::Hovered => (p.surface_hover, p.accent_hover, p.border_strong),
                button::Status::Disabled => {
                    (Color::TRANSPARENT, p.text_disabled, Color::TRANSPARENT)
                }
                _ if active => (p.selection, p.text_primary, p.focus.scale_alpha(0.58)),
                _ => (Color::TRANSPARENT, p.text_primary, Color::TRANSPARENT),
            };
            button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border::default().rounded(5).width(1).color(edge),
                shadow: if s == button::Status::Hovered {
                    iced::Shadow {
                        color: Color::from_rgba(0., 0., 0., 0.28),
                        offset: iced::Vector::new(0., 1.),
                        blur_radius: 4.,
                    }
                } else {
                    iced::Shadow::default()
                },
                ..Default::default()
            }
        })
}
pub fn item(p: Palette, label: String, msg: Msg) -> El<'static> {
    btn(p, text(label).size(13), msg, false).into()
}
pub fn tool(a: &App, id: &str, key: &str, msg: Msg) -> El<'static> {
    let p = a.colors();
    let selected = id != "close"
        && matches!(
            (&msg, a.panel),
            (Msg::Settings, Panel::Settings)
                | (Msg::Terminal, Panel::Console)
                | (Msg::Search(true), Panel::Project)
                | (Msg::Search(false), Panel::Find)
        )
        || id == "sidebar" && a.sidebar
        || id == "chat" && a.chat.opened;
    let tint = if selected {
        p.accent
    } else if id == "run" {
        p.success
    } else {
        p.text_secondary
    };
    let b = btn(p, icon(id, tint, 17.), msg, selected).padding(6);
    tooltip(
        b,
        container(small(a.t(key), p.text_primary))
            .padding([5, 8])
            .style(move |_| framed(p)),
        tooltip::Position::FollowCursor,
    )
    .gap(12)
    .into()
}
pub fn bar(color: Color, vertical: bool) -> El<'static> {
    let (w, h) = if vertical {
        (Length::Fixed(1.), Fill)
    } else {
        (Fill, Length::Fixed(1.))
    };
    container(space())
        .width(w)
        .height(h)
        .style(move |_| surface(color))
        .into()
}
pub fn shortcut(keys: &str) -> String {
    if cfg!(target_os = "macos") {
        keys.replace("Ctrl+", "⌘ ").replace("Shift+", "⇧ ")
    } else {
        keys.into()
    }
}
pub fn inset(p: Palette) -> container::Style {
    surface(p.input).border(Border::default().width(1).color(p.border_strong).rounded(6))
}
fn field_style(
    p: Palette,
    invalid: bool,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    use iced::widget::text_input::Status;
    let (fill, edge, width) = match status {
        Status::Disabled => (p.surface, p.border, 1.),
        Status::Active => (p.input, p.border_strong, 1.),
        Status::Hovered => (p.surface_raised, p.text_secondary, 1.),
        Status::Focused { .. } => (p.editor, p.focus, 1.5),
    };
    iced::widget::text_input::Style {
        background: fill.into(),
        border: Border::default().rounded(5).width(width).color(if invalid {
            p.warning
        } else {
            edge
        }),
        icon: p.accent,
        placeholder: p.text_disabled,
        value: p.text_primary,
        selection: p.selection,
    }
}
pub fn field(
    p: Palette,
    hint: &str,
    value: &str,
    invalid: bool,
) -> iced::widget::TextInput<'static, Msg> {
    iced::widget::text_input(hint, value)
        .font(tokens::UI)
        .size(13)
        .padding([6, 10])
        .style(move |_, s| field_style(p, invalid, s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text_input::Status;
    #[test]
    fn field_feedback_in_both_themes() {
        for p in [tokens::GRAPHITE, tokens::PAPER] {
            let focused = Status::Focused { is_hovered: false };
            let normal = field_style(p, false, Status::Active);
            let hover = field_style(p, false, Status::Hovered);
            let focus = field_style(p, false, focused);
            let invalid = field_style(p, true, focused);
            assert_ne!(normal.border.color, hover.border.color);
            assert_ne!(hover.border.color, focus.border.color);
            assert!(focus.border.width > normal.border.width);
            assert_ne!(invalid.border.color, focus.border.color);
        }
    }
}
