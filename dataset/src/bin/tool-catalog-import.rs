// Build dataset/external/tool-catalog.txt from the local, permissively-licensed CLI command
// datasets in data/external/ (add-tool-catalog-learning).
//
//   make tool-catalog-import
//
// Sources (no network access):
//   - darkknight25/KALI_LINUX_TOOLKIT_DATASET (MIT)
//   - RISys-Lab/KaliBench train split (CC-BY-4.0, ACCURATE verdict only)
//   - Sakib323/kali-command (MIT)
//
// Output reuses the `dataset::learned` format (`[tool]` sections with `phrase = command`), so
// the agent parses it lazily on demand with zero new parser code or dependencies.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dataset::learned::{LearnedTool, is_tool_name, normalise, render};
use serde_json::Value;

const OUT_PATH: &str = "dataset/external/tool-catalog.txt";
const KALI_TOOLKIT_PATH: &str = "data/external/kali-toolkit/KALI_LINUX_TOOLS_DATASET.jsonl";
const KALIBENCH_PATH: &str = "data/external/kalibench/train.jsonl";
const SAKIB_PATH: &str = "data/external/sakib-kali-command/kali-command.json";

/// Keep the embedded catalog compact and readable while still covering rich tools like nmap.
const MAX_FORMS_PER_TOOL: usize = 40;
const MAX_PHRASE_LEN: usize = 120;

/// Programs that match `agent/src/safety.rs` (`BLOCKED_PROGRAMS` + `NEVER_LEARN`).
/// Duplicated here because `agent` depends on `dataset`, not the other way around.
const EXCLUDED_PROGRAMS: &[&str] = &[
    // BLOCKED_PROGRAMS
    "rm",
    "mkfs",
    "dd",
    "shutdown",
    "reboot",
    "halt",
    "poweroff",
    "sudo",
    "su",
    // NEVER_LEARN
    "cyore",
    "sh",
    "bash",
    "zsh",
    "dash",
    "fish",
    "ksh",
    "csh",
    "tcsh",
    "busybox",
    "pwsh",
    "powershell",
    "cmd",
    "python",
    "python2",
    "python3",
    "perl",
    "ruby",
    "node",
    "nodejs",
    "php",
    "lua",
    "tclsh",
    "awk",
    "gawk",
    "mawk",
    "osascript",
    "deno",
    "bun",
    "doas",
    "pkexec",
    "runuser",
    "sudoedit",
    "env",
    "xargs",
    "nohup",
    "nice",
    "ionice",
    "timeout",
    "time",
    "watch",
    "setsid",
    "chroot",
    "unshare",
    "nsenter",
    "script",
    "expect",
    "exec",
    "eval",
    "parallel",
    "flock",
    "stdbuf",
    "taskset",
    "firejail",
    "apt",
    "apt-get",
    "dpkg",
    "pip",
    "pip3",
    "pipx",
    "npm",
    "npx",
    "yarn",
    "pnpm",
    "snap",
    "flatpak",
    "brew",
    "dnf",
    "yum",
    "pacman",
    "zypper",
    "apk",
    "make",
    "gem",
    "go",
    "systemctl",
    "service",
    "crontab",
    "at",
    "batch",
    "launchctl",
    // Debuggers and tracers
    "gdb",
    "lldb",
    "strace",
    "ltrace",
    // REMOTE_SHELLS (what follows the destination runs on another machine unchecked)
    "ssh",
    "rsh",
    "rlogin",
    "telnet",
    "mosh",
    "sshpass",
];

/// Generic English words that show up as the first token of prose rather than a real binary.
const NON_TOOL_WORDS: &[&str] = &[
    "use", "run", "custom", "analyze", "install", "check", "find", "show", "list", "java", "open",
    "start", "stop", "set", "get", "echo", "print", "test", "example",
];

fn allowed_tool(name: &str) -> bool {
    !name.is_empty()
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && is_tool_name(name)
        && !name.starts_with("mkfs.")
        && !EXCLUDED_PROGRAMS.contains(&name)
        && !NON_TOOL_WORDS.contains(&name)
}

/// Map a known `<placeholder>` token to a Cyore dataset slot pool name.
fn map_placeholder(inner: &str) -> Option<&'static str> {
    let key = inner.to_ascii_lowercase().replace('_', "-");
    match key.as_str() {
        "target-ip" | "target-host" | "target" | "ip" | "ip-address" | "host" | "hostname"
        | "domain" | "server" | "remote-host" | "victim-ip" | "target-ipv6" => Some("host"),
        "url" | "target-url" | "website" | "site" => Some("url"),
        "file" | "filename" | "file-name" | "filepath" | "input-file" | "output-file"
        | "wordlist" | "password-file" | "passwords" | "hash-file" | "hashfile" | "pcap"
        | "pcap-file" | "capture-file" | "cert" | "keyfile" | "script-file" => Some("file"),
        "dir" | "directory" | "folder" | "path" | "output-dir" => Some("dir"),
        "pattern" | "regex" | "query" | "search" => Some("pattern"),
        "text" | "string" | "message" | "username" | "user" | "password" | "pass"
        | "script-name" | "keyword" => Some("text"),
        "port" | "port-number" | "count" | "number" | "threads" => Some("count"),
        "process" | "pid" => Some("process"),
        "program" | "tool" | "command" => Some("program"),
        _ => None,
    }
}

/// Convert safe `<placeholder>` tokens inside `raw_cmd` into Cyore `{slot}` placeholders and
/// reject commands with shell syntax, raw braces, multi-line text, or unmapped `<...>`.
fn clean_command(raw_cmd: &str) -> Option<(String, Vec<&'static str>)> {
    let cmd = raw_cmd.trim();
    if cmd.is_empty() || cmd.contains(['\n', '\r', '{', '}']) {
        return None;
    }
    let mut out = String::with_capacity(cmd.len());
    let mut slots: Vec<&'static str> = Vec::new();
    let mut rest = cmd;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('>')?;
        let inner = &after[..close];
        // Reject redirections or weird nested tokens; only accept clean placeholder words.
        if inner.is_empty()
            || !inner
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return None;
        }
        let slot = map_placeholder(inner)?;
        // Each slot name may appear at most once in a Cyore form placeholder pattern.
        if slots.contains(&slot) {
            return None;
        }
        slots.push(slot);
        out.push('{');
        out.push_str(slot);
        out.push('}');
        rest = &after[close + 1..];
    }
    out.push_str(rest);

    // After removing valid `<placeholder>` tokens, refuse any shell metacharacter.
    if out
        .chars()
        .any(|c| matches!(c, '|' | '>' | '<' | ';' | '&' | '`' | '$' | '(' | ')'))
    {
        return None;
    }
    // Also refuse commands containing `=` inside a phrase-like value? No, flags like `--script=vuln`
    // are normal; just normalize runs of whitespace.
    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    Some((collapsed, slots))
}

/// Normalize a description/instruction into a short, readable learned-tool phrase that names
/// the tool (so `SkillStore::closest` can match it) and contains every `{slot}` used in the
/// command (so `shortcuts::placeholder_problem` and `dataset::validate::prepare_learned` pass).
fn clean_phrase(tool: &str, raw_phrase: &str, slots: &[&'static str]) -> Option<String> {
    // Strip existing `{` / `}` / `=` so phrases always round-trip cleanly through `learned::parse`.
    let cleaned: String = raw_phrase
        .chars()
        .map(|c| match c {
            '{' | '}' | '=' => ' ',
            '\n' | '\r' | '\t' => ' ',
            _ => c,
        })
        .collect();
    let mut phrase = normalise(&cleaned);
    if phrase.is_empty() {
        return None;
    }
    // Remove trailing parenthetical clutter or truncate on a word boundary.
    if phrase.len() > MAX_PHRASE_LEN {
        let mut limit = MAX_PHRASE_LEN;
        while !phrase.is_char_boundary(limit) {
            limit -= 1;
        }
        let cut = phrase[..limit].rfind(' ').unwrap_or(limit);
        phrase.truncate(cut);
        phrase = normalise(&phrase);
    }
    if phrase.is_empty() {
        return None;
    }
    let has_tool = phrase
        .split_whitespace()
        .any(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-') == tool);
    if !has_tool {
        phrase = format!("{tool} {phrase}");
    }
    for slot in slots {
        let marker = format!("{{{slot}}}");
        if !phrase.contains(&marker) {
            let prep = match *slot {
                "host" => "on",
                "url" => "at",
                "file" => "for",
                "dir" => "in",
                "count" => "with",
                _ => "for",
            };
            phrase.push(' ');
            phrase.push_str(prep);
            phrase.push(' ');
            phrase.push_str(&marker);
        }
    }
    Some(phrase)
}

#[derive(Default)]
struct Collector {
    by_tool: BTreeMap<String, Vec<(String, String)>>,
    seen_commands: BTreeMap<String, BTreeSet<String>>,
    seen_phrases: BTreeMap<String, BTreeSet<String>>,
    skipped: usize,
}

impl Collector {
    fn add(&mut self, declared_tool: Option<&str>, raw_phrase: &str, raw_command: &str) {
        let Some((command, slots)) = clean_command(raw_command) else {
            self.skipped += 1;
            return;
        };
        let Some(first) = command.split_whitespace().next() else {
            self.skipped += 1;
            return;
        };
        let tool = first.to_ascii_lowercase();
        if !allowed_tool(&tool) {
            self.skipped += 1;
            return;
        }
        // Reject KaliBench-style mismatch where declared tool != actual command binary.
        if let Some(expected) = declared_tool
            && !expected.is_empty()
            && expected.to_ascii_lowercase() != tool
            && !tool.starts_with(&expected.to_ascii_lowercase())
        {
            self.skipped += 1;
            return;
        }
        // Keep the command's program name lowercase only if it was already lowercase.
        if first != tool {
            self.skipped += 1;
            return;
        }
        let forms = self.by_tool.entry(tool.clone()).or_default();
        if forms.len() >= MAX_FORMS_PER_TOOL {
            return;
        }
        let Some(phrase) = clean_phrase(&tool, raw_phrase, &slots) else {
            self.skipped += 1;
            return;
        };
        let cmds = self.seen_commands.entry(tool.clone()).or_default();
        let phrases = self.seen_phrases.entry(tool).or_default();
        if !cmds.insert(command.clone()) {
            return;
        }
        if !phrases.insert(phrase.clone()) {
            // Keep the command unique with a short suffix? No — skip exact phrase collision so
            // phrases remain natural.
            cmds.remove(&command);
            return;
        }
        forms.push((phrase, command));
    }

    fn into_tools(self) -> Vec<LearnedTool> {
        self.by_tool
            .into_iter()
            .filter(|(_, forms)| !forms.is_empty())
            .map(|(name, forms)| LearnedTool { name, forms })
            .collect()
    }
}

fn load_kali_toolkit(path: &Path, collector: &mut Collector) -> Result<usize, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut rows = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?;
        let Some(cmd) = v.get("command").and_then(Value::as_str) else {
            continue;
        };
        let Some(desc) = v.get("description").and_then(Value::as_str) else {
            continue;
        };
        collector.add(None, desc, cmd);
        rows += 1;
    }
    Ok(rows)
}

fn load_kalibench(path: &Path, collector: &mut Collector) -> Result<usize, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut rows = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?;
        let verdict = v
            .pointer("/model_verification/model_output/verdict")
            .and_then(Value::as_str);
        if !matches!(verdict, None | Some("ACCURATE")) {
            continue;
        }
        let Some(tool) = v.get("tool_name").and_then(Value::as_str) else {
            continue;
        };
        let Some(cmd) = v.get("ground_truth_command").and_then(Value::as_str) else {
            continue;
        };
        let Some(query) = v.get("query").and_then(Value::as_str) else {
            continue;
        };
        collector.add(Some(tool), query, cmd);
        rows += 1;
    }
    Ok(rows)
}

fn load_sakib(path: &Path, collector: &mut Collector) -> Result<usize, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let items: Vec<Value> =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut rows = 0;
    for v in items {
        let Some(cmd) = v.get("command").and_then(Value::as_str) else {
            continue;
        };
        let Some(instr) = v.get("instruction").and_then(Value::as_str) else {
            continue;
        };
        collector.add(None, instr, cmd);
        rows += 1;
    }
    Ok(rows)
}

fn write_catalog(out: &Path, tools: &[LearnedTool]) -> Result<(), String> {
    let mut text = String::from(
        "# Cyore built-in tool command catalog (generated by make tool-catalog-import)\n\
         # Sources: darkknight25/KALI_LINUX_TOOLKIT_DATASET (MIT),\n\
         #          RISys-Lab/KaliBench train split (CC-BY-4.0),\n\
         #          Sakib323/kali-command (MIT).\n",
    );
    let body = render(tools);
    // Drop the default header line from `render` so our source attribution stays at the top.
    if let Some((_, rest)) = body.split_once('\n') {
        text.push_str(rest);
    } else {
        text.push_str(&body);
    }
    let tmp = out.with_extension("txt.tmp");
    fs::write(&tmp, text)
        .and_then(|_| fs::rename(&tmp, out))
        .map_err(|e| format!("could not write {}: {e}", out.display()))
}

fn run() -> Result<(), String> {
    let mut collector = Collector::default();
    let kt_rows = load_kali_toolkit(Path::new(KALI_TOOLKIT_PATH), &mut collector)?;
    let kb_rows = load_kalibench(Path::new(KALIBENCH_PATH), &mut collector)?;
    let sk_rows = load_sakib(Path::new(SAKIB_PATH), &mut collector)?;
    let skipped = collector.skipped;
    let tools = collector.into_tools();
    let total_forms: usize = tools.iter().map(|t| t.forms.len()).sum();
    let out = PathBuf::from(OUT_PATH);
    write_catalog(&out, &tools)?;
    println!(
        "tool-catalog-import: read {kt_rows} kali-toolkit + {kb_rows} kalibench + {sk_rows} sakib rows"
    );
    println!(
        "tool-catalog-import: wrote {total_forms} forms across {} tools to {} (skipped {skipped})",
        tools.len(),
        out.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tool-catalog-import: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_command_placeholders_and_shell_rejection() {
        let (cmd, slots) = clean_command("nmap -sV <target-IP>").unwrap();
        assert_eq!(cmd, "nmap -sV {host}");
        assert_eq!(slots, vec!["host"]);

        assert!(clean_command("nmap -sV 192.168.1.1 | grep open").is_none());
        assert!(clean_command("nmap -sV 192.168.1.1; id").is_none());
        assert!(clean_command("nmap -sV $(cat hosts)").is_none());
        assert!(clean_command("nmap -sV <unknown-weird-placeholder>").is_none());
        assert!(clean_command("nmap <target-IP> <target-host>").is_none());
        assert!(clean_command("nmap -sV 192.168.1.1\necho hi").is_none());
    }

    #[test]
    fn test_clean_phrase_adds_tool_and_slots() {
        let phrase = clean_phrase("nmap", "Conduct a service version scan.", &["host"]).unwrap();
        assert_eq!(phrase, "nmap conduct a service version scan on {host}");
    }

    #[test]
    fn test_collector_skips_excluded_and_deduplicates() {
        let mut c = Collector::default();
        c.add(None, "run bash script", "bash foo.sh");
        c.add(None, "run sudo command", "sudo nmap 127.0.0.1");
        c.add(None, "debug binary", "gdb ./a.out");
        c.add(None, "service scan", "nmap -sV 127.0.0.1");
        c.add(None, "duplicate service scan", "nmap -sV 127.0.0.1");
        let tools = c.into_tools();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "nmap");
        assert_eq!(tools[0].forms.len(), 1);
    }

    #[test]
    fn test_written_format_round_trips_through_learned_parse() {
        let mut c = Collector::default();
        c.add(None, "scan target", "nmap -sV <target-IP>");
        let tools = c.into_tools();
        let (parsed, warnings) = dataset::learned::parse(&render(&tools));
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(parsed, tools);
    }
}
