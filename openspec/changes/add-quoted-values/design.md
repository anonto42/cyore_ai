# Design

- `quoting::extract(text) -> Result<Quoted, String>`: scan tokens; a token starting with `"` or
  `'` opens a quote that closes at the first later token ending with the same character
  (optionally followed by `?!.,`). Each value gets a stand-in `cyoreq{n}` shaped like it:
  `/cyoreq0` (path), `cyoreq0.<ext>` (file), `cyoreq0` (word).
- `quoting::restore(command, slots, values)`: replace each command token equal to a stand-in by
  the value with spaces as `ARG_SPACE`, and each slot value equal to a stand-in by the value;
  returns the values that were not used.
- `safety::check`: split on whitespace as before, then map `ARG_SPACE` → `' '` in each argument;
  `Display` wraps an argument containing a space in double quotes. Blocklist and shell-syntax
  checks run on the text with the marker, so a value cannot hide a blocked pattern behind it
  (the marker replaces only spaces).
- `ModelTool`: extract → interpret the stand-in text → restore → propose, or say what failed.
