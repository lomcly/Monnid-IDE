// Keep all JSON-RPC I/O off the window thread. Rust-analyzer negotiates UTF-8,
// the same byte offsets used by iced's text editor.
use crate::{
    language::{Language, byte},
    ui::syntax::Kind,
};
use iced::widget::text_editor::Position;
use serde_json::{Value as V, json};
use std::{
    collections::BTreeMap,
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    process::Stdio,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct Issue {
    pub line: usize,
    pub start: usize,
    pub end: usize,
    pub severity: u64,
    pub message: String,
    pub code: String,
}
#[derive(Clone, Debug)]
pub struct Choice {
    pub label: String,
    pub detail: String,
    pub insert: String,
    pub kind: u64,
    pub start: usize,
    pub end: usize,
}
pub type Tokens = BTreeMap<usize, Vec<(std::ops::Range<usize>, Kind)>>;
#[derive(Clone, Debug)]
pub enum ResultSet {
    Starting,
    Ready,
    Offline,
    Issues(Arc<Vec<Issue>>),
    Colors(Arc<Tokens>),
    Choices(Vec<Choice>),
}
#[derive(Debug, Clone)]
pub struct Reply(pub u64, pub ResultSet);
pub struct Buffer {
    pub id: u64,
    pub uri: String,
    pub text: monnid_editor::Rope,
    pub cursor: Option<Position>,
    pub siblings: Vec<(String, monnid_editor::Rope)>,
}
struct Snapshot {
    pub id: u64,
    pub uri: String,
    pub text: String,
    pub cursor: Option<Position>,
}
enum Event {
    Buffer(Buffer),
    Packet(V),
    Stop,
}
pub struct Client {
    pub root: PathBuf,
    pub language: Language,
    tx: mpsc::Sender<Event>,
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.tx.send(Event::Stop);
    }
}
impl Client {
    pub fn start(
        root: PathBuf,
        language: Language,
        initial: u64,
    ) -> (Self, async_channel::Receiver<Reply>) {
        let (tx, rx) = mpsc::channel();
        let (out, stream) = async_channel::unbounded();
        let client = Self {
            root: root.clone(),
            language,
            tx: tx.clone(),
        };
        thread::spawn(move || {
            if let Err(e) = run(root, language, tx, rx, &out) {
                tracing::warn!("rust-analyzer: {e}");
                let _ = out.send_blocking(Reply(initial, ResultSet::Offline));
            }
        });
        (client, stream)
    }
    pub fn sync(&self, s: Buffer) {
        let _ = self.tx.send(Event::Buffer(s));
    }
}
fn send(w: &mut impl Write, v: V) -> io::Result<()> {
    let data = serde_json::to_vec(&v)?;
    write!(w, "Content-Length: {}\r\n\r\n", data.len())?;
    w.write_all(&data)?;
    w.flush()
}
fn read(r: &mut impl BufRead) -> io::Result<V> {
    let mut len = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':')
            && k.eq_ignore_ascii_case("Content-Length")
        {
            len = v.trim().parse::<usize>().ok();
        }
    }
    let mut data = vec![
        0;
        len.filter(|n| *n <= 64 * 1024 * 1024)
            .ok_or(io::ErrorKind::InvalidData)?
    ];
    r.read_exact(&mut data)?;
    Ok(serde_json::from_slice(&data)?)
}
struct Server(std::process::Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn run(
    root: PathBuf,
    language: Language,
    tx: mpsc::Sender<Event>,
    rx: mpsc::Receiver<Event>,
    out: &async_channel::Sender<Reply>,
) -> io::Result<()> {
    let mut server = Server(
        language
            .command()
            .current_dir(&root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let mut w = server.0.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let mut r = BufReader::new(server.0.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?);
    thread::spawn(move || {
        while let Ok(v) = read(&mut r) {
            if tx.send(Event::Packet(v)).is_err() {
                return;
            }
        }
        let _ = tx.send(Event::Packet(V::Null));
    });
    let uri = url::Url::from_directory_path(root).map_err(|_| io::ErrorKind::InvalidInput)?;
    send(
        &mut w,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "processId":std::process::id(),"rootUri":uri.as_str(),
        "capabilities":{"experimental":{"serverStatusNotification":true},"general":{"positionEncodings":["utf-8","utf-16"]},"textDocument":{"publishDiagnostics":{"versionSupport":true},"diagnostic":{},"completion":{},"semanticTokens":{"requests":{"full":true},"tokenTypes":["variable","function","property","method","struct","type","enum","parameter","namespace","macro","keyword","number","string","comment","interface","typeParameter","enumMember"],"tokenModifiers":[],"formats":["relative"]}}},
        "initializationOptions":language.options()
        }}),
    )?;
    let mut legend = vec![];
    let mut initialized = false;
    let mut utf8 = false;
    let mut pull = false;
    let mut current: Option<Snapshot> = None;
    let mut pending: Option<Buffer> = None;
    let mut opened: BTreeMap<String, String> = BTreeMap::new();
    let mut version = 0u64;
    let mut due = None;
    let mut ready = false;
    let mut batch = 0;
    let mut retry = 0;
    loop {
        let timeout = due.map_or(Duration::from_secs(60), |t: Instant| {
            t.saturating_duration_since(Instant::now())
        });
        let event = match rx.recv_timeout(timeout) {
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if due.take().is_none() || !initialized {
                    continue;
                }
                if let Some(buffer) = pending.take() {
                    let mut inputs = buffer.siblings;
                    inputs.push((buffer.uri.clone(), buffer.text));
                    let mut next = BTreeMap::new();
                    for (uri, rope) in inputs {
                        let text = rope.to_string();
                        match opened.remove(&uri) {
                            None => send(
                                &mut w,
                                json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"version":buffer.id,"languageId":language.id(),"text":text}}}),
                            )?,
                            Some(previous) if previous != text || uri == buffer.uri => send(
                                &mut w,
                                json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":buffer.id},"contentChanges":[{"text":text}]}}),
                            )?,
                            _ => {}
                        }
                        next.insert(uri, text);
                    }
                    for uri in opened.keys() {
                        send(
                            &mut w,
                            json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}),
                        )?;
                    }
                    opened = next;
                    current = Some(Snapshot {
                        id: buffer.id,
                        text: opened[&buffer.uri].clone(),
                        uri: buffer.uri,
                        cursor: buffer.cursor,
                    });
                }
                let Some(s) = current.as_ref() else { continue };
                let active = &s.uri;
                version = s.id;
                batch += 10;
                let _ = out.send_blocking(Reply(
                    version,
                    if ready {
                        ResultSet::Ready
                    } else {
                        ResultSet::Starting
                    },
                ));
                for (n, method) in ["completion", "semanticTokens/full", "diagnostic"]
                    .iter()
                    .enumerate()
                {
                    if (n == 1 && legend.is_empty()) || (n == 2 && !pull) {
                        continue;
                    }
                    let mut params = json!({"textDocument":{"uri":active}});
                    if n == 0 {
                        let Some(pos) = s.cursor else { continue };
                        let col = if utf8 {
                            pos.column
                        } else {
                            s.text
                                .split('\n')
                                .nth(pos.line)
                                .and_then(|l| l.get(..pos.column))
                                .map_or(0, |s| s.encode_utf16().count())
                        };
                        params["position"] = json!({"line":pos.line,"character":col});
                    }
                    send(
                        &mut w,
                        json!({"jsonrpc":"2.0","id":batch+n as u64,"method":format!("textDocument/{method}"),"params":params}),
                    )?;
                }
                continue;
            }
            Err(_) => break,
            Ok(e) => e,
        };
        match event {
            Event::Stop => break,
            Event::Buffer(s) => {
                pending = Some(s);
                retry = 0;
                due = Some(Instant::now() + Duration::from_millis(85));
            }
            Event::Packet(v) => {
                if v.is_null() {
                    return Err(io::ErrorKind::BrokenPipe.into());
                }
                if let Some(method) = v["method"].as_str() {
                    if method == "textDocument/publishDiagnostics"
                        && !pull
                        && let Some(s) = current.as_ref()
                        && s.id == version
                        && v["params"]["uri"] == s.uri
                        && v["params"]["version"]
                            .as_u64()
                            .is_none_or(|id| id == version)
                    {
                        let rows = issues(&v["params"]["diagnostics"], &s.text, utf8);
                        let _ =
                            out.send_blocking(Reply(version, ResultSet::Issues(Arc::new(rows))));
                    }
                    if method == "experimental/serverStatus" {
                        ready = v["params"]["quiescent"] == true;
                        if ready {
                            due = Some(Instant::now());
                        }
                    }
                    if !v["id"].is_null() {
                        send(&mut w, json!({"jsonrpc":"2.0","id":v["id"],"result":null}))?;
                    }
                    continue;
                }
                let id = v["id"].as_u64().unwrap_or(0);
                let data = &v["result"];
                if id == 1 {
                    let caps = &data["capabilities"];
                    if !caps.is_object() {
                        return Err(io::Error::other("server initialization failed"));
                    }
                    initialized = true;
                    utf8 = caps["positionEncoding"] == "utf-8";
                    ready = language != Language::Rust;
                    pull = caps["diagnosticProvider"].is_object();
                    legend = caps["semanticTokensProvider"]["legend"]["tokenTypes"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default();
                    send(
                        &mut w,
                        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
                    )?;
                    due = Some(Instant::now());
                    continue;
                }
                let Some(s) = current
                    .as_ref()
                    .filter(|s| s.id == version && (batch..batch + 3).contains(&id))
                else {
                    continue;
                };
                if !v["error"].is_null() {
                    if retry < 4 {
                        retry += 1;
                        due = Some(Instant::now() + Duration::from_millis(240))
                    }
                    continue;
                }
                let result = match id - batch {
                    0 => ResultSet::Choices(choices(data, s, utf8)),
                    1 => ResultSet::Colors(Arc::new(colors(data, &legend, &s.text, utf8))),
                    _ => ResultSet::Issues(Arc::new(issues(&data["items"], &s.text, utf8))),
                };
                if out.send_blocking(Reply(version, result)).is_err() {
                    break;
                }
            }
        }
    }
    Ok(())
}
fn num(v: &V) -> usize {
    v.as_u64().unwrap_or_default() as usize
}
fn string(v: &V) -> String {
    v.as_str().unwrap_or_default().to_owned()
}
fn issues(v: &V, text: &str, utf8: bool) -> Vec<Issue> {
    let lines: Vec<_> = text.split('\n').collect();
    let mut rows = Vec::new();
    for d in v.as_array().into_iter().flatten() {
        let r = &d["range"];
        let line = num(&r["start"]["line"]);
        let Some(source) = lines.get(line) else {
            continue;
        };
        let Some(start) = byte(source, num(&r["start"]["character"]), utf8) else {
            continue;
        };
        let end = if num(&r["end"]["line"]) == line {
            byte(source, num(&r["end"]["character"]), utf8).unwrap_or(source.len())
        } else {
            usize::MAX
        };
        rows.push(Issue {
            line,
            start,
            end,
            severity: d["severity"].as_u64().unwrap_or(1),
            message: string(&d["message"]).replace('\n', " · "),
            code: if d["code"].is_number() {
                d["code"].to_string()
            } else {
                string(&d["code"])
            },
        });
    }
    rows.sort_by_key(|d| (d.line, d.start, d.severity));
    rows
}
fn colors(v: &V, legend: &[V], text: &str, utf8: bool) -> Tokens {
    let lines: Vec<_> = text.split('\n').collect();
    let mut map = Tokens::new();
    let (mut line, mut offset) = (0, 0);
    if let Some(data) = v["data"].as_array() {
        for a in data.as_chunks::<5>().0 {
            line += num(&a[0]);
            if num(&a[0]) != 0 {
                offset = 0
            }
            offset += num(&a[1]);
            let kind = match legend
                .get(num(&a[3]))
                .and_then(V::as_str)
                .unwrap_or_default()
            {
                "method" | "function" => Kind::Function,
                "property" => Kind::Field,
                "variable" | "selfKeyword" => Kind::Variable,
                "parameter" | "constParameter" => Kind::Parameter,
                "macro" | "procMacro" | "derive" | "attribute" | "enumMember" | "const"
                | "static" | "lifetime" | "formatSpecifier" => Kind::Special,
                "struct" | "type" | "typeAlias" | "enum" | "interface" | "builtinType"
                | "selfTypeKeyword" | "typeParameter" | "union" => Kind::Type,
                "namespace" => Kind::Namespace,
                "keyword" | "boolean" => Kind::Keyword,
                "number" => Kind::Number,
                _ => continue,
            };
            if let Some(source) = lines.get(line)
                && let Some(start) = byte(source, offset, utf8)
                && let Some(end) = byte(source, offset + num(&a[2]), utf8)
            {
                map.entry(line).or_default().push((start..end, kind));
            }
        }
    }
    map
}
pub fn prefix(line: &str, col: usize) -> &str {
    line.get(..col)
        .unwrap_or_default()
        .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default()
}
pub fn word_end(line: &str, col: usize) -> usize {
    col + line
        .get(col..)
        .unwrap_or_default()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .map(char::len_utf8)
        .sum::<usize>()
}
fn choices(v: &V, s: &Snapshot, utf8: bool) -> Vec<Choice> {
    let Some(pos) = s.cursor else { return vec![] };
    let Some(line) = s.text.split('\n').nth(pos.line) else {
        return vec![];
    };
    let pre = prefix(line, pos.column).to_lowercase();
    let mut found = vec![];
    for item in v["items"]
        .as_array()
        .or_else(|| v.as_array())
        .into_iter()
        .flatten()
    {
        if item["additionalTextEdits"]
            .as_array()
            .is_some_and(|v| !v.is_empty())
            || item["insertTextFormat"] == 2
        {
            continue;
        }
        let label = string(&item["label"]);
        let key = item["filterText"].as_str().unwrap_or(&label).to_lowercase();
        if !key.contains(&pre) {
            continue;
        }
        let edit = &item["textEdit"];
        let range = &edit["range"];
        let (start, end) = if range.is_object() {
            if num(&range["start"]["line"]) != pos.line || num(&range["end"]["line"]) != pos.line {
                continue;
            }
            let Some(start) = byte(line, num(&range["start"]["character"]), utf8) else {
                continue;
            };
            let Some(end) = byte(line, num(&range["end"]["character"]), utf8) else {
                continue;
            };
            (start, end)
        } else {
            (pos.column - prefix(line, pos.column).len(), pos.column)
        };
        if start > pos.column || end < pos.column || line.get(start..end).is_none() {
            continue;
        }
        let end = if end == pos.column {
            word_end(line, end)
        } else {
            end
        };
        let insert = edit["newText"]
            .as_str()
            .or_else(|| item["insertText"].as_str())
            .unwrap_or(&label)
            .to_owned();
        let kind = item["kind"].as_u64().unwrap_or_default();
        let rank = (
            !key.starts_with(&pre),
            !matches!(kind, 5 | 6 | 10),
            string(&item["sortText"]),
            label.len(),
        );
        found.push((
            rank,
            Choice {
                label,
                detail: string(&item["detail"]),
                insert,
                kind,
                start,
                end,
            },
        ));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found.into_iter().take(80).map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf16_after_non_bmp_and_cyrillic() {
        let text = "я🌐.имя";
        assert_eq!(byte(text, 2, false), None);
        assert_eq!(byte(text, 4, false), Some("я🌐.".len()));
        let ranges = json!([{"range":{"start":{"line":0,"character":4},"end":{"line":0,"character":7}},"severity":1,"code":2322,"message":"type"}]);
        let rows = issues(&ranges, text, false);
        assert_eq!(&text[rows[0].start..rows[0].end], "имя");
        assert_eq!(rows[0].code, "2322");
    }
    #[test]
    fn completion_replaces_the_existing_member() {
        let s = Snapshot {
            id: 3,
            uri: "file:///test.rs".into(),
            text: "project.files;".into(),
            cursor: Some(Position { line: 0, column: 8 }),
        };
        let v = json!({"items":[{"label":"name","kind":5,"textEdit":{"newText":"name","range":{"start":{"line":0,"character":8},"end":{"line":0,"character":8}}}}]});
        let found = choices(&v, &s, true);
        assert_eq!(&s.text[found[0].start..found[0].end], "files");
    }
    #[test]
    fn semantic_token_offsets_reset_at_each_line() {
        let data = json!({"data":[0,2,2,0,0,0,3,3,1,0,1,1,3,0,0]});
        let t = colors(
            &data,
            &[json!("method"), json!("property")],
            "  fn abc\n run",
            true,
        );
        assert_eq!(t[&0][1], (5..8, Kind::Field));
        assert_eq!(t[&1][0], (1..4, Kind::Function));
    }
    #[test]
    fn framing_counts_bytes_and_rejects_truncated_packets() -> io::Result<()> {
        let v = json!({"id":5,"message":"Пример • Rust"});
        let mut buf = vec![];
        send(&mut buf, v.clone())?;
        assert_eq!(read(&mut &buf[..])?, v);
        buf.pop();
        assert!(read(&mut &buf[..]).is_err());
        Ok(())
    }
}
