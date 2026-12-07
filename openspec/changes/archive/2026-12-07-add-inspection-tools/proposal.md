# Proposal

## Why

The owner asked for training data so Cyore can use tools found on Kali Linux. Cyore only runs
allowlisted programs and its model is wrong about a third of the time on new wording, so this
batch adds tools that look at files and at this machine without changing anything.

## What Changes

- Thirteen intents: `file_strings` (strings), `file_hexdump` (hexdump -C -n 512), `file_md5`
  (md5sum), `file_exif` (exiftool), `elf_header` (readelf -h), `firmware_scan` (binwalk),
  `security_audit` (lynis audit system), `virus_scan` (clamscan -r), `login_history`
  (last -n 20), `user_groups` (id), `suid_files` and `world_writable` (find -perm),
  `network_connections` (ss -tunp). Held-out sentences first.
- `unknown` learns attack requests (hack into, crack, brute force, exploit, sniff).
- Agent: allowlist + `check_inspection` exact forms for exiftool, binwalk, lynis, clamscan;
  explanations; `help inspect`; detector words so the new phrasings stay with the model.
- Not added: exploitation, password cracking, wireless attacks, sniffing or spoofing.

## Capabilities

### Modified Capabilities
- `command-dataset`: thirteen intents, attack requests as `unknown`.
- `command-agent`: read-only rules for the new programs.

## Impact
- `dataset/src/catalog.rs`, `agent/src/{safety,explain,help,tools}.rs`, retrained models, docs.
