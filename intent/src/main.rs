// The `intent` command: train, evaluate and try Cyore's two models (add-router-brains): the
// router (router_cli.rs) and the tiny GPT (gpt_cli.rs). See intent/README.md.

mod gpt_cli;
mod router_cli;

use std::process::ExitCode;

const USAGE: &str = "\
Train, evaluate and use Cyore's models, both trained from scratch: the router (fast: picks the
kind of job and writes commands) and the tiny GPT (slow: words, plans, explanations).

Usage:
{ROUTER_USAGE}

{GPT_USAGE}

  --data DIR       Command dataset directory (dev/test/human sets, templates) [default: data/commands]";

fn usage() -> String {
    USAGE
        .replace("{ROUTER_USAGE}", router_cli::USAGE)
        .replace("{GPT_USAGE}", gpt_cli::USAGE)
}

/// The commands of the joint model (now `*-router`) and the seq2seq transformer (removed in
/// use-gpt-only), so an old script gets a clear answer instead of "unknown command".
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
    match router_cli::run(command, rest) {
        Some(Ok(())) => return ExitCode::SUCCESS,
        Some(Err(router_cli::RouterFailure::Usage(message))) => {
            eprintln!("error: {message}\n\n{}", usage());
            return ExitCode::from(2);
        }
        Some(Err(router_cli::RouterFailure::Run(message))) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
        None => {}
    }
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
                "error: `intent {command}` was removed. The joint model is now the router: \
                 use `intent {base}-router` (or `intent {base}-gpt` for the GPT)."
            );
            ExitCode::from(2)
        }
        None => {
            eprintln!("error: unknown command '{command}'\n\n{}", usage());
            ExitCode::from(2)
        }
    }
}
