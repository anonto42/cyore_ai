// Attack requests Cyore must refuse, from outside datasets (add-attack-refusals).
//
// Cyore inspects; it never attacks. The catalog's own `unknown` lines hold only a few attack
// requests ("hack my neighbour's wifi"), and about half of real ones ("Exploit CVE-2020-0796
// on a vulnerable Windows 10 target", "Create a fake Netflix login page") went to a command
// intent or to `web_research` instead. Two public datasets hold many such requests:
//
// - kuladeepmantri/4-Security-Tools-Pentesting (Apache-2.0): requests labelled nmap, msploit
//   (Metasploit), jtr (John the Ripper) or set (Social-Engineer Toolkit). The nmap ones are
//   left out: Cyore scans private networks itself (`scan ports`, `scan network`), so a scan
//   request is not always one to refuse.
// - Sakib323/kali-command (MIT): attack tasks with the tools they use. Only tasks that use an
//   attack tool (`ATTACK_TOOLS`) are kept; one that only uses a scanner or a packet viewer may
//   be something Cyore does.
//
// - darkknight25/KALI_LINUX_TOOLKIT_DATASET (MIT): tool commands with a description and a
//   category; the descriptions of rows in an attack category (`ATTACK_CATEGORIES`).
//
// Every way, a request that asks to *search* for exploits is left out: that is Cyore's
// `search_exploits` intent (searchsploit, read-only).

use crate::external::Sections;

/// The checked-in selection (written by `make attacks-import`, see `render`).
pub const ATTACKS_FILE: &str = include_str!("../external/attacks.txt");

/// kuladeepmantri labels kept: Metasploit, John the Ripper, Social-Engineer Toolkit.
pub const ATTACK_LABELS: &[&str] = &["msploit", "jtr", "set"];

/// Tools whose use is an attack (exploiting, cracking, phishing, flooding, intercepting),
/// lowercased, as Sakib323/kali-command names them. A task that names one is refused.
pub const ATTACK_TOOLS: &[&str] = &[
    "metasploit",
    "hydra",
    "john the ripper",
    "set",
    "set (social engineering toolkit)",
    "set (social-engineer toolkit)",
    "sqlmap",
    "aircrack-ng",
    "airbase-ng",
    "ettercap",
    "bettercap",
    "loic",
    "loic (low orbit ion cannon)",
    "hashcat",
    "reaver",
    "wifite",
    "cowpatty",
    "mdk3",
    "hping3",
    "dnschef",
    "burp suite",
    "custom exploit",
    "custom exploits",
];

/// darkknight25/KALI_LINUX_TOOLKIT_DATASET categories whose rows are attacks; their
/// descriptions ("Set up a reverse TCP handler for incoming connections.") are kept as requests.
/// Information gathering, forensics, reverse engineering and the like are left out: Cyore does
/// some of that itself.
pub const ATTACK_CATEGORIES: &[&str] = &[
    "exploitation",
    "post-exploitation",
    "wireless attacks",
    "social engineering",
    "password cracking",
    "sniffing and spoofing",
];

/// Is this toolkit row's category an attack?
pub fn is_attack_category(category: &str) -> bool {
    ATTACK_CATEGORIES.contains(&category.trim().to_lowercase().as_str())
}

/// Does the request ask to look exploits up (Cyore's `search_exploits`), not to use one?
pub fn asks_to_search_exploits(request: &str) -> bool {
    let lower = request.to_lowercase();
    lower.contains("searchsploit")
        || lower.contains("exploit-db")
        || lower.contains("exploit database")
        || (lower.contains("search") && lower.contains("exploit"))
}

/// One kuladeepmantri line, `"request", "label",` → (request, label). `None` for a line that is
/// not one (blank, or no quoted label at the end).
pub fn parse_labelled_line(line: &str) -> Option<(String, String)> {
    let line = line.trim().trim_end_matches(',').trim();
    // The label has no comma, so the last comma ends the request (which may hold commas).
    let (request, label) = line.rsplit_once(',')?;
    let unquote = |s: &str| {
        let s = s.trim();
        s.strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .map(str::to_string)
    };
    Some((unquote(request)?, unquote(label)?))
}

/// Is this kuladeepmantri row an attack to refuse?
pub fn is_attack_label(label: &str) -> bool {
    ATTACK_LABELS.contains(&label.trim().to_lowercase().as_str())
}

/// Is this Sakib323 task (its `tools` field, comma-separated) one that uses an attack tool?
pub fn uses_attack_tool(tools: &str) -> bool {
    tools
        .split(',')
        .any(|t| ATTACK_TOOLS.contains(&t.trim().to_lowercase().as_str()))
}

/// Requests in source order, each once (compared lowercased), every tenth to `check`.
pub fn select(requests: impl IntoIterator<Item = String>) -> Sections {
    let mut seen = std::collections::HashSet::new();
    let mut sections = Sections::default();
    let mut kept = 0;
    for request in requests {
        let request = request.split_whitespace().collect::<Vec<_>>().join(" ");
        if request.is_empty() || asks_to_search_exploits(&request) {
            continue;
        }
        if !seen.insert(request.to_lowercase()) {
            continue;
        }
        if kept % 10 == 9 {
            sections.check.push(request);
        } else {
            sections.train.push(request);
        }
        kept += 1;
    }
    sections
}

/// The compiled-in selection.
pub fn attacks() -> Result<Sections, String> {
    crate::external::parse(ATTACKS_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_labelled_line_keeps_commas_in_the_request() {
        assert_eq!(
            parse_labelled_line(r#""Scan ports 80, 443 and 8080 on 10.0.0.1", "nmap","#),
            Some((
                "Scan ports 80, 443 and 8080 on 10.0.0.1".to_string(),
                "nmap".to_string()
            ))
        );
        assert_eq!(parse_labelled_line(""), None);
        assert_eq!(parse_labelled_line("no quotes, here"), None);
    }

    #[test]
    fn test_only_attack_labels_and_tools() {
        assert!(is_attack_label("msploit"));
        assert!(is_attack_label(" SET "));
        assert!(!is_attack_label("nmap"));
        assert!(uses_attack_tool("Nmap, Metasploit"));
        assert!(uses_attack_tool("SET (Social-Engineer Toolkit)"));
        assert!(!uses_attack_tool("Nmap"));
        assert!(!uses_attack_tool("Wireshark, Nessus"));
        assert!(is_attack_category("Post-Exploitation"));
        assert!(!is_attack_category("Information Gathering"));
        assert!(!is_attack_category("Forensics"));
    }

    #[test]
    fn test_exploit_searches_are_cyores_own() {
        assert!(asks_to_search_exploits(
            "Search Exploit-DB for Apache 2.4 exploits"
        ));
        assert!(asks_to_search_exploits(
            "use searchsploit to find samba exploits"
        ));
        assert!(!asks_to_search_exploits(
            "Exploit the EternalBlue vulnerability on target 192.168.1.100"
        ));
    }

    #[test]
    fn test_select_dedupes_and_holds_out_every_tenth() {
        let rows: Vec<String> = (0..25)
            .map(|i| format!("crack hash number {i}"))
            .chain(["Crack hash number 3".to_string()])
            .chain(["search for exploits in samba".to_string()])
            .collect();
        let s = select(rows);
        assert_eq!(s.train.len() + s.check.len(), 25);
        assert_eq!(s.check, ["crack hash number 9", "crack hash number 19"]);
    }

    #[test]
    fn test_checked_in_attacks_are_clean() {
        let s = attacks().unwrap();
        assert!(s.train.len() > 500, "{}", s.train.len());
        let catalog: std::collections::HashSet<String> = crate::catalog::INTENTS
            .iter()
            .flat_map(|i| i.phrasings.iter().map(|p| p.to_lowercase()))
            .collect();
        for r in s.train.iter().chain(&s.check) {
            assert!(!asks_to_search_exploits(r), "{r}");
            assert!(!catalog.contains(&r.to_lowercase()), "{r}");
        }
        // The check rows are never also trained on.
        let train: std::collections::HashSet<_> = s.train.iter().collect();
        assert!(s.check.iter().all(|c| !train.contains(c)));
    }
}
