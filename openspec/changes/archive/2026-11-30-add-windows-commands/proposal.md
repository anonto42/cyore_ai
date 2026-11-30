# Proposal

## Why

`cyore` builds and runs on Windows, but every command the model knows is a Unix tool, so on
Windows almost every request ends in "could not start". Many intents have a real Windows program
that answers the same question (`ipconfig`, `tasklist`, `route`, `netstat`, `nslookup`, `where`,
`systeminfo`, `certutil`, `findstr`); `hostname`, `whoami`, `ping` and `git` exist on both.

## What Changes

- **Translation on Windows**: after a tool proposes a command and before the safety check, the
  agent translates it to its Windows equivalent when one exists, and the user sees and confirms
  the Windows command:

  | Unix | Windows |
  |---|---|
  | `ip addr` | `ipconfig /all` |
  | `ip route` | `route print` |
  | `ss -tuln` | `netstat -an` |
  | `ps aux`, `ps aux --sort=…` | `tasklist` (unsorted; said in the reason) |
  | `pgrep -a NAME` | `tasklist /fi "IMAGENAME eq NAME*"` |
  | `ping -c 4 HOST` | `ping -n 4 HOST` |
  | `getent hosts HOST` | `nslookup HOST` |
  | `which PROG` | `where PROG` |
  | `uname -a` | `systeminfo` |
  | `sha256sum FILE` | `certutil -hashfile FILE SHA256` |
  | `grep -rn TEXT DIR` | `findstr /s /n TEXT DIR\*` |
  | `hostname`, `whoami`, `ping`, `git …` | unchanged |

  Anything else (`ls`, `df`, `free`, …: mostly `cmd` built-ins, which would need a shell) is
  answered with "not available on Windows" instead of a failed start.
- **Safety**: the Windows programs join the allowlist, each with a strict argument rule, because
  several can change things (`ipconfig /release`, `route delete`, `certutil -urlcache`, which
  downloads files). Only the exact read-only forms above are accepted, on every platform. Values
  starting with `/` (a Windows option) are refused for them, as `-` is everywhere.
- `Settings.windows` turns translation on; `main.rs` sets it from `cfg!(windows)`, and tests set
  it on Linux, so the Windows path is tested on every platform.

### Non-goals
- No shell (`cmd /c`, PowerShell), so no `dir`, `type`, `set`, `date`; no built-in replacements
  for them in this change. Not verified on real Windows here (CI builds and tests it).

### Invariants
- Stage 3/4. Nothing runs without `y`; translation happens before `safety::check`, so the Windows
  command is what is checked, shown and run.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `command-agent`: Windows translation.

## Impact
- New `agent/src/windows.rs`; `safety.rs` (allowlist, rules), `agent.rs` (`Settings.windows`,
  translate in `act`), `main.rs`, docs.
