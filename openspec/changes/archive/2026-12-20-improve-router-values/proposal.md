# Router values, and comparing routers fairly

## Why

"count the words in notes.txt" was `wc -l`, "ping example.com 3 times" sent 4 pings, and
"search for hello in notes.txt" lost the word. Trying fixes showed two problems with how routers
were judged: the local router that `make scenarios` tested was older than the one releases train
(v0.14.0 and v0.14.1 shipped one that proposes `sha256sum notes.txt` for "print notes.txt"), and
one training run is one draw, so a single run's scenarios moved by chance with every catalog
change.

## What Changes

- **Fair comparisons:** the router's `meta.json` records a fingerprint of the data it learned
  from; `make scenarios` regenerates the data and stops when they differ or the int8 file is
  older. `make router-seeds` trains several seeds and prints the mean development scores.
- **Catalog:** `count_words` (`wc -w {file}`); `ping -c {count=4} {host}`; everyday search words;
  more plain names for "files named X"; the short forms of list_files, find_by_name and
  show_file as their own first lines; "shutdown" in one word among the refusals.
- **Agent:** a request is spread over several values only when they are files or folders.

## Impact

- `dataset/src/catalog.rs`, `dataset/src/validate.rs` (test), `intent/src/router/store.rs`,
  `intent/src/router_cli.rs`, `agent/src/agent.rs`, `agent/tests/scenarios.rs`, `Makefile`,
  `scripts/router-seeds.sh`. Releases retrain the router in CI; the GPT is unchanged.
