// Catalog validation. Everything is checked *before* any file is written, and every problem is
// reported (not just the first), each naming the intent it is about.
//
// `prepare` also does the parsing the generator needs (templates, expanded phrasings), so the
// generator only ever sees a catalog that has passed every check.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::catalog::{Catalog, SYNONYMS, SlotPool, UNKNOWN};
use crate::generate::Example;
use crate::template::{SlotKind, Template};
use crate::tokenize::tokenize;
use dataset::grammar;

pub const MIN_PHRASINGS: usize = 20;
pub const MIN_TESTS: usize = 3;
pub const MIN_UNKNOWN_TESTS: usize = 10;
pub const MIN_INTENTS: usize = 50;

/// Programs and patterns from .agents/shared/rules/safety.md that must never appear.
const BLOCKED_PROGRAMS: &[&str] = &[
    "rm", "mkfs", "dd", "shutdown", "reboot", "halt", "poweroff", "sudo", "su",
];
const BLOCKED_PATTERNS: &[&str] = &[":(){", "/dev/sd", "chmod -R 777 /", "mkfs."];
/// Shell syntax: commands run without a shell, so none of this may appear.
const SHELL_METACHARACTERS: &[&str] = &["|", ">", "<", ";", "&", "$(", "`"];

/// What kind of sentence a phrasing line describes (decides which wrappers it may get).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Do,
    Ask,
    Plain,
}

pub fn split_kind(line: &str) -> (Kind, &str) {
    if let Some(rest) = line.strip_prefix("do:") {
        (Kind::Do, rest)
    } else if let Some(rest) = line.strip_prefix("ask:") {
        (Kind::Ask, rest)
    } else {
        (Kind::Plain, line)
    }
}

/// One expanded phrasing, still with `{slot}` placeholders.
#[derive(Debug, Clone)]
pub struct Phrasing {
    pub kind: Kind,
    pub text: String,
}

/// An intent after parsing and validation.
pub struct Prepared {
    pub name: &'static str,
    pub template: Option<Template>,
    pub phrasings: Vec<Phrasing>,
    /// For each grammar line, the indices into `phrasings` it produced. Sampling picks a line
    /// first, so a short line ("ping {host}") is not drowned out by a line with 48 expansions.
    pub lines: Vec<Vec<usize>>,
    pub tests: Vec<String>,
    pub dev: Vec<String>,
}

/// The slot names used in a sentence, in order. Every token touching a brace must be exactly
/// `{name}`, so a placeholder always becomes exactly one token.
pub fn placeholders(text: &str) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for token in tokenize(text) {
        if token.contains('{') || token.contains('}') {
            match token.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
                Some(name) if !name.contains(['{', '}']) => names.push(name.to_string()),
                _ => {
                    return Err(format!(
                        "placeholder must be a whole word, got \"{token}\" in \"{text}\""
                    ));
                }
            }
        }
    }
    Ok(names)
}

fn check_command(name: &str, template: &Template, allowlist: &[&str], errors: &mut Vec<String>) {
    let source = &template.source;
    if !allowlist.contains(&template.program()) {
        errors.push(format!(
            "{name}: program '{}' in \"{source}\" is not on the allowlist",
            template.program()
        ));
    }
    let words: Vec<&str> = source.split_whitespace().collect();
    if words.iter().any(|w| BLOCKED_PROGRAMS.contains(w))
        || BLOCKED_PATTERNS.iter().any(|p| source.contains(p))
    {
        errors.push(format!("{name}: \"{source}\" matches the safety blocklist"));
    }
    if SHELL_METACHARACTERS.iter().any(|m| source.contains(m)) {
        errors.push(format!(
            "{name}: \"{source}\" uses shell syntax (pipes, redirection, ;, &, $( or backticks)"
        ));
    }
}

/// Check one sentence's placeholders against the intent's template.
fn check_slots(
    name: &str,
    text: &str,
    template: Option<&Template>,
    pools: &[SlotPool],
    errors: &mut Vec<String>,
) {
    let found = match placeholders(text) {
        Ok(found) => found,
        Err(e) => {
            errors.push(format!("{name}: {e}"));
            return;
        }
    };
    let slots = template.map(|t| t.slots()).unwrap_or_default();
    let mut seen = BTreeSet::new();
    for slot in &found {
        if !seen.insert(slot) {
            errors.push(format!("{name}: \"{text}\" uses {{{slot}}} twice"));
        }
        if !slots.iter().any(|(s, _)| s == slot) {
            errors.push(format!(
                "{name}: \"{text}\" uses {{{slot}}}, which the command does not have"
            ));
        }
        if !pools.iter().any(|p| p.name == slot) {
            errors.push(format!("{name}: no slot pool for {{{slot}}}"));
        }
    }
    for (slot, kind) in slots {
        if *kind == SlotKind::Required && !found.iter().any(|f| f == slot) {
            errors.push(format!(
                "{name}: \"{text}\" is missing the required slot {{{slot}}}"
            ));
        }
    }
}

/// Synonym groups: lowercase single words, at least two per group, no word in two groups (a
/// swap would otherwise depend on which group was looked at first).
pub fn check_synonyms(groups: &[&[&str]], errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    for group in groups {
        if group.len() < 2 {
            errors.push(format!("synonym group {group:?} needs at least two words"));
        }
        for word in *group {
            if word.is_empty() || word.contains(' ') || word.to_lowercase() != *word {
                errors.push(format!("synonym \"{word}\" must be one lowercase word"));
            }
            if !seen.insert(*word) {
                errors.push(format!("synonym \"{word}\" is in two groups"));
            }
        }
    }
}

fn check_pools(pools: &[SlotPool], errors: &mut Vec<String>) {
    let mut train_values = BTreeSet::new();
    for pool in pools {
        if pool.train.is_empty() || pool.test.is_empty() {
            errors.push(format!(
                "slot pool '{}' needs both train and test values",
                pool.name
            ));
        }
        for value in pool.train.iter().chain(pool.test) {
            let clean = tokenize(value) == [value.to_string()];
            let shell = SHELL_METACHARACTERS.iter().any(|m| value.contains(m));
            if !clean || shell || value.contains(['{', '}']) {
                errors.push(format!(
                    "slot pool '{}': value \"{value}\" must be one token with no shell syntax",
                    pool.name
                ));
            }
        }
        train_values.extend(pool.train.iter().copied());
    }
    for pool in pools {
        for value in pool.test {
            if train_values.contains(value) {
                errors.push(format!(
                    "slot pool '{}': test value \"{value}\" is also a training value",
                    pool.name
                ));
            }
        }
    }
}

/// Validate the whole catalog and return the parsed intents, or every problem found.
pub fn prepare(catalog: &Catalog) -> Result<Vec<Prepared>, Vec<String>> {
    let mut errors = Vec::new();
    let mut prepared = Vec::new();

    check_pools(catalog.pools, &mut errors);
    check_synonyms(SYNONYMS, &mut errors);

    let mut names = BTreeSet::new();
    for intent in catalog.intents {
        if !names.insert(intent.name) {
            errors.push(format!("{}: duplicate intent name", intent.name));
        }
    }
    let command_intents = catalog.intents.iter().filter(|i| i.name != UNKNOWN).count();
    if command_intents < MIN_INTENTS {
        errors.push(format!(
            "catalog has {command_intents} command intents, need at least {MIN_INTENTS}"
        ));
    }
    if !names.contains(UNKNOWN) {
        errors.push(format!("catalog has no '{UNKNOWN}' intent"));
    }

    for intent in catalog.intents {
        let name = intent.name;
        let is_unknown = name == UNKNOWN;

        // Command template
        let template = match (intent.command, is_unknown) {
            (None, true) => None,
            (Some(_), true) => {
                errors.push(format!("{name}: must not have a command"));
                None
            }
            (None, false) => {
                errors.push(format!("{name}: has no command"));
                None
            }
            (Some(source), false) => match Template::parse(source) {
                Ok(t) => {
                    check_command(name, &t, catalog.allowlist, &mut errors);
                    Some(t)
                }
                Err(e) => {
                    errors.push(format!("{name}: {e}"));
                    None
                }
            },
        };

        // Phrasings: expand every line, dedupe, check slots, count.
        let mut phrasings: Vec<Phrasing> = Vec::new();
        let mut lines: Vec<Vec<usize>> = Vec::new();
        let mut distinct = BTreeSet::new();
        for line in intent.phrasings {
            let (kind, body) = split_kind(line);
            match grammar::expand(body) {
                Ok(texts) => {
                    let mut indices = Vec::new();
                    for text in texts {
                        if distinct.insert(text.to_lowercase()) {
                            check_slots(name, &text, template.as_ref(), catalog.pools, &mut errors);
                            indices.push(phrasings.len());
                            phrasings.push(Phrasing { kind, text });
                        }
                    }
                    if !indices.is_empty() {
                        lines.push(indices);
                    }
                }
                Err(e) => errors.push(format!("{name}: {e}")),
            }
        }
        if distinct.len() < MIN_PHRASINGS {
            errors.push(format!(
                "{name}: only {} distinct phrasings, need at least {MIN_PHRASINGS}",
                distinct.len()
            ));
        }

        // Hand-written test and development sentences: same minimums, same slot rules.
        let min_sentences = if is_unknown {
            MIN_UNKNOWN_TESTS
        } else {
            MIN_TESTS
        };
        for (kind, sentences) in [("test", intent.tests), ("development", intent.dev)] {
            if sentences.len() < min_sentences {
                errors.push(format!(
                    "{name}: only {} {kind} sentences, need at least {min_sentences}",
                    sentences.len()
                ));
            }
            for sentence in sentences {
                check_slots(
                    name,
                    sentence,
                    template.as_ref(),
                    catalog.pools,
                    &mut errors,
                );
            }
        }

        prepared.push(Prepared {
            name,
            template,
            phrasings,
            lines,
            tests: intent.tests.iter().map(|t| t.to_string()).collect(),
            dev: intent.dev.iter().map(|t| t.to_string()).collect(),
        });
    }

    // A hand-written sentence listed under two intents would be scored against two different
    // answers (this happened once, when a dev batch was pasted into the wrong intent).
    let mut held_out_owner: HashMap<String, &str> = HashMap::new();
    for intent in &prepared {
        for sentence in intent.tests.iter().chain(&intent.dev) {
            if let Some(other) = held_out_owner.insert(sentence.to_lowercase(), intent.name)
                && other != intent.name
            {
                errors.push(format!(
                    "{}: held-out sentence \"{sentence}\" is also listed under {other}",
                    intent.name
                ));
            }
        }
    }

    // The same sentence under two intents would teach the model contradictory labels.
    let mut owner: HashMap<String, &str> = HashMap::new();
    for intent in &prepared {
        for p in &intent.phrasings {
            if let Some(other) = owner.insert(p.text.to_lowercase(), intent.name)
                && other != intent.name
            {
                errors.push(format!(
                    "{}: phrasing \"{}\" is also a phrasing of {other}",
                    intent.name, p.text
                ));
            }
        }
    }

    if errors.is_empty() {
        add_spoken_commands(&mut prepared, &owner);
        Ok(prepared)
    } else {
        Err(errors)
    }
}

/// The owner's learned forms (add-learn-tool, `dataset::learned`) as extra intents, one per
/// form: `learned_<tool>_<n>`, the taught phrase as its only phrasing, no held-out sentences.
/// A form is skipped, with a warning, when it cannot be trained: a placeholder that is not a
/// pool name, a phrase that does not match the command's placeholders, a command with shell
/// syntax or a blocked program, or a phrase that already belongs to a catalog intent. The
/// allowlist is not checked here: a learned program is by definition not on it, and the agent's
/// safety check decides on every use whether a learned form may run.
pub fn prepare_learned(
    tools: &[dataset::learned::LearnedTool],
    pools: &[SlotPool],
    catalog: &[Prepared],
) -> (Vec<Prepared>, Vec<String>) {
    let taken: BTreeSet<String> = catalog
        .iter()
        .flat_map(|i| i.phrasings.iter().map(|p| p.text.to_lowercase()))
        .collect();
    let mut prepared = Vec::new();
    let mut warnings = Vec::new();
    // (tool, command) → its intent in `prepared`.
    let mut by_command: HashMap<(String, String), usize> = HashMap::new();
    for tool in tools {
        for (n, (phrase, command)) in tool.forms.iter().enumerate() {
            // The intents.json label; leaked once per form, so it lives as long as the
            // catalog's own `&'static` names (this is a short-lived command-line program).
            let name: &'static str = Box::leak(format!("learned_{}_{}", tool.name, n + 1).into());
            let mut errors = Vec::new();
            let template = match Template::parse(command) {
                Ok(t) => {
                    check_command(name, &t, &[t.program()], &mut errors);
                    if t.program() != tool.name {
                        errors.push(format!(
                            "{name}: `{command}` does not start with {}",
                            tool.name
                        ));
                    }
                    Some(t)
                }
                Err(e) => {
                    errors.push(format!("{name}: {e}"));
                    None
                }
            };
            check_slots(name, phrase, template.as_ref(), pools, &mut errors);
            if taken.contains(phrase) {
                errors.push(format!(
                    "{name}: \"{phrase}\" is already a catalog phrasing"
                ));
            }
            if let Some(error) = errors.first() {
                warnings.push(format!("learned form skipped for training: {error}"));
                continue;
            }
            // Questions get question wrappers ("hey, …?"), everything else instruction ones.
            let first = phrase.split_whitespace().next().unwrap_or_default();
            let kind = if matches!(
                first,
                "what" | "which" | "who" | "where" | "when" | "how" | "is" | "are" | "do" | "does"
            ) {
                Kind::Ask
            } else {
                Kind::Do
            };
            let phrasing = Phrasing {
                kind,
                text: phrase.clone(),
            };
            // Phrases for the same command (`tmux list sessions` and `tmux ls`, from a manual:
            // add-self-learning) are one intent with several phrasings, not two intents that
            // would split the model's confidence between them.
            let key = (tool.name.clone(), command.clone());
            if let Some(&i) = by_command.get(&key) {
                let same: &mut Prepared = &mut prepared[i];
                let line = same.phrasings.len();
                same.phrasings.push(phrasing);
                same.lines.push(vec![line]);
                continue;
            }
            by_command.insert(key, prepared.len());
            prepared.push(Prepared {
                name,
                template,
                phrasings: vec![phrasing],
                lines: vec![vec![0]],
                tests: Vec::new(),
                dev: Vec::new(),
            });
        }
    }
    (prepared, warnings)
}

/// People often type the command itself ("wc notes.txt", "git remote"). Give each intent its
/// template's spoken forms as one extra phrasing line, unless the words are ambiguous: owned by
/// another intent's grammar, or derived by two intents (`df -h` and `df -i` both give "df").
/// Added after validation and not counted towards MIN_PHRASINGS.
fn add_spoken_commands(prepared: &mut [Prepared], grammar_owner: &HashMap<String, &str>) {
    let mut derived: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (i, intent) in prepared.iter().enumerate() {
        for form in intent.template.iter().flat_map(|t| t.spoken_forms()) {
            derived.entry(form.to_lowercase()).or_default().insert(i);
        }
    }
    for intent in prepared.iter_mut() {
        let forms = intent
            .template
            .as_ref()
            .map(|t| t.spoken_forms())
            .unwrap_or_default();
        let mut line = Vec::new();
        for form in forms {
            let key = form.to_lowercase();
            let unique = derived.get(&key).is_some_and(|owners| owners.len() == 1);
            let free = grammar_owner
                .get(&key)
                .is_none_or(|owner| *owner == intent.name);
            let present = intent
                .phrasings
                .iter()
                .any(|p| p.text.to_lowercase() == key);
            if unique && free && !present {
                line.push(intent.phrasings.len());
                intent.phrasings.push(Phrasing {
                    kind: Kind::Plain,
                    text: form,
                });
            }
        }
        if !line.is_empty() {
            intent.lines.push(line);
        }
    }
}

/// Held-out sets must measure generalisation: no held-out text in training, and no held-out
/// slot value seen as a slot value in training. `label` names the set in messages.
pub fn check_disjoint(
    train: &[Example],
    held_out: &[Example],
    label: &str,
) -> Result<(), Vec<String>> {
    let train_texts: BTreeSet<String> = train.iter().map(|e| e.text.to_lowercase()).collect();
    let train_values: BTreeSet<&String> = train.iter().flat_map(|e| e.slots.values()).collect();
    let mut errors = Vec::new();
    for example in held_out {
        if train_texts.contains(&example.text.to_lowercase()) {
            errors.push(format!(
                "{}: {label} sentence \"{}\" also appears in training",
                example.intent, example.text
            ));
        }
        for value in example.slots.values() {
            if train_values.contains(value) {
                errors.push(format!(
                    "{}: {label} slot value \"{value}\" also appears in training",
                    example.intent
                ));
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The development and test sets must not share a sentence (lowercased), or tuning on the
/// development set would also tune on the test set.
pub fn check_dev_test_disjoint(dev: &[Example], test: &[Example]) -> Result<(), Vec<String>> {
    let test_texts: BTreeSet<String> = test.iter().map(|e| e.text.to_lowercase()).collect();
    let errors: Vec<String> = dev
        .iter()
        .filter(|e| test_texts.contains(&e.text.to_lowercase()))
        .map(|e| {
            format!(
                "{}: \"{}\" is in both the development and test sets",
                e.intent, e.text
            )
        })
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Count examples per intent (used by the summary).
pub fn counts_per_intent(examples: &[Example]) -> BTreeMap<&str, usize> {
    let mut counts = BTreeMap::new();
    for e in examples {
        *counts.entry(e.intent.as_str()).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Intent, catalog};

    const POOLS: &[SlotPool] = &[SlotPool {
        name: "dir",
        train: &["src", "docs"],
        test: &["build"],
    }];

    /// 4 × 5 = 20 phrasings, just enough.
    const TWENTY: &str = "do: (show|list|display|print) (the files|files|everything|it all|stuff)";

    fn errors_for(intents: &'static [Intent]) -> Vec<String> {
        let catalog = Catalog {
            intents,
            pools: POOLS,
            allowlist: &["ls", "cat"],
        };
        match prepare(&catalog) {
            Ok(_) => Vec::new(),
            Err(errors) => errors,
        }
    }

    fn has(errors: &[String], needle: &str) -> bool {
        errors.iter().any(|e| e.contains(needle))
    }

    #[test]
    fn test_learned_forms() {
        use dataset::learned::parse;
        let catalog = prepare(&crate::catalog::catalog()).unwrap();
        // A phrasing the catalog already owns (no placeholders, so it is a valid phrase).
        let owned = catalog
            .iter()
            .flat_map(|i| &i.phrasings)
            .find(|p| !p.text.contains('{'))
            .unwrap()
            .text
            .to_lowercase();
        let (tools, _) = parse(&format!(
            "[ssh]\nssh version = ssh -V\ncheck {{host}} = ssh -G {{host}}\n\
             bad {{thing}} = ssh -G {{thing}}\n{owned} = ssh -V\npipe it = ssh -V | cat\n\
             ssh v = ssh -V\n"
        ));
        let (learned, warnings) = prepare_learned(&tools, crate::catalog::POOLS, &catalog);
        let names: Vec<&str> = learned.iter().map(|i| i.name).collect();
        assert_eq!(names, ["learned_ssh_1", "learned_ssh_2"]);
        assert_eq!(
            learned[1].template.as_ref().unwrap().source,
            "ssh -G {host}"
        );
        assert!(
            learned
                .iter()
                .all(|i| i.tests.is_empty() && i.dev.is_empty())
        );
        // {thing} has no pool, `owned` is a catalog phrasing, a pipe is shell syntax.
        assert_eq!(warnings.len(), 3, "{warnings:?}");
        // Two phrases for one command (a manual's name and short name) are one intent.
        let texts: Vec<&str> = learned[0]
            .phrasings
            .iter()
            .map(|p| p.text.as_str())
            .collect();
        assert_eq!(texts, ["ssh version", "ssh v"]);
        assert_eq!(learned[0].lines, [vec![0], vec![1]]);
    }

    #[test]
    fn test_real_catalog_is_valid() {
        if let Err(errors) = prepare(&catalog()) {
            panic!("catalog errors:\n{}", errors.join("\n"));
        }
    }

    #[test]
    fn test_too_few_phrasings() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls"),
            phrasings: &["(show|list) files"],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        assert!(has(&errors_for(INTENTS), "a: only 2 distinct phrasings"));
    }

    #[test]
    fn test_program_not_allowlisted() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("curl example.com"),
            phrasings: &[TWENTY],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        let errors = errors_for(INTENTS);
        assert!(has(&errors, "a: program 'curl'"));
        assert!(has(&errors, "curl example.com"));
    }

    #[test]
    fn test_blocklist() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls ; rm -rf /"),
            phrasings: &[TWENTY],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        let errors = errors_for(INTENTS);
        assert!(has(&errors, "matches the safety blocklist"));
        assert!(has(&errors, "uses shell syntax"));
    }

    #[test]
    fn test_pipe_rejected() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls | cat"),
            phrasings: &[TWENTY],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        assert!(has(
            &errors_for(INTENTS),
            "a: \"ls | cat\" uses shell syntax"
        ));
    }

    #[test]
    fn test_missing_required_slot() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls {dir}"),
            phrasings: &[TWENTY],
            tests: &["x {dir}", "y {dir}", "z {dir}"],
            dev: &["d1", "d2", "d3"],
        }];
        assert!(has(&errors_for(INTENTS), "missing the required slot {dir}"));
    }

    #[test]
    fn test_unknown_placeholder() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls"),
            phrasings: &[TWENTY, "do: show {file}"],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        let errors = errors_for(INTENTS);
        assert!(has(&errors, "which the command does not have"));
        assert!(has(&errors, "no slot pool for {file}"));
    }

    #[test]
    fn test_placeholder_must_be_whole_word() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls {dir?}"),
            phrasings: &[TWENTY, "do: show {dir}'s files"],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        assert!(has(&errors_for(INTENTS), "must be a whole word"));
    }

    #[test]
    fn test_too_few_tests_and_duplicates() {
        const INTENTS: &[Intent] = &[
            Intent {
                name: "a",
                command: Some("ls"),
                phrasings: &[TWENTY],
                tests: &["x"],
                dev: &["d1", "d2", "d3"],
            },
            Intent {
                name: "a",
                command: Some("cat"),
                phrasings: &[TWENTY],
                tests: &["x", "y", "z"],
                dev: &["d1", "d2", "d3"],
            },
        ];
        let errors = errors_for(INTENTS);
        assert!(has(&errors, "a: only 1 test sentences"));
        assert!(!has(&errors, "development sentences"));
        assert!(has(&errors, "a: duplicate intent name"));
    }

    #[test]
    fn test_held_out_sentence_under_two_intents() {
        const INTENTS: &[Intent] = &[
            Intent {
                name: "a",
                command: Some("ls"),
                phrasings: &[TWENTY],
                tests: &["x", "y", "z"],
                dev: &["shared", "d2", "d3"],
            },
            Intent {
                name: "b",
                command: Some("cat"),
                phrasings: &["do: (read|view|open|cat|dump) (it|that|this|them) [(now|please)]"],
                tests: &["p", "q", "r"],
                dev: &["Shared", "e2", "e3"],
            },
        ];
        assert!(has(&errors_for(INTENTS), "is also listed under a"));
    }

    #[test]
    fn test_synonym_groups() {
        let mut errors = Vec::new();
        check_synonyms(SYNONYMS, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        check_synonyms(
            &[
                &["big", "large"],
                &["large", "huge"],
                &["One"],
                &["two words", "x"],
            ],
            &mut errors,
        );
        assert!(
            errors
                .iter()
                .any(|e| e.contains("\"large\" is in two groups"))
        );
        assert!(errors.iter().any(|e| e.contains("needs at least two")));
        assert!(
            errors
                .iter()
                .any(|e| e.contains("\"One\" must be one lowercase word"))
        );
        assert!(errors.iter().any(|e| e.contains("\"two words\" must be")));
    }

    #[test]
    fn test_too_few_dev_sentences() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls"),
            phrasings: &[TWENTY],
            tests: &["x", "y", "z"],
            dev: &["d"],
        }];
        assert!(has(&errors_for(INTENTS), "a: only 1 development sentences"));
    }

    #[test]
    fn test_dev_and_test_must_not_share_sentences() {
        use crate::generate::Example;
        let example = |text: &str| Example {
            text: text.to_string(),
            tokens: Vec::new(),
            tags: Vec::new(),
            intent: "a".to_string(),
            slots: Default::default(),
            command: None,
        };
        let errors = check_dev_test_disjoint(&[example("Show Files")], &[example("show files")])
            .unwrap_err();
        assert!(has(&errors, "in both the development and test sets"));
        assert!(check_dev_test_disjoint(&[example("a")], &[example("b")]).is_ok());
    }

    #[test]
    fn test_shared_phrasing_between_intents() {
        const INTENTS: &[Intent] = &[
            Intent {
                name: "a",
                command: Some("ls"),
                phrasings: &[TWENTY],
                tests: &["x", "y", "z"],
                dev: &["d1", "d2", "d3"],
            },
            Intent {
                name: "b",
                command: Some("cat"),
                phrasings: &[TWENTY],
                tests: &["x", "y", "z"],
                dev: &["d1", "d2", "d3"],
            },
        ];
        assert!(has(&errors_for(INTENTS), "is also a phrasing of a"));
    }

    #[test]
    fn test_catalog_size_and_unknown_required() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls"),
            phrasings: &[TWENTY],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        let errors = errors_for(INTENTS);
        assert!(has(&errors, "need at least 50"));
        assert!(has(&errors, "no 'unknown' intent"));
    }

    #[test]
    fn test_topic_pool_is_broad_and_not_programs() {
        // improve-topic-coverage: the research topic vocabulary must be varied (so the model learns
        // `web_research` by wording, not by memorising tokens) and must never be a program name (so
        // the boundary with `which_program` is unchanged). Single-word and held-out-disjointness are
        // already enforced for every pool; this guards the two topic-specific rules.
        let cat = catalog();
        let topic = cat
            .pools
            .iter()
            .find(|p| p.name == "topic")
            .expect("a topic slot pool");
        assert!(
            topic.train.len() >= 40,
            "topic training vocabulary should be broad, got {}",
            topic.train.len()
        );
        for value in topic.train {
            assert!(
                !cat.allowlist.contains(value),
                "topic \"{value}\" is a program name; it belongs in which_program, not web_research"
            );
        }
    }

    #[test]
    fn test_bad_grammar_reported() {
        const INTENTS: &[Intent] = &[Intent {
            name: "a",
            command: Some("ls"),
            phrasings: &["do: (show|list files"],
            tests: &["x", "y", "z"],
            dev: &["d1", "d2", "d3"],
        }];
        assert!(has(&errors_for(INTENTS), "a: grammar error"));
    }

    #[test]
    fn test_overlapping_pools_rejected() {
        static BAD_POOLS: &[SlotPool] = &[
            SlotPool {
                name: "dir",
                train: &["src"],
                test: &["docs"],
            },
            SlotPool {
                name: "file",
                train: &["docs"],
                test: &["two words"],
            },
        ];
        let mut errors = Vec::new();
        check_pools(BAD_POOLS, &mut errors);
        assert!(has(&errors, "test value \"docs\" is also a training value"));
        assert!(has(&errors, "\"two words\" must be one token"));
    }

    #[test]
    fn test_spoken_commands_added_only_when_unambiguous() {
        let intents = prepare(&catalog()).unwrap();
        let texts = |name: &str| -> Vec<String> {
            let intent = intents.iter().find(|i| i.name == name).unwrap();
            intent.phrasings.iter().map(|p| p.text.clone()).collect()
        };
        assert!(texts("file_info").contains(&"stat {file}".to_string()));
        assert!(texts("git_remotes").contains(&"git remote".to_string()));
        // "df" would be both disk_space (df -h) and disk_inodes (df -i): neither gets it.
        assert!(!texts("disk_space").contains(&"df".to_string()));
        assert!(!texts("disk_inodes").contains(&"df".to_string()));
        // "wc {file}" is both count_lines (wc -l) and count_words (wc -w).
        assert!(!texts("count_lines").contains(&"wc {file}".to_string()));
        assert!(!texts("count_words").contains(&"wc {file}".to_string()));
    }

    #[test]
    fn test_split_kind() {
        assert_eq!(split_kind("do: x").0, Kind::Do);
        assert_eq!(split_kind("ask: x").0, Kind::Ask);
        assert_eq!(split_kind("x").0, Kind::Plain);
    }
}
