// `whois <domain>`: the whois protocol (RFC 3912), which is about as simple as a protocol gets:
// connect to TCP port 43, send the query and "\r\n", and read until the server closes.
//
// Each top-level domain (.com, .org, .bd, …) has its own whois server, so the lookup takes two
// steps: ask IANA's server which server handles the top-level domain (its answer has a line
// "refer: whois.verisign-grs.com"), then ask that server about the domain. IP addresses work
// the same way: IANA refers 8.8.8.8 to ARIN, the registry for that block.
//
// A few registries are not named by IANA at all (.uk has empty `refer:` and `whois:` lines), so
// a short table fills in those. And registries end their answers with pages of terms of use,
// which are cut after the ">>> Last update" line that marks the end of the record.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use super::{Output, time_left};
use crate::safety::is_domain;

pub const IANA: &str = "whois.iana.org";
const PORT: u16 = 43;
/// Per step: connecting, sending and reading.
const STEP_TIMEOUT: Duration = Duration::from_secs(10);
/// Whois answers are a few KB; never keep more than this.
const MAX_ANSWER: usize = 64 * 1024;

/// Send one whois query to `server` and return its answer (lossy UTF-8, at most `MAX_ANSWER`
/// bytes). `server` is anything with socket addresses: `("whois.iana.org", 43)` or, in tests,
/// a local listener's address.
pub fn query(
    server: impl ToSocketAddrs,
    domain: &str,
    timeout: Duration,
) -> std::io::Result<String> {
    let mut last_error = None;
    for address in server.to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, timeout) {
            Ok(mut stream) => {
                stream.set_read_timeout(Some(timeout))?;
                stream.set_write_timeout(Some(timeout))?;
                stream.write_all(format!("{domain}\r\n").as_bytes())?;
                // Read until the server closes, keeping at most MAX_ANSWER bytes.
                let mut answer = Vec::new();
                stream.take(MAX_ANSWER as u64).read_to_end(&mut answer)?;
                return Ok(String::from_utf8_lossy(&answer).into_owned());
            }
            Err(e) => last_error = Some(e), // e.g. IPv6 unreachable: try the next address
        }
    }
    Err(last_error.unwrap_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "no address for the server")
    }))
}

/// Registries that IANA's answer does not name, by top-level domain.
const KNOWN_SERVERS: &[(&str, &str)] = &[("uk", "whois.nic.uk")];

/// The server named on IANA's `refer:` line, else on its `whois:` line, if it is a plain domain
/// name. Anything else is ignored, so a strange answer cannot make Cyore connect somewhere odd.
pub fn parse_refer(answer: &str) -> Option<String> {
    ["refer:", "whois:"].iter().find_map(|key| {
        answer.lines().find_map(|line| {
            let server = line.strip_prefix(key)?.trim();
            is_domain(server).then(|| server.to_string())
        })
    })
}

/// The registry for `name` when IANA names none: from `KNOWN_SERVERS`, by top-level domain.
fn known_server(name: &str) -> Option<&'static str> {
    let tld = name.rsplit('.').next()?.to_ascii_lowercase();
    KNOWN_SERVERS
        .iter()
        .find(|(t, _)| *t == tld)
        .map(|(_, server)| *server)
}

/// Cut the terms of use after the record: keep everything up to and including the line that
/// starts with ">>>" (">>> Last update of WHOIS database: … <<<"), then a one-line note.
/// Comment lines (`#`, used by ARIN and others for their copyright banner) are dropped too, and
/// runs of blank lines become one.
pub fn trim_notice(answer: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for line in answer.lines() {
        if line.starts_with('#')
            || (line.trim().is_empty() && kept.last().is_none_or(|l| l.trim().is_empty()))
        {
            continue;
        }
        kept.push(line);
        if line.trim_start().starts_with(">>>") {
            let after = answer
                .lines()
                .skip_while(|l| !l.trim_start().starts_with(">>>"))
                .skip(1)
                .any(|l| !l.trim().is_empty());
            if after {
                kept.push("");
                kept.push("% (the registry's terms of use are not shown)");
            }
            break;
        }
    }
    let mut out = kept.join("\n");
    out.push('\n');
    out
}

/// The built-in program: the two-step lookup.
pub fn run(domain: &str, deadline: Instant) -> Output {
    let step = |server: &str| -> Result<String, String> {
        let left = time_left(deadline).ok_or("the time limit was reached")?;
        query((server, PORT), domain, STEP_TIMEOUT.min(left))
            .map_err(|e| format!("whois: could not get an answer from {server}: {e}"))
    };
    let iana_answer = match step(IANA) {
        Ok(answer) => answer,
        Err(e) => return Output::failed(e),
    };
    let referral = parse_refer(&iana_answer)
        .map(|server| (server, "says"))
        .or_else(|| known_server(domain).map(|server| (server.to_string(), "names no server;")));
    match referral {
        Some((server, how)) => match step(&server) {
            Ok(answer) => Output::ok(format!(
                "% {IANA} {how} {server} handles {domain}; its answer:\n\n{}",
                trim_notice(&answer)
            )),
            Err(e) => Output::failed(e),
        },
        // No referral (e.g. the query was a top-level domain): IANA's answer is the record.
        None => Output::ok(iana_answer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::thread;

    /// A one-shot whois server on 127.0.0.1: returns its address and a handle that yields the
    /// query line it received.
    fn fake_server(answer: &'static str) -> (std::net::SocketAddr, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(stream.try_clone().unwrap())
                .read_line(&mut line)
                .unwrap();
            stream.write_all(answer.as_bytes()).unwrap();
            line // dropping the stream closes the connection, ending the answer
        });
        (address, handle)
    }

    #[test]
    fn test_query() {
        let (address, server) = fake_server("Domain Name: EXAMPLE.COM\r\nRegistrar: Test\r\n");
        let answer = query(address, "example.com", Duration::from_secs(5)).unwrap();
        assert_eq!(server.join().unwrap(), "example.com\r\n");
        assert!(answer.contains("Registrar: Test"), "{answer}");
    }

    #[test]
    fn test_unreachable_server() {
        // Bind and drop a listener: nothing listens on that port any more.
        let address = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        assert!(query(address, "example.com", Duration::from_secs(2)).is_err());
    }

    #[test]
    fn test_parse_refer() {
        let iana =
            "% IANA WHOIS server\n\ndomain:       COM\n\nrefer:        whois.verisign-grs.com\n";
        assert_eq!(parse_refer(iana).as_deref(), Some("whois.verisign-grs.com"));
        assert_eq!(parse_refer("domain: COM\n"), None);
        // Not a plain domain name: ignored.
        assert_eq!(parse_refer("refer: 10.0.0.1:4444\n"), None);
        assert_eq!(parse_refer("refer: -x.example\n"), None);
        // An empty `refer:` falls back to the `whois:` line.
        assert_eq!(
            parse_refer("refer:        \nwhois:        whois.nic.example\n").as_deref(),
            Some("whois.nic.example")
        );
        assert_eq!(parse_refer("refer:   \nwhois:   \n"), None);
    }

    #[test]
    fn test_known_servers_and_notice() {
        assert_eq!(known_server("bbc.co.uk"), Some("whois.nic.uk"));
        assert_eq!(known_server("example.com"), None);
        let answer = "Domain Name: X\n>>> Last update of whois database: now <<<\n\nNOTICE: long terms\nmore\n";
        let trimmed = trim_notice(answer);
        assert!(trimmed.contains(">>> Last update"), "{trimmed}");
        assert!(!trimmed.contains("NOTICE"), "{trimmed}");
        assert!(trimmed.contains("terms of use are not shown"), "{trimmed}");
        // Without a ">>>" line nothing is cut; comment banners and blank runs go.
        assert_eq!(trim_notice("a\nb\n"), "a\nb\n");
        assert_eq!(
            trim_notice("#\n# (c) ARIN\n\n\nNetRange: x\n\n\nOrg: y\n"),
            "NetRange: x\n\nOrg: y\n"
        );
    }
}
