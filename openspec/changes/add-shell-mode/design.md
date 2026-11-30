# Design

- **Command or English?** `CommandTool::claims` (in `tools.rs`): after quoted values are set
  aside (`quoting::extract`), the first word must be exactly an `ALLOWLIST` program or a blocked
  program, the step must not end in `?` or `!` (or in a `.` that is not a path), and no later word
  may be an English word: `FUNCTION_WORDS` (`the`, `is`, `my`, …) or, except after `git`,
  `DATASET_WORDS` (a few words
  the dataset uses after a program name: `who owns …`, `which app uses …`, `free disk space`).
  A test runs every sentence the dataset grammar can produce: when `CommandTool` claims a
  sentence, the sentence's own command must use the same program. So typed-command handling
  cannot take an English request away from the model and turn it into a different program.
  When the rule gets one wrong, you still see the exact command before `y`.
- **Order:** built-ins, shortcuts, `cd`, recon and web prefixes, `CommandTool`, model.
- **Working folder:** the agent keeps `cwd` (and the previous one for `cd -`). `cd` resolves
  `~`, relative paths and `..` with `fs::canonicalize` and accepts only folders. The agent does
  not call `std::env::set_current_dir`: it passes `cwd` to `Runner::run`, and `ProcessRunner` sets
  `Command::current_dir`. That keeps the state explicit and the tests independent of the test
  process's folder. Built-in programs do not use files, so they ignore it.
- **Timing:** only the time inside `Runner::run` counts, not the time you take to answer `y`.
  It is shown in the next prompt when the total is ≥ 2 s.
- **Timeouts:** `timeout_for` looks at the whole checked command. `git clone|fetch|pull|push` →
  `max(--timeout, 300 s)`.
