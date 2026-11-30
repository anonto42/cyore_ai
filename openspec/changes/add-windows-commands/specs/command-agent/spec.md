# Spec Delta

## ADDED Requirements

### Requirement: Windows commands
On Windows the agent SHALL translate a proposed Unix command to its Windows equivalent when one
exists (per the table in the proposal) before the safety check, so the Windows command is what is
checked, shown and confirmed; when none exists it SHALL say the command is not available on
Windows and run nothing.

#### Scenario: Network addresses on Windows
- **WHEN** the agent runs in Windows mode and the model proposes `ip addr`, and the user answers `y`
- **THEN** the agent shows and runs `ipconfig /all`

#### Scenario: No equivalent
- **WHEN** the agent runs in Windows mode and the model proposes `df -h`
- **THEN** the agent says `df -h` is not available on Windows and runs nothing

### Requirement: Windows programs stay read-only
The safety check SHALL accept `route`, `ipconfig`, `netstat`, `tasklist`, `systeminfo`,
`nslookup`, `where`, `certutil` and `findstr` only in the exact read-only forms the translation
produces, on every platform.

#### Scenario: Changing commands refused
- **WHEN** a proposed command is `ipconfig /release`, `route delete 0.0.0.0` or `certutil -urlcache -f http://x y`
- **THEN** it is refused before confirmation
