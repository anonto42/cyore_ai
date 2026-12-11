# Spec Delta

## ADDED Requirements

### Requirement: Saved conversations
Each finished turn of an interactive session SHALL be appended at once to the current
conversation file under the user's config folder; a damaged last line SHALL be ignored when the
file is read; at most 50 conversation files SHALL be kept; a dry run SHALL save nothing.

#### Scenario: Power cut
- **WHEN** Cyore is killed after three finished turns
- **THEN** the conversation file holds those three turns and can be resumed

### Requirement: Resuming a conversation
`cyore --continue` SHALL reopen the newest saved conversation and `/resume N` the N-th most recent
one (`/resume` lists them): the turns are shown again, the follow-up memory and the last output
are restored, and new turns are added to the same conversation.

#### Scenario: Follow-up after resuming
- **WHEN** a conversation ended after `ls -la Downloads` ran and the user resumes it and says "what about Documents"
- **THEN** Cyore proposes `ls -la Documents`

### Requirement: Context shown
`/context` SHALL say how many turns the conversation has and how many of them, in how many tokens,
the model sees with the next request, or that the model sees only the request when it was
trained without conversations.

#### Scenario: Old model
- **WHEN** the model's meta has no `turns` and the user types `/context`
- **THEN** Cyore says the model sees only the current request
