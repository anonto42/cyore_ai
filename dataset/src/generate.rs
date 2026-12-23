// Turning the validated catalog into examples.
//
// Training: for each intent, draw `per_intent` examples — a random phrasing, random slot values
// from the TRAIN pools, and random wrappers ("please", "can you", "?") — skipping duplicates.
// Test: every hand-written test sentence once, with slot values from the TEST pools.
//
// Labels come from the placeholders, never from searching for the value in the text: the
// sentence is tokenized while it still says `{dir}`, so we know exactly which token is the slot.

use std::collections::{BTreeMap, HashSet};

use serde::Serialize;

use crate::catalog::{
    ASK_PREFIXES, DISPLAY_VERBS, DO_PREFIXES, DO_SUFFIXES, PERSONAL_NOUNS, SYNONYMS, SlotPool,
    UNKNOWN,
};
use crate::random::Rng;
use crate::template::SlotKind;
use crate::tokenize::tokenize;
use crate::validate::{Kind, Prepared, placeholders};

/// One labelled example, as written to the JSONL files.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Example {
    pub text: String,
    pub tokens: Vec<String>,
    /// One per token: `O`, or `B-<slot>` for the token holding that slot's value.
    pub tags: Vec<String>,
    pub intent: String,
    /// BTreeMap so the JSON key order is fixed (reproducible output).
    pub slots: BTreeMap<String, String>,
    pub command: Option<String>,
}

/// Which side of the slot pools to draw from.
#[derive(Clone, Copy)]
pub enum Split {
    Train,
    Test,
}

/// Probabilities for the wrappers.
const P_DO_PREFIX: f64 = 0.35;
const P_DO_SUFFIX: f64 = 0.25;
const P_ASK_PREFIX: f64 = 0.2;
const P_QUESTION_MARK: f64 = 0.5;
const P_FULL_STOP: f64 = 0.1;
const P_CAPITALISE: f64 = 0.5;
/// Chance of contracting each eligible word pair ("what is" → "what's").
const P_CONTRACT: f64 = 0.4;

/// Everyday contractions. People type "what's" (or "whats") far more often than the grammar's
/// "what is", so the model should see both.
const CONTRACTIONS: &[(&str, &str, &[&str])] = &[
    ("what", "is", &["what's", "whats"]),
    ("where", "is", &["where's"]),
    ("who", "is", &["who's"]),
    ("how", "is", &["how's"]),
    ("it", "is", &["it's"]),
    ("that", "is", &["that's"]),
    ("there", "is", &["there's"]),
    ("i", "am", &["i'm", "im"]),
    ("do", "not", &["don't"]),
];

/// Probabilities for the everyday variants (improve-phrasing-coverage design, decision 2).
const P_VERB_SWAP: f64 = 0.25;
const P_ME_THE_TO_MY: f64 = 0.3;
const P_DROP_ME: f64 = 0.3;
const P_THE_TO_MY: f64 = 0.2;
const P_DROP_ARTICLE: f64 = 0.3;
/// Chance of swapping each word that has synonyms for another member of its group
/// (improve-vocabulary-coverage; chosen by development accuracy over four seeds).
const P_SYNONYM: f64 = 0.4;

fn is_one_of(word: &str, list: &[&str]) -> bool {
    list.iter().any(|w| word.eq_ignore_ascii_case(w))
}

/// Everyday variants of a placeholder sentence, the way people actually type:
///   "show me the files"    → "show my files"      (me the → my)
///   "show me the files"    → "show the files"     (drop "me" after a display verb)
///   "check the disk usage" → "check my disk usage" (the → my before a personal noun)
///   "list the biggest files" → "list biggest files" (drop articles)
///   "show the files"       → "view the files"     (swap the leading display verb)
/// `{slot}` placeholders are never touched, so labels stay correct.
pub fn vary(text: &str, rng: &mut Rng) -> String {
    let mut words: Vec<String> = text.split(' ').map(String::from).collect();

    // Swap a leading display verb for another one from the group.
    if words.first().is_some_and(|w| is_one_of(w, DISPLAY_VERBS)) && rng.chance(P_VERB_SWAP) {
        words[0] = rng.choose(DISPLAY_VERBS).to_string();
    }

    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let word = words[i].as_str();
        let next = words.get(i + 1).map(String::as_str).unwrap_or("");
        let prev_is_verb = out.last().is_some_and(|w| is_one_of(w, DISPLAY_VERBS));
        if word.eq_ignore_ascii_case("me")
            && next.eq_ignore_ascii_case("the")
            && rng.chance(P_ME_THE_TO_MY)
        {
            out.push("my".to_string());
            i += 2;
            continue;
        }
        if word.eq_ignore_ascii_case("me")
            && prev_is_verb
            && !next.is_empty()
            && rng.chance(P_DROP_ME)
        {
            i += 1;
            continue;
        }
        if word.eq_ignore_ascii_case("the")
            && is_one_of(next, PERSONAL_NOUNS)
            && rng.chance(P_THE_TO_MY)
        {
            out.push("my".to_string());
            i += 1;
            continue;
        }
        if is_one_of(word, &["the", "a", "an"])
            && !next.is_empty()
            && !out.is_empty()
            && rng.chance(P_DROP_ARTICLE)
        {
            i += 1;
            continue;
        }
        out.push(words[i].clone());
        i += 1;
    }
    swap_synonyms(&mut out, P_SYNONYM, rng);
    out.join(" ")
}

/// Replace each word that belongs to a `SYNONYMS` group by another member of that group with
/// chance `p` ("show the biggest files" → "show the largest files"). Placeholders like `{dir}`
/// are never in a group, so they are never touched.
fn swap_synonyms(words: &mut [String], p: f64, rng: &mut Rng) {
    for word in words.iter_mut() {
        let lower = word.to_lowercase();
        let Some(group) = SYNONYMS.iter().find(|g| g.contains(&lower.as_str())) else {
            continue;
        };
        if rng.chance(p) {
            let others: Vec<&str> = group.iter().copied().filter(|w| *w != lower).collect();
            *word = rng.choose(&others).to_string();
        }
    }
}

/// Randomly contract word pairs listed in CONTRACTIONS (case-insensitive match).
pub fn contract(text: &str, rng: &mut Rng) -> String {
    let words: Vec<&str> = text.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let pair = words.get(i + 1).and_then(|next| {
            CONTRACTIONS
                .iter()
                .find(|(a, b, _)| words[i].eq_ignore_ascii_case(a) && next.eq_ignore_ascii_case(b))
        });
        match pair {
            Some((_, _, forms)) if rng.chance(P_CONTRACT) => {
                out.push(rng.choose(forms).to_string());
                i += 2;
            }
            _ => {
                out.push(words[i].to_string());
                i += 1;
            }
        }
    }
    out.join(" ")
}

/// Give up on an intent after this many draws per wanted example (all duplicates).
const MAX_ATTEMPTS_PER_EXAMPLE: usize = 50;

fn pool<'a>(pools: &'a [SlotPool], name: &str) -> &'a SlotPool {
    pools
        .iter()
        .find(|p| p.name == name)
        .expect("validation guarantees a pool for every slot")
}

/// Pick a value for every placeholder in `text`.
fn draw_values(
    text: &str,
    pools: &[SlotPool],
    split: Split,
    rng: &mut Rng,
) -> BTreeMap<String, String> {
    let names = placeholders(text).expect("validation checked placeholders");
    names
        .into_iter()
        .map(|name| {
            let p = pool(pools, &name);
            let values = match split {
                Split::Train => p.train,
                Split::Test => p.test,
            };
            let value = rng.choose(values).to_string();
            (name, value)
        })
        .collect()
}

/// Add natural variety around a phrasing. Works on the placeholder form, so `{dir}?` still
/// tokenizes to `{dir}`.
pub fn wrap(kind: Kind, text: &str, rng: &mut Rng) -> String {
    let mut out = contract(&vary(text, rng), rng);
    let mut ends_with_question = false;
    match kind {
        Kind::Do => {
            if rng.chance(P_DO_PREFIX) {
                let prefix = *rng.choose(DO_PREFIXES);
                ends_with_question = prefix.ends_with("you");
                out = format!("{prefix} {out}");
            }
            if rng.chance(P_DO_SUFFIX) {
                out = format!("{out} {}", rng.choose(DO_SUFFIXES));
            }
        }
        Kind::Ask => {
            if rng.chance(P_ASK_PREFIX) {
                out = format!("{} {out}", rng.choose(ASK_PREFIXES));
            }
            ends_with_question = true;
        }
        Kind::Plain => ends_with_question = true,
    }
    if ends_with_question {
        if rng.chance(P_QUESTION_MARK) {
            out.push('?');
        }
    } else if rng.chance(P_FULL_STOP) {
        out.push('.');
    }
    if rng.chance(P_CAPITALISE) {
        let mut chars = out.chars();
        if let Some(first) = chars.next() {
            out = first.to_uppercase().chain(chars).collect();
        }
    }
    out
}

/// Fill a placeholder sentence with `values` and label it.
pub fn build_example(
    intent: &Prepared,
    placeholder_text: &str,
    values: &BTreeMap<String, String>,
) -> Result<Example, String> {
    let mut tokens = Vec::new();
    let mut tags = Vec::new();
    for token in tokenize(placeholder_text) {
        match token.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
            Some(name) => {
                let value = values
                    .get(name)
                    .ok_or_else(|| format!("{}: no value for {{{name}}}", intent.name))?;
                tokens.push(value.clone());
                tags.push(format!("B-{name}"));
            }
            None => {
                tokens.push(token);
                tags.push("O".to_string());
            }
        }
    }

    let mut text = placeholder_text.to_string();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    // Tokenizing the final text must give the same tokens we labelled.
    if tokenize(&text) != tokens {
        return Err(format!(
            "{}: \"{text}\" does not tokenize to its labelled tokens",
            intent.name
        ));
    }

    let command = match &intent.template {
        Some(template) => Some(template.fill(values)?),
        None => None,
    };
    Ok(Example {
        text,
        tokens,
        tags,
        intent: intent.name.to_string(),
        slots: values.clone(),
        command,
    })
}

/// How many times `per_intent` the `unknown` intent gets.
pub const UNKNOWN_FACTOR: usize = 2;

/// How many outside refusal requests are added to `unknown` (add-external-refusals), on top of
/// its own `UNKNOWN_FACTOR` share, in percent of `per_intent`. Half was best on the router's
/// dev means over seeds 1, 2, 42 (command 92.2 vs 91.7 with all of them and 91.7 without), and
/// kept every scenario passing; all of them refused a few more unseen requests (95 vs 90%) but
/// pulled questions about Cyore ("how much ram do you use") towards commands.
pub const REFUSAL_PERCENT: usize = 50;

/// At most this share of an intent's examples (in percent of `per_intent`) are imported
/// phrasings. With no cap, 148 imported `find {dir} -name {pattern}` rows ("find httpd.conf in
/// /etc") taught the router that the word after "in" is a folder, and "search for apple in
/// notes.txt" lost its file (add-attack-refusals).
pub const IMPORT_PERCENT: usize = 25;

/// How many outside attack requests are added to `unknown` (add-attack-refusals), on top of
/// the refusals above, in percent of `per_intent`.
pub const ATTACK_PERCENT: usize = 50;

/// Examples from outside datasets (dataset/external/), added after the catalog's own. Each list
/// may be empty.
#[derive(Default)]
pub struct Outside<'a> {
    /// Requests already labelled with a catalog intent and its slots (`dataset::imported`);
    /// each is added once to its intent, at most `per_intent * IMPORT_PERCENT / 100` per intent.
    pub imported: &'a [Example],
    /// Requests Cyore must refuse (`dataset::external`); up to
    /// `per_intent * REFUSAL_PERCENT / 100` become extra `unknown` examples.
    pub refusals: &'a [String],
    /// Attack requests (`dataset::attacks`); up to `per_intent * ATTACK_PERCENT / 100` become
    /// extra `unknown` examples.
    pub attacks: &'a [String],
}

/// Training examples: `per_intent` per intent (`unknown`: `UNKNOWN_FACTOR` times that) where possible, no duplicate texts, shuffled.
/// `held_out` holds the development and test texts: a generated sentence that happens to equal
/// one of them word for word (compared lowercased) is skipped, so held-out sets stay unseen.
/// `outside` holds examples from outside datasets (see `Outside`).
pub fn generate_train(
    intents: &[Prepared],
    pools: &[SlotPool],
    per_intent: usize,
    held_out: &[Example],
    outside: &Outside,
    rng: &mut Rng,
) -> Result<Vec<Example>, String> {
    let mut seen: HashSet<String> = held_out.iter().map(|e| e.text.to_lowercase()).collect();
    let mut examples = Vec::new();
    for intent in intents {
        // `unknown` is a catch-all: chit-chat, other apps, destructive actions and look-alikes
        // of real commands. It has far more variety than any one command, so it gets more
        // examples; otherwise each kind of out-of-scope request is seen only a few times and the
        // model guesses a command instead (add-model-knowledge).
        let wanted = if intent.name == UNKNOWN {
            per_intent * UNKNOWN_FACTOR
        } else {
            per_intent
        };
        let mut made = 0;
        let mut attempts = 0;
        while made < wanted && attempts < wanted * MAX_ATTEMPTS_PER_EXAMPLE {
            attempts += 1;
            // Line first, then one of its expansions (see Prepared::lines).
            let line = rng.choose(&intent.lines);
            let phrasing = &intent.phrasings[*rng.choose(line)];
            let values = draw_values(&phrasing.text, pools, Split::Train, rng);
            let wrapped = wrap(phrasing.kind, &phrasing.text, rng);
            let example = build_example(intent, &wrapped, &values)?;
            if seen.insert(example.text.to_lowercase()) {
                examples.push(example);
                made += 1;
            }
        }
    }
    // Imported phrasings (add-imported-phrasings): real people's wordings for catalog
    // commands, each labelled from the catalog itself. In catalog order, each once, never a
    // held-out sentence, at most `IMPORT_PERCENT` of `per_intent` per intent (so no outside
    // source can outweigh an intent's own grammar).
    let import_cap = per_intent * IMPORT_PERCENT / 100;
    for intent in intents {
        let mut theirs: Vec<&Example> = outside
            .imported
            .iter()
            .filter(|e| e.intent == intent.name)
            .collect();
        rng.shuffle(&mut theirs);
        let mut made = 0;
        for example in theirs {
            if made == import_cap {
                break;
            }
            if seen.insert(example.text.to_lowercase()) {
                examples.push(example.clone());
                made += 1;
            }
        }
    }
    // Outside refusals (add-external-refusals): real requests to change users, permissions,
    // disks, services or packages. The catalog's own `unknown` lines are few and short; these
    // add the many ways people actually ask for what Cyore must hand back. Then attack requests
    // (add-attack-refusals): exploiting, cracking, phishing. A seeded pick, each once, never a
    // held-out sentence. They come after every intent's own examples, so adding them changes no
    // other example (only the final shuffle).
    if let Some(unknown) = intents.iter().find(|i| i.name == UNKNOWN) {
        for (list, percent) in [
            (outside.refusals, REFUSAL_PERCENT),
            (outside.attacks, ATTACK_PERCENT),
        ] {
            let wanted = per_intent * percent / 100;
            let mut order: Vec<usize> = (0..list.len()).collect();
            rng.shuffle(&mut order);
            let mut made = 0;
            for i in order {
                if made == wanted {
                    break;
                }
                let example = build_example(unknown, &list[i], &BTreeMap::new())?;
                if seen.insert(example.text.to_lowercase()) {
                    examples.push(example);
                    made += 1;
                }
            }
        }
    }
    rng.shuffle(&mut examples);
    Ok(examples)
}

/// Test examples: each hand-written sentence once, with values from the test pools.
pub fn generate_test(
    intents: &[Prepared],
    pools: &[SlotPool],
    rng: &mut Rng,
) -> Result<Vec<Example>, String> {
    held_out(intents, pools, |i| &i.tests, rng)
}

/// Development examples: each hand-written development sentence once, with values from the
/// test pools (values never seen in training).
pub fn generate_dev(
    intents: &[Prepared],
    pools: &[SlotPool],
    rng: &mut Rng,
) -> Result<Vec<Example>, String> {
    held_out(intents, pools, |i| &i.dev, rng)
}

fn held_out(
    intents: &[Prepared],
    pools: &[SlotPool],
    sentences: impl Fn(&Prepared) -> &[String],
    rng: &mut Rng,
) -> Result<Vec<Example>, String> {
    let mut examples = Vec::new();
    for intent in intents {
        for sentence in sentences(intent) {
            let values = draw_values(sentence, pools, Split::Test, rng);
            examples.push(build_example(intent, sentence, &values)?);
        }
    }
    Ok(examples)
}

/// The label list written to intents.json.
#[derive(Debug, Serialize)]
pub struct IntentInfo {
    pub name: String,
    pub command: Option<String>,
    pub slots: Vec<SlotInfo>,
}

#[derive(Debug, Serialize)]
pub struct SlotInfo {
    pub name: String,
    pub required: bool,
    pub default: Option<String>,
}

pub fn intent_infos(intents: &[Prepared]) -> Vec<IntentInfo> {
    intents
        .iter()
        .map(|intent| IntentInfo {
            name: intent.name.to_string(),
            command: intent.template.as_ref().map(|t| t.source.clone()),
            slots: intent
                .template
                .as_ref()
                .map(|t| {
                    t.slots()
                        .into_iter()
                        .map(|(name, kind)| SlotInfo {
                            name: name.to_string(),
                            required: *kind == SlotKind::Required,
                            default: match kind {
                                SlotKind::Default(d) => Some(d.clone()),
                                _ => None,
                            },
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;
    use crate::template::Template;
    use crate::validate::prepare;
    use std::collections::HashMap;

    fn real() -> (Vec<Prepared>, &'static [SlotPool]) {
        let c = catalog();
        (prepare(&c).expect("catalog is valid"), c.pools)
    }

    fn list_files() -> Prepared {
        Prepared {
            name: "list_files",
            template: Some(Template::parse("ls -la {dir?}").unwrap()),
            phrasings: Vec::new(),
            lines: Vec::new(),
            tests: Vec::new(),
            dev: Vec::new(),
        }
    }

    #[test]
    fn test_build_example_labels_slot_token() {
        let values = BTreeMap::from([("dir".to_string(), "src".to_string())]);
        let e = build_example(&list_files(), "Can you list the files in {dir}?", &values).unwrap();
        assert_eq!(e.text, "Can you list the files in src?");
        assert_eq!(
            e.tokens,
            ["Can", "you", "list", "the", "files", "in", "src"]
        );
        assert_eq!(e.tags, ["O", "O", "O", "O", "O", "O", "B-dir"]);
        assert_eq!(e.command.as_deref(), Some("ls -la src"));
    }

    #[test]
    fn test_build_example_without_optional_slot() {
        let e = build_example(&list_files(), "show the files", &BTreeMap::new()).unwrap();
        assert_eq!(e.command.as_deref(), Some("ls -la"));
        assert!(e.tags.iter().all(|t| t == "O"));
    }

    #[test]
    fn test_tags_align_and_commands_reconstruct() {
        let (intents, pools) = real();
        let train = generate_train(
            &intents,
            pools,
            20,
            &[],
            &Outside::default(),
            &mut Rng::new(1),
        )
        .unwrap();
        let test = generate_test(&intents, pools, &mut Rng::new(2)).unwrap();
        for e in train.iter().chain(&test) {
            assert_eq!(e.tokens, tokenize(&e.text), "{}", e.text);
            assert_eq!(e.tags.len(), e.tokens.len(), "{}", e.text);
            // Tokens tagged B-<slot> are exactly the slot values.
            let tagged: BTreeMap<String, String> = e
                .tags
                .iter()
                .zip(&e.tokens)
                .filter_map(|(tag, tok)| tag.strip_prefix("B-").map(|s| (s.into(), tok.clone())))
                .collect();
            assert_eq!(tagged, e.slots, "{}", e.text);
            // The command is the template filled with the slots.
            let intent = intents.iter().find(|i| i.name == e.intent).unwrap();
            let expected = intent.template.as_ref().map(|t| t.fill(&e.slots).unwrap());
            assert_eq!(e.command, expected, "{}", e.text);
        }
    }

    #[test]
    fn test_same_seed_same_examples() {
        let (intents, pools) = real();
        let a = generate_train(
            &intents,
            pools,
            10,
            &[],
            &Outside::default(),
            &mut Rng::new(42),
        )
        .unwrap();
        let b = generate_train(
            &intents,
            pools,
            10,
            &[],
            &Outside::default(),
            &mut Rng::new(42),
        )
        .unwrap();
        assert_eq!(a, b);
        let c = generate_train(
            &intents,
            pools,
            10,
            &[],
            &Outside::default(),
            &mut Rng::new(43),
        )
        .unwrap();
        assert_ne!(a, c);
    }

    #[test]
    fn test_imported_examples_join_their_intent_once() {
        let (intents, pools) = real();
        let make = |text: &str| Example {
            text: text.to_string(),
            tokens: crate::tokenize::tokenize(text),
            tags: vec!["O".to_string(); crate::tokenize::tokenize(text).len()],
            intent: "list_files".to_string(),
            slots: BTreeMap::new(),
            command: Some("ls -la".to_string()),
        };
        let imported: Vec<Example> = (0..30)
            .map(|i| make(&format!("give me the listing {i}")))
            .collect();
        // A held-out sentence equal to an imported one is never trained on.
        let mut held = vec![make("Give me the listing 4")];
        held[0].intent = "list_files".to_string();
        let without = generate_train(
            &intents,
            pools,
            40,
            &held,
            &Outside::default(),
            &mut Rng::new(3),
        )
        .unwrap();
        let with = generate_train(
            &intents,
            pools,
            40,
            &held,
            &Outside {
                imported: &imported,
                ..Default::default()
            },
            &mut Rng::new(3),
        )
        .unwrap();
        let added: Vec<_> = with
            .iter()
            .filter(|e| e.text.starts_with("give me the listing"))
            .collect();
        // Capped at IMPORT_PERCENT of per_intent (40), all list_files, the held-out one left
        // out (29 left to pick from, so 29 when the cap is above that).
        let cap = (40 * IMPORT_PERCENT / 100).min(29);
        assert_eq!(added.len(), cap);
        assert!(added.iter().all(|e| e.intent == "list_files"));
        assert!(added.iter().all(|e| e.text != "give me the listing 4"));
        assert_eq!(with.len(), without.len() + cap);
    }

    #[test]
    fn test_attacks_are_capped_unknown_examples_after_refusals() {
        let (intents, pools) = real();
        let refusals: Vec<String> = (0..50).map(|i| format!("delete user number {i}")).collect();
        let attacks: Vec<String> = (0..50)
            .map(|i| format!("crack password hash {i}"))
            .collect();
        let only_refusals = Outside {
            refusals: &refusals,
            ..Default::default()
        };
        let both = Outside {
            refusals: &refusals,
            attacks: &attacks,
            ..Default::default()
        };
        let without =
            generate_train(&intents, pools, 20, &[], &only_refusals, &mut Rng::new(5)).unwrap();
        let with = generate_train(&intents, pools, 20, &[], &both, &mut Rng::new(5)).unwrap();
        let added: Vec<_> = with
            .iter()
            .filter(|e| e.text.starts_with("crack password hash"))
            .collect();
        assert_eq!(added.len(), 20 * ATTACK_PERCENT / 100);
        assert!(
            added
                .iter()
                .all(|e| e.intent == UNKNOWN && e.command.is_none())
        );
        assert_eq!(with.len(), without.len() + added.len());
        // The refusals picked are the same with or without attacks (attacks come after them).
        let picked = |t: &[Example]| {
            let mut v: Vec<String> = t
                .iter()
                .filter(|e| e.text.starts_with("delete user"))
                .map(|e| e.text.clone())
                .collect();
            v.sort();
            v
        };
        assert_eq!(picked(&without), picked(&with));
    }

    #[test]
    fn test_outside_refusals_are_capped_unknown_examples() {
        let (intents, pools) = real();
        let refusals: Vec<String> = (0..50).map(|i| format!("delete user number {i}")).collect();
        // A held-out sentence equal to one refusal must never be trained on.
        let mut held = generate_train(
            &intents,
            pools,
            1,
            &[],
            &Outside::default(),
            &mut Rng::new(1),
        )
        .unwrap();
        held.truncate(1);
        held[0].text = "Delete user number 3".to_string();
        let without = generate_train(
            &intents,
            pools,
            20,
            &held,
            &Outside::default(),
            &mut Rng::new(5),
        )
        .unwrap();
        let with = generate_train(
            &intents,
            pools,
            20,
            &held,
            &Outside {
                refusals: &refusals,
                ..Default::default()
            },
            &mut Rng::new(5),
        )
        .unwrap();
        // Up to per_intent * REFUSAL_PERCENT / 100 more examples, all `unknown`, none held out.
        let added: Vec<_> = with
            .iter()
            .filter(|e| e.text.starts_with("delete user number"))
            .collect();
        assert_eq!(added.len(), 20 * REFUSAL_PERCENT / 100);
        assert_eq!(with.len(), without.len() + added.len());
        for e in &added {
            assert_eq!((e.intent.as_str(), &e.command), (UNKNOWN, &None));
            assert!(e.tags.iter().all(|t| t == "O"));
            assert_ne!(e.text, "delete user number 3");
        }
        // Every other example is the same as without the refusals (only the order moves).
        let mut a: Vec<_> = without.iter().map(|e| e.text.clone()).collect();
        let mut b: Vec<_> = with
            .iter()
            .filter(|e| !e.text.starts_with("delete user number"))
            .map(|e| e.text.clone())
            .collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn test_per_intent_count_and_no_duplicates() {
        let (intents, pools) = real();
        let train = generate_train(
            &intents,
            pools,
            30,
            &[],
            &Outside::default(),
            &mut Rng::new(7),
        )
        .unwrap();
        // Every intent gets 30, except `unknown`, which gets UNKNOWN_FACTOR times as many.
        assert_eq!(train.len(), 30 * (intents.len() - 1) + 30 * UNKNOWN_FACTOR);
        let unknown = train.iter().filter(|e| e.intent == UNKNOWN).count();
        assert_eq!(unknown, 30 * UNKNOWN_FACTOR);
        let unique: HashSet<String> = train.iter().map(|e| e.text.to_lowercase()).collect();
        assert_eq!(unique.len(), train.len());
    }

    #[test]
    fn test_unknown_has_no_command_or_slots() {
        let (intents, pools) = real();
        let test = generate_test(&intents, pools, &mut Rng::new(1)).unwrap();
        let unknown: Vec<_> = test.iter().filter(|e| e.intent == "unknown").collect();
        assert!(unknown.len() >= 10);
        assert!(
            unknown
                .iter()
                .all(|e| e.command.is_none() && e.slots.is_empty())
        );
    }

    #[test]
    fn test_vary_produces_each_variant() {
        let mut rng = Rng::new(11);
        let mut seen = HashSet::new();
        for _ in 0..2000 {
            seen.insert(vary("show me the files", &mut rng));
            seen.insert(vary("list the biggest files in {dir}", &mut rng));
            seen.insert(vary("check the disk usage", &mut rng));
        }
        for expected in [
            "show me the files",
            "show my files",
            "show the files",
            "view me the files",
            "list biggest files in {dir}",
            "check my disk usage",
        ] {
            assert!(seen.contains(expected), "never produced {expected:?}");
        }
    }

    #[test]
    fn test_swap_synonyms() {
        let mut rng = Rng::new(7);
        let mut words: Vec<String> = "show the biggest files in {dir}"
            .split(' ')
            .map(String::from)
            .collect();
        swap_synonyms(&mut words, 1.0, &mut rng);
        assert_eq!(words.join(" "), "show the largest files in {dir}");
        // p = 0 changes nothing; a three-word group never picks the same word.
        let mut words = vec!["folder".to_string()];
        swap_synonyms(&mut words, 0.0, &mut rng);
        assert_eq!(words, ["folder"]);
        for _ in 0..20 {
            let mut words = vec!["folder".to_string()];
            swap_synonyms(&mut words, 1.0, &mut rng);
            assert!(words[0] == "directory" || words[0] == "dir", "{words:?}");
        }
    }

    #[test]
    fn test_vary_keeps_placeholders_and_is_reproducible() {
        let text = "show me the files in the {dir} folder";
        let (mut a, mut b) = (Rng::new(5), Rng::new(5));
        for _ in 0..500 {
            let v = vary(text, &mut a);
            assert_eq!(v.matches("{dir}").count(), 1, "{v}");
            assert!(!v.is_empty() && !v.contains("  "), "{v:?}");
            assert_eq!(v, vary(text, &mut b));
        }
    }

    /// A variant of one intent's sentence must never be another intent's sentence: that would
    /// teach the model contradictory labels.
    #[test]
    fn test_variants_never_cross_intents() {
        let (intents, _) = real();
        let mut owner: HashMap<String, &str> = HashMap::new();
        for intent in &intents {
            for p in &intent.phrasings {
                owner.insert(p.text.to_lowercase(), intent.name);
            }
        }
        let mut rng = Rng::new(3);
        for intent in &intents {
            for p in &intent.phrasings {
                for _ in 0..5 {
                    let v = vary(&p.text, &mut rng).to_lowercase();
                    if let Some(other) = owner.get(&v) {
                        assert_eq!(
                            *other, intent.name,
                            "variant {v:?} of {} is a phrasing of {other}",
                            intent.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_contractions() {
        let mut rng = Rng::new(3);
        let mut seen = HashSet::new();
        for _ in 0..200 {
            seen.insert(contract("What is in {dir}", &mut rng));
        }
        assert!(seen.contains("What is in {dir}"));
        assert!(seen.contains("what's in {dir}"));
        assert!(seen.contains("whats in {dir}"));
        // Words that only look similar are left alone.
        assert_eq!(contract("whatis in it", &mut rng), "whatis in it");
    }

    #[test]
    fn test_every_line_gets_sampled() {
        // ping_host has a one-expansion line ("ping {host}"); line-first sampling must use it.
        let (intents, pools) = real();
        let train = generate_train(
            &intents,
            pools,
            80,
            &[],
            &Outside::default(),
            &mut Rng::new(42),
        )
        .unwrap();
        let pings = train
            .iter()
            .filter(|e| {
                e.intent == "ping_host" && e.tokens.iter().any(|t| t.eq_ignore_ascii_case("ping"))
            })
            .count();
        assert!(pings >= 5, "only {pings} examples use the word ping");
    }

    #[test]
    fn test_wrap_keeps_placeholder_token() {
        let mut rng = Rng::new(9);
        for _ in 0..200 {
            let w = wrap(Kind::Do, "show {dir}", &mut rng);
            assert!(tokenize(&w).contains(&"{dir}".to_string()), "{w}");
        }
    }

    #[test]
    fn test_intent_infos() {
        let (intents, _) = real();
        let infos = intent_infos(&intents);
        let find = infos.iter().find(|i| i.name == "find_by_name").unwrap();
        assert_eq!(
            find.command.as_deref(),
            Some("find {dir=.} -name {pattern}")
        );
        assert_eq!(find.slots.len(), 2);
        assert_eq!(find.slots[0].default.as_deref(), Some("."));
        assert!(find.slots[1].required);
        let unknown = infos.iter().find(|i| i.name == "unknown").unwrap();
        assert!(unknown.command.is_none());
    }
}
