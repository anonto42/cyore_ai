// The training loop: forward pass, loss, backward pass (Burn's autodiff), Adam step.
// After each epoch the model is scored on the validation split (held out from the generated
// training data) and on the hand-written development set. The epoch kept is the one with the
// best development exact match, and training stops once that stops improving (design.md,
// decisions 6 and 13).
//
// Why development, not validation: validation comes from the same grammar as training and
// scores ~99% on every epoch, so it cannot tell epochs apart. Why exact match (intent AND every
// slot tag right): that is what yields a correct command; intent accuracy alone peaks long
// before the slot tagger has learned anything.

use burn::nn::loss::{CrossEntropyLoss, CrossEntropyLossConfig};
use burn::optim::{AdamConfig, GradientsParams};
use burn::prelude::*;

use super::batch::{Augment, Encoded, batches, make_batch};
use super::model::{JointModel, ModelConfig};
use crate::random::Rng;

#[derive(Debug, Clone, PartialEq)]
pub struct TrainConfig {
    pub epochs: usize,
    pub batch_size: usize,
    pub learning_rate: f64,
    pub word_dropout: f64,
    /// Chance a slot value is shown as a random known word in training (batch.rs, `Augment`).
    pub slot_swap: f64,
    /// Stop after this many epochs without a better validation accuracy.
    pub patience: usize,
    pub seed: u64,
}

impl Default for TrainConfig {
    fn default() -> Self {
        TrainConfig {
            epochs: 40,
            batch_size: 32,
            learning_rate: 2e-3,
            // 0.1 chosen on the development set (improve-phrasing-coverage); was 0.05.
            word_dropout: 0.1,
            // Chosen on the development set (improve-router-slot-copying, 2026-12-16): mean
            // command accuracy over seeds 1, 2, 3, 42 was 90.1 / 91.9 / 92.3 / 92.6 / 91.7 / 91.3%
            // for 0 / 0.1 / 0.2 / 0.3 / 0.4 / 0.5.
            slot_swap: 0.3,
            patience: 8,
            // The shipped router's seed (add-imported-phrasings, 2026-12-23): with the imported
            // phrasings, seeds 1 and 2 pass all 415 scenarios and seed 42 fails two borderline
            // ones ("who created you", a three-file split); 2 has the best dev scores of the three
            // (intent 93.8%, command 92.0%). Compare data changes over seeds 1, 2, 42 as before.
            seed: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EpochLog {
    pub epoch: usize,
    /// Mean training loss per example over the epoch.
    pub loss: f64,
    pub val_intent_accuracy: f64,
    pub dev_intent_accuracy: f64,
    /// Development sentences with the intent and all slot tags right: the selection score.
    pub dev_exact: f64,
}

pub struct Trained<M> {
    /// The best epoch's model, already switched to inference mode (no autodiff).
    pub model: M,
    pub best_epoch: usize,
    pub best: EpochLog,
    pub log: Vec<EpochLog>,
}

/// The device training runs on: Burn's pure-Rust CPU backend with gradients enabled.
fn training_device(seed: u64) -> Device {
    let device = Device::flex().autodiff();
    // Seeds Burn's own randomness (weight initialisation).
    device.seed(seed);
    device
}

/// (intent accuracy, exact-match accuracy) of the joint model on `data`.
pub fn joint_accuracy(model: &JointModel, data: &[Encoded], batch_size: usize) -> (f64, f64) {
    let device = Device::flex();
    let (mut intent_right, mut exact_right) = (0, 0);
    for indices in batches(data, batch_size, None) {
        let batch = make_batch(data, &indices, &device, None);
        let (intent_logits, slot_logits) = model.forward(batch.ids, batch.grams);
        let intents: Vec<i64> = intent_logits.argmax(1).into_data().iter::<i64>().collect();
        let tags: Vec<i64> = slot_logits.argmax(2).into_data().iter::<i64>().collect();
        let len = data[indices[0]].ids.len();
        for (row, &i) in indices.iter().enumerate() {
            let e = &data[i];
            let intent_ok = intents[row] == e.intent as i64;
            let tags_ok = e
                .tags
                .iter()
                .zip(&tags[row * len..(row + 1) * len])
                .all(|(&gold, &pred)| gold as i64 == pred);
            intent_right += intent_ok as usize;
            exact_right += (intent_ok && tags_ok) as usize;
        }
    }
    let n = data.len().max(1) as f64;
    (intent_right as f64 / n, exact_right as f64 / n)
}

/// Keep the best model so far; returns true when training should stop early.
pub(crate) fn track_best<M: Module>(
    best: &mut Option<Trained<M>>,
    model: &M,
    log: EpochLog,
    patience: usize,
) -> bool {
    // Ties go to the later epoch: same score, more training.
    let improved = best
        .as_ref()
        .is_none_or(|b| log.dev_exact >= b.best.dev_exact);
    let epoch = log.epoch;
    match best {
        Some(b) if !improved => {
            b.log.push(log);
            epoch - b.best_epoch >= patience
        }
        _ => {
            let mut history = best.take().map(|b| b.log).unwrap_or_default();
            history.push(log.clone());
            *best = Some(Trained {
                model: model.valid(),
                best_epoch: epoch,
                best: log,
                log: history,
            });
            false
        }
    }
}

pub fn train_joint(
    config: &ModelConfig,
    train: &[Encoded],
    val: &[Encoded],
    dev: &[Encoded],
    tc: &TrainConfig,
    mut on_epoch: impl FnMut(&EpochLog),
) -> Trained<JointModel> {
    let device = training_device(tc.seed);
    let mut model = JointModel::new(config, &device);
    let mut optimizer = AdamConfig::new().init();
    let loss_fn: CrossEntropyLoss = CrossEntropyLossConfig::new().init(&device);
    let mut rng = Rng::new(tc.seed);
    let mut best = None;

    for epoch in 1..=tc.epochs {
        let mut total_loss = 0.0;
        for indices in batches(train, tc.batch_size, Some(&mut rng)) {
            let augment = Augment {
                word_dropout: tc.word_dropout,
                slot_swap: tc.slot_swap,
                vocab_len: config.vocab_size,
                rng: &mut rng,
            };
            let batch = make_batch(train, &indices, &device, Some(augment));
            let (intent_logits, slot_logits) = model.forward(batch.ids, batch.grams);
            let [b, n, n_tags] = slot_logits.dims();
            // L = CE(intent) + mean over words of CE(tag): one sentence loss, one per word.
            let loss = loss_fn.forward(intent_logits, batch.intents)
                + loss_fn.forward(slot_logits.reshape([b * n, n_tags]), batch.tags);
            total_loss += loss.clone().into_scalar::<f32>() as f64 * b as f64;

            let grads = GradientsParams::from_grads(loss.backward(), &model);
            model = optimizer.step(tc.learning_rate, model, grads);
        }
        let inference = model.valid();
        let (val_intent_accuracy, _) = joint_accuracy(&inference, val, tc.batch_size);
        let (dev_intent_accuracy, dev_exact) = joint_accuracy(&inference, dev, tc.batch_size);
        let log = EpochLog {
            epoch,
            loss: total_loss / train.len().max(1) as f64,
            val_intent_accuracy,
            dev_intent_accuracy,
            dev_exact,
        };
        on_epoch(&log);
        if track_best(&mut best, &model, log, tc.patience) {
            break;
        }
    }
    best.expect("at least one epoch runs")
}
