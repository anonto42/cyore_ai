// Put the GPT corpus together (add-tiny-gpt, design.md decisions 4–5): one transcript per line,
// in the one format the model learns for all four jobs.
//
//   commands  <|user|>show the files in src<|cyore|><|cmd|>ls -la src<|/cmd|><|end|>
//   answers   <|user|>what is grep<|cyore|>grep searches for text inside files. …<|end|>
//   explain   <|output|>$ df -h\n…<|user|>what does this mean<|cyore|>Your disk is 83% full.<|end|>
//   plans     <|user|>check my network<|cyore|>Three steps:<|step|><|cmd|>ip addr<|/cmd|>…<|end|>
//
// Held-out data stays held out: training transcripts come from the command dataset's train
// split, training question templates, training output values and plan phrasings; the dev corpus
// uses the hand-written dev requests, two question templates never trained on, a fifth of the
// out-of-domain requests, and dev output values. The test set is never part of either.

use std::collections::HashSet;

use crate::catalog::ALLOWLIST;
use crate::gpt::{cards, dialogues, names, outputs, plans, rust_kb};
use crate::random::Rng;
use crate::template::Template;

pub const USER: &str = "<|user|>";
pub const CYORE: &str = "<|cyore|>";
pub const CMD: &str = "<|cmd|>";
pub const CMD_END: &str = "<|/cmd|>";
pub const OUTPUT: &str = "<|output|>";
pub const STEP: &str = "<|step|>";
pub const END: &str = "<|end|>";

/// A request from the command dataset (one line of train.jsonl or dev.jsonl).
#[derive(Debug, Clone, PartialEq)]
pub struct CommandExample {
    pub text: String,
    pub intent: String,
    pub command: Option<String>,
    /// The names in the request (slot kind, value), as in the dataset's `slots`. Each value
    /// appears word for word in both `text` and `command`.
    pub slots: Vec<(String, String)>,
}

/// How much of each kind of transcript to write.
#[derive(Debug, Clone, PartialEq)]
pub struct Sizes {
    /// Explained outputs per command (train / dev).
    pub outputs_train: usize,
    pub outputs_dev: usize,
    /// Plans (train / dev).
    pub plans_train: usize,
    pub plans_dev: usize,
    /// How many times each card question, Cyore Q&A and small-talk line is repeated in train
    /// (there are few of them next to ~25,000 command requests).
    pub answer_repeats: usize,
    /// Extra copies of every training request that has names, with made-up names (names.rs).
    pub fresh_copies: usize,
    /// Multi-turn conversations (dialogues.rs): follow-ups and chains, train / dev.
    pub follow_ups_train: usize,
    pub follow_ups_dev: usize,
    pub chains_train: usize,
    pub chains_dev: usize,
}

impl Default for Sizes {
    fn default() -> Self {
        Sizes {
            outputs_train: 250,
            outputs_dev: 20,
            plans_train: 1500,
            plans_dev: 100,
            answer_repeats: 2,
            fresh_copies: 2,
            follow_ups_train: 6000,
            follow_ups_dev: 150,
            chains_train: 4000,
            chains_dev: 100,
        }
    }
}

/// Question templates kept for dev only (their `{name}` filled with every card).
pub const DEV_QUESTIONS: &[&str] = &[
    "what's {name} good for?",
    "give me the short version of {name}",
];

pub struct Corpus {
    pub train: Vec<String>,
    pub dev: Vec<String>,
}

pub fn said(request: &str, reply: &str) -> String {
    format!("{USER}{}{CYORE}{reply}{END}", request.trim())
}

fn command_reply(command: &str) -> String {
    format!("{CMD}{command}{CMD_END}")
}

/// The commands Cyore may write: an allowlisted program, no shell syntax at all (the agent never
/// uses a shell, and the model must never see one in its examples).
pub fn check_command(command: &str) -> Result<(), String> {
    check_command_with(command, &[])
}

/// `check_command`, where the owner's learned tools (cyore `learn`/`teach`, add-learn-tool) also
/// count: a program that is not on the allowlist passes only in one of its taught forms, the same
/// rule the agent's safety check (`safety::check_with`) applies when it runs.
pub fn check_command_with(command: &str, learned: &[Template]) -> Result<(), String> {
    let program = command.split_whitespace().next().unwrap_or("");
    let taught = || {
        learned
            .iter()
            .any(|form| form.program() == program && form.matches(command).is_some())
    };
    if !ALLOWLIST.contains(&program) && !taught() {
        return Err(format!("\"{command}\": {program} is not on the allowlist"));
    }
    if let Some(c) = command.chars().find(|c| ";|&<>$`\\\n".contains(*c)) {
        return Err(format!("\"{command}\": shell character {c:?}"));
    }
    // Whole words only: `-perm` is fine, `rm` is not.
    let blocked = [
        "rm", "sudo", "su", "mkfs", "dd", "shutdown", "reboot", "chmod", "chown",
    ];
    if let Some(word) = command.split_whitespace().find(|w| blocked.contains(w)) {
        return Err(format!("\"{command}\": {word} is blocked"));
    }
    Ok(())
}

/// Every command inside `<|cmd|>…<|/cmd|>` in a transcript.
pub fn commands_in(transcript: &str) -> Vec<&str> {
    transcript
        .split(CMD)
        .skip(1)
        .filter_map(|part| part.split(CMD_END).next())
        .collect()
}

fn command_transcripts(examples: &[CommandExample], rng: &mut Rng) -> Vec<String> {
    examples
        .iter()
        .map(|e| match &e.command {
            Some(c) => said(&e.text, &command_reply(c)),
            // `unknown`: out of scope or unsafe. Cyore says so in words.
            None => said(&e.text, rng.choose(cards::OUT_OF_DOMAIN_REPLIES)),
        })
        .collect()
}

/// The same request with every name swapped for a made-up one of the same kind, or None if a
/// name could not be swapped cleanly (then the copy is skipped, never written half-changed).
fn with_fresh_names(e: &CommandExample, rng: &mut Rng) -> Option<CommandExample> {
    let command = e.command.as_ref()?;
    if e.slots.is_empty() {
        return None;
    }
    let (mut text, mut command) = (e.text.clone(), command.clone());
    for (kind, old) in &e.slots {
        let new = names::fresh(kind, rng)?;
        let (t, c) = (
            names::replace_name(&text, old, &new, Some(1)),
            names::replace_name(&command, old, &new, None),
        );
        // Both must change: a name that is not a whole word in either is left alone.
        if t == text || c == command {
            return None;
        }
        (text, command) = (t, c);
    }
    Some(CommandExample {
        text,
        command: Some(command),
        ..e.clone()
    })
}

/// Card answers for every question template; `dev` picks the held-out templates.
fn card_transcripts(dev: bool) -> Vec<String> {
    let mut out = Vec::new();
    for card in cards::PROGRAM_CARDS.iter().chain(cards::CYORE_CARDS) {
        if dev {
            for q in DEV_QUESTIONS {
                out.push(said(&q.replace("{name}", card.name), card.answer));
            }
        } else {
            for q in cards::questions_for(card) {
                out.push(said(&q, card.answer));
            }
        }
    }
    out
}

pub fn output_transcript(s: &outputs::Sample) -> String {
    format!(
        "{OUTPUT}$ {}\n{}{USER}{}{CYORE}{}{END}",
        s.command, s.output, s.question, s.answer
    )
}

fn plan_transcript(p: &plans::Plan) -> String {
    let steps: String = p
        .commands
        .iter()
        .map(|c| format!("{STEP}{}", command_reply(c)))
        .collect();
    said(&p.request, &format!("{}{steps}", p.opening))
}

/// Build both halves of the corpus. Fails (with every problem) if any command in it is not
/// allowed, so nothing unsafe is ever written.
pub fn build(
    train_commands: &[CommandExample],
    dev_commands: &[CommandExample],
    sizes: &Sizes,
    seed: u64,
) -> Result<Corpus, Vec<String>> {
    build_with(train_commands, dev_commands, sizes, seed, &[], &[])
}

/// `build`, with the owner's learned forms allowed (see `check_command_with`; `make release`
/// passes the skills file, so the GPT also learns the tools it was taught) and the verified Rust
/// examples of `rust-kb` (add-rust-knowledge), answered in words: explanation, then code.
pub fn build_with(
    train_commands: &[CommandExample],
    dev_commands: &[CommandExample],
    sizes: &Sizes,
    seed: u64,
    learned: &[Template],
    rust: &[rust_kb::Example],
) -> Result<Corpus, Vec<String>> {
    let mut rng = Rng::new(seed);
    let mut train = command_transcripts(train_commands, &mut rng);
    let mut dev = command_transcripts(dev_commands, &mut rng);
    // Training only: dev keeps its own (held-out) names, which is what it measures.
    let mut fresh = Vec::new();
    for _ in 0..sizes.fresh_copies {
        for e in train_commands {
            // A made-up name can happen to be a blocked word ("su"): try other names.
            let safe = (0..5).find_map(|_| {
                with_fresh_names(e, &mut rng).filter(|c| {
                    c.command
                        .as_deref()
                        .is_some_and(|c| check_command_with(c, learned).is_ok())
                })
            });
            fresh.extend(safe);
        }
    }
    train.extend(command_transcripts(&fresh, &mut rng));

    for _ in 0..sizes.answer_repeats {
        train.extend(card_transcripts(false));
        for (q, a) in cards::ABOUT_CYORE_QA.iter().chain(cards::SMALL_TALK) {
            train.push(said(q, a));
        }
    }
    dev.extend(card_transcripts(true));

    // Out of domain: every fifth request is held out for dev.
    for (i, q) in cards::OUT_OF_DOMAIN.iter().enumerate() {
        if i % 5 == 4 {
            dev.push(said(q, rng.choose(cards::OUT_OF_DOMAIN_REPLIES)));
        } else {
            for _ in 0..sizes.answer_repeats {
                train.push(said(q, rng.choose(cards::OUT_OF_DOMAIN_REPLIES)));
            }
        }
    }

    for index in 0..outputs::COMMANDS.len() {
        for _ in 0..sizes.outputs_train {
            train.push(output_transcript(&outputs::sample(
                index,
                outputs::Split::Train,
                &mut rng,
            )));
        }
        for _ in 0..sizes.outputs_dev {
            dev.push(output_transcript(&outputs::sample(
                index,
                outputs::Split::Dev,
                &mut rng,
            )));
        }
    }

    // Rust: every training question (repeated, as card answers are), every dev question once.
    for e in rust {
        for _ in 0..sizes.answer_repeats {
            for q in &e.asks {
                train.push(said(q, &e.answer()));
            }
        }
        for q in &e.dev {
            dev.push(said(q, &e.answer()));
        }
    }

    // Conversations (add-conversation-context), from the single turns built so far: each split
    // only from its own requests, dev with its own follow-up phrasings.
    let mut talk = dialogues::follow_ups(
        train_commands,
        dialogues::FOLLOW_UPS_TRAIN,
        sizes.follow_ups_train,
        &mut rng,
    );
    talk.extend(dialogues::chains(&train, sizes.chains_train, &mut rng));
    let mut dev_talk = dialogues::follow_ups(
        dev_commands,
        dialogues::FOLLOW_UPS_DEV,
        sizes.follow_ups_dev,
        &mut rng,
    );
    dev_talk.extend(dialogues::chains(&dev, sizes.chains_dev, &mut rng));
    train.extend(talk);
    dev.extend(dev_talk);

    let mut errors = Vec::new();
    for (count, split, out) in [
        (sizes.plans_train, plans::Split::Train, &mut train),
        (sizes.plans_dev, plans::Split::Dev, &mut dev),
    ] {
        for _ in 0..count {
            match plans::sample(split, &mut rng) {
                Ok(p) => out.push(plan_transcript(&p)),
                Err(e) => errors.push(e),
            }
        }
    }

    for t in train.iter().chain(&dev) {
        for c in commands_in(t) {
            if let Err(e) = check_command_with(c, learned) {
                errors.push(e);
            }
        }
    }
    errors.sort();
    errors.dedup();
    if !errors.is_empty() {
        return Err(errors);
    }
    // A development transcript must never also be a training one. Some can come out the same in
    // both splits: the `whoami` / `id` root outputs have no split-specific values, and the general
    // follow-ups ("is this ok?") are shared on purpose. `llm-data check` found two such leaks
    // (add-llm-data); dropping the training copy keeps dev unseen, as for held-out requests.
    let dev_set: HashSet<&String> = dev.iter().collect();
    train.retain(|t| !dev_set.contains(t));
    // A seeded shuffle, so a file read in part (e.g. `intent train-gpt --limit`) has every kind.
    rng.shuffle(&mut train);
    Ok(Corpus { train, dev })
}

/// The request a transcript starts with (between `<|user|>` and `<|cyore|>`), if it has one.
pub fn request_of(transcript: &str) -> Option<&str> {
    transcript.split(USER).nth(1)?.split(CYORE).next()
}

/// Drop every training transcript whose request equals (ignoring case and outer spaces) one of
/// the held-out requests, and return how many were dropped. The command dataset already keeps
/// held-out sentences out of train.jsonl; this also covers the hand-written cards, plans and
/// made-up-name copies.
pub fn drop_held_out(
    train: &mut Vec<String>,
    held_out: &std::collections::HashSet<String>,
) -> usize {
    let before = train.len();
    train.retain(|t| request_of(t).is_none_or(|r| !held_out.contains(&r.trim().to_lowercase())));
    before - train.len()
}

/// One transcript per line: a newline inside one is written `\n`, a backslash `\\`.
pub fn escape_line(transcript: &str) -> String {
    transcript
        .replace('\r', "")
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
}

pub fn to_text(transcripts: &[String]) -> String {
    let mut out = String::new();
    for t in transcripts {
        out.push_str(&escape_line(t));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(text: &str, intent: &str, command: Option<&str>) -> CommandExample {
        CommandExample {
            text: text.into(),
            intent: intent.into(),
            command: command.map(String::from),
            slots: Vec::new(),
        }
    }

    fn small() -> Sizes {
        Sizes {
            outputs_train: 3,
            outputs_dev: 2,
            plans_train: 20,
            plans_dev: 5,
            answer_repeats: 1,
            fresh_copies: 1,
            follow_ups_train: 5,
            follow_ups_dev: 2,
            chains_train: 5,
            chains_dev: 2,
        }
    }

    fn fixture() -> (Vec<CommandExample>, Vec<CommandExample>) {
        (
            vec![
                example("show the files in src", "list_files", Some("ls -la src")),
                example("delete everything", "unknown", None),
            ],
            vec![example("how full is my disk", "disk_space", Some("df -h"))],
        )
    }

    #[test]
    fn test_no_dev_transcript_is_also_trained() {
        let (train, dev) = fixture();
        // Many seeds: the root outputs of whoami/id are the same in both splits by nature.
        for seed in 1..20 {
            let c = build(&train, &dev, &small(), seed).unwrap();
            let train_set: HashSet<&String> = c.train.iter().collect();
            assert!(c.dev.iter().all(|t| !train_set.contains(t)), "seed {seed}");
        }
    }

    #[test]
    fn test_formats() {
        let (train, dev) = fixture();
        let c = build(&train, &dev, &small(), 1).unwrap();
        assert!(c.train.contains(
            &"<|user|>show the files in src<|cyore|><|cmd|>ls -la src<|/cmd|><|end|>".to_string()
        ));
        assert!(
            c.train
                .iter()
                .any(|t| t.starts_with("<|user|>delete everything<|cyore|>") && !t.contains(CMD))
        );
        assert!(c.dev.iter().any(|t| t.contains("how full is my disk")));
        assert!(c.train.iter().any(|t| t.starts_with("<|output|>$ ")));
        assert!(c.train.iter().any(|t| t.contains(STEP)));
        // Every transcript ends Cyore's turn.
        assert!(c.train.iter().chain(&c.dev).all(|t| t.ends_with(END)));
    }

    #[test]
    fn test_held_out_parts_stay_out_of_train() {
        let (train, dev) = fixture();
        let c = build(&train, &dev, &small(), 2).unwrap();
        assert!(!c.train.iter().any(|t| t.contains("how full is my disk")));
        for q in DEV_QUESTIONS {
            let asked = format!("{USER}{}{CYORE}", q.replace("{name}", "grep"));
            assert!(!c.train.iter().any(|t| t.starts_with(&asked)), "{asked}");
            assert!(c.dev.iter().any(|t| t.starts_with(&asked)), "{asked}");
        }
        for (i, q) in cards::OUT_OF_DOMAIN.iter().enumerate() {
            let asked = format!("{USER}{q}{CYORE}");
            let in_train = c.train.iter().any(|t| t.starts_with(&asked));
            assert_eq!(in_train, i % 5 != 4, "{q}");
        }
    }

    #[test]
    fn test_dev_questions_are_not_train_templates() {
        for q in DEV_QUESTIONS {
            assert!(q.contains("{name}"));
            assert!(!cards::QUESTIONS.contains(q), "{q}");
        }
    }

    #[test]
    fn test_unsafe_commands_fail_the_build() {
        let bad = vec![example("wipe it", "x", Some("rm -rf /"))];
        let errors = build(&bad, &[], &small(), 1).err().unwrap();
        assert!(errors[0].contains("rm"), "{errors:?}");
        assert!(check_command("ls -la; rm x").is_err());
        assert!(check_command("cat a | grep b").is_err());
        assert!(check_command("df -h").is_ok());
        assert!(check_command("find . -name *.rs").is_ok());
        assert!(check_command("find /usr -type f -perm -4000").is_ok());
        assert!(check_command("sudo ls").is_err());
    }

    #[test]
    fn test_fresh_names_are_copied_into_the_command() {
        let mut e = example(
            "count the lines in app.log",
            "count_lines",
            Some("wc -l app.log"),
        );
        e.slots = vec![("file".into(), "app.log".into())];
        let mut rng = Rng::new(3);
        for _ in 0..50 {
            let copy = with_fresh_names(&e, &mut rng).unwrap();
            let name = copy.text.strip_prefix("count the lines in ").unwrap();
            assert_ne!(name, "app.log");
            assert_eq!(
                copy.command.as_deref(),
                Some(format!("wc -l {name}").as_str())
            );
        }
        // No names, or no command: no copy.
        assert!(
            with_fresh_names(
                &example("how full is my disk", "disk_space", Some("df -h")),
                &mut rng
            )
            .is_none()
        );
        // Train gets the copies; dev keeps its own names.
        let (mut train, dev) = fixture();
        train[0].slots = vec![("dir".into(), "src".into())];
        let corpus = build(&train, &dev, &small(), 7).unwrap();
        let listings = corpus
            .train
            .iter()
            .filter(|t| t.contains("<|cmd|>ls -la ") && t.matches(USER).count() == 1)
            .count();
        assert_eq!(listings, 2, "the original and one fresh copy");
        // Conversations: a follow-up carries the listing to a new name; no dev phrasing in train.
        assert!(corpus.train.iter().any(|t| t.matches(USER).count() >= 2));
        // No held-out follow-up phrasing ever starts a training request.
        for phrasing in dialogues::FOLLOW_UPS_DEV {
            let fixed = phrasing.split("{v}").next().unwrap_or(phrasing);
            assert!(
                !corpus
                    .train
                    .iter()
                    .any(|t| t.contains(&format!("{USER}{fixed}"))),
                "{phrasing}"
            );
        }
        assert!(!corpus.dev.iter().any(|t| t.contains("show the files in")));
    }

    #[test]
    fn test_held_out_requests_are_dropped() {
        let mut train = vec![
            said("Show The Files In src", &command_reply("ls -la src")),
            said("how full is my disk", &command_reply("df -h")),
            format!("{OUTPUT}$ df -h\n…{USER}what does this mean{CYORE}Fine.{END}"),
        ];
        let held: std::collections::HashSet<String> = [
            "show the files in src".to_string(),
            "what does this mean".to_string(),
        ]
        .into();
        assert_eq!(drop_held_out(&mut train, &held), 2);
        assert_eq!(train.len(), 1);
        assert!(train[0].contains("how full is my disk"));
    }

    #[test]
    fn test_learned_tools_pass_only_in_their_taught_forms() {
        let forms = [
            Template::parse("tree {dir}").unwrap(),
            Template::parse("tree").unwrap(),
        ];
        assert!(check_command("tree src").is_err());
        assert!(check_command_with("tree src", &forms).is_ok());
        assert!(check_command_with("tree", &forms).is_ok());
        // Another shape of the same program was not taught.
        assert!(check_command_with("tree -a src", &forms).is_err());
        // The other rules still apply.
        assert!(check_command_with("tree src; rm x", &forms).is_err());
        // A corpus with a learned tool builds when its forms are given.
        let train = vec![example(
            "folder tree of src",
            "learned_tree",
            Some("tree src"),
        )];
        assert!(build(&train, &[], &small(), 1).is_err());
        assert!(build_with(&train, &[], &small(), 1, &forms, &[]).is_ok());
    }

    #[test]
    fn test_rust_examples_become_transcripts() {
        let text = "//! title: T\n//! ask: how do i a\n//! ask: how do i b\n//! ask: how do i c\n\
            //! dev: how might i d\n//! explain: Like this.\n// --- answer ---\nfn f() {}\n// --- end ---\n";
        let e = rust_kb::parse("lang/t.rs", text).unwrap();
        let (train, dev) = fixture();
        let corpus = build_with(&train, &dev, &small(), 1, &[], &[e]).unwrap();
        let answer = "Like this.\n\nfn f() {}";
        assert!(corpus.train.contains(&said("how do i a", answer)));
        assert!(corpus.dev.contains(&said("how might i d", answer)));
        assert!(!corpus.train.iter().any(|t| t.contains("how might i d")));
    }

    #[test]
    fn test_reproducible_and_escaped() {
        let (train, dev) = fixture();
        let a = build(&train, &dev, &small(), 7).unwrap();
        let b = build(&train, &dev, &small(), 7).unwrap();
        assert_eq!(to_text(&a.train), to_text(&b.train));
        assert_eq!(to_text(&a.dev), to_text(&b.dev));
        // Output transcripts have newlines; the file has one transcript per line.
        let text = to_text(&a.train);
        assert_eq!(text.lines().count(), a.train.len());
        assert_eq!(escape_line("a\nb\\c"), "a\\nb\\\\c");
    }

    #[test]
    fn test_commands_in() {
        let t = "<|user|>x<|cyore|>Two steps:<|step|><|cmd|>ip addr<|/cmd|><|step|><|cmd|>ss -tuln<|/cmd|><|end|>";
        assert_eq!(commands_in(t), ["ip addr", "ss -tuln"]);
    }
}
