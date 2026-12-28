use super::*;
use iced::widget::column;
use iced::{
    Border, Color,
    keyboard::{Key, key::Named},
    widget::text_editor::{self, Action, Binding, Edit, Status},
};

pub fn view(a: &App) -> El<'_> {
    let p = a.colors();
    let d = &a.tabs[a.active];
    let mut tabs = row![].align_y(Center).spacing(2);
    for (i, doc) in a.tabs.iter().enumerate() {
        let selected = i == a.active;
        let color = if selected {
            p.text_primary
        } else {
            p.text_secondary
        };
        let rust = doc
            .path
            .as_ref()
            .is_some_and(|path| path.extension().is_some_and(|ext| ext == "rs"));
        let mut tab = row![
            icon(
                if rust { "rust" } else { "file" },
                if rust { p.orange } else { p.information },
                14.
            ),
            text(a.tab_name(i))
                .font(if selected { tokens::LABEL } else { tokens::UI })
                .size(13)
                .color(color)
        ]
        .align_y(Center)
        .spacing(7);
        if selected && !a.assist.issues.is_empty() {
            let errors = a.assist.issues.iter().filter(|d| d.severity == 1).count();
            tab = tab.push(
                text(a.assist.issues.len())
                    .size(11)
                    .font(tokens::LABEL)
                    .color(if errors > 0 { p.error } else { p.warning }),
            );
        }
        if doc.history.dirty() {
            tab = tab.push(text("●").color(p.warning).size(8))
        }
        let label = btn(p, tab, Msg::Select(i), false).padding([5, 9]);
        let close = btn(
            p,
            icon(
                "close",
                if selected {
                    p.text_secondary
                } else {
                    p.text_disabled
                },
                13.,
            ),
            Msg::Close(i),
            false,
        )
        .padding(3);
        let tab_body = container(row![label, close].align_y(Center))
            .padding(iced::Padding::ZERO.right(4))
            .style(move |_| container::Style {
                background: Some((if selected { p.editor } else { p.background }).into()),
                border: Border {
                    color: if selected {
                        p.border
                    } else {
                        Color::TRANSPARENT
                    },
                    width: 1.,
                    radius: iced::border::Radius {
                        top_left: 6.,
                        top_right: 6.,
                        bottom_left: 0.,
                        bottom_right: 0.,
                    },
                },
                ..Default::default()
            });
        let tab_item = if selected {
            iced::widget::stack![
                tab_body,
                container(space())
                    .height(2)
                    .width(Fill)
                    .style(move |_| surface(p.focus))
            ]
            .clip(true)
        } else {
            iced::widget::stack![tab_body].clip(true)
        };
        tabs = tabs.push(tab_item);
    }
    let tabs = container(scrollable(tabs).horizontal())
        .width(Fill)
        .padding(iced::Padding::ZERO.top(2).left(4))
        .style(move |_| surface(p.background));
    let mut content = column![tabs, bar(p.border, false)];
    if let Some(path) = d.path.as_ref() {
        let display = a
            .root
            .as_ref()
            .and_then(|root| path.strip_prefix(root).ok())
            .unwrap_or(path);
        let crumbs = display
            .iter()
            .map(|s| s.to_string_lossy())
            .collect::<Vec<_>>()
            .join("  ›  ");
        content = content
            .push(
                container(
                    row![
                        text(crumbs)
                            .size(12)
                            .color(p.text_secondary)
                            .wrapping(iced::widget::text::Wrapping::None)
                            .width(Fill),
                        btn(
                            p,
                            small(
                                format!("{} {}", a.t("line"), d.content.cursor().position.line + 1),
                                p.accent
                            ),
                            Msg::GoTo,
                            false
                        )
                        .padding([2, 8])
                    ]
                    .align_y(Center),
                )
                .clip(true)
                .padding([3, 12])
                .width(Fill)
                .style(move |_| surface(p.surface)),
            )
            .push(bar(p.border, false))
    }
    if a.panel == Panel::Find {
        let search = row![
            field(p, &a.t("find"), &a.query, a.notice.is_some())
                .on_input(Msg::Query)
                .on_submit(Msg::Find)
                .id("query")
                .padding(7)
                .size(13),
            item(p, a.t("next"), Msg::Find),
            tool(a, "close", "action-close", Msg::Cancel)
        ]
        .spacing(4)
        .align_y(Center);
        let replace = row![
            field(p, &a.t("replace"), &a.replacement, false)
                .id("replacement")
                .on_input(Msg::Replacement)
                .on_submit(Msg::Replace(false))
                .padding(7)
                .size(13),
            item(p, a.t("replace"), Msg::Replace(false)),
            item(p, a.t("replace-all"), Msg::Replace(true))
        ]
        .spacing(4)
        .align_y(Center);
        content = content.push(container(column![search, replace].spacing(4)).padding(8));
    }
    let ext = d
        .path
        .as_deref()
        .and_then(|path| path.extension())
        .and_then(|v| v.to_str())
        .unwrap_or("txt");
    let gutter =
        (d.content.line_count().to_string().len().max(3) as f32 * a.prefs.font as f32 * 0.63)
            .ceil()
            + 24.;
    let editor = iced::widget::text_editor(&d.content)
        .id("editor")
        .height(Fill)
        .padding(iced::Padding::from([10, 14]).left(gutter))
        .font(tokens::CODE)
        .size(a.prefs.font as f32)
        .line_height(iced::widget::text::LineHeight::Absolute(
            tokens::line_height(a.prefs.font).into(),
        ))
        .on_action(Msg::Edit)
        .key_binding(move |key| {
            if matches!(key.status, Status::Focused { .. }) {
                if key.modifiers.control() && key.key == Key::Named(Named::Space) {
                    return Some(Binding::Custom(Msg::Complete));
                }
                if !a.assist.choices.is_empty() && !key.modifiers.command() {
                    match key.key {
                        Key::Named(Named::ArrowDown) => {
                            return Some(Binding::Custom(Msg::SuggestMove(1)));
                        }
                        Key::Named(Named::ArrowUp) => {
                            return Some(Binding::Custom(Msg::SuggestMove(-1)));
                        }
                        Key::Named(Named::Enter | Named::Tab) => {
                            return Some(Binding::Custom(Msg::Accept(a.assist.selected)));
                        }
                        _ => {}
                    }
                }
            }
            if matches!(key.status, Status::Focused { .. }) && key.key == Key::Named(Named::Tab) {
                return Some(Binding::Custom(Msg::Edit(Action::Edit(
                    if key.modifiers.shift() {
                        Edit::Unindent
                    } else {
                        Edit::Indent
                    },
                ))));
            }
            if reserved_shortcut(key.key.to_latin(key.physical_key), key.modifiers) {
                return None;
            }
            Binding::from_key_press(key)
        })
        .style(move |_, _| text_editor::Style {
            background: p.editor.into(),
            border: Default::default(),
            placeholder: p.text_disabled,
            value: p.text_primary,
            selection: iced::Color {
                a: 0.45,
                ..p.accent
            },
        })
        .highlight_with::<syntax::Syntax>(
            (
                ext.to_ascii_lowercase(),
                a.prefs.light,
                a.assist.tokens.clone(),
            ),
            |kind, theme| iced::advanced::text::highlighter::Format {
                color: Some(kind.color(matches!(theme, Theme::Light))),
                font: None,
            },
        );
    let view = Element::new(gutter::CodeView {
        inner: editor,
        assist: &a.assist,
        column: d.content.cursor().position.column,
        palette: p,
        line: d.content.cursor().position.line,
        font: a.prefs.font as f32,
        gutter,
        empty: d.content.is_empty(),
        query: if a.panel == Panel::Find {
            a.query.clone()
        } else {
            String::new()
        },
        selected: d.content.cursor().selection.map(|s| (s.line, s.column)),
    });
    content = content.push(view);
    if a.assist.panel {
        let mut list = column![].spacing(1);
        if a.assist.issues.is_empty() {
            list = list.push(
                container(small(
                    a.t(if a.assist.status == "lsp-ready" {
                        "no-problems"
                    } else {
                        a.assist.status
                    }),
                    p.text_secondary,
                ))
                .padding(12),
            );
        }
        for (i, issue) in a.assist.issues.iter().enumerate() {
            let color = match issue.severity {
                1 => p.error,
                2 => p.warning,
                _ => p.information,
            };
            let line = row![
                text(if issue.severity == 1 { "×" } else { "!" })
                    .font(tokens::LABEL)
                    .size(15)
                    .color(color),
                text(issue.code.clone())
                    .size(12)
                    .font(tokens::CODE)
                    .color(color),
                text(issue.message.clone()).size(13).width(Fill),
                small(
                    format!("{} {}", a.t("line"), issue.line + 1),
                    p.text_secondary
                )
            ]
            .align_y(Center)
            .spacing(10);
            list = list.push(
                btn(p, line, Msg::JumpIssue(i), false)
                    .width(Fill)
                    .padding([5, 12]),
            );
        }
        let header = row![
            text(a.t("problems")).size(13).font(tokens::LABEL),
            small(a.assist.issues.len().to_string(), p.accent),
            space().width(Fill),
            small("F8   ·   Shift+F8", p.text_secondary),
            tool(a, "close", "action-close", Msg::Problems)
        ]
        .spacing(10)
        .align_y(Center);
        content = content.push(bar(p.border, false)).push(
            container(column![
                container(header).padding([1, 12]),
                bar(p.border, false),
                scrollable(list).height(Fill)
            ])
            .height(144)
            .width(Fill)
            .style(move |_| surface(p.surface)),
        );
    }
    container(content)
        .height(Fill)
        .width(Fill)
        .style(move |_| surface(p.editor))
        .into()
}

// The global subscription handles these events. Passing them to the editor
// as well can replace a selection with the printable part of the shortcut.
fn reserved_shortcut(key: Option<char>, modifiers: iced::keyboard::Modifiers) -> bool {
    if modifiers.control() && modifiers.alt() && key == Some('i') {
        return true;
    }
    modifiers.command()
        && !modifiers.alt()
        && key.is_some_and(|c| "onswfbzypqjgt,".contains(c) || (c == 'm' && modifiers.shift()))
}
#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::Modifiers as M;
    #[test]
    fn printable_shortcuts_do_not_reach_the_document() {
        assert!(reserved_shortcut(Some(','), M::COMMAND));
        assert!(reserved_shortcut(Some('t'), M::COMMAND));
        assert!(reserved_shortcut(Some('m'), M::COMMAND | M::SHIFT));
        assert!(reserved_shortcut(Some('i'), M::CTRL | M::ALT));
        assert!(!reserved_shortcut(Some(','), M::empty()));
        assert!(!reserved_shortcut(Some('v'), M::COMMAND));
        assert!(!reserved_shortcut(Some('a'), M::COMMAND));
    }
}
