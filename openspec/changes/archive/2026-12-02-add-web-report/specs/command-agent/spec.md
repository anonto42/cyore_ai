# Spec Delta

## ADDED Requirements

### Requirement: Reports from the web
A request for a report on a topic SHALL propose the Wikipedia search for that topic (shown and
confirmed), and present the fetched article as a report with a summary of at most five sentences
from the article, key facts, the section headings and the source, made without any AI model.

#### Scenario: Search and report
- **WHEN** the user types `search about 'black holes' and give me a report` and answers `y`
- **THEN** the agent shows a report titled with the article's subject, starting with its first sentence, and the source link

#### Scenario: Not a report
- **WHEN** the user types `give me a summary of HEAD`
- **THEN** the request is not treated as a report
