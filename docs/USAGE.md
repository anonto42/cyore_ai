# Usage

How to build and run every finished milestone. All commands run from the repository root.

---

## 1. Setup
```bash
git clone https://github.com/anonto42/cyore_ai.git
cd cyore_ai
nix develop          # or: direnv allow, or install rustup (it reads rust-toolchain.toml)
make help            # list every target
```

Most targets act on one crate, chosen with `CRATE` (default `mnist`):
```bash
make run CRATE=mnist
```

---

## 2. MNIST (`mnist/`)
### Download the dataset (once)
```bash
make mnist-data      # needs curl and gunzip; writes data/mnist/ (git-ignored)
```
The four IDX files are downloaded only if missing, and an interrupted run never leaves a half-written file.

### Train and evaluate
```bash
make mnist                              # defaults: 10 epochs, lr 0.5, batch 10, 128 hidden, seed 42
make mnist ARGS="--epochs 2"            # quick run
make mnist ARGS="--hidden 64 --lr 0.3 --seed 7"
make mnist ARGS="--help"                # every option
```

| Option | Meaning | Default |
|---|---|---|
| `--epochs <N>` | Passes over the training set | `10` |
| `--lr <RATE>` | Learning rate | `0.5` |
| `--batch <N>` | Mini-batch size | `10` |
| `--hidden <N>` | Hidden-layer neurons | `128` |
| `--seed <N>` | Random seed (same seed = same run) | `42` |
| `--data <DIR>` | Directory with the four IDX files | `data/mnist` |

Each epoch prints the training loss and test accuracy. The run ends with a confusion matrix on the 10,000 test images. With the defaults, expect about **98% test accuracy**, about 6 s per epoch on a modern laptop, and a peak of about 430 MB of RAM (all pixels are held as `f64`).

---

## 3. Command dataset (`dataset/`)
```bash
make commands-data                          # writes data/commands/ (git-ignored)
make commands-data ARGS="--per-intent 120"  # more training examples per intent
make commands-data ARGS="--help"            # every option
```

| Option | Meaning | Default |
|---|---|---|
| `--out <DIR>` | Output directory | `data/commands` |
| `--seed <N>` | Random seed (same seed = byte-identical files) | `42` |
| `--per-intent <N>` | Training examples per intent (`unknown` gets twice as many) | `300` |

With the defaults it writes 81 intents (79 commands, `about_cyore` and `unknown`), 24,600 training examples and 261 hand-written test examples. The format of `train.jsonl`, `test.jsonl` and `intents.json` is described in the [Dataset Crate Guide](../dataset/README.md).

---

## 4. Containers
```bash
make docker-run              # builds a static musl binary into an empty FROM scratch image
make docker-run CRATE=mnist
```
The `mnist` binary needs the dataset at runtime, so run it directly with `make mnist` rather than in the container.

---

## 5. Prebuilt binaries
Install or update with one command (it downloads the latest release, checks its SHA-256, and installs `cyore` in `~/.cyore/bin`):

```bash
curl -fsSL https://github.com/anonto42/cyore_ai/releases/latest/download/install.sh | sh   # Linux, macOS
irm https://github.com/anonto42/cyore_ai/releases/latest/download/install.ps1 | iex         # Windows
cyore upgrade        # later: update in place (asks y)
```

Tagged releases publish archives for Linux (x86_64 and aarch64, static musl), Windows (x86_64) and macOS (Apple Silicon). You can also download them from the [Releases page](https://github.com/anonto42/cyore_ai/releases) and check them with `sha256sum -c SHA256SUMS.txt`. See [RELEASES.md](RELEASES.md).
