// Training the tiny GPT (add-tiny-gpt, design.md decisions 2–3).
//
// Each step: take a batch of transcripts of similar length, predict every next token at once
// (the causal mask makes that legal), and nudge the weights against the masked loss gradient
// with AdamW. The learning rate warms up linearly for the first steps (big early updates on
// random weights are unstable), then follows a cosine down to a tenth:
//
//   lr(s) = lr·s/W                                   for s < W
//   lr(s) = lr·(0.1 + 0.9·½(1 + cos(π·(s−W)/(S−W))))   afterwards, S = total steps
//
// After every epoch the model is scored on dev (the same masked loss) and the best epoch is
// kept: dev decides, test is never looked at here.
//
// A long run survives a power cut: after every epoch the best and the latest weights and the
// epoch log are written next to `checkpoint` (each file written whole, then renamed into place),
// and `GptStart::Resume` continues from them with the next epoch. The data order and learning
// rate continue exactly; AdamW's running averages start again from zero (Burn cannot save them
// here), so a resumed run is close to, not equal to, an uninterrupted one, and resuming the
// same files twice gives the same model.

use std::path::{Path, PathBuf};
use std::time::Instant;

use burn::grad_clipping::GradientClippingConfig;
use burn::optim::{AdamWConfig, GradientsParams};
use burn::prelude::*;
use burn::store::{BurnpackStore, ModuleSnapshot};
use serde::{Deserialize, Serialize};

use crate::bpe::{self, Bpe};
use crate::gpt::{Gpt, GptConfig, Row, encode_row};
use crate::random::Rng;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GptTrainConfig {
    pub epochs: usize,
    /// Each batch holds at most this many (padded) tokens.
    pub batch_tokens: usize,
    pub learning_rate: f64,
    pub warmup_steps: usize,
    pub weight_decay: f32,
    /// Gradients longer than this (L2 norm) are scaled down to it.
    pub grad_clip: f32,
    pub seed: u64,
    /// Stop after the epoch that passes this many minutes (0 = no limit).
    pub max_minutes: f64,
    /// Stop after this epoch even if more are planned (0 = no limit). The learning-rate schedule
    /// still spans `epochs`, so a later resume carries on as if never stopped.
    #[serde(default)]
    pub stop_after_epoch: usize,
}

impl Default for GptTrainConfig {
    fn default() -> Self {
        GptTrainConfig {
            epochs: 8,
            batch_tokens: 8192,
            learning_rate: 1e-3,
            warmup_steps: 200,
            weight_decay: 0.1,
            grad_clip: 1.0,
            seed: 42,
            max_minutes: 0.0,
            stop_after_epoch: 0,
        }
    }
}

/// Encode transcripts as rows; rows longer than the context (plus the one extra target) are
/// left out and counted, since cutting one would drop the end of Cyore's reply.
pub fn encode_rows(
    tokenizer: &Bpe,
    transcripts: &[String],
    context: usize,
) -> Result<(Vec<Row>, usize), String> {
    let mut rows = Vec::with_capacity(transcripts.len());
    let mut too_long = 0;
    for t in transcripts {
        let row = encode_row(tokenizer, t)?;
        if row.ids.len() > context + 1 {
            too_long += 1;
        } else if row.ids.len() >= 2 && row.spoken.iter().any(|&s| s) {
            rows.push(row);
        }
    }
    Ok((rows, too_long))
}

/// Group rows of similar length into batches of at most `batch_tokens` padded tokens. Sorting
/// by length first keeps padding (wasted work) small; the order of batches is then shuffled
/// with `rng`, or kept fixed without one.
pub fn token_batches(rows: &[Row], batch_tokens: usize, rng: Option<&mut Rng>) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|&i| rows[i].ids.len());
    let mut batches = Vec::new();
    let mut current: Vec<usize> = Vec::new();
    for i in order {
        let longest = rows[i].ids.len(); // sorted: the newest row is the longest
        if !current.is_empty() && (current.len() + 1) * longest > batch_tokens {
            batches.push(std::mem::take(&mut current));
        }
        current.push(i);
    }
    if !current.is_empty() {
        batches.push(current);
    }
    if let Some(rng) = rng {
        rng.shuffle(&mut batches);
    }
    batches
}

struct Batch {
    inputs: Tensor<2, Int>,
    targets: Tensor<2, Int>,
    weights: Tensor<2>,
    /// How many targets count (Cyore's tokens).
    spoken: usize,
}

fn make_batch(rows: &[Row], indices: &[usize], pad: u32, device: &Device) -> Batch {
    let t = indices
        .iter()
        .map(|&i| rows[i].ids.len())
        .max()
        .unwrap_or(2)
        - 1;
    let b = indices.len();
    let (mut inputs, mut targets, mut weights) = (
        Vec::with_capacity(b * t),
        Vec::with_capacity(b * t),
        Vec::with_capacity(b * t),
    );
    let mut spoken = 0;
    for &i in indices {
        let row = &rows[i];
        let n = row.ids.len() - 1;
        for k in 0..t {
            if k < n {
                inputs.push(row.ids[k] as i64);
                targets.push(row.ids[k + 1] as i64);
                let w = row.spoken[k + 1];
                spoken += w as usize;
                weights.push(if w { 1.0f32 } else { 0.0 });
            } else {
                inputs.push(pad as i64);
                targets.push(pad as i64);
                weights.push(0.0);
            }
        }
    }
    Batch {
        inputs: Tensor::from_data(TensorData::new(inputs, [b, t]), device),
        targets: Tensor::from_data(TensorData::new(targets, [b, t]), device),
        weights: Tensor::from_data(TensorData::new(weights, [b, t]), device),
        spoken,
    }
}

/// The learning rate at `step` of `total` (warmup, then cosine to a tenth).
pub fn learning_rate(tc: &GptTrainConfig, step: usize, total: usize) -> f64 {
    let warmup = tc.warmup_steps.min(total / 10).max(1);
    if step < warmup {
        return tc.learning_rate * (step + 1) as f64 / warmup as f64;
    }
    let progress = (step - warmup) as f64 / (total - warmup).max(1) as f64;
    let cosine = 0.5 * (1.0 + (std::f64::consts::PI * progress.min(1.0)).cos());
    tc.learning_rate * (0.1 + 0.9 * cosine)
}

/// The mean loss per Cyore token over `rows` (the model's dev score; lower is better).
/// exp(loss) is the perplexity: how many tokens the model is "choosing between" on average.
pub fn mean_loss(model: &Gpt, rows: &[Row], pad: u32, batch_tokens: usize) -> f64 {
    let device = Device::flex();
    let (mut total, mut count) = (0.0, 0usize);
    for indices in token_batches(rows, batch_tokens, None) {
        let batch = make_batch(rows, &indices, pad, &device);
        if batch.spoken == 0 {
            continue;
        }
        let loss: f32 = model
            .loss(batch.inputs, batch.targets, batch.weights)
            .into_scalar();
        total += loss as f64 * batch.spoken as f64;
        count += batch.spoken;
    }
    total / count.max(1) as f64
}

/// What happened in one epoch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GptEpochLog {
    pub epoch: usize,
    pub train_loss: f64,
    pub dev_loss: f64,
    pub tokens_per_second: f64,
    pub minutes: f64,
}

/// Progress inside an epoch, reported every `PROGRESS_STEPS` steps.
#[derive(Debug, Clone, PartialEq)]
pub struct GptProgress {
    pub epoch: usize,
    pub step: usize,
    pub steps: usize,
    pub loss: f64,
    pub learning_rate: f64,
    pub tokens_per_second: f64,
}

pub const PROGRESS_STEPS: usize = 50;

/// What training reports while it runs.
#[derive(Debug, Clone, PartialEq)]
pub enum GptEvent {
    /// Every `PROGRESS_STEPS` steps.
    Progress(GptProgress),
    /// After every epoch.
    Epoch(GptEpochLog),
}

pub struct GptTrained {
    /// The weights of the best epoch (lowest dev loss).
    pub model: Gpt,
    pub best: GptEpochLog,
    pub log: Vec<GptEpochLog>,
}

/// The files a run keeps next to its checkpoint (`checkpoint.bpk` holds the best weights).
pub struct CheckpointFiles {
    pub best: PathBuf,
    /// The weights after the last finished epoch.
    pub last: PathBuf,
    /// The epoch log (JSON): which epochs finished and how they scored.
    pub log: PathBuf,
}

impl CheckpointFiles {
    pub fn new(best: &Path) -> Self {
        let sibling = |name: &str| best.with_file_name(name);
        CheckpointFiles {
            best: best.to_path_buf(),
            last: sibling("checkpoint-last.bpk"),
            log: sibling("checkpoint-log.json"),
        }
    }

    /// The epochs that finished, as written after the last one (empty if none did).
    pub fn read_log(&self) -> Result<Vec<GptEpochLog>, String> {
        match std::fs::read_to_string(&self.log) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| format!("{} is damaged: {e}", self.log.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(format!("could not read {}: {e}", self.log.display())),
        }
    }

    pub fn remove(&self) {
        for path in [&self.best, &self.last, &self.log] {
            let _ = std::fs::remove_file(path); // already gone is fine
        }
    }
}

/// Write `path` whole or not at all: write a sibling file, then rename it into place, so a power
/// cut leaves either the old file or the new one, never half of one.
fn replace_file(
    path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let partial = path.with_file_name(format!("partial-{name}"));
    write(&partial)?;
    std::fs::rename(&partial, path).map_err(|e| format!("could not write {}: {e}", path.display()))
}

fn save_weights(model: &Gpt, path: &Path) -> Result<(), String> {
    replace_file(path, |partial| {
        let mut store = BurnpackStore::from_file(partial).overwrite(true);
        model
            .clone()
            .save_into(&mut store)
            .map_err(|e| format!("could not save {}: {e:?}", path.display()))
    })
}

fn load_weights(config: &GptConfig, path: &Path, device: &Device) -> Result<Gpt, String> {
    let mut model = Gpt::new(config, device);
    model
        .load_from(&mut BurnpackStore::from_file(path))
        .map_err(|e| format!("could not load {}: {e:?}", path.display()))?;
    Ok(model)
}

/// Where training starts.
pub enum GptStart<'a> {
    /// Seeded random weights for a GPT of this size: training from scratch.
    Fresh(&'a GptConfig),
    /// Fine-tuning: a GPT of this size starting from the weights saved in this file (an earlier
    /// `model.bpk`). It keeps what it knew and learns what is new in the corpus (for example the
    /// tools its owner taught Cyore) in minutes instead of hours. Its tokenizer must be the one
    /// the weights were trained with.
    From(&'a GptConfig, &'a Path),
    /// Continuing a stopped run of this size from the files next to `checkpoint` (see
    /// `CheckpointFiles`), with the same corpus, tokenizer and training settings.
    Resume(&'a GptConfig),
}

/// Train a GPT on `train` from `start`, keeping the epoch with the lowest loss on `dev`.
/// With a `checkpoint` path, the best weights, the latest weights and the epoch log are written
/// after every epoch (`CheckpointFiles`), so a stopped run can be resumed.
pub fn train_gpt(
    start: GptStart,
    tokenizer: &Bpe,
    train: &[Row],
    dev: &[Row],
    tc: &GptTrainConfig,
    checkpoint: Option<&Path>,
    mut on_event: impl FnMut(&GptEvent),
) -> Result<GptTrained, String> {
    let pad = tokenizer
        .special_id(bpe::PAD)
        .ok_or("tokenizer has no padding token")?;
    let device = Device::flex().autodiff();
    device.seed(tc.seed);
    let files = checkpoint.map(CheckpointFiles::new);
    // What a resumed run already did: its epochs and its best weights so far.
    let mut log: Vec<GptEpochLog> = Vec::new();
    let mut best: Option<(Gpt, GptEpochLog)> = None;
    let mut model = match start {
        GptStart::Fresh(config) => Gpt::new(config, &device),
        GptStart::From(config, weights) => load_weights(config, weights, &device)?,
        GptStart::Resume(config) => {
            let files = files.as_ref().ok_or("resuming needs the checkpoint path")?;
            log = files.read_log()?;
            match log.iter().min_by(|a, b| a.dev_loss.total_cmp(&b.dev_loss)) {
                Some(entry) => {
                    let weights = load_weights(config, &files.best, &Device::flex())?;
                    best = Some((weights, entry.clone()));
                    load_weights(config, &files.last, &device)?
                }
                None => Gpt::new(config, &device), // stopped before its first epoch ended
            }
        }
    };
    let done = log.len();
    if done >= tc.epochs {
        return Err(format!("all {} epochs already finished", tc.epochs));
    }
    let mut optimizer = AdamWConfig::new()
        .with_weight_decay(tc.weight_decay)
        .with_grad_clipping(Some(GradientClippingConfig::Norm(tc.grad_clip)))
        .init();
    let mut rng = Rng::new(tc.seed);
    let steps_per_epoch = token_batches(train, tc.batch_tokens, None).len();
    let total_steps = steps_per_epoch * tc.epochs;
    // A resumed run replays the shuffles of the finished epochs (cheap: no training), so the
    // next epoch sees the same batch order it would have, and the learning rate goes on from
    // the same step.
    for _ in 0..done {
        token_batches(train, tc.batch_tokens, Some(&mut rng));
    }
    let mut step = steps_per_epoch * done;
    let started = Instant::now();
    let minutes_before = log.last().map_or(0.0, |e| e.minutes);

    for epoch in done + 1..=tc.epochs {
        let epoch_start = Instant::now();
        let (mut loss_sum, mut spoken_sum, mut tokens) = (0.0, 0usize, 0usize);
        let (mut window_loss, mut window_spoken) = (0.0, 0usize);
        let batches = token_batches(train, tc.batch_tokens, Some(&mut rng));
        for (i, indices) in batches.iter().enumerate() {
            let batch = make_batch(train, indices, pad, &device);
            if batch.spoken == 0 {
                continue;
            }
            tokens += batch.inputs.dims()[0] * batch.inputs.dims()[1];
            let loss = model.loss(batch.inputs, batch.targets, batch.weights);
            let value = loss.clone().into_scalar::<f32>() as f64;
            loss_sum += value * batch.spoken as f64;
            spoken_sum += batch.spoken;
            window_loss += value * batch.spoken as f64;
            window_spoken += batch.spoken;
            let lr = learning_rate(tc, step, total_steps);
            let grads = GradientsParams::from_grads(loss.backward(), &model);
            model = optimizer.step(lr, model, grads);
            step += 1;
            if (i + 1) % PROGRESS_STEPS == 0 || i + 1 == batches.len() {
                on_event(&GptEvent::Progress(GptProgress {
                    epoch,
                    step: i + 1,
                    steps: batches.len(),
                    loss: window_loss / window_spoken.max(1) as f64,
                    learning_rate: lr,
                    tokens_per_second: tokens as f64 / epoch_start.elapsed().as_secs_f64(),
                }));
                (window_loss, window_spoken) = (0.0, 0);
            }
        }
        let inference = model.valid();
        let entry = GptEpochLog {
            epoch,
            train_loss: loss_sum / spoken_sum.max(1) as f64,
            dev_loss: mean_loss(&inference, dev, pad, tc.batch_tokens),
            tokens_per_second: tokens as f64 / epoch_start.elapsed().as_secs_f64(),
            minutes: minutes_before + started.elapsed().as_secs_f64() / 60.0,
        };
        on_event(&GptEvent::Epoch(entry.clone()));
        log.push(entry.clone());
        let improved = best
            .as_ref()
            .is_none_or(|(_, b)| entry.dev_loss < b.dev_loss);
        // Weights first, the log last: the log only ever names epochs whose weights are saved.
        if let Some(files) = &files {
            if improved {
                save_weights(&inference, &files.best)?;
            }
            save_weights(&inference, &files.last)?;
            let json = serde_json::to_string_pretty(&log).map_err(|e| e.to_string())?;
            replace_file(&files.log, |partial| {
                std::fs::write(partial, json).map_err(|e| e.to_string())
            })?;
        }
        if improved {
            best = Some((inference, entry.clone()));
        }
        if tc.max_minutes > 0.0 && entry.minutes >= tc.max_minutes {
            break;
        }
        if tc.stop_after_epoch == epoch {
            break;
        }
    }
    let (model, best) = best.ok_or("no epoch ran")?;
    Ok(GptTrained { model, best, log })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpt::{GptMeta, GptPredictor, GptTrainingSummary, Sampling};

    /// A run stopped after epoch 2 of 4 (as by a power cut) resumes with epoch 3, keeps the
    /// finished epochs, goes on learning, and resuming the same files twice gives the same run.
    #[test]
    fn test_stopped_run_resumes() {
        let transcripts = [
            "<|user|>disk space<|cyore|><|cmd|>df -h<|/cmd|><|end|>",
            "<|user|>show files<|cyore|><|cmd|>ls -la<|/cmd|><|end|>",
        ]
        .map(String::from)
        .to_vec();
        let refs: Vec<&str> = transcripts.iter().map(String::as_str).collect();
        let tokenizer = Bpe::train(&refs, 300);
        let config = GptConfig {
            d_model: 32,
            d_ff: 64,
            ..GptConfig::tiny(tokenizer.vocab_size())
        };
        let (rows, _) = encode_rows(&tokenizer, &transcripts, config.context).unwrap();
        let tc = GptTrainConfig {
            epochs: 4,
            batch_tokens: 256,
            learning_rate: 1e-2,
            warmup_steps: 2,
            seed: 9,
            ..GptTrainConfig::default()
        };
        let dir = std::env::temp_dir().join(format!("cyore-resume-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let checkpoint = dir.join("checkpoint.bpk");
        let stopped = GptTrainConfig {
            stop_after_epoch: 2,
            ..tc.clone()
        };
        let first = train_gpt(
            GptStart::Fresh(&config),
            &tokenizer,
            &rows,
            &rows,
            &stopped,
            Some(&checkpoint),
            |_| {},
        )
        .unwrap();
        assert_eq!(first.log.len(), 2);
        // Epochs and losses survive the JSON round trip (timings may lose a last digit).
        let losses = |log: &[GptEpochLog]| {
            log.iter()
                .map(|e| (e.epoch, e.dev_loss))
                .collect::<Vec<_>>()
        };
        let files = CheckpointFiles::new(&checkpoint);
        assert_eq!(losses(&files.read_log().unwrap()), losses(&first.log));
        // No half-written file is left behind.
        assert!(std::fs::read_dir(&dir).unwrap().all(|e| {
            !e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("partial-")
        }));

        // Copy the stopped run, so it can be resumed twice.
        let copy = std::env::temp_dir().join(format!("cyore-resume-copy-{}", std::process::id()));
        std::fs::create_dir_all(&copy).unwrap();
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            std::fs::copy(&path, copy.join(path.file_name().unwrap())).unwrap();
        }
        let resume = |checkpoint: &Path| {
            let mut epochs = Vec::new();
            let run = train_gpt(
                GptStart::Resume(&config),
                &tokenizer,
                &rows,
                &rows,
                &tc,
                Some(checkpoint),
                |event| {
                    if let GptEvent::Epoch(e) = event {
                        epochs.push(e.epoch);
                    }
                },
            )
            .unwrap();
            (run, epochs)
        };
        let (resumed, epochs) = resume(&checkpoint);
        assert_eq!(epochs, [3, 4], "only the missing epochs run");
        assert_eq!(resumed.log.len(), 4);
        assert_eq!(losses(&resumed.log[..2]), losses(&first.log));
        assert!(
            resumed.best.dev_loss <= first.best.dev_loss,
            "{:?}",
            resumed.log
        );

        let (again, _) = resume(&copy.join("checkpoint.bpk"));
        assert_eq!(losses(&again.log), losses(&resumed.log));

        // A finished run has nothing left to do.
        assert!(
            train_gpt(
                GptStart::Resume(&config),
                &tokenizer,
                &rows,
                &rows,
                &tc,
                Some(&checkpoint),
                |_| {},
            )
            .is_err()
        );
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&copy);
    }

    #[test]
    fn test_learning_rate_schedule() {
        let tc = GptTrainConfig {
            learning_rate: 1.0,
            warmup_steps: 10,
            ..GptTrainConfig::default()
        };
        assert!((learning_rate(&tc, 0, 1000) - 0.1).abs() < 1e-9);
        assert!((learning_rate(&tc, 9, 1000) - 1.0).abs() < 1e-9);
        assert!((learning_rate(&tc, 10, 1000) - 1.0).abs() < 1e-9);
        assert!((learning_rate(&tc, 1000, 1000) - 0.1).abs() < 1e-9);
        // Monotone after the warmup.
        let lrs: Vec<f64> = (10..1000).map(|s| learning_rate(&tc, s, 1000)).collect();
        assert!(lrs.windows(2).all(|w| w[1] <= w[0] + 1e-12));
    }

    #[test]
    fn test_token_batches() {
        let row = |n: usize| Row {
            ids: vec![1; n],
            spoken: vec![true; n],
        };
        let rows: Vec<Row> = [3, 10, 4, 10, 2].into_iter().map(row).collect();
        let batches = token_batches(&rows, 20, None);
        // Every row once; no batch over budget (rows × longest).
        let mut all: Vec<usize> = batches.iter().flatten().copied().collect();
        all.sort();
        assert_eq!(all, [0, 1, 2, 3, 4]);
        for b in &batches {
            let longest = b.iter().map(|&i| rows[i].ids.len()).max().unwrap();
            assert!(b.len() * longest <= 20 || b.len() == 1, "{b:?}");
        }
        // Seeded shuffles repeat.
        assert_eq!(
            token_batches(&rows, 20, Some(&mut Rng::new(3))),
            token_batches(&rows, 20, Some(&mut Rng::new(3)))
        );
    }

    #[test]
    fn test_padding_is_not_a_target() {
        let rows = vec![
            Row {
                ids: vec![1, 2, 3],
                spoken: vec![false, true, true],
            },
            Row {
                ids: vec![4, 5],
                spoken: vec![false, true],
            },
        ];
        let b = make_batch(&rows, &[0, 1], 0, &Device::flex());
        assert_eq!(b.inputs.dims(), [2, 2]);
        assert_eq!(b.spoken, 3);
        let w: Vec<f32> = b.weights.into_data().iter::<f32>().collect();
        assert_eq!(w, [1.0, 1.0, 1.0, 0.0]);
    }

    /// A tiny GPT learns a handful of transcripts by heart, and greedy decoding repeats them.
    #[test]
    fn test_overfits_and_is_reproducible() {
        let transcripts: Vec<String> = [
            "<|user|>show files<|cyore|><|cmd|>ls -la<|/cmd|><|end|>",
            "<|user|>disk space<|cyore|><|cmd|>df -h<|/cmd|><|end|>",
            "<|user|>what is grep<|cyore|>grep finds text.<|end|>",
        ]
        .map(String::from)
        .to_vec();
        let refs: Vec<&str> = transcripts.iter().map(String::as_str).collect();
        let tokenizer = Bpe::train(&refs, 300);
        let config = GptConfig {
            d_model: 32,
            d_ff: 64,
            ..GptConfig::tiny(tokenizer.vocab_size())
        };
        let (rows, too_long) = encode_rows(&tokenizer, &transcripts, config.context).unwrap();
        assert_eq!((rows.len(), too_long), (3, 0));
        let tc = GptTrainConfig {
            epochs: 150,
            batch_tokens: 256,
            learning_rate: 1e-2,
            warmup_steps: 5,
            weight_decay: 0.0,
            seed: 5,
            ..GptTrainConfig::default()
        };
        let run = || {
            train_gpt(
                GptStart::Fresh(&config),
                &tokenizer,
                &rows,
                &rows,
                &tc,
                None,
                |_| {},
            )
            .unwrap()
        };
        let trained = run();
        assert!(trained.best.dev_loss < 0.1, "{:?}", trained.best);
        // Same seed, same model: tests/gpt_reproducible.rs (Burn's weight-init RNG is shared by
        // the whole process, so it cannot be checked while other tests run).

        let meta = GptMeta {
            config: config.clone(),
            intents: Vec::new(),
            training: GptTrainingSummary::default(),
            words: Vec::new(),
            turns: false,
        };
        let predictor = GptPredictor::new(trained.model, meta, tokenizer.clone()).unwrap();
        let (reply, confidence) = predictor.reply("disk space", &Sampling::default());
        assert_eq!(reply.commands, ["df -h"]);
        assert!(confidence > 0.5, "{confidence}");
        let (reply, _) = predictor.reply("what is grep", &Sampling::default());
        assert_eq!(reply.text, "grep finds text.");
        // Streaming: the words arrive as they are written, each step a longer prefix of the
        // finished answer; returning false stops generation early.
        let mut seen: Vec<String> = Vec::new();
        let (_, streamed, _) =
            predictor.reply_streaming("what is grep", &Sampling::default(), &mut |r| {
                seen.push(r.text.clone());
                true
            });
        assert_eq!(streamed.text, "grep finds text.");
        assert!(seen.len() > 1, "{seen:?}");
        assert!(
            seen.iter()
                .all(|t| "grep finds text.".starts_with(t.as_str()))
        );
        let mut calls = 0;
        let (_, stopped, _) =
            predictor.reply_streaming("what is grep", &Sampling::default(), &mut |_| {
                calls += 1;
                calls < 2
            });
        assert!(!stopped.finished, "stopped before <|end|>: {stopped:?}");

        // Save, load, and int8 round trips.
        let dir = std::env::temp_dir().join(format!("cyore-gpt-{}", std::process::id()));
        predictor.save(&dir).unwrap();
        let loaded = GptPredictor::load(&dir).unwrap();
        assert_eq!(
            loaded.reply("disk space", &Sampling::default()).0.commands,
            ["df -h"]
        );
        predictor.quantized().save_q8(&dir).unwrap();
        let q8 = GptPredictor::load_q8(&dir).unwrap();
        assert_eq!(
            q8.reply("show files", &Sampling::default()).0.commands,
            ["ls -la"]
        );

        // Fine-tuning from the saved weights: a newly taught request is learned in a few
        // epochs, and what the model knew stays (the old transcripts are trained on again).
        let mut more = transcripts.clone();
        more.push("<|user|>folder tree<|cyore|><|cmd|>tree<|/cmd|><|end|>".to_string());
        let (rows, _) = encode_rows(&tokenizer, &more, config.context).unwrap();
        let fine = GptTrainConfig {
            epochs: 60,
            learning_rate: 3e-3,
            ..tc.clone()
        };
        let weights = dir.join(crate::gpt::MODEL_FILE);
        let tuned = train_gpt(
            GptStart::From(&config, &weights),
            &tokenizer,
            &rows,
            &rows,
            &fine,
            None,
            |_| {},
        )
        .unwrap();
        // It starts where the saved model was: low loss from the first epoch on.
        assert!(tuned.log[0].dev_loss < 2.0, "{:?}", tuned.log[0]);
        let meta = predictor.meta().clone();
        let tuned = GptPredictor::new(tuned.model, meta, tokenizer).unwrap();
        assert_eq!(
            tuned.reply("folder tree", &Sampling::default()).0.commands,
            ["tree"]
        );
        assert_eq!(
            tuned.reply("disk space", &Sampling::default()).0.commands,
            ["df -h"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
