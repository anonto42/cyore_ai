## ADDED Requirements

### Requirement: Optional pretrained brain behind the router
The agent SHALL send a request to the installed pretrained model only when the router is not
confident, and SHALL work without that model.

#### Scenario: Router is sure
- **WHEN** the router answers a request confidently
- **THEN** the pretrained model is not started

#### Scenario: Model is missing or fails
- **WHEN** the router is unsure and the model is not installed, crashes or times out
- **THEN** the agent falls back to its built-in brains and does not panic

### Requirement: Pretrained model output stays bounded
The pretrained model SHALL only produce a known command form with values copied from the request
or the form's defaults, or `unknown`, and every command SHALL pass the safety check and need confirmation.

#### Scenario: Unsure request becomes a command
- **WHEN** the model proposes a command
- **THEN** the command is checked by `safety.rs`, shown, and run only after `y`

### Requirement: Model server is local and temporary
The model server SHALL accept connections only from the same machine and SHALL stop after an idle
period and when the agent exits.

#### Scenario: Idle model
- **WHEN** the model has not been used for the idle period
- **THEN** its process is stopped and its memory is released

### Requirement: Model download is confirmed and verified
The agent SHALL show the source, size and license of a model before downloading it, SHALL wait for
`y`, and SHALL install only a file whose SHA-256 matches the pinned value.

#### Scenario: Wrong checksum
- **WHEN** a downloaded file does not match its pinned SHA-256
- **THEN** the file is not installed and the agent reports the failure
