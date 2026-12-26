## ADDED Requirements

### Requirement: The language model comes with the installation
The installers SHALL download the pinned language model after installing Cyore, SHALL say its size
and source, and SHALL leave a working Cyore when the download fails. They SHALL NOT download it
when told not to, or after the owner refused or removed it.

#### Scenario: A new installation
- **WHEN** install.sh installs Cyore on a computer with enough memory
- **THEN** the model and its engine are downloaded and checked, and Cyore uses them

#### Scenario: Removed before
- **WHEN** the owner ran `cyore model remove` and later upgrades
- **THEN** the model is not downloaded again

### Requirement: The model is offered once
Started at a terminal without the model, the agent SHALL offer it once and remember a no.

#### Scenario: Said no
- **WHEN** the owner answers n and starts Cyore again
- **THEN** the question is not asked again
