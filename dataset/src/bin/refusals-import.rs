// Write dataset/external/refusals.txt from mecha-org/linux-command-dataset (add-external-refusals).
//
//   make refusals-import       (reads data/external/mecha-linux-command/linuxcommands.json)
//
// The input is the dataset's JSON: a list of {"input": request, "output": command} (a JSONL file
// with the same keys works too). The selection rule is in dataset/src/external.rs.

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use dataset::external::{self, REFUSE_PROGRAMS};
use serde_json::Value;

const USAGE: &str = "\
Select the requests Cyore must refuse from mecha-org/linux-command-dataset.

Usage: refusals-import FILE [--out FILE] [--revision REV]
       refusals-import --check-jsonl FILE

  FILE        linuxcommands.json from the dataset (download it to data/external/, git-ignored)
  --out       where the selection goes    [default: dataset/external/refusals.txt]
  --revision  the dataset revision the file came from, recorded in the header
  --check-jsonl FILE  write the checked-in [check] requests as `unknown` examples in the
              command dataset's format (to score a router on refusals it never trained on:
              intent eval-router --data DIR --set dev, with FILE as DIR/dev.jsonl)";

/// The dataset's revision when this importer was written.
const DEFAULT_REVISION: &str = "d3883ec38c0458a73a0b8aef19103cb2d006c87c";

fn rows(text: &str) -> Result<Vec<(String, String)>, String> {
    let values: Vec<Value> = match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(list)) => list,
        Ok(_) => return Err("expected a JSON list of {input, output}".to_string()),
        // Not one JSON value: read it as JSONL.
        Err(_) => text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("line {}: {e}", n + 1)))
            .collect::<Result<_, _>>()?,
    };
    values
        .iter()
        .enumerate()
        .map(|(n, v)| {
            let field = |k: &str| {
                v.get(k)
                    .and_then(Value::as_str)
                    .map(String::from)
                    .ok_or_else(|| format!("row {}: no text '{k}'", n + 1))
            };
            Ok((field("input")?, field("output")?))
        })
        .collect()
}

fn run(args: &[String]) -> Result<(), String> {
    let mut file = None;
    let mut out = PathBuf::from("dataset/external/refusals.txt");
    let mut revision = DEFAULT_REVISION.to_string();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--out" => out = PathBuf::from(it.next().ok_or("--out needs a file")?),
            "--revision" => revision = it.next().ok_or("--revision needs a value")?.clone(),
            "--check-jsonl" => {
                return write_check(&PathBuf::from(
                    it.next().ok_or("--check-jsonl needs a file")?,
                ));
            }
            a if a.starts_with("--") => return Err(format!("unknown option {a}")),
            a => file = Some(PathBuf::from(a)),
        }
    }
    let file = file.ok_or("give the dataset's linuxcommands.json; see --help")?;
    let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let rows = rows(&text)?;
    let selected = external::select(rows.iter().map(|(r, c)| (r.as_str(), c.as_str())));
    let header = vec![
        "Requests Cyore must refuse (add-external-refusals): extra `unknown` training examples."
            .to_string(),
        "Source: mecha-org/linux-command-dataset, linuxcommands.json,".to_string(),
        format!(
            "  https://huggingface.co/datasets/mecha-org/linux-command-dataset (revision {revision})"
        ),
        "  Licensed under the Apache License 2.0 (see LICENSE). Changed: only the request text"
            .to_string(),
        "  of the rows below is kept, selected by the rule in dataset/src/external.rs.".to_string(),
        format!(
            "Rule: one simple command whose program (after sudo) is one of: {}, mkfs.*;",
            REFUSE_PROGRAMS.join(" ")
        ),
        "  not a read-only form (fdisk -l, crontab -l, systemctl status, bare mount, ...);"
            .to_string(),
        "  each request once. Every tenth request is in [check]: never trained, only measured."
            .to_string(),
        format!(
            "Rows read: {}. Selected: {} for training, {} for checking.",
            rows.len(),
            selected.train.len(),
            selected.check.len()
        ),
        "Written by `make refusals-import`; do not edit by hand.".to_string(),
    ];
    let content = external::render(&header, &selected);
    let tmp = out.with_extension("txt.tmp");
    fs::write(&tmp, &content).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, &out).map_err(|e| format!("{}: {e}", out.display()))?;
    println!(
        "{}: {} training and {} check requests (from {} rows)",
        out.display(),
        selected.train.len(),
        selected.check.len(),
        rows.len()
    );
    Ok(())
}

/// The [check] requests as command-dataset lines: intent `unknown`, no slots, no command.
fn write_check(path: &PathBuf) -> Result<(), String> {
    let refusals = external::refusals()?;
    let mut text = String::new();
    for request in &refusals.check {
        let tokens = dataset::tokenize::tokenize(request);
        let line = serde_json::json!({
            "text": request,
            "tags": vec!["O"; tokens.len()],
            "tokens": tokens,
            "intent": "unknown",
            "slots": {},
            "command": null,
        });
        text.push_str(&line.to_string());
        text.push('\n');
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!(
        "{}: {} check requests",
        path.display(),
        refusals.check.len()
    );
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
