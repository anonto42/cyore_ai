// The `intent *-router` commands (add-router-brains): train, evaluate, quantize and try the
// router (the joint intent + slot model), and `eval-routed`, which scores the router and the GPT
// working together the way `cyore` uses them.
//
// Restored from the joint model's commands that use-gpt-only removed (git history), without the
// bag-of-words baseline.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use dataset::template::Template;
use intent::data::{self, Example};
use intent::gpt::GptPredictor;
use intent::metrics::{Report, evaluate};
use intent::predict::{DEFAULT_THRESHOLD, Prediction};
use intent::router::batch::encode;
use intent::router::model::ModelConfig;
use intent::router::predict::router_answers;
use intent::router::store::{self, Meta, TrainingSummary};
use intent::router::train::{TrainConfig, train_joint};
use intent::router::vocab::{Labels, Vocab};
use intent::router::{DEFAULT_DIR, Predictor};

pub const USAGE: &str = "\
  intent train-router    [--data DIR] [--out DIR] [--epochs N] [--seed N] [--word-dropout P]
                         [--slot-swap P] [--ngram-buckets B] [--show-test]
  intent eval-router     [--data DIR] [--model DIR] [--set dev|test|human] [--q8]
  intent predict-router  [--model DIR] [--threshold P] [--q8] <request...>
  intent quantize-router [--data DIR] [--model DIR]
  intent eval-routed     [--data DIR] [--router DIR] [--gpt DIR] [--set dev|test] [--q8]
                         [--threshold P]

Router options:
  --word-dropout P  Chance a known context word is hidden in training  [default: 0.1]
  --slot-swap P     Chance a slot value is shown as a known word in training [default: 0.3]
  --ngram-buckets B Rows of the character n-gram table; 0 = off       [default: 0]
  --show-test       Also report the test set after training (report only)
  --router DIR      eval-routed: the router         [default: data/models/router]
  --gpt DIR         eval-routed: the GPT            [default: data/models/gpt]
  (the *-router commands use data/models/router unless --out/--model is given)";

const VALIDATION_FRACTION: f64 = 0.1;
const MIN_WORD_COUNT: usize = 2;
const D_EMBED: usize = 64;
const D_HIDDEN: usize = 64;
/// Character n-gram buckets (add-char-ngrams). Off by default: on development data they did not
/// help reliably and lowered `unknown` recall (owner's choice, 2026-11-30).
const NGRAM_BUCKETS: usize = 0;
const GPT_DIR: &str = "data/models/gpt";

/// Why a command stopped: a usage mistake (exit 2) or a runtime failure (exit 1).
pub enum RouterFailure {
    Usage(String),
    Run(String),
}

struct Options {
    data: PathBuf,
    model: PathBuf,
    gpt: PathBuf,
    epochs: usize,
    word_dropout: f64,
    slot_swap: f64,
    ngram_buckets: usize,
    seed: u64,
    threshold: f32,
    set: String,
    show_test: bool,
    q8: bool,
    words: Vec<String>,
}

fn parse(args: &[String], allowed: &[&str]) -> Result<Options, RouterFailure> {
    let defaults = TrainConfig::default();
    let mut o = Options {
        data: PathBuf::from("data/commands"),
        model: PathBuf::from(DEFAULT_DIR),
        gpt: PathBuf::from(GPT_DIR),
        epochs: defaults.epochs,
        word_dropout: defaults.word_dropout,
        slot_swap: defaults.slot_swap,
        ngram_buckets: NGRAM_BUCKETS,
        seed: defaults.seed,
        threshold: DEFAULT_THRESHOLD,
        set: "dev".to_string(),
        show_test: false,
        q8: false,
        words: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if !arg.starts_with("--") {
            o.words.push(arg.clone());
            continue;
        }
        if !allowed.contains(&arg.as_str()) {
            return Err(RouterFailure::Usage(format!("unknown option '{arg}'")));
        }
        match arg.as_str() {
            "--show-test" => {
                o.show_test = true;
                continue;
            }
            "--q8" => {
                o.q8 = true;
                continue;
            }
            _ => {}
        }
        let value = iter
            .next()
            .ok_or_else(|| RouterFailure::Usage(format!("{arg} needs a value")))?;
        let bad = || RouterFailure::Usage(format!("{arg}: invalid value '{value}'"));
        let fraction = |v: &str| v.parse().ok().filter(|p: &f64| (0.0..1.0).contains(p));
        match arg.as_str() {
            "--data" => o.data = PathBuf::from(value),
            "--out" | "--model" | "--router" => o.model = PathBuf::from(value),
            "--gpt" => o.gpt = PathBuf::from(value),
            "--epochs" => o.epochs = value.parse().ok().filter(|&n| n > 0).ok_or_else(bad)?,
            "--word-dropout" => o.word_dropout = fraction(value).ok_or_else(bad)?,
            "--slot-swap" => o.slot_swap = fraction(value).ok_or_else(bad)?,
            "--seed" => o.seed = value.parse().map_err(|_| bad())?,
            "--ngram-buckets" => o.ngram_buckets = value.parse().map_err(|_| bad())?,
            "--set" if ["test", "dev", "human"].contains(&value.as_str()) => o.set = value.clone(),
            "--set" => return Err(bad()),
            "--threshold" => {
                o.threshold = value
                    .parse()
                    .ok()
                    .filter(|p: &f32| (0.0..=1.0).contains(p))
                    .ok_or_else(bad)?
            }
            _ => return Err(RouterFailure::Usage(format!("unknown option '{arg}'"))),
        }
    }
    Ok(o)
}

fn no_words(o: Options) -> Result<Options, RouterFailure> {
    match o.words.first() {
        Some(word) => Err(RouterFailure::Usage(format!(
            "unexpected argument '{word}'"
        ))),
        None => Ok(o),
    }
}

/// Run `intent <command>` if it is a router command; `None` if it is not one of ours.
pub fn run(command: &str, args: &[String]) -> Option<Result<(), RouterFailure>> {
    let result = match command {
        "train-router" => parse(
            args,
            &[
                "--data",
                "--out",
                "--epochs",
                "--seed",
                "--word-dropout",
                "--slot-swap",
                "--ngram-buckets",
                "--show-test",
            ],
        )
        .and_then(no_words)
        .and_then(|o| train(&o)),
        "eval-router" => parse(args, &["--data", "--model", "--set", "--q8"])
            .and_then(no_words)
            .and_then(|o| eval(&o)),
        "predict-router" => {
            parse(args, &["--model", "--threshold", "--q8"]).and_then(|o| predict(&o))
        }
        "quantize-router" => parse(args, &["--data", "--model"])
            .and_then(no_words)
            .and_then(|o| quantize(&o)),
        "eval-routed" => parse(
            args,
            &[
                "--data",
                "--router",
                "--gpt",
                "--set",
                "--q8",
                "--threshold",
            ],
        )
        .and_then(no_words)
        .and_then(|o| eval_routed(&o)),
        _ => return None,
    };
    Some(result)
}

/// Predictions at threshold 0: every command is filled in, so command accuracy measures the
/// model itself (the threshold table in the report shows the effect of a gate).
fn predict_all(predictor: &Predictor, examples: &[Example]) -> Vec<Prediction> {
    examples
        .iter()
        .map(|e| predictor.predict(&e.text, 0.0))
        .collect()
}

fn report(predictor: &Predictor, examples: &[Example]) -> Report {
    evaluate(examples, &predict_all(predictor, examples))
}

fn train(o: &Options) -> Result<(), RouterFailure> {
    let start = Instant::now();
    let commands = data::load(&o.data).map_err(RouterFailure::Run)?;
    let (fit, val) = data::split_validation(&commands.train, VALIDATION_FRACTION, o.seed);

    // Labels: intents in intents.json order; tags for every slot any template uses.
    let mut slot_names = BTreeSet::new();
    for info in &commands.intents {
        if let Some(command) = &info.command {
            let template = Template::parse(command).map_err(RouterFailure::Run)?;
            slot_names.extend(template.slots().into_iter().map(|(n, _)| n.to_string()));
        }
    }
    let labels = Labels::new(
        commands.intents.iter().map(|i| i.name.clone()).collect(),
        slot_names,
    );
    let vocab = Vocab::build(&fit, MIN_WORD_COUNT);
    let buckets = o.ngram_buckets;
    let enc = |examples: &[Example]| {
        encode(examples, &vocab, &labels, buckets).map_err(RouterFailure::Run)
    };
    let (fit_enc, val_enc, dev_enc) = (enc(&fit)?, enc(&val)?, enc(&commands.dev)?);
    let config = ModelConfig {
        vocab_size: vocab.len(),
        n_intents: labels.intents.len(),
        n_tags: labels.tags.len(),
        d_embed: D_EMBED,
        d_hidden: D_HIDDEN,
        ngram_buckets: buckets,
    };
    let tc = TrainConfig {
        epochs: o.epochs,
        word_dropout: o.word_dropout,
        slot_swap: o.slot_swap,
        seed: o.seed,
        ..TrainConfig::default()
    };

    println!("=== Training the router (intent + slot model, Burn, CPU) ===\n");
    println!(
        "Data: {} training, {} validation, {} development sentences | vocabulary {} | {} intents | {} tags",
        fit.len(),
        val.len(),
        commands.dev.len(),
        vocab.len(),
        labels.intents.len(),
        labels.tags.len()
    );
    println!(
        "Model: embedding {D_EMBED} → BiGRU {D_HIDDEN}×2 → intent + slot heads, seed {}\n",
        o.seed
    );
    let trained = train_joint(&config, &fit_enc, &val_enc, &dev_enc, &tc, |log| {
        println!(
            "  epoch {:>3} | loss {:.4} | validation intent {:>5.1}% | development intent {:>5.1}%, exact {:>5.1}%",
            log.epoch,
            log.loss,
            100.0 * log.val_intent_accuracy,
            100.0 * log.dev_intent_accuracy,
            100.0 * log.dev_exact
        );
    });
    println!(
        "  kept epoch {} (best development exact match)",
        trained.best_epoch
    );

    let meta = Meta {
        config,
        vocab,
        labels,
        intents: commands.intents.clone(),
        training: TrainingSummary {
            seed: o.seed,
            best_epoch: trained.best_epoch,
            validation_intent_accuracy: trained.best.val_intent_accuracy,
            data: store::data_fingerprint(&o.data).map_err(RouterFailure::Run)?,
        },
    };
    store::save(&o.model, &trained.model, &meta).map_err(RouterFailure::Run)?;
    let predictor = Predictor::new(trained.model, meta).map_err(RouterFailure::Run)?;
    println!(
        "\n=== Development (hand-written; guides decisions) ===\n{}",
        report(&predictor, &commands.dev)
    );
    if o.show_test {
        println!(
            "=== Test (hand-written; report only) ===\n{}",
            report(&predictor, &commands.test)
        );
    }
    println!(
        "Saved to {}/ in {:.1}s. Next: `make router-quantize`, then `make router-eval`.",
        o.model.display(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn load(dir: &Path, q8: bool) -> Result<Predictor, RouterFailure> {
    if q8 {
        Predictor::load_q8(dir)
    } else {
        Predictor::load(dir)
    }
    .map_err(RouterFailure::Run)
}

/// Write the int8 copy of the trained router and compare it with the f32 one on dev.
fn quantize(o: &Options) -> Result<(), RouterFailure> {
    let f32_model = Predictor::load(&o.model).map_err(RouterFailure::Run)?;
    let device = burn::prelude::Device::flex();
    let q8_model = store::quantize(f32_model.model(), &f32_model.meta().config, &device);
    store::save_q8(&o.model, &q8_model).map_err(RouterFailure::Run)?;
    let size = |file: &str| {
        std::fs::metadata(o.model.join(file))
            .map(|m| m.len())
            .unwrap_or(0)
    };
    let (f32_size, q8_size) = (size(store::MODEL_FILE), size(store::MODEL_Q8_FILE));
    println!("=== Router int8 quantisation (symmetric, one scale per row) ===\n");
    println!(
        "  f32  {f32_size:>8} bytes\n  int8 {q8_size:>8} bytes  ({:.0}% of f32)",
        100.0 * q8_size as f64 / f32_size.max(1) as f64
    );
    let q8 = Predictor::new(q8_model, f32_model.meta().clone()).map_err(RouterFailure::Run)?;
    let commands = data::load(&o.data).map_err(RouterFailure::Run)?;
    println!("\n  development    intent    command   slot tags");
    for (name, predictor) in [("f32 ", &f32_model), ("int8", &q8)] {
        let r = report(predictor, &commands.dev);
        println!(
            "  {name}           {:>5.1}%    {:>5.1}%    {:>5.1}%",
            100.0 * r.intent_accuracy,
            100.0 * r.command_accuracy,
            100.0 * r.slot_accuracy
        );
    }
    Ok(())
}

/// Scores on the person-written test set. Report only: totals, never a sentence
/// (.agents/shared/rules/evaluation.md).
fn eval_human(o: &Options) -> Result<(), RouterFailure> {
    let path = o.data.join("human.jsonl");
    if !path.exists() {
        println!(
            "No human test sentences yet (dataset/human_test.txt, then `make commands-data`)."
        );
        return Ok(());
    }
    let predictor = load(&o.model, o.q8)?;
    let human = data::read_examples(&path).map_err(RouterFailure::Run)?;
    println!(
        "=== Human-written test set ({} requests; report only) with the router ===",
        human.len()
    );
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(set), Some(model)) = (modified(&path), modified(&o.model.join(store::META_FILE)))
        && set > model
    {
        println!(
            "  warning: the router is older than the human test set; retrain for a clean score"
        );
    }
    print!("{}", report(&predictor, &human));
    Ok(())
}

fn read_set(o: &Options) -> Result<(PathBuf, Vec<Example>), RouterFailure> {
    let path = o.data.join(format!("{}.jsonl", o.set));
    let examples = data::read_examples(&path).map_err(RouterFailure::Run)?;
    Ok((path, examples))
}

fn set_name(set: &str) -> &'static str {
    if set == "dev" { "Development" } else { "Test" }
}

fn eval(o: &Options) -> Result<(), RouterFailure> {
    if o.set == "human" {
        return eval_human(o);
    }
    let predictor = load(&o.model, o.q8)?;
    let (path, examples) = read_set(o)?;
    println!(
        "=== {} set ({}) with the router in {}{} ===",
        set_name(&o.set),
        path.display(),
        o.model.display(),
        if o.q8 { " (int8)" } else { "" }
    );
    let t = Instant::now();
    print!("{}", report(&predictor, &examples));
    println!(
        "({:.1} ms per request)",
        t.elapsed().as_secs_f64() * 1000.0 / examples.len().max(1) as f64
    );
    Ok(())
}

fn predict(o: &Options) -> Result<(), RouterFailure> {
    if o.words.is_empty() {
        return Err(RouterFailure::Usage(
            "predict-router needs a request, e.g. intent predict-router show my files".into(),
        ));
    }
    let predictor = load(&o.model, o.q8)?;
    let text = o.words.join(" ");
    let p = predictor.predict(&text, o.threshold);
    println!("request:     {text}");
    println!("intent:      {} (confidence {:.2})", p.intent, p.confidence);
    if !p.slots.is_empty() {
        let slots: Vec<String> = p.slots.iter().map(|(k, v)| format!("{k} = {v}")).collect();
        println!("slots:       {}", slots.join(", "));
    }
    match (&p.command, &p.reason) {
        (Some(command), _) => println!("command:     {command}"),
        (None, Some(reason)) => println!("no command:  {reason}"),
        (None, None) => println!("no command"),
    }
    let routed = if router_answers(&p, o.threshold) {
        "the router answers (no GPT call)"
    } else {
        "passed to the GPT"
    };
    println!("in cyore:    {routed}");
    Ok(())
}

/// The router and the GPT together, routed as `cyore` routes them (`router_answers`): the
/// router's prediction when it made a confident command, the GPT's otherwise.
fn eval_routed(o: &Options) -> Result<(), RouterFailure> {
    if o.set == "human" {
        return Err(RouterFailure::Usage(
            "eval-routed scores dev or test; the human set is scored with `make intent-eval-human`"
                .into(),
        ));
    }
    let router = load(&o.model, o.q8)?;
    let gpt = if o.q8 {
        GptPredictor::load_q8(&o.gpt)
    } else {
        GptPredictor::load(&o.gpt)
    }
    .map_err(|e| RouterFailure::Run(format!("{e} (eval-routed needs the GPT too)")))?;
    let (path, examples) = read_set(o)?;
    println!(
        "=== {} set ({}): router {}, GPT {}{}, threshold {} ===\n",
        set_name(&o.set),
        path.display(),
        o.model.display(),
        o.gpt.display(),
        if o.q8 { " (int8)" } else { "" },
        o.threshold
    );

    let t = Instant::now();
    let by_router = predict_all(&router, &examples);
    let router_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let by_gpt = gpt.predict_examples(&examples);
    let gpt_ms = t.elapsed().as_secs_f64() * 1000.0;
    // The routed pair: the router's own prediction where it answers, the GPT's elsewhere. Both
    // were made at threshold 0 so every command is scored, as in eval-router and eval-gpt.
    let mut answered = 0;
    let routed: Vec<Prediction> = by_router
        .iter()
        .zip(&by_gpt)
        .map(|(r, g)| {
            if router_answers(r, o.threshold) {
                answered += 1;
                r.clone()
            } else {
                g.clone()
            }
        })
        .collect();

    let n = examples.len().max(1) as f64;
    println!("                 intent    command   slot tags   ms per request");
    let rows = [
        ("router alone", &by_router, router_ms / n),
        ("GPT alone", &by_gpt, gpt_ms / n),
        // The routed pair asks the GPT only for what the router passed on.
        (
            "routed pair",
            &routed,
            router_ms / n + gpt_ms / n * (examples.len() - answered) as f64 / n,
        ),
    ];
    for (name, predictions, ms) in rows {
        let r = evaluate(&examples, predictions);
        println!(
            "  {name:<13}  {:>5.1}%    {:>5.1}%    {:>5.1}%      {ms:>7.1}",
            100.0 * r.intent_accuracy,
            100.0 * r.command_accuracy,
            100.0 * r.slot_accuracy
        );
    }
    println!(
        "\nThe router answered {answered} of {} requests ({:.1}%); the GPT got the rest.",
        examples.len(),
        100.0 * answered as f64 / n
    );
    // What the GPT did with what it got: a catalog command, a command of its own (`<new: …>`,
    // none of the catalog's), words, or nothing. Commands of its own are the garbled ones seen
    // in use (`exiftool between between -n.txt`): how often are they right?
    let mut kinds: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for ((r, g), e) in by_router.iter().zip(&by_gpt).zip(&examples) {
        if router_answers(r, o.threshold) {
            continue;
        }
        let kind = if g.intent.starts_with("<new") {
            "its own command"
        } else if g.command.is_some() {
            "a catalog command"
        } else if g.intent == e.intent {
            "no command, right intent"
        } else {
            "no command, other intent"
        };
        let right = g.command.is_some() && g.command == e.command;
        if g.command.is_some() {
            let band = if g.confidence >= 0.9 {
                "  command, sure ≥ 0.9"
            } else if g.confidence >= 0.7 {
                "  command, sure 0.7–0.9"
            } else {
                "  command, sure < 0.7"
            };
            let entry = kinds.entry(band).or_default();
            entry.0 += 1;
            entry.1 += usize::from(right);
        }
        let entry = kinds.entry(kind).or_default();
        entry.0 += 1;
        entry.1 += usize::from(right);
    }
    println!("What the GPT answered (command right / answers):");
    for (kind, (all, right)) in kinds {
        println!("  {kind:<26} {right:>3} / {all}");
    }
    Ok(())
}
