.DEFAULT_GOAL := help

# Crate whose binary `run`/`dev` launch (one workspace member per learning milestone)
CRATE ?= mnist
IMAGE := cyore-$(CRATE)
CARGO := $(shell which cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
OPENSPEC := $(shell which openspec 2>/dev/null || echo npx --yes @fission-ai/openspec@1.14.2)

# MNIST dataset: mirror URL, local directory (git-ignored), and the four IDX files
MNIST_URL ?= https://storage.googleapis.com/cvdf-datasets/mnist
MNIST_DIR := data/mnist
MNIST_FILES := train-images-idx3-ubyte train-labels-idx1-ubyte t10k-images-idx3-ubyte t10k-labels-idx1-ubyte
# Extra options for `make mnist`, e.g. make mnist ARGS="--epochs 2"
ARGS ?=
# The agent's learned tools (cyore `learn`, add-learn-tool): when the file exists, each taught form
# becomes training data, so `make release` builds a model that knows them. SKILLS= turns it off.
SKILLS ?= $(wildcard $(or $(XDG_CONFIG_HOME),$(HOME)/.config)/cyore/skills.txt)

.PHONY: gpt-publish scenarios test-install install help build run dev test bench lint fmt fmt-check clean check spec size docker-build docker-run mnist-data mnist commands-data router-train router-eval router-quantize router-seeds router-routed gpt-data llm-data refusals-import phrasings-import attacks-import gpt-train gpt-resume gpt-eval gpt-quantize gpt-chat gpt-release intent-eval-human human-add agent agent-run release cross-arm64

help:
	@printf '%s\n' 'Cyore commands (CRATE=$(CRATE); override with CRATE=<member>):'
	@printf '%s\n' '  make help          Show available commands'
	@printf '%s\n' '  make build         Build the optimised release binary for CRATE'
	@printf '%s\n' '  make run           Build and run the release binary for CRATE'
	@printf '%s\n' '  make dev           Run CRATE with the debug profile (fast compile)'
	@printf '%s\n' '  make test          Run all workspace tests'
	@printf '%s\n' '  make bench         Run benchmarks (cargo bench)'
	@printf '%s\n' '  make lint          Run clippy with warnings as errors'
	@printf '%s\n' '  make fmt           Format all Rust code'
	@printf '%s\n' '  make size          Show the release binary size (Stage 4 target: 5-30 MB)'
	@printf '%s\n' '  make spec          Validate OpenSpec specs and changes (strict)'
	@printf '%s\n' '  make mnist-data    Download and unpack the MNIST dataset into data/mnist/'
	@printf '%s\n' '  make mnist         Train the MNIST classifier (release); pass options via ARGS="..."'
	@printf '%s\n' '  make commands-data Generate the Stage 2 command dataset into data/commands/ (+ learned tools: SKILLS=file)'
	@printf '%s\n' '  make scenarios      Run the real cyore on agent/scenarios/*.txt (needs the models)'
	@printf '%s\n' '  make router-train    Train the router, the fast model that reads every request first (about a minute)'
	@printf '%s\n' '  make router-eval     Score the router on the development set'
	@printf '%s\n' '  make router-quantize Write the int8 copy of the router and compare it with f32'
	@printf '%s\n' '  make router-seeds    Train the router with seeds 1, 2, 42 and print the mean dev scores'
	@printf '%s\n' '  make router-routed   Score router, GPT and the routed pair side by side (dev, int8)'
	@printf '%s\n' '  make gpt-data        Write the GPT corpus (chat transcripts) into data/gpt/'
	@printf '%s\n' '  make gpt-train       Train the tiny GPT, for words, plans and unsure requests (hours on a laptop CPU)'
	@printf '%s\n' '  make gpt-resume      Continue a stopped GPT training from its last finished epoch'
	@printf '%s\n' '  make gpt-eval        Score the GPT on the development set (commands, perplexity, explanations)'
	@printf '%s\n' '  make gpt-quantize    Write the int8 copy of the GPT and compare it with f32'
	@printf '%s\n' '  make gpt-chat        Talk to the GPT (shows replies, runs nothing)'
	@printf '%s\n' '  make refusals-import Rewrite dataset/external/refusals.txt from the downloaded mecha-org dataset'
	@printf '%s\n' '  make phrasings-import Rewrite dataset/external/phrasings.txt from the downloaded request/command datasets'
	@printf '%s\n' '  make attacks-import Rewrite dataset/external/attacks.txt (attack requests to refuse) from the downloads'
	@printf '%s\n' '  make llm-data        Training data for other models: ARGS="export --format openai" | "check FILE..." | "split FILE" | "convert FILE --to gemini"'
	@printf '%s\n' '  make intent-eval-human Score the GPT on dataset/human_test.txt (totals only)'
	@printf '%s\n' '  make human-add      Add your own requests to dataset/human_test.txt, guided'
	@printf '%s\n' '  make agent         Build the cyore agent (release): ./target/release/cyore'
	@printf '%s\n' '  make agent-run     Run cyore; one request via ARGS="show me the files", else interactive'
	@printf '%s\n' '  make release       Dataset → train → int8 → one-file ./target/dist/cyore, models built in'
	@printf '%s\n' '                     (the router is always retrained: seconds; the GPT is fine-tuned when'
	@printf '%s\n' '                     its corpus changed, e.g. after teach; GPT=1 trains it from scratch,'
	@printf '%s\n' '                     GPT=0 keeps it, or builds router-only when there is none)'
	@printf '%s\n' '  make gpt-publish   Upload the local int8 GPT for releases to embed (GitHub pre-release,'
	@printf '%s\n' '                     not latest) and write release/gpt-model.txt: commit that file'
	@printf '%s\n' '  make cross-arm64   Cross-compile a static Linux ARM64 cyore (e.g. Raspberry Pi)'
	@printf '%s\n' '  make docker-build  Build the container image for CRATE'
	@printf '%s\n' '  make docker-run    Run the container image for CRATE'
	@printf '%s\n' '  make clean         Remove build artifacts'
	@printf '%s\n' '  make check         Run fmt check, clippy, tests, and release build'
	@printf '%s\n' '  make install       Build cyore and install it to ~/.cyore/bin (retrain first: make release)'
	@printf '%s\n' '  make test-install  Test install.sh and cyore upgrade against a fake release'

build:
	@printf '%s\n' 'Compiling $(CRATE) (release)...'
	@$(CARGO) build --release -p $(CRATE)
	@printf '%s\n' 'Build complete: ./target/release/$(CRATE)'

run: build
	@./target/release/$(CRATE)

dev:
	@$(CARGO) run -p $(CRATE)

test:
	@printf '%s\n' 'Running workspace test suite...'
	@$(CARGO) test --workspace

bench:
	@$(CARGO) bench --workspace

lint:
	@$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt:
	@$(CARGO) fmt --all

fmt-check:
	@$(CARGO) fmt --all -- --check

size: build
	@ls -lh target/release/$(CRATE) | awk '{print $$5, $$9}'

spec:
	@printf '%s\n' 'Validating OpenSpec specs and changes...'
	@$(OPENSPEC) validate --all --strict --no-interactive

# Download each file only if it is missing. Unpack to a temp file and rename it, so an
# interrupted run never leaves a half-written IDX file behind.
mnist-data:
	@mkdir -p $(MNIST_DIR)
	@for f in $(MNIST_FILES); do \
		if [ -f "$(MNIST_DIR)/$$f" ]; then \
			printf '%s\n' "  $$f already present, skipping"; \
		else \
			printf '%s\n' "  downloading $$f"; \
			curl -fsSL "$(MNIST_URL)/$$f.gz" -o "$(MNIST_DIR)/$$f.gz" && \
			gunzip -c "$(MNIST_DIR)/$$f.gz" > "$(MNIST_DIR)/$$f.tmp" && \
			mv "$(MNIST_DIR)/$$f.tmp" "$(MNIST_DIR)/$$f" && \
			rm -f "$(MNIST_DIR)/$$f.gz" || exit 1; \
		fi; \
	done
	@printf '%s\n' 'MNIST dataset ready in $(MNIST_DIR)/'

mnist:
	@$(CARGO) run --release -p mnist -- $(ARGS)

# install.sh and `cyore upgrade` against a fake local release (no network, temporary HOME).
# Scenario tests (add-scenarios): the real cyore, with its embedded models, on the cases in
# agent/scenarios/*.txt, each in a fresh configuration. SCENARIOS=todo runs one file. The data is
# made again first, and the run stops if the router was trained on other data: it must be the
# router a release trains (improve-router-values).
scenarios: commands-data
	@$(CARGO) test --release -q -p agent --test scenarios -- --ignored --nocapture

test-install:
	@$(CARGO) build --release -q -p agent
	@CYORE_BIN=target/release/cyore sh scripts/test-install.sh

# Build the one-file cyore with the GPT already in data/models/gpt and install it like a release
# would (~/.cyore/bin, PATH line). To retrain first: make release && make install.
install:
	@$(CARGO) build --profile dist -q -p agent
	@sh install.sh --binary target/dist/cyore

commands-data:
	@$(CARGO) run --release -q -p dataset -- $(if $(SKILLS),--skills $(SKILLS)) $(ARGS)

# The router (add-router-brains): the joint intent + slot model that reads every request first.
# Trains in seconds on the CPU, so `make release` always retrains it.
router-train:
	@$(CARGO) run --release -q -p intent -- train-router $(ARGS)

router-eval:
	@$(CARGO) run --release -q -p intent -- eval-router $(ARGS)

router-quantize:
	@$(CARGO) run --release -q -p intent -- quantize-router $(ARGS)

# Dev scores over several training seeds and their mean: judge a catalog change on these, not on
# one run (improve-router-values). SEEDS="1 2 3 42" for others; ~75 s per seed.
router-seeds:
	@sh scripts/router-seeds.sh $(SEEDS)

# Router alone, GPT alone and the routed pair, as cyore uses them (needs both trained).
router-routed:
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- eval-routed --q8 $(ARGS)

# The tiny GPT (add-tiny-gpt). Training uses Burn's multi-threaded kernels (--features fast-train);
# the cyore binary is built without them.
GPT_FEATURES := --features fast-train
gpt-data:
	@$(CARGO) run --release -q -p dataset --bin gpt-corpus -- $(if $(SKILLS),--skills $(SKILLS)) $(ARGS)

# Training data for other models and tools (add-llm-data): export Cyore's data to a standard
# format, and check, split or convert any JSONL file. `make llm-data` alone prints the usage.
llm-data:
	@$(CARGO) run --release -q -p dataset --bin llm-data -- $(ARGS)

# Refusal requests from mecha-org/linux-command-dataset (add-external-refusals): download its
# linuxcommands.json into data/external/mecha-linux-command/ first.
REFUSALS_SOURCE ?= data/external/mecha-linux-command/linuxcommands.json
refusals-import:
	@$(CARGO) run --release -q -p dataset --bin refusals-import -- $(REFUSALS_SOURCE) $(ARGS)

# New wordings for catalog commands (add-imported-phrasings), from the downloads in
# data/external/bash-6k/ and data/external/aelhalili-bash/. ARGS=--report shows what was left out.
phrasings-import:
	@$(CARGO) run --release -q -p dataset --bin phrasings-import -- $(ARGS)

# Attack requests Cyore must refuse (add-attack-refusals), from the downloads in
# data/external/kuladeep-security-tools/ and data/external/sakib-kali-command/.
attacks-import:
	@$(CARGO) run --release -q -p dataset --bin attacks-import -- $(ARGS)

gpt-train:
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- train-gpt $(ARGS)

# Continue a training that was stopped (power cut, Ctrl-C) from its last finished epoch;
# ARGS="--out DIR" for a run that was not in data/models/gpt.
gpt-resume:
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- train-gpt --resume $(ARGS)

gpt-eval:
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- eval-gpt $(ARGS)

gpt-quantize:
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- quantize-gpt $(ARGS)

gpt-chat:
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- chat-gpt $(ARGS)

# `make release` trains the GPT only when its corpus changed since the last training (the
# corpus's checksum is kept next to the model), e.g. after you taught Cyore a tool (`learn`,
# `teach`). With a GPT already there it is fine-tuned (--from: minutes, it keeps what it knew);
# without one it is trained from scratch (hours). GPT=1 always trains from scratch, GPT=0 never
# trains.
GPT ?= auto
GPT_DIR := data/models/gpt
GPT_STAMP := $(GPT_DIR)/corpus.cksum
GPT_TRAIN := $(CARGO) run --release -q -p intent $(GPT_FEATURES) -- train-gpt
GPT_QUANTIZE := $(CARGO) run --release -q -p intent $(GPT_FEATURES) -- quantize-gpt
# (No $(MAKE) in the recipe below: make runs such lines even for `make -n`, which would train.)
gpt-release: gpt-data
	@if [ "$(GPT)" = 0 ]; then \
		printf '%s\n' 'GPT=0: keeping $(GPT_DIR).'; \
	elif [ "$(GPT)" = 1 ] || [ ! -f $(GPT_DIR)/model.bpk ]; then \
		$(GPT_TRAIN) && $(GPT_QUANTIZE) && \
		cksum data/gpt/train.txt data/gpt/dev.txt > $(GPT_STAMP); \
	elif ! cksum data/gpt/train.txt data/gpt/dev.txt | cmp -s - $(GPT_STAMP); then \
		$(GPT_TRAIN) --from $(GPT_DIR) && $(GPT_QUANTIZE) && \
		cksum data/gpt/train.txt data/gpt/dev.txt > $(GPT_STAMP); \
	elif [ ! -f $(GPT_DIR)/model-q8.bpk ]; then \
		$(GPT_QUANTIZE); \
	else \
		printf '%s\n' 'GPT: its corpus is unchanged, keeping $(GPT_DIR) (GPT=1 retrains it).'; \
	fi

# Releases do not train the GPT (hours): they embed the one trained here, uploaded once to its own
# GitHub pre-release (never "latest", so releases/latest stays the newest cyore) and pinned with
# SHA-256 sums in release/gpt-model.txt, which the release workflow checks (reuse-gpt-in-releases).
GPT_FILES := model-q8.bpk meta.json tokenizer.json
gpt-publish:
	@cd $(GPT_DIR) && for f in $(GPT_FILES); do test -f $$f || { printf '%s\n' "Missing $(GPT_DIR)/$$f: run make release first"; exit 1; }; done
	@set -e; hash=$$(cd $(GPT_DIR) && sha256sum model-q8.bpk | cut -c1-8); \
	tag="gpt-$$(date -u +%Y%m%d)-$$hash"; \
	gh release view "$$tag" > /dev/null 2>&1 || gh release create "$$tag" --target main --prerelease --latest=false \
		--title "GPT model $$tag" \
		--notes "The int8 tiny GPT that cyore releases embed (pinned in release/gpt-model.txt). Not a cyore release." \
		$(addprefix $(GPT_DIR)/,$(GPT_FILES)); \
	mkdir -p release; \
	{ printf '%s\n' '# The int8 GPT every cyore release embeds, written by make gpt-publish (reuse-gpt-in-releases).' \
		'# The release workflow downloads these files from the GitHub release named on the tag line' \
		'# and stops if a SHA-256 differs.'; \
	  printf 'tag %s\n' "$$tag"; \
	  (cd $(GPT_DIR) && sha256sum $(GPT_FILES)); } > release/gpt-model.txt; \
	cat release/gpt-model.txt; \
	printf '%s\n' 'Commit release/gpt-model.txt: the next release embeds this GPT.'

# Asks for requests one at a time and appends checked lines to dataset/human_test.txt.
human-add:
	@$(CARGO) run --release -q -p dataset --bin human-add

# Converts dataset/human_test.txt (validating it) and scores the GPT on it (totals only).
intent-eval-human:
	@$(CARGO) run --release -q -p dataset > /dev/null
	@$(CARGO) run --release -q -p intent $(GPT_FEATURES) -- eval-gpt --set human $(ARGS)

agent:
	@$(CARGO) build --release -p agent
	@printf '%s\n' 'Build complete: ./target/release/cyore'

agent-run:
	@$(CARGO) run --release -q -p agent -- $(ARGS)

# Stage 4: everything from scratch into one file. The build script embeds the int8 router and GPT.
# commands-data first: both models learn from the command dataset (and your learned tools).
release: commands-data
	@$(CARGO) run --release -q -p intent -- train-router
	@$(CARGO) run --release -q -p intent -- quantize-router
	@$(MAKE) --no-print-directory gpt-release
	@$(CARGO) build --profile dist -p agent
	@printf 'Single-file binary: ./target/dist/cyore (%s bytes)\n' "$$(wc -c < target/dist/cyore)"
	@./target/dist/cyore --help | tail -n 1

# Static ARM64 Linux binary without a cross C toolchain: musl ships its own C runtime objects and
# Rust's bundled linker (rust-lld) links them. Needs `rustup target add aarch64-unknown-linux-musl`.
ARM64_TARGET := aarch64-unknown-linux-musl
cross-arm64:
	@rustup target list --installed 2>/dev/null | grep -qx '$(ARM64_TARGET)' || { printf '%s\n' 'Missing target: run rustup target add $(ARM64_TARGET)'; exit 1; }
	@CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld $(CARGO) build --profile dist -p agent --target $(ARM64_TARGET)
	@file target/$(ARM64_TARGET)/dist/cyore

docker-build:
	@docker build --build-arg CRATE=$(CRATE) -t $(IMAGE):local .

docker-run: docker-build
	@docker run --rm $(IMAGE):local

clean:
	@printf '%s\n' 'Cleaning up build artifacts...'
	@$(CARGO) clean
	@printf '%s\n' 'Clean complete.'

check: fmt-check lint test build
	@printf '%s\n' 'All quality checks passed.'
