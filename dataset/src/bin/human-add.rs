// `make human-add`: write the human test set (dataset/human_test.txt) one request at a time.
//
// The human test set is the independent measure of the model, so it must be written by a person,
// in their own words, without looking at the training grammar. This helper only asks questions
// and appends correct lines: it shows each kind of request with its *command* (never the training
// phrasings), asks for a sentence, its kind and which words are values, checks the line with the
// same parser `make intent-eval-human` uses, and appends it. It never reads or prints what is
// already in the file (an AI assistant may not see those sentences; see evaluation.md).

use std::fs::OpenOptions;
use std::io::{self, BufRead, Write};

use dataset::catalog::INTENTS;
use dataset::human::{mark_values, parse};
use dataset::template::Template;

/// The file to add to: the human test set, or the path given as the only argument.
const FILE: &str = "dataset/human_test.txt";

fn ask(input: &mut impl BufRead, question: &str) -> io::Result<Option<String>> {
    print!("{question}");
    io::stdout().flush()?;
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim().to_string()))
}

fn main() -> io::Result<()> {
    let file_path = std::env::args().nth(1).unwrap_or_else(|| FILE.to_string());
    println!("Add requests to {file_path}, in your own words (an empty request stops).");
    println!("Kinds of requests (number, name: the command it should become):");
    for (i, intent) in INTENTS.iter().enumerate() {
        let command = intent.command.unwrap_or("(none: Cyore should refuse it)");
        println!("  {:>2}. {:<22} {command}", i + 1, intent.name);
    }
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut added = 0;
    loop {
        println!();
        let Some(sentence) = ask(&mut input, "Request: ")? else {
            break;
        };
        if sentence.is_empty() {
            break;
        }
        let Some(kind) = ask(&mut input, "Kind (number or name): ")? else {
            break;
        };
        let intent = match kind.parse::<usize>() {
            Ok(n) if (1..=INTENTS.len()).contains(&n) => &INTENTS[n - 1],
            _ => match INTENTS.iter().find(|i| i.name == kind) {
                Some(intent) => intent,
                None => {
                    println!("  Not a kind from the list; this request was skipped.");
                    continue;
                }
            },
        };
        // Which words of the sentence are the values (file names, folders, …)?
        let slots: Vec<String> = intent
            .command
            .and_then(|c| Template::parse(c).ok())
            .map(|t| t.slots().iter().map(|(name, _)| name.to_string()).collect())
            .unwrap_or_default();
        let mut values = Vec::new();
        for slot in &slots {
            let question =
                format!("  Which word is the {slot}? (empty if the sentence has none): ");
            let Some(word) = ask(&mut input, &question)? else {
                break;
            };
            if !word.is_empty() {
                values.push((slot.clone(), word));
            }
        }
        let pairs: Vec<(&str, &str)> = values
            .iter()
            .map(|(s, w)| (s.as_str(), w.as_str()))
            .collect();
        let line = match mark_values(&sentence, &pairs) {
            Ok(marked) => format!("{:<22} {marked}", intent.name),
            Err(e) => {
                println!("  {e}; this request was skipped.");
                continue;
            }
        };
        // The same check `make intent-eval-human` makes, on this one line.
        if let Err(errors) = parse(&line, INTENTS) {
            println!("  Not added: {}", errors.join("; "));
            continue;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file_path)?;
        writeln!(file, "{line}")?;
        added += 1;
        println!("  Added: {line}");
    }
    println!("\n{added} request(s) added. Score the model with: make intent-eval-human");
    Ok(())
}
