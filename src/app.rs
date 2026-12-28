use crate::{document::Document, i18n::I18n, session::Session};
use iced::{
    Task,
    widget::{
        operation,
        text_editor::{Action, Edit as TextEdit},
    },
};
use monnid_core::{
    files::{self, FileError},
    search::{self, Hit},
    workspace::{self, Entry, name},
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Debug, Clone)]
pub enum Msg {
    Chat(crate::chat::Command),
    Analyzed(crate::analysis::Reply),
    Complete,
    SuggestMove(isize),
    Accept(usize),
    Problems,
    JumpIssue(usize),
    NextIssue(bool),
    NewProject,
    Parent(Option<PathBuf>),
    NewFolder,
    GoTo,
    OpenPath,
    Submit,
    Launch(monnid_tools::terminal::Program),
    ConsoleTab(usize),
    EndTerminal,
    Terminal,
    Input(iced::keyboard::Event),
    Output(u64, monnid_tools::terminal::Output),
    New,
    Pick(bool),
    Picked(Option<PathBuf>),
    Open(PathBuf, Option<usize>),
    Loaded(Result<(PathBuf, String, Option<usize>), FileError>),
    Listed(PathBuf, bool, Result<Vec<Entry>, String>),
    Folder(PathBuf),
    Refresh,
    Select(usize),
    Close(usize),
    CloseActive,
    Quit,
    Discard,
    Cancel,
    Edit(Action),
    Undo(bool),
    CycleSearch,
    EditorUndo(bool),
    Save(bool),
    Saved(Result<Option<(PathBuf, Arc<str>)>, FileError>),
    Sidebar,
    Width(f32),
    Resize(i16),
    Theme,
    Language,
    Font(i16),
    Zoom(i16),
    Settings,
    Palette,
    Search(bool),
    Query(String),
    Replacement(String),
    Find,
    Replace(bool),
    Results(u64, Vec<Hit>),
    Dismiss,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Panel {
    Prompt,
    Console,
    None,
    Find,
    Project,
    Settings,
    Palette,
}
#[derive(Clone, Copy)]
pub enum Pending {
    Close(usize),
    Quit,
}
pub struct App {
    pub chat: crate::chat::Chat,
    pub assist: crate::assist::Assist,
    startup_file: Option<PathBuf>,
    pub prompt: crate::prompt::Prompt,
    pub consoles: Vec<crate::ui::panels::Console>,
    pub console: usize,
    pub serial: u64,
    pub locale: I18n,
    pub prefs: Session,
    pub root: Option<PathBuf>,
    pub tree: HashMap<PathBuf, Vec<Entry>>,
    pub tabs: Vec<Document>,
    pub active: usize,
    pub sidebar: bool,
    pub width: f32,
    pub busy: bool,
    pub notice: Option<String>,
    pub pending: Option<Pending>,
    pub panel: Panel,
    pub query: String,
    pub replacement: String,
    pub results: Vec<Hit>,
    pub searching: bool,
    job: u64,
    cancel: Arc<AtomicBool>,
}

fn focus(id: &'static str) -> Task<Msg> {
    operation::focus(id)
}
impl App {
    pub fn boot() -> (Self, Task<Msg>) {
        let mut app = Self::new(Session::load());
        app.startup_file = std::env::args_os().nth(2).map(PathBuf::from);
        let task = std::env::args_os()
            .nth(1)
            .map_or_else(Task::none, |p| app.update(Msg::Open(p.into(), None)));
        (app, task)
    }
    fn new(prefs: Session) -> Self {
        let locale = prefs
            .language
            .as_deref()
            .map(I18n::new)
            .unwrap_or_else(I18n::system);
        Self {
            assist: Default::default(),
            chat: Default::default(),
            startup_file: None,
            prompt: crate::prompt::Prompt::Open,
            consoles: vec![],
            console: 0,
            serial: 0,
            locale,
            prefs,
            root: None,
            tree: HashMap::new(),
            tabs: vec![],
            active: 0,
            sidebar: false,
            width: 1280.,
            busy: false,
            notice: None,
            pending: None,
            panel: Panel::None,
            query: String::new(),
            replacement: String::new(),
            results: vec![],
            searching: false,
            job: 0,
            cancel: Arc::default(),
        }
    }
    pub fn compact(&self) -> bool {
        self.width < 760.
    }
    pub fn t(&self, key: &str) -> String {
        self.locale.text(key, None)
    }
    pub fn tab_name(&self, i: usize) -> String {
        self.tabs[i]
            .path
            .as_deref()
            .map(name)
            .unwrap_or_else(|| format!("{} {}", self.t("untitled"), i + 1))
    }
    pub fn title(&self) -> String {
        let label = self
            .tabs
            .get(self.active)
            .map(|doc| {
                format!(
                    "{}{}",
                    if doc.history.dirty() { "• " } else { "" },
                    self.tab_name(self.active)
                )
            })
            .or_else(|| self.root.as_deref().map(name));
        if let Some(label) = label {
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("project", label);
            self.locale.text("window-title", Some(&args))
        } else {
            self.t("app-name")
        }
    }
    fn fail(&mut self, error: FileError) {
        self.notice = Some(match error {
            FileError::Conflict => self.t("conflict"),
            FileError::LineEnding => self.t("line-ending-error"),
            FileError::TooLarge => self.t("too-large"),
            FileError::Unsupported => self.t("unsupported"),
            FileError::Io(e) => format!("{} · {e}", self.t("io-error")),
        });
    }
    fn list(&mut self, path: PathBuf, root: bool) -> Task<Msg> {
        self.busy = true;
        Task::perform(
            blocking::unblock(move || {
                let result = workspace::list(&path).map_err(|e| e.to_string());
                (path, root, result)
            }),
            |(p, r, res)| Msg::Listed(p, r, res),
        )
    }
    fn stop_search(&mut self) {
        self.job += 1;
        self.cancel.store(true, Ordering::Relaxed);
        self.searching = false;
        self.results.clear();
    }
    fn close_tab(&mut self, i: usize) {
        self.tabs.remove(i);
        if self.active > i {
            self.active -= 1
        }
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
        self.pending = None;
    }
    fn quit(&mut self) -> Task<Msg> {
        self.stop_search();
        if let Err(error) = self.prefs.save() {
            tracing::warn!(%error,"Could not save preferences")
        }
        iced::exit()
    }
    fn save(&mut self, as_new: bool) -> Task<Msg> {
        let Some(doc) = self.tabs.get(self.active) else {
            return Task::none();
        };
        let path = doc.path.clone();
        let original = doc.original.clone();
        if !doc.history.dirty() && !as_new && path.is_some() {
            return Task::none();
        }
        let data: Arc<str> = doc.encoded().into();
        let dir = self.root.clone();
        let others: Vec<_> = self.tabs.iter().filter_map(|d| d.path.clone()).collect();
        self.busy = true;
        Task::perform(
            async move {
                let dest = if as_new || path.is_none() {
                    let mut dialog = rfd::AsyncFileDialog::new();
                    if let Some(dir) = dir {
                        dialog = dialog.set_directory(dir)
                    }
                    if let Some(p) = &path {
                        dialog = dialog.set_file_name(name(p))
                    }
                    let Some(f) = dialog.save_file().await else {
                        return Ok(None);
                    };
                    f.path().to_owned()
                } else if let Some(p) = path.clone() {
                    p
                } else {
                    return Ok(None);
                };
                blocking::unblock(move || {
                    let same = path.as_ref() == Some(&dest);
                    if !same && others.contains(&dest) {
                        return Err(FileError::Conflict);
                    }
                    files::save(&dest, &data, if same { original.as_deref() } else { None })?;
                    Ok(Some((dest, data)))
                })
                .await
            },
            Msg::Saved,
        )
    }
    pub(crate) fn dispatch(&mut self, msg: Msg) -> Task<Msg> {
        use crate::prompt::Prompt;
        use Msg::*;
        if let Chat(crate::chat::Command::Output(..)) = msg
            && let Chat(cmd) = msg
        {
            return self.chat_command(cmd);
        }
        if let Output(id, event) = msg {
            self.output(id, event);
            return Task::none();
        }
        if self.busy
            && !matches!(
                msg,
                Loaded(_) | Parent(_) | Listed(..) | Picked(_) | Saved(_) | Width(_) | Results(..)
            )
        {
            return Task::none();
        }
        if self.pending.is_some()
            && !matches!(
                msg,
                Cancel | Discard | Save(_) | Saved(_) | Width(_) | Dismiss | Results(..)
            )
        {
            return Task::none();
        }
        if self.panel == Panel::Palette && matches!(msg, Theme | Language) {
            self.panel = Panel::None;
            let _ = self.update(msg);
            return focus("editor");
        }
        match msg {
            Chat(cmd) => return self.chat_command(cmd),
            Analyzed(_) | Complete | SuggestMove(_) | Accept(_) | Problems | JumpIssue(_)
            | NextIssue(_) => {}
            NewProject => {
                self.busy = true;
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .pick_folder()
                            .await
                            .map(|p| p.path().to_owned())
                    },
                    Parent,
                );
            }
            Parent(path) => {
                self.busy = false;
                if let Some(p) = path {
                    return self.prompt(Prompt::Project(p));
                }
            }
            NewFolder => {
                if let Some(p) = self.root.clone() {
                    return self.prompt(Prompt::Folder(p));
                }
            }
            GoTo => {
                if !self.tabs.is_empty() {
                    return self.prompt(Prompt::GoTo);
                }
            }
            OpenPath => return self.prompt(Prompt::Open),
            Submit => return self.submit(),
            Output(..) => {}
            Input(event) => {
                if self.panel == Panel::Console {
                    self.input(event)
                }
            }
            Launch(program) => return self.start_program(program),
            Terminal => {
                if self.panel == Panel::Console {
                    return self.update(Cancel);
                }
                if self.consoles.is_empty() {
                    return self.start_program(monnid_tools::terminal::Program::Shell);
                }
                self.panel = Panel::Console
            }
            ConsoleTab(i) => {
                if i < self.consoles.len() {
                    self.console = i
                }
            }
            EndTerminal => {
                if self.console < self.consoles.len() {
                    self.consoles.remove(self.console);
                    self.console = self.console.min(self.consoles.len().saturating_sub(1));
                    if self.consoles.is_empty() {
                        return self.update(Cancel);
                    }
                }
            }
            Dismiss => self.notice = None,
            Width(w) => self.width = w,
            Resize(d) => {
                self.prefs.sidebar = self.prefs.sidebar.saturating_add_signed(d).clamp(160, 420)
            }
            Zoom(d) => self.prefs.zoom = self.prefs.zoom.saturating_add_signed(d).clamp(85, 140),
            Font(d) => self.prefs.font = self.prefs.font.saturating_add_signed(d).clamp(10, 32),
            Theme => self.prefs.light = !self.prefs.light,
            Language => {
                let code = if self.locale.language() == "ru" {
                    "en"
                } else {
                    "ru"
                };
                self.prefs.language = Some(code.into());
                self.locale = I18n::new(code);
            }
            Settings | Palette | Search(_) => {
                let panel = match msg {
                    Settings => Panel::Settings,
                    Palette => Panel::Palette,
                    Search(true) => Panel::Project,
                    _ => Panel::Find,
                };
                if panel == Panel::Find && self.tabs.is_empty() {
                    return Task::none();
                }
                if panel == Panel::Project && self.root.is_none() {
                    return self.update(Pick(true));
                }
                self.stop_search();
                self.notice = None;
                self.panel = if self.panel == panel {
                    Panel::None
                } else {
                    panel
                };
                if self.panel == Panel::Project {
                    self.sidebar = true;
                }
                if matches!(self.panel, Panel::Find | Panel::Project | Panel::Palette) {
                    self.query.clear();
                    if self.panel == Panel::Find
                        && let Some(s) = self.tabs[self.active].content.selection()
                        && !s.contains('\n')
                    {
                        self.query = s
                    }
                    return focus("query");
                }
                if self.panel == Panel::None {
                    return focus("editor");
                }
            }
            Cancel => {
                self.pending = None;
                self.notice = None;
                self.panel = Panel::None;
                self.stop_search();
                return focus("editor");
            }
            Sidebar => {
                self.sidebar = !self.sidebar;
                if self.panel == Panel::Project {
                    self.panel = Panel::None;
                    self.stop_search()
                }
            }
            Query(q) => {
                self.notice = None;
                self.query = q;
                if self.panel == Panel::Project {
                    self.stop_search()
                }
            }
            Replacement(s) => self.replacement = s,
            Find if self.panel == Panel::Project => {
                let Some(root) = self.root.clone() else {
                    return Task::none();
                };
                self.stop_search();
                if self.query.is_empty() {
                    return Task::none();
                }
                self.searching = true;
                self.cancel = Arc::default();
                let cancel = self.cancel.clone();
                let q = self.query.clone();
                let job = self.job;
                return Task::perform(
                    blocking::unblock(move || search::search(&root, &q, &cancel)),
                    move |hits| Results(job, hits),
                );
            }
            Results(job, hits) => {
                if job == self.job {
                    self.searching = false;
                    if hits.is_empty() {
                        self.notice = Some(self.t("no-results"))
                    }
                    self.results = hits
                }
            }
            Find | Replace(_) => {
                let Some(doc) = self.tabs.get_mut(self.active) else {
                    return Task::none();
                };
                if self.query.is_empty() {
                    return Task::none();
                }
                if matches!(msg, Replace(_))
                    && !doc.fits_replacement(
                        &self.query,
                        &self.replacement,
                        matches!(msg, Replace(true)),
                    )
                {
                    self.notice = Some(self.t("limit-error"));
                    return Task::none();
                }
                let found = if matches!(msg, Replace(true)) {
                    doc.replace_all(&self.query, &self.replacement)
                } else {
                    if matches!(msg, Replace(false))
                        && doc.content.selection().as_deref() == Some(&self.query)
                    {
                        doc.perform(Action::Edit(TextEdit::Paste(Arc::new(
                            self.replacement.clone(),
                        ))));
                        true
                    } else {
                        doc.find(&self.query)
                    }
                };
                self.notice = (!found).then(|| self.t("no-results"));
                return focus(if matches!(msg, Find) {
                    "query"
                } else {
                    "replacement"
                });
            }
            New => {
                self.tabs.push(Document::new(None, String::new()));
                return self.update(Select(self.tabs.len() - 1));
            }
            Pick(folder) => {
                self.busy = true;
                self.panel = Panel::None;
                let dir = self.root.clone();
                return Task::perform(
                    async move {
                        let mut dialog = rfd::AsyncFileDialog::new();
                        if let Some(dir) = dir {
                            dialog = dialog.set_directory(dir)
                        }
                        let file = if folder {
                            dialog.pick_folder().await
                        } else {
                            dialog.pick_file().await
                        };
                        file.map(|f| f.path().to_owned())
                    },
                    Picked,
                );
            }
            Picked(path) => {
                self.busy = false;
                if let Some(p) = path {
                    return self.update(Open(p, None));
                }
            }
            Open(path, line) => {
                self.busy = true;
                self.notice = None;
                if self.panel != Panel::Project {
                    self.panel = Panel::None
                }
                return Task::perform(
                    blocking::unblock(move || {
                        let p = match path.canonicalize() {
                            Ok(p) => p,
                            Err(e) => return Loaded(Err(e.into())),
                        };
                        if p.is_dir() {
                            let items = workspace::list(&p).map_err(|e| e.to_string());
                            Listed(p, true, items)
                        } else {
                            Loaded(files::read(&p).map(|s| (p, s, line)))
                        }
                    }),
                    |m| m,
                );
            }
            Loaded(result) => {
                self.busy = false;
                match result {
                    Err(e) => self.fail(e),
                    Ok((p, s, line)) => {
                        if let Some(i) = self.tabs.iter().position(|d| d.path.as_ref() == Some(&p))
                        {
                            self.active = i;
                            if !self.tabs[i].history.dirty()
                                && self.tabs[i].original.as_deref() != Some(&s)
                            {
                                self.tabs[i] = Document::new(Some(p), s)
                            }
                        } else {
                            self.tabs.push(Document::new(Some(p), s));
                            self.active = self.tabs.len() - 1
                        }
                        if let Some(line) = line {
                            self.tabs[self.active].goto(line)
                        }
                        return focus("editor");
                    }
                }
            }
            Folder(p) => {
                if self.tree.remove(&p).is_none() {
                    return self.list(p, false);
                }
            }
            Refresh => {
                if let Some(p) = self.root.clone() {
                    return self.list(p, false);
                }
            }
            Listed(p, root, res) => {
                self.busy = false;
                match res {
                    Err(e) => self.fail(FileError::Io(e)),
                    Ok(items) => {
                        if root {
                            self.stop_search();
                            self.tree.clear();
                            self.panel = Panel::None;
                            self.root = Some(p.clone());
                            self.sidebar = true;
                            self.prefs.recent.retain(|v| v != &p);
                            self.prefs.recent.insert(0, p.clone());
                            self.prefs.recent.truncate(6)
                        }
                        if self.panel == Panel::Prompt {
                            self.panel = Panel::None;
                            self.notice = None;
                        }
                        self.tree.insert(p.clone(), items);
                        if root && let Some(file) = self.startup_file.take() {
                            return self.update(Open(p.join(file), None));
                        }
                    }
                }
            }
            Select(i) => {
                if i < self.tabs.len() {
                    self.active = i;
                    self.panel = Panel::None;
                    self.notice = None;
                    return focus("editor");
                }
            }
            Edit(action) => {
                if let Some(d) = self.tabs.get_mut(self.active) {
                    if !d.fits_edit(&action) {
                        self.notice = Some(self.t("limit-error"));
                        return Task::none();
                    }
                    d.perform(action)
                }
            }
            CycleSearch if self.panel == Panel::Find => {
                return operation::is_focused("query")
                    .then(|q| focus(if q { "replacement" } else { "query" }));
            }
            CycleSearch => {}
            Undo(redo) if self.panel != Panel::None || self.chat.opened => {
                return operation::is_focused("editor").then(move |ok| {
                    if ok {
                        Task::done(EditorUndo(redo))
                    } else {
                        Task::none()
                    }
                });
            }
            Undo(redo) | EditorUndo(redo) => {
                if let Some(d) = self.tabs.get_mut(self.active) {
                    d.undo(redo);
                    return focus("editor");
                }
            }
            Save(as_new) => {
                if self.panel == Panel::Palette {
                    self.panel = Panel::None
                }
                return self.save(as_new);
            }
            Saved(result) => {
                self.busy = false;
                match result {
                    Err(e) => self.fail(e),
                    Ok(None) => {}
                    Ok(Some((path, raw))) => {
                        let doc = &mut self.tabs[self.active];
                        let created = doc.path.as_ref() != Some(&path);
                        doc.path = Some(path.clone());
                        doc.original = Some(raw);
                        doc.history.mark_saved();
                        self.notice = None;
                        match self.pending.take() {
                            Some(Pending::Close(i)) => self.close_tab(i),
                            Some(Pending::Quit) => return self.update(Quit),
                            None => {}
                        }
                        if created
                            && let Some(dir) = path.parent()
                            && self.tree.contains_key(dir)
                        {
                            return self.list(dir.to_owned(), false);
                        }
                    }
                }
            }
            CloseActive => return self.update(Close(self.active)),
            Close(i) => {
                if let Some(doc) = self.tabs.get(i) {
                    if doc.history.dirty() {
                        self.active = i;
                        self.pending = Some(Pending::Close(i))
                    } else {
                        self.close_tab(i)
                    }
                }
            }
            Quit => {
                if let Some(i) = self.tabs.iter().position(|d| d.history.dirty()) {
                    self.active = i;
                    self.pending = Some(Pending::Quit);
                } else {
                    return self.quit();
                }
            }
            Discard => match self.pending.take() {
                Some(Pending::Close(i)) => self.close_tab(i),
                Some(Pending::Quit) => {
                    self.close_tab(self.active);
                    return self.update(Quit);
                }
                None => {}
            },
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn send(app: &mut App, msg: Msg) {
        drop(app.update(msg))
    }
    #[test]
    fn chat_drafts_are_private_to_each_conversation() {
        use crate::chat::Command;
        let mut app = App::new(Session::default());
        send(&mut app, Command::Toggle.into());
        send(&mut app, Command::Input("one".into()).into());
        send(&mut app, Command::New.into());
        assert_eq!(app.chat.active, 1);
        assert!(app.chat.threads[1].draft.is_empty());
        send(&mut app, Command::Select(0).into());
        assert_eq!(app.chat.threads[app.chat.active].draft, "one");
    }
    #[test]
    fn attaching_code_requires_explicit_selection() {
        use crate::chat::Command;
        let mut app = App::new(Session::default());
        send(&mut app, Msg::New);
        send(&mut app, Msg::Edit(Action::Edit(TextEdit::Insert('я'))));
        send(&mut app, Command::Toggle.into());
        send(&mut app, Command::Attach.into());
        assert!(app.chat.threads[0].attached.is_none());
        send(&mut app, Msg::Edit(Action::SelectAll));
        assert!(app.chat.threads[0].attached.is_none());
        send(&mut app, Command::Attach.into());
        assert_eq!(app.chat.threads[0].attached.as_deref(), Some("я"));
        send(&mut app, Command::Attach.into());
        assert!(app.chat.threads[0].attached.is_none());
    }
    #[test]
    fn cancel_exit_retains_every_edit() {
        let mut app = App::new(Session::default());
        for c in ['a', 'б'] {
            send(&mut app, Msg::New);
            send(&mut app, Msg::Edit(Action::Edit(TextEdit::Insert(c))));
        }
        send(&mut app, Msg::Quit);
        assert!(matches!(app.pending, Some(Pending::Quit)));
        send(&mut app, Msg::Cancel);
        assert_eq!(app.tabs.len(), 2);
        assert_eq!(app.tabs[1].encoded(), "б");
        send(&mut app, Msg::Quit);
        send(&mut app, Msg::Discard);
        assert_eq!(app.tabs.len(), 1);
        assert!(app.pending.is_some());
        send(&mut app, Msg::Saved(Err(FileError::Conflict)));
        assert!(app.tabs[0].history.dirty());
        assert!(app.pending.is_some());
    }
    #[test]
    fn stale_search_results_cannot_overwrite_the_current_query() {
        let mut app = App::new(Session::default());
        let old = app.job;
        app.stop_search();
        send(
            &mut app,
            Msg::Results(
                old,
                vec![Hit {
                    path: "file".into(),
                    line: 0,
                    snippet: "old".into(),
                }],
            ),
        );
        assert!(app.results.is_empty());
    }
    #[test]
    fn reopening_a_document_respects_unsaved_changes() {
        let mut app = App::new(Session::default());
        let loaded = |s: &str| Msg::Loaded(Ok(("main.rs".into(), s.into(), None)));
        send(&mut app, loaded("a"));
        send(&mut app, loaded("b"));
        assert_eq!(app.tabs[0].encoded(), "b");
        send(&mut app, Msg::Edit(Action::Edit(TextEdit::Insert('x'))));
        send(&mut app, loaded("c"));
        assert_eq!(app.tabs.len(), 1);
        assert_eq!(app.tabs[0].encoded(), "xb");
    }
}
