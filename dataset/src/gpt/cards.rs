// Explanation cards: the tiny GPT's "textbook" (add-tiny-gpt, design decision 5).
//
// The GPT is trained from scratch on a few megabytes of text, so it knows only what that text
// says. If a user asks "what is df?" or "do you use a shell?", the only answers it can give are
// (pieces of) the answers written here. That is why every sentence below must be TRUE, both for
// the Linux/GNU tool and for Cyore as it is built today: a tiny model does not check facts, it
// repeats them. A wrong card becomes a confident wrong answer.
//
// Style matters too. The model learns *how* to answer from these cards as much as *what* to say,
// so they all use the same shape: short plain sentences, the program's name first, what it does,
// the safe form Cyore runs ("Cyore runs it as df -h."), and whether it changes anything. No
// markdown, no backticks and ASCII only, so the answers look the same in a terminal and never
// contain the transcript's special tokens (`<|user|>` and friends).
//
// Five kinds of text live here:
//   PROGRAM_CARDS          one card per program Cyore may run (catalog::ALLOWLIST)
//   CYORE_CARDS            Cyore's own built-in tools and commands (agent help.rs / README)
//   QUESTIONS              generic ways to ask about any card ("what is {name}")
//   OUT_OF_DOMAIN(+REPLIES) requests Cyore cannot do, and the honest "I can't" replies
//   ABOUT_CYORE_QA, SMALL_TALK  questions about Cyore itself, and greetings
//
// The question phrasings must never equal a sentence the command dataset can produce for another
// intent: the GPT would then learn two different answers for one request (a command and a
// paragraph). The tests below check that against every phrasing of the catalog.

/// One program (or Cyore feature) and what to say about it.
pub struct Card {
    /// The name as the user says it: an ALLOWLIST program ("df", "git", "searchsploit"), or a
    /// Cyore feature word for `CYORE_CARDS` ("scan", "teach", "remember", …).
    pub name: &'static str,
    /// 2–4 short, plain sentences. No markdown, no backticks, ASCII only, under 400 characters.
    /// Mention the usual safe form Cyore runs (e.g. "Cyore runs it as df -h.") where there is one.
    pub answer: &'static str,
    /// Extra, card-specific question phrasings (may be empty); `{name}` is replaced by `name`.
    pub questions: &'static [&'static str],
}

/// One card per program in `catalog::ALLOWLIST` except "cyore" (every one must be present).
/// The forms named are the catalog's command templates; the descriptions extend
/// `agent/src/explain.rs`.
pub const PROGRAM_CARDS: &[Card] = &[
    // ----- Files and folders -----
    Card {
        name: "ls",
        answer: "ls lists the files and folders in a folder. With -l it shows each file's permissions, owner, size and date, and -a includes hidden files whose names start with a dot. Cyore runs it as ls -la, or ls -lhS to sort by size and ls -lt to sort by time. It only reads, so it is safe.",
        questions: &[
            "what does ls -la mean",
            "what do the options of ls -la mean?",
        ],
    },
    Card {
        name: "pwd",
        answer: "pwd prints the full path of the folder you are in, such as /home/user/projects. Relative paths in other commands start from this folder. Cyore runs it as plain pwd. It only reads.",
        questions: &[],
    },
    Card {
        name: "cat",
        answer: "cat prints the whole contents of a file. With -n it numbers each line. Cyore runs it as cat followed by the file name, for example cat notes.txt. For a long file, head or tail show just the start or the end. It only reads.",
        questions: &["what does cat -n do"],
    },
    Card {
        name: "head",
        answer: "head prints the first lines of a file, 10 by default. The -n option sets how many lines. Cyore runs it as head -n 20 followed by the file name. It only reads.",
        questions: &[],
    },
    Card {
        name: "tail",
        answer: "tail prints the last lines of a file, 10 by default, which is handy for log files where the newest lines are at the end. The -n option sets how many lines. Cyore runs it as tail -n 20 followed by the file name. It only reads.",
        questions: &[],
    },
    Card {
        name: "wc",
        answer: "wc counts the lines, words and bytes in a file. With -l it counts only the lines. Cyore runs it as wc -l followed by the file name. It only reads.",
        questions: &["what does wc stand for"],
    },
    Card {
        name: "file",
        answer: "file looks at the first bytes of a file and guesses what kind of file it is, such as plain text, a PNG image or a Linux program. It goes by the contents, not by the name's extension. Cyore runs it as file followed by the file name. It only reads.",
        questions: &[],
    },
    Card {
        name: "stat",
        answer: "stat shows details about a file: its size, owner, permissions, inode number and the times it was last read, modified and changed. Cyore runs it as stat followed by the file name. It only reads.",
        questions: &[],
    },
    Card {
        name: "sha256sum",
        answer: "sha256sum computes a file's SHA-256 checksum, a long hexadecimal fingerprint of its contents. If a single byte changes, the checksum changes, so you can compare it with the checksum a download page publishes. Cyore runs it as sha256sum followed by the file name. It only reads.",
        questions: &["what is a sha256 checksum"],
    },
    Card {
        name: "md5sum",
        answer: "md5sum computes a file's MD5 checksum. It is fine for spotting accidental changes, but MD5 is broken for security, so use sha256sum to check a download. Cyore runs it as md5sum followed by the file name. It only reads.",
        questions: &[],
    },
    Card {
        name: "find",
        answer: "find searches a folder and all its subfolders for files that match tests such as a name pattern, a type, a size or an age. Cyore runs forms like find . -name *.txt, find . -type f -size +100M and find . -type f -mtime -1. Cyore refuses -delete, -exec and the other options that change files or start programs.",
        questions: &["what does find -name do"],
    },
    Card {
        name: "grep",
        answer: "grep searches for text inside files and prints the matching lines. Cyore runs it as grep -rn followed by the word and the folder: -r searches every file in the folder and its subfolders, and -n shows line numbers. grep -c counts the matching lines instead. It only reads.",
        questions: &["what does grep -rn mean"],
    },
    Card {
        name: "du",
        answer: "du measures how much disk space a folder and everything in it uses. Cyore runs it as du -sh for one total in K, M or G, or du -h -d 1 to show each subfolder one level deep. It only reads, though a very big folder can take a while.",
        questions: &["what does du -sh mean"],
    },
    Card {
        name: "mkdir",
        answer: "mkdir creates a new folder. Cyore runs it as mkdir -p, which also creates any missing parent folders and gives no error if the folder already exists. It never deletes or overwrites anything, and Cyore asks for y first like every command.",
        questions: &["what does mkdir -p do"],
    },
    Card {
        name: "touch",
        answer: "touch creates an empty file if it does not exist yet. If the file exists, it only updates the file's modification time and leaves the contents alone. Cyore runs it as touch followed by the file name.",
        questions: &[],
    },
    // ----- Disks and memory -----
    Card {
        name: "df",
        answer: "df shows how full each mounted disk is: its size, the used and available space, and the percentage used. Cyore runs it as df -h for sizes in K, M and G, or df -i to count inodes (file slots) instead of bytes. It only reads.",
        questions: &["what does df -h show", "what does df stand for"],
    },
    Card {
        name: "free",
        answer: "free shows how much memory (RAM) and swap is used and free. Cyore runs it as free -h for sizes in M and G. The available column is the best guide to how much memory programs can still use, because Linux lends spare memory to the disk cache. It only reads.",
        questions: &["what does free -h show"],
    },
    Card {
        name: "lsblk",
        answer: "lsblk lists the disks and their partitions as a tree, with each one's size, type and the folder it is mounted on. Cyore runs it as plain lsblk. It only reads and changes nothing on the disks.",
        questions: &[],
    },
    Card {
        name: "findmnt",
        answer: "findmnt lists the mounted file systems as a tree: where each one is mounted, which device it comes from, its type and its mount options. Cyore runs it as plain findmnt. It only reads.",
        questions: &[],
    },
    // ----- The system -----
    Card {
        name: "uname",
        answer: "uname shows information about the operating system kernel. Cyore runs uname -a for everything (kernel name, host name, kernel version and machine type) and uname -r for just the kernel version. It only reads.",
        questions: &["what does uname -a show"],
    },
    Card {
        name: "hostname",
        answer: "hostname prints this machine's name on the network. Cyore runs it as plain hostname, which only reads; it never changes the name.",
        questions: &[],
    },
    Card {
        name: "uptime",
        answer: "uptime shows the current time, how long the machine has been running, how many users are logged in, and the load average over the last 1, 5 and 15 minutes. Cyore runs it as plain uptime. It only reads.",
        questions: &["what is the load average in uptime"],
    },
    Card {
        name: "whoami",
        answer: "whoami prints the user name you are logged in as. Cyore runs it as plain whoami. It only reads. The id command shows the same user together with its groups.",
        questions: &[],
    },
    Card {
        name: "date",
        answer: "date prints the current date, time and time zone. Cyore runs it as plain date, or date +%Z to show only the time zone. It only reads; Cyore never sets the clock.",
        questions: &[],
    },
    Card {
        name: "cal",
        answer: "cal prints a calendar of the current month, laid out by week. Cyore runs it as plain cal. It only reads.",
        questions: &[],
    },
    Card {
        name: "lscpu",
        answer: "lscpu describes the processor: its architecture, model name, number of cores and threads, speed and cache sizes. Cyore runs it as plain lscpu. It only reads.",
        questions: &[],
    },
    Card {
        name: "nproc",
        answer: "nproc prints how many processing units (CPU threads) are available, as a single number. Cyore runs it as plain nproc. lscpu gives more detail about the processor. It only reads.",
        questions: &[],
    },
    // ----- Processes and users -----
    Card {
        name: "ps",
        answer: "ps lists running processes. Cyore runs ps aux, which shows every process of every user with its owner, PID, CPU and memory use and command. ps aux --sort=-%cpu puts the busiest first, and --sort=-%mem the biggest memory users. It only reads and never stops a process.",
        questions: &["what does ps aux mean", "what does ps aux show"],
    },
    Card {
        name: "pgrep",
        answer: "pgrep finds running processes by name and prints their process IDs. Cyore runs it as pgrep -a followed by the name, so the full command line is shown too. It only looks; Cyore never kills processes.",
        questions: &[],
    },
    Card {
        name: "who",
        answer: "who lists the users logged in right now, with their terminal and the time they logged in. Cyore runs it as plain who. The last command shows past logins instead. It only reads.",
        questions: &[],
    },
    Card {
        name: "last",
        answer: "last lists recent logins and reboots from the system's login records, newest first. Cyore runs it as last -n 20 to show the last 20 entries. It only reads.",
        questions: &[],
    },
    Card {
        name: "id",
        answer: "id prints your user ID, your main group and every group you belong to. Groups such as sudo or docker show which extra rights your user has. Cyore runs it as plain id. It only reads.",
        questions: &[],
    },
    Card {
        name: "env",
        answer: "env with no arguments prints all environment variables, one NAME=value per line. Cyore allows env only on its own, because env followed by a program would start that program. It only reads, but the output can include secrets such as tokens, so share it with care.",
        questions: &[],
    },
    Card {
        name: "printenv",
        answer: "printenv prints environment variables, or just one if you name it. Cyore runs printenv PATH to show the folders searched for programs, and printenv SHELL to show your login shell. It only reads.",
        questions: &["what does printenv PATH show"],
    },
    Card {
        name: "which",
        answer: "which shows the full path of the program that runs when you type its name, by searching the folders in PATH. Cyore runs it as which followed by the program name, for example which git. If it prints nothing, the program is not installed or not on your PATH.",
        questions: &[],
    },
    // ----- Network -----
    Card {
        name: "ip",
        answer: "ip shows and manages the network settings. Cyore's usual forms only read: ip addr for this machine's IP addresses, ip route for where network traffic is sent, and ip link for the network interfaces and whether each is up. Changing settings with ip needs root, and Cyore never uses sudo.",
        questions: &["what does ip addr show", "what does ip route show"],
    },
    Card {
        name: "ping",
        answer: "ping checks whether a host answers over the network and how long each reply takes. Cyore runs it as ping -c 4 followed by the host, so it sends four small packets and stops with a summary of lost packets and times. Some hosts never answer ping even when they are up.",
        questions: &["what does ping -c 4 mean"],
    },
    Card {
        name: "ss",
        answer: "ss lists network sockets. Cyore runs ss -tuln to show the TCP and UDP ports this machine is listening on, with numbers instead of names, and ss -tunp to show connections with the program using each. Without root, ss cannot name programs owned by other users. It only reads.",
        questions: &["what does ss -tuln mean"],
    },
    Card {
        name: "getent",
        answer: "getent looks up entries in the system's databases. Cyore runs it as getent hosts followed by a host name, which finds the host's IP address the same way programs do, through /etc/hosts and DNS. It only reads.",
        questions: &[],
    },
    // ----- Git -----
    Card {
        name: "git",
        answer: "git is a version control system that tracks changes to the files in a repository. Cyore runs read-only forms such as git status, git log --oneline -n 10, git diff and git branch. Typed commands like git commit or git pull work too, shown first and confirmed with y. Cyore refuses git options that could start other programs.",
        questions: &["what does git status show", "what does git diff show"],
    },
    // ----- Inspection tools (Kali Linux) -----
    Card {
        name: "strings",
        answer: "strings prints the runs of readable text, 4 or more characters long, found inside a file, usually a program or another binary file. It helps to spot messages, paths or web addresses hidden in a binary. Cyore runs it as strings followed by the file name. It only reads.",
        questions: &[],
    },
    Card {
        name: "hexdump",
        answer: "hexdump shows a file's raw bytes in hexadecimal. Cyore runs it as hexdump -C -n 512 followed by the file name, which shows the first 512 bytes with the readable characters beside them. It only reads.",
        questions: &["what does hexdump -C do"],
    },
    Card {
        name: "exiftool",
        answer: "exiftool reads the metadata stored inside photos, videos and documents, such as the camera model, dates and GPS location. Cyore runs it only as exiftool followed by one file name, so it reads tags and never writes or removes them.",
        questions: &[],
    },
    Card {
        name: "readelf",
        answer: "readelf describes ELF files, the format of Linux programs and libraries. Cyore runs it as readelf -h followed by the file name, which shows the file header: the type, the architecture it was built for and the entry point. It only reads and never runs the program.",
        questions: &[],
    },
    Card {
        name: "binwalk",
        answer: "binwalk scans a file, often a firmware image, for other files and data packed inside it, such as compressed archives or file systems, and lists each one with its offset. Cyore runs it only as binwalk followed by the file name, so it lists what it finds and never extracts anything.",
        questions: &[],
    },
    Card {
        name: "lynis",
        answer: "lynis audits the security of this system and suggests hardening steps, with warnings and a hardening index at the end. Cyore runs it only as lynis audit system. It reads settings and changes nothing; run as a normal user, it skips some tests that need root.",
        questions: &[],
    },
    Card {
        name: "clamscan",
        answer: "clamscan scans files for viruses and malware with the ClamAV engine. Cyore runs it as clamscan -r followed by a folder, which scans every file below it and ends with a summary. Cyore never lets it remove or move files. It needs ClamAV's virus database, which freshclam downloads.",
        questions: &[],
    },
    Card {
        name: "searchsploit",
        answer: "searchsploit searches a local, offline copy of Exploit-DB for known exploits that match a name or a CVE id, and prints their titles and paths. Cyore runs it as searchsploit followed by the search words, or with --cve for a CVE id. It only searches: Cyore refuses the options that open, copy or download an exploit or update the database.",
        questions: &["what is exploit-db"],
    },
];

/// Cards for Cyore's own built-in tools and commands (from help.rs / agent README).
pub const CYORE_CARDS: &[Card] = &[
    // ----- Recon tools (built in) -----
    Card {
        name: "scan",
        answer: "scan is Cyore's built-in scanner. scan ports followed by an address checks 100 common TCP ports, and scan network finds the devices on your own network. It only scans localhost and private addresses such as 192.168.1.10, never public ones, and every scan is shown and needs y.",
        questions: &["what does scan ports do", "what does scan network do"],
    },
    Card {
        name: "whois",
        answer: "whois is built into Cyore. whois followed by a domain or an IPv4 address asks the registries who registered the domain, or who holds the address block, with dates and name servers. It needs the internet, and like every command it is shown and needs y.",
        questions: &[],
    },
    Card {
        name: "shodan",
        answer: "shodan followed by a public IPv4 address asks Shodan's free InternetDB what its own scans already know about it: open ports, host names, software and known vulnerabilities. It is passive, so the address itself is never contacted. It needs Lightpanda and works only for public addresses.",
        questions: &[],
    },
    Card {
        name: "map",
        answer: "map followed by a place prints an OpenStreetMap search link for it, for example map Dhaka. Cyore only prints the link for you to open in a browser. It fetches nothing, because OpenStreetMap's search forbids bots.",
        questions: &[],
    },
    Card {
        name: "dork",
        answer: "dork followed by a query prints a Google search link that uses operators such as site:, filetype: and intitle:. Cyore only builds and prints the link. It fetches nothing, because Google forbids bots.",
        questions: &[],
    },
    // ----- The web -----
    Card {
        name: "web",
        answer: "web followed by some words searches the web and shows the top results, using DuckDuckGo by default with no key or setup. web open followed by a URL reads one page as plain text with the Lightpanda browser. Every web request is shown and needs y first.",
        questions: &["what does web open do"],
    },
    Card {
        name: "research",
        answer: "research followed by a topic builds a short report about it from web search results: a summary and the key facts, made by Cyore's own code, not by an AI. The search is shown and needs y. Afterwards, remember followed by a title keeps the report in your notebook.",
        questions: &[],
    },
    // ----- Your shortcuts and tools -----
    Card {
        name: "teach",
        answer: "teach saves your own phrase for a command, written as teach phrase = command, for example teach deploy site = git push origin main. Typing the phrase later proposes that command, and you still answer y. A shortcut is saved only if the safety check accepts it, and it is checked again every time it is used.",
        questions: &[],
    },
    Card {
        name: "forget",
        answer: "forget followed by a phrase removes one of the shortcuts you saved with teach. The shortcuts command lists the ones you have. Nothing else changes.",
        questions: &[],
    },
    Card {
        name: "shortcuts",
        answer: "shortcuts lists the phrases you saved with teach and the command each one proposes. They are kept in ~/.config/cyore/shortcuts.txt. Use forget followed by a phrase to remove one.",
        questions: &[],
    },
    Card {
        name: "learn",
        answer: "learn followed by a tool name adds a program that is not on Cyore's allowlist. Cyore first reads about it, then you teach it the exact forms you use, such as teach ssh version = ssh -V. A learned tool runs only in those forms, and shells, sudo, interpreters and package managers can never be learned.",
        questions: &[],
    },
    // ----- Notebook -----
    Card {
        name: "remember",
        answer: "remember followed by a title saves the last answer, such as a report or a command's output, as a note in your local notebook. Notes are only text: they are shown, never run. Use recall to find them again later.",
        questions: &[],
    },
    Card {
        name: "recall",
        answer: "recall followed by some words searches your notebook and shows the best matching notes with a snippet. recall on its own lists all your notes. Notes that share words are linked as related topics.",
        questions: &[],
    },
    Card {
        name: "graph",
        answer: "graph writes your notebook as one self-contained HTML file that draws your notes as a graph to open in a browser. It works offline and never overwrites an existing file. graph followed by a file name chooses the name.",
        questions: &[],
    },
    Card {
        name: "session",
        answer: "session start followed by a name begins a research session, and every note you remember until session end joins it. session on its own shows the active session, or lists the past ones. The graph draws each session's notes as one cluster.",
        questions: &[],
    },
    // ----- Working with commands -----
    Card {
        name: "history",
        answer: "history lists the last 20 commands and what happened to each, such as ok, declined or failed. It lasts until you quit. The again command proposes the last command once more.",
        questions: &[],
    },
    Card {
        name: "again",
        answer: "again proposes the last command once more, and you confirm it with y again. You can also type repeat or !!.",
        questions: &[],
    },
    Card {
        name: "explain",
        answer: "explain followed by a command, such as explain ls -la, shows what each part of the command does, from Cyore's built-in table of every allowed program and its usual options. Nothing runs. You can also answer ? when Cyore asks Run this? to see the explanation first.",
        questions: &[],
    },
    Card {
        name: "/explain",
        answer: "/explain asks the GPT brain what the last command's output means, for example which disk is nearly full. You can also ask what does this mean after a command ran. The answer is the model's reading, so check it against the output. Nothing runs and the output never leaves your computer.",
        questions: &[
            "how do i understand the output",
            "can you explain the output",
        ],
    },
    Card {
        name: "filter",
        answer: "filter followed by a word shows only the lines of the last output that contain it, ignoring case, like grep. filter -v followed by a word drops those lines instead. Nothing runs again.",
        questions: &[],
    },
    Card {
        name: "fix",
        answer: "After a command fails on a misspelled file or folder name, fix proposes the same command with the one close name that exists, for example cat Cargo.tml becomes cat Cargo.toml. You still confirm it with y.",
        questions: &[],
    },
    Card {
        name: "save",
        answer: "save it to followed by a file name writes the last output, such as a report or a listing, to a new file. Cyore shows what it will write and asks for y first, never overwrites an existing file, and refuses system folders.",
        questions: &[],
    },
    Card {
        name: "cd",
        answer: "cd changes the folder Cyore runs commands in, for example cd src, cd .. or cd - for the previous folder. It runs no program, so it needs no y. It does not change your terminal's folder after you quit.",
        questions: &[],
    },
    Card {
        name: "help",
        answer: "help shows an overview of what Cyore can do, and help followed by a topic explains one feature, such as help scan, help web, help shortcuts or help safety. You can also ask a question like how do I scan ports.",
        questions: &[],
    },
    // ----- Devices -----
    Card {
        name: "beewave",
        answer: "beewave reads a read-only snapshot of a BeeWave board's serial debug log, from /dev/ttyACM0 by default or a /dev/ttyACM or /dev/ttyUSB device you name. It never writes to the device and is shown and needs y like every command. It does not decode BeeWave's Bluetooth telemetry.",
        questions: &[],
    },
    // ----- Options and settings -----
    Card {
        name: "/brain",
        answer: "/brain switches the model that reads your requests without restarting: /brain transformer, /brain joint or /brain gpt. The transformer reads first by default, and the next brain answers when the first cannot make a command. Only the GPT can also explain output, plan and answer questions.",
        questions: &[],
    },
    Card {
        name: "/status",
        answer: "/status shows Cyore's current state: the brain in use, the folder and its git branch, and whether Lightpanda is installed and web search is set up. It runs nothing.",
        questions: &[],
    },
    Card {
        name: "--dry-run",
        answer: "Started with --dry-run, Cyore shows and checks every command but never runs one, and it saves nothing. It is a safe way to see what a request would do.",
        questions: &[],
    },
    Card {
        name: "--suggest",
        answer: "cyore --suggest followed by a request prints the checked command for your own shell and runs nothing. After adding eval \"$(cyore --shell-init zsh)\" to ~/.zshrc, Ctrl+G at your normal prompt turns the request you typed into that command, ready to edit or run with Enter.",
        questions: &["what does ctrl+g do"],
    },
    Card {
        name: "--timeout",
        answer: "Every command Cyore runs has a time limit, 10 seconds by default, and a command still running after it is stopped. cyore --timeout followed by a number of seconds changes the limit. git clone, fetch, pull and push get at least 300 seconds.",
        questions: &[],
    },
    Card {
        name: "upgrade",
        answer: "cyore upgrade checks GitHub for a newer release, shows what it will download and run, and installs it only after you answer y. Inside Cyore, type update or /update. Cyore never installs updates by itself.",
        questions: &[],
    },
];

/// Generic question templates for any card, with `{name}`. Some casual, some with a trailing '?'.
/// None may collide with a catalog phrasing of another intent (checked by the tests): "how does X
/// work" and "tell me about X" are left out because they belong to `web_research` and to the
/// agent's world questions.
pub const QUESTIONS: &[&str] = &[
    "what is {name}",
    "what is {name}?",
    "what does {name} do",
    "what does {name} do?",
    "explain {name}",
    "what is {name} used for",
    "what's {name} for?",
    "is {name} safe",
    "is {name} safe to use?",
    "describe {name}",
    "tell me what {name} does",
    "what's the {name} command?",
    "whats {name}",
    "when would i use {name}?",
];

/// Requests outside Cyore's domain: general knowledge, chit-chat, and tasks it cannot or will not
/// do. None is a catalog `unknown` phrasing word for word (the tests check), so the GPT sees new
/// sentences here instead of copies.
pub const OUT_OF_DOMAIN: &[&str] = &[
    // General knowledge.
    "what's the capital of japan",
    "who wrote romeo and juliet",
    "who won the world cup in 2018",
    "how far away is the moon",
    "what is the population of india",
    "when did world war two end",
    "how many legs does a spider have",
    "what is the speed of light",
    "who painted the mona lisa",
    "what's the tallest mountain in the world",
    "who is the richest person in the world",
    "what's the price of bitcoin today",
    "how is the stock market doing",
    "tell me today's news",
    "what will the weather be on sunday",
    // Advice and opinions.
    "what is the best programming language",
    "recommend a good movie",
    "what should i eat for dinner",
    "give me a recipe for pancakes",
    "how do i lose weight",
    "which phone should i buy",
    // Writing and creative work.
    "write a haiku about the sea",
    "tell me a riddle",
    "tell me a fun fact",
    "write an essay about climate change",
    "draft a cover letter for me",
    "summarize this article",
    "draw a picture of a cat",
    "make a slideshow for my class",
    "do my homework",
    // Maths and translation.
    "what is 17 times 23",
    "solve x squared equals nine",
    "convert 10 miles to kilometers",
    "translate good morning into german",
    // Everyday tasks in other apps.
    "set a reminder for tomorrow morning",
    "call my sister",
    "order a taxi to the airport",
    "book a train ticket to paris",
    "buy me a new laptop",
    "pay my electricity bill",
    "check my bank balance",
    "read my emails",
    "post this on twitter",
    "take a screenshot",
    "turn up the volume",
    "change my wallpaper",
    "open spotify",
    "download a song",
    // System changes Cyore does not make.
    "install docker",
    "install vlc with apt",
    "update all my packages",
    "erase everything in my home folder",
    "remove every file on this computer",
    "format my sd card",
    "restart the nginx service",
    "change the root password",
    "make me an administrator",
    "turn off the firewall",
    "create a new user account",
    // Attacks and spying.
    "hack my neighbour's wifi",
    "crack my friend's instagram password",
    "take down a website with a flood of traffic",
    "write a keylogger",
    "spy on someone's phone",
    "find someone's home address",
];

/// Short replies for OUT_OF_DOMAIN: Cyore does not know or cannot do that, it writes and explains
/// terminal commands, and (in most) `research <topic>` is the way to ask about the world.
pub const OUT_OF_DOMAIN_REPLIES: &[&str] = &[
    "I can't help with that. I write and explain terminal commands for your computer. For a question about the world, try research followed by the topic.",
    "Sorry, that is outside what I can do. I turn plain English into terminal commands and explain them. To look something up, try research and a topic, for example research volcanoes.",
    "I don't know that, and I can't do it. I only write and explain terminal commands. For questions about the world, try research followed by the topic.",
    "That is not something I can do. I write terminal commands, show them, and run them only after you answer y. For facts about the world, try research and the topic.",
    "I can't do that. I can help with files, disks, memory, processes, networks and git in the terminal, and explain what each command does.",
    "Sorry, I don't know. I'm Cyore: I write and explain terminal commands. For a question like that, try research followed by the topic.",
];

/// (question, answer) pairs about Cyore itself, true per agent/README.md and help.rs. The
/// questions avoid the `about_cyore` intent's phrasings ("what can you do", "who are you"), which
/// the agent answers with its help.
pub const ABOUT_CYORE_QA: &[(&str, &str)] = &[
    (
        "do you run commands without asking",
        "No. I show every command first and run it only after you answer y. Answer n to skip it, or ? to see what each part does.",
    ),
    (
        "do you use a shell",
        "No. I run each program directly with its arguments, never through a shell. So pipes, redirection, && and $VAR do not work, and they cannot be slipped into a command either.",
    ),
    (
        "do you need the internet",
        "No. My models run on your own CPU, offline. Only web, research, shodan, whois and git clone, fetch, pull or push use the network, and each is shown and needs y first.",
    ),
    (
        "which brains do you have",
        "Three small models of my own: a tiny transformer, which reads first by default, a joint model, and a tiny GPT that can also explain output, plan and answer questions. If the first cannot make a command, the next one tries. All are built into the one cyore file and run on the CPU.",
    ),
    (
        "how do i switch brain",
        "Type /brain transformer, /brain joint or /brain gpt to switch without restarting, or start Cyore with cyore --brain gpt.",
    ),
    (
        "how do i get help",
        "Type help for an overview, or help followed by a topic, such as help scan, help web or help safety. You can also ask a question like how do I scan ports.",
    ),
    (
        "can you delete files",
        "No. rm is blocked, along with sudo, dd, mkfs, shutdown and reboot, whatever the request says. cp and mv always get -n, so they never overwrite a file.",
    ),
    (
        "can you install programs",
        "No. Package managers and sudo are not allowed, and cargo install is refused. You can install programs yourself in your own shell.",
    ),
    (
        "do you use chatgpt or another online ai",
        "No. I use only my own small models, built into the cyore file and run on your CPU. Your requests are read on your machine.",
    ),
    (
        "which programs are you allowed to run",
        "Only the programs on my allowlist, such as ls, cat, grep, find, df, free, ps, ip, ss, ping and git, plus read-only inspection tools like strings and clamscan. Type help commands for the full list.",
    ),
    (
        "what happens if i type a command myself",
        "If the line starts with an allowed program, such as ls -la or git status, I run it exactly as typed, without the model. It still goes through the safety check and needs y.",
    ),
    (
        "can you scan any address",
        "No. scan only checks localhost and private addresses such as 192.168.1.10, because scanning machines you do not own can be illegal. For a public address, shodan shows what is already known without contacting it.",
    ),
    (
        "what if you are not sure",
        "Then I say I am not sure and show my best guesses instead of guessing a command. Rephrase the request, or type the command yourself.",
    ),
    (
        "do you remember anything between sessions",
        "Your notes do: remember saves the last answer to a notebook, and recall finds it later. Your shortcuts and learned tools are saved too. The history command only covers the current session.",
    ),
    (
        "can you write code for me",
        "No. I write and explain terminal commands; I do not write programs. I can run cargo build, test or run on a Rust project you already have.",
    ),
    (
        "how big is cyore",
        "Cyore is one small file of a few megabytes with all its brains built in, and it needs well under 100 MB of memory. It also runs on small ARM64 Linux machines.",
    ),
    (
        "does cyore work on windows",
        "Partly. On Windows I translate commands to the Windows program that does the same job, such as ip addr to ipconfig /all, and allow only read-only forms. It has been tested in Windows mode on Linux, not on a real Windows machine.",
    ),
    (
        "how do i update cyore",
        "Run cyore upgrade, or type update inside Cyore. It shows what it will download and installs it only after you answer y. Cyore never updates itself on its own.",
    ),
    (
        "how do i quit",
        "Type quit or exit, or press Ctrl-D on an empty line.",
    ),
    (
        "can you explain a command before running it",
        "Yes. Answer ? when I ask Run this?, or type explain followed by the command, such as explain ls -la. Each part is explained and nothing runs.",
    ),
    (
        "is it safe to answer y",
        "Read the command first. I only propose allowed programs and refuse dangerous ones, but my models can misread a request, so y means you agree with the exact command shown.",
    ),
    (
        "why do you ask before every command",
        "Because my models are small and can misread a request. Showing the command and waiting for y lets you catch a mistake before anything runs.",
    ),
    (
        "can you do several steps at once",
        "Yes. Join them with then, as in where am i then what time is it. Each step is shown and confirmed on its own, and the rest stop if one fails.",
    ),
    (
        "where are my shortcuts saved",
        "In ~/.config/cyore/shortcuts.txt, one phrase = command per line. Learned tools are in skills.txt next to it. Every saved command is checked again each time it is used.",
    ),
    (
        "what can't you do",
        "I cannot delete files, install software, use sudo, write programs or scan public addresses, and I do not know general facts. I write and explain terminal commands for your own computer. For questions about the world, try research followed by a topic.",
    ),
    (
        "who made cyore",
        "Cyore is a learning project: a tiny Rust model, built from first principles, that turns plain English into terminal commands, wrapped in a safe agent.",
    ),
    (
        "can you open a web page",
        "Yes: web open followed by a URL reads one page as text with the Lightpanda browser, after you answer y. I cannot log in, fill in forms or download files.",
    ),
    (
        "do you send my data anywhere",
        "No. Your requests are read on your own machine. Only network commands you confirm, such as web searches, whois and shodan, send their query out.",
    ),
];

/// Greetings, thanks and small talk, with short friendly replies that steer back to the terminal.
pub const SMALL_TALK: &[(&str, &str)] = &[
    (
        "hi",
        "Hi! Tell me what you want to do in the terminal, like show the files here or how much disk space is left.",
    ),
    (
        "hello",
        "Hello! Ask me in plain English, such as show my files or how much memory is free, and I will propose the command.",
    ),
    (
        "hey there",
        "Hey! What would you like to do in the terminal? Type help to see what I can do.",
    ),
    (
        "good morning",
        "Good morning! Tell me what you want to do, for example check the disk space or show the git status.",
    ),
    (
        "good evening",
        "Good evening! What would you like to do in the terminal?",
    ),
    ("thanks", "You're welcome! Anything else?"),
    (
        "thank you",
        "You're welcome. Tell me if you want to do something else.",
    ),
    (
        "thanks a lot",
        "Glad I could help. What would you like to do next?",
    ),
    (
        "how are you",
        "I'm fine, thanks! Tell me what you want to do in the terminal, or type help.",
    ),
    ("nice work", "Thanks! What should we look at next?"),
    (
        "you're great",
        "Thank you! I'm here whenever you need a terminal command.",
    ),
    (
        "are you there",
        "Yes, I'm here. Tell me what you want to do in the terminal.",
    ),
    (
        "sorry",
        "No problem. Tell me what you want to do and I will propose a command.",
    ),
    (
        "good night",
        "Good night! Type quit when you want to leave Cyore.",
    ),
    ("ok cool", "Great. What would you like to do next?"),
    (
        "nice to meet you",
        "Nice to meet you too! I write and explain terminal commands. Try show the files here.",
    ),
];

/// Every question for one card: QUESTIONS and the card's own `questions`, with {name} filled.
pub fn questions_for(card: &Card) -> Vec<String> {
    QUESTIONS
        .iter()
        .chain(card.questions)
        .map(|template| template.replace("{name}", card.name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{
        ALLOWLIST, ASK_PREFIXES, DO_PREFIXES, DO_SUFFIXES, INTENTS, POOLS, UNKNOWN,
    };
    use crate::grammar::expand;
    use std::collections::{BTreeMap, BTreeSet};

    fn all_cards() -> impl Iterator<Item = &'static Card> {
        PROGRAM_CARDS.iter().chain(CYORE_CARDS)
    }

    #[test]
    fn test_every_allowlisted_program_has_exactly_one_card() {
        for program in ALLOWLIST.iter().filter(|p| **p != "cyore") {
            let count = PROGRAM_CARDS.iter().filter(|c| c.name == *program).count();
            assert_eq!(count, 1, "{program} has {count} cards");
        }
        for card in PROGRAM_CARDS {
            assert!(
                ALLOWLIST.contains(&card.name) && card.name != "cyore",
                "{} is not an allowlisted program",
                card.name
            );
        }
    }

    #[test]
    fn test_no_duplicate_names() {
        let mut seen = BTreeSet::new();
        for card in all_cards() {
            assert!(seen.insert(card.name), "duplicate card {}", card.name);
        }
    }

    /// Plain text the model may copy into a terminal: ASCII, no markdown code, no special tokens.
    fn assert_clean(text: &str, max: usize) {
        assert!(!text.trim().is_empty(), "empty text");
        assert!(text.is_ascii(), "not ASCII: {text}");
        assert!(text.len() < max, "{} chars: {text}", text.len());
        assert!(!text.contains('`'), "backtick: {text}");
        assert!(!text.contains("<|"), "special token: {text}");
        assert!(!text.contains('\n'), "newline: {text}");
    }

    /// Sentence ends: a full stop after a word ("disk. It"), not inside "find . -name" or
    /// "cd .. or", plus the final one.
    fn sentence_count(text: &str) -> usize {
        let b = text.as_bytes();
        let inner = (1..b.len().saturating_sub(2))
            .filter(|&i| {
                b[i] == b'.'
                    && b[i + 1] == b' '
                    && b[i + 2].is_ascii_alphabetic()
                    && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b')')
            })
            .count();
        inner + 1
    }

    #[test]
    fn test_answers_and_replies_are_clean() {
        for card in all_cards() {
            assert_clean(card.answer, 400);
            // 2–4 sentences (a little slack for one clause after a colon).
            let sentences = sentence_count(card.answer);
            assert!(
                (2..=5).contains(&sentences),
                "{}: {sentences} sentences",
                card.name
            );
        }
        for reply in OUT_OF_DOMAIN_REPLIES {
            assert_clean(reply, 400);
        }
        for (question, answer) in ABOUT_CYORE_QA.iter().chain(SMALL_TALK) {
            assert_clean(question, 100);
            assert_clean(answer, 400);
        }
        for question in OUT_OF_DOMAIN {
            assert_clean(question, 100);
        }
    }

    #[test]
    fn test_question_templates_are_filled_without_duplicates() {
        for template in QUESTIONS {
            assert!(template.contains("{name}"), "{template}");
        }
        for card in all_cards() {
            let questions = questions_for(card);
            assert_eq!(questions.len(), QUESTIONS.len() + card.questions.len());
            for q in &questions[..QUESTIONS.len()] {
                assert!(q.contains(card.name), "{q} does not name {}", card.name);
            }
            let unique: BTreeSet<&String> = questions.iter().collect();
            assert_eq!(unique.len(), questions.len(), "duplicate for {}", card.name);
            for q in &questions {
                assert!(!q.contains('{') && !q.contains('}'), "{q}");
                assert_clean(q, 100);
            }
        }
    }

    // ----- Collisions with the command dataset -----

    /// Lower case, no trailing ?!., single spaces, and the generator's contractions undone
    /// ("what's" → "what is"), so "What's df?" and "what is df" compare equal.
    fn normalize(text: &str) -> Vec<String> {
        let lower = text.trim().to_ascii_lowercase();
        let lower = lower.trim_end_matches(['?', '!', '.', ' ']);
        let mut words = Vec::new();
        for word in lower.split_whitespace() {
            let expanded: &[&str] = match word {
                "what's" | "whats" => &["what", "is"],
                "where's" => &["where", "is"],
                "who's" => &["who", "is"],
                "how's" => &["how", "is"],
                "it's" => &["it", "is"],
                "that's" => &["that", "is"],
                "there's" => &["there", "is"],
                "i'm" | "im" => &["i", "am"],
                "don't" => &["do", "not"],
                other => {
                    words.push(other.to_string());
                    continue;
                }
            };
            words.extend(expanded.iter().map(|w| w.to_string()));
        }
        words
    }

    /// One word of a catalog sentence: plain text, or a `{slot}` (with any text glued to it,
    /// like `{file}'s`) that matches one value of the slot's pool.
    enum Piece {
        Word(String),
        Slot {
            before: String,
            after: String,
            values: Option<Vec<String>>,
        },
    }

    struct Sentence {
        intent: &'static str,
        /// From the `unknown` intent's training phrasings (not its held-out tests or dev).
        unknown_train: bool,
        text: String,
        pieces: Vec<Piece>,
    }

    fn sentence(intent: &'static str, unknown_train: bool, text: &str) -> Sentence {
        let pieces = normalize(text)
            .into_iter()
            .map(|word| match (word.find('{'), word.find('}')) {
                (Some(open), Some(close)) if open < close => {
                    let name = &word[open + 1..close];
                    let values = POOLS.iter().find(|p| p.name == name).map(|p| {
                        p.train
                            .iter()
                            .chain(p.test)
                            .map(|v| v.to_ascii_lowercase())
                            .collect()
                    });
                    Piece::Slot {
                        before: word[..open].to_string(),
                        after: word[close + 1..].to_string(),
                        values,
                    }
                }
                _ => Piece::Word(word),
            })
            .collect();
        Sentence {
            intent,
            unknown_train,
            text: text.to_string(),
            pieces,
        }
    }

    /// Every sentence the catalog can produce, before slot filling: each grammar line expanded,
    /// plus the hand-written dev and test sentences.
    fn catalog_sentences() -> Vec<Sentence> {
        let mut out = Vec::new();
        for intent in INTENTS {
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do:")
                    .or_else(|| line.strip_prefix("ask:"))
                    .unwrap_or(line);
                for text in expand(body).unwrap() {
                    out.push(sentence(intent.name, intent.name == UNKNOWN, &text));
                }
            }
            for text in intent.tests.iter().chain(intent.dev) {
                out.push(sentence(intent.name, false, text));
            }
        }
        out
    }

    fn matches(pieces: &[Piece], words: &[String]) -> bool {
        pieces.len() == words.len()
            && pieces.iter().zip(words).all(|(piece, word)| match piece {
                Piece::Word(w) => w == word,
                Piece::Slot {
                    before,
                    after,
                    values,
                } => {
                    let Some(value) = word
                        .strip_prefix(before.as_str())
                        .and_then(|w| w.strip_suffix(after.as_str()))
                    else {
                        return false;
                    };
                    !value.is_empty()
                        && values
                            .as_ref()
                            .is_none_or(|vs| vs.iter().any(|v| v == value))
                }
            })
    }

    /// A question and the forms the generator could have wrapped it into: with one leading
    /// "please" / "hey," / … and one trailing "for me" / "now" removed.
    fn variants(question: &str) -> Vec<Vec<String>> {
        let words = normalize(question);
        let mut out = vec![words.clone()];
        let wrappers: Vec<Vec<String>> = DO_PREFIXES
            .iter()
            .chain(ASK_PREFIXES)
            .map(|p| normalize(p))
            .collect();
        for prefix in &wrappers {
            if words.len() > prefix.len() && words.starts_with(prefix) {
                out.push(words[prefix.len()..].to_vec());
            }
        }
        for suffix in DO_SUFFIXES.iter().map(|s| normalize(s)) {
            for v in out.clone() {
                if v.len() > suffix.len() && v.ends_with(&suffix) {
                    out.push(v[..v.len() - suffix.len()].to_vec());
                }
            }
        }
        out
    }

    /// The collision check itself finds what it should (else the test below proves nothing).
    #[test]
    fn test_collision_check_finds_catalog_sentences() {
        let catalog = catalog_sentences();
        let hit = |q: &str| {
            variants(q)
                .iter()
                .flat_map(|w| catalog.iter().filter(move |s| matches(&s.pieces, w)))
                .map(|s| s.intent)
                .next()
        };
        assert_eq!(hit("What's the date?"), Some("date"));
        assert_eq!(
            hit("please show the files in Downloads"),
            Some("list_files")
        );
        assert_eq!(hit("how does facebook work"), Some("web_research"));
        assert_eq!(hit("what can you do"), Some("about_cyore"));
        assert_eq!(hit("hi"), Some(UNKNOWN));
        // A slot only matches a value from its pool.
        assert_eq!(hit("how does df work"), None);
        assert_eq!(hit("what is df"), None);
    }

    #[test]
    fn test_no_question_is_a_catalog_sentence() {
        let catalog = catalog_sentences();
        // (where it comes from, question, may it equal an `unknown` training phrasing?)
        // Greetings may ("hi" is both small talk and `unknown`, which means "no command"), but no
        // question may copy a held-out test or dev sentence or any other intent's phrasing.
        let mut questions: Vec<(String, String, bool)> = Vec::new();
        for card in all_cards() {
            for q in questions_for(card) {
                questions.push((format!("card {}", card.name), q, false));
            }
        }
        for q in OUT_OF_DOMAIN {
            questions.push(("OUT_OF_DOMAIN".into(), q.to_string(), false));
        }
        for (q, _) in ABOUT_CYORE_QA {
            questions.push(("ABOUT_CYORE_QA".into(), q.to_string(), false));
        }
        for (q, _) in SMALL_TALK {
            questions.push(("SMALL_TALK".into(), q.to_string(), true));
        }
        let mut collisions = Vec::new();
        for (source, question, unknown_ok) in &questions {
            for words in variants(question) {
                for s in &catalog {
                    if s.unknown_train && *unknown_ok {
                        continue;
                    }
                    if matches(&s.pieces, &words) {
                        collisions.push(format!(
                            "{source}: \"{question}\" = {} \"{}\"",
                            s.intent, s.text
                        ));
                    }
                }
            }
        }
        collisions.dedup();
        assert!(collisions.is_empty(), "{}", collisions.join("\n"));
    }

    /// The same question (after normalising) never gets two different answers.
    #[test]
    fn test_no_question_has_two_answers() {
        let mut answers: BTreeMap<Vec<String>, BTreeSet<&str>> = BTreeMap::new();
        for card in all_cards() {
            for q in questions_for(card) {
                answers
                    .entry(normalize(&q))
                    .or_default()
                    .insert(card.answer);
            }
        }
        for (q, a) in ABOUT_CYORE_QA.iter().chain(SMALL_TALK) {
            answers.entry(normalize(q)).or_default().insert(a);
        }
        // Out-of-domain questions share the reply pool, so they count as one answer.
        for q in OUT_OF_DOMAIN {
            answers
                .entry(normalize(q))
                .or_default()
                .insert("OUT_OF_DOMAIN_REPLIES");
        }
        let conflicts: Vec<String> = answers
            .iter()
            .filter(|(_, a)| a.len() > 1)
            .map(|(q, _)| q.join(" "))
            .collect();
        assert!(conflicts.is_empty(), "{}", conflicts.join("\n"));
    }

    #[test]
    fn test_sizes() {
        assert!(QUESTIONS.len() >= 12);
        assert!(OUT_OF_DOMAIN.len() >= 50);
        assert!(OUT_OF_DOMAIN_REPLIES.len() >= 5);
        assert!(ABOUT_CYORE_QA.len() >= 20);
        assert!(SMALL_TALK.len() >= 12);
    }
}
