//! Data-only provider manifests. No scripts, project discovery or filesystem tools.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub name: String,
    pub endpoint: String,
    pub model: String,
    #[serde(default)]
    pub key_env: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Turn {
    pub role: &'static str,
    pub content: String,
}
#[derive(Clone, Debug)]
pub enum Event {
    Delta(String),
    Done,
    Failed(String),
}
impl Provider {
    pub fn parse(raw: &str) -> Option<Self> {
        let p: Self = serde_json::from_str(raw).ok()?;
        let url = url::Url::parse(&p.endpoint).ok()?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if !(url.scheme() == "https" || local && url.scheme() == "http")
            || url.cannot_be_a_base()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || p.model.trim().is_empty()
            || p.name.trim().is_empty()
            || p.name.len() > 48
            || p.endpoint.len() > 512
            || p.key_env.as_ref().is_some_and(|k| {
                !k.starts_with("MONNID_CHAT_KEY_")
                    || !k
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            })
        {
            return None;
        }
        Some(p)
    }
}
pub fn providers(dir: Option<&Path>) -> Vec<Provider> {
    let mut profiles: Vec<_> = [
        include_str!("../extensions/ollama.json"),
        include_str!("../extensions/llama.json"),
        include_str!("../extensions/lm-studio.json"),
    ]
    .into_iter()
    .filter_map(Provider::parse)
    .collect();
    if let Some(dir) = dir
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        let mut paths: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json") && p.is_file())
            .take(32)
            .collect();
        paths.sort();
        for path in paths {
            if let Ok(meta) = path.metadata()
                && meta.len() <= 8192
                && let Ok(data) = std::fs::read_to_string(path)
                && let Some(p) = Provider::parse(&data)
            {
                profiles.push(p)
            }
        }
    }
    profiles
}
pub fn start(
    provider: Provider,
    turns: Vec<Turn>,
) -> (Arc<AtomicBool>, async_channel::Receiver<Event>) {
    let (tx, rx) = async_channel::bounded(64);
    let stop = Arc::new(AtomicBool::new(false));
    let cancelled = stop.clone();
    std::thread::spawn(move || {
        let result = request(&provider, turns, &tx, &cancelled);
        let _ = tx.send_blocking(match result {
            Ok(()) => Event::Done,
            Err(msg) => Event::Failed(msg),
        });
    });
    (stop, rx)
}
fn request(
    provider: &Provider,
    turns: Vec<Turn>,
    tx: &async_channel::Sender<Event>,
    cancelled: &AtomicBool,
) -> Result<(), String> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(8))
        .timeout(Duration::from_secs(150))
        .build();
    let mut req = agent
        .post(&provider.endpoint)
        .set("Content-Type", "application/json")
        .set("Accept", "text/event-stream");
    if let Some(key) = &provider.key_env {
        let secret = std::env::var(key).map_err(|_| format!("Missing {key}"))?;
        if secret.trim().is_empty() || secret.chars().any(char::is_control) {
            return Err("Invalid API key".into());
        }
        req = req.set("Authorization", &format!("Bearer {secret}"));
    }
    let body = json!({"model":provider.model,"messages":turns,"stream":true,"max_tokens":1024});
    let res = req.send_string(&body.to_string()).map_err(|e| match e {
        ureq::Error::Status(n, _) => format!("HTTP {n}"),
        _ => "Connection failed".to_owned(),
    })?;
    if !(200..300).contains(&res.status()) {
        return Err(format!("HTTP {}", res.status()));
    }
    let stream = res
        .header("Content-Type")
        .unwrap_or("")
        .contains("text/event-stream");
    decode(
        BufReader::new(res.into_reader().take(4 * 1024 * 1024)),
        stream,
        tx,
        cancelled,
    )
}
fn decode(
    mut input: impl BufRead,
    stream: bool,
    tx: &async_channel::Sender<Event>,
    stop: &AtomicBool,
) -> Result<(), String> {
    let mut any = false;
    let mut data = String::new();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        data.clear();
        let got = if stream {
            input.read_line(&mut data)
        } else {
            input.read_to_string(&mut data)
        }
        .map_err(|_| "Read failed")?;
        if got == 0 {
            break;
        }
        let line = if stream {
            let Some(s) = data.strip_prefix("data:") else {
                continue;
            };
            s.trim()
        } else {
            data.trim()
        };
        if line == "[DONE]" {
            break;
        }
        let v: Value = serde_json::from_str(line).map_err(|_| "Invalid response")?;
        if v.get("error").is_some() {
            return Err("Provider error".into());
        }
        let item = &v["choices"][0];
        if let Some(text) = item["delta"]["content"]
            .as_str()
            .or_else(|| item["message"]["content"].as_str())
            && !text.is_empty()
        {
            any = true;
            tx.send_blocking(Event::Delta(text.to_owned()))
                .map_err(|_| "Cancelled")?;
        }
        if !stream {
            break;
        }
    }
    if any {
        Ok(())
    } else {
        Err("Empty response".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_insecure_or_secret_bearing_profiles() {
        for url in [
            "http://example.org/chat",
            "https://me:password@example.org",
            "https://example.org/?key=abc",
        ] {
            assert!(
                Provider::parse(&json!({"name":"test","endpoint":url,"model":"test"}).to_string())
                    .is_none()
            )
        }
        assert_eq!(providers(None).len(), 3);
        assert!(
            Provider::parse(
                r#"{"name":"X","model":"x","endpoint":"https://example.org","key_env":"GH_TOKEN"}"#
            )
            .is_none()
        );
    }
    #[test]
    fn streaming_unicode_and_cancellation() {
        let (tx, rx) = async_channel::unbounded();
        let data = ": comment\ndata: {\"choices\":[{\"delta\":{\"content\":\"Привет 🌐\"}}]}\n\ndata: [DONE]\n";
        assert!(decode(data.as_bytes(), true, &tx, &AtomicBool::new(false)).is_ok());
        assert!(matches!(rx.try_recv(),Ok(Event::Delta(s)) if s=="Привет 🌐"));
        assert!(decode(data.as_bytes(), true, &tx, &AtomicBool::new(true)).is_ok());
        assert!(rx.is_empty());
    }
    #[test]
    fn ordinary_and_invalid_responses() {
        let (tx, rx) = async_channel::unbounded();
        let stop = AtomicBool::new(false);
        assert!(
            decode(
                br#"{"choices":[{"message":{"content":"hi"}}]}"#.as_slice(),
                false,
                &tx,
                &stop
            )
            .is_ok()
        );
        assert!(matches!(rx.try_recv(),Ok(Event::Delta(s)) if s=="hi"));
        assert!(decode(b"{}".as_slice(), false, &tx, &stop).is_err());
    }
}

#[cfg(test)]
mod transport {
    use super::*;
    use std::io::Write;
    #[test]
    fn sends_only_selected_conversation_to_loopback() -> std::io::Result<()> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let endpoint = format!("http://{}/v1/chat/completions", listener.local_addr()?);
        let worker = std::thread::spawn(move || -> std::io::Result<()> {
            let (mut client, _) = listener.accept()?;
            client.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&client);
            let mut len = 0;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
                    break;
                }
                if let Some(s) = line.to_lowercase().strip_prefix("content-length:") {
                    len = s.trim().parse::<usize>().unwrap_or_default()
                }
            }
            let mut payload = vec![0; len];
            reader.read_exact(&mut payload)?;
            let parsed: Value = serde_json::from_slice(&payload)?;
            assert_eq!(
                parsed["messages"],
                json!([{"role":"user","content":"Привет"}])
            );
            let reply =
                "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\ndata: [DONE]\n\n";
            write!(
                client,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )?;
            Ok(())
        });
        let p = Provider {
            name: "loopback".into(),
            endpoint,
            model: "demo".into(),
            key_env: None,
        };
        let (_stop, rx) = start(
            p,
            vec![Turn {
                role: "user",
                content: "Привет".into(),
            }],
        );
        assert!(matches!(rx.recv_blocking(),Ok(Event::Delta(s)) if s=="Hello"));
        assert!(matches!(rx.recv_blocking(), Ok(Event::Done)));
        worker
            .join()
            .map_err(|_| std::io::Error::other("server failed"))?
    }
}
