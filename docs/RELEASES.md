# Releases and Packaging

How Cyore is versioned, built for each platform, and published.

---

## 1. Versioning

Cyore follows **Semantic Versioning** (`vMAJOR.MINOR.PATCH`). Before `v1.0.0`, minor versions track the learning plan:

- `MINOR`: A new milestone crate or capability (for example, MNIST, the intent classifier, the agent).
- `PATCH`: Bug fixes, better tests, and documentation improvements.
- `MAJOR` (`v1.0.0`): The packaged Stage 4 agent (one binary with embedded int8 weights) **whose model meets its accuracy targets on an independent, human-written test set**. The default brain met the 70% target on the hand-written test set in `v0.8.0` (71.1%) but not in `v0.9.0` (67.5%, after twice the training data); the human-written set (`dataset/human_test.txt`, `make human-add`) is still to be written, and `v1.0.0` waits for it.

Every release is described in [CHANGELOG.md](../CHANGELOG.md).

### Creating a Release Tag
```bash
# Make sure the working tree is clean and every check passes
make check
make spec

# Create an annotated git tag
git tag -a v0.2.0 -m "v0.2.0: MNIST digit classifier in pure Rust"

# Push the tag to GitHub
git push origin v0.2.0
```

Pushing a tag that matches `v*.*.*` starts `.github/workflows/release.yml`.

---

## 2. What the Release Workflow Builds

Each target runs on its own native GitHub runner. The workflow runs the full test suite (without a model, which proves a fresh clone builds), then generates the seeded dataset, trains and quantizes the router (seconds), downloads the published GPT (below), and builds every binary listed in `BINS` (`package:binary:profile`). `cyore` uses the size-optimised `dist` profile and has the int8 model built in. Each archive also contains `README.md` and `LICENSE`:

| Target | Runner | Archive |
|---|---|---|
| `x86_64-unknown-linux-musl` | `ubuntu-latest` | `cyore-<tag>-x86_64-unknown-linux-musl.tar.gz` (static) |
| `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` | `cyore-<tag>-aarch64-unknown-linux-musl.tar.gz` (static; Raspberry Pi 3/4/5 on a 64-bit OS) |
| `x86_64-pc-windows-msvc` | `windows-latest` | `cyore-<tag>-x86_64-pc-windows-msvc.zip` |
| `aarch64-apple-darwin` | `macos-latest` | `cyore-<tag>-aarch64-apple-darwin.tar.gz` |

A final job collects every archive, adds `install.sh` and `install.ps1` stamped with the release's version (`STAMPED_VERSION`, `$StampedVersion`), writes `SHA256SUMS.txt`, and publishes a GitHub Release with auto-generated release notes. Every build job first checks that the tag is exactly `v` + the crate version in `agent/Cargo.toml`, because `cyore upgrade` and the installers compare `cyore --version` with the tag: bump the crate versions before tagging.

### Install and update scripts (add-easy-install)

`releases/latest/download/install.sh` (and `.ps1`) always serves the newest release's script, which installs its own version. The script checks the archive against `SHA256SUMS.txt` before installing, installs to `~/.cyore/bin` (`--dir`, `CYORE_INSTALL_DIR`), adds the PATH line once (`--no-modify-path`), stops when that version is already installed (`--force`), and has `--version`, `--binary FILE` and `--uninstall`. `cyore upgrade` downloads the latest script, reads its stamped version, and if it is newer asks `y` and runs it for its own folder (`--no-modify-path`); a binary under a cargo `target/` folder is told to update with git instead. `make test-install` (also in CI) runs both against a fake release on disk (`CYORE_RELEASE_URL=file://…`).

### The GPT is trained once, not per release (reuse-gpt-in-releases)

Training the tiny GPT takes hours, so the release workflow never does it. It embeds the int8 GPT
trained on the owner's machine and published once:

```bash
make release        # fine-tunes the GPT when its corpus changed (~35 min), else keeps it
make gpt-publish    # uploads model-q8.bpk, meta.json, tokenizer.json to a gpt-<date>-<hash>
                    # pre-release (never "latest") and writes release/gpt-model.txt
git add release/gpt-model.txt && git commit -m "chore: publish the GPT model"
```

`release/gpt-model.txt` names that pre-release and the SHA-256 of each file; the workflow
downloads them and stops if one differs. Without the file the release is router-only. After a
dataset change, publish a fine-tuned GPT again so it learns the new requests; the router is
retrained in every release either way. A release takes about 15 minutes.

To ship a new milestone binary, add a `package:binary:profile` entry to `BINS` at the top of the workflow.

To build the same single-file `cyore` locally: `make release` (host) or `make cross-arm64` (static Linux ARM64, linked by `rust-lld` with no cross C toolchain).

On Windows `cyore` runs its built-ins (port scan, device scan, whois), `git` and `cargo` unchanged, and translates the other commands it knows to Windows programs where one exists (`ipconfig /all`, `tasklist`, `route print`, `netstat -an`, `nslookup`, `where`, `systeminfo`, `certutil`, `findstr`); commands that only exist as `cmd` built-ins (`dir`, `type`, …) are reported as not available on Windows. On Windows the built-in port scanner reports closed ports as "filtered" (Windows refuses connections only after about 2 s of retries).

---

## 3. Container Image

The `Dockerfile` builds a fully static musl binary for one crate and copies it into an empty `FROM scratch` image that runs as an unprivileged user:

```bash
make docker-build CRATE=mnist
make docker-run CRATE=mnist
```

---

## 4. Footprint Budget

Stage 4 targets a **5–30 MB** binary that uses **under 100 MB of RAM**. The shipped `cyore` comes in well under it:

Measured for v0.13.0 (router + tiny GPT built in):

| Build | Size | Peak RAM | One request |
|---|---|---|---|
| `cyore`, `release` profile (`opt-level = 3`), x86_64 | 8.46 MiB | | |
| `cyore`, `dist` profile (`opt-level = "z"`), x86_64, both brains | **6.09 MiB** | **10.8 MiB** at start, 11 MiB after a router command, 15.7 MiB after a GPT answer; 16.2 MiB after a 4,800-line session | router command 10 ms; GPT answer in words ~0.3 s (streamed) |
| `cyore`, `dist`, static musl ARM64, both brains | built by the release workflow | not measured (no ARM machine) | not measured |
| int8 models inside it (one scale per row) | router 136 KB (f32: 480 KB), GPT 2.4 MB (f32: 9.5 MB) | | |

(v0.12.0, router only before add-router-brains: `dist` 3.21 MiB, 10.8 MiB RAM.)

The release profile in the root `Cargo.toml` uses `lto = true`, `codegen-units = 1`, `strip = true` and `panic = "abort"`. The `dist` profile inherits it with `opt-level = "z"`: 41% smaller with the same speed, so it is used for `cyore`. Training crates keep `opt-level = 3`. Check any build with `make size CRATE=mnist`.

---

## 5. Verifying Downloads

Every release includes `SHA256SUMS.txt`. Verify an archive before you use it:

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```
