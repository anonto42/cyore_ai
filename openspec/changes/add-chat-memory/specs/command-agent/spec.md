## ADDED Requirements

### Requirement: Requests may refer to the conversation
The agent SHALL use the earlier turns for a request that refers back to them, and SHALL read every
other request on its own. A command made this way SHALL pass the safety check and need confirmation.

#### Scenario: Same command, another name
- **WHEN** `ls -la src` was proposed and the user says "try docs instead"
- **THEN** `ls -la docs` is proposed

#### Scenario: A pronoun
- **WHEN** the last command was about src and the user asks "how big is it"
- **THEN** the request is read as "how big is src"

#### Scenario: Nothing to refer to
- **WHEN** a request says "it" and no earlier command names a file or folder
- **THEN** no command is proposed with "it" as a file name

#### Scenario: About the last answer
- **WHEN** the user asks "explain that more simply"
- **THEN** the agent answers in words and proposes no command from the model
