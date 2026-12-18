# Spec Delta

## ADDED Requirements

### Requirement: Learning a program after asking what it is
When the user asks what an installed program is and Cyore has not learned it, the agent SHALL
offer to learn it from its manual after the reading of its official site, whether that reading
ran, was declined or found nothing. Reading the manual SHALL be shown and SHALL need its own
confirmation.

#### Scenario: Site declined
- **WHEN** the user asks "what is tmux" and answers `n` to reading tmux's official site
- **THEN** reading the tmux manual (`man -P cat tmux`) is proposed

#### Scenario: Manual declined too
- **WHEN** the user answers `n` to the site and `n` to the manual
- **THEN** nothing is learned and nothing else is proposed
