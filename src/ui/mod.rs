mod chat;
mod components;
mod editor;
mod explorer;
pub mod gutter;
pub mod panels;
mod suggestions;
pub mod syntax;
pub mod tokens;
mod welcome;
mod workspace;
use crate::app::{App, Msg, Panel};
use components::*;
use iced::{
    Center, Element, Fill, Theme,
    widget::{button, column, container, row, scrollable, space, text},
};
use monnid_core::workspace::name;
use tokens::Palette;
type El<'a> = Element<'a, Msg>;

impl App {
    fn colors(&self) -> Palette {
        if self.prefs.light {
            tokens::PAPER
        } else {
            tokens::GRAPHITE
        }
    }
    pub fn theme(&self) -> Theme {
        if self.prefs.light {
            Theme::Light
        } else {
            Theme::Dark
        }
    }
    pub fn style(&self, _: &Theme) -> iced::theme::Style {
        let p = self.colors();
        iced::theme::Style {
            background_color: p.background,
            text_color: p.text_primary,
        }
    }
    pub fn view(&self) -> El<'_> {
        let p = self.colors();
        let content: El = if self.pending.is_some() {
            let buttons = row![
                btn(
                    p,
                    text(self.t("action-save")).size(13),
                    Msg::Save(false),
                    true
                ),
                item(p, self.t("save-as"), Msg::Save(true)),
                item(p, self.t("discard"), Msg::Discard),
                item(p, self.t("action-cancel"), Msg::Cancel)
            ]
            .spacing(4)
            .wrap();
            container(
                container(
                    column![
                        text(self.t("unsaved")).size(19),
                        text(self.tab_name(self.active)).color(p.accent),
                        buttons
                    ]
                    .spacing(18),
                )
                .max_width(560)
                .padding(24)
                .style(move |_| framed(p)),
            )
            .center(Fill)
            .into()
        } else {
            let content = match self.panel {
                Panel::Prompt => welcome::prompt(self),
                Panel::Console => panels::panel(self),
                Panel::Settings => welcome::settings(self),
                Panel::Palette => welcome::commands(self),
                _ => workspace::body(self),
            };
            column![workspace::toolbar(self), bar(p.border, false), content].into()
        };
        let mut layout = column![content];
        if let Some(note) = &self.notice {
            layout = layout.push(
                container(
                    row![
                        text(note).size(13).color(p.error).width(Fill),
                        tool(self, "close", "action-close", Msg::Dismiss)
                    ]
                    .align_y(Center),
                )
                .padding([3, 14])
                .style(move |_| surface(p.surface_raised)),
            );
        }
        layout
            .push(bar(p.border, false))
            .push(workspace::status(self))
            .into()
    }
}
