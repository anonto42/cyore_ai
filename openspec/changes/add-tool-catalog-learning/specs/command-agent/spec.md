## ADDED Requirements

### Requirement: Learn a tool from the built-in tool command catalog
When the user runs `learn <tool>` (or asks to teach all commands for `<tool>`) and no local
manual or `--help` produces learned forms, the agent SHALL check its built-in tool command
catalog (`dataset/external/tool-catalog.txt`). If forms exist for `<tool>`, the agent SHALL
display them and save them to `skills.txt` only after explicit `y` confirmation.

#### Scenario: Learning an uninstalled tool with catalog entries
- **WHEN** `nmap` is not installed and the user asks `learn nmap`
- **THEN** the agent displays the catalog commands for `nmap` and asks `Learn these N commands? (y/n)` instead of only telling the user to run `teach <phrase> = <command>` one at a time.

#### Scenario: Never-learnable tools remain refused
- **WHEN** the user asks to learn a tool in `NEVER_LEARN` or `BLOCKED_PROGRAMS`
- **THEN** the agent refuses to learn it and returns no catalog forms.

### Requirement: Route natural teach-all requests to auto-learning
The agent SHALL route requests without `=` that ask to teach a tool's commands (such as
`teach nmap all the commands`, `teach nmap all the comands`, `teach nmap commands`, and
`teach me nmap`) to `LearnTool` instead of returning the shortcut `teach <phrase> = <command>`
usage message.

#### Scenario: User asks to teach all commands for a tool
- **WHEN** the user enters `teach nmap all the comands`
- **THEN** the agent starts the `learn nmap` flow (including catalog fallback) instead of printing the shortcut usage message.
