# New ways of asking, from outside datasets

## Why

The router scores about 92% command accuracy on its own development set, but only about 62% on
real requests written by other people (emirkaanozdemr/bash_command_data_6K and
aelhalili/bash-commands-dataset, measured on rows it never trained on). The catalog's grammar
cannot foresee every wording ("Display the current disk usage of each mounted filesystem in
human-readable form"). Public request → command datasets hold many such wordings, but their
labels are often unusable for Cyore: pipes and globs that need a shell, programs Cyore does not
run, and made-up values ("Display contents of a file" → `cat file.txt`).

## What Changes

- `dataset/src/imported.rs`: a labelling rule that keeps a row only when its command, with
  quotes removed as a shell would, is exactly one catalog template (one intent, its slots from
  `Template::matches`), and every slot value appears word for word, once, in the request. Shell
  syntax, unquoted globs, quoted values with spaces, placeholder words used as values
  ("directory"), made-up values and requests given two different commands are left out, each
  with a reason.
- `make phrasings-import` (`dataset/src/bin/phrasings-import.rs`) writes the rows that pass to
  `dataset/external/phrasings.txt` (`request<TAB>command`, checked in, with sources, revisions
  and licenses in its header; every tenth row in `[check]`). The MIT license of
  aelhalili/bash-commands-dataset is kept beside it.
- The generator labels the `[train]` rows again from the current catalog and adds each once to
  its intent (at most `--per-intent` per intent), leaving out any row that equals a held-out
  sentence or uses a held-out slot value.

## Non-goals

- No new intent, program or allowlist entry: only wordings for commands Cyore already has.
- The GPT is not retrained here.
- Development and test sets do not change.

## Invariants

- Labels come from the catalog, never from the outside data's own judgement.
- Held-out sentences and slot values stay out of training (the generator's disjointness checks).
- Reproducibility: the selection is checked in and compiled in.

## Stage

Stage 2 (dataset and router). Follows add-external-refusals.
