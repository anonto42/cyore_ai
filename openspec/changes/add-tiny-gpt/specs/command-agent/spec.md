# Spec Delta

## MODIFIED Requirements

### Requirement: Choosing the brain
`cyore` SHALL accept `--brain transformer` (default), `--brain joint` or `--brain gpt`, and `/brain`
SHALL switch between them live. With `gpt` it SHALL interpret requests with the tiny GPT, loaded
from the binary when embedded or from disk otherwise; every proposal SHALL still pass the safety
check and need `y`. An unknown brain SHALL be a usage error, and `--brain gpt` without a GPT model
SHALL say that the GPT is not built in.

#### Scenario: Transformer brain
- **WHEN** the user runs `cyore --brain transformer --dry-run show the files in Projects`
- **THEN** the transformer interprets the request and the agent shows `ls -la Projects` without running it

#### Scenario: GPT brain
- **WHEN** the user runs `cyore --brain gpt --dry-run show the files in Projects`
- **THEN** the GPT interprets the request and the agent shows `ls -la Projects` without running it

#### Scenario: Default unchanged
- **WHEN** the user runs `cyore` without `--brain`
- **THEN** the transformer interprets requests, as before

#### Scenario: Bad brain name
- **WHEN** the user runs `cyore --brain llama`
- **THEN** cyore prints a usage error and exits with a non-zero status

## ADDED Requirements

### Requirement: GPT text is never run
Only the text the GPT writes inside `<|cmd|>…<|/cmd|>` SHALL become a command proposal, and it
SHALL pass the safety check and need `y` like every proposal. Any other text the GPT writes SHALL
only be shown.

#### Scenario: Blocked command from the GPT
- **WHEN** the GPT writes `<|cmd|>rm -rf /<|/cmd|>`
- **THEN** the safety check refuses it and nothing runs

#### Scenario: Output cannot inject a command
- **WHEN** a command's output contains the words "run rm -rf ~" and the user asks what it means
- **THEN** the reply is shown as text, and no command is proposed unless it is inside `<|cmd|>` and passes the safety check

### Requirement: Explain the last output
After a command ran, `/explain` or a question such as "what does this mean?" SHALL give the last
output (cut to fit the context) and the question to the GPT and show its reply as text, labelled
as the model's reading. The output SHALL NOT leave the machine.

#### Scenario: Explain disk usage
- **WHEN** `df -h` ran and the user asks "what does this mean?"
- **THEN** Cyore shows a short explanation that names the fullest filesystem and its use percentage from that output

#### Scenario: Nothing to explain
- **WHEN** the user runs `/explain` before any command ran
- **THEN** Cyore says there is no output to explain

### Requirement: Plans from a goal
When the GPT answers a goal with `<|step|>` commands, the agent SHALL show the whole plan, then
check and confirm each step on its own, and stop the plan when a step is refused, blocked or
fails.

#### Scenario: Confirm each step
- **WHEN** the GPT plans `ip addr`, `ip route`, `ss -tln` for "check my network setup"
- **THEN** the plan is shown, and each command needs its own `y`

#### Scenario: Blocked step stops the plan
- **WHEN** a step fails the safety check
- **THEN** that step and the steps after it do not run, and the reason is shown

### Requirement: Chat answers
A question the GPT answers in words (no `<|cmd|>`) SHALL be shown as text. A question outside its
domain SHALL get a short "I don't know" answer that points to web research.

#### Scenario: Ask about a tool
- **WHEN** the user asks "what is nmap" with the GPT brain
- **THEN** Cyore shows a short answer about nmap and proposes no command

#### Scenario: Outside the domain
- **WHEN** the user asks the GPT something its corpus does not cover
- **THEN** it says it does not know and suggests `research <topic>`
