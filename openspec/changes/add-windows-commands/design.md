# Design

- `windows::translate(command) -> Translation { Same | To(String, Option<note>) | Unavailable }`,
  a pure function over the proposed command string (words split on whitespace; `ARG_SPACE` is
  used for the one argument with spaces, the `tasklist` filter).
- `Agent::act`: when `settings.windows`, translate first; `Unavailable` → "`<cmd>` is not
  available on Windows" (counts as a failed step, nothing runs); `To` → continue with the new
  command (note appended to the reason).
- Argument rules (`safety.rs`), exact shapes only: `route [print]`, `ipconfig [/all]`,
  `netstat [-an]`, `tasklist []` or `[/fi, "IMAGENAME eq NAME*"]` (NAME: letters, digits,
  `._-`), `systeminfo []`, `nslookup [HOST]` (domain or IPv4), `where [PROG]`
  (letters, digits, `._-`, not starting with `-` or `/`), `certutil [-hashfile, FILE, SHA256]`,
  `findstr [/s, /n, TEXT, PATTERN]` (TEXT and PATTERN not starting with `/`).
