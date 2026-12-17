# Several tasks in one sentence

## Why

The owner asked for multiple-task handling. Requests were split into steps only at `then` and
`;`. "show disk space and list the files" ran only `df -h`: the router, sure of one task,
dropped the other without a word.

## What Changes

- `steps::task_parts`: the parts of a step at "and", "also", "plus", "after that" and commas
  (a leading "first" dropped); `steps::numbered`: the items of "1. … 2. …" / "1) … 2) …".
- `Agent::tasks_in`: a numbered list is split at its numbers. Otherwise a step that would go to
  the model is split at those words only when every part has two or more words and is a request
  its tool is sure of on its own (at most 6). The run loop then treats each task as a step:
  shown, checked, confirmed, stopping the rest on failure, as before.
- `Tool::sure` / `Interpreter::sure`: the model tool asks its brain; the routed brains ask the
  router alone (milliseconds: the GPT never runs for this); a GPT-only brain says no, so
  `--brain gpt` keeps one request whole. Specific tools that claim a part are sure.
- With several steps, the plan is shown first and a summary (ran, answered, skipped, failed,
  not run) after the last.
- Help and README.

## Impact

No safety change: every task goes through the same check and needs its own y.
