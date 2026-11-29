# Design

No new model math: the network, loss and training loop are unchanged. The change is in the
training distribution, so the measurement plan matters more than the code.

## 1. Measurement plan

| Step | Data looked at | Purpose |
|---|---|---|
| 0 | dev (all 372 after batch 3) with the current model | baseline; batch 3 reported separately |
| 1–3 | dev only | every decision (synonym groups kept, `P_SYNONYM`, grammar lines) |
| 4 | test, once | final report |
| 5 | human totals, if the owner wrote the file | independent report |

Batch 3 is written before step 0 and never edited afterwards (a sentence found to break a rule,
such as a duplicate under two intents, is replaced and the replacement recorded).

Because training samples are random, one seed can mislead (fix-search-folder-phrasing saw a
1.5-point swing). Decisions use the mean of seeds 1, 2, 3 and 42; the shipped model uses seed 42.

## 2. Synonym variants

```rust
pub const SYNONYMS: &[&[&str]] = &[
    &["folder", "directory", "dir"],
    &["folders", "directories", "dirs"],
    &["biggest", "largest"],
    &["smallest", "tiniest"],
    &["newest", "latest"],
    &["computer", "machine", "pc", "system"],
    &["running", "active"],
    &["free", "available"],
    …
];
```

In `vary`, after the existing variants, each word (case-insensitive, never a `{slot}`) that is
in a group is replaced by a different member with probability `P_SYNONYM`. Single words only.

**Safety of a group**: a group is only valid if swapping its members never changes which
command the sentence means. Two checks:

- *Static*: no word may be in two groups, and a validation test lists, for each group, which
  intents' phrasings contain each member, so cross-intent words are visible in review (e.g.
  `drive` appears in both `disk_space` and `block_devices` phrasings, so it is not grouped
  with `disk`).
- *Dynamic*: the existing guarantee still holds — generated training sentences equal to a
  held-out sentence are dropped.

## 3. Grammar fixes

From batch-3 errors, add general lines (a new verb, word order or question form) to the weak
intents, as improve-phrasing-coverage did. Each new line is written as a pattern covering more
than the failing sentence; none may reproduce a held-out sentence.

## 4. Choosing P_SYNONYM

Train with 0 (= today plus grammar fixes), 0.2 and 0.4, four seeds each; keep the value with
the best mean development intent accuracy (ties → mean command accuracy → smaller value).
About 12 trainings × 12 s.

## Risks

- **Synonyms that are not synonyms in context** ("system" in "system memory" vs "operating
  system") could blur intents; mitigated by the review table and by the development numbers.
- **No gain on test**: possible, as in improve-phrasing-coverage (dev rose, test intent did
  not). The result is recorded honestly either way; the remaining lever is sentences written
  by other people.
