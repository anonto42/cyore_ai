// What Cyore read about a tool it learned (add-tool-cards): one card per tool, with what the
// tool is for and every option its manual describes.
//
// A learned form says how to run one command; the card says what the tool is and what each option
// means, also for options Cyore never runs (they take a value, or change something). So "what is
// ripgrep", "what does rg -i do" and "which rg option shows line numbers" are answered from the
// manual the owner had Cyore read, word for word, and never by a model.
//
// Cards are text to show. They allow nothing: what may run is decided by the learned forms
// (skills.rs) and the safety check.

use std::path::Path;

use serde_json::{Value, json};

use crate::memory::Memory;
use crate::skills::{SharedSkills, stem};
use crate::tools::{Decision, Tool};

/// One option of a tool, as its manual describes it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Flag {
    /// Its names: `-i`, `--ignore-case`.
    pub names: Vec<String>,
    /// It needs a value after it (`-g <value>`).
    pub value: bool,
    /// The first sentence of its description.
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    pub name: String,
    /// The manual's NAME line: "recursively search the current directory for lines …".
    pub purpose: String,
    /// The start of its description.
    pub about: String,
    pub flags: Vec<Flag>,
}

/// How many options an answer lists.
const SHOWN: usize = 4;

impl Flag {
    fn line(&self) -> String {
        let value = if self.value { " <value>" } else { "" };
        format!("  {}{value}: {}", self.names.join(", "), self.summary)
    }
}

impl Card {
    fn flag(&self, name: &str) -> Option<&Flag> {
        self.flags
            .iter()
            .find(|f| f.names.iter().any(|n| n == name))
    }

    /// What the tool is, for "what is ripgrep".
    pub fn describe(&self) -> String {
        let mut text = format!("{}: {}", self.name, self.purpose);
        if !self.about.is_empty() {
            text.push_str(&format!("\n{}", self.about));
        }
        let name = &self.name;
        if !self.flags.is_empty() {
            text.push_str(&format!(
                "\n(From its manual.) Ask what one of its {} options does (\"what does {name} --… do\"), or \"which {name} option …\"; `do you know {name}` shows commands I learned.",
                self.flags.len()
            ));
        }
        text
    }

    /// Each part of a command of this tool, for "explain rg -i TODO src".
    pub fn explain(&self, args: &[String]) -> String {
        let mut lines = vec![format!("{}: {}", self.name, self.purpose)];
        let mut takes_next = false;
        for arg in args {
            if std::mem::take(&mut takes_next) {
                lines.push(format!("  {arg}: the value for the option before it"));
                continue;
            }
            let name = arg.split('=').next().unwrap_or(arg);
            if let Some(flag) = self.flag(name) {
                takes_next = flag.value && !arg.contains('=');
                lines.push(flag.line());
                continue;
            }
            // Joined short options: -il = -i -l.
            let letters: Vec<Option<&Flag>> = if arg.starts_with('-') && !arg.starts_with("--") {
                arg[1..]
                    .chars()
                    .map(|c| self.flag(&format!("-{c}")))
                    .collect()
            } else {
                Vec::new()
            };
            if !letters.is_empty() && letters.iter().all(Option::is_some) {
                lines.extend(letters.iter().flatten().map(|f| f.line()));
            } else if arg.starts_with('-') {
                lines.push(format!("  {arg}: not an option I read about in its manual"));
            } else {
                lines.push(format!("  {arg}: a value (a file, folder, name or text)"));
            }
        }
        lines.join("\n")
    }

    /// The options that fit `need` ("shows line numbers"), best first. A word in an option's
    /// name counts for more than one in its description.
    fn find(&self, need: &str) -> Vec<&Flag> {
        let words = |text: &str| -> Vec<String> {
            crate::device::content_words(&text.replace('-', " "))
                .iter()
                .map(|w| stem(w))
                .collect()
        };
        let need = words(need);
        let mut scored: Vec<(usize, &Flag)> = self
            .flags
            .iter()
            .map(|flag| {
                let names = words(&flag.names.join(" "));
                let said = words(&flag.summary);
                let score = need
                    .iter()
                    .map(|w| 3 * usize::from(names.contains(w)) + usize::from(said.contains(w)))
                    .sum();
                (score, flag)
            })
            .filter(|(score, _)| *score > 0)
            .collect();
        // Stable: among equal ones, the manual's order.
        scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        let best = scored.first().map_or(0, |(score, _)| *score);
        scored
            .into_iter()
            // Far weaker matches share one common word with the question.
            .filter(|(score, _)| score * 2 >= best)
            .map(|(_, flag)| flag)
            .take(SHOWN)
            .collect()
    }

    fn to_json(&self) -> Value {
        let flags: Vec<Value> = self
            .flags
            .iter()
            .map(|f| json!({"names": f.names, "value": f.value, "summary": f.summary}))
            .collect();
        json!({"name": self.name, "purpose": self.purpose, "about": self.about, "flags": flags})
    }

    fn from_json(value: &Value) -> Option<Card> {
        let text = |v: &Value, key: &str| Some(v[key].as_str()?.to_string());
        Some(Card {
            name: text(value, "name")?,
            purpose: text(value, "purpose")?,
            about: text(value, "about")?,
            flags: value["flags"]
                .as_array()?
                .iter()
                .filter_map(|f| {
                    let names: Vec<String> = f["names"]
                        .as_array()?
                        .iter()
                        .filter_map(|n| Some(n.as_str()?.to_string()))
                        .collect();
                    (!names.is_empty()).then_some(Flag {
                        names,
                        value: f["value"].as_bool()?,
                        summary: text(f, "summary")?,
                    })
                })
                .collect(),
        })
    }
}

/// The cards in `file`; none when it is missing or damaged (learning a tool again rewrites it).
pub fn load(file: &Path) -> Vec<Card> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| Some(v.as_array()?.iter().filter_map(Card::from_json).collect()))
        .unwrap_or_default()
}

/// Write the cards (temporary file, then rename).
pub fn save(file: &Path, cards: &[Card]) -> Result<(), String> {
    let all = Value::Array(cards.iter().map(Card::to_json).collect());
    let temp = file.with_extension("tmp");
    std::fs::write(&temp, format!("{all:#}\n"))
        .and_then(|_| std::fs::rename(&temp, file))
        .map_err(|e| format!("could not save {}: {e}", file.display()))
}

/// A question about a learned tool itself.
#[derive(Debug, PartialEq)]
enum Asked {
    About,
    /// The parts of a command after the tool's name.
    Explain(Vec<String>),
    /// Which option does this.
    Find(String),
    Options,
}

/// The tool (one `has_card` knows) and what `step` asks about it.
fn asked(step: &str, has_card: impl Fn(&str) -> bool) -> Option<(String, Asked)> {
    let words: Vec<String> = step
        .split_whitespace()
        .map(|w| {
            w.trim_matches('`')
                .trim_end_matches(['?', '!', ',', '.'])
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let at = lower.iter().position(|w| has_card(w))?;
    let tool = lower[at].clone();
    let first = lower[0].as_str();
    let question = matches!(
        first,
        "what" | "what's" | "whats" | "explain" | "describe" | "which" | "how" | "tell"
    );
    let is_flag = |w: &String| w.len() > 1 && w.starts_with('-');
    // "what does rg -i do", "explain rg -c TODO src", "what is the -i option of rg".
    // ("difference between -l and -c in rg" is read as "-l vs -c in rg", research.rs.)
    let compared = is_flag(&words[0]) && lower.iter().any(|w| w == "vs");
    if (question || compared) && words.iter().any(is_flag) {
        let after = &words[at + 1..];
        let compared = compared || lower.iter().any(|w| w == "difference");
        let mut args: Vec<String> = if after.iter().any(is_flag) && !compared {
            after.to_vec()
        } else {
            words.iter().filter(|w| is_flag(w)).cloned().collect()
        };
        if args.last().is_some_and(|w| {
            first != "explain" && matches!(w.to_ascii_lowercase().as_str(), "do" | "mean")
        }) {
            args.pop();
        }
        return Some((tool, Asked::Explain(args)));
    }
    if first == "explain" && at == 1 && words.len() > 2 {
        return Some((tool, Asked::Explain(words[2..].to_vec())));
    }
    const SMALL: &[&str] = &[
        "what", "what's", "whats", "which", "is", "are", "the", "a", "an", "of", "for", "tell",
        "me", "about", "explain", "describe", "does", "do", "how", "work", "works", "used", "tool",
        "program", "command", "can", "i", "to", "in", "with", "using", "use", "option", "options",
        "flag", "flags", "all", "show", "list", "should", "there", "my", "you",
    ];
    let need: Vec<&str> = lower
        .iter()
        .filter(|w| **w != tool && !SMALL.contains(&w.as_str()))
        .map(String::as_str)
        .collect();
    let options = lower
        .iter()
        .any(|w| matches!(w.as_str(), "option" | "options" | "flag" | "flags"));
    if options && need.is_empty() {
        return Some((tool, Asked::Options));
    }
    if options && question {
        return Some((tool, Asked::Find(need.join(" "))));
    }
    // "how do i count matches with rg".
    let how = first == "how"
        && at > 0
        && matches!(lower[at - 1].as_str(), "with" | "in" | "using" | "use");
    if how && !need.is_empty() {
        return Some((tool, Asked::Find(need.join(" "))));
    }
    (question && first != "which" && need.is_empty()).then_some((tool, Asked::About))
}

/// "what is ripgrep", "what does rg -i do", "which rg option shows line numbers": answered from
/// the card of a learned tool; runs nothing.
pub struct CardTool {
    pub skills: SharedSkills,
}

impl CardTool {
    fn answer(&self, step: &str) -> Option<String> {
        let skills = self.skills.borrow();
        let (tool, asked) = asked(step, |name| skills.card(name).is_some())?;
        let card = skills.card(&tool)?;
        Some(match asked {
            Asked::About => card.describe(),
            Asked::Explain(args) => card.explain(&args),
            Asked::Options => {
                let lines: Vec<String> = card.flags.iter().map(Flag::line).collect();
                format!(
                    "The {} options in the {tool} manual:\n{}",
                    lines.len(),
                    lines.join("\n")
                )
            }
            Asked::Find(need) => {
                let found = card.find(&need);
                if found.is_empty() {
                    return Some(format!(
                        "I found no {tool} option about \"{need}\" in its manual. `{tool} options` lists them all."
                    ));
                }
                let mut lines: Vec<String> = found.iter().map(|f| f.line()).collect();
                // The learned command that uses the best one.
                let form = skills
                    .tools()
                    .iter()
                    .filter(|t| t.name == tool)
                    .flat_map(|t| &t.forms)
                    .find(|(_, command)| {
                        command
                            .split_whitespace()
                            .any(|w| found[0].names.iter().any(|n| n == w))
                    });
                lines.push(match form {
                    Some((phrase, command)) => format!("I can run it: {phrase}  →  {command}"),
                    None => format!(
                        "I have not learned a command with {}: teach <your phrase> = {tool} {} …",
                        found[0].names[0], found[0].names[0]
                    ),
                });
                format!("From the {tool} manual:\n{}", lines.join("\n"))
            }
        })
    }
}

impl Tool for CardTool {
    fn name(&self) -> &str {
        "tool card"
    }
    fn help(&self) -> &str {
        "what does <learned tool> -x do / which <learned tool> option …: from the manual I read; runs nothing"
    }
    fn claims(&self, step: &str) -> bool {
        let skills = self.skills.borrow();
        asked(step, |name| skills.card(name).is_some()).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        Decision::Say(
            self.answer(step)
                .unwrap_or_else(|| "I have not read about that tool.".to_string()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag(names: &[&str], value: bool, summary: &str) -> Flag {
        Flag {
            names: names.iter().map(|n| n.to_string()).collect(),
            value,
            summary: summary.into(),
        }
    }

    fn card() -> Card {
        Card {
            name: "rg".into(),
            purpose: "search a folder for a pattern".into(),
            about: "ripgrep searches.".into(),
            flags: vec![
                flag(&["-g", "--glob"], true, "Include or exclude files."),
                flag(
                    &["-i", "--ignore-case"],
                    false,
                    "Search case insensitively.",
                ),
                flag(
                    &["-n", "--line-number"],
                    false,
                    "Show line numbers (1-based).",
                ),
                flag(
                    &["-c", "--count"],
                    false,
                    "Show the number of matching lines.",
                ),
            ],
        }
    }

    #[test]
    fn test_questions() {
        let ask = |step: &str| asked(step, |t| t == "rg").map(|(_, a)| a);
        let args = |words: &[&str]| Asked::Explain(words.iter().map(|w| w.to_string()).collect());
        assert_eq!(ask("what is rg?"), Some(Asked::About));
        assert_eq!(ask("how does rg work"), Some(Asked::About));
        assert_eq!(ask("what does rg -i do?"), Some(args(&["-i"])));
        assert_eq!(ask("what is the -i option of rg"), Some(args(&["-i"])));
        assert_eq!(
            ask("explain rg -c TODO src"),
            Some(args(&["-c", "TODO", "src"]))
        );
        assert_eq!(
            ask("which rg option shows line numbers"),
            Some(Asked::Find("shows line numbers".into()))
        );
        assert_eq!(
            ask("how do i count matches with rg"),
            Some(Asked::Find("count matches".into()))
        );
        assert_eq!(ask("rg options"), Some(Asked::Options));
        assert_eq!(
            ask("what is the difference between rg -l and -c"),
            Some(args(&["-l", "-c"]))
        );
        assert_eq!(ask("-l vs -c in rg"), Some(args(&["-l", "-c"])));
        for request in [
            "search for flag in src with rg",
            "rg TODO src",
            "rg -i todo src",
            "find TODO with rg",
            "what is grep",
        ] {
            assert_eq!(ask(request), None, "{request}");
        }
    }

    #[test]
    fn test_explain_and_find() {
        let said = card().explain(&["-ic".into(), "-g".into(), "*.rs".into(), "TODO".into()]);
        assert!(said.contains("--ignore-case: Search case"), "{said}");
        assert!(said.contains("--count: Show the number"), "{said}");
        assert!(said.contains("*.rs: the value for the option"), "{said}");
        assert!(said.contains("TODO: a value"), "{said}");
        assert_eq!(card().find("shows line numbers")[0].names[0], "-n");
        assert!(card().find("bananas").is_empty());
    }

    #[test]
    fn test_saved_and_loaded() {
        let dir = std::env::temp_dir().join(format!("cyore-cards-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tools.json");
        assert!(load(&file).is_empty());
        save(&file, &[card()]).unwrap();
        assert_eq!(load(&file), [card()]);
        std::fs::write(&file, "not json").unwrap();
        assert!(load(&file).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
