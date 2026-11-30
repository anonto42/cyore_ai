# Design

- `Interpreter` already abstracts the brain; add `TransformerInterpreter { predictor:
  Seq2SeqPredictor, threshold }` beside `ModelInterpreter`. Both return `intent::predict::Prediction`.
- `embedded.rs`: second pair of statics (`seq2seq-q8.bpk`, `seq2seq-meta.json`) and
  `embedded_seq2seq()`. `choose` is reused per brain with its own default directory.
- `main.rs`: parse `--brain`; load the chosen predictor; on failure print the existing kind of
  hint (`intent train-seq2seq`).
- Release: `intent train-seq2seq` + `intent quantize-seq2seq` after the joint model's steps.
