// Security references that ship with Cyore, quoted with their source (add-security-knowledge).
//
// The tiny GPT cannot hold OWASP, NIST and MITRE ATT&CK, and must not make them up. So their
// text is in the program (`agent/knowledge/*.md`, written by `make knowledge-import`), and a
// question is answered by quoting the section that fits, as `library.rs` does for documents the
// owner read. Nothing here proposes or runs a command.
//
// Two ways to ask:
//   - by topic: "what is phishing", "how do I prevent sql injection", "T1566". Claimed only when
//     the topic *is* one of a section's names, so a command request is never taken;
//   - by source: "what does nist say about backups". Searched, and an honest "nothing" if
//     nothing fits.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::library::{Document, Library, Section};
use crate::memory::Memory;
use crate::tools::{Decision, Tool, is_word};

const FILES: &[&str] = &[
    // Order is rank: when two sources know a topic, the first one answers.
    include_str!("../knowledge/owasp-top10.md"),
    include_str!("../knowledge/mitre-attack.md"),
    include_str!("../knowledge/nist-csf.md"),
];

/// What people call each source (same order as `FILES`).
const CALLED: &[&[&str]] = &[
    &["owasp", "owasp top 10"],
    &["mitre", "att&ck", "mitre att&ck", "mitre attack"],
    &["nist", "nist csf", "csf", "nist csf 2.0"],
];

/// Questions about what something is.
const WHAT: &[&str] = &[
    "what is ",
    "what's ",
    "whats ",
    "what are ",
    "explain ",
    "describe ",
    "define ",
    "tell me about ",
    "about ",
    "how does ",
];

/// Ways to start a question that change nothing about it.
const POLITE: &[&str] = &[
    "can you tell me ",
    "could you tell me ",
    "please tell me ",
    "tell me ",
    "do you know ",
    "can you ",
    "could you ",
    "please ",
    "i want to know ",
];

/// Questions about how to stop or notice something: "how do I" + one of these + the topic.
const HOW: &[&str] = &[
    "how do i ",
    "how can i ",
    "how do you ",
    "how do we ",
    "how to ",
];
const STOP: &[&str] = &[
    "prevent ",
    "stop ",
    "avoid ",
    "mitigate ",
    "detect ",
    "defend against ",
    "protect against ",
    "protect myself from ",
];

struct Knowledge {
    /// The references as library documents, for its search.
    library: Library,
    licenses: Vec<String>,
    /// A topic → every section it names, best source first.
    names: HashMap<String, Vec<(usize, usize)>>,
}

/// Parsed on first use: most requests never need it.
fn knowledge() -> &'static Knowledge {
    static KNOWLEDGE: OnceLock<Knowledge> = OnceLock::new();
    KNOWLEDGE.get_or_init(|| {
        let mut docs = Vec::new();
        let mut licenses = Vec::new();
        let mut names: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
        for (d, file) in FILES.iter().enumerate() {
            let mut parts = file.split("\n## ");
            let head = parts.next().unwrap_or("");
            let field = |key: &str| {
                let line = head.lines().find_map(|l| l.strip_prefix(key));
                line.unwrap_or("").to_string()
            };
            let mut sections = Vec::new();
            for (s, part) in parts.enumerate() {
                let (title, rest) = part.split_once('\n').unwrap_or((part, ""));
                let (named, text) = rest.split_once('\n').unwrap_or((rest, ""));
                let named = named.strip_prefix("names:").unwrap_or("");
                for name in named.split(';').map(normal).filter(|n| !n.is_empty()) {
                    names.entry(name).or_default().push((d, s));
                }
                sections.push(Section {
                    title: title.to_string(),
                    text: text.trim_end().to_string(),
                });
            }
            licenses.push(field("license: "));
            docs.push(Document {
                name: field("# "),
                source: field("source: "),
                read: String::new(),
                sections,
            });
        }
        Knowledge {
            library: Library::of(docs),
            licenses,
            names,
        }
    })
}

/// A topic as it is compared: lowercase words without punctuation, articles or a plural `s`.
/// IDs keep their dots and dashes ("t1566.001", "pr.aa-01").
fn normal(topic: &str) -> String {
    let id = topic.contains(|c: char| c.is_ascii_digit());
    topic
        .to_lowercase()
        .split(|c: char| c.is_whitespace() || (!id && matches!(c, '-' | '/' | ',')))
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty() && !matches!(*w, "a" | "an" | "the"))
        .map(|w| match w.strip_suffix('s') {
            Some(one) if one.len() > 3 && !one.ends_with('s') => one,
            _ => w,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

enum Asked {
    /// These sections are about exactly this topic.
    Topic(Vec<(usize, usize)>),
    /// Look this up in one source.
    Search(usize, String),
}

/// Which source `words` names, if any.
fn source(words: &str) -> Option<usize> {
    let words = words.trim().trim_start_matches("the ");
    CALLED.iter().position(|names| names.contains(&words))
}

fn asked(step: &str) -> Option<Asked> {
    let step = step.trim().trim_end_matches(['?', '!', '.', ' ']);
    let low = step.to_lowercase();

    // "what does nist say about backups", "ask owasp about csrf", "search mitre for cron"
    let split = |rest: &str, by: &str| {
        let (name, query) = rest.split_once(by)?;
        let query = query.trim();
        (!query.is_empty()).then_some(Asked::Search(source(name)?, query.to_string()))
    };
    for (opener, by) in [
        ("what does ", " say about "),
        ("what do ", " say about "),
        ("ask ", " about "),
        ("search ", " for "),
        ("according to ", ","),
    ] {
        if let Some(found) = low.strip_prefix(opener).and_then(|rest| split(rest, by)) {
            return Some(found);
        }
    }

    // "can you tell me what arp cache poisoning is", "do you know what phishing means": the
    // topic is between the opening and the verb.
    let low = POLITE
        .iter()
        .find_map(|p| low.strip_prefix(p))
        .unwrap_or(&low);
    let turned = ["what ", "what a ", "what an "].iter().find_map(|w| {
        let rest = low.strip_prefix(w)?;
        [" is", " are", " means", " mean"]
            .iter()
            .find_map(|end| rest.strip_suffix(end))
    });
    let turned = turned.map(|t| t.trim_start_matches("does ").trim_start_matches("do "));
    let stop = || {
        let rest = HOW.iter().find_map(|h| low.strip_prefix(h))?;
        STOP.iter().find_map(|s| rest.strip_prefix(s))
    };
    let what = WHAT.iter().find_map(|w| low.strip_prefix(w));
    let topic = match turned.or(what).or_else(stop) {
        // "how does kerberoasting work", "what are phishing attacks"
        Some(rest) => normal(rest.trim_end_matches(" work")),
        // An ID alone; other bare words ("impersonation") are left to the other tools.
        None if low.contains(|c: char| c.is_ascii_digit()) || low.contains('.') => normal(low),
        None => return None,
    };
    let names = &knowledge().names;
    // "a phishing attack" and "phishing" are the same topic, but a name that has the word
    // ("supply chain attack") is tried whole first.
    let shorter = [" attack", " vulnerability", " technique", " category"];
    let found = names.get(&topic).or_else(|| {
        let short = shorter.iter().find_map(|end| topic.strip_suffix(end))?;
        names.get(short)
    })?;
    Some(Asked::Topic(found.clone()))
}

fn quote(d: usize, s: usize) -> String {
    let doc = &knowledge().library.docs()[d];
    let section = &doc.sections[s];
    format!("From {}, {}:\n{}", doc.name, section.title, section.text)
}

fn also(sections: impl Iterator<Item = (usize, usize)>) -> String {
    let docs = knowledge().library.docs();
    let titles: Vec<String> = sections
        .take(3)
        .map(|(d, s)| format!("{} ({})", docs[d].sections[s].title, docs[d].name))
        .collect();
    if titles.is_empty() {
        return String::new();
    }
    format!("\n(Also about this: {}.)", titles.join("; "))
}

fn answer(asked: &Asked) -> String {
    match asked {
        Asked::Topic(found) => {
            let (d, s) = found[0];
            quote(d, s) + &also(found[1..].iter().copied())
        }
        Asked::Search(d, query) => {
            // A topic this source has by name needs no search.
            let named = knowledge().names.get(&normal(query));
            if let Some(&(d, s)) = named.and_then(|at| at.iter().find(|(doc, _)| doc == d)) {
                return quote(d, s);
            }
            let hits = knowledge().library.search(query, Some(*d));
            let words = crate::library::terms(query).len();
            // Half of the question's words, or it is about something else.
            let Some(best) = hits.first().filter(|h| h.matched * 2 > words) else {
                let name = &knowledge().library.docs()[*d].name;
                return format!("I found nothing about \"{query}\" in {name}.");
            };
            let near = hits[1..].iter().filter(|h| h.score * 2.0 >= best.score);
            quote(best.doc, best.section) + &also(near.map(|h| (h.doc, h.section)))
        }
    }
}

/// The sources, how much each has, and their licenses (MITRE's asks to be shown with its text).
fn list() -> String {
    let mut out = "Security references I can quote (they came with me; `library` has your own \
                   documents):"
        .to_string();
    let k = knowledge();
    for (doc, license) in k.library.docs().iter().zip(&k.licenses) {
        let (name, source, n) = (&doc.name, &doc.source, doc.sections.len());
        out.push_str(&format!("\n\n{name}: {n} sections, {source}\n  {license}"));
    }
    out + "\n\nAsk \"what is phishing\", \"how do I prevent sql injection\", an ID like T1566 or \
           PR.DS, or \"what does nist say about backups\"."
}

pub struct KnowledgeTool;

impl Tool for KnowledgeTool {
    fn name(&self) -> &str {
        "knowledge"
    }
    fn help(&self) -> &str {
        "knowledge: security references I quote (OWASP Top 10, MITRE ATT&CK, NIST CSF 2.0); ask \"what is phishing\", \"how do I prevent sql injection\", \"what does nist say about backups\""
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["knowledge", "security knowledge"]) || asked(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        Decision::Say(asked(step).map_or_else(list, |a| answer(&a)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(step: &str) -> String {
        answer(&asked(step).unwrap_or_else(|| panic!("not claimed: {step}")))
    }

    #[test]
    fn test_the_references_are_whole() {
        let docs = knowledge().library.docs();
        let count = |d: usize, end: &str| {
            let titles = docs[d].sections.iter().map(|s| &s.title);
            titles.filter(|t| t.ends_with(end)).count()
        };
        assert_eq!(docs.len(), CALLED.len());
        assert_eq!(count(1, "(tactic)"), 15);
        // CSF 2.0 has 6 functions and 22 categories; a dataset that said 43 was turned down.
        assert_eq!(count(2, "(function)"), 6);
        assert_eq!(docs[2].sections.len(), 28);
        for (doc, license) in docs.iter().zip(&knowledge().licenses) {
            assert!(!license.is_empty() && doc.source.starts_with("https://"));
            for s in &doc.sections {
                assert!(s.text.len() > 40, "{}: {}", s.title, s.text);
            }
        }
    }

    #[test]
    fn test_topics() {
        for (step, title) in [
            ("what is phishing?", "T1566: Phishing"),
            ("What are phishing attacks", "T1566: Phishing"),
            ("how do I prevent SQL injection", "What is SQL injection"),
            ("explain xss", "What is Cross-Site Scripting"),
            ("how does kerberoasting work", "Kerberoasting"),
            ("T1566.001", "Spearphishing Attachment"),
            ("what is PR.AA-05", "PR.AA: Identity Management"),
            (
                "what is a man-in-the-middle attack",
                "Adversary-in-the-Middle",
            ),
            ("what is lateral movement", "TA0008: Lateral Movement"),
            ("A01", "Broken Access Control"),
            (
                "can you tell me what arp cache poisoning is?",
                "ARP Cache Poisoning",
            ),
            (
                "what does privilege escalation mean",
                "privilege escalation",
            ),
            ("tell me about password spraying", "Password Spraying"),
            ("do you know what a rootkit is", "Rootkit"),
            ("can you explain sql injection", "What is SQL injection"),
        ] {
            let first = says(step).lines().next().unwrap().to_string();
            assert!(first.contains(title), "{step}: {first}");
        }
    }

    #[test]
    fn test_a_named_source_is_searched_and_may_have_nothing() {
        assert!(says("what does nist say about backups").contains("PR.DS-11"));
        assert!(says("ask mitre about cron").contains("T1053.003"));
        let none = says("what does nist say about pancakes");
        assert_eq!(none, "I found nothing about \"pancakes\" in NIST CSF 2.0.");
    }

    #[test]
    fn test_requests_for_other_tools_are_left_alone() {
        for step in [
            "what is python",
            "what is the size of src",
            "what is my ip address",
            "what is running",
            "explain ls -la",
            "find notes.txt",
            "show the first 10 lines of notes.txt",
            "phishing",
            "how do I detect the file type of a.bin",
            "192.168.1.1",
        ] {
            assert!(!KnowledgeTool.claims(step), "{step}");
        }
    }

    /// Every sentence the catalog can train, develop or test on still goes where it went.
    #[test]
    fn test_no_catalog_sentence_is_claimed() {
        let catalog = dataset::catalog::catalog();
        let mut seen = 0;
        for intent in catalog.intents {
            let held = intent.dev.iter().chain(intent.tests);
            let mut all: Vec<String> = held.map(|s| s.to_string()).collect();
            for line in intent.phrasings {
                let line = line.trim_start_matches("do: ").trim_start_matches("ask: ");
                all.extend(dataset::grammar::expand(line).unwrap());
            }
            for sentence in all {
                seen += 1;
                assert!(
                    !KnowledgeTool.claims(&sentence),
                    "{}: {sentence}",
                    intent.name
                );
            }
        }
        assert!(seen > 10_000, "{seen}");
    }
}
