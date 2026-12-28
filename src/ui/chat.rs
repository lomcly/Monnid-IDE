use super::*;
use crate::chat::Command;
use iced::widget::column;
pub fn view(a: &App) -> El<'_> {
    let p = a.colors();
    let c = &a.chat;
    let t = &c.threads[c.active];
    let provider = &c.providers[t.provider];
    let header = row![
        icon("chat", p.accent, 16.),
        text(a.t("chat")).font(tokens::LABEL).size(14),
        space().width(Fill),
        tool(a, "new", "chat-new", Command::New.into()),
        tool(a, "close", "action-close", Command::Toggle.into())
    ]
    .align_y(Center)
    .spacing(6);
    let mut body = column![header].spacing(9);
    if c.threads.len() > 1 {
        let mut tabs = row![].spacing(4);
        for i in 0..c.threads.len() {
            tabs = tabs.push(
                btn(
                    p,
                    text(format!("#{}", i + 1)).size(12),
                    Command::Select(i).into(),
                    i == c.active,
                )
                .padding([4, 8]),
            )
        }
        body = body.push(scrollable(tabs).horizontal())
    }
    if t.turns.is_empty() {
        let mut providers = row![].spacing(4);
        for (i, v) in c.providers.iter().enumerate() {
            providers = providers.push(
                btn(
                    p,
                    text(v.name.clone()).size(12),
                    Command::Provider(i).into(),
                    i == t.provider,
                )
                .padding([5, 8]),
            );
        }
        body = body.push(providers.wrap()).push(
            field(p, &a.t("chat-model"), &t.model, t.model.trim().is_empty())
                .on_input(|s| Command::Model(s).into()),
        );
    } else {
        body = body.push(
            text(format!("{}  ·  {}", provider.name, t.model))
                .size(13)
                .font(tokens::LABEL),
        )
    }
    body = body
        .push(small(provider.endpoint.clone(), p.text_secondary))
        .push(bar(p.border, false));
    let mut history = column![].spacing(12).width(Fill);
    if t.turns.is_empty() {
        history = history.push(
            container(
                column![
                    text(a.t("chat-intro")).size(17).font(tokens::LABEL),
                    text(a.t("chat-privacy")).size(13).color(p.text_secondary)
                ]
                .spacing(9),
            )
            .padding([14, 5]),
        );
    }
    for (i, turn) in t.turns.iter().enumerate() {
        let user = turn.role == "user";
        if turn.content.is_empty() {
            continue;
        }
        let head = row![
            text(if user {
                a.t("chat-you")
            } else {
                provider.name.clone()
            })
            .size(12)
            .font(tokens::LABEL)
            .color(if user { p.accent } else { p.information }),
            space().width(Fill),
            btn(
                p,
                small(a.t("chat-copy"), p.text_secondary),
                Command::Copy(i).into(),
                false
            )
            .padding([2, 4])
        ]
        .align_y(Center);
        history = history.push(
            container(column![head, text(turn.content.clone()).size(14)].spacing(5))
                .padding(10)
                .width(Fill)
                .style(move |_| surface(if user { p.surface_raised } else { p.editor })),
        );
    }
    if let Some(reason) = &t.failure {
        history = history.push(
            text(format!("{} · {}", a.t("chat-error"), reason))
                .size(13)
                .color(p.error),
        )
    }
    body = body.push(scrollable(history).id("chat-history").height(Fill));
    if let Some(s) = &t.attached {
        body = body.push(small(
            format!("{} · {} B", a.t("chat-attached"), s.len()),
            p.warning,
        ))
    }
    let running = c.running.is_some();
    let input = field(p, &a.t("chat-placeholder"), &t.draft, false)
        .id("chat-input")
        .on_input(|s| Command::Input(s).into())
        .on_submit_maybe((!running).then_some(Command::Send.into()))
        .padding(10);
    let actions = row![
        btn(
            p,
            text(a.t(if t.attached.is_some() {
                "chat-remove"
            } else {
                "chat-selection"
            }))
            .size(12),
            Command::Attach.into(),
            t.attached.is_some()
        ),
        space().width(Fill),
        btn(
            p,
            text(a.t(if running { "chat-stop" } else { "chat-send" }))
                .size(13)
                .font(tokens::LABEL),
            if running {
                Command::Stop
            } else {
                Command::Send
            }
            .into(),
            true
        )
    ]
    .align_y(Center);
    container(body.push(input).push(actions))
        .padding(12)
        .style(move |_| surface(p.surface))
        .width(Fill)
        .height(Fill)
        .into()
}
