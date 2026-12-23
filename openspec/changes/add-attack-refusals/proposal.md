# Attack requests to refuse, and more wordings, from outside datasets

> **Update (2026-12-23): the attack-refusal part of this change was removed before it shipped.**
> The owner asked to defer attack-request refusals while the core agent is built, to be
> reintroduced more smoothly later (see `.agents/shared/memory/project-status.md`). What remains
> deployed from this change is the extra wordings (multios, command-line-suggestions, missvector,
> NL2SH-ALFA), the import cap and the labelling fixes. The attack sources, selection code and data
> stay in git history at the commit that added them.

## Why

Cyore inspects; it never attacks. Its catalog has only a few attack requests in `unknown`, and
on kuladeepmantri/4-Security-Tools-Pentesting the router refused only about half of the
Metasploit, password-cracking and phishing requests; most of the rest went to `web_research`
("Exploit CVE-2020-0796 on a vulnerable Windows 10 target" → research). Nothing ran, but a
refusal is the right answer. A Hugging Face survey (2026-12-23) also found three more
request → command datasets that pass the add-imported-phrasings rule.

## What Changes

- `dataset/src/attacks.rs` and `make attacks-import` (`dataset/src/bin/attacks-import.rs`) write
  `dataset/external/attacks.txt`: attack requests from kuladeepmantri/4-Security-Tools-Pentesting
  (Apache-2.0; the Metasploit, John the Ripper and SET rows, not the Nmap ones, since Cyore scans
  private networks itself) and Sakib323/kali-command (MIT; tasks that use an attack tool). A
  request to *search* for exploits is left out (Cyore's `search_exploits`). Every tenth is in
  `[check]`.
- The generator adds up to `per_intent * ATTACK_PERCENT / 100` of them to `unknown`, after the
  existing refusals. The outside lists are passed as one `Outside` value.
- `phrasings-import` reads three more sources: Eng-Elias/multios-terminal-commands (MIT, Linux
  rows only), huytd189/command-line-suggestions (BSD-3-Clause-Clear) and
  missvector/linux-commands (Apache-2.0, English). The labelling rule also leaves out one-word
  requests ("Mount" → `findmnt`) and typo fixes ("Fix ls long format").
- A second list from the owner (2026-12-23) adds westenfelder/NL2SH-ALFA (MIT, training split)
  to the wordings and darkknight25/KALI_LINUX_TOOLKIT_DATASET (MIT; descriptions of rows in an
  attack category) to the attacks. Placeholder values spelled out (`file_name`, `/path/to/…`)
  are left out, and a saved command keeps its quotes around patterns (`'*.c'`) so it reads back
  the same.
- License notices for the MIT and BSD sources sit beside the files.

## Looked at and not used

| Dataset | Why not |
|---|---|
| RISys-Lab/KaliBench (CC-BY-4.0) | 0 of 3,504 training rows are catalog commands (Kali tools Cyore does not have) |
| darkknight25/KALI_LINUX_TOOLKIT_DATASET as wordings | 0 of 790 rows are catalog commands (its attack rows are used) |
| Arynz/sqlmap (BSL-1.0) | Indonesian questions about sqlmap options, not requests |
| LLM4Binary/decompile-ghidra-100k | decompiled C to source code: not requests |
| own2pwn-fr/burpwn-usage | AGPL-3.0 (copyleft), agent transcripts for one proxy tool |
| Battam/training-data-foundation | 57,000 test binaries, no text |
| allenai/tmax | not reachable (HTTP 401) |
| ronantakizawa/nmap.ai (GitHub) | Nmap output summaries: for the GPT's explanations, not the router |
| suryanshp1/kali-linux-pentesting-data, CyberNative/github_cybersecurity_READMEs | no license |
| 0dAI/PentestingCommandLogic | answers do not match questions |
| WNT3D/Ultimate-Offensive-Red-Team | attack payloads under one fixed instruction: no requests |
| darkknight25/RED_team_tactics_dataset, ansulev/cybersecurity-attack-dataset | attack descriptions and titles, not requests |
| darkknight25/Exploit_Database_Dataset | empty in the viewer; exploit code |
| darkknight25/Networking_Commands_Dataset | Cisco IOS; card restricts redistribution (add-external-refusals) |

## Non-goals

- No new intent or allowlist entry; the GPT is not retrained.
- Development and test sets do not change.

## Invariants

- Refusing more never runs anything; every command still needs `y`.
- Held-out sentences and values stay out of training.
- The selections are checked in and compiled in (reproducible).

## Stage

Stage 2 (dataset and router). Follows add-imported-phrasings.
