// New ways of asking, from outside datasets (add-imported-phrasings).
//
// Datasets of plain-English requests and shell commands (emirkaanozdemr/bash_command_data_6K,
// aelhalili/bash-commands-dataset) word their requests in ways Cyore's catalog never wrote. A
// row is only useful when its label can be trusted, so it is used only when:
//   1. its command, with quotes removed as a shell would, is one simple command (no pipes,
//      redirection, `;`, `&`, `$(`) and no quoted value holds a space;
//   2. exactly one catalog intent's template matches that command (`Template::matches`), so the
//      intent and the slot values come from the catalog itself, not from a guess;
//   3. every slot value appears word for word, once, in the request (after the shared
//      tokenization, with quotes around words removed). "Display contents of a file" →
//      `cat file.txt` fails here: the file name is made up, and a model trained on it would
//      learn to invent names;
//   4. counts are numbers and extensions are short words.
// Everything else is left out, with a reason, so the import report says what the data was.

use std::collections::BTreeMap;

use crate::catalog::{INTENTS, Intent, UNKNOWN};
use crate::template::Template;
use crate::tokenize::tokenize;

/// A request and its command, as Cyore would learn them.
#[derive(Debug, Clone, PartialEq)]
pub struct Labelled {
    /// The request after `clean_request` (what is trained on).
    pub text: String,
    pub tokens: Vec<String>,
    /// One per token: `O`, or `B-<slot>` for the token that holds that slot's value.
    pub tags: Vec<String>,
    pub intent: &'static str,
    pub slots: BTreeMap<String, String>,
    /// The catalog template filled with the slots (equal to the cleaned source command).
    pub command: String,
}

/// Remove quotes around words and collapse spaces: `a file named "report.txt".` →
/// `a file named report.txt.`. Quotes inside a word (`don't`) stay.
pub fn clean_request(text: &str) -> String {
    const QUOTES: &[char] = &['"', '\'', '`', '“', '”', '‘', '’'];
    text.split_whitespace()
        .map(|word| {
            // Keep the sentence's trailing punctuation outside the quotes: `"notes.txt".`
            let core_end = word.trim_end_matches(['.', ',', '?', '!', ':', ';']).len();
            let (core, tail) = word.split_at(core_end);
            format!("{}{tail}", core.trim_matches(QUOTES))
        })
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The command as the words a program would receive: quotes removed as a shell would, `None`
/// for shell syntax or a quoted value with a space (Cyore's templates take one word per slot).
pub fn clean_command(command: &str) -> Option<String> {
    let mut words = Vec::new();
    for word in shell_words(command.trim())? {
        if word.is_empty() || word.chars().any(char::is_whitespace) {
            return None;
        }
        words.push(word);
    }
    (!words.is_empty()).then(|| words.join(" "))
}

/// Split on spaces, keeping quoted parts together and dropping the quotes. `None` when a quote
/// is left open or the command has shell syntax outside quotes.
fn shell_words(command: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    for c in command.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                in_word = true;
            }
            None if c.is_whitespace() => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            None => {
                // Outside quotes: shell syntax, or a glob a shell would expand (`ls *.txt`),
                // which Cyore, running no shell, would pass on as it is.
                if "|;&><`\\*?".contains(c) {
                    return None;
                }
                word.push(c);
                in_word = true;
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if in_word {
        words.push(word);
    }
    // `$(` and `$VAR` expand in a shell; Cyore runs no shell, so neither may appear.
    if words.iter().any(|w| w.contains('$')) {
        return None;
    }
    Some(words)
}

/// The slot kind behind a slot name: `file2` → `file`.
fn kind_of(name: &str) -> &str {
    name.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// Words that stand for a value instead of being one ("the disk usage of a specific
/// directory" → `du -sh directory`): a model trained on them would read the word as a name.
const PLACEHOLDER_WORDS: &[&str] = &[
    "directory",
    "dir",
    "folder",
    "file",
    "filename",
    "files",
    "path",
    "name",
    "pattern",
    "text",
    "string",
    "word",
    "host",
    "hostname",
    "domain",
    "url",
    "process",
    "program",
    "user",
    "username",
    "extension",
    "ext",
    "number",
    "count",
    "target",
    "source",
    "dest",
    "destination",
    "example",
    "something",
    "it",
    "this",
    "that",
    "command",
    "programname",
    "executable",
];

/// Is `value` acceptable for its slot? Counts are numbers, extensions short words, and no
/// value is a word that only stands for one.
fn value_fits(name: &str, value: &str) -> bool {
    let lower = value.to_lowercase();
    if PLACEHOLDER_WORDS.contains(&lower.as_str()) {
        return false;
    }
    // "file_name", "/path/to/search/in": spelled-out placeholders.
    if ["file_name", "filename", "dir_name", "dirname", "path/to"]
        .iter()
        .any(|p| lower.contains(p))
    {
        return false;
    }
    match kind_of(name) {
        "count" => !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()),
        "ext" => value.len() <= 6 && value.chars().all(|c| c.is_ascii_alphanumeric()),
        _ => !value.is_empty(),
    }
}

/// Why a row was left out (for the import report).
pub type Reason = &'static str;

/// The intents a command can belong to: every catalog intent with a real command template
/// (not `unknown`, and not the `cyore …` labels the agent answers itself).
pub fn command_intents() -> Vec<(&'static Intent, Template)> {
    INTENTS
        .iter()
        .filter(|i| i.name != UNKNOWN)
        .filter_map(|i| {
            let source = i.command?;
            if source.starts_with("cyore ") {
                return None;
            }
            Template::parse(source).ok().map(|t| (i, t))
        })
        .collect()
}

/// Label one row, or say why it cannot be trusted.
pub fn label(request: &str, command: &str) -> Result<Labelled, Reason> {
    label_with(request, command, &command_intents())
}

/// `label`, with the intents parsed once (for a whole file).
pub fn label_with(
    request: &str,
    command: &str,
    intents: &[(&'static Intent, Template)],
) -> Result<Labelled, Reason> {
    let text = clean_request(request);
    if text.is_empty() {
        return Err("empty request");
    }
    if text.contains(['{', '}']) {
        return Err("braces in the request");
    }
    // One word ("Mount" → findmnt) says too little: the same word asks for other things too.
    if text.split_whitespace().count() < 2 {
        return Err("a one-word request");
    }
    // "Fix ls long format", "Check correct typo for remote": a fix for a mistyped command (from
    // a suggestion dataset), not a way of asking for one.
    let lower = text.to_lowercase();
    let first = lower.split_whitespace().next().unwrap_or("");
    if lower.contains("typo") || first == "fix" || first == "correct" {
        return Err("a typo fix, not a request");
    }
    let command = clean_command(command).ok_or("shell syntax or a spaced value")?;

    // Every intent whose template is this exact command, and whose values pass the checks.
    let tokens = tokenize(&text);
    let mut found: Vec<Labelled> = Vec::new();
    let mut first_failure = "not a catalog command";
    for (intent, template) in intents {
        let Some(slots) = template.matches(&command) else {
            continue;
        };
        match tag(&tokens, &slots) {
            Ok(tags) => found.push(Labelled {
                text: text.clone(),
                tokens: tokens.clone(),
                tags,
                intent: intent.name,
                slots,
                command: command.clone(),
            }),
            Err(why) => first_failure = why,
        }
    }
    match found.len() {
        // A catalog command can still name a blocked word as a value (`which su`): the GPT
        // corpus refuses those, so they are left out here too.
        1 if crate::gpt::corpus::check_command(&found[0].command).is_err() => {
            Err("a command with a blocked word")
        }
        1 => Ok(found.remove(0)),
        0 => Err(first_failure),
        _ => Err("several catalog commands"),
    }
}

/// A labelled command as a line of dataset/external/phrasings.txt: a word a shell would expand
/// (`*.c`, `*.[ch]`) is put back in single quotes, so reading the line again (`clean_command`)
/// gives the same command. Cyore itself runs the words unquoted, with no shell.
pub fn for_file(command: &str) -> String {
    command
        .split_whitespace()
        .map(|w| {
            if w.contains(['*', '?', '[', ']']) {
                format!("'{w}'")
            } else {
                w.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Tag the token holding each slot value; every value must be there exactly once, and fit.
fn tag(tokens: &[String], slots: &BTreeMap<String, String>) -> Result<Vec<String>, Reason> {
    let mut tags = vec!["O".to_string(); tokens.len()];
    for (name, value) in slots {
        if !value_fits(name, value) {
            return Err("a value that does not fit its slot");
        }
        let at: Vec<usize> = (0..tokens.len()).filter(|&i| tokens[i] == *value).collect();
        match at.as_slice() {
            [i] if tags[*i] == "O" => tags[*i] = format!("B-{name}"),
            [] => return Err("a value not in the request (made up)"),
            _ => return Err("a value twice in the request"),
        }
    }
    Ok(tags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_request() {
        assert_eq!(
            clean_request("Show the first 10 lines of a file named \"report.txt\"."),
            "Show the first 10 lines of a file named report.txt."
        );
        assert_eq!(
            clean_request("Create 'newfile.txt'  please"),
            "Create newfile.txt please"
        );
        assert_eq!(clean_request("don't   stop"), "don't stop");
    }

    #[test]
    fn test_clean_command() {
        assert_eq!(clean_command("ls -la").as_deref(), Some("ls -la"));
        assert_eq!(
            clean_command("grep -c 'error' app.log").as_deref(),
            Some("grep -c error app.log")
        );
        // A quoted glob is one literal word (what Cyore passes on); an unquoted one is not.
        assert_eq!(
            clean_command("find . -name \"*.txt\"").as_deref(),
            Some("find . -name *.txt")
        );
        for bad in [
            "ls *.txt",
            "grep -o error /var/log/syslog | wc -l",
            "echo hi > a.txt",
            "mkdir a && cd a",
            "cat $HOME/x",
            "mv $(ls) x",
            "grep 'two words' f",
            "echo 'open",
            "",
        ] {
            assert_eq!(clean_command(bad), None, "{bad}");
        }
    }

    #[test]
    fn test_label_list_files() {
        let l = label(
            "List all files in the current directory, including hidden ones.",
            "ls -la",
        )
        .unwrap();
        assert_eq!(l.intent, "list_files");
        assert!(l.slots.is_empty());
        assert!(l.tags.iter().all(|t| t == "O"));
    }

    #[test]
    fn test_label_with_a_slot() {
        let l = label(
            "Show me what is inside the folder \"projects\"",
            "ls -la projects",
        )
        .unwrap();
        assert_eq!(l.intent, "list_files");
        assert_eq!(l.slots.get("dir").map(String::as_str), Some("projects"));
        let at = l.tokens.iter().position(|t| t == "projects").unwrap();
        assert_eq!(l.tags[at], "B-dir");
        assert_eq!(l.command, "ls -la projects");
    }

    #[test]
    fn test_made_up_values_are_left_out() {
        assert_eq!(
            label("Display contents of a file", "cat file.txt"),
            Err("a value not in the request (made up)")
        );
    }

    #[test]
    fn test_blocked_words_and_program_placeholders_are_left_out() {
        assert_eq!(
            label("Print the full path of command su", "which su"),
            Err("a command with a blocked word")
        );
        assert_eq!(
            label(
                "Print full path of command programname",
                "which programname"
            ),
            Err("a value that does not fit its slot")
        );
        assert!(label("Print the full path of command gcc", "which gcc").is_ok());
    }

    #[test]
    fn test_saved_command_reads_back_the_same() {
        let l = label("Find all *.java files under src", "find src -name '*.java'").unwrap();
        assert_eq!(l.command, "find src -name *.java");
        assert_eq!(for_file(&l.command), "find src -name '*.java'");
        let again = label(&l.text, &for_file(&l.command)).unwrap();
        assert_eq!(again, l);
    }

    #[test]
    fn test_spelled_out_placeholders_are_not_values() {
        assert_eq!(
            label(
                "Find all files named file_name under current directory tree",
                "find . -name file_name"
            ),
            Err("a value that does not fit its slot")
        );
    }

    #[test]
    fn test_placeholder_words_are_not_values() {
        assert_eq!(
            label(
                "Check the disk usage of a specific directory",
                "du -sh directory"
            ),
            Err("a value that does not fit its slot")
        );
    }

    #[test]
    fn test_other_rows_are_left_out() {
        assert_eq!(
            label("count errors", "grep -c error log | wc -l"),
            Err("shell syntax or a spaced value")
        );
        assert_eq!(
            label("install nginx", "apt install nginx"),
            Err("not a catalog command")
        );
        assert_eq!(label("weird {x}", "ls -la"), Err("braces in the request"));
        assert_eq!(label("  ", "ls"), Err("empty request"));
        assert_eq!(label("Mount", "findmnt"), Err("a one-word request"));
        assert_eq!(
            label("Check correct typo for remote", "git remote -v"),
            Err("a typo fix, not a request")
        );
        assert_eq!(
            label("Fix ls long format", "ls -la"),
            Err("a typo fix, not a request")
        );
    }

    #[test]
    fn test_every_catalog_template_parses() {
        let parsed = command_intents().len();
        let with_commands = INTENTS
            .iter()
            .filter(|i| i.name != UNKNOWN && i.command.is_some_and(|c| !c.starts_with("cyore ")))
            .count();
        assert_eq!(parsed, with_commands);
    }
}
