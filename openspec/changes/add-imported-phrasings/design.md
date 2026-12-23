# Design: add-imported-phrasings

## Labelling (dataset/src/imported.rs)

1. `clean_request`: quotes around words are removed (`a file named "report.txt".` →
   `a file named report.txt.`), spaces collapsed.
2. `clean_command`: split like a shell (quotes kept together, then removed); `None` for shell
   syntax (`| ; & > < ` \`), an unquoted glob (`*`, `?`: a shell would expand it, Cyore would not),
   `$`, or a quoted value with a space (a template slot is one word).
3. Every catalog intent with a real command (not `unknown`, not `cyore …`) is tried with
   `Template::matches`. For each match, every slot value must pass `value_fits` (counts are
   digits, extensions short words, no placeholder word such as "directory" or "file") and be
   exactly one token of the tokenized request; that token is tagged `B-<slot>`.
4. Exactly one intent may pass; several is ambiguous and the row is left out.

## Import

Sources are fixed in the importer (dataset, revision, license, local file, column names). Rows
are labelled in source order; a request seen again with the same command is a duplicate, with a
different command a conflict (both left out). Every tenth kept row goes to `[check]`.

## Generation

`generate_train(…, imported, refusals, rng)`: after every intent's own examples, each intent's
imported examples are shuffled with the training RNG and added until `per_intent`, skipping
texts already seen (held-out sentences, and sentences the grammar already made). `main` drops
imported rows whose slot values are held-out values before that, and prints the count.

## Measuring

Router dev means over seeds 1, 2, 42 before and after, plus each seed's intent and command
accuracy on the `[check]` rows (outside wordings never trained on), and on the refusal
`[check]` rows (to see the refusals hold).
