# One model, and names copied as typed

## Why

The owner asked to use only one model and to improve it rather than train new ones
(2026-12-12). Cyore already runs one GPT; the Rust + conversations run (`data/models/gpt-rust`,
small, context 1024, 12 epochs, dev loss 1.327) scores better than the embedded one on the
development set (intent 77.1% vs 59.4%, command 55.2% vs 46.7%, int8), so it becomes that one
model, with its conversation context off.

Context is off because a new conversation check shows it hurting: on the dev conversations the
model gets 2% of follow-ups right, and only 26% of requests after an unrelated turn. Looking at
the misses, it nearly always picks the right command and then garbles the name: "same thing but
with Breagroumea.go" gave `readelf -h Zagrea.go`, "repeat that for hiwat-chithou.pdf" gave
`stat hiwat-wouwou.pdf`. A 2.4M-weight model cannot reliably copy a name it has never seen; the
same weakness is most of the gap between intent and command accuracy on single requests.

## What Changes

1. **One model.** `data/models/gpt` is the Rust + conversations model with `turns: false`; the
   previous one is kept as `data/models/gpt-previous` until the owner removes it. The context
   report says why the model sees only the request.
2. **Copy guide.** While the GPT writes a command, every token that starts or continues a word
   of the current request has its probability multiplied by e^B and the distribution is
   renormalised (B = `COPY_BOOST` = 6, chosen on dev; `--copy-boost` in `predict-gpt` and
   `eval-gpt`, 0 = off). The model still decides: it is a nudge that breaks near ties in favour
   of what the user typed. Earlier turns are not copied from. No weights change.
   A **copy lock** finishes a name once started: halfway through one, only tokens that go on
   spelling it may follow; once whole, only the end of the word (not for the program name or
   options). Dev, int8: command 55.2% → 73.8%, intent 77.1% → 78.3%.
3. **Conversation check.** `intent eval-gpt --set dev` also scores the dev conversations:
   follow-ups (dev-only phrasings) and chains, with the first misses printed, so context can be
   turned back on only when it helps.

## Impact

- Code: `intent/src/gpt.rs` (`CopyGuide`, `generate_guided`, `Sampling::copy_boost`),
  `intent/src/gpt_cli.rs` (flag, conversation check), `agent/src/tools.rs` (context report).
- Model: `data/models/gpt` replaced (not in git); `make release` embeds it.
- No new dependency; decoding does one pass over the vocabulary per command token.
