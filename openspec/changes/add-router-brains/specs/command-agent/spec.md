# Spec Delta

## ADDED Requirements

### Requirement: Routing between brains
By default (`--brain auto`) the agent SHALL read each request step with the router first. When
the router made a command, the agent SHALL propose it without asking the GPT. Otherwise the GPT's
answer SHALL be used when a GPT is available, and the router's answer with its reason when not.
Every proposed command SHALL pass the safety check and need confirmation.

#### Scenario: A clear command request
- **WHEN** the router is confident that "list the files in src" is `list_files` with folder `src`
- **THEN** `ls -la src` is proposed and the GPT is not asked

#### Scenario: A question in words
- **WHEN** the router is unsure of a request, or reads it as `unknown`, and a GPT is available
- **THEN** the GPT's answer is used

#### Scenario: Router-only build
- **WHEN** `cyore` has only the router and the router is unsure
- **THEN** no command is proposed and the reason is shown

### Requirement: Output questions go to the GPT
Questions about the last output ("what does this mean?") SHALL be answered by the GPT when one is
available, whichever brain choice is in effect except `router`.

#### Scenario: Explain
- **WHEN** a command ran and the user asks "what does this mean?" with a GPT available
- **THEN** the GPT's explanation is shown

### Requirement: Choosing brains
`--brain auto|router|gpt` SHALL choose routed answers, the router alone, or the GPT alone;
`auto` is the default. `--router DIR` SHALL load the router from a directory and `--model DIR` the
GPT. A brain that was asked for but is not available SHALL stop `cyore` with a message naming the
make target that trains it. The banner and `/status` SHALL name the brains in use.

#### Scenario: Unknown brain
- **WHEN** `cyore --brain llama` runs
- **THEN** it exits with a usage error listing `auto`, `router` and `gpt`
