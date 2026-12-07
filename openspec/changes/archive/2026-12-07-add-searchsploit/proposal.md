# Proposal

## Why

The owner asked to add data for SearchSploit, a Kali tool that searches a local, offline copy of
Exploit-DB. It is passive reconnaissance (like the whois and shodan tools already present): it
prints matching exploit titles and paths and reaches nothing on the network.

## What Changes

- One intent `search_exploits` → `searchsploit {exploit_term}`, where the term is a software name
  or a CVE id (one value pool, because "find exploits for X" is worded the same for both).
- The agent rewrites a CVE-shaped term to `searchsploit --cve <id>` (`searchsploit_cve`), which
  uses Exploit-DB's indexed CVE field; a plain name stays a plain search. This is deterministic,
  not left to the model, which cannot tell the two apart.
- Safety `check_searchsploit`: only the search and output flags; the flags that open an exploit in
  a pager (`-x`), copy or download a file (`-m`, `-p`) or update the database (`-u`) are refused.
- `explain` lines and a `help searchsploit` topic. No exploit is fetched, opened or run.

## Capabilities

### Modified Capabilities
- `command-dataset`: exploit-search intent and value pool.
- `command-agent`: searchsploit search-only rule and the CVE rewrite.

## Impact
- `dataset/src/catalog.rs`, `agent/src/{safety,explain,help,tools}.rs`, retrained models, docs.
