// An optional local AI for conversation (add-local-ai).
//
// Cyore's own brains choose among 59 command kinds: fast, tiny, offline, but they cannot talk.
// When a local Ollama server is running (https://ollama.com), Cyore can hand it what its own
// model cannot answer, and keep a short conversation so follow-ups work ("now the same for src").
//
// Safety does not change:
//   - Only a server on this machine (127.0.0.1, localhost, ::1) is ever contacted, so nothing
//     the user types leaves the computer.
//   - A command in the AI's reply is only a *proposal*: the agent puts it through the same
//     `safety::check` (allowlist, blocklist, argument rules, no shell) and asks for `y`.
//
// The client is plain HTTP/1.1 over `std::net::TcpStream` (no HTTP library), with JSON through
// the `serde_json` Cyore already uses for Shodan answers.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Where Ollama listens by default.
pub const DEFAULT_HOST: &str = "127.0.0.1:11434";
/// How many earlier exchanges (a request and its answer) the AI sees.
const HISTORY: usize = 6;
/// Connecting to a local server is instant or refused; answering can take a while on a CPU.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(180);
/// Never keep more than this of an answer.
const MAX_RESPONSE: u64 = 4 * 1024 * 1024;

/// Is `host` (`name:port`) on this machine? Only such hosts may be contacted.
pub fn is_local(host: &str) -> bool {
    let name = host
        .rsplit_once(':')
        .map_or(host, |(name, _)| name)
        .trim_start_matches('[')
        .trim_end_matches(']');
    matches!(name, "127.0.0.1" | "localhost" | "::1")
}

/// One HTTP/1.1 request to a local server; the response body if the status is 200.
pub fn http(host: &str, method: &str, path: &str, body: Option<&str>) -> Result<String, String> {
    if !is_local(host) {
        return Err(format!(
            "{host} is not on this machine; Cyore only talks to a local AI"
        ));
    }
    let address = host
        .to_socket_addrs()
        .map_err(|e| format!("bad address {host}: {e}"))?
        .next()
        .ok_or_else(|| format!("no address for {host}"))?;
    let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)
        .map_err(|_| "no local AI is running (Ollama was not found)".to_string())?;
    stream
        .set_read_timeout(Some(ANSWER_TIMEOUT))
        .and_then(|_| stream.set_write_timeout(Some(ANSWER_TIMEOUT)))
        .map_err(|e| e.to_string())?;
    let body = body.unwrap_or("");
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|e| format!("could not send to the local AI: {e}"))?;
    let mut raw = Vec::new();
    stream
        .take(MAX_RESPONSE)
        .read_to_end(&mut raw)
        .map_err(|e| format!("no answer from the local AI: {e}"))?;
    parse_response(&raw)
}

/// Split an HTTP response into status and body (decoding `Transfer-Encoding: chunked`).
fn parse_response(raw: &[u8]) -> Result<String, String> {
    let text = String::from_utf8_lossy(raw);
    let (head, body) = text
        .split_once("\r\n\r\n")
        .ok_or("the local AI sent an incomplete answer")?;
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or("the local AI sent no status")?;
    let chunked = head
        .lines()
        .any(|l| l.to_ascii_lowercase().replace(' ', "") == "transfer-encoding:chunked");
    let body = if chunked {
        dechunk(body)
    } else {
        body.to_string()
    };
    if status == 200 {
        Ok(body)
    } else {
        Err(format!(
            "the local AI answered HTTP {status}: {}",
            body.lines().next().unwrap_or("")
        ))
    }
}

/// Decode a chunked body: `<hex size>\r\n<data>\r\n` … `0\r\n\r\n`.
fn dechunk(mut body: &str) -> String {
    let mut out = String::new();
    while let Some((size, rest)) = body.split_once("\r\n") {
        let Ok(size) = usize::from_str_radix(size.trim(), 16) else {
            break;
        };
        if size == 0 || rest.len() < size {
            break;
        }
        out.push_str(&rest[..size]);
        body = rest[size..].trim_start_matches("\r\n");
    }
    out
}

/// What the AI said: a command to propose (if it wrote one) and its words.
#[derive(Debug, PartialEq)]
pub struct Reply {
    pub command: Option<String>,
    pub text: String,
}

/// Read a reply: the first line of the first ``` block is the command; the rest is the answer.
pub fn parse_reply(reply: &str) -> Reply {
    let mut command = None;
    let mut text = Vec::new();
    let mut in_block = false;
    for line in reply.lines() {
        if line.trim_start().starts_with("```") {
            in_block = !in_block;
            continue;
        }
        if in_block {
            let line = line.trim().trim_start_matches("$ ");
            if command.is_none() && !line.is_empty() && !line.starts_with('#') {
                command = Some(line.to_string());
            }
        } else if !line.trim().is_empty() {
            text.push(line.trim());
        }
    }
    Reply {
        command,
        text: text.join("\n"),
    }
}

/// The local AI, with the conversation so far.
pub struct LocalAi {
    pub host: String,
    /// The model to use; `None` = the first installed one (a "coder" model preferred).
    pub model: Option<String>,
    /// The model found on first use.
    chosen: RefCell<Option<String>>,
    /// Earlier exchanges, oldest first: (role, content).
    history: RefCell<Vec<(String, String)>>,
}

impl LocalAi {
    pub fn new(host: String, model: Option<String>) -> Self {
        LocalAi {
            host,
            model,
            chosen: RefCell::new(None),
            history: RefCell::new(Vec::new()),
        }
    }

    /// The model to talk to: the configured one, or one that is installed.
    pub fn model(&self) -> Result<String, String> {
        if let Some(model) = &self.model {
            return Ok(model.clone());
        }
        if let Some(model) = self.chosen.borrow().clone() {
            return Ok(model);
        }
        let tags = http(&self.host, "GET", "/api/tags", None)?;
        let value: serde_json::Value =
            serde_json::from_str(&tags).map_err(|_| "the local AI sent no model list")?;
        let names: Vec<String> = value["models"]
            .as_array()
            .map(|models| {
                models
                    .iter()
                    .filter_map(|m| m["name"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let model = names
            .iter()
            .find(|n| n.contains("coder"))
            .or_else(|| names.first())
            .cloned()
            .ok_or("Ollama has no model yet: run `ollama pull qwen2.5-coder:3b`")?;
        *self.chosen.borrow_mut() = Some(model.clone());
        Ok(model)
    }

    /// Ask the AI about `request`, with `system` instructions and the recent conversation.
    pub fn ask(&self, system: &str, request: &str) -> Result<(String, Reply), String> {
        let model = self.model()?;
        let mut messages = vec![serde_json::json!({"role": "system", "content": system})];
        for (role, content) in self.history.borrow().iter() {
            messages.push(serde_json::json!({"role": role, "content": content}));
        }
        messages.push(serde_json::json!({"role": "user", "content": request}));
        let body = serde_json::json!({
            "model": model,
            "messages": messages,
            "stream": false,
            // The same request should get the same answer: no sampling randomness.
            "options": {"temperature": 0}
        })
        .to_string();
        let answer = http(&self.host, "POST", "/api/chat", Some(&body))?;
        let value: serde_json::Value =
            serde_json::from_str(&answer).map_err(|_| "the local AI sent an unreadable answer")?;
        let content = value["message"]["content"]
            .as_str()
            .ok_or("the local AI's answer had no text")?
            .to_string();
        let mut history = self.history.borrow_mut();
        history.push(("user".to_string(), request.to_string()));
        history.push(("assistant".to_string(), content.clone()));
        let excess = history.len().saturating_sub(HISTORY * 2);
        history.drain(..excess);
        Ok((model, parse_reply(&content)))
    }
}

/// The instructions the AI gets: where it is, what it may propose, and how to answer.
pub fn system_prompt(cwd: &str, programs: &[&str]) -> String {
    format!(
        "You are the conversational part of Cyore, a careful terminal assistant on Linux. \
         The user's current folder is {cwd}. If the user wants something done in the terminal, \
         reply with exactly one command inside a ```sh block, then one short sentence saying \
         what it does. Use only these programs: {}. Never use pipes, redirection, `&&`, `;`, \
         `$(...)`, sudo or rm: Cyore refuses them. The user confirms every command before it \
         runs. If no command is needed, answer briefly in plain text.",
        programs.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn test_only_local_hosts() {
        assert!(is_local("127.0.0.1:11434") && is_local("localhost:1") && is_local("[::1]:9"));
        assert!(!is_local("example.com:11434") && !is_local("10.0.0.2:11434"));
        assert!(
            http("example.com:11434", "GET", "/", None)
                .unwrap_err()
                .contains("not on this machine")
        );
    }

    #[test]
    fn test_parse_reply() {
        let r = parse_reply("Here you go:\n```sh\n$ du -sh src\n```\nShows how big src is.");
        assert_eq!(r.command.as_deref(), Some("du -sh src"));
        assert_eq!(r.text, "Here you go:\nShows how big src is.");
        let r = parse_reply("Hello! I can help with your terminal.");
        assert_eq!(r.command, None);
        assert_eq!(r.text, "Hello! I can help with your terminal.");
    }

    #[test]
    fn test_parse_response_and_chunks() {
        let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(parse_response(ok).unwrap(), "{}");
        let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\n{\"a\"\r\n3\r\n:1}\r\n0\r\n\r\n";
        assert_eq!(parse_response(chunked).unwrap(), "{\"a\":1}");
        let missing = b"HTTP/1.1 404 Not Found\r\n\r\nmodel not found";
        assert!(parse_response(missing).unwrap_err().contains("404"));
    }

    /// A one-request fake Ollama on 127.0.0.1: returns the request line it got.
    fn fake_ollama(body: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let host = listener.local_addr().unwrap().to_string();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            // Read the headers and the body (Content-Length) so the client is not cut off.
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                if line == "\r\n" {
                    break;
                }
            }
            let mut skip = vec![0u8; length];
            reader.read_exact(&mut skip).unwrap();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
            first
        });
        (host, handle)
    }

    #[test]
    fn test_ask_with_a_fake_server() {
        let (host, server) = fake_ollama(
            r#"{"message":{"role":"assistant","content":"```sh\nls -la src\n```\nLists src."}}"#,
        );
        let ai = LocalAi::new(host, Some("test-model".into()));
        let (model, reply) = ai.ask("system", "show src").unwrap();
        assert_eq!(model, "test-model");
        assert_eq!(reply.command.as_deref(), Some("ls -la src"));
        assert!(server.join().unwrap().starts_with("POST /api/chat"));
        // The exchange is remembered for follow-ups.
        assert_eq!(ai.history.borrow().len(), 2);
    }

    #[test]
    fn test_model_choice() {
        let (host, server) =
            fake_ollama(r#"{"models":[{"name":"llama3:8b"},{"name":"qwen2.5-coder:3b"}]}"#);
        let ai = LocalAi::new(host, None);
        assert_eq!(ai.model().unwrap(), "qwen2.5-coder:3b");
        assert!(server.join().unwrap().starts_with("GET /api/tags"));
    }

    #[test]
    fn test_no_server() {
        // A port nothing listens on: bind one, note it, close it.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let err = http(&format!("127.0.0.1:{port}"), "GET", "/api/tags", None).unwrap_err();
        assert!(err.contains("no local AI"), "{err}");
    }
}
