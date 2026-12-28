use super::*;
use iced::{
    Task,
    keyboard::{Event, Key, key::Named},
    widget::column,
};
use monnid_tools::terminal::{Output, Process, Program};
use std::num::NonZeroU16;

pub struct Console {
    pub id: u64,
    pub program: Program,
    pub process: Option<Process>,
    pub status: String,
    pub parser: vt100::Parser,
    pub cwd: String,
}

impl App {
    pub fn start_program(&mut self, program: Program) -> Task<Msg> {
        let Some(root) = self.root.clone() else {
            return self.update(Msg::Pick(true));
        };
        let cols = ((self.width - 58.) / 8.).clamp(40., 200.) as u16;
        let (process, events) = Process::start(root.clone(), program, cols);
        self.serial += 1;
        let id = self.serial;
        self.consoles.push(Console {
            id,
            program,
            process: Some(process),
            status: String::new(),
            cwd: root.display().to_string(),
            parser: vt100::Parser::new(
                NonZeroU16::new(12).unwrap_or(NonZeroU16::MIN),
                NonZeroU16::new(cols).unwrap_or(NonZeroU16::MIN),
                2000,
            ),
        });
        self.console = self.consoles.len() - 1;
        self.panel = Panel::Console;
        Task::run(events, move |event| Msg::Output(id, event))
    }

    pub fn output(&mut self, id: u64, event: Output) {
        let Some(c) = self.consoles.iter_mut().find(|c| c.id == id) else {
            return;
        };
        match event {
            Output::Data(data) => c.parser.process(&data),
            Output::Finished(code) => {
                c.process = None;
                c.status = format!("exit {code}")
            }
            Output::Error(e) => {
                c.process = None;
                c.status = e
            }
        }
    }

    pub fn input(&mut self, event: Event) {
        let Some(term) = self.consoles.get_mut(self.console) else {
            return;
        };
        let Event::KeyPressed {
            key,
            text,
            modifiers,
            physical_key,
            ..
        } = event
        else {
            return;
        };
        let screen = term.parser.screen_mut();
        if matches!(key, Key::Named(Named::PageUp | Named::PageDown)) {
            let n = screen.scrollback();
            screen.set_scrollback(if key == Key::Named(Named::PageUp) {
                n + 10
            } else {
                n.saturating_sub(10)
            });
            return;
        }
        let Some(proc) = &term.process else { return };
        let bytes = if modifiers.control() {
            let Some(c) = key.to_latin(physical_key) else {
                return;
            };
            if !c.is_ascii_alphabetic() {
                return;
            }
            vec![c as u8 & 31]
        } else {
            match key {
                Key::Named(Named::Enter) => b"\r".to_vec(),
                Key::Named(Named::Backspace) => vec![127],
                Key::Named(Named::Tab) => vec![9],
                Key::Named(Named::ArrowUp) => b"\x1b[A".to_vec(),
                Key::Named(Named::ArrowDown) => b"\x1b[B".to_vec(),
                Key::Named(Named::ArrowLeft) => b"\x1b[D".to_vec(),
                Key::Named(Named::ArrowRight) => b"\x1b[C".to_vec(),
                Key::Named(Named::Home) => b"\x1b[H".to_vec(),
                Key::Named(Named::End) => b"\x1b[F".to_vec(),
                Key::Named(Named::Delete) => b"\x1b[3~".to_vec(),
                _ => {
                    if let Some(t) = text {
                        t.as_bytes().to_vec()
                    } else {
                        return;
                    }
                }
            }
        };
        screen.set_scrollback(0);
        if !proc.send(bytes) {
            self.notice = Some(self.t("input-error"))
        }
    }
}
fn key(program: Program) -> &'static str {
    match program {
        Program::Shell => "terminal",
        Program::Run => "cargo-run",
        Program::Check => "cargo-check",
        Program::Test => "cargo-test",
        Program::Git => "git-status",
        Program::Diff => "git-diff",
    }
}
pub fn panel(a: &App) -> El<'_> {
    let p = a.colors();
    let Some(c) = a.consoles.get(a.console) else {
        return welcome::start(a);
    };
    let mut tabs = row![].spacing(6);
    for (i, term) in a.consoles.iter().enumerate() {
        tabs = tabs.push(btn(
            p,
            text(format!("{}  {}", a.t(key(term.program)), term.id)).size(13),
            Msg::ConsoleTab(i),
            i == a.console,
        ));
    }
    let header = row![
        scrollable(tabs).horizontal().width(Fill),
        tool(a, "new", "terminal", Msg::Launch(Program::Shell)),
        tool(a, "minus", "hide-terminal", Msg::Cancel),
        tool(a, "close", "end-terminal", Msg::EndTerminal)
    ]
    .spacing(6)
    .align_y(Center);
    let screen = c.parser.screen();
    let mut output = screen.contents();
    if c.process.is_some() && screen.scrollback() == 0 {
        let (y, x) = screen.cursor_position();
        let mut rows = output.split('\n').map(String::from).collect::<Vec<_>>();
        if rows.len() <= y as usize {
            rows.resize(y as usize + 1, String::new())
        }
        let line = &mut rows[y as usize];
        while line.chars().count() < x as usize {
            line.push(' ')
        }
        let offset = line
            .char_indices()
            .nth(x as usize)
            .map_or(line.len(), |(i, _)| i);
        line.insert(offset, '▏');
        output = rows.join("\n");
    }
    let terminal = container(
        text(output)
            .font(tokens::CODE)
            .size(13)
            .line_height(iced::widget::text::LineHeight::Absolute(19.into()))
            .color(p.text_primary)
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .width(Fill)
    .height(256)
    .padding(14)
    .clip(true)
    .style(move |_| surface(p.editor));
    let tools = row![
        item(p, a.t("cargo-check"), Msg::Launch(Program::Check)),
        item(p, a.t("cargo-test"), Msg::Launch(Program::Test)),
        item(p, a.t("cargo-run"), Msg::Launch(Program::Run)),
        item(p, a.t("git-status"), Msg::Launch(Program::Git)),
        item(p, a.t("git-diff"), Msg::Launch(Program::Diff))
    ]
    .wrap();
    scrollable(
        container(
            column![
                header,
                bar(p.border, false),
                small(c.cwd.clone(), p.text_secondary),
                terminal,
                small(c.status.clone(), p.accent),
                small(a.t("terminal-keys"), p.text_secondary),
                tools
            ]
            .spacing(10),
        )
        .width(Fill)
        .padding(14),
    )
    .height(Fill)
    .width(Fill)
    .into()
}
