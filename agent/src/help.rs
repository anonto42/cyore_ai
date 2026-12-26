// Help topics (add-tool-help): `help scan`, `help web`, … and questions such as "how do I scan
// ports?" or "what can I do with shodan?". Each topic says what the feature does, how it works,
// which program does the work, examples, what it refuses, and what to do when it fails.
//
// Plain text only: the agent's `say` wraps it to the terminal width.

/// One help topic.
pub struct Topic {
    pub name: &'static str,
    /// Whole words that point to this topic in a question ("how do i use the *scanner*").
    pub keywords: &'static [&'static str],
    /// One line for the topic list.
    pub summary: &'static str,
    pub text: &'static str,
}

pub const TOPICS: &[Topic] = &[
    Topic {
        name: "tools",
        keywords: &["tools", "tool", "features", "feature"],
        summary: "which tool to use for what",
        text: "Which tool for what:
  - Your computer (files, disk, memory, processes, git, network settings): ask in plain English
    (\"how much disk space is left\") or type the command (df -h). help requests, help commands
  - Open ports on your own machine or a device at home: scan ports <address>. help scan
  - Devices on your home network: scan network. help scan
  - What the internet already knows about a public IP (ports, software, known vulnerabilities),
    without touching it: shodan <ip>. help shodan
  - Who registered a domain, or who holds an IP block: whois <domain or IP>. help whois
  - Look something up: web <words> (Wikipedia), or read a page: web open <url>. help web
  - A place on a map: map <place>. Google operators (site:, filetype:): dork <query>. help map, help dork
  - Your own phrases for commands you use often: teach <phrase> = <command>. help shortcuts
  - What you ran and repeating it: history, again. help history
  - Moving around: cd <folder>. help commands
  - A book or guide you downloaded: read <file.pdf>, then ask what it says. help read
Every command is shown first and runs only after you answer y. help safety",
    },
    Topic {
        name: "read",
        keywords: &["epub", "docx", "odt"],
        summary: "reading a PDF, book or document, and using what it says",
        text: "Reading documents (read <file>):
  read ~/Documents/guide.pdf        a PDF (pdftotext, from poppler-utils)
  read notes.docx / book.epub       Word, OpenDocument (.odt) and EPUB files (unzip)
  read page.html                    a web page saved as a file
  learn from linux.md               any text or Markdown file (\"read linux.md\" just shows it)
The file name may have spaces and needs no quotes. Cyore shows the command that reads it and
runs it only after y; nothing is written next to your file and nothing is extracted.
What it keeps: the text, cleaned of page headers, footers and numbers, split into sections at
its headings, in your library (~/.config/cyore/library). Then ask:
  what does the book say about tar  the section that fits, quoted with the document's name
  according to the pdf, how do I …  the same
  ask the linux guide about ssh     one document, by its name
  how do I show hidden files        answered from the library when a section clearly fits
  library                           what you have read; library forget <name> removes one
Answers are quoted from the document, never made up. Read it again to update it.
Commands: the commands it describes for programs Cyore can learn are listed, and saved as
learned commands only after y; then ask for them in your own words, naming the program (each
is shown and needs y, like every command). Stricter than a manual, because a book says less:
only commands that the document says only read (shows, lists, displays …), never one that
downloads, saves, copies, deletes or changes anything, and never an option whose value the
document does not show. Programs Cyore already runs need nothing: ask for them as usual.
It does not change Cyore's models: what a document says is kept beside them, like notes.
When it fails: a scanned PDF is pictures of pages (no text: Cyore has no OCR); an old .doc
must be saved as .docx or PDF; install pdftotext (poppler-utils) or unzip if Cyore says so.",
    },
    Topic {
        name: "requests",
        keywords: &["requests", "english", "sentences"],
        summary: "asking in plain English",
        text: "Asking in plain English
What it does: turns a sentence into one of about 80 kinds of commands (files, disk, memory, processes,
  network settings, git, inspection, security checks, exploit search) and fills in the names you mention.
How it works: a small router built into the binary reads the sentence; when it is unsure it asks Qwen.
  It never runs anything itself: it only proposes a command.
Examples:
  show the files in Downloads          → ls -la Downloads
  how much disk space is left          → df -h
  search src for TODO                  → grep -rn TODO src
  how big is \"My Files\"                → du -sh \"My Files\"   (quotes keep spaces together)
  where am i then what time is it      → two steps, each confirmed
  show disk space and list the files   → two tasks, two steps (also: commas, \"after that\",
                                         a numbered list \"1. … 2. …\"); split only when
                                         each part is a request on its own
  show the last 5 lines of notes.txt   → tail -n 5 notes.txt
  search for TODO in notes.txt         → grep -n TODO notes.txt
Typos: a misspelled word of 6+ letters is read as the known word one letter away
  (\"comands\" → \"commands\"); the reason line says so. Names are never changed.
If it doesn't work: it says \"not sure\" and lists its best guesses: rephrase, type the command
  yourself, or name the file or folder exactly. It cannot do what is not in its kinds: copying, moving
  and deleting stay yours (it says so, and you can type cp or mv yourself, checked as always);
  pipes and redirections (|, >, &&) don't work, as Cyore runs no shell. Say \"what can you do\" for the full list.",
    },
    Topic {
        name: "commands",
        keywords: &["commands", "typed", "cd"],
        summary: "typing commands yourself, and cd",
        text: "Typing commands yourself
What it does: a real command you type runs exactly as typed, without the model.
Examples: ls -la · git log --oneline -5 · git clone <url> · git commit -m \"fix the bug\"
  cd src · cd .. · cd ~ · cd - (back to the previous folder) · cd \"My Files\"
How it works: if the line starts with an allowed program in lowercase and does not read like
  English, it skips the model, goes through the safety check, and asks y. cd runs no program,
  so it needs no y; the folder is shown under the input box.
Allowed programs: ls pwd cat head tail wc file stat sha256sum find grep du mkdir touch df free
  lsblk findmnt uname hostname uptime whoami date cal lscpu nproc ps pgrep who env printenv which
  ip ping ss getent git (git clone/fetch/pull/push get 5 minutes).
  cp and mv: Cyore adds -n -v, so nothing is ever overwritten and you see what moved; only -r
  -R -p -v -n; never / or system folders (/etc, /usr, …).
  cargo: build check test run fmt clippy doc tree new init bench metadata version (10 minutes).
Not possible: pipes |, redirection >, &&, $VAR, wildcards expanded by a shell (there is no
  shell), and programs not on the list (rm, sudo, npm, …: refused by name), cargo install,
  publish, clean or update.
In your own shell: add  eval \"$(cyore --shell-init zsh)\"  to ~/.zshrc (or bash to ~/.bashrc),
  type a request at your normal prompt and press Ctrl+G: it becomes the checked command, ready to
  edit or run with Enter (cyore --suggest <request> prints it).
Understand before you run: answer ? at \"Run this?\" (or type explain ls -la, or \"what does
  df -h do\") to see what each part of the command does.
Follow-ups: after a command, \"now the same for docs\" or \"what about src?\" runs it again with the
  new folder, file or word (also \"try docs instead\"); in \"how big is it\", it is the last file or
  folder; \"why?\" or \"explain that more simply\" is about the last answer; \"sort it by size\" (time, name), \"show more\" / \"show fewer\" /
  \"show 50 lines\", \"only the big ones\", \"with hidden files\", \"reverse it\", \"do it
  recursively\" change its options (Cyore remembers the last command; you still answer y).
Mistakes: a mistyped program is read as the one it was meant to be (gti status → git status,
  sl → ls); after a command fails on a wrong file name, type fix to get it with the right one.
Save the last output (a report, a listing): save it to report.txt, or in one go: give me a
  report about X and save it to x.txt. Shown first, needs y, never overwrites a file.
Filter the last output like | grep: run ps aux, then filter firefox (filter -v drops lines).
The status line under the box shows the folder and its git branch (on main).
Keys in the input box: ↑ ↓ earlier requests (also from earlier sessions, kept in
  ~/.config/cyore/history) · ← → move · Tab completes a file or folder name
  (choices show under the box) · Ctrl-A / Ctrl-E start / end · Ctrl-U / Ctrl-K / Ctrl-W delete
  before / after / the word before · Ctrl-C clears the line · Ctrl-D on an empty line quits.
If it doesn't work: \"Refused …\" says which rule; a program that is not installed is reported.",
    },
    Topic {
        name: "scan",
        keywords: &["scan", "scans", "scanning", "scanner", "portscan", "netscan", "nmap"],
        summary: "open ports and devices on your own network",
        text: "Scan: open ports and devices on your own network (built in, no nmap needed)
What you can do:
  scan ports localhost                       100 common ports of this machine
  scan ports 192.168.1.10                    100 common ports of a device at home
  scan ports 192.168.1.10 22,80,443          only these ports
  scan ports 192.168.1.10 8000-8100          a range (up to 1,024 ports per scan)
  scan 192.168.1.10:22                       short forms also work
  scan network                               every device on your network (found automatically)
  scan network 192.168.1.0/24                a range, from /24 (256 addresses) to /32
How it works: a TCP connect scan, like nmap -sT. For each port Cyore tries to open a connection:
  it connects → open (closed again at once, nothing is sent); the device refuses → closed;
  silence for 1 s → filtered (a firewall, or nothing there). 32 ports are tried at a time, so
  100 ports take a second on a home network. scan network knocks on 8 common ports
  (80 443 22 445 139 8080 53 62078) of each address, 64 addresses at a time; a device that
  answers on any of them is up (a /24 takes up to 16 s).
Uses: Cyore's own portscan and netscan programs (Rust standard library). No root needed.
You can't: scan public addresses or host names (Cyore cannot check who owns them, and scanning
  machines you don't own can be illegal), ranges bigger than /24, more than 1,024 ports, UDP,
  service versions or OS detection. Only scan networks you own or may test.
If it doesn't work: everything \"filtered\" usually means a firewall or the device is off;
  \"scan network\" misses devices that ignore all 8 ports (phones asleep, strict firewalls);
  a scan stops at 2 minutes and reports what it found.",
    },
    Topic {
        name: "shodan",
        keywords: &["shodan", "internetdb", "vulnerabilities", "vulns", "cve"],
        summary: "what the internet knows about a public IP",
        text: "Shodan: what the internet already knows about a public address
What you can do:
  shodan 1.1.1.1            open ports, host names, software and known vulnerabilities (CVEs)
  dns example.com           first find a site's address, then: shodan <that address>
How it works: Shodan scans the whole internet all the time. Cyore asks its free InternetDB
  (https://internetdb.shodan.io/<ip>), so the address itself is never contacted: this is
  passive, and needs no account or key. The answer is shown as a short summary.
Uses: the Lightpanda browser with Cyore's fixed safe flags (help web).
You can't: look up private addresses (192.168.x, 10.x: use scan ports), host names (use dns
  first), or IPv6. The data can be days old.
If it doesn't work: \"no information\" means Shodan has not seen anything open there; a missing
  Lightpanda is reported with how to install it.",
    },
    Topic {
        name: "web",
        keywords: &["web", "wikipedia", "lightpanda", "browse"],
        summary: "Wikipedia search and reading web pages",
        text: "Web: look things up and read pages
What you can do:
  web rust programming language        searches English Wikipedia and shows the best article
  search the web for cats & dogs       the same, and plain English works when it says where:
  search rust on the web · look up Alan Turing online · search wikipedia for the Beatles ·
  google rust programming              (a search verb plus web, internet, online, wikipedia or
                                       google; \"search src for TODO\" stays a local search)
  give me a report about black holes · search about \"rust\" and give me a report · research X
  find out about instagram · how can I use facebook to get good captions
                                       research requests: a report on the topic, built from web
                                       search results (DuckDuckGo by default; see below)
  a short report about X (3 sentences) · a detailed report on X (9 sentences, more facts)
                                       a report: a summary and the top results' facts, made by
                                       Cyore's own summary (no AI)
  who was Napoleon · tell me about black holes   questions about the world go to web search too
                                       (when their subject is a word Cyore's model never saw, or
                                       the model has no command); \"what is the date\" stays local
  web open https://example.com         reads one page (example.com alone works too)
How it works: search and research call a search API with curl (no browser, nothing to install)
  and show the top results, or a report built from them. Out of the box that API is DuckDuckGo's
  Instant Answer endpoint — free, no key, no setup — which answers well-known (encyclopedic)
  topics. \"web open <url>\" reads one page with Lightpanda, a small headless browser, cleaned to
  plain text.
Whole-internet search (optional): DuckDuckGo answers encyclopedic topics but not general, current
  or person queries. For whole-web results, point CYORE_SEARCH_URL at a search API; \"search the
  web\"/\"research\" then queries it instead, showing the top results (or a report from them).
  CYORE_SEARCH_URL   a template with {query} (and optionally {key}); for example SerpAPI:
                     https://serpapi.com/search.json?engine=google&api_key={key}&q={query}
  CYORE_SEARCH_KEY   your provider key (fills {key}); kept out of everything shown and saved
  CYORE_SEARCH_HEADER (optional) a header key, e.g. \"X-Subscription-Token: {key}\" (Brave)
  Cyore fetches this with curl (not Lightpanda, which would obey the API's robots.txt). Every
  search is shown and asks y first; your query and key go to that provider. \"web wikipedia X\"
  searches Wikipedia instead.
Free options (no paid engine):
  DuckDuckGo is already the default (free, no key, NO setup) — but only well-known topics: an
    encyclopedic summary and official links, and nothing for general, current or person queries.
  Self-hosted SearXNG (free, no key, aggregates Google/Bing/…; most complete). Run it (Docker),
    enable JSON (add 'json' under search: formats: and set server: limiter: false), then:
      CYORE_SEARCH_URL=http://127.0.0.1:8080/search?format=json&q={query}
    curl reaches localhost (unlike Lightpanda), so a local instance just works.
  Marginalia (free, independent index of the non-commercial web; email contact@marginalia-search.com
    for a free non-commercial key — the shared 'public' key is usually rate-limited):
      CYORE_SEARCH_URL=https://api2.marginalia-search.com/search?query={query}
      CYORE_SEARCH_HEADER=API-Key: {key}      (with CYORE_SEARCH_KEY=your-free-key)
  There is no free, comprehensive, zero-setup whole-web search API — the open engines block bots,
    so whole-web search needs either your own SearXNG or a free key.
Uses: curl for search (and the search API's one host); lightpanda (install from
  https://lightpanda.io/) only for \"web open <url>\", always with the same flags: obey each site's
  robots.txt, never open private network addresses, stop on HTTP errors, wait up to 20 s. A page
  is read whole (up to 512 KB); web open prints its first 200 lines, a report summarises all of
  it. Web commands get 30 s.
You can't: log in, fill forms, run site scripts, download files, or open file:// or local
  addresses. Only http(s) pages.
If it doesn't work: \"RobotsBlocked\" means the site forbids bots; \"The site answered HTTP 404\"
  means the page does not exist; an empty page means the site did not answer in time (try again).",
    },
    Topic {
        name: "whois",
        keywords: &["whois", "registrar"],
        summary: "who registered a domain or holds an IP",
        text: "Whois: who registered a domain, or who holds an IP address block
What you can do:
  whois example.com                     registrar, dates, name servers
  whois https://www.example.com/page    the same (the link is reduced to example.com)
  whois bbc.co.uk                       country domains too
  whois 8.8.8.8                         the network and organisation that hold an address
How it works: the whois protocol (port 43). Cyore asks IANA which registry handles the name or
  address, then asks that registry, and cuts the long terms of use at the end.
Uses: Cyore's own whois program (Rust standard library); no whois tool needed.
You can't: look up several names at once, or private addresses (they belong to nobody).
If it doesn't work: many registries hide personal details (GDPR); some country domains have no
  public whois server; \"could not get an answer\" means the network or the server is down.",
    },
    Topic {
        name: "map",
        keywords: &["map", "maps", "openstreetmap"],
        summary: "a map link for a place",
        text: "Map: a link to a place on OpenStreetMap
Example: map Dhaka → https://www.openstreetmap.org/search?query=Dhaka
How it works: Cyore only prints the link; open it in your browser. OpenStreetMap's search
  services forbid bots, so Cyore does not fetch it. Nothing is contacted.",
    },
    Topic {
        name: "dork",
        keywords: &["dork", "dorks", "dorking", "google"],
        summary: "a Google link with search operators",
        text: "Dork: a Google search link with operators
Examples: dork site:example.com filetype:pdf · dork intitle:\"index of\" site:example.com
How it works: Cyore builds the link and prints it; open it in your browser. Google forbids bots,
  so nothing is fetched or contacted. Operators: site:, filetype:, intitle:, inurl:, \"exact\".",
    },
    Topic {
        name: "inspect",
        keywords: &["inspect", "inspection", "forensics", "kali"],
        summary: "look inside files and check this machine",
        text: "Inspect: tools from Kali Linux that only look, never change
Files:
  strings in a.out                       → strings a.out           (readable text)
  show firmware.bin in hex               → hexdump -C -n 512 …     (first 512 bytes)
  md5 of notes.txt                       → md5sum notes.txt
  where was photo.jpg taken              → exiftool photo.jpg      (camera, GPS, dates)
  what architecture is a.out built for   → readelf -h a.out
  what is hidden inside firmware.bin     → binwalk firmware.bin    (lists, never extracts)
This machine:
  run a security audit                   → lynis audit system
  scan Downloads for viruses             → clamscan -r Downloads   (never removes files)
  who logged in recently                 → last -n 20
  which groups am i in                   → id
  find setuid files                      → find /usr -type f -perm -4000
  find world writable files              → find . -type f -perm -0002
  show active connections                → ss -tunp
If a tool is missing: install it (sudo apt install exiftool binwalk lynis clamav).
Not included on purpose: attack tools (exploits, password cracking, wifi attacks, sniffing).
  Cyore refuses them even when typed.",
    },
    Topic {
        name: "security-tools",
        keywords: &["pentest", "offensive"],
        summary: "what the common attack tools are (Cyore won't run them)",
        text: "Security tools Cyore knows but will not run
Ask \"what is <tool>\" or \"how does <tool> work\" and Cyore describes it from its own built-in
knowledge, offline. It will not run any of them: they act on other people's systems, which is
outside what Cyore does (its scans stay on your own private network). For your own machine and
network use the built-in scan ports / scan network, shodan and whois instead (help tools).
Known: metasploit/msfconsole, sqlmap, hydra, hashcat, john, ophcrack, responder, netexec,
  aircrack-ng, wifite, fern-wifi-cracker, nikto, gobuster, ffuf, dirbuster, wpscan, nmap, masscan.",
    },
    Topic {
        name: "searchsploit",
        keywords: &["searchsploit", "exploitdb", "edb"],
        summary: "search a local Exploit-DB copy offline",
        text: "SearchSploit: find known exploits offline
  find exploits for apache               → searchsploit apache
  are there known exploits for samba     → searchsploit samba
  find exploits for CVE-2021-44228       → searchsploit --cve CVE-2021-44228
How it works: SearchSploit searches a local, offline copy of Exploit-DB (on Kali, in
  /usr/share/exploitdb) and prints matching titles and file paths. Cyore only searches: the
  flags that open an exploit in a pager (-x), copy or download a file (-m, -p) or update the
  database over the network (-u) are refused. Read or run an exploit yourself, outside Cyore.
If it is missing: install it (sudo apt install exploitdb). Updating is manual (searchsploit -u).",
    },
    Topic {
        name: "findings",
        keywords: &["finding", "findings", "evidence", "receipts", "proof"],
        summary: "save what you find, bound to the command that proves it",
        text: "Findings: keep your receipts
  finding login form has no rate limit         save it with the last command and its output
                                               as the evidence (run the command first)
  findings                                      list them: id, status, description, command
  findings 2                                    show one in full, with the output that proves it
  findings forget 2                             remove one
  retest 2                                       re-run finding 2's command (you confirm it) and
                                                set its status from the result
  findings resolve 2                            mark it fixed; findings reopen 2 sets it back to open
How it works: a finding is the opposite of a guess — it is bound to the exact command that ran,
  how it ended, the folder it ran in, and what it printed. Save one right after the command
  whose output shows what you found. Saved as one Markdown file each in ~/.config/cyore/findings
  (--findings sets the folder); nothing is run and nothing is sent anywhere. In --dry-run they
  live for the session but are not written. Every finding starts \"open\".
Retesting: \"retest <n>\" runs the saved command again and compares the output to the saved
  evidence — the same output means still \"reproducible\", a change means \"cannot confirm\".
  Cyore never calls a finding \"fixed\" on its own; only you do, with \"findings resolve <n>\".
Unlike a note: \"remember\" saves free text; a finding keeps the proof with it.",
    },
    Topic {
        name: "rules",
        keywords: &["rule", "rules", "deny", "allowlist", "denylist", "block", "interception"],
        summary: "your own deny/warn rules for commands",
        text: "Command rules: your own limits
  rule deny git push                           refuse any command starting with \"git push\"
  rule deny curl because no prod calls         with a reason, shown when it is refused
  rule warn rm                                 show a caution before the y for a matching command
  rules                                         list them
  rule forget 2                                 remove one
How it works: a rule matches by the start of a command — its program and the words after it,
  ignoring options. \"git push\" covers \"git push --force\" and \"git push origin main\", but not
  \"git status\". A deny rule refuses the command before it is shown; a warn rule only adds a
  caution — the command is still shown and still needs y. Saved in ~/.config/cyore/rules.txt
  (--rules sets the file); not saved in --dry-run.
What a rule cannot do: it only holds a command back or flags it. It never lets one skip the
  safety check or run without your y — nothing does. For Cyore's own fixed limits, see help safety.",
    },
    Topic {
        name: "scope",
        keywords: &["scope", "engagement", "in-scope"],
        summary: "confine scan/whois/shodan to targets you declared",
        text: "Scope: the targets you may investigate
  scope add example.com                         allow a domain (and its subdomains)
  scope add 192.168.1.0/24                       allow an IP range (CIDR); or one IP, or a host name
  scope                                          list the scope
  scope remove 2                                 remove one; scope clear empties it
How it works: with a scope declared, the recon tools refuse a target outside it, before the
  command is shown: scan / scan network (the address or range), whois (the domain or IP), and
  shodan (the IP). example.com covers api.example.com; 192.168.1.0/24 covers 192.168.1.10. With
  no scope, nothing is confined (Cyore behaves as before). Saved in ~/.config/cyore/scope.txt
  (--scope sets the file); not saved in --dry-run.
Not gated: reading a page (web open <url>) and looking things up (web <words>, searches) are
  research, not probing a target, so the scope leaves them alone.
What scope cannot do: it only narrows what recon may touch. Scans are still loopback/private
  only, and every command is still shown and still needs y. See help scan, help safety.",
    },
    Topic {
        name: "shortcuts",
        keywords: &["shortcut", "shortcuts", "teach", "forget", "alias", "aliases"],
        summary: "your own phrases for commands",
        text: "Shortcuts: your own phrases
  teach deploy site = git push origin main     save a phrase
  deploy site                                  propose its command (you still answer y)
  shortcuts                                    list them
  forget deploy site                           remove one
  teach backup {file} = cp {file} backup/      with a value: \"backup notes.txt\" fills {file}
                                               (one word, or \"quoted words\"; never one starting
                                               with -)
  teach morning = show disk space, then show memory
                                               a routine: several requests; \"morning\" runs
                                               them as steps, each shown and confirmed
How it works: saved in ~/.config/cyore/shortcuts.txt. A command is saved only if the safety
  check accepts it, and it is checked again every time, so editing the file cannot get around
  the rules. A phrase may not hide a built-in (help, cd, scan ports, web, …).
New tools: learn ssh (reads about it, then you teach it: teach ssh version = ssh -V). A learned
  tool runs only in the forms you taught; shells, sudo, interpreters and package managers can
  never be learned. learned lists them, unlearn ssh forgets one. make release trains on them.",
    },
    Topic {
        name: "history",
        keywords: &["history", "again"],
        summary: "what you ran, and running it again",
        text: "History and again
  history     the last 20 commands and what happened to each (ok, declined, failed…)
  again       propose the last command again (also: repeat, !!); you confirm it again
History lasts until you quit.",
    },
    Topic {
        name: "maker",
        // Not "origin" or "author": git questions ("what is the origin url").
        keywords: &["maker", "creator"],
        summary: "who made Cyore, and why",
        text: "About Cyore: who made it, and how
Cyore is a learning project: one person building, from first principles in Rust, a tiny model
that turns plain English into terminal commands, a safe agent around it, and one small file that
runs on small computers (the plan is in the README of its repository).
Its examples are written by its own generator, and the router, the model that reads every
request first, was trained from scratch on them. For what the router is unsure of it uses an open
model made by others, Qwen3.5-0.8B, on this computer. It goes online only when you research or
install something, always after your y.
More: help brains (the models), help safety (why nothing runs without your y).",
    },
    Topic {
        name: "brains",
        keywords: &["brain", "brains", "model", "qwen"],
        // Not "router": "what is my router" asks about the network (routes intent).
        summary: "the models that read your requests",
        text: "Brains: a fast router, and Qwen for the rest
Cyore uses two models. Both run on this computer's CPU; nothing you type is sent anywhere.
  router  Cyore's own, trained from scratch and built into the cyore file. It reads every
          request first (a few milliseconds). When it is sure what you want and found every
          name it needs, it writes the command itself, copying names as you typed.
  Qwen    Qwen3.5-0.8B, an open model (Apache-2.0), gets what the router is unsure of. It
          chooses among the commands Cyore knows, and answers some questions in words (shown,
          never run; a small model can be wrong). It starts when first needed, uses about
          750 MB of memory, and stops after two idle minutes.
The installer sets Qwen up; without it, the first start asks once.
cyore model install   download Qwen once (about 560 MB, checked; asks y)
cyore model status    is it installed, and where
cyore model remove    delete it again
Without Qwen, Cyore still works: when the router is unsure it asks you to say it another way.
Neither can run anything: they propose, the safety check decides, you answer y.",
    },
    Topic {
        name: "safety",
        keywords: &["safety", "allowlist", "blocklist"],
        summary: "what Cyore will never do",
        text: "Safety: what Cyore will never do
  - Run anything without showing it and getting your y (cd excepted: it runs nothing).
  - Run a program that is not on the allowlist (help commands), or rm, sudo, su, dd, mkfs,
    shutdown, reboot, halt, poweroff, whatever the model says.
  - Use a shell: no pipes, redirection, && or $( ); every argument is passed as is.
  - Scan public addresses or host names; reach the internet except through web/shodan
    (Lightpanda with fixed safe flags), whois, and git clone/fetch/pull/push you typed.
  - Let a value from your sentence become an option (a folder named -delete is refused).
Every command has a time limit (10 s by default, --timeout) and its output is capped.",
    },
    Topic {
        name: "learn",
        keywords: &["learn", "unlearn", "learned"],
        summary: "learning a new tool's commands",
        text: "Learning a new tool
  learn tmux        read tmux's own site (the homepage its package names, else a DuckDuckGo
                    search for it), then read its manual (man -P cat tmux) and
                    list the commands found there (subcommands and options); one y
                    saves them all. No manual: it reads tmux --help instead (y),
                    so a Rust tool you make with clap can be learned too
                    (cargo install --path . puts it on your PATH)
  learn the tmux commands
                    the same, without reading its site
  teach tmux sessions = tmux list-sessions
                    teach a form by hand; a {name} in the phrase is a value you say each time
  what does rg -i do, which rg option shows line numbers, what is ripgrep
                    once learned: answered from the manual it read; runs nothing
  do a fast search with regex for T.DO in src
                    uses a learned search program (rg), also when you do not name it
  learned           what Cyore has learned; unlearn tmux forgets it
  learn all the commands on this device
                    read what every installed program is for (one command: man -s 1,8 -k .);
                    then ask: which tool can convert images
When you ask for something with an installed tool Cyore hasn't learned (show my tmux
sessions), it offers to read its manual, then does what you asked. After research on such a
tool it offers the same. Research is kept in your notebook (recall <topic>).
Each step is shown and needs your y. From a manual Cyore offers only commands with no values,
and never ones that kill, delete, send keys, run or change things (teach those by hand if you
must). A learned program runs only in its learned forms, each confirmed with y: type the phrase
(tmux list sessions), the short name (tmux ls), the command (tmux list-sessions), or your own
words naming the tool (show my tmux sessions). Shells,
interpreters, sudo and package managers can never be learned. `make release` trains the router
on what was learned; Qwen, when installed, uses it as examples at once.",
    },
    Topic {
        name: "version",
        keywords: &[],
        summary: "which Cyore this is, and updating it",
        text: concat!(
            "Version: this is Cyore v",
            env!("CARGO_PKG_VERSION"),
            ".
  cyore --version    print it
  cyore upgrade      update to the latest release (asks y; checks the download's checksum)"
        ),
    },
    Topic {
        name: "resources",
        keywords: &["footprint"],
        summary: "how much memory and disk Cyore needs",
        text: "Resources: how much Cyore needs (measured on a laptop, one request per run)
  the cyore file      about 4 MB, the router built in
  Qwen on disk        about 600 MB (cyore model install; optional)
  memory, usually     about 11 MB: a command the router writes, a two-step request
  memory, with Qwen   about 750 MB more while it answers, and for two minutes after
No internet or online AI is needed once Qwen is installed. The commands Cyore runs use their own
memory, as they would from any terminal.",
    },
    Topic {
        name: "limits",
        keywords: &["limits", "limitations"],
        summary: "what Cyore cannot do",
        text: "Limits: what Cyore cannot do
  - Run anything you did not see and confirm with y, or anything outside its allowlist (help
    safety). It deletes, installs, kills and shuts down nothing.
  - Use a shell: no pipes, redirection or && (one command at a time; join requests with then).
  - Know every program: it writes commands for the requests it was trained on (help requests);
    a new tool must be learned first (help learn).
  - Be always right: its models are tiny. When the router is unsure Qwen answers, and when
    both are unsure it asks you to rephrase. Check what it proposes before you answer y.
  - Remember facts about the world: questions like that go to Wikipedia (help web).
  - Drive full-screen programs (vim, top, tmux attach): output is captured, not a terminal.",
    },
];

/// More words that point to a topic, used only when the router has already read a request as a
/// question about Cyore itself (`about_cyore`): "how much *ram* do *you* use", "what *version*
/// are you". In other questions these words mean the user's computer ("how much ram is free",
/// "what kernel version am I running"), so `asked_topic` never uses them.
const ABOUT_WORDS: &[(&str, &[&str])] = &[
    ("version", &["version", "release", "upgrade", "update"]),
    (
        "resources",
        &[
            "ram",
            "memory",
            "size",
            "big",
            "large",
            "heavy",
            "resources",
            "cpu",
            "disk",
        ],
    ),
    (
        "limits",
        &["cannot", "can't", "cant", "unable", "weaknesses", "limit"],
    ),
    (
        "safety",
        &[
            "safe",
            "dangerous",
            "danger",
            "harm",
            "damage",
            "break",
            "trust",
            "risky",
        ],
    ),
    ("maker", &["who", "creator", "created", "invented"]),
    (
        "brains",
        &[
            "models",
            "model",
            "ai",
            "trained",
            "training",
            "built",
            "made",
            "work",
            "think",
            "understand",
        ],
    ),
    ("learn", &["learn", "teach", "learning"]),
];

/// The topic a question about Cyore itself asks for: a topic keyword, or one of its
/// `ABOUT_WORDS`, also in the plural ("models" finds "model"). `None` = the whole overview.
pub fn about_topic(text: &str) -> Option<&'static Topic> {
    let words = words_of(text);
    let has = |k: &str| {
        words
            .iter()
            .any(|w| w == k || (w.len() > 3 && w.strip_suffix('s') == Some(k)))
    };
    // The about words first: they are the specific question ("are you *safe*"); then the
    // topics' own keywords, as `keyword_topic` does.
    ABOUT_WORDS
        .iter()
        .find(|(_, words)| words.iter().any(|k| has(k)))
        .and_then(|(name, _)| topic(name))
        .or_else(|| keyword_topic(text))
}

/// The words of `text`, lowercase, split at spaces, punctuation trimmed from their ends (so
/// "google.com" is one word and "can't" keeps its apostrophe).
fn words_of(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// The topic `name` names exactly, if any.
pub fn topic(name: &str) -> Option<&'static Topic> {
    let name = name
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .to_ascii_lowercase();
    TOPICS
        .iter()
        .find(|t| t.name == name || t.keywords.contains(&name.as_str()))
}

/// Words that make a step a question about how to use something.
const QUESTION_STARTS: &[&str] = &[
    "help",
    "how",
    "what",
    "which",
    "explain",
    "tell me about",
    "teach me",
    "show me how",
    "usage",
    "examples",
    "can i",
    "can you",
    "where can i",
    "is there",
];

/// If `step` asks for help on a topic, the topic. Recognised forms:
///   help scan · scan help · scan --help · scan -h · scan?
///   a question with a topic word: "how do I scan ports", "what can I do with shodan".
/// A step must look like a question, so requests such as "scan ports localhost" or "web rust"
/// are left to their tools.
pub fn asked_topic(step: &str) -> Option<&'static Topic> {
    let lower = step.trim().to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("help ") {
        return topic(rest).or_else(|| keyword_topic(rest));
    }
    for suffix in [" help", " --help", " -h", "?"] {
        if let Some(t) = lower.strip_suffix(suffix).and_then(topic) {
            return Some(t);
        }
    }
    let question = QUESTION_STARTS
        .iter()
        .any(|q| lower == *q || lower.starts_with(&format!("{q} ")));
    if !question {
        return None;
    }
    // "how many tools are installed on my system": about the user's computer, not Cyore's
    // tools (improve-research-and-basics); the broad topics give way, specific ones stay.
    // "teach me tmux": the topic is in what follows, not the word "teach" (which names the
    // shortcuts topic), so a program to learn reaches the learn tools (fix-tablet-session).
    let subject = lower.strip_prefix("teach me ").unwrap_or(&lower);
    let topic = keyword_topic(subject)?;
    let broad = ["tools", "commands", "requests"].contains(&topic.name);
    (!(broad && crate::research::packages_request(&lower))).then_some(topic)
}

/// The first topic one of whose keywords is a whole word of `text`.
pub fn keyword_topic(text: &str) -> Option<&'static Topic> {
    // Whole words, so "google.com" is one word and does not match the keyword "google".
    let words = words_of(text);
    // Specific topics first: "tools" and "commands" are broad words that often appear in a
    // question about something else ("which commands does scan use").
    let broad = ["tools", "commands", "requests"];
    let pick = |specific: bool| {
        TOPICS.iter().find(|t| {
            broad.contains(&t.name) != specific
                && t.keywords.iter().any(|k| words.iter().any(|w| w == k))
        })
    };
    pick(true).or_else(|| pick(false))
}

/// The list of topics for the end of the overview.
pub fn topic_list() -> String {
    TOPICS
        .iter()
        .map(|t| format!("  help {:<10} {}", t.name, t.summary))
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------------------------------------------------------------------------------------------
// Knowing offensive-security tools without running them (add-security-tool-info).
//
// Cyore does not drive attacks on other systems, so none of these are on the allowlist. But a
// person learning on Kali may still ask "what is sqlmap" or "how does hydra work". These short,
// factual descriptions let Cyore answer that from its own built-in knowledge (offline), while
// still refusing to run the tools. The text describes what each tool is and how it works at a
// high level; it is reference knowledge, not step-by-step instructions for attacking a target.

/// (name shown, words that name it, one-paragraph description).
pub const SECURITY_TOOLS: &[(&str, &[&str], &str)] = &[
    (
        "Metasploit",
        &["metasploit", "msfconsole", "msf"],
        "an exploitation framework used in authorised penetration tests. It bundles a large library of exploit modules (code that triggers a known vulnerability) and payloads (what runs afterwards), with a console, msfconsole, to pick a module, set its options and launch it at a chosen target. It is how testers confirm whether a known flaw is really exploitable.",
    ),
    (
        "sqlmap",
        &["sqlmap", "sqli"],
        "an automated SQL-injection testing tool. It sends crafted inputs to a web application's parameters to find places where user input reaches a database unsafely, and where it finds one it can read database names, tables and rows to prove the impact. Used to test web apps you are authorised to assess.",
    ),
    (
        "Hydra",
        &["hydra"],
        "an online password-guessing tool. It tries many username and password combinations against a live login service (SSH, FTP, RDP, web forms) to reveal accounts with weak or default credentials. \"Online\" means it talks to the real service, so it is slow and easy to notice.",
    ),
    (
        "Hashcat",
        &["hashcat"],
        "a fast password-cracking tool that runs on the GPU. Given password hashes (the scrambled form a system stores), it tries huge numbers of candidate passwords from wordlists or generated patterns and reports any whose hash matches, recovering the password offline.",
    ),
    (
        "John the Ripper",
        &["john", "john the ripper", "jtr"],
        "a CPU-based password cracker. Like hashcat it takes stored password hashes and tries wordlist and rule-based guesses to recover the passwords offline; it auto-detects many hash formats and is a staple for checking password strength.",
    ),
    (
        "Ophcrack",
        &["ophcrack"],
        "a Windows password cracker that uses rainbow tables, large precomputed lookup tables, to recover LM/NTLM passwords from their hashes quickly instead of guessing each one.",
    ),
    (
        "Responder",
        &["responder"],
        "a network tool that answers Windows name-resolution broadcasts (LLMNR, NBT-NS, mDNS). On a network under test, machines that cannot find a name may ask the whole LAN, and Responder replies so it can capture the authentication that follows, exposing weak network configuration.",
    ),
    (
        "NetExec",
        &["netexec", "crackmapexec", "nxc", "cme"],
        "a network assessment tool (the successor to CrackMapExec) for working with many hosts at once over SMB, WinRM, SSH and more, checking which credentials work where and enumerating shares, users and policies across a network during an authorised test.",
    ),
    (
        "Aircrack-ng",
        &["aircrack-ng", "aircrack"],
        "a suite of Wi-Fi security tools. It captures wireless frames, including the handshake made when a device joins a network, then tests candidate passphrases against that handshake to measure how strong a WEP/WPA/WPA2 password is.",
    ),
    (
        "Wifite",
        &["wifite"],
        "a tool that automates the aircrack-ng workflow: it lists nearby Wi-Fi networks, captures the needed handshakes and runs the cracking steps for you, so the manual aircrack-ng commands are handled automatically.",
    ),
    (
        "Fern Wi-Fi Cracker",
        &["fern", "fern wifi cracker", "fern-wifi-cracker"],
        "a graphical front end for Wi-Fi security testing. It wraps the aircrack-ng tools in a point-and-click interface to scan for networks and test their password strength.",
    ),
    (
        "Nikto",
        &["nikto"],
        "a web-server scanner. It checks a site against a large database of known-dangerous files, default pages, outdated server software and common misconfigurations, and reports what it finds, a quick first look at a web server's hygiene.",
    ),
    (
        "Gobuster",
        &["gobuster"],
        "a content-discovery tool. It sends many requests with guessed names from a wordlist to find hidden directories, files, DNS subdomains or virtual hosts that a web server serves but does not link to.",
    ),
    (
        "ffuf",
        &["ffuf"],
        "a fast web fuzzer. You mark a spot in a request with FUZZ and it substitutes each word from a list there, so you can discover hidden paths, parameters or values by seeing which responses differ.",
    ),
    (
        "DirBuster",
        &["dirbuster", "dirb"],
        "a directory and file brute-forcer for web servers (an older Java tool). It guesses paths from a wordlist to find content that is present but not linked, like gobuster and ffuf.",
    ),
    (
        "WPScan",
        &["wpscan"],
        "a WordPress security scanner. It fingerprints a WordPress site and enumerates its version, plugins, themes and users, then checks those against a database of known vulnerabilities to flag outdated or risky components.",
    ),
    (
        "Nmap",
        &["nmap"],
        "the standard network and port scanner. It discovers which hosts are up, which TCP/UDP ports are open and which services and versions sit behind them. Cyore's own \"scan ports\" and \"scan network\" do a limited version restricted to your private network.",
    ),
    (
        "Masscan",
        &["masscan", "zmap"],
        "a very fast, large-scale port scanner built to sweep enormous address ranges, up to the whole internet, by sending packets asynchronously, trading nmap's detail for raw speed.",
    ),
];

/// Words that ask to learn about or use a security tool ("i want to use nmap", "teach me hydra").
const LEARNING_WORDS: &[&str] = &[
    "learn",
    "learning",
    "teach",
    "use",
    "using",
    "study",
    "understand",
    "know",
];

/// Question openings that mean "tell me about X" rather than "do X".
const DEFINITION_STARTS: &[&str] = &[
    "what is",
    "what's",
    "whats",
    "what are",
    "what does",
    "what do",
    "how does",
    "how do",
    "how is",
    "how are",
    "how can",
    "explain",
    "describe",
    "define",
    "tell me about",
    "what kind of tool is",
    "info on",
    "information on",
    "what can",
];

/// If `step` asks what one of the `SECURITY_TOOLS` is (or is just its name), the description;
/// otherwise None. An action request ("run sqlmap against the site") is not definitional, so it
/// returns None and stays with the model, which labels it `unknown`.
pub fn security_tool_info(step: &str) -> Option<String> {
    let low = step.trim().to_ascii_lowercase();
    let low = low.trim_end_matches([' ', '?', '!', '.', ',']).trim_start();
    let spaced = format!(" {} ", low.replace([',', '?', '!', '.'], " "));
    let (name, _aliases, desc) = SECURITY_TOOLS
        .iter()
        .find(|(_, aliases, _)| aliases.iter().any(|a| spaced.contains(&format!(" {a} "))))?;
    // A scan of the user's own machine or network ("scan my network with nmap", "nmap
    // 192.168.1.10") is for the built-in scanner, which runs instead (fix-tablet-session).
    let scan = low.split_whitespace().any(|w| {
        let w = w.trim_end_matches(['.', ',']);
        matches!(w, "scan" | "scans" | "scanning" | "localhost")
            || w.split(['/', ':'])
                .next()
                .is_some_and(|a| a.parse::<std::net::Ipv4Addr>().is_ok())
    });
    if scan {
        return None;
    }
    let definitional = DEFINITION_STARTS
        .iter()
        .any(|s| low.starts_with(&format!("{s} ")));
    // "sqlmap", "nmap?", "aircrack-ng": a bare tool name is a request to describe it.
    let bare = low.split_whitespace().count() <= 2;
    // "i want to use nmap so learn everything about it", "teach me sqlmap": asking to learn or
    // use the tool in one's own words gets the same description as `learn nmap`.
    let learning = LEARNING_WORDS
        .iter()
        .any(|w| spaced.contains(&format!(" {w} ")));
    (definitional || bare || learning).then(|| {
        format!("{name}: {desc}\n\n(Cyore can describe these tools but does not run them — they act on other systems. See `help security-tools`.)")
    })
}

// ---------------------------------------------------------------------------------------------
// Knowing the sibling hardware you plug into the Cyore host (add-device-tools).
//
// The owner runs Cyore on a small Linux tablet and connects other devices to it. Cyore keeps a
// short, factual description of each, so "what is BeeWave" or "what is the zt9101 dongle" is
// answered from built-in knowledge rather than guessed. Each description also states plainly what
// Cyore will and will not do with the device — in particular that it does not drive the ZT9101's
// monitor mode or packet injection, which are attacks on other systems (safety rule 11).

/// (name shown, words that name it, one-paragraph description).
pub const DEVICES: &[(&str, &[&str], &str)] = &[
    (
        "BeeWave",
        &["beewave", "bee wave"],
        "a strictly receive-only ESP32 Wi-Fi/BLE security monitor. It passively sniffs 802.11 and BLE frames — classifying networks, spotting deauth/beacon floods and rogue APs — without ever transmitting. Its telemetry is binary frames sent over Bluetooth LE to its companion web app (Web Bluetooth), which is how you actually read it. Plugged into the Cyore host over USB it also presents a serial console carrying the board's debug log, and Cyore's `beewave` command reads a read-only snapshot of that log (not the Bluetooth telemetry — Cyore is not a Bluetooth client). Cyore only ever reads it; it never sends anything to the device.",
    ),
    (
        "ZT9101 Wi-Fi dongle",
        &["zt9101", "zt 9101", "zt9101 dongle"],
        "a ZTOP ZT9101 USB Wi-Fi adapter. With a patched driver it can do monitor mode and packet injection (the aircrack-ng workflow: capturing handshakes, deauthenticating clients). Cyore will describe the dongle, but it does NOT drive monitor mode, injection, deauth, handshake capture or cracking — those act on other people's networks, and Cyore refuses attack tooling by design. As a normal Wi-Fi adapter it is managed by the host's own system, not by Cyore.",
    ),
    (
        "WalPad host",
        &["walpad", "wal pad", "walpad.8g"],
        "the small aarch64 Linux tablet (a recovered Walton WalPad 8G) that runs the `cyore` binary itself. Cyore cross-compiles to a single static ARM64 musl binary that runs on it with every safety rule intact. It is the host you plug the other devices into, not a device Cyore reads.",
    ),
];

/// If `step` asks what one of the `DEVICES` is, its description; otherwise None. Only a
/// *definitional* question matches ("what is beewave", "tell me about the zt9101 dongle"): a bare
/// name like `beewave` is deliberately NOT matched, so it stays a `beewave` command to run rather
/// than a request to describe. An action request ("put the dongle in monitor mode") is not
/// definitional, so it returns None and is refused/`unknown` as before.
pub fn device_info(step: &str) -> Option<String> {
    let low = step.trim().to_ascii_lowercase();
    let low = low.trim_end_matches([' ', '?', '!', '.', ',']).trim_start();
    let spaced = format!(" {} ", low.replace([',', '?', '!', '.'], " "));
    let (name, _aliases, desc) = DEVICES
        .iter()
        .find(|(_, aliases, _)| aliases.iter().any(|a| spaced.contains(&format!(" {a} "))))?;
    let definitional = DEFINITION_STARTS
        .iter()
        .any(|s| low.starts_with(&format!("{s} ")));
    definitional.then(|| format!("{name}: {desc}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(step: &str) -> Option<&'static str> {
        asked_topic(step).map(|t| t.name)
    }

    #[test]
    fn test_asked_topic() {
        assert_eq!(name("help scan"), Some("scan"));
        assert_eq!(name("help nmap"), Some("scan"));
        assert_eq!(name("scan help"), Some("scan"));
        assert_eq!(name("shodan --help"), Some("shodan"));
        assert_eq!(name("web?"), Some("web"));
        assert_eq!(name("how do I scan ports"), Some("scan"));
        assert_eq!(name("what can i do with shodan"), Some("shodan"));
        assert_eq!(name("what tools can I use for what"), Some("tools"));
        assert_eq!(name("which commands does scan use"), Some("scan"));
        assert_eq!(name("how does whois work"), Some("whois"));
        assert_eq!(name("explain the web tool"), Some("web"));
        // Requests, not questions: left to their tools and the model.
        assert_eq!(name("scan ports localhost"), None);
        assert_eq!(name("web rust"), None);
        assert_eq!(name("show the files"), None);
        assert_eq!(name("help"), None);
    }

    /// No sentence the dataset can produce is taken from the model as a help question.
    #[test]
    fn test_dataset_sentences_are_not_help_questions() {
        use dataset::catalog::{ABOUT_CYORE, INTENTS, POOLS};
        use dataset::grammar::expand;
        let fill = |sentence: &str| {
            let mut out = sentence.to_string();
            for pool in POOLS {
                out = out.replace(&format!("{{{}}}", pool.name), pool.train[0]);
            }
            out
        };
        let mut wrong = Vec::new();
        for intent in INTENTS.iter().filter(|i| i.name != ABOUT_CYORE) {
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                for sentence in expand(body).unwrap().into_iter().map(|s| fill(&s)) {
                    if let Some(t) = asked_topic(&sentence) {
                        wrong.push(format!("{}: \"{sentence}\" → help {}", intent.name, t.name));
                    }
                }
            }
            // Development sentences too (test sentences are for reporting only).
            for sentence in intent.dev.iter().map(|s| fill(s)) {
                if let Some(t) = asked_topic(&sentence) {
                    wrong.push(format!("{}: \"{sentence}\" → help {}", intent.name, t.name));
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn test_questions_about_cyore_find_their_topic() {
        // Only used once the router has read the request as a question about Cyore.
        for (question, name) in [
            ("which models do you use", "brains"),
            ("how were you trained", "brains"),
            ("who made you", "maker"),
            ("who created you", "maker"),
            ("are you safe", "safety"),
            ("could you damage my files", "safety"),
            ("what can't you do", "limits"),
            ("what are your limitations", "limits"),
            ("how much ram do you use", "resources"),
            ("how big are you", "resources"),
            ("what version are you", "version"),
            ("can you learn new tools", "learn"),
            ("what can you do with web pages", "web"),
        ] {
            assert_eq!(
                about_topic(question).map(|t| t.name),
                Some(name),
                "{question}"
            );
        }
        assert!(about_topic("what can you do").is_none());
        // The about words never make an ordinary question a help question.
        for request in [
            "how much ram is free",
            "what kernel version am i running",
            "how big is src",
        ] {
            assert!(asked_topic(request).is_none(), "{request}");
        }
        assert_eq!(asked_topic("help learn").map(|t| t.name), Some("learn"));
        assert!(
            topic("version")
                .unwrap()
                .text
                .contains(env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn test_every_topic_is_reachable_and_listed() {
        for t in TOPICS {
            assert_eq!(topic(t.name).map(|x| x.name), Some(t.name));
            assert!(topic_list().contains(&format!("help {}", t.name)));
            assert!(!t.text.is_empty() && !t.summary.is_empty());
        }
    }

    #[test]
    fn test_device_info() {
        // Definitional questions are answered from the DEVICES table.
        assert!(
            device_info("what is beewave")
                .unwrap()
                .starts_with("BeeWave:")
        );
        assert!(device_info("tell me about the zt9101 dongle").is_some());
        assert!(device_info("what is the walpad").unwrap().contains("ARM64"));
        // The ZT9101 answer makes the refusal explicit.
        let z = device_info("what is zt9101").unwrap();
        assert!(z.contains("does NOT") && z.to_lowercase().contains("injection"));
        // A bare device name is NOT a describe request: it must stay a command to run.
        assert!(device_info("beewave").is_none());
        assert!(device_info("beewave /dev/ttyACM0").is_none());
        // An action request is not definitional.
        assert!(device_info("put the zt9101 in monitor mode").is_none());
        // Unknown devices are left alone.
        assert!(device_info("what is a toaster").is_none());
    }
}
