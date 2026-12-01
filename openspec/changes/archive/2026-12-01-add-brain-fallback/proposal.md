# Proposal

## Why

"search for TODO in src" failed with the default brain: the transformer wrote the right
template but found no search word, while the joint model answered correctly. Only 8 of the 150
`search_text` training sentences had that shape, and "grep src for X" / "look in src for X" were
not in the grammar at all.

## What Changes

- Grammar: `grep [in|through] {dir} for {text}` and `look in|inside|through {dir} for {text}`.
- Generator default `--per-intent` 150 → 300 (`unknown` 600): every shape is seen more often.
- `FallbackInterpreter`: the chosen brain reads first; if it makes no command (unsure, missing
  value), the other built-in brain is asked and the reason says "answered by the <brain>". A
  "not supported" (unknown) from the first brain is never overruled. Only when both brains are
  built in and no `--model DIR` is given.
- Both brains retrained (seed 42) and quantised. Decided on development data: the pair
  transformer → joint is best there (intent 95.2%, right command 92.3%).

### Known result (recorded, not hidden)
- Test, one look at the end: joint 68.7% / 66.3%, transformer 65.7% / 66.9%, the default pair
  67.5% / 67.5%. The `Quality targets` requirement (default brain ≥ 70% test intent) is
  therefore NOT met after this change; it was met at v0.8.0. The target is not lowered and the
  choice is not changed because of the test result (evaluation.md); the owner decides next steps.

## Capabilities

### Modified Capabilities
- `command-agent`: brain fallback.
- `command-dataset`: training examples per intent.

## Impact
- `dataset/src/{catalog,main}.rs`, `agent/src/{tools,main}.rs`, retrained models, docs.
