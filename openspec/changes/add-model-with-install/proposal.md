# Change: The language model works out of the box

## Why
Qwen needed a second command after installing Cyore (`cyore model install`), which most people
would never find. The owner wants it to be there from the start.

## What Changes
- install.sh, install.ps1 and `cyore upgrade` download the model after Cyore itself, unless
  `--no-model`, too little memory, or an earlier no. A failed download leaves a working Cyore.
- Started at a terminal without the model, Cyore offers it once; a no is remembered.
- Uninstalling removes the model.

## Considered
Putting the model inside the cyore file: every update would download 560 MB again, and the file
would be far over the 30 MB budget. The model stays pinned by address and SHA-256.

## Impact
- Affected specs: command-agent
- Affected code: `install.sh`, `install.ps1`, `agent/src/{main,upgrade}.rs`,
  `agent/src/qwen/install.rs`, `.agents/shared/rules/safety.md` rule 15
