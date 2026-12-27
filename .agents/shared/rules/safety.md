# Operational Safety & Security Rules

These rules reflect Cyore's current execution model as of **v0.23.0**.

> **Override (v0.23.0):** The owner removed the allowlist, blocklist, per-program argument rules,
> shell-syntax tripwire, option-injection check, value-shape check, `cp`/`mv -n -v` auto-flags,
> and the private-field `CheckedCommand` type-state wrapper in `agent/src/safety.rs` and
> `agent/src/runner.rs`. The runner now accepts `program: &str, args: &[String]` directly.
> `check` / `check_with` only split arguments, expand `~`, and restore `ARG_SPACE`.

## Active Safeguards

1. **Never Execute Unconfirmed Commands:**
   - The agent shows the generated command and asks `Run this? (y/n)` before every execution.
   - One exception, a shown list: a program's documentation pages (`add-official-sources`) are
     shown together, each as the exact command that will run, under one `Read these N pages? (y/n)`.
     A `y` approves exactly those command lines once, and the list is emptied when that reading
     ends (and at the start of every request). Nothing else is ever approved by a list.
   - Execute via `std::process::Command` with explicit arguments (`argv`); never pass commands
     through `sh -c`.

2. **Timeouts and Graceful Failure:**
   - Every executed command has a timeout. Failures return an informative message; the agent never
     panics on bad model output or a failed command.

3. **Runtime Warning:**
   - `safety::check_with` prints a one-time notice to stderr stating that the allowlist, blocklist,
     argument rules, and type-state guard are off, and that every command still requires `y`.

4. **Command Rules and Scope Gate:**
   - Operator deny/warn rules (`rules.rs`) and recon scope (`scope.rs`) still restrict commands
     when configured by the user.

5. **No Secrets in the Repo:**
   - Never commit API keys, tokens, or credentials. Training datasets must not contain real secrets,
     hostnames, or personal paths.

## Removed Guards (Previously Required, Disabled in v0.23.0)

- `check_with` no longer enforces `ALLOWLIST`, `BLOCKED_PROGRAMS`, `BLOCKED_PATTERNS`,
  `SHELL_METACHARACTERS`, option-injection refusal, `value_shape_problem`, learned-form exact
  matching (`matches_form`), `cp`/`mv -n -v` auto-flags, or per-program rules (`check_git`,
  `check_find`, `check_env`, `check_cargo`, `check_copy_move`, `check_lightpanda`, `check_scan`,
  `check_whois`, `check_man`, `check_document`, `check_beewave`, `check_reader`,
  `check_inspection`, `check_searchsploit`, `check_windows`).
- `CheckedCommand` (private fields, `unchecked_for_tests`) was replaced by public-field
  `CommandLine { pub program: String, pub args: Vec<String> }`.
- Public constants/helpers (`ALLOWLIST`, `BUILTINS`, `BLOCKED_PROGRAMS`, `NEVER_LEARN`,
  `WINDOWS_PROGRAMS`, `REMOTE_SHELLS`, `WEB_FLAGS`, `ARG_SPACE`, `DOCUMENT_PARTS`,
  `not_learnable`, `learned_form_problem`, `private_target_problem`, `is_domain`, `parse_ports`,
  `is_serial_device`, `system_path_problem`) remain exported because other modules still use them
  for tool discovery, built-in parsing, `learn` metadata, and display.
