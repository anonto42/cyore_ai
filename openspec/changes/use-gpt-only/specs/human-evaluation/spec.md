# Spec Delta

## MODIFIED Requirements

### Requirement: Report-only scoring
Scoring the human set (`make intent-eval-human`, which runs `intent eval-gpt --set human`) SHALL
print only aggregate metrics (the standard report) and SHALL never print an individual human
sentence. It SHALL warn when the model directory is older than the human test file, and SHALL
report how many human sentences also occur in the development or test sets.

#### Scenario: Score
- **WHEN** `make intent-eval-human` runs with sentences in the file and a trained GPT
- **THEN** the aggregate report is printed, and no line of the output contains a human test sentence

#### Scenario: Stale model
- **WHEN** the human test file was changed after the model was trained
- **THEN** the report starts with a warning to retrain for a clean score

#### Scenario: No sentences yet
- **WHEN** the file has no sentences
- **THEN** the command says so, names `dataset/human_test.txt`, and exits with status 0 without scoring
