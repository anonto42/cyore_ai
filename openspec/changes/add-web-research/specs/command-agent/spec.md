# Spec Delta

## ADDED Requirements

### Requirement: Research requests from the model
When the model recognises a `web_research` request with a topic, the agent SHALL propose the
Wikipedia search for that topic (shown and confirmed) and present the article as a report, as for
a report request. The label `cyore research` SHALL never be run. For a how-to question the reason
SHALL say that Cyore can only read about the topic and cannot write tips.

#### Scenario: Model research request
- **WHEN** the model labels `find out about instagram` as `web_research` with topic `instagram`
- **THEN** the agent proposes the Lightpanda fetch of the Wikipedia search for `instagram` and, after `y`, shows a report

#### Scenario: How-to question
- **WHEN** the model labels `how can i use facebook to get good captions` as `web_research` with topic `facebook`
- **THEN** the proposal's reason says Cyore can only read about `facebook` and cannot write tips or captions

### Requirement: Research about a topic
`research about X`, `research on X` and `research into X` SHALL report on X, without the
leading word.

#### Scenario: Research about
- **WHEN** the user types `research about facebook`
- **THEN** the report topic is `facebook`
