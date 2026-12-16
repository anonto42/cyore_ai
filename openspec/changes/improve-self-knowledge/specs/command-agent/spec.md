# Spec Delta

## ADDED Requirements

### Requirement: Questions about Cyore itself
When the router reads a request as a question about Cyore (`about_cyore`), the agent SHALL answer
with the help topic the question names (its models and training, safety, limits, memory use,
version, learning), and with the overview only when no topic is named. The words that point to
these topics SHALL NOT turn other requests into help questions.

#### Scenario: A specific question
- **WHEN** the user asks "are you safe"
- **THEN** the safety topic is shown, not the overview

#### Scenario: The computer, not Cyore
- **WHEN** the user asks "how much ram is free"
- **THEN** a command is proposed (`free -h`), not a help topic

### Requirement: Unknown help topic
`help <word>` for a word that names no topic SHALL say that there is no such topic and show the
overview, and SHALL NOT be passed to the model.

#### Scenario: Unknown word
- **WHEN** the user types "help banana"
- **THEN** Cyore says there is no help topic called "banana" and shows the overview
