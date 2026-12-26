// The engine: llama.cpp's `llama-server`, started as a child process when the first request needs
// the model, stopped after two idle minutes and when Cyore ends. A separate process keeps
// `cyore` small, cannot take it down, and gives all its memory back when it stops.
//
// Only this computer, and only this user, can reach it: it listens on a Unix socket inside a
// folder made for it with mode 0700 (on Windows: on 127.0.0.1, with a random key).
//
// This is not a command the model or the user chose, so it does not go through safety.rs: the
// program and every argument are fixed here.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{http, install};

/// Stop the engine after this long without a request.
const IDLE: Duration = Duration::from_secs(120);
/// Loading takes 1-2 s from a warm disk; a small ARM board with an SD card needs far longer.
const START_LIMIT: Duration = Duration::from_secs(90);
/// The longest silence accepted while the model reads or writes.
const REPLY_LIMIT: Duration = Duration::from_secs(90);

/// Low-memory settings, measured in openspec/changes/add-pretrained-brain (912 → 723 MB):
/// no second, repacked copy of the weights; a short context with an 8-bit cache; small batches.
const FLAGS: &[&str] = &[
    "-c",
    "2048",
    "-np",
    "1",
    "--no-repack",
    "-ctk",
    "q8_0",
    "-ctv",
    "q8_0",
    "-fa",
    "on",
    "-b",
    "256",
    "-ub",
    "128",
    "--cache-ram",
    "0",
    "--no-ui",
    "--offline",
];

#[derive(Clone)]
enum Address {
    #[cfg(unix)]
    Socket(PathBuf),
    #[cfg(not(unix))]
    Port(u16),
}

struct Running {
    child: Child,
    address: Address,
    key: String,
    /// Holds the socket and the engine's log.
    dir: PathBuf,
    used: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub struct Server {
    files: Option<install::Files>,
    running: Arc<Mutex<Option<Running>>>,
    /// An engine someone else started (`CYORE_LLM_SOCKET`): the scenario tests share one
    /// between hundreds of short runs of cyore.
    #[cfg(unix)]
    shared: Option<PathBuf>,
}

impl Default for Server {
    fn default() -> Self {
        Server {
            files: install::find(),
            running: Arc::default(),
            #[cfg(unix)]
            shared: std::env::var_os("CYORE_LLM_SOCKET").map(PathBuf::from),
        }
    }
}

impl Server {
    /// A server whose model is not installed.
    #[cfg(test)]
    pub fn missing() -> Self {
        Server {
            files: None,
            running: Arc::default(),
            #[cfg(unix)]
            shared: None,
        }
    }

    pub fn installed(&self) -> bool {
        #[cfg(unix)]
        if self.shared.is_some() {
            return true;
        }
        self.files.is_some()
    }

    fn lock(&self) -> MutexGuard<'_, Option<Running>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Ask for one whole answer.
    pub fn chat(&self, body: &Value) -> Result<Value, String> {
        let mut reply = Vec::new();
        self.send(body, &mut |bytes| {
            reply.extend_from_slice(bytes);
            true
        })?;
        serde_json::from_slice(&reply).map_err(|_| "the model gave no readable answer".to_string())
    }

    /// Ask for an answer piece by piece; `each` returns false to stop it.
    pub fn chat_streaming(
        &self,
        body: &Value,
        each: &mut dyn FnMut(&Value) -> bool,
    ) -> Result<(), String> {
        let mut pending = Vec::new();
        self.send(body, &mut |bytes| {
            pending.extend_from_slice(bytes);
            while let Some(end) = pending.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = pending.drain(..=end).collect();
                if let Some(event) = line.strip_prefix(b"data: ")
                    && let Ok(event) = serde_json::from_slice(event)
                    && !each(&event)
                {
                    return false;
                }
            }
            true
        })
    }

    fn send(&self, body: &Value, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), String> {
        let body = body.to_string();
        #[cfg(unix)]
        if let Some(path) = &self.shared {
            return post(&Address::Socket(path.clone()), "", &body, sink);
        }
        let mut running = self.lock();
        // Started by an earlier request, but gone since (killed when memory ran out?).
        if let Some(r) = running.as_mut()
            && !matches!(r.child.try_wait(), Ok(None))
        {
            *running = None;
        }
        if running.is_none() {
            let files = self.files.as_ref().ok_or(super::NOT_INSTALLED)?;
            *running = Some(start(files)?);
            self.stop_when_idle();
        }
        let r = running.as_mut().expect("started above");
        r.used = Instant::now();
        let result = post(&r.address, &r.key, &body, sink);
        r.used = Instant::now();
        // A stuck engine must not stay stuck: the next request starts a new one.
        if result.is_err() {
            *running = None;
        }
        result
    }

    fn stop_when_idle(&self) {
        let running = Arc::downgrade(&self.running);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(5));
                let Some(running) = running.upgrade() else {
                    return;
                };
                let mut running = running.lock().unwrap_or_else(|e| e.into_inner());
                match running.as_ref() {
                    Some(r) if r.used.elapsed() < IDLE => {}
                    Some(_) => {
                        *running = None;
                        return;
                    }
                    None => return,
                }
            }
        });
    }
}

trait Stream: Read + Write {}
impl<T: Read + Write> Stream for T {}

fn connect(address: &Address, limit: Duration) -> io::Result<Box<dyn Stream>> {
    match address {
        #[cfg(unix)]
        Address::Socket(path) => {
            let s = std::os::unix::net::UnixStream::connect(path)?;
            s.set_read_timeout(Some(limit))?;
            s.set_write_timeout(Some(limit))?;
            Ok(Box::new(s))
        }
        #[cfg(not(unix))]
        Address::Port(port) => {
            let s = std::net::TcpStream::connect(("127.0.0.1", *port))?;
            s.set_read_timeout(Some(limit))?;
            s.set_write_timeout(Some(limit))?;
            Ok(Box::new(s))
        }
    }
}

fn post(
    address: &Address,
    key: &str,
    body: &str,
    sink: &mut dyn FnMut(&[u8]) -> bool,
) -> Result<(), String> {
    let failed = |e: io::Error| format!("the language model did not answer ({e})");
    let stream = connect(address, REPLY_LIMIT).map_err(failed)?;
    match http::request(stream, "POST", "/v1/chat/completions", key, body, sink) {
        Ok(200) => Ok(()),
        Ok(status) => Err(format!("the language model refused the request ({status})")),
        Err(e) => Err(failed(e)),
    }
}

/// Threads for the model: the real cores. Most larger CPUs report two threads per core, and
/// using both makes the model slower.
fn threads() -> usize {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    if n <= 4 { n } else { (n / 2).min(8) }
}

/// A new folder only this user can open.
fn private_dir() -> io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("cyore-{:.12}", random_key()));
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    // `create` fails if it exists, so nobody can have prepared it.
    builder.create(&dir)?;
    Ok(dir)
}

/// 64 random hex digits, from the standard library's OS-seeded hasher.
fn random_key() -> String {
    use std::hash::{BuildHasher, RandomState};
    (0..4u64)
        .map(|i| format!("{:016x}", RandomState::new().hash_one((i, Instant::now()))))
        .collect()
}

fn start(files: &install::Files) -> Result<Running, String> {
    let failed = |e: io::Error| format!("could not start the language model ({e})");
    let dir = private_dir().map_err(failed)?;
    let key = random_key();
    let log = std::fs::File::create(dir.join("log")).map_err(failed)?;
    #[cfg(unix)]
    let address = Address::Socket(dir.join("q.sock"));
    #[cfg(not(unix))]
    let address = Address::Port(
        std::net::TcpListener::bind(("127.0.0.1", 0))
            .and_then(|l| l.local_addr())
            .map_err(failed)?
            .port(),
    );
    let mut command = Command::new(&files.server);
    // Settings from the user's own llama.cpp must not change this one.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("LLAMA_") {
            command.env_remove(name);
        }
    }
    command
        .arg("-m")
        .arg(&files.model)
        .args(FLAGS)
        .args(["-t", &threads().to_string()])
        // In the environment, not in the arguments, which other users can list.
        .env("LLAMA_API_KEY", &key)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log);
    match &address {
        #[cfg(unix)]
        Address::Socket(path) => command.arg("--host").arg(path),
        #[cfg(not(unix))]
        Address::Port(port) => command.args(["--host", "127.0.0.1", "--port", &port.to_string()]),
    };
    detach(&mut command);
    let child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(failed(e));
        }
    };
    // From here on, dropping `running` stops the process and removes the folder.
    let mut running = Running {
        child,
        address,
        key,
        dir,
        used: Instant::now(),
    };
    let begun = Instant::now();
    loop {
        let ready = connect(&running.address, Duration::from_secs(5))
            .and_then(|s| http::request(s, "GET", "/health", &running.key, "", &mut |_| true));
        if matches!(ready, Ok(200)) {
            return Ok(running);
        }
        if !matches!(running.child.try_wait(), Ok(None)) {
            return Err(format!(
                "the language model stopped while starting: {}",
                last_line(&running.dir.join("log"))
            ));
        }
        if begun.elapsed() > START_LIMIT {
            return Err("the language model took too long to start".to_string());
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// Ctrl+C is for Cyore: the engine gets its own process group. On Linux it is also stopped by
/// the kernel if Cyore is killed and cannot stop it itself.
fn detach(command: &mut Command) {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    #[cfg(target_os = "linux")]
    // SAFETY: prctl is async-signal-safe and touches no memory of the parent.
    unsafe {
        std::os::unix::process::CommandExt::pre_exec(command, || {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }
    #[cfg(not(unix))]
    let _ = command;
}

fn last_line(log: &Path) -> String {
    std::fs::read(log)
        .ok()
        .and_then(|b| {
            let text = String::from_utf8_lossy(&b).into_owned();
            text.lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .map(|l| l.trim().to_string())
        })
        .unwrap_or_else(|| "no message".to_string())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A fake engine: `script` is a shell script run instead of llama-server.
    fn fake(name: &str, script: &str) -> (Server, PathBuf) {
        let dir = std::env::temp_dir().join(format!("cyore-fake-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let server = dir.join("llama-server");
        std::fs::write(&server, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&server, std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .unwrap();
        let mut s = Server::missing();
        s.files = Some(install::Files {
            server,
            model: dir.join("model.gguf"),
        });
        (s, dir)
    }

    #[test]
    fn test_an_engine_that_stops_is_an_error_with_its_reason() {
        let (server, dir) = fake("crash", "echo 'error: no such model' >&2; exit 1");
        let error = server.chat(&serde_json::json!({})).unwrap_err();
        assert!(error.contains("no such model"), "{error}");
        assert!(server.lock().is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_a_missing_engine_is_an_error() {
        let mut server = Server::missing();
        server.files = Some(install::Files {
            server: "/nonexistent/llama-server".into(),
            model: "/nonexistent/model".into(),
        });
        assert!(server.chat(&serde_json::json!({})).is_err());
    }

    #[test]
    fn test_private_dir_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = private_dir().unwrap();
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        std::fs::remove_dir(dir).unwrap();
    }
}
