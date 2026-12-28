use async_channel::{Receiver, Sender};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::{
    io::{Read, Write},
    path::PathBuf,
    thread,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    Shell,
    Check,
    Test,
    Run,
    Git,
    Diff,
}

impl Program {
    fn command(self) -> CommandBuilder {
        let mut cmd =
            match self {
                Self::Shell => {
                    let shell = if cfg!(windows) { "COMSPEC" } else { "SHELL" };
                    CommandBuilder::new(std::env::var_os(shell).unwrap_or_else(|| {
                        if cfg!(windows) { "cmd.exe" } else { "/bin/sh" }.into()
                    }))
                }
                Self::Git | Self::Diff => {
                    let mut c = CommandBuilder::new("git");
                    c.args([
                        "--no-pager",
                        "--no-optional-locks",
                        "-c",
                        "core.fsmonitor=false",
                    ]);
                    if self == Self::Git {
                        c.args(["status", "--short", "--branch"])
                    } else {
                        c.args(["diff", "--no-ext-diff", "--no-textconv", "HEAD", "--"])
                    }
                    c
                }
                Self::Check | Self::Test | Self::Run => {
                    let mut c = CommandBuilder::new("cargo");
                    c.arg(match self {
                        Self::Check => "check",
                        Self::Test => "test",
                        _ => "run",
                    });
                    c
                }
            };
        cmd.env("TERM", "xterm-256color");
        cmd
    }
}

#[derive(Debug, Clone)]
pub enum Output {
    Data(Vec<u8>),
    Finished(u32),
    Error(String),
}

pub struct Process {
    input: Sender<Vec<u8>>,
}
impl Process {
    pub fn start(root: PathBuf, program: Program, cols: u16) -> (Self, Receiver<Output>) {
        let (tx, rx) = async_channel::bounded::<Vec<u8>>(32);
        let (out, events) = async_channel::bounded(64);
        thread::spawn(move || {
            let result = run(root, program, cols, rx, &out);
            let _ = out.send_blocking(match result {
                Ok(code) => Output::Finished(code),
                Err(e) => Output::Error(e),
            });
        });
        (Self { input: tx }, events)
    }
    pub fn send(&self, bytes: Vec<u8>) -> bool {
        self.input.try_send(bytes).is_ok()
    }
}

fn run(
    root: PathBuf,
    program: Program,
    cols: u16,
    rx: Receiver<Vec<u8>>,
    out: &Sender<Output>,
) -> Result<u32, String> {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 12,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| e.to_string())?;
    let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    let mut writer = pair.master.take_writer().map_err(|e| e.to_string())?;
    let mut cmd = program.command();
    cmd.cwd(root);
    let mut child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    drop(pair.slave);
    let mut killer = child.clone_killer();
    let close = rx.clone();
    thread::spawn(move || {
        while let Ok(input) = rx.recv_blocking() {
            if writer.write_all(&input).is_err() || writer.flush().is_err() {
                break;
            }
        }
        if rx.sender_count() == 0 {
            let _ = killer.kill();
        }
    });
    let mut buf = [0u8; 8192];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if out.send_blocking(Output::Data(buf[..n].to_vec())).is_err() {
                    let _ = child.kill();
                    break;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    close.close();
    child
        .wait()
        .map(|s| s.exit_code())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_accepts_input_and_exits() -> std::io::Result<()> {
        let (process, events) = Process::start(std::env::current_dir()?, Program::Shell, 80);
        assert!(process.send(b"echo monnid-pty-ok\rexit 0\r".to_vec()));
        let mut seen = Vec::new();
        while let Ok(output) = events.recv_blocking() {
            match output {
                Output::Data(bytes) => seen.extend(bytes),
                Output::Finished(code) => {
                    assert_eq!(code, 0);
                    assert!(String::from_utf8_lossy(&seen).contains("monnid-pty-ok"));
                    return Ok(());
                }
                Output::Error(e) => panic!("{e}"),
            }
        }
        panic!("missing exit status")
    }
}
