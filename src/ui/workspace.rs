use super::*;
use iced::{Border, Color};

pub fn toolbar(a: &App) -> El<'_> {
    let p = a.colors();
    let mut left = row![
        mark(28.),
        tool(a, "sidebar", "hide-panel", Msg::Sidebar),
        tool(a, "folder", "welcome-open-folder", Msg::Pick(true)),
        tool(a, "file", "open-file", Msg::Pick(false)),
        tool(a, "new", "new-file", Msg::New)
    ]
    .align_y(Center)
    .spacing(2);
    if !a.tabs.is_empty() {
        left = left.push(tool(a, "save", "action-save", Msg::Save(false)))
    }
    let label = a
        .root
        .as_deref()
        .map(name)
        .unwrap_or_else(|| a.t("commands"));
    let commands = button(
        row![
            icon("search", p.text_secondary, 13.),
            text(label)
                .size(13)
                .color(p.text_secondary)
                .wrapping(iced::widget::text::Wrapping::None)
                .width(Fill),
            small(shortcut("Ctrl+P"), p.text_disabled)
        ]
        .spacing(9)
        .align_y(Center),
    )
    .on_press(Msg::Palette)
    .padding([5, 12])
    .style(move |_, status| {
        let (bg, border) = if status == button::Status::Hovered {
            (p.surface_hover, p.border_strong)
        } else {
            (p.input, p.border)
        };
        button::Style {
            background: Some(bg.into()),
            border: Border::default().rounded(6).width(1).color(border),
            shadow: iced::Shadow {
                color: Color::from_rgba(0., 0., 0., 0.18),
                offset: iced::Vector::new(0., 1.),
                blur_radius: 2.,
            },
            ..Default::default()
        }
    });
    let mut right = row![].align_y(Center).spacing(3);
    if !a.tabs.is_empty() && a.width > 820. {
        right = right
            .push(tool(a, "undo", "undo", Msg::EditorUndo(false)))
            .push(tool(a, "redo", "redo", Msg::EditorUndo(true)))
            .push(tool(a, "search", "find", Msg::Search(false)))
    }
    if a.tree
        .get(a.root.as_deref().unwrap_or(std::path::Path::new("")))
        .is_some_and(|items| items.iter().any(|item| item.path.ends_with("Cargo.toml")))
    {
        let run = Msg::Launch(monnid_tools::terminal::Program::Run);
        right = right.push(if a.compact() {
            tool(a, "run", "cargo-run", run)
        } else {
            btn(
                p,
                row![
                    icon("run", p.success, 16.),
                    text(a.t("run-short")).size(13).font(tokens::LABEL)
                ]
                .align_y(Center)
                .spacing(6),
                run,
                false,
            )
            .padding([6, 9])
            .into()
        });
    }
    if a.root.is_some() || !a.consoles.is_empty() {
        right = right.push(tool(a, "terminal", "terminal", Msg::Terminal));
    }
    right = right.push(tool(a, "chat", "chat", crate::chat::Command::Toggle.into()));
    right = right
        .push(tool(
            a,
            if a.prefs.light { "moon" } else { "sun" },
            "switch-theme",
            Msg::Theme,
        ))
        .push(tool(a, "settings", "settings-title", Msg::Settings));
    let middle = container(commands).max_width(420).width(Fill);
    container(
        row![
            left,
            space().width(iced::Length::FillPortion(1)),
            container(middle).center_x(iced::Length::FillPortion(6)),
            space().width(iced::Length::FillPortion(1)),
            right
        ]
        .align_y(Center)
        .spacing(8),
    )
    .padding([5, 10])
    .width(Fill)
    .style(move |_| surface(p.surface))
    .into()
}

pub fn body(a: &App) -> El<'_> {
    let p = a.colors();
    let mut body = row![].height(Fill);
    if a.chat.opened && a.compact() {
        return chat::view(a);
    }
    if a.sidebar && (!a.chat.opened || a.width >= 1080.) {
        let width = (a.prefs.sidebar as f32).min((a.width - 350.).max(170.));
        body = body
            .push(
                container(explorer::view(a))
                    .width(width)
                    .height(Fill)
                    .style(move |_| surface(p.surface_raised)),
            )
            .push(bar(p.border, true))
    }
    body = body.push(if a.tabs.is_empty() {
        welcome::start(a)
    } else {
        editor::view(a)
    });
    if a.chat.opened {
        body = body.push(bar(p.border, true)).push(
            container(chat::view(a))
                .width((a.width * 0.31).clamp(330., 450.))
                .height(Fill),
        )
    }
    body.into()
}

pub fn status(a: &App) -> El<'_> {
    let p = a.colors();
    let status = if a.busy || a.searching {
        "working"
    } else {
        "ready"
    };
    let mut r = row![
        text("●").size(9).color(if a.busy || a.searching {
            p.information
        } else {
            p.success
        }),
        small(a.t(status), p.text_secondary),
        space().width(Fill)
    ]
    .align_y(Center)
    .spacing(10);
    if let Some(d) = a.tabs.get(a.active) {
        if !a.assist.status.is_empty() {
            let errors = a.assist.issues.iter().filter(|i| i.severity == 1).count();
            let warnings = a.assist.issues.iter().filter(|i| i.severity == 2).count();
            r = r.push(
                btn(
                    p,
                    row![
                        small(
                            format!("× {errors}"),
                            if errors > 0 {
                                p.error
                            } else {
                                p.text_secondary
                            }
                        ),
                        small(
                            format!("△ {warnings}"),
                            if warnings > 0 {
                                p.warning
                            } else {
                                p.text_secondary
                            }
                        )
                    ]
                    .spacing(9),
                    Msg::Problems,
                    a.assist.panel,
                )
                .padding([3, 7]),
            );
            if !a.compact() {
                r = r.push(small(
                    if a.assist.status == "lsp-ready" {
                        a.assist.server.to_owned()
                    } else {
                        a.t(a.assist.status)
                    },
                    p.text_secondary,
                ))
            }
        }
        let pos = d.content.cursor().position;
        let col = d
            .content
            .line(pos.line)
            .and_then(|l| l.text.get(..pos.column).map(|s| s.chars().count()))
            .unwrap_or(0);
        let syntax = d
            .path
            .as_ref()
            .and_then(|v| v.extension())
            .and_then(|v| v.to_str())
            .unwrap_or("txt");
        r = r
            .push(small(
                format!(
                    "{} {}   {} {}",
                    a.t("line"),
                    pos.line + 1,
                    a.t("column"),
                    col + 1
                ),
                p.text_secondary,
            ))
            .push(small(if d.crlf { "CRLF" } else { "LF" }, p.text_secondary))
            .push(small("UTF-8", p.text_secondary))
            .push(small(syntax.to_uppercase(), p.accent).font(tokens::CODE));
    } else {
        r = r.push(small(
            format!("Monnid  {}", env!("CARGO_PKG_VERSION")),
            p.text_secondary,
        ))
    }
    r = r.push(
        btn(
            p,
            text(a.locale.language().to_uppercase())
                .size(12)
                .font(tokens::LABEL),
            Msg::Language,
            false,
        )
        .padding([3, 6]),
    );
    container(r)
        .height(24)
        .center_y(24)
        .padding([0, 12])
        .style(move |_| container::Style {
            background: Some(p.surface.into()),
            border: Border::default().color(p.border).width(1),
            ..Default::default()
        })
        .into()
}
