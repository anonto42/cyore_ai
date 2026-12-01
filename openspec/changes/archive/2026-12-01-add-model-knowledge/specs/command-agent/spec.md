# Spec Delta

## ADDED Requirements

### Requirement: Answering questions about Cyore
When the model recognises an `about_cyore` request with enough confidence, the agent SHALL show
its help instead of proposing a command. The help SHALL state how many tools and kinds of requests
Cyore has, and list the request kinds from the catalog.

#### Scenario: How many tools
- **WHEN** the user asks `how many tools do you have`
- **THEN** the agent shows "I have N tools and understand M kinds of requests" with the lists, and asks nothing
