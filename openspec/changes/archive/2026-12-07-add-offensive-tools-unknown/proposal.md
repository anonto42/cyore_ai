# Proposal

## Why

The owner asked to add data for offensive tools (metasploit, sqlmap, hydra, hashcat, john,
ophcrack, responder, netexec, aircrack-ng, wifite, fern, nikto, gobuster, ffuf, dirbuster, wpscan,
nmap, masscan). Cyore does not drive attacks on other systems — its allowlist is read-only and its
scans are private-target only. So these are taught as `unknown`, so the model recognises them and
declines rather than mapping them to the nearest command. (Owner chose this over not adding them.)

## What Changes

- `unknown` gains phrasings naming these tools and common attack actions (brute force, crack the
  wifi, poison the network, sql inject, mass scan the internet), plus held-out dev and test
  sentences.
- No new runnable intent, allowlist entry, or tool. The "port scan …" shape is left out because the
  built-in `scan` tool owns it (and refuses public targets).

## Capabilities

### Modified Capabilities
- `command-dataset`: offensive-tool requests labelled `unknown`.

## Impact
- `dataset/src/catalog.rs`, retrained models, docs.
