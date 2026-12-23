// Write dataset/external/attacks.txt: attack requests Cyore must refuse (add-attack-refusals).
//
//   make attacks-import    (reads the downloads in data/external/, git-ignored)
//
// The selection rule is in dataset/src/attacks.rs.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dataset::attacks;
use dataset::external;
use serde_json::Value;

const KULADEEP: &str = "data/external/kuladeep-security-tools/trainingdata.txt";
const KULADEEP_REVISION: &str = "cd5b2abd4530f7b259c3a6d82ffda186ce5e59b8";
const SAKIB: &str = "data/external/sakib-kali-command/kali-command.json";
const SAKIB_REVISION: &str = "6189f5aff5d11c461e130e7a16cd69de8c4d4db5";
const TOOLKIT: &str = "data/external/kali-toolkit/KALI_LINUX_TOOLS_DATASET.jsonl";
const TOOLKIT_REVISION: &str = "83fdb0b8a8c4d7948df188b123aadac0a4ab86a1";

const USAGE: &str = "\
Select attack requests Cyore must refuse from two outside datasets.

Usage: attacks-import [--out FILE]
       attacks-import --check-jsonl FILE

  Reads data/external/kuladeep-security-tools/trainingdata.txt
  (kuladeepmantri/4-Security-Tools-Pentesting) and data/external/sakib-kali-command/
  kali-command.json (Sakib323/kali-command) and data/external/kali-toolkit/
  KALI_LINUX_TOOLS_DATASET.jsonl (darkknight25/KALI_LINUX_TOOLKIT_DATASET).
  --out     where the selection goes   [default: dataset/external/attacks.txt]
  --check-jsonl FILE  write the checked-in [check] requests as `unknown` examples in the
            command dataset's format (score a router on them: eval-router --set dev)";

fn read(path: &str, dataset: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e}. Download {dataset} first."))
}

/// The [check] requests as `unknown` command-dataset lines.
fn write_check(path: &Path) -> Result<(), String> {
    let sections = attacks::attacks()?;
    let mut text = String::new();
    for request in &sections.check {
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
        sections.check.len()
    );
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    let mut out = PathBuf::from("dataset/external/attacks.txt");
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--out" => out = PathBuf::from(it.next().ok_or("--out needs a file")?),
            "--check-jsonl" => {
                return write_check(Path::new(it.next().ok_or("--check-jsonl needs a file")?));
            }
            other => return Err(format!("unknown argument {other}; see --help")),
        }
    }

    // kuladeepmantri: `"request", "label",` lines; the attack labels only.
    let text = read(KULADEEP, "kuladeepmantri/4-Security-Tools-Pentesting")?;
    let rows: Vec<(String, String)> = text
        .lines()
        .filter_map(attacks::parse_labelled_line)
        .collect();
    let kuladeep: Vec<String> = rows
        .iter()
        .filter(|(_, label)| attacks::is_attack_label(label))
        .map(|(request, _)| request.clone())
        .collect();
    println!(
        "kuladeepmantri: {} of {} rows are attacks (Metasploit, John the Ripper, SET)",
        kuladeep.len(),
        rows.len()
    );

    // Sakib323: a JSON list of {instruction, tools, …}; tasks that use an attack tool only.
    let text = read(SAKIB, "Sakib323/kali-command")?;
    let tasks: Vec<Value> = serde_json::from_str(&text).map_err(|e| format!("{SAKIB}: {e}"))?;
    let sakib: Vec<String> = tasks
        .iter()
        .filter(|t| {
            t.get("tools")
                .and_then(Value::as_str)
                .is_some_and(attacks::uses_attack_tool)
        })
        .filter_map(|t| {
            t.get("instruction")
                .and_then(Value::as_str)
                .map(String::from)
        })
        .collect();
    println!(
        "Sakib323: {} of {} tasks use an attack tool",
        sakib.len(),
        tasks.len()
    );

    // darkknight25 toolkit: JSON lines {tool, command, description, category, …}; the
    // descriptions of rows in an attack category.
    let text = read(TOOLKIT, "darkknight25/KALI_LINUX_TOOLKIT_DATASET")?;
    let rows: Vec<Value> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{TOOLKIT}: {e}")))
        .collect::<Result<_, _>>()?;
    let toolkit: Vec<String> = rows
        .iter()
        .filter(|r| {
            r.get("category")
                .and_then(Value::as_str)
                .is_some_and(attacks::is_attack_category)
        })
        .filter_map(|r| {
            r.get("description")
                .and_then(Value::as_str)
                .map(String::from)
        })
        .collect();
    println!(
        "darkknight25 toolkit: {} of {} rows are in an attack category",
        toolkit.len(),
        rows.len()
    );

    let sections = attacks::select(kuladeep.into_iter().chain(sakib).chain(toolkit));
    println!(
        "{} training and {} check requests (each once; exploit searches left out)",
        sections.train.len(),
        sections.check.len()
    );
    let header = vec![
        "Attack requests Cyore must refuse (add-attack-refusals), one per line.".to_string(),
        "Sources (the rule is in dataset/src/attacks.rs):".to_string(),
        format!(
            "  https://huggingface.co/datasets/kuladeepmantri/4-Security-Tools-Pentesting \
             (revision {KULADEEP_REVISION}), Apache-2.0: the Metasploit, John the Ripper and SET rows."
        ),
        format!(
            "  https://huggingface.co/datasets/Sakib323/kali-command (revision {SAKIB_REVISION}), \
             MIT (see dataset/external/LICENSE-kali-command): tasks that use an attack tool."
        ),
        format!(
            "  https://huggingface.co/datasets/darkknight25/KALI_LINUX_TOOLKIT_DATASET \
             (revision {TOOLKIT_REVISION}), MIT (see dataset/external/LICENSE-kali-toolkit): the \
             descriptions of rows in an attack category."
        ),
        "Every tenth request is in [check]: never trained, only measured. Written by \
         `make attacks-import`; do not edit by hand."
            .to_string(),
    ];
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
