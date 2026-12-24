// Write the GPT corpus (add-tiny-gpt): `make gpt-data` → data/gpt/{train,dev}.txt, one
// transcript per line. Reads the command dataset written by `make commands-data` (its train and
// dev splits only; the test split is never part of the corpus). See dataset/src/gpt/corpus.rs.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dataset::gpt::corpus::{self, CommandExample, Sizes};

const USAGE: &str = "\
Write the GPT corpus (chat transcripts) for `intent train-gpt`.

Usage: gpt-corpus [--commands DIR] [--out DIR] [--seed N]

  --commands DIR  The command dataset (make commands-data)  [default: data/commands]
  --out DIR       Where to write train.txt and dev.txt      [default: data/gpt]
  --seed N        Random seed (same seed = same files)       [default: 42]
  --rust DIR      Verified Rust examples (add-rust-knowledge)   [default: rust-kb/src]
  --logs N        teach N explained logs of each kind, and with --knowledge also how to
                  detect and prevent each topic
  --knowledge DIR  also teach short security facts from agent/knowledge
  --skills FILE   The agent's learned tools (cyore `learn`/`teach`): their taught forms are
                  allowed in the corpus, as `dataset --skills` added them to the dataset";

fn read_examples(path: &Path) -> Result<Vec<CommandExample>, String> {
    let text = fs::read_to_string(path).map_err(|e| {
        format!(
            "{}: {e}. Generate the command dataset first with `make commands-data`.",
            path.display()
        )
    })?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(n, line)| {
            let v: serde_json::Value = serde_json::from_str(line)
                .map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))?;
            let field = |name: &str| v.get(name).and_then(|x| x.as_str()).map(String::from);
            Ok(CommandExample {
                text: field("text")
                    .ok_or_else(|| format!("{}:{}: no text", path.display(), n + 1))?,
                intent: field("intent").unwrap_or_default(),
                command: field("command"),
                slots: v
                    .get("slots")
                    .and_then(|s| s.as_object())
                    .map(|m| {
                        m.iter()
                            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                            .collect()
                    })
                    .unwrap_or_default(),
            })
        })
        .collect()
}

fn write_atomic(dir: &Path, name: &str, contents: &str) -> Result<(), String> {
    let path = dir.join(name);
    let tmp = dir.join(format!("{name}.tmp"));
    fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(contents.as_bytes()))
        .and_then(|_| fs::rename(&tmp, &path))
        .map_err(|e| format!("could not write {}: {e}", path.display()))
}

fn run(args: &[String]) -> Result<(), String> {
    let (mut commands, mut out, mut seed) = (
        PathBuf::from("data/commands"),
        PathBuf::from("data/gpt"),
        42u64,
    );
    let mut skills: Option<PathBuf> = None;
    let mut rust_dir = PathBuf::from("rust-kb/src");
    let mut knowledge: Option<PathBuf> = None;
    // Explained logs per kind (logs.rs), and detect/prevent answers next to the short facts.
    let mut logs = 0usize;
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let value = iter
            .next()
            .ok_or_else(|| format!("{flag} needs a value\n\n{USAGE}"))?;
        match flag.as_str() {
            "--commands" => commands = PathBuf::from(value),
            "--out" => out = PathBuf::from(value),
            "--skills" => skills = Some(PathBuf::from(value)),
            "--knowledge" => knowledge = Some(PathBuf::from(value)),
            "--logs" => {
                logs = value
                    .parse()
                    .map_err(|_| format!("--logs: bad value {value}"))?
            }
            "--rust" => rust_dir = PathBuf::from(value),
            "--seed" => {
                seed = value
                    .parse()
                    .map_err(|_| format!("--seed: bad value {value}"))?
            }
            _ => return Err(format!("unknown option '{flag}'\n\n{USAGE}")),
        }
    }
    // The taught forms, as command templates ("tree {dir}"), so their commands pass the check.
    let mut learned = Vec::new();
    if let Some(file) = &skills {
        let text = fs::read_to_string(file)
            .map_err(|e| format!("could not read {}: {e}", file.display()))?;
        let (tools, _) = dataset::learned::parse(&text);
        for (_, command) in tools.iter().flat_map(|t| &t.forms) {
            learned.push(dataset::template::Template::parse(command)?);
        }
    }
    // The Rust examples, if this checkout has them (they are checked here and tested as a crate).
    let rust = if rust_dir.is_dir() {
        dataset::gpt::rust_kb::load(&rust_dir).map_err(|errors| {
            format!(
                "the Rust examples are not valid:\n  {}",
                errors.join("\n  ")
            )
        })?
    } else {
        Vec::new()
    };
    let train = read_examples(&commands.join("train.jsonl"))?;
    let dev = read_examples(&commands.join("dev.jsonl"))?;
    let mut corpus = corpus::build_with(&train, &dev, &Sizes::default(), seed, &learned, &rust)
        .map_err(|errors| format!("the corpus is not valid:\n  {}", errors.join("\n  ")))?;
    // Security facts, training only, so the dev corpus stays comparable with and without them.
    if let Some(dir) = &knowledge {
        let before = corpus.train.len();
        for file in ["owasp-top10.md", "mitre-attack.md", "nist-csf.md"] {
            let path = dir.join(file);
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("could not read {}: {e}", path.display()))?;
            for (name, answer) in dataset::gpt::facts::facts(&text) {
                for q in dataset::gpt::facts::QUESTIONS {
                    let asked = q.replace("{name}", &name);
                    corpus.train.push(corpus::said(&asked, &answer));
                }
            }
            // Only with the logs: the longer set, trained if the short one was learned.
            if logs > 0 {
                for (asked, answer) in dataset::gpt::facts::detect_and_prevent(&text) {
                    corpus.train.push(corpus::said(&asked, &answer));
                }
            }
        }
        println!("Added {} security facts.", corpus.train.len() - before);
    }
    if logs > 0 {
        use dataset::gpt::{logs as log, outputs::Split};
        let mut rng = dataset::random::Rng::new(seed);
        let mut dev = Vec::new();
        for index in 0..log::KINDS.len() {
            for _ in 0..logs {
                let s = log::sample(index, Split::Train, &mut rng);
                corpus.train.push(corpus::output_transcript(&s));
            }
            for _ in 0..5 {
                dev.push(corpus::output_transcript(&log::sample(
                    index,
                    Split::Dev,
                    &mut rng,
                )));
            }
        }
        // In a file of its own, so dev.txt stays comparable with older models.
        fs::create_dir_all(&out).map_err(|e| format!("could not create {}: {e}", out.display()))?;
        write_atomic(&out, "dev-logs.txt", &corpus::to_text(&dev))?;
        println!("Added {} explained logs.", logs * log::KINDS.len());
    }
    if knowledge.is_some() || logs > 0 {
        dataset::random::Rng::new(seed).shuffle(&mut corpus.train);
    }
    // Held-out requests (dev, test, and the human set when it exists) never appear in training.
    // Only a count is printed: the human set's sentences are never shown.
    let mut held_out = std::collections::HashSet::new();
    for set in ["dev", "test", "human"] {
        let path = commands.join(format!("{set}.jsonl"));
        if path.exists() {
            held_out.extend(
                read_examples(&path)?
                    .into_iter()
                    .map(|e| e.text.trim().to_lowercase()),
            );
        }
    }
    let dropped = corpus::drop_held_out(&mut corpus.train, &held_out);
    if dropped > 0 {
        println!("Left out {dropped} training transcript(s) whose request is a held-out one.");
    }
    fs::create_dir_all(&out).map_err(|e| format!("could not create {}: {e}", out.display()))?;
    let (train_text, dev_text) = (corpus::to_text(&corpus.train), corpus::to_text(&corpus.dev));
    write_atomic(&out, "train.txt", &train_text)?;
    write_atomic(&out, "dev.txt", &dev_text)?;
    println!(
        "Wrote {} training transcripts ({:.1} MB) and {} development transcripts to {}/",
        corpus.train.len(),
        train_text.len() as f64 / 1e6,
        corpus.dev.len(),
        out.display()
    );
    if !rust.is_empty() {
        println!(
            "  including {} verified Rust examples from {}",
            rust.len(),
            rust_dir.display()
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
