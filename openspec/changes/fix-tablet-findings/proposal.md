# Fix what a first run on a Kali NetHunter tablet found

## Why

Installing and trying v0.17.0 on a tablet (Kali NetHunter, fish shell, aarch64) went wrong these
ways:

1. `install.sh` chose the rc file from `$SHELL`, which in the chroot is Android's `sh`, so the
   PATH line went to `~/.profile` (fish never reads it) and the hint said `export PATH=…`, which
   fish rejects.
2. "which os i'm using" was run as the typed command `which os i'm using`: `i'm` is not one of
   the words that mark a line as English.
3. "wich os i'm using" got "I can't do that": typo correction skips words under six letters, so
   `wich` reached the models unknown. Even spelled right, the router read "which os …" as
   `which_program` (no `{program}`, so nothing to run): `os_info` has only the "am i" word order.
4. "how many tools i have" showed Cyore's own tool overview, and "how many programs i have"
   proposed `nproc`: the installed-software question needs a word like "installed" or "system".
5. "get the ip address of my current device" went to `dns_lookup` (`getent hosts device`, which
   hung), to `security_audit`, or to `block_devices`: `ip_addresses` had no phrasing for the
   address of *this* machine said as "my/this device", so `dns_lookup` read the last word as a
   host name. "devise" (a typo of "device") was taken as that host name.

## What Changes

- `install.sh` uses the shell that started it (its parent process; `$SHELL` when that is not
  zsh, bash or fish) for the rc file, the PATH line and the "run: …" hint (`fish_add_path` in
  fish). `make test-install` covers starting it from fish while `$SHELL` says `sh`.
- Typed-command detection treats a contraction (`i'm`, `don't`) and `im` as English.
- Typo correction fixes a short list of common slips in short words (`wich` → `which`), only when
  the slip is unknown to the model and the correction is known.
- "how many tools i have", "what programs do i have" (`i` right before `have`/`got`, or `i've`)
  ask about installed software (`packages`), never about Cyore's tools.
- Catalog: `os_info` gets the "(which|what) os i am using" word order (contracted to `i'm`/`im`
  by the generator); `ip_addresses` gets "the ip address of my/this (current) device/machine/…",
  so a self word means this machine, not a host to resolve. With "device" now a known word, the
  typo "devise" is corrected to it. The router is retrained; the GPT corpus changes with it.

## Impact

- `install.sh`, `scripts/test-install.sh`, `agent/src/tools.rs`, `agent/src/typo.rs`,
  `agent/src/research.rs`, `dataset/src/catalog.rs`.
- A release after this needs the GPT fine-tuned on the new corpus (`make release`,
  `make gpt-publish`).
