# Spec Delta

## ADDED Requirements

### Requirement: Built-in security knowledge
The agent SHALL answer questions about topics in its built-in security references by quoting the
matching section and naming its source. It SHALL NOT generate the text or propose a command.

#### Scenario: A known topic
- **WHEN** the user asks "what is phishing"
- **THEN** the ATT&CK section on phishing is quoted with its source, and nothing runs

#### Scenario: A named source without an answer
- **WHEN** the user asks "what does nist say about pancakes"
- **THEN** the agent says it found nothing about that in NIST CSF 2.0

### Requirement: Knowledge never takes a command request
The agent SHALL answer an unnamed question from its built-in references only when the topic is
exactly one of a section's names.

#### Scenario: A command that shares words
- **WHEN** the user asks "what is the size of src"
- **THEN** the request goes on to the command tools
