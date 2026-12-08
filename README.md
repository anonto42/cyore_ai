<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/crest-reversed.svg">
    <img src="assets/logo/crest-primary.svg" alt="Cyore Crest Logo" width="160">
  </picture>
</p>

<h1 align="center">Cyore</h1>

<p align="center">
  <strong>A Tiny, From-Scratch Rust Model That Turns Plain English Into Terminal Commands</strong><br>
  Built From First Principles &bull; Hand-Written Backpropagation &bull; Human-in-the-Loop Agent &bull; One Tiny Binary &bull; Runs on Minimal PCs
</p>

<p align="center">
  <a href="https://github.com/anonto42/cyore_ai/actions/workflows/ci.yml"><img src="https://github.com/anonto42/cyore_ai/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Rust-2024_Edition-orange?logo=rust" alt="Rust 2024">
  <img src="https://img.shields.io/badge/License-Apache_2.0-blue.svg" alt="License: Apache 2.0">
  <img src="https://img.shields.io/badge/Stage_1-std_only,_zero_deps-success" alt="Stage 1: std only">
  <img src="https://img.shields.io/badge/ML_Framework-Burn_(Stage_2)-red" alt="Burn in Stage 2">
  <img src="https://img.shields.io/badge/Workspace-One_Crate_per_Milestone-informational" alt="Cargo workspace">
  <img src="https://img.shields.io/badge/Specs-OpenSpec-blueviolet" alt="OpenSpec">
  <img src="https://img.shields.io/badge/Dev_Shell-Nix_Flake-5277C3?logo=nixos&logoColor=white" alt="Nix flake">
  <img src="https://img.shields.io/badge/Image-FROM_scratch_(musl)-2496ED?logo=docker&logoColor=white" alt="Docker scratch image">
  <img src="https://img.shields.io/badge/Execution-Confirm_Before_Run-success" alt="Confirm before run">
  <img src="https://img.shields.io/badge/Target-5--30_MB_binary,_<100_MB_RAM-blue" alt="Footprint target">
</p>

---

## Overview

**Cyore** is a learning project that builds, from first principles, a tiny model in **Rust** that turns plain-English requests into terminal commands, wraps it in a **safe agent**, and ships everything as **one small binary** that runs on very minimal PCs: an old laptop or a Raspberry Pi.

The project grows in four stages. It starts with a neural network written by hand in plain Rust, with no libraries, and ends with a quantised model embedded in a single executable. Each milestone is its own crate in a Cargo workspace, so you can read the project in order and watch it grow.

> [!IMPORTANT]
> **Human-in-the-Loop by Design**: The Cyore agent never runs a command without showing it first and asking `Run this? (y/n)`. Every command is checked against an allowlist and a blocklist before it can run.

---

## Install

**Linux and macOS (Apple Silicon):**
```bash
curl -fsSL https://github.com/anonto42/cyore_ai/releases/latest/download/install.sh | sh
```

**Windows (PowerShell):**
```powershell
irm https://github.com/anonto42/cyore_ai/releases/latest/download/install.ps1 | iex
```

The script finds your system, downloads the latest release from GitHub, **checks it against the
release's `SHA256SUMS.txt`** (it refuses to install on a mismatch), puts `cyore` in
`~/.cyore/bin` (no sudo or admin), and adds that folder to your PATH. Open a new terminal and run
`cyore`.

| Do this | Command |
|---|---|
| Update | `cyore upgrade`, or `update` inside cyore (both ask `y` first), or run the install command again |
| Check the version | `cyore --version` |
| A specific version | `curl -fsSL …/install.sh \| sh -s -- --version 0.9.0` |
| Uninstall | `curl -fsSL …/install.sh \| sh -s -- --uninstall` (Windows: download `install.ps1`, run `.\install.ps1 -Uninstall`) |
| From source | `make install` (builds and installs into `~/.cyore/bin`) |

Updating and uninstalling never touch your shortcuts and learned tools in `~/.config/cyore/`.
Web research needs [Lightpanda](https://lightpanda.io/) (optional). Options: `install.sh --help`.

---

## Learning Roadmap

### Stage 1: How Models Are Actually Built
- **Core Ideas**: Tensors, layers, weights, activation functions, loss, gradient descent and backpropagation (3Blue1Brown neural network series).
- **XOR From Scratch** (`xor/`, done): A 2-layer network that learns XOR in plain Rust with no libraries. The forward pass, loss and backpropagation are all written by hand.
- **MNIST Digit Recogniser** (`mnist/`, done): Extend the network to recognise handwritten digits and see training on real data: softmax with cross-entropy, mini-batches, shuffling, and test-set accuracy with a confusion matrix. It reaches **97.96% test accuracy**.
- **Architecture Survey** (next): The main architectures and what each is for: dense networks, CNNs (images), RNNs, and transformers (text). Andrej Karpathy's "Zero to Hero" series covers transformers.

### Stage 2: Build Your Own Model in Rust
- **Learn Burn** (the Burn Book): Tensors, modules, the training loop, and saving and loading weights.
- **Build the Dataset** (`dataset/`, done): A JSON or CSV file of pairs like `"show my files"` → `ls -la` and `"how much disk space"` → `df -h`. Start with 50–100 commands and 20+ phrasings each (a few thousand examples), with variations generated by scripts. Cyore's generator writes 51 intents, 7,650 training examples, and 267 hand-written development and 162 test examples, and refuses any command that is off the allowlist or on the blocklist.
- **Start Simple with an Intent Classifier**: A small network reads the sentence and picks one command template from the list. A slot model extracts values like file names or folders. Together they take only about 1–10 MB.
- **Then Go Advanced with a Tiny Transformer**: A seq2seq model that writes the command itself, with about 5–50M parameters.
- **Evaluate Honestly**: Test on phrasings the model has never seen. Learn about overfitting, train/test splits and accuracy.

### Stage 3: Connect the Model to an Agent
- **Agent Loop in Rust**: Read the input, run the model, get the command, show it, ask `Run this? (y/n)`, then execute it with `std::process::Command` and show the output.
- **Safety Layer**: An allowlist of permitted commands, a blocklist (`rm -rf /`, `mkfs`, `dd`, `shutdown`), timeouts, and a confidence threshold. If the model is unsure, it asks you instead of guessing.
- **Multi-Step Tasks**: A loop for multi-step tasks, simple memory of recent commands, and a `Tool` trait so new tools are easy to add.
- **Web Tool**: `web <words>`, `search the web for <words>` and `research <topic>` search the web out of the box — fetched with `curl`, no setup and no browser — defaulting to [DuckDuckGo](https://duckduckgo.com/)'s free Instant Answer API (well-known/encyclopedic topics). For **whole-internet** results, set `CYORE_SEARCH_URL`/`CYORE_SEARCH_KEY` to a search API you have a key for (SerpAPI, Brave, a self-hosted SearXNG, …) and search queries that instead. `web open <url>` reads a page through the optional [Lightpanda](https://lightpanda.io/) headless browser (obeys robots.txt, blocks private networks); `web wikipedia <words>` searches Wikipedia. Every search is shown and confirmed like any command, and the key is kept secret. See `help web`.
- **Recon Tools**: `scan ports <address>` / `scan network <range>` (built-in port scan and device discovery, own machine and private networks only), built-in `whois <domain>`, `shodan <public ip>` (passive Shodan InternetDB lookup), and link-only `map <place>` (OpenStreetMap) and `dork <query>` (Google operators).
- **Your Shortcuts**: `teach deploy site = git push origin main` saves your own phrase → command shortcuts, still checked and confirmed.
- **Notebook**: `remember <title>` keeps the last answer (a report, a listing, any output) in `~/.config/cyore/notes/`; `recall <query>` searches your notes by keyword and lists related topics. Memory, not learning — plain local text, searched with the standard library, shown and never run.
- **Research graph**: `graph` writes your notebook as one self-contained interactive HTML file (nodes, edges between related notes, drag/zoom/pan, click to read) to open in a browser — no server, no network, the binary stays tiny.
- **Deeper research & sessions**: every report ends with a **"Read more"** list of the article's most-referenced topics, so one page leads to the next (`research <topic>`). `session start <name>` groups what you `remember` into a research session — listed by `session`, drawn as one colour in the graph.
- **Values With Spaces**: `how big is "Project X"` passes `Project X` as one argument.
- **Two Brains**: the tiny seq2seq transformer reads requests by default; `cyore --brain joint` uses the BiGRU joint model instead. Both are Cyore's own models, built into the one file. Switch live with `/brain`.
- **Agent-style shell**: colour-highlighted commands, Markdown research reports, a `/command` menu with Tab completion (`/help /status /brain /theme /clear /history /output /shortcuts /exit`), Ctrl-R to search earlier requests, and a working spinner — all plain text when piped.
- **Windows**: Unix commands are translated to Windows programs (`ipconfig`, `tasklist`, `route print`, …) in strict read-only forms.
- **How Agents Work**: Perceive, decide, act, observe. Big agents use LLMs in the same way.

### Stage 4: Package for Minimal Resource Use
- **int8 Quantisation**: Quantise the model weights to 8-bit to cut size and RAM by about 4x.
- **CPU-Only Inference**: Use Burn's pure-Rust CPU backend (`flex`; `ndarray` is deprecated since Burn 0.22) so no GPU is needed.
- **Single-File Binary**: Embed the weights in the binary with `include_bytes!`.
- **Release Profile**: `opt-level = 3` (or `"z"` for size), `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`.
- **Lean Runtime**: Load the model once at start-up, keep it in memory, and avoid heavy dependencies.
- **Cross-Platform Target**: A 5–30 MB binary using under 50–100 MB of RAM, running on an old laptop or a Raspberry Pi. Cross-compiled for Linux, Windows and ARM.

---

## Progress

| Stage | Milestone | Crate | Status |
|---|---|---|---|
| 1 | XOR network in pure Rust | `xor/` | ✅ Done: converges to MSE ≈ 3e-5 in 20k epochs (seed 42) |
| 1 | MNIST digit recogniser | `mnist/` | ✅ Done: 97.96% test accuracy after 10 epochs (784 → 128 → 10, seed 42) |
| 1 | Architecture survey (dense, CNN, RNN, transformer) | — | 📖 Study notes in [docs/MODEL_SURVEY.md](docs/MODEL_SURVEY.md) |
| 2 | Command dataset generator | `dataset/` | ✅ Done: 82 intents (79 commands incl. 14 Kali-style inspection/recon tools, `about_cyore`, `web_research`, `unknown`), 24,900 train / 480 dev / 266 test examples (seed 42) |
| 2 | Burn intent classifier + slot model | `intent/` | 🚧 Built: test intent 68.7%, command 66.3% (`--brain joint`); the 70% target is missed again since `add-brain-fallback` (default pair 67.5%; it was met at v0.8.0 with 71.1%) |
| 2 | Tiny seq2seq transformer | `intent/` | ✅ Built: encoder–decoder (d 64, 2+2 layers) writes command templates, slots filled by tagging; test intent 65.7%, command 66.9% (one seed); `cyore`'s default brain, with the joint model as fallback |
| 3 | Rust agent with confirm-before-run and safety rules | `agent/` | ✅ Done: `cyore`, agent-style screen, typed commands, `cd`, live output, line editing, help topics; 3.21 MiB, 10.8 MiB peak RAM |
| 3 | Web tool (Wikipedia search, page reader) via Lightpanda | `agent/` | ✅ Done: `web <words>`, `web open <url>`; robots.txt obeyed, private networks blocked |
| 3 | Recon tools: scans, whois, map and dork links | `agent/` | ✅ Done: port scan, device discovery and whois built in (std only, +29 KB, no nmap needed); scans limited to loopback/private networks; map/dork print links only |
| 4 | int8 quantisation, embedded weights, cross-compile | `intent/`, `agent/` | ✅ Done: one-file `cyore` 3.21 MiB (both brains) (ARM64 2.63 MiB), int8 model 101 KB, 10.8 MiB peak RAM, 8 ms per request |

---

## Architectural Principles

The target pipeline for the finished agent (Stages 2–4):

```
                  +----------------------------------------------+
                  |          You: "how much disk space?"         |
                  +-----------------------+----------------------+
                                          | Plain-English request
                                          v
                  +----------------------------------------------+
                  |          Model (Burn, CPU / flex)            |
                  |   Intent Classifier + Slot Model, or a tiny  |
                  |   seq2seq transformer (int8, embedded)       |
                  +-----------------------+----------------------+
                                          | Command + confidence
                                          v
                  +----------------------------------------------+
                  |               Safety Layer                   |
                  |  Allowlist + Blocklist + Confidence Threshold|
                  +-----------------------+----------------------+
                                          | Show: "df -h"  Run this? (y/n)
                                          v
                  +----------------------------------------------+
                  |       Executor (std::process::Command)       |
                  |      Explicit args + timeout + output        |
                  +----------------------------------------------+
```

1. **From Scratch First**: Stage 1 crates (`xor`, `mnist`) use only the Rust standard library: no ML, linear-algebra or RNG crates. Third-party crates such as Burn start in Stage 2.
2. **Provably Correct Gradients**: Any change to forward or backward math keeps or adds a test proving it (a unit test or a numerical gradient check). `cargo test --workspace` stays green.
3. **Reproducible Training**: Training uses the seeded in-repo `Rng` (xorshift64), so the same seed gives the same result.
4. **Human-in-the-Loop Execution**: The agent never runs a command without showing it and getting explicit confirmation. Model output never goes through `sh -c` unless the template came from the allowlist.
5. **Minimal Footprint**: No heavy dependencies. The end target is a 5–30 MB single binary using under 100 MB of RAM.
6. **Spec-Driven Changes**: Non-trivial changes start as an [OpenSpec](openspec/) proposal in `openspec/changes/`.

---

## Requirements

| Component | Specification | Notes |
|---|---|---|
| **Rust Toolchain** | Rust 1.99.1 (edition 2024), pinned in `rust-toolchain.toml` | Provided by the Nix dev shell, or installed by rustup automatically |
| **Build Tools** | `make`, `git` | Provided by the Nix dev shell |
| **Dataset Download** | `curl`, `gunzip` | Used only by `make mnist-data` |
| **OpenSpec** (optional) | Node.js for `npx @fission-ai/openspec` | Used only by `make spec` |
| **Docker** (optional) | Any recent Docker Engine | Builds a static musl binary into a `FROM scratch` image |
| **Target Machine** | Any x86_64 or ARM PC, including a Raspberry Pi | No GPU required at any stage |

---

## Quickstart Guide

### 1. Development Environment Setup
The repository includes a self-contained Nix flake and direnv setup.

```bash
# Clone the repository
git clone https://github.com/anonto42/cyore_ai.git
cd cyore_ai

# Enter the development shell (loads cargo, rustc, clippy, rustfmt, rust-analyzer, Node)
nix develop
# or: direnv allow
```

Without Nix, install [rustup](https://rustup.rs): it reads `rust-toolchain.toml` and fetches the same Rust version CI uses, so `make check` gives the same result locally and in CI.

### 2. Verify Tooling & Tests

```bash
# Run the whole workspace test suite
make test

# Full local gate: fmt check, clippy -D warnings, tests, and release build
make check
```

### 3. Train the XOR Network

```bash
# Build the optimised binary and run it (CRATE defaults to xor)
make run

# Or run with the debug profile for fast compiles
make dev

# Check the release binary size (Stage 4 target: 5-30 MB)
make size
```

The network (2 → 4 → 1, sigmoid, MSE, learning rate 1.0) trains for 20,000 epochs, logs the loss every 2,000 epochs, and then prints its predictions for the XOR truth table.

### 4. Train the MNIST Digit Classifier

```bash
# Download the four MNIST IDX files into data/mnist/ (once, git-ignored)
make mnist-data

# Train 784 → 128 → 10 for 10 epochs and print test accuracy + a confusion matrix
make mnist

# Pass options through ARGS
make mnist ARGS="--epochs 2 --hidden 64 --seed 7"
```

Every option is listed in the [Usage Guide](docs/USAGE.md#3-mnist-mnist).

### 5. Generate the Command Dataset

```bash
# Write train.jsonl, test.jsonl and intents.json into data/commands/ (git-ignored)
make commands-data
```

See the [Dataset Crate Guide](dataset/README.md) for the file format and how to add an intent.

### 6. Train the Model and Run the Agent

```bash
make intent-train                          # ~20 s on a laptop; saves data/models/intent/
make agent                                 # builds ./target/release/cyore
./target/release/cyore                     # type requests; every command needs your "y"
./target/release/cyore --dry-run show me the files
```

See the [Model Guide](intent/README.md) and the [Agent Guide](agent/README.md).

### 7. Build the Single-File Binary (Stage 4)

```bash
make release        # dataset → train → int8 → ./target/dist/cyore with the model built in (~1.5 min)
make cross-arm64    # static Linux ARM64 build (Raspberry Pi); needs: rustup target add aarch64-unknown-linux-musl
```

`./target/dist/cyore` needs no other files: copy it to another Linux machine and run it.

### 8. Run in a Container

```bash
# Build a static musl binary into an empty FROM scratch image, then run it
make docker-run
```

Any workspace member can be targeted with `CRATE=<member>`, for example `make build CRATE=mnist`.

---

## Project Structure

```
├── .agents/                    # Shared AI-assistant knowledge base
│   ├── shared/
│   │   ├── memory/             # Project status & design decisions
│   │   └── rules/              # Rust standards, safety, and git rules
│   └── skills/                 # OpenSpec workflow skills (propose → apply → archive)
├── .github/                    # CI & release workflows, issue and PR templates
├── assets/                     # Brand identity and SVG crest logos
├── data/                       # Downloaded datasets (git-ignored, make mnist-data)
├── dataset/                    # Stage 2: command dataset generator (catalog → JSONL)
├── docs/                       # Architecture, model survey, usage, testing, release and brand guides
├── mnist/                      # Stage 1: MNIST digit classifier in pure Rust
│   └── src/                    # config, data (IDX), matrix, activation, loss, network, metrics
├── openspec/                   # Spec-driven change management & capability specs
│   ├── changes/                # Active proposals; archive/ keeps finished ones
│   └── specs/                  # Accepted specs: xor-network, mnist-*, command-dataset
├── xor/                        # Stage 1: 2-layer XOR network in pure Rust
│   └── src/                    # activation, loss, layer, network, random, data, main
├── Cargo.toml                  # Workspace members + shared release profile
├── CONTRIBUTING.md             # How to develop, test, and submit changes
├── CODE_OF_CONDUCT.md          # Community standards
├── Dockerfile                  # musl build → FROM scratch runtime image
├── LICENSE                     # Apache License 2.0
├── Makefile                    # Build, test, lint, spec, dataset, and Docker targets
├── SECURITY.md                 # Safe-execution guarantees & vulnerability reporting
├── flake.nix                   # Nix development shell
└── rust-toolchain.toml         # Pinned Rust version (same as the Nix shell and CI)
```

---

## Makefile Reference

All targets act on `CRATE` (default: `xor`). Override it with `make <target> CRATE=<member>`.

| Target | Description |
|---|---|
| `make help` | Shows the available commands |
| `make build` | Builds the optimised release binary for `CRATE` |
| `make run` | Builds and runs the release binary for `CRATE` |
| `make dev` | Runs `CRATE` with the debug profile (fast compile) |
| `make test` | Runs all workspace tests |
| `make bench` | Runs benchmarks (`cargo bench`) |
| `make lint` | Runs clippy with warnings as errors |
| `make fmt` | Formats all Rust code |
| `make size` | Shows the release binary size (Stage 4 target: 5–30 MB) |
| `make spec` | Validates OpenSpec specs and changes (strict) |
| `make mnist-data` | Downloads and unpacks the MNIST dataset into `data/mnist/` |
| `make mnist` | Trains the MNIST classifier (release); pass options via `ARGS="..."` |
| `make commands-data` | Generates the Stage 2 command dataset into `data/commands/` |
| `make intent-train` | Trains the intent + slot model into `data/models/intent/` |
| `make intent-eval` | Evaluates the model on the hand-written test set (`ARGS="--set dev"` for dev) |
| `make intent-predict` | Turns one request into a command: `ARGS="show me the files"` |
| `make agent` | Builds the `cyore` agent: `./target/release/cyore` |
| `make agent-run` | Runs `cyore`; one request via `ARGS="..."`, otherwise interactive |
| `make intent-quantize` | Writes the int8 copy of the model (`model-q8.bpk`) and compares its accuracy with f32 |
| `make seq2seq-train` | Trains the tiny seq2seq transformer (`data/models/seq2seq/`), used by `cyore --brain transformer` |
| `make seq2seq-quantize` | Writes the int8 copy of the transformer, which `make release` embeds in `cyore` |
| `make release` | Dataset → train → int8 → single-file `./target/dist/cyore` with the model built in |
| `make cross-arm64` | Cross-compiles a static Linux ARM64 `cyore` with Rust's own linker |
| `make docker-build` | Builds the container image for `CRATE` |
| `make docker-run` | Runs the container image for `CRATE` |
| `make clean` | Removes build artifacts |
| `make check` | Full local gate: fmt check, clippy, tests, and release build |
| `make install` | Builds `cyore` with the models on disk and installs it to `~/.cyore/bin` (retrain first: `make release`) |
| `make test-install` | Tests `install.sh` and `cyore upgrade` against a fake local release (no network) |

---

## Documentation Index

- [Architecture Reference](docs/ARCHITECTURE.md): Workspace layout, the math of each network, and the planned agent pipeline.
- [Model Survey](docs/MODEL_SURVEY.md): Dense, CNN, RNN and transformer networks compared, and which fits each Stage 2 model.
- [Usage Guide](docs/USAGE.md): How to run every milestone, including all MNIST options.
- [Testing Guide](docs/TESTING.md): Gradient checks, reproducibility tests, and the `make check` gate.
- [Releases & Packaging](docs/RELEASES.md): Versioning, cross-platform release builds, and checksums.
- [MNIST Crate Guide](mnist/README.md): How the digit classifier is built and how to run it.
- [Dataset Crate Guide](dataset/README.md): The command catalog, grammar syntax, output format, and how to add an intent.
- [Brand Guidelines](docs/BRANDING.md): Crest logo, colours, and how to regenerate it.
- [Contributing Guide](CONTRIBUTING.md): How to develop, test, and contribute to Cyore.
- [Code of Conduct](CODE_OF_CONDUCT.md): Community pledge and standards.
- [Security Policy](SECURITY.md): Safe-execution guarantees and vulnerability disclosure.
- [Agent Loader](AGENTS.md): Project context and the non-negotiable invariants.
- [Agent Startup Checklist](.agents/shared/agent-startup.md): Environment, OpenSpec and verification steps before any change.
- [Project Status](.agents/shared/memory/project-status.md): Milestones, design decisions and known follow-ups.
- [Rust Standards](.agents/shared/rules/rust-standards.md): Coding conventions for every crate.
- [Safety Rules](.agents/shared/rules/safety.md): Confirmation, allowlist/blocklist, confidence and timeout rules for the agent.
- [Git Rules](.agents/shared/rules/git.md): Commit style and authorship rules.
- [XOR Network Spec](openspec/specs/xor-network/spec.md): The accepted capability spec for the `xor` crate.
- [MNIST Classifier Spec](openspec/specs/mnist-classifier/spec.md) and [MNIST Dataset Spec](openspec/specs/mnist-dataset/spec.md): The accepted capability specs for the `mnist` crate.
- [MNIST Change Archive](openspec/changes/archive/2026-11-28-add-mnist-classifier/proposal.md): The proposal, design, and tasks that added the `mnist` crate.
- [Command Dataset Spec](openspec/specs/command-dataset/spec.md): The accepted capability spec for the `dataset` crate.

---

## Learning Resources

- [The Rust Book](https://doc.rust-lang.org/book/) and [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [3Blue1Brown: Neural Networks](https://www.3blue1brown.com/topics/neural-networks)
- [Andrej Karpathy: Neural Networks: Zero to Hero](https://karpathy.ai/zero-to-hero.html)
- [The Burn Book](https://burn.dev/books/burn/)
- [Candle examples](https://github.com/huggingface/candle) on Hugging Face's GitHub (for comparison)

---

## Security & Safe Execution

> [!CAUTION]
> **Generated Commands Are Untrusted**: A model can be wrong with high confidence. Always read the command Cyore shows before you confirm it, and never run the agent with elevated privileges (`sudo`/root).

Cyore enforces its safety rules in code, not by trusting the model:

- **Always Confirm**: Every command is shown, and nothing runs without your explicit `y`.
- **Always Refuse**: `rm -rf /`, `mkfs`, `dd`, `shutdown`, `reboot`, fork bombs, writes to `/dev/sd*`, and `chmod -R 777 /`, whatever the model's confidence.
- **Ask When Unsure**: Below the confidence threshold, the agent asks you to clarify instead of guessing.
- **Fail Gracefully**: Every command has a timeout, and bad model output or a failed command never crashes the agent.

---

## License

Cyore is open-source software licensed under the [Apache License 2.0](LICENSE).

---

<p align="center">
  Built step by step to learn how AI models really work, from a single neuron to a shipped agent.
</p>
