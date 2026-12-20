// What a command does, part by part (add-explain): answer `?` at "Run this?", or type
// `explain <command>`. Cyore can only run the programs on its allowlist, so a small built-in
// table can describe each of them and their usual options, offline and instantly. Anything not in
// the table is named honestly ("an option of ls; see `man ls`").

/// One line per program: what it does.
const PROGRAMS: &[(&str, &str)] = &[
    ("ls", "lists the files in a folder"),
    ("pwd", "prints the folder you are in"),
    ("cat", "prints a file"),
    ("head", "prints the first lines of a file"),
    ("tail", "prints the last lines of a file"),
    ("wc", "counts the lines, words and bytes of a file"),
    ("file", "guesses what kind of file it is"),
    ("stat", "shows a file's size, owner, permissions and dates"),
    ("sha256sum", "computes a file's SHA-256 checksum"),
    ("find", "searches for files by name, below a folder"),
    ("grep", "searches for text inside files"),
    ("du", "measures how much disk space a folder uses"),
    ("mkdir", "creates a folder"),
    ("touch", "creates an empty file (or updates its date)"),
    ("df", "shows how full each disk is"),
    ("free", "shows how much memory is used and free"),
    ("lsblk", "lists the disks and their partitions"),
    ("findmnt", "lists the mounted file systems"),
    ("uname", "shows the operating system and kernel"),
    ("hostname", "prints this machine's name"),
    ("uptime", "shows how long the machine has been running"),
    ("whoami", "prints your user name"),
    ("date", "prints the date and time"),
    ("cal", "prints a calendar"),
    ("lscpu", "describes the processor"),
    ("nproc", "prints how many processor cores there are"),
    ("ps", "lists the running programs (processes)"),
    ("pgrep", "finds running programs by name"),
    ("who", "lists who is logged in"),
    ("env", "prints the environment variables"),
    ("printenv", "prints environment variables"),
    ("which", "shows where a program is installed"),
    ("ip", "shows network addresses and routes"),
    ("ping", "checks whether a host answers over the network"),
    ("ss", "lists network connections and listening ports"),
    ("getent", "looks up a host name (DNS and /etc/hosts)"),
    ("git", "works with a git repository"),
    ("strings", "prints the readable text found inside a file"),
    ("hexdump", "shows a file's bytes in hexadecimal"),
    ("md5sum", "computes a file's MD5 checksum"),
    (
        "exiftool",
        "reads the metadata inside a photo or document (camera, place, dates)",
    ),
    (
        "readelf",
        "describes a Linux program file (its header, architecture, entry point)",
    ),
    (
        "binwalk",
        "finds files and data hidden or packed inside another file (firmware)",
    ),
    (
        "lynis",
        "audits this system's security and suggests hardening steps",
    ),
    ("clamscan", "scans files for viruses and malware (ClamAV)"),
    ("last", "lists recent logins"),
    ("id", "shows your user id and the groups you are in"),
    (
        "searchsploit",
        "searches a local offline copy of Exploit-DB for known exploits",
    ),
    ("cp", "copies files"),
    ("mv", "moves or renames files"),
    ("cargo", "builds, tests or runs a Rust project"),
    (
        "lightpanda",
        "a small headless browser that reads a web page as text",
    ),
    (
        "man",
        "shows a program's manual (here as plain text, to learn its commands)",
    ),
    (
        "pdftotext",
        "prints the text of a PDF (here to the screen, to keep what it says)",
    ),
    (
        "unzip",
        "prints a file from inside a zip archive (here a document's text part; nothing is extracted)",
    ),
    (
        "readtext",
        "Cyore's built-in reader of a text, Markdown or HTML file, for its library (read-only)",
    ),
    (
        "portscan",
        "Cyore's built-in port scanner (TCP connect scan)",
    ),
    (
        "netscan",
        "Cyore's built-in scanner that finds devices on a network",
    ),
    (
        "whois",
        "Cyore's built-in lookup of who registered a domain or IP block",
    ),
    (
        "beewave",
        "Cyore's built-in read-only reader of a BeeWave board's serial debug log",
    ),
    (
        "folders",
        "Cyore's built-in tree of a folder's folders and files, two levels deep (read-only)",
    ),
    (
        "packages",
        "Cyore's built-in count of installed software per package manager (read-only)",
    ),
];

/// Options, per program: (program, option, meaning).
const OPTIONS: &[(&str, &str, &str)] = &[
    ("ls", "-l", "long list: permissions, owner, size, date"),
    ("ls", "-a", "include hidden files (names starting with .)"),
    ("ls", "-h", "sizes in K, M, G instead of bytes"),
    ("ls", "-S", "sort by size, biggest first"),
    ("ls", "-t", "sort by time, newest first"),
    ("ls", "-r", "reverse the order"),
    ("ls", "-R", "go into subfolders too"),
    ("head", "-n", "how many lines (the number after it)"),
    ("tail", "-n", "how many lines (the number after it)"),
    ("tail", "-f", "keep following the file as it grows"),
    ("wc", "-l", "count lines only"),
    ("wc", "-w", "count words only"),
    ("cat", "-n", "number the lines"),
    (
        "grep",
        "-r",
        "search every file in the folder and its subfolders",
    ),
    ("grep", "-n", "show line numbers"),
    ("grep", "-i", "ignore upper/lower case"),
    ("grep", "-l", "show only the names of matching files"),
    (
        "find",
        "-name",
        "match file names against the pattern after it",
    ),
    (
        "find",
        "-type",
        "only files (f) or folders (d) (the letter after it)",
    ),
    (
        "find",
        "-size",
        "files of this size: +100M means more than 100 MB (the value after it)",
    ),
    (
        "find",
        "-mtime",
        "changed this many days ago: -1 means in the last day (the value after it)",
    ),
    ("find", "-empty", "only empty files"),
    (
        "du",
        "-d",
        "how many folder levels deep (the number after it)",
    ),
    ("git", "show", "a commit and its changes"),
    (
        "git",
        "--stat",
        "which files changed and how much, not the full changes",
    ),
    ("git", "HEAD", "the commit you are on"),
    ("git", "--", "what follows is a file name, not an option"),
    ("git", "tag", "the tags (named versions)"),
    ("git", "shortlog", "commits grouped by author"),
    (
        "git",
        "-sn",
        "only the number of commits per author, most first",
    ),
    ("git", "stash", "work put aside without committing"),
    ("git", "list", "list them"),
    ("git", "-n", "how many commits (the number after it)"),
    ("du", "-s", "one total instead of every subfolder"),
    ("du", "-h", "sizes in K, M, G"),
    ("df", "-h", "sizes in K, M, G"),
    ("df", "-i", "count inodes (file slots) instead of bytes"),
    ("free", "-h", "sizes in K, M, G"),
    (
        "mkdir",
        "-p",
        "also create missing parent folders; no error if it exists",
    ),
    (
        "uname",
        "-a",
        "everything: kernel, machine, operating system",
    ),
    ("uname", "-r", "the kernel version"),
    (
        "ps",
        "aux",
        "every process of every user, with CPU and memory use",
    ),
    ("ps", "--sort=-%cpu", "busiest processor users first"),
    ("ps", "--sort=-%mem", "biggest memory users first"),
    ("pgrep", "-a", "show the full command line"),
    ("ping", "-c", "how many pings (the number after it)"),
    (
        "ss",
        "-tuln",
        "TCP and UDP, listening ports, numbers not names",
    ),
    ("ip", "addr", "the network addresses of this machine"),
    ("ip", "route", "where network traffic is sent"),
    ("ip", "link", "the network cards and whether each is up"),
    (
        "grep",
        "-c",
        "count the matching lines instead of showing them",
    ),
    ("date", "+%Z", "only the time zone"),
    (
        "hexdump",
        "-C",
        "hex bytes with the readable text beside them",
    ),
    (
        "hexdump",
        "-n",
        "only this many bytes (the number after it)",
    ),
    ("readelf", "-h", "only the file header"),
    ("lynis", "audit", "run an audit"),
    ("lynis", "system", "of this whole system"),
    ("clamscan", "-r", "go into subfolders too"),
    ("clamscan", "-i", "only list infected files"),
    ("last", "-n", "how many logins (the number after it)"),
    (
        "searchsploit",
        "--cve",
        "entries for this CVE id (the id after it)",
    ),
    (
        "searchsploit",
        "-t",
        "match the exploit title only, not the file path",
    ),
    ("searchsploit", "-j", "output as JSON for scripts"),
    (
        "searchsploit",
        "-w",
        "show exploit-db.com links instead of local paths",
    ),
    (
        "find",
        "-perm",
        "files with these permission bits: -4000 setuid, -0002 writable by anyone (the value after it)",
    ),
    (
        "ss",
        "-tunp",
        "TCP and UDP connections, numbers not names, with the program using each",
    ),
    ("getent", "hosts", "look up a host name"),
    (
        "cp",
        "-n",
        "never overwrite an existing file (Cyore always adds it)",
    ),
    ("cp", "-v", "list each file copied (Cyore always adds it)"),
    ("cp", "-r", "copy folders with everything in them"),
    ("cp", "-R", "copy folders with everything in them"),
    ("cp", "-p", "keep dates and permissions"),
    (
        "mv",
        "-n",
        "never overwrite an existing file (Cyore always adds it)",
    ),
    ("mv", "-v", "list each file moved (Cyore always adds it)"),
    ("git", "status", "which files changed and what is staged"),
    ("git", "log", "the history of commits"),
    ("git", "diff", "the changes not yet committed"),
    ("git", "branch", "the branches"),
    ("git", "remote", "the remote repositories"),
    ("git", "clone", "download a repository"),
    ("git", "pull", "download and merge new commits"),
    ("git", "push", "upload your commits"),
    ("git", "fetch", "download new commits without merging"),
    ("git", "add", "stage files for the next commit"),
    ("git", "commit", "save the staged changes as a commit"),
    ("git", "--oneline", "one line per commit"),
    ("git", "-v", "more detail"),
    ("cargo", "build", "compile the project"),
    ("cargo", "test", "run the tests"),
    ("cargo", "run", "compile and run the program"),
    ("cargo", "check", "check the code without building"),
    ("cargo", "fmt", "format the code"),
    ("cargo", "clippy", "lint the code"),
    ("cargo", "--release", "optimised build"),
    ("lightpanda", "fetch", "load one page"),
    (
        "lightpanda",
        "--obey-robots",
        "respect the site's rules for bots",
    ),
    (
        "lightpanda",
        "--block-private-networks",
        "never open addresses on your own network",
    ),
    ("lightpanda", "--dump", "print the page (here: as Markdown)"),
];

/// What `program` does, as a short sentence starting with a capital ("Lists the files in a
/// folder"), for the line under a tool call.
pub fn describe(program: &str) -> Option<String> {
    let (_, what) = PROGRAMS.iter().find(|(p, _)| *p == program)?;
    let mut chars = what.chars();
    let first = chars.next()?.to_uppercase().collect::<String>();
    Some(first + chars.as_str())
}

/// Is `program` one Cyore can describe?
pub fn knows(program: &str) -> bool {
    PROGRAMS.iter().any(|(p, _)| *p == program)
}

/// The command in `explain <command>` or `what does <command> do`, if `step` asks that about a
/// program Cyore knows ("explain ls -la", "what does df -h do?").
pub fn asked_command(step: &str) -> Option<String> {
    let step = step.trim().trim_end_matches('?').trim();
    let lower = step.to_ascii_lowercase();
    let command = if lower.starts_with("explain ") {
        &step["explain ".len()..]
    } else if lower.starts_with("what does ") && lower.ends_with(" do") {
        &step["what does ".len()..step.len() - " do".len()]
    } else {
        return None;
    };
    let command = command.trim().trim_matches('`');
    let program = command.split_whitespace().next()?;
    knows(program).then(|| command.to_string())
}

/// `explain <command>` / `what does <command> do`: the explanation, nothing runs.
pub struct ExplainTool;

impl crate::tools::Tool for ExplainTool {
    fn name(&self) -> &str {
        "explain"
    }
    fn help(&self) -> &str {
        "explain <command> (or answer ? before running one): what each part of a command does; runs nothing"
    }
    fn claims(&self, step: &str) -> bool {
        asked_command(step).is_some()
    }
    fn decide(&self, step: &str, _: &crate::memory::Memory) -> crate::tools::Decision {
        crate::tools::Decision::Say(match asked_command(step) {
            Some(command) => explain(&command),
            None => "Usage: explain <command>, e.g. explain ls -la".to_string(),
        })
    }
}

/// A command explained, one line per part.
pub fn explain(command: &str) -> String {
    let words: Vec<String> = command
        .split_whitespace()
        .map(crate::quoting::display)
        .collect();
    let Some((program, args)) = words.split_first() else {
        return "There is nothing to explain.".to_string();
    };
    let mut lines = vec![match PROGRAMS.iter().find(|(p, _)| p == program) {
        Some((_, what)) => format!("{program}: {what}"),
        None => format!("{program}: not a program Cyore knows"),
    }];
    let mut previous_wanted_value = false;
    for arg in args {
        let known = OPTIONS
            .iter()
            .find(|(p, o, _)| p == program && o == arg)
            .map(|(_, _, meaning)| *meaning);
        let line = match known {
            Some(meaning) => {
                // "-n 20", "-c 4", "-name x": the next word is this option's value.
                previous_wanted_value = meaning.contains("after it");
                format!("  {arg}: {meaning}")
            }
            None if previous_wanted_value => {
                previous_wanted_value = false;
                format!("  {arg}: the value for the option before it")
            }
            None if arg.starts_with("--") || (arg.starts_with('-') && arg.len() > 1) => {
                // Combined short options: -la = -l -a.
                let letters: Vec<String> = arg[1..].chars().map(|c| format!("-{c}")).collect();
                let meanings: Vec<String> = letters
                    .iter()
                    .filter_map(|l| {
                        OPTIONS
                            .iter()
                            .find(|(p, o, _)| p == program && o == l)
                            .map(|(_, o, m)| format!("{o} {m}"))
                    })
                    .collect();
                if !arg.starts_with("--") && meanings.len() == letters.len() {
                    format!("  {arg}: {}", meanings.join("; "))
                } else {
                    format!("  {arg}: an option of {program} (see `man {program}`)")
                }
            }
            None if arg.starts_with("http://") || arg.starts_with("https://") => {
                format!("  {arg}: the web address")
            }
            None => format!("  {arg}: a value (a file, folder, name or number)"),
        };
        lines.push(line);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_explain() {
        let text = explain("ls -la src");
        assert!(
            text.starts_with("ls: lists the files in a folder"),
            "{text}"
        );
        assert!(text.contains("-la: -l long list"), "{text}");
        assert!(text.contains("-a include hidden files"), "{text}");
        assert!(text.contains("src: a value"), "{text}");
        let text = explain("head -n 20 notes.txt");
        assert!(text.contains("-n: how many lines"), "{text}");
        assert!(
            text.contains("20: the value for the option before it"),
            "{text}"
        );
        assert!(explain("ls --color").contains("an option of ls"));
        assert!(explain("frob").contains("not a program Cyore knows"));
        assert!(explain("").contains("nothing"));
    }

    #[test]
    fn test_asked_command() {
        assert_eq!(asked_command("explain ls -la").as_deref(), Some("ls -la"));
        assert_eq!(
            asked_command("What does `df -h` do?").as_deref(),
            Some("df -h")
        );
        // Not about a program Cyore knows: left to the help topics or the model.
        assert_eq!(asked_command("explain the web tool"), None);
        assert_eq!(asked_command("explain black holes"), None);
        assert_eq!(asked_command("what does PATH contain"), None);
    }

    /// Every allowlisted program and built-in has a description.
    #[test]
    fn test_every_program_is_described() {
        let windows = crate::safety::WINDOWS_PROGRAMS;
        for program in crate::safety::ALLOWLIST
            .iter()
            .chain(crate::safety::BUILTINS)
            .filter(|p| !windows.contains(p))
        {
            assert!(PROGRAMS.iter().any(|(p, _)| p == program), "{program}");
        }
    }
}
