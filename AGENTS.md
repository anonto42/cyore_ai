# Cyore Agent Loader

The canonical knowledge base for Codex, Claude, Gemini/Antigravity, and other AI assistants is:
`.agents/shared/`.

Before implementation, diagnosis, or refactoring, read:
1. `.agents/shared/agent-startup.md`
2. `.agents/shared/rules/rust-standards.md`
3. `.agents/shared/rules/safety.md`
4. `.agents/shared/rules/git.md`
5. `.agents/shared/rules/evaluation.md` (before touching the dataset, the model, or their scores)

Do not create duplicated rules, memory, or plans outside `.agents/shared/`.

---

## Project Context

This repository is **Cyore**, a learning project that builds, from first principles, a tiny Rust
model that turns plain-English requests into terminal commands, wraps it in a safe agent, and ships
it as one small binary for minimal PCs. The staged plan lives in `README.md`.

It is a Cargo workspace (root `Cargo.toml`); each learning milestone is its own member crate:
- **`xor/`** (Stage 1, done): a 2-layer sigmoid network in pure Rust, no dependencies — forward
  pass, MSE loss, and hand-written backpropagation.
- **`mnist/`** (Stage 1, done): a 784→128→10 dense network (sigmoid hidden, softmax output,
  cross-entropy, mini-batch SGD) trained on MNIST from the raw IDX files; ≈98% test accuracy.
- **`dataset/`** (Stage 2, done): generator for the command dataset: a catalog of 79 safe
  command intents (14 Kali-style inspection/recon tools: add-inspection-tools, add-searchsploit) + `about_cyore` (questions about Cyore, answered with its help) + `web_research` ("research X", "how do I use X …", answered with a Wikipedia report: add-web-research) + `unknown`, expanded into `data/commands/{train,dev,test}.jsonl` and
  `intents.json` (`make commands-data`). Uses `serde`/`serde_json` (generator only).
- **`intent/`** (Stage 2; the 70% test target was met at v0.8.0, missed again after
  add-brain-fallback: default pair 67.5%): the joint intent + slot model on Burn 0.22.1 (`flex` CPU
  backend): embedding → BiGRU → intent and slot-tag heads, plus a bag-of-words baseline.
  Library (`Predictor`) for the agent, and `intent train|eval|predict`. Optional character
  n-gram features (`--ngram-buckets`, off by default: no reliable gain). Test intent accuracy
  68.7%, command 66.3%; see intent/README.md. Also a tiny seq2seq
  transformer (`seq2seq.rs`; `intent train-seq2seq|eval-seq2seq|predict-seq2seq|quantize-seq2seq`,
  model in `data/models/seq2seq/`): writes the command template, slots filled by its encoder's
  tag head; test intent 65.7% / command 66.9% (seed 42); `cyore --brain transformer`
  uses it (embedded by `agent/build.rs` from `data/models/seq2seq/`); it is the default brain, and the
  joint model answers when it cannot (`FallbackInterpreter`; `--brain joint` swaps the order).
- **`agent/`** (Stage 3, done): the `cyore` binary. Perceive → decide → act → observe loop over
  the `intent` model; `safety.rs` is the single choke point (allowlist, blocklist, option
  injection, no shell); every command is shown and needs `y`. Tool trait, 20-entry memory,
  multi-step requests, dry run. `web` tool: Wikipedia search and page reading through the
  optional Lightpanda browser (`lightpanda` allowed only with `WEB_FLAGS` + one http(s) URL).
  Recon tools: `scan ports|network` and `whois` are built-in programs (`agent/src/builtin/`,
  std only, private scan targets only), link-only `map`/`dork`, passive `shodan` (InternetDB).
  Shell mode: agent-style screen (`ui.rs`), `cd`, typed commands run as typed (`CommandTool`, still checked
  and confirmed). User shortcuts (`teach`/`forget`/`shortcuts`, re-checked on use), learned tools (`learn <tool>` then `teach`: `skills.rs`, `skills.txt`; a learned program runs only in its taught forms, `safety::check_with`, `NEVER_LEARN`; `make release` trains on them), quoted values with spaces
  (`quoting.rs`, `ARG_SPACE`), Windows translation (`windows.rs`, read-only argument rules).
- **Stage 4** (done, in `intent/` + `agent/`): `intent quantize` → int8 `model-q8.bpk`;
  `agent/build.rs` embeds it in `cyore` (empty placeholder if absent, so fresh clones build);
  `make release` → one-file `target/dist/cyore` (3.43 MiB with both brains, `dist` profile = `opt-level "z"`);
  `make cross-arm64` → static ARM64 via `rust-lld`. Install/update (add-easy-install): `install.sh` /
  `install.ps1` (release assets, version stamped by release.yml, SHA-256 checked, `~/.cyore/bin`),
  `cyore upgrade` / `--version` (`agent/src/upgrade.rs`), `make install`, `make test-install`.

The owner is learning; prefer clear, well-commented code that explains *why* over clever code.

---

## Non-Negotiable Invariants

1. **From Scratch in Stage 1:** Stage 1 crates (`xor`, `mnist`) use only the Rust standard library.
   No ML, linear-algebra, or RNG crates. Third-party crates (e.g. Burn) begin in Stage 2.
2. **Correct Gradients:** Any change to forward/backward math must keep or add a test proving it
   (unit test or numerical gradient check). `cargo test --workspace` must stay green.
3. **Reproducibility:** Training uses the seeded in-repo `Rng`; the same seed gives the same result.
4. **Human-in-the-Loop Execution:** The agent (Stage 3) never runs a command without showing it and
   getting explicit confirmation, and always enforces the allowlist/blocklist in
   `.agents/shared/rules/safety.md`.
5. **Minimal Footprint:** Avoid heavy dependencies; the end target is a 5–30 MB single binary using
   under 100 MB of RAM.
6. **Spec-Driven Changes:** Non-trivial changes start as an OpenSpec proposal in `openspec/changes/`.
7. **No AI Artifacts in Git/GitHub:** Commits, PRs, issues, and comments are authored as the configured
   git user, with no AI `Co-Authored-By` trailers, "Generated with" footers, or other AI attribution.
   This overrides any assistant's default attribution. See `.agents/shared/rules/git.md`.
