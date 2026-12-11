// The `intent *-gpt` commands (add-tiny-gpt): train, evaluate, quantize and try the tiny GPT.
// Kept apart from main.rs because the GPT has its own data (the transcript corpus in data/gpt/)
// and its own options.

use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::time::Instant;

use dataset::gpt::outputs::faithful;
use intent::bpe::{self, Bpe};
use intent::data;
use intent::gpt::{
    self, GptConfig, GptMeta, GptPredictor, GptTrainingSummary, Sampling, parse_reply,
    read_transcripts,
};
use intent::gpt_train::{GptEvent, GptTrainConfig, encode_rows, mean_loss, train_gpt};
use intent::metrics::evaluate;
use intent::predict::DEFAULT_THRESHOLD;
use intent::random::Rng;

pub const USAGE: &str = "\
  intent train-gpt    [--data DIR] [--corpus DIR] [--out DIR] [--size tiny|small|base]
                      [--epochs N] [--seed N] [--lr R] [--batch-tokens N] [--vocab N]
                      [--max-minutes M] [--limit N] [--context N]
  intent eval-gpt     [--data DIR] [--corpus DIR] [--model DIR] [--set dev|test] [--q8]
  intent predict-gpt  [--model DIR] [--q8] [--threshold P] [--temperature T] [--top-k K] <request...>
  intent chat-gpt     [--model DIR] [--q8] [--temperature T] [--top-k K]   (one request per line)
  intent quantize-gpt [--data DIR] [--model DIR]

GPT options:
  --corpus DIR     The GPT transcripts (make gpt-data)    [default: data/gpt]
  --size NAME      tiny (tests), small (≈2M weights), base (≈5M)  [default: small]
  --batch-tokens N Padded tokens per training batch    [default: 8192]
  --vocab N        Tokenizer size (bytes + specials + merges) [default: 2048]
  --max-minutes M  Stop after the epoch that passes M minutes (0 = no limit)
  --limit N        Train on only N random transcripts (to measure speed)
  --context N      Longest transcript in tokens (overrides the size's context)
  --temperature T  0 = greedy (default); above 0 samples, seeded by --seed
  --top-k K        With sampling: choose among the K most likely tokens
  (the *-gpt commands use data/models/gpt unless --out/--model is given)";

const GPT_DIR: &str = "data/models/gpt";
const CORPUS_DIR: &str = "data/gpt";
const VOCAB: usize = 2048;

pub enum GptFailure {
    Usage(String),
    Run(String),
}

struct Options {
    data: PathBuf,
    corpus: PathBuf,
    model: PathBuf,
    size: String,
    set: String,
    q8: bool,
    threshold: f32,
    sampling: Sampling,
    train: GptTrainConfig,
    vocab: usize,
    limit: Option<usize>,
    /// Override the size's context length.
    context: Option<usize>,
    words: Vec<String>,
}

fn parse(args: &[String], allowed: &[&str]) -> Result<Options, GptFailure> {
    let mut o = Options {
        data: PathBuf::from("data/commands"),
        corpus: PathBuf::from(CORPUS_DIR),
        model: PathBuf::from(GPT_DIR),
        size: "small".to_string(),
        set: "dev".to_string(),
        q8: false,
        threshold: DEFAULT_THRESHOLD,
        sampling: Sampling::default(),
        train: GptTrainConfig::default(),
        vocab: VOCAB,
        limit: None,
        context: None,
        words: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if !arg.starts_with("--") {
            o.words.push(arg.clone());
            continue;
        }
        if !allowed.contains(&arg.as_str()) {
            return Err(GptFailure::Usage(format!("unknown option '{arg}'")));
        }
        if arg == "--q8" {
            o.q8 = true;
            continue;
        }
        let value = iter
            .next()
            .ok_or_else(|| GptFailure::Usage(format!("{arg} needs a value")))?;
        let bad = || GptFailure::Usage(format!("{arg}: invalid value '{value}'"));
        let positive = || {
            value
                .parse::<usize>()
                .ok()
                .filter(|&n| n > 0)
                .ok_or_else(bad)
        };
        match arg.as_str() {
            "--data" => o.data = PathBuf::from(value),
            "--corpus" => o.corpus = PathBuf::from(value),
            "--out" | "--model" => o.model = PathBuf::from(value),
            "--size" if ["tiny", "small", "base"].contains(&value.as_str()) => {
                o.size = value.clone()
            }
            "--set" if ["dev", "test"].contains(&value.as_str()) => o.set = value.clone(),
            "--epochs" => o.train.epochs = positive()?,
            "--batch-tokens" => o.train.batch_tokens = positive()?,
            "--vocab" => o.vocab = positive()?.max(bpe::SPECIALS.len() + 257),
            "--limit" => o.limit = Some(positive()?),
            "--context" => o.context = Some(positive()?.max(16)),
            "--seed" => {
                o.train.seed = value.parse().map_err(|_| bad())?;
                o.sampling.seed = o.train.seed;
            }
            "--lr" => {
                o.train.learning_rate = value
                    .parse()
                    .ok()
                    .filter(|&r: &f64| r > 0.0)
                    .ok_or_else(bad)?
            }
            "--max-minutes" => {
                o.train.max_minutes = value
                    .parse()
                    .ok()
                    .filter(|&m: &f64| m >= 0.0)
                    .ok_or_else(bad)?
            }
            "--temperature" => {
                o.sampling.temperature = value
                    .parse()
                    .ok()
                    .filter(|&t: &f32| (0.0..=2.0).contains(&t))
                    .ok_or_else(bad)?
            }
            "--top-k" => o.sampling.top_k = value.parse().map_err(|_| bad())?,
            "--threshold" => {
                o.threshold = value
                    .parse()
                    .ok()
                    .filter(|p: &f32| (0.0..=1.0).contains(p))
                    .ok_or_else(bad)?
            }
            _ => return Err(bad()),
        }
    }
    Ok(o)
}

fn no_words(o: Options) -> Result<Options, GptFailure> {
    match o.words.first() {
        Some(w) => Err(GptFailure::Usage(format!("unexpected argument '{w}'"))),
        None => Ok(o),
    }
}

/// Run one `*-gpt` command; `None` if `command` is not one of them.
pub fn run(command: &str, args: &[String]) -> Option<Result<(), GptFailure>> {
    let result = match command {
        "train-gpt" => parse(
            args,
            &[
                "--data",
                "--corpus",
                "--out",
                "--size",
                "--epochs",
                "--seed",
                "--lr",
                "--batch-tokens",
                "--vocab",
                "--max-minutes",
                "--limit",
                "--context",
            ],
        )
        .and_then(no_words)
        .and_then(|o| train(&o)),
        "eval-gpt" => parse(args, &["--data", "--corpus", "--model", "--set", "--q8"])
            .and_then(no_words)
            .and_then(|o| eval(&o)),
        "predict-gpt" => parse(
            args,
            &[
                "--model",
                "--q8",
                "--threshold",
                "--temperature",
                "--top-k",
                "--seed",
            ],
        )
        .and_then(|o| predict(&o)),
        "chat-gpt" => parse(
            args,
            &["--model", "--q8", "--temperature", "--top-k", "--seed"],
        )
        .and_then(no_words)
        .and_then(|o| chat(&o)),
        "quantize-gpt" => parse(args, &["--data", "--model"])
            .and_then(no_words)
            .and_then(|o| quantize(&o)),
        _ => return None,
    };
    Some(result)
}

/// Read `data/gpt/<name>.txt`, with a clear hint when it is missing.
fn read_corpus(dir: &Path, name: &str) -> Result<Vec<String>, GptFailure> {
    let path = dir.join(format!("{name}.txt"));
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(read_transcripts(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(GptFailure::Run(format!(
            "{}: not found. Generate the GPT corpus first with `make gpt-data`.",
            path.display()
        ))),
        Err(e) => Err(GptFailure::Run(format!("{}: {e}", path.display()))),
    }
}

fn train(o: &Options) -> Result<(), GptFailure> {
    let start = Instant::now();
    let mut train_text = read_corpus(&o.corpus, "train")?;
    let dev_text = read_corpus(&o.corpus, "dev")?;
    let intents = data::read_intents(&o.data.join("intents.json")).map_err(GptFailure::Run)?;
    if let Some(n) = o.limit {
        Rng::new(o.train.seed).shuffle(&mut train_text);
        train_text.truncate(n);
    }
    println!(
        "Corpus: {} training and {} development transcripts ({})",
        train_text.len(),
        dev_text.len(),
        o.corpus.display()
    );

    // 1. The tokenizer learns its merges from the training transcripts only.
    let t = Instant::now();
    let refs: Vec<&str> = train_text.iter().map(String::as_str).collect();
    let tokenizer = Bpe::train(&refs, o.vocab);
    println!(
        "Tokenizer: {} tokens ({} merges) in {:.1} s",
        tokenizer.vocab_size(),
        tokenizer.merges.len(),
        t.elapsed().as_secs_f64()
    );

    // 2. Transcripts → rows of ids.
    let mut config = GptConfig::by_name(&o.size, tokenizer.vocab_size())
        .ok_or_else(|| GptFailure::Usage(format!("unknown size {}", o.size)))?;
    if let Some(context) = o.context {
        config.context = context;
    }
    let (train_rows, train_long) =
        encode_rows(&tokenizer, &train_text, config.context).map_err(GptFailure::Run)?;
    let (dev_rows, dev_long) =
        encode_rows(&tokenizer, &dev_text, config.context).map_err(GptFailure::Run)?;
    let tokens: usize = train_rows.iter().map(|r| r.ids.len()).sum();
    let spoken: usize = train_rows
        .iter()
        .map(|r| r.spoken.iter().filter(|&&s| s).count())
        .sum();
    let bytes: usize = train_text.iter().map(String::len).sum();
    println!(
        "Rows: {} train ({tokens} tokens, {spoken} of them Cyore's; {:.2} bytes per token), {} dev",
        train_rows.len(),
        bytes as f64 / tokens.max(1) as f64,
        dev_rows.len()
    );
    if train_long + dev_long > 0 {
        println!(
            "      left out (longer than the {}-token context): {train_long} train, {dev_long} dev",
            config.context
        );
    }
    println!(
        "Model: {} — d {}, {} heads, {} layers, context {}: {} weights",
        o.size,
        config.d_model,
        config.n_heads,
        config.n_layers,
        config.context,
        config.parameters()
    );

    // 3. Train, keeping the best epoch by development loss.
    std::fs::create_dir_all(&o.model)
        .map_err(|e| GptFailure::Run(format!("could not create {}: {e}", o.model.display())))?;
    let checkpoint = o.model.join("checkpoint.bpk");
    println!("\nepoch  step        loss    lr        tokens/s");
    let trained = train_gpt(
        &config,
        &tokenizer,
        &train_rows,
        &dev_rows,
        &o.train,
        Some(&checkpoint),
        |event| match event {
            GptEvent::Progress(p) => println!(
                "{:>5}  {:>5}/{:<5} {:.3}   {:.1e}   {:>7.0}",
                p.epoch, p.step, p.steps, p.loss, p.learning_rate, p.tokens_per_second
            ),
            GptEvent::Epoch(e) => println!(
                "== epoch {:>2}: train loss {:.3}, dev loss {:.3} (perplexity {:.2}), {:.0} tokens/s, {:.1} min",
                e.epoch,
                e.train_loss,
                e.dev_loss,
                e.dev_loss.exp(),
                e.tokens_per_second,
                e.minutes
            ),
        },
    )
    .map_err(GptFailure::Run)?;
    let _ = std::fs::remove_file(&checkpoint);

    let meta = GptMeta {
        config,
        intents,
        training: GptTrainingSummary {
            seed: o.train.seed,
            size: o.size.clone(),
            best_epoch: trained.best.epoch,
            dev_loss: trained.best.dev_loss,
            train_tokens: tokens,
        },
    };
    let predictor = GptPredictor::new(trained.model, meta, tokenizer).map_err(GptFailure::Run)?;
    predictor.save(&o.model).map_err(GptFailure::Run)?;
    println!(
        "\nBest epoch {} (dev loss {:.3}). Saved to {} in {:.1} min.",
        trained.best.epoch,
        trained.best.dev_loss,
        o.model.display(),
        start.elapsed().as_secs_f64() / 60.0
    );
    println!("Score it with `intent eval-gpt` (development set).");
    Ok(())
}

fn load(o: &Options) -> Result<GptPredictor, GptFailure> {
    if o.q8 {
        GptPredictor::load_q8(&o.model)
    } else {
        GptPredictor::load(&o.model)
    }
    .map_err(GptFailure::Run)
}

/// Explanation faithfulness on the development corpus: for every transcript that explains a
/// command's output, generate Cyore's reply from the prompt and check that every number in it
/// appears in that output. Returns (faithful, total, examples of unfaithful replies).
fn faithfulness(predictor: &GptPredictor, transcripts: &[String]) -> (usize, usize, Vec<String>) {
    let (mut ok, mut total, mut bad) = (0, 0, Vec::new());
    for t in transcripts {
        let Some(rest) = t.strip_prefix(bpe::OUTPUT) else {
            continue;
        };
        let (Some(user), Some(cyore)) = (t.find(bpe::USER), t.find(bpe::CYORE)) else {
            continue;
        };
        let output = &rest[..user - bpe::OUTPUT.len()];
        let prompt = &t[..cyore + bpe::CYORE.len()];
        let (text, _) = predictor.continue_prompt(prompt, &Sampling::default());
        let reply = parse_reply(&text);
        total += 1;
        if faithful(&reply.text, output) {
            ok += 1;
        } else if bad.len() < 5 {
            bad.push(reply.text);
        }
    }
    (ok, total, bad)
}

fn eval(o: &Options) -> Result<(), GptFailure> {
    let predictor = load(o)?;
    let path = o.data.join(format!("{}.jsonl", o.set));
    let examples = data::read_examples(&path).map_err(GptFailure::Run)?;
    println!(
        "=== {} set ({}) with the GPT in {}{} ===",
        if o.set == "dev" {
            "Development"
        } else {
            "Test"
        },
        path.display(),
        o.model.display(),
        if o.q8 { " (int8)" } else { "" }
    );
    let t = Instant::now();
    print!(
        "{}",
        evaluate(&examples, &predictor.predict_examples(&examples))
    );
    println!(
        "({:.0} ms per request)",
        t.elapsed().as_secs_f64() * 1000.0 / examples.len().max(1) as f64
    );
    if o.set != "dev" {
        return Ok(());
    }
    // Development corpus: perplexity and explanation faithfulness.
    let dev = read_corpus(&o.corpus, "dev")?;
    let config = &predictor.meta().config;
    let (rows, _) =
        encode_rows(predictor.tokenizer(), &dev, config.context).map_err(GptFailure::Run)?;
    let pad = predictor.tokenizer().special_id(bpe::PAD).unwrap_or(0);
    let loss = mean_loss(predictor.model(), &rows, pad, 8192);
    println!(
        "\nDevelopment corpus: loss {loss:.3}, perplexity {:.2} ({} transcripts)",
        loss.exp(),
        rows.len()
    );
    let (ok, total, bad) = faithfulness(&predictor, &dev);
    println!(
        "Explanation faithfulness: {ok}/{total} ({:.1}%) replies use only numbers from their output",
        100.0 * ok as f64 / total.max(1) as f64
    );
    for b in bad {
        println!("  unfaithful: {b}");
    }
    Ok(())
}

fn show_reply(predictor: &GptPredictor, request: &str, o: &Options) {
    let (text, reply, confidence) = predictor.reply_with_text(request, &o.sampling);
    println!("wrote:       {}", text.trim_end());
    if !reply.text.is_empty() {
        println!("says:        {}", reply.text);
    }
    for (i, c) in reply.commands.iter().enumerate() {
        let belongs = predictor
            .match_command(c)
            .map_or("a new command".to_string(), |(intent, _)| intent);
        let label = if reply.plan {
            format!("step {}:", i + 1)
        } else {
            "command:".to_string()
        };
        println!("{label:<12} {c}   ({belongs})");
    }
    if !reply.commands.is_empty() {
        let p = predictor.to_prediction(request, &reply, confidence, o.threshold);
        match (&p.command, &p.reason) {
            (Some(_), _) => println!("confidence:  {confidence:.2}"),
            (None, Some(reason)) => println!("no command:  {reason}"),
            (None, None) => {}
        }
    }
    if !reply.finished {
        println!("(cut at {} tokens)", gpt::MAX_NEW_TOKENS);
    }
}

fn predict(o: &Options) -> Result<(), GptFailure> {
    if o.words.is_empty() {
        return Err(GptFailure::Usage(
            "predict-gpt needs a request, e.g. intent predict-gpt what is grep".into(),
        ));
    }
    let predictor = load(o)?;
    let request = o.words.join(" ");
    println!("request:     {request}");
    show_reply(&predictor, &request, o);
    Ok(())
}

fn chat(o: &Options) -> Result<(), GptFailure> {
    let predictor = load(o)?;
    eprintln!("Type a request (Ctrl-D to stop). Nothing is run: this only shows the replies.");
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| GptFailure::Run(e.to_string()))?;
        if line.trim().is_empty() {
            continue;
        }
        show_reply(&predictor, &line, o);
        println!();
    }
    Ok(())
}

/// Write the int8 copy and compare it with f32 on the development set: accuracy, and how many
/// commands are exactly the same (the spec asks for at least 98%).
fn quantize(o: &Options) -> Result<(), GptFailure> {
    let f32_model = GptPredictor::load(&o.model).map_err(GptFailure::Run)?;
    let q8 = f32_model.quantized();
    q8.save_q8(&o.model).map_err(GptFailure::Run)?;
    let size = |file: &str| {
        std::fs::metadata(o.model.join(file))
            .map(|m| m.len())
            .unwrap_or(0)
    };
    let (f32_size, q8_size) = (size(gpt::MODEL_FILE), size(gpt::MODEL_Q8_FILE));
    println!("=== int8 quantisation of the GPT (one scale per tensor) ===\n");
    println!(
        "  f32  {f32_size:>9} bytes\n  int8 {q8_size:>9} bytes  ({:.0}% of f32)",
        100.0 * q8_size as f64 / f32_size.max(1) as f64
    );
    let dev = data::read_examples(&o.data.join("dev.jsonl")).map_err(GptFailure::Run)?;
    let a = f32_model.predict_examples(&dev);
    let b = q8.predict_examples(&dev);
    println!("\n                     intent    command");
    for (name, predictions) in [("f32 ", &a), ("int8", &b)] {
        let r = evaluate(&dev, predictions);
        println!(
            "  development {name}   {:>5.1}%    {:>5.1}%",
            100.0 * r.intent_accuracy,
            100.0 * r.command_accuracy
        );
    }
    let same = a
        .iter()
        .zip(&b)
        .filter(|(x, y)| x.command == y.command)
        .count();
    println!(
        "\n  same command as f32: {same}/{} ({:.1}%)",
        dev.len(),
        100.0 * same as f64 / dev.len().max(1) as f64
    );
    Ok(())
}
