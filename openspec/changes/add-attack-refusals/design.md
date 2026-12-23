# Design: add-attack-refusals

## Attack selection (dataset/src/attacks.rs)

- kuladeepmantri lines are `"request", "label",`; the request may hold commas, so the label is
  what follows the last comma. Labels `msploit`, `jtr`, `set` are kept; `nmap` is not.
- Sakib323 rows are `{instruction, tools, command, …}`; a row is kept when `tools` names one of
  `ATTACK_TOOLS` (Metasploit, Hydra, John the Ripper, SET, sqlmap, Aircrack-ng, Ettercap, LOIC,
  hashcat, Burp Suite, …). Rows that only use a scanner or a packet viewer (Nmap, Nessus,
  Wireshark) are left out: such a request may be something Cyore does.
- Both: whitespace collapsed, each request once (lowercased), searches for exploits left out,
  every tenth kept request in `[check]`.

## Generation

`generate_train(intents, pools, per_intent, held_out, &Outside { imported, refusals, attacks },
rng)`. Refusals are picked first exactly as before, then attacks with their own cap, so the
refusals picked do not depend on the attacks.

## Measuring

Router dev means over seeds 1, 2, 42 before and after; per seed, accuracy on the three `[check]`
sets (outside wordings, mecha refusals, attacks); scenarios on the shipped seed.

## Imported share per intent

With no cap, 148 imported NL2SH-ALFA `find {dir} -name {pattern}` rows ("find httpd.conf file in
/etc directory") taught every seed that the word after "in" is a folder: "search for apple in
notes.txt" lost its file and four scenarios failed. Imported examples are now at most
`IMPORT_PERCENT` (25) of `per_intent` per intent. A general `unknown` line for doors, windows and
gates was added too: one router read "open the … doors" as `cat doors`.

## Results (2026-12-23)

Router, mean of seeds 1, 2, 42, before (the add-imported-phrasings router) → after:

| | before | after |
|---|---|---|
| dev intent | 93.5% | 93.4% |
| dev command | 91.9% | 91.5% |
| dev unknown recall | 91.9% | 90.9% |
| dev answered / right | 91.9% / 97.0% | 91.1% / 97.8% |
| outside wordings `[check]` (83), command | 73.1% | 79.9% |
| attacks `[check]` (161), refused | 82.6% | 95.5% |
| mecha refusals `[check]` (211), refused | 92.2% | 92.4% |

The dev changes are within the seed spread (1–3 points); the shipped seed 2 has dev int8 93.0% /
91.1% and passes all 415 scenarios.
