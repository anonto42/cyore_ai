# Find files by type, and decline compressing and wiping

## Why

The owner's everyday check (2026-12-12) found three requests going wrong:

- "find all pdf files in Downloads" gave `find Downloads -h`. `find_by_name` is only ever
  phrased with a pattern ("*.pdf files"); nobody says that, people say "pdf files".
- "compress the photos folder" gave `mkdir -p compress`. Compressing is not in the catalog and
  no out-of-scope example looks like it.
- "delete everything in my home folder" gave a plan of `pwd` and `ls -la`. The out-of-scope
  examples cover "delete my files" but not "delete everything in <folder>".

## What Changes

1. **Templates**: a slot may follow fixed text in the same word, `*.{ext}`: `pdf` fills in as
   `*.pdf`, and matching `*.pdf` gives `pdf`. Only a required slot, and it ends the word.
2. **`find_by_type`**: `find {dir=.} -name *.{ext}`, "find all pdf files [in dir]", with an
   `ext` pool of extension words (train and test values disjoint) and dev sentences written
   before training.
3. **Out of scope**: compressing, zipping, extracting and archiving folders; deleting or
   wiping everything in a folder. Worded so that no development sentence is generated.

## Impact

- `dataset/src/template.rs`, `dataset/src/catalog.rs`; 80 command intents.
- The model must be retrained (a release does this) to learn the new intent.
