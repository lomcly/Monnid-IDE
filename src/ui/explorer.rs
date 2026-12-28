use super::*;
use iced::widget::column;
use std::path::Path;
fn tree(a: &App, path: &Path, depth: u16, out: &mut Vec<El<'static>>) {
    let p = a.colors();
    let Some(entries) = a.tree.get(path) else {
        return;
    };
    if entries.is_empty() {
        out.push(
            container(small(a.t("empty-folder"), p.text_secondary))
                .padding(12)
                .into(),
        )
    }
    for e in entries {
        let selected = a
            .tabs
            .get(a.active)
            .is_some_and(|doc| doc.path.as_ref() == Some(&e.path));
        let dir = e.directory;
        let expanded = a.tree.contains_key(&e.path);
        let msg = if dir {
            Msg::Folder(e.path.clone())
        } else {
            Msg::Open(e.path.clone(), None)
        };
        let mut content = row![].spacing(7).align_y(Center);
        if dir {
            content = content.push(icon(
                if expanded { "down" } else { "right" },
                p.text_secondary,
                12.,
            ))
        } else {
            content = content.push(space().width(12))
        }
        let (id, c) = match e.path.extension().and_then(|v| v.to_str()) {
            _ if dir => ("folder", p.warning),
            Some("rs") => ("rust", p.orange),
            Some("toml") => ("settings", p.text_secondary),
            Some("js" | "jsx" | "json") => ("code", p.warning),
            Some("ts" | "tsx" | "py") => ("code", p.information),
            Some("md" | "txt") => ("file", p.success),
            _ => ("file", p.text_secondary),
        };
        content = content.push(icon(id, c, 15.)).push(
            text(name(&e.path))
                .size(13)
                .font(if selected { tokens::LABEL } else { tokens::UI })
                .wrapping(iced::widget::text::Wrapping::None),
        );
        if selected && !a.assist.issues.is_empty() {
            let color = if a.assist.issues.iter().any(|d| d.severity == 1) {
                p.error
            } else {
                p.warning
            };
            content = content.push(space().width(Fill)).push(
                text(a.assist.issues.len())
                    .font(tokens::LABEL)
                    .size(12)
                    .color(color),
            );
        }
        out.push(
            btn(p, content, msg, selected)
                .padding(iced::Padding::from([3, 8]).left(8. + depth as f32 * 14.))
                .width(Fill)
                .clip(true)
                .into(),
        );
        if dir && expanded {
            tree(a, &e.path, depth + 1, out)
        }
    }
}
pub fn view(a: &App) -> El<'_> {
    let p = a.colors();
    let searching = a.panel == Panel::Project;
    let mut tools = row![tool(
        a,
        "folder",
        "explorer",
        if searching {
            Msg::Cancel
        } else {
            Msg::Pick(true)
        }
    )]
    .spacing(2);
    if a.root.is_some() {
        tools = tools
            .push(tool(a, "search", "search", Msg::Search(true)))
            .push(tool(a, "refresh", "refresh", Msg::Refresh))
    }
    let controls = row![
        tools,
        space().width(Fill),
        tool(a, "minus", "narrower", Msg::Resize(-32)),
        tool(a, "new", "wider", Msg::Resize(32))
    ]
    .align_y(Center);
    let header = container(
        row![
            text(a.t(if searching { "search" } else { "explorer" }))
                .size(13)
                .font(tokens::LABEL)
                .width(Fill),
            tool(a, "close", "hide-panel", Msg::Sidebar)
        ]
        .align_y(Center),
    )
    .padding([2, 8])
    .style(move |_| surface(p.surface_raised));
    let mut content = column![
        header,
        bar(p.border, false),
        container(controls).padding([2, 5]),
        bar(p.border, false)
    ];
    if searching {
        content = content
            .push(
                field(p, &a.t("search-hint"), &a.query, a.notice.is_some())
                    .id("query")
                    .on_input(Msg::Query)
                    .on_submit(Msg::Find)
                    .padding(8)
                    .size(13),
            )
            .push(
                row![
                    item(p, a.t("search-run"), Msg::Find),
                    small(format!("{}", a.results.len()), p.accent)
                ]
                .align_y(Center),
            )
            .push(small(a.t("search-note"), p.text_secondary));
        let mut hits = column![].spacing(3);
        for h in &a.results {
            let rel = h
                .path
                .strip_prefix(a.root.as_deref().unwrap_or(Path::new("")))
                .unwrap_or(&h.path);
            hits = hits.push(
                btn(
                    p,
                    column![
                        small(format!("{}:{}", rel.display(), h.line + 1), p.accent),
                        text(h.snippet.clone()).size(13).font(tokens::CODE)
                    ]
                    .spacing(4),
                    Msg::Open(h.path.clone(), Some(h.line)),
                    false,
                )
                .width(Fill),
            )
        }
        content = content.push(scrollable(hits).height(Fill));
    } else if let Some(root) = &a.root {
        let mut entries = vec![];
        tree(a, root, 0, &mut entries);
        content = content
            .push(
                container(
                    row![
                        icon("folder", p.warning, 16.),
                        text(name(root)).font(tokens::LABEL).size(13)
                    ]
                    .spacing(8)
                    .align_y(Center),
                )
                .padding([8, 12])
                .width(Fill)
                .style(move |_| surface(p.surface_hover)),
            )
            .push(scrollable(column(entries)).height(Fill))
    } else {
        content = content.push(container(small(a.t("no-folder"), p.text_secondary)).padding(8))
    }
    container(content)
        .height(Fill)
        .width(Fill)
        .clip(true)
        .into()
}
