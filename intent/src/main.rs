// The `intent` command: train, evaluate, and try the Stage 2 model. See intent/README.md.

mod gpt_cli;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use dataset::template::Template;
use intent::batch::encode;
use intent::data::{self, Example};
use intent::metrics::{Report, evaluate};
use intent::model::ModelConfig;
use intent::predict::{DEFAULT_THRESHOLD, Prediction, Predictor};
use intent::seq2seq::{
    self, OutVocab, Seq2SeqConfig, Seq2SeqMeta, Seq2SeqPredictor, Seq2SeqTrainConfig,
};
use intent::store::{self, Meta, TrainingSummary};
use intent::train::{TrainConfig, bow_accuracy, train_bow, train_joint};
use intent::vocab::{Labels, Vocab};

const USAGE: &str = "\
Train, evaluate and use the Stage 2 intent + slot model.

Usage:
  intent train    [--data DIR] [--out DIR] [--epochs N] [--seed N] [--word-dropout P] [--ngram-buckets B] [--show-test]
  intent eval     [--data DIR] [--model DIR] [--set test|dev|human] [--q8]
  intent predict  [--model DIR] [--threshold P] [--q8] <request...>
  intent quantize [--data DIR] [--model DIR]
  intent train-seq2seq   [--data DIR] [--out DIR] [--epochs N] [--seed N] [--word-dropout P]
                         [--lr R] [--dropout P] [--show-test]
  intent eval-seq2seq    [--data DIR] [--model DIR] [--set test|dev] [--q8]
  intent quantize-seq2seq [--data DIR] [--model DIR]
  intent predict-seq2seq [--model DIR] [--threshold P] <request...>

{GPT_USAGE}

Options:
  --data DIR       Command dataset directory        [default: data/commands]
  --out DIR        Where train saves the model      [default: data/models/intent]
  --model DIR      Where eval/predict load it from  [default: data/models/intent]
  --epochs N       Maximum training epochs          [default: 40]
  --word-dropout P Chance a known context word is hidden in training  [default: 0.1]
  --ngram-buckets B Rows of the character n-gram table; 0 = off     [default: 0]
  --seed N         Random seed                      [default: 42]
  --threshold P    Minimum confidence to suggest a command, 0..1  [default: 0.7]
  --set NAME       Which hand-written set eval scores: test, dev or human [default: test]
  --q8             Use the int8 model (model-q8.bpk) instead of the f32 one
  --show-test      Also report the test set after training (keep it for the final run:
                   decisions must be based on the development set only)
  --lr R           Seq2seq learning rate             [default: 0.002]
  --dropout P      Seq2seq dropout inside the transformer layers  [default: 0.2]
                   (the *-seq2seq commands use data/models/seq2seq unless --out/--model is given)
  --help           Show this message

Generate the dataset with `make commands-data` first.";

/// The usage text, with the GPT commands (gpt_cli.rs) in place.
fn usage() -> String {
    USAGE.replace("{GPT_USAGE}", gpt_cli::USAGE)
}

const VALIDATION_FRACTION: f64 = 0.1;
const MIN_WORD_COUNT: usize = 2;
const D_EMBED: usize = 64;
const D_HIDDEN: usize = 64;
/// Character n-gram buckets (add-char-ngrams). Off by default: on development data they did not
/// help reliably (intent +0.5, command −0.6, within seed noise) and lowered `unknown` recall from
/// 88.7% to 80.7%, so the owner chose to keep them off (2026-11-30). `--ngram-buckets 4096`
/// turns them on for experiments.
const NGRAM_BUCKETS: usize = 0;
/// Where the seq2seq transformer is saved by default, and its dropout (add-seq2seq-transformer).
const SEQ2SEQ_DIR: &str = "data/models/seq2seq";
const SEQ2SEQ_DROPOUT: f64 = 0.2;

/// Why the program stopped: a usage mistake (exit 2) or a runtime failure (exit 1).
enum Failure {
    Usage(String),
    Run(String),
}

struct Options {
    data: PathBuf,
    model: PathBuf,
    epochs: usize,
    word_dropout: f64,
    ngram_buckets: usize,
    seed: u64,
    threshold: f32,
    set: String,
    show_test: bool,
    q8: bool,
    /// --out / --model was given (otherwise the seq2seq commands use their own directory).
    model_set: bool,
    lr: f64,
    dropout: f64,
    words: Vec<String>,
}

fn parse_options(args: &[String], allowed: &[&str]) -> Result<Options, Failure> {
    let mut o = Options {
        data: PathBuf::from("data/commands"),
        model: PathBuf::from("data/models/intent"),
        epochs: TrainConfig::default().epochs,
        word_dropout: TrainConfig::default().word_dropout,
        ngram_buckets: NGRAM_BUCKETS,
        seed: TrainConfig::default().seed,
        threshold: DEFAULT_THRESHOLD,
        set: "test".to_string(),
        show_test: false,
        q8: false,
        model_set: false,
        lr: Seq2SeqTrainConfig::default().learning_rate,
        dropout: SEQ2SEQ_DROPOUT,
        words: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if !arg.starts_with("--") {
            o.words.push(arg.clone());
            continue;
        }
        if !allowed.contains(&arg.as_str()) {
            return Err(Failure::Usage(format!("unknown option '{arg}'")));
        }
        if arg == "--show-test" {
            o.show_test = true;
            continue;
        }
        if arg == "--q8" {
            o.q8 = true;
            continue;
        }
        let value = iter
            .next()
            .ok_or_else(|| Failure::Usage(format!("{arg} needs a value")))?;
        let bad = || Failure::Usage(format!("{arg}: invalid value '{value}'"));
        match arg.as_str() {
            "--data" => o.data = PathBuf::from(value),
            "--out" | "--model" => {
                o.model = PathBuf::from(value);
                o.model_set = true;
            }
            "--lr" => {
                o.lr = value
                    .parse()
                    .ok()
                    .filter(|&r: &f64| r > 0.0)
                    .ok_or_else(bad)?
            }
            "--dropout" => {
                o.dropout = value
                    .parse()
                    .ok()
                    .filter(|p: &f64| (0.0..1.0).contains(p))
                    .ok_or_else(bad)?
            }
            "--epochs" => o.epochs = value.parse().ok().filter(|&n| n > 0).ok_or_else(bad)?,
            "--word-dropout" => {
                o.word_dropout = value
                    .parse()
                    .ok()
                    .filter(|p: &f64| (0.0..1.0).contains(p))
                    .ok_or_else(bad)?
            }
            "--seed" => o.seed = value.parse().map_err(|_| bad())?,
            "--ngram-buckets" => o.ngram_buckets = value.parse().map_err(|_| bad())?,
            "--set" if ["test", "dev", "human"].contains(&value.as_str()) => o.set = value.clone(),
            "--set" => return Err(bad()),
            _ => {
                o.threshold = value
                    .parse()
                    .ok()
                    .filter(|p: &f32| (0.0..=1.0).contains(p))
                    .ok_or_else(bad)?
            }
        }
    }
    Ok(o)
}

fn predict_all(predictor: &Predictor, examples: &[Example]) -> Vec<Prediction> {
    // Threshold 0: always fill in a command, so command accuracy measures the model itself.
    examples
        .iter()
        .map(|e| predictor.predict(&e.text, 0.0))
        .collect()
}

fn report(predictor: &Predictor, examples: &[Example]) -> Report {
    evaluate(examples, &predict_all(predictor, examples))
}

fn train(o: &Options) -> Result<(), Failure> {
    let start = Instant::now();
    let commands = data::load(&o.data).map_err(Failure::Run)?;
    let (fit, val) = data::split_validation(&commands.train, VALIDATION_FRACTION, o.seed);

    // Labels: intents in intents.json order; tags for every slot any template uses.
    let mut slot_names = BTreeSet::new();
    for info in &commands.intents {
        if let Some(command) = &info.command {
            let template = Template::parse(command).map_err(Failure::Run)?;
            slot_names.extend(template.slots().into_iter().map(|(n, _)| n.to_string()));
        }
    }
    let labels = Labels::new(
        commands.intents.iter().map(|i| i.name.clone()).collect(),
        slot_names,
    );
    let vocab = Vocab::build(&fit, MIN_WORD_COUNT);
    let buckets = o.ngram_buckets;
    let fit_enc = encode(&fit, &vocab, &labels, buckets).map_err(Failure::Run)?;
    let val_enc = encode(&val, &vocab, &labels, buckets).map_err(Failure::Run)?;
    let dev_enc = encode(&commands.dev, &vocab, &labels, buckets).map_err(Failure::Run)?;
    let test_enc = encode(&commands.test, &vocab, &labels, buckets).map_err(Failure::Run)?;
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
        seed: o.seed,
        ..TrainConfig::default()
    };

    println!("=== Training the intent + slot model (Burn, CPU) ===\n");
    println!(
        "Data: {} training, {} validation, {} development, {} test sentences | vocabulary {} | {} intents | {} tags",
        fit.len(),
        val.len(),
        commands.dev.len(),
        commands.test.len(),
        vocab.len(),
        labels.intents.len(),
        labels.tags.len()
    );

    println!("\nBaseline (bag of words → dense), intent only:");
    let baseline = train_bow(
        vocab.len(),
        labels.intents.len(),
        &fit_enc,
        &val_enc,
        &dev_enc,
        &tc,
    );
    let baseline_val = baseline.best.val_intent_accuracy;
    let baseline_dev = baseline.best.dev_intent_accuracy;
    let baseline_test = bow_accuracy(&baseline.model, &test_enc, vocab.len());
    println!(
        "  kept epoch {} | validation intent {:.1}% | development intent {:.1}%",
        baseline.best_epoch,
        100.0 * baseline_val,
        100.0 * baseline_dev
    );

    println!(
        "\nJoint model (embedding {D_EMBED} → BiGRU {D_HIDDEN}×2 → intent + slot heads), seed {}:",
        o.seed
    );
    let joint = train_joint(&config, &fit_enc, &val_enc, &dev_enc, &tc, |log| {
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
        joint.best_epoch
    );

    let meta = Meta {
        config,
        vocab,
        labels,
        intents: commands.intents.clone(),
        training: TrainingSummary {
            seed: o.seed,
            best_epoch: joint.best_epoch,
            validation_intent_accuracy: joint.best.val_intent_accuracy,
            baseline_validation_intent_accuracy: baseline_val,
        },
    };
    store::save(&o.model, &joint.model, &meta).map_err(Failure::Run)?;
    let predictor = Predictor::new(joint.model, meta).map_err(Failure::Run)?;

    let val_report = report(&predictor, &val);
    let dev_report = report(&predictor, &commands.dev);
    println!("\n=== Validation (held out from the generated training data) ===\n{val_report}");
    println!("=== Development (hand-written; guides decisions) ===\n{dev_report}");
    let test_report = o.show_test.then(|| report(&predictor, &commands.test));
    if let Some(r) = &test_report {
        println!("=== Test (hand-written; report only) ===\n{r}");
    }
    let test_cell = |x: f64| match &test_report {
        Some(_) => format!("{:>5.1}%", 100.0 * x),
        None => "    –".to_string(),
    };
    println!("=== Baseline vs joint model (intent accuracy) ===");
    println!("                 validation  development    test");
    println!(
        "  bag of words      {:>5.1}%      {:>5.1}%     {}",
        100.0 * baseline_val,
        100.0 * baseline_dev,
        test_cell(baseline_test)
    );
    println!(
        "  joint model       {:>5.1}%      {:>5.1}%     {}",
        100.0 * val_report.intent_accuracy,
        100.0 * dev_report.intent_accuracy,
        test_cell(test_report.as_ref().map_or(0.0, |r| r.intent_accuracy))
    );
    if test_report.is_none() {
        println!(
            "  (test set not shown; use --show-test or `make intent-eval` for the final report)"
        );
    }
    println!(
        "\nSaved to {}/ in {:.1}s.",
        o.model.display(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn load_predictor(o: &Options) -> Result<Predictor, Failure> {
    if o.q8 {
        Predictor::load_q8(&o.model)
    } else {
        Predictor::load(&o.model)
    }
    .map_err(Failure::Run)
}

/// Stage 4: write the int8 copy of the trained model and compare it with the f32 model.
fn quantize(o: &Options) -> Result<(), Failure> {
    let f32_model = Predictor::load(&o.model).map_err(Failure::Run)?;
    let device = burn::prelude::Device::flex();
    let q8_model = store::quantize(f32_model.model(), &f32_model.meta().config, &device);
    store::save_q8(&o.model, &q8_model).map_err(Failure::Run)?;
    let size = |file: &str| {
        std::fs::metadata(o.model.join(file))
            .map(|m| m.len())
            .unwrap_or(0)
    };
    let (f32_size, q8_size) = (size(store::MODEL_FILE), size(store::MODEL_Q8_FILE));
    println!("=== int8 quantisation (symmetric, one scale per row) ===\n");
    println!(
        "  f32  {:>8} bytes  {}\n  int8 {:>8} bytes  {}  ({:.0}% of f32)",
        f32_size,
        o.model.join(store::MODEL_FILE).display(),
        q8_size,
        o.model.join(store::MODEL_Q8_FILE).display(),
        100.0 * q8_size as f64 / f32_size.max(1) as f64
    );

    let q8 = Predictor::new(q8_model, f32_model.meta().clone()).map_err(Failure::Run)?;
    let commands = data::load(&o.data).map_err(Failure::Run)?;
    println!("\n                        intent    command   slot tags");
    for (label, examples) in [
        ("development", &commands.dev),
        ("test (report)", &commands.test),
    ] {
        for (name, predictor) in [("f32 ", &f32_model), ("int8", &q8)] {
            let r = report(predictor, examples);
            println!(
                "  {label:<13} {name}   {:>5.1}%    {:>5.1}%    {:>5.1}%",
                100.0 * r.intent_accuracy,
                100.0 * r.command_accuracy,
                100.0 * r.slot_accuracy
            );
        }
    }
    Ok(())
}

/// Scores on the person-written test set (dataset/human_test.txt). Report only: this prints
/// totals and never a sentence, so nobody tuning the model learns what is in it
/// (.agents/shared/rules/evaluation.md).
fn eval_human(o: &Options) -> Result<(), Failure> {
    let path = o.data.join("human.jsonl");
    if !path.exists() {
        println!(
            "No human test sentences yet. Write them in dataset/human_test.txt, then run \
             `make commands-data && make intent-train && make intent-eval-human`."
        );
        return Ok(());
    }
    let predictor = load_predictor(o)?;
    let human = data::read_examples(&path).map_err(Failure::Run)?;
    println!(
        "=== Human-written test set ({} requests; report only) ===",
        human.len()
    );

    // Was the model trained before these sentences were added? Then some of them may have been
    // in its training data, and the score is not clean.
    let modified = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let model_time = modified(&o.model.join(store::META_FILE));
    if let (Some(set), Some(model)) = (modified(&path), model_time)
        && set > model
    {
        println!(
            "  warning: the model is older than the human test set; retrain with \
             `make intent-train` for a clean score"
        );
    }
    let lower = |examples: &[Example]| -> std::collections::HashSet<String> {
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
    print!("{}", report(&predictor, &human));
    Ok(())
}

fn eval(o: &Options) -> Result<(), Failure> {
    if o.set == "human" {
        return eval_human(o);
    }
    let predictor = load_predictor(o)?;
    let path = o.data.join(format!("{}.jsonl", o.set));
    let examples = data::read_examples(&path).map_err(Failure::Run)?;
    println!(
        "=== {} set ({}) with the model in {} ===",
        if o.set == "dev" {
            "Development"
        } else {
            "Test"
        },
        path.display(),
        o.model.display()
    );
    print!("{}", report(&predictor, &examples));
    Ok(())
}

fn predict(o: &Options) -> Result<(), Failure> {
    if o.words.is_empty() {
        return Err(Failure::Usage(
            "predict needs a request, e.g. intent predict show my files".into(),
        ));
    }
    let predictor = load_predictor(o)?;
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
    Ok(())
}

fn seq2seq_dir(o: &Options) -> PathBuf {
    if o.model_set {
        o.model.clone()
    } else {
        PathBuf::from(SEQ2SEQ_DIR)
    }
}

/// Train the seq2seq transformer (add-seq2seq-transformer).
fn train_seq2seq(o: &Options) -> Result<(), Failure> {
    let start = Instant::now();
    let commands = data::load(&o.data).map_err(Failure::Run)?;
    let (fit, val) = data::split_validation(&commands.train, VALIDATION_FRACTION, o.seed);
    let templates = seq2seq::templates(&commands.intents).map_err(Failure::Run)?;
    let mut slot_names = BTreeSet::new();
    for template in templates.values() {
        slot_names.extend(template.slots().into_iter().map(|(n, _)| n.to_string()));
    }
    let labels = Labels::new(
        commands.intents.iter().map(|i| i.name.clone()).collect(),
        slot_names,
    );
    let vocab = Vocab::build(&fit, MIN_WORD_COUNT);
    let targets: Vec<Vec<String>> = fit
        .iter()
        .map(|e| seq2seq::target_tokens(e, &templates))
        .collect::<Result<_, _>>()
        .map_err(Failure::Run)?;
    let out_vocab = OutVocab::build(&targets);
    let mut template_intents = std::collections::BTreeMap::new();
    for (e, target) in fit.iter().zip(&targets) {
        if e.intent != intent::predict::UNKNOWN {
            template_intents
                .entry(target.join(" "))
                .or_insert_with(|| e.intent.clone());
        }
    }
    let config = Seq2SeqConfig::tiny(vocab.len(), out_vocab.len(), labels.tags.len(), o.dropout);
    let mut meta = Seq2SeqMeta {
        config: config.clone(),
        vocab,
        out_vocab,
        labels,
        template_intents,
        intents: commands.intents.clone(),
        training: TrainingSummary::default(),
    };
    let encoded =
        seq2seq::encode_examples(&fit, &meta.vocab, &meta.labels, &meta.out_vocab, &templates)
            .map_err(Failure::Run)?;
    let tc = Seq2SeqTrainConfig {
        epochs: o.epochs,
        word_dropout: o.word_dropout,
        learning_rate: o.lr,
        seed: o.seed,
        ..Seq2SeqTrainConfig::default()
    };

    println!("=== Training the seq2seq transformer (Burn, CPU) ===\n");
    println!(
        "Data: {} training, {} validation, {} development sentences | input vocabulary {} | output vocabulary {} | {} templates",
        fit.len(),
        val.len(),
        commands.dev.len(),
        meta.vocab.len(),
        meta.out_vocab.len(),
        meta.template_intents.len()
    );
    println!(
        "Model: d_model {} | {} heads | {}+{} layers | feed-forward {} | dropout {} | lr {} | seed {}",
        config.d_model,
        config.n_heads,
        config.n_layers,
        config.n_layers,
        config.d_ff,
        config.dropout,
        tc.learning_rate,
        o.seed
    );
    let trained = seq2seq::train_seq2seq(&meta, &encoded, &val, &commands.dev, &tc, |log| {
        println!(
            "  epoch {:>3} | loss {:.4} | validation intent {:>5.1}% | development intent {:>5.1}%, command {:>5.1}%",
            log.epoch,
            log.loss,
            100.0 * log.val_intent_accuracy,
            100.0 * log.dev_intent_accuracy,
            100.0 * log.dev_exact
        );
    });
    println!(
        "  kept epoch {} (best development command accuracy)",
        trained.best_epoch
    );
    meta.training = TrainingSummary {
        seed: o.seed,
        best_epoch: trained.best_epoch,
        validation_intent_accuracy: trained.best.val_intent_accuracy,
        baseline_validation_intent_accuracy: 0.0,
    };
    let predictor = Seq2SeqPredictor::new(trained.model, meta);
    println!("\n=== Development (hand-written; guides decisions) ===");
    print!(
        "{}",
        evaluate(&commands.dev, &predictor.predict_examples(&commands.dev))
    );
    if o.show_test {
        println!("\n=== Test (hand-written; report only) ===");
        print!(
            "{}",
            evaluate(&commands.test, &predictor.predict_examples(&commands.test))
        );
    }
    let dir = seq2seq_dir(o);
    predictor.save(&dir).map_err(Failure::Run)?;
    println!(
        "\nSaved to {}/ in {:.1}s.",
        dir.display(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn eval_seq2seq(o: &Options) -> Result<(), Failure> {
    if o.set == "human" {
        return Err(Failure::Usage(
            "eval-seq2seq scores --set dev or --set test".into(),
        ));
    }
    let dir = seq2seq_dir(o);
    let predictor = if o.q8 {
        Seq2SeqPredictor::load_q8(&dir)
    } else {
        Seq2SeqPredictor::load(&dir)
    }
    .map_err(Failure::Run)?;
    let path = o.data.join(format!("{}.jsonl", o.set));
    let examples = data::read_examples(&path).map_err(Failure::Run)?;
    println!(
        "=== {} set ({}) with the transformer in {} ===",
        if o.set == "dev" {
            "Development"
        } else {
            "Test"
        },
        path.display(),
        dir.display()
    );
    print!(
        "{}",
        evaluate(&examples, &predictor.predict_examples(&examples))
    );
    Ok(())
}

/// Write the transformer's int8 copy and compare it with f32 on the development set only (the
/// test set is looked at once, at the end, with `eval-seq2seq --set test`).
fn quantize_seq2seq(o: &Options) -> Result<(), Failure> {
    let dir = seq2seq_dir(o);
    let f32_model = Seq2SeqPredictor::load(&dir).map_err(Failure::Run)?;
    let q8 = f32_model.quantized();
    q8.save_q8(&dir).map_err(Failure::Run)?;
    let size = |file: &str| {
        std::fs::metadata(dir.join(file))
            .map(|m| m.len())
            .unwrap_or(0)
    };
    let (f32_size, q8_size) = (size(seq2seq::MODEL_FILE), size(seq2seq::MODEL_Q8_FILE));
    println!("=== int8 quantisation of the transformer (one scale per tensor) ===\n");
    println!(
        "  f32  {f32_size:>8} bytes\n  int8 {q8_size:>8} bytes  ({:.0}% of f32)",
        100.0 * q8_size as f64 / f32_size.max(1) as f64
    );
    let dev = data::read_examples(&o.data.join("dev.jsonl")).map_err(Failure::Run)?;
    println!("\n                     intent    command   slot tags");
    for (name, predictor) in [("f32 ", &f32_model), ("int8", &q8)] {
        let r = evaluate(&dev, &predictor.predict_examples(&dev));
        println!(
            "  development {name}   {:>5.1}%    {:>5.1}%    {:>5.1}%",
            100.0 * r.intent_accuracy,
            100.0 * r.command_accuracy,
            100.0 * r.slot_accuracy
        );
    }
    Ok(())
}

fn predict_seq2seq(o: &Options) -> Result<(), Failure> {
    if o.words.is_empty() {
        return Err(Failure::Usage(
            "predict-seq2seq needs a request, e.g. intent predict-seq2seq show my files".into(),
        ));
    }
    let predictor = Seq2SeqPredictor::load(&seq2seq_dir(o)).map_err(Failure::Run)?;
    let text = o.words.join(" ");
    let (written, p) = predictor.predict_with_template(&text, o.threshold);
    println!("request:     {text}");
    println!("wrote:       {written}");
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
    Ok(())
}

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
    let rest = &args[1..];
    if let Some(result) = gpt_cli::run(&args[0], rest) {
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(gpt_cli::GptFailure::Usage(message)) => {
                eprintln!("error: {message}\n\n{}", usage());
                ExitCode::from(2)
            }
            Err(gpt_cli::GptFailure::Run(message)) => {
                eprintln!("error: {message}");
                ExitCode::FAILURE
            }
        };
    }
    let result = match args[0].as_str() {
        "train" => parse_options(
            rest,
            &[
                "--data",
                "--out",
                "--epochs",
                "--seed",
                "--word-dropout",
                "--ngram-buckets",
                "--show-test",
            ],
        )
        .and_then(|o| {
            if o.words.is_empty() {
                train(&o)
            } else {
                Err(Failure::Usage(format!(
                    "unexpected argument '{}'",
                    o.words[0]
                )))
            }
        }),
        "eval" => {
            parse_options(rest, &["--data", "--model", "--set", "--q8"]).and_then(|o| eval(&o))
        }
        "predict" => {
            parse_options(rest, &["--model", "--threshold", "--q8"]).and_then(|o| predict(&o))
        }
        "quantize" => parse_options(rest, &["--data", "--model"]).and_then(|o| quantize(&o)),
        "train-seq2seq" => parse_options(
            rest,
            &[
                "--data",
                "--out",
                "--epochs",
                "--seed",
                "--word-dropout",
                "--lr",
                "--dropout",
                "--show-test",
            ],
        )
        .and_then(|o| {
            if o.words.is_empty() {
                train_seq2seq(&o)
            } else {
                Err(Failure::Usage(format!(
                    "unexpected argument '{}'",
                    o.words[0]
                )))
            }
        }),
        "eval-seq2seq" => parse_options(rest, &["--data", "--model", "--set", "--q8"])
            .and_then(|o| eval_seq2seq(&o)),
        "quantize-seq2seq" => {
            parse_options(rest, &["--data", "--model"]).and_then(|o| quantize_seq2seq(&o))
        }
        "predict-seq2seq" => {
            parse_options(rest, &["--model", "--threshold"]).and_then(|o| predict_seq2seq(&o))
        }
        other => Err(Failure::Usage(format!("unknown command '{other}'"))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(message)) => {
            eprintln!("error: {message}\n\n{}", usage());
            ExitCode::from(2)
        }
        Err(Failure::Run(message)) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
