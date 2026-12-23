// `llm-data` (add-llm-data): training data for other models and tools.
//
//   export   Cyore's command dataset or GPT corpus → a standard fine-tuning format
//   check    is a JSONL file safe to upload? (format, turn order, secrets, duplicates, leaks)
//   split    one JSONL file → train.jsonl + validation.jsonl, seeded, no prompt on both sides
//   convert  one chat format → another
//
// The library parts (formats, conversion, checks, split) are in dataset/src/llm/ and tested
// there; this file only reads arguments and files and writes files.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dataset::llm::check::{self, Options, Report, Severity};
use dataset::llm::format::{self, Conversation, Format, Record};
use dataset::llm::source::{self, DEFAULT_SYSTEM, ReplyStyle};
use dataset::llm::split;

const USAGE: &str = "\
Training data for other models and tools: export Cyore's data, check, split and convert JSONL.

Usage:
  llm-data export  [--from commands|gpt] [--format F] [--in DIR] [--out DIR]
                   [--system TEXT] [--reply fenced|plain]
  llm-data check   FILE... [--format F|auto] [--strict] [--max-chars N] [--show N]
  llm-data split   FILE [--validation 0.1] [--seed 42] [--out DIR] [--format F|auto]
  llm-data convert FILE --to F [--from F|auto] [--out FILE] [--system TEXT]

Formats (F):
  messages           {\"messages\":[{\"role\",\"content\"}]}  OpenAI, ChatML, Hugging Face chat
                     (also: openai, chatml, hf)
  sharegpt           {\"conversations\":[{\"from\",\"value\"}]}  Axolotl, LLaMA-Factory, Unsloth
  gemini             {\"contents\":[{\"role\",\"parts\"}]}  Google Gemini / Vertex AI (also: vertex)
  alpaca             {\"instruction\",\"input\",\"output\"}  one exchange per line
  prompt-completion  {\"prompt\",\"completion\"}  one exchange per line
  dpo                {\"prompt\",\"chosen\",\"rejected\"}  check only

export:
  --from     commands (data/commands: requests → commands) or gpt (data/gpt: commands,
             answers, plans, explanations, follow-ups)          [default: commands]
  --in       the source folder           [default: data/commands or data/gpt]
  --out      where the files go          [default: data/export/<from>-<format>]
  --system   the system prompt; \"\" for none                 [default: a line about Cyore]
  --reply    fenced (```sh blocks) or plain (the bare command) [default: fenced]
  Splits keep their roles: train → train.jsonl, dev → validation.jsonl, test → test.jsonl.
  Exact repeats (the GPT corpus weights some transcripts by repeating them) are written once.
  The human test set is never read. The written files are checked at the end.

check: errors (exit 1) are broken lines, wrong fields or turn order, secrets, duplicate lines,
  and a prompt found in two of the files (pass train and validation together to see leaks).
  Warnings are emails, phone numbers, repeated prompts and long lines; --strict fails on them.

split: groups lines by their first prompt so no prompt lands on both sides.
  --out defaults to the file's folder; writes train.jsonl and validation.jsonl.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    };
    let result = match command.as_str() {
        "export" => export(rest),
        "check" => check_cmd(rest),
        "split" => split_cmd(rest),
        "convert" => convert(rest),
        "--help" | "-h" | "help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        other => Err(format!("unknown command '{other}'; see llm-data --help")),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

// ----- Arguments -----

/// Flags with values, flags without, and the plain arguments (file names), in order.
#[derive(Debug, Default, PartialEq)]
struct Args {
    values: Vec<(String, String)>,
    switches: Vec<String>,
    files: Vec<String>,
}

impl Args {
    /// `with_value` are the flags that take a value; `switches` the ones that do not.
    fn parse(args: &[String], with_value: &[&str], switches: &[&str]) -> Result<Args, String> {
        let mut out = Args::default();
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            if with_value.contains(&arg.as_str()) {
                let value = it.next().ok_or_else(|| format!("{arg} needs a value"))?;
                out.values.push((arg.clone(), value.clone()));
            } else if switches.contains(&arg.as_str()) {
                out.switches.push(arg.clone());
            } else if arg.starts_with("--") {
                return Err(format!("unknown option {arg}; see llm-data --help"));
            } else {
                out.files.push(arg.clone());
            }
        }
        Ok(out)
    }

    fn value(&self, flag: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(f, _)| f == flag)
            .map(|(_, v)| v.as_str())
    }

    fn has(&self, flag: &str) -> bool {
        self.switches.iter().any(|s| s == flag)
    }

    fn number<T: std::str::FromStr>(&self, flag: &str, default: T) -> Result<T, String> {
        match self.value(flag) {
            None => Ok(default),
            Some(v) => v
                .parse()
                .map_err(|_| format!("{flag} expects a number, got '{v}'")),
        }
    }
}

/// `--format auto` (or no flag) means: tell it from the file.
fn format_option(value: Option<&str>) -> Result<Option<Format>, String> {
    match value {
        None | Some("auto") => Ok(None),
        Some(name) => Format::parse(name).map(Some),
    }
}

fn read_file(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Write through a temporary file and a rename, so a failed run never leaves half a file.
fn write_atomic(path: &Path, lines: &[String]) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("jsonl.tmp");
    let mut file = fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    for line in lines {
        writeln!(file, "{line}").map_err(|e| format!("{}: {e}", tmp.display()))?;
    }
    file.sync_all()
        .map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The system prompt: `--system ""` means none, no flag means `default`.
fn system_option(args: &Args, default: Option<&str>) -> Option<String> {
    match args.value("--system") {
        Some(s) if s.trim().is_empty() => None,
        Some(s) => Some(s.to_string()),
        None => default.map(String::from),
    }
}

// ----- export -----

fn export(rest: &[String]) -> Result<bool, String> {
    let args = Args::parse(
        rest,
        &["--from", "--format", "--in", "--out", "--system", "--reply"],
        &[],
    )?;
    if let Some(extra) = args.files.first() {
        return Err(format!("export takes no file ('{extra}'); use --in DIR"));
    }
    let from = args.value("--from").unwrap_or("commands");
    let format = Format::parse(args.value("--format").unwrap_or("messages"))?;
    if format == Format::Dpo {
        return Err(
            "Cyore's data has no rejected answers, so it cannot be exported as dpo \
             (making some up would be invented data)"
                .to_string(),
        );
    }
    let style = ReplyStyle::parse(args.value("--reply").unwrap_or("fenced"))?;
    let system = system_option(&args, Some(DEFAULT_SYSTEM));
    // (source file, exported name). The human test set is deliberately not in either list.
    let (default_in, splits): (&str, &[(&str, &str)]) = match from {
        "commands" => (
            "data/commands",
            &[
                ("train.jsonl", "train.jsonl"),
                ("dev.jsonl", "validation.jsonl"),
                ("test.jsonl", "test.jsonl"),
            ],
        ),
        "gpt" => (
            "data/gpt",
            &[
                ("train.txt", "train.jsonl"),
                ("dev.txt", "validation.jsonl"),
            ],
        ),
        other => return Err(format!("--from expects commands or gpt, got '{other}'")),
    };
    let input = PathBuf::from(args.value("--in").unwrap_or(default_in));
    let out = args
        .value("--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data/export").join(format!("{from}-{}", format.name())));
    if system.is_some() && !format.has_system() {
        println!(
            "note: {} has no system prompt field; the system prompt is left out",
            format.name()
        );
    }

    let mut written = Vec::new();
    for (source_name, out_name) in splits {
        let path = input.join(source_name);
        let text = read_file(&path).map_err(|e| {
            let make = if from == "gpt" {
                "make gpt-data"
            } else {
                "make commands-data"
            };
            format!("{e}. Generate it first with `{make}`.")
        })?;
        let (mut lines, mut skipped, mut repeats) = (Vec::new(), 0, 0);
        let mut seen = HashSet::new();
        for (n, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let conversation = match from {
                "commands" => source::from_command_line(line, system.as_deref(), style),
                _ => source::from_transcript(line, system.as_deref(), style),
            }
            .map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))?;
            match format::write(&conversation, format) {
                // The GPT corpus repeats some transcripts on purpose, to weight them for
                // Cyore's tiny GPT. Other services expect each example once (and `check`
                // calls a repeated line an error), so only the first copy is written.
                Some(l) if !seen.insert(l.clone()) => repeats += 1,
                Some(l) => lines.push(l),
                // Multi-turn conversation, single-turn format: counted, never flattened.
                None => skipped += 1,
            }
        }
        let target = out.join(out_name);
        write_atomic(&target, &lines)?;
        print!("{}: {} rows", target.display(), lines.len());
        if repeats > 0 {
            print!(" ({repeats} exact repeats left out)");
        }
        if skipped > 0 {
            print!(
                " ({skipped} multi-turn conversations skipped: {} holds one exchange per line)",
                format.name()
            );
        }
        println!();
        written.push(target);
    }

    println!("\nChecking the written files…");
    let files: Vec<(String, String)> = written
        .iter()
        .map(|p| Ok((p.display().to_string(), read_file(p)?)))
        .collect::<Result<_, String>>()?;
    let report = check::check(
        &files,
        &Options {
            format: Some(format),
            ..Options::default()
        },
    );
    Ok(print_report(&report, false, 10))
}

// ----- check -----

fn check_cmd(rest: &[String]) -> Result<bool, String> {
    let args = Args::parse(rest, &["--format", "--max-chars", "--show"], &["--strict"])?;
    if args.files.is_empty() {
        return Err("check needs at least one file".to_string());
    }
    let options = Options {
        format: format_option(args.value("--format"))?,
        max_chars: args.number("--max-chars", Options::default().max_chars)?,
    };
    let files: Vec<(String, String)> = args
        .files
        .iter()
        .map(|f| Ok((f.clone(), read_file(Path::new(f))?)))
        .collect::<Result<_, String>>()?;
    let report = check::check(&files, &options);
    Ok(print_report(
        &report,
        args.has("--strict"),
        args.number("--show", 20)?,
    ))
}

/// Print the summary and up to `show` issues of each severity. True when the files pass.
fn print_report(report: &Report, strict: bool, show: usize) -> bool {
    for f in &report.files {
        let format = f.format.map_or("unknown format", Format::name);
        print!("{}: {} rows ({format})", f.file, f.rows);
        if f.turns > f.good_rows {
            print!(", {} exchanges", f.turns);
        }
        if f.good_rows < f.rows {
            print!(", {} bad", f.rows - f.good_rows);
        }
        println!(", longest line {} chars", f.longest_line);
    }
    for severity in [Severity::Error, Severity::Warning] {
        let issues: Vec<_> = report
            .issues
            .iter()
            .filter(|i| i.severity == severity)
            .collect();
        if issues.is_empty() {
            continue;
        }
        let word = if severity == Severity::Error {
            "errors"
        } else {
            "warnings"
        };
        // Counts per kind first: 3 000 "repeated prompt" lines say less than one total.
        let mut kinds: Vec<(&str, usize)> = Vec::new();
        for i in &issues {
            match kinds.iter_mut().find(|(k, _)| *k == i.kind) {
                Some((_, n)) => *n += 1,
                None => kinds.push((i.kind, 1)),
            }
        }
        let counts: Vec<String> = kinds.iter().map(|(k, n)| format!("{n} {k}")).collect();
        println!("\n{} {word}: {}", issues.len(), counts.join(", "));
        for i in issues.iter().take(show) {
            println!("  {}:{}: {}: {}", i.file, i.line, i.kind, i.message);
        }
        if issues.len() > show {
            println!(
                "  … and {} more (--show N to see more)",
                issues.len() - show
            );
        }
    }
    let errors = report.count(Severity::Error);
    let warnings = report.count(Severity::Warning);
    let pass = errors == 0 && !(strict && warnings > 0);
    println!(
        "\n{}: {errors} errors, {warnings} warnings{}",
        if pass { "PASS" } else { "FAIL" },
        if strict { " (strict)" } else { "" }
    );
    pass
}

// ----- split -----

fn split_cmd(rest: &[String]) -> Result<bool, String> {
    let args = Args::parse(rest, &["--validation", "--seed", "--out", "--format"], &[])?;
    let [file] = args.files.as_slice() else {
        return Err("split takes exactly one file".to_string());
    };
    let share: f64 = args.number("--validation", 0.1)?;
    if !(0.0..1.0).contains(&share) {
        return Err(format!(
            "--validation must be at least 0 and below 1, got {share}"
        ));
    }
    let seed: u64 = args.number("--seed", 42)?;
    let format = format_option(args.value("--format"))?;
    let path = Path::new(file);
    let text = read_file(path)?;
    let lines: Vec<&str> = text.lines().collect();
    let (train, validation) = split::split(&lines, format, share, seed);
    let out = args
        .value("--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| path.parent().unwrap_or(Path::new(".")).to_path_buf());
    let (train_path, validation_path) = (out.join("train.jsonl"), out.join("validation.jsonl"));
    // Splitting a file onto itself would destroy it halfway.
    for target in [&train_path, &validation_path] {
        if fs::canonicalize(target).ok() == fs::canonicalize(path).ok() && target.exists() {
            return Err(format!(
                "{} is the input file; pass --out to write somewhere else",
                target.display()
            ));
        }
    }
    write_atomic(&train_path, &train)?;
    write_atomic(&validation_path, &validation)?;
    println!(
        "{}: {} rows\n{}: {} rows (seed {seed}; no prompt on both sides)",
        train_path.display(),
        train.len(),
        validation_path.display(),
        validation.len()
    );
    Ok(true)
}

// ----- convert -----

fn convert(rest: &[String]) -> Result<bool, String> {
    let args = Args::parse(rest, &["--to", "--from", "--out", "--system"], &[])?;
    let [file] = args.files.as_slice() else {
        return Err("convert takes exactly one file".to_string());
    };
    let to = Format::parse(args.value("--to").ok_or("convert needs --to FORMAT")?)?;
    if to == Format::Dpo {
        return Err("nothing converts into dpo: a conversation has no rejected answer".into());
    }
    let mut from = format_option(args.value("--from"))?;
    let path = Path::new(file);
    let out = args.value("--out").map(PathBuf::from).unwrap_or_else(|| {
        path.with_file_name(format!(
            "{}.{}.jsonl",
            path.file_stem().and_then(|s| s.to_str()).unwrap_or("data"),
            to.name()
        ))
    });
    if fs::canonicalize(&out).ok() == fs::canonicalize(path).ok() && out.exists() {
        return Err(format!(
            "{} is the input file; pass another --out",
            out.display()
        ));
    }
    let text = read_file(path)?;
    let (mut lines, mut skipped) = (Vec::new(), 0);
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let place = format!("{}:{}", path.display(), n + 1);
        let value: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("{place}: not JSON: {e}"))?;
        let f = match from.or_else(|| Format::detect(&value)) {
            Some(f) => f,
            None => return Err(format!("{place}: cannot tell the format; pass --from")),
        };
        from = Some(f);
        let mut conversation: Conversation = match format::read(&value, f) {
            Ok(Record::Chat(c)) => c,
            Ok(Record::Preference { .. }) => {
                return Err("a dpo file holds preference pairs, not conversations".into());
            }
            Err(e) => return Err(format!("{place}: {e} (run llm-data check first)")),
        };
        if args.value("--system").is_some() {
            conversation.system = system_option(&args, None);
        }
        match format::write(&conversation, to) {
            Some(l) => lines.push(l),
            None => skipped += 1,
        }
    }
    write_atomic(&out, &lines)?;
    print!("{}: {} rows ({})", out.display(), lines.len(), to.name());
    if skipped > 0 {
        print!(
            " ({skipped} multi-turn conversations skipped: {} holds one exchange)",
            to.name()
        );
    }
    println!();
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_args_parse() {
        let a = Args::parse(
            &strings(&["a.jsonl", "--format", "openai", "--strict", "b.jsonl"]),
            &["--format"],
            &["--strict"],
        )
        .unwrap();
        assert_eq!(a.files, ["a.jsonl", "b.jsonl"]);
        assert_eq!(a.value("--format"), Some("openai"));
        assert!(a.has("--strict"));
        assert!(Args::parse(&strings(&["--format"]), &["--format"], &[]).is_err());
        assert!(Args::parse(&strings(&["--verbose"]), &[], &[]).is_err());
    }

    #[test]
    fn test_numbers_and_formats() {
        let a = Args::parse(&strings(&["--show", "x"]), &["--show"], &[]).unwrap();
        assert!(a.number::<usize>("--show", 1).is_err());
        assert_eq!(a.number::<usize>("--max", 5), Ok(5));
        assert_eq!(format_option(Some("auto")), Ok(None));
        assert_eq!(format_option(Some("openai")), Ok(Some(Format::Messages)));
        assert!(format_option(Some("csv")).is_err());
    }

    #[test]
    fn test_system_option() {
        let none = Args::parse(&strings(&["--system", ""]), &["--system"], &[]).unwrap();
        assert_eq!(system_option(&none, Some("d")), None);
        let empty = Args::default();
        assert_eq!(system_option(&empty, Some("d")).as_deref(), Some("d"));
    }
}
