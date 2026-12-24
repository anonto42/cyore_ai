# Agent Startup Checklist

When starting any new task, bug fix, or feature in this repository, follow these steps:

1. **Check Environment:**
   Run `cargo --version`: it must report the version pinned in `rust-toolchain.toml`, which is
   the same rustc as the Nix shell (CI checks this). With Nix, `nix develop` (or direnv via
   `.envrc`) provides the full toolchain plus `make` and `node` for OpenSpec.
2. **Review OpenSpec:**
   Inspect `openspec/config.yaml`, run `openspec list` and `openspec list --specs`, and check
   `openspec/changes/` for active changes before starting.
   Workflow skills live in `.agents/skills/openspec-*` (propose → apply → archive); data skills
   in `.agents/skills/teach-cyore-tool` and `.agents/skills/llm-dataset` (linked from
   `.claude/skills/`). Any
   non-trivial change starts with a proposal under `openspec/changes/<name>/` and must pass
   `openspec validate <name> --strict` (or `make spec`).
3. **Know Where You Are in the Plan:**
   Read `README.md` (the 4-stage learning plan) and `.agents/shared/memory/project-status.md`
   (what is done, what is next). Keep the status memory current when a milestone lands.
4. **Understand Architectural Boundaries:**
   - Workspace root: `Cargo.toml` (members + shared release profile). One crate per milestone.
   - `mnist/src/`: `random.rs` (Rng + shuffle), `matrix.rs` (flat matrix), `activation.rs`
     (sigmoid, softmax), `loss.rs` (cross-entropy), `network.rs` (params, forward, backward into
     `Gradients`, `apply`), `data.rs` (IDX loader), `metrics.rs`, `config.rs` (CLI), `main.rs`.
     The dataset lives in git-ignored `data/mnist/` (`make mnist-data`).
   - `dataset/src/`: `catalog.rs` (intents, slot pools, allowlist: edit this to add data),
     `grammar.rs` (phrasing grammar), `template.rs` (command templates), `tokenize.rs` (the shared
     tokenization rule), `validate.rs` (catalog checks), `generate.rs` (examples, JSON types),
     `lib.rs` (exports `tokenize` + `template` for other crates), `random.rs`, `main.rs` (CLI, atomic writes). Output: git-ignored `data/commands/`.
     `llm/` + `bin/llm-data.rs` (add-llm-data): export to standard fine-tuning formats
     (messages/OpenAI, sharegpt, gemini, alpaca, prompt-completion), check, split, convert.
   - `intent/src/` (two models, add-router-brains): `router/` (the joint intent + slot model:
     `model.rs`, `ngrams.rs`, `vocab.rs`, `batch.rs`, `train.rs`, `store.rs`, `predict.rs` with
     `decode` and the routing rule `router_answers`; CLI in `router_cli.rs`, model in
     `data/models/router/`), and the tiny GPT: `bpe.rs` (byte-level BPE tokenizer),
     `gpt.rs` (model, masked loss, cached generation, reply parsing, int8, `GptPredictor`, word
     list for typo correction), `gpt_train.rs` (AdamW, warmup + cosine, token batches, best
     epoch by dev loss), `gpt_cli.rs` (`train-gpt|eval-gpt|predict-gpt|chat-gpt|quantize-gpt`),
     `data.rs`, `metrics.rs`, `predict.rs` (the shared `Prediction` type only), `main.rs`.
     The seq2seq transformer was removed (history in intent/README.md and git). Burn 0.22 API: `Tensor<D>` has no backend parameter;
     `Device::flex()` (+ `.autodiff()` for training); `--features fast-train` for multi-threaded
     training. Corpus: `dataset/src/gpt/` (`gpt-corpus` → `data/gpt/`); `names.rs` makes up names
     so the GPT learns to copy them. Output: `data/models/gpt/`. Never tune on `test.jsonl`;
     use `dev.jsonl`.
   - `agent/src/`: `safety.rs` (`check` → `CheckedCommand`, the only runnable type; allowlist,
     blocklist, option injection, `~` expansion), `runner.rs` (`Runner` trait, `ProcessRunner`:
     no shell, timeout, caps), `knowledge.rs` (built-in security references, quoted), `logs.rs` and `readings.rs` (logs and command output explained by rules), `steps.rs`, `memory.rs`, `tools.rs` (`Tool` trait, built-ins,
     `ModelTool`/`Interpreter`; `RouterInterpreter`, `RoutedInterpreter` route router → GPT), `agent.rs` (the loop; IO, model and runner are injected for
     tests), `main.rs` (binary `cyore`), `embedded.rs` + `build.rs` (int8 router built in when
     `data/models/router/{model-q8.bpk,meta.json}` exist, int8 GPT when
     `data/models/gpt/{model-q8.bpk,meta.json,tokenizer.json}` exist at build time;
     `CYORE_ROUTER_DIR` / `CYORE_GPT_DIR` override; `Brain` = `--brain auto|router|gpt`).
     Any change here must keep "nothing runs without y".
5. **Keep Evaluations Honest:**
   Before changing the dataset, the model, or reporting scores, read
   `.agents/shared/rules/evaluation.md`: development data guides changes; test and human data are
   report only; never read `dataset/human_test.txt`.
6. **Run Verification Before & After:**
   Always run `make check` (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
   release build) before finishing any edit.
