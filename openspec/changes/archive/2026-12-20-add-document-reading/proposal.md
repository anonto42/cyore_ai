# Read documents and use what they say

## Why

The owner downloads books and guides (a 41-page PDF of "60 essential Linux commands with syntax
& examples") and wants Cyore to read one, keep what it says, answer from it, and use its
commands in requests and multi-step work. Cyore can read a program's manual (`learn <tool>`) and
keep notes (`remember`), but it cannot read a PDF, Word, OpenDocument, EPUB, HTML or text file.

The models are frozen in the binary: reading a book cannot retrain them. What it can do is what
`learn` and `remember` already do: keep the text as local knowledge, and turn the commands it
describes into learned forms, under the same safety rules.

## What Changes

- `read <file>` (a PDF, .docx, .odt, .epub or .html), and `learn from <file>` / `study <file>`
  for any readable file. The path may have spaces and need no quotes. Cyore shows the command
  that reads it and asks y, like every command:
  - PDF: `pdftotext -enc UTF-8 <file> -` (poppler-utils; to the screen, never a file).
  - Word, OpenDocument, EPUB: `unzip -p <file> <the text part>` (to the screen, nothing
    extracted), then the markup is removed.
  - Text and HTML: the new built-in `readtext <file>` (refuses a binary file).
  New argument rules allow exactly these forms. A file name may contain `&` or `;`: no shell
  ever sees it, and for these readers only the file argument may.
- The text is cleaned (lines repeated on most pages: headers, footers, page numbers) and split
  into sections at its headings, then saved in a library (`library/` next to skills.txt; not in a
  dry run). `library` lists what was read; `library forget <name>` removes one.
- Questions are answered from the library, quoting the section: "what does the book say about
  tar", "according to the pdf, how do I …", "ask the book …", and "how do I …" / "which command
  …" when one section clearly fits. The text is quoted, never generated.
- Commands: each section about one program becomes `--help`-style text (its syntax as the usage
  line, its options) and is read by `manual::learn_from_help`, with the same rules as a manual:
  only options and examples that read are offered; a book cannot add a program Cyore may not
  learn, nor widen an allowlisted one. Examples are kept when every option they use was offered,
  their explanation reads, and their values generalise (`archive.tar` → `{file}`). The forms are
  listed and saved as learned forms after one y, so they work in requests and multi-step flows.

## Impact

- New `agent/src/library.rs`, `agent/src/builtin/readtext.rs`; `agent/src/safety.rs` (pdftotext,
  unzip, readtext rules), `agent/src/runner.rs` (document caps), `agent/src/agent.rs`,
  `agent/src/tools.rs`, help.
- No new crate. pdftotext and unzip are optional: without them Cyore says what to install.
