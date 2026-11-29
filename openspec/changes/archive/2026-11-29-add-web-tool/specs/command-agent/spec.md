# Spec Delta

## ADDED Requirements

### Requirement: Web tool
The agent SHALL provide a built-in web tool that claims a step starting with `web ` (any case)
or `search the web for `, and SHALL NOT claim a step that merely starts with `search`.
`web open <url>` SHALL propose reading that page with Lightpanda; `web <words>` and
`search the web for <words>` SHALL propose searching English Wikipedia for the words. The
command SHALL be shown and SHALL run only after the user answers `y`.

#### Scenario: Search the web
- **WHEN** the user types `web rust programming language` in dry-run mode
- **THEN** the agent shows `lightpanda fetch` with the fixed flags and the URL `https://en.wikipedia.org/wiki/Special:Search?search=rust+programming+language`, and runs nothing

#### Scenario: Read a page
- **WHEN** the user types `web open https://lightpanda.io/` and answers `y`
- **THEN** the agent runs `lightpanda fetch` with the fixed flags and that URL, and shows the page as Markdown

#### Scenario: Local search requests stay with the model
- **WHEN** the user types `search src for TODO`
- **THEN** the web tool does not claim it, and the model handles it as before

### Requirement: Web command form
The web tool SHALL build a `lightpanda fetch` command from one fixed safe flag set, which
includes `--obey-robots` and `--block-private-networks`, with the URL as the last argument. In a
search URL, every character of the words other than an ASCII letter or digit SHALL be
percent-encoded, and a space SHALL be written as `+`.

#### Scenario: Special characters in the words
- **WHEN** the user types `web cats & dogs -rm`
- **THEN** the proposed URL contains `cats+%26+dogs+%2Drm` and the command passes the safety check

### Requirement: Web usage hint
When a web step has no words, or `web open` has no URL, the web tool SHALL print how to use it
and SHALL propose no command.

#### Scenario: Usage hint
- **WHEN** the user types `web` or `web open`
- **THEN** the agent prints how to use the web tool and proposes no command

### Requirement: Lightpanda argument rule
The allowlist SHALL include `lightpanda`. The safety check SHALL accept a `lightpanda` command
only when its arguments are exactly the fixed safe flag set followed by one URL starting with
`http://` or `https://`, and SHALL refuse any other `lightpanda` command before confirmation,
with a reason. The generic shell-syntax and option-injection checks SHALL still apply.

#### Scenario: Extra flag refused
- **WHEN** a proposed command is the web tool's command with `--cookie-jar out.json` added
- **THEN** it is refused before confirmation

#### Scenario: Safe flag missing
- **WHEN** a proposed `lightpanda fetch` command lacks `--obey-robots`
- **THEN** it is refused before confirmation

#### Scenario: Other subcommand refused
- **WHEN** a proposed command is `lightpanda serve`
- **THEN** it is refused before confirmation

#### Scenario: Other scheme refused
- **WHEN** the user types `web open file:///etc/passwd`
- **THEN** no command runs, and the agent says why

#### Scenario: Shell syntax in a URL
- **WHEN** the user types `web open https://example.com/?a=1&b=2`
- **THEN** the command is refused for its shell syntax `&`, before confirmation

#### Scenario: Repeat keeps the rule
- **WHEN** the user types `again` after a web command
- **THEN** the same `lightpanda` command is proposed, checked by the same rule, and needs `y`

### Requirement: Web command timeout
A `lightpanda` command SHALL be given at least 30 seconds before it is killed, or the configured
timeout if that is larger. Every other command keeps the configured timeout.

#### Scenario: Default timeout
- **WHEN** a confirmed `lightpanda` command runs with the default `--timeout` of 10 seconds
- **THEN** it is given 30 seconds before it is killed

#### Scenario: Larger configured timeout
- **WHEN** a confirmed `lightpanda` command runs with `--timeout 60`
- **THEN** it is given 60 seconds

### Requirement: No-output note
When a confirmed command exits with status 0 and prints nothing, the agent SHALL report that it
finished with no output.

#### Scenario: Page refused by robots.txt
- **WHEN** a confirmed web command exits with status 0 and prints nothing
- **THEN** the agent reports that it finished with no output

### Requirement: Lightpanda install hint
When a `lightpanda` command cannot start, the agent SHALL report that, add where to install
Lightpanda, and continue without crashing.

#### Scenario: Lightpanda not installed
- **WHEN** a confirmed web command runs and `lightpanda` is not on `PATH`
- **THEN** the agent reports that it could not start and how to install Lightpanda
