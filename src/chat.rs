use crate::app::{App, Msg, Panel};
use iced::{Task, widget::operation};
use monnid_assistant::{Event, Provider, Turn};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Debug, Clone)]
pub enum Command {
    Toggle,
    New,
    Select(usize),
    Provider(usize),
    Model(String),
    Input(String),
    Attach,
    Send,
    Stop,
    Output(u64, Event),
    Copy(usize),
}
impl From<Command> for Msg {
    fn from(c: Command) -> Self {
        Msg::Chat(c)
    }
}
pub struct Thread {
    pub turns: Vec<Turn>,
    pub provider: usize,
    pub model: String,
    pub draft: String,
    pub attached: Option<String>,
    pub failure: Option<String>,
}
impl Thread {
    fn new(provider: usize, model: String) -> Self {
        Self {
            turns: vec![],
            provider,
            model,
            draft: String::new(),
            attached: None,
            failure: None,
        }
    }
}
#[derive(Default)]
pub struct Chat {
    pub opened: bool,
    pub providers: Vec<Provider>,
    pub threads: Vec<Thread>,
    pub active: usize,
    pub running: Option<(usize, Arc<AtomicBool>)>,
    serial: u64,
}
impl Chat {
    fn load(&mut self) {
        if !self.providers.is_empty() {
            return;
        }
        let dir = directories::ProjectDirs::from("dev", "Monnid", "Monnid")
            .map(|d| d.config_dir().join("chat"));
        self.providers = monnid_assistant::providers(dir.as_deref());
        if let Some(first) = self.providers.first() {
            self.threads.push(Thread::new(0, first.model.clone()))
        }
    }
    fn stop(&mut self) {
        if let Some((_, flag)) = self.running.take() {
            flag.store(true, Ordering::Relaxed);
            self.serial += 1
        }
    }
}
impl App {
    pub fn chat_command(&mut self, cmd: Command) -> Task<Msg> {
        use Command::*;
        let c = &mut self.chat;
        if matches!(cmd, Toggle) {
            c.load();
            self.assist.dismiss();
            self.panel = Panel::None;
            c.opened = !c.opened && !c.threads.is_empty();
            return operation::focus(if c.opened { "chat-input" } else { "editor" });
        }
        if let Output(id, event) = cmd {
            if id == c.serial
                && let Some((idx, _)) = &c.running
            {
                let t = &mut c.threads[*idx];
                match event {
                    Event::Delta(text) => {
                        if let Some(last) = t.turns.last_mut() {
                            last.content.push_str(&text)
                        }
                    }
                    Event::Done => c.running = None,
                    Event::Failed(reason) => {
                        if t.turns.last().is_some_and(|last| last.content.is_empty()) {
                            t.turns.pop();
                            if let Some(sent) = t.turns.pop() {
                                if t.draft.is_empty() {
                                    t.draft = sent.content
                                } else {
                                    t.draft = format!("{}\n{}", sent.content, t.draft)
                                }
                            }
                        }
                        t.failure = Some(reason);
                        c.running = None
                    }
                }
                if c.opened {
                    return operation::snap_to_end("chat-history");
                }
            }
            return Task::none();
        }
        let count = c.threads.len();
        let Some(t) = c.threads.get_mut(c.active) else {
            return Task::none();
        };
        match cmd {
            Input(s) => t.draft = s,
            Model(s) if t.turns.is_empty() => t.model = s,
            New => {
                let tab = Thread::new(t.provider, t.model.clone());
                c.active = c.threads.len();
                c.threads.push(tab);
                return operation::focus("chat-input");
            }
            Select(i) if i < count => {
                c.active = i;
                return operation::focus("chat-input");
            }
            Provider(i) if t.turns.is_empty() && i < c.providers.len() => {
                t.provider = i;
                t.model.clone_from(&c.providers[i].model);
                t.failure = None;
            }
            Attach => {
                if t.attached.is_some() {
                    t.attached = None
                } else if let Some(s) = self
                    .tabs
                    .get(self.active)
                    .and_then(|d| d.content.selection())
                    .filter(|s| !s.is_empty() && s.len() <= 16384)
                {
                    t.attached = Some(s);
                    t.failure = None
                } else {
                    t.failure = Some(self.locale.text("chat-no-selection", None))
                }
                return operation::focus("chat-input");
            }
            Copy(i) => {
                if let Some(turn) = t.turns.get(i) {
                    return iced::clipboard::write(turn.content.clone());
                }
            }
            Stop => c.stop(),
            Send if c.running.is_none()
                && !t.draft.trim().is_empty()
                && !t.model.trim().is_empty() =>
            {
                let mut provider = c.providers[t.provider].clone();
                provider.model = t.model.trim().to_owned();
                let mut content = t.draft.trim().to_owned();
                if let Some(s) = &t.attached {
                    content.push_str("\n\n```\n");
                    content.push_str(s);
                    content.push_str("\n```")
                }
                if content.len() > 32768 {
                    t.failure = Some(self.locale.text("chat-limit", None));
                    return Task::none();
                }
                t.failure = None;
                t.draft.clear();
                t.attached = None;
                t.turns.push(Turn {
                    role: "user",
                    content,
                });
                let mut turns: Vec<_> = t
                    .turns
                    .iter()
                    .rev()
                    .filter(|v| !v.content.is_empty())
                    .take(17)
                    .cloned()
                    .collect();
                turns.reverse();
                t.turns.push(Turn {
                    role: "assistant",
                    content: String::new(),
                });
                c.serial += 1;
                let id = c.serial;
                let (stop, rx) = monnid_assistant::start(provider, turns);
                c.running = Some((c.active, stop));
                return Task::batch([
                    Task::run(rx, move |e| Msg::Chat(Output(id, e))),
                    operation::focus("chat-input"),
                    operation::snap_to_end("chat-history"),
                ]);
            }
            _ => {}
        }
        Task::none()
    }
}
