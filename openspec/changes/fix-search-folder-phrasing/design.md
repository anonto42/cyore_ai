# Design

No new math: same model, loss and training loop. Only the training sentences change.

## Decision: one general grammar line

`do: (search|scan) [the] {dir} [folder] for [the (word|text|string)] {text}` expands to 32 phrasings
(2 verbs × optional "the" × optional "folder" × 4 target forms), each with `do:` wrappers ("please …", "can you …"), filled
with training slot values. The generator already skips any sentence equal to a held-out one.

- **Why general, not the probe sentence**: the problem is a word order, not the word `src`;
  one line covering two verbs and the optional "the word" teaches the order.
- **Why not `grep`/`check`**: `grep` mirrors a test sentence (see proposal non-goals);
  `check {dir} for …` is ambiguous with other intents ("check disk space").
- **Overlap with dev**: the development sentence "search {dir} for {text}" has the same shape,
  so the development score for it becomes optimistic. That sentence was already correct
  before the change (path-shaped folder), so the before/after development numbers stay
  comparable; noted in the record.

## Verification

1. Before: development 94.4% intent / 92.5% command (current model, seed 42).
2. After: regenerate, retrain, `intent eval --set dev`; must not drop.
3. Probes (written during this work, not held-out): "search src for TODO", "search docs for
   TODO", "search notes for TODO", "scan vendor for fixme", "please search the scripts folder
   for the word main" should give `grep -rn <text> <dir>`, and "search for TODO in src" and
   "search this folder for *.png files" must keep working.
4. Quantize (int8 within 1 point of f32, as the packaging spec requires), rebuild `cyore`.
5. One test look at the end, recorded.
