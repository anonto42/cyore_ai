# Spec Delta

## ADDED Requirements

### Requirement: Copy guide
While the GPT writes a command, tokens that start or continue a word of the current request SHALL
be made more likely by a fixed factor before each choice, and the probabilities renormalised. The
guide SHALL NOT act outside a command, SHALL NOT copy from earlier turns, and SHALL be off when
its strength is 0.

#### Scenario: Made-up name
- **WHEN** the request contains a name the model has never seen and the model gives its first
  token some probability
- **THEN** the command spells the name as the request does

#### Scenario: Name half written
- **WHEN** part of a name from the request has been written in an argument
- **THEN** only tokens that go on spelling it may follow, and once it is whole only the end of
  the word, unless the model gave all of those no probability

#### Scenario: Sure token
- **WHEN** the model is nearly sure of a program name or option that is not in the request
- **THEN** the guide does not replace it

### Requirement: Conversation check
`intent eval-gpt --set dev` SHALL report follow-up and chain accuracy on the development
conversations, and print the first misses, request with expected and written command.

#### Scenario: Context off
- **WHEN** the model's meta says `turns: false`
- **THEN** the report says Cyore does not give it earlier turns
