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
- **`mnist/`** (Stage 1, done): a 784→128→10 dense network (sigmoid hidden, softmax output,
  cross-entropy, mini-batch SGD) trained on MNIST from the raw IDX files; ≈98% test accuracy.
- **`dataset/`** (Stage 2, done): generator for the command dataset: a catalog of 82 safe
  command intents (14 Kali-style inspection/recon tools: add-inspection-tools, add-searchsploit) + `about_cyore` (questions about Cyore, answered with its help) + `web_research` ("research X", "how do I use X …", answered with a Wikipedia report: add-web-research) + `unknown`, expanded into `data/commands/{train,dev,test}.jsonl` and
  `intents.json` (`make commands-data`). Uses `serde`/`serde_json` (generator only).
  `llm-data` (`make llm-data`, add-llm-data): Cyore's data in standard fine-tuning formats
  (OpenAI/ChatML messages, ShareGPT, Gemini, Alpaca, prompt-completion) plus check/split/convert
  for any JSONL; skills `teach-cyore-tool` and `llm-dataset` in `.agents/skills/`.
- **`intent/`** (Stage 2): Cyore's own models on Burn 0.22.1 (`flex` CPU backend). The **router**
  (`router/`: joint BiGRU intent + slot model; `intent train-router|eval-router|predict-router|quantize-router`,
  model in `data/models/router/`, ~1 min training) reads every request first and fills the
  template itself when confident. The **tiny GPT** (`bpe.rs`, `gpt.rs`, `gpt_train.rs`,
  `intent *-gpt`) is a learning milestone: since add-pretrained-brain `cyore` no longer uses it.
- **`agent/`** (Stage 3, done): the `cyore` binary. Perceive → decide → act → observe loop over
  the brains (`brain.rs` `Routed`: router, then Qwen3.5-0.8B when the router is unsure; `qwen/`: llama.cpp child process, nearest catalog examples + a grammar, `cyore model install|status|remove`); `safety.rs` is the single choke point (allowlist, blocklist, option
  injection, no shell); every command is shown and needs `y`. Tool trait, 20-entry memory,
  multi-step requests, dry run. `web` tool: Wikipedia search and page reading through the
  optional Lightpanda browser (`lightpanda` allowed only with `WEB_FLAGS` + one http(s) URL).
  Recon tools: `scan ports|network` and `whois` are built-in programs (`agent/src/builtin/`,
  std only, private scan targets only), link-only `map`/`dork`, passive `shodan` (InternetDB).
  Shell mode: agent-style screen (`ui.rs`), `cd`, typed commands run as typed (`CommandTool`, still checked
  and confirmed). User shortcuts (`teach`/`forget`/`shortcuts`, re-checked on use), learned tools (`learn <tool>` then `teach`: `skills.rs`, `skills.txt`; or its commands read from its manual, `man -P cat <tool>` + `manual.rs`, saved after one `y`: add-self-learning; `device.rs`: what every installed program is for (`man -s 1,8 -k .` → `device.txt`), offers to learn a named tool, `SkillStore::closest` for own words, research kept in notes: add-device-knowledge; a learned program runs only in its learned forms, `safety::check_with`, `NEVER_LEARN`; what was read about a tool and its options: `cards.rs`, `tools.json`: add-tool-cards; options with a value only from the hand-checked list in `reviewed.rs`: add-option-values; `make release` trains on them), quoted values with spaces
  (`quoting.rs`, `ARG_SPACE`), Windows translation (`windows.rs`, read-only argument rules).
- **Stage 4** (done, in `intent/` + `agent/`): `intent quantize-router` → int8 `model-q8.bpk`;
  `agent/build.rs` embeds it in `cyore` (empty placeholder if absent, so fresh clones build);
  `make release` → one-file `target/dist/cyore` (`dist` profile = `opt-level "z"`);
  `make cross-arm64` → static ARM64 via `rust-lld`. Install/update (add-easy-install): `install.sh` /
  `install.ps1` (release assets, version stamped by release.yml, SHA-256 checked, `~/.cyore/bin`),
  `cyore upgrade` / `--version` (`agent/src/upgrade.rs`), `make install`, `make test-install`.

The owner is learning; prefer clear, well-commented code that explains *why* over clever code.

---

## Non-Negotiable Invariants

1. **From Scratch in Stage 1:** Stage 1 crates (`mnist`) use only the Rust standard library.
   No ML, linear-algebra, or RNG crates. Third-party crates (e.g. Burn) begin in Stage 2.
2. **Correct Gradients:** Any change to forward/backward math must keep or add a test proving it
   (unit test or numerical gradient check). `cargo test --workspace` must stay green.
3. **Reproducibility:** Training uses the seeded in-repo `Rng`; the same seed gives the same result.
4. **Human-in-the-Loop Execution:** The agent (Stage 3) never runs a command without showing it and
   getting explicit confirmation (`y`). As of v0.23.0, the allowlist, blocklist, per-program
   argument rules, shell-syntax tripwire, option-injection check, and `CheckedCommand` type-state
   wrapper are removed (see `.agents/shared/rules/safety.md`). Commands still execute via
   `std::process::Command` with explicit argv (no shell).
5. **Minimal Footprint:** Avoid heavy dependencies; `cyore` itself is a 5–30 MB single binary using
   under 100 MB of RAM, and must work without the language model. The optional model may use up to
   800 MB, only while it answers: it is stopped after two idle minutes.
6. **Spec-Driven Changes:** Non-trivial changes start as an OpenSpec proposal in `openspec/changes/`.
7. **No AI Artifacts in Git/GitHub:** Commits, PRs, issues, and comments are authored as the configured
   git user, with no AI `Co-Authored-By` trailers, "Generated with" footers, or other AI attribution.
   This overrides any assistant's default attribution. See `.agents/shared/rules/git.md`.
