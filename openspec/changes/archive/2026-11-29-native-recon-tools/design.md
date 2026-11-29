# Design

No model math. This change is networking from first principles; the "math" is the protocols.

## 1. How the pieces fit

```
tool ──proposes──► "portscan 192.168.1.10" ──safety::check──► CheckedCommand
                                                                    │  (y)
ProcessRunner::run ── is it a built-in? ──yes──► builtin::run(program, args, deadline, caps)
                     └─no──► spawn process (unchanged)        └──► RunOutcome (same type)
```

- `safety.rs`: `pub const BUILTINS: &[&str] = &["portscan", "netscan", "whois"]`. `check`
  accepts a program on `ALLOWLIST` **or** `BUILTINS`, then applies the argument rule:
  `portscan <one private target>` (single address or `localhost`), `netscan <one private
  target>` (address or CIDR /24–/32), `whois <one plain domain>`. `nmap` leaves `ALLOWLIST`.
- `runner.rs`: `ProcessRunner::run` first asks `builtin::run`; it returns `Option<RunOutcome>`
  (`None` = not a built-in → spawn as before). Built-ins write into a `String` and go through
  the same `cap` (200 lines, 64 KB) as process output, so `observe` needs no change.
- Shown line: the tool's `why` starts with `built in:` so the user knows no external program
  runs, e.g. `$ portscan localhost   (built in: port scan: only scan networks you own or may
  test)`.

## 2. portscan: TCP connect scan

For each port p in `ports::COMMON` (100 `(u16, &str)` pairs written for Cyore from the IANA
service names: 21 ftp, 22 ssh, 23 telnet, 25 smtp, 53 domain, 80 http, 443 https, 445
microsoft-ds, 3306 mysql, 5432 postgresql, 8080 http-alt, …):

- `TcpStream::connect_timeout(addr:p, 1 s)`:
  - `Ok` → **open** (the three-way handshake completed; the connection is dropped at once,
    nothing is sent);
  - `ConnectionRefused` → **closed** (the host answered with RST);
  - timeout / other → **filtered** (no answer).
- Work is split over at most 32 threads (`std::thread::scope`); each takes the next port from
  a shared `AtomicUsize` index. 100 ports at 1 s worst case ≈ 4 s.
- `localhost` resolves to `127.0.0.1` only (no DNS lookup).
- Output, nmap-like:

  ```text
  Scanning 192.168.1.10: 100 common TCP ports
  PORT      STATE  SERVICE
  22/tcp    open   ssh
  80/tcp    open   http
  98 closed, 0 filtered
  ```

The deadline (the agent's timeout) is checked before each attempt; when it passes, the scan
stops and reports what it has, with "stopped at the time limit".

## 3. netscan: host discovery without root

Addresses of the range (for /24–/30 skip the network and broadcast addresses; /31 and /32
keep all). For each address, try `PROBE_PORTS = [80, 443, 22, 445, 139, 8080, 53, 62078]` with
0.5 s each, stopping at the first answer; `Ok` or `ConnectionRefused` → **up**. 64 threads.
Worst case 256 × 8 × 0.5 s / 64 = 16 s; typical far less (a refusal is instant).

```text
Looking for devices in 192.168.1.0/24 (254 addresses, probing 8 common ports)
192.168.1.1     up (port 80 open)
192.168.1.23    up (port 22 refused)
2 devices answered.
```

## 4. whois: RFC 3912

The protocol: open TCP port 43, send the query followed by `\r\n`, read until the server
closes. Two steps:

1. Ask `whois.iana.org` for the domain; its answer has a line `refer:  whois.verisign-grs.com`
   naming the registry for that top-level domain.
2. Ask that server for the domain and print its answer. No `refer:` → print IANA's answer.

10 s connect/read timeout each, 64 KB cap. The referred server name must itself pass
`is_domain` (a malicious answer cannot make Cyore connect to an address or a weird name).
Port 43 only.

For tests, `whois::query(addr, domain)` (one step) takes a socket address, so a `TcpListener`
on `127.0.0.1` can play the server. The two-step logic is tested in parts: `query` against
the fake server, and `parse_refer` on canned IANA answers (including a `refer:` that is not a
plain domain name, which must be ignored).

## 5. Timeouts

`timeout_for`: `portscan`/`netscan` → max(--timeout, 120 s) (as `nmap` had); `whois` →
max(--timeout, 30 s). The built-ins receive the deadline and stop by themselves, so there is
no process to kill.

## Testing

- portscan: bind `TcpListener`s on `127.0.0.1:0`, scan a port list containing their ports and
  one closed port; expect open/closed correctly. (The public function takes the port list;
  the built-in passes `COMMON`.)
- netscan: range `127.0.0.1/32` with a listener → up; address parsing for /24 (254), /30 (2),
  /32 (1).
- whois: fake server thread answers a canned record; check the query line ends in `\r\n`, the
  output, the cap, `refer:` parsing, and that a non-domain `refer:` is ignored.
- safety: `portscan`/`netscan`/`whois` rules; `nmap` now refused as not allowlisted.
- runner: a checked built-in runs in-process (no process), returns `Finished { code: Some(0) }`
  with output; an unreachable whois server returns a non-zero code and a message.
- `ports::COMMON` has 100 unique ports, sorted, each with a name.
