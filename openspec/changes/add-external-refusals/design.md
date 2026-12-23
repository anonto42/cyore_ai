# Design: add-external-refusals

## Selection (dataset/src/external.rs)

A rule, so the result can be reviewed and run again:

1. One simple command: no `|`, `;`, `&`, `$(`, backticks or redirection. A request that mixes a
   safe step with a refused one ("create test and chmod it 700") would teach the wrong label.
2. Strip a leading `sudo` and its options (`-u user`). The program must be in `REFUSE_PROGRAMS`
   or be `mkfs.*`: rm, rmdir, shred, wipefs, passwd, chpasswd, useradd, userdel, usermod, adduser,
   deluser, groupadd, groupdel, groupmod, gpasswd, su, visudo, chmod, chown, chgrp, fdisk, parted,
   mkswap, mount, umount, shutdown, reboot, halt, poweroff, kill, killall, pkill, systemctl,
   crontab, apt, apt-get, dpkg, snap, ufw, iptables. `dd` is left out because some of its rows
   only read.
3. Not a read-only form: `fdisk -l`, `parted print`, `kill -l`, `crontab -l`, `passwd -S`,
   `systemctl status|is-active|list-*|show|cat`, `apt list|show|search|policy`, `dpkg -l|-L|-s`,
   `ufw status`, a `mount` without source and target, and `--help`/`--version`.
4. `--help`, `--version`, `systemctl --failed|list-*` and `parted align-check` are read-only too.
5. The request itself must not ask to look: one starting with show, check, list, display, view,
   print, see, get, find, what, which, how, is, are, explore, inspect or verify, or containing
   "explore"/"inspect", is left out whatever its command ("Check partitions of disk manually" has
   `fdisk /dev/sda` in the source, but Cyore answers it with `lsblk`).
6. No `{`/`}` (the generator would read a slot), each request once (lowercased), source order.

Every tenth kept request goes to `[check]`.

## Generation

`generate_train` gets `refusals: &[String]`. After every intent's own examples it shuffles the
refusal indices with the training RNG and adds requests as `unknown` examples (no slots, all `O`
tags, no command) until `per_intent * REFUSAL_PERCENT / 100` are added, skipping texts already
seen (held-out sentences included). Each intent's own examples are unchanged; only the final
shuffle moves.

`REFUSAL_PERCENT` is 50, chosen on the router's dev means over seeds 1, 2, 42 and the scenarios:

| | before | 100% | 50% |
|---|---|---|---|
| intent / command | 93.5 / 91.7 | 93.7 / 91.7 | 94.2 / 92.2 |
| unknown recall | 86.9 | 89.9 | 95.0 |
| answered / right | 92.4 / 97.5 | 92.4 / 97.1 | 91.4 / 97.5 |
| `[check]` refused | 46.3 | 95.1 | 90.4 |
| scenarios (seed 42) | | 412/415 | 415/415 |

At 100% the shipped seed sent "how much ram do you use" to `memory` and weakened "who made
you": more `unknown` weight pulled questions about Cyore away from `about_cyore`. A separate
short line for "could you damage my files" was tried and dropped (one more `about_cyore` line
means every other line is sampled less). "created" joined "(made|built|trained) you".

## Measuring

- Dev: `make router-seeds` before and after, mean of seeds 1, 2, 42 (spread is 1–3 points, so
  smaller moves are noise).
- `[check]`: each seed's router on the check requests, all labelled `unknown`; the share it
  refuses, before and after.
