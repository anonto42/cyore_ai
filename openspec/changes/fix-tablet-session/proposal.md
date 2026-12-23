# Fix what a second session on the Kali tablet found

## Why

Using v0.18.0 on the tablet (Kali NetHunter, aarch64, full-screen view) went wrong these ways:

1. After the window got narrower (rotation, the on-screen keyboard), earlier replies were cut in
   the middle of words ("close" / "d;", "sc" / "anning"): the full-screen view keeps each line as
   it was wrapped when printed, and `wrap_visible` re-cuts a line that no longer fits at the exact
   column, with the rest starting at the left edge.
2. "i want to use nmap so learn evenry think about the nmap tools …" got "I can't do that": only
   `learn <tool>` and a few exact forms are learn requests. "i want to learn nmap" asked to
   rephrase, "teach me nmap" showed the scan help, and "i want to use nmap so learn everything
   about nmap" searched the web. The same holds for any installed program ("i want to learn tmux").
3. "what think we can do with tmux" got "I can't help with that" because tmux is not installed on
   the tablet: on a machine that has it, Cyore offers to learn it, but a program that is not
   installed was a question nothing answered.
4. "scan my current system with nmap on my current ip range" became `getent hosts range` (a DNS
   lookup of the word "range", which hung): the built-in scanner only reads fixed openings
   (`scan network`, `scan ports …`). "scan my ip range" showed `ip addr`, and "scan my network
   with nmap" printed the usage.

## What Changes

- The full-screen view re-wraps a line that no longer fits at word boundaries, continuing under
  the line's indent (and under a leading `●`, `•`, `-` or `⎿` marker); a word longer than the
  row is still cut. Rows cut to the screen edge (`fit`) are unchanged.
- A sentence that asks to learn, use, be taught or understand a security tool Cyore describes
  (nmap, sqlmap, …), and does not ask to scan, gets that tool's description, as `learn nmap` does.
- A sentence with "learn" or "teach" that names an installed program Cyore has not learned
  ("i want to learn tmux", "learn everything about tmux") starts the same flow as `learn tmux`.
- "what (things) can i/we/you do with X" (and the slip "what think …") and "what is X used for"
  are questions about X: research when X is not installed, the learn offer when it is.
- The scanner reads scan requests in the user's own words: a sentence with "scan" or "nmap" and a
  network word ("network", "range", "subnet", "wifi", "lan", "devices") scans this machine's
  network (or the range given); one with "nmap" or "port(s)" and a word for this machine ("my
  system", "this machine", "localhost", …) scans this machine's ports; "nmap <address>" scans
  that address's ports. "with nmap" and similar words after `scan network` / `scan ports …` are
  ignored. When nmap was named, the reason says Cyore runs its own scanner instead. The target
  rules (private only) and the `y` are unchanged.

## Impact

- `agent/src/screen.rs`, `agent/src/help.rs`, `agent/src/device.rs`, `agent/src/tools.rs`.
- No dataset or model change.
