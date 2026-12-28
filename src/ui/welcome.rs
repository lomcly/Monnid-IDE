use super::*;
use iced::widget::column;
fn actions() -> Vec<(&'static str, &'static str, &'static str, Msg)> {
    vec![
        (
            "folder",
            "welcome-open-folder",
            "Ctrl+Shift+O",
            Msg::Pick(true),
        ),
        ("file", "open-file", "Ctrl+O", Msg::Pick(false)),
        ("new", "new-file", "Ctrl+N", Msg::New),
        ("new-project", "welcome-new-project", "", Msg::NewProject),
    ]
}
fn action(p: Palette, icon_id: &str, label: String, hint: &str, msg: Msg) -> El<'static> {
    btn(
        p,
        row![
            icon(icon_id, p.accent, 18.),
            text(label).size(14).width(Fill),
            small(shortcut(hint), p.text_secondary)
        ]
        .spacing(12)
        .align_y(Center),
        msg,
        false,
    )
    .padding([12, 14])
    .width(Fill)
    .into()
}
pub fn start(a: &App) -> El<'_> {
    let p = a.colors();
    let mut list = column![].spacing(1);
    for (id, key, hint, msg) in actions() {
        list = list.push(action(p, id, a.t(key), hint, msg));
    }
    let mut panel = column![
        mark(76.),
        text(a.t("welcome-title")).size(25).font(tokens::LABEL),
        container(list)
            .padding(5)
            .width(Fill)
            .style(move |_| framed(p))
    ]
    .align_x(Center)
    .spacing(20)
    .max_width(382);
    if !a.prefs.recent.is_empty() && a.root.is_none() {
        panel = panel.push(small(
            a.t("welcome-recent").to_uppercase(),
            p.text_secondary,
        ));
        let mut recent = column![];
        for path in a.prefs.recent.iter().take(3) {
            recent = recent.push(action(
                p,
                "folder",
                name(path),
                "",
                Msg::Open(path.clone(), None),
            ));
        }
        panel = panel.push(recent);
    }
    container(scrollable(container(panel).center_x(Fill).padding(18)))
        .center(Fill)
        .style(move |_| surface(p.editor))
        .into()
}
pub fn commands(a: &App) -> El<'_> {
    let p = a.colors();
    let mut all = actions();
    all.extend([
        (
            "chat",
            "chat",
            "Ctrl+Alt+I",
            crate::chat::Command::Toggle.into(),
        ),
        ("file", "open-path", "", Msg::OpenPath),
        ("settings", "settings-title", "", Msg::Settings),
        ("sun", "switch-theme", "", Msg::Theme),
        ("code", "switch-language", "", Msg::Language),
    ]);
    if !a.tabs.is_empty() {
        all.extend([
            ("right", "go-line", "Ctrl+G", Msg::GoTo),
            ("save", "action-save", "Ctrl+S", Msg::Save(false)),
            ("save", "save-as", "Ctrl+Shift+S", Msg::Save(true)),
            ("search", "find", "Ctrl+F", Msg::Search(false)),
            ("close", "action-close", "Ctrl+W", Msg::CloseActive),
        ]);
    }
    if a.root.is_some() {
        use monnid_tools::terminal::Program;
        all.push(("new-project", "new-folder", "", Msg::NewFolder));
        all.extend([
            ("terminal", "terminal", "Ctrl+J", Msg::Terminal),
            ("terminal", "cargo-check", "", Msg::Launch(Program::Check)),
            ("terminal", "cargo-test", "", Msg::Launch(Program::Test)),
            ("terminal", "cargo-run", "", Msg::Launch(Program::Run)),
            ("code", "git-status", "", Msg::Launch(Program::Git)),
            ("code", "git-diff", "", Msg::Launch(Program::Diff)),
        ]);
        all.push(("search", "search", "Ctrl+Shift+F", Msg::Search(true)))
    }
    let mut list = column![];
    let mut first = None;
    for (id, k, h, m) in all {
        if a.t(k).to_lowercase().contains(&a.query.to_lowercase()) {
            first.get_or_insert(m.clone());
            list = list.push(action(p, id, a.t(k), h, m));
        }
    }
    if first.is_none() {
        list = list.push(small(a.t("no-results"), p.text_secondary))
    }
    let field = field(p, &a.t("command-hint"), &a.query, first.is_none())
        .id("query")
        .padding(10)
        .on_input(Msg::Query)
        .on_submit_maybe(first);
    container(
        container(
            column![
                row![field, tool(a, "close", "action-close", Msg::Cancel)]
                    .spacing(8)
                    .align_y(Center),
                scrollable(list)
            ]
            .spacing(10),
        )
        .padding(14)
        .max_width(520)
        .style(move |_| framed(p)),
    )
    .padding(24)
    .center_x(Fill)
    .height(Fill)
    .into()
}
pub fn settings(a: &App) -> El<'_> {
    let p = a.colors();
    let line = |key: &str, control: El<'static>| {
        row![text(a.t(key)).size(14).width(Fill), control].align_y(Center)
    };
    let panel = column![
        row![
            text(a.t("settings-title"))
                .size(20)
                .font(tokens::LABEL)
                .width(Fill),
            tool(a, "close", "action-close", Msg::Cancel)
        ]
        .align_y(Center),
        bar(p.border, false),
        line(
            "settings-language",
            item(
                p,
                if a.locale.language() == "ru" {
                    "Русский"
                } else {
                    "English"
                }
                .into(),
                Msg::Language
            )
        ),
        line(
            "settings-theme",
            item(
                p,
                a.t(if a.prefs.light { "light" } else { "dark" }),
                Msg::Theme
            )
        ),
        line(
            "settings-zoom",
            row![
                tool(a, "minus", "zoom-out", Msg::Zoom(-5)),
                btn(
                    p,
                    text(format!("{}%", a.prefs.zoom)).size(14),
                    Msg::Zoom(100 - a.prefs.zoom as i16),
                    false
                ),
                tool(a, "new", "zoom-in", Msg::Zoom(5))
            ]
            .spacing(5)
            .align_y(Center)
            .into()
        ),
        line(
            "settings-font-size",
            row![
                tool(a, "minus", "decrease", Msg::Font(-1)),
                text(a.prefs.font).size(14),
                tool(a, "new", "increase", Msg::Font(1))
            ]
            .spacing(8)
            .align_y(Center)
            .into()
        )
    ]
    .push(bar(p.border, false))
    .push(small("Cascadia Mono", p.text_secondary))
    .push(
        container(
            text("let value = item.field;  // Йё 0O 1l")
                .font(tokens::CODE)
                .size(a.prefs.font as f32),
        )
        .width(Fill)
        .padding(12)
        .style(move |_| inset(p)),
    )
    .spacing(12);
    scrollable(
        container(
            container(panel)
                .max_width(532)
                .padding(24)
                .style(move |_| framed(p)),
        )
        .center_x(Fill)
        .padding(16),
    )
    .height(Fill)
    .into()
}

pub fn prompt(a: &App) -> El<'_> {
    use crate::prompt::Prompt;
    let p = a.colors();
    let (title, hint, button) = match &a.prompt {
        Prompt::GoTo => ("go-line", "line-number", "next"),
        Prompt::Project(_) => ("welcome-new-project", "folder-name", "create"),
        Prompt::Folder(_) => ("new-folder", "folder-name", "create"),
        Prompt::Open => ("open-path", "path-hint", "open"),
    };
    let mut content = column![text(a.t(title)).size(20)].spacing(14);
    if let Prompt::Folder(dir) | Prompt::Project(dir) = &a.prompt {
        content = content.push(small(dir.display().to_string(), p.text_secondary))
    }
    content = content
        .push(
            field(p, &a.t(hint), &a.query, a.notice.is_some())
                .on_input(Msg::Query)
                .on_submit(Msg::Submit)
                .id("query")
                .padding(10),
        )
        .push(
            row![
                btn(p, text(a.t(button)).size(13), Msg::Submit, true),
                item(p, a.t("action-cancel"), Msg::Cancel)
            ]
            .spacing(8),
        );
    container(
        container(content)
            .max_width(490)
            .padding(22)
            .style(move |_| framed(p)),
    )
    .center(Fill)
    .padding(16)
    .into()
}
