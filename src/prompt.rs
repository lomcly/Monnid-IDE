use crate::app::{App, Msg, Panel};
use iced::{Task, widget::operation};
use monnid_core::workspace;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum Prompt {
    Project(PathBuf),
    Folder(PathBuf),
    GoTo,
    Open,
}

impl App {
    pub fn prompt(&mut self, kind: Prompt) -> Task<Msg> {
        self.panel = Panel::Prompt;
        self.prompt = kind;
        self.query.clear();
        self.notice = None;
        operation::focus("query")
    }
    pub fn submit(&mut self) -> Task<Msg> {
        let input = self.query.trim();
        match &self.prompt {
            Prompt::GoTo => {
                if let Some(doc) = self.tabs.get_mut(self.active)
                    && let Ok(line) = input.parse::<usize>()
                    && (1..=doc.content.line_count()).contains(&line)
                {
                    doc.goto(line - 1);
                    return self.update(Msg::Cancel);
                }
                self.notice = Some(self.t("bad-line"));
                Task::none()
            }
            Prompt::Open => {
                if input.is_empty() {
                    return Task::none();
                }
                let path = self
                    .root
                    .as_ref()
                    .map_or_else(|| PathBuf::from(input), |root| root.join(input));
                self.update(Msg::Open(path, None))
            }
            Prompt::Project(parent) | Prompt::Folder(parent) => {
                let project = matches!(self.prompt, Prompt::Project(_));
                let parent = parent.clone();
                let name = input.to_owned();
                self.busy = true;
                Task::perform(
                    blocking::unblock(move || {
                        let result = workspace::create_folder(&parent, &name);
                        let root = if project {
                            result.as_ref().unwrap_or(&parent).clone()
                        } else {
                            parent
                        };
                        let items = result
                            .and_then(|_| workspace::list(&root))
                            .map_err(|e| e.to_string());
                        Msg::Listed(root, project, items)
                    }),
                    |m| m,
                )
            }
        }
    }
}
