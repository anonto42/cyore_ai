# Spec Delta

## ADDED Requirements

### Requirement: Suggest for the user's shell
`cyore --suggest <request>` SHALL print the checked command as a line for a POSIX shell, quoting
arguments where needed, and SHALL run nothing. If no command can be proposed or it is refused, it
SHALL print the reason and exit with status 1.

#### Scenario: Ctrl+G at a zsh prompt
- **WHEN** the user has loaded `cyore --shell-init zsh`, types `show the files in agent` and presses Ctrl+G
- **THEN** the prompt line becomes `ls -la agent` and nothing has run

#### Scenario: Glob kept literal
- **WHEN** the request is `find files named *.md in docs`
- **THEN** the line is `find docs -name '*.md'`
