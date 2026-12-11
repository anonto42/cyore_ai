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

use crate::catalog::ALLOWLIST;
use crate::gpt::{cards, outputs, plans};
use crate::random::Rng;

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
}

impl Default for Sizes {
    fn default() -> Self {
        Sizes {
            outputs_train: 250,
            outputs_dev: 20,
            plans_train: 1500,
            plans_dev: 100,
            answer_repeats: 2,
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

fn said(request: &str, reply: &str) -> String {
    format!("{USER}{}{CYORE}{reply}{END}", request.trim())
}

fn command_reply(command: &str) -> String {
    format!("{CMD}{command}{CMD_END}")
}

/// The commands Cyore may write: an allowlisted program, no shell syntax at all (the agent never
/// uses a shell, and the model must never see one in its examples).
pub fn check_command(command: &str) -> Result<(), String> {
    let program = command.split_whitespace().next().unwrap_or("");
    if !ALLOWLIST.contains(&program) {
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

fn output_transcript(s: &outputs::Sample) -> String {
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
    let mut rng = Rng::new(seed);
    let mut train = command_transcripts(train_commands, &mut rng);
    let mut dev = command_transcripts(dev_commands, &mut rng);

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
            if let Err(e) = check_command(c) {
                errors.push(e);
            }
        }
    }
    errors.sort();
    errors.dedup();
    if !errors.is_empty() {
        return Err(errors);
    }
    // A seeded shuffle, so a file read in part (e.g. `intent train-gpt --limit`) has every kind.
    rng.shuffle(&mut train);
    Ok(Corpus { train, dev })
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
        }
    }

    fn small() -> Sizes {
        Sizes {
            outputs_train: 3,
            outputs_dev: 2,
            plans_train: 20,
            plans_dev: 5,
            answer_repeats: 1,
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
