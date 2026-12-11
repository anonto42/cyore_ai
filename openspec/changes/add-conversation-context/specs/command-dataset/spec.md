# Spec Delta

## ADDED Requirements

### Requirement: Multi-turn transcripts
The GPT corpus SHALL hold follow-up conversations, where the second request only makes sense
with the first ("what about <name>?" → the first command with that name, using made-up names),
and chains of unrelated turns. Follow-up phrasings for dev SHALL never appear in training, and
every command in them SHALL pass the corpus command check.

#### Scenario: Follow-up transcript
- **WHEN** the corpus is built
- **THEN** it holds transcripts like `<|user|>show the files in kemo<|cyore|><|cmd|>ls -la kemo<|/cmd|><|end|><|user|>what about pirad<|cyore|><|cmd|>ls -la pirad<|/cmd|><|end|>`
