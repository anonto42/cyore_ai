// Write dataset/external/phrasings.txt from outside request → command datasets
// (add-imported-phrasings).
//
//   make phrasings-import    (reads the downloads in data/external/, git-ignored)
//
// Each row is labelled by `dataset::imported::label` (the rule is there); the rows that pass are
// written as `request<TAB>command`, every tenth to `[check]`. The generator labels them again
// from this file, so a catalog change can never leave a stale label behind.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dataset::external::{self, Sections};
use dataset::imported;
use serde_json::Value;

/// A known source: where it came from, its license, and the default download path.
struct Source {
    name: &'static str,
    dataset: &'static str,
    revision: &'static str,
    license: &'static str,
    file: &'static str,
    request: &'static str,
    command: &'static str,
}

const SOURCES: &[Source] = &[
    Source {
        name: "bash-6k",
        dataset: "emirkaanozdemr/bash_command_data_6K",
        revision: "78c5189ae410c56fbe7eeb2c89adc6777cfee6c7",
        license: "Apache-2.0",
        // The dataset is published as Parquet; the rows were read as JSON through the Hugging
        // Face dataset viewer API (datasets-server /rows) into this file.
        file: "data/external/bash-6k/train.jsonl",
        request: "prompt",
        command: "completion",
    },
    Source {
        name: "aelhalili",
        dataset: "aelhalili/bash-commands-dataset",
        revision: "67a539a9c6358574fe4f22e126cba3421fff4645",
        license: "MIT (see dataset/external/LICENSE-aelhalili-bash-commands)",
        file: "data/external/aelhalili-bash/dataset.json",
        request: "prompt",
        command: "response",
    },
];

const USAGE: &str = "\
Label outside request → command datasets against Cyore's catalog.

Usage: phrasings-import [--out FILE] [--report]

  Reads data/external/bash-6k/train.jsonl and data/external/aelhalili-bash/dataset.json.
  --out     where the selection goes   [default: dataset/external/phrasings.txt]
  --report  print, per source, why rows were left out, and write nothing
  --check-jsonl FILE  write the checked-in [check] rows, labelled, in the command dataset's
            format (score a router on wordings it never trained on: eval-router --set dev)";

/// The rows of a JSON list or a JSONL file, as (request, command).
fn rows(path: &Path, source: &Source) -> Result<Vec<(String, String)>, String> {
    let text = fs::read_to_string(path).map_err(|e| {
        format!(
            "{}: {e}. Download {} first.",
            path.display(),
            source.dataset
        )
    })?;
    let values: Vec<Value> = match serde_json::from_str::<Value>(&text) {
        Ok(Value::Array(list)) => list,
        Ok(_) => return Err(format!("{}: expected a JSON list", path.display())),
        Err(_) => text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(n, l)| {
                serde_json::from_str(l).map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))
            })
            .collect::<Result<_, _>>()?,
    };
    Ok(values
        .iter()
        .filter_map(|v| {
            let get = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
            Some((get(source.request)?, get(source.command)?))
        })
        .collect())
}

/// The [check] rows as command-dataset lines, labelled from the current catalog.
fn write_check(path: &Path) -> Result<(), String> {
    let (_, check) = external::phrasings()?;
    let mut text = String::new();
    for (request, command) in &check {
        let l = imported::label(request, command)
            .map_err(|why| format!("check row \"{request}\" no longer labels: {why}"))?;
        let line = serde_json::json!({
            "text": l.text,
            "tokens": l.tokens,
            "tags": l.tags,
            "intent": l.intent,
            "slots": l.slots,
            "command": l.command,
        });
        text.push_str(&line.to_string());
        text.push('\n');
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{}: {} check rows", path.display(), check.len());
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    let mut out = PathBuf::from("dataset/external/phrasings.txt");
    let mut report_only = false;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--out" => out = PathBuf::from(it.next().ok_or("--out needs a file")?),
            "--report" => report_only = true,
            "--check-jsonl" => {
                return write_check(Path::new(it.next().ok_or("--check-jsonl needs a file")?));
            }
            other => return Err(format!("unknown argument {other}; see --help")),
        }
    }

    // Lowercased request → the first command it was labelled with. The same request with two
    // different commands is not a trustworthy label: both are left out.
    let mut kept: Vec<(String, String)> = Vec::new();
    let mut by_request: HashMap<String, usize> = HashMap::new();
    let mut conflicts = Vec::new();
    let mut summary = Vec::new();
    for source in SOURCES {
        let rows = rows(Path::new(source.file), source)?;
        let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
        let mut intents: BTreeMap<&str, usize> = BTreeMap::new();
        let mut used = 0;
        for (request, command) in &rows {
            match imported::label(request, command) {
                Ok(l) => {
                    let key = l.text.to_lowercase();
                    match by_request.get(&key) {
                        Some(&i) if kept[i].1 != l.command => conflicts.push(key),
                        Some(_) => *reasons.entry("the same request twice").or_default() += 1,
                        None => {
                            by_request.insert(key, kept.len());
                            kept.push((l.text, l.command));
                            *intents.entry(l.intent).or_default() += 1;
                            used += 1;
                        }
                    }
                }
                Err(why) => *reasons.entry(why).or_default() += 1,
            }
        }
        println!(
            "{} ({}): {used} of {} rows used",
            source.name,
            source.dataset,
            rows.len()
        );
        for (why, n) in &reasons {
            println!("  left out {n:>5}: {why}");
        }
        if report_only {
            let mut top: Vec<_> = intents.into_iter().collect();
            top.sort_by_key(|t| std::cmp::Reverse(t.1));
            let list: Vec<String> = top.iter().map(|(i, n)| format!("{i} {n}")).collect();
            println!("  intents: {}", list.join(", "));
        }
        summary.push(format!(
            "{}: {} rows read, {used} used. https://huggingface.co/datasets/{} (revision {}), {}.",
            source.name,
            rows.len(),
            source.dataset,
            source.revision,
            source.license
        ));
    }
    // Leave out every request that was given two different commands.
    let before = kept.len();
    kept.retain(|(text, _)| !conflicts.contains(&text.to_lowercase()));
    println!(
        "{} requests had two different commands and were left out",
        before - kept.len()
    );

    let mut sections = Sections::default();
    for (i, (text, command)) in kept.into_iter().enumerate() {
        let line = format!("{text}\t{command}");
        if i % 10 == 9 {
            sections.check.push(line);
        } else {
            sections.train.push(line);
        }
    }
    println!(
        "{} training and {} check rows",
        sections.train.len(),
        sections.check.len()
    );
    if report_only {
        return Ok(());
    }
    let mut header = vec![
        "New ways of asking for catalog commands (add-imported-phrasings): request<TAB>command."
            .to_string(),
        "Sources (only rows whose command is exactly a catalog command, with every value in the"
            .to_string(),
        "request, are kept; quotes around words and values removed; the rule is in".to_string(),
        "dataset/src/imported.rs):".to_string(),
    ];
    header.extend(summary.iter().map(|s| format!("  {s}")));
    header.push(
        "Every tenth row is in [check]: never trained, only measured. Written by \
         `make phrasings-import`; do not edit by hand."
            .to_string(),
    );
    let content = external::render(&header, &sections);
    let tmp = out.with_extension("txt.tmp");
    fs::write(&tmp, &content).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, &out).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("wrote {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
