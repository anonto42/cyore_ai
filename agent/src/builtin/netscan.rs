// `netscan <range>`: which devices are on a (private) network, like `nmap -sn` without root.
//
// Without root we cannot send ping (ICMP) packets, so for each address we try a few ports that
// devices commonly have. Any answer means something is there: a connection (the port is open)
// *or* a refusal (the device replied "nothing listens here"). Only silence means "no device",
// so a device that drops every probe is missed; unprivileged nmap has the same limit.

use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::portscan::{State, probe};
use super::{Output, time_left};

/// Web, web over TLS, SSH, Windows file sharing (two), alternative web, DNS, iPhone sync.
pub const PROBE_PORTS: &[u16] = &[80, 443, 22, 445, 139, 8080, 53, 62078];
const PER_TRY: Duration = Duration::from_millis(500);
const MAX_THREADS: usize = 64;

/// The addresses in `target`: one address, or a CIDR range `a.b.c.d/p` with p from 24 to 32.
/// For /24 to /30 the first (network) and last (broadcast) addresses are skipped, since no
/// device uses them; /31 and /32 keep every address.
pub fn addresses(target: &str) -> Result<Vec<Ipv4Addr>, String> {
    let (address, prefix) = match target.split_once('/') {
        Some((address, prefix)) => (address, prefix),
        None => (target, "32"),
    };
    let ip: Ipv4Addr = address
        .parse()
        .map_err(|_| format!("\"{address}\" is not an IPv4 address"))?;
    let prefix: u32 = match prefix.parse() {
        Ok(p @ 24..=32) => p,
        _ => return Err(format!("the prefix /{prefix} must be 24 to 32")),
    };
    // The network's first address: the address with its host bits cleared.
    let size = 1u32 << (32 - prefix);
    let first = u32::from(ip) & !(size - 1);
    let all = (first..first + size).map(Ipv4Addr::from);
    Ok(if prefix <= 30 {
        all.skip(1).take(size as usize - 2).collect()
    } else {
        all.collect()
    })
}

/// The first port in `PROBE_PORTS` that answers, and how.
fn find_device(ip: Ipv4Addr, deadline: Instant) -> Option<(u16, State)> {
    for &port in PROBE_PORTS {
        let left = time_left(deadline)?;
        match probe(ip, port, PER_TRY.min(left)) {
            State::Filtered => continue,
            answered => return Some((port, answered)),
        }
    }
    None
}

/// The built-in program.
pub fn run(target: &str, deadline: Instant) -> Output {
    let addresses = match addresses(target) {
        Ok(addresses) => addresses,
        Err(e) => return Output::failed(format!("netscan: {e}")),
    };
    // For each address: None = not tried (deadline), Some(None) = silent, Some(Some(..)) = up.
    let results = Mutex::new(vec![None; addresses.len()]);
    let next = AtomicUsize::new(0);
    let workers = MAX_THREADS.min(addresses.len()).max(1);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&ip) = addresses.get(i) else { break };
                    if time_left(deadline).is_none() {
                        break;
                    }
                    let found = find_device(ip, deadline);
                    results.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(found);
                }
            });
        }
    });
    let results = results.into_inner().unwrap_or_else(|e| e.into_inner());

    let mut out = format!(
        "Looking for devices in {target} ({} addresses, probing {} common ports; built in)\n",
        addresses.len(),
        PROBE_PORTS.len()
    );
    let mut up = 0;
    for (ip, result) in addresses.iter().zip(&results) {
        if let Some(Some((port, state))) = result {
            let how = if *state == State::Open {
                "open"
            } else {
                "refused"
            };
            out.push_str(&format!("{:<16}up (port {port} {how})\n", ip.to_string()));
            up += 1;
        }
    }
    out.push_str(&match up {
        0 => "No device answered.\n".to_string(),
        1 => "1 device answered.\n".to_string(),
        n => format!("{n} devices answered.\n"),
    });
    let untried = results.iter().filter(|r| r.is_none()).count();
    if untried > 0 {
        out.push_str(&format!(
            "Stopped at the time limit: {untried} addresses not tried.\n"
        ));
    }
    Output::ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addresses() {
        let a = addresses("192.168.1.0/24").unwrap();
        assert_eq!(a.len(), 254);
        assert_eq!(a[0], Ipv4Addr::new(192, 168, 1, 1));
        assert_eq!(a[253], Ipv4Addr::new(192, 168, 1, 254));
        // A host address inside the range gives the same network.
        assert_eq!(addresses("192.168.1.77/24").unwrap(), a);
        assert_eq!(
            addresses("10.0.0.4/30").unwrap(),
            [Ipv4Addr::new(10, 0, 0, 5), Ipv4Addr::new(10, 0, 0, 6)]
        );
        assert_eq!(addresses("10.0.0.4/31").unwrap().len(), 2);
        assert_eq!(addresses("10.0.0.9").unwrap(), [Ipv4Addr::new(10, 0, 0, 9)]);
        assert!(addresses("10.0.0.0/23").unwrap_err().contains("24 to 32"));
        assert!(addresses("nope/24").unwrap_err().contains("not an IPv4"));
    }

    #[test]
    fn test_finds_this_machine() {
        // 127.0.0.1 refuses (or accepts) at least one probe port, so it is "up".
        let out = run("127.0.0.1", Instant::now() + Duration::from_secs(10));
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("127.0.0.1"), "{}", out.stdout);
        assert!(out.stdout.contains("1 device answered."), "{}", out.stdout);
    }

    #[test]
    fn test_deadline_passed() {
        let out = run("127.0.0.1/32", Instant::now());
        assert!(out.stdout.contains("No device answered."), "{}", out.stdout);
        assert!(
            out.stdout.contains("1 addresses not tried"),
            "{}",
            out.stdout
        );
    }
}
