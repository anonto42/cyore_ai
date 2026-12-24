// Explained command outputs for the GPT corpus (add-tiny-gpt).
//
// After Cyore runs `df -h`, a person often asks "what does this mean?". The tiny GPT should
// answer from the output on screen: "Your main disk (/) is 83% full: 40G of 234G is free."
//
// Why synthetic outputs? Real captured outputs would be few, would all come from one machine,
// and might leak private names and addresses. A seeded generator instead writes as many
// realistic outputs as we like (real column headers, aligned like the real tool), with values
// that vary from sample to sample.
//
// Why compute the explanation from the same values? A model with about two million parameters
// cannot know how full *your* disk is; the only honest way to answer is to COPY the numbers from
// the output. If the training answers were written by hand, or guessed, the model would learn
// to invent plausible numbers (hallucinate). Here every generator first picks the values, then
// prints the output AND builds the answer from those very values, so each answer is true by
// construction. `faithful` checks it: every number in an answer must appear in the output.
// Counts the generator works out itself ("five files") are spelled as words for that reason.
//
// Train and dev use different names (hosts, users, programs, folders, interfaces …) and
// different value ranges, so a good dev score means the model copies, not that it remembers.

use std::collections::HashSet;
use std::sync::OnceLock;

use crate::random::Rng;

/// Train and dev use different value ranges and names, so dev measures real copying, not memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Split {
    Train,
    Dev,
}

/// One explained output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    /// The command that "ran", exactly as Cyore runs it (a catalog command form).
    pub command: String,
    /// Its output, realistic, columns aligned like the real tool, without a trailing newline.
    pub output: String,
    /// The user's follow-up question ("what does this mean?", "is that bad?" …).
    pub question: String,
    /// Cyore's answer: 1–3 short plain sentences. Every number in it appears in `output`.
    pub answer: String,
}

/// The commands covered, as catalog command forms (dataset/src/catalog.rs). `{file}` is filled
/// with a file name by the generator.
pub const COMMANDS: &[&str] = &[
    "df -h",
    "free -h",
    "ps aux --sort=-%cpu",
    "ps aux --sort=-%mem",
    "ls -la",
    "du -h -d 1 .",
    "uptime",
    "ip addr",
    "ss -tuln",
    "git status",
    "uname -a",
    "nproc",
    "whoami",
    "id",
    "wc -l {file}",
    "lsblk",
];

/// Longest answer we generate, in bytes: short enough for the model's context and for a reader.
const MAX_ANSWER: usize = 300;

/// A random sample for one of COMMANDS (by index), for the given split.
///
/// Panics if `index >= COMMANDS.len()` (a programming error, never user input).
pub fn sample(index: usize, split: Split, rng: &mut Rng) -> Sample {
    let explained = match index {
        0 => df(split, rng),
        1 => free(split, rng),
        2 => ps(split, rng, true),
        3 => ps(split, rng, false),
        4 => ls_la(split, rng),
        5 => du(split, rng),
        6 => uptime(split, rng),
        7 => ip_addr(split, rng),
        8 => ss(split, rng),
        9 => git_status(split, rng),
        10 => uname(split, rng),
        11 => nproc(split, rng),
        12 => whoami(split, rng),
        13 => id(split, rng),
        14 => wc_l(split, rng),
        15 => lsblk(split, rng),
        _ => panic!(
            "outputs::sample: command index {index} is out of range (0..{})",
            COMMANDS.len()
        ),
    };
    // Half the time a general follow-up, half the time one that fits this command.
    let question = if rng.chance(0.5) {
        *rng.choose(GENERAL_QUESTIONS)
    } else {
        *rng.choose(explained.questions)
    };
    Sample {
        command: explained.command,
        output: explained.output,
        question: question.to_string(),
        answer: explained.answer,
    }
}

/// Every number in a text, as written: runs of digits, with an inner '.' allowed when a digit
/// follows it ("83", "1.5", "192.168.1.4"). A sentence-ending '.' is not part of the number.
pub fn numbers(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len()
            && (bytes[i].is_ascii_digit()
                || (bytes[i] == b'.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit()))
        {
            i += 1;
        }
        // Only ASCII digits and '.' were consumed, so this slice is on char boundaries.
        found.push(text[start..i].to_string());
    }
    found
}

/// True when every number in `answer` also appears in `output` (as one of `numbers(output)`).
pub fn faithful(answer: &str, output: &str) -> bool {
    let known = numbers(output);
    numbers(answer).iter().all(|n| known.contains(n))
}

/// The words of a text, lowercase; paths, names and versions stay whole ("sda2", "main.rs").
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || "._-/".contains(c)))
        .map(|w| {
            w.trim_matches(|c: char| "._-/".contains(c))
                .to_ascii_lowercase()
        })
        .filter(|w| !w.is_empty())
}

/// What an answer may name: the output's words, and the parts of its paths and versions ("vlc" in
/// "/usr/bin/vlc").
fn named_in(output: &str) -> HashSet<String> {
    let parts = output.split(|c: char| !c.is_ascii_alphanumeric());
    let parts = parts.filter(|w| !w.is_empty()).map(str::to_ascii_lowercase);
    words(output).chain(parts).collect()
}

/// The fixed words of explanations: those a true answer uses although its output does not have
/// them ("busiest", "logged"). A name is never one, because true answers copy names.
fn fixed_words() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let mut rng = Rng::new(1);
        let mut fixed = HashSet::new();
        for form in COMMANDS {
            fixed.extend(words(form));
        }
        for index in 0..COMMANDS.len() {
            for i in 0..300 {
                let split = if i % 2 == 0 { Split::Train } else { Split::Dev };
                let s = sample(index, split, &mut rng);
                let own = named_in(&s.output);
                fixed.extend(words(&s.answer).filter(|w| !own.contains(w)));
            }
        }
        // `uname -a` answers name the system from a hint such as "fc40": the one kind of name
        // that is not copied, so it must be in the output to be shown.
        for system in ["debian", "ubuntu", "fedora", "arch", "kali", "raspberry"] {
            fixed.remove(system);
        }
        fixed
    })
}

/// May this explanation be shown? It is finished, its numbers are the output's (`faithful`), and
/// so is every name in it: "You are logged in as md." is not shown when `whoami` said `priya`.
pub fn grounded(answer: &str, output: &str) -> bool {
    let known = named_in(output);
    answer.trim_end().ends_with('.')
        && faithful(answer, output)
        && words(answer).all(|w| known.contains(&w) || fixed_words().contains(&w))
}

// ---------------------------------------------------------------------------------------------
// Questions

/// Follow-ups that fit any output.
pub(super) const GENERAL_QUESTIONS: &[&str] = &[
    "what does this mean?",
    "explain this",
    "can you explain that?",
    "what am I looking at?",
    "what does that tell me?",
    "is that bad?",
    "is this ok?",
    "summarize this",
    "in plain words?",
    "so what does it say?",
    "explain the output",
    "what does this output mean?",
];

// ---------------------------------------------------------------------------------------------
// Name pools. Each has disjoint train and dev lists (tested below).

pub(super) struct Pool<T: 'static> {
    train: &'static [T],
    dev: &'static [T],
}

impl<T: Copy> Pool<T> {
    fn of(&self, split: Split) -> &'static [T] {
        match split {
            Split::Train => self.train,
            Split::Dev => self.dev,
        }
    }

    pub(super) fn pick(&self, split: Split, rng: &mut Rng) -> T {
        *rng.choose(self.of(split))
    }

    /// `n` distinct items in random order (fewer if the list is shorter).
    fn pick_some(&self, split: Split, rng: &mut Rng, n: usize) -> Vec<T> {
        let mut items = self.of(split).to_vec();
        rng.shuffle(&mut items);
        items.truncate(n);
        items
    }
}

pub(super) const HOSTS: Pool<&str> = Pool {
    train: &[
        "laptop",
        "devbox",
        "kali",
        "thinkpad",
        "homeserver",
        "pi4",
        "workstation",
        "debian",
    ],
    dev: &["orion", "falcon-07", "nebula", "tower", "atlas", "lab-vm"],
};

/// At most 8 characters, so `ps aux` prints them whole.
pub(super) const USERS: Pool<&str> = Pool {
    train: &["alice", "bob", "md", "kali", "dev", "sam", "nina"],
    dev: &["maria", "tomas", "yuki", "omar", "priya"],
};

/// (name a person would say, COMMAND column text that contains it).
const PROGRAMS: Pool<(&str, &str)> = Pool {
    train: &[
        ("firefox", "/usr/lib/firefox/firefox"),
        ("code", "/usr/share/code/code --type=renderer"),
        ("chrome", "/opt/google/chrome/chrome"),
        ("node", "node server.js"),
        ("python3", "python3 train.py"),
        ("cargo", "cargo build --release"),
        ("rustc", "rustc --crate-name app"),
        ("java", "java -jar app.jar"),
        ("gnome-shell", "/usr/bin/gnome-shell"),
        ("dockerd", "/usr/bin/dockerd -H fd://"),
        ("postgres", "postgres: checkpointer"),
    ],
    dev: &[
        ("thunderbird", "/usr/lib/thunderbird/thunderbird"),
        ("gimp", "gimp-2.10"),
        ("blender", "/opt/blender/blender"),
        ("vlc", "/usr/bin/vlc --started-from-file"),
        ("slack", "/usr/lib/slack/slack"),
        ("spotify", "/usr/share/spotify/spotify"),
        ("soffice", "/usr/lib/libreoffice/program/soffice.bin"),
        ("obs", "/usr/bin/obs"),
        ("mysqld", "/usr/sbin/mysqld"),
        ("ffmpeg", "ffmpeg -i input.mkv out.mp4"),
    ],
};

/// Background processes every Linux machine has (shared by both splits; never the top entry).
/// (owned by root?, COMMAND).
const BACKGROUND: &[(bool, &str)] = &[
    (true, "/sbin/init splash"),
    (true, "/usr/sbin/sshd -D"),
    (true, "[kworker/0:1-events]"),
    (false, "/usr/bin/pipewire"),
    (true, "/usr/sbin/NetworkManager --no-daemon"),
    (false, "-bash"),
    (true, "/usr/sbin/cron -f"),
    (true, "/lib/systemd/systemd-journald"),
];

const FOLDERS: Pool<&str> = Pool {
    train: &[
        "src",
        "docs",
        "target",
        "node_modules",
        "photos",
        "music",
        "notes",
        "tests",
        "scripts",
    ],
    dev: &[
        "assets",
        "vendor",
        "build",
        "videos",
        "datasets",
        "archive",
        "templates",
        "logs",
        "dist",
    ],
};

/// Folders a build tool regenerates, so deleting them frees space safely.
const REBUILDABLE: &[&str] = &["target", "node_modules", "build", "dist"];

const FILES: Pool<&str> = Pool {
    train: &[
        "notes.txt",
        "README.md",
        "main.rs",
        "config.toml",
        "data.csv",
        "todo.md",
        "app.log",
        "script.sh",
        "Cargo.toml",
        "index.html",
        "server.py",
        "build.sh",
    ],
    dev: &[
        "budget.xlsx",
        "essay.txt",
        "setup.py",
        "docker-compose.yml",
        "resume.pdf",
        "schema.sql",
        "deploy.sh",
        "changelog.txt",
        "invoice.pdf",
        "server.go",
    ],
};

/// Hidden entries in a home or project folder (shared): (name, is a directory).
const HIDDEN: &[(&str, bool)] = &[
    (".bashrc", false),
    (".profile", false),
    (".gitignore", false),
    (".git", true),
    (".config", true),
    (".cache", true),
    (".env", false),
];

/// Whole disks as `df` and `lsblk` name them.
const DISKS: Pool<&str> = Pool {
    train: &["sda", "nvme0n1"],
    dev: &["nvme1n1", "vda"],
};

/// A second disk (a data disk or a USB stick).
const EXTRA_DISKS: Pool<&str> = Pool {
    train: &["sdb", "sdc"],
    dev: &["sdd", "sde"],
};

const MOUNTS: Pool<&str> = Pool {
    train: &["/home", "/mnt/storage", "/media/usb"],
    dev: &["/data", "/srv", "/mnt/backup"],
};

/// Volume labels of USB sticks (`/media/<user>/<label>`).
const LABELS: Pool<&str> = Pool {
    train: &["USB", "KINGSTON", "BACKUP"],
    dev: &["SANDISK", "PHOTOS", "TRANSFER"],
};

const WIRED: Pool<&str> = Pool {
    train: &["eth0", "enp3s0"],
    dev: &["enp0s31f6", "eno1"],
};

const WIFI: Pool<&str> = Pool {
    train: &["wlan0", "wlp2s0"],
    dev: &["wlp0s20f3", "wlo1"],
};

const BRANCHES: Pool<&str> = Pool {
    train: &[
        "main",
        "master",
        "dev",
        "feature/login",
        "fix/typo",
        "feature/dark-mode",
    ],
    dev: &[
        "trunk",
        "develop",
        "feature/search",
        "hotfix/cache",
        "release/next",
        "bugfix/upload",
    ],
};

/// Files in a Git repository, with their path.
const REPO_FILES: Pool<&str> = Pool {
    train: &[
        "src/main.rs",
        "src/lib.rs",
        "README.md",
        "Cargo.toml",
        "src/parser.rs",
        "tests/basic.rs",
        "notes.txt",
        "docs/setup.md",
    ],
    dev: &[
        "app/models.py",
        "lib/utils.js",
        "package.json",
        "docs/guide.md",
        "server/main.go",
        "web/index.html",
        "Makefile",
        "config/settings.yaml",
    ],
};

// ---------------------------------------------------------------------------------------------
// Small helpers

/// What one generator returns; `sample` adds the question.
struct Explained {
    command: String,
    output: String,
    answer: String,
    /// Follow-ups that fit this command (besides GENERAL_QUESTIONS).
    questions: &'static [&'static str],
}

/// Uniform integer in [lo, hi].
pub(super) fn between(rng: &mut Rng, lo: u64, hi: u64) -> u64 {
    lo + rng.below((hi - lo + 1) as usize) as u64
}

/// Uniform integer in the split's range.
pub(super) fn span(split: Split, rng: &mut Rng, train: (u64, u64), dev: (u64, u64)) -> u64 {
    let (lo, hi) = match split {
        Split::Train => train,
        Split::Dev => dev,
    };
    between(rng, lo, hi)
}

/// 123 → "12.3" (ps prints %CPU and %MEM with one decimal).
fn tenths(t: u64) -> String {
    format!("{}.{}", t / 10, t % 10)
}

/// 52 → "0.52" (uptime prints load averages with two decimals).
fn hundredths(h: u64) -> String {
    format!("{}.{:02}", h / 100, h % 100)
}

/// Counts the generator works out itself are words, not digits: a digit in an answer must be
/// copied from the output (see the top of the file).
fn count_word(n: usize) -> &'static str {
    const WORDS: &[&str] = &[
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    WORDS.get(n).copied().unwrap_or("many")
}

/// "five files", "one folder", "no hidden entries".
pub(super) fn count_of(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", count_word(n), if n == 1 { one } else { many })
}

/// "a", "a and b", "a, b and c".
fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Like `join_and`, but names at most `cap` items and counts the rest in words.
fn list_capped(items: &[String], cap: usize) -> String {
    if items.len() <= cap {
        return join_and(items);
    }
    let mut shown = items[..cap].to_vec();
    shown.push(format!("{} more", count_word(items.len() - cap)));
    join_and(&shown)
}

/// Joins sentences, most important first, dropping later ones that would pass MAX_ANSWER.
fn fit(sentences: Vec<String>) -> String {
    let mut answer = String::new();
    for sentence in sentences.into_iter().filter(|s| !s.is_empty()) {
        if answer.is_empty() {
            answer = sentence;
        } else if answer.len() + 1 + sentence.len() <= MAX_ANSWER {
            answer.push(' ');
            answer.push_str(&sentence);
        }
    }
    answer
}

/// A size as `df -h` and `du -h` print it, from KiB: one decimal below 10, whole numbers above.
fn human_k(kib: u64) -> String {
    if kib == 0 {
        return "0".to_string();
    }
    let units = ["K", "M", "G", "T"];
    let mut value = kib as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value < 9.95 {
        format!("{value:.1}{}", units[unit])
    } else {
        format!("{value:.0}{}", units[unit])
    }
}

/// A size as `free -h` prints it, from MiB: "0B", "812Mi", "7.3Gi", "15Gi".
fn free_h(mib: u64) -> String {
    if mib == 0 {
        return "0B".to_string();
    }
    if mib < 1024 {
        return format!("{mib}Mi");
    }
    let gib = mib as f64 / 1024.0;
    if gib < 9.95 {
        format!("{gib:.1}Gi")
    } else {
        format!("{gib:.0}Gi")
    }
}

/// The n-th partition of a disk: sda → sda2, nvme0n1 → nvme0n1p2.
fn part(disk: &str, n: u32) -> String {
    if disk.ends_with(|c: char| c.is_ascii_digit()) {
        format!("{disk}p{n}")
    } else {
        format!("{disk}{n}")
    }
}

/// Removes the spaces that column padding leaves at the end of lines.
fn trimmed(lines: &[String]) -> String {
    lines
        .iter()
        .map(|l| l.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

const MONTHS: &[&str] = &[
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: &[&str] = &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

// ---------------------------------------------------------------------------------------------
// df -h

struct DfRow {
    fs: String,
    size: u64,
    used: u64,
    avail: u64,
    mount: String,
}

impl DfRow {
    /// A disk partition: ext4 keeps 5% for root, so Used + Avail is a little below Size.
    fn disk(fs: String, size: u64, pct: u64, mount: &str) -> DfRow {
        let usable = size / 100 * 95;
        let used = usable / 100 * pct;
        DfRow {
            fs,
            size,
            used,
            avail: usable - used,
            mount: mount.to_string(),
        }
    }

    /// A memory filesystem (tmpfs, udev) or a small FAT partition: no reserve.
    fn plain(fs: &str, size: u64, used: u64, mount: &str) -> DfRow {
        DfRow {
            fs: fs.to_string(),
            size,
            used,
            avail: size - used,
            mount: mount.to_string(),
        }
    }

    /// Use% as df computes it: used / (used + avail), rounded up.
    fn pct(&self) -> u64 {
        let total = self.used + self.avail;
        if total == 0 {
            0
        } else {
            (self.used * 100).div_ceil(total)
        }
    }
}

fn fullness(pct: u64) -> &'static str {
    match pct {
        95.. => "That is almost completely full; free some space soon.",
        85..=94 => "That is getting tight, so it is worth cleaning up.",
        60..=84 => "There is still room, but keep an eye on it.",
        _ => "There is plenty of room.",
    }
}

fn df(split: Split, rng: &mut Rng) -> Explained {
    const GIB: u64 = 1024 * 1024; // in KiB
    let ram_gib = match split {
        Split::Train => *rng.choose(&[4u64, 8, 16]),
        Split::Dev => *rng.choose(&[24u64, 32, 64]),
    };
    let ram = ram_gib * GIB;
    let base = DISKS.pick(split, rng);
    let root_size = span(split, rng, (100, 500), (600, 2000)) * GIB;
    let root_pct = between(rng, 8, 99);
    let run_used = between(rng, 1_500, 3_000);
    let shm_used = between(rng, 0, 200_000);
    let has_extra = rng.chance(0.5);
    let extra = if has_extra {
        let disk = EXTRA_DISKS.pick(split, rng);
        let size = span(split, rng, (200, 1000), (1500, 4000)) * GIB;
        let pct = between(rng, 3, 99);
        let mount = MOUNTS.pick(split, rng);
        Some(DfRow::disk(
            format!("/dev/{}", part(disk, 1)),
            size,
            pct,
            mount,
        ))
    } else {
        None
    };
    let efi_used = between(rng, 5_000, 40_000);
    let user_run_used = between(rng, 40, 200);

    let mut rows = vec![
        DfRow::plain("udev", ram - ram / 50, 0, "/dev"),
        DfRow::plain("tmpfs", ram / 10, run_used, "/run"),
        DfRow::disk(format!("/dev/{}", part(base, 2)), root_size, root_pct, "/"),
        DfRow::plain("tmpfs", ram / 2, shm_used, "/dev/shm"),
        DfRow::plain("tmpfs", 5_120, 4, "/run/lock"),
    ];
    let extra_index = extra.as_ref().map(|_| rows.len());
    rows.extend(extra);
    rows.push(DfRow::plain(
        &format!("/dev/{}", part(base, 1)),
        523_248,
        efi_used,
        "/boot/efi",
    ));
    rows.push(DfRow::plain(
        "tmpfs",
        ram / 10,
        user_run_used,
        "/run/user/1000",
    ));

    let width = rows.iter().map(|r| r.fs.len()).max().unwrap_or(0).max(10);
    let mut lines = vec![format!(
        "{:<width$} {:>5} {:>5} {:>5} {:>4} {}",
        "Filesystem", "Size", "Used", "Avail", "Use%", "Mounted on"
    )];
    for r in &rows {
        let pct = format!("{}%", r.pct());
        lines.push(format!(
            "{:<width$} {:>5} {:>5} {:>5} {:>4} {}",
            r.fs,
            human_k(r.size),
            human_k(r.used),
            human_k(r.avail),
            pct,
            r.mount
        ));
    }

    let root = &rows[2];
    let (pct, size, avail, used) = (
        root.pct(),
        human_k(root.size),
        human_k(root.avail),
        human_k(root.used),
    );
    let lead = match rng.below(3) {
        0 => format!(
            "Your main disk ({}, mounted at /) is {pct}% full: {used} used and {avail} free out of {size}.",
            root.fs
        ),
        1 => format!("The system disk (/) has {avail} free out of {size}, so it is {pct}% full."),
        _ => format!("/ is {pct}% full, with {avail} of its {size} still available."),
    };
    let mut sentences = vec![lead, fullness(pct).to_string()];
    if let Some(i) = extra_index {
        let x = &rows[i];
        let word = match x.pct() {
            90.. => "nearly full",
            60..=89 => "fairly full",
            40..=59 => "about half full",
            _ => "mostly empty",
        };
        sentences.push(format!(
            "{} ({}) is {}% used, {word}, with {} free.",
            x.mount,
            x.fs,
            x.pct(),
            human_k(x.avail)
        ));
    } else if rng.chance(0.5) {
        sentences.push(
            "The tmpfs and udev lines live in memory, not on disk, so you can ignore them."
                .to_string(),
        );
    }
    Explained {
        command: "df -h".to_string(),
        output: trimmed(&lines),
        answer: fit(sentences),
        questions: &[
            "am I running out of disk space?",
            "which disk is the fullest?",
            "how much space is left?",
            "is my disk full?",
            "do I have enough free space?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// free -h

fn free(split: Split, rng: &mut Rng) -> Explained {
    // Everything in MiB. The kernel keeps some RAM, so "16 GB" shows as about 15Gi.
    let gib = match split {
        Split::Train => *rng.choose(&[4u64, 8, 16]),
        Split::Dev => *rng.choose(&[12u64, 24, 32, 64]),
    };
    let total = gib * 1024 - between(rng, 150, 700);
    let used = total * between(rng, 10, 92) / 100;
    let rest = total - used;
    let cache = rest * between(rng, 20, 80) / 100;
    let free_mib = rest - cache;
    let shared = between(rng, 20, 1_500).min(cache / 3);
    // Most of the cache can be handed back, so "available" is free plus most of the cache.
    let available = (free_mib + cache * 85 / 100).min(total);
    let tight = available * 100 / total < 30;
    let swap_total = if rng.chance(0.15) {
        0
    } else {
        *rng.choose(&[1024u64, 2048, 4096, 8192])
    };
    let swap_used = if swap_total > 0 && (tight && rng.chance(0.7) || rng.chance(0.15)) {
        swap_total * between(rng, 2, 60) / 100
    } else {
        0
    };

    let header = format!(
        "{:<7}{:>13}{:>12}{:>12}{:>12}{:>12}{:>12}",
        "", "total", "used", "free", "shared", "buff/cache", "available"
    );
    let mem = format!(
        "{:<7}{:>13}{:>12}{:>12}{:>12}{:>12}{:>12}",
        "Mem:",
        free_h(total),
        free_h(used),
        free_h(free_mib),
        free_h(shared),
        free_h(cache),
        free_h(available)
    );
    let swap = format!(
        "{:<7}{:>13}{:>12}{:>12}",
        "Swap:",
        free_h(swap_total),
        free_h(swap_used),
        free_h(swap_total - swap_used)
    );

    let (t, u, a) = (free_h(total), free_h(used), free_h(available));
    let lead = match rng.below(3) {
        0 => format!("You have {a} of memory available out of {t}."),
        1 => format!("{a} of your {t} RAM is still available for new programs."),
        _ => format!("Of {t} memory, programs use {u} and {a} is still available."),
    };
    let ratio = available * 100 / total;
    let verdict = if ratio < 15 {
        "Memory is tight; closing a big program or some browser tabs would help."
    } else if ratio < 40 {
        "Memory is fairly busy but fine."
    } else {
        "That is plenty."
    };
    let swap_sentence = if swap_total == 0 {
        "This machine has no swap.".to_string()
    } else if swap_used == 0 {
        "Swap is not being used.".to_string()
    } else {
        format!(
            "{} of swap is in use, so memory ran low at some point.",
            free_h(swap_used)
        )
    };
    let mut sentences = vec![lead, verdict.to_string()];
    if rng.chance(0.5) {
        sentences.push(format!(
            "The buff/cache part ({}) is file cache that Linux hands back when programs need it.",
            free_h(cache)
        ));
    }
    sentences.insert(2, swap_sentence);
    Explained {
        command: "free -h".to_string(),
        output: [header, mem, swap].join("\n"),
        answer: fit(sentences),
        questions: &[
            "do I have enough memory?",
            "is my ram full?",
            "how much memory is free?",
            "why is so much memory used?",
            "is memory tight?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// ps aux --sort=-%cpu / --sort=-%mem

struct Proc {
    user: String,
    pid: u64,
    cpu: u64, // tenths of a percent
    mem: u64, // tenths of a percent
    vsz: u64,
    rss: u64,
    tty: &'static str,
    stat: &'static str,
    start: String,
    time: String,
    cmd: String,
    /// Name a person would use, for the top programs; None for background processes.
    name: Option<&'static str>,
}

fn ps(split: Split, rng: &mut Rng, by_cpu: bool) -> Explained {
    let user = USERS.pick(split, rng);
    let ram_kb = *rng.choose(&[8u64, 16, 32]) * 1024 * 1024;
    let (cpu_max, mem_max) = match split {
        Split::Train => (850, 250),
        Split::Dev => (1600, 400),
    };
    let mut procs = Vec::new();
    let clock = |rng: &mut Rng| format!("{:02}:{:02}", rng.below(24), rng.below(60));

    let n_apps = between(rng, 3, 5) as usize;
    for (name, cmd) in PROGRAMS.pick_some(split, rng, n_apps) {
        // Programs a person runs score at least 2.0, above every background process.
        let cpu = between(rng, 20, cpu_max);
        let mem = between(rng, 20, mem_max);
        let rss = ram_kb * mem / 1000;
        let vsz = rss * between(rng, 2, 12) + between(rng, 10_000, 300_000);
        // Programs started from a shell have a terminal (pts/1); daemons and desktop apps show "?".
        let terminal = !cmd.starts_with('/') && !cmd.contains(':');
        let owner = match name {
            "dockerd" => "root",
            "postgres" => "postgres",
            "mysqld" => "mysql",
            _ => user,
        };
        let pid = span(split, rng, (1000, 9999), (10_000, 99_999));
        let start = clock(rng);
        let time = format!("{}:{:02}", between(rng, 0, 300), rng.below(60));
        procs.push(Proc {
            user: owner.to_string(),
            pid,
            cpu,
            mem,
            vsz,
            rss,
            tty: if terminal { "pts/1" } else { "?" },
            stat: if terminal {
                rng.choose(&["Sl+", "R+", "Rl+"])
            } else {
                rng.choose(&["Sl", "Rl", "Ssl"])
            },
            start,
            time,
            cmd: cmd.to_string(),
            name: Some(name),
        });
    }
    let mut background = BACKGROUND.to_vec();
    rng.shuffle(&mut background);
    let n_background = between(rng, 2, 4) as usize;
    for &(root, cmd) in &background[..n_background] {
        let rss = between(rng, 2_000, 30_000);
        let pid = if cmd == "/sbin/init splash" {
            1
        } else {
            span(split, rng, (300, 2999), (300, 9999))
        };
        let cpu = between(rng, 0, 15);
        let mem = between(rng, 0, 15);
        let start = clock(rng);
        procs.push(Proc {
            user: if root { "root" } else { user }.to_string(),
            pid,
            cpu,
            mem,
            vsz: rss * between(rng, 2, 8),
            rss,
            tty: if cmd == "-bash" { "pts/0" } else { "?" },
            stat: if cmd.starts_with("[kworker") {
                "I"
            } else {
                rng.choose(&["Ss", "S", "Ssl"])
            },
            start,
            time: format!("0:{:02}", rng.below(60)),
            cmd: cmd.to_string(),
            name: None,
        });
    }
    // ps itself shows up too, using next to nothing.
    let command = if by_cpu {
        "ps aux --sort=-%cpu"
    } else {
        "ps aux --sort=-%mem"
    };
    let ps_pid = span(split, rng, (10_000, 20_000), (100_000, 200_000));
    let ps_start = clock(rng);
    procs.push(Proc {
        user: user.to_string(),
        pid: ps_pid,
        cpu: 0,
        mem: 0,
        vsz: 11_000 + rng.below(2_000) as u64,
        rss: 4_000 + rng.below(1_500) as u64,
        tty: "pts/0",
        stat: "R+",
        start: ps_start,
        time: "0:00".to_string(),
        cmd: command.to_string(),
        name: None,
    });
    // Sorted like the flag says: descending; a stable sort keeps ties in place.
    procs.sort_by(|a, b| {
        if by_cpu {
            b.cpu.cmp(&a.cpu)
        } else {
            b.mem.cmp(&a.mem)
        }
    });

    let row = |user: &str, pid: &str, cpu: &str, mem: &str, vsz: &str, rss: &str, rest: &str| {
        format!("{user:<8} {pid:>7} {cpu:>4} {mem:>4} {vsz:>7} {rss:>6} {rest}")
    };
    let mut lines = vec![row(
        "USER",
        "PID",
        "%CPU",
        "%MEM",
        "VSZ",
        "RSS",
        &format!(
            "{:<8} {:<4} {:>5} {:>6} COMMAND",
            "TTY", "STAT", "START", "TIME"
        ),
    )];
    for p in &procs {
        let rest = format!(
            "{:<8} {:<4} {:>5} {:>6} {}",
            p.tty, p.stat, p.start, p.time, p.cmd
        );
        lines.push(row(
            &p.user,
            &p.pid.to_string(),
            &tenths(p.cpu),
            &tenths(p.mem),
            &p.vsz.to_string(),
            &p.rss.to_string(),
            &rest,
        ));
    }

    // The top entry is always a program (by construction above).
    let top = &procs[0];
    let name = top.name.unwrap_or("the first process");
    let second = procs[1].name.map(|n| (n, &procs[1]));
    let mut sentences = Vec::new();
    if by_cpu {
        let cpu = tenths(top.cpu);
        sentences.push(match rng.below(3) {
            0 => format!(
                "The busiest process is {name} (PID {}), using {cpu}% CPU.",
                top.pid
            ),
            1 => format!(
                "{name} uses the most CPU: {cpu}%, run by {} as PID {}.",
                top.user, top.pid
            ),
            _ => format!(
                "At the top is {name} with {cpu}% of the CPU (PID {}).",
                top.pid
            ),
        });
        sentences.push(if top.cpu >= 1000 {
            "Over a hundred percent means it keeps more than one core busy.".to_string()
        } else if top.cpu >= 500 {
            "That is heavy; if the machine feels slow, that is the process to check.".to_string()
        } else if top.cpu < 100 {
            "Nothing is working hard; the machine is mostly idle.".to_string()
        } else {
            String::new()
        });
        if let Some((n2, p2)) = second {
            sentences.push(format!("Next is {n2} at {}%.", tenths(p2.cpu)));
        }
    } else {
        let mem = tenths(top.mem);
        sentences.push(match rng.below(3) {
            0 => format!(
                "{name} uses the most memory: {mem}% of RAM, {} KB resident (PID {}).",
                top.rss, top.pid
            ),
            1 => format!(
                "The biggest memory user is {name} (PID {}) at {mem}%.",
                top.pid
            ),
            _ => format!("{name} holds the most RAM, {mem}% of it."),
        });
        sentences.push(if top.mem >= 300 {
            "That is a big share; closing it would free a lot of memory.".to_string()
        } else if top.mem < 50 {
            "No process uses much memory.".to_string()
        } else {
            String::new()
        });
        if let Some((n2, p2)) = second {
            sentences.push(format!("Next is {n2} at {}%.", tenths(p2.mem)));
        }
    }
    let questions: &'static [&'static str] = if by_cpu {
        &[
            "what is using my cpu?",
            "which process is the busiest?",
            "why is my computer slow?",
            "what is eating the cpu?",
            "which one uses the most cpu?",
        ]
    } else {
        &[
            "what is using my memory?",
            "which process uses the most ram?",
            "which one is the biggest?",
            "what is eating my ram?",
            "why is memory so full?",
        ]
    };
    Explained {
        command: command.to_string(),
        output: trimmed(&lines),
        answer: fit(sentences),
        questions,
    }
}

// ---------------------------------------------------------------------------------------------
// ls -la

struct Entry {
    name: String,
    dir: bool,
    size: u64,
    links: u64,
    owner: String,
    date: String,
}

impl Entry {
    fn perms(&self) -> &'static str {
        if self.dir {
            "drwxr-xr-x"
        } else if self.name.ends_with(".sh") {
            "-rwxr-xr-x"
        } else if self.name == ".env" {
            "-rw-------"
        } else {
            "-rw-r--r--"
        }
    }
}

/// A modification date as ls prints it: "Mar  3 10:12", or "Jan  6  2023" when it is old.
fn ls_date(split: Split, rng: &mut Rng) -> String {
    let month = *rng.choose(MONTHS);
    let day = between(rng, 1, 28);
    if rng.chance(0.2) {
        let year = match split {
            Split::Train => 2023,
            Split::Dev => 2022,
        };
        format!("{month} {day:>2}  {year}")
    } else {
        format!("{month} {day:>2} {:02}:{:02}", rng.below(24), rng.below(60))
    }
}

fn ls_la(split: Split, rng: &mut Rng) -> Explained {
    let user = USERS.pick(split, rng);
    let mut entries = Vec::new();
    let n_files = between(rng, 1, 5) as usize;
    for name in FILES.pick_some(split, rng, n_files) {
        let size = span(split, rng, (12, 60_000), (60_001, 9_000_000));
        let date = ls_date(split, rng);
        entries.push(Entry {
            name: name.to_string(),
            dir: false,
            size,
            links: 1,
            owner: user.to_string(),
            date,
        });
    }
    let n_dirs = between(rng, 0, 4) as usize;
    for name in FOLDERS.pick_some(split, rng, n_dirs) {
        let links = between(rng, 2, 12);
        let date = ls_date(split, rng);
        entries.push(Entry {
            name: name.to_string(),
            dir: true,
            size: 4096,
            links,
            owner: user.to_string(),
            date,
        });
    }
    let mut hidden = HIDDEN.to_vec();
    rng.shuffle(&mut hidden);
    let n_hidden = between(rng, 0, 3) as usize;
    for &(name, dir) in &hidden[..n_hidden] {
        let (size, links) = if dir {
            (4096, between(rng, 2, 9))
        } else {
            (between(rng, 30, 4_000), 1)
        };
        let date = ls_date(split, rng);
        entries.push(Entry {
            name: name.to_string(),
            dir,
            size,
            links,
            owner: user.to_string(),
            date,
        });
    }
    // ls sorts by name, ignoring case and leading dots.
    entries.sort_by_key(|e| e.name.trim_start_matches('.').to_lowercase());
    let parent_owner = if rng.chance(0.4) { "root" } else { user };
    let dot = Entry {
        name: ".".to_string(),
        dir: true,
        size: 4096,
        // A folder's link count is 2 plus one per subfolder (each one's ".." points back).
        links: 2 + entries.iter().filter(|e| e.dir).count() as u64,
        owner: user.to_string(),
        date: ls_date(split, rng),
    };
    let dotdot = Entry {
        name: "..".to_string(),
        dir: true,
        size: 4096,
        links: between(rng, 3, 30),
        owner: parent_owner.to_string(),
        date: ls_date(split, rng),
    };
    let all: Vec<&Entry> = [&dot, &dotdot].into_iter().chain(&entries).collect();
    // "total" counts 1 KiB blocks: every file takes whole 4 KiB blocks on disk.
    let total: u64 = all.iter().map(|e| e.size.div_ceil(4096) * 4).sum();
    let link_width = all
        .iter()
        .map(|e| e.links.to_string().len())
        .max()
        .unwrap_or(1);
    let owner_width = all.iter().map(|e| e.owner.len()).max().unwrap_or(1);
    let size_width = all
        .iter()
        .map(|e| e.size.to_string().len())
        .max()
        .unwrap_or(1);
    let mut lines = vec![format!("total {total}")];
    for e in &all {
        lines.push(format!(
            "{} {:>link_width$} {:<owner_width$} {:<owner_width$} {:>size_width$} {} {}",
            e.perms(),
            e.links,
            e.owner,
            e.owner,
            e.size,
            e.date,
            e.name
        ));
    }

    let visible: Vec<&Entry> = entries
        .iter()
        .filter(|e| !e.name.starts_with('.'))
        .collect();
    let files = visible.iter().filter(|e| !e.dir).count();
    let dirs = visible.iter().filter(|e| e.dir).count();
    let mut lead = match rng.below(2) {
        0 => format!(
            "This folder has {} and {}",
            count_of(files, "file", "files"),
            count_of(dirs, "folder", "folders")
        ),
        _ => format!(
            "There {} {} and {} here",
            if files == 1 { "is" } else { "are" },
            count_of(files, "file", "files"),
            count_of(dirs, "folder", "folders")
        ),
    };
    if n_hidden > 0 {
        lead.push_str(&format!(
            ", plus {} (names starting with a dot)",
            count_of(n_hidden, "hidden entry", "hidden entries")
        ));
    }
    lead.push('.');
    let mut sentences = vec![lead];
    if let Some(big) = visible.iter().filter(|e| !e.dir).max_by_key(|e| e.size) {
        sentences.push(match rng.below(2) {
            0 => format!("The biggest file is {} at {} bytes.", big.name, big.size),
            _ => format!("{} is the largest file ({} bytes).", big.name, big.size),
        });
    }
    if entries.iter().any(|e| e.name == ".git") {
        sentences.push("The .git folder means this is a Git repository.".to_string());
    }
    if let Some(script) = entries.iter().find(|e| e.name.ends_with(".sh")) {
        sentences.push(format!(
            "{} is executable (the x in -rwxr-xr-x).",
            script.name
        ));
    }
    if rng.chance(0.5) {
        sentences.push("The . and .. lines are this folder and its parent.".to_string());
    } else {
        sentences.push(format!("Everything here belongs to {user}."));
    }
    Explained {
        command: "ls -la".to_string(),
        output: lines.join("\n"),
        answer: fit(sentences),
        questions: &[
            "what files are here?",
            "which file is the biggest?",
            "what is in this folder?",
            "are there hidden files?",
            "who owns these files?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// du -h -d 1 .

fn du(split: Split, rng: &mut Rng) -> Explained {
    let n = between(rng, 3, 6) as usize;
    let mut names: Vec<&str> = FOLDERS.pick_some(split, rng, n);
    if rng.chance(0.4) {
        let at = rng.below(names.len() + 1);
        names.insert(at, ".git");
    }
    // Sizes in KiB, spread over several orders of magnitude like real folders.
    let mut sizes = Vec::new();
    for _ in &names {
        let exponent = span(split, rng, (1, 6), (3, 7)) as u32;
        sizes.push(between(rng, 4, 10u64.pow(exponent)));
    }
    let own_files = between(rng, 4, 2_000);
    let total = sizes.iter().sum::<u64>() + own_files;
    let mut lines: Vec<String> = names
        .iter()
        .zip(&sizes)
        .map(|(name, &size)| format!("{}\t./{name}", human_k(size)))
        .collect();
    lines.push(format!("{}\t.", human_k(total)));

    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by(|&a, &b| sizes[b].cmp(&sizes[a]));
    let (big, big_size) = (names[order[0]], human_k(sizes[order[0]]));
    let (next, next_size) = (names[order[1]], human_k(sizes[order[1]]));
    let total = human_k(total);
    let mut sentences = vec![match rng.below(3) {
        0 => format!(
            "This folder uses {total} in total, and {big} is the biggest part with {big_size}."
        ),
        1 => format!("Most of the {total} here is in {big} ({big_size})."),
        _ => format!("{big} is the largest folder at {big_size}, out of {total} in total."),
    }];
    if REBUILDABLE.contains(&big) {
        sentences.push(format!(
            "{big} holds build output, so you can delete it and rebuild it later to free space."
        ));
    } else if big == ".git" {
        sentences.push(".git is the project's Git history.".to_string());
    }
    sentences.push(format!("Next comes {next} with {next_size}."));
    Explained {
        command: "du -h -d 1 .".to_string(),
        output: lines.join("\n"),
        answer: fit(sentences),
        questions: &[
            "which folder is the biggest?",
            "what takes up the most space?",
            "where did my disk space go?",
            "how big is this folder?",
            "what can I clean up?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// uptime

fn uptime(split: Split, rng: &mut Rng) -> Explained {
    let days = span(split, rng, (0, 30), (31, 400));
    let hours = between(rng, 0, 23);
    let minutes = if days == 0 && hours == 0 {
        between(rng, 1, 59)
    } else {
        between(rng, 0, 59)
    };
    let users = span(split, rng, (1, 3), (1, 6));
    let peak = span(split, rng, (5, 300), (50, 1600));
    let load1 = between(rng, 0, peak);
    let load5 = between(rng, 0, peak);
    let load15 = between(rng, 0, peak);

    // Like procps: "3 days,  4:12" or "47 min"; the hour is padded to two characters.
    let mut up = String::new();
    if days > 0 {
        up.push_str(&format!("{days} day{}, ", if days == 1 { "" } else { "s" }));
    }
    if hours > 0 {
        up.push_str(&format!("{hours:>2}:{minutes:02}"));
    } else {
        up.push_str(&format!("{minutes} min"));
    }
    let output = format!(
        " {:02}:{:02}:{:02} up {up}, {users:>2} user{},  load average: {}, {}, {}",
        rng.below(24),
        rng.below(60),
        rng.below(60),
        if users == 1 { "" } else { "s" },
        hundredths(load1),
        hundredths(load5),
        hundredths(load15)
    );

    // The duration in words. Minutes below 10 print as "4:05", so "5" is not in the output:
    // then we round to the hour instead of writing a number the output does not have.
    let plural = |n: u64, unit: &str| format!("{n} {unit}{}", if n == 1 { "" } else { "s" });
    let clock = if hours == 0 {
        plural(minutes, "minute")
    } else if minutes >= 10 {
        format!(
            "{} and {}",
            plural(hours, "hour"),
            plural(minutes, "minute")
        )
    } else {
        format!("about {}", plural(hours, "hour"))
    };
    let duration = if days > 0 && clock.contains(" and ") {
        format!("{}, {clock}", plural(days, "day"))
    } else if days > 0 {
        format!("{} and {clock}", plural(days, "day"))
    } else {
        clock
    };
    let who = if users == 1 {
        "one user is".to_string()
    } else {
        format!("{users} users are")
    };
    let lead = match rng.below(3) {
        0 => format!("The machine has been running for {duration} without a restart."),
        1 => format!("It was last booted {duration} ago, and {who} logged in now."),
        _ => format!("Up for {duration}; {who} logged in."),
    };
    let (l1, l5, l15) = (hundredths(load1), hundredths(load5), hundredths(load15));
    let load =
        format!("The load average is {l1} now, {l5} over five minutes and {l15} over fifteen.");
    let verdict = if load1 < 100 {
        "That is low, so the machine is mostly idle."
    } else {
        "Compare it with the number of CPU cores (nproc): above that, processes wait their turn."
    };
    let trend = if load1 > load15 * 13 / 10 + 10 {
        "Load is rising."
    } else if load1 * 13 / 10 + 10 < load15 {
        "Load is going down."
    } else {
        ""
    };
    Explained {
        command: "uptime".to_string(),
        output,
        answer: fit(vec![lead, load, verdict.to_string(), trend.to_string()]),
        questions: &[
            "how long has it been on?",
            "is the load high?",
            "when did it last reboot?",
            "is the system busy?",
            "how many users are logged in?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// ip addr

struct Nic {
    name: &'static str,
    up: bool,
    /// (address, prefix length, broadcast)
    inet: Option<(String, u32, String)>,
}

fn mac(rng: &mut Rng) -> String {
    (0..6)
        .map(|_| format!("{:02x}", rng.below(256)))
        .collect::<Vec<_>>()
        .join(":")
}

/// A home network in train (192.168.x.0/24), office-style networks in dev (10.x / 172.x, /16).
/// Returns (first three octets, prefix length, broadcast address).
fn lan(split: Split, rng: &mut Rng) -> (String, u32, String) {
    match split {
        Split::Train => {
            let net = format!("192.168.{}", rng.choose(&[0, 1, 8, 10, 50, 100]));
            (net.clone(), 24, format!("{net}.255"))
        }
        Split::Dev => {
            let first = if rng.chance(0.5) {
                "10".to_string()
            } else {
                format!("172.{}", between(rng, 16, 31))
            };
            let (b, c) = (rng.below(256), rng.below(256));
            let (net, brd) = if first == "10" {
                (format!("10.{b}.{c}"), format!("10.{b}.255.255"))
            } else {
                (format!("{first}.{c}"), format!("{first}.255.255"))
            };
            (net, 16, brd)
        }
    }
}

fn ip_addr(split: Split, rng: &mut Rng) -> Explained {
    let wired = WIRED.pick(split, rng);
    let wifi = WIFI.pick(split, rng);
    let (net, prefix, brd) = lan(split, rng);
    let host = |rng: &mut Rng| format!("{net}.{}", between(rng, 2, 254));
    let addr = |rng: &mut Rng| Some((host(rng), prefix, brd.clone()));
    let docker = || Nic {
        name: "docker0",
        up: false,
        inet: Some(("172.17.0.1".to_string(), 16, "172.17.255.255".to_string())),
    };
    let nics = match rng.below(5) {
        0 => vec![
            Nic {
                name: wired,
                up: true,
                inet: addr(rng),
            },
            Nic {
                name: wifi,
                up: false,
                inet: None,
            },
        ],
        1 => vec![
            Nic {
                name: wired,
                up: false,
                inet: None,
            },
            Nic {
                name: wifi,
                up: true,
                inet: addr(rng),
            },
        ],
        2 => {
            let first = addr(rng);
            let mut second = addr(rng);
            while second.as_ref().map(|s| &s.0) == first.as_ref().map(|f| &f.0) {
                second = addr(rng);
            }
            vec![
                Nic {
                    name: wired,
                    up: true,
                    inet: first,
                },
                Nic {
                    name: wifi,
                    up: true,
                    inet: second,
                },
            ]
        }
        3 => vec![
            Nic {
                name: wifi,
                up: true,
                inet: addr(rng),
            },
            docker(),
        ],
        _ => vec![
            Nic {
                name: wired,
                up: true,
                inet: addr(rng),
            },
            docker(),
        ],
    };

    let mut lines = vec![
        "1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 qdisc noqueue state UNKNOWN group default qlen 1000".to_string(),
        "    link/loopback 00:00:00:00:00:00 brd 00:00:00:00:00:00".to_string(),
        "    inet 127.0.0.1/8 scope host lo".to_string(),
        "       valid_lft forever preferred_lft forever".to_string(),
        "    inet6 ::1/128 scope host noprefixroute".to_string(),
        "       valid_lft forever preferred_lft forever".to_string(),
    ];
    for (i, nic) in nics.iter().enumerate() {
        let is_docker = nic.name == "docker0";
        let flags = if nic.up {
            "BROADCAST,MULTICAST,UP,LOWER_UP"
        } else {
            "NO-CARRIER,BROADCAST,MULTICAST,UP"
        };
        let qdisc = if nic.name.starts_with('e') {
            "fq_codel"
        } else {
            "noqueue"
        };
        let qlen = if is_docker { "" } else { " qlen 1000" };
        lines.push(format!(
            "{}: {}: <{flags}> mtu 1500 qdisc {qdisc} state {} group default{qlen}",
            i + 2,
            nic.name,
            if nic.up { "UP" } else { "DOWN" }
        ));
        lines.push(format!("    link/ether {} brd ff:ff:ff:ff:ff:ff", mac(rng)));
        if let Some((ip, prefix, brd)) = &nic.inet {
            if is_docker {
                lines.push(format!(
                    "    inet {ip}/{prefix} brd {brd} scope global docker0"
                ));
                lines.push("       valid_lft forever preferred_lft forever".to_string());
            } else {
                let lft = between(rng, 3_000, 86_400);
                lines.push(format!(
                    "    inet {ip}/{prefix} brd {brd} scope global dynamic noprefixroute {}",
                    nic.name
                ));
                lines.push(format!("       valid_lft {lft}sec preferred_lft {lft}sec"));
            }
        }
        if nic.up {
            lines.push(format!(
                "    inet6 fe80::{:x}:{:x}:{:x}:{:x}/64 scope link noprefixroute",
                rng.below(0x10000),
                rng.below(0x10000),
                rng.below(0x10000),
                rng.below(0x10000)
            ));
            lines.push("       valid_lft forever preferred_lft forever".to_string());
        }
    }

    let kind = |name: &str| {
        if name.starts_with('w') {
            "Wi-Fi"
        } else {
            "wired"
        }
    };
    let mut sentences = Vec::new();
    let mut first_up = true;
    for nic in &nics {
        match (&nic.inet, nic.up, nic.name) {
            (Some((ip, _, _)), _, "docker0") => sentences.push(format!(
                "docker0 is Docker's internal network ({ip}), unused right now."
            )),
            (Some((ip, _, _)), true, name) if first_up => {
                first_up = false;
                sentences.insert(
                    0,
                    match rng.below(3) {
                        0 => format!(
                            "Your {} interface {name} is up with the address {ip}.",
                            kind(name)
                        ),
                        1 => format!(
                            "You are connected through {name} ({}), with the address {ip}.",
                            kind(name)
                        ),
                        _ => format!("{name} is up and this machine's local address is {ip}."),
                    },
                );
            }
            (Some((ip, _, _)), true, name) => {
                sentences.push(format!("{name} is also up, at {ip}."));
            }
            (_, _, name) => sentences.push(if kind(name) == "Wi-Fi" {
                format!("{name} (Wi-Fi) is down, so it is not connected.")
            } else {
                format!("{name} is down, so no cable is connected there.")
            }),
        }
    }
    if rng.chance(0.5) {
        sentences
            .push("lo (127.0.0.1) is the loopback, reachable only from this machine.".to_string());
    }
    Explained {
        command: "ip addr".to_string(),
        output: lines.join("\n"),
        answer: fit(sentences),
        questions: &[
            "what is my ip?",
            "am I connected?",
            "which interface is up?",
            "what is my local address?",
            "is my wifi connected?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// ss -tuln

#[derive(Clone, Copy)]
struct Service {
    port: u64,
    /// What to call it; None for a port we cannot name.
    name: Option<&'static str>,
    tcp: bool,
    udp: bool,
    /// IPv4 and (optional) IPv6 listen addresses.
    v4: &'static str,
    v6: Option<&'static str>,
}

/// Well-known services with the addresses they usually listen on.
const KNOWN_SERVICES: &[Service] = &[
    known(22, "SSH", true, false, "0.0.0.0", Some("[::]")),
    known(53, "DNS", true, true, "127.0.0.53%lo", None),
    known(
        631,
        "CUPS printing",
        true,
        false,
        "127.0.0.1",
        Some("[::1]"),
    ),
    known(5432, "PostgreSQL", true, false, "127.0.0.1", Some("[::1]")),
    known(3306, "MySQL", true, false, "127.0.0.1", None),
    known(6379, "Redis", true, false, "127.0.0.1", Some("[::1]")),
    known(80, "HTTP", true, false, "0.0.0.0", Some("[::]")),
    known(443, "HTTPS", true, false, "0.0.0.0", Some("[::]")),
    known(5353, "mDNS", false, true, "0.0.0.0", Some("[::]")),
    known(25, "SMTP mail", true, false, "127.0.0.1", Some("[::1]")),
];

/// A named service (shorthand for the table above).
const fn known(
    port: u64,
    name: &'static str,
    tcp: bool,
    udp: bool,
    v4: &'static str,
    v6: Option<&'static str>,
) -> Service {
    Service {
        port,
        name: Some(name),
        tcp,
        udp,
        v4,
        v6,
    }
}

fn is_loopback(addr: &str) -> bool {
    addr.starts_with("127.") || addr == "[::1]"
}

fn ss(split: Split, rng: &mut Rng) -> Explained {
    let mut known = KNOWN_SERVICES.to_vec();
    rng.shuffle(&mut known);
    let mut services = Vec::new();
    for mut service in known {
        let p = match service.port {
            22 | 53 => 0.7,
            631 => 0.4,
            _ => 0.25,
        };
        if services.len() < 5 && rng.chance(p) {
            // Databases are sometimes (mis)configured to listen on every address.
            if matches!(service.port, 5432 | 3306 | 6379) && rng.chance(0.3) {
                service.v4 = "0.0.0.0";
            }
            services.push(service);
        }
    }
    for _ in 0..rng.below(3) {
        let mut port = span(split, rng, (3000, 9999), (10_000, 65_000));
        while KNOWN_SERVICES.iter().any(|k| k.port == port) {
            port += 1;
        }
        let v4 = if rng.chance(0.5) {
            "127.0.0.1"
        } else {
            "0.0.0.0"
        };
        services.push(Service {
            port,
            name: None,
            tcp: true,
            udp: false,
            v4,
            v6: None,
        });
    }
    if services.is_empty() {
        services.push(Service {
            port: 22,
            name: Some("SSH"),
            tcp: true,
            udp: false,
            v4: "0.0.0.0",
            v6: Some("[::]"),
        });
    }

    // Rows: (netid, state, recv-q, send-q, local address, port, peer address); UDP first.
    let mut rows = Vec::new();
    for udp in [true, false] {
        for s in services.iter().filter(|s| if udp { s.udp } else { s.tcp }) {
            let send = if udp {
                0
            } else {
                *rng.choose(&[128u64, 4096, 511, 244, 80, 50])
            };
            for addr in std::iter::once(s.v4).chain(s.v6) {
                let peer = if addr.starts_with('[') {
                    "[::]"
                } else {
                    "0.0.0.0"
                };
                let (netid, state) = if udp {
                    ("udp", "UNCONN")
                } else {
                    ("tcp", "LISTEN")
                };
                rows.push((netid, state, send, addr, s.port, peer));
            }
        }
    }
    let local_width = rows.iter().map(|r| r.3.len()).max().unwrap_or(0).max(13);
    let mut lines = vec![format!(
        "{:<5} {:<6} {:<6} {:<6} {:>w$} {}",
        "Netid",
        "State",
        "Recv-Q",
        "Send-Q",
        "Local Address:Port",
        "Peer Address:PortProcess",
        w = local_width + 6
    )];
    for (netid, state, send, addr, port, peer) in &rows {
        lines.push(format!(
            "{netid:<5} {state:<6} {:<6} {send:<6} {addr:>local_width$}:{port:<6} {peer:>14}:*",
            0
        ));
    }

    let describe = |s: &Service| match s.name {
        Some(name) => format!("{name} (port {})", s.port),
        None => format!("a program on port {}", s.port),
    };
    let open: Vec<&Service> = services.iter().filter(|s| !is_loopback(s.v4)).collect();
    let local: Vec<&Service> = services.iter().filter(|s| is_loopback(s.v4)).collect();
    let open_list: Vec<String> = open.iter().map(|s| describe(s)).collect();
    let local_list: Vec<String> = local.iter().map(|s| describe(s)).collect();
    let mut sentences = Vec::new();
    if !open.is_empty() {
        let list = list_capped(&open_list, 3);
        sentences.push(match rng.below(2) {
            0 => format!(
                "{list} {} listening and reachable from the network.",
                if open.len() == 1 { "is" } else { "are" }
            ),
            _ => format!("Open to the network: {list}."),
        });
    }
    if !local.is_empty() {
        let list = list_capped(&local_list, 3);
        sentences.push(match rng.below(2) {
            0 => format!(
                "{list} only {} connections from this machine.",
                if local.len() == 1 {
                    "accepts"
                } else {
                    "accept"
                }
            ),
            _ => format!("Only reachable from this machine: {list}."),
        });
    }
    if let Some(db) = open.iter().find(|s| matches!(s.port, 5432 | 3306 | 6379)) {
        sentences.push(format!(
            "{} is open to the network, which is risky unless you meant it.",
            db.name.unwrap_or("That database")
        ));
    } else if open.iter().any(|s| s.port == 22) {
        sentences.push("SSH being open means others can try to log in, so use keys.".to_string());
    } else if services.iter().any(|s| s.name.is_none()) {
        sentences.push("To see which program owns a port, run ss -tulnp with sudo.".to_string());
    }
    Explained {
        command: "ss -tuln".to_string(),
        output: trimmed(&lines),
        answer: fit(sentences),
        questions: &[
            "which ports are open?",
            "what is listening?",
            "is anything exposed?",
            "what services are running?",
            "is this safe?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// git status

fn git_status(split: Split, rng: &mut Rng) -> Explained {
    let branch = BRANCHES.pick(split, rng);
    let (lo, hi) = match split {
        Split::Train => (1, 9),
        Split::Dev => (10, 60),
    };
    let commits = |n: u64| format!("{n} commit{}", if n == 1 { "" } else { "s" });
    let upstream = format!("origin/{branch}");
    let mut lines = vec![format!("On branch {branch}")];
    let status = match rng.below(6) {
        0 | 1 => {
            lines.push(format!("Your branch is up to date with '{upstream}'."));
            format!(", in sync with {upstream}.")
        }
        2 => {
            let n = between(rng, lo, hi);
            lines.push(format!(
                "Your branch is ahead of '{upstream}' by {}.",
                commits(n)
            ));
            lines.push("  (use \"git push\" to publish your local commits)".to_string());
            format!(
                ", {} ahead of {upstream}, so you have local work to push.",
                commits(n)
            )
        }
        3 => {
            let n = between(rng, lo, hi);
            lines.push(format!(
                "Your branch is behind '{upstream}' by {}, and can be fast-forwarded.",
                commits(n)
            ));
            lines.push("  (use \"git pull\" to update your local branch)".to_string());
            format!(
                ", {} behind {upstream}; git pull will bring it up to date.",
                commits(n)
            )
        }
        4 => {
            let (a, b) = (between(rng, lo, hi), between(rng, lo, hi));
            lines.push(format!("Your branch and '{upstream}' have diverged,"));
            lines.push(format!(
                "and have {a} and {b} different commits each, respectively."
            ));
            lines.push(
                "  (use \"git pull\" if you want to integrate the remote branch with yours)"
                    .to_string(),
            );
            format!(", which has split from {upstream}: {a} local and {b} remote commits differ.")
        }
        _ => ", which is not on the remote yet.".to_string(),
    };
    let has_upstream = lines.len() > 1;

    let clean = rng.chance(0.25);
    let mut files = REPO_FILES.pick_some(split, rng, 8);
    let mut take = |rng: &mut Rng, max: u64| -> Vec<&str> {
        let n = if clean {
            0
        } else {
            between(rng, 0, max) as usize
        };
        files.drain(..n.min(files.len())).collect()
    };
    let staged = take(rng, 3);
    let unstaged = take(rng, 3);
    let untracked = take(rng, 2);
    let staged: Vec<(&str, &str)> = staged
        .into_iter()
        .map(|f| {
            (
                f,
                *rng.choose(&["modified:   ", "new file:   ", "deleted:    "]),
            )
        })
        .collect();
    let unstaged: Vec<(&str, &str)> = unstaged
        .into_iter()
        .map(|f| {
            (
                f,
                if rng.chance(0.8) {
                    "modified:   "
                } else {
                    "deleted:    "
                },
            )
        })
        .collect();

    let nothing = staged.is_empty() && unstaged.is_empty() && untracked.is_empty();
    if has_upstream {
        lines.push(String::new());
    }
    if nothing {
        lines.push("nothing to commit, working tree clean".to_string());
    }
    if !staged.is_empty() {
        lines.push("Changes to be committed:".to_string());
        lines.push("  (use \"git restore --staged <file>...\" to unstage)".to_string());
        lines.extend(staged.iter().map(|(f, kind)| format!("\t{kind}{f}")));
        lines.push(String::new());
    }
    if !unstaged.is_empty() {
        let any_deleted = unstaged.iter().any(|(_, k)| k.starts_with("deleted"));
        lines.push("Changes not staged for commit:".to_string());
        lines.push(format!(
            "  (use \"git {} <file>...\" to update what will be committed)",
            if any_deleted { "add/rm" } else { "add" }
        ));
        lines.push(
            "  (use \"git restore <file>...\" to discard changes in working directory)".to_string(),
        );
        lines.extend(unstaged.iter().map(|(f, kind)| format!("\t{kind}{f}")));
        lines.push(String::new());
    }
    if !untracked.is_empty() {
        lines.push("Untracked files:".to_string());
        lines
            .push("  (use \"git add <file>...\" to include in what will be committed)".to_string());
        lines.extend(untracked.iter().map(|f| format!("\t{f}")));
        lines.push(String::new());
    }
    if staged.is_empty() && !unstaged.is_empty() {
        lines.push(
            "no changes added to commit (use \"git add\" and/or \"git commit -a\")".to_string(),
        );
    } else if staged.is_empty() && unstaged.is_empty() && !untracked.is_empty() {
        lines.push(
            "nothing added to commit but untracked files present (use \"git add\" to track)"
                .to_string(),
        );
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    let names = |files: &[&str]| -> String {
        list_capped(&files.iter().map(|f| f.to_string()).collect::<Vec<_>>(), 2)
    };
    let verb = |n: usize, one: &'static str, many: &'static str| if n == 1 { one } else { many };
    let mut sentences = vec![format!("You are on branch {branch}{status}")];
    if nothing {
        sentences.push("There are no changes: everything is committed.".to_string());
    }
    if !staged.is_empty() {
        let f: Vec<&str> = staged.iter().map(|(f, _)| *f).collect();
        sentences.push(format!(
            "{} {} staged and ready to commit.",
            names(&f),
            verb(f.len(), "is", "are")
        ));
    }
    if !unstaged.is_empty() {
        let f: Vec<&str> = unstaged.iter().map(|(f, _)| *f).collect();
        sentences.push(format!(
            "{} {} changes that are not staged yet.",
            names(&f),
            verb(f.len(), "has", "have")
        ));
    }
    if !untracked.is_empty() {
        sentences.push(format!(
            "{} {} new and not tracked by Git.",
            names(&untracked),
            verb(untracked.len(), "is", "are")
        ));
    }
    if !staged.is_empty() {
        sentences.push("Run git commit to save the staged changes.".to_string());
    } else if !nothing {
        sentences.push("Use git add and then git commit to save your work.".to_string());
    }
    Explained {
        command: "git status".to_string(),
        output: lines.join("\n"),
        answer: fit(sentences),
        questions: &[
            "what changed?",
            "what should I do next?",
            "do I need to commit?",
            "am I up to date?",
            "is my work saved?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// uname -a

fn uname(split: Split, rng: &mut Rng) -> Explained {
    let host = HOSTS.pick(split, rng);
    let date = format!("2024-{:02}-{:02}", between(rng, 1, 12), between(rng, 1, 28));
    let clock = format!(
        "{} {} {:>2} {:02}:{:02}:{:02} UTC 2024",
        rng.choose(WEEKDAYS),
        rng.choose(MONTHS),
        between(rng, 1, 28),
        rng.below(24),
        rng.below(60),
        rng.below(60)
    );
    // (distro, kernel release, build string, machine)
    let (distro, kernel, build, machine) = match (split, rng.below(3)) {
        (Split::Train, 0) => {
            let abi = between(rng, 17, 28);
            let patch = between(rng, 69, 119);
            (
                "Debian",
                format!("6.1.0-{abi}-amd64"),
                format!("#1 SMP PREEMPT_DYNAMIC Debian 6.1.{patch}-1 ({date})"),
                "x86_64",
            )
        }
        (Split::Train, 1) => {
            let version = format!("6.{}.{}", between(rng, 6, 8), between(rng, 9, 15));
            (
                "Kali",
                format!("{version}-amd64"),
                format!("#1 SMP PREEMPT_DYNAMIC Kali {version}-1kali1 ({date})"),
                "x86_64",
            )
        }
        (Split::Train, _) => {
            let patch = between(rng, 20, 51);
            (
                "Raspberry Pi OS",
                format!("6.6.{patch}+rpt-rpi-v8"),
                format!("#1 SMP PREEMPT Debian 1:6.6.{patch}-1+rpt1 ({date})"),
                "aarch64",
            )
        }
        (Split::Dev, 0) => {
            let abi = between(rng, 31, 60);
            (
                "Ubuntu",
                format!("6.8.0-{abi}-generic"),
                format!("#{}~22.04.1-Ubuntu SMP PREEMPT_DYNAMIC {clock}", abi + 1),
                "x86_64 x86_64 x86_64",
            )
        }
        (Split::Dev, 1) => (
            "Arch Linux",
            format!("6.{}.{}-arch1-1", between(rng, 9, 12), between(rng, 1, 9)),
            format!("#1 SMP PREEMPT_DYNAMIC {clock}"),
            "x86_64",
        ),
        (Split::Dev, _) => (
            "Fedora",
            format!(
                "6.{}.{}-200.fc40.x86_64",
                between(rng, 9, 11),
                between(rng, 1, 12)
            ),
            format!("#1 SMP PREEMPT_DYNAMIC {clock}"),
            "x86_64",
        ),
    };
    let output = format!("Linux {host} {kernel} {build} {machine} GNU/Linux");
    let arch = machine.split(' ').next().unwrap_or(machine);
    let cpu = if arch == "aarch64" {
        "a 64-bit ARM processor"
    } else {
        "a 64-bit Intel or AMD processor"
    };
    let style = rng.below(3);
    let lead = match style {
        0 => format!(
            "This is {host}, a Linux machine running kernel {kernel} from {distro} on {cpu} ({arch})."
        ),
        1 => format!("You are on {distro} ({host}) with Linux kernel {kernel}, built for {arch}."),
        _ => format!("The kernel is Linux {kernel}, a {distro} build, on the machine {host}."),
    };
    let mut sentences = vec![lead];
    if style != 0 && rng.chance(0.5) {
        sentences.push(format!("{arch} means {cpu}."));
    }
    Explained {
        command: "uname -a".to_string(),
        output,
        answer: fit(sentences),
        questions: &[
            "what system is this?",
            "which kernel is this?",
            "what os am I on?",
            "what cpu architecture is this?",
            "which linux is this?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// nproc, whoami, id, wc -l

fn nproc(split: Split, rng: &mut Rng) -> Explained {
    let cores = match split {
        Split::Train => *rng.choose(&[1u64, 2, 4, 8, 12, 16]),
        Split::Dev => *rng.choose(&[6u64, 10, 20, 24, 32, 64]),
    };
    let unit = if cores == 1 { "core" } else { "cores" };
    let lead = match rng.below(2) {
        0 => format!("This machine has {cores} CPU {unit} that programs can use."),
        _ => format!("{cores} CPU {unit} (counting hyper-threads) are available."),
    };
    let verdict = match cores {
        0..=2 => "That is small, so big builds will be slow.",
        3..=8 => "That is enough for everyday work and moderate builds.",
        _ => "That is a lot; builds can run many jobs in parallel.",
    };
    let hint = format!("A load average near {cores} means every core is busy.");
    Explained {
        command: "nproc".to_string(),
        output: cores.to_string(),
        answer: fit(vec![lead, verdict.to_string(), hint]),
        questions: &[
            "is that a lot?",
            "how many cores do I have?",
            "is that enough for builds?",
            "how many cpus is that?",
            "how many jobs can I run at once?",
        ],
    }
}

const ROOT_WARNING: &str =
    "That is the administrator account: every command can change the whole system, so be careful.";

fn whoami(split: Split, rng: &mut Rng) -> Explained {
    let user = if rng.chance(0.15) {
        "root"
    } else {
        USERS.pick(split, rng)
    };
    let sentences = if user == "root" {
        vec![
            "You are logged in as root.".to_string(),
            ROOT_WARNING.to_string(),
        ]
    } else {
        vec![
            match rng.below(2) {
                0 => format!("You are logged in as {user}."),
                _ => format!("This shell runs as the user {user}."),
            },
            "That is a normal account, not root.".to_string(),
        ]
    };
    Explained {
        command: "whoami".to_string(),
        output: user.to_string(),
        answer: fit(sentences),
        questions: &[
            "who am I logged in as?",
            "am I root?",
            "which user is this?",
            "is that an admin?",
            "what account is this?",
        ],
    }
}

fn id(split: Split, rng: &mut Rng) -> Explained {
    if rng.chance(0.1) {
        return Explained {
            command: "id".to_string(),
            output: "uid=0(root) gid=0(root) groups=0(root)".to_string(),
            answer: fit(vec![
                "You are root (uid 0).".to_string(),
                ROOT_WARNING.to_string(),
            ]),
            questions: ID_QUESTIONS,
        };
    }
    let user = USERS.pick(split, rng);
    let uid = span(split, rng, (1000, 1000), (1001, 1009));
    let mut groups: Vec<(u64, &str)> = vec![(uid, user)];
    let candidates = [
        (4, "adm"),
        (24, "cdrom"),
        (27, "sudo"),
        (30, "dip"),
        (46, "plugdev"),
        (100, "users"),
        (between(rng, 105, 125), "lpadmin"),
        (between(rng, 126, 140), "wireshark"),
        (between(rng, 990, 999), "docker"),
    ];
    for g in candidates {
        let p = if g.1 == "sudo" { 0.6 } else { 0.4 };
        if rng.chance(p) {
            groups.push(g);
        }
    }
    groups.sort_by_key(|g| g.0);
    let list = groups
        .iter()
        .map(|(gid, name)| format!("{gid}({name})"))
        .collect::<Vec<_>>()
        .join(",");
    let output = format!("uid={uid}({user}) gid={uid}({user}) groups={list}");

    let has = |name: &str| groups.iter().any(|g| g.1 == name);
    let mut sentences = vec![match rng.below(2) {
        0 => format!("You are {user}, user ID {uid}."),
        _ => format!("This is the account {user} (uid {uid}), a normal user."),
    }];
    if has("sudo") {
        sentences.push(
            "You are in the sudo group, so you can run admin commands with sudo.".to_string(),
        );
    } else {
        sentences
            .push("You are not in the sudo group, so you cannot run admin commands.".to_string());
    }
    if has("docker") {
        sentences.push(
            "The docker group lets you run containers without sudo, which is close to root."
                .to_string(),
        );
    } else if has("wireshark") {
        sentences.push("The wireshark group lets you capture network traffic.".to_string());
    }
    Explained {
        command: "id".to_string(),
        output,
        answer: fit(sentences),
        questions: ID_QUESTIONS,
    }
}

const ID_QUESTIONS: &[&str] = &[
    "can I use sudo?",
    "what groups am I in?",
    "am I an admin?",
    "what is my user id?",
    "what can this account do?",
];

fn wc_l(split: Split, rng: &mut Rng) -> Explained {
    // Line counts only make sense for text, so skip documents like resume.pdf.
    let mut file = FILES.pick(split, rng);
    while file.ends_with(".pdf") || file.ends_with(".xlsx") {
        file = FILES.pick(split, rng);
    }
    let lines = if rng.chance(0.05) {
        0
    } else {
        span(split, rng, (1, 3_000), (3_001, 250_000))
    };
    let lead = if lines == 0 {
        format!("{file} is empty: it has 0 lines.")
    } else {
        let unit = if lines == 1 { "line" } else { "lines" };
        match rng.below(3) {
            0 => format!("{file} has {lines} {unit}."),
            1 => format!("There are {lines} {unit} in {file}."),
            _ => format!("{lines} {unit}: that is how long {file} is."),
        }
    };
    let verdict = match lines {
        0 => "",
        1..=60 => "It is short enough to read in one go.",
        61..=2000 => "",
        _ => "It is long; head or less shows it a page at a time.",
    };
    let mut sentences = vec![lead, verdict.to_string()];
    if rng.chance(0.3) {
        sentences.push(
            "wc counts newline characters, so a last line without one is not counted.".to_string(),
        );
    }
    Explained {
        command: format!("wc -l {file}"),
        output: format!("{lines} {file}"),
        answer: fit(sentences),
        questions: &[
            "how long is the file?",
            "how many lines is that?",
            "is that a big file?",
            "so how many lines?",
            "what does the number mean?",
        ],
    }
}

// ---------------------------------------------------------------------------------------------
// lsblk

/// A size as lsblk prints it, from tenths of a GiB: "475.5G", "1.8T".
fn lsblk_size(tenths_gib: u64) -> String {
    if tenths_gib >= 10_240 {
        format!("{:.1}T", tenths_gib as f64 / 10_240.0)
    } else {
        format!("{}.{}G", tenths_gib / 10, tenths_gib % 10)
    }
}

/// Device major number: sd disks are 8, virtio disks 253, NVMe 259.
fn major(disk: &str) -> u64 {
    if disk.starts_with("nvme") {
        259
    } else if disk.starts_with("vd") {
        253
    } else {
        8
    }
}

/// First minor number of a disk: sda 0, sdb 16, sdc 32 …; NVMe and virtio start at 0.
fn first_minor(disk: &str) -> u64 {
    if disk.starts_with("sd") {
        let letter = disk.as_bytes().get(2).copied().unwrap_or(b'a');
        u64::from(letter.saturating_sub(b'a')) * 16
    } else {
        0
    }
}

struct BlockRow {
    name: String,
    majmin: String,
    removable: bool,
    size: String,
    kind: &'static str,
    mount: String,
}

fn lsblk(split: Split, rng: &mut Rng) -> Explained {
    let user = USERS.pick(split, rng);
    let main = DISKS.pick(split, rng);
    let main_size = match split {
        Split::Train => *rng.choose(&[1192u64, 2385, 4769]),
        Split::Dev => *rng.choose(&[9315u64, 9539, 18630]),
    };
    let (efi_size, efi_text) = *rng.choose(&[(5u64, "512M"), (10, "1G")]);
    let swap = if rng.chance(0.5) {
        Some(*rng.choose(&[(10u64, "976M"), (20, "2G"), (80, "8G")]))
    } else {
        None
    };
    let root_size = main_size - efi_size - swap.map_or(0, |s| s.0);
    let usb = if rng.chance(0.6) {
        let name = EXTRA_DISKS.pick(split, rng);
        let size = match split {
            Split::Train => *rng.choose(&[75u64, 146, 289]),
            Split::Dev => *rng.choose(&[573u64, 1146, 2333]),
        };
        let mount = if rng.chance(0.7) {
            format!("/media/{user}/{}", LABELS.pick(split, rng))
        } else {
            String::new()
        };
        Some((name, size, mount))
    } else {
        None
    };

    // Each disk with its partitions, listed in device-number order like lsblk does.
    let mut disks: Vec<(u64, Vec<BlockRow>)> = Vec::new();
    let (maj, min) = (major(main), first_minor(main));
    let mut main_rows = vec![
        BlockRow {
            name: main.to_string(),
            majmin: format!("{maj}:{min}"),
            removable: false,
            size: lsblk_size(main_size),
            kind: "disk",
            mount: String::new(),
        },
        BlockRow {
            name: part(main, 1),
            majmin: format!("{maj}:{}", min + 1),
            removable: false,
            size: efi_text.to_string(),
            kind: "part",
            mount: "/boot/efi".to_string(),
        },
        BlockRow {
            name: part(main, 2),
            majmin: format!("{maj}:{}", min + 2),
            removable: false,
            size: lsblk_size(root_size),
            kind: "part",
            mount: "/".to_string(),
        },
    ];
    if let Some((_, text)) = swap {
        main_rows.push(BlockRow {
            name: part(main, 3),
            majmin: format!("{maj}:{}", min + 3),
            removable: false,
            size: text.to_string(),
            kind: "part",
            mount: "[SWAP]".to_string(),
        });
    }
    disks.push((maj, main_rows));
    if let Some((name, size, mount)) = &usb {
        let (maj, min) = (major(name), first_minor(name));
        disks.push((
            maj,
            vec![
                BlockRow {
                    name: name.to_string(),
                    majmin: format!("{maj}:{min}"),
                    removable: true,
                    size: lsblk_size(*size),
                    kind: "disk",
                    mount: String::new(),
                },
                BlockRow {
                    name: part(name, 1),
                    majmin: format!("{maj}:{}", min + 1),
                    removable: true,
                    size: lsblk_size(*size),
                    kind: "part",
                    mount: mount.clone(),
                },
            ],
        ));
    }
    disks.sort_by_key(|d| d.0);

    // lsblk draws the tree with |- and `- in a plain (non-UTF-8) locale.
    let mut tree = Vec::new();
    for (_, rows) in &disks {
        for (i, row) in rows.iter().enumerate() {
            let prefix = match i {
                0 => "",
                _ if i + 1 == rows.len() => "`-",
                _ => "|-",
            };
            tree.push((format!("{prefix}{}", row.name), row));
        }
    }
    let width = tree.iter().map(|t| t.0.len()).max().unwrap_or(4).max(4);
    let mut lines = vec![format!(
        "{:<width$} {:>7} {:>2} {:>6} {:>2} {:<4} {}",
        "NAME", "MAJ:MIN", "RM", "SIZE", "RO", "TYPE", "MOUNTPOINTS"
    )];
    for (name, row) in &tree {
        lines.push(format!(
            "{name:<width$} {:>7} {:>2} {:>6} {:>2} {:<4} {}",
            row.majmin,
            u8::from(row.removable),
            row.size,
            0,
            row.kind,
            row.mount
        ));
    }

    let (root_name, size) = (part(main, 2), lsblk_size(main_size));
    let mut sentences = vec![match rng.below(2) {
        0 => format!(
            "{main} is the main disk ({size}); its partition {root_name} holds the system (/)."
        ),
        _ => format!("The system lives on {root_name}, a partition of the {size} disk {main}."),
    }];
    if let Some((name, size, mount)) = &usb {
        let size = lsblk_size(*size);
        sentences.push(if mount.is_empty() {
            format!("{name} ({size}) is a removable drive that is plugged in but not mounted.")
        } else {
            format!("{name} ({size}) is a removable drive (RM is 1), mounted at {mount}.")
        });
    }
    let swap_clause = match swap {
        Some((_, text)) => format!(", and {} ({text}) is swap space", part(main, 3)),
        None => String::new(),
    };
    sentences.push(format!(
        "{} ({efi_text}) is the EFI boot partition{swap_clause}.",
        part(main, 1)
    ));
    Explained {
        command: "lsblk".to_string(),
        output: trimmed(&lines),
        answer: fit(sentences),
        questions: &[
            "which disk is which?",
            "where is my usb drive?",
            "what disks do I have?",
            "which one is the system disk?",
            "what are these partitions?",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ALLOWLIST;

    fn all_samples(split: Split, seed: u64) -> Vec<Sample> {
        let mut rng = Rng::new(seed);
        let mut samples = Vec::new();
        for index in 0..COMMANDS.len() {
            for _ in 0..200 {
                samples.push(sample(index, split, &mut rng));
            }
        }
        samples
    }

    #[test]
    fn test_every_sample_is_faithful_and_well_formed() {
        for split in [Split::Train, Split::Dev] {
            for s in all_samples(split, 7) {
                let context = format!("{split:?} {}\n{}\n-> {}", s.command, s.output, s.answer);
                assert!(faithful(&s.answer, &s.output), "unfaithful: {context}");
                for text in [&s.command, &s.output, &s.question, &s.answer] {
                    assert!(!text.is_empty(), "empty field: {context}");
                    assert!(text.is_ascii(), "non-ASCII: {context}");
                    assert!(!text.contains("<|"), "special token: {context}");
                }
                assert!(s.output.lines().count() <= 25, "too many lines: {context}");
                assert!(s.output.len() <= 1_500, "output too long: {context}");
                assert!(!s.output.ends_with('\n'), "trailing newline: {context}");
                assert!(s.answer.len() <= MAX_ANSWER, "answer too long: {context}");
                assert!(!s.answer.contains('\n'), "multi-line answer: {context}");
            }
        }
    }

    #[test]
    fn test_command_forms() {
        let mut rng = Rng::new(3);
        for (index, form) in COMMANDS.iter().enumerate() {
            let s = sample(index, Split::Train, &mut rng);
            match form.strip_suffix("{file}") {
                Some(prefix) => assert!(s.command.starts_with(prefix)),
                None => assert_eq!(&s.command, form),
            }
        }
    }

    #[test]
    fn test_same_seed_same_samples() {
        assert_eq!(all_samples(Split::Train, 11), all_samples(Split::Train, 11));
        assert_eq!(all_samples(Split::Dev, 11), all_samples(Split::Dev, 11));
        assert_ne!(all_samples(Split::Train, 11), all_samples(Split::Train, 12));
    }

    #[test]
    fn test_numbers() {
        assert_eq!(numbers("83%"), ["83"]);
        assert_eq!(numbers("inet 192.168.1.4/24"), ["192.168.1.4", "24"]);
        assert_eq!(numbers("1.5G"), ["1.5"]);
        assert_eq!(numbers("v2"), ["2"]);
        assert_eq!(numbers("The load is 40."), ["40"]);
        assert_eq!(
            numbers("up  4:05, load 0.52, 0.48"),
            ["4", "05", "0.52", "0.48"]
        );
        assert!(numbers("no digits here.").is_empty());
    }

    #[test]
    fn test_faithful() {
        assert!(faithful(
            "It is 83% full.",
            "/dev/sda2  234G  180G  43G  83% /"
        ));
        assert!(!faithful(
            "It is 84% full.",
            "/dev/sda2  234G  180G  43G  83% /"
        ));
        assert!(!faithful("Five of 10.", "1.5 and 10.5"));
        assert!(faithful("No numbers at all.", "anything 42"));
    }

    #[test]
    fn test_grounded() {
        assert!(grounded(
            "You are logged in as priya. That is a normal account, not root.",
            "priya"
        ));
        assert!(!grounded(
            "You are logged in as md. That is a normal account, not root.",
            "priya"
        ));
        // Cut off.
        assert!(!grounded("You are logged in", "priya"));
        // Most true answers are allowed, also on names never trained on (about 90%; the rest are
        // mostly `uname` answers that name the system from a hint).
        let all = all_samples(Split::Dev, 4);
        let ok = all
            .iter()
            .filter(|s| grounded(&s.answer, &s.output))
            .count();
        assert!(ok * 100 >= all.len() * 85, "{ok} of {}", all.len());
    }

    #[test]
    fn test_train_and_dev_names_are_disjoint() {
        let pools = [
            &HOSTS,
            &USERS,
            &FOLDERS,
            &FILES,
            &DISKS,
            &EXTRA_DISKS,
            &MOUNTS,
            &LABELS,
            &WIRED,
            &WIFI,
            &BRANCHES,
            &REPO_FILES,
        ];
        for pool in pools {
            for name in pool.dev {
                assert!(!pool.train.contains(name), "{name} is in both splits");
            }
        }
        // Disks, extra disks and interfaces also must not cross between pools of one split.
        for name in DISKS.dev.iter().chain(EXTRA_DISKS.dev) {
            assert!(!DISKS.train.contains(name) && !EXTRA_DISKS.train.contains(name));
        }
        for (name, _) in PROGRAMS.dev {
            assert!(PROGRAMS.train.iter().all(|(n, _)| n != name), "{name}");
        }
        // Each program's name appears in its COMMAND text, so answers copy it from the output.
        for (name, cmd) in PROGRAMS.train.iter().chain(PROGRAMS.dev) {
            assert!(cmd.contains(name), "{name} not in {cmd}");
        }
    }

    #[test]
    fn test_dev_outputs_use_dev_hostnames() {
        let mut rng = Rng::new(5);
        for _ in 0..100 {
            let s = sample(10, Split::Dev, &mut rng);
            let host = s.output.split(' ').nth(1).unwrap();
            assert!(HOSTS.dev.contains(&host) && !HOSTS.train.contains(&host));
        }
    }

    #[test]
    fn test_programs_are_allowed() {
        for form in COMMANDS {
            let program = form.split(' ').next().unwrap();
            assert!(
                ALLOWLIST.contains(&program),
                "{program} is not on the allowlist"
            );
        }
    }

    #[test]
    fn test_ps_rows_are_sorted() {
        let mut rng = Rng::new(9);
        for (index, column) in [(2, 2), (3, 3)] {
            for _ in 0..50 {
                let s = sample(index, Split::Dev, &mut rng);
                let values: Vec<f64> = s
                    .output
                    .lines()
                    .skip(1)
                    .map(|l| l.split_whitespace().nth(column).unwrap().parse().unwrap())
                    .collect();
                assert!(values.windows(2).all(|w| w[0] >= w[1]), "{}", s.output);
            }
        }
    }

    #[test]
    fn test_helpers() {
        assert_eq!(human_k(4), "4.0K");
        assert_eq!(human_k(1024 * 1024 * 234), "234G");
        assert_eq!(free_h(0), "0B");
        assert_eq!(free_h(812), "812Mi");
        assert_eq!(free_h(2048), "2.0Gi");
        assert_eq!(part("sda", 2), "sda2");
        assert_eq!(part("nvme0n1", 2), "nvme0n1p2");
        assert_eq!(count_of(1, "file", "files"), "one file");
        assert_eq!(
            join_and(&["a".to_string(), "b".to_string(), "c".to_string()]),
            "a, b and c"
        );
        assert_eq!(lsblk_size(4755), "475.5G");
    }
}
