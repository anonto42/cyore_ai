# Spec Delta

## ADDED Requirements

### Requirement: Research requests
The catalog SHALL include a `web_research` intent for requests to research or learn about a
topic, including how-to questions about it ("research about facebook", "how can i use facebook to
get good captions"). Its command SHALL be the label `cyore research {topic}`, which is never
executed, where `{topic}` is a one-word value from the `topic` pool.

#### Scenario: Research labelled
- **WHEN** the generator writes the dataset
- **THEN** sentences such as "find out about instagram" are labelled `web_research` with command `cyore research instagram` and `instagram` tagged as `topic`

#### Scenario: How-to labelled
- **WHEN** the generator writes the dataset
- **THEN** sentences such as "how can i use facebook to get better captions" are labelled `web_research` with command `cyore research facebook`
