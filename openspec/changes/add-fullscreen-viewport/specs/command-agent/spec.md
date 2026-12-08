# Spec Delta

## ADDED Requirements

### Requirement: Full-screen viewport
On an interactive terminal the agent SHALL run on the alternate screen as a bordered frame: a
scrollable content region holding the conversation with the input box pinned at the bottom. The
conversation SHALL be drawn as a window into an in-memory buffer, and on exit or error the terminal
SHALL be restored. When input or output is not an interactive terminal, output SHALL stay plain
streamed lines with no frame.

#### Scenario: Interactive session uses the frame
- **WHEN** `cyore` starts on an interactive terminal
- **THEN** it switches to the alternate screen and draws a titled frame with the input box at the
  bottom, and on quit it restores the terminal to how it was found

#### Scenario: Piped or scripted use is unchanged
- **WHEN** input or output is not a terminal
- **THEN** output is plain streamed lines, no alternate screen is used, and no network call is made

### Requirement: Scrolling the conversation
The content region SHALL scroll with PageUp/PageDown, Ctrl-Up/Ctrl-Down and the mouse wheel, and new
output SHALL return the view to the most recent line. Content longer than the region SHALL remain
reachable by scrolling; content that fits SHALL not scroll.

#### Scenario: Scroll back and return
- **WHEN** the conversation is longer than the content region and the user presses PageUp
- **THEN** earlier lines are shown, and when the user sends a new request the view returns to the
  newest output

### Requirement: Update indicator and command
At startup the agent SHALL check GitHub for the latest release in the background, without blocking
input, sending no personal data, and failing silently when offline. When the latest release is newer
than the running build, the input box SHALL show its version with an upward marker at the bottom
right. `/update`, and the typed word `update`, SHALL run the existing upgrade flow, which is shown
and requires confirmation before anything is downloaded or replaced.

#### Scenario: A newer release is available
- **WHEN** the background check finds a release newer than the running build
- **THEN** the input box shows that version with an upward marker, and `update` starts the confirmed
  upgrade flow

#### Scenario: Up to date or offline
- **WHEN** the check finds no newer release, or cannot reach GitHub
- **THEN** no indicator is shown and the session is otherwise unaffected
