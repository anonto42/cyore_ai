// `portscan <address>`: a TCP connect scan, the same idea as `nmap -sT`.
//
// For each port, try to open a TCP connection:
//   - it connects        → open      (the three-way handshake finished; we close it at once and
//                                     send nothing)
//   - "connection refused" → closed  (the host answered with a reset: nothing listens there)
//   - no answer in time  → filtered  (a firewall dropped the attempt, or the host is down)
//
// Many ports are tried at once on worker threads, so 100 ports take seconds, not minutes.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::ports::COMMON;
use super::{Output, time_left};

/// How long to wait for one connection attempt.
const PER_TRY: Duration = Duration::from_secs(1);
/// At most this many attempts at the same time.
const MAX_THREADS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Open,
    Closed,
    Filtered,
}

/// Try one TCP connection to `ip:port`.
pub fn probe(ip: Ipv4Addr, port: u16, wait: Duration) -> State {
    // `connect_timeout` refuses a zero duration.
    let wait = wait.max(Duration::from_millis(1));
    match TcpStream::connect_timeout(&SocketAddr::from((ip, port)), wait) {
        Ok(_stream) => State::Open, // dropped here: the connection is closed at once
        Err(e) if e.kind() == ErrorKind::ConnectionRefused => State::Closed,
        Err(_) => State::Filtered,
    }
}

/// Scan `ports` on `ip`, at most `MAX_THREADS` at a time, until done or `deadline`.
/// Returns the state of each port, in order (`None` = not tried before the deadline).
pub fn scan(
    ip: Ipv4Addr,
    ports: &[(u16, &str)],
    per_try: Duration,
    deadline: Instant,
) -> Vec<Option<State>> {
    let results = Mutex::new(vec![None; ports.len()]);
    let next = AtomicUsize::new(0); // the next port index any worker should take
    let workers = MAX_THREADS.min(ports.len()).max(1);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(port, _)) = ports.get(i) else {
                        break;
                    };
                    let Some(left) = time_left(deadline) else {
                        break;
                    };
                    let state = probe(ip, port, per_try.min(left));
                    results.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(state);
                }
            });
        }
    });
    results.into_inner().unwrap_or_else(|e| e.into_inner())
}

/// Format a finished scan like nmap does: open ports first, then the counts.
pub fn report(target: &str, ports: &[(u16, &str)], states: &[Option<State>]) -> String {
    let mut out = format!(
        "Scanning {target}: {} common TCP ports (built-in connect scan)\n",
        ports.len()
    );
    let open: Vec<String> = ports
        .iter()
        .zip(states)
        .filter(|(_, state)| **state == Some(State::Open))
        .map(|((port, name), _)| format!("{:<10}open   {name}", format!("{port}/tcp")))
        .collect();
    if open.is_empty() {
        out.push_str("No open ports found.\n");
    } else {
        out.push_str("PORT      STATE  SERVICE\n");
        for line in open {
            out.push_str(&line);
            out.push('\n');
        }
    }
    let count = |s: State| states.iter().filter(|x| **x == Some(s)).count();
    out.push_str(&format!(
        "{} closed, {} filtered (no answer)\n",
        count(State::Closed),
        count(State::Filtered)
    ));
    let untried = states.iter().filter(|x| x.is_none()).count();
    if untried > 0 {
        out.push_str(&format!(
            "Stopped at the time limit: {untried} ports not tried.\n"
        ));
    }
    out
}

/// The built-in program: `portscan <address>` with `localhost` meaning 127.0.0.1. The target
/// has passed the safety check (loopback or private); no DNS lookup is ever made.
pub fn run(target: &str, deadline: Instant) -> Output {
    let ip = if target == "localhost" {
        Ipv4Addr::LOCALHOST
    } else {
        match target.parse::<Ipv4Addr>() {
            Ok(ip) => ip,
            Err(_) => {
                return Output::failed(format!("portscan: \"{target}\" is not one IPv4 address"));
            }
        }
    };
    let states = scan(ip, COMMON, PER_TRY, deadline);
    Output::ok(report(target, COMMON, &states))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn later() -> Instant {
        Instant::now() + Duration::from_secs(10)
    }

    /// A port on 127.0.0.1 that nothing listens on: bind one, note it, close it.
    fn closed_port() -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    }

    #[test]
    fn test_open_and_closed() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let open = listener.local_addr().unwrap().port();
        let closed = closed_port();
        let ports = [(open, "test-open"), (closed, "test-closed")];
        let states = scan(Ipv4Addr::LOCALHOST, &ports, PER_TRY, later());
        assert_eq!(states, [Some(State::Open), Some(State::Closed)]);

        let text = report("localhost", &ports, &states);
        assert!(text.contains(&format!("{open}/tcp")), "{text}");
        assert!(text.contains("open   test-open"), "{text}");
        assert!(!text.contains("test-closed"), "{text}");
        assert!(text.contains("1 closed, 0 filtered"), "{text}");
    }

    #[test]
    fn test_many_ports_in_parallel() {
        // More ports than threads, all closed: every one gets an answer.
        let ports: Vec<(u16, &str)> = (0..40).map(|_| (closed_port(), "x")).collect();
        let states = scan(Ipv4Addr::LOCALHOST, &ports, PER_TRY, later());
        assert!(
            states.iter().all(|s| *s == Some(State::Closed)),
            "{states:?}"
        );
    }

    #[test]
    fn test_deadline_already_passed() {
        let ports = [(closed_port(), "x")];
        let states = scan(Ipv4Addr::LOCALHOST, &ports, PER_TRY, Instant::now());
        assert_eq!(states, [None]);
        let text = report("localhost", &ports, &states);
        assert!(
            text.contains("Stopped at the time limit: 1 ports"),
            "{text}"
        );
        assert!(text.contains("No open ports"), "{text}");
    }

    #[test]
    fn test_run_localhost_and_bad_target() {
        let out = run("localhost", later());
        assert_eq!(out.code, 0);
        assert!(
            out.stdout
                .starts_with("Scanning localhost: 100 common TCP ports")
        );
        let out = run("example.com", later());
        assert_eq!(out.code, 1);
        assert!(out.stderr.contains("not one IPv4 address"));
    }
}
