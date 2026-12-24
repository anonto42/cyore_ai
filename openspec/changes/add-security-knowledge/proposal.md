# Built-in security knowledge, quoted with its source

## Why

The owner wants Cyore to know security frameworks (OWASP, NIST, MITRE ATT&CK). The GPT has 2.4
million weights and cannot hold them: taught Rust help, it answered trained questions with
nonsense. Cyore already answers from documents it has read by quoting the best section
(`library.rs`). The same idea works for reference text that ships with it.

## What Changes

- `make knowledge-import` writes three checked-in files, `agent/knowledge/*.md`, from downloads:
  MITRE ATT&CK Enterprise 20.1 (official), NIST CSF 2.0 (official reference tool export) and
  AYI-NEDJIMI/owasp-top10-en (Apache-2.0, OWASP Top 10 2021).
- `agent/src/knowledge.rs`: "what is phishing", "how do I prevent sql injection", "T1566",
  "what does nist say about backups" are answered with the matching section and its source.
  `knowledge` lists the sources and their licenses.
- Text is quoted, never generated, and never proposes or runs a command.

## Not used

- AYI-NEDJIMI/nist-csf-en: says CSF 2.0 but lists 43 categories (2.0 has 22), some from 1.1
  (`ID.BE`, `PR.IP`), some that never existed (`PR.SL`, `PR.MO`).
- ismailtasdelen/mitre-attack-techniques-qa: rewritten text, Parquet only; MITRE's own is better.

## Invariants

- Nothing runs without `y`: this tool only says things.
- No catalog request changes its answer (tested against every catalog sentence).
- Small binary: about 1 MB of text, no new crate.

## Stage

Stage 3 (agent).
