use crate::{
    analysis::{self, Buffer, Choice, Client, Issue, Reply, ResultSet, Tokens},
    app::{App, Msg, Panel},
};
use iced::{
    Task,
    widget::{
        operation,
        text_editor::{Action, Cursor, Edit, Position},
    },
};
use std::{cell::Cell, path::PathBuf, sync::Arc};

#[derive(Default)]
pub struct Assist {
    client: Option<Client>,
    session: u64,
    pub server: &'static str,
    generation: u64,
    pub status: &'static str,
    pub issues: Arc<Vec<Issue>>,
    pub tokens: Arc<Tokens>,
    pub choices: Arc<Vec<Choice>>,
    pub selected: usize,
    pub panel: bool,
    requested: Option<Position>,
    pub popup: Cell<Option<iced::Rectangle>>,
}
impl Assist {
    pub fn dismiss(&mut self) {
        self.choices = Arc::default();
        self.selected = 0;
        self.requested = None;
        self.popup.set(None);
    }
    fn reply(&mut self, Reply(id, r): Reply) {
        if id != self.generation && !(id == self.session && matches!(r, ResultSet::Offline)) {
            return;
        }
        match r {
            ResultSet::Offline => {
                self.status = "lsp-offline";
                self.client = None;
            }
            ResultSet::Starting => self.status = "lsp-loading",
            ResultSet::Ready => self.status = "lsp-ready",
            ResultSet::Issues(v) => self.issues = v,
            ResultSet::Colors(v) => self.tokens = v,
            ResultSet::Choices(v) if self.requested.is_some() => {
                self.choices = Arc::new(v);
                self.selected = 0;
            }
            _ => {}
        }
    }
}
impl App {
    fn identity(&self) -> Option<(usize, Option<PathBuf>, u64)> {
        self.tabs
            .get(self.active)
            .map(|d| (self.active, d.path.clone(), d.history.revision()))
    }
    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        if let Msg::Analyzed(r) = msg {
            self.assist.reply(r);
            return Task::none();
        }
        if self.pending.is_some() || self.busy {
            return self.dispatch_with_sync(msg, false);
        }
        match msg {
            Msg::Cancel
                if self.chat.opened
                    && self.panel == Panel::None
                    && self.assist.choices.is_empty() =>
            {
                return self.chat_command(crate::chat::Command::Toggle);
            }
            Msg::Complete => return self.sync_analysis(true, false),
            Msg::SuggestMove(n) => {
                let a = &mut self.assist;
                if !a.choices.is_empty() {
                    a.selected =
                        (a.selected as isize + n).rem_euclid(a.choices.len() as isize) as usize;
                }
                return Task::none();
            }
            Msg::Accept(i) => {
                if let Some(d) = self.tabs.get_mut(self.active)
                    && let Some(c) = self.assist.choices.get(i)
                    && let Some(pos) = self.assist.requested
                    && d.content.cursor().position == pos
                    && d.content
                        .line(pos.line)
                        .is_some_and(|l| l.text.get(c.start..c.end).is_some())
                {
                    let action = Action::Edit(Edit::Paste(Arc::new(c.insert.clone())));
                    if d.fits_edit(&action) {
                        d.content.move_to(Cursor {
                            position: Position {
                                column: c.end,
                                ..pos
                            },
                            selection: Some(Position {
                                column: c.start,
                                ..pos
                            }),
                        });
                        d.perform(action);
                        return Task::batch([
                            self.sync_analysis(false, true),
                            operation::focus("editor"),
                        ]);
                    }
                }
                self.assist.dismiss();
                return Task::none();
            }
            Msg::Problems if self.assist.status.is_empty() => return Task::none(),
            Msg::Problems => {
                self.assist.dismiss();
                self.assist.panel = !self.assist.panel;
                self.panel = Panel::None;
                return operation::focus("editor");
            }
            Msg::JumpIssue(i) => {
                self.assist.dismiss();
                if let Some(d) = self.tabs.get_mut(self.active)
                    && let Some(issue) = self.assist.issues.get(i)
                {
                    d.goto(issue.line);
                    d.content.move_to(Cursor {
                        position: Position {
                            line: issue.line,
                            column: issue.start,
                        },
                        selection: None,
                    });
                }
                return operation::focus("editor");
            }
            Msg::NextIssue(back) => {
                if let Some(d) = self.tabs.get(self.active)
                    && !self.assist.issues.is_empty()
                {
                    let pos = d.content.cursor().position;
                    let key = (pos.line, pos.column);
                    let rows = &self.assist.issues;
                    let i = if back {
                        rows.iter()
                            .rposition(|x| (x.line, x.start) < key)
                            .unwrap_or(rows.len() - 1)
                    } else {
                        rows.iter()
                            .position(|x| (x.line, x.start) > key)
                            .unwrap_or(0)
                    };
                    return self.update(Msg::JumpIssue(i));
                }
                return Task::none();
            }
            Msg::Cancel if !self.assist.choices.is_empty() => {
                self.assist.dismiss();
                return Task::none();
            }
            Msg::Cancel if self.assist.panel && self.panel == Panel::None => {
                self.assist.panel = false;
                return operation::focus("editor");
            }
            _ => {}
        }
        let suggest = matches!(&msg,Msg::Edit(Action::Edit(Edit::Insert(c))) if *c=='.'||*c=='_'||*c==':'||c.is_alphanumeric());
        self.dispatch_with_sync(msg, suggest)
    }
    fn dispatch_with_sync(&mut self, msg: Msg, suggest: bool) -> Task<Msg> {
        let before = self.identity();
        let count = self.tabs.len();
        let reload = matches!(msg, Msg::Loaded(Ok(_)));
        if matches!(
            msg,
            Msg::Edit(_)
                | Msg::Cancel
                | Msg::Settings
                | Msg::Search(_)
                | Msg::Palette
                | Msg::GoTo
                | Msg::Select(_)
                | Msg::Close(_)
                | Msg::Quit
                | Msg::Terminal
                | Msg::Open(..)
                | Msg::New
                | Msg::Save(_)
        ) {
            self.assist.dismiss()
        }
        let task = self.dispatch(msg);
        if reload || count != self.tabs.len() || before != self.identity() {
            Task::batch([task, self.sync_analysis(suggest, true)])
        } else {
            task
        }
    }
    fn sync_analysis(&mut self, suggest: bool, changed: bool) -> Task<Msg> {
        let a = &mut self.assist;
        a.dismiss();
        a.generation += 1;
        if changed {
            a.tokens = Arc::default();
            a.issues = Arc::default();
        }
        let Some(d) = self.tabs.get(self.active) else {
            a.status = "";
            a.client = None;
            a.panel = false;
            return Task::none();
        };
        let pos = d.content.cursor().position;
        let line = d.content.line(pos.line);
        let line = line.as_ref().map_or("", |l| l.text.as_ref());
        let word = analysis::prefix(line, pos.column);
        let member = line
            .get(..pos.column.saturating_sub(word.len()))
            .is_some_and(|s| s.ends_with('.') || s.ends_with("::"));
        let trigger = line
            .get(..pos.column)
            .is_some_and(|v| v.ends_with('.') || v.ends_with("::"));
        if suggest
            && self.panel == Panel::None
            && (!changed || trigger || member || word.chars().count() >= 2)
        {
            a.requested = Some(pos)
        }
        let path = d.path.as_ref().filter(|p| p.is_absolute());
        let Some((path, language)) =
            path.and_then(|p| crate::language::Language::detect(p).map(|l| (p, l)))
        else {
            a.client = None;
            a.session = 0;
            a.status = "";
            a.panel = false;
            if a.requested.is_some() && !word.is_empty() {
                let mut names = std::collections::BTreeSet::new();
                let source = d.history.text();
                for name in source
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .filter(|v| v.starts_with(word) && *v != word)
                {
                    names.insert(name);
                    if names.len() == 80 {
                        break;
                    }
                }
                a.choices = Arc::new(
                    names
                        .into_iter()
                        .map(|name| Choice {
                            label: name.into(),
                            insert: name.into(),
                            detail: String::new(),
                            kind: 6,
                            start: pos.column - word.len(),
                            end: analysis::word_end(line, pos.column),
                        })
                        .collect(),
                );
            }
            return Task::none();
        };
        let Some(root) = language.root(path) else {
            return Task::none();
        };
        a.server = language.name();
        let Ok(uri) = url::Url::from_file_path(path) else {
            return Task::none();
        };
        let mut task = Task::none();
        if a.client
            .as_ref()
            .is_none_or(|c| c.root != root || c.language != language)
        {
            let (client, rx) = Client::start(root.into(), language, a.generation);
            a.session = a.generation;
            a.client = Some(client);
            a.status = "lsp-loading";
            task = Task::run(rx, Msg::Analyzed);
        }
        if let Some(client) = &a.client {
            let siblings = self
                .tabs
                .iter()
                .enumerate()
                .filter_map(|(i, other)| {
                    if i == self.active || !other.history.dirty() {
                        return None;
                    }
                    let path = other.path.as_ref()?;
                    if !path.starts_with(root)
                        || crate::language::Language::detect(path) != Some(language)
                    {
                        return None;
                    }
                    Some((
                        url::Url::from_file_path(path).ok()?.into(),
                        other.history.snapshot(),
                    ))
                })
                .collect();
            client.sync(Buffer {
                siblings,
                id: a.generation,
                uri: uri.into(),
                text: d.history.snapshot(),
                cursor: a.requested,
            });
        }
        task
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_replies_and_dismissed_choices_are_ignored() {
        let mut a = Assist {
            generation: 8,
            requested: Some(Position { line: 0, column: 0 }),
            ..Default::default()
        };
        let packet = |id| {
            Reply(
                id,
                ResultSet::Choices(vec![Choice {
                    label: "name".into(),
                    detail: String::new(),
                    insert: "name".into(),
                    kind: 5,
                    start: 0,
                    end: 0,
                }]),
            )
        };
        a.reply(packet(7));
        assert!(a.choices.is_empty());
        a.reply(packet(8));
        assert_eq!(a.choices.len(), 1);
        a.dismiss();
        a.reply(packet(8));
        assert!(a.choices.is_empty());
    }
}
