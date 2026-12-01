# Spec Delta

## ADDED Requirements

### Requirement: Plain-English web search
A request that starts with a search verb and names a web place (web, internet, online, wikipedia,
google) SHALL be a web search for the remaining words. A search without a web place SHALL be left
to the model.

#### Scenario: Search on the web
- **WHEN** the user types `search rust on the web`
- **THEN** the agent proposes the Wikipedia search for `rust` through Lightpanda

#### Scenario: Local search unchanged
- **WHEN** the user types `search src for TODO`
- **THEN** the step goes to the model, which proposes a local `grep`
