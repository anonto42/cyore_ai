// Same seed, same corpus → same tokenizer, same weights, same greedy replies (add-tiny-gpt,
// "Reproducible"). In its own test binary: Burn's weight-initialisation RNG is shared by the
// whole process, so a test running alongside would draw from it between the two runs.

use intent::bpe::Bpe;
use intent::gpt::{GptConfig, GptMeta, GptPredictor, GptTrainingSummary, Sampling};
use intent::gpt_train::{GptStart, GptTrainConfig, encode_rows, train_gpt};

#[test]
fn test_same_seed_same_model() {
    let transcripts: Vec<String> = [
        "<|user|>show files<|cyore|><|cmd|>ls -la<|/cmd|><|end|>",
        "<|user|>disk space<|cyore|><|cmd|>df -h<|/cmd|><|end|>",
        "<|user|>what is grep<|cyore|>grep finds text.<|end|>",
    ]
    .map(String::from)
    .to_vec();
    let refs: Vec<&str> = transcripts.iter().map(String::as_str).collect();
    let tc = GptTrainConfig {
        epochs: 20,
        batch_tokens: 256,
        learning_rate: 1e-2,
        warmup_steps: 5,
        seed: 11,
        ..GptTrainConfig::default()
    };
    let run = || {
        let tokenizer = Bpe::train(&refs, 300);
        let config = GptConfig::tiny(tokenizer.vocab_size());
        let (rows, _) = encode_rows(&tokenizer, &transcripts, config.context).unwrap();
        let trained = train_gpt(
            GptStart::Fresh(&config),
            &tokenizer,
            &rows,
            &rows,
            &tc,
            None,
            |_| {},
        )
        .unwrap();
        let meta = GptMeta {
            config,
            intents: Vec::new(),
            training: GptTrainingSummary::default(),
            words: Vec::new(),
            turns: false,
        };
        let losses: Vec<f64> = trained.log.iter().map(|e| e.dev_loss).collect();
        let predictor = GptPredictor::new(trained.model, meta, tokenizer).unwrap();
        let replies: Vec<String> = ["show files", "disk space", "what is grep", "unseen"]
            .iter()
            .map(|r| {
                predictor
                    .continue_prompt(&format!("<|user|>{r}<|cyore|>"), &Sampling::default())
                    .0
            })
            .collect();
        (predictor.tokenizer().merges.clone(), losses, replies)
    };
    let (merges_a, losses_a, replies_a) = run();
    let (merges_b, losses_b, replies_b) = run();
    assert_eq!(merges_a, merges_b);
    assert_eq!(losses_a, losses_b, "per-epoch dev loss must be identical");
    assert_eq!(replies_a, replies_b);
}
