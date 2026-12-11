// The `intent` command: train, evaluate and try Cyore's model, the tiny GPT (add-tiny-gpt,
// use-gpt-only). The commands themselves live in gpt_cli.rs. See intent/README.md.

mod gpt_cli;

use std::process::ExitCode;

const USAGE: &str = "\
Train, evaluate and use Cyore's model: a tiny GPT trained from scratch.

Usage:
{GPT_USAGE}

  --data DIR       Command dataset directory (dev/test/human sets, templates) [default: data/commands]";

fn usage() -> String {
    USAGE.replace("{GPT_USAGE}", gpt_cli::USAGE)
}

/// The commands of the two models the GPT replaced (use-gpt-only), so an old script gets a
/// clear answer instead of "unknown command".
const REMOVED: &[&str] = &[
    "train",
    "eval",
    "predict",
    "quantize",
    "train-seq2seq",
    "eval-seq2seq",
    "predict-seq2seq",
    "quantize-seq2seq",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", usage());
        return if args.is_empty() {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        };
    }
    let (command, rest) = (args[0].as_str(), &args[1..]);
    match gpt_cli::run(command, rest) {
        Some(Ok(())) => ExitCode::SUCCESS,
        Some(Err(gpt_cli::GptFailure::Usage(message))) => {
            eprintln!("error: {message}\n\n{}", usage());
            ExitCode::from(2)
        }
        Some(Err(gpt_cli::GptFailure::Run(message))) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
        None if REMOVED.contains(&command) => {
            let base = command.trim_end_matches("-seq2seq");
            eprintln!(
                "error: `intent {command}` was removed: Cyore has one model now, the GPT. \
                 Use `intent {base}-gpt`."
            );
            ExitCode::from(2)
        }
        None => {
            eprintln!("error: unknown command '{command}'\n\n{}", usage());
            ExitCode::from(2)
        }
    }
}
