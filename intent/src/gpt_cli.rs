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
use intent::gpt_train::{
    CheckpointFiles, GptEvent, GptStart, GptTrainConfig, encode_rows, mean_loss, train_gpt,
};
use intent::metrics::evaluate;
use intent::predict::DEFAULT_THRESHOLD;
use intent::random::Rng;
use serde::{Deserialize, Serialize};

pub const USAGE: &str = "\
  intent train-gpt    [--data DIR] [--corpus DIR] [--out DIR] [--size tiny|small|base]
                      [--epochs N] [--seed N] [--lr R] [--batch-tokens N] [--vocab N]
                      [--max-minutes M] [--limit N] [--context N] [--from DIR]
  intent train-gpt    --resume [--data DIR] [--corpus DIR] [--out DIR]
  intent eval-gpt     [--data DIR] [--corpus DIR] [--model DIR] [--set dev|test|human] [--q8] [--replies FILE]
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
  --from DIR       Fine-tune the GPT in DIR instead of starting from scratch: same size and
                   tokenizer, 2 epochs at learning rate 3e-4 unless --epochs/--lr say otherwise
                   (minutes, not hours: how a newly taught tool reaches the model)
  --resume         Continue the run in --out that was stopped (power cut, Ctrl-C) from its last
                   finished epoch, with the settings it started with; the corpus must not
                   have changed
  --temperature T  0 = greedy (default); above 0 samples, seeded by --seed
  --copy-boost B   Copy guide: inside a command, tokens that spell a word of the request are
                   made e^B times more likely (default 6; 0 = off)
  --top-k K        With sampling: choose among the K most likely tokens
  (the *-gpt commands use data/models/gpt unless --out/--model is given)";

const GPT_DIR: &str = "data/models/gpt";
/// What a run needs to be resumed, written next to its checkpoint when it starts.
const SETUP_FILE: &str = "checkpoint-setup.json";
const SETUP_TOKENIZER: &str = "checkpoint-tokenizer.json";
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
    /// `--from DIR`: fine-tune this model instead of training from scratch.
    from: Option<PathBuf>,
    /// `eval-gpt`: write each explanation next to the true one here.
    replies: Option<PathBuf>,
    /// `--resume`: continue the stopped run in `model`.
    resume: bool,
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
        from: None,
        replies: None,
        resume: false,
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
        if arg == "--q8" || arg == "--resume" {
            o.q8 |= arg == "--q8";
            o.resume |= arg == "--resume";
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
            "--from" => o.from = Some(PathBuf::from(value)),
            "--replies" => o.replies = Some(PathBuf::from(value)),
            "--size" if ["tiny", "small", "base"].contains(&value.as_str()) => {
                o.size = value.clone()
            }
            "--set" if ["dev", "test", "human"].contains(&value.as_str()) => o.set = value.clone(),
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
            "--copy-boost" => {
                o.sampling.copy_boost = value
                    .parse()
                    .ok()
                    .filter(|b: &f32| (0.0..=10.0).contains(b))
                    .ok_or_else(bad)?
            }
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
                "--from",
                "--resume",
            ],
        )
        .and_then(no_words)
        .and_then(|o| {
            // A resumed run keeps the settings it started with; only where to find things may
            // be given again.
            let fixed = ["--data", "--corpus", "--out", "--model", "--resume"];
            match args
                .iter()
                .filter(|a| a.starts_with("--"))
                .find(|a| o.resume && !fixed.contains(&a.as_str()))
            {
                Some(a) => Err(GptFailure::Usage(format!(
                    "{a} cannot be given with --resume: the run goes on with the settings it \
                     started with"
                ))),
                None => Ok(o),
            }
        })
        .map(|mut o| {
            // Fine-tuning only nudges a trained model: fewer epochs, a smaller step.
            if o.from.is_some() {
                if !args.iter().any(|a| a == "--epochs") {
                    o.train.epochs = 2;
                }
                if !args.iter().any(|a| a == "--lr") {
                    o.train.learning_rate = 3e-4;
                }
                o.train.warmup_steps = o.train.warmup_steps.min(50);
            }
            o
        })
        .and_then(|o| train(&o)),
        "eval-gpt" => parse(
            args,
            &[
                "--data",
                "--corpus",
                "--model",
                "--set",
                "--q8",
                "--replies",
                "--copy-boost",
            ],
        )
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
                "--copy-boost",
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

/// How a run started: what `--resume` needs to go on exactly as it would have.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Setup {
    size: String,
    config: GptConfig,
    train: GptTrainConfig,
    limit: Option<usize>,
    /// A fingerprint of the transcripts trained on: resuming on a changed corpus is refused.
    corpus: String,
}

/// FNV-1a over every transcript, train then dev: cheap, and any changed byte changes it.
fn corpus_fingerprint(train: &[String], dev: &[String]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for text in train
        .iter()
        .chain([&String::from("\u{0}dev\u{0}")])
        .chain(dev)
    {
        for byte in text.bytes().chain(*b"\n") {
            hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{hash:016x}")
}

fn read_setup(dir: &Path) -> Result<(Setup, Bpe), GptFailure> {
    let path = dir.join(SETUP_FILE);
    let text = std::fs::read_to_string(&path).map_err(|e| {
        GptFailure::Run(format!(
            "no run to resume in {} ({}: {e}); runs started before --resume existed cannot be \
             resumed",
            dir.display(),
            path.display()
        ))
    })?;
    let setup = serde_json::from_str(&text)
        .map_err(|e| GptFailure::Run(format!("{} is damaged: {e}", path.display())))?;
    let tokenizer = Bpe::load(&dir.join(SETUP_TOKENIZER)).map_err(GptFailure::Run)?;
    Ok((setup, tokenizer))
}

fn train(o: &Options) -> Result<(), GptFailure> {
    let start = Instant::now();
    let resumed = if o.resume {
        Some(read_setup(&o.model)?)
    } else {
        None
    };
    let (tc, limit) = match &resumed {
        Some((setup, _)) => (setup.train.clone(), setup.limit),
        None => (o.train.clone(), o.limit),
    };
    let mut train_text = read_corpus(&o.corpus, "train")?;
    let dev_text = read_corpus(&o.corpus, "dev")?;
    let intents = data::read_intents(&o.data.join("intents.json")).map_err(GptFailure::Run)?;
    if let Some(n) = limit {
        Rng::new(tc.seed).shuffle(&mut train_text);
        train_text.truncate(n);
    }
    let fingerprint = corpus_fingerprint(&train_text, &dev_text);
    if let Some((setup, _)) = &resumed
        && setup.corpus != fingerprint
    {
        return Err(GptFailure::Run(format!(
            "the corpus in {} changed since this run started (was `make gpt-data` run?): it \
             cannot be resumed; start it again",
            o.corpus.display()
        )));
    }
    println!(
        "Corpus: {} training and {} development transcripts ({})",
        train_text.len(),
        dev_text.len(),
        o.corpus.display()
    );

    // 1. The tokenizer learns its merges from the training transcripts only. Fine-tuning keeps
    // the model's own tokenizer and size: its weights only make sense with them.
    let base = match &o.from {
        Some(dir) => Some(GptPredictor::load(dir).map_err(GptFailure::Run)?),
        None => None,
    };
    let (tokenizer, size, mut config) = match (&resumed, &base) {
        (Some((setup, tokenizer)), _) => {
            let finished = CheckpointFiles::new(&o.model.join("checkpoint.bpk"))
                .read_log()
                .map_err(GptFailure::Run)?
                .len();
            println!(
                "Resuming the run in {}: {finished} of {} epochs finished",
                o.model.display(),
                setup.train.epochs
            );
            (tokenizer.clone(), setup.size.clone(), setup.config.clone())
        }
        (None, Some(b)) => {
            println!(
                "Fine-tuning the GPT in {} (best epoch {}, dev loss {:.3})",
                o.from
                    .as_ref()
                    .map_or(String::new(), |d| d.display().to_string()),
                b.meta().training.best_epoch,
                b.meta().training.dev_loss
            );
            (
                b.tokenizer().clone(),
                b.meta().training.size.clone(),
                b.meta().config.clone(),
            )
        }
        (None, None) => {
            let t = Instant::now();
            let refs: Vec<&str> = train_text.iter().map(String::as_str).collect();
            let tokenizer = Bpe::train(&refs, o.vocab);
            println!(
                "Tokenizer: {} tokens ({} merges) in {:.1} s",
                tokenizer.vocab_size(),
                tokenizer.merges.len(),
                t.elapsed().as_secs_f64()
            );
            let config = GptConfig::by_name(&o.size, tokenizer.vocab_size())
                .ok_or_else(|| GptFailure::Usage(format!("unknown size {}", o.size)))?;
            (tokenizer, o.size.clone(), config)
        }
    };

    // 2. Transcripts → rows of ids.
    if let Some(context) = o.context {
        if base.is_some() {
            return Err(GptFailure::Usage(
                "--context cannot change when fine-tuning (--from): the weights fix it".into(),
            ));
        }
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
        size,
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
    let files = CheckpointFiles::new(&checkpoint);
    let setup_files = [o.model.join(SETUP_FILE), o.model.join(SETUP_TOKENIZER)];
    if resumed.is_none() {
        // A new run: forget any older stopped one, and write down what a resume will need.
        files.remove();
        let setup = Setup {
            size: size.clone(),
            config: config.clone(),
            train: tc.clone(),
            limit,
            corpus: fingerprint,
        };
        let json =
            serde_json::to_string_pretty(&setup).map_err(|e| GptFailure::Run(e.to_string()))?;
        std::fs::write(&setup_files[0], json).map_err(|e| {
            GptFailure::Run(format!("could not write {}: {e}", setup_files[0].display()))
        })?;
        tokenizer.save(&setup_files[1]).map_err(GptFailure::Run)?;
        println!(
            "If this run is stopped, `intent train-gpt --resume --out {}` continues it.",
            o.model.display()
        );
    }
    println!("\nepoch  step        loss    lr        tokens/s");
    let weights = o.from.as_ref().map(|dir| dir.join(gpt::MODEL_FILE));
    let start_from = match (&resumed, &weights) {
        (Some(_), _) => GptStart::Resume(&config),
        (None, Some(w)) => GptStart::From(&config, w),
        (None, None) => GptStart::Fresh(&config),
    };
    let trained = train_gpt(
        start_from,
        &tokenizer,
        &train_rows,
        &dev_rows,
        &tc,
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
    // Finished: nothing is left to resume.
    files.remove();
    for path in &setup_files {
        let _ = std::fs::remove_file(path);
    }

    // Trained on conversations (add-conversation-context) when any training transcript has more
    // than one request: only such a model is given earlier turns.
    let turns = train_text.iter().any(|t| t.matches(bpe::USER).count() >= 2);
    // The word list for typo correction comes from the command dataset's training requests.
    let words = data::read_examples(&o.data.join("train.jsonl"))
        .map(|examples| gpt::known_words(&examples, gpt::MIN_WORD_COUNT))
        .map_err(GptFailure::Run)?;
    let meta = GptMeta {
        config,
        intents,
        words,
        turns,
        training: GptTrainingSummary {
            seed: tc.seed,
            size,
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
/// appears in that output. Returns (faithful, total, examples of unfaithful replies, how many
/// Cyore would show: grounded and sure enough, as the agent's `GptInterpreter::explain` decides).
fn faithfulness(
    predictor: &GptPredictor,
    transcripts: &[String],
    replies: &mut String,
) -> (usize, usize, Vec<String>, usize) {
    // The agent's WORDS_SURENESS (agent/src/tools.rs): explanations less sure are not shown.
    const SHOWN_SURENESS: f32 = 0.65;
    let (mut ok, mut total, mut bad, mut shown) = (0, 0, Vec::new(), 0);
    for t in transcripts {
        let Some(rest) = t.strip_prefix(bpe::OUTPUT) else {
            continue;
        };
        let (Some(user), Some(cyore)) = (t.find(bpe::USER), t.find(bpe::CYORE)) else {
            continue;
        };
        let output = &rest[..user - bpe::OUTPUT.len()];
        let prompt = &t[..cyore + bpe::CYORE.len()];
        let (text, generated) = predictor.continue_prompt(prompt, &Sampling::default());
        let reply = parse_reply(&text);
        total += 1;
        // For reading by a person: true numbers do not make an explanation right.
        let sure = intent::gpt::sureness(&generated) >= SHOWN_SURENESS;
        let shows = sure && dataset::gpt::outputs::grounded(&reply.text, output);
        let truth = &parse_reply(&t[cyore + bpe::CYORE.len()..]).text;
        replies.push_str(&format!(
            "shown {shows}\ntrue  {truth}\nwrote {}\n\n",
            reply.text
        ));
        if faithful(&reply.text, output) {
            ok += 1;
            if shows {
                shown += 1;
            }
        } else if bad.len() < 5 {
            bad.push(reply.text);
        }
    }
    (ok, total, bad, shown)
}

/// Conversation check (add-conversation-context) on the development corpus: for every
/// transcript with more than one request, the model gets the conversation up to its last answer
/// and writes it; the first command must be the expected one. Follow-ups (dev-only phrasings
/// such as "try {v} instead") need the earlier turn; chains (unrelated requests) must not be
/// thrown off by it. Returns (follow-ups right, follow-ups, chains right, chains) and up to 6
/// misses (request → expected / written).
fn conversation_check(
    predictor: &GptPredictor,
    transcripts: &[String],
    sampling: &Sampling,
) -> ([usize; 4], Vec<String>) {
    let follow_up_starts: Vec<&str> = dataset::gpt::dialogues::FOLLOW_UPS_DEV
        .iter()
        .map(|p| p.split("{v}").next().unwrap_or(p))
        .collect();
    let mut counts = [0; 4];
    let mut misses = Vec::new();
    for t in transcripts {
        if t.matches(bpe::USER).count() < 2 {
            continue;
        }
        let (Some(last_user), Some(last_cyore)) = (t.rfind(bpe::USER), t.rfind(bpe::CYORE)) else {
            continue;
        };
        let request = &t[last_user + bpe::USER.len()..last_cyore];
        let expected = parse_reply(&t[last_cyore + bpe::CYORE.len()..]);
        let Some(want) = expected.commands.first() else {
            continue;
        };
        let prompt = &t[..last_cyore + bpe::CYORE.len()];
        let (text, _) = predictor.continue_prompt(prompt, sampling);
        let wrote = parse_reply(&text).commands.first().cloned();
        let right = wrote.as_ref() == Some(want);
        if !right && misses.len() < 6 {
            misses.push(format!(
                "{request} → want `{want}`, wrote `{}`",
                wrote.unwrap_or_default()
            ));
        }
        let slot = if follow_up_starts.iter().any(|s| request.starts_with(s)) {
            0
        } else {
            2
        };
        counts[slot] += usize::from(right);
        counts[slot + 1] += 1;
    }
    (counts, misses)
}

/// Scores on the person-written test set (dataset/human_test.txt). Report only: this prints
/// totals and never a sentence, so nobody tuning the model learns what is in it
/// (.agents/shared/rules/evaluation.md).
fn eval_human(o: &Options) -> Result<(), GptFailure> {
    let path = o.data.join("human.jsonl");
    if !path.exists() {
        println!(
            "No human test sentences yet. Write them in dataset/human_test.txt, then run \
             `make commands-data && make gpt-data && make gpt-train && make intent-eval-human`."
        );
        return Ok(());
    }
    let predictor = load(o)?;
    let human = data::read_examples(&path).map_err(GptFailure::Run)?;
    println!(
        "=== Human-written test set ({} requests; report only) with the GPT in {}{} ===",
        human.len(),
        o.model.display(),
        if o.q8 { " (int8)" } else { "" }
    );
    // Was the model trained before these sentences were added? Then some of them may have been
    // in its training data, and the score is not clean.
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(set), Some(model)) = (modified(&path), modified(&o.model.join(gpt::META_FILE)))
        && set > model
    {
        println!(
            "  warning: the model is older than the human test set; retrain with \
             `make gpt-data && make gpt-train` for a clean score"
        );
    }
    let lower = |examples: &[data::Example]| -> std::collections::HashSet<String> {
        examples.iter().map(|e| e.text.to_lowercase()).collect()
    };
    for set in ["dev", "test"] {
        if let Ok(other) = data::read_examples(&o.data.join(format!("{set}.jsonl"))) {
            let shared = lower(&human).intersection(&lower(&other)).count();
            if shared > 0 {
                println!("  note: {shared} human request(s) also appear in the {set} set");
            }
        }
    }
    print!("{}", evaluate(&human, &predictor.predict_examples(&human)));
    Ok(())
}

fn eval(o: &Options) -> Result<(), GptFailure> {
    if o.set == "human" {
        return eval_human(o);
    }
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
        evaluate(
            &examples,
            &predictor.predict_examples_with(&examples, &o.sampling)
        )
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
    let mut replies = String::new();
    let (ok, total, bad, shown) = faithfulness(&predictor, &dev, &mut replies);
    if let Some(path) = &o.replies {
        std::fs::write(path, &replies)
            .map_err(|e| GptFailure::Run(format!("{}: {e}", path.display())))?;
    }
    println!(
        "Explanation faithfulness: {ok}/{total} ({:.1}%) replies use only numbers from their output; {shown} ({:.1}%) are also sure enough to be shown",
        100.0 * ok as f64 / total.max(1) as f64,
        100.0 * shown as f64 / total.max(1) as f64
    );
    for b in bad {
        println!("  unfaithful: {b}");
    }
    let ([follow_ok, follow, chain_ok, chain], misses) =
        conversation_check(&predictor, &dev, &o.sampling);
    let pct = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
    println!(
        "Conversations: follow-ups {follow_ok}/{follow} ({:.1}%) right, chains {chain_ok}/{chain} ({:.1}%) right{}",
        pct(follow_ok, follow),
        pct(chain_ok, chain),
        if predictor.uses_turns() {
            ""
        } else {
            " (Cyore does not give this model earlier turns: CONVERSATION_CONTEXT or its meta)"
        }
    );
    for m in misses {
        println!("  missed: {m}");
    }
    Ok(())
}

fn show_reply(predictor: &GptPredictor, request: &str, o: &Options) {
    let (text, reply, confidence) = predictor.reply_with_text(request, &o.sampling);
    println!("wrote:       {}", text.trim_end());
    if !reply.text.is_empty() {
        println!("says:        {}", reply.text);
    }
    println!("sureness:    {:.2}", reply.sureness);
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
    let mut f32_model = GptPredictor::load(&o.model).map_err(GptFailure::Run)?;
    // A model trained before the word list existed gets it now (typo correction needs it).
    if f32_model.words().is_empty() {
        let examples = data::read_examples(&o.data.join("train.jsonl")).map_err(GptFailure::Run)?;
        f32_model = f32_model.with_words(gpt::known_words(&examples, gpt::MIN_WORD_COUNT));
        f32_model.save(&o.model).map_err(GptFailure::Run)?;
        println!(
            "Added {} known words to {}.",
            f32_model.words().len(),
            o.model.display()
        );
    }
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
