# Broaden the research topic vocabulary

## Why

`web_research` was the single worst intent on the development set: **0 of its 6 dev sentences were
classified correctly by either brain** (they scattered to `file_info`, `unknown`, `about_cyore`,
`dir_size`, `which_program`, `cpu_info`, `virus_scan`, `git_status` …), even though overall dev
accuracy was ~93%. The headline number hid a whole intent the model had not learned.

The cause is a textbook memorisation-vs-generalisation failure. Training fills the `{topic}` slot
from the **train** pool and dev/test fill it from the **test** pool (values never seen in training).
The train pool was 24 tokens, *all* brands and consumer subjects (`facebook`, `instagram`,
`bitcoin`, `canva`, `chatgpt`, `gardening` …). So the model learned `web_research = {those specific
tokens}` rather than the wording, and fell apart the moment the topic was an unseen token
(`mastodon`, `figma`, `ethereum`, `budgeting`, `quora`).

The fix is to make the training vocabulary varied enough that the only stable signal left is the
phrasing ("research / find out about / learn about / how does X work"), whatever X is.

## What Changes

- **Widen the `{topic}` training pool** from 24 brand tokens to ~52, adding a broad spread of real
  research subjects — science, places, history, hobbies and ideas (`astronomy`, `volcanoes`,
  `egypt`, `renaissance`, `meditation`, `chess`, `philosophy`, `archaeology`, `economics`,
  `cosmology` …). None is an allowlist program name (so the `web_research` vs `which_program`
  boundary — "how do I use git" stays a tool question — is unchanged), and none appears in the
  held-out topic pool (dev and test stay unseen). Single-word only, per the template contract.
- Nothing else changes: no new intent, no phrasings copied from held-out sets, no architecture or
  safety change, same seed → same dataset and model.

### Non-goals

- No changes based on test or human errors; the human test set is never read
  (`.agents/shared/rules/evaluation.md`). The dev weakness this fixes was written before the intent's
  phrasings (add-web-research) and has not driven a change before.
- No change to the held-out (`test`) topic pool, so dev/test values stay unseen in training.

## Impact

- Affected specs: `command-dataset` (ADDED: research topic vocabulary breadth).
- Affected code: `dataset/src/catalog.rs` (`topic` train pool).
- Regenerated data and the embedded model change on the next `make release`.
- Measurement: development accuracy (both brains) before/after; the test set is the owner's one
  look to record in `project-status.md`. No new dependencies.
