# Show the GPT's commands and explanations only when they can be trusted

## Why

The router answers about 85% of requests; the GPT gets the rest. On the development set its
commands for those were right 17 of 29 times at confidence 0.9 or more, 5 of 22 between 0.7 and
0.9, and 0 of 5 below 0.7, yet every one was proposed ("open the pod bay doors" → `ip route` at
0.71, a scenario known gap). Its explanations of output are worse: only 79 of 320 development
replies use only numbers from their output ("3G free out of 3G, so it is 3% full"), and the agent
showed any reply it was sure enough of. A GPT fine-tuned on the current corpus (2026-12-20) did
not change this: commands equal, routed pair one sentence worse, explanations 70 vs 76 shown.

## What Changes

- A GPT command for a request the router passed on is proposed only at confidence 0.9 or more;
  below, Cyore says it is not sure (`GPT_COMMAND_SURE`).
- An explanation is shown only when every number in it is in the output (the evaluation's own
  `faithful` check); otherwise Cyore says it can't explain the output reliably, instead of passing
  the question on to the command brains.
- `intent eval-routed` prints what the GPT answered (by confidence); `intent eval-gpt` prints how
  many explanations would be shown.
- The fine-tuned GPT is not adopted; the published one stays.

## Impact

- `agent/src/tools.rs`, `intent/src/router_cli.rs`, `intent/src/gpt_cli.rs`,
  `agent/scenarios/plain.txt` (the known gap is now a case).
