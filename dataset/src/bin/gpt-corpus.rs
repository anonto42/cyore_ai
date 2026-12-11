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
  --seed N        Random seed (same seed = same files)       [default: 42]";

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
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let value = iter
            .next()
            .ok_or_else(|| format!("{flag} needs a value\n\n{USAGE}"))?;
        match flag.as_str() {
            "--commands" => commands = PathBuf::from(value),
            "--out" => out = PathBuf::from(value),
            "--seed" => {
                seed = value
                    .parse()
                    .map_err(|_| format!("--seed: bad value {value}"))?
            }
            _ => return Err(format!("unknown option '{flag}'\n\n{USAGE}")),
        }
    }
    let train = read_examples(&commands.join("train.jsonl"))?;
    let dev = read_examples(&commands.join("dev.jsonl"))?;
    let corpus = corpus::build(&train, &dev, &Sizes::default(), seed)
        .map_err(|errors| format!("the corpus is not valid:\n  {}", errors.join("\n  ")))?;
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
