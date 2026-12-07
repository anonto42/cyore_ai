# Spec Delta

## ADDED Requirements

### Requirement: Inspection tools only read
The safety check SHALL accept `exiftool` and `binwalk` only with one file, `lynis` only as
`lynis audit system`, and `clamscan` only with `-r`, `-i` and paths.

#### Scenario: Extraction refused
- **WHEN** the command is `binwalk -e firmware.bin`
- **THEN** it is refused before the user is asked

#### Scenario: Removal refused
- **WHEN** the command is `clamscan --remove -r .`
- **THEN** it is refused
