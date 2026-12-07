# Proposal

## Why

The owner wants Cyore's terminal screen to work like Claude Code's: actions shown as named tool
calls, a permission box with a menu, a spinner while working, long output folded, slash commands
and a rounded input box. Cyore keeps its own name and colours; only the layout and the way it
works follow Claude Code.

## What Changes

- **Tool calls**: a proposal is shown as `● Shell(df -h)` (or `Web(…)`, `Scan(…)`, `Whois(…)`)
  with a one-line description from `explain.rs` and Cyore's reason, dimmed.
- **Permission box** (at a terminal): a rounded box with the command and a menu `❯ 1. Yes /
  2. Explain it first / 3. No`, chosen with ↑/↓ and Enter, a number, `y`/`n`, or Esc (= No).
  Explain shows the explanation and asks again. No "don't ask again": every command is chosen.
  Without a terminal (pipes, tests) the question stays a line: `Run this? (y/n, ? explains)`.
- **Spinner**: `✻ Working… (Ns · esc to stop)` on stderr while a command runs; Esc stops a
  running process (it is killed and reported as stopped).
- **Folded output** (at a terminal): command output longer than 12 lines shows its first 10 and
  `… +N lines (/output to see all)`; `/output` prints the last output in full. Reports, help and
  piped output are never folded.
- **Slash commands**: `/help [topic]`, `/status`, `/clear`, `/history`, `/output`, `/shortcuts`,
  `/exit`; `?` alone lists keyboard shortcuts and slash commands.
- **Input box**: rounded (`╭─╮ │ > … │ ╰─╯`) with a footer `? for shortcuts` and, right-aligned,
  the folder, branch and timing.

### Invariants
- Nothing runs without an explicit "Yes"; Esc and every other key mean No.

## Capabilities

### Modified Capabilities
- `command-agent`: Claude Code-style screen.

## Impact
- `agent/src/{ui,agent,editor,runner,explain,help,main}.rs`, docs.
