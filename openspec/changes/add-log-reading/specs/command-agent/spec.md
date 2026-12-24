# Spec Delta

## ADDED Requirements

### Requirement: Logs are explained by rules
The agent SHALL explain system, authentication, firewall and web logs with rules that take every
name, address and count from the lines shown. When no rule fits it SHALL say what it looked for.

#### Scenario: A login after failures
- **WHEN** a log has failed SSH logins from an address and then an accepted one from it
- **THEN** the agent says that a login worked after the failures, naming the user and the address

#### Scenario: Nothing found
- **WHEN** a log has only routine lines
- **THEN** the agent lists what it looked for and does not claim that nothing is wrong

### Requirement: GPT explanations use the output's own names
The agent SHALL NOT show a GPT explanation that is cut off, or that has a name or number the
output does not have.

#### Scenario: A wrong user name
- **WHEN** `whoami` printed `priya` and the GPT writes "You are logged in as md."
- **THEN** the explanation is not shown
