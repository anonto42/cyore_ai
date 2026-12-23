// Generate the Stage 2 command dataset: validate the catalog, expand it into training and
// development and test examples, and write them to JSON Lines files. See dataset/README.md.

mod generate;
mod random;
mod validate;

// Shared with other crates through the library (src/lib.rs).
use dataset::{catalog, template, tokenize};

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use generate::{Example, Outside, generate_dev, generate_test, generate_train, intent_infos};
use random::Rng;
use validate::{
    check_dev_test_disjoint, check_disjoint, counts_per_intent, prepare, prepare_learned,
};

const USAGE: &str = "\
Generate the command dataset (intents, slots, phrasings) for the Stage 2 models.

Usage: dataset [OPTIONS]

Options:
  --out <DIR>         Output directory                    [default: data/commands]
  --seed <N>          Random seed (same seed = same files) [default: 42]
  --per-intent <N>    Training examples per intent        [default: 300]
  --human <FILE>      Human-written test set              [default: dataset/human_test.txt]
  --skills <FILE>     The agent's learned tools (cyore `learn`): each form becomes a
                      training intent                      [default: none]
  --help              Show this message";

#[derive(Debug, PartialEq)]
struct Config {
    out: PathBuf,
    seed: u64,
    per_intent: usize,
    /// A test set written by a person (see src/human.rs); may be missing or comments only.
    human: PathBuf,
    /// The agent's learned tools (add-learn-tool), if given.
    skills: Option<PathBuf>,
}

/// None means "--help was given".
fn parse_args(args: &[String]) -> Result<Option<Config>, String> {
    let mut config = Config {
        out: PathBuf::from("data/commands"),
        human: PathBuf::from("dataset/human_test.txt"),
        seed: 42,
        per_intent: 300,
        skills: None,
    };
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        if flag == "--help" || flag == "-h" {
            return Ok(None);
        }
        if !matches!(
            flag.as_str(),
            "--out" | "--seed" | "--per-intent" | "--human" | "--skills"
        ) {
            return Err(format!("unknown option '{flag}'"));
        }
        let value = iter.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--out" => config.out = PathBuf::from(value),
            "--human" => config.human = PathBuf::from(value),
            "--skills" => config.skills = Some(PathBuf::from(value)),
            "--seed" => {
                config.seed = value
                    .parse()
                    .map_err(|_| format!("--seed expects a whole number, got '{value}'"))?
            }
            _ => {
                config.per_intent = match value.parse::<usize>() {
                    Ok(0) => return Err("--per-intent must be greater than 0".to_string()),
                    Ok(n) => n,
                    Err(_) => {
                        return Err(format!(
                            "--per-intent expects a whole number, got '{value}'"
                        ));
                    }
                }
            }
        }
    }
    Ok(Some(config))
}

/// Write to `<name>.tmp` first, then rename, so a crash never leaves a half-written file.
fn write_atomic(dir: &Path, name: &str, contents: &str) -> Result<(), String> {
    let path = dir.join(name);
    let tmp = dir.join(format!("{name}.tmp"));
    let result = fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(contents.as_bytes()))
        .and_then(|_| fs::rename(&tmp, &path));
    result.map_err(|e| format!("could not write {}: {e}", path.display()))
}

fn to_jsonl(examples: &[Example]) -> Result<String, String> {
    let mut out = String::new();
    for e in examples {
        out.push_str(&serde_json::to_string(e).map_err(|e| e.to_string())?);
        out.push('\n');
    }
    Ok(out)
}

/// Read and validate the human-written test set. A missing file means no sentences.
fn read_human(path: &Path, intents: &[catalog::Intent]) -> Result<Vec<Example>, Vec<String>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(vec![format!("{}: {e}", path.display())]),
    };
    let examples = dataset::human::parse(&text, intents).map_err(|errors| {
        errors
            .into_iter()
            .map(|e| format!("{}: {e}", path.display()))
            .collect::<Vec<_>>()
    })?;
    Ok(examples
        .into_iter()
        .map(|h| Example {
            text: h.text,
            tokens: h.tokens,
            tags: h.tags,
            intent: h.intent,
            slots: h.slots,
            command: h.command,
        })
        .collect())
}

/// Write human.jsonl only when there are sentences, and only when its content changed, so its
/// modification time tells `intent eval --set human` whether the model predates it. Without
/// sentences, remove a stale file.
fn write_human(dir: &Path, human: &[Example]) -> Result<(), String> {
    let path = dir.join("human.jsonl");
    if human.is_empty() {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("could not remove {}: {e}", path.display()))
            }
            _ => Ok(()),
        };
    }
    let text = to_jsonl(human)?;
    if fs::read_to_string(&path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    write_atomic(dir, "human.jsonl", &text)
}

/// The [train] rows of dataset/external/phrasings.txt as training examples.
fn imported_examples() -> Result<Vec<Example>, String> {
    let (train, _check) = dataset::external::phrasings()?;
    let intents = dataset::imported::command_intents();
    let mut examples = Vec::new();
    for (request, command) in &train {
        match dataset::imported::label_with(request, command, &intents) {
            Ok(l) => examples.push(Example {
                text: l.text,
                tokens: l.tokens,
                tags: l.tags,
                intent: l.intent.to_string(),
                slots: l.slots,
                command: Some(l.command),
            }),
            Err(why) => eprintln!("warning: imported phrasing left out ({why}): {request}"),
        }
    }
    Ok(examples)
}

fn run(config: &Config) -> Result<(), Vec<String>> {
    let catalog = catalog::catalog();
    let mut intents = prepare(&catalog)?;
    // The owner's learned tools: training intents only (add-learn-tool).
    let mut learned_count = 0;
    if let Some(file) = &config.skills {
        let text = fs::read_to_string(file)
            .map_err(|e| vec![format!("could not read {}: {e}", file.display())])?;
        let (tools, mut warnings) = dataset::learned::parse(&text);
        let (learned, more) = prepare_learned(&tools, catalog.pools, &intents);
        warnings.extend(more);
        for warning in warnings {
            eprintln!("warning: {warning}");
        }
        learned_count = learned.len();
        intents.extend(learned);
    }

    // Separate generators so adding held-out sentences never changes the training data
    // (and adding development sentences never changes the test data).
    let mut train_rng = Rng::new(config.seed);
    let mut test_rng = Rng::new(config.seed.wrapping_add(1));
    let mut dev_rng = Rng::new(config.seed.wrapping_add(2));
    let human = read_human(&config.human, catalog.intents)?;
    let test = generate_test(&intents, catalog.pools, &mut test_rng).map_err(|e| vec![e])?;
    let dev = generate_dev(&intents, catalog.pools, &mut dev_rng).map_err(|e| vec![e])?;
    // Every held-out sentence (development, test, human) is kept out of training.
    let held_out: Vec<Example> = dev.iter().chain(&test).chain(&human).cloned().collect();
    // Outside requests Cyore must refuse (add-external-refusals), compiled in. Only the
    // [train] section is trained on; [check] is for measuring.
    let refusals = dataset::external::refusals().map_err(|e| vec![e])?;
    // Attack requests Cyore must refuse (add-attack-refusals), compiled in.
    let attacks = dataset::attacks::attacks().map_err(|e| vec![e])?;
    // Imported phrasings (add-imported-phrasings), labelled again from the current catalog: a
    // row whose label no longer holds (the catalog changed) is left out, with a warning.
    let mut imported = imported_examples().map_err(|e| vec![e])?;
    // Slot values of held-out sentences stay unseen in training (check_disjoint below), so an
    // imported row that uses one (`/etc` is a dev value) is left out.
    let held_values: std::collections::HashSet<&String> =
        held_out.iter().flat_map(|e| e.slots.values()).collect();
    let before = imported.len();
    imported.retain(|e| !e.slots.values().any(|v| held_values.contains(v)));
    let imported_skipped = before - imported.len();
    let train = generate_train(
        &intents,
        catalog.pools,
        config.per_intent,
        &held_out,
        &Outside {
            imported: &imported,
            refusals: &refusals.train,
            attacks: &attacks.train,
        },
        &mut train_rng,
    )
    .map_err(|e| vec![e])?;
    let mut errors = Vec::new();
    for check in [
        check_disjoint(&train, &test, "test"),
        check_disjoint(&train, &dev, "development"),
        check_dev_test_disjoint(&dev, &test),
    ] {
        errors.extend(check.err().unwrap_or_default());
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // Everything is valid; only now touch the disk.
    let infos =
        serde_json::to_string_pretty(&intent_infos(&intents)).map_err(|e| vec![e.to_string()])?;
    let train_text = to_jsonl(&train).map_err(|e| vec![e])?;
    let test_text = to_jsonl(&test).map_err(|e| vec![e])?;
    let dev_text = to_jsonl(&dev).map_err(|e| vec![e])?;
    fs::create_dir_all(&config.out)
        .map_err(|e| vec![format!("could not create {}: {e}", config.out.display())])?;
    for (name, contents) in [
        ("intents.json", infos + "\n"),
        ("train.jsonl", train_text),
        ("dev.jsonl", dev_text),
        ("test.jsonl", test_text),
    ] {
        write_atomic(&config.out, name, &contents).map_err(|e| vec![e])?;
    }
    write_human(&config.out, &human).map_err(|e| vec![e])?;

    let counts = counts_per_intent(&train);
    let min = counts.values().min().copied().unwrap_or(0);
    let max = counts.values().max().copied().unwrap_or(0);
    let phrasings: usize = intents.iter().map(|i| i.phrasings.len()).sum();
    println!("Command dataset written to {}/", config.out.display());
    println!(
        "  intents:            {} ({} commands + unknown)",
        intents.len(),
        intents.len() - 1
    );
    if let Some(file) = &config.skills {
        println!(
            "  learned forms:      {learned_count} (from {})",
            file.display()
        );
    }
    println!("  distinct phrasings: {phrasings}");
    println!(
        "  imported phrasings: {} ({imported_skipped} left out: a held-out slot value)",
        imported.len()
    );
    println!(
        "  training examples:  {} ({min}–{max} per intent, seed {})",
        train.len(),
        config.seed
    );
    println!("  development:        {}", dev.len());
    println!("  test examples:      {}", test.len());
    match human.len() {
        0 => println!(
            "  human test:         none yet (write sentences in {})",
            config.human.display()
        ),
        n => println!(
            "  human test:         {n} (from {})",
            config.human.display()
        ),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = match parse_args(&args) {
        Ok(Some(config)) => config,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(errors) => {
            eprintln!("error: the dataset was not written:");
            for e in errors {
                eprintln!("  - {e}");
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(list: &[&str]) -> Result<Option<Config>, String> {
        parse_args(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn test_defaults_and_overrides() {
        let c = parse(&[]).unwrap().unwrap();
        assert_eq!(
            (c.out, c.seed, c.per_intent),
            (PathBuf::from("data/commands"), 42, 300)
        );
        let c = parse(&["--out", "x", "--seed", "1", "--per-intent", "5"])
            .unwrap()
            .unwrap();
        assert_eq!((c.out, c.seed, c.per_intent), (PathBuf::from("x"), 1, 5));
    }

    #[test]
    fn test_bad_args() {
        assert!(parse(&["--per-intent", "0"]).is_err());
        assert!(parse(&["--per-intent", "many"]).is_err());
        assert!(parse(&["--seed"]).is_err());
        assert!(parse(&["--verbose"]).is_err());
        assert_eq!(parse(&["--help"]), Ok(None));
    }

    #[test]
    fn test_overlapping_test_set_rejected() {
        let example = |text: &str, value: &str| Example {
            text: text.to_string(),
            tokens: Vec::new(),
            tags: Vec::new(),
            intent: "list_files".to_string(),
            slots: [("dir".to_string(), value.to_string())].into(),
            command: None,
        };
        let train = [example("show the files in src", "src")];
        let test = [example("Show the files in SRC", "src")];
        let errors = check_disjoint(&train, &test, "test").unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.contains("also appears in training"))
        );
        assert!(errors.iter().any(|e| e.contains("test slot value \"src\"")));
        assert!(
            check_disjoint(
                &train,
                &[example("list everything in build", "build")],
                "test"
            )
            .is_ok()
        );
    }
}
