# Spec Delta

## ADDED Requirements

### Requirement: Describing connected devices
Cyore SHALL answer a definitional question about a known sibling device (the BeeWave receive-only
monitor, the ZT9101 USB Wi-Fi dongle, or the WalPad host) with its own built-in offline
description, before the model, and SHALL run nothing. The description SHALL state what Cyore will
and will not do with the device; for the ZT9101 it SHALL say Cyore does not drive monitor mode or
injection.

#### Scenario: Describe BeeWave
- **WHEN** the user types `what is beewave`
- **THEN** the agent prints a description of BeeWave and runs no command

#### Scenario: Describe the offensive dongle without enabling it
- **WHEN** the user types `what is the zt9101 dongle`
- **THEN** the agent describes it and says it will not run monitor-mode or injection attacks

#### Scenario: A bare device name is not a description request
- **WHEN** the user types `beewave`
- **THEN** the describe tool does not claim it; it is handled as the `beewave` built-in command

### Requirement: Reading BeeWave's serial log
Cyore SHALL provide a `beewave` built-in that reads a bounded snapshot of a BeeWave board's serial
log output, read-only, and prints it. It SHALL run only through the runner after the safety check
and an explicit `y`, like every built-in, and SHALL never write to the device. (BeeWave's Wi-Fi/BLE
telemetry travels over Bluetooth LE to its PWA, not this serial port, and is out of scope.)

#### Scenario: Default device
- **WHEN** the user types `beewave` and answers `y`
- **THEN** the agent reads from `/dev/ttyACM0` and prints what it captured (or a clear error if the
  device cannot be opened), writing nothing to it

#### Scenario: Only a serial-device path is accepted
- **WHEN** the user types `beewave /etc/passwd`
- **THEN** the command is refused: `beewave` accepts only a `/dev/ttyACM*` or `/dev/ttyUSB*` path

#### Scenario: No attack capability is added
- **WHEN** the user asks Cyore to put the ZT9101 into monitor mode, inject, deauth, or capture a
  handshake
- **THEN** the agent does not do it; such requests remain `unknown`/refused as before
