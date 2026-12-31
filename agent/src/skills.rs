// Learned tools (add-learn-tool): "learn ssh", then "teach ssh version = ssh -V".
//
// Cyore's model cannot write commands for a program it was never trained on, and Cyore must not
// widen its own allowlist. So the owner teaches it: `learn <tool>` starts learning (after reading
// about the tool on Wikipedia), and each `teach <phrase> = <command>` for that tool saves one
// **form**, an exact command shape. From then on:
//   - a request matching the phrase proposes the command (shown, run only after "y"), and
//   - the safety check (`safety::check_with`) lets the program run in exactly those forms and no
//     other, after every other rule. Programs that can run other code (shells, interpreters,
//     sudo, package managers, …) can never be learned (`safety::NEVER_LEARN`).
// The forms are saved in `skills.txt` (next to `shortcuts.txt`), whose format and parser are
// shared with the dataset generator (`dataset::learned`): `make release` trains the next model on
// them, so it understands more ways of asking.
//
// Two tools share one store: `LearnTool` (learn / learned / unlearn) and `SkillTool` (claims a
// step that matches a learned phrase). `teach` itself is `shortcuts::TeachTool`, which saves into
// this store when the command's program is a tool being learned.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use dataset::learned::{LearnedTool, parse, render};

use crate::memory::Memory;
use crate::safety::{check_with, learned_form_problem, not_learnable};
use crate::tools::{Decision, Proposal, Tool, after_prefix, is_word};

/// The learned tools, optionally backed by a file.
pub struct SkillStore {
    tools: Vec<LearnedTool>,
    /// Where to save; `None` keeps them in memory only (tests, no home directory).
    file: Option<PathBuf>,
    /// False in dry-run mode: learned for the session, never written.
    save: bool,
    /// What was read about each tool (cards.rs), in `tools.json` next to `file`.
    cards: Vec<crate::cards::Card>,
}

/// The tool cards, next to skills.txt.
const CARDS_FILE: &str = "tools.json";

pub type SharedSkills = Rc<RefCell<SkillStore>>;

impl SkillStore {
    /// Load `file` if it exists. Returns the store and a warning for each line it skipped.
    pub fn load(file: Option<PathBuf>, save: bool) -> (Self, Vec<String>) {
        let text = file
            .as_ref()
            .and_then(|f| fs::read_to_string(f).ok())
            .unwrap_or_default();
        let (tools, warnings) = parse(&text);
        let cards = file
            .as_ref()
            .map(|f| crate::cards::load(&f.with_file_name(CARDS_FILE)))
            .unwrap_or_default();
        let store = SkillStore {
            tools,
            file,
            save,
            cards,
        };
        (store, warnings)
    }

    pub fn tools(&self) -> &[LearnedTool] {
        &self.tools
    }

    /// What was read about learned tool `name`.
    pub fn card(&self, name: &str) -> Option<&crate::cards::Card> {
        self.cards
            .iter()
            .find(|c| c.name == name && self.is_learning(name))
    }

    /// Keep what was read about a tool, in place of an earlier card.
    pub fn keep_card(&mut self, card: crate::cards::Card) -> Result<(), String> {
        self.cards.retain(|c| c.name != card.name);
        self.cards.push(card);
        self.save_cards()
    }

    fn save_cards(&self) -> Result<(), String> {
        match (&self.file, self.save) {
            (Some(file), true) => crate::cards::save(&file.with_file_name(CARDS_FILE), &self.cards),
            _ => Ok(()),
        }
    }

    pub fn is_learning(&self, name: &str) -> bool {
        self.tools.iter().any(|t| t.name == name)
    }

    /// Every taught command, for the safety check.
    pub fn forms(&self) -> Vec<String> {
        self.tools
            .iter()
            .flat_map(|t| t.forms.iter().map(|(_, command)| command.clone()))
            .collect()
    }

    /// The learned form a request uses, if any: (tool, phrase, filled command, values).
    /// A learned command typed as it is (`tmux list-sessions`, no `{value}` in it) is its own
    /// phrase: learned tools are not on the allowlist, so typing them is not otherwise read as a
    /// command (add-self-learning).
    pub fn lookup(&self, step: &str) -> Option<(String, String, String, BTreeMap<String, String>)> {
        self.tools.iter().find_map(|tool| {
            let map: BTreeMap<String, String> = tool.forms.iter().cloned().collect();
            crate::shortcuts::lookup_in(&map, step)
                .map(|(phrase, command, values)| (tool.name.clone(), phrase, command, values))
                .or_else(|| {
                    let typed = step.split_whitespace().collect::<Vec<_>>().join(" ");
                    tool.forms
                        .iter()
                        .find(|(_, command)| *command == typed && !command.contains('{'))
                        .map(|(_, command)| {
                            (
                                tool.name.clone(),
                                command.clone(),
                                command.clone(),
                                BTreeMap::new(),
                            )
                        })
                })
                // The learned command typed with its values (`jq -r .name data.json` for
                // `jq -r {text} {file}`, add-option-learning).
                .or_else(|| {
                    tool.forms.iter().find_map(|(_, command)| {
                        let values = typed_values(step, command)?;
                        // A file is a path or an existing file: "sort notes.txt numerically" is
                        // not `sort {file} {file2}` typed with the file "numerically".
                        let file_like = |v: &String| {
                            v.contains(['.', '/', '~']) || std::path::Path::new(v).exists()
                        };
                        if values
                            .iter()
                            .any(|(name, v)| name.starts_with("file") && !file_like(v))
                        {
                            return None;
                        }
                        let filled = crate::shortcuts::fill(command, &values);
                        Some((tool.name.clone(), command.clone(), filled, values))
                    })
                })
        })
    }

    /// The learned command a request in other words asks for ("show my tmux sessions" →
    /// `tmux list-sessions`, add-device-knowledge), with no retraining: the request must name a
    /// learned tool, and its words (verbs read through `SYNONYMS`) must fit one form's phrase
    /// better than any other. Forms with `{values}` are left to their exact phrases.
    pub fn closest(&self, step: &str) -> Closest {
        let mut best = self.ranked(step);
        // Among equal fits, the one that says the request's first word: "count repeated lines"
        // is `uniq -c`, not `uniq -d`.
        let tied = best
            .iter()
            .take_while(|b| score(b) == score(&best[0]))
            .count();
        if let Some(first) = request_words(step).first().filter(|_| tied > 1) {
            let says = |b: &Candidate| crate::device::content_words(&b.2).contains(first);
            let mut fits = (0..tied).filter(|&i| says(&best[i]));
            if let (Some(i), None) = (fits.next(), fits.next()) {
                best = vec![best.swap_remove(i)];
            }
        }
        let one = |b: &Candidate| {
            Closest::One(b.2.clone(), crate::shortcuts::fill(&b.3, &b.4), b.4.clone())
        };
        match best.as_slice() {
            [] => self.described_as(step).unwrap_or(Closest::None),
            [only] => one(only),
            [first, second, ..] if score(first) != score(second) => one(first),
            [first, ..] => Closest::Several(
                best.iter()
                    .take_while(|b| score(b) == score(first))
                    .take(5)
                    .map(|b| b.3.clone())
                    .collect(),
            ),
        }
    }

    /// Whether one learned form fits `step` on its own, with none of the request's words
    /// asking for another of the tool's forms (add-multi-task): "start a tmux session named a,
    /// list my tmux sessions" fits `new session named {text}` best, but "list" and "sessions"
    /// ask for another form, so it is two tasks.
    pub fn fits_alone(&self, step: &str) -> bool {
        matches!(self.closest(step), Closest::One(..))
            && self.ranked(step).first().is_some_and(|b| b.5 == 0)
    }

    /// When no phrase fits: the one learned option whose description in the manual says every
    /// word of the request: "make a table of people.txt with column" is `column -t`, "… create a
    /// table". (Its phrase says only the option's name, so this was not looked at yet.)
    fn described_as(&self, step: &str) -> Option<Closest> {
        let name = self.named_tool(step)?;
        let card = self.card(&name)?;
        let tool = self.tools.iter().find(|t| t.name == name)?;
        let mut forms: Vec<(String, String)> = Vec::new();
        let mut said: Vec<(String, String)> = Vec::new();
        for (_, command) in &tool.forms {
            let mut flags = command.split_whitespace().filter(|w| w.starts_with('-'));
            let (Some(flag), None) = (flags.next(), flags.next()) else {
                continue;
            };
            let Some(flag) = card
                .flags
                .iter()
                .find(|f| f.names.iter().any(|n| n == flag))
            else {
                continue;
            };
            if forms.iter().any(|(_, c)| c == command) {
                continue;
            }
            // What the option's name is about must be said too: "list docs with details" is not
            // eza's `--mounts` ("Show mount details").
            let asked: Vec<String> = request_words(step).iter().map(|w| synonym(w)).collect();
            let long = flag.names.iter().find(|n| n.starts_with("--"));
            if long.is_some_and(|n| {
                crate::device::content_words(&n.replace('-', " "))
                    .iter()
                    .any(|w| !asked.contains(&synonym(w)))
            }) {
                continue;
            }
            let words = format!(
                "{} {}",
                flag.names.join(" ").replace('-', " "),
                flag.summary
            );
            let places: Vec<&str> = command
                .split_whitespace()
                .filter(|w| crate::shortcuts::placeholder_word(w).is_some())
                .collect();
            let phrase = format!(
                "{name} {} {}",
                crate::device::content_words(&words).join(" "),
                places.join(" ")
            );
            said.push((command.clone(), flag.summary.clone()));
            forms.push((phrase, command.clone()));
        }
        let (mut other, _) = SkillStore::load(None, false);
        other.tools.push(LearnedTool { name, forms });
        let fits: Vec<Candidate> = other
            .ranked(step)
            .into_iter()
            .filter(|b| b.5 == 0 && other.unused(step, &b.2, &b.4).is_empty())
            .collect();
        let [first, rest @ ..] = fits.as_slice() else {
            return None;
        };
        if rest.first().is_some_and(|second| second.0 == first.0) {
            return None; // two options say it: not clear which
        }
        let summary = said.into_iter().find(|(c, _)| *c == first.3)?.1;
        Some(Closest::One(
            summary,
            crate::shortcuts::fill(&first.3, &first.4),
            first.4.clone(),
        ))
    }

    /// The request's words that a chosen command does nothing with ("get the mail servers of
    /// example.com with dig" → `dig example.com`: mail, server), so that the owner sees them
    /// before the y.
    fn unused(&self, step: &str, phrase: &str, values: &BTreeMap<String, String>) -> Vec<String> {
        let Some(tool) = self
            .tools
            .iter()
            .find(|t| t.forms.iter().any(|(p, _)| p == phrase))
        else {
            return Vec::new();
        };
        let command = tool.forms.iter().find(|(p, _)| p == phrase).map(|f| &f.1);
        let mut known: Vec<String> = tool
            .forms
            .iter()
            .filter(|(_, c)| Some(c) == command)
            .flat_map(|(p, _)| crate::device::content_words(p))
            .collect();
        if let Some(card) = self.card(&tool.name) {
            known.extend(crate::device::content_words(&card.purpose));
        }
        known.extend(
            values
                .values()
                .flat_map(|v| crate::device::content_words(v)),
        );
        let known: Vec<String> = known.iter().map(|w| synonym(w)).collect();
        let mut unused: Vec<String> = request_words(step)
            .into_iter()
            .filter(|w| {
                let read = synonym(w);
                *w != tool.name
                    && !known.contains(&read)
                    && !generic(&read)
                    && !REQUEST_VERBS
                        .iter()
                        .chain(NOT_VALUES)
                        .any(|v| synonym(v) == read)
            })
            .collect();
        unused.dedup();
        unused
    }

    /// The forms that fit `step`, best first (see `closest`).
    fn ranked(&self, step: &str) -> Vec<Candidate> {
        // A question about a tool is not a request to run it, unless it asks the tool
        // ("what is my hostname according to hostnamectl").
        if crate::device::asks_about(step) && self.source_tool(step).is_none() {
            return Vec::new();
        }
        // An option makes it a typed command: it runs as typed or not at all, never as the
        // nearest phrase (add-scenarios: `tmux send-keys -t work ls` became `tmux ls`).
        if step
            .split_whitespace()
            .any(|w| w.len() > 1 && w.starts_with('-'))
        {
            return Vec::new();
        }
        // "sort names.txt and remove duplicates" is one request: `sort -u`. Not for uniq, whose
        // `--unique` shows only the lines that are never repeated.
        let once =
            without_duplicates(step).filter(|_| !request_words(step).contains(&"uniq".to_string()));
        let step = once.as_deref().unwrap_or(step);
        let plain = request_words(step);
        let words: Vec<String> = plain.iter().map(|w| synonym(w)).collect();
        let said = surface_words(step);
        let mut best: Vec<Candidate> = Vec::new();
        for tool in &self.tools {
            // The tool's own name is compared as written: its stem could be another word
            // ("tree" → "tre").
            if !plain.contains(&tool.name) {
                continue;
            }
            // Every word of the tool's phrases: one of them in a request asks for that form.
            // (The reviewed forms are matched by `reviewed::read`, never by likeness.)
            let vocabulary: Vec<String> = tool
                .forms
                .iter()
                .filter(|(_, c)| !crate::reviewed::is_reviewed(c))
                .flat_map(|(phrase, _)| phrase.split_whitespace())
                .filter(|w| crate::shortcuts::placeholder_word(w).is_none())
                .flat_map(crate::device::content_words)
                .map(|w| synonym(&w))
                .collect();
            for (phrase, command) in &tool.forms {
                if crate::reviewed::is_reviewed(command) {
                    continue;
                }
                // A form with values takes them from the request's other words
                // (add-option-learning): "jq raw output .name in data.json".
                let values = if command.contains('{') {
                    match request_values(step, phrase, &tool.name, &vocabulary) {
                        Some(values) => values,
                        None => continue,
                    }
                } else {
                    BTreeMap::new()
                };
                let fixed: Vec<&str> = phrase
                    .split_whitespace()
                    .filter(|w| crate::shortcuts::placeholder_word(w).is_none())
                    .collect();
                // What the phrase is about must not be something else than what the request is
                // about: "find lines without apple" is not `rg --files-without-match` (lines,
                // not files).
                let objects = |words: &[String]| -> Vec<String> {
                    words
                        .iter()
                        .map(|w| synonym(w))
                        .filter(|w| generic(w))
                        .collect()
                };
                let theirs = objects(&crate::device::content_words(&fixed.join(" ")));
                let ours = objects(&plain);
                if !theirs.is_empty()
                    && !ours.is_empty()
                    && !theirs.iter().any(|t| ours.contains(t))
                {
                    continue;
                }
                // A request to change something is not a form whose phrase does not say so:
                // "make a tar archive of src" is not `tar -t -f src` ("list the contents of an
                // archive") on "archive" alone. (Read from the words as typed: "open" reads as
                // "new" through synonyms, but opening changes nothing.)
                let phrase_words: Vec<String> = crate::device::content_words(&fixed.join(" "))
                    .iter()
                    .map(|w| synonym(w))
                    .collect();
                let unsaid_change = plain.iter().any(|w| {
                    CHANGE_VERBS.iter().any(|v| stem(v) == stem(w))
                        && !phrase_words.contains(&synonym(w))
                });
                if unsaid_change {
                    continue;
                }
                // A number or a file the request gives must be used: "show the last 20 journal
                // lines" is not `journalctl -m` (it would show everything, ignoring the 20), "list
                // the files in archive.tar with tar" is not `tar --help`. Unless the phrase says
                // that word itself.
                let given = |w: &str| {
                    let number = w.chars().all(|c| c.is_ascii_digit());
                    let path = w.contains('/')
                        || w.starts_with('~')
                        || w.split_once('.')
                            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty());
                    !w.is_empty() && (number || path)
                };
                let dropped = step
                    .split_whitespace()
                    .map(|w| w.trim_end_matches([',', '.', '?', '!']))
                    .filter(|w| given(w))
                    .any(|d| {
                        !values.values().any(|v| v == d)
                            && !phrase.split_whitespace().any(|p| p == d)
                    })
                    // "a new session called work" is not a session without that name.
                    || named_value(step).is_some_and(|n| !values.values().any(|v| *v == n));
                if dropped {
                    continue;
                }
                // "line" and "file" count only for a form that takes a number the request
                // gives: "show the last 20 journal lines" is `journalctl -n {count}` ("journalctl
                // lines {count}"), while nearly every request names a file or lines.
                let counted = values.keys().any(|k| k.starts_with("count"));
                let mut wanted: Vec<String> = crate::device::content_words(&fixed.join(" "))
                    .iter()
                    .filter(|w| **w != tool.name)
                    .map(|w| synonym(w))
                    .filter(|w| counted || !generic(w))
                    .collect();
                // Each word once: "create a new window" is not two "new"s (add-tool-flow: it
                // beat `tmux new window {text}` for "create a new tmux window in work").
                wanted.sort();
                wanted.dedup();
                let hits = wanted.iter().filter(|w| words.contains(w)).count();
                // Among equal hits, the phrase with fewer words left unmatched wins: "start a
                // new tmux session" fits `tmux new session` (all matched) over `tmux new window`.
                // The program's own form (`curl {url}`, add-value-learning) fits a request that
                // names the tool and gives its values, even with none of its phrase's words
                // ("download https://example.com with curl"); any form whose words fit wins.
                let own_form = command
                    .split_whitespace()
                    .skip(1)
                    .all(|w| crate::shortcuts::placeholder_word(w).is_some());
                // Its values must come from the request, not the current folder guessed for a
                // missing one ("draw the tree of src" is not `tree .`).
                let guessed = values.get("dir").is_some_and(|d| d == ".")
                    && !step.split_whitespace().any(|w| w == ".");
                if hits == 0 && !(own_form && !values.is_empty() && !guessed) {
                    continue;
                }
                let missed = wanted.len() - hits;
                // A folder is not a number: "1 level of docs" is not `tree -a 1`.
                if values.get("dir").is_some_and(|d| {
                    d.chars().all(|c| c.is_ascii_digit()) && !std::path::Path::new(d).exists()
                }) {
                    continue;
                }
                // Only the verb in common ("show"), while the request says more: "show kernel
                // messages with journalctl" is not `journalctl --show-cursor`.
                let verb = |w: &str| w == "list" || REQUEST_VERBS.iter().any(|v| synonym(v) == w);
                // (A phrase that is only that verb, `uniq count {file}`, fits.)
                let verb_only = hits > 0
                    && missed > 0
                    && wanted.iter().filter(|w| words.contains(w)).all(|w| verb(w));
                let said_more = words.iter().any(|w| {
                    !verb(w)
                        && *w != synonym(&tool.name)
                        && !generic(w)
                        && !values.values().any(|v| synonym(v) == *w)
                        && !NOT_VALUES.iter().any(|n| synonym(n) == *w)
                });
                if verb_only && said_more {
                    continue;
                }
                // Nor is an option on "show" alone, when its phrase does not say that word:
                // "show the tree of docs" is not `tree -a docs` ("All files are printed").
                let shown_only = wanted
                    .iter()
                    .filter(|w| words.contains(w))
                    .all(|w| w == "list");
                if hits > 0
                    && shown_only
                    && command.contains(" -")
                    && !crate::device::content_words(&fixed.join(" "))
                        .iter()
                        .any(|w| synonym(w) == "list" && plain.contains(w))
                {
                    continue;
                }
                // A word said as the phrase says it, singular or plural alike, counts twice; one
                // matched through a synonym or in the other number counts once: "list my pull
                // requests" is `gh pr list` ("List pull requests …"), not `gh pr view` ("View a
                // pull request"); "show docker images" is `docker image ls` ("List images"), not
                // `docker history` ("Show the history of an image").
                let originals = surface_words(&fixed.join(" "));
                let weighted: usize = wanted
                    .iter()
                    .filter(|w| words.contains(w))
                    .map(|w| {
                        let exact = originals.iter().any(|(o, plural)| {
                            synonym(o) == **w
                                && said.iter().any(|(r, p)| stem(r) == stem(o) && p == plural)
                        });
                        if exact { 2 } else { 1 }
                    })
                    .sum();
                // The request's words that ask for another of the tool's forms count against
                // this one (they used to rule it out: improve-learned-tool-use).
                let own = synonym(&tool.name);
                let others = words
                    .iter()
                    .filter(|w| **w != own && !generic(w))
                    .filter(|w| vocabulary.contains(w) && !wanted.contains(w))
                    .count();
                // Each command scores with its best phrase (its words, short name or
                // description).
                // Words said exactly as the phrase says them, before synonyms: among equal fits,
                // "list login sessions" is `list sessions`, not `show session`.
                let exact = crate::device::content_words(&fixed.join(" "))
                    .iter()
                    .filter(|w| **w != tool.name && plain.contains(w))
                    .count();
                let entry = (
                    weighted,
                    missed,
                    phrase.clone(),
                    command.clone(),
                    values,
                    others,
                    exact,
                );
                match best.iter_mut().find(|b| b.3 == *command) {
                    Some(seen) if score(&entry) > score(seen) => {
                        *seen = entry;
                    }
                    Some(_) => {}
                    None => best.push(entry),
                }
            }
        }
        // Best first; among equal fits, the form that uses the request's values wins ("show
        // the tmux windows in work" → `tmux list-windows -t work`, not `tmux list-windows`).
        best.sort_by_key(|b| std::cmp::Reverse(score(b)));
        best
    }

    /// `step` with each word that is the name of the package of a learned program read as that
    /// program: "search for hello with ripgrep" → "search for hello with rg" (the ripgrep
    /// package installs `rg`). Words that are learned programs themselves are kept.
    pub fn with_program_names(&self, step: &str) -> String {
        let root = std::path::Path::new("/");
        let words: Vec<&str> = step.split(' ').collect();
        words
            .iter()
            .enumerate()
            .map(|(i, &word)| {
                let bare = word.trim_end_matches([',', '.', '?', '!']);
                // "the sha1 of names.txt" is sha1sum, not Cyore's own SHA-256.
                let sum = format!("{bare}sum");
                if bare.starts_with("sha") && self.tools.iter().any(|t| t.name == sum) {
                    return word.replacen(bare, &sum, 1);
                }
                let plain = bare.len() >= 3
                    && bare.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                    && !self.tools.iter().any(|t| t.name == bare);
                if !plain {
                    return word.to_string();
                }
                // Not learned yet: only where a request names a program ("what is ripgrep",
                // "learn ripgrep", "use ripgrep to …"), as a package may be named like any
                // word.
                let named = i > 0
                    && [
                        "is", "about", "learn", "use", "using", "with", "via", "know", "the",
                        "tool", "program", "teach", "me",
                    ]
                    .contains(&words[i - 1].to_ascii_lowercase().as_str())
                    && installed_at(bare).is_none();
                let learned: Vec<String> = crate::device::package_programs(bare, root)
                    .into_iter()
                    .filter(|p| {
                        self.tools.iter().any(|t| t.name == *p)
                            || (named && not_learnable(p).is_none() && installed_at(p).is_some())
                    })
                    .collect();
                match learned.as_slice() {
                    [program] => word.replacen(bare, program, 1),
                    _ => word.to_string(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The learned tool a request names: its first word ("sort notes.txt numerically"), the word
    /// after a first verb ("show docker images"), or the word after "with", "using", "via" or
    /// "use" ("compress notes.txt with gzip"). Not for a question about it or a request to
    /// learn, teach or explain it (`device::asks_about`).
    pub fn named_tool(&self, step: &str) -> Option<String> {
        if crate::device::asks_about(step) {
            return self.source_tool(step);
        }
        let words: Vec<String> = step
            .split_whitespace()
            .map(|w| {
                w.trim_end_matches([',', '.', '?', '!'])
                    .to_ascii_lowercase()
            })
            .collect();
        let learned = |w: &String| self.tools.iter().any(|t| t.name == *w);
        let first = words.first().filter(|w| learned(w)).or_else(|| {
            let verb = words.first()?;
            // "make a tar archive of src": the tool after the verb and a small word.
            let next = words[1..]
                .iter()
                .find(|w| !["a", "an", "the", "my"].contains(&w.as_str()))?;
            let named = learned(next) && REQUEST_VERBS.contains(&verb.as_str());
            named.then_some(next)
        });
        let after = words
            .windows(2)
            .find(|pair| {
                matches!(pair[0].as_str(), "with" | "using" | "via" | "use") && learned(&pair[1])
            })
            .map(|pair| &pair[1]);
        first.or(after).cloned().or_else(|| self.source_tool(step))
    }

    /// A request for one of the reviewed forms ("the first column of people.csv with cut"),
    /// when its tool was learned with it (reviewed.rs).
    pub fn reviewed(
        &self,
        step: &str,
    ) -> Option<(String, String, String, BTreeMap<String, String>)> {
        let name = self.named_tool(step)?;
        let (form, values) = crate::reviewed::read(&name, step)?;
        let whole = format!("{name} {}", form.args);
        let tool = self.tools.iter().find(|t| t.name == name)?;
        let (phrase, command) = tool.forms.iter().find(|(_, c)| *c == whole)?.clone();
        let filled = crate::shortcuts::fill(&command, &values);
        Some((name, phrase, filled, values))
    }

    /// A search in the usual words ("do a fast search with regex for T.DO in src", "find TODO in
    /// src with rg") for a learned program that searches files for a pattern: which form, its
    /// command and values. The program must be named, or the request must ask for speed or a
    /// regular expression, which Cyore's own `grep` commands do not offer; "search for TODO in
    /// src" stays theirs. Read by its shape, as a pattern may look like a file (`T.DO`).
    pub fn pattern_search(
        &self,
        step: &str,
    ) -> Option<(String, String, String, BTreeMap<String, String>)> {
        const VERBS: &[&str] = &["search", "find", "look", "grep", "searching"];
        const FAST: &[&str] = &[
            "fast",
            "faster",
            "fastest",
            "quick",
            "quickly",
            "regex",
            "regexp",
            "regexes",
            "regular",
            "expression",
            "expressions",
        ];
        const CONTAINING_SMALL: &[&str] = &[
            "containing",
            "contain",
            "contains",
            "have",
            "has",
            "how",
            "many",
            "show",
            "list",
            "which",
            "what",
        ];
        const SMALL: &[&str] = &[
            "a", "all", "an", "and", "can", "could", "do", "for", "i", "in", "it", "just", "make",
            "me", "my", "of", "please", "run", "the", "to", "use", "using", "via", "want", "with",
            "you",
        ];
        if crate::device::asks_about(step) {
            return None;
        }
        if let Some(found) = self.reviewed(step) {
            return Some(found);
        }
        let quoted = crate::quoting::extract(step).ok()?;
        let words: Vec<&str> = quoted
            .text
            .split_whitespace()
            .map(|w| w.trim_end_matches([',', '?', '!']))
            .collect();
        let is = |w: &str, list: &[&str]| list.contains(&w.to_ascii_lowercase().as_str());
        if words.iter().any(|w| w.len() > 1 && w.starts_with('-')) {
            return None;
        }
        let named = self.named_tool(step);
        if named.is_none() && !words.iter().any(|w| is(w, FAST)) {
            return None;
        }
        // The program's own form, and the forms with one more option.
        let main = |t: &LearnedTool| {
            let own = format!("{} {{pattern}} {{file}}", t.name);
            t.forms.iter().find(|(_, c)| *c == own).cloned()
        };
        // Several could do it: the one learned last.
        let (tool, main) = self
            .tools
            .iter()
            .rev()
            .filter(|t| named.as_ref().is_none_or(|n| *n == t.name))
            .find_map(|t| Some((t, main(t)?)))?;
        // "… search … for <pattern> in <place> …", "find <pattern> in <place>", and with the
        // program named: "list files containing <pattern> in <place>".
        const CONTAINING: &[&str] = &["containing", "contain", "contains", "have", "has"];
        let containing = words
            .iter()
            .position(|w| is(w, CONTAINING))
            .filter(|_| named.is_some());
        let start = match containing {
            Some(at) => at + 1,
            None => {
                let verb = words.iter().position(|w| is(w, VERBS))?;
                words[verb..]
                    .iter()
                    .position(|w| is(w, &["for"]))
                    .map_or(verb + 1, |i| verb + i + 1)
            }
        };
        // "files containing X": their names, which is an option of its own (`rg -l`).
        let names_only =
            containing.is_some_and(|at| at > 0 && is(words[at - 1], &["file", "files"]));
        let within = words[start..]
            .iter()
            .rposition(|w| is(w, &["in", "inside", "under", "within"]))
            .map(|i| start + i);
        // Where the search's own words end: "… with rg", "… fast", "… ignoring case".
        let ends = |from: usize| {
            words[from..]
                .iter()
                .position(|w| {
                    is(w, FAST) || is(w, &["with", "using", "via", "use", "ignoring", "please"])
                })
                .map_or(words.len(), |i| from + i)
        };
        let pattern_end = within.unwrap_or_else(|| ends(start));
        let mut pattern = &words[start..pattern_end];
        let edge = |w: &&str| {
            is(w, FAST)
                || is(
                    w,
                    &[
                        "the", "word", "text", "pattern", "with", "every", "all", "any", "each",
                    ],
                )
        };
        while pattern.len() > 1 && edge(&pattern[0]) {
            pattern = &pattern[1..];
        }
        while pattern.len() > 1 && edge(&pattern[pattern.len() - 1]) {
            pattern = &pattern[..pattern.len() - 1];
        }
        let real = |w: &str| {
            quoted
                .values
                .iter()
                .find(|(stand_in, _)| stand_in == w)
                .map_or(w.to_string(), |(_, v)| v.clone())
        };
        let pattern: String = pattern
            .iter()
            .map(|w| real(w))
            .collect::<Vec<_>>()
            .join(" ");
        // A learned command takes one word for each value (safety::matches_form), so a phrase in
        // quotes is left to Cyore's own search.
        if pattern.is_empty()
            || pattern.starts_with('-')
            || pattern == tool.name
            || pattern.contains(' ')
        {
            return None;
        }
        let place_end = within.map_or(pattern_end, |w| ends(w + 1));
        let place: Vec<&str> = within.map_or(Vec::new(), |w| {
            words[w + 1..place_end]
                .iter()
                .copied()
                .filter(|w| {
                    !is(
                        w,
                        &[
                            "the",
                            "my",
                            "this",
                            "folder",
                            "directory",
                            "here",
                            "repo",
                            "project",
                            "repository",
                            "current",
                            "all",
                            "file",
                            "files",
                        ],
                    )
                })
                .collect()
        });
        let file = match place.as_slice() {
            [] => ".".to_string(),
            [one] => real(one),
            _ => return None,
        };
        // "in rust files" is a kind of file, not a folder called rust.
        let kind = words[within.unwrap_or(pattern_end)..place_end]
            .iter()
            .any(|w| is(w, &["files"]));
        if kind && file != "." && !std::path::Path::new(&file).exists() {
            return None;
        }
        // What else is asked: one of the program's options ("ignoring case"), or nothing Cyore
        // understands, and then this is not the answer.
        let extra: Vec<String> = words[..start]
            .iter()
            .chain(&words[place_end..])
            .filter(|w| {
                !is(w, FAST)
                    && !is(w, SMALL)
                    && !is(w, VERBS)
                    && !(containing.is_some() && is(w, CONTAINING_SMALL))
                    && !w.eq_ignore_ascii_case(&tool.name)
            })
            .flat_map(|w| crate::device::content_words(w))
            .map(|w| synonym(&w))
            .filter(|w| !generic(w)) // "search hidden files": the option is about "hidden"
            .collect();
        let (phrase, command) = if names_only {
            tool.forms
                .iter()
                .find(|(p, c)| p.contains("files with match") && c.ends_with(" {pattern} {file}"))?
                .clone()
        } else if extra.is_empty() {
            main
        } else {
            tool.forms
                .iter()
                .filter(|(_, c)| c.ends_with(" {pattern} {file}") && c.matches('{').count() == 2)
                .find(|(phrase, _)| {
                    let said: Vec<String> = phrase.split_whitespace().map(synonym).collect();
                    extra.iter().all(|w| said.contains(w))
                })?
                .clone()
        };
        let values = BTreeMap::from([("pattern".to_string(), pattern), ("file".to_string(), file)]);
        let filled = crate::shortcuts::fill(&command, &values);
        Some((tool.name.clone(), phrase, filled, values))
    }

    /// The learned tool a question asks for its answer, not about itself: "what is my hostname
    /// according to hostnamectl", "what does hostnamectl say about this machine", "which
    /// sessions does loginctl list", "what is the time from timedatectl". Not "what is
    /// hostnamectl" or "tell me about hostnamectl": there the tool is what is asked about.
    pub fn source_tool(&self, step: &str) -> Option<String> {
        let words: Vec<String> = step
            .split_whitespace()
            .map(|w| {
                w.trim_end_matches([',', '.', '?', '!'])
                    .to_ascii_lowercase()
            })
            .collect();
        let question = [
            "what", "what's", "which", "who", "how", "where", "when", "is", "are",
        ];
        if !words
            .first()
            .is_some_and(|w| question.contains(&w.as_str()))
        {
            return None;
        }
        let learned = |w: &str| self.tools.iter().any(|t| t.name == w);
        // The tool asked about comes right after the question's start ("what is the gzip").
        let subject = words
            .iter()
            .skip(1)
            .find(|w| !["is", "are", "a", "an", "the", "'s"].contains(&w.as_str()));
        if subject.is_some_and(|w| learned(w)) {
            return None;
        }
        words.windows(2).enumerate().find_map(|(i, pair)| {
            let by = match pair[0].as_str() {
                "to" => i > 0 && words[i - 1] == "according",
                "with" | "using" | "via" | "from" | "by" => true,
                // "what does hostnamectl say", "which sessions does loginctl list"
                "does" | "do" | "can" => true,
                _ => false,
            };
            (by && learned(&pair[1])).then(|| pair[1].clone())
        })
    }

    /// What to say when a request names learned `tool` but none of its forms fits: that it
    /// won't guess another program, the nearest forms (those that share the most words with
    /// the request; all of them when there are few) and how to teach the one wanted.
    pub fn no_fit(&self, tool: &str, step: &str) -> String {
        let Some(learned) = self.tools.iter().find(|t| t.name == tool) else {
            return "That is not a learned phrase.".to_string();
        };
        let words: Vec<String> = request_words(step).iter().map(|w| synonym(w)).collect();
        let mut commands: Vec<&String> = Vec::new();
        let mut near: Vec<(usize, &str, &str)> = Vec::new();
        for (phrase, command) in &learned.forms {
            if commands.contains(&command) {
                continue; // a command's other phrases (`tmux ls`)
            }
            commands.push(command);
            let hits = crate::device::content_words(phrase)
                .iter()
                .filter(|w| **w != tool)
                .map(|w| synonym(w))
                .filter(|w| !generic(w) && words.contains(w))
                .count();
            near.push((hits, phrase, command));
        }
        let total = near.len();
        if total == 0 {
            return format!(
                "I know {tool} but have not learned any of its commands, so I won't guess another program. `learn {tool}` reads its manual again; or teach one: teach <your phrase> = {tool} <its options> {{file}}"
            );
        }
        let listed = |forms: &[(usize, &str, &str)]| {
            forms
                .iter()
                .map(|(_, phrase, command)| format!("`{command}` ({phrase})"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut text = if total == 1 {
            format!(
                "I learned only 1 {tool} command: {}. It does not do \"{step}\", so I won't guess another program.",
                listed(&near)
            )
        } else if total <= 3 {
            format!(
                "I learned only {total} {tool} commands: {}. None of them does \"{step}\", so I won't guess another program.",
                listed(&near)
            )
        } else {
            near.retain(|(hits, ..)| *hits > 0);
            // Stable: among equal fits, the manual's order.
            near.sort_by_key(|(hits, ..)| std::cmp::Reverse(*hits));
            near.truncate(3);
            let mut text = format!(
                "None of the {total} {tool} commands I learned fits \"{step}\", so I won't guess another program."
            );
            if !near.is_empty() {
                text.push_str(&format!(" The nearest: {}.", listed(&near)));
            }
            text.push_str(" `learned` lists them all.");
            text
        };
        text.push_str(&format!(
            " To add it, teach it: teach <your phrase> = {tool} <its options> {{file}}"
        ));
        text
    }

    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    /// The learned tool a step starts with when none of its forms fits (`tmux kill-server`):
    /// said plainly instead of "I don't know the words" (add-scenarios).
    pub fn unlearned(&self, step: &str) -> Option<String> {
        let mut words = step.split_whitespace();
        let first = words.next()?;
        // Only what looks typed (`kill-server`, `-t`): "ssh settings" is left to the model.
        if !words.any(|w| w.contains('-')) {
            return None;
        }
        self.tools
            .iter()
            .find(|t| t.name == first && !t.forms.is_empty())
            .map(|t| t.name.clone())
    }

    /// Start learning `name`. False if it was already being learned.
    pub fn start(&mut self, name: &str) -> Result<bool, String> {
        if self.is_learning(name) {
            return Ok(false);
        }
        self.tools.push(LearnedTool {
            name: name.to_string(),
            forms: Vec::new(),
        });
        self.persist().map(|_| true)
    }

    /// Save a form for `name` (a tool being learned); a phrase taught again gets the new command.
    pub fn add_form(&mut self, name: &str, phrase: &str, command: &str) -> Result<(), String> {
        let Some(tool) = self.tools.iter_mut().find(|t| t.name == name) else {
            return Err(format!("I am not learning {name}"));
        };
        tool.forms.retain(|(p, _)| p != phrase);
        tool.forms.push((phrase.to_string(), command.to_string()));
        self.persist()
    }

    /// Save several forms for `name` at once (the commands found in its manual), writing the file
    /// once. A phrase taught again gets the new command.
    pub fn add_forms(&mut self, name: &str, forms: &[(String, String)]) -> Result<(), String> {
        let Some(tool) = self.tools.iter_mut().find(|t| t.name == name) else {
            return Err(format!("I am not learning {name}"));
        };
        for (phrase, command) in forms {
            tool.forms.retain(|(p, _)| p != phrase);
            tool.forms.push((phrase.clone(), command.clone()));
        }
        self.persist()
    }

    /// The saved forms of `name` that a new reading of its manual leaves out (improve-learned-
    /// tool-use): those running a subcommand in `skipped` (`tmux display-popup`, `gh auth
    /// token`) or an option in `flags` (`curl -O`), and not offered again in `offered`
    /// (commands). Forms that use neither, taught or learned, are never listed.
    pub fn left_out(
        &self,
        name: &str,
        skipped: &[String],
        flags: &[String],
        offered: &[String],
    ) -> Vec<(String, String)> {
        let Some(tool) = self.tools.iter().find(|t| t.name == name) else {
            return Vec::new();
        };
        tool.forms
            .iter()
            .filter(|(_, command)| !offered.contains(command))
            .filter(|(_, command)| {
                let args: Vec<&str> = command.split_whitespace().skip(1).collect();
                let joined = args.join(" ");
                let sub = skipped.iter().any(|s| {
                    !s.starts_with('-') && (joined == *s || joined.starts_with(&format!("{s} ")))
                });
                // `--remote-name=x` and `-O` alike.
                let flag = args.iter().any(|a| {
                    flags
                        .iter()
                        .any(|f| a.split('=').next() == Some(f.as_str()))
                });
                sub || flag
            })
            .cloned()
            .collect()
    }

    /// Forget these forms of `name` (and save once).
    pub fn remove_forms(&mut self, name: &str, forms: &[(String, String)]) -> Result<(), String> {
        let Some(tool) = self.tools.iter_mut().find(|t| t.name == name) else {
            return Ok(());
        };
        tool.forms.retain(|form| !forms.contains(form));
        self.persist()
    }

    /// Forget `name` and all its forms. False if it was not learned.
    pub fn remove(&mut self, name: &str) -> Result<bool, String> {
        let before = self.tools.len();
        self.tools.retain(|t| t.name != name);
        if self.tools.len() == before {
            return Ok(false);
        }
        self.cards.retain(|c| c.name != name);
        self.save_cards()?;
        self.persist().map(|_| true)
    }

    /// Write the file atomically (temporary file, then rename), as shortcuts do.
    fn persist(&self) -> Result<(), String> {
        let (Some(file), true) = (&self.file, self.save) else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        }
        let temp = file.with_extension("tmp");
        fs::write(&temp, render(&self.tools))
            .and_then(|_| fs::rename(&temp, file))
            .map_err(|e| format!("could not save {}: {e}", file.display()))
    }
}

/// What `SkillStore::closest` found.
#[derive(Debug, PartialEq)]
pub enum Closest {
    None,
    /// (phrase, command with its values filled in, the values)
    One(String, String, BTreeMap<String, String>),
    /// Commands that fit equally well.
    Several(Vec<String>),
}

/// A learned form `closest` considers: (words matched, twice for a word said exactly, words
/// missed, phrase, command as
/// learned, values from the request, request words that ask for another form, words said
/// exactly as the phrase says them).
type Candidate = (
    usize,
    usize,
    String,
    String,
    BTreeMap<String, String>,
    usize,
    usize,
);

/// How well a candidate fits, higher is better: phrase words matched, then fewer left
/// unmatched, then fewer words of other forms, then more of the request's values used, then
/// more words said exactly as the phrase says them.
#[allow(clippy::type_complexity)]
fn score(
    c: &Candidate,
) -> (
    usize,
    std::cmp::Reverse<usize>,
    std::cmp::Reverse<usize>,
    usize,
    usize,
) {
    (
        c.0,
        std::cmp::Reverse(c.1),
        std::cmp::Reverse(c.5),
        c.4.len(),
        c.6,
    )
}

/// The content words of `text`, each singular, with whether it was said in the plural
/// ("images" → ("image", true)).
fn surface_words(text: &str) -> Vec<(String, bool)> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '+'))
        .filter_map(|w| {
            let lower = w.trim_matches('-').to_ascii_lowercase();
            let one = crate::device::content_words(&lower).into_iter().next()?;
            let plural = one != lower;
            Some((one, plural))
        })
        .collect()
}

/// A request's words for matching learned forms: its content words, leaving out file names,
/// paths and addresses, whose parts are not words of the request ("show data.json as a table"
/// does not ask for `column json`).
fn request_words(step: &str) -> Vec<String> {
    let kept: Vec<&str> = step
        .split_whitespace()
        .filter(|w| {
            let w = w.trim_end_matches(['?', '!', ',', '.']);
            !(w.contains(['/', '~']) || w.contains('.'))
        })
        .collect();
    crate::device::content_words(&kept.join(" "))
}

/// The values a request gives a learned phrase with places (`jq raw output {text} in {file}`):
/// its words that are not the tool, not the phrase's own words (or words that ask for the same
/// action) and not small words ("in", "the"), in order. Their number must be the number of
/// places; if there are more, only words that look like values (with `.`, `/`, `~` or a digit,
/// or quoted) are used. Words of the tool's other phrases (`vocabulary`) and request verbs
/// (`NOT_VALUES`) are never values; a missing last `{dir}` is `.`. `None` if they do not fit.
fn request_values(
    step: &str,
    phrase: &str,
    tool: &str,
    vocabulary: &[String],
) -> Option<BTreeMap<String, String>> {
    let names: Vec<&str> = phrase
        .split_whitespace()
        .filter_map(crate::shortcuts::placeholder_word)
        .collect();
    let fixed: Vec<String> = phrase
        .split_whitespace()
        .filter(|w| crate::shortcuts::placeholder_word(w).is_none())
        .flat_map(crate::device::content_words)
        .map(|w| synonym(&w))
        .collect();
    let quoted = crate::quoting::extract(step).ok()?;
    let mut left: Vec<(String, bool)> = Vec::new();
    let mut after_name = false;
    for word in quoted.text.split_whitespace() {
        let real = quoted.values.iter().find(|(stand_in, _)| stand_in == word);
        if let Some((_, value)) = real {
            left.push((value.clone(), true));
            continue;
        }
        // The word after "named" or "called" is the value, even a small one ("named a").
        if std::mem::take(&mut after_name) {
            left.push((
                word.trim_end_matches(['?', '!', ',', '.']).to_string(),
                true,
            ));
            continue;
        }
        if matches!(word.to_ascii_lowercase().as_str(), "named" | "called") {
            after_name = true;
            continue;
        }
        let word = word.trim_end_matches(['?', '!', ',']);
        let word = if word.len() > 1 {
            word.trim_end_matches('.')
        } else {
            word
        };
        // The tool itself, even with digits that would make it look like a value (`base64`).
        if word.eq_ignore_ascii_case(tool) {
            continue;
        }
        let content = crate::device::content_words(word);
        let ordinary = word.chars().all(|c| c.is_ascii_alphabetic() || c == '-');
        let ours = content
            .iter()
            .all(|w| *w == tool || fixed.contains(&synonym(w)));
        if word.is_empty() || (ordinary && (content.is_empty() || ours)) {
            continue; // a small word, the tool, or one of the phrase's words
        }
        // A word of another of the tool's forms is not a value: it counts against this form
        // in `closest` (it has fewer of the request's words), instead of ruling out every form
        // (improve-learned-tool-use: "count repeated lines" fit neither `uniq -c` nor `-d`).
        if ordinary && content.iter().any(|w| vocabulary.contains(&synonym(w))) {
            continue;
        }
        // A verb of the request ("show data.json with jq …") is never a value.
        let asks = |w: &String| NOT_VALUES.iter().any(|n| synonym(n) == synonym(w));
        if ordinary && content.iter().all(asks) {
            continue;
        }
        let looks_like_value =
            word.contains(['.', '/', '~']) || word.chars().any(|c| c.is_ascii_digit());
        left.push((word.to_string(), looks_like_value));
    }
    // jq needs a filter: `.` is the whole file. Not when the request has a word that could be the
    // filter ("get name from data.json").
    let shape = |w: &str| ["pretty", "nice", "nicely", "format", "formatted"].contains(&w);
    if tool == "jq"
        && names.ends_with(&["text", "file"])
        && left.iter().all(|(w, value)| *value || shape(w))
    {
        left.retain(|(w, _)| !shape(w));
        if left.len() + 1 == names.len() {
            left.insert(left.len().saturating_sub(1), (".".to_string(), true));
        }
    }
    // Files are taken only from words that look like paths, when the request has any: "join
    // the lines of a.txt with paste" is never `paste join a.txt`, "dump a.txt as hex" never
    // `od a.txt hex` (add-value-learning). The other places take the other words, in order
    // ("search for todo in notes.txt" → pattern todo, file notes.txt).
    let path_like = |w: &str| w.contains(['.', '/', '~']);
    let is_file = |n: &str| n == "file" || n == "file2";
    if names.iter().any(|n| is_file(n)) && left.iter().any(|(w, _)| path_like(w)) {
        let files = names.iter().filter(|n| is_file(n)).count();
        // More path-like words than files (jq's `.name` filter, then data.json): the last ones
        // are the files, the others are ordinary values.
        let total = left.iter().filter(|(w, _)| path_like(w)).count();
        let mut skip = total.saturating_sub(files);
        let mut paths: Vec<String> = Vec::new();
        let mut others: Vec<(String, bool)> = Vec::new();
        for (w, value) in &left {
            if path_like(w) && skip == 0 {
                paths.push(w.clone());
            } else {
                if path_like(w) {
                    skip -= 1;
                }
                others.push((w.clone(), *value));
            }
        }
        paths.reverse();
        let rest = names.len() - files;
        // Every path has a place; other words beyond the places are left out if they are
        // ordinary words, as before.
        if paths.len() != files {
            return None;
        }
        if others.len() != rest {
            others.retain(|(_, value)| *value);
        }
        if others.len() != rest {
            return None;
        }
        others.reverse();
        let mut values = BTreeMap::new();
        for n in &names {
            let value = if is_file(n) {
                paths.pop()
            } else {
                others.pop().map(|(w, _)| w)
            };
            let value = value?;
            // "shuffle the lines of notes.txt" is not `shuf -n shuffle notes.txt`.
            if n.starts_with("count") && !value.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            values.insert(n.to_string(), value);
        }
        return Some(values);
    }
    // Numbers and web addresses are taken only from words that look like values: "count from 1
    // to 10 with seq" is `seq 1 10`, never `seq count 1 10` (add-value-learning).
    let shaped = names.iter().any(|n| n.starts_with("count") || *n == "url");
    // "from 0 to 10 by 5": the step is the middle one of three numbers (seq FIRST INCREMENT
    // LAST).
    if names == ["count", "count2", "count3"] {
        let words: Vec<&str> = step.split_whitespace().collect();
        let by = words.iter().position(|w| w.eq_ignore_ascii_case("by"));
        let step_by = by.and_then(|i| words.get(i + 1));
        let numbers: Vec<usize> = (0..left.len()).filter(|&i| left[i].1).collect();
        if let ([_, middle, last], Some(by)) = (numbers.as_slice(), step_by)
            && left[*last].0 == *by
        {
            left.swap(*middle, *last);
        }
    }
    let given = left.len();
    // "2 levels of docs": a number for the number, any word for the folder.
    let fits = left.len() == names.len()
        && names.iter().zip(&left).all(|(n, (w, value))| {
            if n.starts_with("count") {
                w.chars().all(|c| c.is_ascii_digit())
            } else {
                *value || *n != "url"
            }
        });
    if left.len() != names.len() || (shaped && !fits) {
        left.retain(|(_, value)| *value);
    }
    // A missing folder is the current one: "show only directories with tree" → `tree -d .`.
    // Not when the request had a word for it that was left out: "show the folders of src".
    if names.last() == Some(&"dir") && left.len() + 1 == names.len() && left.len() == given {
        left.push((".".to_string(), true));
    }
    (left.len() == names.len() && !names.is_empty()).then(|| {
        names
            .iter()
            .map(|n| n.to_string())
            .zip(left.into_iter().map(|(w, _)| w))
            .collect()
    })
}

/// The values of a learned command typed as it is (`jq -r .name data.json` for
/// `jq -r {text} {file}`): the fixed words must be equal, each place takes one word.
fn typed_values(step: &str, command: &str) -> Option<BTreeMap<String, String>> {
    if !command.contains('{') {
        return None;
    }
    let quoted = crate::quoting::extract(step).ok()?;
    let typed: Vec<&str> = quoted.text.split_whitespace().collect();
    let pattern: Vec<&str> = command.split_whitespace().collect();
    if typed.len() != pattern.len() {
        return None;
    }
    let mut values = BTreeMap::new();
    for (p, w) in pattern.iter().zip(&typed) {
        match crate::shortcuts::placeholder_word(p) {
            Some(name) => {
                let real = quoted
                    .values
                    .iter()
                    .find(|(stand_in, _)| stand_in == w)
                    .map_or(w.to_string(), |(_, v)| v.clone());
                values.insert(name.to_string(), real);
            }
            None if p == w => {}
            None => return None,
        }
    }
    Some(values)
}

/// Words that ask for the same action, read as the word a manual uses ("show" → "list").
const SYNONYMS: &[(&str, &[&str])] = &[
    (
        "list",
        &["show", "display", "see", "view", "get", "print", "what"],
    ),
    ("new", &["create", "make", "open", "start", "add"]),
    ("select", &["go", "switch", "focus", "choose", "pick"]),
    ("split", &["divide"]),
    ("next", &["following"]),
    // "does the session work exist" → `has-session` (tmux, and others' "has" checks).
    ("has", &["exist", "exists"]),
    ("previous", &["prior", "back"]),
    ("reverse", &["backward", "backwards", "descending"]),
    ("numeric", &["number", "numerical"]),
    ("repeat", &["duplicate"]),
    ("invert", &["without", "exclude", "excluding"]),
    // "what does hostnamectl say about my machine" → "Show system hostname …".
    ("system", &["machine", "computer"]),
    // "dedupe notes.txt" → `sort -u` ("duplicates" stays with "repeat" above: "show the
    // duplicate lines" is `uniq -d`); "wrap at 20 columns" → `fold -w`; "as hex" → `od -x`.
    ("unique", &["dedupe", "deduplicate", "distinct"]),
    ("width", &["column", "columns", "wide"]),
    ("hexadecimal", &["hex"]),
    // "show what is inside archive.tar" → `tar -t -f` ("list the contents of an archive").
    // (Singular: a phrase's words are made singular before they are compared.)
    ("content", &["inside", "contents"]),
    ("directory", &["folder"]),
    ("depth", &["level", "deep"]),
    ("auth", &["login"]),
];

/// A word as the matcher compares it: its stem, read through `SYNONYMS` ("showing" → "list").
fn synonym(word: &str) -> String {
    let word = stem(word);
    SYNONYMS
        .iter()
        .find(|(_, words)| words.iter().any(|w| stem(w) == word))
        .map_or(word, |(to, _)| stem(to))
}

/// A word without its ending, so that forms of one word compare equal (improve-learned-tool-use):
/// "numerically" = "numeric", "ignoring" = "ignore", "directories" = "directory", "repeated" =
/// "repeat". Both the request and the learned phrases are read this way, so a stem that is not a
/// real word ("ignor") does no harm. Short words are kept as they are.
pub(crate) fn stem(word: &str) -> String {
    let mut w = word.to_ascii_lowercase();
    // `content_words` made "directories" singular as "directorie".
    for (end, to) in [("ies", "y"), ("ie", "y")] {
        if w.len() > end.len() + 2 && w.ends_with(end) {
            w.truncate(w.len() - end.len());
            w.push_str(to);
        }
    }
    for (end, to) in [("ically", "ic"), ("ing", ""), ("ed", ""), ("ly", "")] {
        if w.len() >= end.len() + 4 && w.ends_with(end) {
            w.truncate(w.len() - end.len());
            w.push_str(to);
            break;
        }
    }
    if w.len() > 3 && w.ends_with('e') {
        w.pop();
    }
    w
}

/// Words too common in requests and manuals to tell one form from another ("show tree of src
/// with file sizes" is about sizes, not `tree all files are printed`).
fn generic(word: &str) -> bool {
    ["file", "line"].iter().any(|g| synonym(g) == word)
}

/// `step` with "and remove duplicates" read as "unique", if it says that.
fn without_duplicates(step: &str) -> Option<String> {
    let lower = step.to_ascii_lowercase();
    let at = ["and remove", "and drop", "without", "removing"]
        .iter()
        .find_map(|start| {
            [
                "duplicates",
                "the duplicates",
                "duplicate lines",
                "repeated lines",
            ]
            .iter()
            .find_map(|what| {
                let said = format!("{start} {what}");
                lower.find(&said).map(|i| (i, said.len()))
            })
        })?;
    // Lowercasing ASCII keeps every position.
    Some(format!("{}unique{}", &step[..at.0], &step[at.0 + at.1..]))
}

/// The word after "called" or "named" ("a new session called work"), when it is a name.
fn named_value(step: &str) -> Option<String> {
    let mut words = step.split_whitespace();
    words.find(|w| matches!(w.to_ascii_lowercase().as_str(), "called" | "named"))?;
    let name = words.next()?.trim_end_matches(['?', '!', ',', '.']);
    (!name.is_empty() && !name.starts_with(['"', '\''])).then(|| name.to_string())
}

/// Words that ask to change something: a learned form must say them (or a synonym) to fit.
const CHANGE_VERBS: &[&str] = &[
    "make",
    "create",
    "extract",
    "unpack",
    "pack",
    "compress",
    "decompress",
    "delete",
    "remove",
    "write",
    "install",
    "edit",
    "modify",
    "rename",
    "move",
    "copy",
    "append",
    // "stop all docker containers" is not `docker container ls`.
    "stop",
    "kill",
    "restart",
    "disconnect",
    "disable",
    "enable",
    "close",
    "reset",
    "upload",
    "send",
    "clean",
    "clear",
];

/// First words after which a learned tool's name names it ("list docker containers").
const REQUEST_VERBS: &[&str] = &[
    "show", "list", "display", "view", "print", "get", "run", "start", "stop", "open", "check",
    "find", "search", "count", "make", "create",
    // "dump a.txt as hex with od" is `od -x` ("select hexadecimal …"), not od's own form
    // ("dump files in octal and other formats") on "dump" alone.
    "dump",
];

/// Words that ask for something and are never a learned form's value ("show data.json with jq
/// in compact output" is not `jq -c show data.json`), as `synonym` reads them.
const NOT_VALUES: &[&str] = &[
    "list", "new", "find", "search", "look", "run", "give", "tell", "let", "line", "file",
    "content", "result", "only", "just", "also",
];

/// "1 form", "3 forms".
pub fn count_forms(n: usize) -> String {
    if n == 1 {
        "1 form".to_string()
    } else {
        format!("{n} forms")
    }
}

/// Where `program` is installed, from `PATH`.
pub(crate) fn installed_at(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|dir| program_in(&dir, program))
}

/// `program` in `dir` when it is one: any file was taken for a program before, so a `README.md`
/// that happens to sit in a PATH folder made "what's README.md" a question about a program
/// (found by the Windows release tests). On Unix a program is an executable file.
#[cfg(unix)]
fn program_in(dir: &std::path::Path, program: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let candidate = dir.join(program);
    let meta = std::fs::metadata(&candidate).ok()?;
    (meta.is_file() && meta.permissions().mode() & 0o111 != 0).then_some(candidate)
}

/// On Windows a program is the name with an executable extension (`jq.exe`), as the shell finds
/// it; a bare `jq` file is not one.
#[cfg(not(unix))]
fn program_in(dir: &std::path::Path, program: &str) -> Option<PathBuf> {
    ["exe", "com", "cmd", "bat"]
        .iter()
        .map(|ext| dir.join(format!("{program}.{ext}")))
        .find(|candidate| candidate.is_file())
}

/// The tool in "learn ssh", "learn the tool ssh", "learn tool ssh", "learn to use ssh", "learn
/// how to use ssh": exactly one word after the lead-in, so "learn about facebook" (a research
/// request) is not claimed. "learn about the tmux commands", "learn all tmux commands",
/// "learn nmap all the commands" (and the common typo "comands"): the tool's commands
/// (add-self-learning, add-tool-catalog-learning).
fn learn_target(step: &str) -> Option<Learning> {
    let rest = after_prefix(step.trim(), "learn")?;
    let rest = rest.trim().trim_end_matches(['?', '!', '.']);
    let words: Vec<&str> = rest.split_whitespace().collect();
    if let [lead @ .., name, "commands" | "comands" | "subcommands"] = words.as_slice() {
        let lead_in = matches!(
            lead,
            [] | ["the"] | ["about"] | ["about", "the"] | ["all"] | ["all", "the"] | ["all", "of"]
        );
        if lead_in && plain_name(name) {
            return Some(Learning {
                name: name.to_string(),
                commands_only: true,
            });
        }
    }
    if let [name, tail @ .., "commands" | "comands" | "subcommands"] = words.as_slice()
        && matches!(
            tail,
            [] | ["the"] | ["all"] | ["all", "the"] | ["all", "of"] | ["all", "of", "the"]
        )
        && plain_name(name)
    {
        return Some(Learning {
            name: name.to_string(),
            commands_only: true,
        });
    }
    let name = match words.as_slice() {
        [name] => *name,
        ["tool" | "to", name] => *name,
        ["the", "tool", name] | ["to", "use", name] | ["how", "to", "use", name] => *name,
        _ => return None,
    };
    plain_name(name).then(|| Learning {
        name: name.to_string(),
        commands_only: false,
    })
}

/// Natural `teach` requests with no `=` that ask Cyore to learn a whole tool instead of defining
/// one shortcut: e.g. "teach nmap all the comands", "teach nmap commands", "teach me nmap",
/// "teach all the nmap commands" (add-tool-catalog-learning).
pub(crate) fn teach_all_target(step: &str) -> Option<Learning> {
    let rest = after_prefix(step.trim(), "teach")?;
    if rest.contains('=') {
        return None;
    }
    let rest = rest.trim().trim_end_matches(['?', '!', '.']);
    let words: Vec<&str> = rest.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let refs: Vec<&str> = lower.iter().map(String::as_str).collect();
    // Optional audience word: "teach me ..." / "teach yourself ...".
    let body = match refs.as_slice() {
        ["me" | "us" | "yourself" | "myself", rest @ ..] => rest,
        all => all,
    };
    // "teach [me] nmap all the commands|comands|subcommands"
    if let [name, tail @ .., "commands" | "comands" | "subcommands"] = body
        && matches!(
            tail,
            [] | ["the"] | ["all"] | ["all", "the"] | ["all", "of"] | ["all", "of", "the"]
        )
        && plain_name(name)
        && dataset::learned::is_tool_name(name)
    {
        return Some(Learning {
            name: name.to_string(),
            commands_only: true,
        });
    }
    // "teach [me] all [the] nmap commands|comands|subcommands"
    if let [lead @ .., name, "commands" | "comands" | "subcommands"] = body
        && matches!(
            lead,
            ["the"] | ["all"] | ["all", "the"] | ["all", "of"] | ["about"] | ["about", "the"]
        )
        && plain_name(name)
        && dataset::learned::is_tool_name(name)
    {
        return Some(Learning {
            name: name.to_string(),
            commands_only: true,
        });
    }
    // "teach [me] [how to use | the tool] nmap" (only when a person/self word is present so bare
    // "teach something" still prints shortcut usage).
    if refs.len() != body.len()
        && let Some(name) = match body {
            [name] => Some(*name),
            ["tool", name] | ["the", "tool", name] | ["how", "to", "use", name] => Some(*name),
            _ => None,
        }
        && plain_name(name)
        && dataset::learned::is_tool_name(name)
    {
        return Some(Learning {
            name: name.to_string(),
            commands_only: false,
        });
    }
    None
}

/// "do you know tmux", "can you use tmux", "have you learned tmux", "do you know how to use
/// tmux": the program asked about (add-tool-flow). Only a plain name; the tool decides whether
/// it is one (installed or learned).
pub(crate) fn know_target(step: &str) -> Option<String> {
    let lower = step.trim().trim_end_matches(['?', '!', '.']).to_lowercase();
    let rest = [
        "do you know how to use ",
        "do you know about ",
        "do you know ",
        "can you use ",
        "can you run ",
        "can you work with ",
        "have you learned ",
        "have you learnt ",
        "are you able to use ",
        "do you understand ",
        "you know ",
    ]
    .iter()
    .find_map(|p| lower.strip_prefix(p))?;
    let name = rest.trim();
    let plain = !name.is_empty()
        && !name.contains(char::is_whitespace)
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && plain_name(name);
    plain.then(|| name.to_string())
}

/// A word that can be a tool's name here, not a word of a sentence ("learn about", "learn more").
fn plain_name(name: &str) -> bool {
    !matches!(name, "about" | "more" | "how" | "the" | "all")
}

/// What `learn …` asks for.
#[derive(Debug, PartialEq)]
pub(crate) struct Learning {
    name: String,
    /// "learn the tmux commands": read its manual only, no Wikipedia report first.
    commands_only: bool,
}

/// The forms to save from what a manual offers: each command found (`tmux list-sessions`),
/// asked with its words (`tmux list sessions`) or its short name (`tmux ls`). Each command must
/// pass the same checks as a form taught by hand (`learned_form_problem`, then the full safety
/// check with the form allowed); a phrase Cyore keeps for itself is left out.
pub fn manual_forms(
    tool: &str,
    found: &[crate::manual::Found],
    home: Option<&str>,
    existing: &[String],
) -> Vec<(String, String)> {
    let mut forms = Vec::new();
    for f in found {
        let command = crate::manual::command(tool, f);
        if learned_form_problem(&command).is_some() {
            continue;
        }
        let mut allowed = existing.to_vec();
        allowed.push(command.clone());
        // A form with values (`grep -i {pattern} {file}`) is checked as it would run, with a
        // plain value in each place.
        let mut sample = BTreeMap::new();
        let mut filled = command.clone();
        for word in command.split_whitespace() {
            if let Some(name) = word.strip_prefix('{').and_then(|w| w.strip_suffix('}')) {
                // A value of the kind the place takes (numbers and web addresses have a shape).
                let value = crate::shortcuts::sample_value(name);
                sample.insert(name.to_string(), value.to_string());
                filled = filled.replace(word, value);
            }
        }
        if check_with(&filled, &sample, home, &allowed).is_err() {
            continue;
        }
        let mut phrases = vec![crate::manual::phrase(tool, f)];
        if let Some(alias) = &f.alias {
            phrases.push(format!("{tool} {alias}"));
        }
        // What the manual says it does, as one more phrase (add-device-knowledge): more words
        // for `closest` to match ("which clients are attached to tmux"), and training sentences.
        // A form with values gets them after it, since a phrase must name them to fill them in
        // ("objdump print the symbol table entries of the file {file}": without it, "show the
        // symbols of /bin/ls" was `--show-all-symbols`).
        // Not for an option whose name says it: `version` and `ignore case` say it better.
        // An option whose name its description does not use is described too: `--dmesg`,
        // "Show only kernel messages" (journalctl).
        let option = f.sub.starts_with('-');
        let summary_words: Vec<String> = crate::device::content_words(&f.summary)
            .iter()
            .map(|w| stem(w))
            .collect();
        let cryptic = option
            && !crate::device::content_words(&f.words)
                .iter()
                .any(|w| summary_words.contains(&stem(w)));
        // An option with a number too: `shuf -n {count}` is `--head-count`, "output at most COUNT
        // lines".
        let numbered = option && f.args.contains("{count}");
        if let Some(described) =
            described(tool, &f.summary).filter(|_| !option || cryptic || numbered)
        {
            let places: Vec<&str> = f
                .words
                .split_whitespace()
                .filter(|w| crate::shortcuts::placeholder_word(w).is_some())
                .collect();
            if places.is_empty() {
                phrases.push(described);
            } else {
                phrases.push(format!("{described} {}", places.join(" ")));
            }
        }
        for phrase in phrases {
            let phrase = crate::shortcuts::normalise(&phrase);
            if crate::shortcuts::reserved(&phrase).is_none()
                && !forms.iter().any(|(p, _)| *p == phrase)
            {
                forms.push((phrase, command.clone()));
            }
        }
    }
    forms
}

/// A manual's one-sentence summary as a phrase: "tmux list all sessions managed by the
/// server". Plain lowercase words only (no `=`, `{` or punctuation that the skills file or a
/// placeholder would read), at most 12; a conditional ("If -a is given, …") is not a description.
pub(crate) fn described(tool: &str, summary: &str) -> Option<String> {
    let words: Vec<String> = summary
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .take(12)
        .collect();
    let conditional = matches!(
        words.first().map(String::as_str),
        Some("if" | "when" | "with")
    );
    // A negation says the opposite of its words: nl's `-p` "do not reset line numbers …" is not
    // what "show notes.txt with line numbers" asks for, and jq's "Don´t read any input at all"
    // lost its apostrophe word and read "read any input at all".
    let first_two: Vec<String> = summary
        .split_whitespace()
        .take(2)
        .map(|w| w.to_lowercase().replace(['´', '’', '\''], "'"))
        .collect();
    let negative = matches!(
        first_two.first().map(String::as_str),
        Some("don't" | "doesn't" | "never" | "not" | "no")
    ) || (matches!(first_two.first().map(String::as_str), Some("do" | "does"))
        && first_two.get(1).is_some_and(|w| w == "not"));
    (words.len() >= 2 && !conditional && !negative).then(|| format!("{tool} {}", words.join(" ")))
}

/// How to teach a tool, shown after `learn <tool>` when its manual gave no commands.
pub(crate) fn teaching_hint(name: &str) -> String {
    // The example is the one form nearly every program has; its real options are in its
    // manual, not invented here (the old examples, `--version` and `--info`, were wrong for
    // tmux: found in the add-tool-flow test).
    format!(
        "I'm ready to learn {name}. Say `learn {name}` again to read its manual, or teach me the
ways you use it, one at a time (its options: man {name}, or {name} --help), for example:
  teach {name} help = {name} --help
  teach <what you say> {{file}} = {name} <its options> {{file}}
Each command is checked when you teach it, and shown with y every time it runs; {name} may run
only in the forms you teach. A {{name}} in the phrase is a value you say each time: use the
dataset's names (file, dir, host, text, pattern, program, process) so the next `make release`
trains the model on it. `learned` lists what I know; `unlearn {name}` forgets it."
    )
}

/// `learn <tool>`, `learned`, `unlearn <tool>`.
pub struct LearnTool {
    pub skills: SharedSkills,
}

impl LearnTool {
    fn learn(&self, name: &str, commands_only: bool) -> Decision {
        if let Some(why) = not_learnable(name) {
            return Decision::Say(format!("I can't learn {name}: {why}."));
        }
        let mut skills = self.skills.borrow_mut();
        let saves = skills.saves();
        let started = match skills.start(name) {
            Ok(started) => started,
            Err(e) => return Decision::Say(format!("I couldn't start learning {name}: {e}.")),
        };
        drop(skills);
        let path = installed_at(name);
        let installed = match &path {
            Some(path) => format!("{name} is installed at {}.", path.display()),
            None => format!(
                "{name} is not installed on this computer: you can teach it now, but its commands will fail until you install it."
            ),
        };
        let session = if saves {
            ""
        } else {
            " (for this session only: nothing is saved in a dry run)"
        };
        let again = if started {
            String::new()
        } else {
            format!(" I was already learning {name}; new forms are added to the ones I know.")
        };
        let note = format!("{installed}{again}{session}");
        // Read about it first at its official site (shown, needs y: add-official-sources),
        // unless only its commands were asked for; then read its manual (shown, needs y) if it is
        // installed (add-self-learning).
        let research = (!commands_only).then(|| Box::new(crate::tools::tool_research(name)));
        Decision::Learn {
            tool: name.to_string(),
            research,
            read_manual: path.is_some(),
            note,
            then: None,
        }
    }

    /// The program in "do you know tmux", if Cyore has learned it or it is installed here.
    fn asked_about(&self, step: &str) -> Option<String> {
        let name = know_target(step)?;
        let learned = self.skills.borrow().tools().iter().any(|t| t.name == name);
        (learned || installed_at(&name).is_some()).then_some(name)
    }

    /// "do you know tmux": yes with a few of its commands, or "not yet" and the learn flow
    /// (research at its official site, then its manual, each shown and confirmed).
    fn do_you_know(&self, name: &str) -> Decision {
        let skills = self.skills.borrow();
        if let Some(tool) = skills
            .tools()
            .iter()
            .find(|t| t.name == name && !t.forms.is_empty())
        {
            // Count and show commands, not phrases: a command has several phrases (its words,
            // its short name, its description).
            let mut commands: Vec<&String> = Vec::new();
            let mut examples: Vec<String> = Vec::new();
            for (phrase, command) in &tool.forms {
                if !commands.contains(&command) {
                    commands.push(command);
                    if examples.len() < 4 {
                        examples.push(format!("  {phrase}  →  {command}"));
                    }
                }
            }
            let count = match commands.len() {
                1 => "1 command".to_string(),
                n => format!("{n} commands"),
            };
            return Decision::Say(format!(
                "Yes: I have learned {name} ({count}). For example:\n{}\nSay one in your own words; `learned` lists them all.",
                examples.join("\n")
            ));
        }
        drop(skills);
        if let Some(why) = not_learnable(name) {
            return Decision::Say(format!("{name} is not one I learn: {why}."));
        }
        match self.learn(name, false) {
            Decision::Learn {
                tool,
                research,
                read_manual,
                note,
                then,
            } => Decision::Learn {
                tool,
                research,
                read_manual,
                note: format!(
                    "Not yet, but I can learn it: I read about it first, then its manual. {note}"
                ),
                then,
            },
            other => other,
        }
    }

    fn list(&self) -> String {
        let skills = self.skills.borrow();
        if skills.tools().is_empty() {
            return "I haven't learned any tools yet. Type `learn <tool>` to start, e.g. learn ssh."
                .to_string();
        }
        let mut lines = Vec::new();
        for tool in skills.tools() {
            lines.push(format!(
                "{} ({})",
                tool.name,
                crate::skills::count_forms(tool.forms.len())
            ));
            for (phrase, command) in &tool.forms {
                lines.push(format!("  {phrase}  →  {command}"));
            }
        }
        lines.join("\n")
    }

    fn unlearn(&self, name: &str) -> String {
        match self.skills.borrow_mut().remove(name) {
            Ok(true) => format!("Forgot {name} and all its forms."),
            Ok(false) => format!("I haven't learned {name}."),
            Err(e) => format!("Forgot {name} for this session, but {e}."),
        }
    }
}

impl Tool for LearnTool {
    fn name(&self) -> &str {
        "learn"
    }
    fn help(&self) -> &str {
        "learn <tool>: read about a new tool, then teach me its commands (learned, unlearn <tool>)"
    }
    fn claims(&self, step: &str) -> bool {
        learn_target(step).is_some()
            || teach_all_target(step).is_some()
            || self.asked_about(step).is_some()
            || is_word(step, &["learned", "learned tools"])
            || after_prefix(step.trim(), "unlearn").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        if let Some(learning) = learn_target(step).or_else(|| teach_all_target(step)) {
            return self.learn(&learning.name, learning.commands_only);
        }
        if let Some(name) = self.asked_about(step) {
            return self.do_you_know(&name);
        }
        if let Some(rest) = after_prefix(step.trim(), "unlearn") {
            return Decision::Say(self.unlearn(rest.trim()));
        }
        Decision::Say(self.list())
    }
}

/// Claims a step that matches a learned phrase and proposes its command.
pub struct SkillTool {
    pub skills: SharedSkills,
}

impl Tool for SkillTool {
    fn name(&self) -> &str {
        "skill"
    }
    fn help(&self) -> &str {
        "<a learned phrase>: run a learned tool's command (you confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        let skills = self.skills.borrow();
        skills.lookup(step).is_some()
            || skills.pattern_search(step).is_some()
            || skills.closest(step) != Closest::None
            || skills.unlearned(step).is_some()
    }
    /// Sure when one learned form fits (add-multi-task): "start a session named dev, create
    /// a window in dev" fits several, so it may be split into tasks.
    fn sure(&self, step: &str) -> bool {
        let skills = self.skills.borrow();
        skills.lookup(step).is_some()
            || skills.pattern_search(step).is_some()
            || skills.fits_alone(step)
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let skills = self.skills.borrow();
        if let Some((tool, phrase, command, slots)) =
            skills.lookup(step).or_else(|| skills.pattern_search(step))
        {
            return Decision::Propose(Proposal {
                command,
                slots,
                why: format!("learned {tool}: \"{phrase}\""),
            });
        }
        match skills.closest(step) {
            Closest::One(phrase, command, slots) => {
                let unused = skills.unused(step, &phrase, &slots);
                let but = if unused.is_empty() {
                    String::new()
                } else {
                    format!(", but it does nothing for: {}", unused.join(", "))
                };
                Decision::Propose(Proposal {
                    command,
                    slots,
                    why: format!("learned: closest to \"{phrase}\"{but}"),
                })
            }
            Closest::Several(commands) => Decision::Say(format!(
                "Which one do you mean? {} (type it, or say it in other words).",
                commands
                    .iter()
                    .map(|c| format!("`{c}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Closest::None => {
                Decision::Say(match (skills.unlearned(step), skills.named_tool(step)) {
                    (Some(tool), _) => format!(
                        "`{step}` is not one of the {tool} commands I learned, so I won't run it. `learned` lists them; to add it, teach it: teach <your phrase> = {step}"
                    ),
                    (None, Some(tool)) => skills.no_fit(&tool, step),
                    (None, None) => "That is not a learned phrase.".to_string(),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in a PATH folder is a program only when it can run (an executable on Unix, a
    /// `.exe`/`.cmd`/… on Windows): never a README.
    #[test]
    fn test_program_in_needs_a_program() {
        let dir = std::env::temp_dir().join(format!("cyore-program-in-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("readme.md"), "not a program").unwrap();
        assert_eq!(program_in(&dir, "readme.md"), None);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let tool = dir.join("mytool");
            std::fs::write(&tool, "#!/bin/sh\n").unwrap();
            assert_eq!(program_in(&dir, "mytool"), None, "not executable yet");
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(program_in(&dir, "mytool"), Some(tool));
        }
        #[cfg(not(unix))]
        {
            std::fs::write(dir.join("mytool.exe"), "").unwrap();
            assert_eq!(program_in(&dir, "mytool"), Some(dir.join("mytool.exe")));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_teach_all_target() {
        for (step, name, commands_only) in [
            ("teach nmap all the comands", "nmap", true),
            ("teach nmap all the commands", "nmap", true),
            ("teach nmap commands", "nmap", true),
            ("teach all the nmap commands", "nmap", true),
            ("teach me nmap", "nmap", false),
            ("teach me nmap all the comands", "nmap", true),
            ("teach me how to use sqlmap", "sqlmap", false),
        ] {
            assert_eq!(
                teach_all_target(step),
                Some(Learning {
                    name: name.to_string(),
                    commands_only,
                }),
                "{step}"
            );
        }
        for nope in [
            "teach nmap version = nmap -V",
            "teach deploy site = git push",
            "teach something",
            "teach me how to cook pasta",
        ] {
            assert_eq!(teach_all_target(nope), None, "{nope}");
        }
    }

    fn store() -> SharedSkills {
        Rc::new(RefCell::new(SkillStore::load(None, false).0))
    }

    #[test]
    fn test_learn_target() {
        for (step, name, commands_only) in [
            ("learn ssh", "ssh", false),
            ("learn the tool tree", "tree", false),
            ("learn to use jq", "jq", false),
            ("learn tool ssh", "ssh", false),
            ("learn how to use tmux", "tmux", false),
            ("learn about the tmux commands", "tmux", true),
            ("learn the tmux commands", "tmux", true),
            ("learn all tmux commands.", "tmux", true),
            ("learn nmap all the comands", "nmap", true),
            ("learn tmux subcommands", "tmux", true),
        ] {
            let expected = Learning {
                name: name.to_string(),
                commands_only,
            };
            assert_eq!(learn_target(step), Some(expected), "{step}");
        }
        for step in [
            "learn about facebook",
            "learn more about rust",
            "learn",
            "learned",
            "learn about the commands",
            "learn more about tmux commands",
            "learn how to write commands",
        ] {
            assert_eq!(learn_target(step), None, "{step}");
        }
    }

    #[test]
    fn test_learn_refuses_never_learnable() {
        let skills = store();
        let tool = LearnTool {
            skills: skills.clone(),
        };
        match tool.decide("learn bash", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("can never be learned"), "{text}"),
            other => panic!("{other:?}"),
        }
        assert!(!skills.borrow().is_learning("bash"));
    }

    #[test]
    fn test_learn_reads_then_hints() {
        let skills = store();
        let tool = LearnTool {
            skills: skills.clone(),
        };
        match tool.decide("learn ssh", &Memory::default()) {
            Decision::Learn { tool, research, .. } => {
                assert_eq!(tool, "ssh");
                // Its official site (where its package names one), else a web search for it;
                // never Wikipedia (add-official-sources).
                let Decision::ReadTool { tool, first } = *research.unwrap() else {
                    panic!("not ReadTool")
                };
                assert_eq!(tool, "ssh");
                match *first {
                    Decision::Report { proposal, .. } => {
                        assert!(
                            !proposal.command.contains("wikipedia"),
                            "{}",
                            proposal.command
                        );
                    }
                    Decision::WebSearch { query, .. } => assert_eq!(query, "ssh official site"),
                    other => panic!("{other:?}"),
                }
            }
            other => panic!("{other:?}"),
        }
        // Only its commands: no reading about it first.
        match tool.decide("learn the ssh commands", &Memory::default()) {
            Decision::Learn { research, .. } => assert!(research.is_none()),
            other => panic!("{other:?}"),
        }
        assert!(skills.borrow().is_learning("ssh"));
        match tool.decide("learned", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("ssh (0 forms)"), "{text}"),
            other => panic!("{other:?}"),
        }
        match tool.decide("unlearn ssh", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("Forgot ssh")),
            other => panic!("{other:?}"),
        }
        assert!(!skills.borrow().is_learning("ssh"));
    }

    #[test]
    fn test_described() {
        assert_eq!(
            described("tmux", "List all clients attached to the server.").as_deref(),
            Some("tmux list all clients attached to the server")
        );
        assert_eq!(described("tmux", "If -a is given, list all panes."), None);
        assert_eq!(
            described("x", "Set {a} = b, then (c).").as_deref(),
            Some("x set a b then c")
        );
        assert_eq!(described("x", "Go."), None);
    }

    #[test]
    fn test_closest_form() {
        let skills = store();
        skills.borrow_mut().start("tmux").unwrap();
        let forms: Vec<(String, String)> = [
            ("tmux list sessions", "tmux list-sessions"),
            ("tmux ls", "tmux list-sessions"),
            ("tmux list windows", "tmux list-windows"),
            ("tmux new session", "tmux new-session"),
            ("tmux new window", "tmux new-window"),
            ("tmux next window", "tmux next-window"),
            ("tmux list clients", "tmux list-clients"),
            (
                "tmux list all clients attached to the server",
                "tmux list-clients",
            ),
            ("tmux switch client", "tmux switch-client"),
            ("tmux attach {text}", "tmux attach -t {text}"),
        ]
        .iter()
        .map(|(p, c)| (p.to_string(), c.to_string()))
        .collect();
        skills.borrow_mut().add_forms("tmux", &forms).unwrap();
        let skills = skills.borrow();
        let one = |step: &str| match skills.closest(step) {
            Closest::One(_, command, _) => command,
            other => panic!("{step}: {other:?}"),
        };
        assert_eq!(one("show my tmux sessions"), "tmux list-sessions");
        assert_eq!(one("start a new tmux session"), "tmux new-session");
        assert_eq!(one("open another tmux window"), "tmux new-window");
        assert_eq!(one("go to the next tmux window"), "tmux next-window");
        // A description phrase counts too.
        assert_eq!(
            one("which clients are attached to tmux"),
            "tmux list-clients"
        );
        // The plural asks for the listing (improve-learned-tool-use) …
        assert_eq!(one("tmux windows"), "tmux list-windows");
        // … one window fits two equally: ask which.
        assert_eq!(
            skills.closest("tmux window"),
            Closest::Several(vec![
                "tmux new-window".to_string(),
                "tmux next-window".to_string()
            ])
        );
        // No tool named, a question, or nothing in common: not claimed.
        assert_eq!(skills.closest("show my sessions"), Closest::None);
        assert_eq!(skills.closest("what is tmux"), Closest::None);
        assert_eq!(skills.closest("tell me about tmux sessions"), Closest::None);
        // A question that asks tmux, not about it, is a request (improve-learned-tool-use).
        assert_eq!(one("which sessions does tmux have"), "tmux list-sessions");
        assert_eq!(
            one("what are my sessions according to tmux"),
            "tmux list-sessions"
        );
        assert_eq!(skills.source_tool("what is tmux"), None);
        assert_eq!(skills.source_tool("what is the tmux"), None);
        assert_eq!(skills.closest("tmux banana"), Closest::None);
    }

    #[test]
    fn test_manual_forms_are_checked() {
        let found = |sub: &str, alias: Option<&str>| crate::manual::Found {
            sub: sub.to_string(),
            words: sub.replace('-', " "),
            args: sub.to_string(),
            alias: alias.map(str::to_string),
            summary: "Does something.".to_string(),
        };
        let forms = manual_forms(
            "tmux",
            &[
                found("list-sessions", Some("ls")),
                found("new-window", None),
            ],
            None,
            &[],
        );
        assert_eq!(
            forms,
            [
                (
                    "tmux list sessions".to_string(),
                    "tmux list-sessions".to_string()
                ),
                ("tmux ls".to_string(), "tmux list-sessions".to_string()),
                (
                    "tmux does something".to_string(),
                    "tmux list-sessions".to_string()
                ),
                // The same description again is not a second phrase: a phrase means one command.
                ("tmux new window".to_string(), "tmux new-window".to_string()),
            ]
        );
        // A program that can never be learned gets nothing from its manual.
        assert!(manual_forms("bash", &[found("history", None)], None, &[]).is_empty());
        // Nor does one Cyore already knows (it is on the allowlist).
        assert!(manual_forms("git", &[found("status", None)], None, &[]).is_empty());
    }

    #[test]
    fn test_skill_tool_uses_forms() {
        let skills = store();
        skills.borrow_mut().start("ssh").unwrap();
        skills
            .borrow_mut()
            .add_form("ssh", "ssh settings for {host}", "ssh -G {host}")
            .unwrap();
        let tool = SkillTool {
            skills: skills.clone(),
        };
        assert!(tool.claims("ssh settings for myserver"));
        assert!(!tool.claims("ssh settings"));
        match tool.decide("ssh settings for myserver", &Memory::default()) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "ssh -G myserver");
                assert_eq!(p.slots.get("host").map(String::as_str), Some("myserver"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(skills.borrow().forms(), ["ssh -G {host}"]);
    }

    #[test]
    fn test_pattern_search() {
        let mut skills = SkillStore::load(None, false).0;
        skills.start("rg").unwrap();
        let forms = [
            (
                "rg recursively search {pattern} in {file}",
                "rg {pattern} {file}",
            ),
            (
                "rg ignore case {pattern} in {file}",
                "rg -i {pattern} {file}",
            ),
        ];
        let forms: Vec<(String, String)> = forms
            .iter()
            .map(|(p, c)| (p.to_string(), c.to_string()))
            .collect();
        skills.add_forms("rg", &forms).unwrap();
        let got = |step: &str| {
            skills
                .pattern_search(step)
                .map(|(_, _, command, _)| command)
        };
        for (step, want) in [
            ("do a fast search with regex for T.DO in src", "rg T.DO src"),
            ("fast regex search for TODO", "rg TODO ."),
            ("find every TODO in src quickly", "rg TODO src"),
            ("search files for TODO with rg", "rg TODO ."),
            ("search for fast in notes.txt with rg", "rg fast notes.txt"),
            (
                "quickly find TODO in the src folder ignoring case",
                "rg -i TODO src",
            ),
        ] {
            assert_eq!(got(step).as_deref(), Some(want), "{step}");
        }
        for not in [
            "search for TODO in src",
            "how fast is my disk",
            "fast search for TODO in rust files",
            "what is a regex search",
            "find TODO in src with rg sorted by date",
            "search for \"call bank\" in notes.txt with rg",
        ] {
            assert_eq!(got(not), None, "{not}");
        }
    }

    #[test]
    fn test_store_saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("cyore-skills-{}", std::process::id()));
        let file = dir.join("skills.txt");
        let (mut s, _) = SkillStore::load(Some(file.clone()), true);
        s.start("ssh").unwrap();
        s.add_form("ssh", "ssh version", "ssh -V").unwrap();
        let (loaded, warnings) = SkillStore::load(Some(file), true);
        assert!(warnings.is_empty());
        assert_eq!(loaded.forms(), ["ssh -V"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_forms_with_values() {
        let skills = store();
        {
            let mut s = skills.borrow_mut();
            s.start("jq").unwrap();
            s.add_forms(
                "jq",
                &[
                    (
                        "jq raw output {text} in {file}".into(),
                        "jq -r {text} {file}".into(),
                    ),
                    (
                        "jq raw input {text} in {file}".into(),
                        "jq -R {text} {file}".into(),
                    ),
                    (
                        "jq compact output {text} in {file}".into(),
                        "jq -c {text} {file}".into(),
                    ),
                    ("jq version".into(), "jq -V".into()),
                ],
            )
            .unwrap();
        }
        let s = skills.borrow();
        let values = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        // In other words: the values are the request's other words, in order.
        assert_eq!(
            s.closest("jq raw output of .name in data.json"),
            Closest::One(
                "jq raw output {text} in {file}".into(),
                "jq -r .name data.json".into(),
                values(&[("text", ".name"), ("file", "data.json")])
            )
        );
        assert_eq!(
            s.closest("show the compact output of . for ~/x/data.json with jq"),
            Closest::One(
                "jq compact output {text} in {file}".into(),
                "jq -c . ~/x/data.json".into(),
                values(&[("text", "."), ("file", "~/x/data.json")])
            )
        );
        // No filter: `.`, the whole file.
        assert_eq!(
            s.closest("jq raw output data.json"),
            Closest::One(
                "jq raw output {text} in {file}".into(),
                "jq -r . data.json".into(),
                values(&[("text", "."), ("file", "data.json")])
            )
        );
        // The learned command typed with its values.
        let (_, _, command, slots) = s.lookup("jq -r .name data.json").expect("typed");
        assert_eq!(command, "jq -r .name data.json");
        assert_eq!(slots, values(&[("text", ".name"), ("file", "data.json")]));
        assert!(s.lookup("jq -x .name data.json").is_none());
        // Option-injection checks are disabled; `check_with` parses the arguments as given.
        let forms = s.forms();
        let parsed = crate::safety::check_with(
            "jq -r --arg data.json",
            &values(&[("text", "--arg"), ("file", "data.json")]),
            None,
            &forms,
        );
        assert!(parsed.is_ok());
    }

    #[test]
    fn test_know_target() {
        for (step, name) in [
            ("do you know tmux", "tmux"),
            ("Do you know about tmux?", "tmux"),
            ("can you use jq", "jq"),
            ("have you learned tmux", "tmux"),
            ("do you know how to use tmux", "tmux"),
        ] {
            assert_eq!(know_target(step).as_deref(), Some(name), "{step}");
        }
        for step in [
            "do you know the time",
            "do you know what time it is",
            "can you use it all",
        ] {
            assert_eq!(know_target(step), None, "{step}");
        }
    }

    #[test]
    fn test_no_dataset_sentence_asks_about_a_tool() {
        use dataset::catalog::INTENTS;
        use dataset::grammar::expand;
        let mut wrong = Vec::new();
        for intent in INTENTS {
            let mut sentences: Vec<String> = intent.dev.iter().map(|s| s.to_string()).collect();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            for sentence in sentences.iter().filter(|s| !s.contains('{')) {
                if let Some(name) = know_target(sentence) {
                    wrong.push(format!("{}: {sentence} → {name}", intent.name));
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// A store with these learned forms, (tool, phrase, command).
    fn learned(forms: &[(&str, &str, &str)]) -> SharedSkills {
        let skills = store();
        for (tool, phrase, command) in forms {
            let mut store = skills.borrow_mut();
            store.start(tool).unwrap(); // false when already started
            store.add_form(tool, phrase, command).unwrap();
        }
        skills
    }

    #[test]
    fn test_everyday_tools() {
        let skills = learned(&[
            ("tmux", "tmux new session", "tmux new-session -d"),
            (
                "tmux",
                "tmux new session named {text}",
                "tmux new-session -d -s {text}",
            ),
            ("dig", "dig dns lookup utility {text}", "dig {text}"),
            (
                "seq",
                "seq print sequence numbers {count} {count2} {count3}",
                "seq {count} {count2} {count3}",
            ),
            ("sort", "sort sort lines text files {file}", "sort {file}"),
            ("sort", "sort unique {file}", "sort -u {file}"),
            ("tree", "tree all files are printed {dir}", "tree -a {dir}"),
            (
                "tree",
                "tree max display depth of the directory tree {count} {dir}",
                "tree -L {count} {dir}",
            ),
            (
                "jq",
                "jq command line json processor {text} in {file}",
                "jq {text} {file}",
            ),
            ("jq", "jq sort keys {text} in {file}", "jq -S {text} {file}"),
            (
                "rg",
                "rg recursively search {pattern} in {file}",
                "rg {pattern} {file}",
            ),
            (
                "rg",
                "rg files with matches {pattern} in {file}",
                "rg -l {pattern} {file}",
            ),
            (
                "rg",
                "rg count {pattern} in {file}",
                "rg -c {pattern} {file}",
            ),
            (
                "sha1sum",
                "sha1sum print checksums {file}",
                "sha1sum {file}",
            ),
        ]);
        let tool = SkillTool {
            skills: skills.clone(),
        };
        let ask = |step: &str| match tool.decide(step, &Memory::default()) {
            Decision::Propose(p) => (p.command, p.why),
            other => (String::new(), format!("{other:?}")),
        };
        for (request, command) in [
            (
                "start a new tmux session called work",
                "tmux new-session -d -s work",
            ),
            ("count from 0 to 10 by 5 with seq", "seq 0 5 10"),
            ("sort names.txt and remove duplicates", "sort -u names.txt"),
            ("show the tree of docs", ""),
            ("pretty print data.json with jq", "jq . data.json"),
            ("get .name from data.json with jq", "jq .name data.json"),
            ("sort the keys of data.json with jq", "jq -S . data.json"),
            (
                "list files containing budget in docs with rg",
                "rg -l budget docs",
            ),
            (
                "count how many lines have ana in names.txt with rg",
                "rg -c ana names.txt",
            ),
        ] {
            assert_eq!(ask(request).0, command, "{request}");
        }
        for (request, command) in [
            (
                "which files have budget in docs, use rg",
                "rg -l budget docs",
            ),
            ("show 2 levels of docs with tree", "tree -L 2 docs"),
            ("show 1 level of docs with tree", "tree -L 1 docs"),
            ("stop the tmux session", ""),
            ("get name from data.json with jq", "jq name data.json"),
        ] {
            assert_eq!(ask(request).0, command, "{request}");
        }
        let shuf = learned(&[
            (
                "shuf",
                "shuf output at most count lines {count} {file}",
                "shuf -n {count} {file}",
            ),
            (
                "shuf",
                "shuf generate random permutations {file}",
                "shuf {file}",
            ),
        ]);
        for (request, form) in [
            ("shuffle the lines of notes.txt with shuf", "shuf notes.txt"),
            (
                "pick 2 random lines from notes.txt with shuf",
                "shuf -n 2 notes.txt",
            ),
        ] {
            let Closest::One(_, command, _) = shuf.borrow().closest(request) else {
                panic!("{request}");
            };
            assert_eq!(command, form);
        }
        // Words the command does nothing with are said before the y.
        let why = ask("get the mail servers of example.com with dig").1;
        assert!(why.ends_with("does nothing for: mail, server"), "{why}");
        assert_eq!(
            skills
                .borrow()
                .with_program_names("get the sha1 of names.txt"),
            "get the sha1sum of names.txt"
        );
    }

    #[test]
    fn test_described_as() {
        let skills = learned(&[
            ("eza", "eza mounts {file}", "eza -M {file}"),
            ("eza", "eza all {file}", "eza -a {file}"),
        ]);
        let flag = |short: &str, long: &str, summary: &str| crate::cards::Flag {
            names: vec![short.into(), long.into()],
            value: false,
            summary: summary.into(),
        };
        skills.borrow_mut().cards.push(crate::cards::Card {
            name: "eza".into(),
            flags: vec![
                flag("-M", "--mounts", "Show mount details"),
                flag("-a", "--all", "Show hidden and dot files."),
            ],
            ..Default::default()
        });
        let skills = skills.borrow();
        let Closest::One(why, command, _) = skills.closest("list docs/ with hidden files with eza")
        else {
            panic!("no command");
        };
        assert_eq!(command, "eza -a docs/");
        assert_eq!(why, "Show hidden and dot files.");
        // Nothing about mounts was said, and "deleted" is in no description.
        for request in [
            "list docs/ with details with eza",
            "list deleted files in docs/ with eza",
        ] {
            assert_eq!(skills.closest(request), Closest::None, "{request}");
        }
    }

    #[test]
    fn test_stems() {
        for (a, b) in [
            ("numerically", "numeric"),
            ("ignoring", "ignore"),
            ("directory", "directory"),
            ("repeated", "repeat"),
            ("reversed", "reverse"),
        ] {
            assert_eq!(stem(a), stem(b), "{a} {b}");
        }
        // `content_words` makes "directories" "directorie".
        assert_eq!(stem("directorie"), stem("directory"));
        assert_eq!(synonym("showing"), "list");
    }

    /// Plain-English requests from the owner's 31-tool test (improve-learned-tool-use).
    #[test]
    fn test_closest_in_plain_words() {
        let skills = learned(&[
            ("sort", "sort numeric sort {file}", "sort -n {file}"),
            ("sort", "sort general numeric sort {file}", "sort -g {file}"),
            ("sort", "sort reverse {file}", "sort -r {file}"),
            ("uniq", "uniq count {file}", "uniq -c {file}"),
            ("uniq", "uniq repeated {file}", "uniq -d {file}"),
            (
                "rg",
                "rg ignore case {pattern} in {file}",
                "rg -i {pattern} {file}",
            ),
            (
                "rg",
                "rg invert match {pattern} in {file}",
                "rg -v {pattern} {file}",
            ),
            ("tree", "tree list directories only {dir}", "tree -d {dir}"),
            ("tree", "tree all files are printed {dir}", "tree -a {dir}"),
            ("tree", "tree print the size of each {dir}", "tree -s {dir}"),
            (
                "jq",
                "jq compact output {text} in {file}",
                "jq -c {text} {file}",
            ),
            ("base64", "base64 decode {file}", "base64 -d {file}"),
            (
                "fold",
                "fold width {count} in {file}",
                "fold -w {count} {file}",
            ),
            ("fold", "fold wrap each input line {file}", "fold {file}"),
            (
                "od",
                "od select hexadecimal 2-byte units {file}",
                "od -x {file}",
            ),
            ("od", "od dump files octal other {file}", "od {file}"),
            (
                "tar",
                "tar list contents archive {file}",
                "tar -t -f {file}",
            ),
            (
                "diff",
                "diff side by side {file} {file2}",
                "diff -y {file} {file2}",
            ),
        ]);
        let skills = skills.borrow();
        let one = |step: &str| match skills.closest(step) {
            Closest::One(_, command, _) => command,
            other => panic!("{step}: {other:?}"),
        };
        assert_eq!(one("sort notes.txt numerically"), "sort -n notes.txt");
        assert_eq!(
            one("wrap notes.txt at 20 columns with fold"),
            "fold -w 20 notes.txt"
        );
        assert_eq!(one("dump a.txt as hex with od"), "od -x a.txt");
        assert_eq!(
            one("show what is inside archive.tar using tar"),
            "tar -t -f archive.tar"
        );
        // A request to make something is not a form that only lists ("make a tar archive of
        // src" is not `tar -t -f src`).
        assert!(matches!(
            skills.closest("make a tar archive of src"),
            Closest::None
        ));
        // A description that says "do not" is no phrase.
        assert_eq!(
            described("nl", "do not reset line numbers for each section"),
            None
        );
        assert_eq!(described("jq", "Don´t read any input at all."), None);
        assert_eq!(
            one("sort notes.txt in reverse with sort"),
            "sort -r notes.txt"
        );
        assert_eq!(
            one("search for todo in notes.txt with rg ignoring case"),
            "rg -i todo notes.txt"
        );
        assert_eq!(one("show only directories with tree"), "tree -d .");
        assert_eq!(one("show tree of src with file sizes"), "tree -s src");
        assert_eq!(
            one("decode encoded.txt with base64"),
            "base64 -d encoded.txt"
        );
        assert_eq!(
            one("use rg to find lines without apple in notes.txt"),
            "rg -v apple notes.txt"
        );
        // A number said is a number used (add-value-learning).
        let journal = learned(&[
            (
                "journalctl",
                "journalctl lines {count}",
                "journalctl -n {count}",
            ),
            (
                "journalctl",
                "journalctl show entries from all available journals",
                "journalctl -m",
            ),
            (
                "journalctl",
                "journalctl show only kernel messages",
                "journalctl -k",
            ),
        ]);
        let pick = |step: &str| match journal.borrow().closest(step) {
            Closest::One(_, command, _) => command,
            other => panic!("{step}: {other:?}"),
        };
        assert_eq!(
            pick("show the last 20 journal lines with journalctl"),
            "journalctl -n 20"
        );
        assert_eq!(
            pick("show kernel messages with journalctl"),
            "journalctl -k"
        );
        assert_eq!(
            journal
                .borrow()
                .closest("show 3 kernel messages with journalctl"),
            Closest::None
        );
        let tar = learned(&[("tar", "tar give this help list and exit", "tar --help")]);
        assert_eq!(
            tar.borrow()
                .closest("list the files in archive.tar with tar"),
            Closest::None
        );
        assert_eq!(
            one("show only duplicate lines in notes.txt with uniq"),
            "uniq -d notes.txt"
        );
        assert_eq!(
            one("compare a.txt and b.txt with diff side by side"),
            "diff -y a.txt b.txt"
        );
        // Words of two forms: the one that says the request's first word.
        assert_eq!(
            one("count repeated lines in notes.txt with uniq"),
            "uniq -c notes.txt"
        );
        // A verb is not a value: never `jq -c show data.json`.
        assert_eq!(
            one("show data.json with jq in compact output"),
            "jq -c . data.json"
        );
    }

    #[test]
    fn test_named_tool() {
        let skills = learned(&[
            ("gzip", "gzip version", "gzip -V"),
            ("docker", "docker help", "docker --help"),
            ("sort", "sort reverse {file}", "sort -r {file}"),
        ]);
        let skills = skills.borrow();
        let named = |step: &str| skills.named_tool(step);
        assert_eq!(
            named("compress notes.txt with gzip").as_deref(),
            Some("gzip")
        );
        assert_eq!(named("gzip notes.txt").as_deref(), Some("gzip"));
        assert_eq!(named("show docker images").as_deref(), Some("docker"));
        assert_eq!(named("make a gzip file of src").as_deref(), Some("gzip"));
        assert_eq!(named("sort notes.txt numerically").as_deref(), Some("sort"));
        // Questions about it, and words that are not where a tool is named.
        assert_eq!(named("what is gzip"), None);
        assert_eq!(named("learn gzip"), None);
        assert_eq!(named("files sorted by gzip size"), None);
        assert_eq!(named("compress notes.txt with zstd"), None);
    }

    /// Relearning offers to forget saved forms the manual now leaves out, never taught ones.
    #[test]
    fn test_left_out() {
        let skills = learned(&[
            ("tmux", "tmux display popup", "tmux display-popup"),
            ("tmux", "tmux list sessions", "tmux list-sessions"),
            ("tmux", "my popup", "tmux display-popup -E htop"),
            ("curl", "curl remote name {url}", "curl -O {url}"),
            ("curl", "curl {url}", "curl {url}"),
        ]);
        let skipped = vec!["display-popup".to_string(), "--remote-name".to_string()];
        let flags = vec!["-O".to_string(), "--remote-name".to_string()];
        let tmux = skills.borrow().left_out("tmux", &skipped, &flags, &[]);
        assert_eq!(tmux.len(), 2);
        assert!(
            tmux.iter()
                .all(|(_, c)| c.starts_with("tmux display-popup"))
        );
        let curl = skills.borrow().left_out("curl", &skipped, &flags, &[]);
        assert_eq!(
            curl,
            [(
                "curl remote name {url}".to_string(),
                "curl -O {url}".to_string()
            )]
        );
        // Offered again (the rules did not change for it): kept.
        let offered = vec!["curl -O {url}".to_string()];
        assert!(
            skills
                .borrow()
                .left_out("curl", &skipped, &flags, &offered)
                .is_empty()
        );
    }

    #[test]
    fn test_no_fit_lists_what_was_learned() {
        let skills = learned(&[("curl", "curl version", "curl -V")]);
        let text = skills
            .borrow()
            .no_fit("curl", "download https://example.com with curl");
        assert!(
            text.contains("I learned only 1 curl command: `curl -V` (curl version)"),
            "{text}"
        );
        assert!(text.contains("won't guess another program"), "{text}");
        assert!(text.contains("teach <your phrase> = curl"), "{text}");
    }
}
