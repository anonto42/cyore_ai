// Write agent/knowledge/*.md, the security references Cyore quotes (add-security-knowledge).
//
//   make knowledge-import    (reads data/external/knowledge/, git-ignored)
//
// Each file is `# name`, `source:`, `license:`, then sections: `## title`, a `names:` line (the
// topics the section answers to, `; ` between them) and its text. agent/src/knowledge.rs reads
// them. Downloads:
//   enterprise-attack.json  github.com/mitre-attack/attack-stix-data (enterprise-attack/)
//   nist-csf-2.0.xlsx       csrc.nist.gov CSF 2.0 Reference Tool export; an .xlsx is a zip:
//                           `unzip -p … xl/sharedStrings.xml > nist-strings.xml` and
//                           `… xl/worksheets/sheet2.xml > nist-sheet.xml`
//   owasp-top10.json, owasp-qa.json   AYI-NEDJIMI/owasp-top10-en (data/vulnerabilities.json,
//                           data/qa_dataset.json) at 3bb7eeb327c08fcb40a78320d62b04631e3e4ba9

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::process::ExitCode;

use serde_json::Value;

const IN: &str = "data/external/knowledge";
const OUT: &str = "agent/knowledge";

/// One-word ATT&CK names that are really the topic when asked about. The others are programs or
/// everyday words ("Python", "Cron", "Tool"): "what is python" is not a question about attacks.
const ONE_WORD_TOPICS: &[&str] = &[
    "adversary-in-the-middle",
    "bootkit",
    "dcsync",
    "defacement",
    "impersonation",
    "kerberoasting",
    "keylogging",
    "malvertising",
    "masquerading",
    "phishing",
    "rootkit",
    "steganography",
    "timestomp",
];

/// Other everyday names of a topic: (name in the source, what people also call it).
const ALSO: &[(&str, &str)] = &[
    ("sql injection", "sqli"),
    ("cross-site scripting", "xss"),
    ("server-side request forgery", "ssrf"),
    ("xml injection", "xxe"),
    ("adversary-in-the-middle", "man in the middle"),
    ("data encrypted for impact", "ransomware"),
    ("spearphishing attachment", "spearphishing"),
    ("keylogging", "keylogger"),
];

struct Section {
    title: String,
    names: Vec<String>,
    text: String,
}

fn read(file: &str) -> Result<String, String> {
    let path = format!("{IN}/{file}");
    fs::read_to_string(&path).map_err(|e| format!("{path}: {e} (see the top of this program)"))
}

fn json(file: &str) -> Result<Value, String> {
    serde_json::from_str(&read(file)?).map_err(|e| format!("{file}: {e}"))
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}

fn list(v: &Value, key: &str) -> Vec<String> {
    let items = v[key].as_array().into_iter().flatten();
    items.filter_map(|i| i.as_str().map(String::from)).collect()
}

/// Drop everything between `open` and `close`, both included.
fn without(text: &str, open: &str, close: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(open) {
        out.push_str(before);
        match after.split_once(close) {
            Some((_, after)) => rest = after,
            None => return out,
        }
    }
    out + rest
}

/// ATT&CK's Markdown as plain text: `[Phishing](url)` → `Phishing`, no citations or tags.
fn plain(markdown: &str) -> String {
    let mut out = without(markdown, "(Citation:", ")").replace("](", "]\u{0}");
    out = without(&out, "\u{0}", ")");
    for tag in ["[", "]", "<code>", "</code>", "`"] {
        out = out.replace(tag, "");
    }
    for (entity, c) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&lbrace;", "{"),
        ("&rbrace;", "}"),
    ] {
        out = out.replace(entity, c);
    }
    let lines = out
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>());
    let lines = lines.map(|w| tidy(&w.join(" ")));
    lines
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The space a removed citation left before its full stop or comma, dropped ("(ex: .scr" stays).
fn tidy(line: &str) -> String {
    let line = line.replace(" . ", ". ").replace(" , ", ", ");
    match line.strip_suffix(" .") {
        Some(start) => format!("{start}."),
        None => line,
    }
}

/// The first sentence, so a list of advice stays short.
fn first_sentence(text: &str) -> &str {
    let line = text.lines().next().unwrap_or("");
    // Not at "e.g. " or "ex. ": a sentence ends before a capital letter.
    let end = line.match_indices(". ").find(|(i, _)| {
        line[i + 2..].starts_with(|c: char| c.is_uppercase()) && !line[..*i].ends_with("e.g")
    });
    end.map_or(line, |(i, _)| &line[..=i])
}

/// Whole paragraphs from the start while they fit in about `max` bytes; always the first.
fn opening(text: &str, max: usize) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if !out.is_empty() && out.len() + line.len() > max {
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim_end().to_string()
}

fn with_also(mut names: Vec<String>) -> Vec<String> {
    for name in &mut names {
        *name = name.to_lowercase();
    }
    let known = names.clone();
    let also = ALSO
        .iter()
        .filter(|(name, _)| known.iter().any(|n| n == name));
    let also: Vec<String> = also.map(|(_, other)| other.to_string()).collect();
    for other in also {
        if !names.contains(&other) {
            names.push(other);
        }
    }
    names
}

/// Tactics and techniques, each with how to detect and prevent it.
fn attack() -> Result<(String, Vec<Section>), String> {
    let data = json("enterprise-attack.json")?;
    let objects = data["objects"].as_array().ok_or("no objects")?;
    let live = |o: &&Value| o["revoked"] != true && o["x_mitre_deprecated"] != true;
    let by_id: HashMap<&str, &Value> = objects.iter().map(|o| (text(o, "id"), o)).collect();
    // (relationship, target) → the relationships, in file order.
    let mut related: HashMap<(&str, &str), Vec<&Value>> = HashMap::new();
    for r in objects.iter().filter(live) {
        if r["type"] == "relationship" {
            let key = (text(r, "relationship_type"), text(r, "target_ref"));
            related.entry(key).or_default().push(r);
        }
    }
    let number = |o: &Value| text(&o["external_references"][0], "external_id").to_string();
    let link = |o: &Value| text(&o["external_references"][0], "url").to_string();
    let mut sections = BTreeMap::new();
    let mut parents = HashMap::new();
    for t in objects.iter().filter(live) {
        if t["type"] == "attack-pattern" {
            parents.insert(number(t), text(t, "name"));
        }
    }
    for t in objects.iter().filter(live) {
        let (id, name) = (number(t), text(t, "name"));
        if t["type"] == "x-mitre-tactic" {
            let body = format!("{}\nRead more: {}", plain(text(t, "description")), link(t));
            // Single words ("Execution", "Impact") need "tactic" to be a question about ATT&CK.
            let mut names = vec![id.clone(), format!("{name} tactic")];
            if name.contains(' ') {
                names.push(name.to_string());
            }
            let title = format!("{id}: {name} (tactic)");
            sections.insert(
                id,
                Section {
                    title,
                    names: with_also(names),
                    text: body,
                },
            );
            continue;
        }
        if t["type"] != "attack-pattern" {
            continue;
        }
        let phases = t["kill_chain_phases"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let tactics: Vec<String> = phases
            .iter()
            .map(|p| text(p, "phase_name").replace('-', " "))
            .collect();
        let mut body = format!("Tactic: {}\n", tactics.join(", "));
        body.push_str(&opening(&plain(text(t, "description")), 900));
        let key = text(t, "id");
        // How to notice it: the note for Linux if there is one, else the first.
        let analytics: Vec<&Value> = related
            .get(&("detects", key))
            .into_iter()
            .flatten()
            .filter_map(|r| by_id.get(text(r, "source_ref")))
            .flat_map(|s| s["x_mitre_analytic_refs"].as_array().into_iter().flatten())
            .filter_map(|a| by_id.get(a.as_str()?).copied())
            .collect();
        let linux = |a: &&&Value| list(a, "x_mitre_platforms").iter().any(|p| p == "Linux");
        if let Some(a) = analytics.iter().find(linux).or(analytics.first()) {
            let note = plain(text(a, "description"));
            body.push_str(&format!("\nDetect: {}", first_sentence(&note)));
        }
        let mitigations = related.get(&("mitigates", key)).into_iter().flatten();
        for (i, r) in mitigations.take(4).enumerate() {
            let how = plain(text(r, "description"));
            let Some(m) = by_id.get(text(r, "source_ref")) else {
                continue;
            };
            body.push_str(if i == 0 { "\nPrevent:" } else { "" });
            body.push_str(&format!(
                "\n- {}: {}",
                text(m, "name"),
                first_sentence(&how)
            ));
        }
        body.push_str(&format!("\nRead more: {}", link(t)));

        let mut names = vec![id.clone()];
        // Preparing an attack: these are named after ordinary things ("Domains", "DNS Server").
        let preparing = tactics
            .iter()
            .any(|t| t == "resource development" || t == "reconnaissance");
        let one_word = !name.contains(' ');
        if !preparing && (!one_word || ONE_WORD_TOPICS.contains(&name.to_lowercase().as_str())) {
            names.push(name.to_string());
        }
        let parent = id.split_once('.').and_then(|(p, _)| parents.get(p));
        let title = match parent {
            Some(parent) => format!("{id}: {parent}: {name}"),
            None => format!("{id}: {name}"),
        };
        sections.insert(
            id,
            Section {
                title,
                names: with_also(names),
                text: body,
            },
        );
    }
    let version = objects
        .iter()
        .find(|o| o["type"] == "x-mitre-collection")
        .map_or("", |c| text(c, "x_mitre_version"));
    let head = format!(
        "# MITRE ATT&CK {version}\n\
         source: https://attack.mitre.org\n\
         license: © 2026 The MITRE Corporation. This work is reproduced and distributed with the \
         permission of The MITRE Corporation. MITRE grants a non-exclusive, royalty-free license to \
         use ATT&CK for research, development, and commercial purposes; it is provided \"as is\", \
         without warranty (full text: agent/knowledge/LICENSE-mitre-attack in the source).\n"
    );
    Ok((head, sections.into_values().collect()))
}

/// The text of an XML fragment: its tags dropped, its five entities decoded.
fn xml_text(xml: &str) -> String {
    let mut out = without(xml, "<", ">");
    for (entity, c) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&apos;", "'"),
    ] {
        out = out.replace(entity, c);
    }
    out.replace("&amp;", "&").replace("\r", "")
}

/// Functions and categories of CSF 2.0, each category with its subcategories.
fn nist() -> Result<(String, Vec<Section>), String> {
    let strings = read("nist-strings.xml")?;
    let strings: Vec<String> = strings
        .split("<si>")
        .skip(1)
        .map(|s| xml_text(s.split("</si>").next().unwrap_or("")))
        .collect();
    let sheet = read("nist-sheet.xml")?;
    let mut sections: Vec<Section> = Vec::new();
    let mut function = String::new();
    for cell in sheet.split("<c r=\"").skip(1) {
        let column = &cell[..1];
        let value = cell
            .split_once("<v>")
            .and_then(|(_, v)| v.split_once("</v>"));
        // A cell without a value ends before the next one starts, so it has no <v> here.
        let Some((index, _)) = value.filter(|_| cell.contains("t=\"s\"")) else {
            continue;
        };
        let cell = index.parse::<usize>().ok().and_then(|i| strings.get(i));
        let cell = cell.ok_or("a cell names a missing string")?.trim();
        // The header row ("Subcategory") has no colon; 1.1's retired items say where they went.
        if cell.contains("[Withdrawn") || !cell.contains(": ") {
            continue;
        }
        let one_line = cell.split_whitespace().collect::<Vec<_>>().join(" ");
        match column {
            // "GOVERN (GV): The organization's …" and "Organizational Context (GV.OC): …"
            "A" | "B" => {
                let Some((head, body)) = one_line.split_once("): ") else {
                    continue;
                };
                let (name, id) = head.rsplit_once(" (").ok_or(format!("no ID: {head}"))?;
                let mut names = vec![id.to_string()];
                let title = if column == "A" {
                    let lower = name.to_lowercase();
                    function = lower[..1].to_uppercase() + &lower[1..];
                    names.push(format!("{name} function"));
                    format!("{id}: {function} (function)")
                } else {
                    // One word alone ("Oversight") is too common to be asked about by itself.
                    if name.contains(' ') {
                        names.push(name.to_string());
                    }
                    format!("{id}: {name} ({function})")
                };
                let (names, text) = (with_also(names), body.to_string());
                sections.push(Section { title, names, text });
            }
            "C" => {
                let section = sections
                    .last_mut()
                    .ok_or("a subcategory before any category")?;
                let id = one_line.split(':').next().unwrap_or("").to_lowercase();
                section.names.push(id);
                section.text.push_str(&format!("\n- {one_line}"));
            }
            _ => {}
        }
    }
    let head = "# NIST CSF 2.0\n\
        source: https://www.nist.gov/cyberframework\n\
        license: NIST Cybersecurity Framework 2.0 Core, from NIST's CSF 2.0 Reference Tool; a work \
        of the U.S. government, not subject to copyright in the United States.\n";
    Ok((head.to_string(), sections))
}

/// The topic of "What is SQL injection and how does it work?": "SQL injection", and what is in
/// brackets after it. `None` for questions that are not about what something is.
fn topic(question: &str) -> Vec<String> {
    let q = question.trim_end_matches('?');
    let Some(rest) = ["What is ", "What are "]
        .iter()
        .find_map(|p| q.strip_prefix(p))
    else {
        return Vec::new();
    };
    let rest = ["a ", "an ", "the "]
        .iter()
        .find_map(|a| rest.strip_prefix(a))
        .unwrap_or(rest);
    // Topics whose first words alone would answer another question ("salt", "vulnerable").
    match rest {
        r if r.starts_with("salt ") => return vec!["password salt".to_string()],
        r if r.starts_with("vulnerable ") => return Vec::new(),
        r if r.starts_with("TLS/SSL") => return vec!["TLS".to_string(), "SSL".to_string()],
        _ => {}
    }
    let aspects = [
        "importance of",
        "difference between",
        "role of",
        "best ",
        "risks",
        "security risks",
    ];
    if aspects.iter().any(|a| rest.starts_with(a)) || rest.contains(" from a ") {
        return Vec::new();
    }
    let rest = rest.split(" and ").next().unwrap_or(rest);
    let mut names = Vec::new();
    if let Some((name, short)) = rest.split_once(" (") {
        names.push(short.split(')').next().unwrap_or("").to_string());
        names.push(name.to_string());
    } else {
        names.push(rest.to_string());
    }
    names
}

fn owasp() -> Result<(String, Vec<Section>), String> {
    let mut sections = Vec::new();
    for v in json("owasp-top10.json")?.as_array().ok_or("not a list")? {
        let (id, name) = (text(v, "id"), text(v, "name"));
        let id = format!("A{}", id.trim_start_matches("OWASP-"));
        let mut names = vec![id.clone(), format!("{id}:2021")];
        match name.split_once(" (") {
            Some((name, short)) => {
                names.extend([name.to_string(), short.trim_end_matches(')').to_string()])
            }
            // "Injection" alone says too little.
            None if name.contains(' ') => names.push(name.to_string()),
            None => names.push(format!("{name} vulnerability")),
        }
        let body = format!(
            "{}\nExamples: {}.\nDetect: {}\nPrevent: {}",
            text(v, "description"),
            list(v, "examples").join("; "),
            text(v, "detection"),
            text(v, "mitigation")
        );
        let title = format!("{id}:2021: {name}");
        sections.push(Section {
            title,
            names: with_also(names),
            text: body,
        });
    }
    for q in json("owasp-qa.json")?.as_array().ok_or("not a list")? {
        let title = text(q, "question").to_string();
        let names = with_also(topic(&title));
        sections.push(Section {
            title,
            names,
            text: text(q, "answer").to_string(),
        });
    }
    let head = "# OWASP Top 10 (2021)\n\
        source: https://huggingface.co/datasets/AYI-NEDJIMI/owasp-top10-en\n\
        license: Apache-2.0, AYI-NEDJIMI. Written about the OWASP Top 10; not an OWASP publication.\n";
    Ok((head.to_string(), sections))
}

fn run() -> Result<(), String> {
    let files = [
        ("mitre-attack", attack()?),
        ("nist-csf", nist()?),
        ("owasp-top10", owasp()?),
    ];
    for (file, (head, sections)) in files {
        let mut out = head;
        for s in &sections {
            let names = s.names.join("; ");
            // A line of text never starts like a heading, so it is never read back as one.
            let body = s.text.replace("\n## ", "\n ## ");
            out.push_str(&format!("\n## {}\nnames: {names}\n{body}\n", s.title));
        }
        let path = format!("{OUT}/{file}.md");
        fs::write(&path, &out).map_err(|e| format!("{path}: {e}"))?;
        println!(
            "{path}: {} sections, {} KB",
            sections.len(),
            out.len() / 1024
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
