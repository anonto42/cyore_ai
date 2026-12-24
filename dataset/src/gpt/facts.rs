// Short security facts for the GPT (add-security-knowledge), from the same reference files the
// agent quotes (agent/knowledge/*.md): "what is phishing" → its first sentences.
//
// The model is far too small to hold the references, so it only sees one short answer per topic.
// The agent still quotes the full text first (agent/src/knowledge.rs); this is for questions
// worded in a way the lookup does not recognise.

/// How a topic is asked about in training.
pub const QUESTIONS: &[&str] = &["what is {name}", "explain {name}", "tell me about {name}"];
/// An answer is whole sentences up to about this many bytes (always the first).
const MAX_ANSWER: usize = 240;

/// (topic, answer) for every section with a topic name; IDs alone ("t1566") teach nothing.
pub fn facts(file: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for section in file.split("\n## ").skip(1) {
        let mut lines = section.lines().skip(1);
        let names = lines.next().and_then(|l| l.strip_prefix("names:"));
        // ATT&CK sections start with a "Tactic:" line; the description is the next one.
        let text = lines.find(|l| !l.starts_with("Tactic:")).unwrap_or("");
        let answer = opening(text);
        for name in names.unwrap_or("").split(';').map(str::trim) {
            let id = name.contains(|c: char| c.is_ascii_digit()) || name.contains('.');
            let known = out.iter().any(|(n, _)| n == name);
            if name.len() > 2 && !id && !known && !answer.is_empty() {
                out.push((name.to_string(), answer.clone()));
            }
        }
    }
    out
}

/// (question, answer) about noticing and stopping each topic, from the `Detect:` and `Prevent:`
/// parts of its section. MITRE lists its advice line by line; what fits is joined.
pub fn detect_and_prevent(file: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut known = std::collections::HashSet::new();
    for section in file.split("\n## ").skip(1) {
        let names = section.lines().find_map(|l| l.strip_prefix("names:"));
        let detect = section.lines().find_map(|l| l.strip_prefix("Detect: "));
        let detect = opening(detect.unwrap_or(""));
        let mut prevent = String::new();
        if let Some((_, advice)) = section.split_once("\nPrevent:") {
            let lines = advice.lines().filter(|l| !l.starts_with("Read more:"));
            for line in lines.map(|l| l.trim_start_matches("- ").trim()) {
                // The mitigation's name is a label ("User Training: Users can be …").
                let line = line.split_once(": ").map_or(line, |(_, how)| how);
                if !prevent.is_empty() && prevent.len() + line.len() > MAX_ANSWER {
                    continue;
                }
                prevent = format!("{prevent} {}", opening(line)).trim().to_string();
            }
        }
        for name in names.unwrap_or("").split(';').map(str::trim) {
            let id = name.contains(|c: char| c.is_ascii_digit()) || name.contains('.');
            if name.len() <= 2 || id || !known.insert(name.to_string()) {
                continue;
            }
            for (answer, questions) in [
                (&detect, ["how do i detect {name}", "how can i spot {name}"]),
                (
                    &prevent,
                    [
                        "how do i prevent {name}",
                        "how can i protect against {name}",
                    ],
                ),
            ] {
                if !answer.is_empty() {
                    out.extend(questions.map(|q| (q.replace("{name}", name), answer.clone())));
                }
            }
        }
    }
    out
}

fn opening(text: &str) -> String {
    let mut end = 0;
    for (i, _) in text.match_indices(". ") {
        let new_sentence = text[i + 2..].starts_with(|c: char| c.is_uppercase());
        if !new_sentence || text[..i].ends_with("e.g") {
            continue;
        }
        if end > 0 && i > MAX_ANSWER {
            break;
        }
        end = i + 1;
    }
    let whole = end == 0 || text.len() <= MAX_ANSWER;
    if whole { text } else { &text[..end] }.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_facts_are_short_and_named() {
        let long = "Second sentence here. ".repeat(30);
        let file = format!(
            "# X\nsource: s\n\n## T1: Phishing\nnames: t1; phishing\nTactic: initial access\n\
             Fake messages. {long}\nDetect: logs\n\n## Q\nnames: \nNo name.\n"
        );
        let facts = facts(&file);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].0, "phishing");
        assert!(facts[0].1.starts_with("Fake messages. Second"));
        assert!(facts[0].1.len() < MAX_ANSWER + 40 && facts[0].1.ends_with('.'));
    }

    #[test]
    fn test_detect_and_prevent() {
        let file = "# X\n\n## T1: Phishing\nnames: t1; phishing\nFake messages.\nDetect: Watch \
                    the mail logs.\nPrevent:\n- User Training: Teach people.\n- Audit: Look \
                    often.\nRead more: https://x\n";
        let all = detect_and_prevent(file);
        assert_eq!(all.len(), 4);
        let said = |q: &str| all.iter().find(|(a, _)| a == q).unwrap().1.clone();
        assert_eq!(said("how do i detect phishing"), "Watch the mail logs.");
        assert_eq!(
            said("how do i prevent phishing"),
            "Teach people. Look often."
        );
    }
}
