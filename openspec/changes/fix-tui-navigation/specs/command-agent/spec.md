# Spec Delta

## ADDED Requirements

### Requirement: Choosing a slash command with the arrow keys
While the slash-command menu is open under the input, ↑ and ↓ SHALL move a highlight through its
entries, Enter SHALL run the highlighted command and Tab SHALL put it in the input followed by a
space. When the menu is closed, ↑ and ↓ SHALL recall earlier requests.

#### Scenario: Pick with arrows
- **WHEN** the user types `/h`, presses ↓ and then Enter
- **THEN** the second matching command (`/history`) runs

#### Scenario: History unchanged
- **WHEN** nothing starting with `/` is typed and the user presses ↑
- **THEN** the previous request is recalled

### Requirement: Clicking back to the newest output
While the conversation is scrolled back, the row above the input SHALL show "newer: PgDn/click",
and a left click on that row SHALL show the newest output again.

#### Scenario: Click the notice
- **WHEN** the user has scrolled back and clicks the "newer: PgDn/click" notice
- **THEN** the view returns to the newest line and the notice disappears

### Requirement: Selecting and copying text
In the full-screen view, dragging with the left mouse button over the conversation SHALL
highlight the cells passed over, and letting go SHALL copy that text (as it reads, without
colours or the left margin) to the clipboard through the terminal (OSC 52) and say so above the
input. `/copy` SHALL copy the last output the same way. No clipboard program SHALL be run.

#### Scenario: Drag to copy
- **WHEN** the user drags from the middle of one reply line to the middle of a later one
- **THEN** the cells between are highlighted and that text is on the clipboard, with "Copied N characters" shown

#### Scenario: Not a terminal
- **WHEN** `/copy` is used while input is piped
- **THEN** Cyore says copying needs an interactive terminal and writes no escape sequence

### Requirement: Thinking indicator and streamed answers
At a terminal, while the model works on a request, Cyore SHALL show an animated "Thinking…"
line with the seconds passed and "esc to stop". In the full-screen view the model's words SHALL
appear as they are generated, and the finished answer SHALL then be shown once as an ordinary
message. A command SHALL never be shown before its reply is finished. Esc SHALL stop the model,
and Cyore SHALL say the answer was not finished.

#### Scenario: Streamed words
- **WHEN** the user asks "what is grep"
- **THEN** the answer appears word by word under the conversation and the final screen shows it once

#### Scenario: Esc stops the model
- **WHEN** the user presses Esc while the model is writing
- **THEN** generation stops and Cyore says "Stopped: the answer was not finished."

### Requirement: Typing returns to the newest output
While the conversation is scrolled back, typing in the input (any editing key) and an answer
being written SHALL bring the view back to the newest line.

#### Scenario: Type while reading older replies
- **WHEN** the user has scrolled up with PgUp and types a letter
- **THEN** the view shows the newest output and the typed letter in the input
