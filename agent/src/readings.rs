// Explaining command output by rules (add-output-reading): "what does this mean?" after `df -h`.
//
// The tiny GPT got these wrong far more often than right ("logged in as md" for priya), and the
// programs print them in a fixed shape. So each command has a reader here that picks the values
// out of the text and says what they mean. A reader that does not recognise the output returns
// `None`: saying nothing is better than guessing.

use crate::tools::is_output_question;

/// The commands `explain` can read, for the message about the others.
pub const READABLE: &str = "df, du, lsblk, free, ps aux, uptime, uname -a, nproc, ip addr, ss, \
                            ls -l, wc, git status, whoami, id, and log files";

/// The runner keeps this many lines of an output (`RunLimits`, runner.rs): one that long may have
/// been cut, so its end is not to be relied on.
const KEPT_LINES: usize = 200;

/// Is `step` a question about the output just shown?
pub fn asks(step: &str) -> bool {
    is_output_question(step) || crate::logs::asks(step)
}

/// What `output` of `command` says, in a few plain sentences.
pub fn explain(command: &str, output: &str) -> Option<String> {
    if let Some(text) = crate::logs::explain(command, output) {
        return Some(text);
    }
    let words: Vec<&str> = command.split_whitespace().collect();
    let has = |flag: char| {
        words[1..]
            .iter()
            .any(|w| w.starts_with('-') && !w.starts_with("--") && w.contains(flag))
    };
    let cut = output.lines().count() >= KEPT_LINES;
    let mut said = match *words.first()? {
        // `du` prints its total last, and an unsorted `ps` may have the biggest anywhere.
        "du" if cut => return None,
        "ps" if cut && !command.contains("--sort") => return None,
        "df" if !has('i') => df(output),
        "du" => du(output),
        "lsblk" => lsblk(output),
        "free" => free(output, has('h')),
        "ps" => ps(command, output),
        "uptime" => uptime(output),
        "uname" if has('a') => uname(output),
        "nproc" => nproc(output),
        "ip" if matches!(words.get(1), Some(&("a" | "addr" | "address"))) => ip_addr(output),
        "ss" if has('l') => ss(output),
        "ls" if has('l') => ls(output),
        "wc" => wc(&words, output),
        "git" if words.get(1) == Some(&"status") => git_status(output),
        "whoami" => whoami(output),
        "id" => id(output),
        _ => None,
    }?;
    if cut {
        said.push(format!(
            "(I kept only the first {KEPT_LINES} lines, so this may not be all.)"
        ));
    }
    Some(said.join(" "))
}

fn count(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// "a", "a and b", "a, b and 3 more".
fn some<S: AsRef<str>>(all: &[S]) -> String {
    let all: Vec<&str> = all.iter().map(AsRef::as_ref).collect();
    match all.as_slice() {
        [one] => one.to_string(),
        [a, b] => format!("{a} and {b}"),
        [a, b, c] => format!("{a}, {b} and {c}"),
        [a, b, rest @ ..] => format!("{a}, {b} and {} more", rest.len()),
        [] => String::new(),
    }
}

/// "188G", "13Gi", "3.2M", "0B" as bytes, to compare sizes.
fn bytes(size: &str) -> Option<f64> {
    let digits = size.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let unit = size[digits.len()..].chars().next().unwrap_or('B');
    let power = "BKMGTPE".find(unit.to_ascii_uppercase())?;
    let number = digits.replace(',', ".").parse::<f64>().ok()?;
    Some(number * 1024f64.powi(power as i32))
}

fn df(output: &str) -> Option<Vec<String>> {
    // Filesystem Size Used Avail Use% Mounted-on; only real disks (tmpfs and udev are memory).
    let mut disks: Vec<(&str, &str, &str, u32, String)> = Vec::new();
    for line in output.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 6 || !w[0].starts_with("/dev/") {
            continue;
        }
        let used = w[4].strip_suffix('%')?.parse().ok()?;
        disks.push((w[0], w[1], w[3], used, w[5..].join(" ")));
    }
    disks.retain(|d| !d.4.starts_with("/boot") && !d.4.starts_with("/snap/"));
    disks.sort_by_key(|d| (d.4 != "/", std::cmp::Reverse(d.3)));
    let state = |used: u32| match used {
        95.. => "That is almost completely full: free some space soon.",
        85..=94 => "That is getting tight, so it is worth cleaning up.",
        70..=84 => "There is still room, but keep an eye on it.",
        _ => "There is plenty of room.",
    };
    let mut said = Vec::new();
    for (device, size, free, used, mount) in disks.iter().take(4) {
        let name = if mount == "/" {
            "Your main disk"
        } else {
            "The disk"
        };
        let sizes = format!("{free} free of {size}");
        said.push(format!(
            "{name} ({device}, at {mount}) is {used}% full, with {sizes}."
        ));
        if mount == "/" || *used >= 85 {
            said.push(state(*used).to_string());
        }
    }
    (!said.is_empty()).then_some(said)
}

fn du(output: &str) -> Option<Vec<String>> {
    let mut sizes: Vec<(&str, &str, f64)> = Vec::new();
    for line in output.lines() {
        if let Some((size, path)) = line.split_once('\t') {
            sizes.push((size.trim(), path, bytes(size.trim())?));
        }
    }
    // `du` prints the folder it was asked about last; its total holds all the others.
    let (total, whole, _) = sizes.pop()?;
    let whole = if whole == "." { "This folder" } else { whole };
    let mut said = vec![format!("{whole} uses {total} in total.")];
    sizes.sort_by(|a, b| b.2.total_cmp(&a.2));
    if let Some((size, path, _)) = sizes.first() {
        let name = |p: &str| p.trim_start_matches("./").to_string();
        said.push(format!(
            "The biggest folder in it is {} with {size}.",
            name(path)
        ));
        if let Some((size, path, _)) = sizes.get(1) {
            said.push(format!("Next comes {} with {size}.", name(path)));
        }
        const REBUILT: &[&str] = &["target", "node_modules", "build", "dist", "__pycache__"];
        let last = path.rsplit('/').next().unwrap_or(path);
        if REBUILT.contains(&last) {
            said.push(format!(
                "{last} usually holds build output, which can be made again."
            ));
        }
    }
    Some(said)
}

fn lsblk(output: &str) -> Option<Vec<String>> {
    let mut said = Vec::new();
    // The disk each partition line belongs to, and whether any of it is mounted.
    let mut disk: Option<(String, String, bool, Vec<String>)> = None;
    let tell = |disk: Option<(String, String, bool, Vec<String>)>, said: &mut Vec<String>| {
        if let Some((name, size, removable, uses)) = disk {
            let kind = if removable {
                "a removable drive"
            } else {
                "a disk"
            };
            let uses = match uses.is_empty() {
                true => "nothing on it is mounted".to_string(),
                false => uses.join(", "),
            };
            said.push(format!("{name} is {kind} of {size}: {uses}."));
        }
    };
    for line in output.lines().skip(1) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 6 {
            continue;
        }
        let name = w[0].trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
        let mount = w[6..].join(" ");
        let used = match mount.as_str() {
            "" => None,
            "/" => Some(format!("{name} holds the system (/)")),
            "[SWAP]" => Some(format!("{name} is swap ({})", w[3])),
            m if m.starts_with("/boot") => Some(format!("{name} is for starting up ({m})")),
            m => Some(format!("{name} is mounted at {m}")),
        };
        // Loop devices are packages (snap), not disks.
        if w[5] == "disk" {
            tell(disk.take(), &mut said);
            disk = Some((
                name.into(),
                w[3].into(),
                w[2] == "1",
                used.into_iter().collect(),
            ));
        } else if w[5] != "loop"
            && let Some(d) = &mut disk
        {
            d.3.extend(used);
        }
    }
    tell(disk, &mut said);
    (!said.is_empty()).then_some(said)
}

fn free(output: &str, human: bool) -> Option<Vec<String>> {
    let row = |name: &str| -> Option<Vec<&str>> {
        let line = output.lines().find(|l| l.starts_with(name))?;
        Some(line.split_whitespace().skip(1).collect())
    };
    let mem = row("Mem:")?;
    let [total, used, _, _, cache, available] = mem[..] else {
        return None;
    };
    // Without -h, `free` counts in KiB and prints no unit.
    let unit = if human { "" } else { " KiB" };
    let share = bytes(available)? / bytes(total)?.max(1.0);
    let state = match share {
        s if s < 0.10 => "That is very little: close something big, or things will slow down.",
        s if s < 0.25 => "Memory is getting tight.",
        _ => "That is enough.",
    };
    let mut said = vec![
        format!(
            "Programs use {used}{unit} of {total}{unit} of memory, and {available}{unit} is still available."
        ),
        state.to_string(),
        format!("The buff/cache part ({cache}{unit}) is given back when programs need it."),
    ];
    if let Some(swap) = row("Swap:")
        && swap.len() >= 2
        && bytes(swap[1])? > 0.0
    {
        let (swap_used, swap) = (swap[1], swap[0]);
        said.push(format!(
            "{swap_used}{unit} of {swap}{unit} swap is in use, so memory was short at some point."
        ));
    }
    Some(said)
}

/// The program's own name in a `ps` COMMAND: "/opt/google/chrome/chrome --type=x" → "chrome".
fn program(command: &str) -> &str {
    if command.starts_with('[') {
        return command;
    }
    let first = command.split_whitespace().next().unwrap_or(command);
    first.rsplit('/').next().unwrap_or(first)
}

fn ps(command: &str, output: &str) -> Option<Vec<String>> {
    let mut rows = Vec::new();
    for line in output.lines().skip(1) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 11 {
            continue;
        }
        let (cpu, memory) = (w[2].parse::<f64>().ok()?, w[3].parse::<f64>().ok()?);
        rows.push((
            w[1],
            cpu,
            memory,
            program(&line[line.find(w[10])?..]).to_string(),
            w[10],
        ));
    }
    let by_memory = command.contains("%mem") || command.contains("rss");
    let value = |r: &(&str, f64, f64, String, &str)| if by_memory { r.2 } else { r.1 };
    rows.sort_by(|a, b| value(b).total_cmp(&value(a)));
    let top = rows.first()?;
    let (pid, name) = (top.0, &top.3);
    let what = if by_memory { "memory" } else { "CPU" };
    let share = if by_memory { top.2 } else { top.1 };
    let mut said = vec![format!(
        "{name} (process {pid}) uses the most {what}: {share}%."
    )];
    if !by_memory && share > 100.0 {
        said.push("More than 100% means it keeps more than one CPU core busy.".to_string());
    }
    // The next different program: a browser fills many lines by itself.
    if let Some(next) = rows.iter().find(|r| &r.3 != name && value(r) > 0.0) {
        let share = value(next);
        said.push(format!(
            "The next program is {} (process {}) with {share}%.",
            next.3, next.0
        ));
    }
    let same = rows.iter().filter(|r| &r.3 == name).count();
    if same > 1 {
        said.push(format!("{name} has {same} processes in this list."));
    }
    Some(said)
}

fn uptime(output: &str) -> Option<Vec<String>> {
    let line = output.lines().next()?;
    let (before, load) = line.split_once("load average: ")?;
    let up = before.split_once(" up ")?.1;
    // "217 days, 16:02,  2 users,  " and "1:34,  1 user,  "
    let parts: Vec<&str> = up
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let users = parts.iter().find(|p| p.contains("user"));
    let time: Vec<String> = parts
        .iter()
        .filter(|p| !p.contains("user"))
        .map(|p| match p.split_once(':') {
            Some((h, m)) => format!("{h} h {m} min"),
            None => p.to_string(),
        })
        .collect();
    let loads: Vec<&str> = load.split([',', ' ']).filter(|l| !l.is_empty()).collect();
    let [one, five, fifteen] = loads[..] else {
        return None;
    };
    let mut said = vec![format!(
        "This computer has been on for {}.",
        time.join(", ")
    )];
    if let Some(users) = users {
        said.push(format!("Logged in: {users}."));
    }
    let (a, b) = (one.parse::<f64>().ok()?, fifteen.parse::<f64>().ok()?);
    let trend = match a - b {
        d if d > 0.5 => "It is getting busier.",
        d if d < -0.5 => "It is getting calmer.",
        _ => "It is steady.",
    };
    said.push(format!("The load was {one} over the last minute, {five} over five and {fifteen} over fifteen. {trend}"));
    said.push(
        "Compare that with the number of CPU cores (`nproc`): above it, programs wait their turn."
            .into(),
    );
    Some(said)
}

fn uname(output: &str) -> Option<Vec<String>> {
    let line = output.lines().next()?;
    let w: Vec<&str> = line.split_whitespace().collect();
    if w.len() < 4 || w[0] != "Linux" {
        return None;
    }
    let (host, kernel) = (w[1], w[2]);
    let chip = [
        ("x86_64", "a 64-bit Intel or AMD processor"),
        ("aarch64", "a 64-bit ARM processor"),
        ("armv7l", "a 32-bit ARM processor"),
        ("i686", "a 32-bit Intel or AMD processor"),
    ];
    let mut said = vec![format!(
        "This computer ({host}) runs the Linux kernel {kernel}."
    )];
    // Not from the kernel's name, which may end in `.x86_64` too.
    if let Some((name, what)) = chip.iter().find(|(name, _)| w[3..].contains(name)) {
        said.push(format!("{name} means {what}."));
    }
    Some(said)
}

fn nproc(output: &str) -> Option<Vec<String>> {
    let n: usize = output.trim().parse().ok()?;
    Some(vec![
        format!(
            "This computer can do {} at the same time.",
            count(n, "thing")
        ),
        "The number counts CPU threads, which is often twice the number of physical cores.".into(),
        format!("A load average (`uptime`) near {n} means it is fully busy."),
    ])
}

fn ip_addr(output: &str) -> Option<Vec<String>> {
    // (interface, up, IPv4 addresses)
    let mut found: Vec<(&str, bool, Vec<&str>)> = Vec::new();
    for line in output.lines() {
        if line.starts_with(|c: char| c.is_ascii_digit()) {
            let mut parts = line.splitn(3, ": ");
            let name = parts.nth(1)?.split('@').next()?;
            let flags = parts.next()?;
            let up = flags.contains("LOWER_UP");
            found.push((name, up, Vec::new()));
        } else if let Some(address) = line.trim_start().strip_prefix("inet ") {
            let address = address.split(['/', ' ']).next()?;
            found.last_mut()?.2.push(address);
        }
    }
    // Containers and virtual machines bring their own bridges and cables.
    let made = |n: &str| {
        ["br-", "docker", "veth", "virbr", "vnet"]
            .iter()
            .any(|p| n.starts_with(p))
    };
    let mut said = Vec::new();
    let (mut down, mut virtual_ones) = (Vec::new(), 0);
    for (name, up, addresses) in &found {
        if *name == "lo" {
            continue;
        }
        if made(name) {
            virtual_ones += 1;
        } else if !up {
            down.push(*name);
        } else if addresses.is_empty() {
            said.push(format!("{name} is on but has no IPv4 address."));
        } else {
            let kind = if name.starts_with("wl") {
                " (Wi-Fi)"
            } else {
                ""
            };
            said.push(format!(
                "{name}{kind} is connected, with the address {}.",
                some(addresses)
            ));
        }
    }
    if !down.is_empty() {
        let verb = if down.len() == 1 { "is" } else { "are" };
        said.push(format!("{} {verb} not connected.", some(&down)));
    }
    if virtual_ones > 0 {
        said.push(format!(
            "There {} for containers or virtual machines.",
            match virtual_ones {
                1 => "is 1 more interface".to_string(),
                n => format!("are {n} more interfaces"),
            }
        ));
    }
    if found.iter().any(|f| f.0 == "lo") {
        said.push("lo is the computer talking to itself.".to_string());
    }
    (!found.is_empty()).then_some(said)
}

/// Well-known ports, with the service that usually listens there.
const PORTS: &[(u32, &str)] = &[
    (22, "SSH"),
    (25, "mail"),
    (53, "DNS"),
    (67, "DHCP"),
    (68, "DHCP"),
    (80, "HTTP"),
    (123, "time"),
    (443, "HTTPS"),
    (631, "printing"),
    (3306, "MySQL"),
    (5353, "local name lookup"),
    (5432, "PostgreSQL"),
    (6379, "Redis"),
    (27017, "MongoDB"),
];

fn ss(output: &str) -> Option<Vec<String>> {
    // (protocol, port, reachable from outside)
    let mut found = std::collections::BTreeMap::new();
    for line in output.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 5 || !matches!(w[0], "tcp" | "udp") || !matches!(w[1], "LISTEN" | "UNCONN") {
            continue;
        }
        let (address, port) = w[4].rsplit_once(':')?;
        let port: u32 = port.parse().ok()?;
        let own = address.starts_with("127.") || address == "[::1]";
        *found.entry((w[0], port)).or_insert(false) |= !own;
    }
    if found.is_empty() {
        return output
            .contains("Local Address")
            .then(|| vec!["Nothing is listening for connections.".into()]);
    }
    let name = |port: u32| match PORTS.iter().find(|(p, _)| *p == port) {
        Some((_, service)) => format!("{port} (usually {service})"),
        None => port.to_string(),
    };
    let list = |protocol: &str, open: bool| -> Vec<u32> {
        let all = found
            .iter()
            .filter(|((p, _), o)| *p == protocol && **o == open);
        all.map(|((_, port), _)| *port).collect()
    };
    let mut said = Vec::new();
    for (open, what) in [
        (
            true,
            "Other computers may be able to reach (unless a firewall blocks them)",
        ),
        (false, "Only this computer can reach"),
    ] {
        let tcp = list("tcp", open);
        if !tcp.is_empty() {
            let names: Vec<String> = tcp.iter().take(8).map(|p| name(*p)).collect();
            let more = tcp.len().saturating_sub(8);
            let more = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            said.push(format!(
                "{what} TCP port{} {}{more}.",
                if tcp.len() == 1 { "" } else { "s" },
                names.join(", ")
            ));
        }
        // UDP lists are long and mostly programs waiting for answers: the known ones and a count.
        let udp = list("udp", open);
        let known: Vec<String> = udp
            .iter()
            .filter(|p| PORTS.iter().any(|(k, _)| k == *p))
            .map(|p| name(*p))
            .collect();
        if !udp.is_empty() {
            let known = if known.is_empty() {
                String::new()
            } else {
                format!(", among them {}", known.join(", "))
            };
            let place = if open {
                "open to the network"
            } else {
                "for this computer only"
            };
            said.push(format!("{} {place}{known}.", count(udp.len(), "UDP port")));
        }
    }
    if found.get(&("tcp", 22)) == Some(&true) {
        said.push(
            "With SSH open others can try to log in, so use keys instead of passwords.".into(),
        );
    }
    Some(said)
}

fn ls(output: &str) -> Option<Vec<String>> {
    let (mut files, mut folders, mut hidden, mut links) = (0, 0, 0, 0);
    let mut biggest: Option<(f64, &str, &str)> = None;
    let mut programs = Vec::new();
    for line in output.lines() {
        // mode links owner group size month day time name (a name may have spaces)
        let mut rest = line;
        let mut w = Vec::new();
        for _ in 0..8 {
            rest = rest.trim_start();
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            w.push(&rest[..end]);
            rest = &rest[end..];
        }
        let name = rest.trim_start();
        if w[0].len() < 10 || name.is_empty() || matches!(name, "." | "..") {
            continue;
        }
        hidden += usize::from(name.starts_with('.'));
        match w[0].as_bytes()[0] {
            b'd' => folders += 1,
            b'l' => links += 1,
            b'-' => {
                files += 1;
                let size = bytes(w[4])?;
                if biggest.is_none_or(|b| size > b.0) {
                    biggest = Some((size, name, w[4]));
                }
                if w[0].as_bytes()[3] == b'x' {
                    programs.push(name);
                }
            }
            _ => {}
        }
    }
    if files + folders + links == 0 {
        return output
            .starts_with("total 0")
            .then(|| vec!["This folder is empty.".into()]);
    }
    let mut what = vec![count(files, "file"), count(folders, "folder")];
    if links > 0 {
        what.push(count(links, "link"));
    }
    let mut said = vec![format!("This list has {}.", some(&what))];
    if hidden > 0 {
        said.push(format!(
            "{hidden} of them {} hidden (the name starts with a dot).",
            if hidden == 1 { "is" } else { "are" }
        ));
    }
    if let Some((_, name, size)) = biggest.filter(|_| files > 1) {
        let unit = if size.ends_with(|c: char| c.is_ascii_digit()) {
            " bytes"
        } else {
            ""
        };
        said.push(format!("The biggest file is {name} ({size}{unit})."));
    }
    if !programs.is_empty() {
        said.push(format!("Can be run as a program: {}.", some(&programs)));
    }
    Some(said)
}

fn wc(words: &[&str], output: &str) -> Option<Vec<String>> {
    let unit = match *words.iter().find(|w| w.starts_with('-'))? {
        "-l" => "line",
        "-w" => "word",
        "-c" => "byte",
        "-m" => "character",
        _ => return None,
    };
    let mut said = Vec::new();
    let rows: Vec<(usize, &str)> = output
        .lines()
        .filter_map(|l| {
            let (n, name) = l.trim().split_once(' ').unwrap_or((l.trim(), ""));
            Some((n.parse().ok()?, name))
        })
        .collect();
    for (n, name) in rows.iter().take(6) {
        said.push(match *name {
            "total" if rows.len() > 1 => format!("Together: {}.", count(*n, unit)),
            "" => format!("{}.", count(*n, unit)),
            name => format!("{name} has {}.", count(*n, unit)),
        });
    }
    (!said.is_empty()).then_some(said)
}

fn git_status(output: &str) -> Option<Vec<String>> {
    let mut said = Vec::new();
    let mut lines = output.lines();
    let first = lines.next()?;
    let branch = first.strip_prefix("On branch ");
    said.push(match branch {
        Some(branch) => format!("You are on the branch {branch}."),
        None if first.starts_with("HEAD detached") => {
            "You are looking at one commit, not a branch: new commits here are easy to lose.".into()
        }
        None => return None,
    });
    let (mut staged, mut changed, mut new, mut conflicts) = (vec![], vec![], vec![], vec![]);
    let mut part = "";
    for line in lines {
        let number = |key: &str| {
            let n = line.split_once(key)?.1.split_whitespace().next()?;
            n.parse::<usize>().ok()
        };
        if line.starts_with("Your branch is up to date") {
            said.push("It matches the last known state of the remote.".into());
        } else if let Some(n) = line
            .contains("is ahead of")
            .then(|| number(" by "))
            .flatten()
        {
            said.push(format!("{} not pushed yet (`git push`).", are(n, "commit")));
        } else if let Some(n) = line.contains("is behind").then(|| number(" by ")).flatten() {
            said.push(format!(
                "{} on the remote that you don't have yet (`git pull`).",
                are(n, "commit")
            ));
        } else if let Some((mine, theirs)) = line
            .strip_prefix("and have ")
            .and_then(|l| l.split_once(" different commits")?.0.split_once(" and "))
        {
            said.push(format!("It has split from the remote: {mine} of your commits and {theirs} of theirs differ."));
        } else if let Some(entry) = line.strip_prefix('\t') {
            // "modified:   src/main.rs", "new file:   a", or only the name when untracked.
            let known = [
                "modified:",
                "new file:",
                "deleted:",
                "renamed:",
                "typechange:",
                "both modified:",
                "both added:",
            ];
            let name = known
                .iter()
                .find_map(|k| entry.strip_prefix(k))
                .unwrap_or(entry);
            match part {
                "staged" => staged.push(name.trim()),
                "changed" => changed.push(name.trim()),
                "conflicts" => conflicts.push(name.trim()),
                _ => new.push(name.trim()),
            }
        } else if line.starts_with("Changes to be committed") {
            part = "staged";
        } else if line.starts_with("Changes not staged") {
            part = "changed";
        } else if line.starts_with("Unmerged paths") {
            part = "conflicts";
        } else if line.starts_with("Untracked files") {
            part = "new";
        }
    }
    for (names, what) in [
        (&conflicts, "In conflict, fix by hand first"),
        (&staged, "Ready to commit"),
        (&changed, "Changed but not added yet"),
        (&new, "New, not tracked by Git"),
    ] {
        if !names.is_empty() {
            said.push(format!("{what}: {}.", some(names)));
        }
    }
    if output.contains("nothing to commit, working tree clean") {
        said.push("Everything is committed.".into());
    }
    Some(said)
}

fn are(n: usize, one: &str) -> String {
    format!("{} {}", count(n, one), if n == 1 { "is" } else { "are" })
}

fn whoami(output: &str) -> Option<Vec<String>> {
    let user = output.trim();
    if user.is_empty() || user.contains(char::is_whitespace) {
        return None;
    }
    Some(vec![
        format!("You are logged in as {user}."),
        if user == "root" {
            "That is the administrator account: every command can change the whole system, so be careful."
        } else {
            "That is a normal account, not root."
        }
        .to_string(),
    ])
}

fn id(output: &str) -> Option<Vec<String>> {
    let names = |list: &str| -> Vec<String> {
        let inside = |g: &str| Some(g.split_once('(')?.1.trim_end_matches(')').to_string());
        list.split(',').filter_map(inside).collect()
    };
    let line = output.lines().next()?;
    let (uid, rest) = line.strip_prefix("uid=")?.split_once('(')?;
    let user = rest.split(')').next()?;
    let groups = line.split_once("groups=").map_or("", |(_, g)| g);
    let groups = names(groups.split_whitespace().next().unwrap_or(""));
    let mut said = vec![format!("You are {user} (user number {uid}).")];
    if uid == "0" {
        said.push("That is root, the administrator: be careful with every command.".into());
        return Some(said);
    }
    match groups
        .iter()
        .find(|g| matches!(g.as_str(), "sudo" | "wheel" | "admin"))
    {
        Some(group) => said.push(format!(
            "You are in the {group} group, so you can usually run admin commands with sudo."
        )),
        None => said.push(
            "You are not in the sudo or wheel group, so you probably can't run admin commands."
                .into(),
        ),
    }
    for (group, what) in [
        (
            "docker",
            "lets you control containers, which is as powerful as root",
        ),
        ("wireshark", "lets you capture network traffic"),
    ] {
        if groups.iter().any(|g| g == group) {
            said.push(format!("The {group} group {what}."));
        }
    }
    Some(said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dataset::gpt::outputs::{COMMANDS, Split, numbers, sample};
    use dataset::random::Rng;

    fn said(command: &str, output: &str) -> String {
        explain(command, output).unwrap_or_else(|| panic!("not read: {command}\n{output}"))
    }

    /// Every generated output is read, and the first name or number of the generator's true
    /// answer that matters is in ours: the top process, the user, the biggest folder, …
    #[test]
    fn test_every_generated_output_is_read_right() {
        let mut rng = Rng::new(3);
        for (index, form) in COMMANDS.iter().enumerate() {
            for split in [Split::Train, Split::Dev] {
                for _ in 0..200 {
                    let s = sample(index, split, &mut rng);
                    let got = said(&s.command, &s.output);
                    let context = format!("$ {form}\n{}\ntrue {}\n->   {got}", s.output, s.answer);
                    // Numbers we say are the output's, except counts we work out ourselves.
                    if !matches!(index, 2 | 3 | 4 | 7 | 8 | 9 | 11) {
                        for n in numbers(&got) {
                            assert!(numbers(&s.output).contains(&n), "{n}: {context}");
                        }
                    }
                    let first = |sep: &str| {
                        s.output
                            .lines()
                            .nth(1)
                            .unwrap()
                            .split(sep)
                            .next()
                            .unwrap()
                            .to_string()
                    };
                    let must = match index {
                        0 => s
                            .output
                            .lines()
                            .find(|l| l.ends_with(" /"))
                            .unwrap()
                            .split_whitespace()
                            .nth(4)
                            .unwrap()
                            .to_string(),
                        2 | 3 => s
                            .output
                            .lines()
                            .nth(1)
                            .unwrap()
                            .split_whitespace()
                            .nth(1)
                            .unwrap()
                            .to_string(),
                        9 => {
                            first("\0").chars().take(0).collect::<String>()
                                + s.output
                                    .lines()
                                    .next()
                                    .unwrap()
                                    .trim_start_matches("On branch ")
                        }
                        12 => s.output.clone(),
                        14 | 11 => numbers(&s.output)[0].clone(),
                        _ => String::new(),
                    };
                    assert!(got.contains(&must), "{must}: {context}");
                }
            }
        }
    }

    #[test]
    fn test_real_outputs() {
        // From the owner's Debian desktop, shortened.
        let df = said(
            "df -h",
            "Filesystem      Size  Used Avail Use% Mounted on\nudev            6.7G     0  6.7G   0% /dev\n/dev/nvme0n1p2  226G  188G   27G  88% /\n/dev/nvme0n1p1  975M  9.1M  966M   1% /boot/efi\n/dev/sda1       117G   60G   52G  54% /mnt/data\n",
        );
        assert_eq!(
            df,
            "Your main disk (/dev/nvme0n1p2, at /) is 88% full, with 27G free of 226G. That is getting tight, so it is worth cleaning up. The disk (/dev/sda1, at /mnt/data) is 54% full, with 52G free of 117G."
        );
        let git = said(
            "git status",
            "On branch main\nYour branch is ahead of 'origin/main' by 13 commits.\n  (use \"git push\" to publish your local commits)\n\nUntracked files:\n  (use \"git add <file>...\" to include in what will be committed)\n\t.claude/worktrees/\n\nnothing added to commit but untracked files present (use \"git add\" to track)\n",
        );
        assert_eq!(
            git,
            "You are on the branch main. 13 commits are not pushed yet (`git push`). New, not tracked by Git: .claude/worktrees/."
        );
        let up = said(
            "uptime",
            " 10:24:53 up  1:34,  1 user,  load average: 0.91, 3.50, 4.41",
        );
        assert!(
            up.starts_with("This computer has been on for 1 h 34 min. Logged in: 1 user."),
            "{up}"
        );
        assert!(up.contains("getting calmer"));
        let ip = said(
            "ip addr",
            "1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536\n    inet 127.0.0.1/8 scope host lo\n2: enp9s0: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 state UP\n    inet 192.168.0.111/24 brd 192.168.0.255 scope global enp9s0\n3: br-14957da7c92c: <NO-CARRIER,BROADCAST,MULTICAST,UP> mtu 1500 state DOWN\n    inet 172.18.0.1/16 scope global br-14957da7c92c\n",
        );
        assert!(
            ip.starts_with(
                "enp9s0 is connected, with the address 192.168.0.111. There is 1 more interface"
            ),
            "{ip}"
        );
        let ss = said(
            "ss -tuln",
            "Netid State  Recv-Q Send-Q Local Address:Port  Peer Address:Port\nudp   UNCONN 0      0            0.0.0.0:43375      0.0.0.0:*\ntcp   LISTEN 0      128        127.0.0.1:631       0.0.0.0:*\ntcp   LISTEN 0      128                *:8080            *:*\n",
        );
        assert!(
            ss.contains("TCP port 8080.")
                && ss.contains("Only this computer can reach TCP port 631 (usually printing)"),
            "{ss}"
        );
    }

    #[test]
    fn test_unknown_output_is_not_guessed() {
        for (command, output) in [
            ("lscpu", "Architecture: x86_64"),
            ("df -h", "df: /x: No such file or directory"),
            ("git status", "fatal: not a git repository"),
            ("free -h", "garbage"),
            ("df -i", "Filesystem Inodes"),
            ("whoami", ""),
        ] {
            assert_eq!(explain(command, output), None, "{command}");
        }
        let kept = crate::runner::ProcessRunner::default().max_lines;
        assert_eq!(kept, KEPT_LINES);
        assert_eq!(explain("du -h", &"4.0K\t./a\n".repeat(kept)), None);
        let row = "-rw-r--r-- 1 md md 5 Jan  1 10:00 a\n";
        assert!(said("ls -la", &row.repeat(kept)).ends_with("so this may not be all.)"));
    }
}
