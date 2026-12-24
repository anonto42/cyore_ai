# Design: add-security-knowledge

- **Files.** `# name`, `source:`, `license:`, then sections `## title`, a `names:` line (what the
  section answers to) and its text. Embedded with `include_str!`, parsed on first use.
- **Direct questions** ("what is X", "how do I prevent X", a bare ID) are claimed only when X
  *is* one of a section's names. A partial match is not enough: "what is the size of src" must
  stay a command. Names that are ordinary words or programs (Python, Cron, SSH, Tool), and every
  resource-development and reconnaissance technique (DNS Server, Domains), are left out of
  `names:`; they are still found by ID or by naming the source.
- **Named questions** ("what does mitre say about X") search that source with the library's
  ranking and say so when nothing fits.
- **Order.** After the owner's own library (their documents win), before the model.
- **ATT&CK text.** The opening of the description, one Linux detection note where there is one,
  and up to four mitigations. Citations and links are removed. No procedure examples.
